mod civ;
mod config;
mod life;
mod mapsvg;
mod person;
mod report;
mod rng;
mod seed;
mod sim;
mod world;

use config::{load_config, Rules};
use rayon::prelude::*;
use seed::{decode_seed, master_seed, SeedMode};
use sim::{simulate_world, NameStyle, RunParams, WorldResult, WorldSummary};
use std::fs;
use std::path::Path;
use std::time::Instant;

fn usage() -> String {
    format!(
        r#"civsim {} — 规则驱动的文明推演器（内存优先 / 可复现 / 四干量表）

用法:
  civsim [选项]

核心选项:
  --seed <文本>          种子文本（任意中文/emoji/符号；按 UTF-8）
  --seed-file <路径>     种子原始字节文件（可 GBK/GB18030；与 --seed 二选一）
  --seed-mode <hash|fixed32>
                         种子处理：hash=整串解码后 SHA-256 取定长 32B（默认）；
                         fixed32=取解码后前 32 字节（不足补 0）再 SHA-256
  --worlds <N>           世界数（默认 1；批量统计用；>= featured 的世界只写统计）
  --years <N>            年数（默认 600；每回合 = 1 年）
  --width <N> --height <N>  格子地图尺寸（默认 128×128，上限 200）
  --civs <N>             初始文明数（默认 0 = 按种子随机 16–40）
  --pop <N>              初始人口实例数（默认 3000）
  --max-pop <N>          硬人口上限保险丝（默认 1,000,000）
  --config <路径>        JSON 配置：覆盖规则参数 + 逐个文明定制（见 config/example.json）
  --name-style <shiji|world>  名号风格：shiji=史书古国名（默认）；world=世界史古国/城邦名
  --no-language          关闭语言巴别塔层（语言默认开启）
  --no-invention         关闭随机发明事件（仍保留无上限科技/教育；用于消融对照）
  --invention-rate <X>   随机发明基础概率（默认 0.008/政体年）
  --no-participation     C：关闭参与/约束与危机让步（默认开启；用于消融对照）
  --no-backslide         C2/C3：关闭精英反扑/强人政变与再民主化（只保留 C1 单向参与化；用于消融对照）
  --start-year <N>       起始年份（默认 0；>=3000 时使用成熟起点：较高科技/教育/参与/约束/制度资本；建议配 --pop 100000）
  --no-navy              关闭 C4 海军（存量/战力加成）
  --no-identity          关闭 C4 国家民族意识（存量/稳定/分裂/结盟相似度）
  --no-absorption        关闭 C4.1 微型政体收编/保护国（仍保留海战/登陆可达性）
  --life-every <N>       每 N 个新生儿抽 1 个做完整一生采样（默认 10000；0 关闭抽样但仍做全量审计）
  --life-max <N>         每个特色世界的采样上限（默认 160）
  --no-life              不写个体一生采样/审计报告
  --out <目录>           输出目录（默认 out/run）
  --featured <N>         出事件/地图/编年史素材的世界数（默认 1；批量统计其余只出表）
  --no-maps              不出地图
  --map-every <N>        每 N 年出一张地图（默认 100；地缘事件年份另出）
  --max-maps <N>         每个特色世界地图上限（默认 30）
  --threads <N>          线程数（默认 0 = 全部）
  --quiet                安静一点

示例:
  civsim --seed "从信息到文明" --out out/run1
  civsim --seed "神权不牢固" --pop 5000 --years 800 --config config/example.json --out out/run2
  civsim --seed-file seed_gbk.bin --worlds 100 --featured 2 --out out/batch1
"#,
        env!("CARGO_PKG_VERSION")
    )
}

struct Cli {
    seed: Option<String>,
    seed_file: Option<String>,
    seed_mode: SeedMode,
    worlds: u32,
    years: u16,
    width: usize,
    height: usize,
    civs: usize,
    pop: u32,
    max_pop: Option<u32>,
    config: Option<String>,
    name_style: String,
    out: String,
    featured: usize,
    no_maps: bool,
    map_every: Option<u16>,
    max_maps: Option<usize>,
    no_language: bool,
    no_invention: bool,
    invention_rate: Option<f64>,
    no_participation: bool,
    no_backslide: bool,
    no_navy: bool,
    no_identity: bool,
    no_absorption: bool,
    start_year: u16,
    life_every: u64,
    life_max: usize,
    no_life: bool,
    threads: usize,
    quiet: bool,
}

