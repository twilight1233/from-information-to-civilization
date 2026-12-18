"""C6-opinion readout for civsim runs (read-only; no main-model changes).

Reads stats.csv + events.jsonl from a civsim batch/world, computes:
  - spontaneous civic identity (bottom-up proxy) vs existing C4 NC vs regime loyalty;
  - narrative attention / trust / identity / damage / narrative_capture (heuristic);
  - supra-national alliance blocs from the alliance graph in events (bloc_count, largest_bloc, share);
  - alliance similarity/cohesion.

This is an OBSERVATIONAL layer, not a new causal mechanism; no feedback into C1-C4.1.
Public docs: results/experiments/C6_opinion_readout_C41/README.md
"""
from __future__ import annotations
import argparse, csv, json, math, re, statistics
from pathlib import Path
from collections import defaultdict

import numpy as np

def sigmoid(x): return 1.0/(1.0+math.exp(-max(-30.0,min(30.0,x))))

def load_stats(world_dir: Path):
    rows=list(csv.DictReader(open(world_dir/"stats.csv", encoding="utf-8")))
    for r in rows:
        for k in list(r.keys()):
            if k in ("year",): r[k]=int(float(r[k]))
            else:
                try: r[k]=float(r[k]) if r[k] not in ("", None) else 0.0
                except ValueError: r[k]=0.0
    return rows

def load_events(world_dir: Path):
    out=[]
    p=world_dir/"events.jsonl"
    if p.exists():
        for line in open(p, encoding="utf-8"):
            line=line.strip()
            if line: out.append(json.loads(line))
    return out

def components(nodes, edges):
    parent={n:n for n in nodes}
    def find(x):
        while parent[x]!=x:
            parent[x]=parent[parent[x]]; x=parent[x]
        return x
    def union(a,b):
        ra,rb=find(a),find(b)
        if ra!=rb: parent[rb]=ra
    for a,b in edges:
        if a in parent and b in parent: union(a,b)
    comps=defaultdict(list)
    for n in nodes: comps[find(n)].append(n)
    return [v for v in comps.values() if len(v)>=2]

