// Copyright 2026 The p256-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `p256` 0.14.0. The choice of cases follows the
//! oracle of k256-rattle, by the same authors.
//!
//! A case is a line `KIND WORD … = WORD …`. Before the `=` are the arguments, and after it is what comes out. A word is a
//! list of bytes in hexadecimal digits, and `-` is an empty one. A flag is `00` or `01`. The kinds are:
//!
//! - `k`: the bytes of a public key, and the key in 33 bytes and in 65. There is nothing if it is none.
//! - `v`: a public key, a hash and a signature, and whether the first can be read, whether the last can be read, and
//!   whether the signature is one
//! - `s`: the bytes of a signature, and those of the one with a low s. There is nothing if it is none.
//!
//! It checks on the way that Wycheproof gives the same answers. For one kind of input the port differs on purpose: the
//! crate also reads 33 bytes that start with 05, which SEC 1 doesn't have. The file says that they are no key, and this
//! program checks that the crate accepts some of them.

use p256::ecdsa::signature::hazmat::PrehashVerifier;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use p256::elliptic_curve::PrimeField;
use p256::elliptic_curve::ops::Reduce;
use p256::elliptic_curve::point::AffineCoordinates;
use p256::elliptic_curve::sec1::ToSec1Point;
use p256::{ProjectivePoint, PublicKey, Scalar, U256};
use sha2::{Digest, Sha256, Sha512};
use std::io::Write;
use wycheproof::{TestResult, ecdsa};

const ORDER: [u8; 32] = [
    0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0xbc, 0xe6, 0xfa, 0xad, 0xa7, 0x17, 0x9e, 0x84, 0xf3, 0xb9, 0xca, 0xc2, 0xfc, 0x63, 0x25, 0x51,
];
const PRIME: [u8; 32] = [
    0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
];

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }
}

impl Random {
    fn word(&mut self) -> [u8; 32] {
        self.bytes(32).try_into().unwrap()
    }

    fn scalar(&mut self) -> Scalar {
        number(&self.word())
    }

    fn hash(&mut self) -> [u8; 32] {
        match self.below(16) {
            0 => [0; 32],
            1 => [255; 32],
            2 => near(&ORDER, self.below(9) as i32 - 4),
            _ => self.word(),
        }
    }
}

struct Cases {
    file: std::io::BufWriter<std::fs::File>,
    count: usize,
    valid: usize,
}

fn word(bytes: &[u8]) -> String {
    if bytes.is_empty() { "-".to_string() } else { bytes.iter().map(|b| format!("{b:02x}")).collect() }
}

impl Cases {
    fn write(&mut self, kind: char, arguments: &[&[u8]], results: &[Vec<u8>]) {
        let left: Vec<String> = arguments.iter().map(|it| word(it)).collect();
        let right: Vec<String> = results.iter().map(|it| word(it)).collect();
        writeln!(self.file, "{kind} {} = {}", left.join(" "), right.join(" ")).unwrap();
        self.count += 1;
    }
}

/// 32 bytes as a number modulo the order
fn number(bytes: &[u8; 32]) -> Scalar {
    <Scalar as Reduce<U256>>::reduce(&U256::from_be_slice(bytes))
}

/// This number with a small one added, modulo 2^256
fn near(bytes: &[u8; 32], by: i32) -> [u8; 32] {
    let mut result = *bytes;
    let mut carry = by;
    for byte in result.iter_mut().rev() {
        let sum = i32::from(*byte) + carry;
        *byte = sum.rem_euclid(256) as u8;
        carry = sum.div_euclid(256);
    }
    result
}

/// Half of the order, rounded down, and numbers near it
fn half_order(by: i32) -> [u8; 32] {
    let mut half = [0; 32];
    let mut bit = 0;
    for (to, from) in half.iter_mut().zip(ORDER) {
        *to = from >> 1 | bit << 7;
        bit = from & 1;
    }
    near(&half, by)
}

fn flag(it: bool) -> Vec<u8> {
    vec![it as u8]
}

fn pair(r: &Scalar, s: &Scalar) -> Vec<u8> {
    [r.to_repr(), s.to_repr()].concat()
}

fn short(point: ProjectivePoint) -> Vec<u8> {
    PublicKey::from_affine(point.to_affine()).unwrap().to_sec1_point(true).as_bytes().to_vec()
}

fn long(point: ProjectivePoint) -> Vec<u8> {
    PublicKey::from_affine(point.to_affine()).unwrap().to_sec1_point(false).as_bytes().to_vec()
}

fn g(k: &Scalar) -> ProjectivePoint {
    ProjectivePoint::GENERATOR * k
}

/// The x of a point, modulo the order
fn r_of(point: ProjectivePoint) -> Scalar {
    number(&point.to_affine().x().into())
}

