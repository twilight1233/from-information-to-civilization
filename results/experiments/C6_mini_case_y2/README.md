# C6-mini CASE-Y v2：非线性优化与两阶段诊断

> 公开版彻底脱敏：`CASE-Y`、事件日 `e=0..24`、上市饮料企业 A / 非上市饮料企业 B、E1–E25；真实事件/公司/日期/来源只在本地私密笔记，不进 git。
> **v2 是同一事件上的事后优化（post-hoc），不是独立验证。** v1（[`../C6_mini_case_y/README.md`](../C6_mini_case_y/README.md)）的 Stage 2 仍是最干净的留出诊断；v2 用来回答“非线性建模能不能把后段救回来”。
> 代码/数据/参数：[`推演程序/c6_mini/`](../../../推演程序/c6_mini/README.md)（`model_y2.py`、`calibrate_y2.py`、`run_case_y2.py`、`params_y2_final.json`、`data/case_y_daily.csv`、`data/event_timeline_y2.csv`）。

---

## 0. 真实事件 / 脱敏线索

- **真实事件**：已在本地私密笔记记录；公开仓库只写 `CASE-Y`，不写公司/日期/来源/原始数据。
- 脱敏线索：上市饮料企业 A 在竞争对手（非上市饮料企业 B）创始人去世后遭遇“忘恩负义/国族/媚日”叙事抵制；A 股价先跌、二次探底、后修复；事件持续 **25 个交易日**。

---

## 1. 先画图看数据：哪里明显非线性

![explore](figures/fig_explore_y.png)

脱敏后的 25 天数据（归一化：事件前最后收盘=1、事件前中位成交量=1）：

- **价格两条波**：Stage 1 从 0.998 跌到 0.928；Stage 2 先二次探底到 **0.909（e19）**，再修复到 **0.987（e24）**——不是单调下跌/修复。
- **成交量两波 + 晚段尖峰**：第一波 e5/e6 约 **2.4x**；第二波 e13/e14 约 **2.2–2.4x**；晚段 e22/e24 约 **2.1x**。成交量不是价格变化的线性函数，而是事件驱动的尖峰。
- **收益非对称**：e5、e13、e19 附近的大跌（约 −3%）与 e11、e21、e24 的大涨（约 +2%～+4%）交替；存在**滞后、二次探底、修复**。
- 因此 v2 用：**sigmoid 买/卖、salience 饱和、信任损伤/滞后（hysteresis）、power-law 成交量 + salience 尖峰**，而不是线性回归。

---

## 2. v2 非线性模型（公式）

`model_y2.py`：每个 agent 有 `attention`、`trust`（对 A 的信任）、`identity`（B 阵营/国族认同）。

**事件输入**：`salience_t∈[0,1]`（事件显著度），`news_t∈[-1,1]`（对 A 的有符号冲击）；`news_eff = salience_t · (1 - att_sat·A_{t-1})`。

**注意力（饱和）**：
`A_i,t = (1-δ_a) A_i,t-1 + δ_a · σ(a0 + a_news·news_eff·susc_i + a_social·Ā + a_ret·clip(r_{t-1}) + a_algo·Ā·news_eff + ε)`

**信任 + 损伤/hysteresis**：
`D_t = (1-δ_D)D_{t-1} + g_D·max(0,-news_t)·salience_t`
`trust_eff = trust - d_trust·D_t`
`trust_i,t = (1-δ_t) trust_i,t-1 + δ_t · σ(t0 + t_news·news_t·(0.5+0.5·salience_t) + t_social·(T̄-0.5) + t_ret·clip(r_{t-1}) + t_id·(I_i-0.5) + ε)`

**阵营/国族认同（Hill/饱和 + 负向强化）**：
`I_i,t = (1-δ_i) I_i,t-1 + δ_i · σ(i0 + i_news·news_eff + i_neg·max(0,-news_t) + i_social·(Ī-0.5) + i_att·(A_i-0.5) + ε)`

