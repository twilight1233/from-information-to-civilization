//! Procedural 2D grid world: terrain, rivers, fertility.

use crate::rng::Rng;

pub const T_OCEAN: u8 = 0;
pub const T_PLAINS: u8 = 1;
pub const T_FOREST: u8 = 2;
pub const T_HILLS: u8 = 3;
pub const T_MOUNTAIN: u8 = 4;
pub const T_DESERT: u8 = 5;
pub const T_TUNDRA: u8 = 6;

pub const TERRAIN_CN: [&str; 7] = ["海洋", "平原", "森林", "丘陵", "山地", "沙漠", "苔原"];

pub struct WorldMap {
    pub w: usize,
    pub h: usize,
    pub terrain: Vec<u8>,
    pub fertility: Vec<u8>,
    pub owner: Vec<u16>,
    pub dev: Vec<u8>,
    pub river: Vec<u8>,
}

#[inline]
fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[inline]
fn hash01(seed: u64, x: i64, y: i64) -> f64 {
    let h = mix(
        seed ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F),
    );
    (h >> 11) as f64 / 9_007_199_254_740_992.0
}

fn vnoise(seed: u64, x: f64, y: f64) -> f64 {
    let x0 = x.floor() as i64;
    let y0 = y.floor() as i64;
    let fx = x - x0 as f64;
    let fy = y - y0 as f64;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash01(seed, x0, y0);
    let b = hash01(seed, x0 + 1, y0);
    let c = hash01(seed, x0, y0 + 1);
    let d = hash01(seed, x0 + 1, y0 + 1);
    let top = a + (b - a) * sx;
    let bot = c + (d - c) * sx;
    top + (bot - top) * sy
}

