# 数据 Schema / 数据字典（SCHEMA）

> 本文件是 civsim 输出的**数据字典**：字段、单位、分组、事件类型、读取/画图对应。
> **不需要 LLM 史官也能看变化**：`stats.csv` + `events.jsonl` + `figures/*.png` 是主入口；`chronicle_source.md` 只是给 LLM 史官/写作者的辅助材料，可选。
> 版本：v0.6.1（C4.1）；字段以实际输出为准；`schema.csv` 是同一份字典的机器可读版。

## 1. 文件总览

| 文件 | 内容 | 需要 LLM？ |
|---|---|---|
| `stats.csv` | 年度汇总（人口/科技/制度/参与/约束/IC/NC/navy/倒车/语言/发明） | 否（图+表） |
| `events.jsonl` | 事件流（一行一 JSON；kind/year/a/b/text/severity/geo） | 否（筛选/画图） |
| `civs_final.csv` | 政体终局/灭亡/数值签名/form_code | 否 |
| `summary.csv` | 多世界汇总（batch 根目录） | 否 |
| `maps/*.svg` | 地图快照（初始/事件年/每 N 年/终局） | 否 |
| `life_stories.md` / `life_samples.jsonl` | 160 个完整一生（抽样） | 否（例子） |
| `anomaly_report.md` | 6 项生活史审计 | 否 |
| `chronicle_source.md` | 按年/事件的史官素材 | **可选**（给 LLM 史官） |
| `run.json` / `manifest.json` | 参数/种子/耗时/文件清单 | 否 |

## 2. stats.csv（年度汇总）

| 字段 | 类型 | 单位/范围 | 分组 | 含义 | 图 |
|---|---|---|---|---|---|
| year | int | 公元年 | time | 统计年份（start-year 起） | all |
| pop | int | 人 | demography | 总人口 | 01 |
| civs | int | 个 | demography | 存活政体数 | 01 |
| wars | int | 场 | conflict | 当年进行中的战争数 | 03 |
| alliances | int | 对 | conflict | 当前联盟对数 | 03 |
| tech_max | float | 级 | tech | 最高科技等级 | 01 |
| tech_mean | float | 级 | tech | 六域平均科技等级 | 01 |
| mean_legitimacy | float | 0-100 | institutions | 平均合法性 | 02 |
| mean_inequality | float | 0-100 | institutions | 平均不平等 | 02 |
| mean_religiosity | float | 0-100 | culture | 平均宗教性 | 02 |
| mean_curiosity | float | 0-100 | culture | 平均好奇 | 02 |
| elite_share | float | 0-1 | institutions | 精英（祭司/学者/贵族）人口占比 | 02 |
| top_pop | int | 人 | demography | 最大政体人口 | 01 |
| top_civ | str | 史书古国名 | demography | 最大政体名（借名，非现实） | 01 |
| top_cells | int | 格 | demography | 最大政体控制格数 | 01 |
| food_ratio_mean | float | 0-1+ | demography | 平均粮食满足率（<0.85 危机） | 01 |
| birthed | int | 人 | demography | 当年出生 | all |
| died | int | 人 | demography | 当年死亡 | all |
| war_dead | int | 人 | demography | 当年战争死亡 | 03 |
| famine_dead | int | 人 | demography | 当年饥荒死亡 | 03 |
| epidemic_dead | int | 人 | demography | 当年瘟疫死亡 | 03 |
| cumulative_war_dead | int | 人 | demography | 累计战争死亡 | 03 |
| langs_alive | int | 种 | language | 存活语言数 | 06 |
| lang_mean_comm | float | 0-1 | language | 平均互懂度 | 06 |
| lang_babel_pairs | int | 对 | language | 互懂度低于阈值的语言对 | 06 |
| lang_frac_mean | float | 0-1 | language | 境内非主体语言人口占比均值 | 06 |
| lingua_franca | str | 语言名 | language | 通用语（无则空） | 06 |
| lang_extinct_cum | int | 种 | language | 累计语言灭绝 | 06 |
| mean_skill | float | 0-100 | individual | 平均技能 | 02 |
| mean_wealth | float | 0-100 | individual | 平均财富（归一化） | 02 |
| mean_belief | float | 0-100 | individual | 平均信仰 | 02 |
| mean_loyalty | float | 0-100 | individual | 平均忠诚 | 02 |
| mean_info_flow | float | 0-100 | institutions | 信息流量（F） | 02 |
| mean_education | float | 0-100 | institutions | 平均教育/识字 | 02 |
| mean_participation | float | 0-100 | C1 | 平均参与（voice） | 02 |
| mean_constraints | float | 0-100 | C1 | 平均约束/分权 | 02 |
| backslides_year | int | 次 | C2/C3 | 当年成功倒车次数 | 03 |
| backslides_cum | int | 次 | C2/C3 | 累计成功倒车（regime 真回退） | 03 |
| restorations_year | int | 次 | C2/C3 | 当年再民主化次数 | 03 |
| restorations_cum | int | 次 | C2/C3 | 累计再民主化 | 03 |
| inventions_year | int | 次 | E | 当年发明事件 | 01 |
| inventions_cum | int | 次 | E | 累计发明事件 | 01 |
| backslides_failed_year | int | 次 | C2/C3 | 当年失败倒车（p_succ 未中/未跌破门槛） | 03 |
| backslides_failed_cum | int | 次 | C2/C3 | 累计失败倒车 | 03 |
| mean_ic | float | 0-100 | C3 | 平均制度资本 IC | 02 |
| mean_navy | float | 0-100 | C4 | 平均海军存量 navy | 02 |
| mean_nc | float | 0-100 | C4 | 平均国家民族意识 NC | 02 |

