# C6-opinion readout：国家民族意识与跨政体联盟（C4.1 8×1000y 只读层）

> **只读观测层，不改 C1–C4.1 主模型、不反馈、不做股价预测。** 读取 civsim 的 `stats.csv` + `events.jsonl`，计算 NC 分解、叙事状态、联盟 bloc 指标。
> 代码：[`推演程序/c6_mini/civsim_c6.py`](../../../推演程序/c6_mini/civsim_c6.py)、[`plot_c6_readout.py`](../../../推演程序/c6_mini/plot_c6_readout.py)；数据/输出：本目录。
> 输入：`推演程序/out/batch8_C41_events_1000/`（C4.1，8 worlds × 1000 years；本地输出，不入库）。8 worlds × 1001 years = 8008 行。

---

## 0. 先回答两个“缺什么”

你问的两块，先做成**可观测层**，不假装已经是主模型反馈机制：

1. **国家民族意识（NC）**：C4 已经有 NC 存量（`mean_nc`，由 loyalty/belief/info/education/cohesion/语言统一/不平等维护）。本层再加：
   - `NC_existing`：C4 现有 NC；
   - `civic_identity_spont`：**自下而上代理**（信息、教育、语言互懂、参与、约束、平等、外部威胁），**不含** regime loyalty/belief；
   - `regime_loyalty`：现有 `mean_loyalty`；
   - `NC_minus_spont`：两者差；用来观察“C4 NC 是否更贴近政权忠诚，而不是互动形成的公民认同”。
2. **国家往上的联盟机制**：C4 已有 pairwise `alliance`；本层从 `events.jsonl` 重建**联盟图**，取连通分量作为 **bloc（跨政体联盟块）**：
   - `alliance_active`、`bloc_count`、`largest_bloc`、`bloc_share`；
   - `alliance_sim_mean`、`high_sim_share`（相似度≥0.65 的联盟占比）。
   - 这是**观测/诊断**；还不是“bloc 反过来塑造 NC/结盟”的反馈机制。

> 反馈版（bloc identity 影响 NC/结盟/安全；NC 影响 bloc）要等 T2/T3 主模型验证后再做；本层不碰 T1/C4.1。

---

## 1. 模型/公式（启发式，非验证）

- 事件：从 `events.jsonl` 按年计数；威胁 `war_start/battle/famine/epidemic/repression/backlash/fission`，正向 `peace/restoration/concession/alliance`：
  - `salience = 1 - exp(-0.8·neg - 0.4·pos)`；
  - `news = (pos - neg)/(pos + neg + 1)`。
- 注意力：`A_t = 0.65 A_{t-1} + 0.35 σ(-1.2 + 2.5·salience·(1-0.6A) + 0.8(info-0.5) + 0.6(legit-0.5))`
- 信任：`T_t = 0.75 T_{t-1} + 0.25 σ(0.2 + 1.2·news·(0.5+0.5sal) + 1.5(legit-0.5) + 0.5(NC-0.5) - 0.5(ineq-0.5) + 0.3(cons-0.5))`
- 认同：`I_t = 0.92 I_{t-1} + 0.08 σ(-0.6 + 0.8sal + 0.8·max(0,-news) + 1.2(NC-0.5) + 0.8(lang-0.5) + 0.3(info-0.5))`
- 损伤：`D_t = 0.84 D_{t-1} + 0.25·max(0,-news)·sal`
- `narrative_capture = clip(0.35A + 0.25I + 0.25D + 0.15(1-cons) - 0.15part - 0.10info, 0, 1)`
- **自下而上公民认同代理**：
  `civic_identity_spont = 100·(0.20·info + 0.18·edu + 0.22·lang_comm + 0.12·part + 0.10·cons + 0.08·(1-ineq) + 0.10·min(1,wars/3))`

**这些公式是启发式/读数，不是经过外部验证的测量模型**；不要把它们当“真实 NC/舆论”的测量。

---

## 2. 结果（8 worlds 中位数）

| year | NC_existing | civic_identity_spont | regime_loyalty | attention | trust | identity | damage | capture | blocs | largest | bloc_share | alliances | mean_sim |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 3000 | 45.0 | 49.9 | 55.2 | 0.26 | 0.64 | 0.45 | 0.00 | 0.17 | 0 | 0 | 0.00 | 0 | — |
| 3100 | 52.7 | 56.7 | 54.9 | 0.34 | 0.71 | 0.46 | 0.03 | 0.17 | 1.5 | 2.0 | 0.06 | 1.5 | 0.89 |
| 3300 | 53.1 | 57.5 | 54.8 | 0.42 | 0.68 | 0.51 | 0.12 | 0.24 | 3.5 | 3.0 | 0.09 | 4.5 | 0.85 |
| 3500 | 54.9 | 62.3 | 54.7 | 0.47 | 0.69 | 0.53 | 0.16 | 0.24 | 4.5 | 4.5 | 0.19 | 7.5 | 0.78 |
| 3700 | 56.9 | 71.2 | 54.9 | 0.48 | 0.70 | 0.53 | 0.13 | 0.20 | 2.0 | 3.5 | 0.28 | 3.5 | 0.80 |
| 4000 | 56.5 | 73.9 | 54.9 | 0.42 | 0.73 | 0.51 | 0.07 | 0.12 | 1.0 | 2.0 | 0.30 | 1.0 | 0.74 |

