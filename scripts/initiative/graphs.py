"""Generate the report figures from the archived receipts and reductions."""

import json, sys, statistics as st
from pathlib import Path
import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt

root, out = map(Path, sys.argv[1:])
s = root / "summary"
raw = root / "raw"
out.mkdir(parents=True, exist_ok=True)
plt.rcParams.update(
    {
        "axes.spines.top": False,
        "axes.spines.right": False,
        "font.size": 10,
        "figure.facecolor": "white",
        "savefig.bbox": "tight",
    }
)
navy = "#264468"
green = "#007d70"
orange = "#cc7137"
cases = ["100-plain", "4096-plain", "4096-formatted"]
labels = ["100 KiB plain", "4 MiB plain", "4 MiB formatted"]
win = json.loads((s / "windows.json").read_text())
fig, axs = plt.subplots(1, 2, figsize=(10, 3.8))
for ax, key, title in zip(
    axs,
    ["sampled_private_peak", "rust_peak"],
    ["Process private commit", "Live Rust allocations"],
):
    for i, case in enumerate(cases):
        for lane in (1, 2, 3):
            v = [
                next(
                    r[key] / 2**20
                    for r in win
                    if r["case"] == case
                    and r["mode"] == m
                    and r["lane"] == f"paired-{lane}"
                )
                for m in ["base", "exact"]
            ]
            x = [i - 0.15, i + 0.15]
            ax.plot(x, v, c="#aab4bd", lw=0.8)
            ax.scatter(x, v, color=[navy, green], s=22, zorder=3)
    ax.set_xticks(range(3), labels, rotation=12)
    ax.set_title(title)
    ax.set_ylabel("Peak MiB")
    ax.grid(axis="y", alpha=0.18)
    ax.set_ylim(bottom=0)
fig.suptitle(
    "Exact row capacity on Windows · three paired processes per fixture",
    fontweight="bold",
)
axs[0].plot([], [], marker="o", ls="", color=navy, label="Compact reference")
axs[0].plot([], [], marker="o", ls="", color=green, label="Exact rows")
axs[0].legend(fontsize=8, frameon=False)
fig.tight_layout()
fig.savefig(out / "windows-memory.png", dpi=155)
plt.close(fig)
fig, axs = plt.subplots(1, 2, figsize=(10, 4))
for ax, case in zip(axs, cases[1:]):
    for i, op in enumerate(["edit-select-copy", "undo-save", "full-copy"]):
        for j, (mode, color) in enumerate([("base", navy), ("exact", green)]):
            vals = [
                x
                for r in win
                if r["case"] == case and r["mode"] == mode
                for x in r["times_ms"][op]
            ]
            x = i + (j - 0.5) * 0.24
            ax.scatter(
                [x + (k % 5 - 2) * 0.014 for k in range(len(vals))],
                vals,
                c=color,
                s=15,
                alpha=0.55,
            )
            ax.plot([x - 0.075, x + 0.075], [st.median(vals)] * 2, c=color, lw=3)
    ax.set_xticks(
        [0, 1, 2], ["Edit/select/copy", "Undo + save", "Full copy¹"], rotation=10
    )
    ax.set_title(case.replace("4096-", "4 MiB "))
    ax.set_ylabel("Observed milliseconds")
    ax.grid(axis="y", alpha=0.18)
fig.suptitle(
    "Native gesture latency · blue reference, green exact rows", fontweight="bold"
)
fig.text(
    0.1,
    -0.04,
    "¹ Three full-copy observations per mode in the primary trial. Follow-up data separate clipboard publication from Ctrl+End.",
)
fig.tight_layout()
fig.savefig(out / "native-latency.png", dpi=155)
plt.close(fig)
cpu = []
for case in cases:
    for mode in ("base", "exact"):
        es = list(
            map(
                json.loads,
                (raw / "thread-cpu" / (case + "-" + mode) / "heap.jsonl")
                .read_text()
                .splitlines(),
            )
        )
        cpu.append(
            [
                next(e["thread_cpu_ns"] / 1e6 for e in es if e.get("span") == stage)
                for stage in ("shape", "structural-scan", "prepaint", "line-index")
            ]
        )
fig, axs = plt.subplots(1, 2, figsize=(10, 3.9))
for i, (case, ax) in enumerate(zip(cases[1:], axs), 1):
    for j, (col, m) in enumerate([(navy, "Reference"), (green, "Exact rows")]):
        ax.bar(
            [k + (j - 0.5) * 0.34 for k in range(4)],
            cpu[i * 2 + j],
            width=0.33,
            color=col,
            label=m,
        )
    ax.set_xticks(range(4), ["Shape", "Scan", "Prepaint", "Line index"])
    ax.set_title(labels[i])
    ax.set_ylabel("First measured span, thread CPU ms")
    ax.grid(axis="y", alpha=0.18)
axs[0].legend(frameon=False, fontsize=8)
fig.suptitle(
    "Where the UI thread spent CPU · Linux instrumented test backend", fontweight="bold"
)
fig.tight_layout()
fig.savefig(out / "thread-cpu.png", dpi=155)
plt.close(fig)
sp = json.loads((s / "sparse.json").read_text())
kinds = ["dense", "indexed", "ranked", "blocks"]
fig, axs = plt.subplots(1, 2, figsize=(10, 3.9))
for i, c in enumerate(
    ["4096-plain-exact", "4096-formatted-exact", "1pct", "half", "full"]
):
    for j, k in enumerate(kinds):
        vs = [
            v
            for v in sp
            if v["case"] == c and v["repr"] == k and v["access"] == "random"
        ]
        for ax, val in zip(
            axs,
            [
                sum(v["capacity"] for v in vs) / 2**20,
                next(v["median_ns"] for v in vs if v["bit"] == 0),
            ],
        ):
            ax.bar(
                i + (j - 1.5) * 0.18,
                val,
                width=0.17,
                color=[navy, orange, green, "#9073ad"][j],
                label=k if i == 0 else "",
            )
for ax in axs:
    ax.set_xticks(range(5), ["Plain", "Tables", "1%", "50%", "100%"])
    ax.grid(axis="y", alpha=0.18)
axs[0].set_ylabel("Seven channel buffers, MiB")
axs[1].set_ylabel("Random widget lookup, ns")
axs[0].legend(frameon=False, fontsize=8)
fig.suptitle(
    "Sparse storage wins depend on occupancy and access pattern", fontweight="bold"
)
fig.tight_layout()
fig.savefig(out / "sparse.png", dpi=155)
plt.close(fig)
