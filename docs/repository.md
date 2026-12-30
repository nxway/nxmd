# Repository inventory and housekeeping · r156

## Consolidation at r153

| Before, main [7489281](https://github.com/nxway/nxmd/commit/748928160f6d6c7f4bf2d5b7c6f491b39cdd5b18) | After |
| --- | --- |
| 767 lines mixed the plan with candidate history and a long revision log | [Current roadmap](../ROADMAP.md) links to the [complete frozen copy](../ROADMAP-152.md). Relative links retain the same root. |
| B08 still appeared open in earlier summaries. A past mandate appeared to permit automatic performance work. | One [issue ledger](backlog.md), [engineering index](README.md) and [working instructions](../AGENTS.md) distinguish current decisions from records of past builds. |
| 124 heads, including 57 validation refs, with no common retirement list | Same refs, [original proposals](https://github.com/nxway/nxmd/blob/315ea0759e840a5308d81ccb12e9205519969666/docs/branches.csv). No branches, releases, tags, artifacts or workflows removed. |
| One observer failure could skip unrelated Windows controls | At r153 the orchestration change was only a proposal. |

The archive is the exact [ROADMAP.md at r152](https://github.com/nxway/nxmd/blob/748928160f6d6c7f4bf2d5b7c6f491b39cdd5b18/ROADMAP.md), Git blob `fa7220952e14916b932a93dccc97bafa5d3aa085`, 171,719 bytes, SHA-256 `bce4f1700f323e1996718a31424fb9fbaf89345d86301b7bb861369da2a8623a`. Read old relative links in that commit for the contemporary files. All original reviews and decision revisions remain in Git. No validation campaign was run for this documentation change.

## Verified housekeeping

On 14 December 2026 the owner approved only the 29 rows marked `delete proposal` in the [immutable r153 inventory](https://github.com/nxway/nxmd/blob/315ea0759e840a5308d81ccb12e9205519969666/docs/branches.csv). Its SHA-256 is `02620ac0bacd2a45b5fc1948d6f72cec1053c8a5670d1e0543f5d976ba1375c3`.

- Before deletion main was `315ea0759e840a5308d81ccb12e9205519969666`. All 29 remote tips matched and were ancestors of main. No open PR, active run, protected branch, ruleset, cross-tracking dependency or named workflow/script dependency required exclusion. The scan covered all 124 tips including 182 distinct workflow blobs. Sixteen matching local checkouts were clean. One was behind its remote with no extra commits. Local branches and worktrees were left intact.
- A dry run and one atomic push checked each advertised remote SHA against the approved deletion set. All 29 were removed, zero excluded. All 583 previously reachable commits and the complete reachable object set survived the batch. All 39 retain and 56 archive-first refs remained, including all 57 validation branches. Readback preserved three tags, three prereleases and six assets.
- [r154 inventory](https://github.com/nxway/nxmd/blob/7ec2a03f855a2cbfa8783234dfc6bcb01f8b167c/docs/branches.csv) records the first batch before its documentation commit. Main alone advances for documentation. `outside_main` counts commits beyond the pinned main. `exclusive` counts commits reachable only via that ref among heads and tags. `r153_class` identifies the original authorization group. `actions_items` counts artifacts by workflow head branch, which may differ from the product under test.

### Restorable Git archive

The owner handoff includes `NXMD-r153-archive-first-56.bundle` (33,058,245 bytes), SHA-256 `fe95759b0288d49e949d804fb364f89a43b282b41dc9470b4704374a9d71505a`. It contains exactly the 56 named heads with complete history and no prerequisites. An isolated bare repository with no alternates restored all 56 tip and tree IDs. Strict fsck passed. All 475 commits and 4,279 reachable objects matched. No default branch is assigned. Keep the bundle with its restore manifest in owner-controlled storage.

In an empty directory with the bundle, verify its digest and restore without touching a remote.

```sh
sha256sum NXMD-r153-archive-first-56.bundle
git init --bare restored.git
git -C restored.git bundle verify ../NXMD-r153-archive-first-56.bundle
git -C restored.git fetch --no-tags ../NXMD-r153-archive-first-56.bundle 'refs/heads/*:refs/heads/*'
git -C restored.git fsck --full --strict --no-reflogs
git -C restored.git for-each-ref --format='%(refname:strip=2) %(objectname) %(tree)' refs/heads
```

Compare with the supplied restore CSV. An unborn default HEAD notice is expected. The bundle contains Git history only.

### External evidence

Separate Actions inventory at deletion time, grouped by workflow head. All 2,036 listed items across 535 runs matched by ID, name, size, digest, creation, expiration and expiry status before and after the batch. Of these, 343 referenced removed names, 373 the 56 archived heads, 1,318 retained heads and two the v0.3 tag. Metadata checks cannot certify every payload or missing historical upload. The first listed expiry was 15 December 2026. Preserve required receipts separately before expiry.

The existing restricted custody path holds digest-verified copies of 26 identified encrypted observer archives and two transfer parts. No decryption, key export, permission change to existing records or public copy. The separate Actions register contains metadata and authenticated GitHub links only. It confers no additional access.

## Final housekeeping · CLOSED

On 14 December 2026 the owner approved exactly the 11 `approval required` rows of the [r154 inventory](https://github.com/nxway/nxmd/blob/7ec2a03f855a2cbfa8783234dfc6bcb01f8b167c/docs/branches.csv) (CSV SHA-256 `d9e8c56ab584f0fe4803a52ae908dc039919f0da41bb5c2205978deb18111c5b`). All 11 were retired in one atomic push after a dry run. The guard checked every advertised old SHA and refused unexpected updates. No other ref was changed.

- Each pinned survivor contained its recorded tip. No open PR, protection, ruleset, active run, dependent tracking ref or named workflow/script dependency required exclusion across 95 heads and 170 distinct workflow blobs. The local release branch already pointed to its survivor. The retired observer checkout contained only generated bytecode beyond the tracked files. Local branches and worktrees remain untouched.
- A fresh isolated restore verified all 56 archived heads and their trees, object set and strict integrity. Before and after the batch the remote refs reached the same 584 commits and 5,514 objects. All three tags, three prereleases, six assets and 2,036 Actions listings matched.
- Before retirement, restricted owner storage received all 86 listed artifact ZIPs (46,313,479 bytes, GitHub digests and ZIP CRCs verified) and run/job records for 28 runs, including one cancelled run with no artifact. The `r154-retirement` custody manifest SHA-256 is `2c93f00f891d94507bcd1c199c1b8e1f971f2bf749e25a7905c2a4a58e6d3493`. Encrypted evidence stays encrypted. A separate register retains three receipts on a surviving branch at an approved SHA and the two earliest-expiring artifacts.
- [r155 inventory](https://github.com/nxway/nxmd/blob/5f531ad2c3bbb393deff238af496d4a5f6e34eeb/docs/branches.csv) records the verified snapshot after retirement. It retains all 39 designated branches, 42 with exclusive work and three workflow dependencies, 84 in total including 49 validation branches. No further retirement is pending. The [current snapshot](branches.csv) also includes the retained CI branch, for 85 heads before the r156 documentation commit.

## Tags and public releases

Three tags and three published Windows x64 prereleases. At r153 all six downloaded assets matched the recorded GitHub SHA-256 digests and sizes. ZIP CRCs and the supplied checksums matched. The v0.2 asset supplies only a ZIP checksum. No release was rebuilt.

| Prerelease | Tag object → source | ZIP SHA-256 |
| --- | --- | --- |
| [v0.2.0-alpha](https://github.com/nxway/nxmd/releases/tag/v0.2.0-alpha) | Lightweight · `c8d3079261169e7bac0956c4b6fd1a5e604a10da` | `76ae0c65a9447a7d492e6864399bab897e1fb3eb700949e3d5fbbefa93a4050e` |
| [v0.3.0-alpha](https://github.com/nxway/nxmd/releases/tag/v0.3.0-alpha) | `588cb161c53a10b81efc383a36c28a21fcda7e13` → `5718e2fca9ba88a8e6fefe1c1227112b4ea768b6` | `ba54cb4c4a83a0a218409a8f97d6d12f3f8127eb3947f7e4983df17a2fb0552b` |
| [v0.4.0-alpha](https://github.com/nxway/nxmd/releases/tag/v0.4.0-alpha) | `ce0288affac4b16c598269488fe4d571040d971b` → `e510d16131981ba1e4b456ddcb6e51dac07cf362` | `221555e9acf7d23bbdc7318b830f6be3653fb891b1197b4fc0c76191bc28d542` |

## Branch lifecycle

1. Start a scoped branch from verified main. Normally one production milestone is active. Keep blocked or deferred work pinned and separate. Label experiments `research/` or `diagnostics/` and port only accepted changes.
2. Use short-lived `validation/` branches for drivers that cannot run on the product ref. The existing feature report can hold the product, driver and independent review SHAs, tests, package hashes, raw evidence custody and outstanding limits. Avoid parallel planning files.
3. At handoff preserve both failed and passing receipts before Actions retention expires. Keep sensitive raw captures encrypted under the approved custody path. A commit link cannot recover an expired artifact. Keep the ref when evidence is incomplete or a review depends on it.
4. For future approved archives, preserve non-main history with named refs in a verified Git bundle or equivalent durable store. Restore it in isolation and check every tip. Check artifact coverage separately. No tag or namespace change is implied.
5. Before any owner-approved removal, refresh heads, PRs, branch protections, dependent work, named links, workflow filters and the entire batch's reachability. Exclude changed or uncertain refs. Require the exact approved names and SHAs. Preserve main, tags and published assets. Never rewrite history.

## Validation inventory

[57 workflow files](../.github/workflows/) and [121 tracked script-tree entries](../scripts/) on main include helper sources, data and documentation. These are file counts, not a count of jobs per push.

| Class | Actual scope |
| --- | --- |
| Standard mandatory | [Windows release](../.github/workflows/windows.yml) on push, PR and dispatch. Locked editor, navigation, storage, release binary and projection checks. Package, PE and notice inspection, portable relocation, recovery ACL, footprint, product controls and their evidence. [Standalone dialogs](../.github/workflows/windows-dialog-smoke.yml) dispatch separately against the successful run and matching source. Preserve applicable locked Linux suites too. |
| Reusable product controls | The 25 top-level PowerShell files in scripts include [smoke dispatch](../scripts/windows-smoke.ps1), snapshot and copy helpers, editor, gestures, images, logging, recovery, selection, tables, links, search, IME, package, process comparison and trace drivers. [Split permissions](../scripts/acceptance/f2-recovery-acl.ps1), projection/storage/image tests and [fixtures](../tests/fixtures/) support them. A control already required in the standard suite remains required. |
| Reusable tooling | Package notices and offline icon generation in `scripts/windows-notices.py` and `brand-icons.py`. Disposable layout and table frame probes in the two top-level Rust scripts. [Storage benchmark](../examples/storage_bench.rs) is diagnostic. [Decoration controls](../.github/workflows/decoration-controls.yml) and `scripts/performance/decoration-edit.ps1` apply on the PERF-01 branch. |
| Observer qualification | [Default Procmon qualification](../scripts/footprint/), portable trace and Procmon scripts plus kernel ETW. The [explicit qualified ETW alternative](../scripts/etw-qualification/) (13 files) has its own pinned helpers and full same-host preflight. Preserve independent review of any observer changes. The default observer README records the original recipient certificate expiry on 24 December 2026. Check custody and validity before another capture. |
| Isolated historical experiments | 53 `f4-*.yml` workflows (52 branch-filtered pushes, two also dispatchable, plus the callable input-order workflow), [71 audit files](../scripts/audit/) and one F5 desktop baseline workflow. These cover targeted failure reproductions, attribution, lifecycle, replay and soak work. Retain the fixtures and original applicability. |
| Redundant orchestration | The manifest identifies one-use staging, rejection, qualification, replay and continuation branches. One-off release upload entry points are obsolete for future builds. The [Explorer continuation](explorer-integration-windows.md) illustrates repeated packaging and control plumbing. A redundant wrapper can contain the only copy of an assertion or driver. Preserve before considering retirement. |

The [distributed portable guide](portable.md#write-boundaries-and-validation) describes the early supplemental Process Monitor sample. For current validation the default qualified capture is mandatory. The historical optional wording cannot authorize a skip. The three guides copied from `docs/` by the packaging script are unchanged in this consolidation.

## Windows CI

The [release workflow](../.github/workflows/windows.yml) keeps the locked tests, packaging and source timings on the product checkout. The editor tests remain independent. One x64 ZIP feeds general native checks, footprint, four Find jobs and three Vault Search jobs. The PERF-01 branch condition stays in place. Each consumer requires the uploaded artifact ID, repository, run, archive digest and size, name, checked-out source, manifest, stamp, target, x64 header and executable digest. The [verifier](../.github/ci/package.py) records the driver workflow SHA separately. For PRs the tested merge commit can differ from the contributor's head.

- Package absence prevents launch. After upload, failed measurements still block acceptance but do not prevent consumers from collecting evidence. Read each job and the [gate summary](../.github/ci/gates.py). A missing or failed required result holds the run. A missing historical comparator remains a reported skip. Japanese input setup is best effort. The composition probe must succeed.
- Use the existing default qualified Procmon path or the explicitly dispatched qualified ETW path with its full same-host preflight. Preserve the existing destination and witness rules. Both default recordings must pass [indexed completion](../scripts/footprint/README.md#completion-contract), including post-exit activity. The general trace does not replace separately required migration, backup, publication or restart controls. Keep protected raw receipts separate from native results.
- On 30 December 2026 Sprint 7 custody checks passed local CMS round trips for both recipients and verified decryption and integrity of historical encrypted beta artifact 17640198434. Only the new public certificate and matching pin enter Git. [Preflight](../.github/ci/recipient.ps1) checks the public pin, validity and encryption tools before capture. The new recipient expires 28 February 2027 at 00:09:20 UTC. The previous recipient expired on 24 December 2026. Confirm owner custody before renewing, retain the previous key privately and never supply private material to CI.
- Dispatch [standalone dialogs](../.github/workflows/windows-dialog-smoke.yml) on the same SHA with the successful release run ID. Require that result separately. Retain the original failed run if any continuation is specifically authorized. Repeat applicable validation and verify the resulting package on accepted main.

### r156 verification

The [reviewed change](https://github.com/nxway/nxmd/commit/538d2a47bc2b1eef911a44de1be0587f4cdbf3c7) follows the [r154 proposal](https://github.com/nxway/nxmd/blob/7ec2a03f855a2cbfa8783234dfc6bcb01f8b167c/docs/repository.md#ci-proposal-for-separate-review). The independent reviewer confirmed parity, checked all nine authenticated release consumers and the [standalone dialogs](https://github.com/nxway/nxmd/actions/runs/49390720223), issued PASS and fast-forwarded main from `5f531ad`. The product, original control scripts, observer implementation, diagnostics and policy are unchanged.

Actionlint 1.7.12 passed. Offline comparison matched 28 release and three dialog commands. The actual aggregate rejected simulated package failure, failed observer qualification alongside native success, the inverse, and incomplete receipts. Eighteen offline package checks used a historical ZIP and API fixtures. The reviewer separately rejected 45 identity and 38 job/output cases. Adverse simulations were local. The hosted runs used the original assertions.

| Windows workflow | Artifact | ZIP SHA-256 | Executable SHA-256 |
| --- | --- | --- | --- |
| [Candidate 49386040043](https://github.com/nxway/nxmd/actions/runs/49386040043) | [16807387881](https://github.com/nxway/nxmd/actions/runs/49386040043/artifacts/16807387881) | `f5213df7953c08fa6f101dfbc33606ba6f6f3f7abb1bb0a26e1033bc837fea91` | `1642bdeac4ed2300d0a05859cf1ac732fb6b558b33809caba726d279657ced97` |
| [Main 49391717722](https://github.com/nxway/nxmd/actions/runs/49391717722) | [16807859233](https://github.com/nxway/nxmd/actions/runs/49391717722/artifacts/16807859233) | `dbdb59f842c1295e19ec3cc3458b7df7f5553b72c8db81a492155ddcc6b7085a` | `789e66308441919b3b4d0b6a183276a31e2176b425dbada6c8fb3d8d5cc9b59c` |

[Main dialogs](https://github.com/nxway/nxmd/actions/runs/49395451002) and independent post-integration verification passed. Both release runs passed all 12 applicable jobs on attempt one, with only the branch-specific decoration job skipped. Each Windows build recorded 347 ordinary test passes, three ignored occurrences and two successful explicit measurements. The locked Linux suites recorded 345 passes and four ignored occurrences on both the equivalent administrative tree and integrated main. Counts overlap across feature sets. Process comparison and Japanese IME ran in both workflows.

All nine consumers and the standalone dialog job in each run matched that run's original ZIP and EXE. The two EXEs differed at 24 bytes confined to timestamps and the CodeView identifier. Each passed its own default footprint on the same host as its qualification. Encrypted originals were verified privately. Candidate/main indexed qualification counts matched CSV at 46,865/88,569. Both saw all four canaries, exact saved bytes, 18/15 portable payload writes, 22/22 vault payload writes and zero unclassified destinations under the existing policy. These are default gate results for each measured interval only.

**Extended attribution remains UNVERIFIED.** Candidate Procmon included process exit. The main indexed PML and CSV matched at 157,565 rows but the PID 4568 export ended about 73 ms before exit. ETW also saw later fixture renames and three successful registry events (1,690, 1,698 and 24 bytes). The absolute registry destinations and responsible component are unresolved. Plausible unindexed headers receive no credit. Preserve the [existing scope distinction](b08-integration.md) and original observer requirements. This review grants no extended clearance or exception.

Retain [F4 monitoring](backlog.md#runtime-monitoring). Changes in handles/threads relative to pre-search idle after six dismissals and idle control at 250, 1,000 and 10,000 files were +3/+3, +11/+1 and +4/+0 on candidate, +13/+3, +8/+1 and +6/+3 on main. The largest main step held at 523 handles through the final four closes and idle. Candidate 100 KiB Find ended +9/+3, main +7/+1. The short observations leave individual owners and long-term bounds unresolved. See both runs for the complete series. No new exception or product change.
