//! Camera's settings (handover §7 and §9): every `plenty_camera_*` key in the shared settings file `Prefs`, with its
//! kind, its default and the values a settings file may set. They live in the same map as the shared Plenty settings
//! (Android's `Prefs` file, kept whole by the takeover), so a settings file, Transfer between devices and Reset see
//! them exactly as 0.3.3 did.
//!
//! Only keys the person (or 0.3.3) actually set are in the map, as in Android's file; reading a missing one gives
//! its default. That keeps the exported file the same as 0.3.3's, byte for byte (`export`).

use std::collections::{BTreeMap, HashMap};

use plenty_backup::settings::{Rules, Setting, TextRule};

/// Every Camera key.
pub mod key {
    #![allow(missing_docs)]
    pub const PHOTO_FORMAT: &str = "plenty_camera_photo_format";
    pub const ALSO_RAW: &str = "plenty_camera_also_raw";
    pub const PHOTO_SIZE: &str = "plenty_camera_photo_size";
    pub const PHOTO_QUALITY: &str = "plenty_camera_photo_quality";
    pub const SWITCH_LENSES: &str = "plenty_camera_switch_lenses";
    pub const MOTION_PHOTOS: &str = "plenty_camera_motion_photos";
    pub const AUTO_LEVEL: &str = "plenty_camera_auto_level";
    pub const MIRROR: &str = "plenty_camera_mirror_selfies";
    pub const SCREEN_FLASH: &str = "plenty_camera_screen_flash";
    pub const REMOVE_LOCATION: &str = "plenty_camera_remove_location";
    pub const PROCESSING: &str = "plenty_camera_processing";
    pub const NEVER_WAIT: &str = "plenty_camera_never_wait";
    pub const OWN_MODES: &str = "plenty_camera_own_modes";
    pub const KEEP_ORIGINAL: &str = "plenty_camera_keep_original";
    pub const VIDEO_RES: &str = "plenty_camera_video_resolution";
    pub const VIDEO_FPS: &str = "plenty_camera_video_fps";
    pub const VIDEO_FORMAT: &str = "plenty_camera_video_format";
    pub const HDR_VIDEO: &str = "plenty_camera_hdr_video";
    pub const STABILISATION: &str = "plenty_camera_stabilisation";
    pub const SLOW_FPS: &str = "plenty_camera_slow_fps";
    pub const TIMELAPSE: &str = "plenty_camera_timelapse_default";
    pub const MICROPHONE: &str = "plenty_camera_microphone";
    pub const STEREO: &str = "plenty_camera_stereo";
    pub const WIND_NOISE: &str = "plenty_camera_wind_noise";
    pub const SCAN_AUTO_CAPTURE: &str = "plenty_camera_scan_auto_capture";
    pub const SCAN_OPEN_LINKS: &str = "plenty_camera_scan_open_links";
    pub const SCAN_MODE: &str = "plenty_camera_scan_mode";
    pub const VOLUME_KEYS: &str = "plenty_camera_volume_keys";
    pub const BT_SHUTTER: &str = "plenty_camera_bluetooth_shutter";
    pub const HOLD_BURST: &str = "plenty_camera_hold_burst";
    pub const DOUBLE_TAP_FLIP: &str = "plenty_camera_double_tap_flip";
    pub const SHAPE: &str = "plenty_camera_shape";
    pub const TIMER: &str = "plenty_camera_timer";
    pub const FLASH: &str = "plenty_camera_flash";
    pub const GRID: &str = "plenty_camera_grid";
    pub const LEVEL: &str = "plenty_camera_level";
    pub const LOCATION: &str = "plenty_camera_location";
    pub const SHUTTER_SOUND: &str = "plenty_camera_shutter_sound";
    pub const REMEMBER_QUICK: &str = "plenty_camera_remember_quick";
    pub const REMEMBER_MODE: &str = "plenty_camera_remember_mode";
    pub const LAST_TAB: &str = "plenty_camera_last_tab";
    pub const LAST_PHOTO_MODE: &str = "plenty_camera_last_photo_mode";
    pub const LAST_VIDEO_MODE: &str = "plenty_camera_last_video_mode";
    pub const SAVE_FOLDER: &str = "plenty_camera_save_folder";
    pub const FRAMING_HELP: &str = "plenty_camera_framing_help";
    pub const MODELS_CHECKED: &str = "plenty_camera_models_checked";
    /// New in 0.21.1: a short vibration when a photo is taken (Declan, 16 Dec 2026).
    pub const SHUTTER_VIBRATE: &str = "plenty_camera_shutter_vibrate";
}

