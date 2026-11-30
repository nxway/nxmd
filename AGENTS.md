# nxmd — Repository working rules

Read `ROADMAP.md` before planning or implementing work. It is the authoritative milestone order, acceptance gates, and backlog policy. Read applicable project docs and narrower repository instructions as well.

- Verify current remote main and target branch heads; do not assume the roadmap's recorded SHA is still current.
- Work only on the owner-authorized milestone and scoped task. Later milestones are not authorization. Do not start a subsequent milestone automatically.
- Preserve native Rust/GPUI, local Markdown source bytes, storage/recovery safety, portable-by-design direction and existing tested editor behavior.
- For a new defect, reproduce or clearly label uncertainty, record severity and impact, and follow ROADMAP.md change control. Stop for confirmed release/milestone blockers. Backlog unrelated nonblocking issues. Do not silently expand scope or reopen completed work for speculation.
- Use a dedicated branch and disposable test vaults/profiles. Do not touch personal notes or live application data. Retain regression coverage; do not weaken assertions merely to pass CI.
- Report exact SHAs, actual tests and CI links, artifact provenance, residual risks, acceptance verdict and any unverified claims. A green build alone is not acceptance.
- Never merge into main, publish a release, or merge unrelated branches without explicit owner authorization. Verify post-merge CI. Do not interpret authorization for a roadmap update as permission for implementation or release.
- Update ROADMAP.md milestone status, evidence, approved scope/order changes and revision log when work is accepted or blocked. Keep user-facing and engineering docs consistent with behavior. If a scope decision needs approval, propose it rather than silently rewriting the roadmap.
- Avoid broad refactoring unless the owner approves a justified, evidence-backed change to scope. Finish the current task before proposing more work.
