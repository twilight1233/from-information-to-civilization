# T1 基线：可复现性 + 生活史审计（2026-12-17）

> 版本：v0.6.1（C4.1）；种子 thursday；30 政体、初始 10 万、1000 年、start-year 3000、8 线程。
> 脚本/命令与运行环境见 `推演程序/实验日志.md` 与 `10-验证与证明计划.md`。

## 1. 重复性（同 seed 同参数跑两次）

`t1_rep_a` 与 `t1_rep_b`（各 8 世界 × 1000 年，featured=8，no-maps/no-life）：

```
2050abedff570ba251d064cdc1a45df82bd61fab66be1e6524c779527542c4d8  t1_rep_a/summary.csv
2050abedff570ba251d064cdc1a45df82bd61fab66be1e6524c779527542c4d8  t1_rep_b/summary.csv

2c28022f585f961daa2ea05d1aafde0d00d9b874089fa78aea78398cb9a7e908  t1_rep_a/world_000/stats.csv
2c28022f585f961daa2ea05d1aafde0d00d9b874089fa78aea78398cb9a7e908  t1_rep_b/world_000/stats.csv

4abcffff9450beb8c72bc9e02e3f8cc74f9134e6234484b0a60c6ef2f3df68f6  t1_rep_a/world_000/events.jsonl
4abcffff9450beb8c72bc9e02e3f8cc74f9134e6234484b0a60c6ef2f3df68f6  t1_rep_b/world_000/events.jsonl
```

**结论：summary / stats / events bitwise 一致；单线程/多线程（本次 8 线程 per world，8 worlds）无调度不确定性。**

## 2. 单世界审计（world_000；带 maps/life）

- 运行：4000 年（3000–4000）；初始 100,000 → 终局 344,214；累计出生 4,497,473；累计死亡 4,253,259；
- 采样：160 个完整人生；审计 **6/6 PASS，0 FAIL**：
  - 出生母亲年龄 15–45；死亡最大 114 岁；人口守恒 `100000+4497473−4253259=344214`；同一人只死一次；样本一生单调/角色一致/无死后生育；无 10 岁生娃/100 岁又生娃；
- 用时：19.8 s；8×1000 批量 27.3 s。
- 说明：SSH 里 `grep -c "✅ PASS"` 会因 emoji 编码返回 0；用 `grep -c "PASS"` = 6、`grep -c "FAIL"` = 0。

## 3. 备注

- 这是 **C4.1 的基线**；world_000：30→7 政体；135 战、39 吞并、16 分裂、0 统一；战争死 500,942、饥荒死 616,411、瘟疫死 30,762；科技 10。
- 重复性 PASS 只说明“确定性”；**不说明机制有效**。下一步：CRN（拆 RNG 流）→ 预注册 → 消融矩阵 → 多 seed/敏感性。


## 4. 可视化（不依赖 LLM 史官）

- 图：`figures/00_dashboard.png`、`01_overview.png`、`02_institutions.png`、`03_conflict_backslide.png`、`04_final_regimes.png`、`05_event_heatmap.png`、`06_language.png`、`07_final_civs.png`；
- 生成：`cd 推演程序 && python3 scripts/plot_world.py out/t1_audit/world_000 --out ../results/experiments/T1_baseline/figures`；
- 字段含义：`SCHEMA.md`；多世界对比：`results/experiments/C41_mature_8x1000y/figures/batch_overview.png`（`scripts/plot_batch.py`）。
