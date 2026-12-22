# Working on NXMD

Read [ROADMAP.md](ROADMAP.md) first. It controls scope and order. Check [the engineering index](docs/README.md), applicable contracts and any narrower instructions. Archived mandates describe earlier decisions. Implementation is limited to the roadmap's authorized campaign. The r182 efficiency authorization is complete. Further production work requires owner direction.

## Before editing

- Verify remote main, target heads, ancestry, active holds and worktree state. Record the authorized scope, baseline, acceptance criteria and exclusions. Work on a dedicated branch with disposable vaults and profiles. Never use personal notes or live application data.
- Keep one accepted main and normally one active production milestone. A blocked candidate stays isolated. Identify research explicitly and port only reviewed changes. Keep temporary validation drivers separate from product history.
- Preserve native Rust/GPUI, local Markdown bytes, committed editor semantics, containment, portable storage, recovery and independent navigation contracts. Keep existing tests and assertions. No scope expansion or broad refactoring without owner approval.
- Reproduce suspected defects or state the uncertainty. Follow [change control](docs/backlog.md#change-control). Stop affected work for blockers. Do not reopen closed work on speculation.

## Delivering a change

1. The implementer validates the exact candidate. Run applicable locked suites, Windows checks and focused regressions. Report the diff, exact SHAs, run links, package and executable digests, actual results, skipped checks and remaining risks.
2. A different agent performs substantive independent engineering review and native functional validation. Check artifact identity and assertions. Reproduce critical measurements for performance work. Physical owner testing is optional for ordinary slices unless specifically required. Preserve stricter gates for architecture, storage, recovery and runtime safety.
3. Return FAIL, blockers, unresolved material deviations or a CONDITIONAL PASS requiring risk acceptance to the owner. Never self-accept. Green CI alone is insufficient.
4. Only with explicit integration authority, which may be granted in advance, may the independent acceptance agent integrate the exact passing feature. Recheck heads, complete diff, ancestry and production/test equivalence. Preserve contributor work and history.
5. Check resulting remote main and required post-integration validation. Authenticate each Windows executable independently, including its applicable footprint and exact-package dialogs. Record original failures even if a separate continuation passes. Hold closure and dependent integration on failure.

Update the affected roadmap entry and revision when scope changes, work blocks or closes. Link evidence and update the [ledger](docs/backlog.md) and current guides where needed. Keep product, driver and review commits distinct. Use [the branch retirement procedure](docs/repository.md#branch-lifecycle) before proposing cleanup. Keep unresolved records accessible.

The [performance gates](docs/performance-program.md) remain frozen. No automatic progression under past mandates. Require owner authorization for new work, risk acceptance, unrelated integrations, branch removal and publication. A documentation task confers no implementation authority.
