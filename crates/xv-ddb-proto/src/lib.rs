// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Wire format between the `rust-module` layout (client) and the `DDB.*`
//! Valkey module (server). Both sides link this crate and `extenddb-core`, so
//! the module evaluates conditions and updates with the very same code the
//! other backends call (RFC-0003 6.1).
//!
//! Every DDB command is `DDB.<OP> <key>... <payload>`: declared keys first
//! (firstkey 1, lastkey -2), one binary payload last. Encoding is a plain
//! tag/length/value format: unsigned LEB128 varints, length-prefixed bytes.
//! `Expr` and `UpdateAction` carry no serde derives at the pinned SHA, so they
//! are encoded here by hand.
//!
//! Items are stored in the module in [`encode_item`] form, so a GetItem
//! reply is the stored bytes, and a PutItem stores the bytes it received.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use extenddb_core::expression::{ArithOp, CompareOp, Expr, ExpressionMaps, PathElement, UpdateAction};
use extenddb_core::types::{AttributeValue, Item};

pub mod entries;

#[path = "../../valkey-extenddb-storage/src/keys.rs"]
#[allow(dead_code)]
pub mod keys;

#[derive(Debug)]
pub struct DecodeError(pub &'static str);
impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ddb proto: {}", self.0)
    }
}
impl std::error::Error for DecodeError {}
pub type R<T> = Result<T, DecodeError>;

// ---------- primitives ----------

pub fn put_varint(out: &mut Vec<u8>, mut v: u64) {
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            out.push(b);
            return;
        }
        out.push(b | 0x80);
    }
}
pub fn put_bytes(out: &mut Vec<u8>, b: &[u8]) {
    put_varint(out, b.len() as u64);
    out.extend_from_slice(b);
}
pub fn put_str(out: &mut Vec<u8>, s: &str) {
    put_bytes(out, s.as_bytes());
}
pub fn put_bool(out: &mut Vec<u8>, b: bool) {
    out.push(u8::from(b));
}
pub fn put_opt_bytes(out: &mut Vec<u8>, b: Option<&[u8]>) {
    match b {
        None => out.push(0),
        Some(b) => {
            out.push(1);
            put_bytes(out, b);
        }
    }
}

/// A cursor over a payload.
pub struct Rd<'a> {
    pub b: &'a [u8],
}
impl<'a> Rd<'a> {
    pub fn new(b: &'a [u8]) -> Self {
        Self { b }
    }
    pub fn u8(&mut self) -> R<u8> {
        let (&x, rest) = self.b.split_first().ok_or(DecodeError("eof"))?;
        self.b = rest;
        Ok(x)
    }
    pub fn bool(&mut self) -> R<bool> {
        Ok(self.u8()? != 0)
    }
    pub fn varint(&mut self) -> R<u64> {
        let mut v = 0u64;
        let mut shift = 0;
        loop {
            let b = self.u8()?;
            if shift >= 64 {
                return Err(DecodeError("varint overflow"));
            }
            v |= u64::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                return Ok(v);
            }
            shift += 7;
        }
    }
    pub fn len(&mut self) -> R<usize> {
        let n = self.varint()? as usize;
        if n > self.b.len() {
            return Err(DecodeError("length past end"));
        }
        Ok(n)
    }
    /// A count of elements (each at least one byte).
    pub fn count(&mut self) -> R<usize> {
        self.len()
    }
    pub fn bytes(&mut self) -> R<&'a [u8]> {
        let n = self.len()?;
        let (h, t) = self.b.split_at(n);
        self.b = t;
        Ok(h)
    }
    pub fn string(&mut self) -> R<String> {
        String::from_utf8(self.bytes()?.to_vec()).map_err(|_| DecodeError("utf8"))
    }
    pub fn opt_bytes(&mut self) -> R<Option<&'a [u8]>> {
        Ok(if self.bool()? { Some(self.bytes()?) } else { None })
    }
    pub fn strings(&mut self) -> R<Vec<String>> {
        let n = self.count()?;
        (0..n).map(|_| self.string()).collect()
    }
}

pub fn put_strings(out: &mut Vec<u8>, v: &[String]) {
    put_varint(out, v.len() as u64);
    for s in v {
        put_str(out, s);
    }
}

// ---------- AttributeValue and Item ----------

pub fn put_av(out: &mut Vec<u8>, v: &AttributeValue) {
    match v {
        AttributeValue::S(s) => {
            out.push(0);
            put_str(out, s);
        }
        AttributeValue::N(n) => {
            out.push(1);
            put_str(out, n);
        }
        AttributeValue::B(b) => {
            out.push(2);
            put_bytes(out, b);
        }
        AttributeValue::SS(s) => {
            out.push(3);
            put_varint(out, s.len() as u64);
            s.iter().for_each(|x| put_str(out, x));
        }
        AttributeValue::NS(s) => {
            out.push(4);
            put_varint(out, s.len() as u64);
            s.iter().for_each(|x| put_str(out, x));
        }
        AttributeValue::BS(s) => {
            out.push(5);
            put_varint(out, s.len() as u64);
            s.iter().for_each(|x| put_bytes(out, x));
        }
        AttributeValue::Bool(false) => out.push(6),
        AttributeValue::Bool(true) => out.push(7),
        AttributeValue::Null => out.push(8),
        AttributeValue::L(l) => {
            out.push(9);
            put_varint(out, l.len() as u64);
            l.iter().for_each(|x| put_av(out, x));
        }
        AttributeValue::M(m) => {
            out.push(10);
            put_map(out, m);
        }
    }
}

