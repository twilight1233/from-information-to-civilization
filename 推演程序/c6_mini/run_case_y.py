"""CASE-Y: 25 trading days; stage1 e0..12 calibration, stage2 e13..24 held-out forecast.
FULL / MATERIAL / BLIND ensembles; stage-wise error diagnosis."""
from __future__ import annotations
import csv, hashlib, json, time
from pathlib import Path
import numpy as np
import model_y as model

HERE=Path(__file__).resolve().parent
REPO=HERE.parents[1]
OUT=REPO/"results"/"experiments"/"C6_mini_case_y"; OUT.mkdir(parents=True,exist_ok=True)
N_WORLDS=256; SEEDS=list(range(1,N_WORLDS+1))
S1=slice(0,13); S2=slice(13,25); FULL=slice(0,25)

def actual_metrics(data):
    a_v=data.volume_norm; a_p=data.close_norm
    a_ret=np.zeros_like(a_p); a_ret[1:]=a_p[1:]/a_p[:-1]-1.0
    return a_v,a_p,a_ret

def summarize(name,ens,data):
    a_v,a_p,a_ret=actual_metrics(data)
    med_v=np.median(ens["vol"],axis=0); med_p=np.median(ens["price"],axis=0)
    q05_v,q95_v=np.quantile(ens["vol"],[0.05,0.95],axis=0); q05_p,q95_p=np.quantile(ens["price"],[0.05,0.95],axis=0)
    metrics_by={}
    for tag,sl in [("stage1",S1),("stage2",S2),("full",FULL)]:
        mv=model.metrics(med_v[sl],a_v[sl]); mp=model.metrics(med_p[sl],a_p[sl])
        metrics_by[tag]=dict(vol_rmse=mv["rmse"],vol_mae=mv["mae"],vol_corr=mv["corr"],vol_bias=mv["bias"],
                             price_rmse=mp["rmse"],price_mae=mp["mae"],price_corr=mp["corr"],price_bias=mp["bias"])
    # per-world stage metrics
    wm=[]
    for i in range(ens["vol"].shape[0]):
        row={"seed":SEEDS[i]}
        for tag,sl in [("s1",S1),("s2",S2)]:
            mv=model.metrics(ens["vol"][i,sl],a_v[sl]); mp=model.metrics(ens["price"][i,sl],a_p[sl])
            row[f"{tag}_vol_rmse"]=mv["rmse"]; row[f"{tag}_vol_corr"]=mv["corr"]
            row[f"{tag}_price_rmse"]=mp["rmse"]; row[f"{tag}_price_corr"]=mp["corr"]
        wm.append(row)
    med_ret=np.median(ens["ret"],axis=0)
    da1=float(np.mean(np.sign(med_ret[S1])==np.sign(a_ret[S1])))
    da2=float(np.mean(np.sign(med_ret[S2])==np.sign(a_ret[S2])))
    cov_v_s1=float(np.mean((a_v[S1]>=q05_v[S1])&(a_v[S1]<=q95_v[S1])))
    cov_p_s1=float(np.mean((a_p[S1]>=q05_p[S1])&(a_p[S1]<=q95_p[S1])))
    cov_v_s2=float(np.mean((a_v[S2]>=q05_v[S2])&(a_v[S2]<=q95_v[S2])))
    cov_p_s2=float(np.mean((a_p[S2]>=q05_p[S2])&(a_p[S2]<=q95_p[S2])))
    out=dict(condition=name, **metrics_by, dir_acc_stage1=da1, dir_acc_stage2=da2,
             cov_vol_stage1=cov_v_s1, cov_price_stage1=cov_p_s1,
             cov_vol_stage2=cov_v_s2, cov_price_stage2=cov_p_s2,
             median_ratio_vol_s1=float(np.median(med_v[S1]/a_v[S1])), median_ratio_price_s1=float(np.median(med_p[S1]/a_p[S1])),
             median_ratio_vol_s2=float(np.median(med_v[S2]/a_v[S2])), median_ratio_price_s2=float(np.median(med_p[S2]/a_p[S2])))
    return out,wm,med_v,med_p,q05_v,q95_v,q05_p,q95_p

def main():
    data=model.load_case_data(); base=json.load(open(HERE/"params_y_selected.json")); base=model.default_params(**base)
    conditions={"FULL":(base,"conditioned"),"MATERIAL":(model.material_params(base),"conditioned"),"BLIND":(base,"blind")}
    t0=time.time(); rows=[]; worlds=[]; paths=[]
    for name,(p,mode) in conditions.items():
        print("running",name,flush=True)
        ens,seeds=model.run_ensemble(p,data,n_worlds=N_WORLDS,seeds=SEEDS,event_mode=mode,n_agents=2000)
        row,wm,med_v,med_p,q05_v,q95_v,q05_p,q95_p=summarize(name,ens,data)
        rows.append(row)
        for i,w in enumerate(wm): w=dict(w); w["condition"]=name; worlds.append(w)
        for e in range(25):
            paths.append(dict(condition=name,e=e,actual_vol=float(data.volume_norm[e]),actual_price=float(data.close_norm[e]),
                              model_vol_med=float(med_v[e]),model_vol_q05=float(q05_v[e]),model_vol_q95=float(q95_v[e]),
                              model_price_med=float(med_p[e]),model_price_q05=float(q05_p[e]),model_price_q95=float(q95_p[e])))
    with open(OUT/"condition_summary.csv","w",newline="") as f:
        w=csv.DictWriter(f,fieldnames=list(rows[0].keys())); w.writeheader(); w.writerows(rows)
    with open(OUT/"ensemble_paths.csv","w",newline="") as f:
        w=csv.DictWriter(f,fieldnames=list(paths[0].keys())); w.writeheader(); w.writerows(paths)
    with open(OUT/"world_metrics.csv","w",newline="") as f:
        w=csv.DictWriter(f,fieldnames=list(worlds[0].keys())); w.writeheader(); w.writerows(worlds)
    S={r["condition"]:r for r in rows}
    out=dict(case="CASE-Y",event_days=25,stage1="e0..12",stage2="e13..24",n_worlds=N_WORLDS,n_agents=2000,
             seeds=SEEDS,elapsed_s=time.time()-t0,params=base,summaries=S,
             data_sha256=hashlib.sha256(open(HERE/"data"/"case_y_daily.csv","rb").read()).hexdigest(),
             params_sha256=hashlib.sha256(json.dumps(base,sort_keys=True).encode()).hexdigest())
    json.dump(out,open(OUT/"run.json","w"),indent=2)
    print(json.dumps({k:{kk:(round(vv,4) if isinstance(vv,(int,float)) else vv) for kk,vv in v.items()} for k,v in S.items()},indent=2))
    print("elapsed",time.time()-t0)
if __name__=="__main__": main()
