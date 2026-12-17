//! Civilizations: archetypes, culture, institutions, technology.

use crate::person::*;

pub const N_TECH: usize = 6;
pub const TECH_AGRI: usize = 0;
pub const TECH_MIL: usize = 1;
pub const TECH_INFO: usize = 2;
pub const TECH_ADMIN: usize = 3;
pub const TECH_HEALTH: usize = 4;
pub const TECH_NAV: usize = 5;
pub const TECH_KEYS: [&str; N_TECH] = ["agri", "mil", "info", "admin", "health", "nav"];
pub const TECH_CN: [&str; N_TECH] = ["农业", "军事", "信息", "治理", "医疗", "交通"];

pub const TECH_LEVELS: [[&str; 9]; N_TECH] = [
    ["采集狩猎", "刀耕火种", "灌溉农业", "犁耕", "轮作", "育种选种", "集约农业", "农业改良", "机械化"],
    ["石器棍棒", "石矛弓箭", "青铜兵器", "铁器军队", "骑兵战阵", "火药", "常备军", "近代陆军", "工业化军队"],
    ["口语", "记号结绳", "文字", "纸笔", "印刷", "邮政驿传", "电报", "广播", "互联网"],
    ["部落习惯", "长老议事", "酋邦", "成文法", "官僚制", "税收体系", "常备官僚", "科层制", "集权官僚制"],
    ["巫医", "草药", "卫生习惯", "隔离", "解剖医学", "公共卫生", "疫苗", "抗生素", "现代医疗"],
    ["徒步", "独木舟", "风帆", "道路马车", "罗盘航海", "远洋船队", "铁路", "汽车", "航空"],
];

/// E: tech is no longer capped at 8.  0..=8 keep human-readable exemplars;
/// above 8 we return a neutral capability label (the historian names it later).
pub fn tech_name(domain: usize, level: i32) -> String {
    if level <= 0 {
        return TECH_LEVELS[domain][0].to_string();
    }
    if level <= 8 {
        return TECH_LEVELS[domain][level as usize].to_string();
    }
    format!("{}能力 L{}", TECH_CN[domain], level)
}

pub struct Archetype {
    pub key: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    /// mean of 12 traits: risk, hoard, self, in_group, xeno, purity, territory, fertility, curiosity, religiosity, zeal, memory
    pub mean: [f32; N_TRAITS],
    /// yearly drift on the 12 traits (e.g. secularization = religiosity/zeal negative)
    pub trend: [f32; N_TRAITS],
    pub stability: f32,
    pub sigma: f32,
}

