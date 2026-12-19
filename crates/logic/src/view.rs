//! The viewfinder's state (handover §5): the tab, each tab's mode, the quick settings for this visit, the top bar's
//! icons, the mode chip, where the picture goes for the chosen shape, the shutter's job, the timer, dual exposure,
//! filming, and the spoken framing help. No phone here: the app shows it and tells the shell.

use camera::caps::Caps;
use camera::plan::{self, LONG};
use camera::settings::{self as cs, key, Prefs};
use plenty_ui::quick::{Quick, QuickRow};

use crate::words::{fill, w};

/// How Camera was opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opened {
    /// From its icon (or a shortcut).
    Normal,
    /// Over the lock screen: Photo and Video only, no Settings, no sending.
    Locked,
    /// Another app asked for a photo.
    AskedPhoto,
    /// Another app asked for a video.
    AskedVideo,
}

impl Opened {
    /// Scan and Pro, Settings and Quick settings are left out.
    pub fn limited(self) -> bool {
        self != Opened::Normal
    }
}

/// The quick settings for this visit (they last until Camera closes, unless "Remember quick settings" is on).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickSet {
    /// `4:3`, `16:9`, `1:1`, `full`.
    pub shape: String,
    /// `off`, `3`, `10`, `palm`.
    pub timer: String,
    /// `auto`, `on`, `off`.
    pub flash: String,
    /// The grid.
    pub grid: bool,
    /// The spirit level.
    pub level: bool,
    /// Add where it was taken.
    pub location: bool,
    /// The shutter sound.
    pub sound: bool,
}

impl QuickSet {
    /// The defaults, or the last ones when "Remember quick settings" is on (handover §7.8). The lock screen and
    /// other apps always start fresh.
    pub fn starting(p: &Prefs, opened: Opened) -> QuickSet {
        let fresh = opened.limited() || !p.on(key::REMEMBER_QUICK);
        let d = Prefs::default();
        let src = if fresh { &d } else { p };
        QuickSet {
            shape: src.text(key::SHAPE),
            timer: src.text(key::TIMER),
            flash: src.text(key::FLASH),
            grid: src.on(key::GRID),
            level: src.on(key::LEVEL),
            // where it was taken is the person's choice wherever it's set (Privacy and security too)
            location: p.on(key::LOCATION),
            sound: src.on(key::SHUTTER_SOUND),
        }
    }

    /// Kept for next time (only when "Remember quick settings" is on).
    pub fn keep(&self, p: &mut Prefs) {
        p.set_on(key::LOCATION, self.location);
        if !p.on(key::REMEMBER_QUICK) {
            return;
        }
        p.set_text(key::SHAPE, &self.shape);
        p.set_text(key::TIMER, &self.timer);
        p.set_text(key::FLASH, &self.flash);
        p.set_on(key::GRID, self.grid);
        p.set_on(key::LEVEL, self.level);
        p.set_on(key::SHUTTER_SOUND, self.sound);
    }
}

/// What the shutter does now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shutter {
    /// Take a photo (white).
    Photo,
    /// Start filming (red).
    Record,
    /// Stop filming.
    Stop,
    /// Scan (accent); hidden in Codes.
    Scan,
    /// Hidden (Scan › Codes reads by itself).
    Hidden,
}

/// One icon on the viewfinder's top bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarIcon {
    /// `flash`, `timer`, `more`, `settings`.
    pub id: &'static str,
    /// The icon's name (`flash-auto`, Plenty Core's...).
    pub icon: &'static str,
    /// What a screen reader says ("Flash: Auto").
    pub spoken: String,
    /// Tinted in the accent (the timer when set).
    pub lit: bool,
}

