# 文献与理论借镜：文明、政治与复杂系统

> 我们不再写书；这份文档是**建模依据的文献部分**：其他学者怎么看文明/政治/制度，我们借什么、改什么、还欠什么。
> 原则：**不要重新发明轮子，也不要把“借来的洞见”包装成自己的原创**；引用前必须读原文；未读的标 `[待读]`，不要把搜索摘要当读过。
> 现有模拟项目/竞品/替代方案不在本文（本文是学者文献），见 [`MARKET.md`](MARKET.md)；用户需求见 [`NEEDS.md`](NEEDS.md)。
> **验证/校准的方法论借镜**（POM、ODD/TRACE、事件研究、history matching、预测评分、长时段结构验证）见 [`VALIDATION_METHODS.md`](VALIDATION_METHODS.md)。

## 1. 一句话

civsim 的机制不是凭空来的：**合法性/官僚（Weber）、战争与国家形成（Tilly）、制度与路径依赖（North）、参与/竞争（Dahl）、包容/汲取制度（Acemoglu & Robinson）、民主倒退（Levitsky & Ziblatt / Bermeo）、精英周期（Turchin）、集体行动（Olson）、权力基础（Mann）、国家可读性（Scott）、多中心治理（Ostrom）、复杂化与崩溃（Tainter）、信息与秩序（Hidalgo）、想象共同体（Anderson）、联盟与威胁（Kant/Walt）、ABM 方法论（Epstein/Cederman）**——这些构成了模型的“理论脚手架”；我们做的只是把它们压缩成可跑的函数，并允许它们互相冲突/回摆。

## 2. 核心借镜表（政治/文明）

| 学者/传统 | 核心看法 | 我们借什么 | 对应模型机制 | 我们不同意/待证 |
|---|---|---|---|---|
| **Max Weber** | 合法支配（传统/卡里斯玛/法理）；官僚制；国家=垄断暴力的共同体 | 合法性、官僚制、支配类型 | `legitimacy`、`regime`、`tech_admin`、`centralization` | 合法性≠只有信念；我们加入物质/强制/信息；神权/卡里斯玛未细分 |
| **Charles Tilly** | 战争制造国家；强制与资本的组合 | 战争→财政/行政/集权；国家形成 | `war`、`annex`、`navy`、`centralization`、`admin` | 欧洲路径不普适；我们的“0 统一”是机制缺口还是规律？ |
| **Douglass North** | 制度、路径依赖、交易成本 | 制度资本、锁定、路径依赖 | `IC`、`constraints`、`hysteresis`、`backslides` | 功能主义风险；制度如何“死亡”需更细 |
| **Robert Dahl** | 多元政体：竞争/包容；参与和异议 | 参与/约束、竞争 | `participation`、`constraints`、`代议/议事` | 程序民主≠合法性来源；神权/寡头可与高参与共存（拆轴） |
| **Acemoglu & Robinson** | 包容/汲取制度；狭窄走廊 | 精英俘获、不平等、制度租金 | `elite_share`、`inequality`、`IC`、`寡头` | 宏观历史叙事难证伪；我们用 ABM 也只给条件性 |
| **Levitsky & Ziblatt / Bermeo** | 民主倒退是渐进/精英/危机驱动的；形式制度可被掏空 | 倒车类型、危机授权、门阀化 | C2/C3 倒车、成功/失败、门阀、强人、神权 | 现代民主语境；模型抽象为数值，不做现实预测 |
| **Peter Turchin** | 精英过度生产、周期、cliodynamics | 精英/不平等→不稳定；周期与校准 | `elite_share`、`inequality`、`stability`、`fission` | 周期是否真实/可测；我们只做多世界分布 |
| **Mancur Olson** | 集体行动、分利联盟、 stationary bandit | 精英租金、公共品、国家自主性 | `elite_share`、`legitimacy`、`IC` | 公共品/税收未细建模 |
| **Michael Mann** | 专制权力/基础权力（infrastructural） | 集权 vs 行政渗透 | `centralization`、`info_flow`、`admin` | 两种权力未完全分离 |
| **James C. Scott** | 国家可读性/简化、high modernism、抵抗 | 户籍/文字/官僚、边缘反抗 | `admin`、`info_flow`、`fission`、语言 | 我们偏国家视角；边缘/逃逸未充分 |
| **Elinor Ostrom** | 多中心治理、公共池塘资源 | 约束/分权、地方自治 | `constraints`、`fission`、`participation` | 未建“公地”资源系统 |
| **Joseph Tainter** | 复杂化边际收益递减→崩溃 | 维护成本、IC 折旧、崩溃 | `IC`、`maintenance/decay`、`fission` | 崩溃多因/缓慢；我们只做分裂/倒车，不做文明灭亡 |
| **Robert Carneiro** | 地理限制（circumscription）→国家起源 | 地理/收编/边界 | `coastal_share`、吸收、初期地理（待加） | 地理变量弱；资源/灾害未做 |
| **Benedict Anderson / Ernest Gellner / Hobsbawm** | 民族是“想象的共同体”/被发明；不是血统本质 | 国族意识是可维护的公民认同；语言/教育/叙事 | `NC`、`lang_frac`、`lang_comm`、`education`、`info_flow` | 不做“民族国家”本质论；NC≠民族；强制同化的合法性代价未细 |
| **Kant / Kenneth Walt** | 民主和平/均势/威胁平衡 | 相似度→结盟；安全利益可压过制度相似 | `similarity`、`alliance`、`relation` | 我们相似度只给 regime 0.20；联盟/阵营未真正建模 |
| **Francis Fukuyama / Samuel Huntington** | 政治秩序/制度衰败/制度化 | 制度资本、政治衰败、倒车 | `IC`、`backslides`、`restorations` | 保守/目的论风险；我们只做条件性 |
| **Polybius** | 政体循环（anacyclosis） | 周期/回摆的古典直觉 | C2/C3 倒车/复辟 | 不预设固定循环；允许不回来/分岔 |
| **Bueno de Mesquita** | 选择人理论（selectorate） | 精英/支持者联盟、公共品 vs 私利 | `elite_share`、`participation`、`inequality` | 未建“支持者集合”；仅用均值代理 |
| **Skocpol / Linz** | 国家自主性/革命；威权类型 | 危机/革命；政体类型 | 倒车/危机/神权/官僚 | 类型学被我们压成数值标签 |