impl Cases {
    /// Whether the crate accepts it
    fn key(&mut self, bytes: &[u8]) -> bool {
        let key = VerifyingKey::from_sec1_bytes(bytes);
        let accepted = key.is_ok();
        let all = match key {
            Ok(key) if bytes[0] != 5 => {
                vec![key.to_sec1_point(true).as_bytes().to_vec(), key.to_sec1_point(false).as_bytes().to_vec()]
            }
            _ => vec![],
        };
        self.write('k', &[bytes], &all);
        accepted
    }

    /// Whether the crate accepts it
    fn verify(&mut self, public: &[u8], hash: &[u8], signature: &[u8]) -> bool {
        let key = VerifyingKey::from_sec1_bytes(public).ok();
        let read = Signature::from_slice(signature).ok();
        let valid = match (&key, &read) {
            (Some(key), Some(read)) => key.verify_prehash(hash, read).is_ok(),
            _ => false,
        };
        self.write('v', &[public, hash, signature], &[flag(key.is_some()), flag(read.is_some()), flag(valid)]);
        self.valid += valid as usize;
        valid
    }

    fn signature(&mut self, bytes: &[u8]) {
        let all = match Signature::from_slice(bytes) {
            Ok(it) => vec![it.to_bytes().to_vec(), it.normalize_s().to_bytes().to_vec()],
            Err(_) => vec![],
        };
        self.write('s', &[bytes], &all);
    }
}

fn keys(cases: &mut Cases, random: &mut Random) {
    // Every first byte, and every length up to 70
    let good = g(&random.scalar());
    let (whole, half) = (long(good), short(good));
    let mut compact = 0;
    for first in 0..=255 {
        for bytes in [&whole, &half] {
            let mut bytes = bytes.clone();
            bytes[0] = first;
            cases.key(&bytes);
        }
    }
    for length in 0..=70 {
        for first in [0, 2, 3, 4] {
            let mut bytes: Vec<u8> = whole.iter().copied().cycle().take(length).collect();
            if length > 0 {
                bytes[0] = first;
            }
            cases.key(&bytes);
        }
    }
    // Coordinates near 0 and p: some x below 40 are on the curve, and p + x would be the same points.
    for base in [[0; 32], PRIME] {
        for by in -40..=40 {
            let x = near(&base, by);
            for first in [2, 3, 5] {
                let taken = cases.key(&[&[first][..], &x].concat());
                compact += (first == 5 && taken) as usize;
            }
            for y in [[0; 32], near(&PRIME, 1), x] {
                cases.key(&[&[4][..], &x, &y].concat());
            }
            if let Ok(key) = VerifyingKey::from_sec1_bytes(&[&[2][..], &x].concat()) {
                let bytes = key.to_sec1_point(false).as_bytes().to_vec();
                assert!(cases.key(&bytes));
                let large = [&[4][..], &near(&PRIME, by), &bytes[33..]].concat();
                assert!(by < 0 || base == PRIME || !cases.key(&large));
            }
        }
    }
    assert!(compact > 0);
    for _ in 0..1000 {
        let x = random.word();
        for first in [2, 3] {
            cases.key(&[&[first][..], &x].concat());
        }
        let mut bytes = long(g(&random.scalar()));
        assert!(cases.key(&bytes));
        bytes[1 + random.below(64)] ^= 1 << random.below(8);
        cases.key(&bytes);
    }
}

fn signatures(cases: &mut Cases, random: &mut Random) {
    for _ in 0..1000 {
        let (d, hash) = (random.scalar(), random.hash());
        let signing = SigningKey::from_slice(&d.to_repr()).unwrap();
        let (signature, _) = signing.sign_prehash_recoverable(&hash);
        let bytes = signature.to_bytes().to_vec();
        let (r, s) = signature.split_scalars();
        let public = if random.below(2) == 0 { short(g(&d)) } else { long(g(&d)) };
        assert!(cases.verify(&public, &hash, &bytes));
        let other = pair(&r, &-*s);
        assert!(cases.verify(&public, &hash, &other));
        cases.signature(&bytes);
        cases.signature(&other);
        // With one wrong bit in the signature, in the hash and in the key
        let mut wrong = bytes.clone();
        wrong[random.below(64)] ^= 1 << random.below(8);
        assert!(!cases.verify(&public, &hash, &wrong));
        let mut wrong = hash;
        wrong[random.below(32)] ^= 1 << random.below(8);
        cases.verify(&public, &wrong, &bytes);
        let mut wrong = public.clone();
        wrong[random.below(33)] ^= 1;
        cases.verify(&wrong, &hash, &bytes);
    }
    // r and s at the ends of their range, and other lengths
    let (public, hash) = (short(g(&random.scalar())), random.word());
    let edges: Vec<[u8; 32]> = [[0; 32], ORDER, PRIME]
        .iter()
        .flat_map(|base| (-2..=2).map(|by| near(base, by)))
        .chain((-3..=3).map(half_order))
        .collect();
    for r in &edges {
        for s in &edges {
            let bytes = [&r[..], s].concat();
            cases.signature(&bytes);
            cases.verify(&public, &hash, &bytes);
        }
    }
    for length in 0..=130 {
        let bytes: Vec<u8> = (0..length).map(|_| 1 + (random.next() % 100) as u8).collect();
        cases.signature(&bytes);
        cases.verify(&public, &hash, &bytes);
    }
    // Hashes of other lengths: only the first 32 bytes of a longer one count.
    for length in 0..=100 {
        let hash = random.bytes(length);
        let d = random.scalar();
        let mut e = [0; 32];
        if length < 32 {
            e[32 - length..].copy_from_slice(&hash);
        } else {
            e.copy_from_slice(&hash[..32]);
        }
        let k = random.scalar();
        let r = r_of(g(&k));
        let s = (number(&e) + r * d) * k.invert().unwrap();
        assert!(cases.verify(&short(g(&d)), &hash, &pair(&r, &s)));
    }
}

