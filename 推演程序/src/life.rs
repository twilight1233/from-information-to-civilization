//! Individual life-course sampling + full-population anomaly audit.
//!
//! Sampling is observational only: it never draws from the simulation RNG and never
//! changes decisions.  Selection:
//!   - 12 initial individuals (children / fertile women / men / elders)
//!   - every N-th newborn (default N=10,000) up to a cap
//!   - up to 16 notable people (great persons: 智者/先知/战魁/铁腕首领)
//!
//! Full-population audit (all births/deaths, not only samples) catches absurd cases
//! such as a 10-year-old or a 100-year-old giving birth.

use crate::civ::Civ;
use crate::person::*;
use crate::rng::Rng;
use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Clone, Serialize)]
pub struct LifeYear {
    pub year: u16,
    pub age: u8,
    pub civ: u16,
    pub x: u8,
    pub y: u8,
    pub role: u8,
    pub health: u8,
    pub satiety: u8,
    pub wealth: u16,
    pub skill: u8,
    pub belief: u8,
    pub loyalty: u8,
    pub lang: u8,
    pub drives: [u8; N_TRAITS],
    pub notable: bool,
}

#[derive(Clone, Serialize)]
pub struct LifeChild {
    pub year: u16,
    pub child_id: u32,
    pub child_sex: u8,
    pub mother_age: u8,
    pub child_civ: u16,
}

#[derive(Clone, Serialize)]
pub struct LifeDeath {
    pub year: u16,
    pub age: u8,
    pub cause: String,
    pub civ: u16,
}

#[derive(Clone, Serialize)]
pub struct LifeSample {
    pub id: u32,
    pub sex: u8,
    /// "initial" | "newborn" | "notable"
    pub origin: String,
    pub notable_title: Option<String>,
    /// 出生年（初始样本按年龄倒推，可能为负；表示观察开始前已出生）
    pub birth_year: Option<i32>,
    pub start_year: u16,
    pub start_age: u8,
    pub birth_civ: Option<u16>,
    pub mother_id: Option<u32>,
    pub mother_age_at_birth: Option<u8>,
    pub children: Vec<LifeChild>,
    pub death: Option<LifeDeath>,
    pub years: Vec<LifeYear>,
    pub notes: Vec<String>,
}

#[derive(Clone, Serialize, Default)]
pub struct LifeGlobal {
    pub births_seen: u64,
    pub birth_age_min: u8,
    pub birth_age_max: u8,
    pub birth_age_hist: Vec<u64>,
    pub birth_age_violations: u64,
    pub violation_examples: Vec<String>,
    pub deaths_seen: u64,
    pub death_age_max: u8,
    pub death_age_hist: Vec<u64>,
    pub deaths_over_120: u64,
    pub duplicate_deaths: u64,
    pub max_age_alive_final: u8,
    pub death_by_cause: Vec<(String, u64)>,
}

#[derive(Clone, Serialize)]
pub struct LifeCheck {
    pub name: String,
    pub pass: bool,
    pub detail: String,
}

#[derive(Clone, Serialize)]
pub struct LifeData {
    pub world: u32,
    pub years_run: u16,
    pub initial_pop: u32,
    pub final_pop: u32,
    pub births_total: u32,
    pub deaths_total: u32,
    pub samples: Vec<LifeSample>,
    pub global: LifeGlobal,
    pub checks: Vec<LifeCheck>,
}

struct SampleSlot {
    sample: LifeSample,
}

pub struct LifeSampler {
    pub enabled: bool,
    pub every: u64,
    pub max_samples: usize,
    pub initial_target: usize,
    pub notable_cap: usize,
    rng: Rng,
    samples: Vec<SampleSlot>,
    slot: HashMap<u32, usize>,
    bits: Vec<u64>,
    birth_counter: u64,
    notable_count: usize,
    pub global: LifeGlobal,
    death_causes: HashMap<String, u64>,
}

impl LifeSampler {
    pub fn new(enabled: bool, every: u64, max_samples: usize, rng: Rng) -> Self {
        LifeSampler {
            enabled,
            every: every.max(1),
            max_samples: max_samples.max(1),
            initial_target: 12.min(max_samples / 3).max(2),
            notable_cap: 16.min(max_samples / 4).max(2),
            rng,
            samples: Vec::new(),
            slot: HashMap::new(),
            bits: Vec::new(),
            birth_counter: 0,
            notable_count: 0,
            global: LifeGlobal {
                birth_age_hist: vec![0; 128],
                death_age_hist: vec![0; 128],
                ..Default::default()
            },
            death_causes: HashMap::new(),
        }
    }

