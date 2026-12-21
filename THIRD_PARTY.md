# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## evm-rattle

[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7) at commit
`bce29775f6f12dc9f1b207d9915d56b1e7da2fa7`, by the same author, under GPL-3.0.

| Files here | From there | Changes |
|:--|:--|:--|
| `word`, `field` | `word`, `field` | One comment in `word/src/division.rt` |
| `weierstrass` | `weierstrass` | None |
| `p256/src/lib.rt` | `p256` | The comments, the constants `N_HALF` and `ROOT`, and the lines that name the new files |
| `p256/specs/Lib.antt` | `p256` | Keys and signatures as bytes, and `valid`, are new |
| `p256/proofs/Signature.antt`, `p256/src/tests.rt` | `p256` | None |
| `p256/proofs/Lib.antt` | `p256` | More for the new functions |

## k256-rattle

[k256-rattle](https://github.com/jiayaoqijia/k256-rattle), by the same author, under GPL-3.0. A part of it comes from
evm-rattle's `secp256k1`.

| Files here | From there | Changes |
|:--|:--|:--|
| `p256/src/points.rt`, `p256/proofs/Points.antt`, `p256/proofs/Keys.antt`, `p256/specs/Lemmas/Roots.antt` | `k256` | Adapted to this curve |
| `decode` and `decompress` in `p256/specs/Lib.antt` | `k256/specs/Lib.antt` | Adapted to this curve |
| `tests/oracle` | `tests/oracle` | The choice of cases follows it |

`p256/src/ecdsa.rt`, `p256/proofs/Hashes.antt`, `p256/specs/Lemmas/Keys.antt` and the rest are new.

`word/src/division.rt` divides as Möller and Granlund describe in *Improved division by invariant integers* (2011), and
`field` has the product of Peter L. Montgomery, *Modular multiplication without trial division* (1985).

## The Rust crate `p256`

[`p256`](https://crates.io/crates/p256) 0.14.0 is copyright (c) 2020-2026 RustCrypto Developers, under the [Apache
License 2.0](licenses/p256/LICENSE-APACHE) or the [MIT license](licenses/p256/LICENSE-MIT). The names of the types and
functions in `p256/src/ecdsa.rt` are the crate's. The code is new. `tests/oracle` and `bench/rust` depend on the crate,
and `cargo` downloads it.

## Standards

`p256/specs/Lib.antt` and `weierstrass/specs/Lib.antt` write the rules of [SEC 1](https://www.secg.org/sec1-v2.pdf) and
[SEC 2](https://www.secg.org/sec2-v2.pdf), version 2.0, by Certicom Research. `p256::verify` has the checks of
[EIP-7951](https://eips.ethereum.org/EIPS/eip-7951). The key, the hash and the signature in `example` are from [RFC
6979](https://www.rfc-editor.org/rfc/rfc6979.html), section A.2.5.

## Wycheproof

`tests/oracle` reads the tests of [Wycheproof](https://github.com/C2SP/wycheproof), which are under the Apache License
2.0, from the crate [`wycheproof`](https://crates.io/crates/wycheproof) 0.6.0. `cargo` downloads it, and nothing of it
is in this repository.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
