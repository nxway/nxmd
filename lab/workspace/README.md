# Workspace reliability research · reproduction

[Engineering report](../../docs/workspace-state-and-session-reliability.md) · 13 December 2026 · Research only. The accepted product, tests and production CI remain unchanged. The S5.2 record is on a different branch. Never use these probes on a real installation, vault or desktop with unrelated work open.

## Provenance

- Research base fb2ab6663900d28e6987aeab59255ffeb7099e46. The diff from the accepted build 1fde5d41b045b2d3ab277cf43a7e2f88d8262f7f contains three documentation files only. [Exact package](https://github.com/nxway/nxmd/actions/runs/48983521923/artifacts/16620961616) is pinned in the report and shipping.yml.
- [Corrective independence record](https://github.com/nxway/nxmd/tree/63f484a1cc041a0f67f52eac4ec7fee8ac6682ef/docs/evidence/s52/corrective-independent) includes red and green controls, native acceptance, original failed receipts, sanitized occurrence rows and a replay for public data. A copy is under independent in the download. Run python3 -B review.py from its footprint folder. It cannot confer compliance.
- [Native jobs](https://github.com/nxway/nxmd/actions/runs/49144975792) at 3ee89ab68ea7be6da7c0b254391eb6a9dd161565. [First NTFS run](https://github.com/nxway/nxmd/actions/runs/49145483778) at 9b10ad94f277be077df8e9cfbb5e9729293d3904 timed out. [Bounded NTFS run](https://github.com/nxway/nxmd/actions/runs/49146116434) at d956b3ccce7ac672ce1ebd051f7a486f5eac00bf. The validation-only refs install the corresponding YAML as the Windows workflow. Neither is an integration source.
- [Archive IDs and SHA-256](results/archives.json). The original hashes were verified after download. shipping.json retains the control states, clocks, original session JSON strings, fixture hashes and synthetic drafts. The projection omits runner identifiers, ACL strings and host inventory beyond measurement needs. No decrypted system capture or credentials are distributed.

## Offline evidence and fresh prototypes

Use Linux with Python 3.12 and ordinary writable temporary storage. The checks require assertions enabled. Use a disposable copy because generation writes examples and plots. No product files are involved. Recorded dependencies were jsonschema 4.26.0, matplotlib 3.10.8 and reportlab 4.4.9. Only model generation, figures and PDF respectively need these. render.py uses Debian DejaVu Sans. No static server or cloud service is needed.

```sh
cd lab/workspace
python3 check.py
scratch=$(mktemp -d)
python3 model.py > "$scratch/shape.json"
cmp results/model.json "$scratch/shape.json"
python3 faults.py "$scratch/fresh.jsonl"
python3 policies.py > "$scratch/policies.json"
python3 measure.py > "$scratch/performance.json"
python3 plots.py
python3 render.py "$scratch/report.pdf"
```

- model.py defines a draft schema plus the stricter semantic validator. Call load(bytes) and retain the original bytes separately. Treat any parse, bound or validation exception as protected input. Disk ownership and canonical path checks are external prerequisites. Use the generator fixture(n) with n in 1, 10, 100, 1000. Save encode(fixture(1000)) to generate the largest five-vault catalog. The first monitor calculation expected +30 px from the scaled origin. It omitted bottom clamping. The correct y is −60 px. The product was never involved.
- faults.py creates every directory itself. It uses six-field synthetic state and a deliberately narrow fixture validator. It tests a serialized publisher and an independent file lease surrogate. Run on a disposable Windows NTFS VM as python lab/workspace/faults.py new-output.jsonl. The Windows-only cases deny create inside a new test directory for the running SID and restore its ACL, and create a junction confined to the same sandbox. No system policy or existing files are touched. The child mode is internal to the four forced-exit probes. Never invoke child mode against a supplied directory.
- policies.py compares real small writes on a virtual schedule and tests a future predicate. The 1,000 gestures alternate vaults, index, active document and sidebar values over ten simulated seconds. measure.py captures existing primitive values, serializes and checks the full object, times loaded indexes separately, and measures real flushes and replacements. Its repeated numbers are characterization, never product acceptance.
- Run bash probe.sh from this directory in a complete Git checkout with the accepted commit, Rust toolchain, Linux GPUI libraries and locked dependencies available. It appends test-only includes in a new disposable detached worktree, invokes cargo test --locked --features navigation-tests --bin nxmd ws_lab_ -- --nocapture --test-threads=1 and removes only that worktree. Source is unchanged in the research checkout. The reported tests ran in two groups. The results/attempt1 directory includes the old-vault negative and aborted Windows script evidence. The revised test explicitly requires PreviousVault before constructing a new request.
- To regenerate shipping.json extract each ws-shipping-* ZIP under its own artifact name inside a disposable root and run python3 verify.py /path/to/root. Without arguments verify.py only reads the retained record. check.py additionally reconstructs complete states, checks NTFS failures, and recounts the model and GPUI cases.

## Minimal B08 reproductions

Use a fresh Windows desktop with no personal application data. Follow [shipping.yml](shipping.yml) in a disposable research checkout. Extract only the pinned S5.1 archive into package and set the two F4_LC_PACKAGE_* variables exactly as shown. Keep the environment and assertions in scripts/audit/f4-lab.ps1. Run publication-control.py exactly once on this disposable driver before starting the probes. The observer changes only Switch-Vault in the copied audit script. Each probe needs its own F4_EVIDENCE_DIRECTORY. Launch with PowerShell 7 in STA mode from checkout root.

```powershell
$env:F4_EVIDENCE_DIRECTORY='evidence/2'
pwsh -NoLogo -NoProfile -STA -File scripts/audit/b08/session.ps1 -Mode 2
$env:F4_EVIDENCE_DIRECTORY='evidence/denied-switch'
pwsh -NoLogo -NoProfile -STA -File lab/workspace/shipping.ps1 -Case denied-switch
```

Mode 2 holds the original session, closes the selected tab, verifies the newly visible text, releases the handle, waits 16 seconds and kills the app. Expect the old selection after restart. Mode 0 has no denial and mode 3 releases before the gesture. Mode 1 adds delete sharing and mode 4 holds through orderly exit. The denied-switch case verifies the requested picker destination and exact new source before a clean close, then expects the previous source on an unseeded restart. Compare with switch. The original executable predicate probe runs separately for all nine controls. No Process Monitor run is required.

These experiments cannot validate atomic behavior against arbitrary concurrent writers, physical media flush, effective registry policy, a new product schema, multi-monitor hardware or a new release. Preserve independent acceptance and native validation for later authorized implementation.

## R2 retry replay

[Corrected transition and results](../../docs/workspace-state-and-session-reliability.md#retry-ownership--independent-replay) · [Independent replay](results/retry/independent/README.md) · [Proposed first B08 scope](../../docs/b08-session-reliability-spec.md).

The same executable driver runs against the original and the corrected publisher. The expected failing exit is part of the original evidence. Use the repository root in a clone with full history on this branch, with Python assertions enabled. No installed product or Windows capture is required.

```sh
set -eu
scratch=$(mktemp -d)
lab=lab/workspace
results="$lab/results/retry"
git show b1120392c04d173fc7412caf271b4aec1a032af3:$lab/publisher.py > "$scratch/publisher.py"
git show 3f7ecc903707cf33af76f55d2b78e2ac6ba2fbcf:$lab/retry_replay.py > "$scratch/retry_replay.py"
code=0
python3 -B "$scratch/retry_replay.py" > "$scratch/original.json" || code=$?
test "$code" -eq 1
cmp "$scratch/original.json" "$results/original.json"
git show d10724dd8bc630fdc5558bdafa831a248c1f89f6:$lab/publisher.py > "$scratch/publisher.py"
python3 -B "$scratch/retry_replay.py" > "$scratch/corrected.json"
cmp "$scratch/corrected.json" "$results/corrected.json"
python3 -B "$lab/retry_controls.py" > "$scratch/controls.json"
cmp "$scratch/controls.json" "$results/controls.json"
python3 -B "$results/independent/review.py" . > "$scratch/independent.json"
cmp "$scratch/independent.json" "$results/independent/receipt.json"
```

[Fresh Linux matrix](results/retry/linux.jsonl) is separate from the R1 Linux and Windows results. This is a deterministic model with virtual clocks and real temporary files. The [four-value Windows comparison](https://github.com/nxway/nxmd/blob/43b8941fa54c48121e64502044c97517e60d413e/docs/s5-settings-zonemap.md) has its own receipts on the feature branch.
