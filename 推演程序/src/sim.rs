//! Core simulation: world state, person steps, civilizations, diplomacy, events, snapshots.

use crate::civ::*;
use crate::life::{LifeData, LifeSampler};
use crate::config::{CustomCiv, Rules};
use crate::person::*;
use crate::rng::Rng;
use crate::seed::{derive, master_seed, SeedMode};
use crate::world::*;
use serde::Serialize;
use std::collections::HashMap;

pub const MAX_CIVS: usize = 96;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameStyle {
    Shiji,
    World,
}

impl NameStyle {
    pub fn key(self) -> &'static str {
        match self {
            NameStyle::Shiji => "shiji",
            NameStyle::World => "world",
        }
    }
}

const SHIJI_NAMES: &[&str] = &[
    "秦", "楚", "齐", "晋", "宋", "鲁", "卫", "郑", "吴", "越", "燕", "赵", "魏", "韩", "中山",
    "陈", "蔡", "曹", "滕", "薛", "莒", "邾", "许", "虞", "纪", "杞", "邹", "谭", "徐", "舒",
    "巢", "庸", "夔", "巴", "蜀", "苴", "邢", "霍", "芮", "梁", "申", "息", "邓", "随", "唐",
    "黄", "江", "弦", "道", "柏", "州", "蓼", "六", "英", "钟离", "戴", "萧", "沈", "胡",
    "顿", "项", "权", "罗", "赖", "厉", "武", "轸", "绞", "贰", "郧", "房", "均", "谷", "鄀",
    "应", "毛", "毕", "原", "温", "贾", "滑", "缯", "邰", "邠", "岐", "丰", "镐", "洛", "殷",
    "亳", "莘", "有仍", "有虞", "有穷", "寒", "过", "戈", "豕韦", "昆吾", "顾", "葛", "黎", "潞",
];

const WORLD_NAMES: &[&str] = &[
    "罗马", "迦太基", "雅典", "斯巴达", "科林斯", "底比斯", "叙拉古", "马其顿", "波斯", "米底",
    "吕底亚", "巴比伦", "亚述", "赫梯", "埃及", "腓尼基", "推罗", "西顿", "犹太", "以色列",
    "大马士革", "帕尔米拉", "纳巴泰", "萨珊", "拜占庭", "哥特", "汪达尔", "法兰克", "伦巴第",
    "阿瓦尔", "保加尔", "可萨", "基辅", "诺夫哥罗德", "波兰", "波希米亚", "匈牙利", "克罗地亚",
    "塞尔维亚", "保加利亚", "瓦拉几亚", "那不勒斯", "威尼斯", "热那亚", "米兰", "佛罗伦萨",
    "比萨", "西西里", "阿拉贡", "卡斯蒂利亚", "葡萄牙", "纳瓦拉", "英格兰", "苏格兰", "爱尔兰",
    "丹麦", "瑞典", "挪威", "立陶宛", "条顿", "利沃尼亚", "库曼", "钦察", "花剌子模", "塞尔柱",
    "阿拔斯", "法蒂玛", "马穆鲁克", "奥斯曼", "伊儿汗", "帖木儿", "阿克苏姆", "努比亚", "库施",
    "迦纳", "马里", "桑海", "贝宁", "刚果", "津巴布韦", "高棉", "占婆", "扶南", "真腊", "骠国",
    "蒲甘", "室利佛逝", "满者伯夷", "朱罗", "哲罗", "潘地亚", "笈多", "孔雀", "贵霜", "突厥",
    "回鹘", "吐蕃", "南诏", "高句丽", "百济", "新罗", "邪马台", "扶余", "三韩", "玛雅",
    "特奥蒂瓦坎", "萨波特克", "米斯特克", "托尔特克", "阿兹特克", "印加", "奇穆", "莫切",
    "纳斯卡", "蒂瓦纳库", "瓦里",
];

fn name_pool(style: NameStyle) -> &'static [&'static str] {
    match style {
        NameStyle::Shiji => SHIJI_NAMES,
        NameStyle::World => WORLD_NAMES,
    }
}

#[derive(Clone, Debug)]
pub struct RunParams {
    pub worlds: u32,
    pub years: u16,
    pub width: usize,
    pub height: usize,
    /// 0 = seed picks 16..=40
    pub civs: usize,
    pub pop: u32,
    pub rules: Rules,
    pub custom_civs: Vec<CustomCiv>,
    pub seed_mode: SeedMode,
    pub featured: usize,
    pub make_maps: bool,
    pub name_style: NameStyle,
    pub make_life: bool,
    pub life_every: u64,
    pub life_max: usize,
}

/// 一种语言：128 位“词库签名”（64 个词位 ×2），汉明距离 → 互懂度。
#[derive(Clone, Serialize, Debug)]
pub struct Lang {
    pub id: u8,
    pub name: String,
    pub family: u8,
    pub sig: [u64; 2],
    pub parent: Option<u8>,
    pub born_year: u16,
    pub alive: bool,
    pub speakers: u32,
}

pub fn sig_sim(a: &[u64; 2], b: &[u64; 2]) -> f32 {
    let d = (a[0] ^ b[0]).count_ones() + (a[1] ^ b[1]).count_ones();
    1.0 - d as f32 / 128.0
}

pub fn flip_bit(sig: &mut [u64; 2], bit: usize) {
    let bit = bit % 128;
    sig[bit / 64] ^= 1u64 << (bit % 64);
}

fn hash01_id(id: u32, year: u16, salt: u64) -> f64 {
    let mut z = (id as u64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (year as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ salt;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / 9_007_199_254_740_992.0
}

#[derive(Clone, Serialize, Debug)]
pub struct Event {
    pub year: u16,
    pub kind: &'static str,
    pub severity: u8,
    pub geo: bool,
    pub a: Option<u16>,
    pub b: Option<u16>,
    pub x: Option<u8>,
    pub y: Option<u8>,
    pub text: String,
}

#[allow(clippy::too_many_arguments)]
fn ev(
    year: u16,
    kind: &'static str,
    severity: u8,
    geo: bool,
    a: Option<u16>,
    b: Option<u16>,
    x: Option<u8>,
    y: Option<u8>,
    text: String,
) -> Event {
    Event {
        year,
        kind,
        severity,
        geo,
        a,
        b,
        x,
        y,
        text,
    }
}

#[derive(Clone, Serialize, Debug, Default)]
pub struct YearStat {
    pub year: u16,
    pub pop: u32,
    pub civs: u16,
    pub wars: u16,
    pub alliances: u16,
    pub tech_max: f32,
    pub tech_mean: f32,
    pub mean_legitimacy: f32,
    pub mean_inequality: f32,
    pub mean_religiosity: f32,
    pub mean_curiosity: f32,
    pub elite_share: f32,
    pub top_pop: u32,
    pub top_civ: String,
    pub top_cells: u16,
    pub food_ratio_mean: f32,
    pub birthed: u32,
    pub died: u32,
    pub war_dead: u32,
    pub famine_dead: u32,
    pub epidemic_dead: u32,
    pub cumulative_war_dead: u32,
    pub langs_alive: u16,
    pub lang_mean_comm: f32,
    pub lang_babel_pairs: u16,
    pub lang_frac_mean: f32,
    pub lingua_franca: String,
    pub lang_extinct_cum: u16,
    pub mean_skill: f32,
    pub mean_wealth: f32,
    pub mean_belief: f32,
    pub mean_loyalty: f32,
    pub mean_info_flow: f32,
    pub mean_education: f32,
    pub mean_participation: f32,
    pub mean_constraints: f32,
    pub backslides_year: u16,
    pub backslides_cum: u16,
    pub backslides_failed_year: u16,
    pub backslides_failed_cum: u16,
    pub restorations_year: u16,
    pub restorations_cum: u16,
    pub mean_ic: f32,
    pub mean_navy: f32,
    pub mean_nc: f32,
    pub inventions_year: u32,
    pub inventions_cum: u32,
}

#[derive(Clone, Serialize, Debug)]
pub struct MapCiv {
    pub id: u16,
    pub name: String,
    pub color: u8,
    pub pop: u32,
    pub cells: u16,
    pub capital: (u8, u8),
    pub form: String,
}

#[derive(Clone, Serialize, Debug)]
pub struct MapSnapshot {
    pub year: u16,
    pub title: String,
    pub owner: Vec<u16>,
    pub civs: Vec<MapCiv>,
    pub wars: Vec<(u16, u16)>,
    pub alliances: Vec<(u16, u16)>,
    pub notes: Vec<String>,
}

#[derive(Clone, Serialize, Debug, Default)]
pub struct CivFinal {
    pub id: u16,
    pub name: String,
    pub archetype: String,
    pub alive: bool,
    pub founded: u16,
    pub ended: Option<u16>,
    pub pop: u32,
    pub cells: u16,
    pub capital: (u8, u8),
    pub form: String,
    pub level: String,
    pub regime: String,
    pub form_code: String,
    pub creed: String,
    pub stability: f32,
    pub legitimacy: f32,
    pub inequality: f32,
    pub elite_share: f32,
    pub cohesion: f32,
    pub tech: [f32; N_TECH],
    pub tech_max: f32,
    pub navy: f32,
    pub national_consciousness: f32,
    pub coastal_share: f32,
    pub wars_won: u16,
    pub wars_lost: u16,
    pub fission_count: u16,
    pub mean_drives: [f32; N_TRAITS],
    pub color: u8,
}

#[derive(Clone, Serialize, Debug, Default)]
pub struct WorldSummary {
    pub world: u32,
    pub world_seed_hex: String,
    pub initial_pop: u32,
    pub final_pop: u32,
    pub peak_pop: u32,
    pub years_run: u16,
    pub initial_civs: u16,
    pub final_civs: u16,
    pub births: u32,
    pub deaths: u32,
    pub war_deaths: u32,
    pub famine_deaths: u32,
    pub epidemic_deaths: u32,
    pub wars_started: u16,
    pub annexations: u16,
    pub fissions: u16,
    pub unifications: u16,
    pub tech_max: f32,
    pub tech_sum: f32,
    pub unified_year: Option<u16>,
    pub survivors: String,
    pub largest_civ: String,
    pub largest_pop: u32,
    pub largest_cells: u16,
    pub langs_final: u16,
    pub lang_mean_comm: f32,
    pub lingua_franca: String,
    pub lang_extinct: u16,
    pub inventions_total: u32,
    pub mean_education_final: f32,
    pub mean_participation_final: f32,
    pub mean_constraints_final: f32,
    pub backslides_total: u16,
    pub backslides_failed_total: u16,
    pub restorations_total: u16,
    pub mean_ic_final: f32,
    pub mean_navy_final: f32,
    pub mean_nc_final: f32,
}

pub struct WorldResult {
    pub world: u32,
    pub summary: WorldSummary,
    pub stats: Vec<YearStat>,
    pub events: Vec<Event>,
    pub civs_final: Vec<CivFinal>,
    pub maps: Vec<MapSnapshot>,
    pub map_w: usize,
    pub map_h: usize,
    pub terrain: Vec<u8>,
    pub river: Vec<u8>,
    pub seed_encoding: String,
    pub decoded_seed: String,
    pub life: Option<LifeData>,
    pub langs: Vec<Lang>,
}

#[derive(Clone, Debug)]
struct War {
    a: u16,
    b: u16,
    start: u16,
    battles: u16,
    cause: String,
}

#[derive(Default, Clone)]
struct Agg {
    research: [f32; N_TECH],
}

struct StepResult {
    births: u32,
    dead_age: u32,
    dead_hunger: u32,
    migrants: u32,
}

struct Sim {
    world_idx: u32,
    years: u16,
    rules: Rules,
    custom_civs: Vec<CustomCiv>,
    wmap: WorldMap,
    civs: Vec<Civ>,
    people: Vec<Person>,
    rng: Rng,
    year: u16,
    next_id: u32,
    collect_events: bool,
    collect_maps: bool,
    name_style: NameStyle,
    langs: Vec<Lang>,
    lingua_franca: Option<u8>,
    lf_share: f32,
    lf_announced: Option<u8>,
    langs_extinct: u16,
    babel_stage: u8,
    inv_rng: Rng,
    c_rng: Rng,
    inventions_total: u32,
    inventions_this_year: u32,
    life: LifeSampler,
    relations: Vec<f32>,
    border: Vec<u32>,
    wars: Vec<War>,
    alliances: Vec<(u16, u16)>,
    events: Vec<Event>,
    stats: Vec<YearStat>,
    snapshots: Vec<MapSnapshot>,
    cell_pop: Vec<u16>,
    cell_work: Vec<f32>,
    cell_cons: Vec<f32>,
    cell_carry: Vec<f32>,
    cell_pressure: Vec<f32>,
    // counters
    births_total: u32,
    deaths_total: u32,
    cum_war_deaths: u32,
    cum_famine_deaths: u32,
    cum_epidemic_deaths: u32,
    peak_pop: u32,
    wars_started: u16,
    annexations: u16,
    fissions: u16,
    unifications: u16,
    unified_year: Option<u16>,
    backslides_total: u16,
    backslides_failed_total: u16,
    restorations_total: u16,
    backslides_this_year: u16,
    backslides_failed_this_year: u16,
    restorations_this_year: u16,
    war_dead_this_year: u32,
    famine_dead_this_year: u32,
    epidemic_dead_this_year: u32,
    bithed_this_year: u32,
    died_this_year: u32,
    ended_year: Vec<Option<u16>>,
    name_seq: u32,
}

const REL_DEFAULT: f32 = 0.0;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
fn clampf(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi)
}

#[inline]
fn age_hazard(age: u8) -> f64 {
    match age {
        0..=4 => 0.032,
        5..=13 => 0.007,
        14..=49 => 0.006,
        50..=59 => 0.014,
        60..=69 => 0.033,
        70..=79 => 0.075,
        80..=89 => 0.16,
        90..=99 => 0.38,
        100..=109 => 0.65,
        110..=119 => 0.90,
        _ => 1.0,
    }
}

fn role_weights(drives: &[u8; N_TRAITS], civ: &Civ, food_low: bool, at_war: bool) -> [f64; 9] {
    let d = |i: usize| drives[i] as f64 / 100.0;
    let mut w = [0.0f64; 9];
    w[ROLE_FARMER as usize] = 2.8 + 1.0 * d(T_HOARD) + if food_low { 2.2 } else { 0.0 };
    w[ROLE_WARRIOR as usize] = 0.45
        + 1.4 * d(T_XENO)
        + 1.2 * d(T_TERRITORY)
        + if at_war { 2.8 } else { 0.0 }
        + 0.15 * civ.tech[TECH_MIL] as f64;
    w[ROLE_ARTISAN as usize] =
        0.35 + 1.0 * d(T_CURIOSITY) + 0.6 * d(T_HOARD) + 0.1 * civ.tech[TECH_AGRI] as f64;
    w[ROLE_PRIEST as usize] = 0.10 + 1.8 * d(T_RELIGIOSITY) + 1.0 * d(T_ZEAL) + 0.5 * d(T_MEMORY);
    w[ROLE_SCHOLAR as usize] = 0.08
        + 1.6 * d(T_CURIOSITY)
        + 0.5 * d(T_MEMORY)
        + if civ.tech[TECH_INFO] > 0.4 { 1.0 } else { 0.0 }
        + 0.2 * civ.tech[TECH_INFO] as f64;
    w[ROLE_ELITE as usize] = 0.10
        + 0.8 * d(T_INGROUP)
        + 0.8 * d(T_PURITY)
        + 0.4 * d(T_MEMORY)
        + 0.02 * civ.hierarchy as f64;
    w[ROLE_MERCHANT as usize] = 0.12
        + 0.8 * d(T_CURIOSITY)
        + 0.7 * d(T_HOARD)
        + 0.4 * d(T_INGROUP)
        + if civ.tech[TECH_ADMIN] > 0.5 { 0.4 } else { 0.0 };
    w
}

fn choose_role(
    drives: &[u8; N_TRAITS],
    civ: &Civ,
    food_low: bool,
    at_war: bool,
    rng: &mut Rng,
) -> u8 {
    let w = role_weights(drives, civ, food_low, at_war);
    let total: f64 = w.iter().sum();
    if total <= 0.0 {
        return ROLE_FARMER;
    }
    let mut r = rng.f64() * total;
    for role in [ROLE_FARMER, ROLE_WARRIOR, ROLE_ARTISAN, ROLE_PRIEST, ROLE_SCHOLAR, ROLE_ELITE, ROLE_MERCHANT] {
        let wi = w[role as usize];
        if r < wi {
            return role;
        }
        r -= wi;
    }
    ROLE_FARMER
}

fn max_elite_share(civ: &Civ) -> f32 {
    (0.06 + 0.18 * civ.hierarchy / 100.0 + 0.10 * civ.sacred / 100.0).clamp(0.05, 0.42)
}

fn adj_owned(owner: &[u16], w: usize, h: usize, x: usize, y: usize, civ1: u16) -> bool {
    if x > 0 && owner[y * w + x - 1] == civ1 {
        return true;
    }
    if x + 1 < w && owner[y * w + x + 1] == civ1 {
        return true;
    }
    if y > 0 && owner[(y - 1) * w + x] == civ1 {
        return true;
    }
    if y + 1 < h && owner[(y + 1) * w + x] == civ1 {
        return true;
    }
    false
}

fn initial_name_queue(style: NameStyle, n: usize, rng: &mut Rng) -> Vec<String> {
    let pool = name_pool(style);
    let mut primary: Vec<&str> = pool.iter().take(24).copied().collect();
    let mut rest: Vec<&str> = pool.iter().skip(24).copied().collect();
    rng.shuffle(&mut primary);
    rng.shuffle(&mut rest);
    let mut out: Vec<String> = Vec::with_capacity(n);
    for s in primary.into_iter().chain(rest.into_iter()) {
        if out.len() >= n {
            break;
        }
        out.push(s.to_string());
    }
    out
}

fn gen_civ_name(rng: &mut Rng, used: &mut Vec<String>, style: NameStyle) -> String {
    let pool = name_pool(style);
    let avail: Vec<&str> = pool
        .iter()
        .copied()
        .filter(|n| !used.iter().any(|u| u == n))
        .collect();
    if !avail.is_empty() {
        let pick = avail[rng.range_usize(avail.len())];
        used.push(pick.to_string());
        return pick.to_string();
    }
    // pool exhausted: compound a fresh name from the first 24 + a direction prefix
    let prefixes = ["新", "北", "南", "东", "西", "上", "下", "中", "大", "小"];
    let base_n = pool.len().min(24).max(1);
    for _ in 0..400 {
        let base = pool[rng.range_usize(base_n)];
        let pre = prefixes[rng.range_usize(prefixes.len())];
        let name = format!("{pre}{base}");
        if !used.iter().any(|u| u == &name) {
            used.push(name.clone());
            return name;
        }
    }
    let name = format!("无名{}", used.len() + 1);
    used.push(name.clone());
    name
}

fn gen_creed_name(rng: &mut Rng) -> String {
    let a = [
        "祖灵", "太阳", "苍穹", "大地", "圣火", "长河", "风", "夜", "星辰", "圣山", "万物", "天律",
        "循环", "虚空", "潮汐", "麦穗", "铁与火", "晨星", "深林", "灰烬",
    ];
    let b = ["之道", "之约", "之律", "密仪", "圣典", "古歌", "誓约", "秘传", "祭礼", "真言"];
    format!("{}{}", a[rng.range_usize(a.len())], b[rng.range_usize(b.len())])
}

fn gen_person_name(rng: &mut Rng) -> String {
    let syl = [
        "阿", "乌", "瑟", "兰", "塔", "弥", "尔", "索", "克", "恩", "娅", "娜", "图", "鲁", "摩",
        "迦", "缇", "洛", "萨", "安", "伊", "诺", "瑟", "岚", "铎",
    ];
    let n = 2 + rng.range_usize(2);
    let mut s = String::new();
    for i in 0..n {
        if i == 1 {
            s.push('·');
        }
        s.push_str(syl[rng.range_usize(syl.len())]);
    }
    s
}

// ---------------------------------------------------------------------------
// Person step (free function so we can borrow people/map/rng disjointly)
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn step_people(
    people: &mut Vec<Person>,
    owner: &mut [u16],
    w: usize,
    h: usize,
    terrain: &[u8],
    cell_pressure: &[f32],
    civs: &[Civ],
    rules: &Rules,
    rng: &mut Rng,
    year: u16,
    next_id: &mut u32,
    life: &mut LifeSampler,
) -> StepResult {
    let mut res = StepResult {
        births: 0,
        dead_age: 0,
        dead_hunger: 0,
        migrants: 0,
    };
    let nciv = civs.len();
    let max_pop = rules.max_pop as usize;
    let mut adult_counts = vec![0u32; nciv];
    let mut elite_counts = vec![0u32; nciv];
    for p in people.iter() {
        if !p.alive() || p.civ as usize >= nciv {
            continue;
        }
        let c = p.civ as usize;
        if p.age >= 14 {
            adult_counts[c] += 1;
            if p.is_elite_role() {
                elite_counts[c] += 1;
            }
        }
    }
    let mut newborns: Vec<Person> = Vec::new();
    let birth_room = max_pop.saturating_sub(people.len());
    let n = people.len();
    for i in 0..n {
        {
            let p = &mut people[i];
            if !p.alive() {
                continue;
            }
            let c = p.civ as usize;
            if c >= nciv || !civs[c].alive {
                p.flags &= !FLAG_ALIVE;
                continue;
            }
            p.age = p.age.saturating_add(1);
            let ratio = civs[c].food_ratio as f64;
            let health_tech = civs[c].tech[TECH_HEALTH] as f64;
            let info_tech = civs[c].tech[TECH_INFO] as f64;
            let nav_tech = civs[c].tech[TECH_NAV] as f64;

            // --- satiety & health ---
            let target = 100.0 * ratio.clamp(0.0, 1.0);
            let new_sat = (0.55 * p.satiety as f32 + 0.45 * target as f32).clamp(0.0, 100.0);
            p.satiety = new_sat.round() as u8;
            if p.satiety > 60 && ratio > 0.8 {
                p.health = (p.health as u16 + 1).min(100) as u8;
            } else if p.satiety < 40 {
                p.health = p.health.saturating_sub(2).max(8);
            }

            // --- role lifecycle ---
            if p.age == 14 {
                let food_low = ratio < 0.9;
                let mut role = choose_role(&p.drives, &civs[c], food_low, civs[c].at_war, rng);
                if matches!(role, ROLE_PRIEST | ROLE_SCHOLAR | ROLE_ELITE) {
                    let cap = max_elite_share(&civs[c]);
                    if (elite_counts[c] + 1) as f32 > cap * (adult_counts[c] + 1) as f32 {
                        role = ROLE_FARMER;
                    }
                }
                p.role = role;
                adult_counts[c] += 1;
                if matches!(role, ROLE_PRIEST | ROLE_SCHOLAR | ROLE_ELITE) {
                    elite_counts[c] += 1;
                }
            } else if p.age == 60 && p.role != ROLE_CHILD {
                if p.is_elite_role() {
                    elite_counts[c] = elite_counts[c].saturating_sub(1);
                }
                adult_counts[c] = adult_counts[c].saturating_sub(1);
                p.role = ROLE_ELDER;
            }

            // --- F: skill experience & household wealth ---
            // (deterministic; no new RNG draws, so the main stream stays comparable)
            if p.age >= 14 {
                if p.age < 60 {
                    let gain = match p.role {
                        ROLE_SCHOLAR | ROLE_ARTISAN => 1.8,
                        ROLE_PRIEST | ROLE_MERCHANT => 1.2,
                        ROLE_FARMER | ROLE_WARRIOR => 0.9,
                        ROLE_ELITE => 0.6,
                        _ => 0.5,
                    };
                    p.skill = ((p.skill as f32) + gain).min(100.0) as u8;
                }
                // data-calibrated: long-run food ratio median ~0.86, so earning must not
                // require >0.93 (otherwise wealth stays ~1-3 and the buffer is dead).
                if ratio > 0.85 && p.satiety > 50 {
                    let bonus = if p.role == ROLE_MERCHANT || p.role == ROLE_ELITE { 1u16 } else { 0u16 };
                    let inc = 1u16 + (p.skill as u16) / 40 + bonus;
                    p.wealth = (p.wealth + inc).min(240);
                } else if ratio < 0.78 || p.satiety < 35 {
                    // only severe hunger draws down stored wealth
                    let burn = ((p.wealth as f64) * 0.05).ceil().min(p.wealth as f64) as u16;
                    p.wealth = p.wealth.saturating_sub(burn);
                }
            }
            let wealth_buf = (p.wealth as f64 / 200.0).clamp(0.0, 1.0);

            // --- death ---
            let health_mod = (1.3 - 0.6 * (p.health as f64 / 100.0)).clamp(0.7, 1.3);
            let health_factor = (1.0 - 0.022 * health_tech).clamp(0.35, 1.0);
            let hunger_health = (1.0 - 0.025 * health_tech).clamp(0.35, 1.0);
            let base_h = age_hazard(p.age) * health_mod * health_factor;
            // famine: a food deficit below 90% of need raises mortality, unevenly by class
            let deficit = (0.90 - ratio).max(0.0);
            let exposure = ROLE_EXPOSURE[p.role as usize] as f64;
            let hunger_h = if deficit > 0.0 {
                deficit * deficit * 1.15 * exposure * hunger_health
                    * (1.0 - 0.45 * wealth_buf)
            } else {
                0.0
            };
            let old_cap = p.age >= 120;
            let p_death = if old_cap { 1.0 } else { (base_h + hunger_h).min(0.95) };
            if old_cap || rng.chance(p_death) {
                p.flags &= !FLAG_ALIVE;
                let cause = if old_cap {
                    "寿终"
                } else if deficit > 0.10 || p.satiety < 40 {
                    "饥饿"
                } else {
                    "疾病/衰老"
                };
                life.on_death(p.id, p.age, p.civ, cause, year);
                if deficit > 0.10 || p.satiety < 40 {
                    res.dead_hunger += 1;
                } else {
                    res.dead_age += 1;
                }
                if p.age >= 14 {
                    adult_counts[c] = adult_counts[c].saturating_sub(1);
                    if p.is_elite_role() {
                        elite_counts[c] = elite_counts[c].saturating_sub(1);
                    }
                }
                continue;
            }

            // --- role transitions ---
            if (16..58).contains(&p.age) {
                let mut change = 0.012;
                let food_low = ratio < 0.9;
                if civs[c].at_war && p.role != ROLE_WARRIOR {
                    if p.drives[T_XENO] as u16 + p.drives[T_TERRITORY] as u16 > 105 {
                        change += 0.035;
                    }
                }
                if !civs[c].at_war && p.role == ROLE_WARRIOR {
                    change += 0.055;
                }
                if food_low && p.role != ROLE_FARMER {
                    change += 0.03;
                }
                if rng.chance(change) {
                    let old = p.role;
                    let mut new = choose_role(&p.drives, &civs[c], food_low, civs[c].at_war, rng);
                    if matches!(new, ROLE_PRIEST | ROLE_SCHOLAR | ROLE_ELITE) {
                        let cap = max_elite_share(&civs[c]);
                        let cur_elite = elite_counts[c] as f32
                            + if matches!(old, ROLE_PRIEST | ROLE_SCHOLAR | ROLE_ELITE) {
                                0.0
                            } else {
                                1.0
                            };
                        if cur_elite > cap * (adult_counts[c] + 1) as f32 {
                            new = ROLE_FARMER;
                        }
                    }
                    if new != old {
                        if matches!(old, ROLE_PRIEST | ROLE_SCHOLAR | ROLE_ELITE) {
                            elite_counts[c] = elite_counts[c].saturating_sub(1);
                        }
                        if matches!(new, ROLE_PRIEST | ROLE_SCHOLAR | ROLE_ELITE) {
                            elite_counts[c] += 1;
                        }
                        p.role = new;
                    }
                }
            }

            // --- birth ---
            if p.sex == 0 && (15..=45).contains(&p.age) && p.satiety > 35 && p.health > 30 {
                let ci = p.y as usize * w + p.x as usize;
                let crowd = cell_pressure.get(ci).copied().unwrap_or(0.0);
                let fert = p.drives[T_FERTILITY] as f32 / 100.0;
                let mut pb = rules.birth_rate
                    * (0.35 + 1.3 * fert as f64)
                    * (p.satiety as f64 / 100.0)
                    * (1.0 - rules.crowding_effect * crowd.min(1.0) as f64)
                    * (1.0 + 0.06 * health_tech).min(2.0);
                if ratio < 0.7 {
                    pb *= 0.4;
                }
                pb = pb.clamp(0.0, 0.85);
                if newborns.len() < birth_room && rng.chance(pb) {
                    let mut drives = [0u8; N_TRAITS];
                    for t in 0..N_TRAITS {
                        let base = 0.5 * p.drives[t] as f64 + 0.5 * civs[c].culture[t] as f64;
                        drives[t] =
                            (base + rng.normal() * rules.person_sigma).clamp(0.0, 100.0) as u8;
                    }
                    let belief = (drives[T_RELIGIOSITY] as f64 + rng.normal() * 8.0)
                        .clamp(0.0, 100.0) as u8;
                    let loyalty = (50.0 + drives[T_INGROUP] as f64 / 4.0
                        - drives[T_XENO] as f64 / 5.0
                        + rng.normal() * 8.0)
                        .clamp(0.0, 100.0) as u8;
                    let child = Person {
                        id: *next_id,
                        civ: p.civ,
                        x: p.x,
                        y: p.y,
                        age: 0,
                        sex: rng.range_usize(2) as u8,
                        role: ROLE_CHILD,
                        health: 72,
                        satiety: 72,
                        flags: FLAG_ALIVE,
                        wealth: 0,
                        skill: 0,
                        belief,
                        loyalty,
                        lang: p.lang,
                        drives,
                    };
                    life.on_birth(&child, p, year);
                    *next_id += 1;
                    newborns.push(child);
                    res.births += 1;
                }
            }

            // --- migration ---
            if (16..58).contains(&p.age) {
                let ci = p.y as usize * w + p.x as usize;
                let crowd = cell_pressure.get(ci).copied().unwrap_or(0.0);
                let cur = p.drives[T_CURIOSITY] as f64 / 100.0;
                let terr = p.drives[T_TERRITORY] as f64 / 100.0;
                let mut pm = rules.migration_rate * (0.25 + 1.2 * cur + 0.5 * terr);
                if crowd > 1.0 {
                    pm += 0.035 * (crowd - 1.0) as f64;
                }
                if ratio < 0.85 {
                    pm += 0.045 * (0.85 - ratio);
                }
                if civs[c].at_war {
                    pm += 0.01;
                }
                pm = pm.clamp(0.0, 0.25);
                if rng.chance(pm) {
                    let mut radius = 1 + (cur * 3.0) as i32 + (nav_tech / 3.0) as i32;
                    radius = radius.clamp(1, 8);
                    let mut moved = false;
                    for _ in 0..6 {
                        let dx = rng.range_i32(-radius, radius + 1);
                        let dy = rng.range_i32(-radius, radius + 1);
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = p.x as i32 + dx;
                        let ny = p.y as i32 + dy;
                        if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                            continue;
                        }
                        let nxi = nx as usize;
                        let nyi = ny as usize;
                        let ni = nyi * w + nxi;
                        if matches!(terrain[ni], T_OCEAN | T_MOUNTAIN) {
                            continue;
                        }
                        let o = owner[ni];
                        let civ1 = p.civ + 1;
                        if o == 0 {
                            // claim only cells adjacent to own territory
                            if !adj_owned(owner, w, h, nxi, nyi, civ1) {
                                continue;
                            }
                            owner[ni] = civ1;
                        } else if o != civ1 {
                            continue;
                        }
                        p.x = nxi as u8;
                        p.y = nyi as u8;
                        moved = true;
                        break;
                    }
                    if moved {
                        res.migrants += 1;
                    }
                }
            }
        }
    }
    if !newborns.is_empty() {
        people.extend(newborns);
    }
    res
}

