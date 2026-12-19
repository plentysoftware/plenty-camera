//! Pro's steps and words (handover §5.5): Brightness, ISO, Shutter, Focus, White balance. Each starts on Auto.

/// The usual shutter times, in nanoseconds.
const SHUTTERS: [i64; 19] = [
    125_000,
    250_000,
    500_000,
    1_000_000,
    2_000_000,
    4_000_000,
    8_000_000,
    16_666_667,
    33_333_333,
    66_666_667,
    125_000_000,
    250_000_000,
    500_000_000,
    1_000_000_000,
    2_000_000_000,
    4_000_000_000,
    8_000_000_000,
    15_000_000_000,
    30_000_000_000,
];

const ISOS: [i32; 24] = [
    50, 64, 100, 125, 160, 200, 250, 320, 400, 500, 640, 800, 1000, 1250, 1600, 2000, 2500, 3200,
    4000, 5000, 6400, 8000, 10000, 12800,
];

/// The shutter times this camera can do.
pub fn shutter_steps(min_ns: i64, max_ns: i64) -> Vec<i64> {
    let v: Vec<i64> = SHUTTERS
        .iter()
        .copied()
        .filter(|s| (min_ns..=max_ns).contains(s))
        .collect();
    if v.is_empty() {
        vec![min_ns.min(max_ns)]
    } else {
        v
    }
}

/// The ISOs this camera can do.
pub fn iso_steps(min: i32, max: i32) -> Vec<i32> {
    let v: Vec<i32> = ISOS
        .iter()
        .copied()
        .filter(|s| (min..=max).contains(s))
        .collect();
    if v.is_empty() {
        vec![min]
    } else {
        v
    }
}

/// "1/125" for a fast shutter, 0.5" and 4" for a slow one.
pub fn shutter_label(ns: i64) -> String {
    if ns >= 1_000_000_000 {
        let s = ns as f64 / 1e9;
        if s.fract() == 0.0 {
            format!("{}\"", s as i64)
        } else {
            format!("{s:.1}\"")
        }
    } else {
        let d = (1e9 / ns.max(1) as f64).round() as i64;
        if d <= 1 {
            "1\"".into()
        } else {
            format!("1/{d}")
        }
    }
}

/// Where a slider position (0 to 100) lands on a list of `size` steps.
pub fn index_at(progress: i32, size: usize) -> usize {
    if size == 0 {
        return 0;
    }
    let i = ((progress as f32 / 100.0) * (size - 1) as f32).round();
    (i.max(0.0) as usize).min(size - 1)
}

/// The slider position for a step.
pub fn progress_for(index: usize, size: usize) -> i32 {
    if size <= 1 {
        0
    } else {
        (index as f32 * 100.0 / (size - 1) as f32).round() as i32
    }
}

/// Focus by hand: 0 is far away, 100 the closest the lens can focus (in diopters).
pub fn focus_diopters(progress: i32, closest: f32) -> f32 {
    closest * progress as f32 / 100.0
}

/// "12 cm", "1.5 m" or "Far".
pub fn focus_label(diopters: f32) -> String {
    if diopters < 0.3 {
        return "Far".into();
    }
    let cm = 100.0 / diopters;
    if cm >= 100.0 {
        format!("{:.1} m", cm / 100.0)
    } else {
        format!("{} cm", cm.round() as i32)
    }
}

/// White balance's presets: words and Camera2's AWB mode (0 is Auto).
pub const WHITE_BALANCE: [(&str, i32); 6] = [
    ("Auto", 1),
    ("Daylight 5200K", 5),
    ("Cloudy 6500K", 6),
    ("Shade 7500K", 8),
    ("Fluoro 4000K", 3),
    ("Tungsten 2850K", 2),
];

/// Brightness's words for an exposure step ("+0.7", "0", "−1.3").
pub fn brightness_label(index: i32, step: f32) -> String {
    let v = index as f32 * step;
    if v.abs() < 0.05 {
        "0".into()
    } else if v > 0.0 {
        format!("+{v:.1}")
    } else {
        format!("−{:.1}", -v)
    }
}

/// A meter reading in stops ("+0.7", "0", "−1.3").
pub fn stops_label(v: f64) -> String {
    if v.abs() < 0.05 {
        "0".into()
    } else if v > 0.0 {
        format!("+{v:.1}")
    } else {
        format!("−{:.1}", -v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_and_words() {
        assert_eq!(shutter_label(8_000_000), "1/125");
        assert_eq!(shutter_label(500_000_000), "1/2");
        assert_eq!(shutter_label(4_000_000_000), "4\"");
        assert_eq!(shutter_label(1_500_000_000), "1.5\"");
        assert_eq!(shutter_steps(1_000_000, 1_000_000_000).len(), 11);
        assert_eq!(shutter_steps(5, 6), vec![5]);
        assert_eq!(iso_steps(100, 3200).first(), Some(&100));
        assert_eq!(index_at(100, 11), 10);
        assert_eq!(index_at(50, 11), 5);
        assert_eq!(progress_for(5, 11), 50);
        assert_eq!(focus_label(0.1), "Far");
        assert_eq!(focus_label(8.0), "13 cm");
        assert_eq!(focus_label(0.5), "2.0 m");
        assert_eq!(focus_diopters(50, 10.0), 5.0);
        assert_eq!(brightness_label(2, 0.333), "+0.7");
        assert_eq!(brightness_label(-4, 0.333), "−1.3");
        assert_eq!(WHITE_BALANCE[4].0, "Fluoro 4000K");
        assert_eq!(stops_label(0.66), "+0.7");
        assert_eq!(stops_label(-1.3), "−1.3");
        assert_eq!(stops_label(0.01), "0");
    }
}
