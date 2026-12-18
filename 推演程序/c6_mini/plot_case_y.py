"""Figures for CASE-Y (Chinese brand/national-identity event; de-sensitized). English labels."""
from __future__ import annotations
import csv
from pathlib import Path
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

HERE=Path(__file__).resolve().parent; REPO=HERE.parents[1]
OUT=REPO/"results"/"experiments"/"C6_mini_case_y"; FIG=OUT/"figures"; FIG.mkdir(parents=True,exist_ok=True)

def read_paths():
    rows=list(csv.DictReader(open(OUT/"ensemble_paths.csv"))); d={}
    for r in rows:
        c=r["condition"]; e=int(r["e"]); d.setdefault(c,{})[e]={k:float(v) for k,v in r.items() if k not in ("condition","e")}
    return d

def main():
    d=read_paths(); es=sorted(d["FULL"].keys())
    av=[d["FULL"][e]["actual_vol"] for e in es]; ap=[d["FULL"][e]["actual_price"] for e in es]
    styles={"FULL":("#1f77b4","-","FULL"),"MATERIAL":("#7f7f7f","--","MATERIAL"),"BLIND":("#ff7f0e",":","BLIND")}
    for key,act,ylabel,title,fn in [
        ("vol",av,"Relative volume (x pre-event median)","CASE-Y: 25-day event, relative volume","fig_volume_y.png"),
        ("price",ap,"Relative close (x pre-event last close)","CASE-Y: 25-day event, relative price","fig_price_y.png")]:
        fig,ax=plt.subplots(figsize=(9,4.6))
        for c,(col,ls,label) in styles.items():
            med=[d[c][e][f"model_{key}_med"] for e in es]
            lo=[d[c][e][f"model_{key}_q05"] for e in es]
            hi=[d[c][e][f"model_{key}_q95"] for e in es]
            ax.plot(es,med,color=col,ls=ls,lw=2 if c=="FULL" else 1.6,label=label)
            ax.fill_between(es,lo,hi,color=col,alpha=0.12,linewidth=0)
        ax.plot(es,act,color="black",marker="o",ms=3,lw=2,label="Actual")
        ax.axvline(12.5,color="#b22222",lw=1.2,ls="--")
        ax.text(12.2, ax.get_ylim()[1]*0.82, "stage1 | stage2", ha="right", va="top", fontsize=8, color="#b22222")
        for e,lab in [(5,"E6"),(6,"E7"),(8,"E9"),(9,"E10"),(13,"E14"),(19,"E20"),(22,"E23"),(24,"E25")]:
            ax.axvline(e,color="#666",lw=0.5,ls=":")
            ax.text(e, ax.get_ylim()[0]*1.06, lab, ha="center", va="bottom", fontsize=6.5, color="#444")
        ax.set_xlabel("Event day e (0..24; event duration = 25 trading days)")
        ax.set_ylabel(ylabel); ax.set_title(title); ax.legend(fontsize=8); ax.grid(alpha=0.25)
        fig.tight_layout(); fig.savefig(FIG/fn,dpi=160); plt.close(fig)
    print("saved",FIG)
if __name__=="__main__": main()