## 3. summary.csv（多世界汇总）

| 字段 | 类型 | 单位/范围 | 分组 | 含义 | 图 |
|---|---|---|---|---|---|
| world | int | 世界编号 | meta | 世界索引（0 起） | - |
| world_seed_hex | str | hex | meta | 世界种子摘要 | - |
| initial_pop | int | 人 | demography | 初始人口 | - |
| final_pop | int | 人 | demography | 终局人口 | - |
| peak_pop | int | 人 | demography | 历史峰值人口 | - |
| years_run | int | 年 | meta | 实际运行年数 | - |
| initial_civs | int | 个 | demography | 初始政体数 | - |
| final_civs | int | 个 | demography | 终局政体数 | - |
| births | int | 人 | demography | 累计出生 | - |
| deaths | int | 人 | demography | 累计死亡 | - |
| war_deaths | int | 人 | demography | 战争死亡 | - |
| famine_deaths | int | 人 | demography | 饥荒死亡 | - |
| epidemic_deaths | int | 人 | demography | 瘟疫死亡 | - |
| wars_started | int | 场 | conflict | 累计宣战 | - |
| annexations | int | 次 | conflict | 累计吞并/收编 | - |
| fissions | int | 次 | conflict | 累计分裂 | - |
| unifications | int | 次 | conflict | 统一次数 | - |
| tech_max | float | 级 | tech | 最高科技 | - |
| tech_sum | float | 级 | tech | 六域科技总和（终局存活政体） | - |
| unified_year | int/空 | 年 | conflict | 统一年份（无则空） | - |
| survivors | str | 列表 | demography | 终局存活政体名 | - |
| largest_civ | str | 名 | demography | 最大政体 | - |
| largest_pop | int | 人 | demography | 最大政体人口 | - |
| largest_cells | int | 格 | demography | 最大政体格数 | - |
| langs_final | int | 种 | language | 终局存活语言数 | - |
| lang_mean_comm | float | 0-1 | language | 终局平均互懂度 | - |
| lingua_franca | str | 语言名 | language | 终局通用语（无则空） | - |
| lang_extinct | int | 种 | language | 累计语言灭绝 | - |
| inventions_total | int | 次 | E | 累计发明事件 | - |
| mean_education_final | float | 0-100 | institutions | 终局平均教育 | - |
| mean_participation_final | float | 0-100 | C1 | 终局平均参与 | - |
| mean_constraints_final | float | 0-100 | C1 | 终局平均约束 | - |
| backslides_total | int | 次 | C2/C3 | 累计成功倒车 | - |
| restorations_total | int | 次 | C2/C3 | 累计再民主化 | - |
| backslides_failed_total | int | 次 | C2/C3 | 累计失败倒车 | - |
| mean_ic_final | float | 0-100 | C3 | 终局平均 IC | - |
| mean_navy_final | float | 0-100 | C4 | 终局平均 navy | - |
| mean_nc_final | float | 0-100 | C4 | 终局平均 NC | - |