**交易（sigmoid）**：
`p_buy_i = σ(b0 + b_trust(trust_eff-0.5) + b_att(A_i-0.5) + b_news·news_t + b_mom·clip(r_{t-1}) - b_id(I_i-0.5) + b_mat·(fund/P-1) + ε)`
`p_sell_i = σ(s0 + s_trust(0.5-trust_eff) + s_news·max(0,-news_t) + s_loss·max(0,-r_{t-1}) + s_id(I_i-0.5) + s_mat·(1-fund/P) + ε)`

**价格（非线性反馈）**：
`r_t = k_flow·(buy-sell) + k_mom·r_{t-1} + k_rev·(fund/P_{t-1}-1) + noise`；`P_t = P_{t-1} e^{r_t}`

**成交量（power-law + salience 尖峰）**：
`V_t = (v_floor + v_k·activity_t^{γ} + v_sal·salience_t) · e^{noise}`，`activity = buy + sell`

已选参数（节选）：`vol_gamma=1.393`、`vol_k=26.35`、`vol_sal≈1.20`、`att_sat≈0.69`、`d_gain≈0.21`、`d_decay≈0.40`、`d_trust≈0.45`、`k_flow≈0.55`、`k_mom≈0.18`、`k_rev≈0.14`。

![nonlinear](figures/fig_nonlinear_y2.png)

---

## 3. 两阶段结果（256 世界/条件，N=2000）

| 条件 | 阶段 | 成交量 RMSE↓ | 成交量 corr↑ | 价格 RMSE↓ | 价格 corr↑ | 价格90%覆盖 | 成交量90%覆盖 |
|---|---|---:|---:|---:|---:|---:|---:|
| **FULL v2** | **Stage 1（e0..12）** | **0.123**（1.33x） | **0.869** | **0.008**（1.02x） | **0.812** | **100%** | 46.2% |
| **FULL v2** | **Stage 2（e13..24）** | **0.106**（1.28x） | **0.780** | **0.011**（1.03x） | **0.674** | **100%** | 50.0% |
| FULL v2 | 全事件 | 0.115（1.30x） | 0.828 | 0.010（1.02x） | 0.781 | 100% | 50.0% |
| MATERIAL | Stage 1 | 0.136 | 0.869 | 0.041 | −0.859 | 23.1% | 38.5% |
| MATERIAL | Stage 2 | 0.116 | 0.785 | 0.056 | −0.402 | 0% | 33.3% |
| BLIND | Stage 2 | 0.419 | 0.124 | 0.026 | −0.080 | 50.0% | 0% |

- **FULL 价格**：Stage 1 1.02x / corr 0.81；Stage 2 1.03x / corr 0.67；价格 90% 覆盖 100%。
- **FULL 成交量**：Stage 1 1.33x / corr 0.87；Stage 2 1.28x / corr 0.78；覆盖 46–50%。
- **MATERIAL**：成交量与 FULL 接近（因为 volume 由 salience/attention 驱动），但**价格相关性为负**（−0.86/−0.40）；说明“信任/叙事”主要解释价格方向，“salience/注意力”主要解释成交量。
- **BLIND**：Stage 2 成交量 0.419、corr 0.12、覆盖 0%；价格 corr −0.08；未来事件输入对后段极关键。
- 日收益方向准确率：Stage 1 0.538；Stage 2 0.667（仍不够稳定）。
- 中位模型/实际比：Stage 1 成交量 1.01、价格 1.01；Stage 2 成交量 1.09、价格 0.98。

![price](figures/fig_price_y2.png)

![volume](figures/fig_volume_y2.png)

---

## 4. 和 v1 比，哪里修好了

