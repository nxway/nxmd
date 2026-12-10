# Historical PERF-02 footprint attribution

The retained ETL from integrated PID 9980 identifies a destination from earlier name records for **91 of 93 file write requests**. Two further writes correlate with NTFS metadata name records emitted just after the requests. Three successful registry value writes lack an absolute key path. This historical capture leaves ETW **unqualified** as a replacement footprint observer. The successful signed Process Monitor 4.13 qualification ended the fallback investigation before a native ETW qualification run. [Original diagnostic](https://github.com/nxway/nxmd/actions/runs/48518380028) · [Detailed counts](evidence/perf02-etw/historical-attribution.json)

## File and registry attribution

| File destination evidence | Write requests |
|---|---:|
| Previous name record in portable data | 27 |
| Previous name record in the selected vault | 40 |
| Previous System PID 4 name for the volume’s `$LogFile` | 17 |
| Previous System PID 4 name for the volume’s `$Mft` | 7 |
| Subsequent System name for the same key, `$LogFile` | 1 |
| Subsequent System name for the same key, `$Mft` | 1 |

The first `$LogFile` and `$Mft` writes preceded their matching name records by 16.6 and 15.9 microseconds. Across the all-process trace, no decoded file event for either associated file key or file object intervened before its name record. The same object/key pairs then appeared 22 and 11 more times respectively. This supports metadata attribution for the two early writes, with the original event ordering preserved. Eight rename-path events linked five portable-data operations and three vault operations, including the rename to `Trace.md`. Ten delete-path events resolved to seven portable-data and three vault paths. Request counts alone do not establish final I/O status. The independent durable-byte receipt verified the source update to `controlledx`.

Three successful registry SetInformation operations resolved to handle tags on the machine root, the runner’s Classes Local Settings key and COM3. The trace never names the key body used by two successful SetValue events for a hexadecimal value. A third SetValue naming the executable used a key opened relative to the runner’s SID and an unnamed base. An earlier unrelated key had occupied that address and closed. Reusing its old path would yield a false attribution. The recorded file and registry providers supply name creation, deletion and handle lifecycle events here. The ETL contains no separate classic FileIo or registry KCB name-rundown stream that could establish the missing names. Patterns consistent with Windows registry activity cannot certify those destinations.

## Evidence and reproduction

The 4,718,592-byte ETL has SHA-256 `49e7de257b1fc9971627cba588603f705e0f381a030db064233f9c18ef9d3056`. The header reported zero lost events and zero lost buffers. Both provider GUIDs supplied 25,959 records across all processes. The offline decoder cross-checked the 3,950 target file and 1,956 target registry records, including field values and multiplicities, against the independently exported Windows records. Four file events with an unrecognized schema were emitted by other PIDs and remain explicitly counted. The published output contains aggregate results. The encrypted original remains separately held. [Reducer](../scripts/perf-footprint/offline-etw.py) · [Capture manifest and hashes](https://github.com/nxway/nxmd/blob/6b015a66a664d58a79638004f897e6efe6c89d51/docs/evidence/exact-row-capacity/footprint-diagnostic.json)

Run `python scripts/perf-footprint/offline-etw.py DECRYPTED_CAPTURE report.json` with Python 3.12 and `dissect.etl==3.14` on a trusted local system containing the previously decrypted capture. The reducer checks the ETL and Windows CSV SHA-256 before interpreting the original synthetic fixture.
