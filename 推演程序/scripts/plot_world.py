#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""civsim 世界可视化：不依赖 LLM 史官，直接把 stats/events/civs_final 画成图。
用法：
  python3 scripts/plot_world.py out/t1_audit/world_000
  python3 scripts/plot_world.py <world_dir> --out <figures_dir>
"""
import argparse, csv, json, math
from collections import Counter, defaultdict
from pathlib import Path

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np

NAME_EN = {
    "赵":"Zhao","秦":"Qin","齐":"Qi","楚":"Chu","燕":"Yan","韩":"Han","魏":"Wei","宋":"Song","鲁":"Lu","卫":"Wei2","晋":"Jin","郑":"Zheng",
    "吴":"Wu","越":"Yue","陈":"Chen","蔡":"Cai","曹":"Cao","许":"Xu","滕":"Teng","薛":"Xue","莒":"Ju","邾":"Zhu","虞":"Yu","虢":"Guo",
    "中山":"Zhongshan","巴":"Ba","蜀":"Shu","庸":"Yong","邢":"Xing","缯":"Zeng","顾":"Gu","顿":"Dun","有虞":"Youyu","武":"Wu2",
    "滑":"Hua","厉":"Li","邓":"Deng","胡":"Hu","钟离":"Zhongli","舒":"Shu","殷":"Yin","应":"Ying","赖":"Lai","贾":"Jia","柏":"Bai",
    "武":"Wu2","邰":"Tai","项":"Xiang","祝":"Zhu2","宿":"Su","任":"Ren","须":"Xu2","郇":"Xun","邴":"Bing","杞":"Qi2","葛":"Ge","戴":"Dai",
}
REGIME_EN = {
    "代议制": "Representative", "官僚制": "Bureaucratic", "神权制": "Theocratic",
    "寡头制": "Oligarchic", "君主制": "Monarchy", "贵族制": "Aristocratic",
    "议事制": "Deliberative", "长老制": "Elder", "酋长制": "Chiefdom",
}

def load_stats(path):
    rows = list(csv.DictReader(open(path, encoding="utf-8")))
    out = {}
    for r in rows:
        y = int(r.pop("year"))
        d = {}
        for k, v in r.items():
            if v in ("", None):
                d[k] = float("nan")
            elif k in ("top_civ", "lingua_franca"):
                d[k] = v
            else:
                try:
                    d[k] = float(v)
                except ValueError:
                    d[k] = v
        out[y] = d
    years = sorted(out)
    cols = {}
    for k in next(iter(out.values()), {}):
        cols[k] = np.array([out[y].get(k, float("nan")) if not isinstance(out[y].get(k, 0), str) else out[y].get(k) for y in years], dtype=object if k in ("top_civ", "lingua_franca") else float)
    return years, cols

def load_events(path):
    ev = []
    if Path(path).exists():
        for line in open(path, encoding="utf-8"):
            line = line.strip()
            if line:
                try: ev.append(json.loads(line))
                except Exception: pass
    return ev

def load_civs(path):
    rows = list(csv.DictReader(open(path, encoding="utf-8")))
    alive = [r for r in rows if str(r.get("alive", "")).lower() == "true"]
    return alive

def style(ax, title, xlabel="Year", ylabel=""):
    ax.set_title(title, fontsize=11, fontweight="bold")
    ax.set_xlabel(xlabel, fontsize=8); ax.set_ylabel(ylabel, fontsize=8)
    ax.tick_params(labelsize=7); ax.grid(alpha=.25, linewidth=.5)
    for s in ("top", "right"):
        ax.spines[s].set_visible(False)

def save(fig, outdir, name):
    outdir.mkdir(parents=True, exist_ok=True)
    p = outdir / name
    fig.savefig(p, dpi=150, bbox_inches="tight")
    plt.close(fig)
    print("saved", p)

def plot_overview(years, cols, outdir):
    fig, axs = plt.subplots(2, 2, figsize=(11, 7))
    ax = axs[0,0]
    ax.plot(years, cols["pop"], color="#1f77b4", lw=1.8, label="population")
    ax2 = ax.twinx(); ax2.plot(years, cols["civs"], color="#d62728", lw=1.3, label="polities")
    ax2.tick_params(labelsize=7); ax2.set_ylabel("polities", fontsize=8)
    style(ax, "Population and polity count", ylabel="population")
    ax.legend(fontsize=7, loc="upper left"); ax2.legend(fontsize=7, loc="upper right")

    ax = axs[0,1]
    ax.plot(years, cols["tech_max"], color="#2ca02c", lw=1.8, label="tech max")
    ax.plot(years, cols["tech_mean"], color="#9467bd", lw=1.3, label="tech mean")
    style(ax, "Technology", ylabel="level"); ax.legend(fontsize=7)

    ax = axs[1,0]
    ax.plot(years, cols["food_ratio_mean"], color="#ff7f0e", lw=1.3)
    ax.axhline(0.85, color="gray", ls="--", lw=.8, label="crisis 0.85")
    style(ax, "Food satisfaction ratio", ylabel="ratio"); ax.legend(fontsize=7)

    ax = axs[1,1]
    ax.plot(years, cols["top_pop"], color="#8c564b", lw=1.5, label="largest polity")
    ax.plot(years, cols["pop"], color="#1f77b4", lw=1.0, alpha=.5, label="world pop")
    style(ax, "Largest polity population", ylabel="population"); ax.legend(fontsize=7)
    fig.suptitle("civsim world overview", fontsize=13, fontweight="bold")
    fig.tight_layout(); save(fig, outdir, "01_overview.png")

def plot_institutions(years, cols, outdir):
    fig, axs = plt.subplots(2, 2, figsize=(11, 7))
    ax = axs[0,0]
    ax.plot(years, cols["mean_participation"], label="participation", color="#1f77b4")
    ax.plot(years, cols["mean_constraints"], label="constraints", color="#ff7f0e")
    style(ax, "C1: participation & constraints", ylabel="0-100"); ax.legend(fontsize=7)

    ax = axs[0,1]
    ax.plot(years, cols["mean_ic"], label="IC (institutional capital)", color="#2ca02c")
    ax.plot(years, cols["mean_nc"], label="NC (national consciousness)", color="#d62728")
    ax.plot(years, cols["mean_navy"], label="navy", color="#9467bd")
    style(ax, "C3/C4 stocks: IC / NC / navy", ylabel="0-100"); ax.legend(fontsize=7)

    ax = axs[1,0]
    ax.plot(years, cols["mean_legitimacy"], label="legitimacy", color="#17becf")
    ax.plot(years, cols["mean_inequality"], label="inequality", color="#e377c2")
    style(ax, "Legitimacy & inequality", ylabel="0-100"); ax.legend(fontsize=7)

    ax = axs[1,1]
    ax.plot(years, cols["mean_education"], label="education", color="#bcbd22")
    ax.plot(years, cols["mean_info_flow"], label="info flow", color="#7f7f7f")
    style(ax, "Education & information", ylabel="0-100"); ax.legend(fontsize=7)
    fig.suptitle("Institutions, identity, capability", fontsize=13, fontweight="bold")
    fig.tight_layout(); save(fig, outdir, "02_institutions.png")

def plot_conflict(years, cols, events, outdir):
    fig, axs = plt.subplots(2, 2, figsize=(11, 7))
    ax = axs[0,0]
    ax.plot(years, cols["backslides_cum"], label="successful backslides", color="#d62728")
    ax.plot(years, cols["backslides_failed_cum"], label="failed backslides", color="#ff9896")
    ax.plot(years, cols["restorations_cum"], label="restorations", color="#2ca02c")
    style(ax, "C2/C3 backslide & restoration (cumulative)", ylabel="count"); ax.legend(fontsize=7)

    ax = axs[0,1]
    kinds = [("war_start", "#1f77b4"), ("annex", "#d62728"), ("fission", "#ff7f0e"),
             ("alliance", "#2ca02c"), ("drought", "#8c564b"), ("backlash", "#9467bd")]
    by_c = defaultdict(Counter)
    for e in events:
        y = e.get("year", 0); by_c[(y // 100) * 100][e.get("kind")] += 1
    cents = sorted(by_c) or [min(years)]
    for k, c in kinds:
        vals = [by_c[ce].get(k, 0) for ce in cents]
        if sum(vals): ax.plot(cents, vals, marker="o", ms=3, lw=1.2, label=k, color=c)
    style(ax, "Events per century (selected kinds)", ylabel="events / century")
    ax.legend(fontsize=6, ncol=2)

    ax = axs[1,0]
    by_c2 = defaultdict(lambda: [0,0,0])
    for y in years:
        idx = (y // 100) * 100
        by_c2[idx][0] += cols["war_dead"][years.index(y)] if False else 0
    # aggregate from arrays
    cdx = sorted(set((y // 100) * 100 for y in years))
    arr = {c:[0,0,0] for c in cdx}
    for i,y in enumerate(years):
        c=(y//100)*100
        arr[c][0]+=np.nan_to_num(cols["war_dead"][i]); arr[c][1]+=np.nan_to_num(cols["famine_dead"][i]); arr[c][2]+=np.nan_to_num(cols["epidemic_dead"][i])
    ax.bar(cdx, [arr[c][1] for c in cdx], width=60, label="famine", color="#ff7f0e")
    ax.bar(cdx, [arr[c][0] for c in cdx], width=60, bottom=[arr[c][1] for c in cdx], label="war", color="#d62728")
    ax.bar(cdx, [arr[c][2] for c in cdx], width=60, bottom=[arr[c][1]+arr[c][0] for c in cdx], label="epidemic", color="#9467bd")
    style(ax, "Deaths per century (war / famine / epidemic)", ylabel="deaths"); ax.legend(fontsize=7)

    ax = axs[1,1]
    ax.plot(years, cols["wars"], label="ongoing wars", color="#1f77b4")
    ax.plot(years, cols["alliances"], label="alliances", color="#2ca02c")
    style(ax, "Wars & alliances", ylabel="count"); ax.legend(fontsize=7)
    fig.suptitle("Conflict, backsliding, mortality", fontsize=13, fontweight="bold")
    fig.tight_layout(); save(fig, outdir, "03_conflict_backslide.png")

def plot_final_regimes(alive, outdir):
    pop = defaultdict(int); cnt = defaultdict(int); tot = 0
    for r in alive:
        p = int(float(r.get("pop", 0) or 0)); reg = r.get("regime", "?"); pop[reg] += p; cnt[reg] += 1; tot += p
    items = sorted(pop.items(), key=lambda kv: kv[1], reverse=True)
    labels = [REGIME_EN.get(k, k) for k,_ in items]
    share = [v / tot * 100 if tot else 0 for _,v in items]
    fig, ax = plt.subplots(figsize=(8, max(2.5, 0.55*len(items)+1.2)))
    bars = ax.barh(labels[::-1], share[::-1], color="#4c78a8")
    for b, (k,v) in zip(bars, items[::-1]):
        ax.text(b.get_width()+0.5, b.get_y()+b.get_height()/2, f"{v/tot*100:.1f}% (n={cnt[k]})", va="center", fontsize=7)
    ax.set_xlim(0, 110); ax.set_xlabel("share of final population (%)", fontsize=8)
    ax.set_title("Final regime composition (population share)", fontsize=11, fontweight="bold")
    ax.tick_params(labelsize=8); ax.grid(axis="x", alpha=.25)
    fig.tight_layout(); save(fig, outdir, "04_final_regimes.png")

def plot_event_heatmap(events, outdir):
    selected = ["famine","drought","epidemic","war_start","battle","annex","fission","alliance","alliance_join",
                "backlash","backlash_failed","restoration","concession","repression","religious_revival","secularization","tech","invention"]
    present = [k for k in selected if any(e.get("kind")==k for e in events)]
    if not present:
        print("no events for heatmap"); return
    cents = sorted(set((e.get("year",0)//100)*100 for e in events))
    mat = np.zeros((len(present), len(cents)))
    for e in events:
        k=e.get("kind"); y=e.get("year",0)
        if k in present and y:
            mat[present.index(k), cents.index((y//100)*100)] += 1
    fig, ax = plt.subplots(figsize=(11, max(3, 0.32*len(present)+1.5)))
    im = ax.imshow(np.log1p(mat), aspect="auto", cmap="YlOrRd")
    ax.set_yticks(range(len(present))); ax.set_yticklabels(present, fontsize=7)
    ax.set_xticks(range(len(cents))); ax.set_xticklabels([str(c) for c in cents], rotation=45, fontsize=7)
    ax.set_title("Event heatmap (log1p counts per century)", fontsize=11, fontweight="bold")
    fig.colorbar(im, ax=ax, label="log1p(count)")
    fig.tight_layout(); save(fig, outdir, "05_event_heatmap.png")

def plot_language(years, cols, outdir):
    fig, axs = plt.subplots(2, 2, figsize=(11, 7))
    ax=axs[0,0]; ax.plot(years, cols["langs_alive"], color="#1f77b4"); ax.plot(years, cols["lang_extinct_cum"], color="#d62728"); style(ax,"Languages alive & extinct (cumulative)",ylabel="count"); ax.legend(["alive","extinct cum"],fontsize=7)
    ax=axs[0,1]; ax.plot(years, cols["lang_mean_comm"], color="#2ca02c"); style(ax,"Mean mutual intelligibility",ylabel="0-1")
    ax=axs[1,0]; ax.plot(years, cols["lang_frac_mean"], color="#ff7f0e"); style(ax,"Non-majority language share (mean)",ylabel="0-1")
    ax=axs[1,1]; ax.plot(years, cols["lang_babel_pairs"], color="#9467bd"); style(ax,"Low-intelligibility language pairs",ylabel="pairs")
    fig.suptitle("Language", fontsize=13, fontweight="bold"); fig.tight_layout(); save(fig,outdir,"06_language.png")

def plot_final_civs(alive, outdir):
    rows = sorted(alive, key=lambda r: int(float(r.get("pop",0) or 0)), reverse=True)[:10]
    if not rows: return
    names=[NAME_EN.get(r.get("name","?"), f"civ{r.get('id','?')}") for r in rows][::-1]; pops=[int(float(r.get("pop",0) or 0)) for r in rows][::-1]
    regs=[r.get("regime","?") for r in rows][::-1]
    colors={"代议制":"#4c78a8","官僚制":"#f58518","神权制":"#e45756","寡头制":"#72b7b2","君主制":"#54a24b","贵族制":"#b279a2","议事制":"#9d755d"}
    fig, ax = plt.subplots(figsize=(9, 5))
    bars = ax.barh(names, pops, color=[colors.get(r,"#888") for r in regs])
    for b,p,r in zip(bars,pops,regs): ax.text(b.get_width(), b.get_y()+b.get_height()/2, f" {p:,} · {REGIME_EN.get(r,r)}", va="center", fontsize=7)
    ax.set_xlabel("final population"); ax.set_title("Top 10 final polities", fontsize=11, fontweight="bold")
    ax.tick_params(labelsize=8); ax.grid(axis="x", alpha=.25); fig.tight_layout(); save(fig,outdir,"07_final_civs.png")

def plot_dashboard(years, cols, events, alive, outdir):
    fig, axs = plt.subplots(3, 2, figsize=(12, 11))
    ax=axs[0,0]; ax.plot(years,cols["pop"],color="#1f77b4",lw=1.8); style(ax,"Population",ylabel="people")
    ax=axs[0,1]; ax.plot(years,cols["tech_max"],color="#2ca02c"); ax.plot(years,cols["tech_mean"],color="#9467bd"); style(ax,"Technology",ylabel="level"); ax.legend(["max","mean"],fontsize=7)
    ax=axs[1,0]; ax.plot(years,cols["mean_participation"],color="#1f77b4",label="participation"); ax.plot(years,cols["mean_constraints"],color="#ff7f0e",label="constraints"); style(ax,"Participation / constraints",ylabel="0-100"); ax.legend(fontsize=7)
    ax=axs[1,1]; ax.plot(years,cols["mean_ic"],color="#2ca02c"); ax.plot(years,cols["mean_nc"],color="#d62728"); ax.plot(years,cols["mean_navy"],color="#9467bd"); style(ax,"IC / NC / navy",ylabel="0-100"); ax.legend(["IC","NC","navy"],fontsize=7)
    ax=axs[2,0]; ax.plot(years,cols["backslides_cum"],color="#d62728",label="success"); ax.plot(years,cols["backslides_failed_cum"],color="#ff9896",label="failed"); ax.plot(years,cols["restorations_cum"],color="#2ca02c",label="restoration"); style(ax,"Backslide / fail / restoration cum",ylabel="count"); ax.legend(fontsize=7)
    # final regimes mini bar
    ax=axs[2,1]; pop=defaultdict(int); tot=0
    for r in alive:
        p=int(float(r.get("pop",0) or 0)); pop[r.get("regime","?")]+=p; tot+=p
    items=sorted(pop.items(), key=lambda kv:-kv[1])[:6]
    ax.barh([REGIME_EN.get(k,k) for k,_ in items][::-1], [v/tot*100 for _,v in items][::-1], color="#4c78a8")
    ax.set_title("Final regime share (%)", fontsize=11, fontweight="bold"); ax.tick_params(labelsize=7); ax.grid(axis="x",alpha=.25)
    fig.suptitle("civsim dashboard — no LLM historian required", fontsize=14, fontweight="bold")
    fig.tight_layout(rect=[0,0,1,0.98]); save(fig, outdir, "00_dashboard.png")

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("world_dir")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    wd = Path(args.world_dir)
    outdir = Path(args.out) if args.out else wd/"figures"
    years, cols = load_stats(wd/"stats.csv")
    events = load_events(wd/"events.jsonl")
    alive = load_civs(wd/"civs_final.csv")
    plot_dashboard(years, cols, events, alive, outdir)
    plot_overview(years, cols, outdir)
    plot_institutions(years, cols, outdir)
    plot_conflict(years, cols, events, outdir)
    plot_final_regimes(alive, outdir)
    plot_event_heatmap(events, outdir)
    plot_language(years, cols, outdir)
    plot_final_civs(alive, outdir)

if __name__ == "__main__":
    main()
