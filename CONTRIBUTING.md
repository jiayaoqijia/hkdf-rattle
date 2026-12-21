# Contributing

For ordinary bugs, include a small synthetic example. For security concerns, follow [SECURITY.md](SECURITY.md).

1. Read [RFC 5869](https://www.rfc-editor.org/rfc/rfc5869.html) and compare the proposed behaviour with
   [hkdf 0.13.0](https://docs.rs/hkdf/0.13.0/hkdf/). Explain any difference in the pull request.
2. Keep the RFC specification independent of the code. Preserve the caller's guarantees and accepted inputs.
   Add tests for the normal and exceptional paths, with a known answer from a separate implementation.
3. Run the [quickstart](README.md#quickstart) on x86-64 Linux. During development,
   `bazel run //hkdf:hkdf.dev` lists open goals. Only a successful `bazel build //...` gives the verdict.
4. Change a value to break the new behaviour deliberately and check that the proof fails over the value.
   Restore it and rebuild. Include the observed results in the pull request. There is no hosted CI.

Leave `crypto/` in sync with its pinned upstream. Any update should include the source revision, licenses, proof
review and test results. Do not add unsafe code, axioms or unchecked targets.

Keep changes focused and use a short subject such as `hkdf: check split inputs at the block boundary`.
New contributions are under [GPL-3.0-only](LICENSE). Preserve copyright notices and list imported material in
[THIRD_PARTY.md](THIRD_PARTY.md).