pub const ARCHETYPES: [Archetype; 12] = [
    Archetype {
        key: "theocratic",
        name: "神权型",
        desc: "神权但根基不牢：信仰/狂热逐年退潮，世俗化趋势明显",
        mean: [55.0, 55.0, 55.0, 70.0, 60.0, 70.0, 50.0, 60.0, 35.0, 82.0, 74.0, 72.0],
        trend: [0.0, 0.0, 0.0, 0.0, -0.02, -0.01, 0.0, 0.0, 0.025, -0.055, -0.045, -0.01],
        stability: 46.0,
        sigma: 17.0,
    },
    Archetype {
        key: "martial",
        name: "军国型",
        desc: "以战立族，排外与领土欲强，好奇与信仰偏低",
        mean: [38.0, 55.0, 45.0, 68.0, 72.0, 58.0, 78.0, 60.0, 36.0, 42.0, 58.0, 55.0],
        trend: [0.0, 0.0, 0.0, 0.0, -0.015, 0.0, 0.0, 0.0, 0.015, -0.005, -0.01, 0.0],
        stability: 58.0,
        sigma: 15.0,
    },
    Archetype {
        key: "agrarian",
        name: "农耕型",
        desc: "重储粮、怕风险、安土重迁，记忆与繁衍稳",
        mean: [68.0, 72.0, 64.0, 62.0, 46.0, 56.0, 42.0, 68.0, 40.0, 58.0, 42.0, 64.0],
        trend: [0.0, 0.0, 0.0, 0.0, -0.005, 0.0, 0.0, 0.0, 0.02, -0.01, -0.005, 0.0],
        stability: 64.0,
        sigma: 13.0,
    },
    Archetype {
        key: "mercantile",
        name: "商贸型",
        desc: "好奇、开放、重积累；排外低，信仰弱",
        mean: [46.0, 66.0, 50.0, 48.0, 32.0, 40.0, 45.0, 52.0, 72.0, 40.0, 35.0, 45.0],
        trend: [0.0, 0.0, 0.0, 0.0, -0.01, 0.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0],
        stability: 55.0,
        sigma: 14.0,
    },
    Archetype {
        key: "scholarly",
        name: "学者型",
        desc: "好奇极高、重记忆与秩序；生育与领土欲低",
        mean: [55.0, 50.0, 50.0, 52.0, 40.0, 55.0, 38.0, 44.0, 84.0, 45.0, 38.0, 68.0],
        trend: [0.0, 0.0, 0.0, 0.0, -0.005, 0.0, 0.0, 0.0, 0.005, -0.02, 0.0, 0.0],
        stability: 52.0,
        sigma: 14.0,
    },
    Archetype {
        key: "egalitarian",
        name: "平等型",
        desc: "边界感弱、排外低、秩序需求低，靠共识与互惠",
        mean: [55.0, 38.0, 52.0, 62.0, 28.0, 35.0, 42.0, 58.0, 58.0, 48.0, 40.0, 52.0],
        trend: [0.0, 0.0, 0.0, 0.0, -0.01, 0.005, 0.0, 0.0, 0.005, -0.005, 0.0, 0.0],
        stability: 56.0,
        sigma: 14.0,
    },
    Archetype {
        key: "hierarchical",
        name: "等级型",
        desc: "重秩序、纯洁与记忆，等级森严，阶层固化",
        mean: [58.0, 68.0, 55.0, 72.0, 56.0, 74.0, 58.0, 58.0, 42.0, 60.0, 48.0, 72.0],
        trend: [0.0, 0.0, 0.0, 0.0, -0.005, -0.01, 0.0, 0.0, 0.015, -0.01, 0.0, 0.0],
        stability: 64.0,
        sigma: 14.0,
    },
    Archetype {
        key: "evangelical",
        name: "传教型",
        desc: "狂热高、使命强，扩张靠说服而非刀剑；易过热后退潮",
        mean: [48.0, 45.0, 48.0, 62.0, 42.0, 58.0, 55.0, 64.0, 55.0, 82.0, 86.0, 58.0],
        trend: [0.0, 0.0, 0.0, 0.0, -0.01, 0.0, 0.0, 0.0, 0.01, -0.03, -0.04, 0.0],
        stability: 50.0,
        sigma: 16.0,
    },
    Archetype {
        key: "nomadic",
        name: "游群型",
        desc: "不囤积、爱迁徙、领土与好奇强，稳定度低",
        mean: [42.0, 28.0, 48.0, 64.0, 52.0, 45.0, 72.0, 60.0, 66.0, 50.0, 52.0, 48.0],
        trend: [0.0, 0.01, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0],
        stability: 44.0,
        sigma: 16.0,
    },
    Archetype {
        key: "isolationist",
        name: "闭关型",
        desc: "排外、保守、记忆深；随信息流通会缓慢开门",
        mean: [70.0, 68.0, 64.0, 78.0, 78.0, 66.0, 42.0, 56.0, 25.0, 65.0, 55.0, 70.0],
        trend: [0.0, 0.0, 0.0, 0.0, -0.02, 0.0, 0.0, 0.0, 0.015, -0.01, 0.0, 0.0],
        stability: 58.0,
        sigma: 13.0,
    },
    Archetype {
        key: "secular_hedonist",
        name: "世俗享乐型",
        desc: "低信仰、低囤积、重当下与繁衍；稳定度低，易被叙事动员",
        mean: [45.0, 25.0, 55.0, 45.0, 35.0, 28.0, 38.0, 66.0, 68.0, 22.0, 18.0, 32.0],
        trend: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.005, -0.015, 0.0, 0.0],
        stability: 44.0,
        sigma: 17.0,
    },
    Archetype {
        key: "syncretic",
        name: "融合型",
        desc: "包容、好奇、叙事杂糅；边界弱，易吸收外来文化",
        mean: [52.0, 52.0, 52.0, 45.0, 22.0, 38.0, 48.0, 58.0, 70.0, 52.0, 42.0, 56.0],
        trend: [0.0, 0.0, 0.0, 0.0, -0.01, 0.0, 0.0, 0.0, 0.005, -0.01, 0.0, 0.0],
        stability: 50.0,
        sigma: 15.0,
    },
];

pub fn archetype_by_key(key: &str) -> Option<usize> {
    ARCHETYPES.iter().position(|a| a.key == key || a.name == key)
}

