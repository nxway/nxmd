# S5.2 independent corrective review · 13 December 2026

**IA-01 PASS · IA-02 PASS · Engineering PASS · Windows native functional PASS.** This review covers the two corrections. Footprint has a separate decision. No integration or release took place.

## Identity and scope

[Remote refs](refs.tsv) showed main `fb2ab6663900d28e6987aeab59255ffeb7099e46` and feature `d169eec386e68a44841255f626c7720983fa7ff8`. Main and the rejected candidate `c9eaac8323d6b119ffbc38bed9f9a90eb582da69` are ancestors of corrective source `20db44feb1e19282c353d400d381d921fbf3989d`. Only docs and ROADMAP changed from correction to evidence record.

I independently downloaded [artifact 16652400263](https://github.com/nxway/nxmd/actions/runs/49056082516/artifacts/16652400263) through GitHub. All 18 ZIP entries passed CRC. [Metadata](package-metadata.json), commit.txt, package.json, SHA256.txt and x64 PE headers agree. The unsigned 0.4.0-alpha executable has no certificate table. [Verification results](archive-and-restart.json).

- ZIP, 7,257,868 bytes, SHA-256 `e778fcae41a8d3c6351422a52a76af54cbd55a408f4416e5f84d6a859104b22e`.
- EXE, 18,665,984 bytes, SHA-256 `bd93cf81039752ee86f5ba628e3d5ba02c9b6753e81739361ba53a96f7a8cab5`.

The [product correction](https://github.com/nxway/nxmd/commit/a53ee4fd2d986428f0b269608be2aad2812f911d) changes only the object and string readers, preview retirement and tests under src. The next commit alters validation scripts. The production paths for settings publication, session, notes, recovery and the editor remain unchanged.

## Independent controls

- [Rejected](rejected.log) and [corrected](fixed.log) detached builds used the retained rejection patch with the existing strengthened disk-color assertion. On rejection 15 passed and 3 failed. The four malformed settings representations allowed replacement, the three imports mutated the draft, the explicit Save gesture replaced the array, and the surviving disk view stayed Bright. On correction 21 passed, including three candidate regressions. Both runs passed the original 85 other invalid settings and 85 invalid imports. The inclusive size limit, stale and deleted files, substituted directories, Unix redirects and no-clobber export passed. The [unpatched candidate](navigation.log) passed 82 navigation-enabled app tests with two ignored. These counts overlap.
- [Extra tests](decoded.log) checked 142 settings and 134 import mutations. They include 129 duplicate keys spelled with equivalent JSON escapes, every missing outer key, every color with the wrong RGB or RGBA width and non-string choices. These overlap earlier categories. All settings stayed protected under default and temporary Bright. Every failed import left a distinct whole draft and input bytes unchanged. The 12 choice/base combinations round-tripped across settings and theme paths, accounting for imports selecting Custom. An external write survived failed Save with the temporary override intact.
- In [theme.rs](https://github.com/nxway/nxmd/blob/20db44f/src/theme.rs#L43), the map visitor keeps live entries so decoded duplicates reach the derived readers. [Settings](https://github.com/nxway/nxmd/blob/20db44f/src/ui/settings.rs#L12) decodes strings before enum conversion. Both entry points enforce object shape and version before assigning state. The portable owner still bounds input at 64 KiB, stages and flushes beside the target, and checks prior bytes before publication. A racing writer after comparison remains possible.
- The [close callback](https://github.com/nxway/nxmd/blob/20db44f/src/ui.rs#L161) retires the panel only after all save vetoes clear. Cancel and successful Save share teardown. The effective store choice includes any live override. A failed Save leaves the preview open. This path does not write preferences.
- The fresh GPUI replay edited and retired all 61 swatch fields. Comparing the catalogue with accepted main confirmed 156 matching built-in values. Reuse [the earlier independent review](https://github.com/nxway/nxmd/blob/d169eec/docs/s5-settings-independent.md) for unaffected functionality and historical findings, including the original six Find failures and subsequent passing assertions.

## Exact-package native checks

[One hosted Windows job](https://github.com/nxway/nxmd/actions/runs/49144902566/job/151178171903) passed eight controls on [validation-only source 9809285](https://github.com/nxway/nxmd/tree/9809285e84c7b2f875bc63f0c49463951453ee68). The job fetched the original artifact by ID without rebuilding. [Native ZIP 16688779206](https://github.com/nxway/nxmd/actions/runs/49144902566/artifacts/16688779206) · [independent offline checks](native.json). I checked executable identity and DPI on 63 frame records and re-read 80 × 40 pixels per auxiliary frame in 32 images. All sampled pixels agreed with the live readings. This was a hosted 96 DPI desktop.

The malformed settings and import matched the rejected inputs byte for byte. The Save screenshot shows Dark selected, protected original warning and disabled Save. Ctrl+S preserved the original. Escape restored Graphite. The failed Import screenshot shows Custom selected with Graphite base, unchanged canvas and an error. Explicit draft export matched all 61 colors, base and version. Sharing denial displayed error 5 and retained the Bright preview. Cancel restored saved Dark. RGB 256 was rejected, then #122238 survived Save and restart. Source SHA-256 stayed `06010e815ab835936a6c2de4bcadb4bce927caf0b2ea7054d431e402f5fdf8b2` and no new drafts remained.

| Effective startup | PID | Disk after veto | Disk after Cancel | Both in preview | Both after accepted close |
|---|---:|---|---|---|---|
| Default Graphite | 8136 | FAFAFA | 171717 | FAFAFA | 171717 |
| Temporary Dark | 8428 | FAFAFA | 202020 | FAFAFA | 202020 |
| Saved Dark | 3832 | FAFAFA | 202020 | FAFAFA | 202020 |
| Saved Dark overridden by Graphite | 7940 | FAFAFA | 171717 | FAFAFA | 171717 |

Each process had distinct workspace, Disk version and Recovered draft handles. The external source stayed exactly `external`. The retained checkpoint contained `originalx` and kept its per-run hash from before the final preview through exit. Preferences remained absent or byte-identical to the explicit Dark save. The [prior native failure](https://github.com/nxway/nxmd/actions/runs/49056265661/artifacts/16651438466) remains separate.

## Recovery restart

The [failed release job](https://github.com/nxway/nxmd/actions/runs/49056082516/job/150896368493) remains failed. The [original receipt](https://github.com/nxway/nxmd/actions/runs/49056082516/artifacts/16652475011) recorded refusal before editing on split permissions. After permissions were restored the clipboard still held the seeded sentinel at the 150 ms check, with one retained draft counted. This does not establish restarted editor text, source loss or cause. The [separate native job](https://github.com/nxway/nxmd/actions/runs/49057234707/job/150900163678) passed on the same package with byte-identical ACL script and deadlines. Its [receipt](https://github.com/nxway/nxmd/actions/runs/49057234707/artifacts/16652341685) records `before`, autosave of `beforey`, two clean restarts and recovery of `beforeyz`. The script checks the original pending checkpoint and external source. Both downloaded JSON records matched the retained evidence. The overall continuation workflow has a separate failed observer step. No physical display, long-run resource or new F4 claim follows.

## Replay

From a clone containing the referenced commits, including validation refs, obtain the four unmodified GitHub artifact ZIPs by ID while retained. The second Python program needs Pillow. The [validation patch](native-replay.patch) shows changes to the earlier native scripts from d47978ea. The [validation job](native-workflow.yml.txt) gives the exact commands. Use isolated Windows profiles.

```sh
python3 verify.py 16652400263.zip 16652475011.zip 16652341685.zip
python3 -B verify_native.py 16688779206.zip
```

Run the following in a fresh detached checkout of each product SHA with EVIDENCE pointing to this directory. The first command sequence should reproduce 3 failures on c9eaac8 and 0 on 20db44f. Use a separate untouched 20db44f checkout for the remaining commands. Each run here rebuilt nxmd with incremental compilation disabled, serially sharing a locked dependency cache and target under the storage budget. The red and green test executables had distinct hashes.

```sh
export CARGO_INCREMENTAL=0
git apply "$EVIDENCE/replay.patch"
cargo test --locked --offline --features navigation-tests --bin nxmd settings::tests:: -- --nocapture --test-threads=1

# In the additional clean candidate checkout
cargo test --locked --offline --features navigation-tests --bin nxmd
git apply "$EVIDENCE/decoded.patch"
cargo test --locked --offline --features navigation-tests --bin nxmd independent_decoded_keys_and_transaction_boundaries -- --nocapture
```