    #[inline]
    fn ensure_bits(&mut self, id: u32) {
        let need = (id as usize / 64) + 1;
        if self.bits.len() < need {
            self.bits.resize(need, 0);
        }
    }
    #[inline]
    fn mark(&mut self, id: u32) {
        self.ensure_bits(id);
        self.bits[id as usize / 64] |= 1u64 << (id % 64);
    }
    #[inline]
    pub fn is_sampled(&self, id: u32) -> bool {
        let w = id as usize / 64;
        if w >= self.bits.len() {
            return false;
        }
        self.bits[w] & (1u64 << (id % 64)) != 0
    }

    fn make_year(p: &Person, year: u16) -> LifeYear {
        LifeYear {
            year,
            age: p.age,
            civ: p.civ,
            x: p.x,
            y: p.y,
            role: p.role,
            health: p.health,
            satiety: p.satiety,
            wealth: p.wealth,
            skill: p.skill,
            belief: p.belief,
            loyalty: p.loyalty,
            lang: p.lang,
            drives: p.drives,
            notable: p.flags & FLAG_NOTABLE != 0,
        }
    }

    fn push_sample(&mut self, s: LifeSample) {
        let id = s.id;
        let idx = self.samples.len();
        self.slot.insert(id, idx);
        self.mark(id);
        self.samples.push(SampleSlot { sample: s });
    }

    /// Select a stratified set of initial individuals (at year 0).
    pub fn add_initial_many(&mut self, people: &[Person], year: u16) {
        if !self.enabled || people.is_empty() {
            return;
        }
        let mut children = Vec::new();
        let mut women = Vec::new();
        let mut men = Vec::new();
        let mut elders = Vec::new();
        for (i, p) in people.iter().enumerate() {
            if !p.alive() {
                continue;
            }
            if p.age >= 60 {
                elders.push(i);
            } else if p.age < 14 {
                children.push(i);
            } else if p.sex == 0 {
                women.push(i);
            } else {
                men.push(i);
            }
        }
        let plan = [
            (&mut children, 3usize),
            (&mut women, 4usize),
            (&mut men, 3usize),
            (&mut elders, 2usize),
        ];
        let mut pick: Vec<usize> = Vec::new();
        for (pool, n) in plan {
            for _ in 0..n {
                if pool.is_empty() {
                    break;
                }
                let k = self.rng.range_usize(pool.len());
                let idx = pool.swap_remove(k);
                pick.push(idx);
            }
        }
        // If not enough (tiny population), fill from remaining.
        if pick.len() < self.initial_target {
            let mut all: Vec<usize> = (0..people.len()).filter(|&i| people[i].alive() && !pick.contains(&i)).collect();
            self.rng.shuffle(&mut all);
            for i in all {
                if pick.len() >= self.initial_target {
                    break;
                }
                pick.push(i);
            }
        }
        for idx in pick {
            let p = &people[idx];
            let s = LifeSample {
                id: p.id,
                sex: p.sex,
                origin: "initial".to_string(),
                notable_title: if p.flags & FLAG_NOTABLE != 0 { Some("名人".into()) } else { None },
                birth_year: Some(year as i32 - p.age as i32),
                start_year: year,
                start_age: p.age,
                birth_civ: Some(p.civ),
                mother_id: None,
                mother_age_at_birth: None,
                children: Vec::new(),
                death: None,
                years: vec![Self::make_year(p, year)],
                notes: vec![format!(
                    "初始观察：第 {} 年，时年 {} 岁（约生于第 {} 年）",
                    year, p.age, year as i32 - p.age as i32
                )],
            };
            self.push_sample(s);
        }
    }

