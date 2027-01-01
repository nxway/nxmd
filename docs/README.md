# NXMD engineering index

[Using NXMD](../README.md) · [Current plan](../ROADMAP.md) · [Working instructions](../AGENTS.md) · [Issues and decisions](backlog.md) · [Branches and CI](repository.md)

Use the roadmap for current status. A verdict in a dated report concerns its own subject, executable and workload. Read the later disposition even if an earlier submission says “blocked” or requests acceptance. The [frozen main roadmap](../ROADMAP-152.md) preserves the complete decision trail and original links.

## External drives and Windows icons

[SEC-01 · verified development build and remaining limitations](sec01.md) · [exFAT fix and icon comparison](external-drive.md) · [Prior audit](external-drive-checks.md)

## Sprint 7 development build

[Open File and Replace](everyday.md) · [Scope](s7-plan.md) · [Windows and storage receipts](s7-validation.md) · [Integrated development ZIP and hashes](s7-validation.md#integrated-build) · [Independent acceptance](s7-independent.md)

## Windows release

[NXMD 0.5 Beta](beta-notes.md) · [Install and upgrade](windows-install.md) · [Native gallery](beta/gallery.md) · [Measurements](beta/checks.md) · [Candidate validation](beta/validation.md) · [Independent review](beta/independent.md). [Published prerelease](https://github.com/nxway/nxmd/releases/tag/v0.5.0-beta) · [Release record](windows-release.md#publication) · [Independent public verification](beta/publication.md). The [0.4 alpha release](release04-validation.md) remains available.

## Contracts on main

[Everyday editing and organization](s6.md) · [Sprint 6 engineering record](s6-acceptance.md) · [Folder safety](evidence/s6/folder-design-review.md) · [Independent candidate review](evidence/s6/independent.md) · [Integrated verification](evidence/s6/integrated.md)

[Settings and customization](s5-settings.md) covers the portable preferences file, application palette, editor appearance and image destinations. See the [S5 engineering record](s5-completion.md) for acceptance and outstanding limits.

| Area | Start here | Related evidence |
| --- | --- | --- |
| Source and layout | [Architecture](architecture.md), [Live Preview](live-preview.md), [images](images.md) | [Foundation record](../ROADMAP-152.md#execution-order), [stabilization](stabilization.md) |
| Files and recovery | [Portable storage and upgrade](portable.md), [saving and recovery](reliability.md) | [F2 findings](../ROADMAP-152.md#f2-implementation-findings), [F4 recovery diagnosis](f4-b08-diagnosis.md) |
| Session publication | [B08 ownership and close](b08-publication.md) | [Independent review](b08-independent.md) → [integrated PASS](b08-integration.md) |
| Reading position | [Protected v5 and one-shot restoration](document-viewport.md) · [GDI investigation](viewport-gdi.md) | [Committed caret contract](document-caret.md) |
| Committed caret | [Protected v4 and measured viewport proposal](document-caret.md) | [Original independent FAIL](evidence/caret/verdict.md) → [Windows Move safety and integrated PASS](windows-move-safety.md#integrated-main) |
| Explorer | [Format, consent and lifetime](explorer-restoration.md) | [Integrated PASS](explorer-integration-review.md), [B13 original measurements](large-vault-switch.md) → [retirement and validation](b13-catalog-retirement.md) |
| Settings and workspace compatibility | [Settings guide](s5-settings.md), [implementation and package](s5-completion.md) | [Initial rejection](evidence/s5/review-0ceafea.md) · [corrective review](evidence/s5/review-25d54c3.md) · [native verdict](evidence/s5/native-25.md) · [integrated verification](evidence/s5/integrated.md) |
| Appearance | [C1.1 design and palettes](s5-visual-foundation.md), [brand sources](../assets/brand/README.md) | [Visual validation](s5-visual-validation.md) → [independent acceptance](s5-visual-independent.md) |
| H01 and H02 | [Trash and development package checks](h01-h02.md) | [Candidate PASS](evidence/maintenance/independent.md) · [Original hold](evidence/maintenance/integrated.md) · [Recording evidence](evidence/maintenance/footprint.md) · [Closure PASS](evidence/maintenance/footprint-review.md) |
| Windows distribution | [Release procedure](windows-release.md), [licenses](../THIRD_PARTY.md) | [Foundation prerelease](foundation-alpha.md), [v0.4 notes](search-navigation-alpha.md), [v0.4 validation](release04-validation.md) |

For current footprint requirements use the [validation inventory](repository.md#validation-inventory). The historical supplemental trace example in the portable distribution guide predates the mandatory gate.

## Search and navigation

The [navigation contract](architecture.md#document-navigation) applies across all five completed slices. The [S4 record](../ROADMAP-152.md#s4-acceptance-history) includes owner decisions and integrated packages.

| Slice | Behavior and review history |
| --- | --- |
| S4.1 | [Quick Open](s4-quick-open.md) · [independent review](s4-quick-open-independent.md) |
| S4.2 | [Find](s4-in-note-find.md) · [initial rejection](s4-in-note-find-independent.md) · [corrective retest](s4-in-note-find-corrective-retest.md) · [owner selection investigation](s4-find-owner-selection.md) |
| S4.3 | [Vault Search](s4-vault-search.md) · [independent rejection](s4-vault-search-independent.md) · [activation](s4-vault-search-activation.md) · [retest](s4-vault-search-corrective-retest.md) |
| S4.4 | [Local links](s4-local-links.md) · [engineering and live-fragment review](s4-local-links-engineering.md) |
| S4.5 | [History contract](architecture.md#navigation-history) · [independent rejections and final PASS](s4-history-independent.md) |

## Evidence library

- **Explorer chronology.** [Original verdict](explorer-independent.md) → [campaign](explorer-campaign.md), [footprint](explorer-footprint.md), [skipped checks](explorer-windows-continuation.md) → [candidate acceptance](explorer-campaign-review.md) → [main ledger](explorer-integration.md), [continuation](explorer-integration-windows.md) and [independent closure](explorer-integration-review.md).
- **F4.** [Protocol](f4-runtime-audit.md), [first results](f4-runtime-audit-results.md), [resumed audit](f4-resumed-audit-results.md), [independent observer rejection](f4-b08-independent.md) and [two completed soaks](f4-hosted-completion.md). Retain [current monitoring conditions](backlog.md#runtime-monitoring).
- **Input and rendering.** [Dispatch](f4-in01-dispatch.md), [RS-01 decision](f4-rs01-decision.md), [correction](f4-rs01-correction.md), [glyphs](f4-rs01-glyph-correction.md) and [layout blocks](f4-rs01-layout-blocks.md).
- **Lifecycle.** [Recovery windows](f4-lc01-correction.md), [independent review](f4-lifecycle-independent.md), [picker apartments](f4-lc02-correction.md), [Section attribution](f4-lc02-independent.md), [Open Vault](f4-open-vault-recents.md) and [independent review](f4-vault-independent.md).
- **Performance.** [Post-S6 efficiency results and executable identities](efficiency.md#results), [independent acceptance](evidence/efficiency/acceptance.md). [Frozen program](performance-program.md), [cumulative results](performance-program-report.md). [PERF-01 patch](gpui-decoration-capacity.md), [validation](gpui-decoration-validation.md), [review](gpui-decoration-independent.md), [selection timing](perf01-selection-timing.md). [PERF-02 implementation](perf02-exact-row-capacity.md), [review](perf02-independent.md), [integration disposition](perf02-integration.md).
- **Earlier evidence.** [Early validation and comparison caveats](validation.md), [retained evidence files](evidence/), [full-system harness](https://github.com/nxway/nxmd/blob/80283d71617217872e0d33121726cc6c9885ab47/docs/full-system-torture-test.md), [allocation research](https://github.com/nxway/nxmd/blob/a4ae70e64e192b2a39eb23a4c4251aa82067510c/docs/memory-ownership-profiling.md) and [workspace research](https://github.com/nxway/nxmd/blob/25d9e58b1da7d27f6a48b94bb511deedddf58b1f/docs/workspace-state-and-session-reliability.md).
- **Outside main.** The [held decisions](backlog.md#held-decisions) point to pinned window, historical Settings and PERF-03 reports. The [current inventory](branches.csv) identifies product, research, evidence and driver refs. See the [archival and retirement record](repository.md#verified-housekeeping). Git preserves committed files. Actions artifacts and private decryption keys have separate lifetimes.