fn put_map(out: &mut Vec<u8>, m: &BTreeMap<String, AttributeValue>) {
    put_varint(out, m.len() as u64);
    for (k, v) in m {
        put_str(out, k);
        put_av(out, v);
    }
}

impl Rd<'_> {
    pub fn av(&mut self) -> R<AttributeValue> {
        Ok(match self.u8()? {
            0 => AttributeValue::S(self.string()?),
            1 => AttributeValue::N(self.string()?),
            2 => AttributeValue::B(self.bytes()?.to_vec()),
            3 => {
                let n = self.count()?;
                AttributeValue::SS((0..n).map(|_| self.string()).collect::<R<BTreeSet<_>>>()?)
            }
            4 => {
                let n = self.count()?;
                AttributeValue::NS((0..n).map(|_| self.string()).collect::<R<BTreeSet<_>>>()?)
            }
            5 => {
                let n = self.count()?;
                AttributeValue::BS((0..n).map(|_| self.bytes().map(<[u8]>::to_vec)).collect::<R<BTreeSet<_>>>()?)
            }
            6 => AttributeValue::Bool(false),
            7 => AttributeValue::Bool(true),
            8 => AttributeValue::Null,
            9 => {
                let n = self.count()?;
                AttributeValue::L((0..n).map(|_| self.av()).collect::<R<Vec<_>>>()?)
            }
            10 => AttributeValue::M(self.map()?),
            _ => return Err(DecodeError("attribute tag")),
        })
    }
    pub fn map(&mut self) -> R<BTreeMap<String, AttributeValue>> {
        let n = self.count()?;
        let mut m = BTreeMap::new();
        for _ in 0..n {
            let k = self.string()?;
            m.insert(k, self.av()?);
        }
        Ok(m)
    }
    pub fn item(&mut self) -> R<Item> {
        self.map()
    }
}

/// Stored item: one format byte, then the tag/length/value map ([`ITEM_RAW`]) or that map
/// compressed with zstd level 1 ([`ITEM_ZSTD`]). Items of [`COMPRESS_MIN`] bytes or more are
/// compressed when that saves at least an eighth; the module stores and returns these bytes
/// unchanged, so compression costs the write once and decompression runs in ExtendDB.
/// Why: a 1 KB item sat in jemalloc's 1,280-byte class (docs/options/rust-module.md section 9).
pub const ITEM_RAW: u8 = 0;
pub const ITEM_ZSTD: u8 = 1;
pub const COMPRESS_MIN: usize = 256;

pub fn encode_item(item: &Item) -> Vec<u8> {
    let mut raw = Vec::with_capacity(64);
    raw.push(ITEM_RAW);
    put_map(&mut raw, item);
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    // XV_NO_ITEM_COMPRESSION (read once per process): the before/after switch for measurements.
    if raw.len() > COMPRESS_MIN && !*OFF.get_or_init(|| std::env::var_os("XV_NO_ITEM_COMPRESSION").is_some()) {
        if let Ok(z) = zstd::bulk::compress(&raw[1..], 1) {
            if z.len() + 1 + z.len() / 8 < raw.len() {
                let mut out = Vec::with_capacity(z.len() + 1);
                out.push(ITEM_ZSTD);
                out.extend_from_slice(&z);
                return out;
            }
        }
    }
    raw.shrink_to_fit();
    raw
}
/// Bytes of a stored value as uncompressed text: for an [`ITEM_ZSTD`] item the frame's
/// content size plus the format byte, otherwise `b.len()`. Page byte budgets use this, so a
/// page of compressed items is cut where the decoded items would be.
pub fn item_text_len(b: &[u8]) -> usize {
    if b.len() > 5 && b[0] == ITEM_ZSTD && b[1..5] == [0x28, 0xB5, 0x2F, 0xFD] {
        if let Ok(Some(n)) = zstd::zstd_safe::get_frame_content_size(&b[1..]) {
            return n as usize + 1;
        }
    }
    b.len()
}

pub fn decode_item(b: &[u8]) -> R<Item> {
    match b.first() {
        Some(&ITEM_RAW) => Rd::new(&b[1..]).item(),
        Some(&ITEM_ZSTD) => {
            let raw = zstd::stream::decode_all(&b[1..]).map_err(|_| DecodeError("item zstd frame"))?;
            Rd::new(&raw).item()
        }
        _ => Err(DecodeError("item format byte")),
    }
}