impl Default for Cli {
    fn default() -> Self {
        Cli {
            seed: None,
            seed_file: None,
            seed_mode: SeedMode::Hash,
            worlds: 1,
            years: 600,
            width: 128,
            height: 128,
            civs: 0,
            pop: 3000,
            max_pop: None,
            config: None,
            name_style: "shiji".to_string(),
            out: "out/run".to_string(),
            featured: 1,
            no_maps: false,
            map_every: None,
            max_maps: None,
            no_language: false,
            no_invention: false,
            invention_rate: None,
            no_participation: false,
            no_backslide: false,
            no_navy: false,
            no_identity: false,
            no_absorption: false,
            start_year: 0,
            life_every: 10000,
            life_max: 160,
            no_life: false,
            threads: 0,
            quiet: false,
        }
    }
}

fn parse_args() -> Result<Cli, String> {
    let mut cli = Cli::default();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0usize;
    while i < args.len() {
        let a = &args[i];
        let (key, inline) = match a.split_once('=') {
            Some((k, v)) => (k.to_string(), Some(v.to_string())),
            None => (a.clone(), None),
        };
        let mut next = |i: &mut usize| -> Result<String, String> {
            if let Some(v) = inline.clone() {
                Ok(v)
            } else {
                *i += 1;
                args.get(*i)
                    .cloned()
                    .ok_or_else(|| format!("选项 {key} 缺少参数"))
            }
        };
        match key.as_str() {
            "-h" | "--help" => {
                print!("{}", usage());
                std::process::exit(0);
            }
            "--seed" => cli.seed = Some(next(&mut i)?),
            "--seed-file" => cli.seed_file = Some(next(&mut i)?),
            "--seed-mode" => {
                let v = next(&mut i)?;
                cli.seed_mode = match v.as_str() {
                    "hash" => SeedMode::Hash,
                    "fixed32" => SeedMode::Fixed32,
                    _ => return Err(format!("未知 seed-mode: {v}（hash|fixed32）")),
                };
            }
            "--worlds" => cli.worlds = next(&mut i)?.parse().map_err(|_| "worlds 需为整数")?,
            "--years" => cli.years = next(&mut i)?.parse().map_err(|_| "years 需为整数")?,
            "--width" => cli.width = next(&mut i)?.parse().map_err(|_| "width 需为整数")?,
            "--height" => cli.height = next(&mut i)?.parse().map_err(|_| "height 需为整数")?,
            "--civs" => cli.civs = next(&mut i)?.parse().map_err(|_| "civs 需为整数")?,
            "--pop" => cli.pop = next(&mut i)?.parse().map_err(|_| "pop 需为整数")?,
            "--max-pop" => cli.max_pop = Some(next(&mut i)?.parse().map_err(|_| "max-pop 需为整数")?),
            "--config" => cli.config = Some(next(&mut i)?),
            "--name-style" => cli.name_style = next(&mut i)?,
            "--out" => cli.out = next(&mut i)?,
            "--featured" => cli.featured = next(&mut i)?.parse().map_err(|_| "featured 需为整数")?,
            "--no-maps" => cli.no_maps = true,
            "--no-language" => cli.no_language = true,
            "--no-invention" => cli.no_invention = true,
            "--no-participation" => cli.no_participation = true,
            "--no-backslide" => cli.no_backslide = true,
            "--no-navy" => cli.no_navy = true,
            "--no-identity" => cli.no_identity = true,
            "--no-absorption" => cli.no_absorption = true,
            "--start-year" => cli.start_year = next(&mut i)?.parse().map_err(|_| "start-year 需为整数")?,
            "--invention-rate" => cli.invention_rate = Some(next(&mut i)?.parse().map_err(|_| "invention-rate 需为数字")?),
            "--life-every" => cli.life_every = next(&mut i)?.parse().map_err(|_| "life-every 需为整数")?,
            "--life-max" => cli.life_max = next(&mut i)?.parse().map_err(|_| "life-max 需为整数")?,
            "--no-life" => cli.no_life = true,
            "--map-every" => cli.map_every = Some(next(&mut i)?.parse().map_err(|_| "map-every 需为整数")?),
            "--max-maps" => cli.max_maps = Some(next(&mut i)?.parse().map_err(|_| "max-maps 需为整数")?),
            "--threads" => cli.threads = next(&mut i)?.parse().map_err(|_| "threads 需为整数")?,
            "--quiet" => cli.quiet = true,
            other => return Err(format!("未知选项: {other}（--help 看用法）")),
        }
        i += 1;
    }
    if cli.years == 0 {
        return Err("years 必须 > 0".into());
    }
    if cli.width < 16 || cli.height < 16 || cli.width > 200 || cli.height > 200 {
        return Err("width/height 需在 16..=200".into());
    }
    if cli.worlds == 0 {
        return Err("worlds 必须 > 0".into());
    }
    Ok(cli)
}

