//! SVG map renderer: political map + terrain + rivers + capitals + war arrows + alliance lines.

use crate::sim::{MapCiv, MapSnapshot, WorldResult};
use crate::world::*;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    ]
}

/// Distinct color for a civilization id (golden-angle hue).
pub fn civ_rgb(id: u8) -> [u8; 3] {
    let h = (id as f32 * 137.508 + 18.0) % 360.0;
    hsv_to_rgb(h, 0.62, 0.86)
}

fn terrain_rgb(t: u8) -> [u8; 3] {
    match t {
        T_OCEAN => [22, 52, 76],
        T_PLAINS => [214, 200, 140],
        T_FOREST => [104, 148, 88],
        T_HILLS => [176, 150, 108],
        T_MOUNTAIN => [136, 136, 146],
        T_DESERT => [228, 210, 154],
        T_TUNDRA => [196, 208, 202],
        _ => [100, 100, 100],
    }
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let f = |x: u8, y: u8| -> u8 { (x as f32 * (1.0 - t) + y as f32 * t).round() as u8 };
    [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])]
}

fn hex(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn wrap_chars(text: &str, max_chars: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut n = 0usize;
    for ch in text.chars() {
        if ch == '\n' || n >= max_chars {
            out.push(cur.clone());
            cur.clear();
            n = 0;
            if ch == '\n' {
                continue;
            }
        }
        cur.push(ch);
        n += 1;
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

fn render_snapshot(res: &WorldResult, snap: &MapSnapshot) -> String {
    let w = res.map_w;
    let h = res.map_h;
    let scale = ((520 / w.max(h)).clamp(2, 7)) as usize;
    let map_w = w * scale;
    let map_h = h * scale;
    let map_x = 24usize;
    let map_y = 78usize;
    let panel_x = map_x + map_w + 26;
    let panel_w = 420usize;

    // capital display positions (fallback: nearest owned cell)
    let mut cap_pos: Vec<(usize, usize)> = vec![(0, 0); 256];
    let mut has_cell: Vec<bool> = vec![false; 256];
    for c in &snap.civs {
        let id = c.id as usize;
        if id >= 256 {
            continue;
        }
        let cx = c.capital.0 as usize;
        let cy = c.capital.1 as usize;
        let ci = cy * w + cx;
        if ci < snap.owner.len() && snap.owner[ci] == c.id + 1 {
            cap_pos[id] = (cx, cy);
            has_cell[id] = true;
        } else {
            // find any owned cell
            for yy in 0..h {
                for xx in 0..w {
                    if snap.owner[yy * w + xx] == c.id + 1 {
                        cap_pos[id] = (xx, yy);
                        has_cell[id] = true;
                        break;
                    }
                }
                if has_cell[id] {
                    break;
                }
            }
        }
    }

    // borders between different owners
    let mut border_path = String::new();
    for yy in 0..h {
        for xx in 0..w {
            let i = yy * w + xx;
            let o = snap.owner.get(i).copied().unwrap_or(0);
            if o == 0 {
                continue;
            }
            if xx + 1 < w {
                let o2 = snap.owner.get(i + 1).copied().unwrap_or(0);
                if o2 != 0 && o2 != o {
                    let x = (map_x + (xx + 1) * scale) as f32;
                    let y0 = (map_y + yy * scale) as f32;
                    let y1 = (map_y + (yy + 1) * scale) as f32;
                    let _ = write!(border_path, "M{x:.1} {y0:.1}L{x:.1} {y1:.1}");
                }
            }
            if yy + 1 < h {
                let o2 = snap.owner.get(i + w).copied().unwrap_or(0);
                if o2 != 0 && o2 != o {
                    let y = (map_y + (yy + 1) * scale) as f32;
                    let x0 = (map_x + xx * scale) as f32;
                    let x1 = (map_x + (xx + 1) * scale) as f32;
                    let _ = write!(border_path, "M{x0:.1} {y:.1}L{x1:.1} {y:.1}");
                }
            }
        }
    }

    // assemble
    let mut svg = String::new();
    let _ = write!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="1000" viewBox="0 0 1000 1000" font-family="Noto Sans CJK SC, HarmonyOS Sans SC, Microsoft YaHei, PingFang SC, sans-serif">
<defs>
  <marker id="arrowRed" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" fill="#ff4d4f"/></marker>
  <marker id="arrowGreen" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" fill="#52c41a"/></marker>
</defs>
<rect x="0" y="0" width="1000" height="1000" fill="#0e1620"/>
<rect x="0" y="0" width="1000" height="58" fill="#111c28"/>
"##
    );
    let _ = write!(
        svg,
        r##"<text x="24" y="30" fill="#f2e8d5" font-size="20" font-weight="bold">世界 #{:02} · {}</text>
<text x="24" y="49" fill="#9fb2c8" font-size="11.5">civsim 文明推演器 · 行政主体版图 / 河流 / 都邑 / 战争与联盟 · 每格 {} px</text>
"##,
        res.world, esc(&snap.title), scale
    );
    // map background
    let _ = write!(
        svg,
        "<rect x=\"{map_x}\" y=\"{map_y}\" width=\"{map_w}\" height=\"{map_h}\" fill=\"#16344c\"/>"
    );
    let mut body = String::new();
    // Recompute runs here and emit rects with proper width.
    for yy in 0..h {
        let mut xx = 0usize;
        while xx < w {
            let i = yy * w + xx;
            let owner = snap.owner.get(i).copied().unwrap_or(0);
            let terrain = res.terrain[i];
            let river = res.river[i] == 1;
            let mut base = if owner > 0 {
                let civ = snap
                    .civs
                    .iter()
                    .find(|c| c.id + 1 == owner)
                    .map(|c| civ_rgb(c.color))
                    .unwrap_or([200, 200, 200]);
                mix(civ, terrain_rgb(terrain), 0.30)
            } else {
                terrain_rgb(terrain)
            };
            if river {
                base = mix(base, [64, 132, 196], 0.55);
            }
            let start = xx;
            xx += 1;
            while xx < w {
                let i2 = yy * w + xx;
                let o2 = snap.owner.get(i2).copied().unwrap_or(0);
                let t2 = res.terrain[i2];
                let r2 = res.river[i2] == 1;
                let mut col2 = if o2 > 0 {
                    let civ = snap
                        .civs
                        .iter()
                        .find(|c| c.id + 1 == o2)
                        .map(|c| civ_rgb(c.color))
                        .unwrap_or([200, 200, 200]);
                    mix(civ, terrain_rgb(t2), 0.30)
                } else {
                    terrain_rgb(t2)
                };
                if r2 {
                    col2 = mix(col2, [64, 132, 196], 0.55);
                }
                if col2 != base {
                    break;
                }
                xx += 1;
            }
            let x = map_x + start * scale;
            let y = map_y + yy * scale;
            let width = (xx - start) * scale;
            let _ = write!(
                body,
                "<rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{scale}\" fill=\"{}\"/>",
                hex(base)
            );
        }
    }
    svg.push_str(&body);
    let _ = write!(
        svg,
        "<rect x=\"{map_x}\" y=\"{map_y}\" width=\"{map_w}\" height=\"{map_h}\" fill=\"none\" stroke=\"#31465c\" stroke-width=\"1\"/>"
    );
    if !border_path.is_empty() {
        let _ = write!(
            svg,
            "<path d=\"{border_path}\" fill=\"none\" stroke=\"#10161c\" stroke-width=\"1.2\" opacity=\"0.85\"/>"
        );
    }

    // alliance lines (green dashed)
    for &(a, b) in &snap.alliances {
        let (ai, bi) = (a as usize, b as usize);
        if ai >= 256 || bi >= 256 || !has_cell[ai] || !has_cell[bi] || a == b {
            continue;
        }
        let (ax, ay) = cap_pos[ai];
        let (bx, by) = cap_pos[bi];
        let x0 = (map_x + ax * scale + scale / 2) as f32;
        let y0 = (map_y + ay * scale + scale / 2) as f32;
        let x1 = (map_x + bx * scale + scale / 2) as f32;
        let y1 = (map_y + by * scale + scale / 2) as f32;
        let _ = write!(
            svg,
            "<line x1=\"{x0:.1}\" y1=\"{y0:.1}\" x2=\"{x1:.1}\" y2=\"{y1:.1}\" stroke=\"#52c41a\" stroke-width=\"1.4\" stroke-dasharray=\"5 4\" opacity=\"0.65\" marker-end=\"url(#arrowGreen)\"/>"
        );
    }
    // war arrows (red)
    for &(a, b) in &snap.wars {
        let (ai, bi) = (a as usize, b as usize);
        if ai >= 256 || bi >= 256 || !has_cell[ai] || !has_cell[bi] || a == b {
            continue;
        }
        let (ax, ay) = cap_pos[ai];
        let (bx, by) = cap_pos[bi];
        let x0 = (map_x + ax * scale + scale / 2) as f32;
        let y0 = (map_y + ay * scale + scale / 2) as f32;
        let x1 = (map_x + bx * scale + scale / 2) as f32;
        let y1 = (map_y + by * scale + scale / 2) as f32;
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let (ux, uy) = (dx / len, dy / len);
        let sx0 = x0 + ux * 7.0;
        let sy0 = y0 + uy * 7.0;
        let sx1 = x1 - ux * 12.0;
        let sy1 = y1 - uy * 12.0;
        let _ = write!(
            svg,
            "<line x1=\"{sx0:.1}\" y1=\"{sy0:.1}\" x2=\"{sx1:.1}\" y2=\"{sy1:.1}\" stroke=\"#ff4d4f\" stroke-width=\"2.2\" opacity=\"0.9\" marker-end=\"url(#arrowRed)\"/>"
        );
    }

    // capitals + labels
    for c in &snap.civs {
        let id = c.id as usize;
        if id >= 256 || !has_cell[id] {
            continue;
        }
        let (cx, cy) = cap_pos[id];
        let px = (map_x + cx * scale + scale / 2) as f32;
        let py = (map_y + cy * scale + scale / 2) as f32;
        let _ = write!(
            svg,
            "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"3.6\" fill=\"#ffffff\" stroke=\"#111111\" stroke-width=\"1.2\"/>"
        );
        let lx = (px + 5.0).min((map_x + map_w) as f32 - 58.0);
        let ly = (py - 4.0).max((map_y + 10) as f32);
        let _ = write!(
            svg,
            "<text x=\"{lx:.1}\" y=\"{ly:.1}\" font-size=\"10\" fill=\"#0b0b0b\" stroke=\"#ffffff\" stroke-width=\"2.4\" paint-order=\"stroke\" opacity=\"0.95\">{}</text>",
            esc(&c.name)
        );
    }

    // side panel
    let mut sy = map_y as f32;
    let _ = write!(
        svg,
        "<text x=\"{panel_x}\" y=\"{sy:.0}\" fill=\"#f2e8d5\" font-size=\"14\" font-weight=\"bold\">格局速览</text>"
    );
    sy += 20.0;
    let total_pop: u32 = snap.civs.iter().map(|c| c.pop).sum();
    let total_cells: u32 = snap.civs.iter().map(|c| c.cells as u32).sum();
    let _ = write!(
        svg,
        "<text x=\"{panel_x}\" y=\"{sy:.0}\" fill=\"#b9c8d8\" font-size=\"11\">行政主体 {} 个 · 人口 {} · 已占 {} 格 · 战争 {} 场 · 联盟 {} 对</text>",
        snap.civs.len(),
        total_pop,
        total_cells,
        snap.wars.len(),
        snap.alliances.len()
    );
    sy += 18.0;
    let _ = write!(
        svg,
        "<line x1=\"{panel_x}\" y1=\"{sy:.0}\" x2=\"{}\" y2=\"{sy:.0}\" stroke=\"#2a3b4e\" stroke-width=\"1\"/>",
        panel_x + panel_w
    );
    sy += 18.0;
    let _ = write!(
        svg,
        "<text x=\"{panel_x}\" y=\"{sy:.0}\" fill=\"#e8d9b8\" font-size=\"12\" font-weight=\"bold\">图例 · 行政主体（人口 / 格数 / 层级·政体）</text>"
    );
    sy += 17.0;
    let mut sorted: Vec<&MapCiv> = snap.civs.iter().collect();
    sorted.sort_by(|a, b| b.pop.cmp(&a.pop));
    for c in &sorted {
        let col = hex(civ_rgb(c.color));
        let _ = write!(
            svg,
            "<rect x=\"{panel_x}\" y=\"{:.0}\" width=\"11\" height=\"11\" fill=\"{col}\" stroke=\"#0b0b0b\" stroke-width=\"0.6\"/>",
            sy - 9.0
        );
        let label = truncate_chars(&format!("{} · {}人 · {}格 · {}", c.name, human_num(c.pop), c.cells, c.form), 34);
        let _ = write!(
            svg,
            "<text x=\"{}\" y=\"{sy:.0}\" fill=\"#d7e0ea\" font-size=\"10.5\">{}</text>",
            panel_x + 16,
            esc(&label)
        );
        sy += 16.0;
    }
    // event notes
    if !snap.notes.is_empty() {
        sy += 8.0;
        let _ = write!(
            svg,
            "<line x1=\"{panel_x}\" y1=\"{sy:.0}\" x2=\"{}\" y2=\"{sy:.0}\" stroke=\"#2a3b4e\" stroke-width=\"1\"/>",
            panel_x + panel_w
        );
        sy += 20.0;
        let _ = write!(
            svg,
            "<text x=\"{panel_x}\" y=\"{sy:.0}\" fill=\"#e8d9b8\" font-size=\"12\" font-weight=\"bold\">本年地缘 / 大事</text>"
        );
        sy += 17.0;
        for note in &snap.notes {
            for line in wrap_chars(note, 32) {
                let _ = write!(
                    svg,
                    "<text x=\"{panel_x}\" y=\"{sy:.0}\" fill=\"#c9d6e4\" font-size=\"10.5\">{}</text>",
                    esc(&line)
                );
                sy += 15.5;
            }
            sy += 3.0;
        }
    }
    // footer legend for arrows: always below both the map and the side panel
    let footer_y = ((map_y + map_h + 26) as f32).max(sy + 14.0);
    let _ = write!(
        svg,
        "<line x1=\"24\" y1=\"{:.0}\" x2=\"70\" y2=\"{:.0}\" stroke=\"#ff4d4f\" stroke-width=\"2.2\" marker-end=\"url(#arrowRed)\"/><text x=\"78\" y=\"{:.0}\" fill=\"#c9d6e4\" font-size=\"10.5\">战争</text>",
        footer_y,
        footer_y,
        footer_y + 3.0
    );
    let _ = write!(
        svg,
        "<line x1=\"130\" y1=\"{:.0}\" x2=\"180\" y2=\"{:.0}\" stroke=\"#52c41a\" stroke-width=\"1.4\" stroke-dasharray=\"5 4\" marker-end=\"url(#arrowGreen)\"/><text x=\"188\" y=\"{:.0}\" fill=\"#c9d6e4\" font-size=\"10.5\">联盟</text>",
        footer_y,
        footer_y,
        footer_y + 3.0
    );
    let _ = write!(
        svg,
        "<text x=\"240\" y=\"{:.0}\" fill=\"#8fa2b6\" font-size=\"10.5\">色块=文明控制区（叠在浅色地形上）；蓝线=河流；白点=都邑；深色线=文明边界</text>",
        footer_y + 3.0
    );
    let svg_h = (footer_y + 44.0) as usize;
    let svg_w = (panel_x + panel_w + 20).max(1000);
    let _ = write!(
        svg,
        r##"<text x="24" y="{}" fill="#6f8499" font-size="10">世界种子 {} · civsim v{} · 地图由结构化快照自动生成；数字与文字仅供史官参考，不构成史实</text>
</svg>"##,
        svg_h - 12,
        &res.summary.world_seed_hex[..res.summary.world_seed_hex.len().min(16)],
        env!("CARGO_PKG_VERSION")
    );
    // fix root dimensions
    let fixed = svg.replacen(
        "width=\"1000\" height=\"1000\" viewBox=\"0 0 1000 1000\"",
        &format!("width=\"{svg_w}\" height=\"{svg_h}\" viewBox=\"0 0 {svg_w} {svg_h}\""),
        1,
    );
    fixed
}

fn truncate_chars(s: &str, n: usize) -> String {
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i >= n {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

fn human_num(n: u32) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 10_000 {
        format!("{:.1}万", n as f64 / 10_000.0)
    } else {
        n.to_string()
    }
}

/// Render all map snapshots for a world into `<world_dir>/maps/`. Returns relative paths.
pub fn render_world_maps(res: &WorldResult, world_dir: &Path) -> Result<Vec<String>, String> {
    let maps_dir = world_dir.join("maps");
    fs::create_dir_all(&maps_dir).map_err(|e| format!("mkdir maps: {e}"))?;
    let mut files = Vec::new();
    for (i, snap) in res.maps.iter().enumerate() {
        let svg = render_snapshot(res, snap);
        let fname = format!("map_{:02}_y{:03}.svg", i, snap.year);
        let p = maps_dir.join(&fname);
        fs::write(&p, svg).map_err(|e| format!("write map: {e}"))?;
        files.push(format!("maps/{fname}"));
    }
    Ok(files)
}