// ---------- expressions ----------

fn put_path(out: &mut Vec<u8>, p: &[PathElement]) {
    put_varint(out, p.len() as u64);
    for e in p {
        match e {
            PathElement::Attribute(s) => {
                out.push(0);
                put_str(out, s);
            }
            PathElement::Index(i) => {
                out.push(1);
                put_varint(out, *i as u64);
            }
        }
    }
}

fn cmp_tag(op: CompareOp) -> u8 {
    match op {
        CompareOp::Eq => 0,
        CompareOp::Ne => 1,
        CompareOp::Lt => 2,
        CompareOp::Le => 3,
        CompareOp::Gt => 4,
        CompareOp::Ge => 5,
    }
}

pub fn put_expr(out: &mut Vec<u8>, e: &Expr) {
    match e {
        Expr::Path(p) => {
            out.push(0);
            put_path(out, p);
        }
        Expr::Placeholder(s) => {
            out.push(1);
            put_str(out, s);
        }
        Expr::Compare { left, op, right } => {
            out.push(2);
            out.push(cmp_tag(*op));
            put_expr(out, left);
            put_expr(out, right);
        }
        Expr::And(a, b) => {
            out.push(3);
            put_expr(out, a);
            put_expr(out, b);
        }
        Expr::Or(a, b) => {
            out.push(4);
            put_expr(out, a);
            put_expr(out, b);
        }
        Expr::Not(a) => {
            out.push(5);
            put_expr(out, a);
        }
        Expr::Function { name, args } => {
            out.push(6);
            put_str(out, name);
            put_varint(out, args.len() as u64);
            args.iter().for_each(|a| put_expr(out, a));
        }
        Expr::Arithmetic { left, op, right } => {
            out.push(7);
            out.push(match op {
                ArithOp::Add => 0,
                ArithOp::Sub => 1,
            });
            put_expr(out, left);
            put_expr(out, right);
        }
        Expr::Between { operand, low, high } => {
            out.push(8);
            put_expr(out, operand);
            put_expr(out, low);
            put_expr(out, high);
        }
        Expr::In { operand, list } => {
            out.push(9);
            put_expr(out, operand);
            put_varint(out, list.len() as u64);
            list.iter().for_each(|a| put_expr(out, a));
        }
    }
}

pub fn put_opt_expr(out: &mut Vec<u8>, e: Option<&Expr>) {
    match e {
        None => out.push(0),
        Some(e) => {
            out.push(1);
            put_expr(out, e);
        }
    }
}

pub fn put_actions(out: &mut Vec<u8>, a: &[UpdateAction]) {
    put_varint(out, a.len() as u64);
    for x in a {
        match x {
            UpdateAction::Set { path, value } => {
                out.push(0);
                put_path(out, path);
                put_expr(out, value);
            }
            UpdateAction::Remove { path } => {
                out.push(1);
                put_path(out, path);
            }
            UpdateAction::Add { path, value } => {
                out.push(2);
                put_path(out, path);
                put_expr(out, value);
            }
            UpdateAction::Delete { path, value } => {
                out.push(3);
                put_path(out, path);
                put_expr(out, value);
            }
        }
    }
}

pub fn put_maps(out: &mut Vec<u8>, m: &ExpressionMaps) {
    let mut names: Vec<_> = m.names.iter().collect();
    names.sort();
    put_varint(out, names.len() as u64);
    for (k, v) in names {
        put_str(out, k);
        put_str(out, v);
    }
    let mut values: Vec<_> = m.values.iter().collect();
    values.sort_by(|a, b| a.0.cmp(b.0));
    put_varint(out, values.len() as u64);
    for (k, v) in values {
        put_str(out, k);
        put_av(out, v);
    }
    out.push(u8::from(m.legacy_attribute_updates) | (u8::from(m.finished_item_sizing) << 1));
}