use key::*;

/// Every Camera setting with its default (0.3.3's `CameraPrefs.DEFAULTS`), in 0.3.3's order. The folder and the
/// models' check have no default there; they're here as this phone's own ([`PHONE_ONLY`]).
pub fn defaults() -> Vec<(&'static str, Setting)> {
    use Setting::{Bool as B, Int as I, Long as L, Text as T};
    let t = |s: &str| T(s.to_string());
    vec![
        (PHOTO_FORMAT, t("jpeg")),
        (ALSO_RAW, B(false)),
        (PHOTO_SIZE, t("default")),
        (PHOTO_QUALITY, I(2)),
        (SWITCH_LENSES, B(true)),
        (MOTION_PHOTOS, B(false)),
        (AUTO_LEVEL, B(false)),
        (MIRROR, B(true)),
        (SCREEN_FLASH, B(true)),
        (REMOVE_LOCATION, B(true)),
        (PROCESSING, t("medium")),
        (NEVER_WAIT, B(true)),
        (OWN_MODES, B(false)),
        (KEEP_ORIGINAL, B(false)),
        (VIDEO_RES, t("1080p")),
        (VIDEO_FPS, I(30)),
        (VIDEO_FORMAT, t("h264")),
        (HDR_VIDEO, B(false)),
        (STABILISATION, t("standard")),
        (SLOW_FPS, I(120)),
        (TIMELAPSE, t("auto")),
        (MICROPHONE, t("phone")),
        (STEREO, B(true)),
        (WIND_NOISE, B(false)),
        (SCAN_AUTO_CAPTURE, B(false)),
        (SCAN_OPEN_LINKS, B(false)),
        (SCAN_MODE, t("auto")),
        (VOLUME_KEYS, t("shutter")),
        (BT_SHUTTER, B(true)),
        (HOLD_BURST, B(true)),
        (DOUBLE_TAP_FLIP, B(true)),
        (SHAPE, t("full")),
        (TIMER, t("off")),
        (FLASH, t("auto")),
        (GRID, B(false)),
        (LEVEL, B(false)),
        (LOCATION, B(false)),
        (SHUTTER_SOUND, B(false)),
        (REMEMBER_QUICK, B(false)),
        (REMEMBER_MODE, B(false)),
        (LAST_TAB, t("photo")),
        (LAST_PHOTO_MODE, t("photo")),
        (LAST_VIDEO_MODE, t("video")),
        (FRAMING_HELP, B(false)),
        (SHUTTER_VIBRATE, B(true)),
        (SAVE_FOLDER, t("")),
        (MODELS_CHECKED, L(0)),
    ]
}

/// This phone's own (handover §9: `phoneOnly`, where 0.3.3 wrongly had `protect`): never in a settings file, never
/// taken from one.
pub const PHONE_ONLY: [&str; 2] = [SAVE_FOLDER, MODELS_CHECKED];

/// The photo modes on the strip, in order (`dual` is new in the rewrite).
pub const PHOTO_MODES: [&str; 7] = [
    "panorama", "portrait", "photo", "night", "astro", "long", "dual",
];
/// The video modes a settings file may name (the strip's order is `Caps::video_modes`); `mute` (Video with no sound)
/// is new in the rewrite.
pub const VIDEO_MODES: [&str; 4] = ["video", "mute", "lapse", "slow"];
/// The four tabs.
pub const TABS: [&str; 4] = ["photo", "video", "scan", "pro"];

/// The words a settings file may carry for each of Camera's text settings (handover §9); anything else is ignored.
pub fn text_allowed(k: &str, v: &str) -> Option<bool> {
    let any = |list: &[&str]| list.contains(&v);
    Some(match k {
        PHOTO_FORMAT => any(&["jpeg", "ultrahdr", "heic", "avif"]),
        PHOTO_SIZE => any(&["default", "12mp", "full"]),
        PROCESSING => any(&["none", "light", "medium", "heavy"]),
        VIDEO_RES => any(&["4k", "1080p", "720p"]),
        VIDEO_FORMAT => any(&["h264", "h265", "av1"]),
        STABILISATION => any(&["off", "standard", "extra"]),
        TIMELAPSE => any(&["auto", "x10", "x30"]),
        MICROPHONE => any(&["phone", "usb", "bluetooth", "auto"]),
        SCAN_MODE => any(&["auto", "codes", "documents", "text"]),
        VOLUME_KEYS => any(&["shutter", "zoom", "off"]),
        SHAPE => any(&["4:3", "16:9", "1:1", "full"]),
        TIMER => any(&["off", "3", "10", "palm"]),
        FLASH => any(&["auto", "on", "off", "torch"]),
        LAST_TAB => any(&TABS),
        LAST_PHOTO_MODE => any(&PHOTO_MODES),
        LAST_VIDEO_MODE => any(&VIDEO_MODES),
        _ => return None,
    })
}

