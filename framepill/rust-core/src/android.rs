use std::process::Command;

/// Mencari semua kandidat layer SurfaceFlinger milik package tertentu (case-insensitive)
/// Prioritas: BLAST + SurfaceView -> SurfaceView -> layer lainnya
pub fn find_active_layers(package_filter: &str) -> Vec<String> {
    let output = match Command::new("dumpsys")
        .args(["SurfaceFlinger", "--list"])
        .output()
    {
        Ok(o) => o,
        Err(_) => return Vec::new(),
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let filter_lower = package_filter.to_lowercase();

    let mut priority_blast = Vec::new();
    let mut priority_sv = Vec::new();
    let mut fallback = Vec::new();

    for line in stdout.lines() {
        let trimmed = line.trim();
        let lower = trimmed.to_lowercase();

        if !lower.contains(&filter_lower) {
            continue;
        }
        // Lewati layer dekorasi/background yang tidak punya data frame game
        if lower.contains("background for")
            || lower.contains("bounds for")
            || lower.contains("animation leash")
            || lower.contains("wallpaper")
        {
            continue;
        }

        if trimmed.contains("BLAST") && trimmed.contains("SurfaceView") {
            priority_blast.push(trimmed.to_string());
        } else if trimmed.contains("SurfaceView") {
            priority_sv.push(trimmed.to_string());
        } else {
            fallback.push(trimmed.to_string());
        }
    }

    priority_blast.extend(priority_sv);
    priority_blast.extend(fallback);
    priority_blast
}

/// Mengambil data latency mentah dari SurfaceFlinger
pub fn dump_latency(layer: &str) -> Option<String> {
    let output = Command::new("dumpsys")
        .args(["SurfaceFlinger", "--latency", layer])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let raw = String::from_utf8_lossy(&output.stdout).into_owned();
    // Hanya anggap valid jika ada lebih dari 1 baris (baris pertama cuma refresh period)
    if raw.lines().count() > 1 {
        Some(raw)
    } else {
        None
    }
}

/// Mengambil suhu baterai (dalam °C) via `dumpsys battery`
pub fn read_battery_temp_c() -> Option<f32> {
    let output = Command::new("dumpsys")
        .arg("battery")
        .output()
        .ok()?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        let trimmed = line.trim();
        if let Some(val) = trimmed.strip_prefix("temperature:") {
            let raw: f32 = val.trim().parse().ok()?;
            return Some(raw / 10.0);
        }
    }
    None
}
