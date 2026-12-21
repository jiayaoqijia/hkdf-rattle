<p align="center"><img src="docs/logo.svg" width="128" alt="A key and three checked blocks"></p>
<h1 align="center">hkdf-rattle</h1>

<p align="center">
  <img src="https://img.shields.io/badge/HKDF--SHA--256-RFC%205869-28548a" alt="HKDF-SHA-256, RFC 5869">
  <img src="https://img.shields.io/badge/output%20bytes-proved-208054" alt="Output bytes proved">
  <img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only">
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#api">API</a> · <a href="#benchmarks">Benchmarks</a> · <a href="SOUNDNESS.md">Assumptions</a>
</p>

> [!WARNING]
> Research only. This code is unaudited and unsuitable for real secrets. Timing and erasure are outside the proof.

A port of the SHA-256 operations of [RustCrypto hkdf 0.13.0](https://docs.rs/hkdf/0.13.0/hkdf/)
to [Rattle](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56).
AnTT checks the output bytes against [RFC 5869](https://www.rfc-editor.org/rfc/rfc5869.html).
An oversized request returns an error and leaves every output byte alone.

This [example](example/src/main.rt) needs 42 bytes. The first block contributes 32 and the second contributes 10.
Its contract states the result for **any** salt, input key material and context.

```rust
#[total]
pub fn derive(salt: &[u8], ikm: &[u8], info: &[u8]) -> [u8; 42]
    ensures { result ≡ expand (extract salt.now ikm.now) info.now 42 }
{
    let hk = Hkdf::new(Some(salt), ikm);
    let mut okm = [0u8; 42];
    let _ = hk.expand(info, &mut okm);
    okm
}
```

| Evidence | Scope |
|:--|:--|
| Proved | Exact extraction and expansion bytes, streaming and multipart equivalence, both errors, no panics and termination |
| Tested | 1,668 cases against RustCrypto, including the three SHA-256 known answers in Appendix A |
| Measured | Reusing a key and deriving a fresh one on x86-64 Linux |
| No claim | Cryptographic strength, input entropy, side channels, erasure or security of a protocol |

## Features

- Supply a salt or use the RFC default. Feed input key material all at once or in pieces.
- Reuse the keyed HMAC state for different contexts. Pass info as one slice or as ordered fragments.
- Request any output length from 0 through 8,160 bytes. The caller provides the buffer.
- The expansion loop holds one previous digest. It never allocates a concatenated message or a list of blocks.

## Quickstart

Use x86-64-v3 Linux with AVX2, GCC, Python 3, Rust, [rustup](https://rustup.rs) and
[Bazelisk](https://bazel.build/install/bazelisk) installed as `bazel`. Rattle's
[bootstrap instructions](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
describe the compiler build. It can take hours. Skip that step if you already have this revision built.
Keep the two checkouts side by side.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/hkdf-rattle.git
cd hkdf-rattle
bazel build //... --jobs=6
bazel run //example --jobs=6
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/data
bazel run //tests/vector_test --jobs=6 -- "$PWD/tests/vectors/data"
```

The example prints the 42 bytes from Appendix A.1 in hex. The comparison ends with
`vector_test: 1668 passed, 0 failed`. The checked hash and HMAC sources are included in the tree.

## Formal verification

The contract a caller uses has three parts. It says when expansion succeeds, what the output contains,
and what happens when the requested length exceeds 255 blocks.

```mermaid
flowchart TD
    F["FIPS 180-4 · SHA-256"] --> H["FIPS 198-1 · HMAC"]
    H --> R["RFC 5869 · Extract and Expand"]
    R --> C["Public contracts for Hkdf and HkdfExtract"]
    I["Rattle code + loop invariants"] --> P["AnTT proof obligations"]
    C --> P
    P --> V["Verified build of the caller"]
    classDef checked fill:#d8f5e6,stroke:#24855d,color:#16213a
    class V checked
```

The [specification](hkdf/specs/Rfc.antt) defines a complete stream of blocks. The code writes directly
into the destination. The [loop proof](hkdf/proofs/Lib.antt) connects those two descriptions.

### What is proved

| Operation | Guarantee |
|:--|:--|
| Extract | The pseudorandom key (PRK) equals HMAC-SHA-256 of the input, keyed by the salt. Missing salt means 32 zero bytes. |
| Stream | Each input fragment appends to the message. Finalization returns that same PRK and a context keyed by it. |
| Start from a PRK | Every string of 32 bytes or longer is accepted in full. A shorter one returns `InvalidPrkLength`. |
| Expand | For a key supplied by the constructor and length L ≤ 8,160, the result is exactly the RFC's first L bytes. |
| Multipart info | Its meaning is the concatenation of the fragments in order, including empty pieces. |
| Refuse | For L > 8,160 the result is `InvalidLength` and the output equals its original contents. |

The HKDF functions are total. The [example's proof](example/proofs/Lib.antt) also checks that chaining
the constructor and expansion gives the stated 42-byte result, with no input precondition.

### What the proofs rest on

A successful `bazel build //...` verifies the programs with their dependencies. A development target gives
no verdict. The standard-to-specification comparison is a human responsibility. The proof also relies on AnTT,
Rattle's front end, the machine model and the build system. Resource exhaustion can abort a program.
See [SOUNDNESS.md](SOUNDNESS.md) for the trust boundary and the SHA-256 message length limit.

### What it took

Excluding blank lines, comments and imported sources, `hkdf/` contains 99 lines of executable code,
42 lines of contracts, 40 lines of specification and 121 lines of proof. Most of the handwritten proof
deals with a single block crossing the end of the caller's buffer.

## Design

```mermaid
flowchart LR
    A["salt"] --> E["Extract"]
    B["input pieces"] --> E
    E --> K["PRK"]
    K --> H1["HMAC"]
    K --> H2["HMAC"]
    I1["info + byte 1"] --> H1
    H1 --> T1["T(1)"]
    T1 --> H2
    I2["info + byte 2"] --> H2
    H2 --> T2["T(2)"]
    T1 --> O["42 bytes"]
    T2 -->|"first 10"| O
```

For each block, the code copies the prepared HMAC state and feeds it the previous full digest, the info
pieces and a single counter byte. The first previous digest is empty. A 42-byte request still computes
two complete digests. The second copy stops after ten bytes.

## API

| Call | Result |
|:--|:--|
| `Hkdf::new(salt, ikm)` | Reusable expansion context |
| `Hkdf::extract(salt, ikm)` | Pair of the 32-byte PRK and the context |
| `Hkdf::from_prk(prk)` | Context or `InvalidPrkLength` |
| `hk.expand(info, okm)` | Fills the mutable output slice or returns `InvalidLength` |
| `hk.expand_multi_info(parts, okm)` | Same, given a slice of byte slices |
| `HkdfExtract::new(salt)` | Streaming extractor |
| `extractor.input_ikm(piece)` | Extends the input |
| `extractor.finalize()` | Pair of PRK and context |

The salt is an `Option<&[u8]>`. Other inputs are byte slices, except for the list of info fragments.
The two expansion methods borrow their receiver immutably. Repeated calls start again at block one.
See the [source](hkdf/src/lib.rt) for signatures and checked contracts.

## What is missing

The hash is fixed to SHA-256. Generic HMAC implementations, the `SimpleHkdf` aliases, the optional `Kdf`
trait and Rust-specific formatting and error integrations are outside this port. There is no memory wiping,
constant-time guarantee or security audit. Rattle targets x86-64 Linux here.

## AI skill

The [skill](skills/hkdf-rattle/SKILL.md) covers adding this library to a project, choosing a constructor
and using the state relations in caller proofs. The [plugin manifest](.claude-plugin/plugin.json) describes it.

## Layout

| Path | Contents |
|:--|:--|
| [hkdf/src](hkdf/src) | Public API and contracts |
| [hkdf/specs](hkdf/specs) | RFC recurrence, context relations and a lemma about a partial write |
| [hkdf/proofs](hkdf/proofs) | Invariants and proofs |
| [crypto](crypto) | Pinned SHA-2 and HMAC crates with proofs |
| [example](example) | A caller with a proved postcondition |
| [tests](tests) | Rust generator and Rattle checker |
| [bench](bench) | One timing loop with two front ends |

## Tests

The [Rust oracle](tests/oracle/src/main.rs) checks RFC 5869 Appendix A.1–A.3 against fixed PRKs and outputs.
It writes these and 1,665 other cases. The [Rattle reader](tests/vector_test/src/main.rs) rejects a different
record count and compares full results. Each record can exercise several methods.

Coverage includes absent and empty salts, split inputs with an empty piece, reuse with split info, raw PRKs
of lengths 0 through 300, and output lengths around 32, 8,128 and 8,160. A nonuniform initial buffer exposes
stray writes on refusal.

### Planted bugs

The build rejected 13 deliberate changes, each made separately. We checked that a contract goal stayed open
or that the proof failed over a changed value. Restoring the original source gave a successful build.

- Extraction supplied ones for an absent salt, ignored a streamed piece, prepared a different PRK after
  finalizing, used an empty input in `extract`, or used an empty input in `new`.
- Length checks rejected a valid 32-byte PRK or a valid 8,160-byte output.
- Expansion replaced the single info string with an empty one, ignored each info fragment, omitted the
  previous digest, used zero as the counter, reset the previous digest's length, or copied only 31 bytes
  per full block.

## Benchmarks

Best of nine batches, in nanoseconds per call. Both front ends use the [same loop](bench/src/times.rs).
The machine reported an Intel Xeon at 2.20 GHz. Rust 1.97.1 used LTO with one code generation unit.
Rattle targets x86-64-v3. These timings are specific to this run.

| Operation | Rattle | Rust | Rust + AVX2 |
|:--|--:|--:|--:|
| New context and 32 bytes | 2,653 | 3,272 | 3,241 |
| Expand 32 bytes | 671 | 844 | 832 |
| Expand 42 bytes | 1,355 | 1,688 | 1,657 |
| Expand 1,024 bytes | 21,331 | 26,745 | 26,300 |
| Expand 8,160 bytes | 168,830 | 213,679 | 209,247 |

Expansion alone reuses one context. All rows use a 16-byte salt, 32 bytes of input key material and 12 bytes
of info. The benchmark allocates output buffers before timing.

```bash
bazel run //bench
cargo run --release --manifest-path bench/rust/Cargo.toml
RUSTFLAGS="-C target-feature=+avx2" cargo run --release --manifest-path bench/rust/Cargo.toml
```

## FAQ

**Can I substitute a raw PRK for input key material?** The two operations have different contracts.
`from_prk` skips extraction. Its length check tells you nothing about the quality of that key.

**Why include SHA-512?** The upstream HMAC crate depends on both SHA-2 crates. Keeping them together preserves
the reviewed source revision. This HKDF API uses only SHA-256.

**Are there related Rattle implementations?** [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/43cc3746b402e8f8d1c53a0adc402b763df2dcdb/crypto/hkdf_sha2)
offers OpenSSL-style HKDF functions for four SHA-2 hashes. This port has its own RustCrypto interface, RFC
definitions and proofs. [rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d)
also includes HKDF.

## Security

Please [report vulnerabilities privately](SECURITY.md). Do not use real keys in examples or reports.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for verification and review steps.

## License and credits

New work is under [GPL-3.0-only](LICENSE). Thanks to RustCrypto for the interface, the authors of RFC 5869 for
the definition and test vectors, and the OpenSSL and openssl-rattle contributors for the underlying primitives.
[THIRD_PARTY.md](THIRD_PARTY.md) records the sources, exact revisions and licenses.
