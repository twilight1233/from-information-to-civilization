"""Run preregistered C6-mini CASE-X validation ensembles.

Full vs material ablation vs blind (no future events) + exploratory ablations.
Writes results to repo results/experiments/C6_mini_case/.
"""
from __future__ import annotations
import csv, hashlib, json, time
from pathlib import Path

import numpy as np

import model

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
OUT = REPO / "results" / "experiments" / "C6_mini_case"
OUT.mkdir(parents=True, exist_ok=True)

N_WORLDS = 256
SEEDS = list(range(1, N_WORLDS + 1))
VAL = slice(model.VALIDATION_START, None)


def actual_metrics(data):
    a_vol = data.volume_norm[VAL]
    a_price = data.close_norm[VAL]
    a_ret = a_price / data.close_norm[model.VALIDATION_START - 1: -1] - 1.0
    return a_vol, a_price, a_ret


def condition_summary(name, ens, data):
    a_vol, a_price, a_ret = actual_metrics(data)
    # ensemble medians / quantiles
    med_v = np.median(ens["vol"], axis=0)[VAL]
    med_p = np.median(ens["price"], axis=0)[VAL]
    q05_v, q95_v = np.quantile(ens["vol"], [0.05, 0.95], axis=0)[:, VAL]
    q05_p, q95_p = np.quantile(ens["price"], [0.05, 0.95], axis=0)[:, VAL]
    mv = model.metrics(med_v, a_vol)
    mp = model.metrics(med_p, a_price)
    # per-world metrics
    wm = []
    for i in range(ens["vol"].shape[0]):
        mv_i = model.metrics(ens["vol"][i, VAL], a_vol)
        mp_i = model.metrics(ens["price"][i, VAL], a_price)
        ret_i = ens["ret"][i, VAL]
        dir_i = float(np.mean(np.sign(ret_i) == np.sign(a_ret)))
        wm.append(dict(vol_rmse=mv_i["rmse"], vol_corr=mv_i["corr"], price_rmse=mp_i["rmse"], price_corr=mp_i["corr"], dir_acc=dir_i,
                       peak_vol_day=int(np.argmax(ens["vol"][i, VAL]) + model.VALIDATION_START),
                       peak_price_day=int(np.argmax(ens["price"][i, VAL]) + model.VALIDATION_START)))
    peaks_v = [w["peak_vol_day"] for w in wm]
    peaks_p = [w["peak_price_day"] for w in wm]
    dir_acc = float(np.mean(np.sign(ens["ret"][:, VAL].mean(axis=0)) == np.sign(a_ret)))
    # actual peaks
    actual_peak_v = int(np.argmax(a_vol) + model.VALIDATION_START)
    actual_peak_p = int(np.argmax(a_price) + model.VALIDATION_START)
    model_peak_v = int(np.argmax(med_v) + model.VALIDATION_START)
    model_peak_p = int(np.argmax(med_p) + model.VALIDATION_START)
    # restriction response (t=38,39,40)
    def val_at(arr, t): return float(np.median(arr[:, t]))
    resp = dict(
        vol_t38=val_at(ens["vol"], 38), vol_t39=val_at(ens["vol"], 39), vol_t40=val_at(ens["vol"], 40),
        price_t38=val_at(ens["price"], 38), price_t39=val_at(ens["price"], 39), price_t40=val_at(ens["price"], 40),
    )
    coverage_v = float(np.mean((a_vol >= q05_v) & (a_vol <= q95_v)))
    coverage_p = float(np.mean((a_price >= q05_p) & (a_price <= q95_p)))
    out = dict(
        condition=name,
        vol_rmse=mv["rmse"], vol_mae=mv["mae"], vol_corr=mv["corr"], vol_bias=mv["bias"],
        price_rmse=mp["rmse"], price_mae=mp["mae"], price_corr=mp["corr"], price_bias=mp["bias"],
        actual_peak_vol_day=actual_peak_v, model_peak_vol_day=model_peak_v,
        actual_peak_price_day=actual_peak_p, model_peak_price_day=model_peak_p,
        peak_vol_day_median=float(np.median(peaks_v)), peak_price_day_median=float(np.median(peaks_p)),
        dir_acc=dir_acc, coverage_vol=coverage_v, coverage_price=coverage_p,
        **resp,
    )
    return out, wm, med_v, med_p, q05_v, q95_v, q05_p, q95_p