    /// Called for EVERY birth (even unsampled ones) to maintain global audit stats.
    pub fn on_birth(&mut self, child: &Person, mother: &Person, year: u16) {
        let age = mother.age;
        self.global.births_seen += 1;
        let bucket = (age as usize).min(127);
        self.global.birth_age_hist[bucket] += 1;
        if self.global.births_seen == 1 || age < self.global.birth_age_min {
            self.global.birth_age_min = age;
        }
        if age > self.global.birth_age_max {
            self.global.birth_age_max = age;
        }
        if !(15..=45).contains(&age) {
            self.global.birth_age_violations += 1;
            if self.global.violation_examples.len() < 12 {
                self.global.violation_examples.push(format!(
                    "第{year}年：母亲 id={} 年龄 {} 岁（合法区间 15–45）",
                    mother.id, age
                ));
            }
        }
        if !self.enabled {
            return;
        }
        // record child on sampled mother
        if self.is_sampled(mother.id) {
            if let Some(&si) = self.slot.get(&mother.id) {
                self.samples[si].sample.children.push(LifeChild {
                    year,
                    child_id: child.id,
                    child_sex: child.sex,
                    mother_age: age,
                    child_civ: child.civ,
                });
            }
        }
        // sample every N-th birth
        self.birth_counter += 1;
        if self.birth_counter % self.every == 0 && self.samples.len() < self.max_samples {
            let s = LifeSample {
                id: child.id,
                sex: child.sex,
                origin: "newborn".to_string(),
                notable_title: None,
                birth_year: Some(year as i32),
                start_year: year,
                start_age: 0,
                birth_civ: Some(child.civ),
                mother_id: Some(mother.id),
                mother_age_at_birth: Some(age),
                children: Vec::new(),
                death: None,
                years: Vec::new(),
                notes: vec![format!(
                    "第 {} 年出生；母亲 id={}，时年 {} 岁；出生文明 #{}",
                    year, mother.id, age, child.civ
                )],
            };
            self.push_sample(s);
        }
    }

    /// Called for EVERY death.
    pub fn on_death(&mut self, id: u32, age: u8, civ: u16, cause: &str, year: u16) {
        self.global.deaths_seen += 1;
        let bucket = (age as usize).min(127);
        self.global.death_age_hist[bucket] += 1;
        if age > self.global.death_age_max {
            self.global.death_age_max = age;
        }
        if age > 120 {
            self.global.deaths_over_120 += 1;
        }
        *self.death_causes.entry(cause.to_string()).or_insert(0) += 1;
        if !self.enabled {
            return;
        }
        if let Some(&si) = self.slot.get(&id) {
            if self.samples[si].sample.death.is_some() {
                self.global.duplicate_deaths += 1;
            } else {
                self.samples[si].sample.death = Some(LifeDeath {
                    year,
                    age,
                    cause: cause.to_string(),
                    civ,
                });
            }
        }
    }

    /// Add a notable person (great person) as a sample if there is room.
    pub fn add_notable(&mut self, p: &Person, year: u16, title: &str) {
        if !self.enabled {
            return;
        }
        if let Some(&si) = self.slot.get(&p.id) {
            let s = &mut self.samples[si].sample;
            s.notable_title = Some(title.to_string());
            s.notes.push(format!("第 {year} 年：被认定为「{title}」"));
            return;
        }
        if self.notable_count >= self.notable_cap || self.samples.len() >= self.max_samples {
            return;
        }
        self.notable_count += 1;
        let s = LifeSample {
            id: p.id,
            sex: p.sex,
            origin: "notable".to_string(),
            notable_title: Some(title.to_string()),
            birth_year: Some(year as i32 - p.age as i32),
            start_year: year,
            start_age: p.age,
            birth_civ: Some(p.civ),
            mother_id: None,
            mother_age_at_birth: None,
            children: Vec::new(),
            death: None,
            years: Vec::new(),
            notes: vec![format!(
                "第 {year} 年：{}（时年 {} 岁）被认定为「{title}」；从此开始记录",
                "原为普通人", p.age
            )],
        };
        self.push_sample(s);
    }

    pub fn note_max_age(&mut self, age: u8) {
        if self.enabled && age > self.global.max_age_alive_final {
            self.global.max_age_alive_final = age;
        }
    }

    /// End-of-year snapshot for sampled, still-alive individuals.
    /// O(samples * log(pop)) via binary search on the id-sorted people vector;
    /// previously this was two full scans of all people per year.
    pub fn snapshot(&mut self, people: &[Person], year: u16) {
        if !self.enabled {
            return;
        }
        for slot in self.samples.iter_mut() {
            let id = slot.sample.id;
            if slot.sample.death.is_some() {
                continue;
            }
            if let Ok(idx) = people.binary_search_by_key(&id, |p| p.id) {
                let p = &people[idx];
                if p.alive() {
                    slot.sample.years.push(Self::make_year(p, year));
                }
            }
        }
    }

