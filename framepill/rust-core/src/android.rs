use std::process::Command;

/// Mencari nama layer SurfaceFlinger milik package tertentu
pub fn find_active_layer(package_filter: &str) -> Option<String> {
    let output = Command::new("dumpsys")
        .args(["SurfaceFlinger", "--list"])
        .output()
        .ok()?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut fallback = None;

    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.contains(package_filter) {
            if trimmed.contains("SurfaceView") {
                return Some(trimmed.to_string());
            }
            if fallback.is_none() {
                fallback = Some(trimmed.to_string());
            }
        }
    }

    fallback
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

    Some(String::from_utf8_lossy(&output.stdout).into_owned())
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