## 4. civs_final.csv（政体终局）

| 字段 | 类型 | 单位/范围 | 分组 | 含义 | 图 |
|---|---|---|---|---|---|
| id | int | 编号 | meta | 政体 id（0 起） | - |
| name | str | 史书古国名 | meta | 借名，非现实 | - |
| archetype | str | 类型 | meta | 文化原型（如军国型/学者型） | - |
| alive | bool | true/false | meta | 终局是否存活 | - |
| founded | int | 年 | meta | 建立年 | - |
| ended | int/空 | 年 | meta | 灭亡/被吞年份 | - |
| pop | int | 人 | demography | 终局人口 | 04 |
| cells | int | 格 | demography | 终局控制格数 | 04 |
| capital_x | int | 格 | meta | 都邑 x | - |
| capital_y | int | 格 | meta | 都邑 y | - |
| level | str | 层级 | regime | 行政层级（游群…帝国） | 04 |
| regime | str | 政体 | regime | 政体标签（数值区域比喻） | 04 |
| form | str | 层级 · 政体 | regime | 展示用组合 | - |
| creed | str | 名 | culture | 信条名 | - |
| stability | float | 0-100 | institutions | 稳定度 | 04 |
| legitimacy | float | 0-100 | institutions | 合法性 | 02 |
| inequality | float | 0-100 | institutions | 不平等 | 02 |
| elite_share | float | 0-1 | institutions | 精英占比 | 02 |
| cohesion | float | 0-100 | institutions | 凝聚 | 02 |
| tech_agri | float | 级 | tech | 农业科技 | - |
| tech_mil | float | 级 | tech | 军事科技 | - |
| tech_info | float | 级 | tech | 信息科技 | - |
| tech_admin | float | 级 | tech | 治理科技 | - |
| tech_health | float | 级 | tech | 医疗科技 | - |
| tech_nav | float | 级 | tech | 交通/航海科技 | - |
| tech_max | float | 级 | tech | 最高科技 | 04 |
| navy | float | 0-100 | C4 | 海军存量 | 04 |
| national_consciousness | float | 0-100 | C4 | 国家民族意识 NC | 04 |
| coastal_share | float | 0-1 | C4 | 沿海领土占比 | - |
| wars_won | int | 次 | conflict | 胜战次数 | - |
| wars_lost | int | 次 | conflict | 败战次数 | - |
| fission_count | int | 次 | conflict | 作为母体分裂次数 | - |
| color | int | 0-255 | meta | 地图颜色索引 | - |
| form_code | json | JSON | meta | 数值签名（level/regime/centralization/…/IC/navy/nc/参与/约束） | - |
| trait_risk | float | 0-100 | culture | 风险厌恶 | - |
| trait_hoard | float | 0-100 | culture | 资源囤积 | - |
| trait_self | float | 0-100 | culture | 自保优先 | - |
| trait_in_group | float | 0-100 | culture | 内外边界 | - |
| trait_xeno | float | 0-100 | culture | 排外强度 | - |
| trait_purity | float | 0-100 | culture | 秩序纯洁 | - |
| trait_territory | float | 0-100 | culture | 领土欲 | - |
| trait_fertility | float | 0-100 | culture | 繁衍欲 | - |
| trait_curiosity | float | 0-100 | culture | 好奇/求知 | - |
| trait_religiosity | float | 0-100 | culture | 宗教性 | - |
| trait_zeal | float | 0-100 | culture | 狂热 | - |
| trait_memory | float | 0-100 | culture | 记忆/传统 | - |