/// Signatures that are chosen so that adding (e / s) G and (r / s) Q takes a special case
fn special(cases: &mut Cases, random: &mut Random) {
    for _ in 0..300 {
        // Two points that are the same: with e = r d, and R = k G for s = 2 r d / k
        let (d, k) = (random.scalar(), random.scalar());
        let public = short(g(&d));
        let r = r_of(g(&k));
        let e = r * d;
        let s = (e + e) * k.invert().unwrap();
        assert!(cases.verify(&public, &e.to_repr(), &pair(&r, &s)));
        // Two points that are opposite: with e = - r d, so that R is infinity
        assert!(!cases.verify(&public, &(-e).to_repr(), &pair(&r, &s)));
        // One of the two is infinity: e = 0, also as the order itself
        let s = r * d * k.invert().unwrap();
        assert!(cases.verify(&public, &[0; 32], &pair(&r, &s)));
        assert!(cases.verify(&public, &ORDER, &pair(&r, &-s)));
    }
    // Points whose x is the order or more, so that r is less than x
    let mut wrapped = 0;
    while wrapped < 200 {
        let mut r = [0; 32];
        r[random.below(12) + 8..].fill_with(|| random.next() as u8);
        let mut x = [0; 32];
        let mut carry = 0;
        for i in (0..32).rev() {
            let sum = r[i] as u32 + ORDER[i] as u32 + carry;
            x[i] = sum as u8;
            carry = sum >> 8;
        }
        let Ok(point) = PublicKey::from_sec1_bytes(&[&[2][..], &x].concat()) else { continue };
        let (r, s, hash) = (number(&r), random.scalar(), random.hash());
        let q = (point.to_projective() * s - g(&number(&hash))) * r.invert().unwrap();
        assert!(cases.verify(&short(q), &hash, &pair(&r, &s)));
        wrapped += 1;
    }
}

fn of_wycheproof(cases: &mut Cases) {
    let (mut asked, mut left_out) = (0, 0);
    for name in [
        ecdsa::TestName::EcdsaSecp256r1Sha256P1363,
        ecdsa::TestName::EcdsaSecp256r1Sha512P1363,
        ecdsa::TestName::EcdsaSecp256r1Webcrypto,
        ecdsa::TestName::EcdsaSecp256r1Sha256,
        ecdsa::TestName::EcdsaSecp256r1Sha512,
    ] {
        for group in ecdsa::TestSet::load(name).unwrap().test_groups {
            let public: &[u8] = group.key.key.as_ref();
            for test in group.tests {
                let hash = match name {
                    ecdsa::TestName::EcdsaSecp256r1Sha512P1363 | ecdsa::TestName::EcdsaSecp256r1Sha512 => {
                        Sha512::digest(&*test.msg).to_vec()
                    }
                    _ => Sha256::digest(&*test.msg).to_vec(),
                };
                // The last two have signatures in ASN.1, which this library doesn't read.
                let bytes = match name {
                    ecdsa::TestName::EcdsaSecp256r1Sha256 | ecdsa::TestName::EcdsaSecp256r1Sha512 => {
                        match Signature::from_der(&test.sig) {
                            Ok(it) => it.to_bytes().to_vec(),
                            Err(_) => {
                                assert!(test.result == TestResult::Invalid, "{}", test.comment);
                                left_out += 1;
                                continue;
                            }
                        }
                    }
                    _ => test.sig.to_vec(),
                };
                let valid = cases.verify(public, &hash, &bytes);
                assert_eq!(valid, test.result != TestResult::Invalid, "{}", test.comment);
                asked += 1;
            }
        }
    }
    println!("Wycheproof: {asked} signatures, and {left_out} more that aren't in ASN.1's DER are left out");
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let file = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let mut cases = Cases { file, count: 0, valid: 0 };
    let mut random = Random { state: 20261221 };
    keys(&mut cases, &mut random);
    signatures(&mut cases, &mut random);
    special(&mut cases, &mut random);
    of_wycheproof(&mut cases);
    println!("{} cases in {}, and {} of their signatures are valid", cases.count, path, cases.valid);
}