impl Rd<'_> {
    fn path(&mut self) -> R<Vec<PathElement>> {
        let n = self.count()?;
        (0..n)
            .map(|_| {
                Ok(match self.u8()? {
                    0 => PathElement::Attribute(self.string()?),
                    1 => PathElement::Index(self.varint()? as usize),
                    _ => return Err(DecodeError("path tag")),
                })
            })
            .collect()
    }
    fn bx(&mut self) -> R<Box<Expr>> {
        Ok(Box::new(self.expr()?))
    }
    pub fn expr(&mut self) -> R<Expr> {
        Ok(match self.u8()? {
            0 => Expr::Path(self.path()?),
            1 => Expr::Placeholder(self.string()?),
            2 => {
                let op = match self.u8()? {
                    0 => CompareOp::Eq,
                    1 => CompareOp::Ne,
                    2 => CompareOp::Lt,
                    3 => CompareOp::Le,
                    4 => CompareOp::Gt,
                    5 => CompareOp::Ge,
                    _ => return Err(DecodeError("compare op")),
                };
                let left = self.bx()?;
                Expr::Compare { left, op, right: self.bx()? }
            }
            3 => {
                let a = self.bx()?;
                Expr::And(a, self.bx()?)
            }
            4 => {
                let a = self.bx()?;
                Expr::Or(a, self.bx()?)
            }
            5 => Expr::Not(self.bx()?),
            6 => {
                let name = self.string()?;
                let n = self.count()?;
                Expr::Function { name, args: (0..n).map(|_| self.expr()).collect::<R<_>>()? }
            }
            7 => {
                let op = if self.u8()? == 0 { ArithOp::Add } else { ArithOp::Sub };
                let left = self.bx()?;
                Expr::Arithmetic { left, op, right: self.bx()? }
            }
            8 => {
                let operand = self.bx()?;
                let low = self.bx()?;
                Expr::Between { operand, low, high: self.bx()? }
            }
            9 => {
                let operand = self.bx()?;
                let n = self.count()?;
                Expr::In { operand, list: (0..n).map(|_| self.expr()).collect::<R<_>>()? }
            }
            _ => return Err(DecodeError("expr tag")),
        })
    }
    pub fn opt_expr(&mut self) -> R<Option<Expr>> {
        Ok(if self.bool()? { Some(self.expr()?) } else { None })
    }
    pub fn actions(&mut self) -> R<Vec<UpdateAction>> {
        let n = self.count()?;
        (0..n)
            .map(|_| {
                Ok(match self.u8()? {
                    0 => {
                        let path = self.path()?;
                        UpdateAction::Set { path, value: self.expr()? }
                    }
                    1 => UpdateAction::Remove { path: self.path()? },
                    2 => {
                        let path = self.path()?;
                        UpdateAction::Add { path, value: self.expr()? }
                    }
                    3 => {
                        let path = self.path()?;
                        UpdateAction::Delete { path, value: self.expr()? }
                    }
                    _ => return Err(DecodeError("action tag")),
                })
            })
            .collect()
    }
    pub fn maps(&mut self) -> R<ExpressionMaps> {
        let n = self.count()?;
        let mut names = HashMap::with_capacity(n);
        for _ in 0..n {
            let k = self.string()?;
            names.insert(k, self.string()?);
        }
        let n = self.count()?;
        let mut values = HashMap::with_capacity(n);
        for _ in 0..n {
            let k = self.string()?;
            values.insert(k, self.av()?);
        }
        let flags = self.u8()?;
        let mut m = ExpressionMaps::new(names, values);
        m.legacy_attribute_updates = flags & 1 != 0;
        m.finished_item_sizing = flags & 2 != 0;
        Ok(m)
    }
}

// ---------- schema carried by every write ----------

/// Attribute type tag: 0 S, 1 N, 2 B.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttrDef {
    pub name: String,
    pub ty: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proj {
    All,
    KeysOnly,
    Include(Vec<String>),
    /// A vector index (`crates/storage-valkey/src/engine/vector.rs`): the
    /// entry is [`vector_entry`]: the vector attribute `attr` packed as f32,
    /// then the item without it, projected to all attributes (`all`) or to
    /// the keys plus `keep`. Items without `attr` get no entry.
    Vector { attr: String, all: bool, keep: Vec<String> },
}

/// First byte of a vector index entry.
pub const VEC_ENTRY: u8 = 0x56;

/// A vector index entry: `VEC_ENTRY`, varint n, n f32 little-endian, then
/// the encoded item ([`encode_item`]).
pub fn vector_entry(comps: &[f32], rest: &Item) -> Vec<u8> {
    let item = encode_item(rest);
    let mut out = Vec::with_capacity(item.len() + comps.len() * 4 + 6);
    out.push(VEC_ENTRY);
    put_varint(&mut out, comps.len() as u64);
    for c in comps {
        out.extend_from_slice(&c.to_le_bytes());
    }
    out.extend_from_slice(&item);
    out
}

/// `(packed f32 bytes, encoded item)` of a [`vector_entry`].
pub fn split_vector_entry(b: &[u8]) -> R<(&[u8], &[u8])> {
    if b.first() != Some(&VEC_ENTRY) {
        return Err(DecodeError("vector entry tag"));
    }
    let mut r = Rd::new(&b[1..]);
    let n = r.varint()? as usize;
    let at = 1 + (b.len() - 1 - r.b.len());
    let end = at.checked_add(n.checked_mul(4).ok_or(DecodeError("vector length"))?).filter(|e| *e <= b.len()).ok_or(DecodeError("vector length"))?;
    Ok((&b[at..end], &b[end..]))
}

/// The f32 components of packed little-endian bytes.
pub fn unpack_f32(b: &[u8]) -> Vec<f32> {
    b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}

/// A secondary index as the module sees it.
#[derive(Debug, Clone)]
pub struct IndexDef {
    pub lsi: bool,
    pub name: String,
    /// GSI: the "table id" of its own partitions (`<table_id>.<index_id>`).
    pub space: String,
    pub hash: Vec<String>,
    pub range: Vec<String>,
    pub proj: Proj,
}

