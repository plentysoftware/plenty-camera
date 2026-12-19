//! The sums behind Long exposure, Astro, Time-lapse and Panorama (handover §8), and the chips' words.

/// How frames are joined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackKind {
    /// The average: smooth water, less noise.
    Average,
    /// The lightest wins: light trails.
    Lighten,
}

/// A Long exposure choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LongChoice {
    /// How it joins.
    pub kind: StackKind,
    /// For how long.
    pub seconds: u32,
}

/// Most frames one run keeps.
pub const MAX_FRAMES: usize = 60;

/// Long exposure's choices: Smooth water 4, 8, 15 s; Light trails 8, 15, 30 s.
pub const LONG: [LongChoice; 6] = [
    LongChoice {
        kind: StackKind::Average,
        seconds: 4,
    },
    LongChoice {
        kind: StackKind::Average,
        seconds: 8,
    },
    LongChoice {
        kind: StackKind::Average,
        seconds: 15,
    },
    LongChoice {
        kind: StackKind::Lighten,
        seconds: 8,
    },
    LongChoice {
        kind: StackKind::Lighten,
        seconds: 15,
    },
    LongChoice {
        kind: StackKind::Lighten,
        seconds: 30,
    },
];

/// Astro's lengths in minutes (0 is Auto: 2 minutes).
pub const ASTRO: [u32; 5] = [0, 1, 2, 3, 4];
/// Auto's minutes.
pub const AUTO_ASTRO_MINUTES: u32 = 2;
/// Astro is brought up two stops.
pub const ASTRO_GAIN: f32 = 4.0;

/// Astro's seconds for a choice.
pub fn astro_seconds(minutes: u32) -> u32 {
    if minutes == 0 {
        AUTO_ASTRO_MINUTES * 60
    } else {
        minutes * 60
    }
}

/// Camera's own Night (where the phone maker has none, or that setting is off): frames lined up and joined.
pub const NIGHT_FRAMES: usize = 8;
/// Night's longest frame, held in the hand (1/8 s).
pub const NIGHT_LONGEST_NS: i64 = 125_000_000;
/// Night's highest ISO.
pub const NIGHT_ISO_CAP: i32 = 3200;
/// Night is brought up at most this much.
pub const NIGHT_MOST_GAIN: f32 = 4.0;
/// Astro's longest frame (the camera may allow less).
pub const ASTRO_LONGEST_NS: i64 = 16_000_000_000;
/// Astro's highest ISO.
pub const ASTRO_ISO_CAP: i32 = 3200;
/// Astro aims a stop under mid-grey: the night sky should stay dark.
pub const ASTRO_EV: f64 = -1.0;
/// Astro is brought up at most this much.
pub const ASTRO_MOST_GAIN: f32 = 8.0;
/// Long exposure's longest single frame.
pub const LONG_LONGEST_NS: i64 = 1_000_000_000;

/// How much to bring a stack up: the light it wanted over what each frame got, from 1 to `most` times.
pub fn stack_gain(wanted: f64, got: f64, most: f32) -> f32 {
    if got <= 0.0 || !wanted.is_finite() {
        return 1.0;
    }
    (wanted / got).clamp(1.0, f64::from(most.max(1.0))) as f32
}

/// How often a run takes a frame so its most frames spread over its time (0: one straight after another).
pub fn frame_period_ms(run_ms: i64) -> i64 {
    (run_ms / MAX_FRAMES as i64).max(0)
}

/// Time-lapse's chip choices.
pub const LAPSE: [&str; 6] = ["auto", "5", "10", "30", "120", "walk"];
/// Time-lapses play at 30 pictures a second.
pub const LAPSE_FPS: u32 = 30;
/// Never faster than one picture every quarter second.
pub const MIN_LAPSE_MS: u64 = 250;
/// The time-lapse's longest side (1080p).
pub const LAPSE_LONG_SIDE: u32 = 1920;

/// How many times faster than life a chip choice runs (`auto` uses the Settings default).
pub fn lapse_speed(choice: &str, settings_default: &str) -> u32 {
    match choice {
        "auto" => crate::settings::timelapse_default_speed(settings_default),
        "walk" => 8,
        n => n.parse::<u32>().map_or(10, |v| v.clamp(2, 600)),
    }
}

/// Milliseconds between pictures: one video frame every 1/30 s means a picture every speed/30 s; Walking takes one
/// every half second.
pub fn lapse_interval_ms(choice: &str, settings_default: &str) -> u64 {
    if choice == "walk" {
        return 500;
    }
    let ms = u64::from(lapse_speed(choice, settings_default)) * 1000 / u64::from(LAPSE_FPS);
    ms.max(MIN_LAPSE_MS)
}

/// Where a picture sits in the video, in microseconds.
pub fn lapse_pts_us(elapsed_ms: u64, speed: u32) -> u64 {
    elapsed_ms * 1000 / u64::from(speed.max(1))
}

/// The even width and height for a time-lapse from a picture this size.
pub fn lapse_size(w: u32, h: u32) -> (u32, u32) {
    let scale = (LAPSE_LONG_SIDE as f32 / w.max(h).max(1) as f32).min(1.0);
    let even = |v: f32| ((v as u32) / 2 * 2).max(2);
    (even(w as f32 * scale), even(h as f32 * scale))
}