## 3. 信息/复杂系统/方法

| 学者/传统 | 核心看法 | 我们借什么 | 对应 |
|---|---|---|---|
| **Claude Shannon** | 信息=不确定性减少；通信熵 | 元节点 P1；状态压缩/预测误差 | `info_flow`、信息科技、统计 |
| **Luciano Floridi** | 信息哲学：语义/伦理/本体 | 语法→语义的桥；信息作为第一哲学 | P1/H1；**语义桥未证** |
| **César Hidalgo** | 信息=物理秩序；经济复杂度；personbyte/网络/信任/制度 | 信息增长受物理/网络/制度约束；技术/复杂度 | `tech`、`education`、`network`（弱）、`info`；**与我们的“不确定性减少”定义不同** |
| **Dan Sperber / Boyd & Richerson / Henrich** | 文化演化、表征传播、共享意向 | 共享子树/叙事传播/文化吸引子 | `culture`、`mean_drives`、`belief`、`narrative`（弱） |
| **Epstein & Axtell / Cederman / Page** | 生成社会科学/ABM/复杂系统 | 多主体、涌现、验证、敏感性 | 整个 civsim；**目前缺 CRN/多 seed/校准** |
| **Ian Morris / Geoffrey West** | 能量/尺度/文明兴衰 | 承载力/规模/技术 | `tech_agri`、`food`、人口；**资源/能量未建** |
| **Paul Kennedy** | 帝国过度扩张 | 战争/财政/帝国负担 | `war`、`stability`；**财政未建** |
| **许田波 / 赵鼎新 / 阎步克** | 战争与国家形成（中国/欧洲比较）、历史社会学、官僚制 | 统一/战争/官僚帝国/默认路径 | `war/annex`、`admin/官僚`、`0 统一`；**需读原文校准** |
| **费孝通**（《乡土中国》等） | 差序格局、管理跨度、治理单元（作者自己的阅读线索） | 管理跨度/治理单元/被看见/尊严 | `hierarchy`、`info_flow`、`participation`、`NC`；**作者原意非模型参数** |

## 4. 这些观点如何变成可检验假设（借镜，不是背书）

- **H-L1（Weber）**：合法性高 + 行政/信息能力高 → 官僚制更稳；合法性崩 + 强制弱 → 倒车/分裂。
- **H-L2（Tilly）**：战争频率/强度↑ → 集权/行政/海军↑，但财政/合法性成本↑；过度扩张→倒车。
- **H-L3（North）**：IC/约束↑ → 路径依赖与复辟慢；IC 折旧 → 倒车后难回。
- **H-L4（Dahl/Levitsky）**：参与/约束↑ → 代议概率↑；但精英/不平等↑ + 危机 → 倒车成功↑。
- **H-L5（Turchin/Olson）**：精英占比/不平等↑ → 不稳定/分裂/倒车↑；精英固化→回不来。
- **H-L6（Scott/Mann）**：信息/行政能力↑ → 国家可读性↑（稳定/集权）；边缘/多语→分裂/巴别塔成本。
- **H-L7（Hidalgo/Shannon）**：信息流量/教育↑ → 技术/复杂度↑；语义/意义桥仍是未证假设。
- **H-L8（Anderson/Gellner）**：NC 是教育/信息/语言统一/合法性/低不平等维护的存量；强制同化→合法性代价，不是免费。
- **H-L9（Kant/Walt）**：相似度↑ → 结盟↑；安全威胁可压过制度相似；阵营需 `camp/ideology`（C6 待做）。
- **H-L10（Tainter/Carneiro）**：维护成本/地理约束 → 分裂/收编；资源/灾害 C5 待做。