#[derive(Clone)]
pub struct Civ {
    pub id: u16,
    pub alive: bool,
    pub name: String,
    pub color: u8,
    pub archetype: u8,
    /// current cultural baseline (0..100) for the 12 traits
    pub culture: [f32; N_TRAITS],
    pub trend: [f32; N_TRAITS],
    pub sigma: f32,
    /// institutional structure axes (0..100), emergent
    pub stability: f32,
    pub legitimacy: f32,
    pub centralization: f32,
    pub hierarchy: f32,
    pub openness: f32,
    /// C: 参与/发言权（0–100）；谁有 voice，与 openness（文化开放）和 centralization（集权）分开
    pub participation: f32,
    /// C: 对统治者的约束/分权（0–100）
    pub constraints: f32,
    /// C2: 倒车计数（精英反扑/强人政变）与再民主化计数
    pub backslides: u16,
    pub backslides_failed: u16,
    pub restorations: u16,
    pub was_representative: bool,
    pub last_backslide_year: u16,
    /// C3: 制度资本 IC（0–100）：任期锁/反金权/罢免轮替/紧急状态日落/法治等反倒车机关；
    /// 需要教育/信息/约束/合法性持续维护，不投入会衰减。
    pub institutional_capital: f32,
    /// C4: 海军存量（0–100；沿海人口/航海技术/财富/信息维护；不维护衰减）
    pub navy: f32,
    /// C4: 国家民族意识存量（0–100；个体忠诚/信仰/技能/信息/教育/语言统一维护；不维护衰减）
    pub national_consciousness: f32,
    /// C4: 沿海领土占比（由地图/实际控制格计算；海军的基础）
    pub coastal_share: f32,
    pub sacred: f32,
    pub inequality: f32,
    pub elite_share: f32,
    pub cohesion: f32,
    pub info_flow: f32,
    /// E: 教育/识字存量（0–100），影响研究速度与发明概率
    pub education: f32,
    /// F: 人口加权均值（由 update_civs/recompute_means 维护；占位字段接线后用于合法性/凝聚/分裂）
    pub mean_skill: f32,
    pub mean_wealth: f32,
    pub mean_belief: f32,
    pub mean_loyalty: f32,
    pub food_store: f64,
    pub food_ratio: f32,
    pub harvest_mod: f32,
    pub tech: [f32; N_TECH],
    pub research: [f32; N_TECH],
    pub capital: (u8, u8),
    pub founded: u16,
    pub creed: String,
    pub pop: u32,
    pub territory: u16,
    pub warriors: u32,
    pub mean_drives: [f32; N_TRAITS],
    pub trait_std: f32,
    pub at_war: bool,
    pub wars_won: u16,
    pub wars_lost: u16,
    pub fission_count: u16,
    pub flag_secularized: bool,
    pub flag_reformed: bool,
    pub last_famine_year: u16,
    pub last_revolt_year: u16,
    pub last_epidemic_year: u16,
    pub last_war_year: u16,
    pub last_union_year: u16,
    /// 主体语言 id（langs 表索引）
    pub lang: u8,
    /// 境内非主体语言人口占比
    pub lang_frac: f32,
    /// 境内各语言与主体语言的平均互懂度
    pub lang_comm: f32,
    pub last_babel_year: u16,
}

impl Civ {
    pub fn placeholder(id: u16) -> Self {
        Civ {
            id,
            alive: false,
            name: String::new(),
            color: 0,
            archetype: 0,
            culture: [50.0; N_TRAITS],
            trend: [0.0; N_TRAITS],
            sigma: 14.0,
            stability: 50.0,
            legitimacy: 50.0,
            centralization: 40.0,
            hierarchy: 40.0,
            openness: 50.0,
            participation: 15.0,
            constraints: 10.0,
            backslides: 0,
            backslides_failed: 0,
            restorations: 0,
            was_representative: false,
            last_backslide_year: 0,
            institutional_capital: 12.0,
            navy: 0.0,
            national_consciousness: 0.0,
            coastal_share: 0.0,
            sacred: 50.0,
            inequality: 40.0,
            elite_share: 0.1,
            cohesion: 55.0,
            info_flow: 0.0,
            education: 5.0,
            mean_skill: 0.0,
            mean_wealth: 0.0,
            mean_belief: 50.0,
            mean_loyalty: 50.0,
            food_store: 0.0,
            food_ratio: 1.0,
            harvest_mod: 1.0,
            tech: [0.0; N_TECH],
            research: [0.0; N_TECH],
            capital: (0, 0),
            founded: 0,
            creed: String::new(),
            pop: 0,
            territory: 0,
            warriors: 0,
            mean_drives: [50.0; N_TRAITS],
            trait_std: 15.0,
            at_war: false,
            wars_won: 0,
            wars_lost: 0,
            fission_count: 0,
            flag_secularized: false,
            flag_reformed: false,
            last_famine_year: 0,
            last_revolt_year: 0,
            last_epidemic_year: 0,
            last_war_year: 0,
            last_union_year: 0,
            lang: 0,
            lang_frac: 0.0,
            lang_comm: 1.0,
            last_babel_year: 0,
        }
    }

