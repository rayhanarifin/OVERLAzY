mod android;
mod metrics;

use std::env;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

struct Config {
    package: String,
    interval_ms: u64,
    csv_path: Option<String>,
}

fn parse_args() -> Result<Config, String> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        return Err(format!(
            "Usage: {} <package_name> [--interval <ms>] [--csv <file.csv>]\nContoh: {} com.kurogame.wutheringwaves.global --interval 1000 --csv log.csv",
            args[0], args[0]
        ));
    }

    let mut package = None;
    let mut interval_ms = 1000u64;
    let mut csv_path = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--interval" | "-i" => {
                i += 1;
                interval_ms = args
                    .get(i)
                    .ok_or("Missing value for --interval")?
                    .parse()
                    .map_err(|_| "Invalid interval value")?;
            }
            "--csv" | "-c" => {
                i += 1;
                csv_path = Some(args.get(i).ok_or("Missing value for --csv")?.clone());
            }
            arg if !arg.starts_with('-') => {
                package = Some(arg.to_string());
            }
            other => return Err(format!("Unknown argument: {}", other)),
        }
        i += 1;
    }

    Ok(Config {
        package: package.ok_or("Package name wajib diisi")?,
        interval_ms,
        csv_path,
    })
}

fn unix_timestamp_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn emit(line: &str) {
    let mut out = io::stdout();
    let _ = writeln!(out, "{}", line);
    let _ = out.flush();
}

fn main() {
    let cfg = match parse_args() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    };

    let mut csv_file = cfg.csv_path.as_ref().and_then(|path| {
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()?;
        if f.metadata().map(|m| m.len() == 0).unwrap_or(false) {
            let _ = writeln!(f, "timestamp,avg_fps,avg_frametime_ms,low_1pct_fps,max_frametime_ms,temp_c");
        }
        Some(f)
    });

    emit(&format!(
        "FramePill v0.1.0 | Target: {} | Interval: {}ms",
        cfg.package, cfg.interval_ms
    ));
    if let Some(ref p) = cfg.csv_path {
        emit(&format!("CSV Logging aktif -> {}", p));
    }

    let mut current_layer: Option<String> = None;

    loop {
        if current_layer.is_none() {
            let candidates = android::find_active_layers(&cfg.package);
            for layer in candidates {
                if let Some(raw) = android::dump_latency(&layer) {
                    if metrics::parse_surfaceflinger_latency(&raw).is_some() {
                        emit(&format!("[INFO] Layer ditemukan: {}", layer));
                        current_layer = Some(layer);
                        break;
                    }
                }
            }

            if current_layer.is_none() {
                emit(&format!("[WAIT] Menunggu {} aktif di layar...", cfg.package));
                thread::sleep(Duration::from_millis(cfg.interval_ms));
                continue;
            }
        }

        let layer = current_layer.as_deref().unwrap();
        let temp_c = android::read_battery_temp_c().unwrap_or(0.0);

        match android::dump_latency(layer).and_then(|raw| metrics::parse_surfaceflinger_latency(&raw)) {
            Some(m) => {
                emit(&format!(
                    "FPS: {:5.1} | 1% Low: {:5.1} | FT: {:5.2}ms (Max: {:5.2}ms) | Temp: {:.1}°C",
                    m.avg_fps, m.low_1_percent_fps, m.avg_frame_time_ms, m.max_frame_time_ms, temp_c
                ));

                if let Some(ref mut f) = csv_file {
                    let _ = writeln!(
                        f,
                        "{},{:.2},{:.2},{:.2},{:.2},{:.1}",
                        unix_timestamp_secs(),
                        m.avg_fps,
                        m.avg_frame_time_ms,
                        m.low_1_percent_fps,
                        m.max_frame_time_ms,
                        temp_c
                    );
                    let _ = f.flush();
                }
            }
            None => {
                emit("[WAIT] Data frame kosong, mencari ulang layer...");
                current_layer = None;
            }
        }

        thread::sleep(Duration::from_millis(cfg.interval_ms));
    }
}
