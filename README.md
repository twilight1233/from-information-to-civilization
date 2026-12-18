# civsim：从信息到文明的机制沙盘

> 原《从信息到文明》书稿项目已停止公开写作；书稿/元定义/提纲/世界故事等保留在本地 `book-archive/`（不进 git），只作为建模依据。
> 本仓库现在是一个**可复现、可证伪的文明/政体演化 ABM 研究仓库**：模型、实验、验证、文献。**不写书、不预测真实历史。**
> 当前版本：**v0.6.1（C4.1）**；T1 基线已通过（重复性 bitwise 一致 + 审计 6/6）；CRN/消融/敏感性/外部对照为下一步。

## 这是什么 / 不是什么

**是**：10 万个 32 字节个体 + 政体 + 128×128 地图的 Rust ABM；跑 1000 年（公元 3000–4000）；研究战争/吞并/分裂/结盟/倒车/复辟/语言更替/国族意识/海军/微型政体收编；带审计、地图、160 个完整人生、事件流；支持多世界并行、消融开关。

**不是**：
- 不是现实历史预测；模型世界≠真实历史；名号借史书古国名；制度名（神权/寡头/代议/议事）是**数值区域的比喻**；
- 不是“新的大统一理论”；是对既有文献（Weber/Tilly/North/Dahl/Turchin/Scott/Hidalgo/Anderson 等）的**机制压缩+可执行测试台**；
- 不写书；不把“模拟成功”当“理论成功”。

## 定位、市场与需求

civsim 的定位是**教具 + 科研工具（Lean-like）**：不是预测器、不是政策系统、不是 ctOS。核心经验命题 A 与证伪边界见 [`CRITIQUE.md`](CRITIQUE.md) §3；A 是可替换的当前版本（§3.3）。

- **市场调研**：[`MARKET.md`](MARKET.md) —— 谁在做文明/制度模拟、六类替代方案、用户与空白、风险与访谈计划。这里的“市场”指**用户/替代方案/采用**，不是商业售卖；当前是桌面调研，待访谈/课堂试点验证。
- **需求分析**：[`NEEDS.md`](NEEDS.md) —— 用户故事、F1–F19 功能需求、NFR、MoSCoW、验收标准与 Gate。
- 一句话：**离线、确定性、可修改的文明/制度推演台；不预测现实，让“信息→行为→制度”的假设可执行、可消融、可证伪、可教学。**

## 当前模型（C1–C4.1）

| 版本 | 机制 |
|---|---|
| C1 | 参与/约束 → 代议制/议事制；危机让步/镇压；`--no-participation` |
| C2 | 倒车/再民主化；独立 `c_rng`；`--no-backslide` |
| C3 | 制度资本 IC；倒车风险/成功/类型函数（寡头/强人/神权/封建）；成功/失败；hysteresis；`--start-year 3000` 成熟起点 |
| C4 | 海军 navy；国家民族意识 NC；相似度结盟；低稳定分裂；`--no-navy`/`--no-identity` |
| C4.1 | 海军容量 `sqrt(pop/20000)`；海上可达；微型政体收编；`--no-absorption` |

算法机制（人类可读）：[`ALGORITHM.md`](ALGORITHM.md)；模型细节： [`FOUNDATIONS.md`](FOUNDATIONS.md)、[`推演程序/DESIGN.md`](推演程序/DESIGN.md)、[`04-实验与验证.md`](04-实验与验证.md)；文献借镜：[`LITERATURE.md`](LITERATURE.md)；批评与局限：[`CRITIQUE.md`](CRITIQUE.md)；验证计划：[`10-验证与证明计划.md`](10-验证与证明计划.md)；后代议/意识形态设计：[`11-后代议与意识形态-设计.md`](11-后代议与意识形态-设计.md)。

## 当前结果（C4.1 8×1000，公元 3000–4000，初始 10 万）

- 终局 56 政体（中位 6/世界，3–13）；终局人口中位 428,142；
- 代议 99.2%、官僚 0.4%、贵族 0.3%；非代议 **0.8%**（C4 为 18.0%，C1-only 1.8%）；
- 成功倒车中位 3（0–5）、失败 2.5（0–7）、复辟 2（0–3）；分裂 14.5/世界；吞并 36；统一 0；
- C4.1 修了“54 人邢国”漏洞：邢在 5/8 世界出现，4 个被吞（w2 鲁 463 人、w3 薛 40 人、w6 蔡 839 人、w7 曹 419 人），w5 长成 78,753 人大国；
- 副作用：一个可达性补丁让世界大幅整合（C4 100 政体→56；非代议 18%→0.8%）；**必须 CRN/消融归因**。

## 验证状态

- **T1 已做**：同 seed 两次 summary/stats/events **bitwise 一致**；单世界 1000 年审计 **6/6 PASS**；8×1000 约 27s；证据 `results/experiments/T1_baseline/`。
- **未做**：CRN、预注册、消融矩阵、多 seed/参数敏感性、1500–2000 年截断检验、外部 stylized facts/盲评、形式化证明、资源/灾害。
- **下一步**：T1 剩余（CRN→预注册→消融→敏感性）；**不要**在验证框架稳之前加 C5/C6。

