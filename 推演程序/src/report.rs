//! Output writers: CSVs, event JSONL, chronicle source material, run metadata.

use crate::civ::{TECH_CN, N_TECH};
use crate::life::write_life_reports;
use crate::mapsvg::render_world_maps;
use crate::person::{TRAIT_CN, TRAIT_KEYS, N_TRAITS};
use crate::sim::{Event, WorldResult, WorldSummary};
use serde_json::json;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

fn csv(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn human(n: u32) -> String {
    if n >= 1_000_000 {
        format!("{:.2}M", n as f64 / 1_000_000.0)
    } else if n >= 10_000 {
        format!("{:.1}万", n as f64 / 10_000.0)
    } else {
        n.to_string()
    }
}

pub fn write_stats_csv(res: &WorldResult, dir: &Path) -> Result<(), String> {
    let mut s = String::from(
        "year,pop,civs,wars,alliances,tech_max,tech_mean,mean_legitimacy,mean_inequality,mean_religiosity,mean_curiosity,elite_share,top_pop,top_civ,top_cells,food_ratio_mean,birthed,died,war_dead,famine_dead,epidemic_dead,cumulative_war_dead,langs_alive,lang_mean_comm,lang_babel_pairs,lang_frac_mean,lingua_franca,lang_extinct_cum,mean_skill,mean_wealth,mean_belief,mean_loyalty,mean_info_flow,mean_education,mean_participation,mean_constraints,backslides_year,backslides_cum,restorations_year,restorations_cum,inventions_year,inventions_cum,backslides_failed_year,backslides_failed_cum,mean_ic,mean_navy,mean_nc\n",
    );
    for st in &res.stats {
        let _ = writeln!(
            s,
            "{},{},{},{},{},{:.1},{:.2},{:.1},{:.1},{:.1},{:.1},{:.3},{},{},{},{:.3},{},{},{},{},{},{},{},{:.3},{},{:.3},{},{},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{},{},{},{},{},{},{},{},{:.1},{:.1},{:.1}",
            st.year,
            st.pop,
            st.civs,
            st.wars,
            st.alliances,
            st.tech_max,
            st.tech_mean,
            st.mean_legitimacy,
            st.mean_inequality,
            st.mean_religiosity,
            st.mean_curiosity,
            st.elite_share,
            st.top_pop,
            csv(&st.top_civ),
            st.top_cells,
            st.food_ratio_mean,
            st.birthed,
            st.died,
            st.war_dead,
            st.famine_dead,
            st.epidemic_dead,
            st.cumulative_war_dead,
            st.langs_alive,
            st.lang_mean_comm,
            st.lang_babel_pairs,
            st.lang_frac_mean,
            csv(&st.lingua_franca),
            st.lang_extinct_cum,
            st.mean_skill,
            st.mean_wealth,
            st.mean_belief,
            st.mean_loyalty,
            st.mean_info_flow,
            st.mean_education,
            st.mean_participation,
            st.mean_constraints,
            st.backslides_year,
            st.backslides_cum,
            st.restorations_year,
            st.restorations_cum,
            st.inventions_year,
            st.inventions_cum,
            st.backslides_failed_year,
            st.backslides_failed_cum,
            st.mean_ic,
            st.mean_navy,
            st.mean_nc
        );
    }
    fs::write(dir.join("stats.csv"), s).map_err(|e| format!("write stats.csv: {e}"))
}

pub fn write_events_jsonl(res: &WorldResult, dir: &Path) -> Result<(), String> {
    let mut s = String::new();
    for e in &res.events {
        let line = serde_json::to_string(e).map_err(|e| format!("event json: {e}"))?;
        s.push_str(&line);
        s.push('\n');
    }
    fs::write(dir.join("events.jsonl"), s).map_err(|e| format!("write events.jsonl: {e}"))
}

pub fn write_civs_csv(res: &WorldResult, dir: &Path) -> Result<(), String> {
    let mut s = String::from(
        "id,name,archetype,alive,founded,ended,pop,cells,capital_x,capital_y,level,regime,form,creed,stability,legitimacy,inequality,elite_share,cohesion,tech_agri,tech_mil,tech_info,tech_admin,tech_health,tech_nav,tech_max,navy,national_consciousness,coastal_share,wars_won,wars_lost,fission_count,color,form_code",
    );
    for k in TRAIT_KEYS {
        let _ = write!(s, ",trait_{k}");
    }
    s.push('\n');
    for c in &res.civs_final {
        let _ = write!(
            s,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.1},{:.1},{:.1},{:.3},{:.1}",
            c.id,
            csv(&c.name),
            csv(&c.archetype),
            c.alive,
            c.founded,
            c.ended.map(|v| v.to_string()).unwrap_or_default(),
            c.pop,
            c.cells,
            c.capital.0,
            c.capital.1,
            csv(&c.level),
            csv(&c.regime),
            csv(&c.form),
            csv(&c.creed),
            c.stability,
            c.legitimacy,
            c.inequality,
            c.elite_share,
            c.cohesion
        );
        for d in 0..N_TECH {
            let _ = write!(s, ",{:.1}", c.tech[d]);
        }
        let _ = write!(
            s,
            ",{:.1},{:.1},{:.1},{:.1},{},{},{},{}",
            c.tech_max, c.navy, c.national_consciousness, c.coastal_share, c.wars_won, c.wars_lost, c.fission_count, c.color
        );
        let _ = write!(s, ",{}", csv(&c.form_code));
        for t in 0..N_TRAITS {
            let _ = write!(s, ",{:.1}", c.mean_drives[t]);
        }
        s.push('\n');
    }
    fs::write(dir.join("civs_final.csv"), s).map_err(|e| format!("write civs_final.csv: {e}"))
}

