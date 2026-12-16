// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! The ordered entry map inside a module partition (here so it is testable
//! outside valkey-server; the module allocator aborts in a plain test binary).

use std::collections::BTreeMap;
use std::ops::Bound as SB;

/// An ordered map from entry key to value. Up to `SMALL_MAX` entries it is a
/// sorted Vec sized exactly (a one-item partition costs one 48-byte slot);
/// beyond that a BTreeMap. A BTreeMap leaf allocates 11 slots (about 640 bytes
/// in jemalloc's size classes) even for one entry, which doubled the per-item
/// footprint of hash-only tables in the first smoke run.
#[derive(Debug)]
pub enum Entries {
    Small(Vec<(Vec<u8>, Vec<u8>)>),
    Big(BTreeMap<Vec<u8>, Vec<u8>>),
}

const SMALL_MAX: usize = 64;

impl Default for Entries {
    fn default() -> Self {
        Self::Small(Vec::new())
    }
}

type EntryIter<'a> = Box<dyn DoubleEndedIterator<Item = (&'a Vec<u8>, &'a Vec<u8>)> + 'a>;

impl Entries {
    pub fn len(&self) -> usize {
        match self {
            Self::Small(v) => v.len(),
            Self::Big(m) => m.len(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn get(&self, k: &[u8]) -> Option<&Vec<u8>> {
        match self {
            Self::Small(v) => v.binary_search_by(|(x, _)| x.as_slice().cmp(k)).ok().map(|i| &v[i].1),
            Self::Big(m) => m.get(k),
        }
    }
    pub fn insert(&mut self, k: Vec<u8>, val: Vec<u8>) {
        match self {
            Self::Small(v) => match v.binary_search_by(|(x, _)| x.as_slice().cmp(&k)) {
                Ok(i) => v[i].1 = val,
                Err(i) => {
                    if v.len() >= SMALL_MAX {
                        let mut m: BTreeMap<Vec<u8>, Vec<u8>> = std::mem::take(v).into_iter().collect();
                        m.insert(k, val);
                        *self = Self::Big(m);
                        return;
                    }
                    if v.len() == v.capacity() {
                        v.reserve_exact(if v.len() < 4 { 1 } else { v.len() / 2 });
                    }
                    v.insert(i, (k, val));
                }
            },
            Self::Big(m) => {
                m.insert(k, val);
            }
        }
    }
    pub fn remove(&mut self, k: &[u8]) -> Option<Vec<u8>> {
        match self {
            Self::Small(v) => v.binary_search_by(|(x, _)| x.as_slice().cmp(k)).ok().map(|i| v.remove(i).1),
            Self::Big(m) => m.remove(k),
        }
    }
    pub fn iter(&self) -> EntryIter<'_> {
        match self {
            Self::Small(v) => Box::new(v.iter().map(|(k, v)| (k, v))),
            Self::Big(m) => Box::new(m.iter()),
        }
    }
    /// Entries within `(lo, hi)`; the caller guarantees lo <= hi.
    pub fn range<'a>(&'a self, (lo, hi): (SB<&[u8]>, SB<&[u8]>)) -> EntryIter<'a> {
        match self {
            Self::Small(v) => {
                let a = match lo {
                    SB::Unbounded => 0,
                    SB::Included(l) => v.partition_point(|(x, _)| x.as_slice() < l),
                    SB::Excluded(l) => v.partition_point(|(x, _)| x.as_slice() <= l),
                };
                let b = match hi {
                    SB::Unbounded => v.len(),
                    SB::Included(h) => v.partition_point(|(x, _)| x.as_slice() <= h),
                    SB::Excluded(h) => v.partition_point(|(x, _)| x.as_slice() < h),
                };
                Box::new(v[a..b.max(a)].iter().map(|(k, v)| (k, v)))
            }
            Self::Big(m) => Box::new(m.range::<[u8], _>((lo, hi))),
        }
    }
    pub fn heap_bytes(&self) -> usize {
        const SLOT: usize = 48;
        match self {
            Self::Small(v) => v.capacity() * SLOT + v.iter().map(|(k, x)| k.capacity() + x.capacity()).sum::<usize>(),
            Self::Big(m) => m.iter().map(|(k, x)| k.capacity() + x.capacity() + SLOT + 16).sum(),
        }
    }
}

impl FromIterator<(Vec<u8>, Vec<u8>)> for Entries {
    fn from_iter<I: IntoIterator<Item = (Vec<u8>, Vec<u8>)>>(it: I) -> Self {
        let mut v: Vec<(Vec<u8>, Vec<u8>)> = it.into_iter().collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v.dedup_by(|a, b| a.0 == b.0);
        if v.len() > SMALL_MAX {
            Self::Big(v.into_iter().collect())
        } else {
            v.shrink_to_fit();
            Self::Small(v)
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    /// Entries behaves like a BTreeMap across the Small -> Big switch, for
    /// get, insert, remove, and every bound shape of range in both directions.
    #[test]
    fn entries_match_btreemap() {
        let mut seed = 0x1234_5678_9abc_def0u64;
        let mut rnd = |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % n
        };
        for round in 0..200 {
            let mut e = Entries::default();
            let mut m: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::new();
            let ops = 1 + rnd(300);
            for _ in 0..ops {
                let k = vec![rnd(40) as u8, rnd(3) as u8];
                match rnd(3) {
                    0 | 1 => {
                        let v = vec![round as u8; rnd(4) as usize];
                        e.insert(k.clone(), v.clone());
                        m.insert(k.clone(), v);
                    }
                    _ => assert_eq!(e.remove(&k), m.remove(&k)),
                }
                assert_eq!(e.len(), m.len());
                assert_eq!(e.get(&k), m.get(&k));
            }
            let pick = |r: u64, k: &[u8]| -> SB<Vec<u8>> {
                match r {
                    0 => SB::Unbounded,
                    1 => SB::Included(k.to_vec()),
                    _ => SB::Excluded(k.to_vec()),
                }
            };
            for _ in 0..50 {
                let (a, b) = (vec![rnd(40) as u8], vec![rnd(40) as u8]);
                let (a, b) = if a <= b { (a, b) } else { (b, a) };
                let lo = pick(rnd(3), &a);
                let hi = pick(rnd(3), &b);
                if a == b && (matches!(lo, SB::Excluded(_)) || matches!(hi, SB::Excluded(_))) {
                    continue;
                }
                fn as_ref(x: &SB<Vec<u8>>) -> SB<&[u8]> {
                    match x {
                        SB::Unbounded => SB::Unbounded,
                        SB::Included(v) => SB::Included(v.as_slice()),
                        SB::Excluded(v) => SB::Excluded(v.as_slice()),
                    }
                }
                let got: Vec<_> = e.range((as_ref(&lo), as_ref(&hi))).map(|(k, _)| k.clone()).collect();
                let want: Vec<_> = m.range::<[u8], _>((as_ref(&lo), as_ref(&hi))).map(|(k, _)| k.clone()).collect();
                assert_eq!(got, want);
                let got_r: Vec<_> = e.range((as_ref(&lo), as_ref(&hi))).rev().map(|(k, _)| k.clone()).collect();
                assert_eq!(got_r, want.iter().rev().cloned().collect::<Vec<_>>());
            }
            let back: Entries = e.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            assert_eq!(back.iter().map(|(k, v)| (k.clone(), v.clone())).collect::<Vec<_>>(), m.into_iter().collect::<Vec<_>>());
        }
    }
}
