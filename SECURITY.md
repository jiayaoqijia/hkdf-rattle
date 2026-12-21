# Security

This is an unaudited research project. Keep real secrets out of programs that use it. Only the latest commit on
`main` receives fixes.

[Report security problems privately](https://github.com/jiayaoqijia/hkdf-rattle/security/advisories/new).
Include the revisions, instructions to reproduce the issue, the observed result and the expected result.
Use synthetic data. Never send keys, credentials, live traffic or a memory dump.

Please report an incorrect output, an incorrect or incomplete contract, a proof gap, a successful build after a
change that should violate the contract, or a memory safety issue. Identify the affected formula if possible.
For issues specific to [Rattle](https://github.com/anthropics/rattle/security) or
[RustCrypto](https://github.com/RustCrypto/KDFs/security), follow the upstream reporting instructions.

## Limits

The verification covers byte values and control flow properties described in [SOUNDNESS.md](SOUNDNESS.md).
Timing, other side channels, memory erasure, randomness, the security of SHA-256 or HMAC, and the safe composition of
protocols are outside it. The implementation can leave key material in memory. Resource exhaustion can abort a
program. No part of the test suite should handle private data.