pub fn write_summary_csv(out_root: &Path, summaries: &[WorldSummary]) -> Result<(), String> {
    let mut s = String::from(
        "world,world_seed_hex,initial_pop,final_pop,peak_pop,years_run,initial_civs,final_civs,births,deaths,war_deaths,famine_deaths,epidemic_deaths,wars_started,annexations,fissions,unifications,tech_max,tech_sum,unified_year,survivors,largest_civ,largest_pop,largest_cells,langs_final,lang_mean_comm,lingua_franca,lang_extinct,inventions_total,mean_education_final,mean_participation_final,mean_constraints_final,backslides_total,restorations_total,backslides_failed_total,mean_ic_final,mean_navy_final,mean_nc_final\n",
    );
    for w in summaries {
        let _ = writeln!(
            s,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.1},{:.1},{},{},{},{},{},{},{:.3},{},{},{},{:.1},{:.1},{:.1},{},{},{},{:.1},{:.1},{:.1}",
            w.world,
            w.world_seed_hex,
            w.initial_pop,
            w.final_pop,
            w.peak_pop,
            w.years_run,
            w.initial_civs,
            w.final_civs,
            w.births,
            w.deaths,
            w.war_deaths,
            w.famine_deaths,
            w.epidemic_deaths,
            w.wars_started,
            w.annexations,
            w.fissions,
            w.unifications,
            w.tech_max,
            w.tech_sum,
            w.unified_year.map(|v| v.to_string()).unwrap_or_default(),
            csv(&w.survivors),
            csv(&w.largest_civ),
            w.largest_pop,
            w.largest_cells,
            w.langs_final,
            w.lang_mean_comm,
            csv(&w.lingua_franca),
            w.lang_extinct,
            w.inventions_total,
            w.mean_education_final,
            w.mean_participation_final,
            w.mean_constraints_final,
            w.backslides_total,
            w.restorations_total,
            w.backslides_failed_total,
            w.mean_ic_final,
            w.mean_navy_final,
            w.mean_nc_final
        );
    }
    fs::write(out_root.join("summary.csv"), s).map_err(|e| format!("write summary.csv: {e}"))
}