## C6-mini 独立原型（CASE-X，2026-12-18）

- 不改 C1–C4.1 主模型；第一例是**海外真实事件的脱敏事件条件回测**：代码 [`推演程序/c6_mini/`](推演程序/c6_mini/README.md)，预注册 [`PREREGISTRATION.md`](推演程序/c6_mini/PREREGISTRATION.md)。
- **v1（预注册；46 天含前史）**：[`results/experiments/C6_mini_case/`](results/experiments/C6_mini_case/README.md)：FULL 通过预注册 S1–S5（相对 MATERIAL/BLIND 明显更好）；但峰值过冲、峰值晚 1 天、90% 覆盖 20%、后段再反弹未抓住；**不是精确预测**。
- **v2（真实事件窗 19 个交易日；事后改进，非独立验证）**：[`results/experiments/C6_mini_case_v2/`](results/experiments/C6_mini_case_v2/README.md)、[`ITERATION-v2.md`](推演程序/c6_mini/ITERATION-v2.md)：只模拟 19 天事件窗；全事件成交量 `RMSE_log10=0.148`（约 1.41x，MAPE 29.7%）、价格 `0.161`（约 1.45x，MAPE 37.6%）；成交量/价格峰值日都对上；但 90% 覆盖 36.8–40%、价格早段/反弹/后段仍偏差，且是**事后调参**。
- **CASE-Y（中国真实事件；25 个交易日；两阶段诊断）**：[`results/experiments/C6_mini_case_y/`](results/experiments/C6_mini_case_y/README.md)：公开版 `CASE-Y`（真实映射私密）；Stage 1 校准、Stage 2 留出；Stage 1 成交量 1.36x/价格 1.04x、corr 0.80/0.75；Stage 2 成交量 1.36x/价格 1.06x、corr 0.31/0.20；**水平误差没变大，但后段方向/拐点/覆盖变差——远期动态问题**。
- **CASE-Y v2（非线性优化；事后）**：[`results/experiments/C6_mini_case_y2/`](results/experiments/C6_mini_case_y2/README.md)：加入 salience/第二波事件、注意力饱和、信任损伤/hysteresis、power-law 成交量；Stage 1 成交量 0.123/corr 0.87、价格 0.008/corr 0.81；Stage 2 成交量 0.106/corr 0.78、价格 0.011/corr 0.67；价格覆盖 100%；**但 Stage 2 是事后调参，仍不并入主模型**。
- **C6-opinion readout（civsim 只读层）**：[`results/experiments/C6_opinion_readout_C41/`](results/experiments/C6_opinion_readout_C41/README.md)：读 C4.1 `stats.csv`/`events.jsonl`，做 NC 分解（existing / 自下而上 proxy / regime loyalty）、叙事读数、联盟 bloc（连通分量/最大 bloc/份额/相似度）；**不改 C1–C4.1、不反馈**；8×1000y 已跑，6000y 未跑。
- 多世界：v1 主验证 6 条件 × 256 世界 + 非线性 sweep 7×5×64 世界；v2 256 世界/条件；CASE-Y 3 条件 × 256 世界 × 25 天；**只测叙事/媒体/商业/平台/国族认同；完整 NC/文武未测；不证明“所有人被绑架”**。

## 怎么跑

```bash
cd 推演程序
cargo build --release          # 需要 Rust；或 scripts/build.sh 在战7000 远程构建
./target/release/civsim \
  --seed-file config/seeds/seed_thursday.txt \
  --civs 30 --pop 100000 --years 1000 --start-year 3000 \
  --worlds 1 --threads 8 --featured 1 --out out/demo
```

输出：`maps/`、`stats.csv`、`events.jsonl`、`civs_final.csv`、`life_stories.md`、`anomaly_report.md`、`chronicle_source.md`。详见 [`推演程序/README.md`](推演程序/README.md) 与 [`results/README.md`](results/README.md)。

## 数据 Schema 与可视化（不依赖 LLM 史官）

- 数据字典：[`SCHEMA.md`](SCHEMA.md)（字段/单位/分组/事件类型/读取顺序）+ 机器可读 [`schema.csv`](schema.csv)；
- 出图：`推演程序/scripts/plot_world.py <world_dir>`（总览/制度/倒车与冲突/终局政体/事件热图/语言/终局十强；`00_dashboard.png` 一张总览）；`scripts/plot_batch.py <batch_dir>`（多世界对比）；
- 样例：`results/experiments/T1_baseline/figures/00_dashboard.png`、`results/experiments/C41_mature_8x1000y/figures/batch_overview.png`；
- **主入口**：`stats.csv` + `events.jsonl` + `figures/*.png`；`chronicle_source.md` 只是给 LLM 史官的**可选**素材；不看史官文本也能看出变化。

## 给新读者 / 同学