    /// 行政单元层级：规模与整合程度（人类社会常见形态，随治理技术/规模发展，也可倒退）。
    /// 不把“稳定/信息型/等级”等其他信息塞进名字。
    pub fn polity_level(&self) -> &'static str {
        let admin = self.tech[TECH_ADMIN];
        let pop = self.pop;
        let cells = self.territory;
        let c = self.centralization;
        let h = self.hierarchy;
        let o = self.openness;
        let big = cells >= 600 || pop >= 30000;
        let huge = cells >= 900 || pop >= 70000;
        if admin < 1.0 {
            if pop < 400 && cells < 30 {
                "游群"
            } else if cells < 90 || (c < 42.0 && h < 50.0) {
                "部落"
            } else {
                "部落联盟"
            }
        } else if admin < 3.0 {
            if c < 38.0 && h < 45.0 && o >= 55.0 && cells >= 60 {
                "部落联盟"
            } else {
                "酋邦"
            }
        } else {
            // 成文法/官僚制之后：城邦 → 城邦联盟/王国 → 帝国
            let empire = match admin as u32 {
                0..=4 => huge && c >= 55.0 && h >= 55.0,
                5 => (big && c >= 52.0) || (huge && c >= 48.0),
                6..=7 => (cells >= 700 || pop >= 40000) && c >= 50.0,
                _ => c >= 50.0 && (cells >= 700 || pop >= 40000),
            };
            if empire {
                "帝国"
            } else if c >= 48.0 || h >= 58.0 {
                "王国"
            } else if cells >= 150 || pop >= 4500 {
                "城邦联盟"
            } else {
                "城邦"
            }
        }
    }

    /// 政体：权力怎么组织（长老/神权/贵族/议事/君主/官僚）。与“行政单元层级”分开。
    pub fn regime(&self) -> &'static str {
        let admin = self.tech[TECH_ADMIN];
        let c = self.centralization;
        let h = self.hierarchy;
        let s = self.sacred;
        let o = self.openness;
        let level = self.polity_level();
        if matches!(level, "游群" | "部落" | "部落联盟") {
            if s >= 60.0 {
                "神权制"
            } else if h >= 58.0 {
                "贵族制"
            } else if (o >= 55.0 && c < 42.0) || (self.participation >= 55.0 && self.constraints >= 45.0) {
                "议事制"
            } else {
                "长老制"
            }
        } else if level == "酋邦" {
            if s >= 60.0 {
                "神权制"
            } else if h >= 58.0 {
                "贵族制"
            } else if (o >= 55.0 && c < 42.0) || (self.participation >= 55.0 && self.constraints >= 45.0) {
                "议事制"
            } else {
                "酋长制"
            }
        } else if s >= 60.0 {
            "神权制"
        } else if self.elite_share >= 0.10 && self.inequality >= 38.0 && self.participation < 55.0 {
            // C3: 寡头/门阀——高精英占比+高不平等+低参与/低约束
            "寡头制"
        } else if h >= 58.0 {
            "贵族制"
        } else if self.participation >= 60.0 && self.constraints >= 55.0 {
            // C: 高参与 + 高约束 → 代议制（即使集权/官僚仍在）；门槛偏高，避免“一到 1000 年自动民主”
            "代议制"
        } else if admin >= 5.0 && c >= 55.0 {
            "官僚制"
        } else if c < 48.0 && (o >= 55.0 || self.participation >= 55.0) {
            "议事制"
        } else {
            "君主制"
        }
    }

    /// 展示用：`行政单元 · 政体`，如 `城邦联盟 · 议事制`。
    pub fn form_label(&self) -> String {
        format!("{} · {}", self.polity_level(), self.regime())
    }

    /// Structural code (for non-human forms / machine-readable description).
    pub fn form_code(&self) -> String {
        format!(
            "{{\"level\":\"{}\",\"regime\":\"{}\",\"centralization\":{:.0},\"hierarchy\":{:.0},\"openness\":{:.0},\"participation\":{:.0},\"constraints\":{:.0},\"ic\":{:.0},\"navy\":{:.0},\"nc\":{:.0},\"sacred\":{:.0},\"legitimacy\":{:.0},\"stability\":{:.0},\"inequality\":{:.0},\"cohesion\":{:.0},\"info_flow\":{:.0},\"skill\":{:.0},\"wealth\":{:.0},\"belief\":{:.0},\"loyalty\":{:.0},\"education\":{:.0}}}",
            self.polity_level(),
            self.regime(),
            self.centralization,
            self.hierarchy,
            self.openness,
            self.participation,
            self.constraints,
            self.institutional_capital,
            self.navy,
            self.national_consciousness,
            self.sacred,
            self.legitimacy,
            self.stability,
            self.inequality,
            self.cohesion,
            self.info_flow,
            self.mean_skill,
            self.mean_wealth,
            self.mean_belief,
            self.mean_loyalty,
            self.education
        )
    }

    pub fn tech_max(&self) -> f32 {
        self.tech.iter().cloned().fold(0.0, f32::max)
    }

    pub fn tech_sum(&self) -> f32 {
        self.tech.iter().sum()
    }
}
