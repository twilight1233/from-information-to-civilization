"""CASE-Y: calibrate on Stage 1 (e=0..12) only; Stage 2 hidden for forecast."""
from __future__ import annotations
import argparse, csv, json, time
from pathlib import Path
import numpy as np
import model_y2 as model

HERE=Path(__file__).resolve().parent; OUT=HERE/"calibration_y2"; OUT.mkdir(exist_ok=True)
RANGES={
 "a_news":(1.0,5.0),"t_news":(0.2,2.0),"t_id":(-1.0,0.0),"i_news":(0.2,2.0),"i_neg":(0.2,2.0),
 "buy0":(-4.0,-2.0),"buy_trust":(0.5,3.0),"buy_news":(0.0,2.0),"buy_mom":(0.0,2.0),"buy_id":(0.0,2.0),
 "sell0":(-4.0,-2.0),"sell_trust":(0.0,2.0),"sell_news":(0.0,2.0),"sell_loss":(0.0,2.0),"sell_id":(0.0,2.0),
 "vol_k":(10.0,60.0),"vol_gamma":(1.0,1.4),"k_flow":(0.2,1.2),"k_mom":(0.0,0.4),"k_rev":(0.02,0.15),
 "sell_mat":(0.5,3.0),"att_sat":(0.0,0.8),"mom_sat":(0.0,0.6),
 "d_gain":(0.0,0.5),"d_decay":(0.05,0.4),"d_trust":(0.0,1.5),"vol_sal":(0.0,1.5),
}
TRAIN_N=model.STAGE1_END+1

def sample(rng): return {k:float(rng.uniform(lo,hi)) for k,(lo,hi) in RANGES.items()}

def evaluate(p,data,seeds):
    vp=[]; pp=[]
    for s in seeds:
        o=model.simulate(p,seed=s,n_days=TRAIN_N,n_agents=p["n_agents"],data=data)
        vp.append(o["vol"]); pp.append(o["price"])
    vp=np.mean(vp,axis=0); pp=np.mean(pp,axis=0)
    mv=model.metrics(vp,data.volume_norm[:TRAIN_N]); mp=model.metrics(pp,data.close_norm[:TRAIN_N])
    return 0.5*mv["rmse"]+0.5*mp["rmse"],mv,mp

def main():
    ap=argparse.ArgumentParser(); ap.add_argument("--n-sets",type=int,default=600); ap.add_argument("--n-seeds",type=int,default=4); ap.add_argument("--n-agents",type=int,default=1200); ap.add_argument("--sample-seed",type=int,default=20261221)
    args=ap.parse_args(); data=model.load_case_data(); rng=np.random.default_rng(args.sample_seed)
    seeds=list(range(3001,3001+args.n_seeds)); rows=[]; best=None; t0=time.time()
    for i in range(args.n_sets):
        over=sample(rng); p=model.default_params(n_agents=args.n_agents,**over)
        loss,mv,mp=evaluate(p,data,seeds)
        row=dict(i=i,loss=loss,vol_rmse=mv["rmse"],vol_corr=mv["corr"],price_rmse=mp["rmse"],price_corr=mp["corr"]); row.update(over); rows.append(row)
        if best is None or loss<best["loss"]:
            best=row; print(f"[{i:03d}] best loss={loss:.4f} vol={mv['rmse']:.3f}/{mv['corr']:.2f} price={mp['rmse']:.3f}/{mp['corr']:.2f}",flush=True)
    rows.sort(key=lambda r:r["loss"])
    with open(OUT/"calibration_results.csv","w",newline="") as f:
        w=csv.DictWriter(f,fieldnames=list(rows[0].keys())); w.writeheader(); w.writerows(rows)
    selected={k:best[k] for k in RANGES}; params=model.default_params(n_agents=2000,**selected)
    json.dump(params,open(HERE/"params_y2_selected.json","w"),indent=2,sort_keys=True)
    json.dump({"selected":best,"n_sets":args.n_sets,"n_seeds":args.n_seeds,"n_agents_calibration":args.n_agents,"elapsed_s":time.time()-t0},open(OUT/"selected_summary.json","w"),indent=2)
    print("BEST",json.dumps(best,indent=2))
if __name__=="__main__": main()
