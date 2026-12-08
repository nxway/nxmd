# Evidence guide

- **windows.json** contains the 24 primary tagged Windows processes, including fixture digests, host, sampled private and working-set peaks, allocation peaks, phase measurements and individual native timings.
- **followup.json** contains all 108 full-copy actions, including the 18 cold-on-reopen actions, the five matched checkpoints per process and the four painted Find controls.
- **linux.json** contains the 34 primary GPUI runs. **geometry.json** records same-sequence comparisons for 10 paired fixtures. The 5,000-row full-digest cutoff is explicit.
- **ledger.json** retains every Linux probe status, the rejected EOF comparisons, the supplemental receipt observations, per-scope thread CPU, positive decoded-image counts and locked-suite summaries.
- **sparse.json**, **models.json**, **history.json**, **verification.csv** and **search.log** cover the isolated alternatives and the existing literal matcher. The sparse payload/occupancy and Undo models have different ownership boundaries from a process counter.
- **cold.json** retains both modes of the original strict cold-layout trial, including unsuccessful runs. Its peak on a failed run covers the partial sequence only. The complete supplemental peak is in **ledger.json**.
- **raw-trials.zip** contains logs, per-process samples, heap boundaries, CPU traces, row masks, native screenshots and process receipts. Original runner artifact IDs, ZIP hashes and download URLs are in **artifacts.json**. Raw and summary files use MiB only where explicitly labeled. Original counters generally record bytes and nanoseconds or milliseconds.
- [Engineering report](../../performance-initiative.md) · [Replay](../../../scripts/initiative/README.md)
