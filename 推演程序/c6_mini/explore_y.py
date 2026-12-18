"""Exploratory plots for CASE-Y (de-sensitized raw data patterns)."""
from __future__ import annotations
import csv
from pathlib import Path
import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

HERE=Path(__file__).resolve().parent; REPO=HERE.parents[1]
OUT=REPO/"results"/"experiments"/"C6_mini_case_y2"; FIG=OUT/"figures"; FIG.mkdir(parents=True,exist_ok=True)

def main():
    rows=list(csv.DictReader(open(HERE/"data"/"case_y_daily.csv")))
    e=np.array([int(r['e']) for r in rows]); p=np.array([float(r['close_norm']) for r in rows]); v=np.array([float(r['volume_norm']) for r in rows])
    ret=np.zeros_like(p); ret[1:]=p[1:]/p[:-1]-1
    fig,axes=plt.subplots(3,1,figsize=(9.2,8.0),sharex=True)
    axes[0].plot(e,p,color="#1f77b4",marker="o",ms=3,lw=2)
    axes[0].axvline(12.5,color="#b22222",ls="--",lw=1.2); axes[0].text(12.3,p.min()*1.01,"stage1 | stage2",ha="right",fontsize=8,color="#b22222")
    axes[0].set_ylabel("Relative close"); axes[0].set_title("CASE-Y de-sensitized data: 25-day event (price, volume, returns)")
    axes[0].annotate("second dip (e19)",xy=(19,p[19]),xytext=(15.2,0.925),arrowprops=dict(arrowstyle="->",color="#444"),fontsize=8)
    axes[0].annotate("recovery (e24)",xy=(24,p[24]),xytext=(20.2,0.968),arrowprops=dict(arrowstyle="->",color="#444"),fontsize=8)
    axes[0].grid(alpha=0.25)
    axes[1].bar(e,v,color="#ff7f0e",alpha=0.75)
    axes[1].axvline(12.5,color="#b22222",ls="--",lw=1.2); axes[1].set_ylabel("Relative volume")
    axes[1].annotate("first wave",xy=(5.5,2.4),xytext=(1.5,2.55),arrowprops=dict(arrowstyle="->",color="#444"),fontsize=8)
    axes[1].annotate("second wave",xy=(13.5,2.41),xytext=(14.2,2.55),arrowprops=dict(arrowstyle="->",color="#444"),fontsize=8)
    axes[1].annotate("late spikes",xy=(22,2.14),xytext=(18.5,2.4),arrowprops=dict(arrowstyle="->",color="#444"),fontsize=8)
    axes[1].grid(alpha=0.25)
    axes[2].bar(e,ret*100,color=["#2ca02c" if x>=0 else "#d62728" for x in ret],alpha=0.75)
    axes[2].axvline(12.5,color="#b22222",ls="--",lw=1.2); axes[2].axhline(0,color="#333",lw=0.8)
    axes[2].set_ylabel("Daily return (%)"); axes[2].set_xlabel("Event day e (0..24; event duration = 25 trading days)")
    axes[2].grid(alpha=0.25)
    fig.tight_layout(); fig.savefig(FIG/"fig_explore_y.png",dpi=160); plt.close(fig)
    print("saved",FIG/"fig_explore_y.png")
if __name__=="__main__": main()
