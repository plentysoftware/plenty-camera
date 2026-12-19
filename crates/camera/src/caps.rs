//! What this phone (and this version) can do, and so what Camera shows (handover §8: hide, never grey). The facts
//! come from the shell; these are the rules on them.

use crate::lenses::{Lens, LensKind};

/// Time-lapse records: the shell makes it from the camera's frames with Android's encoder (Plenty Core 0.24.0). Kept as
/// a switch so it can be hidden again, never greyed, if a phone's encoder ever lets it down.
pub const LAPSE_READY: bool = true;

/// The facts the shell reads from Android's camera.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Caps {
    /// Every lens, the main one first.
    pub lenses: Vec<Lens>,
    /// A back camera.
    pub back: bool,
    /// A front camera.
    pub front: bool,
    /// RAW (DNG).
    pub raw: bool,
    /// Manual control (Pro).
    pub manual: bool,
    /// The biggest photo, in megapixels.
    pub max_mp: f32,
    /// High-speed filming.
    pub high_speed: bool,
    /// The high-speed rates offered (120, 240).
    pub slow_rates: Vec<u32>,
    /// The video sizes the camera really records (`4k`, `1080p`, `720p`).
    pub video_sizes: Vec<String>,
    /// 10-bit HDR video.
    pub hdr10: bool,
    /// Ultra HDR photos.
    pub ultra_hdr: bool,
    /// A flash.
    pub flash: bool,
    /// The phone maker's Portrait.
    pub portrait: bool,
    /// The phone maker's Night.
    pub night: bool,
    /// The camera finds faces.
    pub faces: bool,
    /// The main lens's field of view across, in degrees.
    pub fov: f32,
    /// The Android version (SDK).
    pub sdk: i32,
}

impl Caps {
    /// Back lenses (not the front).
    pub fn back_lenses(&self) -> usize {
        self.lenses
            .iter()
            .filter(|l| l.kind != LensKind::Front)
            .count()
    }

