# Bounded research campaigns
All campaigns are planned; bootstrap is C00. No result is implied by listing a campaign. No more than 15 minutes/job; no more than 30 aggregate runner minutes per campaign before reviewing results. At most 128 objects per experiment, 3 paired repetitions initially. All timeouts are retained. Use CPU only.

| ID | Question / work | Acceptance gate |
|---|---|---|
| C00 | Bootstrap repository, Nix, smoke tests, CI | committed files and observed green CI |
| C01 | Audit IntegraX exact residues, inventory, closure, congruence, licenses | pinned source map; reproduce small fixture, distinguish partial vs complete |
| C02 | Implement GMP-backed integers, exact division and prime verification; direct baseline | independent PARI isprime checks; reconstruct every record; zero/one edge cases; no false complete |
| C03 | Tiny XML/HTML objects: 8,16,32,64 B bins, 8 per type/bin plus matched random controls | identical inputs and budgets for direct and bottom-up; report cold end-to-end costs |
| C04 | Compare byte-balanced, token/span, and random split policies; retain markup bytes | exact root reconstruction for all policies; paired results, child work accounted |
| C05 | Local and cross-object factor inventories, flat trial/GCD vs batched GCD | disjoint train/test documents, cold/warm cost accounting; compare fixed prime list and direct baseline |
| C06 | Optimize only measured bottlenecks, use residues, memoization, batched products if justified | one bounded ablation per mechanism; reject slower variants |
| C07 | Scaling 64,128,256 B; optional 512–4096 B pilot only if C05 has measurable held-out benefit | report residual bits, discovery/completion and timeout curves; do not equate partial with complete |
| C08 | Generalization to synthetic known-factor integers and balanced semiprimes (32–128 bits initially) | blind factor lists until verification; compare direct algorithms; no claim about cryptographic-scale factoring |
| C09 | Synthesize evidence, scaling limits, negative results and repeatability | reproducible report, archived raw rows, no unsupported asymptotic claims |

C03–C06: at most 2 independent seeds per experiment; increase only with a justified effect and within budget. Advance on informative negative results, not only wins. Stop scaling if two adjacent bins show no held-out improvement in completion or residual reduction at equal cost. A speedup candidate needs paired median >=1.2x with equal or better completion, followed by independent repeat; this is an exploratory gate, not statistical proof. C09 closes the approved program; new campaigns require owner direction.