/// The whole numbers a setting may be (handover §9: quality 1 to 3, 30 or 60 a second, slow motion 120 or 240).
pub fn int_allowed(k: &str, v: i32) -> Option<bool> {
    Some(match k {
        PHOTO_QUALITY => (1..=3).contains(&v),
        VIDEO_FPS => v == 30 || v == 60,
        SLOW_FPS => v == 120 || v == 240,
        _ => return None,
    })
}

/// The rules a settings file is checked against for the `Prefs` file: the shared kinds and Camera's defaults, its
/// text rules, and this phone's own keys.
pub fn rules() -> Rules {
    let mut d = plenty_backup::settings::shared_kinds();
    for (k, v) in defaults() {
        d.insert(k.to_string(), v);
    }
    let mut app_text: HashMap<String, TextRule> = HashMap::new();
    for (k, v) in defaults() {
        if matches!(v, Setting::Text(_)) && text_allowed(k, "").is_some() {
            app_text.insert(
                k.to_string(),
                Box::new(move |s: &str| text_allowed(k, s).unwrap_or(false)),
            );
        }
    }
    Rules {
        app_text,
        any_keys: false,
        defaults: d,
        guarded: BTreeMap::new(),
        phone_only: PHONE_ONLY.iter().map(|s| s.to_string()).collect(),
    }
}

/// The settings file `Prefs` as the phone keeps it (shared and Camera's alike), and Camera's view of it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Prefs {
    /// Every key that has been set, as its kind.
    pub map: BTreeMap<String, Setting>,
}

impl Prefs {
    /// A text setting, or its default.
    pub fn text(&self, k: &str) -> String {
        match self.map.get(k) {
            Some(Setting::Text(t)) => t.clone(),
            _ => match default_of(k) {
                Some(Setting::Text(t)) => t,
                _ => String::new(),
            },
        }
    }

    /// A switch, or its default.
    pub fn on(&self, k: &str) -> bool {
        match self.map.get(k) {
            Some(Setting::Bool(b)) => *b,
            _ => matches!(default_of(k), Some(Setting::Bool(true))),
        }
    }

    /// A whole number, or its default.
    pub fn int(&self, k: &str) -> i32 {
        match self.map.get(k) {
            Some(Setting::Int(i)) => *i,
            Some(Setting::Long(l)) => i32::try_from(*l).unwrap_or(0),
            _ => match default_of(k) {
                Some(Setting::Int(i)) => i,
                _ => 0,
            },
        }
    }

    /// Sets one of Camera's settings from the app (not from a file): only a value its rules allow, as its kind.
    /// False when it's refused.
    pub fn set(&mut self, k: &str, v: Setting) -> bool {
        let Some(d) = default_of(k) else {
            return false;
        };
        let ok = match (&d, &v) {
            (Setting::Bool(_), Setting::Bool(_)) | (Setting::Long(_), Setting::Long(_)) => true,
            (Setting::Int(_), Setting::Int(i)) => int_allowed(k, *i).unwrap_or(true),
            (Setting::Text(_), Setting::Text(t)) => {
                k == SAVE_FOLDER || text_allowed(k, t).unwrap_or(false)
            }
            _ => false,
        };
        if ok {
            self.map.insert(k.to_string(), v);
        }
        ok
    }

    /// Sets a text setting (see [`Prefs::set`]).
    pub fn set_text(&mut self, k: &str, v: &str) -> bool {
        self.set(k, Setting::Text(v.to_string()))
    }

    /// Sets a switch (see [`Prefs::set`]).
    pub fn set_on(&mut self, k: &str, v: bool) -> bool {
        self.set(k, Setting::Bool(v))
    }

