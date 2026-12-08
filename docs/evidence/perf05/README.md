# PERF-05 evidence

[Engineering report](../../perf05-hybrid-history.md) · [Replay](../../../scripts/perf05/README.md)

| File | Contents |
|---|---|
| environment.json | Primary binary, fixture and sequence SHA-256 values, platform, CPU allowance and memory bound |
| provenance.json | Accepted tree, experiment commits, Rust version, patch digest, compiled library digests and Cargo fingerprints |
| bulk-summary.json | Optimized whole-source per-process elapsed and calling-thread CPU distributions |
| summary.json | Four-launch history and process footprints, p50 and nearest-rank p95 for each ordinary and bulk action |
| raw.zip | Original test output, generated reference states, complete nanosecond distributions, supplemental controls, actual diagnostic build scripts and build logs |

The locked integration dependency build used `efaa766fbae47b00841156523f7420143d6d9f7f`. Its diff against the accepted baseline is limited to ROADMAP.md. The harness directly recompiled both editor variants and their matching host tests with Rust 1.99.1, reading compiled dependencies by Cargo fingerprint from that integration cache. Host tests use each mode's own editor library. The primary editor binaries use the ordinary unoptimized test code generation settings. The supplemental bulk test changes optimization of the editor crate only. The executables are diagnostic test binaries.

An initial copy of a different project's warm target attempted a fresh locked dependency rebuild. It was stopped to conserve disk and CPU after the matching accepted integration cache was located. Its partial build log is in the archive. Every measured test executable has its own digest. The archive separates the initial measurements from the full replay of the corrected candidate and includes the initial failed preedit/formatting assertion. The runner preserved the first passing calibration logs, negative memory result on tiny inputs, Linux permission denial and heterogeneous wall-time observations.

The large source fixture is deterministic and is regenerated on replay. The seeded expected-state file is included compressed. Test libraries use no personal data. Each GPUI workspace fixture creates its own temporary vault and portable profile. Raw field names and units for the owner census and both clocks appear in the replay scripts.
