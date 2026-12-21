# What the proofs show

A caller needs the [contracts](hkdf/src/lib.rt), the [state relations](hkdf/specs/Lib.antt), the
[RFC specification](hkdf/specs/Rfc.antt) and the [hash and MAC definitions](crypto/hmac_sha2/specs/Fips.antt).
The proofs explain how the contracts hold. AnTT checks them as part of a verified build.

## From the RFC to the caller

The mathematical model uses lists of natural numbers. The running code takes bytes. For a key and message,
`extract` applies HMAC with the [SHA-256 function](crypto/sha256/specs/Fips.antt) and a 64-byte HMAC block.
An absent salt supplies 32 zero bytes. An explicit empty salt stays empty in the specification.

1. `Holds c salt ikm` says the HMAC context has the normalized salt as key and has consumed precisely this
   input. In particular it records both starting hash states and the current inner hash state.
   `HkdfExtract::new` establishes the relation with empty input. Each `input_ikm` extends the input by
   concatenation. `finalize` returns the MAC of that complete message and prepares it for expansion.
2. `Ready c prk` means `Holds c prk []`. Both constructors that extract a key establish this for the RFC key.
   `from_prk` establishes it for the given string if that string has at least 32 bytes. It returns exactly
   `Err(InvalidPrkLength)` below 32.
3. The two expansion functions have no precondition. The return status and refusal behaviour hold independently
   of the state relation. The byte equality is universal over keys satisfying `Ready` for the receiver.
   A caller supplies that fact from a constructor. This avoids assuming uniqueness of an HMAC key given an
   internal state. The [example](example/src/main.rt) proves an unconditional equality for arbitrary input slices.
4. For length L at most 8,160, both functions return success. The output equals the first L bytes of
   T(1) through T(ceil(L/32)), concatenated. A list of info fragments denotes its concatenation in order.
   A length of zero takes no blocks. Any longer request than 8,160 returns exactly `Err(InvalidLength)` and
   preserves the caller's entire buffer.

For the loop counting completed blocks, the [invariant](hkdf/proofs/Invariants.antt) keeps the output prefix,
its full untruncated length and the previous digest. After i steps the first min(32i, L) bytes match the
first L bytes of the i-block stream. The last copy may be partial. Since 32i is at most L + 31,
the stopping condition 32i ≥ L determines the exact block count. Before each step i is below 255, so i + 1
fits in one byte. The decrementing measure is L − 32i, with subtraction stopping at zero.

## Scope of a verdict

Every function in the HKDF crate is total. Within Rattle's model it terminates and cannot panic, including
when an error is returned. The example's `derive` is also total. The programs that time or compare results
perform I/O and may abort, including on malformed test input. Only the Rattle targets receive verdicts.
The Rust oracle and benchmark are separate Cargo programs.

The Bazel targets opt into no extra axioms, unchecked modules or foreign calls. Only rely on a contract from
a verified executable using this library. Check with `bazel build //...`. Development targets give feedback
on individual goals. They cannot establish a verdict.

## Assumptions and limits

- The mathematical definitions require human comparison with the RFC and the hash and MAC standards.
  SHA-256's domain ends below 2⁶⁴ bits per hashed message, including the inner HMAC pad. The imported model
  encodes the bit count modulo 2⁶⁴. Claims of agreement with the standard apply within its domain.
- The verification establishes functional equality. It gives no guarantee of entropy, secrecy, resistance to
  attacks, constant time, erasure or correct protocol design. A context or digest can be copied. Keys and
  intermediate states may remain in memory.
- The trusted base includes AnTT's kernel, elaboration and caches, source lowering, semantic definitions, the
  compiler driver and bootstrap, Bazel and the model of x86-64-v3 and Linux. An incorrect model or translation
  can invalidate a result. Rattle allows resource exhaustion, including stack overflow, to abort execution.
  Its termination guarantee assumes no starvation and a responsive kernel.
- See Rattle's
  [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  for the specific assumptions and known gaps. This work has received no independent security audit.
