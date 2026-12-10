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
