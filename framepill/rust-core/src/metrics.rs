#[derive(Debug, Default, Clone)]
pub struct FrameMetrics {
    pub frame_count: usize,
    pub avg_fps: f64,
    pub avg_frame_time_ms: f64,
    pub low_1_percent_fps: f64,
    pub max_frame_time_ms: f64,
}

pub fn parse_surfaceflinger_latency(raw: &str) -> Option<FrameMetrics> {
    let mut lines = raw.lines();
    // Baris pertama adalah refresh period layar (nanodetik)
    let _refresh_period_ns: u64 = lines.next()?.trim().parse().ok()?;

    let mut timestamps_ns: Vec<u64> = Vec::with_capacity(128);

    for line in lines {
        let mut cols = line.split_whitespace();
        let _desired = cols.next();
        let actual_str = match cols.next() {
            Some(s) => s,
            None => continue,
        };

        if let Ok(actual_ns) = actual_str.parse::<u64>() {
            if actual_ns > 0 && actual_ns < i64::MAX as u64 {
                timestamps_ns.push(actual_ns);
            }
        }
    }

    if timestamps_ns.len() < 2 {
        return None;
    }

    timestamps_ns.sort_unstable();

    let mut frame_times_ms: Vec<f64> = Vec::with_capacity(timestamps_ns.len() - 1);
    for pair in timestamps_ns.windows(2) {
        let delta_ns = pair[1].saturating_sub(pair[0]);
        // Filter anomaly > 2 detik (misal saat game di-pause)
        if delta_ns > 0 && delta_ns < 2_000_000_000 {
            frame_times_ms.push(delta_ns as f64 / 1_000_000.0);
        }
    }

    if frame_times_ms.is_empty() {
        return None;
    }

    let count = frame_times_ms.len();
    let total_ms: f64 = frame_times_ms.iter().sum();
    let avg_frame_time_ms = total_ms / count as f64;
    let avg_fps = 1000.0 / avg_frame_time_ms;

    frame_times_ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let max_frame_time_ms = *frame_times_ms.last().unwrap();

    let slow_count = ((count as f64 * 0.01).ceil() as usize).max(1);
    let slow_frames = &frame_times_ms[count - slow_count..];
    let avg_slow_ms: f64 = slow_frames.iter().sum::<f64>() / slow_count as f64;
    let low_1_percent_fps = 1000.0 / avg_slow_ms;

    Some(FrameMetrics {
        frame_count: count,
        avg_fps,
        avg_frame_time_ms,
        low_1_percent_fps,
        max_frame_time_ms,
    })
}
