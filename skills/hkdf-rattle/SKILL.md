---
name: hkdf-rattle
description: "Use HKDF-SHA-256 from Rattle. Port RustCrypto hkdf callers, handle extraction and expansion errors, or prove callers against RFC 5869. Research with synthetic data only."
license: GPL-3.0-only
---

# HKDF in Rattle

This is an unaudited research library. Keep real secrets out of the example, logs and tests. Time and memory
erasure are outside the proof. See [SOUNDNESS.md](../../SOUNDNESS.md).

## Include the library

Use an x86-64-v3 Linux system and Rattle commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`.
With sibling checkouts, the root project's `MODULE.bazel` needs the following entries, once per module.

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")
bazel_dep(name = "hkdf_rattle")
local_path_override(module_name = "hkdf_rattle", path = "../hkdf-rattle")
```

Add `"@hkdf_rattle//hkdf"` to the target's dependencies alongside `"@rattle//library/std"`. Inside this
repository use `"//hkdf"`. Keep the checked HMAC and SHA-2 crates from the same revision.

## Choose the operation

- Replace Rust's `Hkdf::<Sha256>` with `hkdf::Hkdf`. No other hash is supported.
- With optional salt and input key material, use `Hkdf::new`. To see the 32-byte PRK, use `Hkdf::extract`.
  For pieces of input, use `HkdfExtract::new`, call `input_ikm` for each piece, then `finalize`.
- Use `from_prk` only for an existing pseudorandom key. Check `InvalidPrkLength` below 32 bytes.
- Call `expand` with an info slice or `expand_multi_info` with ordered fragments. The latter concatenates
  with no delimiters. A request above 8,160 bytes leaves the output untouched and returns `InvalidLength`.
  Never consume a buffer as derived output after an error.

## Verify a caller

Start from [the example](../../example/src/main.rt). Import `extract` and `expand` from `Rattle.hkdf.specs`.
Track `Ready` from the constructor and prove the length bound before using the `bytes` clause. For absent salt,
use `default_salt`. The RFC recurrence is in [Rfc.antt](../../hkdf/specs/Rfc.antt).

Run the commands in the [quickstart](../../README.md#quickstart). After changes, use the development target
for open goals and the full Bazel build for a verdict. Report any failure, assumptions and skipped checks.