    pub fn finish(
        mut self,
        world: u32,
        years_run: u16,
        initial_pop: u32,
        final_pop: u32,
        births_total: u32,
        deaths_total: u32,
    ) -> LifeData {
        self.global.death_by_cause = self
            .death_causes
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        self.global.death_by_cause.sort_by(|a, b| b.1.cmp(&a.1));
        let mut checks: Vec<LifeCheck> = Vec::new();
        let g = &self.global;
        // global: birth age
        let under15: u64 = g.birth_age_hist[..15].iter().sum();
        let over45: u64 = g.birth_age_hist[46..].iter().sum();
        let at_or_under_10: u64 = g.birth_age_hist[..=10].iter().sum();
        let at_or_over_100: u64 = g.birth_age_hist[100..].iter().sum();
        let birth_ok = g.birth_age_violations == 0 && under15 == 0 && over45 == 0;
        checks.push(LifeCheck {
            name: "全部出生：母亲年龄 ∈ [15,45]".into(),
            pass: birth_ok,
            detail: format!(
                "共 {} 次出生；母亲年龄 min={} / max={}；<15 岁 {} 次，>45 岁 {} 次；≤10 岁 {} 次，≥100 岁 {} 次；越界 {} 次",
                g.births_seen, g.birth_age_min, g.birth_age_max, under15, over45, at_or_under_10, at_or_over_100, g.birth_age_violations
            ),
        });
        // global: death ages
        let death_ok = g.deaths_over_120 == 0;
        checks.push(LifeCheck {
            name: "全部死亡：无人活过 120 岁".into(),
            pass: death_ok,
            detail: format!(
                "共 {} 次死亡；最大死亡年龄 {} 岁；>120 岁 {} 次；终局最长寿在世者 {} 岁",
                g.deaths_seen, g.death_age_max, g.deaths_over_120, g.max_age_alive_final
            ),
        });
        // population conservation
        let lhs = initial_pop as i64 + births_total as i64 - deaths_total as i64;
        let pop_ok = lhs == final_pop as i64;
        checks.push(LifeCheck {
            name: "人口守恒：初始 + 出生 − 死亡 = 终局".into(),
            pass: pop_ok,
            detail: format!(
                "{} + {} − {} = {}；终局 {}（差 {}）",
                initial_pop,
                births_total,
                deaths_total,
                lhs,
                final_pop,
                lhs - final_pop as i64
            ),
        });
        // duplicate deaths
        checks.push(LifeCheck {
            name: "同一人只死一次".into(),
            pass: g.duplicate_deaths == 0,
            detail: format!("重复死亡记录 {} 次", g.duplicate_deaths),
        });

        // per-sample checks
        let mut missing_years: u64 = 0;
        let mut age_bad: u64 = 0;
        let mut role_bad: u64 = 0;
        let mut posthumous_births: u64 = 0;
        let mut child_birth_age_bad: u64 = 0;
        let mut sample_deaths_twice: u64 = 0;
        let mut details: Vec<String> = Vec::new();
        for slot in &self.samples {
            let s = &slot.sample;
            if let Some(d) = &s.death {
                // death must be within observed window
                if d.year < s.start_year {
                    sample_deaths_twice += 0;
                    details.push(format!("样本 #{} 死亡年份早于观察起点", s.id));
                }
            }
            // expected snapshot years
            let end_year: u16 = match &s.death {
                Some(d) => d.year.saturating_sub(1),
                None => years_run,
            };
            let mut seen: Vec<u16> = s.years.iter().map(|y| y.year).collect();
            seen.sort_unstable();
            let mut expected: Vec<u16> = Vec::new();
            if end_year >= s.start_year {
                for y in s.start_year..=end_year {
                    expected.push(y);
                }
            }
            // For a newborn sampled at birth: snapshot of birth year is included; deaths in birth year would leave none.
            let mut miss = 0u64;
            for y in &expected {
                if !seen.contains(y) {
                    miss += 1;
                }
            }
            // duplicate snapshot years
            let mut dup = 0u64;
            for w in seen.windows(2) {
                if w[0] == w[1] {
                    dup += 1;
                }
            }
            missing_years += miss + dup;
            if miss > 0 || dup > 0 {
                details.push(format!(
                    "样本 #{}（{}）：缺 {} 年、重复 {} 年（期望 {}..={}，实收 {} 条）",
                    s.id,
                    s.origin,
                    miss,
                    dup,
                    s.start_year,
                    end_year,
                    s.years.len()
                ));
            }
            // age/role checks
            for y in &s.years {
                let expected_age = s.start_age as i32 + (y.year as i32 - s.start_year as i32);
                if expected_age != y.age as i32 {
                    age_bad += 1;
                    if details.len() < 40 {
                        details.push(format!(
                            "样本 #{}：第 {} 年年龄 {}，应为 {}",
                            s.id, y.year, y.age, expected_age
                        ));
                    }
                }
                let role_ok = if y.age < 14 {
                    y.role == ROLE_CHILD
                } else if y.age >= 60 {
                    y.role == ROLE_ELDER
                } else {
                    y.role != ROLE_CHILD && y.role != ROLE_ELDER
                };
                if !role_ok {
                    role_bad += 1;
                    if details.len() < 40 {
                        details.push(format!(
                            "样本 #{}：第 {} 年 {} 岁，角色 {}（{}）",
                            s.id, y.year, y.age, y.role, ROLE_CN[y.role as usize]
                        ));
                    }
                }
            }
            // mother age at birth
            if let Some(ma) = s.mother_age_at_birth {
                if !(15..=45).contains(&ma) {
                    child_birth_age_bad += 1;
                    details.push(format!("样本 #{}：出生时母亲 {} 岁", s.id, ma));
                }
            }
            // sampled mother's children
            if let Some(d) = &s.death {
                for ch in &s.children {
                    if ch.year > d.year {
                        posthumous_births += 1;
                        if details.len() < 40 {
                            details.push(format!(
                                "样本 #{}：第 {} 年死亡后，第 {} 年仍有生育记录",
                                s.id, d.year, ch.year
                            ));
                        }
                    }
                }
            }
            for ch in &s.children {
                if !(15..=45).contains(&ch.mother_age) {
                    child_birth_age_bad += 1;
                    if details.len() < 40 {
                        details.push(format!(
                            "样本 #{}：第 {} 年生育时 {} 岁",
                            s.id, ch.year, ch.mother_age
                        ));
                    }
                }
            }
        }
        let sample_ok = missing_years == 0 && age_bad == 0 && role_bad == 0 && posthumous_births == 0 && child_birth_age_bad == 0;
        checks.push(LifeCheck {
            name: "样本一生：年龄单调、角色-年龄一致、无死后生育、母亲生育年龄合法".into(),
            pass: sample_ok,
            detail: format!(
                "样本 {} 人；缺/重年 {}；年龄异常 {}；角色-年龄异常 {}；死后生育 {}；母亲生育年龄异常 {}；异常记录 {} 条",
                self.samples.len(),
                missing_years,
                age_bad,
                role_bad,
                posthumous_births,
                child_birth_age_bad,
                details.len()
            ),
        });
        // explicit absurd-case check
        let absurd_birth = at_or_under_10 + at_or_over_100;
        checks.push(LifeCheck {
            name: "离谱生育检查：10 岁生娃 / 100 岁又生娃".into(),
            pass: absurd_birth == 0,
            detail: format!(
                "全部出生中，母亲 ≤10 岁 {} 次，母亲 ≥100 岁 {} 次；抽样母亲生育年龄区间：{}{}",
                at_or_under_10,
                at_or_over_100,
                self.samples
                    .iter()
                    .filter_map(|s| s.sample.children.iter().map(|c| c.mother_age).min())
                    .min()
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "—".into()),
                self.samples
                    .iter()
                    .filter_map(|s| s.sample.children.iter().map(|c| c.mother_age).max())
                    .max()
                    .map(|v| format!("–{}", v))
                    .unwrap_or_default()
            ),
        });
        if !details.is_empty() {
            checks.push(LifeCheck {
                name: "异常明细".into(),
                pass: false,
                detail: details.join("；"),
            });
        }
        let samples: Vec<LifeSample> = self.samples.into_iter().map(|s| s.sample).collect();
        LifeData {
            world,
            years_run,
            initial_pop,
            final_pop,
            births_total,
            deaths_total,
            samples,
            global: self.global,
            checks,
        }
    }
}