fn main() {
    if let Err(e) = real_main() {
        eprintln!("错误: {e}");
        std::process::exit(1);
    }
}

fn real_main() -> Result<(), String> {
    let cli = parse_args()?;
    let t0 = Instant::now();
    let mut rules = Rules::default();
    let mut custom_civs = Vec::new();
    if let Some(path) = &cli.config {
        let cfg = load_config(path)?;
        rules = cfg.rules;
        custom_civs = cfg.custom_civs;
    }
    if let Some(v) = cli.max_pop {
        rules.max_pop = v;
    }
    if let Some(v) = cli.map_every {
        rules.map_every = v;
    }
    if let Some(v) = cli.max_maps {
        rules.max_maps = v;
    }
    if cli.no_language {
        rules.language = false;
    }
    if cli.no_invention {
        rules.invention = false;
    }
    if let Some(v) = cli.invention_rate {
        rules.invention_rate = v;
    }
    if cli.no_participation {
        rules.participation = false;
    }
    if cli.no_backslide {
        rules.backslide = false;
    }
    if cli.no_navy {
        rules.navy = false;
    }
    if cli.no_identity {
        rules.identity = false;
    }
    if cli.no_absorption {
        rules.absorption = false;
    }
    if cli.start_year > 0 {
        rules.start_year = cli.start_year;
    }

    // seed bytes
    let (raw, seed_source) = if let Some(path) = &cli.seed_file {
        let b = fs::read(path).map_err(|e| format!("读 seed 文件 {path}: {e}"))?;
        (b, format!("file:{path}"))
    } else {
        let s = cli.seed.clone().unwrap_or_else(|| "从信息到文明".to_string());
        (s.into_bytes(), "text".to_string())
    };
    let decoded = decode_seed(&raw);
    let mode_name = match cli.seed_mode {
        SeedMode::Hash => "hash",
        SeedMode::Fixed32 => "fixed32",
    };
    let master = master_seed(&decoded, cli.seed_mode);
    let master_hex: String = master.iter().map(|b| format!("{b:02x}")).collect();

    let out = Path::new(&cli.out).to_path_buf();
    prepare_out_dir(&out)?;

    // threads
    if cli.threads > 0 {
        let _ = rayon::ThreadPoolBuilder::new()
            .num_threads(cli.threads)
            .build_global();
    }
    let n_threads = rayon::current_num_threads();

    let worlds = cli.worlds;
    let featured = (cli.featured as u32).min(worlds);
    let name_style = match cli.name_style.as_str() {
        "shiji" => NameStyle::Shiji,
        "world" => NameStyle::World,
        other => return Err(format!("未知 name-style: {other}（shiji|world）")),
    };
    let params = RunParams {
        worlds,
        years: cli.years,
        width: cli.width,
        height: cli.height,
        civs: cli.civs,
        pop: cli.pop,
        rules: rules.clone(),
        custom_civs: custom_civs.clone(),
        seed_mode: cli.seed_mode,
        featured: featured as usize,
        make_maps: !cli.no_maps,
        name_style,
        make_life: !cli.no_life,
        life_every: cli.life_every,
        life_max: cli.life_max,
    };
    if !cli.quiet {
        println!("civsim {} · 种子「{}」({}) · 世界 {} · {} 年 · {}×{} · 初始人口 {} · 线程 {}",
            env!("CARGO_PKG_VERSION"),
            if decoded.text.chars().count() > 24 { format!("{}…", decoded.text.chars().take(24).collect::<String>()) } else { decoded.text.clone() },
            decoded.encoding,
            worlds,
            cli.years,
            cli.width,
            cli.height,
            cli.pop,
            n_threads,
        );
        println!("种子处理: {} -> master {}…", mode_name, &master_hex[..16]);
    }

    let chunk: u32 = if worlds <= 16 { worlds } else { (n_threads as u32 * 2).max(4) };
    let mut summaries: Vec<WorldSummary> = Vec::new();
    let mut done = 0u32;
    let mut featured_summary: Option<(WorldSummary, usize)> = None;

    while done < worlds {
        let end = (done + chunk).min(worlds);
        let idxs: Vec<u32> = (done..end).collect();
        let results: Vec<WorldResult> = idxs
            .par_iter()
            .map(|&wi| simulate_world(wi, &params, &master, &decoded.text, decoded.encoding))
            .collect();
        for res in results {
            report::write_world(&res, &out)?;
            if res.world == 0 && featured > 0 {
                featured_summary = Some((res.summary.clone(), res.maps.len()));
            }
            summaries.push(res.summary.clone());
        }
        done = end;
        if !cli.quiet && worlds > 16 {
            eprintln!("  进度 {done}/{worlds} 世界");
        }
    }
    report::write_summary_csv(&out, &summaries)?;

    let civs_desc = if cli.civs == 0 { "seed(16..=40)".to_string() } else { cli.civs.to_string() };
    let params_json = serde_json::json!({
        "worlds": worlds,
        "years": cli.years,
        "width": cli.width,
        "height": cli.height,
        "civs": civs_desc,
        "pop": cli.pop,
        "featured": featured,
        "maps": !cli.no_maps,
        "name_style": name_style.key(),
        "life_every": cli.life_every,
        "life_max": cli.life_max,
        "make_life": !cli.no_life,
        "seed_mode": mode_name,
        "rules": rules,
        "custom_civs": custom_civs,
    });
    let elapsed = t0.elapsed().as_millis();
    report::write_run_json(&out, &decoded.text, decoded.encoding, mode_name, &master_hex, params_json, elapsed)?;

    println!();
    if let Some((s, nmaps)) = &featured_summary {
        println!("世界 #000 摘要：");
        println!("  人口 {} → {}（峰值 {}）", s.initial_pop, s.final_pop, s.peak_pop);
        println!("  文明 {} → {}；战争 {} 次，吞并 {}，分裂 {}，统一 {}", s.initial_civs, s.final_civs, s.wars_started, s.annexations, s.fissions, s.unifications);
        println!("  死亡：战争 {} / 饥荒 {} / 瘟疫 {}", s.war_deaths, s.famine_deaths, s.epidemic_deaths);
        println!("  科技最高等级 {:.0}；存续：{}", s.tech_max, s.survivors);
        if *nmaps > 0 {
            println!("  地图 {} 张：{}/world_000/maps/", nmaps, out.display());
        }
        println!("  史官素材：{}/world_000/chronicle_source.md", out.display());
    }
    if worlds > 1 {
        println!("批量摘要：{}/summary.csv（{} 个世界）；特色世界 {} 个（world_000..{:03}）", out.display(), worlds, featured, featured.saturating_sub(1));
    }
    println!("完成，用时 {:.2} 秒。输出：{}", elapsed as f64 / 1000.0, out.display());
    Ok(())
}

fn prepare_out_dir(out: &Path) -> Result<(), String> {
    fs::create_dir_all(out).map_err(|e| format!("创建输出目录 {}: {e}", out.display()))?;
    let entries = fs::read_dir(out).map_err(|e| format!("读输出目录: {e}"))?;
    for ent in entries.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        let p = ent.path();
        let is_generated = name.starts_with("world_")
            || matches!(name.as_str(), "summary.csv" | "run.json" | "README.md" | "maps.txt");
        if is_generated {
            if p.is_dir() {
                fs::remove_dir_all(&p).map_err(|e| format!("清理旧输出 {}: {e}", p.display()))?;
            } else {
                fs::remove_file(&p).map_err(|e| format!("清理旧输出 {}: {e}", p.display()))?;
            }
        }
    }
    Ok(())
}
