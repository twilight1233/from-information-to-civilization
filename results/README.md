# results · 精选实验证据（2026-12-16）

> 这里只放**可回查的精选结果**；完整原始输出在本地 `推演程序/out/`（不入库）。假设表与解读见 [`../04-实验与验证.md`](../04-实验与验证.md)。
> 运行环境：WSL2 Ubuntu，Rust release；安全档 8 线程（早期基线用了 20 线程，后来发现会导致适配器供电不足/电池补电，已改为 8–12 线程）。
> 规则版本：`long_5000` / `baseline20` = **v0.2.0**；`F_8x5000y` = **v0.2.1**；`E_8x3000y` = **v0.2.2**（每份 `run.json`/`summary.csv` 可对）。

---

## 1. `experiments/`

### `baseline20_5000y/` — v0.2.0 基线：20 世界 × 5000 年

- 无 F/E、无地图、无采样；种子 `经典力学与量子力学各自有各自的作用域`，30 初始政体、5000 初始人口。
- 20 世界 5 分 35 秒；8–12 线程安全档之前，用 20 线程跑的。
- 关键：官僚制终局人口 ≥90%：20/20；议事终局 <5%：20/20；通用语 20/20；0 统一 19/20；科技 8 级 20/20（首达中位 706 年）；最大政体出现 **16 个不同名字**（秦×3、曹×3）。
- 文件：`ensemble_report.md`、`summary.csv`。

### `F_8x5000y/` — v0.2.1 F 接线：8 世界 × 5000 年

- `skill/wealth/belief/loyalty/info_flow` 接入因果；8 线程，2m59s。
- 关键：结构保持（官僚制 8/8、科技 8 级 8/8、通用语 8/8、0 统一 8/8）；饥荒死亡占比中位 0.42→0.40；终局 wealth 均值中位 8.0。
- 文件：`ensemble_report.md`、`summary.csv`。

### `E_8x3000y/` — v0.2.2 E：8 世界 × 3000 年（quad=100）

- 无上限科技 + 教育 + 需求驱动随机发明 + 二次软成本（`600+500L+100L²`）；8 线程，2m13s。
- 关键：终局 tech_max 中位 **22.5**（20–24；8/8 >8）；教育中位 **85.7**；发明中位 **109 次**；终局人口中位 **74.3 万**；**饥荒死亡占比中位 0.58**（基线 0.42）；结构保持（官僚制 8/8、通用语 8/8、议事 <5% 8/8、0 统一 8/8）。
- **注意 horizon 是 3000 年**，不是 5000 年；跨 horizon 只比结构/方向。
- 文件：`ensemble_report.md`、`summary.csv`、`run.json`。

### `C_8x3000y/` 与 `Coff_8x3000y/` — v0.3.0 C 开/关（新种子）

- 种子 `沉默的星期四在夜里吃掉了柜子`；C 开/关各 8 世界 × 3000 年；8 线程；132.9s / 130.7s。
- C 开：代议制人口占比中位 **0.998**（8/8 ≥90%）；官僚制 0；participation/constraints 中位 73.9/75.9；终局人口 815,642；tech 22.5；饥荒占比 0.608；教育 72.96。
- C 关：官僚制人口占比中位 **0.996**（8/8 ≥90%）；代议制 0；participation/constraints 20.8/14.7；终局人口 719,879；tech 21.5；饥荒占比 0.513；教育 83.74。
- 注意：C1 是机制存在性测试（教育/信息→参与直接耦合），**非严格 CRN**，且新种子不能与旧 physics 批次直接比；见 `04` §8 与实验日志。
- 文件：`ensemble_report.md`、`summary.csv`、`run.json`。

### `C2_8x3000y/` 与 `C1only_8x3000y/` — v0.4.0 C2 倒车/再民主化 vs C1 单向

- 8 世界 × 3000 年；8 线程；C2 批次约 2 分钟级（SSH 超时但结果完整）；C1-only 124.3s。
- C2：倒车总数中位 **5（3–10）**；再民主化中位 **5.5（3–10）**；终局仍 8/8 代议制（99.8% 人口）；part/cons 78.75/80.5；教育 82.13；终局人口 769,592；tech 22。
- C1-only：倒车/再民主化 0；part/cons 81.2/83.35；教育 85.07；终局人口 769,592；tech 22；终局 8/8 代议。
- 读法：C2 让倒车发生，但 C1 恢复机制仍把世界拉回代议；尚未产生“长期威权/回不来”；见 `04` §9。
- 文件：`ensemble_report.md`、`summary.csv`、`run.json`。