先看 [`notes/给同学-civsim是怎么跑的.md`](notes/给同学-civsim是怎么跑的.md)（5 分钟路线 + 为什么能跑/为什么离谱）；再看 [`04-实验与验证.md`](04-实验与验证.md) 与 [`CRITIQUE.md`](CRITIQUE.md)。

## 文献与理论借镜

见 [`LITERATURE.md`](LITERATURE.md)：Weber（合法性/官僚）、Tilly（战争/国家形成）、North（制度/路径依赖）、Dahl（参与/竞争）、Acemoglu & Robinson（包容/汲取）、Levitsky & Ziblatt/Bermeo（民主倒退）、Turchin（精英周期）、Olson、Mann、Scott、Ostrom、Tainter、Carneiro、Hidalgo、Anderson/Gellner、Kant/Walt、Fukuyama/Huntington、Polybius、Epstein/Cederman、许田波/赵鼎新/阎步克、费孝通等。**借镜≠背书；未读标 `[待读]`。**

## 仓库结构

```
FOUNDATIONS.md          建模依据（定义/假设/分层/边界）
LITERATURE.md           学者借镜/借批/假设
VALIDATION_METHODS.md   方法论借镜（POM/ODD/事件研究/校准/预测评估/长时段）
MARKET.md               市场调研（现有项目/替代方案/空白/风险/访谈）
NEEDS.md                需求分析（用户故事/FR/NFR/MoSCoW/验收/路线）
SCHEMA.md / schema.csv  数据字典 + 可视化入口
CRITIQUE.md             偏见、10 个最弱点和证伪条件
02-术语表.md            术语（含 C1–C4.1 新增）
04-实验与验证.md         C1–C4.1 实验与结果
07-形式化与证明计划.md   可证/不可证/路线
10-验证与证明计划.md     T1–T5 验证计划
11-后代议与意识形态-设计.md  C6 候选设计（含强制/主动叙事、语义污染、算法；不改代码）
12-C6-舆论斗争-去敏感化设计.md  C6-opinion 设计稿（双阵营舆论/社媒/商业/自发 NC/文武分类；不改代码）
ALGORITHM.md             人类可读算法机制讲解（含 C6 未实现部分）
推演程序/                Rust 源码、DESIGN、脚本
推演程序/c6_mini/        C6-mini 独立 Python 原型（CASE-X；预注册/模型/数据/校准）
results/                 精选实验输出/基线证据
results/experiments/C6_mini_case/  CASE-X v1 预注册回测结果（图/表/失败记录）
results/experiments/C6_mini_case_v2/  CASE-X v2（19 天事件窗；事后改进；非独立验证）
results/experiments/C6_mini_case_y/   CASE-Y（中国真实事件；25 天；前/后两阶段诊断）
results/experiments/C6_mini_case_y2/  CASE-Y v2（非线性优化；事后；非独立验证）
results/experiments/C6_opinion_readout_C41/  C6-opinion readout（NC 分解 + 联盟 bloc；只读）
SCHEMA.md / schema.csv   数据字典（表格 + 机器可读）
notes/给同学-civsim是怎么跑的.md  5 分钟讲解
book-archive/            书稿/故事/raw（本地，不公开、不进 git）
reading/                 阅读笔记/原始聊天（本地，不公开、不进 git）
存档/                    本地离线 tar（不进 git）
```

## 许可 / 参与 / 引用

- 文档/数据/结果：**CC0 1.0**；代码：**MIT**（见 `LICENSE-CC0`、`LICENSE`）。
- 参与/反驳：见 [`CONTRIBUTING.md`](CONTRIBUTING.md) 与 [`CRITIQUE.md`](CRITIQUE.md)；issue 模板 `.github/ISSUE_TEMPLATE/`。
- AI 参与：见 `CRITIQUE.md` §1；AI 不具最终判断权。
- 引用：当前建议引用仓库 + tag `v0.6.1-c41`；不要引用“书稿”（已停止公开写作）。

## 版本记录（摘要）

- 2026-12-16：v0.1 书稿骨架；v0.2 命名/语言/审计；F/E；v0.3.0 C1；v0.4.0 C2。
- 2026-12-17：v0.5.0 C3；v0.6.0 C4；v0.6.1 C4.1；T1 基线；`11` 设计。
- 2026-12-18：**仓库重组**：书稿下架到本地 `book-archive/`；公开仓库转为 civsim 研究；新增 `FOUNDATIONS/LITERATURE/CRITIQUE`；给同学讲解稿；T1 证据；**核心经验命题 A/证伪边界与可修改规则**；**市场调研 `MARKET.md` + 需求分析 `NEEDS.md`**；**C6-opinion 设计稿 `12`（自发 NC/社媒/舆论/商业/文武分类）**；**C6-mini 第一例 `CASE-X` 脱敏真实事件回测（预注册+结果+失败记录）**；**方法论借镜 `VALIDATION_METHODS`（POM/ODD/事件研究/校准/预测评分/长时段）**。
