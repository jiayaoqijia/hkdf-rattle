# Sources and licenses

New code, proofs and documentation are under [GPL-3.0-only](LICENSE).

## RustCrypto

The public operations follow the [hkdf 0.13.0 crate](https://docs.rs/hkdf/0.13.0/hkdf/), from
[RustCrypto/KDFs](https://github.com/RustCrypto/KDFs/tree/bfb3b209abeeaa02277935b167e06bac320b2773/hkdf).
The Rust comparison and timing programs use that release and sha2 0.11.3 through Cargo. The archive of hkdf has
SHA-256 `4aaa26c720c68b866f2c96ef5c1264b3e6f473fe5d4ce61cd44bbe913e553018`.
The crate offers [MIT](licenses/hkdf/LICENSE-MIT) or [Apache-2.0](licenses/hkdf/LICENSE-APACHE) at your choice.

## OpenSSL and openssl-rattle

`crypto/sha256`, `crypto/sha512` and `crypto/hmac_sha2` come unchanged, including their proofs, from
[openssl-rattle at 43cc3746](https://github.com/jiayaoqijia/openssl-rattle/tree/43cc3746b402e8f8d1c53a0adc402b763df2dcdb/crypto).
The authors of openssl-rattle license their changes and proofs under GPL-3.0-only. The code follows OpenSSL's
`crypto/sha`, `include/crypto/md32_common.h` and `crypto/hmac/hmac.c`. Copyright The OpenSSL Project Authors.
Their [Apache-2.0 license](licenses/openssl/LICENSE) and notices are retained. The HMAC crate depends on both
hash crates. This project uses its SHA-256 operations only.

## Specification and test data

The mathematical definitions follow Hugo Krawczyk and Pasi Eronen's
[RFC 5869](https://www.rfc-editor.org/rfc/rfc5869.html), sections 2.2 and 2.3. The numerical test inputs and expected
outputs in `tests/oracle` and the example come from Appendix A.1–A.3. Copyright 2010 IETF Trust and the authors.