fn four_drives(mean: &[f32; N_TRAITS]) -> (f32, f32, f32, f32) {
    let a = (mean[0] + mean[1] + mean[2]) / 3.0;
    let b = (mean[3] + mean[4] + mean[5]) / 3.0;
    let c = (mean[6] + mean[7] + mean[8]) / 3.0;
    let d = (mean[9] + mean[10] + mean[11]) / 3.0;
    (a, b, c, d)
}

fn event_is_timeline(e: &Event) -> bool {
    e.geo
        || e.severity >= 3
        || matches!(
            e.kind,
            "tech"
                | "great_person"
                | "secularization"
                | "religious_revival"
                | "revolt"
                | "famine"
                | "epidemic"
                | "alliance"
                | "alliance_end"
                | "alliance_join"
                | "war_start"
                | "peace"
                | "annex"
                | "fission"
                | "unification"
                | "civ_extinct"
                | "migration_wave"
        )
}

pub fn write_chronicle_source(res: &WorldResult, dir: &Path, map_files: &[String]) -> Result<(), String> {
    let s = res.summary.clone();
    let mut md = String::new();
    let _ = writeln!(md, "# 世界 #{:03} · 史官素材", res.world);
    let _ = writeln!(md);
    let _ = writeln!(md, "- 种子文本（解码后）：`{}`（{}）", res.decoded_seed.replace('`', "'"), res.seed_encoding);
    let _ = writeln!(md, "- 世界种子（派生）：`{}`", s.world_seed_hex);
    let _ = writeln!(md, "- 时长：{} 年；起始人口 {}，终局人口 {}，峰值人口 {}", s.years_run, s.initial_pop, s.final_pop, s.peak_pop);
    let _ = writeln!(md, "- 文明：初始 {} 个，终局 {} 个；统一年份：{}", s.initial_civs, s.final_civs, s.unified_year.map(|v| v.to_string()).unwrap_or_else(|| "未统一".into()));
    let _ = writeln!(md, "- 累计出生 {}，死亡 {}（战争 {} / 饥荒 {} / 瘟疫 {}）", s.births, s.deaths, s.war_deaths, s.famine_deaths, s.epidemic_deaths);
    let _ = writeln!(md, "- 战争 {} 次，吞并 {} 次，分裂 {} 次，统一 {} 次", s.wars_started, s.annexations, s.fissions, s.unifications);
    let _ = writeln!(md, "- 终局存续：{}", s.survivors);
    let _ = writeln!(md, "- 最大行政主体：{}（{} 人，{} 格）", s.largest_civ, s.largest_pop, s.largest_cells);
    let _ = writeln!(md, "- 语言：终局存活 {} 种；平均互懂度 {:.2}；通用语：{}；累计语言灭绝 {} 种", s.langs_final, s.lang_mean_comm, if s.lingua_franca.is_empty() { "（无）" } else { &s.lingua_franca }, s.lang_extinct);
    let _ = writeln!(md, "- 科技/教育：终局最高科技等级 {:.1}（E 后无 8 级上限）；教育均值 {:.0}/100；发明事件 {} 次", s.tech_max, s.mean_education_final, s.inventions_total);
    let _ = writeln!(md, "- 参与/约束（C）：终局参与均值 {:.0}/100；约束均值 {:.0}/100", s.mean_participation_final, s.mean_constraints_final);
    let _ = writeln!(md, "- 倒车/再民主化（C2/C3）：成功倒车 {} 次；失败倒车 {} 次；再民主化 {} 次；终局 IC 均值 {:.0}/100", s.backslides_total, s.backslides_failed_total, s.restorations_total, s.mean_ic_final);
    if let Some(life) = &res.life {
        let passed = life.checks.iter().filter(|c| c.pass).count();
        let _ = writeln!(md, "- 个体采样：{} 个完整一生；审计 {}/{} 项通过；详见 `life_stories.md`、`anomaly_report.md`", life.samples.len(), passed, life.checks.len());
    }
    let _ = writeln!(md);
    let _ = writeln!(md, "> 说明：本文件是给「史官」（LLM）的原始素材；事件流全量见 `events.jsonl`，逐年指标见 `stats.csv`，终局文明数据见 `civs_final.csv`。");
    let _ = writeln!(md);

    // maps
    if !map_files.is_empty() {
        let _ = writeln!(md, "## 地图索引");
        let _ = writeln!(md);
        let _ = writeln!(md, "| 文件 | 年份 | 标题 | 注记 |");
        let _ = writeln!(md, "|---|---:|---|---|");
        for (i, snap) in res.maps.iter().enumerate() {
            let f = map_files.get(i).cloned().unwrap_or_default();
            let notes = snap.notes.join("；").replace('|', "／");
            let _ = writeln!(md, "| [{}]({}) | {} | {} | {} |", f, f, snap.year, snap.title, notes);
        }
        let _ = writeln!(md);
    }

    // timeline
    let mut timeline: Vec<&Event> = res.events.iter().filter(|e| event_is_timeline(e)).collect();
    let total_tl = timeline.len();
    if timeline.len() > 700 {
        timeline.truncate(700);
    }
    let _ = writeln!(md, "## 大事年表（{} 条，按年份）", total_tl);
    let _ = writeln!(md);
    if total_tl > timeline.len() {
        let _ = writeln!(md, "_（年表过长，只列前 {} 条；全量见 events.jsonl）_", timeline.len());
        let _ = writeln!(md);
    }
    let mut cur_year: Option<u16> = None;
    for e in timeline {
        if cur_year != Some(e.year) {
            cur_year = Some(e.year);
            let _ = writeln!(md, "### {} 年", e.year);
            let _ = writeln!(md);
        }
        let _ = writeln!(
            md,
            "- [{}] {}{}",
            e.kind,
            if e.geo { "【地缘】" } else { "" },
            e.text
        );
    }
    let _ = writeln!(md);

    // metrics every 50/100 years
    let _ = writeln!(md, "## 关键指标（每 50 年抽样）");
    let _ = writeln!(md);
    let _ = writeln!(md, "| 年 | 人口 | 文明数 | 战争 | 联盟 | 最高科技 | 平均合法性 | 平均不平等 | 平均信仰 | 平均好奇 | 精英占比 | 最大文明 |");
    let _ = writeln!(md, "|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|");
    for st in res.stats.iter().filter(|st| st.year == 0 || st.year % 50 == 0 || st.year == res.summary.years_run) {
        let _ = writeln!(
            md,
            "| {} | {} | {} | {} | {} | {:.1} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0}% | {}（{}） |",
            st.year,
            human(st.pop),
            st.civs,
            st.wars,
            st.alliances,
            st.tech_max,
            st.mean_legitimacy,
            st.mean_inequality,
            st.mean_religiosity,
            st.mean_curiosity,
            st.elite_share * 100.0,
            st.top_civ,
            human(st.top_pop)
        );
    }
    let _ = writeln!(md);

    // final civs
    let _ = writeln!(md, "## 终局行政主体表");
    let _ = writeln!(md);
    let _ = writeln!(md, "> 四干均值是由 12 项子维度按干取平均：存续=(风险+囤积+自保)/3，区分=(边界+排外+纯洁)/3，扩展=(领土+繁衍+好奇)/3，叙事=(信仰+狂热+记忆)/3。");
    let _ = writeln!(md);
    let _ = writeln!(md, "| 行政主体 | 原型 | 存续 | 区分 | 扩展 | 叙事 | 人口 | 格数 | 层级 · 政体 | 合法性 | 稳固度 | 不平等 | 精英占比 | 信条 | 技术（农/军/信/治/医/交） | 结局 |");
    let _ = writeln!(md, "|---|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---|---|---|");
    for c in &res.civs_final {
        let (a, b, d, e) = four_drives(&c.mean_drives);
        let techs: Vec<String> = (0..N_TECH).map(|i| format!("{:.0}", c.tech[i])).collect();
        let fate = if c.alive {
            "存续".to_string()
        } else {
            format!("{} 年亡", c.ended.map(|v| v.to_string()).unwrap_or_else(|| "?".into()))
        };
        let _ = writeln!(
            md,
            "| {} | {} | {:.0} | {:.0} | {:.0} | {:.0} | {} | {} | {} | {:.0} | {:.0} | {:.0} | {:.0}% | {} | {} | {} |",
            c.name,
            c.archetype,
            a,
            b,
            d,
            e,
            human(c.pop),
            c.cells,
            c.form,
            c.legitimacy,
            c.stability,
            c.inequality,
            c.elite_share * 100.0,
            c.creed,
            techs.join("/"),
            fate
        );
    }
    let _ = writeln!(md);

    // structural codes of surviving civs
    let alive: Vec<_> = res.civs_final.iter().filter(|c| c.alive).collect();
    if !alive.is_empty() {
        let _ = writeln!(md, "## 结构代码（终局存续行政主体）");
        let _ = writeln!(md);
        let _ = writeln!(md, "> 文明形式不一定是人类历史上的「王国/帝国/宗教」。下面的结构轴用于描述非人形式；史官可以用「像……但……」的比喻 + 这些代码来解释。");
        let _ = writeln!(md);
        for c in &alive {
            let _ = writeln!(md, "- **{}**（{}，{} 人，{} 格）— 行政单元/政体：{}", c.name, c.archetype, human(c.pop), c.cells, c.form);
            let _ = writeln!(md, "  - `form_code = {}`", c.form_code);
            let _ = writeln!(md, "  - 四干子维度：{}", TRAIT_CN.iter().enumerate().map(|(i, n)| format!("{} {:.0}", n, c.mean_drives[i])).collect::<Vec<_>>().join("，"));
            let _ = writeln!(md, "  - 技术：{}", (0..N_TECH).map(|d| format!("{}{:.0}", TECH_CN[d], c.tech[d])).collect::<Vec<_>>().join("，"));
        }
        let _ = writeln!(md);
    }

    // language + life
    let _ = writeln!(md, "## 语言与巴别塔（终局）");
    let _ = writeln!(md);
    let last = res.stats.last().cloned().unwrap_or_default();
    let _ = writeln!(md, "- 语言存活 {} 种（累计灭绝 {} 种）；平均互懂度 {:.2}；通用语：{}", last.langs_alive, last.lang_extinct_cum, last.lang_mean_comm, if last.lingua_franca.is_empty() { "（无）" } else { &last.lingua_franca });
    let _ = writeln!(md, "- 终局多语言人口占比均值 {:.0}%；成对互懂度低于 0.5 的“巴别对” {} 对（两两文明对总数）", last.lang_frac_mean * 100.0, last.lang_babel_pairs);
    let lang_events: Vec<&Event> = res.events.iter().filter(|e| matches!(e.kind, "language_extinct" | "lingua_franca" | "language_shift" | "babel_tower")).collect();
    let _ = writeln!(md, "- 语言事件 {} 条（灭绝 {}、通用语 {}、语言更替 {}、巴别塔困境 {}）", lang_events.len(),
        lang_events.iter().filter(|e| e.kind == "language_extinct").count(),
        lang_events.iter().filter(|e| e.kind == "lingua_franca").count(),
        lang_events.iter().filter(|e| e.kind == "language_shift").count(),
        lang_events.iter().filter(|e| e.kind == "babel_tower").count());
    let mut lang_rows = 0usize;
    for e in &lang_events {
        if lang_rows >= 40 {
            let _ = writeln!(md, "- …（其余见 events.jsonl）");
            break;
        }
        let _ = writeln!(md, "- {} 年 [{}] {}", e.year, e.kind, e.text);
        lang_rows += 1;
    }
    let _ = writeln!(md);
    let _ = writeln!(md, "## 个体一生与异常审计");
    let _ = writeln!(md);
    if let Some(life) = &res.life {
        let _ = writeln!(md, "- 采样 {} 个完整一生：初始 {}/每 10000 新生儿 1 人/名人；完整逐年数据见 `life_samples.jsonl`，故事见 `life_stories.md`，审计见 `anomaly_report.md`。",
            life.samples.len(),
            life.samples.iter().filter(|s| s.origin == "initial").count());
        for c in &life.checks {
            let _ = writeln!(md, "- [{}] {}：{}", if c.pass { "PASS" } else { "FAIL" }, c.name, c.detail);
        }
    } else {
        let _ = writeln!(md, "- 本世界未启用个体一生采样。");
    }
    let _ = writeln!(md);

    // historian brief
    let _ = writeln!(md, "## 给史官的写作提示");
    let _ = writeln!(md);
    let _ = writeln!(md, "1. 你（LLM）是史官：依据本素材、事件流、统计与地图，写一篇有文学性但**不编造未发生事件**的《编年史》。可做解释性推测，但要标明是推测。");
    let _ = writeln!(md, "2. 四干（存续/区分/扩展/叙事）只是初始参数与行为倾向，不是已经证明的规律；不要写成「因为四干所以必然……」的循环论证。可以写哪些行为与哪些四干组合相关，并指出反例与不确定处。");
    let _ = writeln!(md, "3. 文明形式不一定是人类形式。遇到非人形式时：用「像……但……」的比喻 + 结构代码/伪代码说明；不要硬套帝国/宗教/民族等词。");
    let _ = writeln!(md, "4. 地缘政治段落请引用地图文件与年份（如 `maps/map_03_y237.svg`）；写清谁打谁、为何打、得失如何。");
    let _ = writeln!(md, "5. 区分事实（事件流里有）与推断（你加的）；对数字保留量级，不要精确到个位显得像史实。");
    let _ = writeln!(md, "6. 篇幅建议 1500–3500 字；结构：世界总览 → 分期（按世纪或大事件）→ 关键行政主体兴衰 → 地缘与战争 → 信仰/技术/阶层线索 → 语言巴别塔 → 终局与未解问题。");
    let _ = writeln!(md, "6b. 名字与政体：名号借用史书古国名（如秦、楚、齐），不代表真实历史；行政层级（游群/部落/部落联盟/酋邦/城邦/城邦联盟/王国/帝国）与政体（长老/议事/神权/贵族/君主/官僚/代议制/寡头制）分开读，稳定性看数字与事件而不是名字。C4 起建模“国家民族意识”（`national_consciousness`，0–100；由个体忠诚/信仰/技能/信息/教育/语言统一维护，不维护会衰减）与“海军”（`navy`，0–100；由沿海领土/航海技术/财富/信息维护，不维护会衰减）；不要把国族意识写成血统/本质论，也不要把“海军”写成现代海军。");
    let _ = writeln!(md, "6c. 语言：语言相似度→互懂度；文字/印刷/翻译提高有效沟通；通用语降低壁垒；征服产生多语帝国与巴别塔困境；语言会灭绝。请引用语言事件与 `stats.csv` 的语言列；不要把“语言”等同于“民族”。");
    let _ = writeln!(md, "6d. 个体：只有约 80 个采样对象有完整一生；普通人无名字。写人物时以 `life_stories.md` 与 `life_samples.jsonl` 为准，不要虚构未记录的童年细节。");
    let _ = writeln!(md, "6e. 科技/教育/发明（E）：科技不再有 8 级上限；8 级以上只有中性标签“领域能力 Lx”，不要当成真实历史发明名。`invention` 事件是需求驱动的随机突破（粮食压力→农业、战争→军事、语言杂→信息/治理、疫病→医疗等），文本只给领域+研究增量，具体“发明了什么”需你根据前后数字谨慎命名；`mean_education` / `inventions_cum` / 科技数值见 `stats.csv`。");
    let _ = writeln!(md, "7. 可以点名伟人（great_person 事件里给了名字）；普通人的名字没有记录，这本身就是「史官视角」的局限，可写进叙事。");
    let _ = writeln!(md);
    fs::write(dir.join("chronicle_source.md"), md).map_err(|e| format!("write chronicle_source.md: {e}"))
}