def main():
    data = model.load_case_data()
    base = json.load(open(HERE / "params_selected.json"))
    conditions = {
        "FULL": (base, "conditioned"),
        "MATERIAL": (model.material_params(base), "conditioned"),
        "BLIND": (base, "blind"),
        "NO_ALGO": (dict(base, algo=0.0), "conditioned"),
        "NO_IDENTITY": (dict(base, i_news=0.0, i_restrict=0.0, i_social=0.0, i_att=0.0, buy_id=0.0, sell_id=0.0), "conditioned"),
        "NO_MOMENTUM": (dict(base, buy_mom=0.0), "conditioned"),
    }
    t0 = time.time()
    summaries = []
    paths = []
    all_world = []
    for name, (p, mode) in conditions.items():
        print("running", name, flush=True)
        ens, seeds = model.run_ensemble(p, data, n_worlds=N_WORLDS, seeds=SEEDS, event_mode=mode, n_agents=2000)
        s, wm, med_v, med_p, q05_v, q95_v, q05_p, q95_p = condition_summary(name, ens, data)
        summaries.append(s)
        for i, w in enumerate(wm):
            w = dict(w); w["condition"] = name; w["seed"] = seeds[i]; all_world.append(w)
        a_vol, a_price, _ = actual_metrics(data)
        for j, t in enumerate(range(model.VALIDATION_START, data.n_days)):
            paths.append(dict(condition=name, t=t, actual_vol=float(a_vol[j]), actual_price=float(a_price[j]),
                              model_vol_med=float(med_v[j]), model_vol_q05=float(q05_v[j]), model_vol_q95=float(q95_v[j]),
                              model_price_med=float(med_p[j]), model_price_q05=float(q05_p[j]), model_price_q95=float(q95_p[j])))
    # write
    with open(OUT / "condition_summary.csv", "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(summaries[0].keys())); w.writeheader(); w.writerows(summaries)
    with open(OUT / "ensemble_paths.csv", "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(paths[0].keys())); w.writeheader(); w.writerows(paths)
    with open(OUT / "world_metrics.csv", "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=["condition","seed","vol_rmse","vol_corr","price_rmse","price_corr","dir_acc","peak_vol_day","peak_price_day"]); w.writeheader(); w.writerows(all_world)
    # success flags
    S = {s["condition"]: s for s in summaries}
    flags = dict(
        S1_vol_fit=bool(S["FULL"]["vol_rmse"] <= 0.35 and S["FULL"]["vol_corr"] >= 0.50),
        S2_peak_and_restriction=bool(abs(S["FULL"]["model_peak_vol_day"]-S["FULL"]["actual_peak_vol_day"]) <= 1
                                     and S["FULL"]["vol_t39"] < S["FULL"]["vol_t38"] and S["FULL"]["vol_t40"] >= S["FULL"]["vol_t39"]),
        S3_full_vs_material=bool((S["MATERIAL"]["vol_rmse"] - S["FULL"]["vol_rmse"]) / max(S["MATERIAL"]["vol_rmse"], 1e-9) >= 0.15
                                 and S["FULL"]["vol_corr"] > S["MATERIAL"]["vol_corr"]),
        S4_price_secondary=bool(abs(S["FULL"]["model_peak_price_day"]-S["FULL"]["actual_peak_price_day"]) <= 1
                                and S["FULL"]["price_corr"] >= 0.50 and S["FULL"]["dir_acc"] > 0.50),
        S5_full_vs_blind=bool(S["FULL"]["vol_rmse"] <= 0.90 * S["BLIND"]["vol_rmse"]),
    )
    out = dict(
        case="CASE-X", prereg="PREREGISTRATION.md v1.0", n_worlds=N_WORLDS, n_agents=2000, seeds=SEEDS,
        conditions=list(conditions.keys()), flags=flags, elapsed_s=time.time()-t0,
        params_sha256=hashlib.sha256(json.dumps(base, sort_keys=True).encode()).hexdigest(),
        data_sha256=hashlib.sha256(open(HERE/"data"/"case_x_daily.csv","rb").read()).hexdigest(),
        params=base, summaries=S,
    )
    with open(OUT / "run.json", "w") as f: json.dump(out, f, indent=2)
    print(json.dumps({"flags": flags, "summaries": {k: {kk: round(vv,4) if isinstance(vv,(int,float)) else vv for kk,vv in v.items()} for k,v in S.items()}}, indent=2))
    print("elapsed", time.time()-t0)

if __name__ == "__main__":
    main()