### `C3_mature_8x1000y/`、`C1only_mature_8x1000y/`、`Coff_mature_8x1000y/` — v0.5.0 C3 成熟起点

- 公元 3000 年起、初始 10 万、1000 年、8 世界、8 线程；每批约 27 s；种子 thursday。
- C3：代议 91.9%/非代议 8.1%；成功倒车中位 1.5、失败 5、复辟 1；3/8 世界倒车后未回；类型：寡头 9/强人 4/神权 3/封建 0。
- C1-only：代议 98.2%；C 关：代议 73.1%/官僚 25.7%。
- 详见 `04` §10；寡头制/封建化终局 0 需 C3.1 调。

### `C4_mature_8x1000y/`、`C4_nonavy_8x1000y/`、`C4_noidentity_8x1000y/` — v0.6.0 C4 海军/国家民族意识/结盟/分裂

- 公元 3000 年起、初始 10 万、1000 年、8 世界；约 27 s/批。
- 全开：代议 82.0%/官僚 16.3%；navy 36.75、NC 56.1；结盟 144（120 次关系<40，相似度中位 0.80）；成功倒车 23（寡头10/神权6/强人5/封建2）；分裂 15/世界。
- 关海军：代议 81.4%/官僚 17.0%，分裂 13.5；关国族意识：代议 98.5%/官僚 0.8%（**非干净 CRN**，高相似度结盟改变主 RNG 调用流，只能描述）。
- 详见 `04` §11；仍无独立自然资源/地震洪水等灾害系统。

### `C6_mini_case/` — C6-mini 第一例（CASE-X 脱敏真实事件回测）

- **独立 Python 原型，不改 C1–C4.1 主模型**；海外真实事件的相对交易日/归一化数据；公开版 `CASE-X`、`E1–E9`，真实映射在本地私密笔记（不进 git）。
- 预注册：`推演程序/c6_mini/PREREGISTRATION.md`；代码：`推演程序/c6_mini/`；结果报告：[`experiments/C6_mini_case/README.md`](experiments/C6_mini_case/README.md)。
- 主验证：6 条件 × 256 世界（N=2000）；非线性 sweep：7×5×64 世界（N=1200）；校准：300 组 × 4 seed（仅训练窗）。
- 摘要：FULL 通过预注册 S1–S5（相对 MATERIAL/BLIND 更好）；但峰值过冲、峰值晚 1 天、90% 区间覆盖仅 20%、后段再反弹未抓住；**不是精确预测**；只测叙事/媒体/商业/平台，**NC/文武未测**。
- 文件：`condition_summary.csv`、`ensemble_paths.csv`、`world_metrics.csv`、`sweep.csv`、`train_metrics.json`、`run.json`、`figures/`。

### `C6_mini_case_v2/` — CASE-X v2（19 天事件窗；事后改进，非独立验证）

- 按“真实事件持续 19 个交易日”只模拟事件窗 `e=0..18`；加入后段事件、注意力/动量饱和、空头覆盖/价格动量。
- 全事件：成交量 `RMSE_log10=0.148`（约 1.41x，MAPE 29.7%）、价格 `0.161`（约 1.45x，MAPE 37.6%）；成交量和价格峰值日都对齐；对比 MATERIAL/BLIND 明显更好。
- **但**：v2 是事后改进、非独立验证；90% 覆盖 36.8–40%；价格早段偏高、e13 反弹偏弱、后段偏高；不能替代 v1 预注册结论。
- 文件：`condition_summary.csv`、`ensemble_paths.csv`、`world_metrics.csv`、`run.json`、`figures/`；说明：[`experiments/C6_mini_case_v2/README.md`](experiments/C6_mini_case_v2/README.md)、`推演程序/c6_mini/ITERATION-v2.md`。

### `C6_mini_case_y/` — CASE-Y（中国真实事件；25 个交易日；前/后两阶段诊断）

- 公开脱敏 `CASE-Y`；真实事件/公司/日期在本地私密笔记；模型 `model_y.py`（有符号新闻、信任、阵营/国族认同、两阶段）。
- Stage 1 `e=0..12` 校准；Stage 2 `e=13..24` 留出；**25 天=真实事件持续时长**；初始值=事件前最后收盘/中位成交量（归一化 1.0）。
- 结果：Stage 1 成交量 1.36x/corr 0.80、价格 1.04x/corr 0.75；Stage 2 成交量 1.36x/corr 0.31、价格 1.06x/corr 0.20；价格覆盖 92%→50%。
- 诊断：**水平误差没变大；后段方向/拐点/二次波错**（漏 e19 二次探底、e13/e14/e22/e24 二次量峰，提前修复）——远期动态问题，不是近期水平问题。
- 文件：`condition_summary.csv`、`ensemble_paths.csv`、`world_metrics.csv`、`run.json`、`figures/`；报告：[`experiments/C6_mini_case_y/README.md`](experiments/C6_mini_case_y/README.md)。