fn fbm(seed: u64, x: f64, y: f64, octaves: u32) -> f64 {
    let mut amp = 1.0;
    let mut freq = 1.0;
    let mut sum = 0.0;
    let mut norm = 0.0;
    for _ in 0..octaves {
        sum += amp * vnoise(seed, x * freq, y * freq);
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / norm
}

impl WorldMap {
    pub fn generate(w: usize, h: usize, rng: &mut Rng) -> Self {
        let n = w * h;
        let s_e1 = rng.next_u64();
        let s_e2 = rng.next_u64();
        let s_e3 = rng.next_u64();
        let s_m1 = rng.next_u64();
        let s_m2 = rng.next_u64();
        let s_t1 = rng.next_u64();

        let mut elev = vec![0.0f64; n];
        for y in 0..h {
            for x in 0..w {
                let fx = x as f64 / w as f64;
                let fy = y as f64 / h as f64;
                let raw = 0.58 * fbm(s_e1, fx * 3.6, fy * 3.6, 5)
                    + 0.27 * fbm(s_e2, fx * 7.2, fy * 7.2, 4)
                    + 0.15 * fbm(s_e3, fx * 15.0, fy * 15.0, 3);
                let dx = fx - 0.5;
                let dy = fy - 0.5;
                let dist = (dx * dx + dy * dy).sqrt();
                // gentle falloff so edges are more ocean, interior more land
                elev[y * w + x] = raw - 0.16 * dist + 0.06;
            }
        }

        // Choose sea level by target land fraction (44%-52%).
        let land_frac = 0.44 + 0.08 * rng.f64();
        let mut sorted = elev.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let sea = sorted[((1.0 - land_frac) * n as f64) as usize];

        let mut terrain = vec![T_OCEAN; n];
        let mut is_land = vec![false; n];
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if elev[i] < sea {
                    continue;
                }
                is_land[i] = true;
                let fx = x as f64 / w as f64;
                let fy = y as f64 / h as f64;
                let rel = ((elev[i] - sea) / (1.0 - sea).max(1e-6)).clamp(0.0, 1.0);
                let moist = 0.55 * fbm(s_m1, fx * 4.2, fy * 4.2, 4)
                    + 0.45 * fbm(s_m2, fx * 9.0, fy * 9.0, 3);
                let lat = (fy * 2.0 - 1.0).abs();
                let temp = (1.0 - lat * 0.85 + (fbm(s_t1, fx * 2.2, fy * 2.2, 2) - 0.5) * 0.35)
                    .clamp(0.0, 1.0);
                let t = if rel > 0.60 {
                    T_MOUNTAIN
                } else if rel > 0.34 {
                    T_HILLS
                } else if temp < 0.22 {
                    T_TUNDRA
                } else if moist < 0.33 {
                    T_DESERT
                } else if moist > 0.58 {
                    T_FOREST
                } else {
                    T_PLAINS
                };
                terrain[i] = t;
            }
        }

        // Rivers: follow steepest descent from high cells to the sea.
        let mut river = vec![0u8; n];
        let mut starts: Vec<(f64, usize)> = (0..n)
            .filter(|&i| matches!(terrain[i], T_HILLS | T_MOUNTAIN))
            .map(|i| (elev[i], i))
            .collect();
        starts.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        let river_count = 8 + rng.range_usize(7);
        let mut made = 0;
        for &(_, start) in starts.iter() {
            if made >= river_count {
                break;
            }
            if rng.f64() < 0.55 {
                continue;
            }
            let mut cur = start;
            let mut visited = vec![false; n];
            let mut steps = 0;
            let mut path = Vec::new();
            let mut reached_sea = false;
            while steps < 90 {
                if visited[cur] {
                    break;
                }
                visited[cur] = true;
                path.push(cur);
                let cx = cur % w;
                let cy = cur / w;
                let mut best: Option<(usize, f64)> = None;
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = cx as i32 + dx;
                        let ny = cy as i32 + dy;
                        if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                            continue;
                        }
                        let ni = ny as usize * w + nx as usize;
                        if terrain[ni] == T_OCEAN {
                            reached_sea = true;
                            best = Some((ni, -1.0));
                            break;
                        }
                        if elev[ni] < elev[cur] {
                            match best {
                                Some((_, be)) if be <= elev[ni] => {}
                                _ => best = Some((ni, elev[ni])),
                            }
                        }
                    }
                    if reached_sea {
                        break;
                    }
                }
                match best {
                    Some((ni, _)) if terrain[ni] == T_OCEAN => {
                        reached_sea = true;
                        break;
                    }
                    Some((ni, _)) => cur = ni,
                    None => break,
                }
                steps += 1;
            }
            if reached_sea && path.len() >= 6 {
                for &i in &path {
                    if terrain[i] != T_OCEAN {
                        river[i] = 1;
                    }
                }
                made += 1;
            }
        }

        // Fertility from terrain, moisture, temp, river adjacency.
        let mut fertility = vec![0u8; n];
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if terrain[i] == T_OCEAN {
                    continue;
                }
                let fx = x as f64 / w as f64;
                let fy = y as f64 / h as f64;
                let moist = 0.55 * fbm(s_m1, fx * 4.2, fy * 4.2, 4)
                    + 0.45 * fbm(s_m2, fx * 9.0, fy * 9.0, 3);
                let lat = (fy * 2.0 - 1.0).abs();
                let temp = (1.0 - lat * 0.85).clamp(0.0, 1.0);
                let base: f64 = match terrain[i] {
                    T_PLAINS => 150.0,
                    T_FOREST => 112.0,
                    T_HILLS => 88.0,
                    T_MOUNTAIN => 10.0,
                    T_DESERT => 26.0,
                    T_TUNDRA => 42.0,
                    _ => 0.0,
                };
                let mut f = base * (0.72 + 0.55 * moist) * (0.55 + 0.55 * temp);
                if river[i] == 1 {
                    f += 48.0;
                } else if river_adjacent(&river, w, h, x, y) {
                    f += 18.0;
                }
                f += (rng.f64() - 0.5) * 14.0;
                fertility[i] = f.clamp(0.0, 255.0) as u8;
            }
        }

        WorldMap {
            w,
            h,
            terrain,
            fertility,
            owner: vec![0u16; n],
            dev: vec![0u8; n],
            river,
        }
    }

    #[inline]
    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.w + x
    }

    #[inline]
    pub fn is_land(&self, i: usize) -> bool {
        self.terrain[i] != T_OCEAN
    }

    #[inline]
    pub fn is_habitable(&self, i: usize) -> bool {
        !matches!(self.terrain[i], T_OCEAN | T_MOUNTAIN)
    }

    pub fn land_count(&self) -> usize {
        self.terrain.iter().filter(|&&t| t != T_OCEAN).count()
    }
}

fn river_adjacent(river: &[u8], w: usize, h: usize, x: usize, y: usize) -> bool {
    for dy in -1i32..=1 {
        for dx in -1i32..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                continue;
            }
            if river[ny as usize * w + nx as usize] == 1 {
                return true;
            }
        }
    }
    false
}
