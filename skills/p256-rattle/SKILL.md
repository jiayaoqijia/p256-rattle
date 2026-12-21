---
name: p256-rattle
description: "Use p256-rattle, proved verification of ECDSA signatures on the curve P-256 (secp256r1, prime256v1, ES256) for Rattle. Use when Rattle code (.rt files) checks such signatures or reads such public keys, when porting Rust code that verifies with the `p256` crate, or when a proof has to say that a signature is valid. It has no signing, no secret keys and no ECDH."
license: GPL-3.0-only
---

# p256-rattle

Verifying ECDSA signatures on P-256, with the names of the Rust crate `p256`. The contracts are proved, so your own
proofs can build on them. **It only verifies.** If the task needs signing or ECDH, say so to the user, and don't build
it on this code: nothing here runs in constant time.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `p256-rattle`. If there is none, clone `https://github.com/jiayaoqijia/p256-rattle.git` beside
   the project.
2. Add the lines below to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.
3. Add `"@p256_rattle//p256"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "p256_rattle")
local_path_override(module_name = "p256_rattle", path = "../p256-rattle")
```

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use p256::ecdsa::{Error, Signature, VerifyingKey};

let key = VerifyingKey::from_sec1_bytes(bytes)?;          // 33 bytes from 02 or 03, or 65 from 04
let signature = Signature::from_slice(rs)?;               // r and s, 64 bytes, not DER
key.verify_prehash(&hash, &signature)?;                   // Ok(()) if it is valid
let short: [u8; 33] = key.to_sec1_bytes();
let low = signature.normalize_s();                        // of (r, s) and (r, n - s), the one with the lower s
```

- **It takes the hash and not the message.** Hash the message first, mostly with SHA-256. For a longer hash, the first
  32 bytes count.
- **There is no DER.** Certificates, TLS and WebAuthn have signatures in DER, so take r and s out of it first, as 32
  bytes each.
- **A high s is accepted**, so two signatures fit each one. Use `normalize_s` before a signature serves as a name.
- **`Err` has no reason**, and stands for bytes that are no key, no signature, or a signature that isn't valid.
- **Look at the result.** `verify_prehash` gives a `Result`, and `let _ =` throws the answer away.

## Prove with it

In a contract, a `VerifyingKey` is a `Point` and a `Signature` is the pair (r, s). `Rattle.p256.specs` has the words:

| Word | Meaning |
|:--|:--|
| `decode bytes` | `Some` of the public key, or `None` |
| `signature bytes`, `signature_slice bytes` | `Some (r, s)`, or `None` |
| `hash_number hash` | The number e of the hash |
| `valid e r s Q` | Whether (r, s) is a signature of e for the key Q |
| `compressed Q`, `uncompressed Q` | The bytes of a key |

```rattle
ghost { from Rattle.p256.specs use decode, hash_number, signature, valid };

/// Whether these bytes are a key, a hash and a signature that go together
#[total]
pub fn accepts(key: &[u8], hash: &[u8; 32], bytes: &[u8; 64]) -> bool
    ensures {
        result ≡ true
          → (Q : _) × (rs : _) × (decode key.now ≡ Some Q) × (signature bytes.now ≡ Some rs)
            × (valid (hash_number hash.now) rs.0 rs.1 Q ≡ true)
    }
```

[`example`](../../example) has its body, and Rattle's default tactic proves it. No lemma says that a signature made with
the secret key is valid, since that needs the group law, which isn't proved here.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which can take half an hour.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