/// Write all per-world outputs. Returns map file list.
pub fn write_world(res: &WorldResult, out_root: &Path) -> Result<Vec<String>, String> {
    let dir = out_root.join(format!("world_{:03}", res.world));
    fs::create_dir_all(&dir).map_err(|e| format!("mkdir world dir: {e}"))?;
    write_stats_csv(res, &dir)?;
    write_events_jsonl(res, &dir)?;
    write_civs_csv(res, &dir)?;
    let map_files = if res.maps.is_empty() {
        Vec::new()
    } else {
        render_world_maps(res, &dir)?
    };
    let mut life_files: Vec<String> = Vec::new();
    if let Some(life) = &res.life {
        let mut civ_names: HashMap<u16, String> = HashMap::new();
        for c in &res.civs_final {
            civ_names.insert(c.id, c.name.clone());
        }
        let lang_names: Vec<String> = res.langs.iter().map(|l| l.name.clone()).collect();
        life_files = write_life_reports(life, &dir, &civ_names, &lang_names)?;
    }
    write_chronicle_source(res, &dir, &map_files)?;
    // manifest
    let manifest = json!({
        "world": res.world,
        "events": res.events.len(),
        "maps": map_files,
        "life": life_files,
        "civs": res.civs_final.len(),
        "fields": ["stats.csv", "events.jsonl", "civs_final.csv", "chronicle_source.md", "maps/", "life_stories.md", "anomaly_report.md", "life_samples.jsonl"]
    });
    fs::write(dir.join("manifest.json"), serde_json::to_string_pretty(&manifest).unwrap())
        .map_err(|e| format!("write manifest: {e}"))?;
    Ok(map_files)
}

