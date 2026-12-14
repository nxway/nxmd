# Repository consolidation · main r153

## What changed

| Before, main [7489281](https://github.com/nxway/nxmd/commit/748928160f6d6c7f4bf2d5b7c6f491b39cdd5b18) | After |
| --- | --- |
| 767 lines mixed the plan with candidate history and a long revision log | [Current roadmap](../ROADMAP.md) links to the [complete frozen copy](../ROADMAP-152.md). Relative links retain the same root. |
| B08 still appeared open in earlier summaries. A past mandate appeared to permit automatic performance work. | One [issue ledger](backlog.md), [engineering index](README.md) and [working instructions](../AGENTS.md) distinguish current decisions from records of past builds. |
| 124 heads, including 57 validation refs, with no common retirement list | Same refs, [one proposed manifest](branches.csv). No branches, releases, tags, artifacts or workflows removed. |
| One observer failure could skip unrelated Windows controls | Below is a proposal only. No orchestration, product or acceptance change. |

The archive is the exact [ROADMAP.md at r152](https://github.com/nxway/nxmd/blob/748928160f6d6c7f4bf2d5b7c6f491b39cdd5b18/ROADMAP.md), Git blob `fa7220952e14916b932a93dccc97bafa5d3aa085`, 171,719 bytes, SHA-256 `bce4f1700f323e1996718a31424fb9fbaf89345d86301b7bb861369da2a8623a`. Read old relative links in that commit for the contemporary files. All original reviews and decision revisions remain in Git. No validation campaign was run for this documentation change.

## Ref snapshot and cleanup proposal

Snapshot on 14 December 2026 **before** the documentation commit. Remote main was `748928160f6d6c7f4bf2d5b7c6f491b39cdd5b18`. No open PRs returned at inventory. The local consolidation branch is outside this snapshot. Refresh before any action.

The CSV is one row per remote head. `expected_head` is an immutable review pin. `in_main` means the tip and all ancestors are reachable from that main. `outside_main` counts commits in `main..tip`. `exclusive` counts commits reachable through this tip alone among the observed heads and tags. Git ancestry counts distinct objects, including merges. It cannot certify patch equivalence, acceptance or preservation of external artifacts. See a row's commits with `git log --oneline 7489281..<expected_head>` and the change set with `git diff --stat 7489281...<expected_head>`.

- **34 reachable** including main. **90 outside** main, spanning 233 distinct additional commits. Of those 90 refs, 68 have individually exclusive commits. Some of the other 22 share the same history with each other. Removing a set together can lose history even when each individual count is zero.
- **Retain 39.** Main, four workflow-dependent refs (F4 audit, vault-package control, F5 and PERF-01), blocked and deferred lines with supporting drivers, research baselines and reusable observer or diagnosis evidence.
- **Archive first 56.** Preserve in place until an owner-approved archive covers the commits, failed runs, drivers and dependencies. Forty-two have individually exclusive commits. This category includes historical one-off publishing workflows. Do not execute those to archive them.
- **Delete proposal 29.** Only merged tips outside the retained set. The union of reachable commits is unchanged if this whole proposed set is excluded from the snapshot. No deletion approved or performed. Historical names in old reports remain identifiable by their exact commits.
- The 57 `validation/` entries comprise 21 retained and 36 archive-first refs. The manifest includes other evidence under acceptance, verification, diagnostic, research, operation and feature names. Preserve the independent review chain and treat a driver as distinct from the binary it exercised.

## Tags and public releases

Three tags and three published Windows x64 prereleases. All six downloaded assets matched the recorded GitHub SHA-256 digests and sizes. ZIP CRCs and the supplied checksums matched. The v0.2 asset supplies only a ZIP checksum. No release was rebuilt.

| Prerelease | Tag object → source | ZIP SHA-256 |
| --- | --- | --- |
| [v0.2.0-alpha](https://github.com/nxway/nxmd/releases/tag/v0.2.0-alpha) | Lightweight · `c8d3079261169e7bac0956c4b6fd1a5e604a10da` | `76ae0c65a9447a7d492e6864399bab897e1fb3eb700949e3d5fbbefa93a4050e` |
| [v0.3.0-alpha](https://github.com/nxway/nxmd/releases/tag/v0.3.0-alpha) | `588cb161c53a10b81efc383a36c28a21fcda7e13` → `5718e2fca9ba88a8e6fefe1c1227112b4ea768b6` | `ba54cb4c4a83a0a218409a8f97d6d12f3f8127eb3947f7e4983df17a2fb0552b` |
| [v0.4.0-alpha](https://github.com/nxway/nxmd/releases/tag/v0.4.0-alpha) | `ce0288affac4b16c598269488fe4d571040d971b` → `e510d16131981ba1e4b456ddcb6e51dac07cf362` | `221555e9acf7d23bbdc7318b830f6be3653fb891b1197b4fc0c76191bc28d542` |

## Branch lifecycle

1. Start a scoped branch from verified main. Normally one production milestone is active. Keep blocked or deferred work pinned and separate. Label experiments `research/` or `diagnostics/` and port only accepted changes.
2. Use short-lived `validation/` branches for drivers that cannot run on the product ref. The existing feature report can hold the product, driver and independent review SHAs, tests, package hashes, raw evidence custody and outstanding limits. Avoid parallel planning files.
3. At handoff preserve both failed and passing receipts before Actions retention expires. Keep sensitive raw captures encrypted under the approved custody path. A commit link cannot recover an expired artifact. Keep the ref when evidence is incomplete or a review depends on it.
4. For a future approved archive, preserve non-main history with named refs in a verified Git bundle or equivalent durable store. Restore it in isolation and check every tip. Check artifact coverage separately. No tag or namespace change is implied.
5. Before any owner-approved removal, refresh heads, PRs, branch protections, dependent work, named links, workflow filters and the entire batch's reachability. Exclude changed or uncertain refs. Require the exact approved names and SHAs. Preserve main, tags and published assets. Never rewrite history.

## Validation inventory

[57 workflow files](../.github/workflows/) and [121 tracked script-tree entries](../scripts/) on main include helper sources, data and documentation. These are file counts, not a count of jobs per push.

| Class | Actual scope |
| --- | --- |
| Standard mandatory | [Windows release](../.github/workflows/windows.yml) on push, PR and dispatch. Locked editor, navigation, storage, release binary and projection checks. Package, PE and notice inspection, portable relocation, recovery ACL, footprint, product controls and their evidence. [Standalone dialogs](../.github/workflows/windows-dialog-smoke.yml) dispatch separately against the successful run and matching source. Preserve applicable locked Linux suites too. |
| Reusable product controls | The 25 top-level PowerShell files in scripts include [smoke dispatch](../scripts/windows-smoke.ps1), snapshot and copy helpers, editor, gestures, images, logging, recovery, selection, tables, links, search, IME, package, process comparison and trace drivers. [Split permissions](../scripts/acceptance/f2-recovery-acl.ps1), projection/storage/image tests and [fixtures](../tests/fixtures/) support them. A control already required in the standard suite remains required. |
| Reusable tooling | Package notices and offline icon generation in `scripts/windows-notices.py` and `brand-icons.py`. Disposable layout and table frame probes in the two top-level Rust scripts. [Storage benchmark](../examples/storage_bench.rs) is diagnostic. [Decoration controls](../.github/workflows/decoration-controls.yml) and `scripts/performance/decoration-edit.ps1` apply on the PERF-01 branch. |
| Observer qualification | [Default Procmon qualification](../scripts/footprint/) (6 files), portable trace and Procmon scripts plus kernel ETW. The [explicit qualified ETW alternative](../scripts/etw-qualification/) (13 files) has its own pinned helpers and full same-host preflight. Preserve independent review of any observer changes. The default observer README records the original recipient certificate expiry on 24 December 2026. Check custody and validity before another capture. |
| Isolated historical experiments | 53 `f4-*.yml` workflows (52 branch-filtered pushes, two also dispatchable, plus the callable input-order workflow), [71 audit files](../scripts/audit/) and one F5 desktop baseline workflow. These cover targeted failure reproductions, attribution, lifecycle, replay and soak work. Retain the fixtures and original applicability. |
| Redundant orchestration | The manifest identifies one-use staging, rejection, qualification, replay and continuation branches. One-off release upload entry points are obsolete for future builds. The [Explorer continuation](explorer-integration-windows.md) illustrates repeated packaging and control plumbing. A redundant wrapper can contain the only copy of an assertion or driver. Preserve before considering retirement. |

The [distributed portable guide](portable.md#write-boundaries-and-validation) describes the early supplemental Process Monitor sample. For current validation the default qualified capture is mandatory. The historical optional wording cannot authorize a skip. The three guides copied from `docs/` by the packaging script are unchanged in this consolidation.

## CI proposal for separate review

In the current build job, the trace precedes tables and other functional steps. A failed observer can skip 13 steps even after upload. Find and Vault Search already consume the package when present and the workflow was not cancelled. No workflow changes are part of this proposal.

1. **Keep one build.** Emit the tested package once. Bind repository, run, artifact, source and driver SHAs, archive digest, x64 identity, manifest, stamp and executable digest. Check each consumer before launch. Keep source-bound measurements on the product checkout. Never override GitHub's SHA or edit manifests to make a replay fit.
2. **Separate consumers after successful packaging.** Extend the existing search pattern to functional checks and footprint on independent disposable runners. Keep the standalone dialog workflow and its successful-run prerequisite. Preserve existing exact-package continuations only where specifically authorized.
3. **Account for every control.** Retain all seven table cases, catalog and Find timings, Quick Open sizes, links and both junction cases, native smoke, LF/CRLF, spaces, wrapping, selection and clipboard, process samples, IME, Find and Vault Search matrices. Label an expired optional comparator or unavailable Japanese profile accurately. Never convert missing evidence into an exercised pass.
4. **Fail closed.** Qualify before tracing, keep same-host controls, positive writes, all required canaries, process identity, lifetime, loss and unknown-event checks, exact bytes and destination rules. Preserve separately required migration, backup, publication and restart coverage. Retain encrypted originals and failures. Missing attribution holds the affected decision.
5. **Aggregate without masking failures.** Report each gate, original failure, continuation, skip and reason by executable. A functional success cannot clear a failed footprint. Prove parity against the existing step list and adverse controls before replacing any orchestration. Keep independent and post-integration verification.
