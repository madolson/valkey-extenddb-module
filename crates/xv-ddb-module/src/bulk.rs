// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! `DDB.BULKLOAD`: one bounded batch of a restore, written with its progress
//! and fenced on the restore job's generation, in one command.
//!
//! ```text
//! DDB.BULKLOAD <job record key> <payload>
//! payload: schema, generation (str), file index, items of the file applied
//!          before this batch, reapplying (bool), n, n x encoded item
//! ```
//!
//! The job record is the catalog hash `bk:rj:<table_id>` (`backup/` in the
//! backend). The command checks first that it is RUNNING (`st`) under the
//! generation (`gen`), else `DDBFENCE`; then that no key of the batch exists
//! in the target or repeats within the batch, else `DDBDUP` (with
//! `reapplying` such items are skipped instead). Nothing is written when a
//! check fails. Then it inserts the items with their index entries (the
//! write path's `maintain_indexes`), sets the record's `fi` (file index) and
//! `ia` (items of the file applied, skipped ones included) and adds the
//! inserted count to `cnt`. With `Schema::state` the table state supplies the
//! GSIs and the write keeps its item counters and TTL index, as `DDB.WRITE`. Deterministic given its arguments and the data,
//! so it replicates verbatim. Standalone only: the record is in the catalog
//! slot, the partitions elsewhere.

use std::collections::HashSet;

use valkey_module::{Context, ValkeyError, ValkeyResult, ValkeyString, ValkeyValue};
use xv_ddb_proto::{self as p, Rd};

use super::{decode, maintain_indexes, perr, verr, vs, Store};

fn call_str(ctx: &Context, key: &ValkeyString, field: &str) -> ValkeyResult<Option<Vec<u8>>> {
    Ok(match ctx.call("HGET", &[key, &vs(ctx, field)])? {
        ValkeyValue::Null => None,
        ValkeyValue::BulkString(s) | ValkeyValue::SimpleString(s) => Some(s.into_bytes()),
        ValkeyValue::StringBuffer(b) => Some(b),
        ValkeyValue::BulkValkeyString(s) => Some(s.as_slice().to_vec()),
        _ => None,
    })
}

pub fn ddb_bulkload(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let jk = &args[1];
    let mut r = Rd::new(args[2].as_slice());
    let mut s = r.schema().map_err(perr)?;
    let generation = r.bytes().map_err(perr)?.to_vec();
    let file_index = r.varint().map_err(perr)?;
    let before = r.varint().map_err(perr)?;
    let reapplying = r.bool().map_err(perr)?;
    let n = r.count().map_err(perr)?;
    if call_str(ctx, jk, "st")?.as_deref() != Some(b"RUNNING".as_slice()) || call_str(ctx, jk, "gen")?.as_deref() != Some(generation.as_slice()) {
        return Err(ValkeyError::Str("DDBFENCE the restore job record is not RUNNING under this generation"));
    }
    // Module-native: the GSIs, counters and TTL index from the table state.
    let ts = super::native::resolve(ctx, &mut s)?;
    let mut st = Store::new(ctx, &s.prefix, s.in_command_dirs);
    let mut seen: HashSet<(Vec<u8>, Vec<u8>)> = HashSet::with_capacity(n);
    let mut todo = Vec::with_capacity(n);
    let mut skipped = 0u64;
    for _ in 0..n {
        let raw = r.bytes().map_err(perr)?;
        let item = decode(raw)?;
        let pk = p::key_tuple(&item, &s.hash).ok_or_else(|| verr("restored item lacks its partition key"))?;
        let sk = if s.range.is_empty() { Vec::new() } else { p::key_tuple(&item, &s.range).ok_or_else(|| verr("restored item lacks its sort key"))? };
        let dup = !seen.insert((pk.clone(), sk.clone())) || st.part(&s.table_id, &pk)?.items.get(&sk).is_some();
        if dup {
            if reapplying {
                skipped += 1;
                continue;
            }
            return Err(ValkeyError::Str("DDBDUP the backup holds a primary key twice"));
        }
        todo.push((pk, sk, item, raw.to_vec()));
    }
    for (pk, sk, item, raw) in &todo {
        st.part(&s.table_id, pk)?.items.insert(sk.clone(), raw.clone());
        if !s.indexes.is_empty() {
            maintain_indexes(&mut st, &s, pk, sk, None, Some((item, raw.as_slice())))?;
        }
        if let Some(ts) = &ts {
            super::native::after_apply(&mut st, ts, pk, sk, None, Some(item))?;
        }
    }
    st.finish()?;
    let inserted = todo.len() as u64;
    let applied = before + inserted + skipped;
    ctx.call("HSET", &[jk, &vs(ctx, "fi"), &vs(ctx, file_index.to_string()), &vs(ctx, "ia"), &vs(ctx, applied.to_string())])?;
    ctx.call("HINCRBY", &[jk, &vs(ctx, "cnt"), &vs(ctx, inserted.to_string())])?;
    ctx.replicate_verbatim();
    Ok(ValkeyValue::Array(vec![ValkeyValue::Integer(inserted as i64), ValkeyValue::Integer(skipped as i64)]))
}