### `C6_mini_case_y2/` — CASE-Y v2（非线性优化；事后，非独立验证）

- 加入 salience/第二波事件、注意力饱和、信任损伤/hysteresis、power-law 成交量、sigmoid 交易；见 `model_y2.py`、`explore_y.py`、`plot_case_y2.py`。
- Stage 1 校准，Stage 2 事后优化（不是留出）；Stage 2 成交量 1.28x/corr 0.78、价格 1.03x/corr 0.67；价格覆盖 100%、成交量覆盖 50%；日方向 0.67；仍不并入主模型。
- 报告：[`experiments/C6_mini_case_y2/README.md`](experiments/C6_mini_case_y2/README.md)。

### `C6_opinion_readout_C41/` — C6-opinion readout（NC 分解 + 联盟 bloc；只读）

- 读 C4.1 `stats.csv`/`events.jsonl`；不改主模型、不反馈；8 worlds × 1001 years。
- NC：`NC_existing` 45→56.5、`civic_identity_spont`（自下而上代理）49.9→73.9、`regime_loyalty` 约 55；提示 C4 NC 更贴政权忠诚，但 proxy 未验证。
- 联盟：bloc 数 0→4.5（3500）→1（4000）；最大 bloc 份额 0→30%；联盟活跃 0→7.5→1；`high_sim_share=1.0` 是阈值/样本效应。
- 只是观测；**bloc 反馈/内生 camp** 仍未实现；6000y 未跑。
- 报告：[`experiments/C6_opinion_readout_C41/README.md`](experiments/C6_opinion_readout_C41/README.md)。

### 软成本校准（未单独放目录，记录在 `04`/实验日志）

- `quad=0`：5000 年 tech 77、pop 1,000,000、3000 年后饥荒 0；失控。
- `quad=40`：5000 年 tech 40、pop 987k、饥荒死亡 38.5M（58%）；偏猛。
- `quad=100`：1500 年 tech 12、pop 420k、教育 82.2；3000 年 pilot tech 22.5；作为默认。

---

## 2. `long_5000/` — 一条 5000 年长跑（v0.2.0，单条时间线）

> **这是一条时间线，不是结构规律。** 20 世界基线里秦只赢 3 次；请把它当案例/叙事，而不是“历史必然”。

- `chronicle.md`：五千年编年史（秦帝国 + 五岛小邦；259 战 / 48 吞并 / 24 分裂 / 0 统一；47 种语言灭绝；秦语通用语）。
- `life_stories.md`：10 个完整人生（神童、圣童、幼主、七胎母亲、跨语言者）。
- `anomaly_report.md`：全量出生/死亡审计 + 160 样本，6/6 PASS。
- `summary.csv`、`preview/y800.png`、`preview/y5000.png`。
- 完整逐年数据/事件/71 张地图在本地 `推演程序/out/long_5000/`（不入库）。
- 关键结论：单一主导政体（秦 99% 人口/7,387 格）+ 五岛残存；**0 统一**是地理/无海军规则边界，不是“统一不可能”（基线有 1/20 世界统一）。

---

## 3. 复现命令（示例）

```sh
cd ../推演程序
cargo build --release
# 基线（8 线程安全档；若只是看结构，8 世界 × 3000 年约 2–3 分钟）
./target/release/civsim --seed "经典力学与量子力学各自有各自的作用域" \
  --civs 30 --pop 5000 --years 3000 --worlds 8 --threads 8 \
  --featured 0 --no-maps --no-life --out out/repro
# 打开 E 的随机发明；关掉用 --no-invention；调概率用 --invention-rate
```

> 随机流、CRN、域隔离尚未完全实现；同版本同种子可复现，但 F/E 的严格归因需等 `04` 的下一轮实验。不要用 20 线程满载长跑（会电池补电/掉电）。

---

## 4. 读结果时的四条规矩

1. **先看 horizon 与版本**：v0.2.0/0.2.1/0.2.2、3000/5000 年、线程数；跨 horizon 不比绝对数。
2. **先看结构、再看身份**：官僚制/通用语/语言灭绝/0 统一是结构；秦/曹/薛谁赢是偶然。
3. **pilot ≠ 已证明**：F/E 各 8 世界；严格 CRN/消融/多种子对照在下一轮。
4. **允许反例**：E 的饥荒占比上升（0.42→0.58）是“技术提高承载力→人口压力”的模型预测候选；不要因为不好看就删掉。
