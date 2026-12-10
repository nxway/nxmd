# Independent ETW observer qualification decision

**UNQUALIFIED.** The single authorized hosted run stopped during compilation of the validation controller. The collection step was skipped. No writer process, product process or ETW session started. Consequently no loss counters, file or registry destinations, lifecycle or rundown events, positive writes, prohibited writes, rename endpoints, byte verification or post-exit witness are available from this run. The performance candidate's earlier independent measurements retain their original scope. The integrated supplemental footprint gate remains open.

| Receipt | Recorded value |
|---|---|
| Validation subject | `e7f610e2b8f3143f9b28a5e7c2b91e7b6783e007` on `validation/perf02-etw-observer` |
| Hosted result | [Run 48539565363, attempt 1](https://github.com/nxway/nxmd/actions/runs/48539565363), [job 149127816727](https://github.com/nxway/nxmd/actions/runs/48539565363/job/149127816727), failure |
| Environment | GitHub-hosted Windows Server 2025, image `windows-2025-vs2026` version `20261129.326.1`, Visual Studio 2026 Developer Command Prompt v18.12.1, x64 |
| Failed step | `Compile synthetic Win32 writer`. The `writer.c` command completed. MSVC compiling `controller.c` line 17 reported C4013 for an undeclared `_countof`. Under `/W4 /WX`, C2220 terminated the step with exit code 1. The invocation used `/nologo` and the log omits the exact compiler build. |
| Collection step | `Observe disposable native file and registry controls once` was skipped. Encryption and artifact upload succeeded. |
| Independent check | Decryption yielded one file, `workflow.json`. Its complete state is `preflight`, run `48539565363`, attempt `1`, and the validation subject above. The sealed scorer returned `UNQUALIFIED` because `identity.json` was absent. |
| Count | One synthetic qualification dispatch, zero collection attempts reaching an armed session, zero product invocations, zero retries. |

The archive below preserves the exact hosted artifact after GitHub's retention period. The source job log was independently downloaded. Its digest is for the UTF-8 bytes returned by the GitHub job-log endpoint, including its line endings.

| File | Bytes | SHA-256 |
|---|---:|---|
| [Qualification archive](evidence/etw-qualification-48539565363/qualification.zip), GitHub artifact [16402492658](https://github.com/nxway/nxmd/actions/runs/48539565363/artifacts/16402492658) | 975 | `bed23002e71b914cade6e5911a2c4b470cd9f4e0188e4228032f849429c1343b` |
| Encrypted CMS in archive | 832 | `fc81b9c0b0169f10593791e0c3f95fad0a8269e8a4a305f85b6d8d7b9c467657` |
| Decrypted inner ZIP | 265 | `f63ad810a267f15919716bbf81a9d7a978c84a7fdb91ce4ce87bb3d039139843` |
| `workflow.json` | 129 | `a9aa86b397d498b3effc49d072752a1fbaea005f06e3f8faec25c6b042e345b7` |
| Job log | 16,215 | `a32e1e148b686de549d49f787d8a03bffb070fddc908258b8a234e96dcd62d71` |

The previous [historical ETW attribution](perf02-etw-offline.md) remains supplemental. That capture left two file writes with only later name evidence and three registry writes without an absolute key. This control run supplies no additional observations that resolve them.

## Final bounded qualification · independent PASS

The available cloud desktop was Linux. There was no accessible disposable interactive Windows VM for the continuous Process Monitor procedure. The ETW controller replaced two undeclared array-size expressions with standard C sizes. A build-only MSVC job compiled the two helpers with warnings treated as errors. A separate job verified the build's commit, conclusion and both binary digests before tracing three disposable processes. [Build-only preflight](https://github.com/nxway/nxmd/actions/runs/48589904149) · [Native trace and encrypted originals](https://github.com/nxway/nxmd/actions/runs/48590156409/artifacts/16426417712)

Both ETW sessions started and stopped with zero reported event and buffer loss. Both traces captured the post-exit witness. The original scorer accounted for 70 of 72 mutation records and returned UNQUALIFIED. In the two remaining writes, both kernel and manifest providers recorded the same still-outstanding write request. Each provider explicitly named its file key between dispatch and successful completion. The joins covered one 24,576-byte write to the volume's `$LogFile` and one 4,096-byte write to `$Mft`. The updated reducer requires an unambiguous operation lifetime, matching object, key, request, thread, offset, length, flags and explicit names on both streams. Naming a pointer after completion cannot satisfy it. Unknown or conflicting destinations still fail. [Microsoft file key and request fields](https://learn.microsoft.com/en-us/windows/win32/etw/fileio-readwrite) · [Completion fields](https://learn.microsoft.com/en-us/windows/win32/etw/fileio-opend)

Independent rescoring of the identical raw bytes changed exactly two attributions. The portable and vault control passed. The file write outside both roots and the prohibited registry writes were each rejected. All rename endpoints, deletion, allowed registry read, writer exits, readback and post-exit checks passed. Fifty independently generated ambiguity and retirement controls failed closed as expected. The capture job tested synthetic writers and qualifies only this observer and policy for the product workload. The earlier failed receipts remain preserved. [Machine-readable comparison](evidence/etw-qualification-48590156409/qualification.json) · [Independent score](evidence/etw-qualification-48590156409/independent.json)