// ---------------------------------------------------------------------------
// Report rendering
// ---------------------------------------------------------------------------

fn sex_cn(s: u8) -> &'static str {
    if s == 0 {
        "女"
    } else {
        "男"
    }
}

fn fmt_birth(s: &LifeSample) -> String {
    match s.birth_year {
        Some(b) if b >= 0 => format!("第 {b} 年出生"),
        Some(b) => format!("约生于第 0 年前 {} 年（按观察年开始时年龄倒推）", -b),
        None => "出生年不详".to_string(),
    }
}

fn story_timeline(s: &LifeSample) -> Vec<String> {
    let mut ev: Vec<String> = Vec::new();
    let mut prev: Option<&LifeYear> = None;
    for y in &s.years {
        if let Some(p) = prev {
            if y.role != p.role {
                ev.push(format!(
                    "第 {} 年（{} 岁）：角色 {} → {}",
                    y.year,
                    y.age,
                    ROLE_CN[p.role as usize],
                    ROLE_CN[y.role as usize]
                ));
            }
            if y.civ != p.civ {
                ev.push(format!(
                    "第 {} 年（{} 岁）：归属文明 #{} → #{}（被吞并/分裂/改属）",
                    y.year, y.age, p.civ, y.civ
                ));
            }
            if y.lang != p.lang {
                ev.push(format!(
                    "第 {} 年（{} 岁）：语言 #{} → #{}",
                    y.year, y.age, p.lang, y.lang
                ));
            }
            if y.x != p.x || y.y != p.y {
                // only note large moves or cell changes (avoid listing every local shuffle)
                let d = ((y.x as i32 - p.x as i32).pow(2) + (y.y as i32 - p.y as i32).pow(2)) as f64;
                if d >= 9.0 {
                    ev.push(format!(
                        "第 {} 年（{} 岁）：迁居 ({},{}) → ({},{})",
                        y.year, y.age, p.x, p.y, y.x, y.y
                    ));
                }
            }
            if y.notable && !p.notable {
                ev.push(format!("第 {} 年（{} 岁）：被记录为名人", y.year, y.age));
            }
        }
        prev = Some(y);
    }
    ev
}