    /// The tabs: Photo, Video, Scan, and Pro where manual control is allowed (none of Scan and Pro on the lock
    /// screen or when another app asks).
    pub fn tabs(&self, limited: bool) -> Vec<&'static str> {
        let mut t = vec!["photo", "video"];
        if !limited {
            t.push("scan");
            if self.manual {
                t.push("pro");
            }
        }
        t
    }

    /// The Photo strip: Panorama · Portrait · Photo · Night · Astro · Long exposure · Dual exposure, with the phone
    /// maker's Portrait only when that setting is on and the phone has it. Night is always there: the phone maker's
    /// where it has one and that setting is on, otherwise Camera's own (UI round, CAM-04).
    pub fn photo_modes(&self, own_modes: bool, limited: bool) -> Vec<&'static str> {
        if limited {
            return vec!["photo"];
        }
        let mut v = vec!["panorama"];
        if own_modes && self.portrait {
            v.push("portrait");
        }
        v.extend(["photo", "night", "astro", "long", "dual"]);
        v
    }

    /// Night is the phone maker's own (its extension), not Camera's stack of lined-up frames.
    pub fn makers_night(&self, own_modes: bool) -> bool {
        own_modes && self.night
    }

    /// The Video strip (Declan, 16 Dec 2026): Video · Video with no sound · Time-lapse · Slow motion, Slow motion only
    /// where the phone films fast. Another app asking for a video gets Video alone.
    pub fn video_modes(&self, limited: bool) -> Vec<&'static str> {
        if limited {
            return vec!["video"];
        }
        let mut v = vec!["video", "mute"];
        if LAPSE_READY {
            v.push("lapse");
        }
        if self.high_speed && !self.slow_speeds().is_empty() {
            v.push("slow");
        }
        v
    }

    /// The Flash button's "always on" (the torch) needs a flash on the back camera.
    pub fn torch(&self) -> bool {
        self.flash
    }

    /// The photo formats offered: JPEG, Ultra HDR where the phone has it, HEIC from Android 9.
    pub fn formats(&self) -> Vec<&'static str> {
        let mut v = vec!["jpeg"];
        if self.ultra_hdr {
            v.push("ultrahdr");
        }
        if self.sdk >= 28 {
            v.push("heic");
        }
        v
    }

    /// Photo size shows only when the sensor is over 13 MP.
    pub fn photo_size_row(&self) -> bool {
        self.max_mp > 13.0
    }

    /// Switch lenses when zooming: only with more than one back lens.
    pub fn switch_lenses_row(&self) -> bool {
        self.back_lenses() > 1
    }

    /// Double-tap to switch camera: only with both cameras.
    pub fn both_sides(&self) -> bool {
        self.back && self.front
    }

    /// The video sizes offered, biggest first.
    pub fn resolutions(&self) -> Vec<&'static str> {
        ["4k", "1080p", "720p"]
            .into_iter()
            .filter(|r| self.video_sizes.iter().any(|s| s == r))
            .collect()
    }

    /// The slow motion speeds offered.
    pub fn slow_speeds(&self) -> Vec<u32> {
        [120, 240]
            .into_iter()
            .filter(|r| self.slow_rates.contains(r))
            .collect()
    }

    /// The phone maker's modes row: hidden when the phone has neither.
    pub fn own_modes_row(&self) -> bool {
        self.portrait || self.night
    }

    /// Whether something the Photos or Videos pages could offer is missing ("Why are some options missing?").
    pub fn some_hidden(&self) -> bool {
        !self.lenses.iter().any(|l| l.kind == LensKind::Telephoto)
            || !self.raw
            || !self.high_speed
            || !self.hdr10
    }

    /// The video size actually used: the chosen one if the phone records it, else the biggest it does under it.
    pub fn video_size_for(&self, chosen: &str) -> String {
        let r = self.resolutions();
        if r.contains(&chosen) {
            return chosen.to_string();
        }
        let order = ["4k", "1080p", "720p"];
        let start = order.iter().position(|o| *o == chosen).unwrap_or(1);
        order
            .iter()
            .skip(start)
            .find(|o| r.contains(o))
            .or_else(|| r.first())
            .map_or_else(|| "1080p".to_string(), |s| s.to_string())
    }
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    fn pixel() -> Caps {
        Caps {
            lenses: vec![
                Lens {
                    id: "0".into(),
                    kind: LensKind::Main,
                    mm: 25.0,
                    zoom: 1.0,
                },
                Lens {
                    id: "2".into(),
                    kind: LensKind::UltraWide,
                    mm: 13.0,
                    zoom: 0.5,
                },
                Lens {
                    id: "1".into(),
                    kind: LensKind::Front,
                    mm: 22.0,
                    zoom: 1.0,
                },
            ],
            back: true,
            front: true,
            raw: true,
            manual: true,
            max_mp: 48.0,
            high_speed: true,
            slow_rates: vec![120, 240],
            video_sizes: vec!["4k".into(), "1080p".into(), "720p".into()],
            hdr10: true,
            sdk: 36,
            ..Caps::default()
        }
    }

    #[test]
    fn shows_only_what_the_phone_does() {
        let p = pixel();
        assert_eq!(p.tabs(false), vec!["photo", "video", "scan", "pro"]);
        assert_eq!(p.tabs(true), vec!["photo", "video"]);
        assert_eq!(
            p.photo_modes(false, false),
            vec!["panorama", "photo", "night", "astro", "long", "dual"]
        );
        assert_eq!(
            p.photo_modes(true, false),
            vec!["panorama", "photo", "night", "astro", "long", "dual"]
        );
        assert!(!p.makers_night(true));
        let mut n = p.clone();
        n.night = true;
        assert_eq!(n.photo_modes(true, false)[2], "night");
        assert!(n.makers_night(true) && !n.makers_night(false));
        assert!(n.own_modes_row() && !p.own_modes_row());
        assert_eq!(p.video_modes(false), vec!["video", "mute", "lapse", "slow"]);
        assert_eq!(p.video_modes(true), vec!["video"]);
        let mut no_rates = p.clone();
        no_rates.slow_rates.clear();
        assert_eq!(no_rates.video_modes(false), vec!["video", "mute", "lapse"]);
        assert_eq!(p.formats(), vec!["jpeg", "heic"]);
        assert!(p.photo_size_row() && p.switch_lenses_row() && p.both_sides());
        let e = Caps {
            sdk: 26,
            ..Caps::default()
        };
        assert_eq!(e.tabs(false), vec!["photo", "video", "scan"]);
        assert_eq!(e.video_modes(false), vec!["video", "mute", "lapse"]);
        assert!(!e.torch());
        assert_eq!(e.formats(), vec!["jpeg"]);
        assert!(e.some_hidden());
        let mut small = p.clone();
        small.video_sizes = vec!["720p".into()];
        assert_eq!(small.video_size_for("1080p"), "720p");
        assert_eq!(p.video_size_for("4k"), "4k");
        assert_eq!(p.slow_speeds(), vec![120, 240]);
    }
}