/// The chip's words for a time-lapse choice ("Auto", "×30", "Walking").
pub fn lapse_chip(choice: &str) -> String {
    match choice {
        "auto" => "Auto".into(),
        "walk" => "Walking".into(),
        n => format!("×{n}"),
    }
}

/// The chip's words for a Long exposure choice ("Smooth water · 8 s").
pub fn long_chip(c: LongChoice) -> String {
    let name = match c.kind {
        StackKind::Average => "Smooth water",
        StackKind::Lighten => "Light trails",
    };
    format!("{name} · {} s", c.seconds)
}

/// The chip's words for an Astro choice ("Auto · 2 min", "3 min").
pub fn astro_chip(minutes: u32) -> String {
    if minutes == 0 {
        format!("Auto · {AUTO_ASTRO_MINUTES} min")
    } else {
        format!("{minutes} min")
    }
}

/// The next choice in a list.
pub fn next(len: usize, current: usize) -> usize {
    if len == 0 {
        0
    } else {
        (current + 1) % len
    }
}

/// Panorama's sums.
pub mod pano {
    /// The most pictures in one sweep.
    pub const MAX_SHOTS: usize = 14;
    /// The sweep ends by itself after this many degrees.
    pub const MAX_SWEEP: f32 = 300.0;

    /// How far to turn before the next picture: half a picture's width, kept sensible.
    pub fn step_degrees(field_of_view: f32) -> f32 {
        (field_of_view * 0.5).clamp(8.0, 40.0)
    }

    /// The shortest turn between two bearings (-180 to 180).
    pub fn turn(from: f32, to: f32) -> f32 {
        let mut d = (to - from) % 360.0;
        if d > 180.0 {
            d -= 360.0;
        }
        if d < -180.0 {
            d += 360.0;
        }
        d
    }

    /// Whether the phone has turned far enough since the last picture.
    pub fn due(last: f32, now: f32, step: f32) -> bool {
        turn(last, now).abs() >= step
    }

    /// The columns to keep so no black edge is left: the ends where less than `min_share` is picture are cut.
    pub fn trim(share: &[f32], min_share: f32) -> (usize, usize) {
        let mut a = 0;
        let mut b = share.len();
        while a < b && share.get(a).is_some_and(|s| *s < min_share) {
            a += 1;
        }
        while b > a && share.get(b - 1).is_some_and(|s| *s < min_share) {
            b -= 1;
        }
        (a, b)
    }
}

#[cfg(test)]
mod night_tests {
    use super::*;

    #[test]
    fn gain_and_spacing() {
        assert!((stack_gain(8.0, 2.0, 8.0) - 4.0).abs() < 1e-6);
        assert!((stack_gain(80.0, 2.0, 8.0) - 8.0).abs() < 1e-6);
        assert!((stack_gain(1.0, 2.0, 8.0) - 1.0).abs() < 1e-6);
        assert!((stack_gain(1.0, 0.0, 8.0) - 1.0).abs() < 1e-6);
        assert_eq!(frame_period_ms(120_000), 2000);
        assert_eq!(frame_period_ms(0), 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lapse_sums() {
        assert_eq!(lapse_speed("auto", "auto"), 10);
        assert_eq!(lapse_speed("auto", "x30"), 30);
        assert_eq!(lapse_speed("walk", "auto"), 8);
        assert_eq!(lapse_speed("120", "auto"), 120);
        assert_eq!(lapse_interval_ms("10", "auto"), 333);
        assert_eq!(lapse_interval_ms("5", "auto"), 250);
        assert_eq!(lapse_interval_ms("auto", "x30"), 1000);
        assert_eq!(lapse_interval_ms("walk", "auto"), 500);
        assert_eq!(lapse_pts_us(10_000, 10), 1_000_000);
        assert_eq!(lapse_size(4000, 3000), (1920, 1440));
        assert_eq!(lapse_size(1279, 721), (1278, 720));
        assert_eq!(lapse_chip("30"), "×30");
    }

    #[test]
    fn long_and_astro() {
        assert_eq!(long_chip(LONG[1]), "Smooth water · 8 s");
        assert_eq!(long_chip(LONG[5]), "Light trails · 30 s");
        assert_eq!(astro_seconds(0), 120);
        assert_eq!(astro_seconds(3), 180);
        assert_eq!(astro_chip(0), "Auto · 2 min");
        assert_eq!(next(6, 5), 0);
    }

    #[test]
    fn panorama_sums() {
        use pano::*;
        assert_eq!(step_degrees(50.0), 25.0);
        assert_eq!(step_degrees(5.0), 8.0);
        assert_eq!(step_degrees(170.0), 40.0);
        assert_eq!(turn(350.0, 10.0), 20.0);
        assert_eq!(turn(10.0, 350.0), -20.0);
        assert!(!due(0.0, 10.0, 25.0));
        assert!(due(0.0, 26.0, 25.0));
        assert!(due(0.0, -30.0, 25.0));
        assert_eq!(trim(&[0.1, 0.5, 1.0, 1.0, 1.0, 0.9, 0.2], 0.97), (2, 5));
    }
}
