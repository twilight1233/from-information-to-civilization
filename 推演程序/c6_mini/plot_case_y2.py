"""Plots for CASE-Y v2 (nonlinear model; 25-day event; stage split)."""
from __future__ import annotations
import csv
from pathlib import Path
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
HERE=Path(__file__).resolve().parent; REPO=HERE.parents[1]
OUT=REPO/"results"/"experiments"/"C6_mini_case_y2"; FIG=OUT/"figures"; FIG.mkdir(parents=True,exist_ok=True)

def read_paths():
    rows=list(csv.DictReader(open(OUT/"ensemble_paths.csv"))); d={}
    for r in rows:
        c=r["condition"]; e=int(r["e"]); d.setdefault(c,{})[e]={k:float(v) for k,v in r.items() if k not in ("condition","e")}
    return d

def main():
    d=read_paths(); es=sorted(d["FULL"].keys())
    av=[d["FULL"][e]["actual_vol"] for e in es]; ap=[d["FULL"][e]["actual_price"] for e in es]
    styles={"FULL":("#1f77b4","-","FULL (nonlinear)"),"MATERIAL":("#7f7f7f","--","MATERIAL"),"BLIND":("#ff7f0e",":","BLIND")}
    for key,act,ylabel,title,fn in [
        ("vol",av,"Relative volume (x pre-event median)","CASE-Y v2: 25-day event, relative volume","fig_volume_y2.png"),
        ("price",ap,"Relative close (x pre-event last close)","CASE-Y v2: 25-day event, relative price","fig_price_y2.png")]:
        fig,ax=plt.subplots(figsize=(9.2,4.6))
        for c,(col,ls,label) in styles.items():
            med=[d[c][e][f"model_{key}_med"] for e in es]; lo=[d[c][e][f"model_{key}_q05"] for e in es]; hi=[d[c][e][f"model_{key}_q95"] for e in es]
            ax.plot(es,med,color=col,ls=ls,lw=2 if c=="FULL" else 1.6,label=label); ax.fill_between(es,lo,hi,color=col,alpha=0.12,linewidth=0)
        ax.plot(es,act,color="black",marker="o",ms=3,lw=2,label="Actual")
        ax.axvline(12.5,color="#b22222",ls="--",lw=1.2); ax.text(12.3,ax.get_ylim()[1]*0.82,"stage1 | stage2",ha="right",fontsize=8,color="#b22222")
        for e,lab in [(5,"E6"),(6,"E7"),(13,"E14"),(19,"E20"),(22,"E23"),(24,"E25")]:
            ax.axvline(e,color="#666",lw=0.5,ls=":"); ax.text(e,ax.get_ylim()[0]*1.06,lab,ha="center",va="bottom",fontsize=6.5,color="#444")
        ax.set_xlabel("Event day e (0..24; event duration = 25 trading days)"); ax.set_ylabel(ylabel); ax.set_title(title); ax.legend(fontsize=8); ax.grid(alpha=0.25)
        fig.tight_layout(); fig.savefig(FIG/fn,dpi=160); plt.close(fig)
    # nonlinear response illustration: logistic and power-law volume
    import numpy as np
    fig,axs=plt.subplots(1,2,figsize=(10,3.8))
    x=np.linspace(-6,6,400); axs[0].plot(x,1/(1+np.exp(-x)),color="#1f77b4"); axs[0].axhline(0.5,color="#999",lw=0.5,ls=":"); axs[0].set_title("sigmoid buy/sell response"); axs[0].set_xlabel("linear index"); axs[0].set_ylabel("probability")
    a=np.linspace(0.02,0.9,300); axs[1].plot(a,0.25+26.35*(a**1.393),label="activity term (k=26.35, gamma=1.393)"); axs[1].plot(a,0.25+26.35*(a**1.393)+1.2,label="+ salience spike 1.2")
    axs[1].set_yscale("log"); axs[1].set_xlabel("trading activity (buy+sell)"); axs[1].set_ylabel("volume multiplier"); axs[1].set_title("power-law volume + salience spike"); axs[1].legend(fontsize=7)
    for ax in axs: ax.grid(alpha=0.25)
    fig.tight_layout(); fig.savefig(FIG/"fig_nonlinear_y2.png",dpi=160); plt.close(fig)
    print("saved",FIG)
if __name__=="__main__": main()