/// Everything a write needs to know about its table.
#[derive(Debug, Clone)]
pub struct Schema {
    pub prefix: String,
    pub table_id: String,
    pub hash: Vec<String>,
    pub range: Vec<String>,
    pub attr_defs: Vec<AttrDef>,
    pub indexes: Vec<IndexDef>,
    /// Maintain the scan directory (and GSI partitions) inside the command.
    /// Standalone: true. Cluster: false (the keys live in other slots).
    pub in_command_dirs: bool,
    pub max_item_bytes: u32,
    /// Module-native engine: the write command reads the table state hash
    /// ([`table_state_key`]): it refuses a table without one (deleted), takes
    /// the GSI list from it, keeps the item counters and the TTL expiry index,
    /// and picks the stream shard from it. False for the hybrid layouts.
    pub state: bool,
    /// The table's vector indexes as JSON (`[{n, d, a, s, p}]`: name, dimensions, vector
    /// attribute, search schema, projection), empty when it has none. The module rebuilds
    /// `VectorIndexKeyInfo` from it so UpdateItem validates the new image's vector
    /// (`apply_update_validated`), as the engine does for PutItem.
    pub vector_json: String,
}

pub fn put_index_def(out: &mut Vec<u8>, i: &IndexDef) {
    put_bool(out, i.lsi);
    put_str(out, &i.name);
    put_str(out, &i.space);
    put_strings(out, &i.hash);
    put_strings(out, &i.range);
    match &i.proj {
        Proj::All => out.push(0),
        Proj::KeysOnly => out.push(1),
        Proj::Include(v) => {
            out.push(2);
            put_strings(out, v);
        }
        Proj::Vector { attr, all, keep } => {
            out.push(3);
            put_str(out, attr);
            put_bool(out, *all);
            put_strings(out, keep);
        }
    }
}

/// Valkey key of a table's GSI registry: the GSIs added by UpdateTable,
/// written by `DDB.BACKFILL` in the same command that builds them.
pub fn index_registry_key(prefix: &str, table_id: &str) -> Vec<u8> {
    keys::KeyCodec::new(prefix).table_key("x", table_id)
}

pub fn put_schema(out: &mut Vec<u8>, s: &Schema) {
    put_str(out, &s.prefix);
    put_str(out, &s.table_id);
    put_strings(out, &s.hash);
    put_strings(out, &s.range);
    put_varint(out, s.attr_defs.len() as u64);
    for a in &s.attr_defs {
        put_str(out, &a.name);
        out.push(a.ty);
    }
    put_varint(out, s.indexes.len() as u64);
    for i in &s.indexes {
        put_index_def(out, i);
    }
    put_bool(out, s.in_command_dirs);
    put_varint(out, u64::from(s.max_item_bytes));
    put_bool(out, s.state);
    put_str(out, &s.vector_json);
}

impl Rd<'_> {
    pub fn index_def(&mut self) -> R<IndexDef> {
        let lsi = self.bool()?;
        let name = self.string()?;
        let space = self.string()?;
        let hash = self.strings()?;
        let range = self.strings()?;
        let proj = match self.u8()? {
            0 => Proj::All,
            1 => Proj::KeysOnly,
            2 => Proj::Include(self.strings()?),
            3 => Proj::Vector { attr: self.string()?, all: self.bool()?, keep: self.strings()? },
            _ => return Err(DecodeError("projection")),
        };
        Ok(IndexDef { lsi, name, space, hash, range, proj })
    }

    pub fn schema(&mut self) -> R<Schema> {
        let prefix = self.string()?;
        let table_id = self.string()?;
        let hash = self.strings()?;
        let range = self.strings()?;
        let n = self.count()?;
        let mut attr_defs = Vec::with_capacity(n);
        for _ in 0..n {
            let name = self.string()?;
            attr_defs.push(AttrDef { name, ty: self.u8()? });
        }
        let n = self.count()?;
        let mut indexes = Vec::with_capacity(n);
        for _ in 0..n {
            indexes.push(self.index_def()?);
        }
        let in_command_dirs = self.bool()?;
        let max_item_bytes = self.varint()? as u32;
        let state = self.bool()?;
        let vector_json = self.string()?;
        Ok(Schema { prefix, table_id, hash, range, attr_defs, indexes, in_command_dirs, max_item_bytes, state, vector_json })
    }
}

// ---------- key encodings, the same on both sides ----------

/// Encoded tuple of the named key attributes of `item`, or `None` if one is
/// missing or not a key type.
pub fn key_tuple(item: &Item, names: &[String]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    for n in names {
        out.extend_from_slice(&keys::encode_key_value(item.get(n)?).ok()?);
    }
    Some(out)
}

/// Scan-directory member of a partition: 8-byte big-endian FNV-1a of the
/// encoded partition key, then the encoded key. Directory order is hash
/// order, so a parallel-scan segment is one contiguous range.
pub fn dir_member(pk_enc: &[u8]) -> Vec<u8> {
    let mut m = keys::fnv1a64(pk_enc).to_be_bytes().to_vec();
    m.extend_from_slice(pk_enc);
    m
}

