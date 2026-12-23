# NXMD 0.5 Beta · Size and resource measurements

[Gallery](gallery.md) · [Install and upgrade](../windows-install.md) · [Engineering receipts](validation.md)

The unsigned Windows x64 archive is **7,833,955 bytes** (7.47 MiB). This is the size of the compressed download, including documentation and licenses. Memory use depends on the note, display, graphics driver and open tabs.

## Ordinary editing

The [native process check](https://github.com/nxway/nxmd/actions/runs/51278702363/artifacts/17641967064) launched three fresh copies of the beta per note, alternating with an older development control. It sampled memory two seconds after the window appeared plus a five-second quiet interval, verified the full document and then exercised five input and clipboard checks per launch.

| Note | Median private memory | Median working set |
| --- | ---: | ---: |
| 4,100 bytes | 37.29 MiB | 45.24 MiB |
| 57,845 bytes with formatting | 43.82 MiB | 48.23 MiB |

These figures describe the point just before editing. The next comparison captures a wider range of conditions.

## Two small-note workflows

Each row is one fresh process per build on the same hosted Windows machine. The editor ran in a 982 × 632 client at 96 DPI, with diagnostic logging. We sampled roughly ten times a second after opening a note or visiting a restored tab. Clipboard checks verified the text. The one-tab vault held 100 notes. These are medians within a short observation window, not a population estimate.

| Beta workload | Samples and span | Private memory | Working set | Highest private sample during the run |
| --- | ---: | ---: | ---: | ---: |
| One restored 8 KiB tab after the first four seconds | 38 over 3.96 s | 36.55 MiB | 48.55 MiB | 53.52 MiB |
| Open an 8 KiB plain note after a small neutral note | 29 over 2.87 s | 50.69 MiB | 52.48 MiB | 51.47 MiB |

Private memory here is process-private committed memory. The working set includes resident shared pages. They overlap. Do not add them. A sampled high can miss a shorter peak.

The preceding optimized development build measured 36.32 and 51.61 MiB private respectively under the same observations. Differences this small in two launches give little information about speed or long-term growth.

## Editing and idle

In two paired Windows jobs using an 8 KiB and a 1 MiB file, the four quiet intervals of about seven seconds each used 0.22–0.67% of one logical CPU on the beta. These short intervals precede the edit sequences. They exclude visible animations and cannot predict all-day use.

Small edits use reversible changes for Undo instead of taking a full snapshot on every keystroke. Large replacements, images and complex layouts can still cost substantially more than the underlying text. More details are available in the [original engineering measurements](../efficiency.md) and [beta comparisons](https://github.com/nxway/nxmd/actions/runs/51280734787). The latter is a validation driver with several independent jobs, including earlier failed demonstration setup. The numbers here use its authenticated scaling and CPU observations only.
