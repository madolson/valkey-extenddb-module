// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Exact (FLAT) k-nearest-neighbour scan over one vector index partition.
//!
//! A vector index is kept by the write commands as a GSI-shaped space
//! (`<table_id>.<index_id>`): partition = the index's HASH attribute (no
//! attribute: one partition, empty key), entry = base key ->
//! `p::vector_entry` (the vector packed as f32, then the item without it,
//! projected to the index projection plus the search-schema attributes).
//! `DDB.VSCAN` reads at most `max` entries of one partition from a cursor,
//! scores each, and answers its own top-k: the client merges the
//! pages (`crates/storage-valkey/src/engine/vector.rs`). Scoring is
//! storage-sqlite's (`extenddb@5252eda:crates/storage-sqlite/src/vector_search.rs`):
//! f64 accumulation, cosine and Euclidean are distances (lower is closer),
//! dot product a similarity (higher is closer).

use std::ops::Bound as SB;

use extenddb_core::types::{AttributeValue, DistanceFunction};
use extenddb_core::validation::vector_components;
use valkey_module::{Context, ValkeyError, ValkeyResult, ValkeyString, ValkeyValue};
use xv_ddb_proto::{self as p, Rd};

use extenddb_core::types::Item;
use xv_ddb_proto::{IndexDef, Schema};

use crate::{payload, perr, Val, DDB_TYPE};

/// The entry a write or backfill stores for `item` (`p::vector_entry`): the
/// vector packed as f32 (empty if malformed: the scan skips it, storage-sqlite's
/// poison row), the rest of the item projected.
pub(crate) fn entry(item: &Item, attr: &str, all: bool, keep: &[String], idx: &IndexDef, s: &Schema) -> Vec<u8> {
    let mut rest = if all {
        item.clone()
    } else {
        let mut out = Item::new();
        for n in s.hash.iter().chain(&s.range).chain(&idx.hash).chain(&idx.range).chain(keep) {
            if let Some(v) = item.get(n) {
                out.insert(n.clone(), v.clone());
            }
        }
        out
    };
    rest.remove(attr);
    let comps = item.get(attr).and_then(vector_components).unwrap_or_default();
    p::vector_entry(&comps, &rest)
}

/// Hard cap on entries one `DDB.VSCAN` examines, whatever the client asks.
pub const VSCAN_MAX_ENTRIES: usize = 4096;

pub fn function_of(tag: u8) -> DistanceFunction {
    match tag {
        1 => DistanceFunction::Euclidean,
        2 => DistanceFunction::DotProduct,
        _ => DistanceFunction::Cosine,
    }
}

fn norm(v: &[f32]) -> f64 {
    v.iter().map(|x| f64::from(*x) * f64::from(*x)).sum::<f64>().sqrt()
}

fn dot(a: &[f32], b: &[f32]) -> f64 {
    a.iter().zip(b).map(|(x, y)| f64::from(*x) * f64::from(*y)).sum()
}

/// storage-sqlite's `score`, unchanged.
pub fn score(f: DistanceFunction, q: &[f32], c: &[f32]) -> f64 {
    match f {
        DistanceFunction::Cosine => {
            let (qn, cn) = (norm(q), norm(c));
            if qn == 0.0 || cn == 0.0 {
                return 1.0;
            }
            1.0 - (dot(q, c) / (qn * cn)).clamp(-1.0, 1.0)
        }
        DistanceFunction::Euclidean => q
            .iter()
            .zip(c)
            .map(|(x, y)| {
                let d = f64::from(*x) - f64::from(*y);
                d * d
            })
            .sum::<f64>()
            .sqrt(),
        DistanceFunction::DotProduct => dot(q, c),
    }
}

/// Insert keeping the best `k` (ties keep the earlier entry first, as storage-sqlite).
pub fn offer<T>(top: &mut Vec<(f64, T)>, k: usize, f: DistanceFunction, s: f64, v: T) {
    if k == 0 {
        return;
    }
    if top.len() >= k && !f.ranks_before(s, top[k - 1].0) {
        return;
    }
    let pos = top.iter().position(|(x, _)| f.ranks_before(s, *x)).unwrap_or(top.len());
    top.insert(pos, (s, v));
    top.truncate(k);
}

/// `DDB.VSCAN <index partition key> <payload: dims, fn, k, max,
/// filters (name, value)*, cursor (last entry key, exclusive) | none, query f32 LE>`.
/// Reply `[next cursor | nil, examined, [[score f64 bits, entry]...]]`, best first.
/// Entries are `p::vector_entry`s; one whose vector is malformed or of another
/// dimension is skipped (an item written before the index existed:
/// storage-sqlite's poison row). The item is decoded only to apply filters to
/// a candidate that would enter the top-k.
pub fn ddb_vscan(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let mut r = Rd::new(payload(&args)?);
    let dims = r.varint().map_err(perr)? as usize;
    let f = function_of(r.u8().map_err(perr)?);
    let k = r.varint().map_err(perr)? as usize;
    let max = (r.varint().map_err(perr)? as usize).clamp(1, VSCAN_MAX_ENTRIES);
    let nf = r.count().map_err(perr)?;
    let mut filters: Vec<(String, AttributeValue)> = Vec::with_capacity(nf);
    for _ in 0..nf {
        let n = r.string().map_err(perr)?;
        filters.push((n, r.av().map_err(perr)?));
    }
    let cursor = r.opt_bytes().map_err(perr)?.map(<[u8]>::to_vec);
    let qb = r.bytes().map_err(perr)?;
    if qb.len() != dims * 4 {
        return Err(ValkeyError::Str("DDBV query vector length does not match dimensions"));
    }
    let q: Vec<f32> = qb.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();

    let key = ctx.open_key(&args[1]);
    let mut top: Vec<(f64, Vec<u8>)> = Vec::with_capacity(k + 1);
    let mut examined = 0usize;
    let mut next = ValkeyValue::Null;
    match key.get_value::<Val>(&DDB_TYPE)? {
        Some(Val::Part(pt)) => {
            let lo = cursor.as_deref().map_or(SB::Unbounded, SB::Excluded);
            let mut last: Option<&Vec<u8>> = None;
            for (ek, raw) in pt.items.range((lo, SB::Unbounded)) {
                if examined == max {
                    // More remain: resume after the last entry examined.
                    next = ValkeyValue::StringBuffer(last.cloned().unwrap_or_default());
                    break;
                }
                examined += 1;
                last = Some(ek);
                let (vb, ib) = p::split_vector_entry(raw).map_err(perr)?;
                if vb.len() != dims * 4 {
                    continue;
                }
                let sc = score(f, &q, &p::unpack_f32(vb));
                if k == 0 || (top.len() >= k && !f.ranks_before(sc, top[k - 1].0)) {
                    continue;
                }
                // Filters only for a candidate that would place: the item is decoded only then.
                if !filters.is_empty() {
                    let item = p::decode_item(ib).map_err(perr)?;
                    if !filters.iter().all(|(n, v)| item.get(n) == Some(v)) {
                        continue;
                    }
                }
                offer(&mut top, k, f, sc, raw.clone());
            }
        }
        Some(_) => return Err(ValkeyError::WrongType),
        None => {}
    }
    let hits = top
        .into_iter()
        .map(|(s, raw)| ValkeyValue::Array(vec![ValkeyValue::Integer(s.to_bits() as i64), ValkeyValue::StringBuffer(raw)]))
        .collect();
    Ok(ValkeyValue::Array(vec![next, ValkeyValue::Integer(examined as i64), ValkeyValue::Array(hits)]))
}
