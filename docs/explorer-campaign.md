# Per-vault Explorer acceptance continuation

## Product and driver boundaries

The work order in [revision 149](https://github.com/nxway/nxmd/commit/bea725e8d73a80094dbbe0348283be28919a42c4) preserved accepted main `5f1c18e18b6849b4d101412f15b25f4d24bd438f`, the [original submission](https://github.com/nxway/nxmd/commit/a09dccd409f235deefa97b9e605e4b4ebcb98666) and its [independent decision](explorer-independent.md). No shipping code changed for this continuation.

- [Product](https://github.com/nxway/nxmd/commit/a0b0a9e6b902d672546faaeaddd55431db723081) · [Windows x64 archive 16726132275](https://github.com/nxway/nxmd/actions/runs/49233302846/artifacts/16726132275)
- ZIP SHA-256 `075e78e66abfabfbbe8db788862f30f041054d2c0340d15f34734f5c0973f45b`
- Executable SHA-256 `211675450418a62be1264993c5e4cb20a6d106bd19fb9b065cecae9cdcee50f0`

Checked GitHub run, artifact, source, digest and byte count. Rechecked ZIP integrity, package manifest, AMD64 PE header, executable hash, required distribution material and exact commit stamp against the downloaded archive. No manifest or workflow identity substitutions. Drivers, measurement builds and offline analysis stay outside the product tree.

## Gate ledger

| Gate | Evidence |
| --- | --- |
| Reader, publication, storage, editor, navigation | [Original candidate evidence](explorer-restoration.md) and [independent probes](explorer-independent.md) retained. No code change. |
| Older readers | [Released and B08 refusal](https://github.com/nxway/nxmd/actions/runs/49231286441) for populated and empty profiles. |
| Focused native | [First campaign](https://github.com/nxway/nxmd/actions/runs/49234511169) includes passing standalone dialogs and migration. Retain the two incomplete UI controls and [successful corrected observations](https://github.com/nxway/nxmd/actions/runs/49234835714) separately. |
| Skipped Windows checks | [All 13 steps](explorer-windows-continuation.md) passed across [seven jobs](https://github.com/nxway/nxmd/actions/runs/49362710873). Includes the live Japanese profile, original Stage 2 comparator, seven table fixtures, launch and native smoke, both line endings, spaces, selection and clipboard, links including both live junction cases, Quick Open at three sizes, and the two release-mode test measurements. |
| Qualified observer and destinations | [Independent offline footprint PASS](explorer-footprint.md) on the [new acquisition](https://github.com/nxway/nxmd/actions/runs/49364374763). Both official workflow failures remain. [Validation-only scoring correction](https://github.com/nxway/nxmd/commit/c01e39e5714c6618fed6e2109b900ff61766e96b). No additional acquisition was necessary for this product. |
| Large-vault comparison | [Same-host shipping and isolated phase probes](large-vault-switch.md) demonstrate a shared catalog teardown stall. Preserve B13 as P2. No Explorer-specific correction justified. |
| Combined independent acceptance | [PASS on a0b0a9e](explorer-campaign-review.md). See the [subsequent integration evidence](explorer-integration.md) for the separate main gate. |

## Monitoring

Keep F4 thresholds. In particular retain the +3 Quick Open thread step on the smallest fixture, sampled without an idle plateau. Neither worker ownership nor persistent growth follows from this short control. The historical formatted-window startup comparison is slower in all three pairs against Stage 2. That comparison spans multiple changes and has no Explorer-specific timing gate. B08 stays closed with the original startup anomaly, external-writer race, synchronous storage, native teardown and extended attribution limits retained. S5.2 remains blocked with IA-01 and IA-02 closed and all 476 primary and 24 supplemental observations intact. No footprint exception, picker change, PERF-03 resumption or release.