| Stage 2 | v1（Stage 1 校准 + 留出） | v2（事后非线性优化） |
|---|---:|---:|
| 成交量 RMSE / corr | 0.135 / 0.309 | **0.106 / 0.780** |
| 价格 RMSE / corr | 0.027 / 0.202 | **0.011 / 0.674** |
| 价格 90% 覆盖 | 50% | **100%** |
| 成交量 90% 覆盖 | 41.7% | **50%** |
| 全事件价格 corr | 0.456 | **0.781** |

- 关键修复：**第二波事件（e13/e14、e19、e22/e24）** + **salience/attention 尖峰** + **信任损伤/hysteresis** + **更合理的价格均值回复/动量参数**。
- 前段/后段的水平误差现在都约 **1.28–1.33x 成交量、1.02–1.03x 价格**；两阶段没有明显“越远越飘”。
- 后段仍比前段差：价格 corr 0.81→0.67、成交量 corr 0.87→0.78；成交量尖峰略低、覆盖仍只有 46–50%。

---

## 5. 仍然哪里错、近期还是远期？

- **水平误差**：前/后段接近；没有再出现 v1 的“远期方向崩”。
- **形状/尖峰**：后段仍略差——成交量 e13/e14（实际 2.19/2.41x，模型约 1.95/1.97x）、e22（2.14 vs 1.81）、e24（2.08 vs 1.84）偏低；早期 e0–e3 成交量偏高（1.2–1.3 vs 0.65–0.97）。
- **价格**：模型能抓住二次探底（e19 约 0.90 vs 0.909）和修复（e24 约 0.97 vs 0.987），但末端略低；Stage 2 价格 corr 0.67。
- **方向**：日收益方向准确率 Stage 1 0.538、Stage 2 0.667；仍不够做“涨/跌”判断。
- **结论**：**非线性 + 第二波事件 + hysteresis 能把远期从“方向错”救到“形状大致对”；剩余问题主要在成交量尖峰偏低、早期偏高、方向准确率不稳。** 但这是**事后**修好的；v1 的留出诊断仍然说明“只靠前段校准，后段会方向错”。

---

## 6. 能不能并入 civsim？

**仍然不并入主模型，不用于股价方向/交易。** 虽然 v2 误差明显下降：

- 方向准确率 Stage 1 0.538 / Stage 2 0.667，仍不稳定；
- 成交量 90% 覆盖仅 46–50%；
- 单案例；“第二波事件”和价格参数是**看过 Stage 2 后**调的，存在过拟合；
- 没有真实订单流/流动性/空头/大盘/基本面数据；价格是 reduced-form；
- 无独立第二事件；无 NC 完整动力学/文武。

因此：**CASE-Y v2 作为教具/机制诊断很有价值（显示非线性、第二波、hysteresis 的作用），但不能作为主模型/股价预测模块。** 要并入，仍需跨事件预注册验证（方向 ≥0.65–0.70、价格 corr ≥0.5、覆盖 ≥0.8）且不再事后编码。

---

## 7. 下一步

1. 用**第二个中国/海外事件**做真正的跨事件验证；不要继续在这一条上叠参数；
2. 把“第二波 salience/二次探底”的编码规则**事前化**（例如从公开新闻量/搜索量得到，而不是事后看股价）；
3. 成交量尖峰：加入真实注意力/新闻数据，而不是 salience 手工编码；
4. 价格：要预测方向就必须有订单流/空头/流动性；否则只做情绪/成交量代理；
5. NC/文武另做合成/案例。

---

## 8. 文件

- 代码/数据/参数：[`推演程序/c6_mini/`](../../../推演程序/c6_mini/)：`model_y2.py`、`calibrate_y2.py`、`run_case_y2.py`、`plot_case_y2.py`、`explore_y.py`、`params_y2_selected.json`、`params_y2_final.json`、`calibration_y2/`、`data/case_y_daily.csv`、`data/event_timeline_y2.csv`；
- 结果：`condition_summary.csv`、`ensemble_paths.csv`、`world_metrics.csv`、`run.json`、`figures/`；
- 真实映射：本地私密笔记（不进 git）。
