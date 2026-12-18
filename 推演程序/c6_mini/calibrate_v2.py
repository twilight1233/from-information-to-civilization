"""V2 calibration: event-only 19-day CASE-X; calibrate on early 9 event days (e=0..8).
Validation e=9..18 untouched. Post-hoc iteration (not the original pre-registered v1)."""
from __future__ import annotations
import argparse, csv, json, time
from pathlib import Path
import numpy as np
import model_v2 as model

HERE = Path(__file__).resolve().parent
OUT = HERE / "calibration_v2"; OUT.mkdir(exist_ok=True)
RANGES = {
    "a_news": (3.5, 8.0), "b_news": (2.5, 5.5), "buy_news": (1.5, 4.5),
    "buy_mom": (1.0, 4.0), "buy_bel": (1.0, 3.0), "buy_att": (0.5, 2.0),
    "buy_id": (0.5, 2.0), "vol_k": (30.0, 60.0), "vol_gamma": (1.0, 1.35),
    "k_flow": (0.9, 1.6), "k_mom": (0.0, 0.45), "k_rev": (0.03, 0.14),
    "sell_mat": (1.0, 3.0), "k_short": (0.1, 0.9), "cover0": (0.01, 0.06),
    "att_sat": (0.0, 0.8), "mom_sat": (0.0, 0.7),
}
TRAIN_N = model.TRAIN_END + 1  # 9

def sample(rng):
    return {k: float(rng.uniform(lo, hi)) for k, (lo, hi) in RANGES.items()}

def eval_params(p, data, seeds):
    vp, pp = [], []
    for s in seeds:
        o = model.simulate(p, seed=s, n_days=TRAIN_N, n_agents=p["n_agents"], data=data)
        vp.append(o["vol"]); pp.append(o["price"])
    vp = np.mean(vp, axis=0); pp = np.mean(pp, axis=0)
    mv = model.metrics(vp, data.volume_norm[:TRAIN_N]); mp = model.metrics(pp, data.close_norm[:TRAIN_N])
    return 0.5*mv["rmse"] + 0.5*mp["rmse"], mv, mp

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--n-sets", type=int, default=500); ap.add_argument("--n-seeds", type=int, default=4)
    ap.add_argument("--n-agents", type=int, default=1200); ap.add_argument("--sample-seed", type=int, default=20261219)
    args = ap.parse_args()
    data = model.load_case_data(); rng = np.random.default_rng(args.sample_seed)
    seeds = list(range(2001, 2001 + args.n_seeds))
    rows = []; best = None; t0 = time.time()
    base = model.default_params(n_agents=args.n_agents)
    for i in range(args.n_sets):
        over = sample(rng); p = model.default_params(n_agents=args.n_agents, **over)
        loss, mv, mp = eval_params(p, data, seeds)
        row = dict(i=i, loss=loss, vol_rmse=mv["rmse"], vol_corr=mv["corr"], price_rmse=mp["rmse"], price_corr=mp["corr"]); row.update(over)
        rows.append(row)
        if best is None or loss < best["loss"]:
            best = row; print(f"[{i:03d}] best loss={loss:.4f} vol={mv['rmse']:.3f}/{mv['corr']:.2f} price={mp['rmse']:.3f}/{mp['corr']:.2f}", flush=True)
    rows.sort(key=lambda r: r["loss"])
    with open(OUT/"calibration_results.csv","w",newline="") as f:
        w=csv.DictWriter(f,fieldnames=list(rows[0].keys())); w.writeheader(); w.writerows(rows)
    selected = {k: best[k] for k in RANGES}
    params = model.default_params(n_agents=2000, **selected)
    json.dump(params, open(HERE/"params_v2_selected.json","w"), indent=2, sort_keys=True)
    json.dump({"selected":best,"n_sets":args.n_sets,"n_seeds":args.n_seeds,"n_agents_calibration":args.n_agents,"elapsed_s":time.time()-t0}, open(OUT/"selected_summary.json","w"), indent=2)
    print("BEST", json.dumps(best, indent=2))
if __name__ == "__main__": main()