pub fn write_run_json(
    out_root: &Path,
    seed_input: &str,
    seed_encoding: &str,
    seed_mode: &str,
    master_hex: &str,
    params_json: serde_json::Value,
    elapsed_ms: u128,
) -> Result<(), String> {
    let finished = unix_now();
    let started = finished.saturating_sub((elapsed_ms / 1000) as u64);
    let v = json!({
        "version": env!("CARGO_PKG_VERSION"),
        "generated_at_local": fmt_tz(finished, 8),
        "generated_at_utc": fmt_tz(finished, 0),
        "generated_at_unix": finished,
        "started_at_beijing": fmt_tz(started, 8),
        "started_at_utc": fmt_tz(started, 0),
        "finished_at_beijing": fmt_tz(finished, 8),
        "finished_at_utc": fmt_tz(finished, 0),
        "elapsed_ms": elapsed_ms,
        "seed_text": seed_input,
        "seed_encoding": seed_encoding,
        "seed_mode": seed_mode,
        "master_seed_hex": master_hex,
        "params": params_json,
    });
    fs::write(out_root.join("run.json"), serde_json::to_string_pretty(&v).unwrap())
        .map_err(|e| format!("write run.json: {e}"))
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Minimal timezone formatter without chrono: UTC or fixed offset (e.g. +8).
fn fmt_tz(unix_secs: u64, offset_hours: i64) -> String {
    let local = unix_secs as i64 + offset_hours * 3600;
    let days = local.div_euclid(86_400);
    let sod = local.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    let hh = sod / 3600;
    let mm = (sod % 3600) / 60;
    let ss = sod % 60;
    let sign = if offset_hours >= 0 { '+' } else { '-' };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02} {}{:02}:00",
        y, m, d, hh, mm, ss, sign, offset_hours.abs()
    )
}

/// Howard Hinnant's civil_from_days: days since 1970-01-01 -> (year, month, day).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}