def run_world(world_dir: Path):
    stats=load_stats(world_dir); events=load_events(world_dir)
    by_year=defaultdict(list)
    for e in events: by_year[int(e.get("year",0))].append(e)
    # initial civ IDs: use first stats row count / world_start text
    init_n=int(stats[0].get("civs",0)) if stats else 30
    for e in by_year.get(int(stats[0]["year"]),[]) if stats else []:
        m=re.search(r"(\d+)\s*个文明", e.get("text",""))
        if m: init_n=int(m.group(1)); break
    alive=set(range(init_n))
    alliances={}  # (min,max) -> sim
    # states
    att=0.30; trust=0.65; damage=0.0
    identity=min(1.0,max(0.0,float(stats[0]["mean_nc"])/100.0)) if stats else 0.4
    out=[]
    for row in stats:
        y=int(row["year"])
        evs=by_year.get(y,[])
        cnt=defaultdict(int); neg=pos=0.0
        for e in evs:
            k=e.get("kind",""); cnt[k]+=1
            a=e.get("a"); b=e.get("b")
            if k=="alliance" and a is not None and b is not None:
                m=re.search(r"相似度\s*([0-9.]+)", e.get("text","")); sim=float(m.group(1)) if m else 0.60
                if a in alive and b in alive: alliances[(min(a,b),max(a,b))]=sim
            elif k=="alliance_end" and a is not None and b is not None:
                alliances.pop((min(a,b),max(a,b)),None)
            elif k=="annex":
                if b is not None:
                    alive.discard(b); alliances={ed:s for ed,s in alliances.items() if b not in ed}
            elif k=="fission":
                if b is not None: alive.add(b)
        # active edges only among alive
        alliances={ed:s for ed,s in alliances.items() if ed[0] in alive and ed[1] in alive}
        edges=list(alliances.keys())
        blocs=components(alive, edges)
        sizes=sorted([len(c) for c in blocs], reverse=True)
        largest=sizes[0] if sizes else 0
        # event-based salience/news (threat vs positive)
        neg = 0.50*cnt.get("war_start",0)+0.12*cnt.get("battle",0)+0.35*cnt.get("famine",0)+0.35*cnt.get("epidemic",0)+0.30*cnt.get("repression",0)+0.30*cnt.get("backlash",0)+0.10*cnt.get("fission",0)
        pos = 0.40*cnt.get("peace",0)+0.40*cnt.get("restoration",0)+0.20*cnt.get("concession",0)+0.15*cnt.get("alliance",0)
        sal=1.0-math.exp(-0.8*neg-0.4*pos)
        news=(pos-neg)/(pos+neg+1.0)
        legit=row.get("mean_legitimacy",50.0)/100.0; ineq=row.get("mean_inequality",50.0)/100.0
        info=row.get("mean_info_flow",50.0)/100.0; edu=row.get("mean_education",50.0)/100.0
        part=row.get("mean_participation",50.0)/100.0; cons=row.get("mean_constraints",50.0)/100.0
        nc=row.get("mean_nc",50.0)/100.0; lang=row.get("lang_mean_comm",0.5)
        wars=row.get("wars",0.0)
        # bottom-up civic identity proxy (NOT regime loyalty/belief; includes external threat)
        threat=min(1.0,max(0.0,wars/3.0))
        spont=100.0*(0.20*info+0.18*edu+0.22*max(0.0,min(1.0,lang))+0.12*part+0.10*cons+0.08*(1.0-ineq)+0.10*threat)
        # narrative readout
        news_eff=sal*max(0.0,1.0-0.6*att)
        att=0.65*att+0.35*sigmoid(-1.2+2.5*news_eff+0.8*(info-0.5)+0.6*(legit-0.5))
        trust=0.75*trust+0.25*sigmoid(0.2+1.2*news*(0.5+0.5*sal)+1.5*(legit-0.5)+0.5*(nc-0.5)-0.5*(ineq-0.5)+0.3*(cons-0.5))
        identity=0.92*identity+0.08*sigmoid(-0.6+0.8*sal+0.8*max(0.0,-news)+1.2*(nc-0.5)+0.8*(max(0.0,min(1.0,lang))-0.5)+0.3*(info-0.5))
        damage=0.84*damage+0.25*max(0.0,-news)*sal
        capture=max(0.0,min(1.0,0.35*att+0.25*identity+0.25*damage+0.15*(1.0-cons)-0.15*part-0.10*info))
        sims=list(alliances.values())
        out.append(dict(world=int(world_dir.name.split("_")[-1]) if world_dir.name.startswith("world_") else 0,
            year=y, pop=int(row.get("pop",0)), civs=int(row.get("civs",0)), alive=len(alive),
            wars=wars, alliances_active=len(edges), bloc_count=len(blocs), largest_bloc=largest,
            bloc_share=(largest/len(alive) if alive else 0.0),
            alliance_sim_mean=(statistics.mean(sims) if sims else 0.0),
            high_sim_share=(sum(1 for s in sims if s>=0.65)/len(sims) if sims else 0.0),
            neg_events=neg, pos_events=pos, salience=sal, news=news,
            attention=att, trust=trust, identity=identity, damage=damage, narrative_capture=capture,
            NC_existing=row.get("mean_nc",0.0), regime_loyalty=row.get("mean_loyalty",0.0),
            civic_identity_spont=spont, NC_minus_spont=row.get("mean_nc",0.0)-spont,
            mean_legitimacy=row.get("mean_legitimacy",0.0), mean_inequality=row.get("mean_inequality",0.0),
            mean_info_flow=row.get("mean_info_flow",0.0), mean_education=row.get("mean_education",0.0),
            mean_participation=row.get("mean_participation",0.0), mean_constraints=row.get("mean_constraints",0.0),
            mean_ic=row.get("mean_ic",0.0), lang_mean_comm=lang))
    return out

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("run_dir", help="civsim batch dir with world_*/stats.csv, events.jsonl")
    ap.add_argument("--out", default="results/experiments/C6_opinion_readout_C41")
    args=ap.parse_args()
    run=Path(args.run_dir); out=Path(args.out); out.mkdir(parents=True,exist_ok=True)
    world_dirs=sorted([p for p in run.glob("world_*") if (p/"stats.csv").exists()])
    all_rows=[]
    for wd in world_dirs:
        rows=run_world(wd); all_rows.extend(rows); print("world",wd.name,"rows",len(rows))
    fields=list(all_rows[0].keys())
    with open(out/"c6_opinion.csv","w",newline="") as f:
        w=csv.DictWriter(f,fieldnames=fields); w.writeheader(); w.writerows(all_rows)
    # summary by year (median/mean across worlds)
    by_year=defaultdict(list)
    for r in all_rows: by_year[r["year"]].append(r)
    sum_fields=["NC_existing","regime_loyalty","civic_identity_spont","NC_minus_spont","attention","trust","identity","damage","narrative_capture","bloc_count","largest_bloc","bloc_share","alliances_active","alliance_sim_mean","high_sim_share","salience","news"]
    with open(out/"c6_opinion_summary.csv","w",newline="") as f:
        w=csv.writer(f); w.writerow(["year","n_worlds"]+sum_fields)
        for y in sorted(by_year):
            rs=by_year[y]; w.writerow([y,len(rs)]+[round(float(np.median([r[k] for r in rs])),4) for k in sum_fields])
    print("saved",out)
if __name__=="__main__": main()
