# Factral
Bounded research into bottom-up factor discovery for small byte objects and synthetic integers. The completed experimental program found no reproducible complete-factorization advantage; product GCD accelerated inventory lookup only.

Read the [research report](research/REPORT.md), [state](STATE.md), [campaigns](research/CAMPAIGNS.md), [protocol](research/PROTOCOL.md), and [raw results](results/raw/).

Reproduce using the locked environment:
```sh
nix develop --no-update-lock-file -c cargo test --locked
nix develop --no-update-lock-file -c cargo run --release --locked --bin c08_p02
```
Other experiment binaries: baseline, c02, c03, c03_partial, c04, c04_p02, c05, c05_p02, c05_p03, c06, c07, c08. Run individually with the same command replacing the binary name. The survey CLI is partial, not a complete factorization. MIT license retained.