/// The viewfinder.
#[derive(Debug, Clone, PartialEq)]
pub struct View {
    /// How Camera was opened.
    pub opened: Opened,
    /// The tab (`photo`, `video`, `scan`, `pro`).
    pub tab: String,
    /// Photo's mode.
    pub photo_mode: String,
    /// Video's mode.
    pub video_mode: String,
    /// Scan's mode (`auto`, `codes`, `documents`, `text`).
    pub scan_mode: String,
    /// Pro: photo (false) or video (true).
    pub pro_video: bool,
    /// The quick settings.
    pub quick: QuickSet,
    /// The front camera.
    pub front: bool,
    /// The zoom.
    pub zoom: f32,
    /// Long exposure's choice (into [`LONG`]).
    pub long_choice: usize,
    /// Astro's choice (into `plan::ASTRO`).
    pub astro_choice: usize,
    /// Time-lapse's choice (into `plan::LAPSE`).
    pub lapse_choice: usize,
    /// Filming: since when the time counts, and paused.
    pub filming: Option<Filming>,
    /// Dual exposure's first picture is taken.
    pub dual_first: bool,
    /// The timer counting down: seconds left.
    pub countdown: Option<u32>,
    /// Pictures still being finished (the badge).
    pub pending: usize,
    /// The torch (Scan).
    pub torch: bool,
}

/// Filming.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Filming {
    /// Recorded so far (ms), as the shell says.
    pub ms: u64,
    /// Paused.
    pub paused: bool,
}

/// The time pill: "0:12", "1:02:03".
pub fn clock(ms: u64) -> String {
    let s = ms / 1000;
    let (h, m, sec) = (s / 3600, (s / 60) % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m}:{sec:02}")
    }
}

impl View {
    /// A new viewfinder: the last tab and modes when "Remember the last tab" is on; another app's request opens on
    /// its tab; the lock screen on Photo; a shortcut on Video or Scan.
    pub fn new(p: &Prefs, caps: &Caps, opened: Opened, start: Option<&str>) -> View {
        let tabs = caps.tabs(opened.limited());
        let remember = p.on(key::REMEMBER_MODE) && opened == Opened::Normal;
        let wanted = match (opened, start) {
            (Opened::AskedVideo, _) => "video".to_string(),
            (Opened::AskedPhoto | Opened::Locked, _) => "photo".to_string(),
            (_, Some(s)) => s.to_string(),
            _ if remember => p.text(key::LAST_TAB),
            _ => "photo".to_string(),
        };
        let tab = if tabs.contains(&wanted.as_str()) {
            wanted
        } else {
            "photo".to_string()
        };
        let photo_modes = caps.photo_modes(p.on(key::OWN_MODES), opened.limited());
        let video_modes = caps.video_modes(opened.limited());
        let pm = if remember {
            p.text(key::LAST_PHOTO_MODE)
        } else {
            "photo".into()
        };
        let vm = if remember {
            p.text(key::LAST_VIDEO_MODE)
        } else {
            "video".into()
        };
        View {
            opened,
            tab,
            photo_mode: if photo_modes.contains(&pm.as_str()) {
                pm
            } else {
                "photo".into()
            },
            video_mode: if video_modes.contains(&vm.as_str()) {
                vm
            } else {
                "video".into()
            },
            scan_mode: p.text(key::SCAN_MODE),
            pro_video: false,
            quick: QuickSet::starting(p, opened),
            front: false,
            zoom: 1.0,
            long_choice: 1,
            astro_choice: 0,
            lapse_choice: 0,
            filming: None,
            dual_first: false,
            countdown: None,
            pending: 0,
            torch: false,
        }
        .with_torch()
    }

    /// Photo's "always on" flash carries into Video: its torch starts on.
    fn with_torch(mut self) -> View {
        self.torch = self.is_video() && self.quick.flash == "torch";
        self
    }

    /// Goes to a tab: Video's torch starts as Photo's flash says (on for "always on"), Scan's starts off.
    pub fn set_tab(&mut self, tab: &str) {
        self.tab = tab.to_string();
        self.torch = self.is_video() && self.quick.flash == "torch";
    }

