# Factral
Research into bottom-up factor discovery for integers represented as small structured byte objects. Success means verified factorization at lower total cost, not compression. No claim of general factoring speedup.

Start with [STATE](STATE.md), [campaigns](research/CAMPAIGNS.md), [protocol](research/PROTOCOL.md), and [IntegraX audit](research/INTEGRAX.md).

```sh
nix develop -c cargo test --locked
nix develop -c cargo run --locked --bin factral -- survey fixtures/tiny.xml
```
The bootstrap survey returns exact divisibility checks for small primes, not a complete factorization. GitHub Actions is the primary execution environment. MIT license retained.