    /// The values as plain JSON (`Shared::from_prefs` reads this).
    pub fn plain(&self) -> serde_json::Map<String, serde_json::Value> {
        self.map
            .iter()
            .map(|(k, v)| (k.clone(), plain_value(v)))
            .collect()
    }

    /// Reset all settings: Camera's back to their defaults (this phone's own are kept); the shared ones are the
    /// shared pages' to reset.
    pub fn reset_camera(&mut self) {
        self.map
            .retain(|k, _| !k.starts_with("plenty_camera_") || PHONE_ONLY.contains(&k.as_str()));
    }
}

/// A setting as plain JSON.
pub fn plain_value(v: &Setting) -> serde_json::Value {
    use serde_json::json;
    match v {
        Setting::Bool(b) => json!(b),
        Setting::Int(i) => json!(i),
        Setting::Long(l) => json!(l),
        Setting::Float(f) => json!(f64::from(*f)),
        Setting::Text(t) => json!(t),
        Setting::Texts(t) => json!(t),
    }
}

/// A Camera setting's default.
pub fn default_of(k: &str) -> Option<Setting> {
    defaults()
        .into_iter()
        .find(|(kk, _)| *kk == k)
        .map(|(_, v)| v)
}

/// How much work goes into a photo after the shutter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Processing {
    /// Exactly what the camera made.
    None,
    /// Colour, contrast and a gentle sharpen.
    Light,
    /// A burst merge, then Light.
    Medium,
    /// Needs a model (not in this version).
    Heavy,
}

impl Processing {
    /// From the setting's word; anything else is Medium (0.3.3's `Processing.of`).
    pub fn of(id: &str) -> Processing {
        match id {
            "none" => Processing::None,
            "light" => Processing::Light,
            "heavy" => Processing::Heavy,
            _ => Processing::Medium,
        }
    }

    /// The setting's word.
    pub fn id(self) -> &'static str {
        match self {
            Processing::None => "none",
            Processing::Light => "light",
            Processing::Medium => "medium",
            Processing::Heavy => "heavy",
        }
    }

    /// The level used: Heavy needs a model, so a stored `heavy` is Medium until there is one (handover §4 #23).
    pub fn effective(self, heavy_model: bool) -> Processing {
        if self == Processing::Heavy && !heavy_model {
            Processing::Medium
        } else {
            self
        }
    }

    /// The choices offered (Heavy only once a model is there).
    pub fn offered(heavy_model: bool) -> Vec<Processing> {
        let mut v = vec![Processing::None, Processing::Light, Processing::Medium];
        if heavy_model {
            v.push(Processing::Heavy);
        }
        v
    }
}

/// Pictures waiting before Never make me wait steps in (0.3.3's `PILE_UP`).
pub const PILE_UP: usize = 3;

/// The level for the next picture: the chosen one, or Light while pictures pile up and the person asked never to
/// wait (handover §8).
pub fn level_for(
    chosen: Processing,
    pending: usize,
    never_wait: bool,
    heavy_model: bool,
) -> Processing {
    let level = chosen.effective(heavy_model);
    if never_wait && pending >= PILE_UP && level > Processing::Light {
        Processing::Light
    } else {
        level
    }
}

/// How many times faster than life a time-lapse runs, from the Settings default: `auto` and `x10` are ×10, `x30`
/// is ×30 (0.3.3 looked for `30`, so ×30 was never used: handover §15 bug 4; `30` is still read for old files).
pub fn timelapse_default_speed(setting: &str) -> u32 {
    match setting {
        "x30" | "30" => 30,
        _ => 10,
    }
}

/// The JPEG quality for the Quality setting (0.3.3's `jpegQuality`: Good 82, Better 92, Best 98).
pub fn jpeg_quality(level: i32) -> u8 {
    match level {
        1 => 82,
        2 => 92,
        _ => 98,
    }
}

/// The timer's seconds: `3`, `10`, or Palm (3 s once the palm is seen, and plain 3 s on the back camera or while
/// there's no palm model).
pub fn timer_seconds(setting: &str) -> u32 {
    match setting {
        "3" | "palm" => 3,
        "10" => 10,
        _ => 0,
    }
}

/// The timer's next choice on the top bar's button (Palm only when it can be used).
pub fn next_timer(now: &str, palm: bool) -> &'static str {
    match now {
        "off" => "3",
        "3" => "10",
        "10" if palm => "palm",
        _ => "off",
    }
}