fn render_sample_story(s: &LifeSample, civ_names: &HashMap<u16, String>, lang_names: &[String]) -> String {
    let mut md = String::new();
    let origin = match s.origin.as_str() {
        "initial" => "初始样本",
        "newborn" => "新生儿抽样",
        "notable" => "名人样本",
        other => other,
    };
    let _ = std::fmt::Write::write_fmt(
        &mut md,
        format_args!(
            "### 样本 #{} · {} · {}（{}）\n\n",
            s.id,
            sex_cn(s.sex),
            origin,
            fmt_birth(s)
        ),
    );
    let civ0 = s.birth_civ.and_then(|c| civ_names.get(&c)).cloned().unwrap_or_else(|| "?".into());
    let _ = std::fmt::Write::write_fmt(
        &mut md,
        format_args!(
            "- 出生归属：{}；观察起点：第 {} 年（{} 岁）\n",
            civ0, s.start_year, s.start_age
        ),
    );
    if let Some(mid) = s.mother_id {
        let _ = std::fmt::Write::write_fmt(
            &mut md,
            format_args!(
                "- 母亲：id={}；出生时母亲年龄：{} 岁\n",
                mid,
                s.mother_age_at_birth.map(|v| v.to_string()).unwrap_or_else(|| "?".into())
            ),
        );
    }
    if let Some(t) = &s.notable_title {
        let _ = std::fmt::Write::write_fmt(&mut md, format_args!("- 名号：{}\n", t));
    }
    if let Some(d) = &s.death {
        let _ = std::fmt::Write::write_fmt(
            &mut md,
            format_args!(
                "- 结局：第 {} 年去世，享年 {} 岁；死因：{}；终属 {}\n",
                d.year,
                d.age,
                d.cause,
                civ_names.get(&d.civ).cloned().unwrap_or_else(|| "?".into())
            ),
        );
    } else {
        let _ = std::fmt::Write::write_fmt(
            &mut md,
            format_args!("- 结局：活到第 {} 年世界终点（观察结束时仍健在）\n", s.years.last().map(|y| y.year).unwrap_or(s.start_year)),
        );
    }
    if !s.children.is_empty() {
        let ages: Vec<String> = s
            .children
            .iter()
            .map(|c| format!("{}年（{}岁）", c.year, c.mother_age))
            .collect();
        let _ = std::fmt::Write::write_fmt(
            &mut md,
            format_args!(
                "- 生育 {} 次；生育年龄：{}；最小 {} 岁 / 最大 {} 岁\n",
                s.children.len(),
                ages.join("、"),
                s.children.iter().map(|c| c.mother_age).min().unwrap_or(0),
                s.children.iter().map(|c| c.mother_age).max().unwrap_or(0)
            ),
        );
    } else {
        let _ = std::fmt::Write::write_fmt(&mut md, format_args!("- 无生育记录（或非本样本所生）\n"));
    }
    let langs: std::collections::BTreeSet<u8> = s.years.iter().map(|y| y.lang).collect();
    let lnames: Vec<String> = langs
        .iter()
        .map(|l| lang_names.get(*l as usize).cloned().unwrap_or_else(|| format!("语言#{l}")))
        .collect();
    let _ = std::fmt::Write::write_fmt(&mut md, format_args!("- 使用过的语言：{}\n", lnames.join(" → ")));
    let ev = story_timeline(s);
    if ev.is_empty() {
        let _ = std::fmt::Write::write_fmt(&mut md, format_args!("- 一生：角色、归属与居所基本稳定\n"));
    } else {
        let _ = std::fmt::Write::write_fmt(&mut md, format_args!("- 一生节点：\n"));
        for e in ev.iter().take(30) {
            let _ = std::fmt::Write::write_fmt(&mut md, format_args!("  - {}\n", e));
        }
        if ev.len() > 30 {
            let _ = std::fmt::Write::write_fmt(&mut md, format_args!("  - …（其余 {} 条见 life_samples.jsonl）\n", ev.len() - 30));
        }
    }
    let _ = std::fmt::Write::write_fmt(
        &mut md,
        format_args!(
            "- 逐年记录：{} 年（第 {}–{} 年；完整字段见 life_samples.jsonl）\n\n",
            s.years.len(),
            s.years.first().map(|y| y.year).unwrap_or(s.start_year),
            s.years.last().map(|y| y.year).unwrap_or(s.start_year)
        ),
    );
    md
}