![C6 readout](figures/fig_c6_readout.png)

### 2.1 国家民族意识：C4 NC vs 自下而上代理

- C4 `NC_existing`：45→56.5，后期趋平；
- `civic_identity_spont`：49.9→73.9，后期继续上升；
- `regime_loyalty`：约 55，基本不变；
- 差 `NC_minus_spont` 从约 −4.9（3000）变为约 −17.5（4000）：**C4 NC 比“互动型公民认同代理”更保守、更贴政权忠诚/合法性**。
- 但这是代理公式的产物；**不能据此说“C4 NC 错了”**。它提示：C4 NC 的维护目标里 `loyalty/belief` 权重较大，而信息/教育/语言/参与形成的“公民认同”没有被单独测；值得在 C6 里拆开。

### 2.2 叙事状态（启发式）

- attention 0.26→0.48（3500）→0.42；trust 0.64→0.73；identity 0.45→0.53；damage 0→0.16（3500）→0.07；narrative_capture 0.17→0.24（3500）→0.12。
- 与 `NC_existing` 不同：narrative 指标在中段上升、后期回落；说明“认同/叙事读数”与“C4 NC”不是同一条曲线。
- 没有反馈进主模型；只是观测。

### 2.3 国家往上：联盟 bloc

- 联盟活跃数：0→1.5→7.5（3500）→1（4000）；bloc 数：0→4.5（3500）→1（4000）；最大 bloc：0→4.5（3500）→2（4000）；最大 bloc 占政体比例：0→19%（3500）→30%（4000）。
- 中段（3300–3500）联盟网络扩张、bloc 增多；后期（3600–4000）合并/收缩，最后形成 1 个较大 bloc（2 个政体） + 孤立政体；最大 bloc 份额上升但绝对规模小。
- `mean_sim` 0.89→0.74；`high_sim_share=1.0`（因为 C4 结盟要求 high similarity；这是阈值/样本效应，不要过度解读为“所有联盟都是高认同”）。
- **C4 的 alliance 是 pairwise 关系；bloc 是连通分量，不是意识形态 camp**；它说明“国家往上”的联盟块在该批 C4.1 中**会形成、也会收缩**，但没有“bloc 身份/阵营”反馈。C6 设计里的 `camp` 仍未实现。

---

## 3. 这算不算“补上 NC 和联盟机制”？

- **NC**：C4 已有 NC；本层补的是**分解/代理**（existing vs spontaneous vs loyalty），不是替代；尚未外部验证。
- **联盟**：C4 已有 pairwise alliance；本层补的是**跨政体 bloc 观测**；不是新的内生的“bloc 形成机制”。
- **真正反馈**（bloc→NC/结盟；NC→bloc；camp identity；叙事→制度）应作为 C6 主模型改动，需：
  1. C6 字段/接口；
  2. T2/T3 的 CRN/消融/多 seed；
  3. 外部风格化事实/POM 验证；
  4. 不破坏 T1/C4.1。
  现在没做，避免把“观测读数”伪装成“因果机制”。

---

## 4. 局限

- 只读启发式：公式/权重/事件→salience 映射是人为设定；未校准/未验证；
- `civic_identity_spont` 是代理，不是实测；不包含个体数据；
- `bloc` 是联盟图连通分量；不是意识形态阵营；`high_sim_share=1.0` 是 C4 阈值/样本效应；
- 只跑了 C4.1 8×1000y；**6000y 尚未跑**（读取器是 horizon-agnostic，可直接复用）；
- 无 CRN/消融/外部验证；不能证明 NC 或 bloc 的因果作用；
- 不是股价/政策/ctOS 工具。

---

## 5. 下一步

1. **6000 年**：用同一 `civsim_c6.py` 读 6000y C4.1 run；看 NC 分解、bloc 是否发生相变；
2. **POM/验证**：预先写 NC/bloc 的模式（如“bloc 形成→最大份额上升→收缩”“NC 与 spont 分叉的阈值”），用 T2/T3 的 CRN/消融/多 seed 检验；
3. **反馈版 C6**：在 T2/T3 后加 `civic_identity`/`bloc_identity` 影响 `NC`/`legitimacy`/`alliance`；必须带消融和外部对照；
4. **README/NEEDS**：更新“NC 已有 vs spontaneous 代理”“alliance 已有 vs bloc 观测”的边界。

---

## 6. 文件

- 代码：`推演程序/c6_mini/civsim_c6.py`、`plot_c6_readout.py`；
- 输出：`c6_opinion.csv`（8008 行，world×year）、`c6_opinion_summary.csv`（year 中位数）、`figures/fig_c6_readout.png`；
- 输入：`推演程序/out/batch8_C41_events_1000/`（本地；不入库）；
- 说明：本 README；相关：[`12-C6-舆论斗争-去敏感化设计.md`](../../../12-C6-舆论斗争-去敏感化设计.md)。