// ---------------------------------------------------------------------------
// Sim construction / world generation
// ---------------------------------------------------------------------------

impl Sim {
    fn new(world_idx: u32, params: &RunParams, master: &[u8; 32]) -> Self {
        let world_seed = derive(master, "world", world_idx, 0);
        let map_seed = derive(master, "map", world_idx, 0);
        let civ_seed = derive(master, "civs", world_idx, 0);
        let people_seed = derive(master, "people", world_idx, 0);
        let mut rng = Rng::from_seed(&world_seed);
        let mut map_rng = Rng::from_seed(&map_seed);
        let mut civ_rng = Rng::from_seed(&civ_seed);
        let mut people_rng = Rng::from_seed(&people_seed);

        let w = params.width.min(200);
        let h = params.height.min(200);
        let mut wmap = WorldMap::generate(w, h, &mut map_rng);
        let land = wmap.land_count();

        let mut nciv = if params.civs == 0 {
            16 + civ_rng.range_usize(25)
        } else {
            params.civs
        };
        nciv = nciv.clamp(2, MAX_CIVS - 8);
        let pop_target = params.pop.max(nciv as u32).max(1);
        if nciv > pop_target as usize {
            nciv = pop_target as usize;
        }

        // sites
        let mut sites = pick_sites(&wmap, nciv, &mut civ_rng);
        // apply forced positions from custom_civs where possible
        for (k, cc) in params.custom_civs.iter().enumerate() {
            let idx = cc.index.unwrap_or(k);
            if idx < sites.len() {
                if let (Some(x), Some(y)) = (cc.x, cc.y) {
                    let i = y as usize * w + x as usize;
                    if x < w as u8 && y < h as u8 && wmap.is_habitable(i) && !sites.contains(&i) {
                        sites[idx] = i;
                    }
                }
            }
        }
        // claim initial territories
        let init_cells = (land / nciv / 3).clamp(12, 34);
        let mut owner = vec![0u16; w * h];
        let mut civ_cells: Vec<Vec<usize>> = Vec::with_capacity(nciv);
        for (ci, &site) in sites.iter().enumerate() {
            let cells = claim_region(&wmap, &mut owner, site, ci as u16 + 1, init_cells, &mut civ_rng);
            civ_cells.push(cells);
        }
        wmap.owner = owner;

        // civilizations
        let mut used_names: Vec<String> = Vec::new();
        let mut name_queue = initial_name_queue(params.name_style, nciv, &mut civ_rng);
        let mut arch_order: Vec<usize> = (0..ARCHETYPES.len()).collect();
        civ_rng.shuffle(&mut arch_order);
        let mut civs: Vec<Civ> = Vec::with_capacity(nciv);
        for i in 0..nciv {
            let arch_idx = if i < arch_order.len() {
                arch_order[i]
            } else {
                civ_rng.range_usize(ARCHETYPES.len())
            };
            let arch = &ARCHETYPES[arch_idx];
            let mut culture = [0f32; N_TRAITS];
            let mut trend = [0f32; N_TRAITS];
            for t in 0..N_TRAITS {
                culture[t] =
                    clampf(arch.mean[t] + (civ_rng.normal() as f32) * arch.sigma * 0.50, 0.0, 100.0);
                trend[t] = arch.trend[t] + (civ_rng.normal() as f32) * 0.004;
            }
            let mut c = Civ::placeholder(i as u16);
            c.alive = true;
            c.name = if let Some(nm) = name_queue.pop() {
                used_names.push(nm.clone());
                nm
            } else {
                gen_civ_name(&mut civ_rng, &mut used_names, params.name_style)
            };
            c.color = i as u8;
            c.archetype = arch_idx as u8;
            c.culture = culture;
            c.trend = trend;
            c.sigma = params.rules.person_sigma as f32;
            c.stability = clampf(arch.stability + (civ_rng.normal() as f32) * 4.0, 20.0, 85.0);
            c.founded = params.rules.start_year;
            c.creed = gen_creed_name(&mut civ_rng);
            c.capital = ((sites[i] % w) as u8, (sites[i] / w) as u8);
            c.food_store = 0.0;
            c.food_ratio = 1.0;
            // initial axes derived from culture
            c.hierarchy = 0.32 * culture[T_PURITY]
                + 0.24 * culture[T_TERRITORY]
                + 0.22 * culture[T_MEMORY]
                + 0.22 * culture[T_INGROUP];
            c.sacred = 0.55 * culture[T_RELIGIOSITY] + 0.45 * culture[T_ZEAL];
            c.openness = 0.42 * culture[T_CURIOSITY]
                + 0.28 * (100.0 - culture[T_XENO])
                + 0.16 * (100.0 - culture[T_PURITY])
                + 0.14 * (100.0 - culture[T_RISK]);
            c.centralization = clampf(
                0.35 * c.hierarchy + 0.25 * 38.0 + 0.20 * culture[T_INGROUP] + 0.20 * 42.0,
                0.0,
                100.0,
            );
            c.legitimacy = clampf(52.0 + (civ_rng.normal() as f32) * 6.0, 20.0, 90.0);
            // C: 初始参与/约束低，由文化开放/记忆轻微决定（不额外抽随机数，便于 C on/off 对照）
            c.participation = clampf(8.0 + 0.18 * culture[T_CURIOSITY] + 0.06 * culture[T_INGROUP], 0.0, 100.0);
            c.constraints = clampf(5.0 + 0.12 * culture[T_MEMORY] + 0.06 * culture[T_PURITY], 0.0, 100.0);
            c.institutional_capital = clampf(
                8.0 + 0.15 * culture[T_MEMORY] + 0.05 * culture[T_CURIOSITY],
                0.0,
                100.0,
            );
            c.national_consciousness = clampf(
                4.0 + 0.10 * culture[T_INGROUP] + 0.08 * culture[T_MEMORY],
                0.0,
                100.0,
            );
            c.navy = 0.0;
            // 成熟起点（--start-year >= 3000）：不是从原始社会重跑，而是从“有文字/官僚/教育/参与制度”的成熟态开始；
            // 初始人口建议 --pop 100000；海军/国家/民族意识暂不建模。
            if params.rules.start_year >= 3000 {
                c.tech = [4.5, 3.5, 4.5, 4.5, 3.0, 1.5];
                c.research = [0.0; N_TECH];
                c.education = clampf(48.0 + 0.15 * culture[T_CURIOSITY] + (civ_rng.normal() as f32) * 4.0, 0.0, 100.0);
                c.participation = clampf(58.0 + 0.12 * culture[T_CURIOSITY] + (civ_rng.normal() as f32) * 4.0, 0.0, 100.0);
                c.constraints = clampf(52.0 + 0.12 * culture[T_MEMORY] + (civ_rng.normal() as f32) * 4.0, 0.0, 100.0);
                c.institutional_capital = clampf(26.0 + 0.10 * culture[T_MEMORY] + (civ_rng.normal() as f32) * 3.0, 0.0, 100.0);
                c.legitimacy = clampf(64.0 + (civ_rng.normal() as f32) * 5.0, 35.0, 95.0);
                c.inequality = clampf(40.0 + 0.15 * culture[T_HOARD] + (civ_rng.normal() as f32) * 4.0, 20.0, 70.0);
                c.centralization = clampf(55.0 + (civ_rng.normal() as f32) * 4.0, 35.0, 80.0);
                c.elite_share = 0.12;
                c.cohesion = 62.0;
                c.navy = 22.0;
                c.national_consciousness = 45.0;
                c.food_store = 0.0;
                c.food_ratio = 1.0;
            }
            c.inequality = clampf(
                0.4 * culture[T_HOARD] + 0.3 * c.hierarchy + 0.3 * 35.0,
                0.0,
                100.0,
            );
            c.cohesion = 58.0;
            c.elite_share = 0.10;
            c.mean_drives = culture;
            c.trait_std = arch.sigma * 0.8;
            civs.push(c);
        }

        // custom overrides
        for (k, cc) in params.custom_civs.iter().enumerate() {
            let idx = cc.index.unwrap_or(k);
            if idx >= civs.len() {
                continue;
            }
            let arch_changed = if let Some(key) = &cc.archetype {
                if let Some(ai) = archetype_by_key(key) {
                    civs[idx].archetype = ai as u8;
                    let a = &ARCHETYPES[ai];
                    for t in 0..N_TRAITS {
                        civs[idx].culture[t] = clampf(
                            a.mean[t] + (civ_rng.normal() as f32) * a.sigma * 0.5,
                            0.0,
                            100.0,
                        );
                        civs[idx].trend[t] = a.trend[t] + (civ_rng.normal() as f32) * 0.004;
                    }
                    civs[idx].stability = a.stability;
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if let Some(tr) = &cc.traits {
                for (k, v) in tr {
                    if let Some(ti) = trait_index(k) {
                        civs[idx].culture[ti] = (*v as f32).clamp(0.0, 100.0);
                    }
                }
            }
            if let Some(tr) = &cc.trend {
                for (k, v) in tr {
                    if let Some(ti) = trait_index(k) {
                        civs[idx].trend[ti] = *v as f32;
                    }
                }
            }
            if let Some(s) = cc.stability {
                civs[idx].stability = s as f32;
            }
            if let Some(s) = cc.sigma {
                civs[idx].sigma = s as f32;
            }
            if let Some(n) = &cc.name {
                if !used_names.contains(n) {
                    civs[idx].name = n.clone();
                }
            }
            if let Some(cr) = &cc.creed {
                civs[idx].creed = cr.clone();
            }
            if arch_changed {
                // recompute some axes from the new culture
                let c = &mut civs[idx];
                c.hierarchy = 0.32 * c.culture[T_PURITY]
                    + 0.24 * c.culture[T_TERRITORY]
                    + 0.22 * c.culture[T_MEMORY]
                    + 0.22 * c.culture[T_INGROUP];
                c.sacred = 0.55 * c.culture[T_RELIGIOSITY] + 0.45 * c.culture[T_ZEAL];
                c.openness = 0.42 * c.culture[T_CURIOSITY]
                    + 0.28 * (100.0 - c.culture[T_XENO])
                    + 0.16 * (100.0 - c.culture[T_PURITY])
                    + 0.14 * (100.0 - c.culture[T_RISK]);
            }
        }

        // languages: one proto-tongue, each polity starts with a dialect
        let mut langs: Vec<Lang> = Vec::new();
        if params.rules.language {
            let proto = [civ_rng.next_u64(), civ_rng.next_u64()];
            for i in 0..nciv {
                let mut sig = proto;
                for bit in 0..128 {
                    if civ_rng.chance(0.025) {
                        flip_bit(&mut sig, bit);
                    }
                }
                let name = format!("{}语", civs[i].name);
                langs.push(Lang {
                    id: i as u8,
                    name,
                    family: 0,
                    sig,
                    parent: None,
                    born_year: 0,
                    alive: true,
                    speakers: 0,
                });
                civs[i].lang = i as u8;
            }
        }

        // relations
        let mut relations = vec![REL_DEFAULT; MAX_CIVS * MAX_CIVS];
        for i in 0..nciv {
            for j in (i + 1)..nciv {
                let mut r = (civ_rng.normal() as f32) * 9.0;
                if civs[i].archetype == civs[j].archetype {
                    r += 10.0;
                }
                if civs[i].creed == civs[j].creed {
                    r += 8.0;
                }
                // high xenophobia lowers initial trust
                r -= 0.12 * ((civs[i].culture[T_XENO] + civs[j].culture[T_XENO]) * 0.5 - 50.0);
                relations[i * MAX_CIVS + j] = clampf(r, -60.0, 60.0);
                relations[j * MAX_CIVS + i] = relations[i * MAX_CIVS + j];
            }
        }

        // initial people
        let mut people: Vec<Person> = Vec::with_capacity(pop_target as usize);
        let mut next_id: u32 = 0;
        let weights: Vec<f64> = civ_cells
            .iter()
            .map(|cells| {
                cells
                    .iter()
                    .map(|&i| wmap.fertility[i] as f64 + 10.0)
                    .sum::<f64>()
                    .max(1.0)
            })
            .collect();
        let wsum: f64 = weights.iter().sum();
        let mut counts: Vec<u32> = weights
            .iter()
            .map(|x| ((pop_target as f64) * (*x / wsum)).round() as u32)
            .collect();
        let mut total: u32 = counts.iter().sum();
        while total < pop_target {
            let c = people_rng.range_usize(nciv);
            counts[c] += 1;
            total += 1;
        }
        while total > pop_target {
            let c = people_rng.range_usize(nciv);
            if counts[c] > 1 {
                counts[c] -= 1;
                total -= 1;
            }
        }
        let arch_stability: Vec<f32> = civs
            .iter()
            .map(|c| ARCHETYPES[c.archetype as usize].stability)
            .collect();
        let _ = arch_stability;
        for c in 0..nciv {
            let cells = &civ_cells[c];
            if cells.is_empty() {
                continue;
            }
            let cw: Vec<f64> = cells
                .iter()
                .map(|&i| wmap.fertility[i] as f64 + 8.0)
                .collect();
            let csum: f64 = cw.iter().sum();
            let mut local_elite = 0u32;
            let mut local_adult = 0u32;
            for _ in 0..counts[c] {
                // choose a cell weighted by fertility
                let mut r = people_rng.f64() * csum;
                let mut chosen = cells[0];
                for (k, &ci) in cells.iter().enumerate() {
                    if r < cw[k] {
                        chosen = ci;
                        break;
                    }
                    r -= cw[k];
                }
                let x = (chosen % w) as u8;
                let y = (chosen / w) as u8;
                let age_r = people_rng.f64();
                let age: u8 = if age_r < 0.26 {
                    people_rng.range_usize(14) as u8
                } else if age_r < 0.86 {
                    (14 + people_rng.range_usize(46)) as u8
                } else {
                    (60 + people_rng.range_usize(18)) as u8
                };
                let sex = people_rng.range_usize(2) as u8;
                let mut drives = [0u8; N_TRAITS];
                for t in 0..N_TRAITS {
                    drives[t] = clampf(
                        civs[c].culture[t] + (people_rng.normal() as f32) * civs[c].sigma,
                        0.0,
                        100.0,
                    ) as u8;
                }
                let mut role = ROLE_CHILD;
                if age >= 14 && age < 60 {
                    local_adult += 1;
                    role = choose_role(&drives, &civs[c], false, false, &mut people_rng);
                    if matches!(role, ROLE_PRIEST | ROLE_SCHOLAR | ROLE_ELITE) {
                        if (local_elite + 1) as f32 > max_elite_share(&civs[c]) * (local_adult + 1) as f32 {
                            role = ROLE_FARMER;
                        }
                    }
                    if matches!(role, ROLE_PRIEST | ROLE_SCHOLAR | ROLE_ELITE) {
                        local_elite += 1;
                    }
                } else if age >= 60 {
                    role = ROLE_ELDER;
                }
                let belief =
                    clampf(drives[T_RELIGIOSITY] as f32 + (people_rng.normal() as f32) * 8.0, 0.0, 100.0)
                        as u8;
                let loyalty = clampf(
                    50.0 + drives[T_INGROUP] as f32 / 4.0 - drives[T_XENO] as f32 / 5.0
                        + (people_rng.normal() as f32) * 8.0,
                    0.0,
                    100.0,
                ) as u8;
                people.push(Person {
                    id: next_id,
                    civ: c as u16,
                    x,
                    y,
                    age,
                    sex,
                    role,
                    health: (65 + people_rng.range_usize(28)) as u8,
                    satiety: 78,
                    flags: FLAG_ALIVE,
                    wealth: (people_rng.range_usize(30)) as u16,
                    skill: (people_rng.range_usize(25)) as u8,
                    belief,
                    loyalty,
                    lang: civs[c].lang,
                    drives,
                });
                next_id += 1;
            }
        }

        let n_cells = w * h;
        let peak_pop_init = people.len() as u32;
        let mut sim = Sim {
            world_idx,
            years: params.years,
            rules: params.rules.clone(),
            custom_civs: params.custom_civs.clone(),
            wmap,
            civs,
            people,
            rng,
            year: 0,
            next_id,
            collect_events: world_idx < params.featured as u32,
            collect_maps: params.make_maps && (world_idx < params.featured as u32),
            name_style: params.name_style,
            langs,
            lingua_franca: None,
            lf_share: 0.0,
            lf_announced: None,
            langs_extinct: 0,
            babel_stage: 0,
            inv_rng: Rng::from_seed(&derive(master, "invention", world_idx, 0)),
            c_rng: Rng::from_seed(&derive(master, "c", world_idx, 0)),
            inventions_total: 0,
            inventions_this_year: 0,
            life: LifeSampler::new(
                params.make_life && world_idx < params.featured as u32,
                params.life_every,
                params.life_max,
                Rng::from_seed(&derive(master, "life", world_idx, 0)),
            ),
            relations,
            border: vec![0u32; MAX_CIVS * MAX_CIVS],
            wars: Vec::new(),
            alliances: Vec::new(),
            events: Vec::new(),
            stats: Vec::new(),
            snapshots: Vec::new(),
            cell_pop: vec![0u16; n_cells],
            cell_work: vec![0f32; n_cells],
            cell_cons: vec![0f32; n_cells],
            cell_carry: vec![0f32; n_cells],
            cell_pressure: vec![0f32; n_cells],
            births_total: 0,
            deaths_total: 0,
            cum_war_deaths: 0,
            cum_famine_deaths: 0,
            cum_epidemic_deaths: 0,
            peak_pop: peak_pop_init,
            wars_started: 0,
            annexations: 0,
            fissions: 0,
            unifications: 0,
            unified_year: None,
            backslides_total: 0,
            backslides_failed_total: 0,
            restorations_total: 0,
            backslides_this_year: 0,
            backslides_failed_this_year: 0,
            restorations_this_year: 0,
            war_dead_this_year: 0,
            famine_dead_this_year: 0,
            epidemic_dead_this_year: 0,
            bithed_this_year: 0,
            died_this_year: 0,
            ended_year: vec![None; MAX_CIVS],
            name_seq: 0,
        };
        sim.refresh_counts();
        sim.recompute_means();
        let y0 = params.rules.start_year;
        sim.life.add_initial_many(&sim.people, y0);
        let start_note = format!(
            "世界开端：{} 个文明、{} 人；陆地 {} 格",
            nciv,
            sim.people.len(),
            sim.wmap.land_count()
        );
        if sim.collect_events {
            sim.events.push(ev(
                y0,
                "world_start",
                5,
                false,
                None,
                None,
                None,
                None,
                start_note.clone(),
            ));
        }
        // initial snapshot
        if sim.collect_maps {
            let snap = sim.make_snapshot(y0, &format!("世界开端 / 初始格局（{y0} 年）"), vec![start_note]);
            sim.snapshots.push(snap);
        }
        sim.push_stat(y0);
        sim
    }

    fn rel(&self, i: usize, j: usize) -> f32 {
        self.relations[i * MAX_CIVS + j]
    }
    fn set_rel(&mut self, i: usize, j: usize, v: f32) {
        let v = clampf(v, -100.0, 100.0);
        self.relations[i * MAX_CIVS + j] = v;
        self.relations[j * MAX_CIVS + i] = v;
    }
    fn is_allied(&self, i: usize, j: usize) -> bool {
        let a = i as u16;
        let b = j as u16;
        self.alliances
            .iter()
            .any(|&(x, y)| (x == a && y == b) || (x == b && y == a))
    }
    fn at_war_pair(&self, i: usize, j: usize) -> bool {
        let a = i as u16;
        let b = j as u16;
        self.wars
            .iter()
            .any(|w| (w.a == a && w.b == b) || (w.a == b && w.b == a))
    }
    fn lang_intell(&self, a: u8, b: u8) -> f32 {
        if a == b || self.langs.is_empty() {
            return 1.0;
        }
        let (ai, bi) = (a as usize, b as usize);
        if ai >= self.langs.len() || bi >= self.langs.len() {
            return 1.0;
        }
        let la = &self.langs[ai];
        let lb = &self.langs[bi];
        let s = sig_sim(&la.sig, &lb.sig);
        if la.family == lb.family {
            (s + 0.04).min(1.0)
        } else {
            (s * 0.92).min(1.0)
        }
    }

    fn translation_bonus(&self, info_a: f32, info_b: f32) -> f32 {
        let mn = info_a.min(info_b);
        let mx = info_a.max(info_b);
        (0.025 * mn + 0.015 * mx).min(0.35)
    }

    fn lang_comm_raw(&self, a: u8, b: u8, info_a: f32, info_b: f32) -> f32 {
        let intell = self.lang_intell(a, b);
        let tb = self.translation_bonus(info_a, info_b);
        (intell + (1.0 - intell) * tb).clamp(0.0, 1.0)
    }

    /// Effective communication between two polities (0..1), after dialect similarity,
    /// writing/printing translation bonus, and lingua franca.
    fn lang_comm(&self, i: usize, j: usize) -> f32 {
        if !self.rules.language || self.langs.is_empty() {
            return 1.0;
        }
        let a = self.civs[i].lang;
        let b = self.civs[j].lang;
        let mut c = self.lang_comm_raw(a, b, self.civs[i].tech[TECH_INFO], self.civs[j].tech[TECH_INFO]);
        if let Some(lf) = self.lingua_franca {
            if self.lf_share >= 0.30 {
                if a == lf || b == lf {
                    c = c.max(0.65 + 0.2 * self.lf_share);
                } else {
                    c = c.max(0.30 + 0.25 * self.lf_share);
                }
            }
        }
        c.clamp(0.0, 1.0)
    }

    /// C4.1: 海上可达性——双方沿海、有一方具备海军/航海技术、且都邑距离可及。
    /// 用于海战宣战与微型政体收编；没有它，孤岛小国永远不可达。
    fn naval_reach(&self, i: usize, j: usize) -> bool {
        if !self.rules.navy {
            return false;
        }
        let a = &self.civs[i];
        let b = &self.civs[j];
        if a.coastal_share < 0.02 || b.coastal_share < 0.02 {
            return false;
        }
        let dx = a.capital.0 as f64 - b.capital.0 as f64;
        let dy = a.capital.1 as f64 - b.capital.1 as f64;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist > 60.0 {
            return false;
        }
        let a_can = a.navy >= 18.0 && a.tech[TECH_NAV] >= 3.0;
        let b_can = b.navy >= 18.0 && b.tech[TECH_NAV] >= 3.0;
        a_can || b_can
    }

    /// C4: 两政体“相似度”（0..1）：语言互懂、文化均值、国族意识、政体/层级。
    /// 用于结盟：相似度高 → 更容易结盟（且可在更低关系门槛下结盟）。
    fn similarity(&self, i: usize, j: usize) -> f64 {
        let a = &self.civs[i];
        let b = &self.civs[j];
        let comm = self.lang_comm(i, j) as f64;
        let mut d = 0.0f64;
        for t in 0..N_TRAITS {
            d += (a.culture[t] - b.culture[t]).abs() as f64;
        }
        let culture_sim = (1.0 - d / (N_TRAITS as f64 * 100.0)).clamp(0.0, 1.0);
        let nc_sim = (1.0 - (a.national_consciousness - b.national_consciousness).abs() as f64 / 100.0)
            .clamp(0.0, 1.0);
        let reg_sim = if a.regime() == b.regime() {
            1.0
        } else if a.polity_level() == b.polity_level() {
            0.55
        } else {
            0.25
        };
        (0.40 * comm + 0.28 * culture_sim + 0.12 * nc_sim + 0.20 * reg_sim).clamp(0.0, 1.0)
    }

    fn language_drift(&mut self) {
        let drift = self.rules.lang_drift;
        let n = self.langs.len();
        for l in 0..n {
            if !self.langs[l].alive {
                continue;
            }
            for bit in 0..128 {
                if self.rng.chance(drift) {
                    flip_bit(&mut self.langs[l].sig, bit);
                }
            }
        }
    }

    fn borrow_langs(&mut self, i: usize, j: usize) {
        if self.langs.is_empty() || !self.rng.chance(self.rules.lang_borrow) {
            return;
        }
        let li = self.civs[i].lang as usize;
        let lj = self.civs[j].lang as usize;
        if li == lj || li >= self.langs.len() || lj >= self.langs.len() {
            return;
        }
        let pi = self.civs[i].tech[TECH_INFO] + (self.civs[i].pop as f32) * 0.00002;
        let pj = self.civs[j].tech[TECH_INFO] + (self.civs[j].pop as f32) * 0.00002;
        let (src, dst) = if pi >= pj { (li, lj) } else { (lj, li) };
        let bit = self.rng.range_usize(128);
        let val = (self.langs[src].sig[bit / 64] >> (bit % 64)) & 1;
        let cur = (self.langs[dst].sig[bit / 64] >> (bit % 64)) & 1;
        if val != cur {
            flip_bit(&mut self.langs[dst].sig, bit);
        }
    }

    /// After person step: language shift, speaker counts, dominant language, lingua franca,
    /// extinction, and "Babel predicament".
    fn language_after_step(&mut self, y: u16, pending: &mut Vec<Event>) {
        let n = self.civs.len();
        let nl = self.langs.len();
        if nl == 0 || n == 0 {
            return;
        }
        // 1+2) deterministic assimilation + speaker counts in one pass
        // (previously two full passes over all people per year)
        let mut total = vec![0u32; nl];
        let mut per_civ = vec![vec![0u32; nl]; n];
        for p in self.people.iter_mut() {
            if !p.alive() {
                continue;
            }
            let c = p.civ as usize;
            if c >= n {
                continue;
            }
            let cl = self.civs[c].lang;
            if self.civs[c].alive && p.lang != cl {
                let info = self.civs[c].tech[TECH_INFO] as f64;
                let comm = self.civs[c].lang_comm as f64;
                let legit = self.civs[c].legitimacy as f64;
                let sp = ((self.rules.lang_shift + 0.0007 * info + 0.004 * comm)
                    * (0.6 + 0.4 * legit / 100.0))
                    .clamp(0.0002, 0.05);
                if hash01_id(p.id, y, 0x51A7) < sp {
                    p.lang = cl;
                }
            }
            let l = p.lang as usize;
            if l < nl {
                per_civ[c][l] += 1;
                total[l] += 1;
            }
        }
        for l in 0..nl {
            self.langs[l].speakers = total[l];
            if self.langs[l].alive && total[l] == 0 {
                self.langs[l].alive = false;
                self.langs_extinct = self.langs_extinct.saturating_add(1);
                pending.push(ev(
                    y,
                    "language_extinct",
                    4,
                    false,
                    None,
                    None,
                    None,
                    None,
                    format!("语言灭绝：{}（最后一个使用者已逝）", self.langs[l].name),
                ));
            }
        }
        // 3) per-polity dominant language, minority fraction, average intelligibility to it
        for c in 0..n {
            if !self.civs[c].alive {
                continue;
            }
            let popc: u32 = per_civ[c].iter().sum();
            if popc == 0 {
                continue;
            }
            let mut best = (0usize, 0u32);
            for l in 0..nl {
                if per_civ[c][l] > best.1 {
                    best = (l, per_civ[c][l]);
                }
            }
            let share = best.1 as f32 / popc as f32;
            if share > 0.5 && best.0 as u8 != self.civs[c].lang && best.0 < nl {
                let old = self.civs[c].lang;
                self.civs[c].lang = best.0 as u8;
                let cname = self.civs[c].name.clone();
                let oldn = self.langs[old as usize].name.clone();
                let newn = self.langs[best.0].name.clone();
                pending.push(ev(
                    y,
                    "language_shift",
                    3,
                    false,
                    Some(c as u16),
                    None,
                    None,
                    None,
                    format!("{cname} 主体语言更替：{oldn} → {newn}（{:.0}% 人口使用后者）", share * 100.0),
                ));
            }
            let civlang = self.civs[c].lang;
            let info = self.civs[c].tech[TECH_INFO];
            let mut wsum = 0f32;
            let mut comm_avg = 0f32;
            for l in 0..nl {
                if per_civ[c][l] > 0 {
                    let w = per_civ[c][l] as f32;
                    comm_avg += w * self.lang_comm_raw(l as u8, civlang, info, info);
                    wsum += w;
                }
            }
            let comm_avg = if wsum > 0.0 { comm_avg / wsum } else { 1.0 };
            let main_share = if (civlang as usize) < nl {
                per_civ[c][civlang as usize] as f32 / popc as f32
            } else {
                1.0
            };
            self.civs[c].lang_frac = (1.0 - main_share).clamp(0.0, 1.0);
            self.civs[c].lang_comm = comm_avg.clamp(0.0, 1.0);
        }
        // 4) lingua franca
        let total_people: u32 = self.people.iter().filter(|p| p.alive()).count() as u32;
        if total_people > 0 {
            let mut best = (0usize, 0u32);
            for l in 0..nl {
                if total[l] > best.1 {
                    best = (l, total[l]);
                }
            }
            let share = best.1 as f32 / total_people as f32;
            if share >= 0.22 {
                self.lingua_franca = Some(best.0 as u8);
                self.lf_share = share;
                if self.lf_announced != Some(best.0 as u8) {
                    self.lf_announced = Some(best.0 as u8);
                    pending.push(ev(
                        y,
                        "lingua_franca",
                        4,
                        false,
                        None,
                        None,
                        None,
                        None,
                        format!(
                            "通用语形成：{} 覆盖约 {:.0}% 人口，跨文明沟通成本下降",
                            self.langs[best.0].name,
                            share * 100.0
                        ),
                    ));
                }
            } else if share < 0.18 {
                self.lingua_franca = None;
                self.lf_share = share;
            } else {
                self.lf_share = share;
            }
        }
        // 5) Babel predicament: a polity holding many mutually unintelligible tongues
        for c in 0..n {
            if !self.civs[c].alive {
                continue;
            }
            let frac = self.civs[c].lang_frac;
            let comm = self.civs[c].lang_comm;
            let info = self.civs[c].tech[TECH_INFO];
            if frac > 0.15
                && comm < 0.78
                && info < 8.5
                && y.saturating_sub(self.civs[c].last_babel_year) >= 40
                && self.rng.chance(0.10 * self.rules.event_rate)
            {
                self.civs[c].last_babel_year = y;
                self.civs[c].legitimacy = (self.civs[c].legitimacy - 5.0).max(0.0);
                self.civs[c].stability = (self.civs[c].stability - 4.0).max(0.0);
                let cname = self.civs[c].name.clone();
                pending.push(ev(
                    y,
                    "babel_tower",
                    4,
                    false,
                    Some(c as u16),
                    None,
                    None,
                    None,
                    format!(
                        "{cname} 陷入巴别塔困境：境内 {:.0}% 人口不说主体语言，平均互懂度仅 {:.0}%，政令传达失真",
                        frac * 100.0,
                        comm * 100.0
                    ),
                ));
            }
        }
        // 6) global Babel milestones: average mutual intelligibility falls through thresholds
        let alive_idx: Vec<usize> = self.civs.iter().enumerate().filter(|(_, c)| c.alive).map(|(i, _)| i).collect();
        let mut sum = 0f64;
        let mut cnt = 0u32;
        for a in 0..alive_idx.len() {
            for b in (a + 1)..alive_idx.len() {
                sum += self.lang_comm(alive_idx[a], alive_idx[b]) as f64;
                cnt += 1;
            }
        }
        if cnt > 0 {
            let mean = (sum / cnt as f64) as f32;
            let thresholds = [0.85f32, 0.75, 0.65, 0.55, 0.45, 0.35];
            while (self.babel_stage as usize) < thresholds.len() && mean < thresholds[self.babel_stage as usize] {
                let th = thresholds[self.babel_stage as usize];
                self.babel_stage += 1;
                pending.push(ev(
                    y,
                    "babel_milestone",
                    4,
                    false,
                    None,
                    None,
                    None,
                    None,
                    format!(
                        "巴别塔显现：各行政主体平均互懂度跌破 {:.2}（现 {:.2}）。文字/印刷/翻译只能部分弥补，知识、盟约与政令跨语言传播变慢；语言边界开始像地理边界一样真实",
                        th, mean
                    ),
                ));
            }
        }
    }

    fn refresh_at_war(&mut self) {
        for c in self.civs.iter_mut() {
            c.at_war = false;
        }
        let wars: Vec<(u16, u16)> = self.wars.iter().map(|w| (w.a, w.b)).collect();
        for (a, b) in wars {
            if (a as usize) < self.civs.len() {
                self.civs[a as usize].at_war = true;
            }
            if (b as usize) < self.civs.len() {
                self.civs[b as usize].at_war = true;
            }
        }
    }

    fn refresh_counts(&mut self) {
        let n = self.civs.len();
        let mut pop = vec![0u32; n];
        let mut warriors = vec![0u32; n];
        let mut elites = vec![0u32; n];
        let mut max_age_alive = 0u8;
        for p in &self.people {
            if !p.alive() {
                continue;
            }
            if p.age > max_age_alive {
                max_age_alive = p.age;
            }
            let c = p.civ as usize;
            if c < n {
                pop[c] += 1;
                if p.role == ROLE_WARRIOR {
                    warriors[c] += 1;
                }
                if p.is_elite_role() {
                    elites[c] += 1;
                }
            }
        }
        self.life.note_max_age(max_age_alive);
        let mut cells = vec![0u16; n];
        for &o in &self.wmap.owner {
            if o > 0 {
                let c = o as usize - 1;
                if c < n {
                    cells[c] += 1;
                }
            }
        }
        for c in 0..n {
            self.civs[c].pop = pop[c];
            self.civs[c].warriors = warriors[c];
            self.civs[c].territory = cells[c];
            self.civs[c].elite_share = if pop[c] > 0 {
                elites[c] as f32 / pop[c] as f32
            } else {
                0.0
            };
        }
    }

    fn recompute_means(&mut self) {
        let n = self.civs.len();
        let mut sum = vec![[0f64; N_TRAITS]; n];
        let mut cnt = vec![0u32; n];
        let mut ssum = vec![0f64; n];
        let mut wsum = vec![0f64; n];
        let mut bsum = vec![0f64; n];
        let mut lsum = vec![0f64; n];
        for p in &self.people {
            if !p.alive() {
                continue;
            }
            let c = p.civ as usize;
            if c < n {
                cnt[c] += 1;
                ssum[c] += p.skill as f64;
                wsum[c] += p.wealth as f64;
                bsum[c] += p.belief as f64;
                lsum[c] += p.loyalty as f64;
                for t in 0..N_TRAITS {
                    sum[c][t] += p.drives[t] as f64;
                }
            }
        }
        for c in 0..n {
            if cnt[c] > 0 {
                let mut m = [0f32; N_TRAITS];
                for t in 0..N_TRAITS {
                    m[t] = (sum[c][t] / cnt[c] as f64) as f32;
                }
                self.civs[c].mean_drives = m;
                self.civs[c].mean_skill = (ssum[c] / cnt[c] as f64) as f32;
                self.civs[c].mean_wealth = (wsum[c] / cnt[c] as f64) as f32;
                self.civs[c].mean_belief = (bsum[c] / cnt[c] as f64) as f32;
                self.civs[c].mean_loyalty = (lsum[c] / cnt[c] as f64) as f32;
            }
        }
        // C4: 沿海领土占比（海军的“实例数据”基础）——实际控制格中与海洋相邻的比例
        let w = self.wmap.w;
        let h = self.wmap.h;
        let mut coast = vec![0u16; n];
        let mut land = vec![0u16; n];
        for yy in 0..h {
            for xx in 0..w {
                let i = yy * w + xx;
                let o = self.wmap.owner[i];
                if o == 0 || (o as usize) > n || self.wmap.terrain[i] == T_OCEAN {
                    continue;
                }
                let c = o as usize - 1;
                land[c] = land[c].saturating_add(1);
                let mut is_coast = false;
                if xx > 0 && self.wmap.terrain[i - 1] == T_OCEAN { is_coast = true; }
                if xx + 1 < w && self.wmap.terrain[i + 1] == T_OCEAN { is_coast = true; }
                if yy > 0 && self.wmap.terrain[i - w] == T_OCEAN { is_coast = true; }
                if yy + 1 < h && self.wmap.terrain[i + w] == T_OCEAN { is_coast = true; }
                if is_coast { coast[c] = coast[c].saturating_add(1); }
            }
        }
        for c in 0..n {
            if land[c] > 0 {
                self.civs[c].coastal_share = coast[c] as f32 / land[c] as f32;
            } else {
                self.civs[c].coastal_share = 0.0;
            }
        }
    }

    fn make_snapshot(&self, year: u16, title: &str, notes: Vec<String>) -> MapSnapshot {
        let mut civs = Vec::new();
        let mut cells = vec![0u16; self.civs.len()];
        for &o in &self.wmap.owner {
            if o > 0 && (o as usize) <= cells.len() {
                cells[o as usize - 1] += 1;
            }
        }
        for c in &self.civs {
            if c.alive {
                civs.push(MapCiv {
                    id: c.id,
                    name: c.name.clone(),
                    color: c.color,
                    pop: c.pop,
                    cells: cells.get(c.id as usize).copied().unwrap_or(0),
                    capital: c.capital,
                    form: c.form_label().to_string(),
                });
            }
        }
        let wars: Vec<(u16, u16)> = self.wars.iter().map(|w| (w.a, w.b)).collect();
        MapSnapshot {
            year,
            title: title.to_string(),
            owner: self.wmap.owner.clone(),
            civs,
            wars,
            alliances: self.alliances.clone(),
            notes,
        }
    }

    fn push_stat(&mut self, year: u16) {
        let alive: Vec<&Civ> = self.civs.iter().filter(|c| c.alive).collect();
        let n = alive.len().max(1) as f32;
        let mut top = alive.iter().max_by_key(|c| c.pop).copied();
        let top_pop = top.map(|c| c.pop).unwrap_or(0);
        let top_cells = top.map(|c| c.territory).unwrap_or(0);
        let top_civ = top.map(|c| c.name.clone()).unwrap_or_default();
        let tech_max = alive
            .iter()
            .map(|c| c.tech_max())
            .fold(0.0f32, f32::max);
        let tech_mean = alive.iter().map(|c| c.tech_sum()).sum::<f32>() / (n * N_TECH as f32);
        let mean_legit = alive.iter().map(|c| c.legitimacy).sum::<f32>() / n;
        let mean_ineq = alive.iter().map(|c| c.inequality).sum::<f32>() / n;
        let mean_rel = alive
            .iter()
            .map(|c| c.mean_drives[T_RELIGIOSITY])
            .sum::<f32>()
            / n;
        let mean_cur = alive
            .iter()
            .map(|c| c.mean_drives[T_CURIOSITY])
            .sum::<f32>()
            / n;
        let elite_share = alive.iter().map(|c| c.elite_share).sum::<f32>() / n;
        let food_mean = alive.iter().map(|c| c.food_ratio).sum::<f32>() / n;
        let mean_skill = alive.iter().map(|c| c.mean_skill).sum::<f32>() / n;
        let mean_wealth = alive.iter().map(|c| c.mean_wealth).sum::<f32>() / n;
        let mean_belief = alive.iter().map(|c| c.mean_belief).sum::<f32>() / n;
        let mean_loyalty = alive.iter().map(|c| c.mean_loyalty).sum::<f32>() / n;
        let mean_info_flow = alive.iter().map(|c| c.info_flow).sum::<f32>() / n;
        let mean_education = alive.iter().map(|c| c.education).sum::<f32>() / n;
        let mean_participation = alive.iter().map(|c| c.participation).sum::<f32>() / n;
        let mean_constraints = alive.iter().map(|c| c.constraints).sum::<f32>() / n;
        let backslides_this_year = self.backslides_this_year;
        let backslides_failed_this_year = self.backslides_failed_this_year;
        let restorations_this_year = self.restorations_this_year;
        let mean_ic = alive.iter().map(|c| c.institutional_capital).sum::<f32>() / n;
        let mean_navy = alive.iter().map(|c| c.navy).sum::<f32>() / n;
        let mean_nc = alive.iter().map(|c| c.national_consciousness).sum::<f32>() / n;
        let mut comm_sum = 0f64;
        let mut comm_pairs = 0u32;
        let alive_idx: Vec<usize> = self.civs.iter().enumerate().filter(|(_, c)| c.alive).map(|(i, _)| i).collect();
        let mut babel_pairs = 0u32;
        for a in 0..alive_idx.len() {
            for b in (a + 1)..alive_idx.len() {
                let c = self.lang_comm(alive_idx[a], alive_idx[b]) as f64;
                comm_sum += c;
                comm_pairs += 1;
                if c < 0.5 {
                    babel_pairs += 1;
                }
            }
        }
        let lang_mean_comm = if comm_pairs > 0 { (comm_sum / comm_pairs as f64) as f32 } else { 1.0 };
        let langs_alive = self.langs.iter().filter(|l| l.alive).count() as u16;
        let lang_frac_mean = alive.iter().map(|c| c.lang_frac).sum::<f32>() / n;
        let lf_name = self
            .lingua_franca
            .and_then(|l| self.langs.get(l as usize).map(|x| x.name.clone()))
            .unwrap_or_default();
        let stat = YearStat {
            year,
            pop: self.people.len() as u32,
            civs: alive.len() as u16,
            wars: self.wars.len() as u16,
            alliances: self.alliances.len() as u16,
            tech_max,
            tech_mean,
            mean_legitimacy: mean_legit,
            mean_inequality: mean_ineq,
            mean_religiosity: mean_rel,
            mean_curiosity: mean_cur,
            elite_share,
            top_pop,
            top_civ,
            top_cells,
            food_ratio_mean: food_mean,
            birthed: self.bithed_this_year,
            died: self.died_this_year,
            war_dead: self.war_dead_this_year,
            famine_dead: self.famine_dead_this_year,
            epidemic_dead: self.epidemic_dead_this_year,
            cumulative_war_dead: self.cum_war_deaths,
            langs_alive,
            lang_mean_comm,
            lang_babel_pairs: babel_pairs.min(65535) as u16,
            lang_frac_mean,
            lingua_franca: lf_name,
            lang_extinct_cum: self.langs_extinct,
            mean_skill,
            mean_wealth,
            mean_belief,
            mean_loyalty,
            mean_info_flow,
            mean_education,
            mean_participation,
            mean_constraints,
            backslides_year: backslides_this_year,
            backslides_cum: self.backslides_total,
            backslides_failed_year: backslides_failed_this_year,
            backslides_failed_cum: self.backslides_failed_total,
            restorations_year: restorations_this_year,
            restorations_cum: self.restorations_total,
            mean_ic,
            mean_navy,
            mean_nc,
            inventions_year: self.inventions_this_year,
            inventions_cum: self.inventions_total,
        };
        self.stats.push(stat);
    }

    // -----------------------------------------------------------------------
    // Main loop
    // -----------------------------------------------------------------------

    fn run(mut self) -> WorldResult {
        let initial_pop = self.people.len() as u32;
        let initial_civs = self.civs.iter().filter(|c| c.alive).count() as u16;
        let y0 = self.rules.start_year;
        for k in 1..=self.years {
            let y = y0.saturating_add(k);
            self.run_year(y);
            if self.people.is_empty() {
                break;
            }
        }
        self.refresh_counts();
        self.recompute_means();
        // final snapshot if it was not just taken
        if self.collect_maps {
            let need_final = self.snapshots.last().map(|s| s.year).unwrap_or(0) < self.year;
            if need_final && self.snapshots.len() < self.rules.max_maps + 2 {
                let snap = self.make_snapshot(
                    self.year,
                    &format!("终局 / {} 年", self.year),
                    vec![format!(
                        "终局：{} 个文明存续，人口 {}",
                        self.civs.iter().filter(|c| c.alive).count(),
                        self.people.len()
                    )],
                );
                self.snapshots.push(snap);
            }
        }
        // final civ table
        let mut civs_final: Vec<CivFinal> = Vec::new();
        for c in &self.civs {
            let arch = &ARCHETYPES[c.archetype as usize];
            civs_final.push(CivFinal {
                id: c.id,
                name: c.name.clone(),
                archetype: arch.name.to_string(),
                alive: c.alive,
                founded: c.founded,
                ended: self.ended_year.get(c.id as usize).copied().flatten(),
                pop: c.pop,
                cells: c.territory,
                capital: c.capital,
                form: c.form_label(),
                level: c.polity_level().to_string(),
                regime: c.regime().to_string(),
                form_code: c.form_code(),
                creed: c.creed.clone(),
                stability: c.stability,
                legitimacy: c.legitimacy,
                inequality: c.inequality,
                elite_share: c.elite_share,
                cohesion: c.cohesion,
                tech: c.tech,
                tech_max: c.tech_max(),
                navy: c.navy,
                national_consciousness: c.national_consciousness,
                coastal_share: c.coastal_share,
                wars_won: c.wars_won,
                wars_lost: c.wars_lost,
                fission_count: c.fission_count,
                mean_drives: c.mean_drives,
                color: c.color,
            });
        }
        let alive: Vec<&Civ> = self.civs.iter().filter(|c| c.alive).collect();
        let largest = alive.iter().max_by_key(|c| c.pop).copied();
        let survivors: Vec<String> = alive.iter().map(|c| c.name.clone()).collect();
        let world_seed = derive(&[0u8; 32], "x", 0, 0); // placeholder, overwritten below
        let _ = world_seed;
        let mut comm_sum = 0f64;
        let mut comm_pairs = 0u32;
        let alive_idx: Vec<usize> = self.civs.iter().enumerate().filter(|(_, c)| c.alive).map(|(i, _)| i).collect();
        for a in 0..alive_idx.len() {
            for b in (a + 1)..alive_idx.len() {
                comm_sum += self.lang_comm(alive_idx[a], alive_idx[b]) as f64;
                comm_pairs += 1;
            }
        }
        let lang_mean_comm = if comm_pairs > 0 { (comm_sum / comm_pairs as f64) as f32 } else { 1.0 };
        let lf_name = self
            .lingua_franca
            .and_then(|l| self.langs.get(l as usize).map(|x| x.name.clone()))
            .unwrap_or_default();
        let summary = WorldSummary {
            world: self.world_idx,
            world_seed_hex: String::new(),
            initial_pop,
            final_pop: self.people.len() as u32,
            peak_pop: self.peak_pop.max(self.people.len() as u32),
            years_run: self.year.saturating_sub(self.rules.start_year),
            initial_civs,
            final_civs: alive.len() as u16,
            births: self.births_total,
            deaths: self.deaths_total,
            war_deaths: self.cum_war_deaths,
            famine_deaths: self.cum_famine_deaths,
            epidemic_deaths: self.cum_epidemic_deaths,
            wars_started: self.wars_started,
            annexations: self.annexations,
            fissions: self.fissions,
            unifications: self.unifications,
            tech_max: alive.iter().map(|c| c.tech_max()).fold(0.0, f32::max),
            tech_sum: alive.iter().map(|c| c.tech_sum()).sum(),
            unified_year: self.unified_year,
            survivors: survivors.join("、"),
            largest_civ: largest.map(|c| c.name.clone()).unwrap_or_default(),
            largest_pop: largest.map(|c| c.pop).unwrap_or(0),
            largest_cells: largest.map(|c| c.territory).unwrap_or(0),
            langs_final: self.langs.iter().filter(|l| l.alive).count() as u16,
            lang_mean_comm,
            lingua_franca: lf_name,
            lang_extinct: self.langs_extinct,
            inventions_total: self.inventions_total,
            mean_education_final: alive.iter().map(|c| c.education).sum::<f32>()
                / (alive.len().max(1) as f32),
            mean_participation_final: alive.iter().map(|c| c.participation).sum::<f32>()
                / (alive.len().max(1) as f32),
            mean_constraints_final: alive.iter().map(|c| c.constraints).sum::<f32>()
                / (alive.len().max(1) as f32),
            backslides_total: self.backslides_total,
            backslides_failed_total: self.backslides_failed_total,
            restorations_total: self.restorations_total,
            mean_ic_final: alive.iter().map(|c| c.institutional_capital).sum::<f32>()
                / (alive.len().max(1) as f32),
            mean_navy_final: alive.iter().map(|c| c.navy).sum::<f32>()
                / (alive.len().max(1) as f32),
            mean_nc_final: alive.iter().map(|c| c.national_consciousness).sum::<f32>()
                / (alive.len().max(1) as f32),
        };
        let final_pop = self.people.len() as u32;
        let life_data = if self.life.enabled {
            Some(self.life.finish(
                self.world_idx,
                self.year,
                initial_pop,
                final_pop,
                self.births_total,
                self.deaths_total,
            ))
        } else {
            None
        };
        WorldResult {
            world: self.world_idx,
            summary,
            stats: self.stats,
            events: self.events,
            civs_final,
            maps: self.snapshots,
            map_w: self.wmap.w,
            map_h: self.wmap.h,
            terrain: self.wmap.terrain,
            river: self.wmap.river,
            seed_encoding: String::new(),
            decoded_seed: String::new(),
            life: life_data,
            langs: self.langs,
        }
    }

    fn run_year(&mut self, y: u16) {
        self.year = y;
        self.war_dead_this_year = 0;
        self.inventions_this_year = 0;
        self.famine_dead_this_year = 0;
        self.epidemic_dead_this_year = 0;
        self.bithed_this_year = 0;
        self.died_this_year = 0;
        self.backslides_this_year = 0;
        self.backslides_failed_this_year = 0;
        self.restorations_this_year = 0;
        self.refresh_at_war();
        if self.rules.language {
            self.language_drift();
        }
        let event_start = self.events.len();
        let mut pending: Vec<Event> = Vec::new();
        let n_civs = self.civs.len();
        let n_cells = self.wmap.w * self.wmap.h;

        // 1. climate per civ
        for c in 0..n_civs {
            if !self.civs[c].alive {
                continue;
            }
            let h = 1.0
                + self.rules.climate_amp * 0.65 * self.rng.normal()
                + 0.02 * self.rng.normal();
            let h = h.clamp(0.55, 1.35);
            self.civs[c].harvest_mod = h as f32;
            if h < 0.78 && self.rng.chance(0.55) {
                let cname = self.civs[c].name.clone();
                pending.push(ev(
                    y,
                    "drought",
                    2,
                    false,
                    Some(c as u16),
                    None,
                    None,
                    None,
                    format!("{cname} 遭遇旱涝/歉收，收成只有常年的 {:.0}%", h * 100.0),
                ));
            }
        }

        // 2. pass A: cell aggregates + research
        self.cell_pop.fill(0);
        self.cell_work.fill(0.0);
        self.cell_cons.fill(0.0);
        let mut aggs = vec![Agg::default(); n_civs];
        for p in &self.people {
            if !p.alive() || p.civ as usize >= n_civs {
                continue;
            }
            let c = p.civ as usize;
            let ci = p.y as usize * self.wmap.w + p.x as usize;
            self.cell_pop[ci] = self.cell_pop[ci].saturating_add(1);
            // F: skill is centred on an experienced worker (skill≈20 => 1.0); raw all-person
            // mean skill is low because children/entrants are included, so do NOT use skill/100 directly.
            let skill_mul = (1.0 + 0.35 * ((p.skill as f32 - 20.0) / 100.0)).clamp(0.75, 1.25);
            let work = ROLE_WORK[p.role as usize] * skill_mul;
            self.cell_work[ci] += work;
            self.cell_cons[ci] += if p.age < 14 { 0.55 } else { 1.0 };
            if p.role != ROLE_CHILD {
                let cur = p.drives[T_CURIOSITY] as f32 / 100.0;
                let base = ROLE_RESEARCH[p.role as usize] * (0.5 + 0.8 * cur) * skill_mul;
                let mut w = [0.0f32; N_TECH];
                w[TECH_AGRI] = 0.22
                    + if p.role == ROLE_FARMER { 0.10 } else { 0.0 }
                    + if p.role == ROLE_ARTISAN { 0.08 } else { 0.0 };
                w[TECH_MIL] = 0.12
                    + 0.22 * (p.drives[T_TERRITORY] as f32 / 100.0)
                    + 0.10 * (p.drives[T_XENO] as f32 / 100.0)
                    + if p.role == ROLE_WARRIOR { 0.16 } else { 0.0 }
                    + if p.role == ROLE_ARTISAN { 0.08 } else { 0.0 };
                w[TECH_INFO] = 0.18
                    + 0.22 * cur
                    + if p.role == ROLE_SCHOLAR { 0.28 } else { 0.0 }
                    + if p.role == ROLE_PRIEST { 0.08 } else { 0.0 };
                w[TECH_ADMIN] = 0.18
                    + 0.22 * (p.drives[T_PURITY] as f32 / 100.0)
                    + if p.role == ROLE_ELITE { 0.20 } else { 0.0 }
                    + if p.role == ROLE_MERCHANT { 0.12 } else { 0.0 };
                w[TECH_HEALTH] = 0.12
                    + 0.15 * (p.drives[T_SELF] as f32 / 100.0)
                    + if p.role == ROLE_ARTISAN { 0.15 } else { 0.0 };
                w[TECH_NAV] = 0.10
                    + 0.20 * cur
                    + if p.role == ROLE_MERCHANT { 0.20 } else { 0.0 };
                let ws: f32 = w.iter().sum();
                for d in 0..N_TECH {
                    aggs[c].research[d] += base * w[d] / ws;
                }
            }
        }

        // 3. food, carrying capacity, store, product ratio, dev growth
        let agri: Vec<f32> = self.civs.iter().map(|c| c.tech[TECH_AGRI]).collect();
        let harvest: Vec<f32> = self.civs.iter().map(|c| c.harvest_mod).collect();
        let mut prod = vec![0f64; n_civs];
        let mut cons = vec![0f64; n_civs];
        let mut carry = vec![0f64; n_civs];
        for i in 0..n_cells {
            let o = self.wmap.owner[i];
            if o == 0 {
                self.cell_carry[i] = 0.0;
                self.cell_pressure[i] = 0.0;
                continue;
            }
            let c = o as usize - 1;
            if c >= n_civs {
                continue;
            }
            let fert = self.wmap.fertility[i] as f64 / 255.0;
            let dev = self.wmap.dev[i] as f64;
            let cap = self.rules.cell_cap_base
                * fert
                * (1.0 + 0.22 * agri[c] as f64)
                * (1.0 + 0.004 * dev);
            let p = (self.cell_work[i] as f64 * self.rules.worker_output * (1.0 + 0.08 * agri[c] as f64))
                .min(cap)
                * harvest[c] as f64;
            self.cell_carry[i] = cap as f32;
            self.cell_pressure[i] = if cap > 0.0 {
                ((self.cell_pop[i] as f64) / cap).min(3.0) as f32
            } else {
                0.0
            };
            prod[c] += p;
            cons[c] += self.cell_cons[i] as f64;
            carry[c] += cap;
        }
        let mut surplus_ratio = vec![0f64; n_civs];
        for c in 0..n_civs {
            if !self.civs[c].alive || cons[c] <= 0.0 {
                self.civs[c].food_ratio = 1.0;
                continue;
            }
            let avail = self.civs[c].food_store + prod[c];
            let ratio = (avail / cons[c]).min(1.0);
            self.civs[c].food_ratio = ratio as f32;
            let new_store = (avail - cons[c]).max(0.0);
            let store_cap = 2.0 * cons[c];
            self.civs[c].food_store = new_store.min(store_cap);
            surplus_ratio[c] = ((prod[c] - cons[c]) / cons[c]).max(0.0);
        }
        // development growth on populated cells
        for i in 0..n_cells {
            let o = self.wmap.owner[i];
            if o == 0 || self.cell_pop[i] == 0 {
                continue;
            }
            let c = o as usize - 1;
            if c < n_civs && self.civs[c].food_ratio >= 0.95 {
                let add = 0.10 + 0.55 * surplus_ratio[c].min(1.0) + 0.03 * agri[c] as f64;
                let d = (self.wmap.dev[i] as f64 + add).min(100.0) as u8;
                self.wmap.dev[i] = d;
            }
        }

        // 4. pass B: individual actions
        let mut rng = self.rng.clone();
        let step = step_people(
            &mut self.people,
            &mut self.wmap.owner,
            self.wmap.w,
            self.wmap.h,
            &self.wmap.terrain,
            &self.cell_pressure,
            &self.civs,
            &self.rules,
            &mut rng,
            y,
            &mut self.next_id,
            &mut self.life,
        );
        self.rng = rng;
        self.people.retain(|p| p.alive());
        self.bithed_this_year = step.births;
        self.births_total += step.births;
        let dead = step.dead_age + step.dead_hunger;
        self.died_this_year += dead;
        self.deaths_total += dead;
        self.famine_dead_this_year += step.dead_hunger;
        self.cum_famine_deaths += step.dead_hunger;
        if step.migrants as u32 > (self.people.len() as u32 / 15).max(40) {
            let big = self
                .civs
                .iter()
                .filter(|c| c.alive)
                .max_by_key(|c| c.pop)
                .map(|c| c.name.clone())
                .unwrap_or_default();
            pending.push(ev(
                y,
                "migration_wave",
                2,
                false,
                None,
                None,
                None,
                None,
                format!(
                    "流动加剧：本年约 {} 人迁徙（以 {big} 周边最明显）",
                    step.migrants
                ),
            ));
        }

        // language: shift, speaker counts, lingua franca, Babel predicament
        if self.rules.language {
            self.language_after_step(y, &mut pending);
        }

        // 5. pass C + civ internal updates + tech
        self.update_civs(&aggs, y, &mut pending);

        // 6. internal events: famine, epidemics, great persons, revolts
        self.internal_events(y, &mut pending);

        // 7. diplomacy & war
        self.diplomacy(y, &mut pending);

        // 8. fission
        self.try_fission(y, &mut pending);

        // 9. refresh counts, extinction, unification
        self.refresh_counts();
        for c in 0..self.civs.len() {
            if self.civs[c].alive && self.civs[c].pop == 0 {
                self.civs[c].alive = false;
                self.ended_year[c] = Some(y);
                // release its territory to unowned land (so no zombie polity holds cells)
                let c1 = c as u16 + 1;
                for o in self.wmap.owner.iter_mut() {
                    if *o == c1 {
                        *o = 0;
                    }
                }
                self.civs[c].territory = 0;
                self.alliances
                    .retain(|&(x, y2)| x != c as u16 && y2 != c as u16);
                self.wars
                    .retain(|wr| wr.a != c as u16 && wr.b != c as u16);
                let nm = self.civs[c].name.clone();
                pending.push(ev(
                    y,
                    "civ_extinct",
                    5,
                    true,
                    Some(c as u16),
                    None,
                    None,
                    None,
                    format!("{nm} 绝嗣而亡，其土地重归无主，无人再记得它的名字"),
                ));
            }
        }
        // world unification event
        let alive_ids: Vec<usize> = self
            .civs
            .iter()
            .enumerate()
            .filter(|(_, c)| c.alive)
            .map(|(i, _)| i)
            .collect();
        if alive_ids.len() == 1 && self.unified_year.is_none() {
            self.unified_year = Some(y);
            self.unifications = self.unifications.saturating_add(1);
            let name = self.civs[alive_ids[0]].name.clone();
            pending.push(ev(
                y,
                "unification",
                5,
                true,
                Some(alive_ids[0] as u16),
                None,
                None,
                None,
                format!("{name} 统一了已知世界，地图上只剩一种颜色"),
            ));
        }
        self.peak_pop = self.peak_pop.max(self.people.len() as u32);
        self.life.snapshot(&self.people, y);

        // 10. record events
        let geo_this_year = pending.iter().any(|e| e.geo);
        if self.collect_events {
            self.events.extend(pending.iter().cloned());
        }

        // 11. map snapshot: reserve room for periodic maps; space out event maps
        if self.collect_maps {
            let periodic = self.rules.map_every > 0 && y % self.rules.map_every == 0;
            let is_final = y == self.years;
            let major = pending.iter().any(|e| {
                matches!(e.kind, "annex" | "unification" | "fission" | "civ_extinct")
            });
            let geo = pending.iter().any(|e| e.geo);
            let last_map = self.snapshots.last().map(|s| s.year).unwrap_or(0);
            let gap = y.saturating_sub(last_map);
            let want_geo = geo && ((major && gap >= 6) || gap >= 20);
            let periodic_left = if self.rules.map_every > 0 {
                ((self.years.saturating_sub(y)) / self.rules.map_every) as usize
            } else {
                0
            };
            let room_for_geo = self.snapshots.len() + periodic_left + 1 <= self.rules.max_maps;
            if periodic || is_final || (want_geo && room_for_geo) {
                let notes: Vec<String> = pending
                    .iter()
                    .filter(|e| e.geo || e.severity >= 4)
                    .take(7)
                    .map(|e| e.text.clone())
                    .collect();
                let title = if major {
                    "地缘剧变"
                } else if geo {
                    "战云密布"
                } else if is_final {
                    "终局"
                } else {
                    "百年格局"
                };
                let snap = self.make_snapshot(y, &format!("{title} / {} 年", y), notes);
                self.snapshots.push(snap);
            }
        }
        let _ = geo_this_year;

        // 12. stats
        self.push_stat(y);
    }

    fn update_civs(&mut self, aggs: &[Agg], y: u16, pending: &mut Vec<Event>) {
        let n = self.civs.len();
        let mut pop = vec![0u32; n];
        let mut role_counts = vec![[0u32; 9]; n];
        let mut dsum = vec![[0f64; N_TRAITS]; n];
        let mut dsq = vec![[0f64; N_TRAITS]; n];
        let mut ssum = vec![0f64; n];
        let mut wsum = vec![0f64; n];
        let mut bsum = vec![0f64; n];
        let mut lsum = vec![0f64; n];
        for p in &self.people {
            if !p.alive() || p.civ as usize >= n {
                continue;
            }
            let c = p.civ as usize;
            pop[c] += 1;
            role_counts[c][p.role as usize] += 1;
            ssum[c] += p.skill as f64;
            wsum[c] += p.wealth as f64;
            bsum[c] += p.belief as f64;
            lsum[c] += p.loyalty as f64;
            for t in 0..N_TRAITS {
                let v = p.drives[t] as f64;
                dsum[c][t] += v;
                dsq[c][t] += v * v;
            }
        }
        let mut cells = vec![0u16; n];
        for &o in &self.wmap.owner {
            if o > 0 {
                let c = o as usize - 1;
                if c < n {
                    cells[c] += 1;
                }
            }
        }
        let mut rng = self.rng.clone();
        for c in 0..n {
            if !self.civs[c].alive {
                continue;
            }
            let popc = pop[c];
            let rc = role_counts[c];
            self.civs[c].pop = popc;
            self.civs[c].territory = cells[c];
            self.civs[c].warriors = rc[ROLE_WARRIOR as usize];
            let elites = rc[ROLE_PRIEST as usize] + rc[ROLE_SCHOLAR as usize] + rc[ROLE_ELITE as usize];
            self.civs[c].elite_share = if popc > 0 {
                elites as f32 / popc as f32
            } else {
                0.0
            };
            // means / std
            let mut mean = [0f32; N_TRAITS];
            let mut std_sum = 0f32;
            if popc > 0 {
                for t in 0..N_TRAITS {
                    let m = dsum[c][t] / popc as f64;
                    let var = (dsq[c][t] / popc as f64 - m * m).max(0.0);
                    mean[t] = m as f32;
                    std_sum += var.sqrt() as f32;
                }
            } else {
                mean = self.civs[c].mean_drives;
            }
            self.civs[c].mean_drives = mean;
            self.civs[c].trait_std = std_sum / N_TRAITS as f32;
            if popc > 0 {
                let pc = popc as f64;
                self.civs[c].mean_skill = (ssum[c] / pc) as f32;
                self.civs[c].mean_wealth = (wsum[c] / pc) as f32;
                self.civs[c].mean_belief = (bsum[c] / pc) as f32;
                self.civs[c].mean_loyalty = (lsum[c] / pc) as f32;
            }
            // F: info_flow computed before legitimacy so it feeds current-year decisions
            let ally_n0 = self
                .alliances
                .iter()
                .filter(|&&(x, y2)| x == c as u16 || y2 == c as u16)
                .count() as f32;
            let info_now = self.civs[c].tech[TECH_INFO] * 12.5;
            self.civs[c].info_flow =
                clampf(info_now * 0.9 + ally_n0 * 5.0 + mean[T_CURIOSITY] * 0.2, 0.0, 100.0);

            let arch_stab = ARCHETYPES[self.civs[c].archetype as usize].stability;
            let identity_on = self.rules.identity;
            let navy_on = self.rules.navy;
            let civ = &mut self.civs[c];
            let food_pct = civ.food_ratio * 100.0;

            // C4: 国家民族意识（NC）——由个体实例数据（loyalty/belief/skill/info/education/语言统一）维护的存量；
            // 不维护会衰减；战争/粮荒额外损耗；不做血统/本质论。
            if identity_on {
                let lang_unity = (1.0 - 0.7 * civ.lang_frac) * (0.5 + 0.5 * civ.lang_comm);
                let target_nc = clampf(
                    0.30 * civ.mean_loyalty
                        + 0.22 * civ.mean_belief
                        + 0.16 * civ.info_flow
                        + 0.10 * civ.education
                        + 0.08 * civ.cohesion
                        + 0.08 * (lang_unity * 100.0)
                        + 0.06 * (100.0 - civ.inequality),
                    0.0,
                    100.0,
                );
                civ.national_consciousness = lerp(civ.national_consciousness, target_nc, 0.02);
                civ.national_consciousness = (civ.national_consciousness - 0.12).max(0.0);
                if civ.at_war || civ.food_ratio < 0.85 {
                    civ.national_consciousness = (civ.national_consciousness - 0.35).max(0.0);
                }
            } else {
                civ.national_consciousness = 0.0;
            }
            // C4: 海军——由沿海领土占比/航海技术/信息/财富/技能维护的存量；不维护衰减；战争/粮荒额外损耗。
            if navy_on {
                let nav_norm = (civ.tech[TECH_NAV] / 8.0).clamp(0.0, 1.0) * 100.0;
                // C4.1: 海军不能脱离人口/港口规模——54 人的岛国不可能有 39 分海军；
                // 容量系数 sqrt(pop/20000)，10 万人口≈1，54 人≈0.05。
                let navy_cap = (civ.pop as f32 / 20_000.0).sqrt().clamp(0.05, 1.0);
                let target_navy = clampf(
                    (0.35 * nav_norm
                        + 0.30 * civ.coastal_share * 100.0
                        + 0.15 * civ.info_flow
                        + 0.10 * civ.mean_wealth
                        + 0.10 * civ.mean_skill)
                        * navy_cap,
                    0.0,
                    100.0,
                );
                civ.navy = lerp(civ.navy, target_navy, 0.012);
                civ.navy = (civ.navy - 0.05).max(0.0);
                if civ.at_war || civ.food_ratio < 0.85 {
                    civ.navy = (civ.navy - 0.25).max(0.0);
                }
            } else {
                civ.navy = 0.0;
            }

            // culture drift + trend
            for t in 0..N_TRAITS {
                let mut v = civ.culture[t] + civ.trend[t] + (rng.normal() as f32) * 0.12;
                v = clampf(v, 0.0, 100.0);
                civ.culture[t] = 0.985 * v + 0.015 * mean[t];
            }

            // institutional axes
            let target_hier = 0.32 * mean[T_PURITY]
                + 0.24 * mean[T_TERRITORY]
                + 0.22 * mean[T_MEMORY]
                + 0.22 * mean[T_INGROUP];
            let target_sacred = 0.55 * mean[T_RELIGIOSITY] + 0.45 * mean[T_ZEAL];
            let target_open = 0.42 * mean[T_CURIOSITY]
                + 0.28 * (100.0 - mean[T_XENO])
                + 0.16 * (100.0 - mean[T_PURITY])
                + 0.14 * (100.0 - mean[T_RISK]);
            let admin = civ.tech[TECH_ADMIN] * 12.5;
            let info = civ.tech[TECH_INFO] * 12.5;
            let war_pull = if civ.at_war { 65.0 } else { 38.0 };
            let target_cent = (0.33 * target_hier
                + 0.33 * admin
                + 0.16 * mean[T_INGROUP]
                + 0.10 * war_pull
                + 0.08 * info)
                .clamp(0.0, 100.0);
            civ.hierarchy = lerp(civ.hierarchy, target_hier, 0.08);
            civ.sacred = lerp(civ.sacred, target_sacred, 0.08);
            civ.openness = lerp(civ.openness, target_open, 0.08);
            civ.centralization = lerp(civ.centralization, target_cent, 0.06);

            // C: 参与/约束两轴（慢变量；默认开启，--no-participation 关闭时保持初值/不反馈）
            if self.rules.participation {
                let wealth01 = (civ.mean_wealth * 3.0).clamp(0.0, 100.0);
                // 参与：教育/信息/开放/合法性/财富推动；不平等/精英俘获/过高集权压制
                // C3 hysteresis：成功倒车次数越多，参与/约束的恢复目标被“伤痕”压低（可逆但更慢）
                let scar = (civ.backslides as f32 * 10.0).min(30.0);
                let target_part = clampf(
                    0.38 * civ.education
                        + 0.24 * info
                        + 0.14 * civ.openness
                        + 0.10 * civ.legitimacy
                        + 0.08 * wealth01
                        - 0.16 * civ.inequality
                        - 0.10 * (civ.centralization - 50.0).max(0.0)
                        - 0.10 * (civ.elite_share * 100.0)
                        - scar,
                    0.0,
                    100.0,
                );
                civ.participation = lerp(civ.participation, target_part, 0.012);
                // 约束：参与/教育/信息/合法性推动；精英俘获压制
                let target_cons = clampf(
                    0.35 * civ.participation
                        + 0.25 * civ.education
                        + 0.20 * info
                        + 0.12 * civ.legitimacy
                        + 0.08 * (civ.mean_belief - 50.0)
                        - 0.15 * (civ.elite_share * 100.0)
                        - 0.8 * scar,
                    0.0,
                    100.0,
                );
                civ.constraints = lerp(civ.constraints, target_cons, 0.010);

                // C3: 制度资本 IC——教育/信息/约束/合法性/低不平等维护；精英与高集权侵蚀；
                // 每年有维护衰减（不投入就掉）；倒车会重创 IC。
                let target_ic = clampf(
                    0.30 * civ.education
                        + 0.24 * info
                        + 0.20 * civ.constraints
                        + 0.14 * civ.legitimacy
                        + 0.08 * (100.0 - civ.inequality)
                        + 0.04 * civ.participation
                        - 0.12 * (civ.elite_share * 100.0)
                        - 0.04 * (civ.centralization - 55.0).max(0.0),
                    0.0,
                    100.0,
                );
                civ.institutional_capital = lerp(civ.institutional_capital, target_ic, 0.008);
                // 维护成本：制度资本每年自然折旧；危机年份额外损耗
                civ.institutional_capital = (civ.institutional_capital - 0.02).max(0.0);
                if civ.at_war || civ.food_ratio < 0.85 {
                    civ.institutional_capital = (civ.institutional_capital - 0.25).max(0.0);
                }

                // C2/C3: 再民主化——曾经倒车、后来重新跨过代议制门槛的政体
                let is_rep_now = civ.regime() == "代议制";
                if is_rep_now && !civ.was_representative && civ.backslides > 0 {
                    civ.restorations = civ.restorations.saturating_add(1);
                    self.restorations_total = self.restorations_total.saturating_add(1);
                    self.restorations_this_year = self.restorations_this_year.saturating_add(1);
                    let cname = civ.name.clone();
                    pending.push(ev(
                        y,
                        "restoration",
                        4,
                        false,
                        Some(c as u16),
                        None,
                        None,
                        None,
                        format!(
                            "{cname} 重新建立代议制：参与 {:.0}、约束 {:.0}，在倒车后再次跨过门槛",
                            civ.participation, civ.constraints
                        ),
                    ));
                }
                civ.was_representative = is_rep_now;
            }

            // Babel penalty: a polity holding many tongues it cannot speak together
            let lang_pen = civ.lang_frac * (0.55 + 0.45 * (1.0 - civ.lang_comm)) * 22.0;
            let target_legit = 26.0
                + 0.28 * civ.sacred
                + 0.20 * admin
                + 0.20 * food_pct
                + 0.10 * (100.0 - civ.inequality)
                + 0.12 * info
                + 0.10 * (civ.mean_belief - 50.0)
                + 0.08 * (civ.mean_loyalty - 50.0)
                + 0.06 * (civ.info_flow - 50.0)
                + if identity_on { 0.05 * (civ.national_consciousness - 50.0) } else { 0.0 }
                + if self.rules.participation {
                    0.10 * (civ.participation - 50.0) + 0.08 * (civ.constraints - 50.0)
                } else {
                    0.0
                }
                + if civ.at_war { 0.0 } else { 4.0 }
                - lang_pen;
            civ.legitimacy = lerp(civ.legitimacy, clampf(target_legit, 0.0, 100.0), 0.07);

            let target_ineq = 0.34 * (civ.elite_share * 100.0)
                + 0.26 * mean[T_HOARD]
                + 0.20 * civ.hierarchy
                + 0.20 * (100.0 - food_pct);
            civ.inequality = lerp(civ.inequality, clampf(target_ineq, 0.0, 100.0), 0.08);

            let target_coh = clampf(
                100.0 - civ.trait_std * 2.4 + info * 0.25 + 10.0 * (1.0 - mean[T_XENO] / 100.0)
                    + 0.06 * (civ.mean_loyalty - 50.0)
                    + 0.04 * (civ.mean_belief - 50.0)
                    + if identity_on { 0.07 * (civ.national_consciousness - 50.0) } else { 0.0 }
                    + if self.rules.participation {
                        0.05 * (civ.constraints - 50.0)
                            - 0.05 * (civ.participation - 55.0).max(0.0) * (1.0 - civ.constraints / 100.0)
                    } else {
                        0.0
                    }
                    - lang_pen,
                0.0,
                100.0,
            );
            civ.cohesion = lerp(civ.cohesion, target_coh, 0.07);

            let target_stab = 0.34 * civ.legitimacy
                + 0.24 * civ.cohesion
                + 0.14 * (100.0 - civ.inequality)
                + 0.18 * arch_stab
                + 0.10 * (100.0 - (civ.trait_std * 2.0).min(100.0))
                + if identity_on { 0.12 * (civ.national_consciousness - 50.0) } else { 0.0 };
            civ.stability = lerp(civ.stability, clampf(target_stab, 0.0, 100.0), 0.06);

            // E: education stock (0-100): rises with information/administration/wealth/skill
            let target_edu = clampf(
                4.0 + 5.5 * civ.tech[TECH_INFO] + 4.0 * civ.tech[TECH_ADMIN]
                    + 0.20 * civ.mean_wealth + 0.08 * civ.mean_skill,
                0.0,
                100.0,
            );
            civ.education = lerp(civ.education, target_edu, 0.025);
            let edu_mul = 0.85 + 0.35 * (civ.education / 100.0);

            // research -> tech (E: NO upper level cap; costs keep rising linearly)
            let pop_scale = ((20000.0 / (popc.max(100) as f64)).sqrt()).clamp(0.15, 2.5) as f32;
            let mut new_levels: Vec<(usize, i32)> = Vec::new();
            for d in 0..N_TECH {
                civ.research[d] += aggs[c].research[d] * pop_scale * self.rules.tech_rate as f32 * edu_mul;
                loop {
                    let lvl = civ.tech[d].floor() as i32;
                    let cost = (self.rules.tech_cost_base
                        + self.rules.tech_cost_step * lvl as f64
                        + self.rules.tech_cost_quad * (lvl as f64) * (lvl as f64))
                        as f32;
                    if civ.research[d] < cost {
                        break;
                    }
                    civ.research[d] -= cost;
                    civ.tech[d] = (lvl + 1) as f32;
                    new_levels.push((d, lvl + 1));
                }
            }
            if !new_levels.is_empty() {
                let cname = civ.name.clone();
                for (d, lvl) in new_levels {
                    pending.push(ev(
                        y,
                        "tech",
                        3,
                        false,
                        Some(c as u16),
                        None,
                        None,
                        None,
                        format!(
                            "{cname} 在{}上取得突破：{}",
                            TECH_CN[d],
                            tech_name(d, lvl)
                        ),
                    ));
                }
            }

            // secularization milestone
            if !civ.flag_secularized
                && mean[T_RELIGIOSITY] < 42.0
                && civ.tech[TECH_INFO] >= 1.0
                && y >= 30
            {
                civ.flag_secularized = true;
                civ.legitimacy = (civ.legitimacy - 5.0).max(0.0);
                civ.culture[T_CURIOSITY] = (civ.culture[T_CURIOSITY] + 2.0).min(100.0);
                let cname = civ.name.clone();
                pending.push(ev(
                    y,
                    "secularization",
                    4,
                    false,
                    Some(c as u16),
                    None,
                    None,
                    None,
                    format!(
                        "{cname} 的信仰均值跌破 42：世俗化浪潮出现，{cname} 的合法性开始更多依赖制度与民生，而非神意"
                    ),
                ));
            }
            // occasionally bump trend from info/development: slow secularization after writing
            if civ.tech[TECH_INFO] >= 2.0 && civ.trend[T_RELIGIOSITY] > -0.015 {
                civ.trend[T_RELIGIOSITY] -= 0.0004;
                civ.trend[T_ZEAL] -= 0.0003;
            }
        }
        self.rng = rng;
    }

    fn internal_events(&mut self, y: u16, pending: &mut Vec<Event>) {
        let n = self.civs.len();
        for c in 0..n {
            if !self.civs[c].alive {
                continue;
            }
            let cname = self.civs[c].name.clone();
            let pop = self.civs[c].pop;
            let ratio = self.civs[c].food_ratio;
            let health = self.civs[c].tech[TECH_HEALTH];
            let info = self.civs[c].tech[TECH_INFO];
            let arch_idx = self.civs[c].archetype as usize;

            // famine / food crisis event (hunger deaths themselves are counted in person step)
            if ratio < 0.80 && y.saturating_sub(self.civs[c].last_famine_year) >= 8 {
                self.civs[c].last_famine_year = y;
                let sev = if ratio < 0.50 { 5 } else if ratio < 0.65 { 4 } else { 3 };
                pending.push(ev(
                    y,
                    "famine",
                    sev,
                    false,
                    Some(c as u16),
                    None,
                    None,
                    None,
                    format!(
                        "{cname} 遭遇粮荒：粮食只够 {:.0}% 的人口，饥饿与流民开始蔓延",
                        ratio * 100.0
                    ),
                ));
                self.civs[c].legitimacy = (self.civs[c].legitimacy - 6.0).max(0.0);
                self.civs[c].stability = (self.civs[c].stability - 4.0).max(0.0);
            }

            // epidemic
            if pop > 200 {
                let p = (0.0032
                    * self.rules.event_rate
                    * (0.35 + pop as f64 / 60000.0)
                    * (1.0 - 0.085 * health as f64)
                    * (1.0 + 0.01 * info as f64))
                    .min(0.07);
                if y.saturating_sub(self.civs[c].last_epidemic_year) >= 6 && self.rng.chance(p) {
                    let frac = 0.035 + 0.06 * self.rng.f64();
                    let killed = self.kill_fraction(c, frac, "瘟疫", y);
                    self.civs[c].last_epidemic_year = y;
                    self.epidemic_dead_this_year += killed;
                    self.cum_epidemic_deaths += killed;
                    self.civs[c].legitimacy = (self.civs[c].legitimacy - 7.0).max(0.0);
                    self.civs[c].stability = (self.civs[c].stability - 5.0).max(0.0);
                    pending.push(ev(
                        y,
                        "epidemic",
                        4,
                        false,
                        Some(c as u16),
                        None,
                        None,
                        None,
                        format!(
                            "{cname} 爆发瘟疫，约 {killed} 人死亡（{:.1}% 人口）",
                            frac * 100.0
                        ),
                    ));
                }
            }

            // great person
            let pg = 0.016 * self.rules.event_rate;
            if pop > 150 && self.rng.chance(pg) {
                if let Some(pi) = self.pick_person_of_civ(c as u16) {
                    let kind = self.rng.range_usize(4);
                    let pname = gen_person_name(&mut self.rng);
                    let (role, delta_trait, base_title, extra):
                        (u8, usize, &'static str, &'static str) = match kind {
                        0 => (ROLE_PRIEST, T_RELIGIOSITY, "先知", "信仰复兴，追随者日众"),
                        1 => (ROLE_WARRIOR, T_TERRITORY, "战魁", "尚武之气大涨，边境不宁"),
                        2 => (ROLE_SCHOLAR, T_CURIOSITY, "智者", "好奇与求知之风盛行"),
                        _ => (ROLE_ELITE, T_PURITY, "铁腕首领", "秩序与等级被重新强化"),
                    };
                    let age_now = self.people[pi].age;
                    // 神权/王权社会允许“圣童/神童/幼主”：孩子保留孩童角色，不直接当成年祭司/学者使唤；
                    // 长者同理保留长者角色。成年（14–59）才转换角色。
                    let title = if age_now < 14 {
                        match kind {
                            0 => "圣童",
                            1 => "少年勇士",
                            2 => "神童",
                            _ => "幼主",
                        }
                    } else {
                        base_title
                    };
                    {
                        let p = &mut self.people[pi];
                        if (14..=59).contains(&age_now) {
                            p.role = role;
                        }
                        p.drives[delta_trait] = p.drives[delta_trait].saturating_add(22).min(100);
                        p.drives[T_ZEAL] = p.drives[T_ZEAL].saturating_add(8).min(100);
                        p.flags |= FLAG_NOTABLE;
                    }
                    self.civs[c].legitimacy = (self.civs[c].legitimacy + 4.0).min(100.0);
                    self.civs[c].stability = (self.civs[c].stability + 2.0).min(100.0);
                    if kind == 2 {
                        self.civs[c].research[TECH_INFO] += 40.0;
                        self.civs[c].research[TECH_AGRI] += 25.0;
                    }
                    if kind == 1 {
                        self.civs[c].research[TECH_MIL] += 35.0;
                    }
                    let notable_person = self.people[pi];
                    self.life.add_notable(&notable_person, y, title);
                    pending.push(ev(
                        y,
                        "great_person",
                        3,
                        false,
                        Some(c as u16),
                        None,
                        None,
                        None,
                        format!(
                            "{cname} 出现{title}「{pname}」：{extra}{}",
                            if age_now < 14 { "（以孩童之身被奉为圣童/神童，成年后才正式担任角色）" } else if age_now >= 60 { "（长者贤者，不改变长者身份）" } else { "" }
                        ),
                    ));
                }
            }

            // C: 危机让步 / 镇压（合法性低或战时压力 → 让步或镇压；教育/信息/约束越高越可能让步）
            if self.rules.participation && self.civs[c].pop > 180 {
                // 危机触发：合法性低、战时压力、粮荒、或高不平等
                let crisis = self.civs[c].legitimacy < 42.0
                    || (self.civs[c].at_war && self.civs[c].legitimacy < 56.0)
                    || self.civs[c].food_ratio < 0.80
                    || self.civs[c].inequality > 60.0;
                let p_crisis = if crisis {
                    0.022 * self.rules.event_rate
                } else {
                    0.0
                };
                if self.c_rng.chance(p_crisis) {
                    let edu = self.civs[c].education as f64;
                    let inf = self.civs[c].tech[TECH_INFO] as f64;
                    let con = self.civs[c].constraints as f64;
                    let part = self.civs[c].participation as f64;
                    let p_concede = (0.18 + 0.004 * edu + 0.004 * inf + 0.004 * con + 0.003 * part)
                        .clamp(0.05, 0.85);
                    if self.c_rng.chance(p_concede) {
                        self.civs[c].participation = (self.civs[c].participation + 5.0).min(100.0);
                        self.civs[c].constraints = (self.civs[c].constraints + 4.0).min(100.0);
                        self.civs[c].legitimacy = (self.civs[c].legitimacy + 3.0).min(100.0);
                        self.civs[c].stability = (self.civs[c].stability + 2.0).min(100.0);
                        pending.push(ev(
                            y,
                            "concession",
                            4,
                            false,
                            Some(c as u16),
                            None,
                            None,
                            None,
                            format!(
                                "{cname} 在危机中作出让步：参与/约束上升（参与 {:.0}→{:.0}，约束 {:.0}→{:.0}），合法性回升",
                                part,
                                self.civs[c].participation,
                                con,
                                self.civs[c].constraints
                            ),
                        ));
                    } else {
                        self.civs[c].participation = (self.civs[c].participation - 3.0).max(0.0);
                        self.civs[c].constraints = (self.civs[c].constraints - 1.5).max(0.0);
                        self.civs[c].legitimacy = (self.civs[c].legitimacy - 2.0).max(0.0);
                        self.civs[c].stability = (self.civs[c].stability - 3.0).max(0.0);
                        pending.push(ev(
                            y,
                            "repression",
                            4,
                            false,
                            Some(c as u16),
                            None,
                            None,
                            None,
                            format!(
                                "{cname} 在危机中选择镇压：参与下降（{:.0}→{:.0}），约束略降，起义/分裂风险上升",
                                part,
                                self.civs[c].participation
                            ),
                        ));
                    }
                }
            }

            // C3: 倒车——全部由函数/概率决定（不是状态机/事件卡）：
            //   risk  = 精英+不平等+战争+粮荒+低合法性+参与 − 制度资本 IC 的抑制
            //   p_succ= 基础 − IC + 精英/不平等/危机 − 约束
            //   type  = 寡头 / 强人 / 神权 / 封建 的连续权重（谁高谁更可能）
            // 成功：regime 回退 + 精英固化/hysteresis + IC 重创；失败：短期震荡，不换 regime。
            if self.rules.participation && self.rules.backslide {
                let is_rep = self.civs[c].regime() == "代议制" || self.civs[c].was_representative;
                let high_part = self.civs[c].participation >= 58.0 && self.civs[c].constraints >= 48.0;
                let since = y.saturating_sub(self.civs[c].last_backslide_year);
                if (is_rep || high_part) && self.civs[c].pop > 300 && since >= 40 {
                    let elite = (self.civs[c].elite_share * 100.0) as f64;
                    let ineq = self.civs[c].inequality as f64;
                    let war = if self.civs[c].at_war { 1.0 } else { 0.0 };
                    let food = if self.civs[c].food_ratio < 0.85 { 1.0 } else { 0.0 };
                    let legit_low = if self.civs[c].legitimacy < 50.0 { 1.0 } else { 0.0 };
                    let part = self.civs[c].participation as f64;
                    let cons = self.civs[c].constraints as f64;
                    let ic = self.civs[c].institutional_capital as f64;
                    let sacred = self.civs[c].sacred as f64;
                    let cent = self.civs[c].centralization as f64;
                    let rel = self.civs[c].mean_drives[T_RELIGIOSITY] as f64;
                    let risk = 0.5
                        + 0.04 * elite
                        + 0.015 * ineq
                        + 0.8 * war
                        + 0.8 * food
                        + 0.6 * legit_low
                        + 0.006 * part;
                    // 年概率：约 0.00026 * risk；IC 越高越难倒车（但危机/精英仍能穿透）
                    let ic_guard = (1.0 - 0.006 * ic).max(0.35);
                    let p_back = 0.0009 * self.rules.event_rate * risk * ic_guard;
                    if self.c_rng.chance(p_back) {
                        let p_succ = (0.65 - 0.006 * ic + 0.004 * elite + 0.004 * ineq
                            + 0.30 * war + 0.30 * food + 0.25 * legit_low - 0.003 * cons)
                            .clamp(0.05, 0.90);
                        let oldpart = self.civs[c].participation;
                        let oldcons = self.civs[c].constraints;
                        if self.c_rng.chance(p_succ) {
                            // 类型权重：连续函数；不是预置路径
                            let w_olig = (0.04 * elite + 0.015 * ineq
                                + 0.25 * (100.0 - ic) / 100.0 + 0.15 * (100.0 - cons) / 100.0)
                                .max(0.02);
                            let w_strong = (1.0 * war + 1.0 * food + 0.8 * legit_low
                                + 0.012 * cent + 0.30 * (100.0 - ic) / 100.0)
                                .max(0.02);
                            let w_theo = (0.035 * sacred + 0.7 * legit_low
                                + 0.3 * rel / 100.0 + 0.15 * (100.0 - ic) / 100.0)
                                .max(0.02);
                            let w_feudal = (1.2 * ((60.0 - cent).max(0.0) / 60.0)
                                + 0.03 * elite + 0.35 * war + 0.20 * (100.0 - ic) / 100.0
                                + 0.40 * ((ineq - 40.0).max(0.0) / 40.0))
                                .max(0.02);
                            let total = w_olig + w_strong + w_theo + w_feudal;
                            let mut r = self.c_rng.f64() * total;
                            let mode = if r < w_olig {
                                "寡头/门阀反扑"
                            } else {
                                r -= w_olig;
                                if r < w_strong {
                                    "强人/军人政变"
                                } else {
                                    r -= w_strong;
                                    if r < w_theo { "神权反弹" } else { "封建化/豪强割据" }
                                }
                            };
                            let r1 = self.c_rng.f64();
                            let r2 = self.c_rng.f64();
                            let r3 = self.c_rng.f64();
                            match mode {
                                "寡头/门阀反扑" => {
                                    let dp = 12.0 + 8.0 * r1 as f32;
                                    let dc = 8.0 + 6.0 * r2 as f32;
                                    let dcent = 2.0 + 5.0 * r3 as f32;
                                    self.civs[c].participation = (self.civs[c].participation - dp).max(0.0);
                                    self.civs[c].constraints = (self.civs[c].constraints - dc).max(0.0);
                                    self.civs[c].centralization = (self.civs[c].centralization + dcent).min(100.0);
                                    self.civs[c].inequality = (self.civs[c].inequality + 3.0).min(100.0);
                                    self.civs[c].legitimacy = (self.civs[c].legitimacy - 5.0).max(0.0);
                                    self.civs[c].stability = (self.civs[c].stability - 4.0).max(0.0);
                                    self.civs[c].institutional_capital = (self.civs[c].institutional_capital - 18.0).max(0.0);
                                }
                                "强人/军人政变" => {
                                    let dp = 18.0 + 10.0 * r1 as f32;
                                    let dc = 12.0 + 8.0 * r2 as f32;
                                    let dcent = 10.0 + 8.0 * r3 as f32;
                                    self.civs[c].participation = (self.civs[c].participation - dp).max(0.0);
                                    self.civs[c].constraints = (self.civs[c].constraints - dc).max(0.0);
                                    self.civs[c].centralization = (self.civs[c].centralization + dcent).min(100.0);
                                    self.civs[c].legitimacy = (self.civs[c].legitimacy - 5.0).max(0.0);
                                    self.civs[c].stability = (self.civs[c].stability - 5.0).max(0.0);
                                    self.civs[c].institutional_capital = (self.civs[c].institutional_capital - 22.0).max(0.0);
                                }
                                "神权反弹" => {
                                    let dp = 12.0 + 8.0 * r1 as f32;
                                    let dc = 10.0 + 6.0 * r2 as f32;
                                    self.civs[c].participation = (self.civs[c].participation - dp).max(0.0);
                                    self.civs[c].constraints = (self.civs[c].constraints - dc).max(0.0);
                                    self.civs[c].sacred = (self.civs[c].sacred + 6.0).min(100.0);
                                    self.civs[c].legitimacy = (self.civs[c].legitimacy - 4.0).max(0.0);
                                    self.civs[c].stability = (self.civs[c].stability - 4.0).max(0.0);
                                    self.civs[c].institutional_capital = (self.civs[c].institutional_capital - 12.0).max(0.0);
                                }
                                _ => {
                                    let dp = 10.0 + 8.0 * r1 as f32;
                                    let dc = 8.0 + 6.0 * r2 as f32;
                                    let dcent = 8.0 + 8.0 * r3 as f32;
                                    self.civs[c].participation = (self.civs[c].participation - dp).max(0.0);
                                    self.civs[c].constraints = (self.civs[c].constraints - dc).max(0.0);
                                    self.civs[c].centralization = (self.civs[c].centralization - dcent).max(0.0);
                                    self.civs[c].legitimacy = (self.civs[c].legitimacy - 5.0).max(0.0);
                                    self.civs[c].stability = (self.civs[c].stability - 5.0).max(0.0);
                                    self.civs[c].institutional_capital = (self.civs[c].institutional_capital - 12.0).max(0.0);
                                }
                            }
                            if self.civs[c].regime() == "代议制" {
                                // 虽触发倒车，但参与/约束未跌破代议制门槛：算失败（不换 regime）
                                self.civs[c].backslides_failed = self.civs[c].backslides_failed.saturating_add(1);
                                self.civs[c].legitimacy = (self.civs[c].legitimacy - 2.0).max(0.0);
                                self.civs[c].stability = (self.civs[c].stability - 2.0).max(0.0);
                                self.civs[c].institutional_capital = (self.civs[c].institutional_capital - 2.0).max(0.0);
                                self.backslides_failed_total = self.backslides_failed_total.saturating_add(1);
                                self.backslides_failed_this_year = self.backslides_failed_this_year.saturating_add(1);
                                pending.push(ev(
                                    y,
                                    "backlash_failed",
                                    3,
                                    false,
                                    Some(c as u16),
                                    None,
                                    None,
                                    None,
                                    format!(
                                        "{cname} 倒车失败（{mode}，未跌破代议制门槛）：参与 {:.0}→{:.0}，约束 {:.0}→{:.0}",
                                        oldpart,
                                        self.civs[c].participation,
                                        oldcons,
                                        self.civs[c].constraints
                                    ),
                                ));
                            } else {
                                self.civs[c].backslides = self.civs[c].backslides.saturating_add(1);
                                self.civs[c].was_representative = false;
                                self.civs[c].last_backslide_year = y;
                                self.backslides_total = self.backslides_total.saturating_add(1);
                                self.backslides_this_year = self.backslides_this_year.saturating_add(1);
                                pending.push(ev(
                                    y,
                                    "backlash",
                                    5,
                                    false,
                                    Some(c as u16),
                                    None,
                                    None,
                                    None,
                                    format!(
                                        "{cname} 倒车成功（{mode}）：参与 {:.0}→{:.0}，约束 {:.0}→{:.0}，IC 下降；代议制回退",
                                        oldpart,
                                        self.civs[c].participation,
                                        oldcons,
                                        self.civs[c].constraints
                                    ),
                                ));
                            }
                        } else {
                            // 失败倒车：短期震荡，不换 regime；不计入“成功倒车”/再民主化
                            self.civs[c].backslides_failed = self.civs[c].backslides_failed.saturating_add(1);
                            self.civs[c].legitimacy = (self.civs[c].legitimacy - 2.0).max(0.0);
                            self.civs[c].stability = (self.civs[c].stability - 2.0).max(0.0);
                            self.civs[c].participation = (self.civs[c].participation - 2.0).max(0.0);
                            self.civs[c].constraints = (self.civs[c].constraints - 1.0).max(0.0);
                            self.civs[c].institutional_capital = (self.civs[c].institutional_capital - 2.0).max(0.0);
                            self.backslides_failed_total = self.backslides_failed_total.saturating_add(1);
                            self.backslides_failed_this_year = self.backslides_failed_this_year.saturating_add(1);
                            pending.push(ev(
                                y,
                                "backlash_failed",
                                3,
                                false,
                                Some(c as u16),
                                None,
                                None,
                                None,
                                format!(
                                    "{cname} 倒车失败：参与 {:.0}→{:.0}，约束 {:.0}→{:.0}，制度震荡但未回退",
                                    oldpart,
                                    self.civs[c].participation,
                                    oldcons,
                                    self.civs[c].constraints
                                ),
                            ));
                        }
                    }
                }
            }

            // E: stochastic inventions — demand-weighted domain, heavy-tailed research jump;
            // separate RNG stream (`inv_rng`) so toggling inventions does not shift the main stream.
            if self.rules.invention && self.civs[c].pop > 150 {
                let edu = self.civs[c].education;
                let cur = self.civs[c].mean_drives[T_CURIOSITY] as f64 / 100.0;
                let popf = (self.civs[c].pop as f32 / 120_000.0).clamp(0.0, 1.0) as f64;
                let p_inv = self.rules.invention_rate
                    * (0.35 + 0.65 * (edu as f64 / 100.0))
                    * (0.55 + 0.45 * cur)
                    * (0.45 + 0.55 * popf)
                    * self.rules.event_rate;
                if self.inv_rng.chance(p_inv) {
                    let cname = self.civs[c].name.clone();
                    let food_pressure = (0.92 - self.civs[c].food_ratio).max(0.0) as f64;
                    let recent_epi = y.saturating_sub(self.civs[c].last_epidemic_year) < 25;
                    let territory = self.civs[c].territory as f64;
                    let lang_frac = self.civs[c].lang_frac as f64;
                    let mut w = [0.12f64; N_TECH];
                    // "what they want to achieve": needs/drives reweight the domain
                    w[TECH_AGRI] += 2.0 * food_pressure + if food_pressure > 0.05 { 0.35 } else { 0.0 };
                    w[TECH_MIL] += if self.civs[c].at_war { 0.9 } else { 0.15 }
                        + 0.40 * ((self.civs[c].mean_drives[T_TERRITORY]
                            + self.civs[c].mean_drives[T_XENO]) as f64 / 200.0);
                    w[TECH_INFO] += 0.35 * cur + 0.50 * lang_frac;
                    w[TECH_ADMIN] += 0.35
                        * ((self.civs[c].mean_drives[T_PURITY]
                            + self.civs[c].mean_drives[T_INGROUP]) as f64
                            / 200.0)
                        + 0.30 * lang_frac
                        + 0.20 * (territory / 800.0).min(1.0);
                    w[TECH_HEALTH] += if recent_epi { 1.0 } else { 0.0 }
                        + 0.50 * (1.0 - self.civs[c].food_ratio as f64).max(0.0);
                    w[TECH_NAV] += 0.25 * cur
                        + 0.20 * (self.civs[c].mean_drives[T_RISK] as f64 / 100.0);
                    let total: f64 = w.iter().sum();
                    let mut r = self.inv_rng.f64() * total;
                    let mut d = N_TECH - 1;
                    let mut acc = 0.0;
                    for k in 0..N_TECH {
                        acc += w[k];
                        if r < acc {
                            d = k;
                            break;
                        }
                    }
                    let lvl = self.civs[c].tech[d].floor() as i32;
                    let next_cost = self.rules.tech_cost_base
                        + self.rules.tech_cost_step * lvl as f64
                        + self.rules.tech_cost_quad * (lvl as f64) * (lvl as f64);
                    let mut frac = 0.12 + 0.40 * self.inv_rng.f64();
                    if self.inv_rng.chance(0.10) {
                        frac += 0.5 + 0.8 * self.inv_rng.f64();
                    }
                    let bonus = next_cost * frac;
                    self.civs[c].research[d] += bonus as f32;
                    self.civs[c].legitimacy = (self.civs[c].legitimacy + 1.5).min(100.0);
                    self.inventions_total += 1;
                    self.inventions_this_year += 1;
                    let reason = match d {
                        TECH_AGRI => "应对粮食压力",
                        TECH_MIL => "战争与边患",
                        TECH_INFO => "沟通与记录",
                        TECH_ADMIN => "统治与协调",
                        TECH_HEALTH => "疫病与健康",
                        _ => "探索与流动",
                    };
                    pending.push(ev(
                        y,
                        "invention",
                        3,
                        false,
                        Some(c as u16),
                        None,
                        None,
                        None,
                        format!(
                            "{cname} 在{}上出现发明：{reason}；研究积累 +{bonus:.0}（约 {frac:.2} 级）",
                            TECH_CN[d]
                        ),
                    ));
                }
            }

            // religious revival
            let mean_rel = self.civs[c].mean_drives[T_RELIGIOSITY];
            let mean_zeal = self.civs[c].mean_drives[T_ZEAL];
            if mean_rel < 65.0 && self.rng.chance(0.006 * self.rules.event_rate) {
                // shift a sample of people upward in religiosity/zeal
                let delta = (8.0 + 10.0 * self.rng.f64()) as u8;
                let civ1 = c as u16 + 1;
                let mut k = 0;
                for p in self.people.iter_mut() {
                    if p.alive() && p.civ == c as u16 && k % 3 == 0 {
                        p.drives[T_RELIGIOSITY] = p.drives[T_RELIGIOSITY].saturating_add(delta).min(100);
                        p.drives[T_ZEAL] = p.drives[T_ZEAL].saturating_add(delta / 2).min(100);
                        p.belief = p.belief.saturating_add(delta / 2).min(100);
                    }
                    k += 1;
                }
                let _ = civ1;
                self.civs[c].legitimacy = (self.civs[c].legitimacy + 3.0).min(100.0);
                pending.push(ev(
                    y,
                    "religious_revival",
                    3,
                    false,
                    Some(c as u16),
                    None,
                    None,
                    None,
                    format!(
                        "{cname} 出现宗教复兴运动：信众重新聚集，信仰与狂热回升（此前信仰均值 {:.0}）",
                        mean_rel
                    ),
                ));
            }

            // revolt
            let ineq = self.civs[c].inequality;
            let legit = self.civs[c].legitimacy;
            let loy = self.civs[c].mean_loyalty as f64;
            let p_rev = 0.035 * self.rules.event_rate
                * (0.5 + ((55.0 - loy).max(0.0) / 55.0)).min(1.6);
            if ineq > 58.0
                && (legit < 42.0 || ratio < 0.78)
                && y.saturating_sub(self.civs[c].last_revolt_year) >= 18
                && self.rng.chance(p_rev)
            {
                let frac = 0.012 + 0.02 * self.rng.f64();
                let killed = self.kill_fraction(c, frac, "瘟疫", y);
                self.civs[c].last_revolt_year = y;
                self.civs[c].legitimacy = (self.civs[c].legitimacy - 8.0).max(0.0);
                self.civs[c].stability = (self.civs[c].stability - 8.0).max(0.0);
                self.civs[c].inequality = (self.civs[c].inequality - 8.0).max(0.0);
                // some elites are purged / replaced
                let mut i = 0usize;
                while i < self.people.len() {
                    let p = &mut self.people[i];
                    if p.alive() && p.civ == c as u16 && p.is_elite_role() && self.rng.chance(0.35) {
                        p.role = ROLE_FARMER;
                    }
                    i += 1;
                }
                pending.push(ev(
                    y,
                    "revolt",
                    4,
                    false,
                    Some(c as u16),
                    None,
                    None,
                    None,
                    format!(
                        "{cname} 爆发起义：不平等 {:.0}、合法性 {:.0}、缺粮 {:.0}%；约 {killed} 人死亡，部分精英被清洗",
                        ineq,
                        legit,
                        (1.0 - ratio) * 100.0
                    ),
                ));
                // large revolts may trigger fission next round via low stability
            }
            let _ = (arch_idx, mean_zeal);
        }
    }

    fn kill_fraction(&mut self, c: usize, frac: f64, cause: &str, year: u16) -> u32 {
        let mut killed = 0u32;
        let mut i = 0usize;
        let civ = c as u16;
        while i < self.people.len() {
            if self.people[i].alive() && self.people[i].civ == civ && self.rng.chance(frac) {
                self.people[i].flags &= !FLAG_ALIVE;
                self.life.on_death(self.people[i].id, self.people[i].age, civ, cause, year);
                killed += 1;
            }
            i += 1;
        }
        self.people.retain(|p| p.alive());
        self.died_this_year += killed;
        self.deaths_total += killed;
        killed
    }

    fn pick_person_of_civ(&mut self, civ: u16) -> Option<usize> {
        // any living member may become a great person — including children (圣童/神童/幼主)
        // and elders (长者贤者). Role only changes for adults 14..=59; children stay 孩童,
        // elders stay 长者, so the role-age invariant remains intact.
        let n = self.people.len();
        if n == 0 {
            return None;
        }
        let start = self.rng.range_usize(n);
        for k in 0..n {
            let i = (start + k) % n;
            let p = &self.people[i];
            if p.alive() && p.civ == civ {
                return Some(i);
            }
        }
        None
    }

    // -----------------------------------------------------------------------
    // Diplomacy and war
    // -----------------------------------------------------------------------

    fn diplomacy(&mut self, y: u16, pending: &mut Vec<Event>) {
        let n = self.civs.len();
        if n < 2 {
            return;
        }
        // border matrix
        self.border.fill(0);
        let w = self.wmap.w;
        let h = self.wmap.h;
        for yy in 0..h {
            for xx in 0..w {
                let i = yy * w + xx;
                let o = self.wmap.owner[i];
                if o == 0 {
                    continue;
                }
                if xx + 1 < w {
                    let o2 = self.wmap.owner[i + 1];
                    if o2 != 0 && o2 != o {
                        let a = o as usize - 1;
                        let b = o2 as usize - 1;
                        if a < MAX_CIVS && b < MAX_CIVS {
                            self.border[a * MAX_CIVS + b] += 1;
                            self.border[b * MAX_CIVS + a] += 1;
                        }
                    }
                }
                if yy + 1 < h {
                    let o2 = self.wmap.owner[i + w];
                    if o2 != 0 && o2 != o {
                        let a = o as usize - 1;
                        let b = o2 as usize - 1;
                        if a < MAX_CIVS && b < MAX_CIVS {
                            self.border[a * MAX_CIVS + b] += 1;
                            self.border[b * MAX_CIVS + a] += 1;
                        }
                    }
                }
            }
        }
        // tech diffusion along borders/contacts
        let mut diffs: Vec<(usize, usize)> = Vec::new();
        for i in 0..n {
            if !self.civs[i].alive {
                continue;
            }
            for j in (i + 1)..n {
                if !self.civs[j].alive {
                    continue;
                }
                let b = self.border[i * MAX_CIVS + j];
                if b > 0 || self.is_allied(i, j) || self.at_war_pair(i, j) {
                    diffs.push((i, j));
                }
            }
        }
        for (i, j) in diffs {
            let comm = self.lang_comm(i, j) as f64;
            let ti = self.civs[i].tech;
            let tj = self.civs[j].tech;
            let info = (self.civs[i].tech[TECH_INFO] + self.civs[j].tech[TECH_INFO]) * 0.5;
            // Babel: knowledge crosses language borders more slowly
            let rate = ((0.006 + 0.004 * info as f64) * (0.35 + 0.65 * comm)) as f32;
            for d in 0..N_TECH {
                if ti[d] > tj[d] + 0.2 {
                    let gap = ti[d] - tj[d];
                    self.civs[j].tech[d] = self.civs[j].tech[d] + gap * rate;
                } else if tj[d] > ti[d] + 0.2 {
                    let gap = tj[d] - ti[d];
                    self.civs[i].tech[d] = self.civs[i].tech[d] + gap * rate;
                }
            }
            if self.rules.language {
                self.borrow_langs(i, j);
            }
        }

        // relations drift
        let mut rel_ops: Vec<(usize, usize, f32)> = Vec::new();
        for i in 0..n {
            if !self.civs[i].alive {
                continue;
            }
            for j in (i + 1)..n {
                if !self.civs[j].alive {
                    continue;
                }
                let a = &self.civs[i];
                let b = &self.civs[j];
                let border = self.border[i * MAX_CIVS + j] as f64;
                let xeno = (a.mean_drives[T_XENO] + b.mean_drives[T_XENO]) as f64 / 2.0;
                let terr = (a.mean_drives[T_TERRITORY] + b.mean_drives[T_TERRITORY]) as f64 / 2.0;
                let comm = self.lang_comm(i, j) as f64;
                let mut drift = -0.03 * (xeno / 100.0) * if border > 0.0 { 1.0 } else { 0.25 }
                    - 0.02 * (terr / 100.0) * if border > 0.0 { 1.0 } else { 0.0 };
                // miscommunication breeds friction; shared tongue builds trust
                if comm < 0.85 {
                    drift -= 0.03 * (0.85 - comm);
                } else if comm > 0.92 {
                    drift += 0.01;
                }
                if a.creed == b.creed {
                    drift += 0.12;
                } else if a.archetype == b.archetype {
                    drift += 0.04;
                }
                if self.is_allied(i, j) {
                    drift += 0.25;
                }
                if self.at_war_pair(i, j) {
                    drift -= 0.80;
                }
                if border > 0.0 {
                    drift -= 0.05 * (((a.pop + b.pop) as f64) / 100000.0).min(2.0);
                }
                let cur = self.rel(i, j) as f64;
                let r = (cur + drift + self.rng.normal() * 0.35).clamp(-100.0, 100.0) as f32;
                rel_ops.push((i, j, r));
            }
        }
        for (i, j, r) in rel_ops {
            self.set_rel(i, j, r);
        }

        // alliances
        let mut new_alliances: Vec<(u16, u16)> = Vec::new();
        let mut drop_alliances: Vec<(u16, u16)> = Vec::new();
        for i in 0..n {
            if !self.civs[i].alive {
                continue;
            }
            for j in (i + 1)..n {
                if !self.civs[j].alive || self.at_war_pair(i, j) {
                    continue;
                }
                let r = self.rel(i, j);
                let allied = self.is_allied(i, j);
                let comm = self.lang_comm(i, j) as f64;
                // C4: 相似度（语言/文化/国族意识/政体）越高，越容易结盟；高相似可降低关系门槛
                let sim = self.similarity(i, j);
                let rel_thr = if sim >= 0.65 { 25.0 } else { 40.0 };
                let sim_mult = if sim >= 0.65 { 1.6 } else { 1.0 };
                if !allied
                    && r > rel_thr
                    && self.rng.chance(
                        self.rules.alliance_rate
                            * (0.5 + r as f64 / 100.0)
                            * (0.35 + 0.65 * sim)
                            * sim_mult,
                    )
                {
                    new_alliances.push((i as u16, j as u16));
                    pending.push(ev(
                        y,
                        "alliance",
                        3,
                        false,
                        Some(i as u16),
                        Some(j as u16),
                        None,
                        None,
                        format!(
                            "{} 与 {} 缔结盟约（关系 {:.0}，相似度 {:.2}，语言互懂 {:.2}）",
                            self.civs[i].name, self.civs[j].name, r, sim, comm
                        ),
                    ));
                } else if allied && r < 12.0 {
                    drop_alliances.push((i as u16, j as u16));
                    pending.push(ev(
                        y,
                        "alliance_end",
                        3,
                        false,
                        Some(i as u16),
                        Some(j as u16),
                        None,
                        None,
                        format!("{} 与 {} 的盟约破裂", self.civs[i].name, self.civs[j].name),
                    ));
                }
            }
        }
        for a in new_alliances {
            if !self.alliances.contains(&a) && !self.alliances.contains(&(a.1, a.0)) {
                self.alliances.push(a);
            }
        }
        self.alliances.retain(|a| {
            !drop_alliances.contains(a) && !drop_alliances.contains(&(a.1, a.0))
        });

        // C4.1: 微型政体收编/保护国——pop<120 或 cells<=3、无盟友保护、强邻可达（陆地接壤或海上可达）；
        // 这是“顺手的事”：不再只能靠战争；大国也不必为 54 人小岛专门打一仗。
        if self.rules.absorption {
            let mut absorb: Vec<(usize, usize)> = Vec::new();
            for b in 0..n {
                if !self.civs[b].alive {
                    continue;
                }
                let b_cells = self.count_cells(b as u16) as usize;
                if self.civs[b].pop >= 120 && b_cells > 3 {
                    continue;
                }
                let mut best: Option<(usize, u64)> = None;
                for a in 0..n {
                    if a == b || !self.civs[a].alive || self.at_war_pair(a, b) || self.is_allied(a, b) {
                        continue;
                    }
                    if self.civs[a].pop < self.civs[b].pop.saturating_mul(10).max(1000) {
                        continue;
                    }
                    let reach = self.border[a * MAX_CIVS + b] > 0 || self.naval_reach(a, b);
                    if !reach {
                        continue;
                    }
                    let score = self.civs[a].pop as u64;
                    if best.map(|(_, s)| score > s).unwrap_or(true) {
                        best = Some((a, score));
                    }
                }
                if let Some((a, _)) = best {
                    // 每年 15% 收编概率：通常几十年内完成；无强邻/无盟友则不发生
                    if self.rng.chance(0.15 * self.rules.event_rate) {
                        absorb.push((a, b));
                    }
                }
            }
            for (a, b) in absorb {
                if self.civs[a].alive && self.civs[b].alive {
                    self.annex(a, b, y, pending);
                }
            }
        }

        // war declarations
        let mut declarations: Vec<(u16, u16, String)> = Vec::new();
        for i in 0..n {
            if !self.civs[i].alive {
                continue;
            }
            for j in (i + 1)..n {
                if !self.civs[j].alive || self.at_war_pair(i, j) || self.is_allied(i, j) {
                    continue;
                }
                let border = self.border[i * MAX_CIVS + j];
                let sea_reach = border == 0 && self.naval_reach(i, j);
                if border == 0 && !sea_reach {
                    continue;
                }
                let a = &self.civs[i];
                let b = &self.civs[j];
                let r = self.rel(i, j);
                let aggr = (a.mean_drives[T_XENO]
                    + b.mean_drives[T_XENO]
                    + a.mean_drives[T_TERRITORY]
                    + b.mean_drives[T_TERRITORY]
                    + a.mean_drives[T_ZEAL]
                    + b.mean_drives[T_ZEAL]) as f64
                    / 6.0
                    / 100.0;
                let pressure =
                    ((1.0 - a.food_ratio as f64).max(0.0) + (1.0 - b.food_ratio as f64).max(0.0))
                        .min(1.0);
                let rmod = if r < -20.0 {
                    2.0
                } else if r < 0.0 {
                    1.2
                } else if r < 20.0 {
                    0.6
                } else {
                    0.35
                };
                let comm = self.lang_comm(i, j) as f64;
                let p = self.rules.war_rate
                    * (0.45 + 1.2 * aggr)
                    * (1.0 + 1.6 * pressure)
                    * rmod
                    * if sea_reach { 0.55 } else { 1.0 + 0.02 * border as f64 }
                    * (1.15 - 0.3 * comm);
                if self.rng.chance(p) {
                    // aggressor: more aggressive / hungrier / stronger
                    let score_i = a.mean_drives[T_XENO] as f64
                        + a.mean_drives[T_TERRITORY] as f64
                        + a.mean_drives[T_ZEAL] as f64
                        + 120.0 * (1.0 - a.food_ratio as f64).max(0.0)
                        + 30.0 * (a.pop as f64) / ((a.pop + b.pop) as f64).max(1.0);
                    let score_j = b.mean_drives[T_XENO] as f64
                        + b.mean_drives[T_TERRITORY] as f64
                        + b.mean_drives[T_ZEAL] as f64
                        + 120.0 * (1.0 - b.food_ratio as f64).max(0.0)
                        + 30.0 * (b.pop as f64) / ((a.pop + b.pop) as f64).max(1.0);
                    let (att, def) = if score_i >= score_j {
                        (i as u16, j as u16)
                    } else {
                        (j as u16, i as u16)
                    };
                    let cause = if pressure > 0.25 {
                        "饥荒与土地压力"
                    } else if comm < 0.5 && self.rng.chance(0.4) {
                        "语言不通与误解"
                    } else if (a.mean_drives[T_ZEAL] + b.mean_drives[T_ZEAL]) > 130.0 {
                        "圣战与使命"
                    } else if (a.mean_drives[T_XENO] + b.mean_drives[T_XENO]) > 125.0 {
                        "排外与旧怨"
                    } else {
                        "边境摩擦"
                    };
                    declarations.push((att, def, cause.to_string()));
                }
            }
        }
        for (att, def, cause) in declarations {
            let ai = att as usize;
            let di = def as usize;
            if !self.civs[ai].alive || !self.civs[di].alive || self.at_war_pair(ai, di) {
                continue;
            }
            self.wars.push(War {
                a: att,
                b: def,
                start: y,
                battles: 0,
                cause: cause.clone(),
            });
            self.wars_started = self.wars_started.saturating_add(1);
            self.set_rel(ai, di, -80.0);
            let (an, dn) = (self.civs[ai].name.clone(), self.civs[di].name.clone());
            pending.push(ev(
                y,
                "war_start",
                4,
                true,
                Some(att),
                Some(def),
                None,
                None,
                format!("{an} 向 {dn} 宣战（{cause}）"),
            ));
            // allies of defender may join
            let allies: Vec<u16> = self
                .alliances
                .iter()
                .filter_map(|&(x, y2)| {
                    if x == def {
                        Some(y2)
                    } else if y2 == def {
                        Some(x)
                    } else {
                        None
                    }
                })
                .collect();
            for ally in allies {
                let ally_i = ally as usize;
                if ally == att
                    || ally_i >= n
                    || !self.civs[ally_i].alive
                    || self.at_war_pair(ally_i, ai)
                    || !self.rng.chance(0.5)
                    || self.rel(ally_i, ai) > 30.0
                {
                    continue;
                }
                self.wars.push(War {
                    a: ally,
                    b: att,
                    start: y,
                    battles: 0,
                    cause: "盟约义务".to_string(),
                });
                self.wars_started = self.wars_started.saturating_add(1);
                self.set_rel(ally_i, ai, -65.0);
                let ally_name = self.civs[ally_i].name.clone();
                pending.push(ev(
                    y,
                    "alliance_join",
                    4,
                    true,
                    Some(ally),
                    Some(att),
                    None,
                    None,
                    format!("{ally_name} 履行盟约，对 {an} 参战"),
                ));
            }
        }

        // resolve wars
        let mut wi = 0usize;
        while wi < self.wars.len() {
            let keep = self.resolve_one_war(wi, y, pending);
            if keep {
                wi += 1;
            } else {
                self.wars.swap_remove(wi);
            }
        }
        // drop wars involving dead civs
        self.wars.retain(|w| {
            self.civs.get(w.a as usize).map(|c| c.alive).unwrap_or(false)
                && self.civs.get(w.b as usize).map(|c| c.alive).unwrap_or(false)
        });
        self.alliances.retain(|&(x, y2)| {
            self.civs.get(x as usize).map(|c| c.alive).unwrap_or(false)
                && self.civs.get(y2 as usize).map(|c| c.alive).unwrap_or(false)
        });
    }

    fn war_strength(&self, c: usize) -> f64 {
        let civ = &self.civs[c];
        let mil = civ.tech[TECH_MIL] as f64;
        let warriors = civ.warriors.max(1) as f64;
        let legit = civ.legitimacy as f64 / 100.0;
        let tech_edge = 1.0 + 0.42 * mil;
        let pop_factor = (civ.pop as f64 / (civ.territory.max(1) as f64 * 25.0 + 1.0))
            .clamp(0.5, 1.8);
        // C4: 海军存量加成战力（维护不好会衰减）
        let navy = if self.rules.navy { civ.navy as f64 / 100.0 } else { 0.0 };
        warriors * tech_edge * (0.55 + 0.45 * legit) * pop_factor * (1.0 + 0.35 * navy)
    }

    fn count_cells(&self, owner: u16) -> u16 {
        self.wmap.owner.iter().filter(|&&o| o == owner).count() as u16
    }

    fn transfer_border_cells(&mut self, from: u16, to: u16, count: usize) -> usize {
        let w = self.wmap.w;
        let h = self.wmap.h;
        let mut cand: Vec<usize> = Vec::new();
        for yy in 0..h {
            for xx in 0..w {
                let i = yy * w + xx;
                if self.wmap.owner[i] != from + 1 {
                    continue;
                }
                let adj = (xx > 0 && self.wmap.owner[i - 1] == to + 1)
                    || (xx + 1 < w && self.wmap.owner[i + 1] == to + 1)
                    || (yy > 0 && self.wmap.owner[i - w] == to + 1)
                    || (yy + 1 < h && self.wmap.owner[i + w] == to + 1);
                if adj {
                    cand.push(i);
                }
            }
        }
        self.rng.shuffle(&mut cand);
        cand.truncate(count);
        let moved: Vec<usize> = cand.clone();
        for &i in &moved {
            self.wmap.owner[i] = to + 1;
            let x = (i % w) as u8;
            let y = (i / w) as u8;
            for p in self.people.iter_mut() {
                if p.x == x && p.y == y && p.civ == from {
                    p.civ = to;
                }
            }
        }
        moved.len()
    }

    fn resolve_one_war(&mut self, wi: usize, y: u16, pending: &mut Vec<Event>) -> bool {
        let w = self.wars[wi].clone();
        let ai = w.a as usize;
        let bi = w.b as usize;
        if ai >= self.civs.len() || bi >= self.civs.len() {
            return false;
        }
        if !self.civs[ai].alive || !self.civs[bi].alive {
            return false;
        }
        // First battle happens the year after declaration.
        if y == w.start {
            return true;
        }
        let sa = self.war_strength(ai) * (0.68 + 0.64 * self.rng.f64());
        let sb = self.war_strength(bi) * (0.68 + 0.64 * self.rng.f64());
        let (win, lose) = if sa >= sb { (ai, bi) } else { (bi, ai) };
        let win_name = self.civs[win].name.clone();
        let lose_name = self.civs[lose].name.clone();
        let lose_pop0 = self.civs[lose].pop.max(1);
        let frac_win = 0.006 + 0.010 * self.rng.f64();
        let frac_lose = 0.020 + 0.035 * self.rng.f64();
        let dw = self.kill_fraction(win, frac_win, "战争", y);
        let dl = self.kill_fraction(lose, frac_lose, "战争", y);
        self.war_dead_this_year += dw + dl;
        self.cum_war_deaths += dw + dl;
        let total_dead = dw + dl;
        let transfer_n = 1 + self.rng.range_usize(3);
        let captured = self.transfer_border_cells(lose as u16, win as u16, transfer_n);
        self.wars[wi].battles += 1;
        let battles = self.wars[wi].battles;
        let sev = if total_dead > 1200 { 4 } else if total_dead > 250 { 3 } else { 2 };
        pending.push(ev(
            y,
            "battle",
            sev,
            total_dead > 1500,
            Some(win as u16),
            Some(lose as u16),
            None,
            None,
            format!(
                "{win_name} 与 {lose_name} 交战：{win_name} 阵亡 {dw}，{lose_name} 阵亡 {dl}，{lose_name} 失地 {captured} 格"
            ),
        ));

        // annex check
        let cap = self.civs[lose].capital;
        let cap_idx = cap.1 as usize * self.wmap.w + cap.0 as usize;
        let cap_lost = self.wmap.owner[cap_idx] == win as u16 + 1;
        let lose_cells = self.count_cells(lose as u16);
        let lose_pop = self.civs[lose].pop;
        let annex = cap_lost
            || lose_cells <= 3
            || lose_pop < 120
            || (lose_cells * 5 < self.civs[lose].territory.max(1) && self.rng.chance(0.35));
        if annex {
            self.annex(win, lose, y, pending);
            return false;
        }
        // peace chance grows with war duration
        let dur = y.saturating_sub(w.start);
        let peace_p = if dur >= 3 {
            0.10 + 0.03 * (battles as f64).min(8.0)
        } else {
            0.02
        };
        if self.rng.chance(peace_p) {
            self.set_rel(win, lose, -18.0);
            self.civs[win].legitimacy = (self.civs[win].legitimacy + 2.0).min(100.0);
            pending.push(ev(
                y,
                "peace",
                3,
                true,
                Some(win as u16),
                Some(lose as u16),
                None,
                None,
                format!(
                    "{win_name} 与 {lose_name} 停战议和：{lose_name} 割让部分边地，战争暂歇（历时 {} 年）",
                    dur
                ),
            ));
            return false;
        }
        let _ = lose_pop0;
        true
    }

    fn annex(&mut self, win: usize, lose: usize, y: u16, pending: &mut Vec<Event>) {
        let w = self.wmap.w;
        let h = self.wmap.h;
        let win_name = self.civs[win].name.clone();
        let lose_name = self.civs[lose].name.clone();
        let lose_pop = self.civs[lose].pop;
        for yy in 0..h {
            for xx in 0..w {
                let i = yy * w + xx;
                if self.wmap.owner[i] == lose as u16 + 1 {
                    self.wmap.owner[i] = win as u16 + 1;
                }
            }
        }
        for p in self.people.iter_mut() {
            if p.civ == lose as u16 {
                p.civ = win as u16;
                p.loyalty = (p.loyalty as u16 * 2 / 3) as u8;
            }
        }
        // blend culture and tech: winner 75%, loser 25%
        let lc = self.civs[lose].culture;
        let lt = self.civs[lose].tech;
        let lstore = self.civs[lose].food_store;
        let lgen = self.civs[lose].mean_drives;
        {
            let c = &mut self.civs[win];
            for t in 0..N_TRAITS {
                c.culture[t] = 0.75 * c.culture[t] + 0.25 * lc[t];
            }
            for d in 0..N_TECH {
                c.tech[d] = c.tech[d].max(lt[d] * 0.9);
            }
            c.food_store = (c.food_store + lstore).min(2.0 * c.pop as f64 + 5000.0);
            c.stability = (c.stability - 6.0).max(0.0);
            c.legitimacy = (c.legitimacy + 4.0).min(100.0);
            c.wars_won += 1;
            c.inequality = (c.inequality + 4.0).min(100.0);
        }
        self.civs[lose].alive = false;
        self.civs[lose].pop = 0;
        self.civs[lose].territory = 0;
        self.civs[lose].wars_lost += 1;
        self.ended_year[lose] = Some(y);
        self.annexations = self.annexations.saturating_add(1);
        self.set_rel(win, lose, -100.0);
        // wars involving the loser are dropped by diplomacy() after the resolve loop;
        // do not mutate self.wars here (the resolve loop holds the current index).
        self.alliances
            .retain(|&(x, y2)| x != lose as u16 && y2 != lose as u16);
        pending.push(ev(
            y,
            "annex",
            5,
            true,
            Some(win as u16),
            Some(lose as u16),
            None,
            None,
            format!(
                "{win_name} 吞并 {lose_name}：{lose_name} 的疆域与 {lose_pop} 人并入 {win_name}（文化开始混合{}）",
                if self.rules.language && self.civs[win].lang != self.civs[lose].lang {
                    "；两种语言开始接触，被征服者暂时保留母语"
                } else {
                    ""
                }
            ),
        ));
        let _ = lgen;
    }

    // -----------------------------------------------------------------------
    // Fission
    // -----------------------------------------------------------------------

    fn try_fission(&mut self, y: u16, pending: &mut Vec<Event>) {
        if self.civs.len() >= MAX_CIVS - 1 {
            return;
        }
        let n = self.civs.len();
        let mut done = false;
        for c in 0..n {
            if done {
                break;
            }
            if !self.civs[c].alive {
                continue;
            }
            let civ = &self.civs[c];
            if civ.pop < 1200 || civ.territory < 26 || y.saturating_sub(civ.founded) < 35 {
                continue;
            }
            let risk = ((50.0 - civ.centralization).max(0.0) / 50.0) * 0.55
                + ((50.0 - civ.stability).max(0.0) / 50.0) * 0.75
                + ((civ.inequality - 45.0).max(0.0) / 55.0) * 0.7
                + civ.lang_frac * (1.0 - civ.lang_comm) * 0.8
                + ((55.0 - civ.mean_loyalty).max(0.0) / 55.0) * 0.6
                + ((50.0 - civ.info_flow).max(0.0) / 50.0) * 0.35
                + if self.rules.participation {
                    // C: 高参与但低约束 → 民粹/分裂风险；高约束压低分裂风险
                    0.22 * (civ.participation - 55.0).max(0.0) / 45.0 * (1.0 - civ.constraints / 100.0)
                        - 0.12 * (civ.constraints - 50.0).max(0.0) / 50.0
                } else {
                    0.0
                }
                + if civ.legitimacy < 42.0 { 0.35 } else { 0.0 }
                // C4: 稳定度太低 → 明显更容易分裂（阈值 + 连续项已有）
                + if civ.stability < 35.0 { 0.80 } else if civ.stability < 45.0 { 0.35 } else { 0.0 }
                // C4: 国族意识高 → 凝聚、压低分裂；低 → 放大分裂（不维护会衰减）
                + if self.rules.identity {
                    ((50.0 - civ.national_consciousness).max(0.0) / 50.0) * 0.35
                        - ((civ.national_consciousness - 50.0).max(0.0) / 50.0) * 0.20
                } else {
                    0.0
                };
            let p = self.rules.fission_rate * (0.35 + risk as f64) * self.rules.event_rate;
            if self.rng.chance(p) {
                if self.split_civ(c, y, pending) {
                    done = true;
                }
            }
        }
    }

    fn split_civ(&mut self, parent: usize, y: u16, pending: &mut Vec<Event>) -> bool {
        if self.civs.len() >= MAX_CIVS - 1 {
            return false;
        }
        let w = self.wmap.w;
        let h = self.wmap.h;
        let pcap = self.civs[parent].capital;
        let own: Vec<usize> = (0..w * h)
            .filter(|&i| self.wmap.owner[i] == parent as u16 + 1)
            .collect();
        if own.len() < 12 {
            return false;
        }
        // seed: farthest from capital + jitter
        let mut best = own[0];
        let mut best_score = -1.0;
        for &i in &own {
            let x = (i % w) as i32;
            let yy = (i / w) as i32;
            let d = ((x - pcap.0 as i32).pow(2) + (yy - pcap.1 as i32).pow(2)) as f64;
            let sc = d.sqrt() + self.rng.f64() * 8.0;
            if sc > best_score {
                best_score = sc;
                best = i;
            }
        }
        // flood-fill region (4-neigh, only parent cells)
        let max_cells = ((own.len() / 3).clamp(5, 28)) as usize;
        let mut region: Vec<usize> = Vec::new();
        let mut queue: Vec<usize> = vec![best];
        let mut seen = vec![false; w * h];
        seen[best] = true;
        while let Some(cur) = queue.pop() {
            if region.len() >= max_cells {
                break;
            }
            region.push(cur);
            let cx = cur % w;
            let cy = cur / w;
            let mut nbrs = Vec::new();
            if cx > 0 {
                nbrs.push(cur - 1);
            }
            if cx + 1 < w {
                nbrs.push(cur + 1);
            }
            if cy > 0 {
                nbrs.push(cur - w);
            }
            if cy + 1 < h {
                nbrs.push(cur + w);
            }
            self.rng.shuffle(&mut nbrs);
            for nb in nbrs {
                if !seen[nb] && self.wmap.owner[nb] == parent as u16 + 1 {
                    seen[nb] = true;
                    queue.push(nb);
                }
            }
        }
        if region.len() < 4 || own.len() - region.len() < 8 {
            return false;
        }
        let new_id = self.civs.len();
        if new_id >= MAX_CIVS {
            return false;
        }
        let cause = if self.civs[parent].legitimacy < 42.0 || self.civs[parent].inequality > 60.0 {
            "起义割据"
        } else if self.civs[parent].mean_drives[T_ZEAL] > 62.0
            && self.civs[parent].mean_drives[T_PURITY] > 56.0
        {
            "教派分裂"
        } else {
            "边远自立"
        };
        let mut rng = self.rng.clone();
        let parent_c = self.civs[parent].clone();
        let mut nc = Civ::placeholder(new_id as u16);
        nc.alive = true;
        nc.name = {
            let mut used: Vec<String> = self.civs.iter().map(|c| c.name.clone()).collect();
            gen_civ_name(&mut rng, &mut used, self.name_style)
        };
        nc.color = new_id as u8;
        nc.archetype = parent_c.archetype;
        for t in 0..N_TRAITS {
            nc.culture[t] = clampf(
                parent_c.culture[t] + (rng.normal() as f32) * 6.0,
                0.0,
                100.0,
            );
            nc.trend[t] = parent_c.trend[t] + (rng.normal() as f32) * 0.004;
        }
        nc.sigma = parent_c.sigma;
        nc.stability = clampf(44.0 + (rng.normal() as f32) * 5.0, 25.0, 70.0);
        nc.legitimacy = 55.0;
        nc.founded = y;
        nc.creed = if cause == "教派分裂" {
            gen_creed_name(&mut rng)
        } else {
            parent_c.creed.clone()
        };
        nc.capital = ((best % w) as u8, (best / w) as u8);
        nc.food_store = parent_c.food_store * 0.25;
        for d in 0..N_TECH {
            nc.tech[d] = parent_c.tech[d] * 0.9;
        }
        nc.hierarchy = 0.32 * nc.culture[T_PURITY]
            + 0.24 * nc.culture[T_TERRITORY]
            + 0.22 * nc.culture[T_MEMORY]
            + 0.22 * nc.culture[T_INGROUP];
        nc.sacred = 0.55 * nc.culture[T_RELIGIOSITY] + 0.45 * nc.culture[T_ZEAL];
        nc.openness = 0.42 * nc.culture[T_CURIOSITY]
            + 0.28 * (100.0 - nc.culture[T_XENO])
            + 0.16 * (100.0 - nc.culture[T_PURITY])
            + 0.14 * (100.0 - nc.culture[T_RISK]);
        nc.centralization = 34.0;
        nc.participation = parent_c.participation * 0.85;
        nc.constraints = parent_c.constraints * 0.85;
        nc.backslides = 0;
        nc.backslides_failed = 0;
        nc.restorations = 0;
        nc.was_representative = false;
        nc.last_backslide_year = 0;
        nc.institutional_capital = parent_c.institutional_capital * 0.8;
        nc.navy = parent_c.navy * 0.6;
        nc.national_consciousness = parent_c.national_consciousness * 0.75;
        nc.coastal_share = 0.0;
        nc.inequality = parent_c.inequality * 0.9;
        nc.cohesion = 55.0;
        nc.elite_share = 0.12;
        nc.mean_drives = nc.culture;
        self.civs.push(nc);
        // a split polity develops its own dialect/language
        let mut new_lang_id = self.civs[new_id].lang;
        if self.rules.language && self.langs.len() < 240 {
            let pl = parent_c.lang as usize;
            if pl < self.langs.len() {
                let mut sig = self.langs[pl].sig;
                for _ in 0..10 {
                    flip_bit(&mut sig, rng.range_usize(128));
                }
                let lid = self.langs.len() as u8;
                self.langs.push(Lang {
                    id: lid,
                    name: format!("{}语", self.civs[new_id].name),
                    family: self.langs[pl].family,
                    sig,
                    parent: Some(parent_c.lang),
                    born_year: y,
                    alive: true,
                    speakers: 0,
                });
                new_lang_id = lid;
            }
        }
        self.civs[new_id].lang = new_lang_id;
        let new1 = new_id as u16 + 1;
        for &i in &region {
            self.wmap.owner[i] = new1;
        }
        // move people to new civ
        for p in self.people.iter_mut() {
            if p.civ == parent as u16 && p.y as usize * w + p.x as usize == 0 {
                // unreachable; kept for clarity
            }
            if p.civ == parent as u16 {
                let ci = p.y as usize * w + p.x as usize;
                if seen[ci] && region.contains(&ci) {
                    p.civ = new_id as u16;
                    p.loyalty = (p.loyalty as u16 * 3 / 4) as u8;
                    if self.rules.language {
                        p.lang = new_lang_id;
                    }
                }
            }
        }
        // parent shrinks
        self.civs[parent].food_store *= 0.75;
        self.civs[parent].stability = (self.civs[parent].stability - 6.0).max(0.0);
        self.civs[parent].fission_count += 1;
        self.civs[parent].legitimacy = (self.civs[parent].legitimacy - 4.0).max(0.0);
        // relations
        for j in 0..new_id {
            let r = if j == parent {
                -30.0
            } else {
                (self.rng.normal() as f32) * 8.0
            };
            self.relations[new_id * MAX_CIVS + j] = r;
            self.relations[j * MAX_CIVS + new_id] = r;
        }
        self.fissions = self.fissions.saturating_add(1);
        self.ended_year.resize(MAX_CIVS, None);
        let pname = self.civs[parent].name.clone();
        let nname = self.civs[new_id].name.clone();
        pending.push(ev(
            y,
            "fission",
            5,
            true,
            Some(parent as u16),
            Some(new_id as u16),
            Some(nc_cap_x(&region, w)),
            Some(nc_cap_y(&region, w)),
            format!(
                "{pname} 分裂：{nname} 在边地自立（{cause}，{} 格、{} 人）",
                region.len(),
                self.people.iter().filter(|p| p.alive() && p.civ == new_id as u16).count()
            ),
        ));
        self.rng = rng;
        true
    }
}

fn nc_cap_x(region: &[usize], w: usize) -> u8 {
    region.first().map(|&i| (i % w) as u8).unwrap_or(0)
}
fn nc_cap_y(region: &[usize], w: usize) -> u8 {
    region.first().map(|&i| (i / w) as u8).unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Generation helpers
// ---------------------------------------------------------------------------

fn pick_sites(wmap: &WorldMap, n: usize, rng: &mut Rng) -> Vec<usize> {
    // Spread sites across the whole world: farthest-point sampling with a fertility bonus.
    let total = wmap.w * wmap.h;
    let cand: Vec<usize> = (0..total)
        .filter(|&i| wmap.is_habitable(i))
        .collect();
    if cand.is_empty() {
        return vec![0; n];
    }
    let n = n.min(cand.len());
    let w = wmap.w;
    let mut chosen: Vec<usize> = Vec::with_capacity(n);
    let mut min_d2 = vec![f64::MAX; total];
    for k in 0..n {
        let mut best = cand[0];
        let mut best_score = f64::NEG_INFINITY;
        for &i in &cand {
            let fert = wmap.fertility[i] as f64 / 255.0;
            let sc = if k == 0 {
                // first site: decent fertility, interior-ish, random jitter
                let x = (i % w) as f64 / w as f64;
                let y = (i / w) as f64 / w as f64;
                let edge = ((x - 0.5).abs() + (y - 0.5).abs()).min(1.0);
                fert * 2.0 + rng.f64() * 1.5 - edge * 0.8
            } else {
                // maximin distance, weighted by fertility, small jitter
                min_d2[i].sqrt() * (0.55 + 1.0 * fert) + rng.f64() * 1.2
            };
            if sc > best_score {
                best_score = sc;
                best = i;
            }
        }
        chosen.push(best);
        let bx = (best % w) as f64;
        let by = (best / w) as f64;
        for &i in &cand {
            let x = (i % w) as f64;
            let y = (i / w) as f64;
            let d2 = (x - bx) * (x - bx) + (y - by) * (y - by);
            if d2 < min_d2[i] {
                min_d2[i] = d2;
            }
        }
    }
    chosen
}

fn claim_region(
    wmap: &WorldMap,
    owner: &mut [u16],
    site: usize,
    civ1: u16,
    target: usize,
    rng: &mut Rng,
) -> Vec<usize> {
    let w = wmap.w;
    let h = wmap.h;
    let mut cells = Vec::with_capacity(target);
    let mut frontier: Vec<usize> = vec![site];
    let mut queued = vec![false; w * h];
    queued[site] = true;
    while cells.len() < target && !frontier.is_empty() {
        // pick one of up to 4 random frontier cells, prefer high fertility
        let mut best_idx = 0usize;
        let mut best_score = -1.0;
        let k = frontier.len().min(4);
        for t in 0..k {
            let idx = rng.range_usize(frontier.len());
            let i = frontier[idx];
            let sc = wmap.fertility[i] as f64 + rng.f64() * 25.0;
            if sc > best_score {
                best_score = sc;
                best_idx = idx;
            }
        }
        let cur = frontier.swap_remove(best_idx);
        if owner[cur] != 0 || !wmap.is_habitable(cur) {
            continue;
        }
        owner[cur] = civ1;
        cells.push(cur);
        let cx = cur % w;
        let cy = cur / w;
        let mut nbrs = Vec::new();
        if cx > 0 {
            nbrs.push(cur - 1);
        }
        if cx + 1 < w {
            nbrs.push(cur + 1);
        }
        if cy > 0 {
            nbrs.push(cur - w);
        }
        if cy + 1 < h {
            nbrs.push(cur + w);
        }
        rng.shuffle(&mut nbrs);
        for nb in nbrs {
            if !queued[nb] && owner[nb] == 0 && wmap.is_habitable(nb) {
                queued[nb] = true;
                frontier.push(nb);
            }
        }
    }
    if cells.is_empty() {
        owner[site] = civ1;
        cells.push(site);
    }
    cells
}

// ---------------------------------------------------------------------------
// Public entry point
// ---------------------------------------------------------------------------

pub fn simulate_world(
    world_idx: u32,
    params: &RunParams,
    master: &[u8; 32],
    decoded_seed: &str,
    seed_encoding: &str,
) -> WorldResult {
    let world_seed = derive(master, "world", world_idx, 0);
    let sim = Sim::new(world_idx, params, master);
    let mut result = sim.run();
    result.seed_encoding = seed_encoding.to_string();
    result.decoded_seed = decoded_seed.to_string();
    result.summary.world_seed_hex = hex(&world_seed);
    result
}

fn hex(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len() * 2);
    for x in b {
        s.push_str(&format!("{x:02x}"));
    }
    s
}

/// Public helper used by main to compute the master seed (for run.json).
pub fn master_from_input(bytes: &[u8], mode: SeedMode) -> ([u8; 32], String, String) {
    let d = crate::seed::decode_seed(bytes);
    let master = master_seed(&d, mode);
    (master, d.text, d.encoding.to_string())
}
