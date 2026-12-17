#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""civsim batch 可视化：读 summary.csv + 各 world/civs_final.csv，不依赖 LLM。"""
import argparse, csv, json
from collections import defaultdict
from pathlib import Path
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np

REGIME_EN = {"代议制":"Representative","官僚制":"Bureaucratic","神权制":"Theocratic","寡头制":"Oligarchic","君主制":"Monarchy","贵族制":"Aristocratic","议事制":"Deliberative","长老制":"Elder","酋长制":"Chiefdom"}
COLORS = {"代议制":"#4c78a8","官僚制":"#f58518","神权制":"#e45756","寡头制":"#72b7b2","君主制":"#54a24b","贵族制":"#b279a2","议事制":"#9d755d","其他":"#bbbbbb"}

def num(x, d=0.0):
    try: return float(x)
    except Exception: return d

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("batch_dir")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    bd = Path(args.batch_dir)
    out = Path(args.out) if args.out else bd/"figures"
    out.mkdir(parents=True, exist_ok=True)
    summary = list(csv.DictReader(open(bd/"summary.csv", encoding="utf-8")))
    worlds = [f"w{int(r['world'])}" for r in summary]
    # final regimes
    reg_share = []
    for r in summary:
        wd = bd / f"world_{int(r['world']):03d}" / "civs_final.csv"
        pop = defaultdict(int); tot = 0
        if wd.exists():
            for c in csv.DictReader(open(wd, encoding="utf-8")):
                if str(c.get("alive","")).lower() != "true": continue
                p = int(num(c.get("pop",0))); pop[c.get("regime","其他")] += p; tot += p
        reg_share.append({k: (v/tot if tot else 0) for k,v in pop.items()})
    all_regs = sorted({k for d in reg_share for k in d}, key=lambda k: -sum(d.get(k,0) for d in reg_share))
    # figure 1: stacked bars
    fig, axs = plt.subplots(2, 2, figsize=(12, 8))
    ax = axs[0,0]
    bottom = np.zeros(len(worlds))
    for k in all_regs:
        vals = np.array([d.get(k,0)*100 for d in reg_share])
        if vals.max() <= 0: continue
        ax.bar(worlds, vals, bottom=bottom, label=REGIME_EN.get(k,k), color=COLORS.get(k,"#bbbbbb"))
        bottom += vals
    ax.set_ylim(0,100); ax.set_ylabel("% of final population"); ax.set_title("Final regime composition by world", fontsize=11, fontweight="bold")
    ax.legend(fontsize=6, ncol=2, loc="lower left"); ax.tick_params(labelsize=7); ax.grid(axis="y", alpha=.25)

    ax = axs[0,1]
    bs = [num(r.get("backslides_total")) for r in summary]; bf = [num(r.get("backslides_failed_total")) for r in summary]; rs = [num(r.get("restorations_total")) for r in summary]
    x = np.arange(len(worlds)); w=.27
    ax.bar(x-w, bs, w, label="success", color="#d62728"); ax.bar(x, bf, w, label="failed", color="#ff9896"); ax.bar(x+w, rs, w, label="restoration", color="#2ca02c")
    ax.set_xticks(x); ax.set_xticklabels(worlds); ax.set_title("Backslide / fail / restoration", fontsize=11, fontweight="bold"); ax.set_ylabel("count"); ax.legend(fontsize=7); ax.tick_params(labelsize=7); ax.grid(axis="y", alpha=.25)

    ax = axs[1,0]
    x = np.arange(len(worlds)); w=.27
    ax.bar(x-w, [num(r.get("mean_ic_final")) for r in summary], w, label="IC", color="#2ca02c")
    ax.bar(x, [num(r.get("mean_nc_final")) for r in summary], w, label="NC", color="#d62728")
    ax.bar(x+w, [num(r.get("mean_navy_final")) for r in summary], w, label="navy", color="#9467bd")
    ax.set_xticks(x); ax.set_xticklabels(worlds); ax.set_ylim(0,100); ax.set_title("Final mean IC / NC / navy", fontsize=11, fontweight="bold"); ax.legend(fontsize=7); ax.tick_params(labelsize=7); ax.grid(axis="y", alpha=.25)

    ax = axs[1,1]
    ax.bar(worlds, [num(r.get("final_pop"))/1000 for r in summary], color="#4c78a8", label="final pop (k)")
    ax2 = ax.twinx(); ax2.plot(worlds, [num(r.get("final_civs")) for r in summary], color="#f58518", marker="o", label="final polities")
    ax.set_ylabel("final population (thousands)"); ax2.set_ylabel("polities"); ax.set_title("Final population & polity count", fontsize=11, fontweight="bold"); ax.tick_params(labelsize=7); ax2.tick_params(labelsize=7); ax.grid(axis="y", alpha=.25)
    fig.suptitle(f"civsim batch overview — {bd.name}", fontsize=14, fontweight="bold")
    fig.tight_layout(rect=[0,0,1,0.97])
    p = out/"batch_overview.png"; fig.savefig(p, dpi=150, bbox_inches="tight"); plt.close(fig)
    print("saved", p)

if __name__ == "__main__":
    main()
