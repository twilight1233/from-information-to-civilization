# C6-mini：叙事市场沙盘（CASE-X 独立原型）

> 独立的 C6-opinion 原型；**不改 C1–C4.1 主模型**。第一例是**海外真实事件**的事件条件回测（`CASE-X`）；公开版去敏感化，真实映射只在本地私有笔记。
> 设计：[`12-C6-舆论斗争-去敏感化设计.md`](../../12-C6-舆论斗争-去敏感化设计.md)；预注册：[`PREREGISTRATION.md`](PREREGISTRATION.md)。
> **v1（预注册，46 天含前史）**：[`results/experiments/C6_mini_case/`](../../results/experiments/C6_mini_case/README.md)。
> **v2（按真实事件时长=19 个交易日；事后改进，非独立验证）**：[`ITERATION-v2.md`](ITERATION-v2.md)、[`results/experiments/C6_mini_case_v2/`](../../results/experiments/C6_mini_case_v2/README.md)。
> **CASE-Y（中国真实事件；25 个交易日；前/后两阶段诊断）**：[`results/experiments/C6_mini_case_y/`](../../results/experiments/C6_mini_case_y/README.md)。公开版 `CASE-Y`；真实映射在本地私密笔记。
> **CASE-Y v2（非线性优化；事后，非独立验证）**：[`results/experiments/C6_mini_case_y2/`](../../results/experiments/C6_mini_case_y2/README.md)；`model_y2.py` / `run_case_y2.py` / `explore_y.py`。
> **C6-opinion readout（civsim 只读层）**：[`results/experiments/C6_opinion_readout_C41/`](../../results/experiments/C6_opinion_readout_C41/README.md)；`civsim_c6.py` / `plot_c6_readout.py`；读 C4.1 stats/events，NC 分解 + 联盟 bloc；不改主模型。

## 这是什么

一个小型、确定性的**叙事—市场 ABM**：

- N 个异质零售 agent：attention / belief / camp identity / 买/卖概率；
- 事件输入：叙事冲击、平台算法放大、买入限制、慢速空头覆盖、物质估值；
- 输出：相对成交量、相对价格、收益、注意力/信念/认同、买/卖比例；
- 对照：FULL（完整）、MATERIAL（叙事/认同/媒体/动量消融）、BLIND（不告诉未来事件）、探索性消融与非线性 sweep。

**不是**：价格预测器、真实市场微结构模型、NC/文武验证（本案例没有国家—军事维度）、主模型 C6 实现。

## 文件

```
PREREGISTRATION.md      预注册（先写后跑；CASE-X；主/次终点与失败标准）
model.py                模型（numpy；独立；无常驻服务/LLM）
calibrate.py            随机搜索校准（仅训练窗 t=0..35）
params_selected.json    校准冻结参数
data/case_x_daily.csv   归一化数据（t=0..45；close_norm/volume_norm）
data/event_timeline.csv 事件与买入限制（E1–E9）
run_case.py             验证集成（256 世界 × 条件）
sweep.py                非线性 sweep（叙事 gain × algo；64 世界/格）
plot_case.py            图（英文标签，避免 CJK 字体问题）
calibration/            校准搜索原始结果
```

结果在 [`../../results/experiments/C6_mini_case/`](../../results/experiments/C6_mini_case/)：`condition_summary.csv`、`ensemble_paths.csv`、`world_metrics.csv`、`sweep.csv`、`train_metrics.json`、`run.json`、`figures/`。

### v2：19 天事件窗（事后改进）

- 真实事件窗 = **19 个交易日**；v2 只模拟 `e=0..18`，不模拟事件前 27 天。
- 新增：`model_v2.py`（饱和/疲劳 + 后段事件 + 空头覆盖/价格动量）、`run_case_v2.py`、`plot_case_v2.py`、`params_v2_final.json`、`data/case_x_event.csv`、`data/event_timeline_v2.csv`、`calibration_v2/`。
- 结果：[`../../results/experiments/C6_mini_case_v2/`](../../results/experiments/C6_mini_case_v2/README.md)；改动/声明：[`ITERATION-v2.md`](ITERATION-v2.md)。
- 摘要：全事件成交量 `RMSE_log10=0.148`（约 1.41x）、价格 `0.161`（约 1.45x）；验证窗成交量 1.32x、价格 1.47x；成交量/价格峰值日都对上；**但这是事后拟合，不是独立验证**。

```bash
# v2（在 c6_mini/ 下）
python3 calibrate_v2.py        # 仅早期 9 天；500 组 × 4 seed
python3 run_case_v2.py         # 19 天；256 世界；FULL/MATERIAL/BLIND
python3 plot_case_v2.py
```

### CASE-Y：中国真实事件（25 天；两阶段诊断）

