# nxmd — Repository working rules

Read `ROADMAP.md` before planning or implementing work. It is the authoritative milestone order, acceptance gates, and backlog policy. Read applicable project docs and narrower repository instructions as well.

- Verify current remote main and target branch heads; do not assume the roadmap's recorded SHA is still current.
- Work only on the owner-authorized milestone and scoped task. Later milestones are not authorization. Do not start a subsequent milestone automatically.
- Preserve native Rust/GPUI, local Markdown source bytes, storage/recovery safety, portable-by-design direction and existing tested editor behavior.
- For a new defect, reproduce or clearly label uncertainty, record severity and impact, and follow ROADMAP.md change control. Stop for confirmed release/milestone blockers. Backlog unrelated nonblocking issues. Do not silently expand scope or reopen completed work for speculation.
- Use a dedicated branch and disposable test vaults/profiles. Do not touch personal notes or live application data. Retain regression coverage; do not weaken assertions merely to pass CI.
- Report exact SHAs, actual tests and CI links, artifact provenance, residual risks, acceptance verdict and any unverified claims. A green build alone is not acceptance.
- Integration authorization may be granted in advance under the ordinary feature workflow. Release publication and unrelated branch merges require separate explicit authorization. Verify post-merge CI. Do not interpret authorization for a roadmap update as permission for implementation or release.
- Update ROADMAP.md milestone status, evidence, approved scope/order changes and revision log when work is accepted or blocked. Keep user-facing and engineering docs consistent with behavior. If a scope decision needs approval, propose it rather than silently rewriting the roadmap.
- Avoid broad refactoring unless the owner approves a justified, evidence-backed change to scope. Finish the current task before proposing more work.

## Ordinary features starting with S4.5

1. The implementer validates the exact candidate and submits its tests, native CI receipts, package provenance and limitations.
2. A different agent performs substantive independent engineering acceptance and native desktop functional validation. Physical owner testing is optional, primarily for subjective UX. Where the owner pre-authorizes integration, an independent PASS permits the acceptance agent to integrate that exact candidate without further confirmation. Closure requires successful post-integration validation. Return FAIL, a blocking defect, an unresolved acceptance-impacting deviation or a CONDITIONAL PASS requiring risk acceptance to the owner.

Critical architecture, storage, recovery and runtime-safety work retains stricter, proportionate gates. Every new feature and release publication still requires explicit owner authorization.

## Autonomous performance program

Follow the package order and ownership boundaries in the [performance ledger](docs/performance-program.md). For an authorized production package, the coordinator may proceed from measured implementation on a dedicated branch through exact-candidate validation, independent PASS, integration, and post-integration validation. Close each package before starting its production successor. The owner has authorized these transitions in advance.

A different reviewer must inspect the exact candidate, reproduce critical measurements and assess correctness. Keep the candidate, review, integrated production tree and post-integration Windows package identifiable. An implementation agent cannot issue the independent verdict on its own change. A missing independent reviewer, failed approved budget, correctness divergence, unresolved material regression, blocking defect, independent FAIL or conditional risk requiring acceptance returns the affected production work to the owner.

Isolated research may proceed alongside another package. Record unsuccessful experiments, skips and their justification. Production Undo replacement, general cold-layout redesign, major parser, document-model or search-index changes, and changes to storage, recovery or native lifecycle policy require separate owner approval. Preserve exact-byte oracles, all existing editor behavior, F4 monitoring and historical receipts. Other milestones and releases retain their existing authorization requirements.