/// The hash range `[lo, hi)` of `segment` of `total`, as 8-byte prefixes
/// (`hi` = None for the last segment).
pub fn segment_bounds(segment: u64, total: u64) -> (u64, Option<u64>) {
    let span = |s: u64| -> u128 { (u128::from(s) << 64) / u128::from(total) };
    let lo = span(segment) as u64;
    let hi = if segment + 1 >= total { None } else { Some(span(segment + 1) as u64) };
    (lo, hi)
}

pub fn segment_of(pk_enc: &[u8], total: u64) -> u64 {
    ((u128::from(keys::fnv1a64(pk_enc)) * u128::from(total)) >> 64) as u64
}

/// Valkey key of a partition of `space` (a table id, or `<table_id>.<index_id>` for a GSI).
pub fn partition_key(prefix: &str, space: &str, pk_enc: &[u8]) -> Vec<u8> {
    if table_slot() {
        let (t, rest) = split_space(space);
        let mut k = format!("{prefix}:p:{{{t}}}{rest}:").into_bytes();
        k.extend_from_slice(pk_enc);
        return k;
    }
    keys::KeyCodec::new(prefix).partition_key("p", space, pk_enc)
}

// ---------- cluster layout: one slot per table ----------

static TABLE_SLOT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Cluster layout (module-native engine): every key of a table (partitions,
/// GSI partitions, directories, expiry index, GSI registry, stream logs and
/// their directory, the table state hash, the stream epoch) carries the hash
/// tag `{<table_id>}`, so the whole table is one slot and every write is one
/// atomic command, as in standalone. Off (the default) keeps the standalone
/// keys unchanged. The module sets it from the server's cluster flag at load;
/// the client from its `cluster` setting, and checks they agree (`DDB.HELLO`).
pub fn set_table_slot(on: bool) {
    TABLE_SLOT.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn table_slot() -> bool {
    TABLE_SLOT.load(std::sync::atomic::Ordering::Relaxed)
}

/// `(table id, rest)` of a space: `<table_id>` or `<table_id>.<index_id>`.
pub fn split_space(space: &str) -> (&str, &str) {
    match space.find('.') {
        Some(i) => space.split_at(i),
        None => (space, ""),
    }
}

/// The table id inside a stream shard id (`shardId-<table_id>-<digits>`,
/// `extenddb_storage::stream_lineage::shard_id`).
pub fn shard_table(shard_id: &str) -> &str {
    let s = shard_id.strip_prefix("shardId-").unwrap_or(shard_id);
    s.rsplit_once('-').map_or(s, |(t, _)| t)
}

/// The registry of a table's stream shard logs (retention trimming).
/// Standalone: one for every table (`<prefix>:d:{__streams}`); cluster
/// layout: one per table, in the table's slot.
pub fn streams_dir_key(prefix: &str, table_id: &str) -> Vec<u8> {
    if table_slot() {
        return format!("{prefix}:d:{{{table_id}}}:__streams").into_bytes();
    }
    keys::KeyCodec::new(prefix).table_key("d", "__streams")
}

/// The replication epoch and catalog version counter keys. Standalone:
/// `xvddb:epoch`, `xvddb:seq`. Cluster layout: one pair per hash tag
/// (`xvddb:{<tag>}:epoch`), so a command only touches keys of its own slot.
pub fn epoch_keys(tag: Option<&str>) -> (Vec<u8>, Vec<u8>) {
    match tag.filter(|_| table_slot()) {
        Some(t) => (format!("xvddb:{{{t}}}:epoch").into_bytes(), format!("xvddb:{{{t}}}:seq").into_bytes()),
        None => (b"xvddb:epoch".to_vec(), b"xvddb:seq".to_vec()),
    }
}

/// Cluster layout: the restore job's fence (`st`, `gen`) and progress, mirrored into the
/// target table's slot so `DDB.BULKLOAD` checks it in the same command as its writes (the job
/// record itself, `bk:rj:<table_id>`, is in the catalog slot).
pub fn restore_shadow_key(prefix: &str, table_id: &str) -> Vec<u8> {
    format!("{prefix}:j:{{{table_id}}}").into_bytes()
}

/// The hash tag of a key (Valkey's rule: the bytes between the first `{` and
/// the next `}`, when not empty).
pub fn key_tag(key: &[u8]) -> Option<&[u8]> {
    let o = key.iter().position(|&b| b == b'{')?;
    let c = key[o + 1..].iter().position(|&b| b == b'}')?;
    (c > 0).then(|| &key[o + 1..o + 1 + c])
}

/// Valkey key of the scan directory of `space`.
pub fn dir_key(prefix: &str, space: &str) -> Vec<u8> {
    if table_slot() && space != "__streams" {
        let (t, rest) = split_space(space);
        return format!("{prefix}:d:{{{t}}}{rest}").into_bytes();
    }
    keys::KeyCodec::new(prefix).table_key("d", space)
}

// ---------- module-native engine keys and helpers ----------

/// The table state hash (catalog slot, so `DDB.CX` writes it atomically with
/// the table record). Fields: `n` item count, `b` size bytes (both kept by the
/// write commands), `ttl` the TTL attribute while TTL is enabled, `sv` the
/// open stream's view type digit (0 KEYS_ONLY, 1 NEW_IMAGE, 2 OLD_IMAGE,
/// 3 NEW_AND_OLD_IMAGES) and `sh` its shard ids joined by `,`, and one
/// `g:<index name>` per GSI (the encoded [`IndexDef`]).
/// Cluster layout: `<prefix>:t:{<table_id>}`, in the table's slot; the
/// catalog writes it in a second command (`crates/storage-valkey/src/cat.rs`).
pub fn table_state_key(prefix: &str, table_id: &str) -> Vec<u8> {
    if table_slot() {
        return format!("{prefix}:t:{{{table_id}}}").into_bytes();
    }
    format!("{prefix}:c:{{c}}:tst:{table_id}").into_bytes()
}

/// The table id of a [`table_state_key`].
pub fn state_key_table(key: &[u8]) -> &str {
    let k = std::str::from_utf8(key).unwrap_or("");
    if let Some((_, t)) = k.rsplit_once(":tst:") {
        return t;
    }
    key_tag(key).and_then(|t| std::str::from_utf8(t).ok()).unwrap_or("")
}

/// The TTL expiry index of a table: a sorted set, score = the item's TTL
/// attribute (epoch seconds), member = [`ttl_member`].
pub fn ttl_key(prefix: &str, table_id: &str) -> Vec<u8> {
    keys::KeyCodec::new(prefix).table_key("e", table_id)
}

/// The record log of a stream shard.
pub fn log_key(prefix: &str, shard_id: &str) -> Vec<u8> {
    if table_slot() {
        return format!("{prefix}:s:{{{}}}:{shard_id}", shard_table(shard_id)).into_bytes();
    }
    format!("{prefix}:s:{{{shard_id}}}").into_bytes()
}

/// TTL index member: the encoded partition key (length-prefixed), then the sort key.
pub fn ttl_member(pk_enc: &[u8], sk_enc: &[u8]) -> Vec<u8> {
    let mut m = Vec::with_capacity(pk_enc.len() + sk_enc.len() + 2);
    put_bytes(&mut m, pk_enc);
    m.extend_from_slice(sk_enc);
    m
}

pub fn split_ttl_member(m: &[u8]) -> Option<(&[u8], &[u8])> {
    let mut r = Rd::new(m);
    let pk = r.bytes().ok()?;
    Some((pk, r.b))
}

/// CRC-32 (IEEE), the hash storage-sqlite's `assign_shard` uses.
pub fn crc32(b: &[u8]) -> u32 {
    let mut c = !0u32;
    for &x in b {
        c ^= u32::from(x);
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
        }
    }
    !c
}

/// The partition key as `assign_shard` takes it: S and N as written, B as hex.
pub fn pk_string(v: Option<&AttributeValue>) -> String {
    match v {
        Some(AttributeValue::S(s)) => s.clone(),
        Some(AttributeValue::N(n)) => n.clone(),
        Some(AttributeValue::B(b)) => b.iter().map(|x| format!("{x:02x}")).collect(),
        _ => String::new(),
    }
}

/// Width of the module-native sequence numbers: 20 digits of replication
/// epoch, then 20 digits of the shard's own counter (a whole u64 each).
pub const SEQ_WIDTH: usize = 40;

/// A stream sequence number: epoch 0 (hybrid layouts) keeps the 21-digit form.
pub fn format_seq(v: u128) -> String {
    let (hi, lo) = ((v >> 64) as u64, v as u64);
    if hi == 0 { format!("{lo:021}") } else { format!("{hi:020}{lo:020}") }
}

/// Parse either form: 40 digits split into epoch and counter; up to 21
/// digits a plain counter (the hybrid form, epoch 0); anything between is
/// left-padded to 40.
pub fn parse_seq(s: &str) -> Option<u128> {
    if s.is_empty() || s.len() > SEQ_WIDTH || !s.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if s.len() <= 21 {
        return s.parse::<u64>().ok().map(u128::from);
    }
    let p = format!("{s:0>40}");
    let hi: u64 = p[..20].parse().ok()?;
    let lo: u64 = p[20..].parse().ok()?;
    Some((u128::from(hi) << 64) | u128::from(lo))
}

pub fn put_u128(out: &mut Vec<u8>, v: u128) {
    put_varint(out, (v >> 64) as u64);
    put_varint(out, v as u64);
}

impl Rd<'_> {
    pub fn u128(&mut self) -> R<u128> {
        let hi = self.varint()?;
        Ok((u128::from(hi) << 64) | u128::from(self.varint()?))
    }
}