> 这些假设必须在 `10-验证与证明计划.md` 的 CRN/消融/多 seed 中检验；不要把“借了谁”当“证明了”。

## 5. 必须优先读/核（不要凭摘要引用）

1. Weber, *Economy and Society*（合法性/官僚制）
2. Tilly, *Coercion, Capital, and European States*
3. North, *Institutions, Institutional Change and Economic Performance*
4. Dahl, *Polyarchy*
5. Acemoglu & Robinson, *Why Nations Fail* / *The Narrow Corridor*
6. Levitsky & Ziblatt, *How Democracies Die*；Bermeo, “On Democratic Backsliding”
7. Turchin, *War and Peace and War* / *Ages of Discord*
8. Scott, *Seeing Like a State*；*Against the Grain*
9. Tainter, *The Collapse of Complex Societies*
10. Hidalgo, *Why Information Grows*
11. Anderson, *Imagined Communities*；Gellner, *Nations and Nationalism*
12. Epstein & Axtell, *Growing Artificial Societies*；Cederman, *Emergent Actors in World Politics*
13. 许田波《战争与国家形成》；赵鼎新《社会与政治运动讲义》/历史社会学；阎步克《波峰与波谷》
14. Floridi, *The Philosophy of Information*；Sperber, *Explaining Culture*

## 6. 我们与他们的差异（低调版）

- 不是提出新“文明理论”；是把多项机制**显式压缩为函数**，让它们互相作用/回摆，并做**多世界/反事实/消融**；
- 不是预测真实历史；是**机制沙盘/可证伪测试台**；
- 差异点必须用实验/反例/盲测来支撑，不能只说“我们更综合”。

## 7. 待办（文献）

- [ ] 把上表每条写成 3–5 行“借/批/如何检验”的阅读卡片；
- [ ] 至少精读 6 本，修正本表与 `10` 的假设；
- [ ] 检查“文明/政治”非西方/中国文献的取样偏差；
- [ ] 所有引用核对页码/版本；未读标 `[待读]`。


---

## 8. 叙事、意识形态与传播（C6 借镜）

| 学者/传统 | 核心看法 | 借什么 | 对应 C6 候选 |
|---|---|---|---|
| **Peter Berger & Thomas Luckmann** | 现实的社会建构；制度化/合法化 | 叙事如何把制度变成“理所当然” | ideology_strength、legitimacy、contestability |
| **Jürgen Habermas** | 公共领域、交往理性、合法性危机 | 公共讨论/审议质量；系统对生活世界的殖民 | info_quality、deliberation、trust、public_sphere |
| **Pierre Bourdieu** | 符号权力、惯习、资本 | 精英用符号/教育/分类合法化统治 | symbolic_power、education、elite_capture |
| **Michel Foucault** | 话语/知识/权力；规训 | 话语如何定义“正常/异常” | narrative_capture、discipline、info_quality |
| **Benedict Anderson / Gellner / Hobsbawm** | 想象/被发明的共同体 | 国族叙事是建构的、可维护的 | NC、ideology_type（国族）、education/info |
| **Shoshana Zuboff** | 监控资本主义、工具主义权力 | 平台以行为数据/注意力为资源 | media_algorithm、engagement_weight、trust |
| **Zeynep Tufekci** | 算法、注意力、社会运动 | 算法放大情绪/极端；运动组织 | media_algorithm、emotion_bias、mobilization |
| **Cass Sunstein / Eli Pariser** | 信息茧房/回音室、极化 | 信息选择→阵营化/撕裂 | narrative_capture、trust、polarization |
| **Max Weber** | 合法性/支配；卡里斯玛 | 叙事/领袖合法性 | ideology_strength、leadership_narrative、coercion |
| **Erving Goffman / 印象管理** | 框架/表演 | 公共叙事的框架竞争 | framing、label_polarization |

> 这些是 C6 的借镜，不是 C6 已实现；不要用它们给现实政治/公司/个人贴标签。
