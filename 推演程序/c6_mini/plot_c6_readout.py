"""Plot C6-opinion readout (C4.1 8x1000y)."""
from __future__ import annotations
import csv
from pathlib import Path
import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

HERE=Path(__file__).resolve().parent; REPO=HERE.parents[1]
OUT=REPO/"results"/"experiments"/"C6_opinion_readout_C41"; FIG=OUT/"figures"; FIG.mkdir(parents=True,exist_ok=True)

def main():
    rows=list(csv.DictReader(open(OUT/"c6_opinion_summary.csv")))
    y=np.array([int(r["year"]) for r in rows])
    def col(k): return np.array([float(r[k]) for r in rows])
    fig,axs=plt.subplots(2,2,figsize=(11,7.2),sharex=True)
    # NC decomposition
    ax=axs[0,0]
    ax.plot(y,col("NC_existing"),color="#1f77b4",lw=2,label="C4 NC (existing)")
    ax.plot(y,col("civic_identity_spont"),color="#2ca02c",lw=2,label="civic identity (bottom-up proxy)")
    ax.plot(y,col("regime_loyalty"),color="#ff7f0e",lw=1.6,ls="--",label="regime loyalty")
    ax.set_title("National consciousness decomposition"); ax.set_ylabel("0-100"); ax.legend(fontsize=8); ax.grid(alpha=0.25)
    # narrative states
    ax=axs[0,1]
    for k,lab in [("attention","attention"),("trust","trust"),("identity","identity"),("damage","damage"),("narrative_capture","narrative capture")]:
        ax.plot(y,col(k),lw=1.6,label=lab)
    ax.set_title("C6 narrative readout (heuristic)"); ax.set_ylabel("0-1"); ax.legend(fontsize=8); ax.grid(alpha=0.25)
    # blocs
    ax=axs[1,0]
    ax.plot(y,col("bloc_count"),color="#9467bd",lw=2,label="bloc count (alliance components)")
    ax.plot(y,col("largest_bloc"),color="#8c564b",lw=1.8,label="largest bloc size")
    ax.plot(y,col("alliances_active"),color="#17becf",lw=1.5,ls="--",label="active alliances")
    ax.set_title("Alliance blocs above the polity level"); ax.set_ylabel("count"); ax.legend(fontsize=8); ax.grid(alpha=0.25)
    ax.set_xlabel("year")
    # alliance identity/similarity
    ax=axs[1,1]
    ax.plot(y,col("alliance_sim_mean"),color="#d62728",lw=2,label="mean alliance similarity")
    ax.plot(y,col("high_sim_share"),color="#7f7f7f",lw=1.5,ls=":",label="share with sim>=0.65")
    ax.plot(y,col("bloc_share"),color="#2ca02c",lw=1.8,label="largest bloc share of polities")
    ax.set_title("Alliance identity & bloc concentration"); ax.set_ylabel("0-1 / share"); ax.legend(fontsize=8); ax.grid(alpha=0.25); ax.set_xlabel("year")
    fig.suptitle("C6-opinion readout on civsim C4.1 (8 worlds x 1000 years; medians; no feedback into main model)")
    fig.tight_layout(); fig.savefig(FIG/"fig_c6_readout.png",dpi=160); plt.close(fig)
    print("saved",FIG/"fig_c6_readout.png")
if __name__=="__main__": main()
