# Factral: bounded experiments in bottom-up integer factorization
## Abstract
We examined whether factoring constituent byte spans of small structured documents or synthetic integers helps factor their concatenation. Across the bounded C00–C08 program, exact reuse sometimes occurred, but no tested method demonstrated a reproducible end-to-end speedup over conventional PARI factorization. Product GCD substantially reduced inventory lookup cost, not complete factoring cost.
## Mathematical mechanism
For byte strings A,B interpreted as nonnegative base-256 integers, N=A·256^len(B)+B. For an odd prime p dividing A, p divides N iff p divides B; for p dividing B the same equivalence holds because 256 is invertible modulo p. Thus merely factoring one child does not generally identify a parent factor. For multiple spans, cancellation between weighted residues is possible, but a prime dividing one span need not divide the sum. The factor 2 is special because the radix is a power of two; trailing bytes determine its valuation until exhausted. These observations explain why raw span factors are weak candidates; they are not an impossibility theorem for all hierarchical methods.
## Evidence
| Campaign | Observed result |
|---|---|
| C00–C02 | Locked Rust/Nix infrastructure, GMP exact arithmetic and PARI baseline; seven direct baseline completions. |
| C03 | 24 full attempts; only 2 inherited. 768 partial attempts; 0/384 pairs improved residual bits, 363 tied, 21 worsened. Candidate subset design makes improvement impossible in P02. |
| C04 | 96 complete attempts, inherited primes at most 17, no meaningful timing advantage; second pilot independently reconstructs with GMP. |
| C05 | Root-only 0/16 hits; expanded inventory 184 primes, 4/32 XML and 3/32 random hits, all <=1789. Direct 540 ms vs inventory 561 ms warm and 574 ms including build across 1920 calls per arm. |
| C06 | Median lookup per 1000 iterations 1/7/63 ms full product/grouped/flat; equal residuals, coarse timing. |
| C07 | 0/32 additional discoveries at 64/128 bytes above common trial bound 2000; 256 B skipped per stopping rule. |
| C08 | 78/78 complete, 31–128 bits, only 2 inherited in even positive control. |
## Limitations
Synthetic small cohorts, limited independent seeds, fixed order in some benchmarks, process startup and coarse timers, no broad representative corpus. C08 wide factors are close in magnitude; no claim about random hard semiprimes. C03 partial candidate-slot budgets are not equal CPU budgets; C07 incremental inventory work is extra cost, not cost-matched. Some verifiers share PARI with the solver, other checks use GMP or native arithmetic. Historical IntegraX closure implementation was not fully reproduced; this program tested specific mechanisms rather than all variants. No claim of asymptotic improvement, cryptographic-scale factoring, or compression.
## Reproduction
Use locked Nix environment; see README and raw log archive. Each binary uses fixed inputs and bounded deadlines. Exact timings depend on machine. Results files link original CI runs; raw rows preserved in repository. Negative findings close the authorized program, not the general research question.
