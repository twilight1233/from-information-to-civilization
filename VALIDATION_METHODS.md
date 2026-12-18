# 方法论借镜：学者怎么验证/校准复杂社会模型

> 目的：回答“civsim / C6-mini 的验证能不能更科学、0.65–0.70 这种准确率能不能接受、6000 年该看什么”。
> 性质：**方法综述 + 可借清单**，不是领域综述；引用只列“借什么/不借什么”。相关：[`LITERATURE.md`](LITERATURE.md)（理论借镜）、[`CRITIQUE.md`](CRITIQUE.md)（证伪条件）、[`10-验证与证明计划.md`](10-验证与证明计划.md)（T1–T5）。
> 一句话：**没有统一的“准确率门槛”；学者按“模型用来干什么”分层验证。事件/短程预测、机制解释、长时段历史、政策情景，用的标准不同。把 25 天事件的 0.65 直接搬到 6000 年，是范畴错误。**

---

## 0. 先分清四种“验证”

| 目的 | 主要问题 | 常用标准 | 不是 |
|---|---|---|---|
| **预测**（forecast） | 未来/留出样本能否预测？ | 样本外误差、方向/概率评分、基线、校准 | 不是“模型内自洽” |
| **解释/机制**（explanation） | 能否生成/解释模式？机制是否必要？ | 生成充分性、消融、过程追踪、竞争解释 | 不是“点预测准” |
| **历史对话**（history-friendly / cliodynamics） | 能否复现历史模式、条件与机制？ | 风格化事实、案例、比较、外部数据 | 不是“预测 6000 年” |
| **情景/结构**（scenario / structural） | 在不同条件下可能发生什么？ | 稳健性、分布、阈值、hysteresis、模型比较 | 不是“单一未来” |

**0.65–0.70 是哪个指标、用来做什么**，决定它是否可接受。没有一个跨目的的统一门槛。

---

## 1. Agent-based model 的验证：借什么

### 1.1 Pattern-oriented modeling（POM，模式导向建模）

