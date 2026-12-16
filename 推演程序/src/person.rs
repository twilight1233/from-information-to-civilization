//! The atomic "instance": one human being, a compact rule-driven object.
//! 32 bytes, Copy, no heap allocation.

pub const N_TRAITS: usize = 12;

// 四干 -> 12 子维度
pub const T_RISK: usize = 0; // 风险厌恶 (存续)
pub const T_HOARD: usize = 1; // 资源囤积 (存续)
pub const T_SELF: usize = 2; // 自保优先 (存续)
pub const T_INGROUP: usize = 3; // 内外边界 (区分)
pub const T_XENO: usize = 4; // 排外强度 (区分)
pub const T_PURITY: usize = 5; // 秩序/纯洁 (区分)
pub const T_TERRITORY: usize = 6; // 领土欲 (扩展)
pub const T_FERTILITY: usize = 7; // 繁衍欲 (扩展)
pub const T_CURIOSITY: usize = 8; // 好奇探索 (扩展)
pub const T_RELIGIOSITY: usize = 9; // 信仰强度 (叙事)
pub const T_ZEAL: usize = 10; // 使命狂热 (叙事)
pub const T_MEMORY: usize = 11; // 历史记忆 (叙事)

pub const TRAIT_KEYS: [&str; N_TRAITS] = [
    "risk", "hoard", "self", "in_group", "xeno", "purity", "territory", "fertility", "curiosity",
    "religiosity", "zeal", "memory",
];
pub const TRAIT_CN: [&str; N_TRAITS] = [
    "风险厌恶", "资源囤积", "自保优先", "内外边界", "排外强度", "秩序纯洁", "领土欲", "繁衍欲",
    "好奇探索", "信仰强度", "使命狂热", "历史记忆",
];

pub fn trait_index(key: &str) -> Option<usize> {
    TRAIT_KEYS.iter().position(|k| *k == key)
}

// Roles (occupation / class position)
pub const ROLE_CHILD: u8 = 0;
pub const ROLE_FARMER: u8 = 1;
pub const ROLE_WARRIOR: u8 = 2;
pub const ROLE_ARTISAN: u8 = 3;
pub const ROLE_PRIEST: u8 = 4;
pub const ROLE_SCHOLAR: u8 = 5;
pub const ROLE_ELITE: u8 = 6;
pub const ROLE_MERCHANT: u8 = 7;
pub const ROLE_ELDER: u8 = 8;
pub const ROLE_CN: [&str; 9] = [
    "孩童", "农人", "战士", "工匠", "祭司", "学者", "首领/贵族", "商人", "长者",
];

/// Food-production efficiency of an adult in this role.
pub const ROLE_WORK: [f32; 9] = [0.0, 1.0, 0.65, 0.80, 0.55, 0.50, 0.35, 0.75, 0.35];

/// Hunger exposure multiplier for mortality / satiety.
pub const ROLE_EXPOSURE: [f32; 9] = [1.15, 1.0, 0.95, 0.9, 0.75, 0.8, 0.55, 0.85, 1.15];

/// Relative research contribution (before multiplying by curiosity factor).
pub const ROLE_RESEARCH: [f32; 9] = [0.0, 0.002, 0.002, 0.012, 0.008, 0.050, 0.004, 0.006, 0.002];

pub const FLAG_ALIVE: u8 = 1;
pub const FLAG_NOTABLE: u8 = 2;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Person {
    pub id: u32,
    pub civ: u16,
    pub x: u8,
    pub y: u8,
    pub age: u8,
    pub sex: u8,
    pub role: u8,
    pub health: u8,
    pub satiety: u8,
    pub flags: u8,
    pub wealth: u16,
    pub skill: u8,
    pub belief: u8,
    pub loyalty: u8,
    pub lang: u8,
    pub drives: [u8; N_TRAITS],
}

impl Person {
    #[inline]
    pub fn alive(&self) -> bool {
        self.flags & FLAG_ALIVE != 0
    }
    #[inline]
    pub fn is_adult(&self) -> bool {
        (14..60).contains(&self.age)
    }
    #[inline]
    pub fn is_elder(&self) -> bool {
        self.age >= 60
    }
    #[inline]
    pub fn is_elite_role(&self) -> bool {
        matches!(self.role, ROLE_PRIEST | ROLE_SCHOLAR | ROLE_ELITE)
    }
    #[inline]
    pub fn is_farmer(&self) -> bool {
        self.role == ROLE_FARMER
    }
}

/// Compile-time-ish size check: we promise 32 bytes per instance.
pub fn person_size() -> usize {
    std::mem::size_of::<Person>()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn person_is_compact() {
        assert_eq!(std::mem::size_of::<Person>(), 32);
    }
}