- 公开脱敏：`CASE-Y`；上市饮料企业 A / 非上市饮料企业 B；事件窗 25 个交易日（`e=0..24`）；Stage 1 `e=0..12` 校准，Stage 2 `e=13..24` 留出预测；真实事件/公司/日期在私密笔记。
- 新增：`model_y.py`（有符号新闻、信任、阵营/国族认同、两阶段）、`calibrate_y.py`、`run_case_y.py`、`plot_case_y.py`、`params_y_selected.json`、`calibration_y/`、`data/case_y_daily.csv`、`data/event_timeline_y.csv`。
- 结果：[`../../results/experiments/C6_mini_case_y/`](../../results/experiments/C6_mini_case_y/README.md)。
- 摘要（v1，留出诊断）：Stage 1 成交量 `0.133`/corr 0.80、价格 `0.017`/corr 0.75；Stage 2 成交量 `0.135`/corr 0.31、价格 `0.027`/corr 0.20；**水平误差没变大，但后段方向/拐点/覆盖变差——远期动态问题**。
- **v2（非线性优化；事后）**：加入 salience/第二波事件、注意力饱和、信任损伤/hysteresis、power-law 成交量、sigmoid 交易；Stage 1 成交量 `0.123`/corr 0.87、价格 `0.008`/corr 0.81；Stage 2 成交量 `0.106`/corr 0.78、价格 `0.011`/corr 0.67；价格覆盖 100%；但 Stage 2 是事后调参，不是独立验证。

```bash
# CASE-Y（在 c6_mini/ 下）
python3 calibrate_y.py         # v1：仅 Stage 1；600 组 × 4 seed
python3 run_case_y.py          # v1：25 天；256 世界；FULL/MATERIAL/BLIND
python3 plot_case_y.py

# CASE-Y v2（非线性；事后）
python3 calibrate_y2.py        # 仅 Stage 1；600 组 × 4 seed（含 salience/damage）
python3 run_case_y2.py         # 25 天；256 世界
python3 explore_y.py           # 数据探索图
python3 plot_case_y2.py        # 模型图 + 非线性响应图

# C6-opinion readout（只读 civsim 输出；不改主模型）
python3 civsim_c6.py ../../out/batch8_C41_events_1000 --out ../../results/experiments/C6_opinion_readout_C41
python3 plot_c6_readout.py
```

## 复现

在 `推演程序/c6_mini/` 下：

```bash
# 依赖：Python 3.12 + numpy + matplotlib（本地已有；不调用 LLM/网络）
python3 calibrate.py          # 300 组随机搜索；训练窗；写 params_selected.json
python3 run_case.py           # FULL/MATERIAL/BLIND + 探索性消融；256 世界；写 results
python3 sweep.py              # 7×5×64 世界非线性 sweep
python3 plot_case.py          # 生成 figures
```

当前结果可复现：同 seed 的模型输出确定；集成 seed 为 1..256（sweep 1..64）；`run.json` 记录 data/params 的 SHA-256。

## 数据与去敏感化

- 公开数据：相对交易日 `t=0..45`，按 `t=0..26` 中位数归一化的 `close_norm` / `volume_norm`；事件只用 `E1–E9` 标签；
- 真实事件、日期、资产、来源、原始价格/成交量在本地私密笔记 `book-archive/notes/2026-12-18-C6-mini-真实事件映射-私密.md`，不进 git；
- 只用公开聚合日频数据；不抓取个人信息/社媒账号；不写真实公司/国家/人物/日期；
- 这是**事件条件回测**，不是盲预测；验证窗事件来自公开记录；详细边界见预注册 §8。

## 读法（重要）

- `FULL` 在预注册指标上通过（S1–S5），`MATERIAL` 与 `BLIND` 明显更差：**在这个 toy 里，叙事/事件输入对参与和价格有增量**；
- 但模型**过冲**（t=38 成交量 43.8x vs 实际 11.4x）、峰值晚 1 天、90% 区间覆盖仅 20%、后期衰减过快；**不是精确预测**；
- `NO_ALGO`、`NO_IDENTITY` 消融效应小；`NO_MOMENTUM` 明显变差；不能据此宣称“算法/认同无关”，只能说在本参数化/本案例里它们弱；
- 非线性 sweep：叙事 gain 从 0.25→0.75 时峰值成交量 3.4x→28.5x，随后饱和；算法放大在现有参数下影响小；详见结果报告。

## 下一步

- 修 attention 疲劳/饱和与限制后的再关注；做事件强度/参数敏感性；
- 真实社媒/平台数据（合规、聚合）另做；
- NC/文武需要另一个案例/合成实验（本案例不检验）；
- 结果若稳定，再考虑 Rust 化并并入主模型（仍遵守 T2/T3 后 C6 的纪律）。