Grimm et al. (2005) 把“模式”定义为：**真实系统中任何层级/尺度上具有非随机结构的观察**；POM 要求从多个模式出发，先提出机制假设，再用多个层级/尺度的模式检验；模式可独立于校准数据（[Grimm et al. 2005, Ecology](https://doi.org/10.1890/04-0985)；POM 综述可见 [虚拟实验室应用](https://www.tandfonline.com/doi/full/10.1080/1747423X.2016.1241314)）。

**可借：**
- 不要只追一个指标（如日方向 0.65）；先列出**多尺度模式**：
  - 事件级：峰值日、二次探底、二次量峰、方向、恢复时间；
  - 中程：倒车/复辟频率、IC 衰减、联盟/分裂、微型政体存活；
  - 长程：政体分布、战争/吸收/语言更替、周期/阈值。
- 用一部分模式校准，**另一部分模式验证**；不要全部用来调参。
- 模式要预先写死“什么算匹配/不匹配”；允许失败。

**不借：** 把“模型能生成一个故事”当 POM；POM 不是“事后挑一个像的模式”。

### 1.2 透明性/文档：ODD 与 TRACE

- **ODD protocol**（Overview, Design concepts, Details；Grimm et al. 2006/2010/2020）现已是 ABM 的标准描述格式；2020 版强调 clarity、replication、structural realism（[ODD 2020, JASSS](https://www.jasss.org/23/4/7.html)）。
- **TRACE**（TRAnsparent and Comprehensive model Evaluation；Schmolke et al. 2010）把模型设计、测试、参数、证据、局限写成可审文档（[TRACE 示例](https://peerj.com/articles/2830/TRACE_Erickson_IndianaBat_PeerJ.pdf)）。
- **可借**：给 civsim/C6-mini 建一个“验证登记表”：每个机制→模式→预期→结果→失败；不要让读者只看到最好的图。
- **不借**：只写“模型很复杂/涌现很好”，不写参数、失败、替代解释。

### 1.3 验证不是 0–1：分类、校准、验证、docking

- **Windrum, Fagiolo & Moneta (2007)** 把 ABM 的经验验证分为 indirect calibration、input/output validation、docking 等路径；强调“验证是多维判断，不是单次通过”（[JASSS](https://www.jasss.org/10/2/8.html)）。
- **Fagiolo, Moneta & Windrum (2007)** 的 critical guide 讨论 ABM 经验验证的 taxonomy、程序与开放问题（*Computational Economics* 30: 195–226；另见 Cambridge 章节 *Empirical Validation of Agent-Based Models*）。
- **Docking**：把同一模型在另一平台/实现上复现，检验实现与理论一致（Axtell et al. 1996 "Aligning simulation models"）。
- **可借**：把“**校准**（fit）”“**验证**（held-out）”“**机制检验**（ablation/CRN）”“**模型比较**（vs 竞争解释）”分开写；不要把它们都叫“验证”。
- **不借**：用校准集上的好结果证明预测；用“和理论一致”替代外部检验。

### 1.4 生成式社会科学 / 历史友好模型

- **Epstein**： “If you didn't grow it, you didn't explain it.” 生成充分性（generative sufficiency）是**解释候选**，不是证明；能生成某个模式，不代表只有这个机制能生成（[Epstein, Why Model? JASSS 2008](https://www.jasss.org/11/4/12.html)；*Generative Social Science* 2006）。
- **History-friendly models**（Malerba, Nelson, Orsenigo, Winter 1999；2019 回顾）：用历史案例校准机制，复现历史模式与阶段，不追求点预测；强调历史叙事与理论对话（[History friendly models: retrospective and future perspectives](https://link.springer.com/article/10.1007/s40821-019-00121-0)）。
- **可借**：civsim 更适合“**历史友好 + 生成充分性 + 机制比较**”，而不是“6000 年点预测”；把 C1–C4 机制放到 2–3 个历史片段，检验“能否生成”与“是否必要”。
- **不借**：把“生成了”当“唯一解释”；把历史案例当“校准+验证同一份”；把 history-friendly 变成事后叙事。

---

## 2. 长时段历史动力学：Cliodynamics / Seshat 的经验与争议

- **Turchin / cliodynamics**：用数学/ABM、历史数据、精英过度生产、财政—人口—不稳定等机制解释长周期；Seshat 全球历史数据库支撑编码与比较（[Cliodynamics](https://www.cliodynamics.info/)；[Seshat](https://seshatdatabank.info/)）。
- **争议**：批评者指出“预测不稳定”可能太模糊、难证伪、事后确认、Seshat 依赖、数据覆盖偏差；2026 年 scoping review 总结 cliodynamics 的理论轴、方法与地理分布（[PLOS ONE 2026](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0353238)）。Turchin 回应其为“hypothesis-testing systems analysis”。
- **可借**：
  - 长时段不要用“点预测准确率”；用**条件性、方向性、分布性**命题（例如“精英过度生产→不稳定风险↑”），并写清什么算反例；
  - 用**历史数据库/编码**做外部锚定（但要注意编码偏差）；
  - **竞争模型比较**：不是“我的模型像历史”，而是“相对其他解释，它多解释了什么”。
- **不借**：把“历史是唯一实现”当“模型验证”；用模糊的大型预测（“未来会动荡”）替代可证伪条件；把 6000 年当成“历史真值”。

**对 civsim 的含义**：6000 年**没有现实真值**；能做的是 POM + 历史友好 + 结构/分布/阈值 + 模型比较；不能宣称“6000 年预测准 0.7”。

---

## 3. 事件级/金融叙事：借什么

### 3.1 事件研究（Event Study）——比原始价格更干净的“事件反应”

MacKinlay (1997) 的标准做法：用**估计窗**（事件前）估计正常收益模型（市场模型/市场调整），在**事件窗**计算**异常收益 AR/CAR**，再做统计检验；关键是事件日、事件窗、估计窗的定义（[MacKinlay 1997, JEL](https://scholar.google.ca/scholar?q=related:9cIyvt2BIYEJ:scholar.google.com/)）。

**对 CASE-Y/CASE-X 的直接借鉴：**
- 我们现在的“价格 RMSE”是对**原始价格**的，混入了大盘/行业/风格；更合适的是：
  - 用事件前估计窗拟合市场模型（如恒指/行业指数），得到**异常收益 AR**；
  - 事件窗比较 CAR/异常成交量，而不是原始价格；
  - 做**placebo**（伪事件日）与**事件窗敏感性**；
  - 方向准确率也应比较“市场模型基线”而不是随机 0.5。
- 这不会让 toy 变成股票预测器；但能让“事件反应”的验证更干净。

**不借：** 用事件研究给“叙事捕获”做因果证明；事件研究本身需要事件外生性、无混淆事件、正常收益模型合理；这些在社交媒体事件中很难满足，必须写明。

### 3.2 Narrative economics / 注意力数据

- **Shiller (2017) "Narrative Economics"** 提出叙事像流行病一样传播，可用 SIR/传染模型类比；强调叙事对经济行为的影响（[AER 2017](https://doi.org/10.1257/aer.107.4.967)）。
- **Attention proxies**：Google Trends、Wikipedia pageviews、GDELT、新闻计数、社媒量；text-as-data（Gentzkow, Kelly & Taddy 2019）提供测量与偏差讨论；Da, Engelberg & Gao (2011) "In Search of Attention" 用搜索量代理注意力。
- **可借**：C6-mini 的 `salience` 不应长期手工编码；应尝试从**公开新闻量/搜索量/维基浏览量**构造，并**预先写死**；同时报告测量误差、平台偏差、泄露（不能拿结果反推）。
- **不借**：把“叙事”当单一原因；把搜索量当因果；用 LLM 情绪标签当 ground truth 而不验证。

### 3.3 异质主体金融 / ABM 金融

- **Brock & Hommes (1998)**、**Lux & Marchesi (1999/2000)**、**LeBaron (2006)** 等：异质信念（基本面 vs 图表/趋势）、herding、市场影响，能生成收益厚尾、波动聚集、成交量等**风格化事实**；重点在解释/校准风格化事实，不是点预测（[Brock & Hommes 1998](https://doi.org/10.1016/S0165-1889(98)00026-3)；[Lux & Marchesi 1999](https://doi.org/10.1038/17290)；另见 [Heterogeneous Agent Models in Finance](https://www.sciencedirect.com/science/chapter/handbook/abs/pii/S157400211830008X)）。
- **可借**：如果还要做价格，至少加入**市场因子、趋势/基本面两类主体、成交量/波动**；并在风格化事实（厚尾、波动聚集、量价关系）上校准，而不是只追一条历史价格。
- **不借**：用“趋势+动量”调出历史路径就当市场模型；用价格方向准确率当机制证据。

### 3.4 预测评估：股票方向 0.65–0.70 意味着什么

- **样本外**：Welch & Goyal (2004/2008) 发现多数预测变量样本外不如历史均值；Campbell & Thompson (2008) 也讨论“能否击败历史平均”（[NBER w10483](https://www.nber.org/papers/w10483)；[Campbell & Thompson 2008](https://doi.org/10.1093/rfs/hhm055)）。
- **评分规则**：Gneiting & Raftery (2007) 的 proper scoring（Brier/CRPS/log score）；Diebold & Mariano (1995) 比较预测精度；Mincer-Zarnowitz 回归；Shmueli (2010) "To explain or to predict?" 强调解释与预测不同（[Gneiting & Raftery 2007](https://doi.org/10.1198/016214506000001437)）。
- **可借**：C6-mini 应报告
  - 相对**基线**（历史均值、随机游走、市场模型）的增量；
  - 样本外/滚动起点（rolling-origin）；
  - 概率评分/Brier/CRPS、AUC/balanced accuracy（类别不平衡时不要只看 raw accuracy）；
  - 区间覆盖/校准；失败/反例。
- **不借**：把 0.65–0.70 日方向当“可交易/可决策”；股票日方向接近随机，0.7 若真实存在须解释市场有效性/套利/交易成本；大概率是过拟合/泄露/基线太弱。

---

## 4. 校准与不确定性：借什么

- **Bayesian calibration / model discrepancy**（Kennedy & O'Hagan 2001）：区分参数不确定性与模型结构误差；不假装模型是真实数据生成器（[JRSS B](https://doi.org/10.1111/1467-9868.00294)）。
- **History matching**：不是找一个最优点，而是用观测筛掉“不可接受”的参数区域；2025 年工作把它用于政策导向 ABM（[ScienceDirect](https://www.sciencedirect.com/science/article/pii/S1755436525000337)）。
- **ABC / 模拟矩 / 间接推断**：用模拟与观测的矩/分布匹配；报告后验/参数集，不是单点。
- **Sensitivity analysis**：Sobol/Morris/拉丁超立方；报告参数不确定性；不要只报最优参数。
- **Ensembles**：多 seed、多参数、多模型；报告分布与区间；不要挑一个好看的世界。
- **可借**：
  - C6-mini 现在只有一个“选中参数”；应改为**可接受参数集/后验**，报告预测区间与覆盖；
  - 用 **history matching** 把“能匹配 Stage 1 模式”的参数保留，再看 Stage 2 是否被筛掉；这比单点最优更诚实；
  - 用 **model discrepancy** 承认缺少订单流/社媒/大盘等结构误差。
- **不借**：用“模型误差”吸收一切；用校准到最优的参数声称验证；只报覆盖好的子集。

---

## 5. LLM 社会模拟：可借与不可借

- **Generative Agents**（Park et al. 2023）展示 LLM agents 的“可信行为”，但评价多为定性/主观，可复现性/规模/长期稳定性有限（[arXiv:2304.03442](https://arxiv.org/abs/2304.03442)；[PREreview 批评](https://zenodo.org/records/17993733)）。
- **AgentSociety**（2025）等做大规模 LLM 社会模拟与实验平台，强调社会实验 testbed（[arXiv:2502.08691](https://arxiv.org/abs/2502.08691)）。
- **可借**：场景设计、benchmark、人类评估/盲评、消融、社会现象复现；用于**探索/教具**比用于 6000 年确定性推演合适。
- **不借**：把 LLM 放进 civsim 的因果核心（不可复现、API 成本、漂移、泄露、不可消融）；把“believability”当“机制有效”。

---

## 6. 长时段/复杂系统：6000 年该看什么

- **Chaos/预测极限**：Lorenz (1963) 起，非线性系统对初值敏感；长期**路径**不可预测；但**分布/吸引子/结构**可能可研究。
- **Tipping points / hysteresis**：Scheffer et al. (2009) 的临界转变与早期预警；civsim 的 IC/backslide/hysteresis、C6 的叙事俘获都可以用“阈值/多稳态”语言，但要用**结构/分布**验证（[Nature 2009](https://doi.org/10.1038/nature08227)）。
- **Scenarios/ensembles**：如气候模式用情景/多模型集合，不承诺单一 2100 年点位；civsim 6000 年也应做**情景 + 参数集合 + 模型比较**。
- **可借**：6000 年模拟的验收不是“0.65/0.70 准确率”，而是：
  1. 多 seed/参数下，结构/分布/阈值是否稳健；
  2. 关键机制在消融/CRN 下是否必要；
  3. 与历史风格化事实/案例是否对话；
  4. 是否事先写好“什么算失败”。
- **不借**：用 25 天事件精度推 6000 年；用“单条长跑”证明规律；把“历史是唯一实现”当验证。

---

## 7. 直接可借到 civsim / C6-mini 的清单

| 问题 | 学者做法 | 具体改法 |
|---|---|---|
| C6-mini 事件验证 | 事件研究 AR/CAR、异常成交量、估计窗/事件窗、placebo | 把“原始价格 RMSE”改成“异常收益/异常成交量 + 市场模型基线”；事件窗/估计窗预注册 |
| 0.65/0.70 门槛 | proper scoring、样本外、基线、balanced accuracy/AUC | 报告 vs 历史均值/市场模型/随机游走；用 Brier/CRPS/AUC/覆盖；不要 raw accuracy 一刀切 |
| 事件 salience 手工编码 | narrative economics、attention proxies、text-as-data | 用公开新闻量/搜索量/维基浏览量/GDELT 构造 salience；预注册；报告测量误差/泄露 |
| 价格机制 | 异质主体金融（基本面/趋势/羊群/订单流） | 加入市场因子、基本面/趋势两类主体、成交量/波动；校准风格化事实；否则明确降级为情绪代理 |
| 校准/过拟合 | history matching、ABC、Bayesian calibration、model discrepancy | 不选单点最优；保留可接受参数集/后验；报告预测区间/覆盖/敏感度 |
| 单事件/事后调参 | POM、history-friendly、rolling-origin、多事件 | ≥3 个独立事件；POM 多模式；Stage 2 留出；拒绝事后改事件编码 |
| 生成充分性 | Epstein；history-friendly | 用“能否生成多模式”做解释候选；竞争机制比较；不把“生成”当证明 |
| 长时段 6000 年 | cliodynamics/Seshat、POM、tipping/hysteresis、情景/集合 | 结构/分布/阈值/模型比较；不承诺点预测/单一未来 |
| 透明/可审 | ODD/TRACE、预注册、失败记录 | 写验证登记表；公开失败；代码/数据/参数可回查 |

---

## 8. 不该借的

- 把“0.65/0.70 日方向准确率”当股票预测/交易/政策依据；金融预测文献对样本外方向/收益非常悲观；
- 把 25 天事件精度外推 6000 年；6000 年没有真值，路径预测无意义；
- 把“生成一个模式”当“证明机制唯一/正确”；
- 用 LLM 进因果核心；
- 用 cliodynamics 的宏大预测替代可证伪条件；
- 用同一份数据既校准又验证，或事后改事件编码/参数后仍叫“留出验证”；
- 把 POM/事件研究当“装饰性引用”，却不改指标/预注册/基线。

---

## 9. 对 civsim 的下一步建议（按优先级）

1. **C6-mini**：先做**事件研究版** CASE-Y/CASE-X：异常收益/异常成交量、市场模型、placebo；多事件；预注册；不追日方向 0.7。
2. **C6-mini 参数**：从单点最优改为**history matching/可接受参数集**；报告预测区间与覆盖；加入 model discrepancy。
3. **主模型**：把 T2/T3/T4 与 POM 对齐——先写 5–8 个多尺度模式；消融/CRN；多 seed/参数；外部风格化事实；不要用“准确率 0.7”做 KPI。
4. **6000 年**：做情景/集合/阈值/hysteresis；对比历史案例；不宣称点预测；如要继续，先做 1000–2000 年稳健性，再延长。
5. **文档**：用 ODD/TRACE 写模型与验证登记；公开失败；保持“教具+科研工具”边界。

---

## 10. 参考文献（精选）

- Grimm, V. et al. (2005). Pattern-oriented modeling of agent-based complex systems: lessons from ecology. *Ecology* 86(11): 2951–2961. [DOI](https://doi.org/10.1890/04-0985)
- Grimm, V. et al. (2020). The ODD protocol for describing agent-based and other simulation models: a second update. *JASSS* 23(4): 7. [JASSS](https://www.jasss.org/23/4/7.html)
- Schmolke, A. et al. (2010). Ecological modelling supporting environmental decision making: a strategy for the future. *Trends in Ecology & Evolution* 25: 479–486. [DOI](https://doi.org/10.1016/j.tree.2010.06.005)（TRACE）
- Windrum, P., Fagiolo, G., & Moneta, A. (2007). Empirical validation of agent-based models: alternatives and prospects. *JASSS* 10(2): 8. [JASSS](https://www.jasss.org/10/2/8.html)
- Fagiolo, G., Moneta, A., & Windrum, P. (2007). A critical guide to empirical validation of agent-based models in economics. *Computational Economics* 30: 195–226.
- *Empirical Validation of Agent-Based Models*. In *Agent-Based Models in Economics: A Toolkit* (Cambridge University Press), ch. 8, pp. 163–182. [Cambridge](https://www.cambridge.org/core/books/agentbased-models-in-economics/empirical-validation-of-agentbased-models/AD71080C74F834D347E91D651CC6F1C9)
- Epstein, J. M. (2008). Why model? *JASSS* 11(4): 12. [JASSS](https://www.jasss.org/11/4/12.html)
- Malerba, F. et al. (2019). History friendly models: retrospective and future perspectives. *Eurasian Business Review*. [Springer](https://link.springer.com/article/10.1007/s40821-019-00121-0)
- Turchin, P. / Cliodynamics; Seshat. [Cliodynamics](https://www.cliodynamics.info/)；[Seshat](https://seshatdatabank.info/)；[PLOS ONE scoping review (2026)](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0353238)
- MacKinlay, A. C. (1997). Event studies in economics and finance. *Journal of Economic Literature* 35(1): 13–39.
- Shiller, R. J. (2017). Narrative economics. *American Economic Review* 107(4): 967–1004. [DOI](https://doi.org/10.1257/aer.107.4.967)
- Brock, W. A., & Hommes, C. H. (1998). Heterogeneous beliefs and routes to chaos in a simple asset pricing model. *JEDC* 22: 1235–1274. [DOI](https://doi.org/10.1016/S0165-1889(98)00026-3)
- Lux, T., & Marchesi, M. (1999). Scaling and criticality in a stochastic multi-agent model of a financial market. *Nature* 397: 498–500. [DOI](https://doi.org/10.1038/17290)
- LeBaron, B. (2006). Agent-based computational finance. *Handbook of Computational Economics* 2: 1187–1233.
- *Heterogeneous Agent Models in Finance*. [ScienceDirect](https://www.sciencedirect.com/science/chapter/handbook/abs/pii/S157400211830008X)
- Welch, I., & Goyal, A. (2004/2008). A comprehensive look at the empirical performance of equity premium prediction. [NBER w10483](https://www.nber.org/papers/w10483)
- Campbell, J. Y., & Thompson, S. B. (2008). Predicting excess stock returns out of sample: can anything beat the historical average? *Review of Financial Studies* 21(4): 1509–1531. [DOI](https://doi.org/10.1093/rfs/hhm055)
- Gneiting, T., & Raftery, A. E. (2007). Strictly proper scoring rules, prediction, and estimation. *JASA* 102: 359–378. [DOI](https://doi.org/10.1198/016214506000001437)
- Kennedy, M. C., & O'Hagan, A. (2001). Bayesian calibration of computer models. *JRSS B* 63: 425–464. [DOI](https://doi.org/10.1111/1467-9868.00294)
- History matching for policy-oriented ABM (2025). [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S1755436525000337)
- Scheffer, M. et al. (2009). Early-warning signals for critical transitions. *Nature* 461: 53–59. [DOI](https://doi.org/10.1038/nature08227)
- Park, J. S. et al. (2023). Generative Agents: Interactive Simulacra of Human Behavior. [arXiv:2304.03442](https://arxiv.org/abs/2304.03442)
- AgentSociety (2025). [arXiv:2502.08691](https://arxiv.org/abs/2502.08691)
- Shmueli, G. (2010). To explain or to predict? *Statistical Science* 25(3): 289–310. [DOI](https://doi.org/10.1214/10-STS330)

> 说明：部分文献（如 MacKinlay、Welch & Goyal 等）以标题/期刊/年份列出；方法引用为主，不把单篇结论当定论。cliodynamics 的争议见 PLOS ONE scoping review 及其中 Turchin 的回应。
