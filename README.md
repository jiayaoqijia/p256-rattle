<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">p256-rattle</h1>

<p align="center">
  <strong>Verifying ECDSA signatures on P-256, proved correct</strong>
  <br />
  A part of the Rust crate <a href="https://crates.io/crates/p256"><code>p256</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20p256%200.14.0-16%2C832%20cases-blue" alt="tested against p256 0.14.0: 16,832 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://crates.io/crates/p256"><img src="https://img.shields.io/badge/port%20of-p256-dea584?logo=rust&amp;logoColor=white" alt="port of: p256" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody has
> audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **It only verifies.** Signing, secret keys and ECDH are missing, and so are signatures in DER and hashing a message.
> Nothing here runs in constant time, so don't add secret keys on top. See [what is missing](#what-is-missing).
>
> **Not proved:** that adding points is associative, and that the curve has n points. The definition says how k P is
> computed, by doubling and adding along the binary digits of k. That a signature made with a secret key is accepted
> rests on those two facts, which are well known, and is [tested here](#tests).

P-256, also called secp256r1 and prime256v1, is the curve of most certificates on the web and of passkeys. This library
reads a public key and a signature from bytes and says whether the signature belongs to a hash. A wrong yes lets a
forger in, and a wrong no locks somebody out. The contract says that the answer is yes exactly if the rules of [SEC
1](https://www.secg.org/sec1-v2.pdf), section 4.1.4, say so, and each build proves it for every key, hash and signature.

```rust
/// Whether these bytes are a key, a hash and a signature that go together
#[total]
pub fn accepts(key: &[u8], hash: &[u8; 32], bytes: &[u8; 64]) -> bool
    ensures {
        result ≡ true
          → (Q : _) × (rs : _) × (decode key.now ≡ Some Q) × (signature bytes.now ≡ Some rs)
            × (valid (hash_number hash.now) rs.0 rs.1 Q ≡ true)
    }
{
    let key = match VerifyingKey::from_sec1_bytes(key) {
        Ok(key) => key,
        Err(_) => return false,
    };
    match Signature::from_bytes(bytes) {
        Ok(signature) => key.verify_prehash(hash, &signature).is_ok(),
        Err(_) => false,
    }
}
```

| Claim | Basis |
|:--|:--|
| `verify_prehash` accepts exactly the signatures that [the definition](p256/specs/Lib.antt) calls valid | **Proved**, for every key, hash and signature |
| Reading a key accepts exactly the bytes that the definition accepts, and every `VerifyingKey` is a point of the curve | **Proved**, for all bytes |
| A signature that was made with the secret key is accepted | **Tested**, not proved |
| It is hard to make one without the secret key | **Not proved.** That is what people believe of the curve |
| The results are those of the Rust crate and of Wycheproof | **Tested**, in 16,832 cases |
| How fast it is beside the Rust crate. See [below](#benchmarks) | **Measured**, on one machine |

**Related work.** The arithmetic and the core of verifying come from
[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7/p256), where they
serve Ethereum's contract of EIP-7951, and the code for keys follows
[k256-rattle](https://github.com/jiayaoqijia/k256-rattle). Others verify signatures on P-256 in Rattle too:

- [bigthonk/exograph](https://github.com/bigthonk/exograph/tree/162e34d50f76616238addf59a754b911c4396687/rattle/rt/crates/exo_ecdsa)
  does it for P-256 and P-384 and from DER, with exact contracts after FIPS 186-5. They assume that p is a prime.
- [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/ecdsa)
  has both curves and DER. Most of its contracts are about the arithmetic of limbs.
- [oddurs/curdle](https://github.com/oddurs/curdle/tree/0bae322137ed03f594b7536656d1c9bf7f74d449/bigint) has both curves
  and DER as well. We saw no contract there that says which signatures are accepted.
- [tls-crypto](https://github.com/olivetty/tls-crypto/tree/55cd79f4668ee1ce337fd3e7248212b181869afe) verifies them for
  TLS. By its README, memory safety is proved there, and the results are tested.

No code comes from these four. This one has the interface of the Rust crate, proves that p and n are primes, and was
tested against the crate.

## Features

- **Proved against the standard**: [one file](p256/specs/Lib.antt) defines keys and valid signatures, with the section
  numbers of SEC 1.
- **The whole way down**: the arithmetic modulo both primes, inverses, square roots and the formulas for points are
  proved too, and so is that p and n are primes.
- **Types that keep their promise.** A `VerifyingKey` is always a point of the curve and never infinity, and the r and s
  of a `Signature` are always from 1 to n - 1.
- **Keys in 33 or 65 bytes**, read and written.
- **No `panic`, no `unsafe`** and no axiom, and every call ends.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/p256-rattle.git
cd p256-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/p256.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/p256.txt
```

The first build also checks the proofs of Rattle's standard library. On a machine with 32 cores that others were using
too, `bazel build //...` took 16 minutes for a fresh clone, and most of that was the standard library.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "p256_rattle")
local_path_override(module_name = "p256_rattle", path = "../p256-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@p256_rattle//p256",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the heart of the
definition, from [`p256/specs/Lib.antt`](p256/specs/Lib.antt). `over n e s` is e / s modulo n, and `multiple` is a
multiple of a point, from [`weierstrass/specs/Lib.antt`](weierstrass/specs/Lib.antt):

```
signed_point e r s Q = add curve (multiple curve 256 (over n e s) G) (multiple curve 256 (over n r s) Q)

has_x infinity _ = false
has_x (affine x _) r = eqb (x % n) r

in_range k = ltb 0 k && ltb k n

valid e r s Q = in_range r && in_range s && has_x (signed_point e r s Q) r

hash_number hash = of_big_endian (take 32 hash)
```

`verify_prehash` gives `Ok` if `valid` is true for the number of the hash and `Err` if it is false.

```mermaid
flowchart LR
    src["<b>p256/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>p256/specs</b><br/>SEC 1's rules"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>p256/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `VerifyingKey::from_sec1_bytes` | The point that the bytes stand for by SEC 1, section 2.3.4, or an error if there is none. That is 33 bytes from 02 or 03, or 65 from 04 |
| `to_sec1_bytes`, `to_uncompressed_bytes` | The 33 and the 65 bytes of section 2.3.3 |
| `Signature::from_bytes`, `from_slice` | r and s, if there are 64 bytes and both numbers are from 1 to n - 1, and else an error |
| `Signature::to_bytes` | r and s in 32 bytes each |
| `normalize_s` | The same r, and the smaller one of s and n - s |
| `verify_prehash` | `Ok` exactly if the signature is valid by section 4.1.4 |
| `p256::verify` | The same for five numbers, with the checks of EIP-7951 |

Nothing panics, and every call ends.

### What is not proved

- **That adding points is associative.** So k P is the point that doubling and adding gives, and that it is P + .. + P,
  k times, isn't proved.
- **That the curve has n points.** SEC 1 tests that n Q is infinity for a public key Q, unless the cofactor is 1, as it
  is here since n counts all points. So the code leaves the test out, and the count isn't proved.
- **That what a secret key signs is accepted.** It follows from the two above. The test replays signatures by the Rust
  crate and by others.
- **That nobody can forge a signature.** The proofs are about what is computed.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you want.
  They are the part to review: the ones in [`p256/src/ecdsa.rt`](p256/src/ecdsa.rt), the
  [definition](p256/specs/Lib.antt), and the [rules for points](weierstrass/specs/Lib.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that it
  has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

| Lines, without comments and blank ones | Code | Contracts and definitions | Proofs |
|:--|--:|--:|--:|
| `p256` | 386 | 131 | 322 |
| `weierstrass`, `field` and `word`, from evm-rattle | 1,215 | 417 | 3,363 |

Most was proved already, in evm-rattle. New here are the types, the definition of their bytes, and their proofs.

## Design

```mermaid
flowchart LR
    key["key<br/>33 or 65 bytes"] --> q["<b>Q</b><br/>a point of the curve"]
    sig["signature<br/>64 bytes"] --> rs["<b>r, s</b><br/>from 1 to n - 1"]
    hash["hash<br/>32 bytes"] --> e["<b>e</b>"]
    q --> sum["<b>(e / s) G + (r / s) Q</b>"]
    rs --> sum
    e --> sum
    sum --> test{"x % n = r?"}
    test -- "yes" --> ok["Ok"]
    test -- "no, or infinity" --> err["Err"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class q,rs,e,sum step
    class ok good
    class err bad
```

- **Numbers** have four digits of 64 bits, in Montgomery's form. The same code serves p and n.
- **Points** are in Jacobian coordinates, so only the end of a multiple needs an inverse.
- **Multiples** go through the binary digits with one doubling for each, as the definition does. Windows, a table for G
  or one pass for both multiples would be faster, but proving them right needs the group law.
- **Inverses and square roots** are powers, by Fermat's little theorem. That p and n are primes is proved.

## API

| Part | Available |
|:--|:--|
| `p256::ecdsa::VerifyingKey` | `from_sec1_bytes`, `to_sec1_bytes` (33 bytes), `to_uncompressed_bytes` (65 bytes), `verify_prehash`, `Clone`, `Copy` |
| `p256::ecdsa::Signature` | `from_bytes`, `from_slice`, `to_bytes`, `normalize_s`, `Clone`, `Copy` |
| `p256::ecdsa::Error` | It has no details, as in the Rust crate |
| `p256::verify` | From five `U256`: the hash, r, s, x and y, as Ethereum's contract `P256VERIFY` has them |

### What is missing

- **Signing, secret keys, random keys and ECDH.**
- **Signatures in DER**, which certificates and TLS use. Take r and s out of the DER first.
- **`Verifier::verify`**, which hashes the message. Hash it yourself, and give the hash to `verify_prehash`.
- **PEM, PKCS #8, JWK and Serde.**
- **Arithmetic on points and scalars** as a public interface, and hashing to the curve.
- A `no_std` build.

### What differs from the Rust crate

- **Keys that start with 05.** The Rust crate also reads 33 bytes with 05 in front, for a point without the parity of
  its y. SEC 1 doesn't have that form, and this library refuses it.
- **`to_sec1_bytes`** gives an array of 33 bytes, where the crate gives a `Box<[u8]>`. `to_uncompressed_bytes` stands
  for `to_sec1_point(false)`.

As in the crate, a signature with a high s is accepted, so there are two signatures for each one: (r, s) and (r, n - s).
If a signature is a name for something, call `normalize_s` first and compare. A hash of more than 32 bytes counts with
its first 32, and a shorter one is the number that it spells.

## Use it with an AI model

[`skills/p256-rattle`](skills/p256-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/p256-rattle
/plugin install p256-rattle@p256-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/p256-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a P-256 key and a signature from two files, and prove that the program says yes only for a valid signature.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`p256/src`](p256/src) | Keys, signatures and verifying, with their contracts |
| [`p256/specs`](p256/specs) | The definition, after SEC 1 |
| [`p256/proofs`](p256/proofs) | The proofs |
| [`weierstrass`](weierstrass) | Points of curves y² = x³ + a x + b, and the rules for adding them |
| [`field`](field) | Numbers modulo an odd number, in Montgomery's form |
| [`word`](word) | Numbers of 256 bits |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 16,832 cases, and compares each with what the Rust crate 0.14.0 gave. 4,187 of their
signatures are valid. Among them are 1,273 signatures from [Wycheproof](https://github.com/C2SP/wycheproof), whose
verdicts are those of the file too. Another 565 there are left out, because their signature is broken DER and so has no
r and s to give to this library. The rest are 1,000 signatures by the crate, each also with n - s and with a bit changed
in the key, the hash or the signature, r and s near 0, n / 2, n and p, hashes of every length up to 100 bytes, and
signatures that are chosen so that the last sum adds a point to itself, to its negative or to infinity, or so that its x
is n or more. For keys there are all first bytes, every length up to 70, coordinates of p and more, and points off the
curve. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Nineteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- infinity counts as a valid result
- the x of the result isn't reduced modulo n
- the two multipliers are swapped
- the constant b of the curve is one too large
- an r of 0 is taken
- an s of n or more is taken
- a high s is refused
- a key off the curve is taken
- a y of p or more is taken
- an x of p or more is taken in a short key
- a key that starts with 05 is taken
- a short key gives the other y
- of a long hash the last 32 bytes count
- `normalize_s` changes a low s
- a short key is written with the wrong first byte
- `add_mod` forgets the bit above 256
- the exponent of the square root is one too large
- a short hash is moved one byte too far
- a point and its negative add up to twice the point

For each, a contract stayed open or a proof failed over the wrong value. Five more were refused as well, but they aren't
listed: there the build stopped because a proof names a step that the bug had removed or renamed, and that alone says
nothing about a contract.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `p256` 0.14.0, compiled by rustc 1.97 with LTO. Rattle always assumes an
x86-64-v3 processor, and the last column lets rustc assume it too.

| Call | This library | Rust | Rust with AVX2 and BMI2 |
|:--|--:|--:|--:|
| `verify_prehash` | **365 µs** | 394 µs | 387 µs |
| `from_sec1_bytes`, 65 bytes | 400 ns | 390 ns | **380 ns** |
| `from_sec1_bytes`, 33 bytes | **9.85 µs** | 13.3 µs | 12.5 µs |

Verifying takes a little less time here than in the Rust crate. The crate's arithmetic is written for secrets too, and
is meant to take the same time for all numbers. This library's isn't, and may branch on them.

These are the best of many runs on a shared cloud machine (Intel Xeon at 2.2 GHz) where other work was running, so small
differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I use it to verify certificates, passkeys or JWTs?

It has the step with the curve. Certificates and passkeys have signatures in DER, and those of a JWT are the 64 bytes
that `Signature::from_bytes` reads. The hash, the format around it and the trust in the key are up to you.

### Why does it accept a high s?

SEC 1 and the Rust crate do for this curve. Bitcoin and Ethereum refuse it on theirs.

### Does the time tell something?

Everything that it works on is public when a signature is verified. The time does depend on it.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `p256` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None is
listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //p256:p256.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine before
it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/p256-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

p256-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The code comes from
[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7), commit
`bce29775f6f12dc9f1b207d9915d56b1e7da2fa7`, by the same author and under the same license. `weierstrass`, `field` and
`word` are unchanged but for one comment, and so is most of `verify`. Reading compressed keys is adapted from
[k256-rattle](https://github.com/jiayaoqijia/k256-rattle). The types `VerifyingKey` and `Signature`, the definition of
their bytes and their proofs are new.

The interface follows [`p256`](https://crates.io/crates/p256), copyright (c) 2020-2026 RustCrypto Developers, which is
under the Apache-2.0 or MIT license, as you choose. Its authors have no part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
