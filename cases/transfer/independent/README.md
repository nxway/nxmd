# Independent Settings transfer and footprint control

Use this directory only on the separate validation branch. Run in a fresh hosted Windows job after authenticating the original Actions ZIP and running the repository's CMS recipient preflight. Run the default fixture separately on the same authenticated package.

```powershell
./independent/trace.ps1 -Executable ./artifacts/nxmd.exe
```

On every outcome encrypt `footprint-raw/` with the original workflow's CMS recipient and retain only the ciphertext as the private artifact. Confirm successful retention. Keep `smoke-results/independent/` separately for review. Never publish plaintext all-process data. The job needs only the standard runner tools and Python 3.11 or later.

## Scope of the checks

- The fixture and observer are pinned to 752b6d5. The generated copy in the raw directory adjusts paths to the original scripts, takes read-only samples immediately before launch and after exit, and inserts Settings interactions between the original autosave and close. The closed index, readiness, drain, lifecycle, completion, canary, ETW and destination assertions are unchanged. The mandatory isolated synthetic qualification writer retains its original separate witness key.
- ZoneMap observation opens the existing HKCU key read-only. Compare key presence and timestamp plus presence, type, raw length and SHA-256 for ProxyBypass, IntranetName, UNCAsIntranet and AutoDetect. Check before the observer, around the product lifetime, during each of 18 interaction samples, at exit and after idle. Do not initialize, seed, restore or edit ZoneMap. Preserve any discrepancies, including observed writes with unchanged final values.
- The controlled vault holds explicit files selected by typing or pasting full local paths. The original destination policy applies to every derived endpoint. The expanded PID projection checks the entire recorded actor, including extended namespace operations, metadata, network, registry and both ends of each transfer. Read-only corroboration counts other processes’ ZoneMap mutations without disclosing their identity or paths. No extra destination is accepted.
- The note must finish as `controlledx` through the real nested journal. Verify staged writes and flushes before the note, preferences and explicit export. NTFS paging writes during a flush count in destination checks and cannot establish a user payload. Check no-clobber flags, existing files and cancellation, rejected IA-01 input, two preference publications around one export and the two-color import. Check all 61 values, contiguous recorded reads, final pixels and original legacy workspace. Review each PNG, errors, focus, matched resources and recorded timestamps separately.
- The JSON fixtures come from d60cca4 under `docs/evidence/s52/graphite.theme.json` and `docs/evidence/s52-ia/native/invalid-theme.json`. The latter is the rejected positional array. Historical native picker evidence and uncertainty remain in force for the earlier binaries.

## Offline review

From the same validation checkout, pass the extracted receipt directory to the second command. Omit the raw argument for offline review. The analysis verifies the projected rows and original checked receipts. It cannot reconstruct missing raw data or replace recording qualification.

```sh
python3 -B independent/test_audit.py
python3 -B independent/audit.py smoke-results/independent
```

Authentication of the ZIP, EXE, driver, workflow, raw retention, gate outcomes, prior failures and package-specific dialogs is separate. A completed check only covers the tested interval, observed host state and controlled operations. Samples of the foreground and registry cannot establish every transient system effect. No historical risk disposition transfers to another executable.

## Bounded transfer continuation

The first extended control in run 50799204445 failed qualification before launch. The last of 66,140 closed events preceded the terminal request by 75.7244 ms. Its name appeared only after the last indexed record. The original scorer rejected the recording.

This validation-only continuation adds a 500 ms settle after the original live terminal. The controller then writes and flushes a different GUID and requires live progress for both names before asking for termination. Both stages preserve their original independent indexed checks, including the originally requested terminal. The extra marker has no power to satisfy any of those checks. Retain both generated scripts in the encrypted output. All observer components under scripts/ are unchanged.
