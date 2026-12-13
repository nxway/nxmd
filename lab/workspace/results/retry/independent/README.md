# Independent replay of publisher retry supersession

**PASS for the two corrected research regressions.** A separate reviewer inspected the publication transitions and replayed the preserved driver unchanged in two isolated Git archives. The driver and original evidence were preserved at `3f7ecc903707cf33af76f55d2b78e2ac6ba2fbcf` with the original publisher unchanged.

| Reviewed commit | Replay exit | Offer at synced | Offer at published |
| --- | --- | --- | --- |
| `b1120392c04d173fc7412caf271b4aec1a032af3` | 1 | Disk and ack 0 | Disk and ack 1 |
| `d10724dd8bc630fdc5558bdafa831a248c1f89f6` | 0 | Saved 2 at 600 ms | Saved 2 at 400 ms |

At 10,000 ms the original still reported retry with no timer in both cases. Both closes vetoed. Manual Retry saved 2 but retained the prior error 13. The first independent run caught this by asserting a clear error even on the original. The replay now checks that historical discrepancy explicitly and requires a clear error on corrected saves. Both unchanged replay outputs and the ten-control output matched their retained JSON byte for byte.

The [separate driver](review.py) also injected each offer at all four retry depths. Before replacement, supersession consumes the attempt and keeps the previous error. Exhaustion on attempt five leaves an explicit block, veto and working manual Retry. After replacement, only the published generation is acknowledged and the new timer survives. At 1,600 and 4,600 ms its 1,000 ms burst deadline had already elapsed. Publication ran on the next tick. A fresh denial after a successful replacement received its own bounded episode.

Persistent denial and repeated supersession each stopped after five attempts. A further 200 offers and repeated close requests preserved generation 265 without new writes. Retry saved 265. Explicit discard in a separate run kept disk at 0. Checks covered stale timers and completions, reentrant publication and close calls inside hooks, temporary cleanup and immutable offers.

Linux, Python 3.12.14, virtual milliseconds, disposable real files and injected errors. Results cover the serialized Python prototype only. No product, native Windows or CI acceptance is implied. [Receipt and digests](receipt.json). From this directory with a local clone containing the three commits, run the following command with assertions enabled.

```sh
python3 -B review.py /path/to/clone | cmp - receipt.json
```
