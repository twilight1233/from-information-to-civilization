//! Rule knobs and per-civilization overrides (JSON config).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    /// Annual birth probability per fertile woman (before drive/food modifiers).
    pub birth_rate: f64,
    /// Base annual adult migration probability.
    pub migration_rate: f64,
    /// Multiplier on all research points.
    pub tech_rate: f64,
    /// Per eligible pair-year probability of declaring war.
    pub war_rate: f64,
    /// Per friendly pair-year probability of forming an alliance.
    pub alliance_rate: f64,
    /// Per civ-year probability scale of fission.
    pub fission_rate: f64,
    /// Multiplier on random event probabilities.
    pub event_rate: f64,
    /// Climate harvest noise amplitude.
    pub climate_amp: f64,
    /// C4: 海军存量（由沿海人口/航海技术/财富/信息维护；不维护衰减）
    pub navy: bool,
    /// C4: 国家民族意识存量（由个体忠诚/信仰/技能/信息/教育/语言统一维护；不维护衰减）
    pub identity: bool,
    /// C4.1: 微型政体收编/保护国（pop<120 或 cells<=3，强邻可达且无盟友保护）
    pub absorption: bool,
    /// Standard deviation of individual trait noise around parent+culture mean.
    pub person_sigma: f64,
    /// How strongly crowding suppresses births (0..1).
    pub crowding_effect: f64,
    /// Base people-equivalent carrying capacity per cell at fertility=255.
    pub cell_cap_base: f64,
    /// Food produced per worker-unit per year (before caps/tech).
    pub worker_output: f64,
    /// Hard safety cap on population per world.
    pub max_pop: u32,
    /// Render a map every N years (0 = only event years and final).
    pub map_every: u16,
    /// Upper bound on rendered maps per featured world.
    pub max_maps: usize,
    /// Base research points for a tech level-up.
    pub tech_cost_base: f64,
    /// Additional research cost per existing level.
    pub tech_cost_step: f64,
    /// E: quadratic soft cost per level (no hard cap, but higher levels get harder).
    pub tech_cost_quad: f64,
    /// Start year offset (for display only; default 0 = 原始社会).
    pub start_year: u16,
    /// 是否启用语言巴别塔层（原始语→方言、互懂度、翻译/通用语、语言灭绝）。
    pub language: bool,
    /// 每语言每年每个词位的漂移概率。
    pub lang_drift: f64,
    /// 接触对之间每年借词的概率。
    pub lang_borrow: f64,
    /// 非主体语言人口向主体语言切换的基础概率。
    pub lang_shift: f64,
    /// E：是否启用随机发明事件（需求驱动的随机突破；不封顶科技仍会累积研究）
    pub invention: bool,
    /// E：每个政体每年发明事件的基础概率（再乘教育/好奇/人口/事件倍率）
    pub invention_rate: f64,
    /// C：是否启用参与/约束（participation/constraints）与危机让步；默认开启
    pub participation: bool,
    /// C2：是否启用精英反扑/强人政变（backlash）与再民主化；默认开启
    pub backslide: bool,
}

impl Default for Rules {
    fn default() -> Self {
        Rules {
            birth_rate: 0.18,
            migration_rate: 0.012,
            tech_rate: 1.35,
            war_rate: 0.0022,
            alliance_rate: 0.0025,
            fission_rate: 0.0025,
            event_rate: 1.0,
            climate_amp: 0.10,
            navy: true,
            identity: true,
            absorption: true,
            person_sigma: 14.0,
            crowding_effect: 0.65,
            cell_cap_base: 30.0,
            worker_output: 2.0,
            max_pop: 1_000_000,
            map_every: 100,
            max_maps: 30,
            tech_cost_base: 600.0,
            tech_cost_step: 500.0,
            tech_cost_quad: 100.0,
            start_year: 0,
            language: true,
            lang_drift: 0.0018,
            lang_borrow: 0.04,
            lang_shift: 0.0025,
            invention: true,
            invention_rate: 0.008,
            participation: true,
            backslide: true,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct CustomCiv {
    /// Replaces the i-th generated civilization (in generation order).
    pub index: Option<usize>,
    pub name: Option<String>,
    /// Archetype key, e.g. "theocratic", "martial", "agrarian", ...
    pub archetype: Option<String>,
    /// Trait overrides, keyed by: risk, hoard, self, in_group, xeno, purity,
    /// territory, fertility, curiosity, religiosity, zeal, memory.
    pub traits: Option<HashMap<String, f64>>,
    pub trend: Option<HashMap<String, f64>>,
    pub stability: Option<f64>,
    pub sigma: Option<f64>,
    pub creed: Option<String>,
    /// Optional forced capital location.
    pub x: Option<u8>,
    pub y: Option<u8>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(default)]
pub struct ConfigFile {
    pub rules: Rules,
    pub custom_civs: Vec<CustomCiv>,
}

pub fn load_config(path: &str) -> Result<ConfigFile, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("read config {path}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("parse config {path}: {e}"))
}