    /// The flash the shell opens the camera with: Photo's choice (`auto`, `on`, `off`, `torch`; the front camera's
    /// screen flash is Camera's own, so `off` to the shell), and for Video and Scan their torch (`torch` or `off`).
    pub fn shell_flash(&self) -> String {
        if self.is_video() || self.tab == "scan" {
            return if self.torch { "torch" } else { "off" }.into();
        }
        if self.front {
            return "off".into();
        }
        self.quick.flash.clone()
    }

    /// Kept for next time: the tab and modes (when remembered) and the quick settings.
    pub fn keep(&self, p: &mut Prefs) {
        if self.opened != Opened::Normal {
            return;
        }
        self.quick.keep(p);
        p.set_text(key::LAST_TAB, &self.tab);
        p.set_text(key::LAST_PHOTO_MODE, &self.photo_mode);
        p.set_text(key::LAST_VIDEO_MODE, &self.video_mode);
    }

    /// Filming video now (Video, or Pro's video).
    pub fn is_video(&self) -> bool {
        self.tab == "video" || (self.tab == "pro" && self.pro_video)
    }

    /// The strip's modes for this tab.
    pub fn modes(&self, p: &Prefs, caps: &Caps) -> Vec<&'static str> {
        match self.tab.as_str() {
            "photo" => caps.photo_modes(p.on(key::OWN_MODES), self.opened.limited()),
            "video" => caps.video_modes(self.opened.limited()),
            "scan" => vec!["auto", "codes", "documents", "text"],
            "pro" => vec!["photo", "video"],
            _ => vec![],
        }
    }

    /// The chosen mode on this tab.
    pub fn mode(&self) -> &str {
        match self.tab.as_str() {
            "photo" => &self.photo_mode,
            "video" => &self.video_mode,
            "scan" => &self.scan_mode,
            _ => {
                if self.pro_video {
                    "video"
                } else {
                    "photo"
                }
            }
        }
    }

    /// Chooses a mode on this tab.
    pub fn choose_mode(&mut self, m: &str) {
        match self.tab.as_str() {
            "photo" => {
                self.photo_mode = m.into();
                self.dual_first = false;
            }
            "video" => self.video_mode = m.into(),
            "scan" => self.scan_mode = m.into(),
            _ => self.pro_video = m == "video",
        }
    }

    /// A mode's name on the strip.
    pub fn mode_name(m: &str) -> String {
        w(match m {
            "panorama" => "cam_mode_panorama",
            "portrait" => "cam_mode_portrait",
            "night" => "cam_mode_night",
            "astro" => "cam_mode_astro",
            "long" => "cam_mode_long",
            "dual" => "cam_nt_mode_dual",
            "slow" => "cam_mode_slow",
            "mute" => "cam_nt_mode_mute",
            "lapse" => "cam_mode_lapse",
            "video" => "cam_tab_video",
            "auto" => "cam_scan_auto",
            "codes" => "cam_scan_codes",
            "documents" => "cam_scan_documents",
            "text" => "cam_scan_text",
            _ => "cam_tab_photo",
        })
    }

    /// The tab's title on the top bar.
    pub fn title(&self) -> String {
        w(match self.tab.as_str() {
            "video" => "cam_tab_video",
            "scan" => "cam_tab_scan",
            "pro" => "cam_tab_pro",
            _ => "cam_tab_photo",
        })
    }

    /// The top bar's icons, only what applies (handover §4 #1): Flash (Photo, Video, Pro) · Timer (Photo, Pro) · ⋮
    /// (not on Scan; not on the lock screen) · cog (never on the lock screen).
    pub fn bar_icons(&self, caps: &Caps) -> Vec<BarIcon> {
        let mut v = Vec::new();
        let has_flash = if self.front {
            true
        } else {
            caps.lenses.is_empty() || caps.flash
        };
        if self.tab != "scan" && has_flash {
            let f = if self.is_video() {
                if self.torch {
                    "on"
                } else {
                    "off"
                }
            } else if self.front && self.quick.flash == "torch" {
                // no torch on the front camera: its screen flash is off then
                "off"
            } else {
                self.quick.flash.as_str()
            };
            // Plenty Core's four flash icons (Declan, 16 Dec): Video's torch on is "always on"
            let icon = match (f, self.is_video()) {
                ("on", true) | ("torch", _) => "flash-always",
                ("on", false) => "flash-photo",
                ("off", _) => "flash-off",
                _ => "flash-auto",
            };
            let word = w(match f {
                "on" if !self.is_video() => "cam_nt_flash_photo",
                "on" => "cam_on",
                "off" => "cam_off",
                "torch" => "cam_nt_flash_torch",
                _ => "cam_auto",
            });
            v.push(BarIcon {
                id: "flash",
                icon,
                spoken: fill("cam_flash_is", &[&word]),
                lit: false,
            });
        }
        if (self.tab == "photo" || self.tab == "pro") && !self.is_video() {
            let secs = cs::timer_seconds(&self.quick.timer);
            let spoken = if secs == 0 {
                w("cam_timer_off")
            } else {
                fill("cam_timer_is", &[&secs.to_string()])
            };
            v.push(BarIcon {
                id: "timer",
                icon: "cam_timer",
                spoken,
                lit: secs > 0,
            });
        }
        if !self.opened.limited() {
            if self.tab != "scan" {
                v.push(BarIcon {
                    id: "more",
                    icon: "more",
                    spoken: w("cam_nt_quick_settings"),
                    lit: false,
                });
            }
            v.push(BarIcon {
                id: "settings",
                icon: "cam_settings",
                spoken: w("cam_settings"),
                lit: false,
            });
        }
        v
    }

    /// What the shutter does now.
    pub fn shutter(&self) -> Shutter {
        if self.filming.is_some() {
            Shutter::Stop
        } else if self.is_video() {
            Shutter::Record
        } else if self.tab == "scan" {
            if self.scan_mode == "codes" {
                Shutter::Hidden
            } else {
                Shutter::Scan
            }
        } else {
            Shutter::Photo
        }
    }

    /// What a screen reader says for the shutter.
    pub fn shutter_spoken(&self) -> String {
        w(match self.shutter() {
            Shutter::Photo => "cam_take_photo",
            Shutter::Record => "cam_start_recording",
            Shutter::Stop => "cam_stop_recording",
            _ => "cam_scan_now",
        })
    }

    /// The mode's chip over the picture ("Smooth water · 8 s", "2 min", "×30"), if this mode has one.
    pub fn chip(&self) -> Option<String> {
        match (self.tab.as_str(), self.mode()) {
            ("photo", "long") => LONG.get(self.long_choice).map(|c| plan::long_chip(*c)),
            ("photo", "astro") => plan::ASTRO
                .get(self.astro_choice)
                .map(|m| plan::astro_chip(*m)),
            ("video", "lapse") => plan::LAPSE
                .get(self.lapse_choice)
                .map(|c| plan::lapse_chip(c)),
            _ => None,
        }
    }

    /// The chip tapped: the next choice; gives the new words to speak.
    pub fn next_chip(&mut self) -> Option<String> {
        match (self.tab.as_str(), self.mode().to_string().as_str()) {
            ("photo", "long") => self.long_choice = plan::next(LONG.len(), self.long_choice),
            ("photo", "astro") => {
                self.astro_choice = plan::next(plan::ASTRO.len(), self.astro_choice)
            }
            ("video", "lapse") => {
                self.lapse_choice = plan::next(plan::LAPSE.len(), self.lapse_choice)
            }
            _ => return None,
        }
        self.chip()
    }

    /// The hint over the picture, if any.
    pub fn hint(&self) -> Option<String> {
        match (self.tab.as_str(), self.mode()) {
            ("photo", "panorama") => Some(w("cam_hint_pano")),
            ("photo", "astro") => Some(w("cam_nt_hint_astro")),
            ("photo", "long") => Some(w("cam_hint_still")),
            ("photo", "dual") => Some(w(if self.dual_first {
                "cam_nt_hint_dual_second"
            } else {
                "cam_nt_hint_dual_first"
            })),
            ("video", "lapse") if plan::LAPSE.get(self.lapse_choice) != Some(&"walk") => {
                Some(w("cam_hint_still"))
            }
            ("photo" | "pro", _)
                if self.quick.timer == "palm" && self.front && self.countdown.is_none() =>
            {
                Some(w("cam_nt_hint_palm"))
            }
            _ => None,
        }
    }

    /// The timer's seconds when the shutter is tapped (Palm on the back camera is 3 s; with the palm model, the
    /// front camera waits for a palm first).
    pub fn timer_secs(&self) -> u32 {
        if self.is_video() || self.tab == "scan" {
            0
        } else {
            cs::timer_seconds(&self.quick.timer)
        }
    }

    /// The Timer button tapped: the next choice (Palm only with the palm model and the front camera).
    pub fn cycle_timer(&mut self, palm_model: bool) {
        self.quick.timer = cs::next_timer(&self.quick.timer, palm_model && self.front).into();
    }

    /// The Flash button tapped (Video: the torch). `torch`: the phone has a flash for "always on" (never on the
    /// front camera).
    pub fn cycle_flash(&mut self, torch: bool) {
        if self.is_video() {
            self.torch = !self.torch;
        } else {
            self.quick.flash =
                cs::next_flash(&self.quick.flash, false, torch && !self.front).into();
        }
    }

    /// Filming with sound now (Video and Pro's video; not Video with no sound, Time-lapse or Slow motion).
    pub fn films_sound(&self) -> bool {
        (self.tab == "video" && self.video_mode == "video") || (self.tab == "pro" && self.pro_video)
    }

    /// The badge's words ("2 photos still being finished"), or None.
    pub fn badge(&self) -> Option<String> {
        (self.pending > 0).then(|| crate::words::count("cam_processing_count", self.pending))
    }

    /// The time pill while filming ("0:12", "Paused 0:12").
    pub fn time_pill(&self) -> Option<String> {
        self.filming.map(|f| {
            if f.paused {
                fill("cam_nt_paused_time", &[&clock(f.ms)])
            } else {
                clock(f.ms)
            }
        })
    }

    /// The Quick settings panel for this tab (handover §5.2).
    pub fn quick_panel(&self, p: &Prefs, law: bool, palm_model: bool, heavy_model: bool) -> Quick {
        let mut rows = Vec::new();
        if self.tab == "photo" {
            let levels: Vec<(String, String)> = cs::Processing::offered(heavy_model)
                .into_iter()
                .map(|l| {
                    let word = w(match l {
                        cs::Processing::None => "cam_level_none",
                        cs::Processing::Light => "cam_level_light",
                        cs::Processing::Medium => "cam_level_medium",
                        cs::Processing::Heavy => "cam_level_heavy",
                    });
                    (l.id().to_string(), word)
                })
                .collect();
            let chosen = cs::Processing::of(&p.text(key::PROCESSING))
                .effective(heavy_model)
                .id();
            rows.push(QuickRow::Chips {
                label: w("cam_processing"),
                key: key::PROCESSING.into(),
                options: levels,
                chosen: chosen.into(),
            });
        }
        if self.tab == "photo" || self.tab == "pro" {
            rows.push(QuickRow::chips(
                &w("cam_q_shape"),
                key::SHAPE,
                &[
                    ("4:3", "4:3"),
                    ("16:9", "16:9"),
                    ("1:1", "1:1"),
                    ("full", &w("cam_shape_full")),
                ],
                &self.quick.shape,
            ));
            let mut timers = vec![
                ("off".to_string(), w("cam_off")),
                ("3".to_string(), w("cam_nt_timer_3")),
                ("10".to_string(), w("cam_nt_timer_10")),
            ];
            if palm_model {
                timers.push(("palm".into(), w("cam_nt_timer_palm")));
            }
            let chosen = if self.quick.timer == "palm" && !palm_model {
                "3".to_string()
            } else {
                self.quick.timer.clone()
            };
            rows.push(QuickRow::Chips {
                label: w("cam_timer"),
                key: key::TIMER.into(),
                options: timers,
                chosen,
            });
        }
        rows.push(QuickRow::switch(&w("cam_grid"), key::GRID, self.quick.grid));
        rows.push(QuickRow::switch(
            &w("cam_level"),
            key::LEVEL,
            self.quick.level,
        ));
        rows.push(QuickRow::switch(
            &w("cam_location"),
            key::LOCATION,
            self.quick.location,
        ));
        if law {
            rows.push(QuickRow::locked(
                &w("cam_shutter_sound"),
                &w("cam_nt_needed_here"),
                key::SHUTTER_SOUND,
                true,
            ));
        } else {
            rows.push(QuickRow::switch(
                &w("cam_shutter_sound"),
                key::SHUTTER_SOUND,
                self.quick.sound,
            ));
        }
        rows.push(QuickRow::chips(
            &w("cam_volume_keys"),
            key::VOLUME_KEYS,
            &[
                ("shutter", &w("cam_keys_shutter")),
                ("zoom", &w("cam_keys_zoom")),
                ("off", &w("cam_off")),
            ],
            &p.text(key::VOLUME_KEYS),
        ));
        Quick {
            title: w("cam_nt_quick_settings"),
            rows,
            link: Some(w("cam_all_settings")),
        }
    }

    /// A quick setting changed on the panel. Processing and the volume buttons are Settings' own; the rest last
    /// for the visit.
    pub fn quick_set(&mut self, p: &mut Prefs, k: &str, text: Option<&str>, on: Option<bool>) {
        match (k, text, on) {
            (key::PROCESSING, Some(v), _) | (key::VOLUME_KEYS, Some(v), _) => {
                p.set_text(k, v);
            }
            (key::SHAPE, Some(v), _) => self.quick.shape = v.into(),
            (key::TIMER, Some(v), _) => self.quick.timer = v.into(),
            (key::GRID, _, Some(b)) => self.quick.grid = b,
            (key::LEVEL, _, Some(b)) => self.quick.level = b,
            (key::LOCATION, _, Some(b)) => {
                self.quick.location = b;
                p.set_on(key::LOCATION, b);
            }
            (key::SHUTTER_SOUND, _, Some(b)) => self.quick.sound = b,
            _ => {}
        }
    }
}