/// Flash's next choice: Auto, On, Off, then Always on (the torch, only where there's a flash: `torch`); the torch
/// on Video is On or Off.
pub fn next_flash(now: &str, video: bool, torch: bool) -> &'static str {
    match (now, video) {
        ("off", true) => "on",
        (_, true) => "off",
        ("auto", false) => "on",
        ("on", false) => "off",
        ("off", false) if torch => "torch",
        _ => "auto",
    }
}

/// Where the law needs the shutter sound (Japan and South Korea), from the SIM's, the network's or the phone's
/// country.
pub fn shutter_sound_required(countries: &[&str]) -> bool {
    countries
        .iter()
        .any(|c| matches!(c.to_ascii_uppercase().as_str(), "JP" | "KR"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_todays() {
        let p = Prefs::default();
        assert_eq!(p.text(PHOTO_FORMAT), "jpeg");
        assert_eq!(p.int(PHOTO_QUALITY), 2);
        assert!(p.on(NEVER_WAIT) && !p.on(LOCATION) && !p.on(SHUTTER_SOUND));
        assert_eq!(p.text(SHAPE), "full");
        assert_eq!(p.text(PROCESSING), "medium");
        assert_eq!(defaults().len(), 47);
        // every key is Camera's own and named once
        let mut keys: Vec<_> = defaults().into_iter().map(|(k, _)| k).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), 47);
        assert!(keys.iter().all(|k| k.starts_with("plenty_camera_")));
    }

    #[test]
    fn the_app_sets_only_allowed_values() {
        let mut p = Prefs::default();
        assert!(p.set_text(SHAPE, "16:9"));
        assert!(!p.set_text(SHAPE, "3:2"));
        assert!(p.set_text(LAST_PHOTO_MODE, "dual"));
        assert!(!p.set(PHOTO_QUALITY, Setting::Int(4)));
        assert!(!p.set(PHOTO_QUALITY, Setting::Text("2".into())));
        assert!(p.set(VIDEO_FPS, Setting::Int(60)));
        assert!(!p.set("plenty_bold", Setting::Bool(true)));
        assert_eq!(p.text(SHAPE), "16:9");
        p.reset_camera();
        assert_eq!(p.text(SHAPE), "full");
    }

    #[test]
    fn levels_and_never_wait() {
        assert_eq!(Processing::of("nonsense"), Processing::Medium);
        assert_eq!(Processing::Heavy.effective(false), Processing::Medium);
        assert_eq!(Processing::offered(false).len(), 3);
        assert_eq!(
            level_for(Processing::Medium, 0, true, false),
            Processing::Medium
        );
        assert_eq!(
            level_for(Processing::Medium, 3, true, false),
            Processing::Light
        );
        assert_eq!(
            level_for(Processing::Medium, 3, false, false),
            Processing::Medium
        );
        assert_eq!(
            level_for(Processing::None, 9, true, false),
            Processing::None
        );
        assert_eq!(
            level_for(Processing::Heavy, 0, true, false),
            Processing::Medium
        );
    }

    #[test]
    fn time_lapse_x30_means_thirty() {
        assert_eq!(timelapse_default_speed("auto"), 10);
        assert_eq!(timelapse_default_speed("x10"), 10);
        assert_eq!(timelapse_default_speed("x30"), 30);
    }

    #[test]
    fn timer_flash_and_the_law() {
        assert_eq!(timer_seconds("palm"), 3);
        assert_eq!(next_timer("10", false), "off");
        assert_eq!(next_timer("10", true), "palm");
        assert_eq!(next_flash("auto", false, true), "on");
        assert_eq!(next_flash("on", false, true), "off");
        assert_eq!(next_flash("off", false, true), "torch");
        assert_eq!(next_flash("torch", false, true), "auto");
        assert_eq!(next_flash("off", false, false), "auto");
        assert_eq!(next_flash("auto", true, true), "off");
        assert_eq!(text_allowed(FLASH, "torch"), Some(true));
        assert_eq!(text_allowed(LAST_VIDEO_MODE, "mute"), Some(true));
        assert!(shutter_sound_required(&["", "jp"]));
        assert!(shutter_sound_required(&["KR"]));
        assert!(!shutter_sound_required(&["AU", "", "US"]));
        assert_eq!(jpeg_quality(1), 82);
        assert_eq!(jpeg_quality(3), 98);
    }
}