## 5. events.jsonl

字段：`year`(int)、`kind`(str)、`severity`(1-5)、`geo`(bool)、`a`/`b`(政体 id，可空)、`x`/`y`(地图格，可空)、`text`(str)。
事件类型：

| kind | 含义 | severity |
|---|---|---|
| world_start | 世界开端：政体/人口/陆地数 | 5 |
| famine | 饥荒事件（粮食不足；饥饿死亡另计） | 3-5 |
| drought | 旱涝/歉收（harvest_mod<0.78） | 2 |
| epidemic | 瘟疫事件 | 3-4 |
| war_start | 宣战 | 3-4 |
| battle | 战斗：双方阵亡、失地格数 | 2-4 |
| peace | 停战/割地 | 3 |
| annex | 吞并/收编：疆域与人口并入 | 5 |
| fission | 分裂：新政权从母体分出 | 4 |
| alliance | 结盟（含相似度/语言互懂） | 3 |
| alliance_end | 盟约破裂 | 3 |
| alliance_join | 盟约参战 | 3 |
| backlash | 倒车成功（regime 真回退；类型：寡头/强人/神权/封建） | 5 |
| backlash_failed | 倒车失败（p_succ 未中/未跌破门槛） | 3 |
| restoration | 再民主化（成功倒车后重新跨过门槛） | 4 |
| concession | 危机让步（参与/约束上升） | 3 |
| repression | 危机镇压（参与/约束下降） | 4 |
| religious_revival | 宗教复兴（信仰/狂热上升） | 3 |
| secularization | 世俗化（信仰跌破阈值） | 4 |
| tech | 科技突破（某域升级） | 3 |
| invention | 随机发明（研究跃升） | 3 |
| great_person | 名人出现（圣童/战魁/智者等） | 3 |
| language_shift | 主体语言更替 | 4 |
| language_extinct | 语言灭绝 | 4 |
| lingua_franca | 通用语形成 | 4 |
| babel_milestone | 巴别塔里程碑 | 3 |
| revolt | 起义/叛乱 | 4 |
| unification | 统一 | 5 |
| civ_extinct | 政体灭绝 | 5 |

## 6. life_samples.jsonl（个体一生）

顶层：`id, sex, origin, notable_title, birth_year, start_year, start_age, birth_civ, mother_id, mother_age_at_birth, children[], death{year,age,cause,civ}, years[]`。
`years[]`：`year, age, civ, x, y, role, health, satiety, wealth, skill, belief, loyalty, lang, drives[12], notable`。
角色 0-8：孩童/农人/战士/工匠/祭司/学者/首领贵族/商人/长者。

## 7. 地图 / run / manifest

- `maps/map_NN_yYYYY.svg`：政治地图；色块=控制区，蓝线=河，白点=都邑，深线=边界，绿虚线=联盟；文件名带年份。
- `run.json`：参数、master seed、耗时、生成时间；`manifest.json`：文件清单/事件数/地图列表。

## 8. 不用 LLM 史官怎么读（推荐顺序）

1. 跑 `scripts/plot_world.py <world_dir>` → `figures/00_dashboard.png` 等；
2. 看 `stats.csv` 关键列：`pop,civs,mean_participation,mean_constraints,mean_ic,mean_nc,mean_navy,backslides_cum,backslides_failed_cum,restorations_cum`；
3. 看 `events.jsonl`：筛 `backlash|backlash_failed|restoration|annex|fission|alliance|war_start`；
4. 看 `civs_final.csv`：终局政体/人口/IC/NC/navy；
5. 需要人物故事时再看 `life_stories.md`；`chronicle_source.md` 只在要写叙事时用。

> 原则：**统计/事件/图是事实层；史官文本是解释层**。解释层可以错，事实层必须可查、可复现。