/// Where the picture goes between the bars: the shape's long side over its short side (portrait), centred, never
/// taller than the room. `room` is (x, y, width, height) between the top bar and the controls.
pub fn picture_place(shape: &str, room: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    let (x, y, w, h) = room;
    let ratio = match shape {
        "4:3" => 4.0 / 3.0,
        "16:9" => 16.0 / 9.0,
        "1:1" => 1.0,
        _ => return room,
    };
    let mut pw = w;
    let mut ph = w * ratio;
    if ph > h {
        ph = h;
        pw = h / ratio;
    }
    (x + (w - pw) / 2.0, y + (h - ph) / 2.0, pw, ph)
}

/// Spoken framing help (handover §6.1): what to say for the faces found and the level, only when it changes and at
/// most every two seconds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Framing {
    last: String,
    at: Option<i64>,
}

impl Framing {
    /// The words for what the camera sees now.
    pub fn words(faces: Option<(u32, Option<f32>)>, level: bool, dark: bool) -> Option<String> {
        if dark {
            return Some(w("cam_nt_too_dark"));
        }
        match faces {
            Some((0, _)) => Some(if level {
                w("cam_nt_level_spoken")
            } else {
                w("cam_nt_no_faces")
            }),
            Some((1, Some(x))) if x < 0.2 => Some(w("cam_nt_face_left")),
            Some((1, Some(x))) if x > 0.8 => Some(w("cam_nt_face_right")),
            Some((1, _)) => Some(w("cam_nt_one_face_centred")),
            Some((2, _)) => Some(w("cam_nt_two_faces")),
            Some((n, _)) => Some(fill("cam_nt_faces", &[&n.to_string()])),
            None if level => Some(w("cam_nt_level_spoken")),
            None => None,
        }
    }