fn select_stories(samples: &[LifeSample]) -> Vec<&LifeSample> {
    let mut chosen: Vec<usize> = Vec::new();
    let mut add = |i: usize, chosen: &mut Vec<usize>| {
        if !chosen.contains(&i) {
            chosen.push(i);
        }
    };
    // initial samples: up to 2
    for (i, s) in samples.iter().enumerate() {
        if s.origin == "initial" && chosen.len() < 2 {
            add(i, &mut chosen);
        }
    }
    // notable samples: up to 2
    let mut n_not = 0;
    for (i, s) in samples.iter().enumerate() {
        if s.origin == "notable" && n_not < 2 {
            add(i, &mut chosen);
            n_not += 1;
        }
    }
    // newborn with most children
    if let Some((i, _)) = samples
        .iter()
        .enumerate()
        .filter(|(_, s)| s.origin == "newborn" && !s.children.is_empty())
        .max_by_key(|(_, s)| s.children.len())
    {
        add(i, &mut chosen);
    }
    // longest-lived / oldest death
    if let Some((i, _)) = samples
        .iter()
        .enumerate()
        .filter(|(_, s)| s.death.is_some())
        .max_by_key(|(_, s)| s.death.as_ref().map(|d| d.age).unwrap_or(0))
    {
        add(i, &mut chosen);
    }
    // migrated / changed civ
    if let Some((i, _)) = samples.iter().enumerate().find(|(_, s)| {
        let mut civs: Vec<u16> = s.years.iter().map(|y| y.civ).collect();
        civs.dedup();
        civs.len() > 1
    }) {
        add(i, &mut chosen);
    }
    // woman with children
    if let Some((i, _)) = samples
        .iter()
        .enumerate()
        .find(|(_, s)| s.sex == 0 && !s.children.is_empty())
    {
        add(i, &mut chosen);
    }
    // fill up to 10
    for i in 0..samples.len() {
        if chosen.len() >= 10 {
            break;
        }
        add(i, &mut chosen);
    }
    chosen.into_iter().filter_map(|i| samples.get(i)).collect()
}

