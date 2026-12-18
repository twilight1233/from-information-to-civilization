"""Figures for C6-mini CASE-X (de-sensitized; English labels to avoid CJK font issues)."""
from __future__ import annotations
import csv
from pathlib import Path
import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
OUT = REPO / "results" / "experiments" / "C6_mini_case"
FIG = OUT / "figures"; FIG.mkdir(parents=True, exist_ok=True)

def read_paths():
    rows=list(csv.DictReader(open(OUT/"ensemble_paths.csv")))
    d={}
    for r in rows:
        c=r["condition"]; t=int(r["t"])
        d.setdefault(c,{})[t]={k:float(v) for k,v in r.items() if k not in ("condition","t")}
    return d

def main():
    d=read_paths()
    ts=sorted(d["FULL"].keys())
    actual_v=[d["FULL"][t]["actual_vol"] for t in ts]
    actual_p=[d["FULL"][t]["actual_price"] for t in ts]
    fig,ax=plt.subplots(figsize=(8,4.6))
    styles={"FULL":("#1f77b4","-","FULL"),"MATERIAL":("#7f7f7f","--","MATERIAL"),"BLIND":("#ff7f0e",":","BLIND")}
    for c,(col,ls,label) in styles.items():
        med=[d[c][t]["model_vol_med"] for t in ts]
        lo=[d[c][t]["model_vol_q05"] for t in ts]
        hi=[d[c][t]["model_vol_q95"] for t in ts]
        ax.plot(ts,med,color=col,ls=ls,label=label,lw=2 if c=="FULL" else 1.6)
        ax.fill_between(ts,lo,hi,color=col,alpha=0.12,linewidth=0)
    ax.plot(ts,actual_v,color="black",marker="o",ms=3,label="Actual",lw=2)
    for t,lab in [(36,"E5"),(37,"E6"),(38,"E7"),(39,"E8"),(40,"E9")]:
        ax.axvline(t,color="#666",lw=0.6,ls=":")
        ax.text(t, ax.get_ylim()[1]*0.82, lab, ha="center", va="top", fontsize=7, color="#444")
    ax.set_yscale("log"); ax.set_xlabel("Relative trading day t"); ax.set_ylabel("Relative volume (x pre-event median)")
    ax.set_title("CASE-X validation: relative trading volume (median, 90% interval)")
    ax.legend(fontsize=8); ax.grid(alpha=0.25)
    fig.tight_layout(); fig.savefig(FIG/"fig_volume.png",dpi=160); plt.close(fig)

    fig,ax=plt.subplots(figsize=(8,4.6))
    for c,(col,ls,label) in styles.items():
        med=[d[c][t]["model_price_med"] for t in ts]
        lo=[d[c][t]["model_price_q05"] for t in ts]
        hi=[d[c][t]["model_price_q95"] for t in ts]
        ax.plot(ts,med,color=col,ls=ls,label=label,lw=2 if c=="FULL" else 1.6)
        ax.fill_between(ts,lo,hi,color=col,alpha=0.12,linewidth=0)
    ax.plot(ts,actual_p,color="black",marker="o",ms=3,label="Actual",lw=2)
    for t,lab in [(36,"E5"),(37,"E6"),(38,"E7"),(39,"E8"),(40,"E9")]:
        ax.axvline(t,color="#666",lw=0.6,ls=":")
        ax.text(t, ax.get_ylim()[1]*0.82, lab, ha="center", va="top", fontsize=7, color="#444")
    ax.set_yscale("log"); ax.set_xlabel("Relative trading day t"); ax.set_ylabel("Relative close (x pre-event median)")
    ax.set_title("CASE-X validation: relative price (median, 90% interval)")
    ax.legend(fontsize=8); ax.grid(alpha=0.25)
    fig.tight_layout(); fig.savefig(FIG/"fig_price.png",dpi=160); plt.close(fig)

    rows=list(csv.DictReader(open(OUT/"sweep.csv")))
    gs=sorted({float(r["narrative_gain"]) for r in rows}); als=sorted({float(r["algo"]) for r in rows})
    fig,axes=plt.subplots(1,2,figsize=(10,4.2))
    for a in als:
        sub=[r for r in rows if float(r["algo"])==a]; sub.sort(key=lambda r: float(r["narrative_gain"]))
        axes[0].plot([float(r["narrative_gain"]) for r in sub],[float(r["median_peak_vol"]) for r in sub],marker="o",ms=3,label=f"algo={a:g}")
        axes[1].plot([float(r["narrative_gain"]) for r in sub],[float(r["median_peak_price"]) for r in sub],marker="o",ms=3,label=f"algo={a:g}")
    axes[0].set_xlabel("Narrative gain g (x baseline)"); axes[0].set_ylabel("Validation peak volume (x baseline)"); axes[0].set_yscale("log"); axes[0].set_title("Peak volume vs narrative gain")
    axes[1].set_xlabel("Narrative gain g (x baseline)"); axes[1].set_ylabel("Validation peak price (x baseline)"); axes[1].set_yscale("log"); axes[1].set_title("Peak price vs narrative gain")
    for ax in axes: ax.grid(alpha=0.25); ax.legend(fontsize=7)
    fig.suptitle("CASE-X exploratory nonlinear sweep (64 worlds per cell; N=1200)")
    fig.tight_layout(); fig.savefig(FIG/"fig_sweep.png",dpi=160); plt.close(fig)
    print("figures saved in",FIG)

if __name__=="__main__": main()
