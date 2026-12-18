"""Pre-registered calibration for C6-mini CASE-X.

Random search on training window only (t=0..35); validation never used.
Run: python3 calibrate.py --n-sets 300 --n-seeds 4 --n-agents 1200
"""
from __future__ import annotations
import argparse, csv, json, time
from pathlib import Path

import numpy as np

import model

HERE = Path(__file__).resolve().parent
OUT = HERE / "calibration"
OUT.mkdir(exist_ok=True)

RANGES = {
    "a_news": (3.5, 7.0),
    "b_news": (2.5, 5.0),
    "buy_news": (1.5, 4.0),
    "buy_mom": (1.0, 4.0),
    "buy_bel": (1.0, 3.0),
    "buy_att": (0.5, 2.0),
    "buy_id": (0.5, 2.0),
    "vol_k": (30.0, 60.0),
    "vol_gamma": (1.0, 1.35),
    "k_flow": (0.9, 1.4),
    "k_rev": (0.04, 0.12),
    "sell_mat": (1.0, 3.0),
}
TRAIN_N = model.TRAIN_END + 1  # 36


def sample(rng):
    return {k: float(rng.uniform(lo, hi)) for k, (lo, hi) in RANGES.items()}


def eval_params(p, data, seeds):
    vol_preds, price_preds = [], []
    for s in seeds:
        o = model.simulate(p, seed=s, n_days=TRAIN_N, n_agents=p["n_agents"], data=data)
        vol_preds.append(o["vol"])
        price_preds.append(o["price"])
    vol_pred = np.mean(vol_preds, axis=0)
    price_pred = np.mean(price_preds, axis=0)
    mv = model.metrics(vol_pred, data.volume_norm[:TRAIN_N])
    mp = model.metrics(price_pred, data.close_norm[:TRAIN_N])
    loss = 0.65 * mv["rmse"] + 0.35 * mp["rmse"]
    return loss, mv, mp, vol_pred, price_pred


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--n-sets", type=int, default=300)
    ap.add_argument("--n-seeds", type=int, default=4)
    ap.add_argument("--n-agents", type=int, default=1200)
    ap.add_argument("--sample-seed", type=int, default=20261218)
    args = ap.parse_args()
    data = model.load_case_data()
    rng = np.random.default_rng(args.sample_seed)
    base = model.default_params(n_agents=args.n_agents)
    seeds = list(range(1001, 1001 + args.n_seeds))
    rows = []
    best = None
    t0 = time.time()
    for i in range(args.n_sets):
        over = sample(rng)
        p = model.default_params(n_agents=args.n_agents, **over)
        loss, mv, mp, _, _ = eval_params(p, data, seeds)
        row = dict(i=i, loss=loss, vol_rmse=mv["rmse"], vol_corr=mv["corr"], price_rmse=mp["rmse"], price_corr=mp["corr"])
        row.update(over)
        rows.append(row)
        if best is None or loss < best["loss"]:
            best = row
            print(f"[{i:03d}] new best loss={loss:.4f} vol_rmse={mv['rmse']:.3f} vol_corr={mv['corr']:.2f} price_rmse={mp['rmse']:.3f}", flush=True)
        elif i % 25 == 0:
            print(f"[{i:03d}] loss={loss:.4f} best={best['loss']:.4f} elapsed={time.time()-t0:.1f}s", flush=True)
    rows.sort(key=lambda r: r["loss"])
    with open(OUT / "calibration_results.csv", "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        w.writeheader(); w.writerows(rows)
    selected = {k: best[k] for k in RANGES}
    params = model.default_params(n_agents=2000, **selected)
    with open(HERE / "params_selected.json", "w") as f:
        json.dump(params, f, indent=2, sort_keys=True)
    with open(OUT / "selected_summary.json", "w") as f:
        json.dump({"selected": best, "n_sets": args.n_sets, "n_seeds": args.n_seeds, "n_agents_calibration": args.n_agents, "elapsed_s": time.time()-t0}, f, indent=2)
    print("BEST", json.dumps(best, indent=2))
    print("saved", HERE / "params_selected.json", "elapsed", time.time()-t0)

if __name__ == "__main__":
    main()