pub fn write_life_reports(
    data: &LifeData,
    dir: &Path,
    civ_names: &HashMap<u16, String>,
    lang_names: &[String],
) -> Result<Vec<String>, String> {
    // 1) jsonl
    let mut jsonl = String::new();
    for s in &data.samples {
        let line = serde_json::to_string(s).map_err(|e| format!("life json: {e}"))?;
        jsonl.push_str(&line);
        jsonl.push('\n');
    }
    fs::write(dir.join("life_samples.jsonl"), jsonl).map_err(|e| format!("write life_samples.jsonl: {e}"))?;

    // 2) anomaly report
    let mut md = String::new();
    md.push_str(&format!("# 个体一生与异常审计（世界 #{:03}）\n\n", data.world));
    md.push_str(&format!(
        "- 运行：{} 年；初始人口 {}；终局人口 {}；累计出生 {}；累计死亡 {}\n",
        data.years_run, data.initial_pop, data.final_pop, data.births_total, data.deaths_total
    ));
    md.push_str(&format!("- 采样：{} 个完整人生（初始个体 + 定期抽取的新生儿 + 名人，受上限控制）\n\n", data.samples.len()));
    md.push_str("## 审计结果\n\n| 检查 | 结果 | 详情 |\n|---|---|---|\n");
    for c in &data.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            c.name,
            if c.pass { "✅ PASS" } else { "❌ FAIL" },
            c.detail.replace('|', "／")
        ));
    }
    md.push_str("\n## 全量出生年龄分布（母亲年龄 → 次数）\n\n");
    let mut any = false;
    for (age, &cnt) in data.global.birth_age_hist.iter().enumerate() {
        if cnt > 0 {
            any = true;
            md.push_str(&format!("- {} 岁：{} 次\n", age, cnt));
        }
    }
    if !any {
        md.push_str("- （无出生记录）\n");
    }
    md.push_str("\n## 全量死亡年龄（只列非零）\n\n");
    let mut any = false;
    for (age, &cnt) in data.global.death_age_hist.iter().enumerate() {
        if cnt > 0 {
            any = true;
            md.push_str(&format!("- {} 岁：{} 次\n", age, cnt));
        }
    }
    if !any {
        md.push_str("- （无死亡记录）\n");
    }
    md.push_str("\n## 死因统计\n\n");
    for (cause, cnt) in &data.global.death_by_cause {
        md.push_str(&format!("- {}：{} 人\n", cause, cnt));
    }
    md.push_str("\n## 对「10 岁生娃 / 100 岁又生娃」的直接回答\n\n");
    let under15: u64 = data.global.birth_age_hist[..15].iter().sum();
    let over45: u64 = data.global.birth_age_hist[46..].iter().sum();
    md.push_str(&format!(
        "- 全量 {} 次出生中，母亲 <15 岁：{} 次；>45 岁：{} 次。\n",
        data.global.births_seen, under15, over45
    ));
    md.push_str("- 模型的生育窗口固定为 15–45 岁（14 岁成年），所以 10 岁生娃、100 岁生娃在规则上不可能；上面是全量审计而不是只抽样。\n");
    md.push_str("- 合法例外：神权/王权社会允许“圣童/神童/幼主/长者贤者”。他们保留「孩童/长者」角色，只被记为名人并加成属性；成年后再按角色分配成为祭司/学者等，不视为年龄-角色异常。\n");
    md.push_str("- 如果你希望把成年/生育下限改到 16 或 18 岁，只需调一个参数；目前保留历史向的 15–45。\n\n");
    md.push_str("## 样本清单\n\n| # | 性别 | 来源 | 出生/起点 | 结局 | 生育次数 | 语言数 | 备注 |\n|---:|---|---|---|---|---:|---:|---|\n");
    for s in &data.samples {
        let fate = match &s.death {
            Some(d) => format!("{} 年亡（{} 岁，{}）", d.year, d.age, d.cause),
            None => "活到终点".into(),
        };
        let langs: std::collections::BTreeSet<u8> = s.years.iter().map(|y| y.lang).collect();
        md.push_str(&format!(
            "| {} | {} | {} | 第{}年/{}岁 | {} | {} | {} | {} |\n",
            s.id,
            sex_cn(s.sex),
            s.origin,
            s.start_year,
            s.start_age,
            fate,
            s.children.len(),
            langs.len(),
            s.notable_title.clone().unwrap_or_default()
        ));
    }
    fs::write(dir.join("anomaly_report.md"), md).map_err(|e| format!("write anomaly_report.md: {e}"))?;

    // 3) life stories
    let mut md = String::new();
    md.push_str(&format!("# 世界 #{:03} · 个体一生故事\n\n", data.world));
    md.push_str(&format!("> 从 {} 个采样中挑出的完整一生；逐年数据在 `life_samples.jsonl`；异常审计在 `anomaly_report.md`。\n\n", data.samples.len()));
    for s in select_stories(&data.samples) {
        md.push_str(&render_sample_story(s, civ_names, lang_names));
        md.push_str("---\n\n");
    }
    fs::write(dir.join("life_stories.md"), md).map_err(|e| format!("write life_stories.md: {e}"))?;

    Ok(vec![
        "life_samples.jsonl".into(),
        "life_stories.md".into(),
        "anomaly_report.md".into(),
    ])
}
