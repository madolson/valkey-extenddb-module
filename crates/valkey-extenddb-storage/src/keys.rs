// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Key encodings shared by every layout.
//!
//! * [`encode_s`], [`encode_b`], [`encode_n`]: order-preserving, prefix-free
//!   byte encodings of DynamoDB key values (RFC-0003 1.3, 1.4, 7.4). Comparing
//!   two encodings with `memcmp` (what Valkey does for sorted-set members at
//!   equal score, PATHHash paths, and `ZRANGEBYLEX`) gives DynamoDB's order:
//!   S and B by unsigned bytes, N by numeric value.
//! * [`begins_with_prefix`]: the byte prefix that every encoding of an S or B
//!   value starting with a given prefix shares, so `begins_with` is a prefix scan.
//! * [`tuple`]: concatenation of prefix-free parts. Injective, and ordered
//!   part by part, so it is safe for composite keys.
//! * [`KeyCodec`]: collision-free Valkey key names for items (RFC-0003 1.2).
//!
//! S and B: every 0x00 byte becomes 0x00 0xFF, then a 0x00 0x00 terminator
//! (a single 0x00 would make enc("") a prefix of enc("\0")). N:
//! a sign byte (0x01 negative, 0x02 zero, 0x03 positive), then for nonzero
//! values the decimal exponent and the significant digits of the normalized
//! mantissa 0.d1d2..dn x 10^E; negatives store the complements and end with
//! 0xFF so larger magnitudes sort first.

use extenddb_core::types::AttributeValue;

/// DynamoDB numbers carry at most 38 significant digits.
pub const MAX_DIGITS: usize = 38;
/// Smallest and largest exponent E of 0.d1..dn x 10^E: 1E-130 is 0.1E-129,
/// and 9.99..E+125 is 0.999..E+126.
pub const MIN_EXP: i32 = -129;
pub const MAX_EXP: i32 = 126;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyError {
    NotAKeyType,
    BadNumber(String),
    TooManyDigits,
    ExponentOutOfRange,
}

impl std::fmt::Display for KeyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAKeyType => write!(f, "key attributes must be S, N or B"),
            Self::BadNumber(s) => write!(f, "not a number: {s:?}"),
            Self::TooManyDigits => write!(f, "number has more than {MAX_DIGITS} significant digits"),
            Self::ExponentOutOfRange => write!(f, "number magnitude outside 1E-130 .. 9.99E+125"),
        }
    }
}
impl std::error::Error for KeyError {}

fn escape_into(out: &mut Vec<u8>, bytes: &[u8]) {
    for &b in bytes {
        out.push(b);
        if b == 0 {
            out.push(0xFF);
        }
    }
}

/// S: UTF-8 bytes, escaped and terminated by 0x00 0x00.
pub fn encode_s(s: &str) -> Vec<u8> {
    encode_b(s.as_bytes())
}

/// B: raw bytes, escaped and terminated. Unsigned byte order.
pub fn encode_b(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len() + 2);
    escape_into(&mut out, b);
    out.extend_from_slice(&[0, 0]);
    out
}

/// The prefix shared by `encode_b(x)` for every `x` that starts with `p`.
pub fn begins_with_prefix(p: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(p.len() + 1);
    escape_into(&mut out, p);
    out
}

