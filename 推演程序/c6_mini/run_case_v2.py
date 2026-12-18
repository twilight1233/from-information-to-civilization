"""V2: event-only 19 trading days; FULL/MATERIAL/BLIND ensembles. Post-hoc iteration (not pre-registered v1)."""
from __future__ import annotations
import csv, hashlib, json, time
from pathlib import Path
import numpy as np
import model_v2 as model

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
OUT = REPO / "results" / "experiments" / "C6_mini_case_v2"
OUT.mkdir(parents=True, exist_ok=True)
N_WORLDS = 256
SEEDS = list(range(1, N_WORLDS + 1))
EARLY = slice(0, 9)
VAL = slice(9, 19)
FULL = slice(0, 19)

def actual_arrays(data):
    return data.volume_norm, data.close_norm

def summary(name, ens, data):
    a_v, a_p = actual_arrays(data)
    med_v = np.median(ens["vol"], axis=0); med_p = np.median(ens["price"], axis=0)
    q05_v, q95_v = np.quantile(ens["vol"], [0.05, 0.95], axis=0)
    q05_p, q95_p = np.quantile(ens["price"], [0.05, 0.95], axis=0)
    ret = ens["ret"].mean(axis=0)
    a_ret = np.zeros_like(a_p); a_ret[1:] = a_p[1:]/a_p[:-1] - 1.0
    def pack(med_v, med_p, sl):
        mv = model.metrics(med_v[sl], a_v[sl]); mp = model.metrics(med_p[sl], a_p[sl])
        return mv, mp
    full_v, full_p = pack(med_v, med_p, FULL)
    early_v, early_p = pack(med_v, med_p, EARLY)
    val_v, val_p = pack(med_v, med_p, VAL)
    # per-world validation metrics
    wm=[]
    for i in range(ens["vol"].shape[0]):
        mv=model.metrics(ens["vol"][i, VAL], a_v[VAL]); mp=model.metrics(ens["price"][i, VAL], a_p[VAL])
        wm.append(dict(seed=SEEDS[i], vol_rmse=mv["rmse"], vol_corr=mv["corr"], price_rmse=mp["rmse"], price_corr=mp["corr"],
                       peak_vol_day=int(np.argmax(ens["vol"][i, VAL])+9), peak_price_day=int(np.argmax(ens["price"][i, VAL])+9)))
    peak_v_actual=int(np.argmax(a_v)+0); peak_p_actual=int(np.argmax(a_p)+0)
    peak_v_model=int(np.argmax(med_v)); peak_p_model=int(np.argmax(med_p))
    # coverage full event and validation
    cov_v_full=float(np.mean((a_v>=q05_v)&(a_v<=q95_v))); cov_p_full=float(np.mean((a_p>=q05_p)&(a_p<=q95_p)))
    cov_v_val=float(np.mean((a_v[VAL]>=q05_v[VAL])&(a_v[VAL]<=q95_v[VAL]))); cov_p_val=float(np.mean((a_p[VAL]>=q05_p[VAL])&(a_p[VAL]<=q95_p[VAL])))
    # direction accuracy validation (model median ret vs actual)
    am = np.sign(ret[VAL]); aa = np.sign(a_ret[VAL]); da = float(np.mean(am==aa))
    row=dict(condition=name,
        full_vol_rmse=full_v["rmse"], full_vol_mae=full_v["mae"], full_vol_corr=full_v["corr"],
        full_price_rmse=full_p["rmse"], full_price_mae=full_p["mae"], full_price_corr=full_p["corr"],
        early_vol_rmse=early_v["rmse"], early_price_rmse=early_p["rmse"],
        val_vol_rmse=val_v["rmse"], val_vol_corr=val_v["corr"], val_price_rmse=val_p["rmse"], val_price_corr=val_p["corr"],
        actual_peak_vol_day=peak_v_actual, model_peak_vol_day=peak_v_model,
        actual_peak_price_day=peak_p_actual, model_peak_price_day=peak_p_model,
        dir_acc=da, coverage_vol_full=cov_v_full, coverage_price_full=cov_p_full,
        coverage_vol_val=cov_v_val, coverage_price_val=cov_p_val,
        world_vol_rmse_med=float(np.median([w['vol_rmse'] for w in wm])),
        world_price_rmse_med=float(np.median([w['price_rmse'] for w in wm])),
        median_ratio_vol=float(np.median(med_v[VAL]/a_v[VAL])), median_ratio_price=float(np.median(med_p[VAL]/a_p[VAL])),
    )
    return row, wm, med_v, med_p, q05_v, q95_v, q05_p, q95_p

