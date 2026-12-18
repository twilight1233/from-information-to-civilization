"""Figures for C6-mini CASE-X v2 (19-day event-only). English labels; de-sensitized."""
from __future__ import annotations
import csv
from pathlib import Path
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
OUT = REPO / "results" / "experiments" / "C6_mini_case_v2"
FIG = OUT / "figures"; FIG.mkdir(parents=True, exist_ok=True)

def read_paths():
    rows=list(csv.DictReader(open(OUT/"ensemble_paths.csv")))
    d={}
    for r in rows:
        c=r["condition"]; e=int(r["e"])
        d.setdefault(c,{})[e]={k:float(v) for k,v in r.items() if k not in ("condition","e")}
    return d

def main():
    d=read_paths(); es=sorted(d["FULL"].keys())
    av=[d["FULL"][e]["actual_vol"] for e in es]; ap=[d["FULL"][e]["actual_price"] for e in es]
    styles={"FULL":("#1f77b4","-","FULL"),"MATERIAL":("#7f7f7f","--","MATERIAL"),"BLIND":("#ff7f0e",":","BLIND")}
    for key,act,ylabel,title,fn in [
        ("vol",av,"Relative volume (x pre-event median)","CASE-X v2: 19-day event, relative volume","fig_volume_v2.png"),
        ("price",ap,"Relative close (x pre-event median)","CASE-X v2: 19-day event, relative price","fig_price_v2.png")]:
        fig,ax=plt.subplots(figsize=(8.6,4.6))
        for c,(col,ls,label) in styles.items():
            med=[d[c][e][f"model_{key}_med"] for e in es]
            lo=[d[c][e][f"model_{key}_q05"] for e in es]
            hi=[d[c][e][f"model_{key}_q95"] for e in es]
            ax.plot(es,med,color=col,ls=ls,lw=2 if c=="FULL" else 1.6,label=label)
            ax.fill_between(es,lo,hi,color=col,alpha=0.12,linewidth=0)
        ax.plot(es,act,color="black",marker="o",ms=3,lw=2,label="Actual")
        for e,lab in [(2,"E2"),(5,"E3"),(8,"E4"),(11,"E7"),(12,"E8"),(13,"E9"),(17,"E12"),(18,"E13")]:
            ax.axvline(e,color="#666",lw=0.6,ls=":")
            ax.text(e, ax.get_ylim()[1]*0.82, lab, ha="center", va="top", fontsize=7, color="#444")
        ax.set_yscale("log"); ax.set_xlabel("Event day e (0..18; event duration = 19 trading days)")
        ax.set_ylabel(ylabel); ax.set_title(title); ax.legend(fontsize=8); ax.grid(alpha=0.25)
        fig.tight_layout(); fig.savefig(FIG/fn,dpi=160); plt.close(fig)
    print("saved",FIG)
if __name__=="__main__": main()
