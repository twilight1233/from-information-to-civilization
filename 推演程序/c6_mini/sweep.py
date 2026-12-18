"""Exploratory nonlinear sweep for C6-mini CASE-X.

Pre-registered as exploratory: narrative gain g x platform algorithm a, 64 worlds/cell.
g scales narrative/identity/media response parameters; a sets algo amplification.
Writes results/experiments/C6_mini_case/sweep.csv.
"""
from __future__ import annotations
import csv, json, time
from pathlib import Path
import numpy as np

import model

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
OUT = REPO / "results" / "experiments" / "C6_mini_case"
OUT.mkdir(parents=True, exist_ok=True)
G_VALUES = [0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5]
A_VALUES = [0.0, 0.5, 1.0, 1.5, 2.0]
N_WORLDS = 64
N_AGENTS = 1200
G_KEYS = ["a_news", "b_news", "buy_news", "buy_att", "buy_bel", "buy_id", "i_news", "i_restrict"]


def main():
    data = model.load_case_data()
    base = json.load(open(HERE / "params_selected.json"))
    rows = []
    t0 = time.time()
    for g in G_VALUES:
        for a in A_VALUES:
            p = dict(base)
            for k in G_KEYS:
                p[k] = base[k] * g
            p["algo"] = a
            ens, _ = model.run_ensemble(p, data, n_worlds=N_WORLDS, seeds=list(range(1, N_WORLDS+1)), event_mode="conditioned", n_agents=N_AGENTS)
            vol = ens["vol"][:, model.VALIDATION_START:]
            price = ens["price"][:, model.VALIDATION_START:]
            med_v = np.median(vol, axis=0)
            med_p = np.median(price, axis=0)
            peak_v = float(med_v.max()); peak_t = int(np.argmax(med_v) + model.VALIDATION_START)
            peak_p = float(med_p.max())
            # distribution of per-world peak volume
            w_peaks = vol.max(axis=1)
            row = dict(
                narrative_gain=g, algo=a,
                median_peak_vol=peak_v, median_peak_day=peak_t,
                median_peak_price=peak_p,
                vol_t36=float(med_v[0]), vol_t38=float(med_v[2]), vol_t39=float(med_v[3]), vol_t40=float(med_v[4]),
                median_validation_vol=float(np.median(med_v)), median_validation_price=float(np.median(med_p)),
                world_peak_vol_p05=float(np.quantile(w_peaks, 0.05)),
                world_peak_vol_p50=float(np.quantile(w_peaks, 0.50)),
                world_peak_vol_p95=float(np.quantile(w_peaks, 0.95)),
            )
            rows.append(row)
        print(f"g={g:.2f} done elapsed={time.time()-t0:.1f}s", flush=True)
    with open(OUT / "sweep.csv", "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0].keys())); w.writeheader(); w.writerows(rows)
    print("saved", OUT / "sweep.csv", "elapsed", time.time()-t0)

if __name__ == "__main__":
    main()