    /// What to say now, if anything (`now` in ms).
    pub fn say(&mut self, words: Option<String>, now: i64) -> Option<String> {
        let s = words?;
        if s == self.last || self.at.is_some_and(|at| now - at < 2000) {
            return None;
        }
        self.last = s.clone();
        self.at = Some(now);
        Some(s)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use camera::lenses::{Lens, LensKind};

    fn caps() -> Caps {
        Caps {
            lenses: vec![Lens {
                id: "0".into(),
                kind: LensKind::Main,
                mm: 25.0,
                zoom: 1.0,
            }],
            back: true,
            front: true,
            manual: true,
            flash: true,
            high_speed: true,
            slow_rates: vec![120],
            sdk: 34,
            ..Caps::default()
        }
    }

    #[test]
    fn opens_where_it_should() {
        let mut p = Prefs::default();
        let v = View::new(&p, &caps(), Opened::Normal, None);
        assert_eq!((v.tab.as_str(), v.title()), ("photo", "Photo".to_string()));
        let s = View::new(&p, &caps(), Opened::Normal, Some("scan"));
        assert_eq!(s.tab, "scan");
        p.set_on(key::REMEMBER_MODE, true);
        p.set_text(key::LAST_TAB, "pro");
        p.set_text(key::LAST_PHOTO_MODE, "long");
        let r = View::new(&p, &caps(), Opened::Normal, None);
        assert_eq!((r.tab.as_str(), r.photo_mode.as_str()), ("pro", "long"));
        // the lock screen starts fresh, on Photo
        let l = View::new(&p, &caps(), Opened::Locked, None);
        assert_eq!((l.tab.as_str(), l.photo_mode.as_str()), ("photo", "photo"));
        assert_eq!(
            View::new(&p, &caps(), Opened::AskedVideo, None).tab,
            "video"
        );
        // Pro hidden on a phone without manual control
        let plain = Caps {
            manual: false,
            ..caps()
        };
        assert_eq!(View::new(&p, &plain, Opened::Normal, None).tab, "photo");
    }

    #[test]
    fn top_bar_and_shutter() {
        let p = Prefs::default();
        let mut v = View::new(&p, &caps(), Opened::Normal, None);
        let ids: Vec<_> = v.bar_icons(&caps()).iter().map(|b| b.id).collect();
        assert_eq!(ids, vec!["flash", "timer", "more", "settings"]);
        assert_eq!(v.bar_icons(&caps())[0].spoken, "Flash: Auto");
        v.tab = "video".into();
        let ids: Vec<_> = v.bar_icons(&caps()).iter().map(|b| b.id).collect();
        assert_eq!(ids, vec!["flash", "more", "settings"]);
        assert_eq!(v.shutter(), Shutter::Record);
        v.filming = Some(Filming {
            ms: 12_000,
            paused: true,
        });
        assert_eq!(v.shutter(), Shutter::Stop);
        assert_eq!(v.time_pill().unwrap(), "Paused 0:12");
        v.tab = "scan".into();
        v.filming = None;
        v.scan_mode = "codes".into();
        assert_eq!(v.shutter(), Shutter::Hidden);
        let ids: Vec<_> = v.bar_icons(&caps()).iter().map(|b| b.id).collect();
        assert_eq!(ids, vec!["settings"]);
        let l = View::new(&p, &caps(), Opened::Locked, None);
        let ids: Vec<_> = l.bar_icons(&caps()).iter().map(|b| b.id).collect();
        assert_eq!(ids, vec!["flash", "timer"]);
        assert_eq!(clock(3_723_000), "1:02:03");
    }

    #[test]
    fn chips_hints_and_timer() {
        let p = Prefs::default();
        let mut v = View::new(&p, &caps(), Opened::Normal, None);
        assert_eq!(v.chip(), None);
        v.choose_mode("long");
        assert_eq!(v.chip().unwrap(), "Smooth water · 8 s");
        assert_eq!(v.next_chip().unwrap(), "Smooth water · 15 s");
        v.choose_mode("dual");
        assert_eq!(v.hint().unwrap(), "Take the first picture");
        v.dual_first = true;
        assert_eq!(v.hint().unwrap(), "Line up the second picture");
        v.cycle_timer(false);
        v.cycle_timer(false);
        assert_eq!(v.quick.timer, "10");
        v.cycle_timer(false);
        assert_eq!(v.quick.timer, "off");
        v.cycle_flash(true);
        assert_eq!(v.quick.flash, "on");
        v.cycle_flash(true);
        v.cycle_flash(true);
        assert_eq!(v.quick.flash, "torch");
        assert_eq!(v.bar_icons(&caps())[0].icon, "flash-always");
        assert_eq!(v.shell_flash(), "torch");
        // always on carries into Video as its torch, and back out
        v.set_tab("video");
        assert!(v.torch);
        assert_eq!(v.shell_flash(), "torch");
        v.cycle_flash(true);
        assert_eq!(v.shell_flash(), "off");
        v.set_tab("scan");
        assert!(!v.torch);
        v.set_tab("photo");
        v.cycle_flash(true);
        assert_eq!(v.quick.flash, "auto");
        v.cycle_flash(false);
        v.cycle_flash(false);
        v.cycle_flash(false);
        assert_eq!(v.quick.flash, "auto");
        v.pending = 2;
        assert_eq!(v.badge().unwrap(), "2 photos still being finished");
    }

    #[test]
    fn quick_panel_and_remembering() {
        let mut p = Prefs::default();
        let mut v = View::new(&p, &caps(), Opened::Normal, None);
        let q = v.quick_panel(&p, false, false, false);
        assert_eq!(q.title, "Quick settings");
        assert_eq!(q.rows.len(), 8);
        // no Heavy and no Palm in this version
        if let QuickRow::Chips { options, .. } = &q.rows[0] {
            assert_eq!(options.len(), 3);
        }
        let law = v.quick_panel(&p, true, false, false);
        assert!(law.rows.iter().any(|r| matches!(
            r,
            QuickRow::Switch {
                locked: true,
                on: true,
                ..
            }
        )));
        v.quick_set(&mut p, key::SHAPE, Some("1:1"), None);
        v.keep(&mut p);
        // not remembered unless asked
        assert_eq!(p.text(key::SHAPE), "full");
        p.set_on(key::REMEMBER_QUICK, true);
        v.keep(&mut p);
        assert_eq!(p.text(key::SHAPE), "1:1");
        assert_eq!(QuickSet::starting(&p, Opened::Normal).shape, "1:1");
        assert_eq!(QuickSet::starting(&p, Opened::Locked).shape, "full");
    }

    #[test]
    fn picture_and_framing() {
        assert_eq!(
            picture_place("full", (0.0, 50.0, 400.0, 700.0)),
            (0.0, 50.0, 400.0, 700.0)
        );
        let four = picture_place("4:3", (0.0, 50.0, 400.0, 700.0));
        assert!(
            (four.3 - 533.333).abs() < 0.01
                && (four.1 - (50.0 + (700.0 - 533.333) / 2.0)).abs() < 0.01
        );
        let sq = picture_place("16:9", (0.0, 0.0, 400.0, 600.0));
        assert_eq!(sq.3, 600.0);
        let mut f = Framing::default();
        assert_eq!(
            f.say(Framing::words(Some((1, Some(0.5))), false, false), 0)
                .unwrap(),
            "One face, centred"
        );
        assert_eq!(
            f.say(Framing::words(Some((1, Some(0.5))), false, false), 5000),
            None
        );
        assert_eq!(
            f.say(Framing::words(Some((0, None)), false, false), 1000),
            None
        );
        assert_eq!(
            f.say(Framing::words(Some((0, None)), false, false), 2500)
                .unwrap(),
            "No faces"
        );
        assert_eq!(
            Framing::words(Some((2, None)), false, false).unwrap(),
            "Two faces"
        );
        assert_eq!(Framing::words(None, false, true).unwrap(), "Too dark");
    }
}
