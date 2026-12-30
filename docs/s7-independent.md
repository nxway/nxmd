# Independent Sprint 7 review

**Candidate** [7d031b2](https://github.com/nxway/nxmd/commit/7d031b25f3900cd0e4660112152693159cff0a63) · [Complete change from accepted main](https://github.com/nxway/nxmd/compare/487c95790f8ea3c72ed75345b2684c715e2dc2d8...7d031b25f3900cd0e4660112152693159cff0a63) · [Original Windows ZIP](https://github.com/nxway/nxmd/actions/runs/52649301326/artifacts/18199087147)

**Independent candidate verdict · PASS · 30 December 2026.** The exact reviewed implementation may integrate with verified evidence-only documentation. Validate the resulting main build separately before closure. Existing VIEWPORT-VAL-02 and physical display holds and PERF-03 deferral remain intact. No release authorization.

| Artifact | SHA-256 |
|---|---|
| ZIP | `fa819a9245b0ce0355043f571eed5eb6434e091041721359526b44c99857ced7` |
| nxmd.exe | `06c02cecbc8a281c6e21baa99a5e886f37740fb737483ecf73ffb0661237a481` |

## Scope and challenge

I reviewed startup routing, Windows identity and handoff, the single-file authority, checked replacement and draft ownership, session exclusions, navigation, focus, recovery and literal replacement in the same live editor. The existing lock remains authoritative. Local message endpoints check process image path, user, session and integrity, then independently validate the path at the receiver. These checks provide process and path authentication within Windows. A committed hit needs matching revision, range, active owner and a complete painted source preview. Composition and clipped or stale previews cannot authorize an edit. The reviewed fractional-DPI correction compares actual edges without loosening the bounds.

My [original independent run](https://github.com/nxway/nxmd/actions/runs/52647870469) on 3e9ea25 remains failed. After an occupied copy path and Escape the workspace took focus, preventing keyboard copy. A real GPUI pointer regression failed before the fix and passed afterward. I challenged the analogous Inspect disk path, which also failed and was corrected. A separate first-frame grid missed both lines of the disk preview. The retained first and exception frames were identical, with 48 colors and 2,778 nongraphite pixels. All 1,015 grid sites sampled only the background. The corrected probe keeps both lines and the same grid, adds eight lines and checks full-raster ink on the same first frame. It measured 17 sampled colors and 11,645 ink pixels across 120 rows.

## Exact-package evidence

- Verified SHA-256, CRCs, manifest, x64 PE, matched executable hash and source before [my Windows run](https://github.com/nxway/nxmd/actions/runs/52651138234). [Isolated driver](https://github.com/nxway/nxmd/commit/c2c9c54f863353329c6a8d1784b44a3385e9e9c7) consumed existing packages. It changes no product source.
- [Editing](https://github.com/nxway/nxmd/actions/runs/52651138234/artifacts/18198658102) and [safety](https://github.com/nxway/nxmd/actions/runs/52651138234/artifacts/18199268444) passed all 15 cases. I verified cold and concurrent file arguments, in-app paths, duplicate and second-installation routing, draft, selection and Undo across handoff, restart, exact session and Markdown bytes, replacement, cancellation, conflict inspection, reload, copy and close vetoes. Narrow pointer replacement and native Japanese IME field composition through keyboard events, explicit commit, Undo and Escape cancellation passed. The driver uses executable-plus-argument activation and never changes Windows associations. Native evidence is 96 DPI.
- Independently checked indexed coverage, retained ciphertext digests, write destinations and positive payloads in the [default](https://github.com/nxway/nxmd/actions/runs/52649301326/artifacts/18199652509) and [standalone](https://github.com/nxway/nxmd/actions/runs/52651458438/artifacts/18198992714) traces. PML and CSV matched at 146,846 and 165,611 rows, each exit preceding a terminal witness. Reclassification of 137 and 128 scoped rows found no unclassified destinations. Both had three registry sets matching ETW. The supplemental scope rejected 12 negative fixtures. No sibling access, enumeration or subscription was observed among 10,000 neighbors during direct restart, draft review, autosave and exit. Preliminary crash and handoff were independent controls outside the measured interval.

- Checked locked Linux and [Windows validation](https://github.com/nxway/nxmd/actions/runs/52649301326), the three corrected focused regressions, all 11 release artifact digests and CRCs, nine same-run package bindings and separate standalone trace and [dialog](https://github.com/nxway/nxmd/actions/runs/52652756899/artifacts/18200391554) bindings. Native smoke, recovery, tables, links, Quick Open, selection, comparison, IME, four Find sizes, three Vault Search sizes, aggregate and dialogs passed. Branch-only decoration controls remained inapplicable.

## Resource comparison

[Paired receipts](https://github.com/nxway/nxmd/actions/runs/52651138234/artifacts/18199861514) used one 96 DPI Windows worker, matched viewport and document, fresh installations, 0.5 → candidate → candidate → 0.5. Two warmups and eight timed actions per process, 16 per build.

| Median | 0.5 Beta | Candidate |
|---|---:|---:|
| Window handle observed, ms | 172.29 | 184.70 |
| Type through exact clipboard check, ms | 224.50 | 225.11 |
| Find paste through match ink, ms | 83.90 | 84.72 |
| Private commit after idle, MiB | 35.05 | 34.53 |
| CPU time in ten idle seconds, ms | 85.94 | 54.69 |

Timing includes driver overhead. Window detection polls every 70 ms. With 10 versus 10,000 siblings, median private commit was 35.49 versus 35.47 MiB. The two launches per size reached verified source copy at 1.64 versus 1.62 seconds with fixed setup waits. These short samples establish no material regression under these controls and do not predict daily resource use.

The [first build](https://github.com/nxway/nxmd/actions/runs/52647870469/artifacts/18197929620) reached +8 handles after 30 and 40 cycles, +1 by 60 seconds after the last close. On the corrected candidate, warm → 50 closes → 90 seconds later measured 353 → 359 → 360 handles, 14 → 12 → 12 threads, 19 → 22 → 22 USER, constant 52 GDI and 35.28 → 41.95 → 41.96 MiB private. No F4 trigger or W2 breach on the candidate. Both additional resolved files were fonts from the first cycle onward. No resolved handle to the closed parent or file remained. Some object classes remain unattributed. Retain the first observation and all F4 monitoring conditions.

## Independent post-integration confirmation

**PASS** on [93639a2](https://github.com/nxway/nxmd/commit/93639a2ea93529956c9f9c23b691bc33bef548bf), the ordinary two-parent merge of accepted 487c957 and evidence tip deb03e4. I verified the latter's tree matches the merge exactly. Against the accepted candidate only the roadmap and documentation changed. No validation-driver or supplemental workflow entered main.

- Verified [integrated package](https://github.com/nxway/nxmd/actions/runs/52653458239/artifacts/18200631896) against its own source, run and artifact metadata. All 18 members accounted for, including reconstructed distribution guides. Twenty-three differing executable bytes were confined to PE timestamps and the CodeView GUID. Executable code and resources match. The new executable received its own validation.
- I verified Linux and Windows locked suites, [Windows aggregate](https://github.com/nxway/nxmd/actions/runs/52653458239), 11 release artifact checksums and CRCs, IME and functional receipts, [standalone trace](https://github.com/nxway/nxmd/actions/runs/52655088608) and [dialogs](https://github.com/nxway/nxmd/actions/runs/52656493116/artifacts/18202670397) on that same archive. Both observers qualified and recorded indexed exits, later terminal witnesses and matching PML/CSV counts. All 135 and 130 scoped rows classified with registry counts matching ETW.
- [My integrated Windows run](https://github.com/nxway/nxmd/actions/runs/52654838172) repeated the 15 editing and safety cases without changing their scripts. Both [editing](https://github.com/nxway/nxmd/actions/runs/52654838172/artifacts/18200178776) and [safety](https://github.com/nxway/nxmd/actions/runs/52654838172/artifacts/18201016481) passed with matched case and oracle counts. The paired performance and 50-close results remain candidate evidence. No new hardware, endurance, shell-association, or unrelated acceptance claims.
