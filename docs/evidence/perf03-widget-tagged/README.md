# Windows tagged allocation results for PERF-03

The candidate met the inherited 145 MiB requested-Rust peak limit on both original 4 MiB fixtures. Each measurement used one fresh diagnostic process. The two Windows jobs each built the named source once with `cargo build --locked --release`, the pinned allocation observer and the capacity accounting in validation commit `cc3ea6fb44af59bc6db7219c1d28564522ed1f42`. The candidate ran formatted first and the baseline ran plain first. [Workflow and jobs](https://github.com/nxway/nxmd/actions/runs/48773279265)

| Original 4 MiB note | PERF-02 peak, MiB | PERF-03 peak, MiB | Reduction, MiB | Full publications, baseline / candidate |
| --- | ---: | ---: | ---: | ---: |
| Plain | 125.603 | 108.618 | 16.984 | 9 / 10 |
| Formatted | 123.950 | 106.971 | 16.979 | 9 / 9 |

Each full publication had 171,195 slots in each of the nine dense channels on both sources. Those nine channels owned 30,815,100 backing bytes. The baseline widget vector added 17,804,280 bytes at 104 bytes per optional slot. Both original fixtures had zero widgets. On the candidate they required zero directory bytes and zero boxed-page bytes, reducing total channel backing from 48,619,380 to 30,815,100 bytes per full layout. The global high-water mark includes the other live requested Rust allocations. The instrumented processes report allocation ownership during the specified interaction on the hosted 1024 × 768 desktop. Shipping private commit, native latency, and occupied-widget rendering have separate evidence.

The original fixture digests, native source edit, save, Undo and exact full-clipboard oracles, tab close, 5 s and 30 s checkpoints and clean process exits were verified on all four processes. The controls retained SHA-256 `4f6acdee298e24de088a12646bd976210d9bea637a63bad5f4e758a1604c2cee` for plain and `2465c3c18783311b3e4ec292bc6727f5dfed08144c9c0b4a2037779e8e83b76e` for formatted.

| Subject | Source SHA | Diagnostic executable SHA-256 |
| --- | --- | --- |
| Integrated PERF-02 | `aad4cfaa1894ff76eba6467b14f970ea6b651587` | `cc86110c04784a7de057894f465ffafe3c4e12d91f056d2d070fb298e7cd4e89` |
| PERF-03 candidate | `e9496d56634c681702818fcc77ceb1c610a7a314` | `c986ff9ef1d6e1a2a5f42acf84413e7f33181463f520f74df3aea116acab8564` |

The downloaded Actions ZIPs matched their published SHA-256 digests. Both contained the exact source stamp, observer and compiler versions, applied overlay and its digest, and the per-fixture event stream, process samples and raw allocator ledger. A separate local read of the four heaps reproduced the process maxima and backing counts. [Baseline ZIP](tagged-baseline-1.zip) · [Candidate ZIP](tagged-candidate-1.zip) · [Verified measurements](verified-tagged.json)
