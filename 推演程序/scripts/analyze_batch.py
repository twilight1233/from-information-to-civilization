#!/usr/bin/env python3
"""多种子 batch 汇总：结构规律 vs 偶然事件、分布、可复现性检查。
用法: python3 scripts/analyze_batch.py out/batch20_v02 [reference_summary.csv]
"""
import csv, glob, os, statistics, sys, datetime
from collections import Counter

def num(x):
    try: return float(x)
    except Exception: return 0.0

def dist(vals):
    vals = sorted(vals)
    if not vals: return {}
    n = len(vals)
    def pct(p):
        i = min(n-1, max(0, int(round((n-1)*p))))
        return vals[i]
    return dict(n=n, mean=sum(vals)/n, min=vals[0], p10=pct(.1), median=statistics.median(vals), p90=pct(.9), max=vals[-1])

def fmt(v):
    if isinstance(v, float): return f"{v:.2f}"
    return str(v)

def main():
    out = sys.argv[1]
    ref = sys.argv[2] if len(sys.argv) > 2 else None
    rows = list(csv.DictReader(open(os.path.join(out, 'summary.csv'))))
    worlds = sorted(glob.glob(os.path.join(out, 'world_*')))
    W = []
    for r, wd in zip(rows, worlds):
        wid = int(r['world'])
        civs = list(csv.DictReader(open(os.path.join(wd, 'civs_final.csv'))))
        alive = [c for c in civs if c['alive'] == 'true']
        pop_total = sum(int(c['pop']) for c in alive) or 1
        reg_pop = Counter(); reg_cnt = Counter(); lvl_pop = Counter(); lvl_cnt = Counter()
        for c in alive:
            reg_pop[c['regime']] += int(c['pop']); reg_cnt[c['regime']] += 1
            lvl_pop[c['level']] += int(c['pop']); lvl_cnt[c['level']] += 1
        stats = list(csv.DictReader(open(os.path.join(wd, 'stats.csv'))))
        comms = [(num(s['lang_mean_comm']), int(s['year'])) for s in stats if s.get('lang_mean_comm')]
        min_comm, min_comm_y = min(comms) if comms else (1.0, 0)
        first8 = next((int(s['year']) for s in stats if num(s.get('tech_max', 0)) >= 8.0), None)
        last = stats[-1] if stats else {}
        fvals = {k: num(last.get(k, 0)) for k in ['mean_skill','mean_wealth','mean_belief','mean_loyalty','mean_info_flow']}
        W.append(dict(
            world=wid, summary=r,
            final_civs=int(r['final_civs']), final_pop=int(r['final_pop']),
            largest_share=int(r['largest_pop']) / max(1, int(r['final_pop'])),
            largest_civ=r['largest_civ'], largest_pop=int(r['largest_pop']),
            unifications=int(r['unifications']),
            wars=int(r['wars_started']), annex=int(r['annexations']), fissions=int(r['fissions']),
            tech_max=num(r['tech_max']), tech_sum=num(r['tech_sum']), first_tech8=first8,
            langs_final=int(r['langs_final']), lang_extinct=int(r['lang_extinct']),
            lang_mean_comm=num(r['lang_mean_comm']), lingua_franca=r['lingua_franca'],
            min_comm=min_comm, min_comm_y=min_comm_y,
            famine=int(r['famine_deaths']), war_deaths=int(r['war_deaths']), epidemic=int(r['epidemic_deaths']),
            deaths=int(r['deaths']), births=int(r['births']),
            famine_share=int(r['famine_deaths']) / max(1, int(r['deaths'])),
            war_share=int(r['war_deaths']) / max(1, int(r['deaths'])),
            reg_pop=reg_pop, reg_cnt=reg_cnt, lvl_pop=lvl_pop, lvl_cnt=lvl_cnt,
            alive_n=len(alive), pop_total=pop_total, **fvals,
            inventions=int(r.get('inventions_total', 0) or 0),
            mean_education=num(r.get('mean_education_final', 0) or last.get('mean_education', 0)),
            mean_participation=num(r.get('mean_participation_final', 0) or last.get('mean_participation', 0)),
            mean_constraints=num(r.get('mean_constraints_final', 0) or last.get('mean_constraints', 0)),
            rep_share=reg_pop.get('代议制',0)/pop_total,
            bureau_share=reg_pop.get('官僚制',0)/pop_total,
            backslides=num(r.get('backslides_total', 0) or 0),
            backslides_failed=num(r.get('backslides_failed_total', 0) or 0),
            restorations=num(r.get('restorations_total', 0) or 0),
            mean_ic=num(r.get('mean_ic_final', 0) or 0),
            mean_navy=num(r.get('mean_navy_final', 0) or 0),
            mean_nc=num(r.get('mean_nc_final', 0) or 0),
            olig_share=reg_pop.get('寡头制',0)/pop_total,
        ))
    report = []
    A = report.append
    now = datetime.datetime.now().astimezone()
    A(f"# 多种子 batch 汇总（{os.path.basename(out)}）\n")
    A(f"- 生成时间：{now.strftime('%Y-%m-%d %H:%M:%S %z')}（本机时间；run.json 另有北京时间/UTC）")
    years = sorted(set(int(w['summary'].get('years_run', 0) or 0) for w in W))
    yrs = '/'.join(str(y) for y in years) if years else '?'
    A(f"- 世界数：{len(W)}；每世界：{yrs} 年、30 初始政体、5000 初始人口；无地图/无采样（featured=0）")
    A("")
    if not W:
        print('no worlds'); return
    keys = [
        ('final_civs', '终局政体数'), ('largest_share', '最大政体人口占比'),
        ('unifications', '统一次数'), ('wars', '战争次数'), ('annex', '吞并次数'), ('fissions', '分裂次数'),
        ('tech_max', '最高科技等级'), ('first_tech8', '首次 tech_max=8 的年份'),
        ('langs_final', '终局存活语言数'), ('lang_extinct', '语言灭绝数'),
        ('lang_mean_comm', '终局平均互懂度'), ('min_comm', '互懂度最低值'),
        ('famine_share', '饥荒死亡占全部死亡比'), ('war_share', '战争死亡占比'),
        ('final_pop', '终局人口'), ('largest_pop', '最大政体人口'),
        ('mean_skill', '终局均值 skill'), ('mean_wealth', '终局均值 wealth'),
        ('mean_belief', '终局均值 belief'), ('mean_loyalty', '终局均值 loyalty'),
        ('mean_info_flow', '终局均值 info_flow'),
        ('mean_education', '终局均值 education'), ('inventions', '发明事件总数'),
        ('mean_participation', '终局均值 participation'), ('mean_constraints', '终局均值 constraints'),
        ('rep_share', '代议制人口占比'), ('bureau_share', '官僚制人口占比'),
        ('backslides', '成功倒车次数'), ('backslides_failed', '失败倒车次数'), ('restorations', '再民主化次数'),
        ('mean_ic', '终局均值 IC'), ('mean_navy', '终局均值 navy'), ('mean_nc', '终局均值国族意识'), ('olig_share', '寡头制人口占比'),
    ]
    A("## 一、分布（结构是否稳定）\n")
    A("| 指标 | 均值 | P10 | 中位数 | P90 | 最小 | 最大 |")
    A("|---|---:|---:|---:|---:|---:|---:|")
    for k, label in keys:
        vals = [w[k] for w in W if w.get(k) is not None]
        if not vals: continue
        d = dist(vals)
        A(f"| {label} | {fmt(d['mean'])} | {fmt(d['p10'])} | {fmt(d['median'])} | {fmt(d['p90'])} | {fmt(d['min'])} | {fmt(d['max'])} |")
    A("")
    n = len(W)
    def cnt(pred): return sum(1 for w in W if pred(w))
    A("## 二、结构规律 vs 偶然事件\n")
    A("### 高频率的结构特征（在多数世界里成立）\n")
    A(f"- **单一主导政体**：最大政体人口占比 ≥80% 的世界 {cnt(lambda w: w['largest_share']>=.8)}/{n}；≥90% 的 {cnt(lambda w: w['largest_share']>=.9)}/{n}；中位数 {fmt(statistics.median([w['largest_share'] for w in W]))}。")
    A(f"- **0 统一**：{cnt(lambda w: w['unifications']==0)}/{n} 个世界统一次数为 0；只有 {cnt(lambda w: w['final_civs']==1)}/{n} 个世界终局只剩 1 个政体。")
    t8s = [w['first_tech8'] for w in W if w['first_tech8']]
    A(f"- **科技越过 8 级**：终局 tech_max≥8 的世界 {cnt(lambda w: w['tech_max']>=8)}/{n}；>8 的 {cnt(lambda w: w['tech_max']>8)}/{n}；首次到达 8 的年份中位数 {fmt(statistics.median(t8s)) if t8s else '—'}。")
    A(f"- **终局官僚制主导**：终局人口中官僚制占比 ≥90% 的世界 {cnt(lambda w: w['reg_pop'].get('官僚制',0)/w['pop_total']>=.9)}/{n}；≥50% 的 {cnt(lambda w: w['reg_pop'].get('官僚制',0)/w['pop_total']>=.5)}/{n}。")
    A(f"- **终局代议制主导（C）**：终局人口中代议制占比 ≥90% 的世界 {cnt(lambda w: w['reg_pop'].get('代议制',0)/w['pop_total']>=.9)}/{n}；≥50% 的 {cnt(lambda w: w['reg_pop'].get('代议制',0)/w['pop_total']>=.5)}/{n}；中位占比 {fmt(statistics.median([w['reg_pop'].get('代议制',0)/w['pop_total'] for w in W]))}。")
    A(f"- **议事制终局残余**：终局议事制人口占比 <5% 的世界 {cnt(lambda w: w['reg_pop'].get('议事制',0)/w['pop_total']<.05)}/{n}；中位占比 {fmt(statistics.median([w['reg_pop'].get('议事制',0)/w['pop_total'] for w in W]))}。")
    A(f"- **语言灭绝**：终局语言灭绝数中位数 {fmt(statistics.median([w['lang_extinct'] for w in W]))}（range {min(w['lang_extinct'] for w in W)}–{max(w['lang_extinct'] for w in W)}）；终局存活语言中位数 {fmt(statistics.median([w['langs_final'] for w in W]))}。")
    A(f"- **通用语**：终局有通用语的世界 {cnt(lambda w: bool(w['lingua_franca']))}/{n}；平均互懂度中位数 {fmt(statistics.median([w['lang_mean_comm'] for w in W]))}。")
    A("")
    A("### 偶然/路径依赖的部分（不同世界差很多）\n")
    names = Counter(w['largest_civ'] for w in W)
    A(f"- **谁当最大政体**：{len(names)} 个不同名字；分布：{', '.join(f'{k}×{v}' for k,v in names.most_common())}。")
    A(f"- **终局政体数**：{min(w['final_civs'] for w in W)}–{max(w['final_civs'] for w in W)}；**战争次数**：{min(w['wars'] for w in W)}–{max(w['wars'] for w in W)}；**吞并**：{min(w['annex'] for w in W)}–{max(w['annex'] for w in W)}；**分裂**：{min(w['fissions'] for w in W)}–{max(w['fissions'] for w in W)}。")
    A(f"- **最大政体人口占比**：{fmt(min(w['largest_share'] for w in W))}–{fmt(max(w['largest_share'] for w in W))}；**终局人口**：{min(w['final_pop'] for w in W)}–{max(w['final_pop'] for w in W)}。")
    A(f"- **饥荒死亡占比**：{fmt(min(w['famine_share'] for w in W))}–{fmt(max(w['famine_share'] for w in W))}；**战争死亡占比**：{fmt(min(w['war_share'] for w in W))}–{fmt(max(w['war_share'] for w in W))}。")
    A(f"- **互懂度最低值**：{fmt(min(w['min_comm'] for w in W))}–{fmt(max(w['min_comm'] for w in W))}；**语言灭绝数**：{min(w['lang_extinct'] for w in W)}–{max(w['lang_extinct'] for w in W)}。")
    A(f"- **F 字段（终局均值）**：skill {fmt(statistics.median([w['mean_skill'] for w in W]))}、wealth {fmt(statistics.median([w['mean_wealth'] for w in W]))}、belief {fmt(statistics.median([w['mean_belief'] for w in W]))}、loyalty {fmt(statistics.median([w['mean_loyalty'] for w in W]))}、info_flow {fmt(statistics.median([w['mean_info_flow'] for w in W]))}（中位数）。")
    A(f"- **E 字段**：终局教育均值中位 {fmt(statistics.median([w['mean_education'] for w in W]))}/100；发明事件中位 {fmt(statistics.median([w['inventions'] for w in W]))} 次；科技最高等级中位 {fmt(statistics.median([w['tech_max'] for w in W]))}（无 8 级上限；>8 的世界 {cnt(lambda w: w['tech_max']>8)}/{n}）。")
    A(f"- **C 字段**：终局 participation 中位 {fmt(statistics.median([w['mean_participation'] for w in W]))}/100；constraints 中位 {fmt(statistics.median([w['mean_constraints'] for w in W]))}/100；代议制人口占比中位 {fmt(statistics.median([w['rep_share'] for w in W]))}；官僚制人口占比中位 {fmt(statistics.median([w['bureau_share'] for w in W]))}。")
    A(f"- **C2/C3 倒车/再民主化**：成功倒车中位 {fmt(statistics.median([w['backslides'] for w in W]))}；失败倒车中位 {fmt(statistics.median([w['backslides_failed'] for w in W]))}；再民主化中位 {fmt(statistics.median([w['restorations'] for w in W]))}；IC 中位 {fmt(statistics.median([w['mean_ic'] for w in W]))}；寡头制人口占比中位 {fmt(statistics.median([w['olig_share'] for w in W]))}；发生成功倒车的世界 {cnt(lambda w: w['backslides']>0)}/{n}；发生再民主化的世界 {cnt(lambda w: w['restorations']>0)}/{n}。")
    A("")
    A("## 三、逐世界明细\n")
    A("| world | 终局政体 | 最大政体 | 最大占比 | 统一 | 战/吞/分 | 倒车/复辟 | tech8年 | 终局语言/灭绝 | 通用语 | 互懂度min | 终局官僚% | 终局代议% | 终局议事% | 饥荒% | 终局人口 | skill/wealth/belief/loyalty/info |")
    A("|---:|---|---|---:|---:|---|---:|---|---|---:|---:|---:|---:|---:|---:|---|")
    for w in W:
        A("| {world} | {fc} | {lc} | {ls:.0%} | {u} | {wa}/{an}/{fi} | {bs:.0f}/{rs:.0f} | {t8} | {lf}/{le} | {lfa} | {mc:.2f} | {b:.0%} | {rp:.0%} | {z:.0%} | {fs:.0%} | {fp} | {sk:.1f}/{w:.1f}/{be:.1f}/{lo:.1f}/{inf:.0f} |".format(
            world=w['world'], fc=w['final_civs'], lc=w['largest_civ'], ls=w['largest_share'], u=w['unifications'],
            wa=w['wars'], an=w['annex'], fi=w['fissions'], bs=w['backslides'], rs=w['restorations'], t8=w['first_tech8'] if w['first_tech8'] else '—',
            lf=w['langs_final'], le=w['lang_extinct'], lfa=w['lingua_franca'] or '—', mc=w['min_comm'],
            b=w['reg_pop'].get('官僚制',0)/w['pop_total'], rp=w['reg_pop'].get('代议制',0)/w['pop_total'], z=w['reg_pop'].get('议事制',0)/w['pop_total'], fs=w['famine_share'], fp=w['final_pop'],
            sk=w['mean_skill'], w=w['mean_wealth'], be=w['mean_belief'], lo=w['mean_loyalty'], inf=w['mean_info_flow']))
    A("")
    A("## 四、终局政体构成（跨世界汇总）\n")
    regs = ['代议制','官僚制','寡头制','君主制','议事制','神权制','贵族制','酋长制','长老制']
    A("| 政体 | 世界数(有存活人口) | 平均人口占比 | 中位人口占比 | 平均政体个数 |")
    A("|---|---:|---:|---:|---:|")
    for rg in regs:
        shares = [w['reg_pop'].get(rg,0)/w['pop_total'] for w in W]
        counts = [w['reg_cnt'].get(rg,0) for w in W]
        A(f"| {rg} | {sum(1 for x in shares if x>0)}/{n} | {fmt(sum(shares)/n)} | {fmt(statistics.median(shares))} | {fmt(sum(counts)/n)} |")
    A("")
    lvls = ['游群','部落','部落联盟','酋邦','城邦','城邦联盟','王国','帝国']
    A("| 行政层级 | 世界数(有存活人口) | 平均人口占比 | 中位人口占比 | 平均政体个数 |")
    A("|---|---:|---:|---:|---:|")
    for lv in lvls:
        shares = [w['lvl_pop'].get(lv,0)/w['pop_total'] for w in W]
        counts = [w['lvl_cnt'].get(lv,0) for w in W]
        A(f"| {lv} | {sum(1 for x in shares if x>0)}/{n} | {fmt(sum(shares)/n)} | {fmt(statistics.median(shares))} | {fmt(sum(counts)/n)} |")
    A("")
    if ref and os.path.exists(ref):
        refrow = list(csv.DictReader(open(ref)))[0]
        w0 = W[0]
        fields = ['final_pop','final_civs','wars_started','annexations','fissions','unifications','famine_deaths','war_deaths','langs_final','lang_extinct','lingua_franca','largest_civ','largest_pop']
        diffs = [(f, refrow.get(f), w0['summary'].get(f)) for f in fields if refrow.get(f) != w0['summary'].get(f)]
        A("## 五、可复现性/观测层不变性检查\n")
        if not diffs:
            A(f"- ✅ batch 的 world_000 与参考单局（`{ref}`）在关键字段上**完全一致**：关闭地图/采样/事件收集（featured=0）没有改变主历史。")
        else:
            A(f"- ⚠️ 与参考单局有差异：{diffs}")
        A("")
    out_md = os.path.join(out, 'ensemble_report.md')
    open(out_md, 'w').write('\n'.join(report) + '\n')
    print('wrote', out_md)
    print('\n'.join(report[:70]))

if __name__ == '__main__':
    main()