// ---------- query/scan bounds ----------

/// One end of a sort-key range over encoded entry keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bound {
    Unbounded,
    Incl(Vec<u8>),
    Excl(Vec<u8>),
}

pub fn put_bound(out: &mut Vec<u8>, b: &Bound) {
    match b {
        Bound::Unbounded => out.push(0),
        Bound::Incl(v) => {
            out.push(1);
            put_bytes(out, v);
        }
        Bound::Excl(v) => {
            out.push(2);
            put_bytes(out, v);
        }
    }
}
impl Rd<'_> {
    pub fn bound(&mut self) -> R<Bound> {
        Ok(match self.u8()? {
            0 => Bound::Unbounded,
            1 => Bound::Incl(self.bytes()?.to_vec()),
            2 => Bound::Excl(self.bytes()?.to_vec()),
            _ => return Err(DecodeError("bound")),
        })
    }
}

/// Smallest byte string greater than every string starting with `p`
/// (None: no such string, i.e. `p` is all 0xFF).
pub fn prefix_successor(p: &[u8]) -> Option<Vec<u8>> {
    let mut v = p.to_vec();
    while let Some(last) = v.pop() {
        if last < 0xFF {
            v.push(last + 1);
            return Some(v);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use extenddb_core::expression::{parse_update, tokenize};

    #[test]
    fn item_round_trip() {
        let mut m = BTreeMap::new();
        m.insert("x".to_owned(), AttributeValue::L(vec![AttributeValue::Null, AttributeValue::Bool(true)]));
        let mut it = Item::new();
        it.insert("pk".into(), AttributeValue::S("a\0b".into()));
        it.insert("n".into(), AttributeValue::N("-1.5e3".into()));
        it.insert("b".into(), AttributeValue::B(vec![0, 255]));
        it.insert("ss".into(), AttributeValue::SS(["a".to_owned(), "b".to_owned()].into()));
        it.insert("ns".into(), AttributeValue::NS(["1".to_owned()].into()));
        it.insert("bs".into(), AttributeValue::BS([vec![1u8]].into()));
        it.insert("m".into(), AttributeValue::M(m));
        it.insert("f".into(), AttributeValue::Bool(false));
        assert_eq!(decode_item(&encode_item(&it)).unwrap(), it);
    }

    #[test]
    fn actions_round_trip() {
        let a = parse_update(&tokenize("SET a = if_not_exists(a, :z) + :one, b[2].c = list_append(b, :l) REMOVE d ADD cnt :one DELETE s :s").unwrap()).unwrap();
        let mut out = Vec::new();
        put_actions(&mut out, &a);
        assert_eq!(Rd::new(&out).actions().unwrap(), a);
    }

    #[test]
    fn seq_and_crc() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        for v in [0u128, 1, 999, (1u128 << 64) | 7, (5u128 << 64) | u128::from(u64::MAX)] {
            assert_eq!(parse_seq(&format_seq(v)), Some(v), "{v}");
        }
        assert_eq!(format_seq((1u128 << 64) | 2).len(), SEQ_WIDTH);
        assert_eq!(format_seq(5), "000000000000000000005");
        assert!(format_seq(2u128 << 64) > format_seq((1u128 << 64) | u128::from(u64::MAX)));
        assert_eq!(parse_seq("x"), None);
    }

    #[test]
    fn segments_cover() {
        for total in [1u64, 2, 3, 7, 1000] {
            let mut prev_hi = Some(0u64);
            for s in 0..total {
                let (lo, hi) = segment_bounds(s, total);
                assert_eq!(Some(lo), prev_hi);
                prev_hi = hi;
            }
            assert_eq!(prev_hi, None);
            for k in [b"a".as_slice(), b"zz", b""] {
                let s = segment_of(k, total);
                let (lo, hi) = segment_bounds(s, total);
                let h = keys::fnv1a64(k);
                assert!(h >= lo && hi.is_none_or(|hi| h < hi), "{total} {s}");
            }
        }
    }

    #[test]
    fn vector_entry_round_trips_and_rejects_a_short_blob() {
        let mut rest = Item::new();
        rest.insert("pk".into(), AttributeValue::S("a".into()));
        let comps = [1.5f32, -0.0, f32::MAX];
        let e = vector_entry(&comps, &rest);
        let (vb, ib) = split_vector_entry(&e).unwrap();
        assert_eq!(unpack_f32(vb), comps.to_vec());
        assert_eq!(decode_item(ib).unwrap(), rest);
        assert!(split_vector_entry(&e[..6]).is_err());
        let d = IndexDef { lsi: false, name: "v".into(), space: "t.i".into(), hash: vec![], range: vec![], proj: Proj::Vector { attr: "emb".into(), all: false, keep: vec!["c".into()] } };
        let mut b = Vec::new();
        put_index_def(&mut b, &d);
        assert_eq!(Rd::new(&b).index_def().unwrap().proj, d.proj);
    }
}