def main():
    data=model.load_case_data(); base=json.load(open(HERE/"params_v2_final.json"))
    conditions={
        "FULL": (base,"conditioned"),
        "MATERIAL": (model.material_params(base),"conditioned"),
        "BLIND": (base,"blind"),
    }
    t0=time.time(); rows=[]; all_world=[]; paths=[]
    for name,(p,mode) in conditions.items():
        print("running",name,flush=True)
        ens,seeds=model.run_ensemble(p,data,n_worlds=N_WORLDS,seeds=SEEDS,event_mode=mode,n_agents=2000)
        row,wm,med_v,med_p,q05_v,q95_v,q05_p,q95_p=summary(name,ens,data)
        rows.append(row)
        for i,w in enumerate(wm): w=dict(w); w["condition"]=name; all_world.append(w)
        for e in range(19):
            paths.append(dict(condition=name,e=e,actual_vol=float(data.volume_norm[e]),actual_price=float(data.close_norm[e]),
                              model_vol_med=float(med_v[e]),model_vol_q05=float(q05_v[e]),model_vol_q95=float(q95_v[e]),
                              model_price_med=float(med_p[e]),model_price_q05=float(q05_p[e]),model_price_q95=float(q95_p[e])))
    with open(OUT/"condition_summary.csv","w",newline="") as f:
        w=csv.DictWriter(f,fieldnames=list(rows[0].keys())); w.writeheader(); w.writerows(rows)
    with open(OUT/"ensemble_paths.csv","w",newline="") as f:
        w=csv.DictWriter(f,fieldnames=list(paths[0].keys())); w.writeheader(); w.writerows(paths)
    with open(OUT/"world_metrics.csv","w",newline="") as f:
        w=csv.DictWriter(f,fieldnames=["condition","seed","vol_rmse","vol_corr","price_rmse","price_corr","peak_vol_day","peak_price_day"]); w.writeheader(); w.writerows(all_world)
    S={r["condition"]:r for r in rows}; f=S["FULL"]; m=S["MATERIAL"]; b=S["BLIND"]
    flags=dict(
        full_vol_rmse_lt_0_20=bool(f["full_vol_rmse"]<=0.20),
        full_price_rmse_lt_0_20=bool(f["full_price_rmse"]<=0.20),
        val_vol_rmse_lt_0_20=bool(f["val_vol_rmse"]<=0.20),
        val_price_rmse_lt_0_20=bool(f["val_price_rmse"]<=0.20),
        peak_vol_day_match=bool(f["model_peak_vol_day"]==f["actual_peak_vol_day"]),
        peak_price_day_match=bool(f["model_peak_price_day"]==f["actual_peak_price_day"]),
        full_better_than_material_vol=bool(f["full_vol_rmse"]<m["full_vol_rmse"]),
        full_better_than_blind_vol=bool(f["full_vol_rmse"]<b["full_vol_rmse"]),
    )
    out=dict(case="CASE-X", iteration="v2 event-only (post-hoc)", event_days=19, n_worlds=N_WORLDS, n_agents=2000,
             seeds=SEEDS, flags=flags, elapsed_s=time.time()-t0,
             data_sha256=hashlib.sha256(open(HERE/"data"/"case_x_event.csv","rb").read()).hexdigest(),
             params_sha256=hashlib.sha256(json.dumps(base,sort_keys=True).encode()).hexdigest(),
             params=base, summaries=S)
    json.dump(out,open(OUT/"run.json","w"),indent=2)
    print(json.dumps({"flags":flags,"summaries":{k:{kk:round(vv,4) if isinstance(vv,(int,float)) else vv for kk,vv in v.items()} for k,v in S.items()}},indent=2))
    print("elapsed",time.time()-t0)
if __name__=="__main__": main()