/// Decode an S or B encoding; returns the value and the bytes consumed.
pub fn decode_b(enc: &[u8]) -> Option<(Vec<u8>, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < enc.len() {
        match enc[i] {
            0 if enc.get(i + 1) == Some(&0xFF) => {
                out.push(0);
                i += 2;
            }
            0 if enc.get(i + 1) == Some(&0) => return Some((out, i + 2)),
            0 => return None,
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    None
}

/// Parse a DynamoDB number into (negative, digits without leading/trailing
/// zeros, E) with value = 0.digits x 10^E. Zero returns empty digits.
pub fn normalize_n(s: &str) -> Result<(bool, Vec<u8>, i32), KeyError> {
    let bad = || KeyError::BadNumber(s.to_owned());
    let t = s.trim();
    let (neg, rest) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let (mant, exp) = match rest.find(['e', 'E']) {
        Some(i) => (&rest[..i], rest[i + 1..].parse::<i32>().map_err(|_| bad())?),
        None => (rest, 0),
    };
    let (int, frac) = match mant.find('.') {
        Some(i) => (&mant[..i], &mant[i + 1..]),
        None => (mant, ""),
    };
    if (int.is_empty() && frac.is_empty())
        || !int.bytes().all(|c| c.is_ascii_digit())
        || !frac.bytes().all(|c| c.is_ascii_digit())
    {
        return Err(bad());
    }
    let all: Vec<u8> = int.bytes().chain(frac.bytes()).map(|c| c - b'0').collect();
    let Some(first) = all.iter().position(|&d| d != 0) else {
        return Ok((false, Vec::new(), 0));
    };
    let last = all.iter().rposition(|&d| d != 0).unwrap();
    let digits = all[first..=last].to_vec();
    // value = 0.all x 10^(int.len()) x 10^exp; dropping `first` leading zeros
    // moves the point left by `first`.
    let e = (int.len() as i64) - (first as i64) + i64::from(exp);
    if digits.len() > MAX_DIGITS {
        return Err(KeyError::TooManyDigits);
    }
    if e < i64::from(MIN_EXP) || e > i64::from(MAX_EXP) {
        return Err(KeyError::ExponentOutOfRange);
    }
    Ok((neg, digits, e as i32))
}

/// N: order-preserving, prefix-free encoding of a DynamoDB number.
pub fn encode_n(s: &str) -> Result<Vec<u8>, KeyError> {
    let (neg, digits, e) = normalize_n(s)?;
    if digits.is_empty() {
        return Ok(vec![0x02]);
    }
    let eb = (e - MIN_EXP) as u8; // 0..=255
    let mut out = Vec::with_capacity(digits.len() + 3);
    if neg {
        out.push(0x01);
        out.push(255 - eb);
        out.extend(digits.iter().map(|d| 10 - d)); // 1..=10, reversed
        out.push(0xFF);
    } else {
        out.push(0x03);
        out.push(eb);
        out.extend(digits.iter().map(|d| d + 1)); // 1..=10
        out.push(0x00);
    }
    Ok(out)
}

/// Decode an N encoding to a canonical DynamoDB number string; returns the
/// string and the bytes consumed.
pub fn decode_n(enc: &[u8]) -> Option<(String, usize)> {
    let (neg, rest) = match enc.first()? {
        0x02 => return Some(("0".into(), 1)),
        0x01 => (true, &enc[1..]),
        0x03 => (false, &enc[1..]),
        _ => return None,
    };
    let eb = *rest.first()?;
    let e = i32::from(if neg { 255 - eb } else { eb }) + MIN_EXP;
    let term = if neg { 0xFF } else { 0x00 };
    let end = rest[1..].iter().position(|&b| b == term)?;
    let digits: Vec<u8> = rest[1..1 + end].iter().map(|&b| if neg { 10 - b } else { b - 1 }).collect();
    let ds: String = digits.iter().map(|d| char::from(b'0' + d)).collect();
    let n = ds.len() as i32;
    let body = if e <= 0 {
        format!("0.{}{}", "0".repeat((-e) as usize), ds)
    } else if e >= n {
        format!("{}{}", ds, "0".repeat((e - n) as usize))
    } else {
        format!("{}.{}", &ds[..e as usize], &ds[e as usize..])
    };
    Some((if neg { format!("-{body}") } else { body }, 1 + 1 + end + 1))
}

/// Order-preserving encoding of one key attribute value.
pub fn encode_key_value(v: &AttributeValue) -> Result<Vec<u8>, KeyError> {
    match v {
        AttributeValue::S(s) => Ok(encode_s(s)),
        AttributeValue::N(n) => encode_n(n),
        AttributeValue::B(b) => Ok(encode_b(b)),
        _ => Err(KeyError::NotAKeyType),
    }
}

/// Concatenate prefix-free encodings. Injective and part-wise ordered.
pub fn tuple(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

/// FNV-1a 64: stable across processes and versions (std's hasher is not).
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Valkey key names. Layout of an item key:
///
/// `<prefix> ":" "{" <table_id> ":" <hex fnv1a64(enc pk)> "}" ":" enc(pk) [enc(sk)]`
///
/// The braces are a cluster hash tag, so every item of one partition key maps
/// to one slot (layouts that need a partition's items together rely on it).
/// Identity comes from `table_id` (a UUID from the catalog, no braces or
/// colons) and the prefix-free value encodings, so distinct (table, pk, sk)
/// give distinct keys; the hash only chooses the slot.
#[derive(Debug, Clone)]
pub struct KeyCodec {
    prefix: Vec<u8>,
}

impl KeyCodec {
    pub fn new(prefix: &str) -> Self {
        Self { prefix: prefix.as_bytes().to_vec() }
    }

    /// `{<table_id>:<hash>}` for a partition.
    pub fn hashtag(&self, table_id: &str, pk_enc: &[u8]) -> Vec<u8> {
        format!("{{{table_id}:{:016x}}}", fnv1a64(pk_enc)).into_bytes()
    }

    /// `<prefix>:<kind>:` + `{<table_id>}`: per-table keys (metadata, a whole-table index).
    pub fn table_key(&self, kind: &str, table_id: &str) -> Vec<u8> {
        let mut k = self.prefix.clone();
        k.extend_from_slice(format!(":{kind}:{{{table_id}}}").as_bytes());
        k
    }

    /// The key holding one partition (layouts that keep a partition in one key).
    pub fn partition_key(&self, kind: &str, table_id: &str, pk_enc: &[u8]) -> Vec<u8> {
        let mut k = self.prefix.clone();
        k.extend_from_slice(format!(":{kind}:").as_bytes());
        k.extend_from_slice(&self.hashtag(table_id, pk_enc));
        k.push(b':');
        k.extend_from_slice(pk_enc);
        k
    }

    /// The key holding one item.
    pub fn item_key(&self, table_id: &str, pk_enc: &[u8], sk_enc: Option<&[u8]>) -> Vec<u8> {
        let mut k = self.partition_key("i", table_id, pk_enc);
        if let Some(sk) = sk_enc {
            k.extend_from_slice(sk);
        }
        k
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bigdecimal::BigDecimal;
    use proptest::prelude::*;
    use std::cmp::Ordering;
    use std::str::FromStr;

    fn n(s: &str) -> Vec<u8> {
        encode_n(s).unwrap_or_else(|e| panic!("{s}: {e}"))
    }

    #[test]
    fn number_edges() {
        assert_eq!(n("0"), n("-0"));
        assert_eq!(n("0.000"), n("0e10"));
        assert_eq!(n("1"), n("1.000"));
        assert_eq!(n("1"), n("0.1e1"));
        assert_eq!(n("100"), n("1E2"));
        // Range limits: 1E-130 and 9.9999999999999999999999999999999999999E+125.
        n("1E-130");
        n("-1E-130");
        n("9.9999999999999999999999999999999999999E+125");
        n("-9.9999999999999999999999999999999999999E+125");
        assert_eq!(encode_n("1E-131"), Err(KeyError::ExponentOutOfRange));
        assert_eq!(encode_n("1E+126"), Err(KeyError::ExponentOutOfRange));
        // 38 significant digits pass, 39 fail; leading/trailing zeros do not count.
        n("12345678901234567890123456789012345678");
        n("0.0012345678901234567890123456789012345678000");
        assert_eq!(encode_n("123456789012345678901234567890123456789"), Err(KeyError::TooManyDigits));
        assert!(encode_n("1.2.3").is_err());
        assert!(encode_n("").is_err());
        assert!(encode_n("-").is_err());
        assert!(encode_n("abc").is_err());
        let order = ["-1E+125", "-100", "-10", "-1.5", "-1", "-0.5", "-1E-130", "0", "1E-130", "0.5", "1", "1.5", "10", "100", "9.9E+125"];
        for w in order.windows(2) {
            assert!(n(w[0]) < n(w[1]), "{} < {}", w[0], w[1]);
        }
    }

    #[test]
    fn string_and_binary_edges() {
        assert!(encode_s("") < encode_s("\0"));
        assert!(encode_s("a") < encode_s("a\0"));
        assert!(encode_s("a\0") < encode_s("a\u{1}"));
        assert!(encode_b(&[0x7f]) < encode_b(&[0x80])); // unsigned, not signed
        assert!(encode_b(&[0xff]) > encode_b(&[0x00, 0xff]));
        assert_eq!(decode_b(&encode_b(&[0, 0xff, 0, 1])).unwrap().0, vec![0, 0xff, 0, 1]);
    }

    fn number_string() -> impl Strategy<Value = String> {
        // digits 1..=38 significant, exponent chosen so the value is in range,
        // then written in one of several textual forms.
        (any::<bool>(), proptest::collection::vec(0u8..10, 1..=38), -129i32..=126, 0u8..4).prop_map(
            |(neg, mut d, e, form)| {
                if d[0] == 0 {
                    d[0] = 1;
                }
                let ds: String = d.iter().map(|x| char::from(b'0' + x)).collect();
                let sign = if neg { "-" } else { "" };
                match form {
                    0 => format!("{sign}0.{ds}E{e}"),
                    1 => format!("{sign}{}.{}E{}", &ds[..1], &ds[1..], e - 1).replace(".E", "E"),
                    2 => format!("{sign}0.{ds}00e{e}"),
                    _ => format!("{sign}00{ds}E{}", e - ds.len() as i32),
                }
            },
        )
    }

    fn bd(s: &str) -> BigDecimal {
        BigDecimal::from_str(s).unwrap()
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(4000))]

        #[test]
        fn n_order_matches_numeric(a in number_string(), b in number_string()) {
            let (ea, eb) = (n(&a), n(&b));
            prop_assert_eq!(ea.cmp(&eb), bd(&a).cmp(&bd(&b)), "{} vs {}", a, b);
        }

        #[test]
        fn n_prefix_free(a in number_string(), b in number_string()) {
            let (ea, eb) = (n(&a), n(&b));
            if ea != eb {
                prop_assert!(!eb.starts_with(&ea) && !ea.starts_with(&eb));
            }
        }

        #[test]
        fn n_round_trips(a in number_string()) {
            let e = n(&a);
            let (s, used) = decode_n(&e).unwrap();
            prop_assert_eq!(used, e.len());
            prop_assert_eq!(bd(&s), bd(&a));
            prop_assert_eq!(n(&s), e);
        }

        #[test]
        fn b_order_prefix_free_and_begins_with(a in proptest::collection::vec(any::<u8>(), 0..24),
                                               b in proptest::collection::vec(any::<u8>(), 0..24),
                                               p in proptest::collection::vec(any::<u8>(), 0..6)) {
            let (ea, eb) = (encode_b(&a), encode_b(&b));
            prop_assert_eq!(ea.cmp(&eb), a.cmp(&b));
            if a != b {
                prop_assert!(!eb.starts_with(&ea));
            }
            let pre = begins_with_prefix(&p);
            prop_assert_eq!(ea.starts_with(&pre), a.starts_with(&p));
            prop_assert_eq!(decode_b(&ea).unwrap(), (a.clone(), ea.len()));
        }

        #[test]
        fn s_order_is_utf8_byte_order(a in ".{0,12}", b in ".{0,12}") {
            prop_assert_eq!(encode_s(&a).cmp(&encode_s(&b)), a.as_bytes().cmp(b.as_bytes()));
        }

        #[test]
        fn tuples_are_injective_and_ordered(a1 in ".{0,6}", a2 in number_string(), b1 in ".{0,6}", b2 in number_string()) {
            let ta = tuple(&[&encode_s(&a1), &n(&a2)]);
            let tb = tuple(&[&encode_s(&b1), &n(&b2)]);
            let want = a1.as_bytes().cmp(b1.as_bytes()).then(bd(&a2).cmp(&bd(&b2)));
            prop_assert_eq!(ta.cmp(&tb), want);
            prop_assert_eq!(ta == tb, want == Ordering::Equal);
        }

        #[test]
        fn item_keys_are_collision_free(t1 in "[a-f0-9-]{8}", t2 in "[a-f0-9-]{8}",
                                        p1 in ".{0,8}", p2 in ".{0,8}",
                                        s1 in proptest::option::of(".{0,8}"), s2 in proptest::option::of(".{0,8}")) {
            let c = KeyCodec::new("xv");
            let k = |t: &str, p: &str, s: &Option<String>| {
                let ps = encode_s(p);
                let ss = s.as_deref().map(encode_s);
                c.item_key(t, &ps, ss.as_deref())
            };
            // Within one table the schema fixes whether a sort key exists.
            if s1.is_some() == s2.is_some() {
                let same = t1 == t2 && p1 == p2 && s1 == s2;
                prop_assert_eq!(k(&t1, &p1, &s1) == k(&t2, &p2, &s2), same);
            }
        }
    }

    #[test]
    fn string_tuples_keep_their_boundaries() {
        // With a single 0x00 terminator, ("a", "\u{ff}"-led) and ("a\0", ..)
        // would share bytes: enc("a") = 61 00 and enc("a\0") = 61 00 FF 00.
        let t = |a: &[u8], b: &[u8]| tuple(&[&encode_b(a), &encode_b(b)]);
        assert_ne!(t(b"a", &[0xff, b'b']), t(&[b'a', 0], b"b"));
        assert_ne!(t(b"", &[0xff]), t(&[0], b""));
        assert!(!encode_b(&[0]).starts_with(&encode_b(&[])));
    }

    #[test]
    fn s_and_n_keys_do_not_collide_across_types() {
        // "1" as S and 1 as N encode differently; tables fix key types, but the
        // encodings are distinct anyway.
        assert_ne!(encode_s("1"), n("1"));
    }
}
