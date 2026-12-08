"""Generate the standalone lifecycle figure from raw campaign receipts."""
import argparse
import json
from pathlib import Path
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.ticker import MaxNLocator

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("root", type=Path)
p.add_argument("out", type=Path)
a = p.parse_args()
lifetime = list(a.root.glob("focused/lifetime/**/plateaus.jsonl"))[0]
rows = [json.loads(v) for v in lifetime.read_text().splitlines()]
fig, axs = plt.subplots(2, 2, figsize=(12, 7.6), layout="constrained")
fig.suptitle("nxmd on hosted Windows x64 · observed resource lifetimes", fontsize=17)
x = list(range(len(rows)))
for key, label, ax, color in [
    ("handles", "Gross process handles", axs[0, 0], "#335f89"),
    ("private", "Private commit (MiB)", axs[0, 1], "#7b5734"),
    ("working", "Working set (MiB)", axs[0, 1], "#297052"),
    ("user", "USER objects", axs[1, 0], "#315b79"),
    ("gdi", "GDI objects", axs[1, 0], "#b16b26"),
    ("threads", "Threads", axs[1, 0], "#675193"),
]:
    y = [row[key] / (2**20 if key in ("private", "working") else 1) for row in rows]
    ax.plot(x, y, marker="o", markersize=4, color=color, label=label)
for ax in [axs[0, 0], axs[0, 1], axs[1, 0]]:
    ax.set_xticks(x, ["Warm"]+[str(i) for i in range(1,9)]+["Idle"])
    ax.set_xlabel("Return to the same vault and tab · 25 s final idle")
    ax.legend(loc="best", frameon=False)
axs[0, 0].set_title("Native folder picker and minimize/restore")
axs[0, 1].set_title("Memory at the same checkpoints")
axs[1, 0].set_title("GUI objects and process threads")
ax=axs[1, 1]
for lane, label, color in [("find100","100 KiB","#335f89"),("find4096","4 MiB","#ab6327")]:
    f=next(a.root.glob(f"focused/{lane}/**/find.json"))
    rs=json.loads(f.read_text())["closed"]
    ax.plot([row["cycle"] if i<len(rs)-1 else 54 for i,row in enumerate(rs)],
            [row["handles"]-rs[0]["handles"] for row in rs],label=label,marker="o",markersize=4,color=color)
ax.axhline(8,ls="--",color="#666",lw=1,label="F4 investigation threshold")
ax.set_xticks([0,12,24,36,48,54], ["0","12","24","36","48","Idle"])
ax.set_title("Find dismissed · handle change from warm")
ax.set_xlabel("Completed Find cycles · 25 s final idle")
ax.yaxis.set_major_locator(MaxNLocator(integer=True))
ax.legend(frameon=False,fontsize=9)
for ax in axs.flat:
    ax.grid(axis="y", alpha=.2)
    ax.spines["top"].set_visible(False)
    ax.spines["right"].set_visible(False)
fig.savefig(a.out, dpi=160)
