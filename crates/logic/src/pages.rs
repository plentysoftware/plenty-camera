//! Camera's own Settings pages (handover §7) and what Plenty Core's shared pages need from Camera: the main page in
//! the family order (Your data and Recycle bin, no Backups; **Camera**: Photos, Picture processing, Models, Videos,
//! Scanning, Buttons and gestures, When Camera opens, Where photos are saved; no Notifications; Permissions; Look
//! and feel; Privacy and security with Pictures; Help, Send feedback, About), every page hiding what the phone or
//! this version can't do.

use camera::caps::Caps;
use camera::settings::{key, Prefs, Processing};
use plenty_ui::settings::{ids, make, App, Need, NeedGroup, Page, Row, Section, Value};

use crate::words::{fill, w};

/// The app's version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Page ids (0.3.3's settings sections).
pub mod page {
    #![allow(missing_docs)]
    pub const PHOTOS: &str = "cam_photos";
    pub const PROCESSING: &str = "cam_processing";
    pub const MODELS: &str = "cam_models";
    pub const VIDEOS: &str = "cam_videos";
    pub const SCANNING: &str = "cam_scanning";
    pub const BUTTONS: &str = "cam_buttons";
    pub const WHEN: &str = "cam_when";
    pub const WHERE: &str = "cam_where";
}

/// What Settings' main page holds (Plenty Core builds it in the fixed order).
pub fn app() -> App {
    App {
        name: w("app_launcher_name"),
        description: w("cam_nt_settings_desc"),
        connect: false,
        other_sync: false,
        // Camera keeps only settings: Backups is hidden (handover §7.1)
        backups: false,
        bin: true,
        own: vec![make::section(
            Some(&w("cam_nt_camera_label")),
            vec![
                make::opens(&w("cam_photos"), "cam_photo", page::PHOTOS),
                make::opens(&w("cam_processing"), "cam_sparkle", page::PROCESSING),
                // Models is hidden until Heavy processing comes (its page only said there were none yet)
                make::opens(&w("cam_videos"), "cam_video", page::VIDEOS),
                make::opens(&w("cam_scanning"), "cam_scan", page::SCANNING),
                make::opens(&w("cam_buttons"), "cam_volume_keys", page::BUTTONS),
                make::opens(&w("cam_when_opens"), "clock", page::WHEN),
                make::opens(&w("cam_where_saved"), "cam_gallery", page::WHERE),
            ],
        )],
        notifications: false,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-camera#help".into()),
        version: VERSION.into(),
        home_assistant: false,
        // a tile and the shortcuts, no home-screen widget: no Widget style (Plenty Core's has_home_widget)
        widgets: vec![
            make::action(&w("cam_nt_tile_add"), None, "add_tile", None, false),
            make::note(&w("cam_nt_shortcuts_note")),
        ],
        bottom_bar: true,
        // Camera's file has no password and no Plenty Connect details: Transfer's warning says so
        export: plenty_ui::settings::Export {
            password: false,
            connect: false,
        },
    }
}

/// The crates and libraries About thanks (handover §4 #19).
pub fn credits() -> Vec<String> {
    [
        "Slint (GPL-3.0)",
        "CameraX (Apache-2.0)",
        "rxing (Apache-2.0)",
        "ocrs and rten, by Robert Knight (MIT or Apache-2.0)",
        "Ocrs models (https://github.com/robertknight/ocrs-models), trained on the HierText dataset by Google Research. Licensed under CC BY-SA 4.0.",
        "pdf-writer (MIT or Apache-2.0)",
        "image (MIT or Apache-2.0)",
        "serde_json (MIT or Apache-2.0)",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect()
}

/// What the phone allows, for Permissions.
#[derive(Debug, Clone, Copy, Default)]
pub struct Allowed {
    /// The camera.
    pub camera: bool,
    /// The microphone.
    pub microphone: bool,
    /// Location.
    pub location: bool,
    /// Nearby devices.
    pub nearby: bool,
    /// Storage (Android 8 and 9).
    pub storage: bool,
    /// The Android version.
    pub sdk: i32,
}

fn text(v: &str) -> Value {
    Value::Text(v.to_string())
}

fn photos(p: &Prefs, c: &Caps) -> Page {
    let formats = c.formats();
    let name = |f: &str| {
        w(match f {
            "ultrahdr" => "cam_nt_format_ultrahdr",
            "heic" => "cam_nt_format_heic",
            _ => "cam_nt_format_jpeg",
        })
    };
    let mut pictures = Vec::new();
    if formats.len() > 1 {
        let chosen = p.text(key::PHOTO_FORMAT);
        let chosen = if formats.contains(&chosen.as_str()) {
            chosen
        } else {
            "jpeg".into()
        };
        pictures.push(make::choice(
            &w("cam_format"),
            Some(&w("cam_nt_format_info")),
            key::PHOTO_FORMAT,
            formats.iter().map(|f| (text(f), name(f))).collect(),
            text(&chosen),
        ));
    } else {
        // only JPEG here: shown, can't be tapped
        pictures.push(Row::Fixed {
            title: w("cam_format"),
            info: Some(w("cam_nt_format_info")),
            value: name("jpeg"),
        });
    }
    if c.raw {
        pictures.push(
            make::toggle(
                &w("cam_nt_also_raw"),
                Some(&w("cam_nt_also_raw_info")),
                key::ALSO_RAW,
                p.on(key::ALSO_RAW),
                None,
            )
            .lined(&w("cam_nt_also_raw_line")),
        );
    }
    if c.photo_size_row() {
        let full = fill("cam_size_full", &[&(c.max_mp.round() as i64).to_string()]);
        let chosen = if p.text(key::PHOTO_SIZE) == "full" {
            "full"
        } else {
            "default"
        };
        pictures.push(make::choice(
            &w("cam_size"),
            Some(&w("cam_size_info")),
            key::PHOTO_SIZE,
            vec![
                (text("default"), w("cam_size_default")),
                (text("full"), full),
            ],
            text(chosen),
        ));
    }
    pictures.push(make::choice(
        &w("cam_quality"),
        Some(&w("cam_quality_info")),
        key::PHOTO_QUALITY,
        vec![
            (Value::Int(1), w("cam_quality_good")),
            (Value::Int(2), w("cam_quality_better")),
            (Value::Int(3), w("cam_quality_best")),
        ],
        Value::Int(i64::from(p.int(key::PHOTO_QUALITY))),
    ));
    let mut lenses = Vec::new();
    if c.switch_lenses_row() {
        lenses.push(make::toggle(
            &w("cam_switch_lenses"),
            Some(&w("cam_switch_lenses_info")),
            key::SWITCH_LENSES,
            p.on(key::SWITCH_LENSES),
            None,
        ));
    }
    if c.front {
        lenses.push(make::toggle(
            &w("cam_mirror"),
            Some(&w("cam_mirror_info")),
            key::MIRROR,
            p.on(key::MIRROR),
            None,
        ));
        lenses.push(make::toggle(
            &w("cam_screen_flash"),
            Some(&w("cam_screen_flash_info")),
            key::SCREEN_FLASH,
            p.on(key::SCREEN_FLASH),
            None,
        ));
    }
    let mut framing = Vec::new();
    if c.faces {
        framing.push(
            make::toggle(
                &w("cam_nt_framing_help"),
                Some(&w("cam_nt_framing_info")),
                key::FRAMING_HELP,
                p.on(key::FRAMING_HELP),
                None,
            )
            .lined(&w("cam_nt_framing_line")),
        );
    }
    framing.push(make::action(
        &w("cam_why_missing"),
        Some(&w("cam_why_missing_info")),
        "why_missing",
        None,
        false,
    ));
    let mut sections = vec![make::section(Some(&w("cam_section_pictures")), pictures)];
    if !lenses.is_empty() {
        sections.push(make::section(Some(&w("cam_nt_section_lenses")), lenses));
    }
    sections.push(make::section(Some(&w("cam_nt_section_framing")), framing));
    make::page(
        page::PHOTOS,
        &w("cam_photos"),
        &w("cam_nt_photos_desc"),
        sections,
    )
}

fn processing(p: &Prefs, c: &Caps, heavy_model: bool) -> Page {
    let levels = Processing::offered(heavy_model)
        .into_iter()
        .map(|l| {
            let k = match l {
                Processing::None => "cam_level_none",
                Processing::Light => "cam_level_light",
                Processing::Medium => "cam_level_medium",
                Processing::Heavy => "cam_level_heavy",
            };
            (text(l.id()), w(k))
        })
        .collect();
    let chosen = Processing::of(&p.text(key::PROCESSING)).effective(heavy_model);
    let mut sections = vec![make::section(
        Some(&w("cam_section_after_shutter")),
        vec![
            make::choice(
                &w("cam_nt_processing_level"),
                Some(&w("cam_level_info")),
                key::PROCESSING,
                levels,
                text(chosen.id()),
            ),
            make::toggle(
                &w("cam_never_wait"),
                Some(&w("cam_never_wait_info")),
                key::NEVER_WAIT,
                p.on(key::NEVER_WAIT),
                None,
            ),
            make::toggle(
                &w("cam_keep_original"),
                Some(&w("cam_keep_original_info")),
                key::KEEP_ORIGINAL,
                p.on(key::KEEP_ORIGINAL),
                None,
            ),
        ],
    )];
    if c.own_modes_row() {
        sections.push(make::section(
            Some(&w("cam_nt_section_own_modes")),
            vec![make::toggle(
                &w("cam_nt_own_modes"),
                Some(&w("cam_nt_own_modes_info")),
                key::OWN_MODES,
                p.on(key::OWN_MODES),
                None,
            )
            .lined(&w("cam_nt_own_modes_line"))],
        ));
    }
    sections.push(make::section(
        None,
        vec![make::note(&w("cam_processing_note"))],
    ));
    make::page(
        page::PROCESSING,
        &w("cam_processing"),
        &w("cam_nt_processing_desc"),
        sections,
    )
}

fn videos(p: &Prefs, c: &Caps, usb_mic: bool, bt_mic: bool) -> Page {
    let res = c.resolutions();
    let mut rec = Vec::new();
    if !res.is_empty() {
        rec.push(make::choice(
            &w("cam_resolution"),
            Some(&w("cam_resolution_info")),
            key::VIDEO_RES,
            res.iter()
                .map(|r| (text(r), r.to_uppercase().replace('P', "p")))
                .collect(),
            text(&c.video_size_for(&p.text(key::VIDEO_RES))),
        ));
    }
    rec.push(make::choice(
        &w("cam_fps"),
        Some(&w("cam_fps_info")),
        key::VIDEO_FPS,
        vec![(Value::Int(30), "30".into()), (Value::Int(60), "60".into())],
        Value::Int(i64::from(p.int(key::VIDEO_FPS))),
    ));
    if c.hdr10 {
        rec.push(make::toggle(
            &w("cam_hdr_video"),
            Some(&w("cam_hdr_video_info")),
            key::HDR_VIDEO,
            p.on(key::HDR_VIDEO),
            None,
        ));
    }
    // the microphone (as 0.3.3): Automatic and the phone's own always, a USB microphone or Bluetooth headset when
    // one is connected (Plenty Core 0.33.0's camera microphone)
    let mut mics = vec![
        (text("auto"), w("cam_mic_auto")),
        (text("phone"), w("cam_mic_phone")),
    ];
    if usb_mic {
        mics.push((text("usb"), w("cam_mic_usb")));
    }
    if bt_mic {
        mics.push((text("bluetooth"), w("cam_mic_bluetooth")));
    }
    rec.push(make::choice(
        &w("cam_microphone"),
        Some(&w("cam_microphone_info")),
        key::MICROPHONE,
        mics,
        text(&p.text(key::MICROPHONE)),
    ));
    let hdr = c.hdr10 && p.on(key::HDR_VIDEO);
    rec.push(Row::Fixed {
        title: w("cam_video_format"),
        info: None,
        value: w(if hdr {
            "cam_nt_video_format_hdr"
        } else {
            "cam_nt_video_format_plain"
        }),
    });
    let mut slow_lapse = Vec::new();
    let speeds = c.slow_speeds();
    if c.high_speed && !speeds.is_empty() {
        let chosen = p.int(key::SLOW_FPS);
        let chosen = if speeds.contains(&(chosen.max(0) as u32)) {
            chosen
        } else {
            speeds.first().map_or(120, |s| *s as i32)
        };
        slow_lapse.push(make::choice(
            &w("cam_nt_slow_speed"),
            None,
            key::SLOW_FPS,
            speeds
                .iter()
                .map(|s| {
                    (
                        Value::Int(i64::from(*s)),
                        w(if *s == 240 {
                            "cam_nt_slow_240"
                        } else {
                            "cam_nt_slow_120"
                        }),
                    )
                })
                .collect(),
            Value::Int(i64::from(chosen)),
        ));
    }
    if camera::caps::LAPSE_READY {
        let lapse = if p.text(key::TIMELAPSE) == "x30" {
            "x30"
        } else {
            "x10"
        };
        slow_lapse.push(
            make::choice(
                &w("cam_nt_lapse_speed"),
                None,
                key::TIMELAPSE,
                vec![(text("x10"), "×10".into()), (text("x30"), "×30".into())],
                text(lapse),
            )
            .lined(&w("cam_nt_lapse_line")),
        );
    }
    let mut sections = vec![make::section(Some(&w("cam_section_recording")), rec)];
    if !slow_lapse.is_empty() {
        sections.push(make::section(
            Some(&w("cam_nt_section_slow_lapse")),
            slow_lapse,
        ));
    }
    // the microphone choice (USB, Bluetooth) isn't shown until the recorder uses it; stereo and wind noise neither
    sections.push(make::section(
        None,
        vec![make::action(
            &w("cam_why_missing"),
            Some(&w("cam_why_missing_info")),
            "why_missing",
            None,
            false,
        )],
    ));
    make::page(
        page::VIDEOS,
        &w("cam_videos"),
        &w("cam_nt_videos_desc"),
        sections,
    )
}

fn scanning(p: &Prefs) -> Page {
    make::page(
        page::SCANNING,
        &w("cam_scanning"),
        &w("cam_nt_scanning_desc"),
        vec![
            make::section(
                Some(&w("cam_section_scan")),
                vec![
                    make::choice(
                        &w("cam_scan_start"),
                        Some(&w("cam_scan_start_info")),
                        key::SCAN_MODE,
                        vec![
                            (text("auto"), w("cam_scan_auto")),
                            (text("codes"), w("cam_scan_codes")),
                            (text("documents"), w("cam_scan_documents")),
                            (text("text"), w("cam_scan_text")),
                        ],
                        text(&p.text(key::SCAN_MODE)),
                    ),
                    make::toggle(
                        &w("cam_open_links"),
                        Some(&w("cam_open_links_info")),
                        key::SCAN_OPEN_LINKS,
                        p.on(key::SCAN_OPEN_LINKS),
                        None,
                    ),
                ],
            ),
            make::section(None, vec![make::note(&w("cam_scanning_note"))]),
        ],
    )
}

fn buttons(p: &Prefs, c: &Caps) -> Page {
    let mut rows = vec![
        make::choice(
            &w("cam_volume_keys"),
            Some(&w("cam_volume_keys_info")),
            key::VOLUME_KEYS,
            vec![
                (text("shutter"), w("cam_keys_shutter")),
                (text("zoom"), w("cam_keys_zoom")),
                (text("off"), w("cam_off")),
            ],
            text(&p.text(key::VOLUME_KEYS)),
        ),
        make::toggle(
            &w("cam_bluetooth"),
            Some(&w("cam_bluetooth_info")),
            key::BT_SHUTTER,
            p.on(key::BT_SHUTTER),
            None,
        ),
        make::toggle(
            &w("cam_hold_burst"),
            Some(&w("cam_hold_burst_info")),
            key::HOLD_BURST,
            p.on(key::HOLD_BURST),
            None,
        ),
        make::toggle(
            &w("cam_nt_shutter_vibrate"),
            Some(&w("cam_nt_shutter_vibrate_info")),
            key::SHUTTER_VIBRATE,
            p.on(key::SHUTTER_VIBRATE),
            None,
        ),
    ];
    if c.both_sides() {
        rows.push(make::toggle(
            &w("cam_double_tap"),
            Some(&w("cam_double_tap_info")),
            key::DOUBLE_TAP_FLIP,
            p.on(key::DOUBLE_TAP_FLIP),
            None,
        ));
    }
    make::page(
        page::BUTTONS,
        &w("cam_buttons"),
        &w("cam_nt_buttons_desc"),
        vec![make::section(Some(&w("cam_section_buttons")), rows)],
    )
}

fn when_opens(p: &Prefs) -> Page {
    make::page(
        page::WHEN,
        &w("cam_when_opens"),
        &w("cam_nt_when_desc"),
        vec![
            make::section(
                None,
                vec![
                    make::toggle(
                        &w("cam_remember_quick"),
                        Some(&w("cam_remember_quick_info")),
                        key::REMEMBER_QUICK,
                        p.on(key::REMEMBER_QUICK),
                        None,
                    ),
                    make::toggle(
                        &w("cam_remember_mode"),
                        Some(&w("cam_remember_mode_info")),
                        key::REMEMBER_MODE,
                        p.on(key::REMEMBER_MODE),
                        None,
                    ),
                ],
            ),
            make::section(None, vec![make::note(&w("cam_when_opens_note"))]),
        ],
    )
}

/// The folder's name as shown ("DCIM/Camera", or the chosen folder's last part).
pub fn folder_name(tree: &str) -> String {
    if tree.is_empty() {
        return w("cam_nt_dcim");
    }
    // a tree address ends in the folder's document id, "primary%3ADCIM%2FHoliday"
    let last = tree.rsplit('/').next().unwrap_or(tree);
    let decoded = last
        .replace("%3A", ":")
        .replace("%2F", "/")
        .replace("%20", " ");
    decoded
        .rsplit(['/', ':'])
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or(&decoded)
        .to_string()
}

fn where_saved(p: &Prefs) -> Page {
    let tree = p.text(key::SAVE_FOLDER);
    let mut rows = vec![make::action(
        &w("cam_folder"),
        Some(&w("cam_folder_info")),
        "choose_folder",
        Some(&folder_name(&tree)),
        false,
    )];
    if !tree.is_empty() {
        rows.push(make::action(
            &w("cam_folder_usual"),
            None,
            "usual_folder",
            None,
            false,
        ));
    }
    make::page(
        page::WHERE,
        &w("cam_where_saved"),
        &w("cam_nt_where_desc"),
        vec![
            make::section(None, rows),
            make::section(None, vec![make::note(&w("cam_folder_note"))]),
        ],
    )
}

fn models() -> Page {
    make::page(
        page::MODELS,
        &w("cam_models"),
        &w("cam_models_desc"),
        vec![make::section(
            None,
            vec![make::note(&w("cam_models_empty"))],
        )],
    )
}

fn permissions(a: Allowed) -> Page {
    let mut needs = vec![
        Need {
            id: "camera",
            title: w("plenty_perm_camera"),
            why: w("cam_why_camera"),
            allowed: a.camera,
        },
        Need {
            id: "microphone",
            title: w("plenty_perm_microphone"),
            why: w("cam_why_microphone"),
            allowed: a.microphone,
        },
        Need {
            id: "location",
            title: w("plenty_perm_location"),
            why: w("cam_why_location"),
            allowed: a.location,
        },
    ];
    if a.sdk >= 31 {
        needs.push(Need {
            id: "nearby",
            title: w("plenty_perm_nearby"),
            why: w("cam_why_nearby"),
            allowed: a.nearby,
        });
    }
    if a.sdk > 0 && a.sdk <= 28 {
        needs.push(Need {
            id: "storage",
            title: w("plenty_perm_storage"),
            why: w("cam_why_storage"),
            allowed: a.storage,
        });
    }
    plenty_ui::settings::permissions_grouped(
        &[NeedGroup {
            label: String::new(),
            needs,
        }],
        None,
    )
}

/// What's needed to build Camera's pages.
pub struct Needs<'a> {
    /// The settings.
    pub prefs: &'a Prefs,
    /// What the phone can do.
    pub caps: &'a Caps,
    /// What the phone allows.
    pub allowed: Allowed,
    /// A USB microphone is connected.
    pub usb_mic: bool,
    /// A Bluetooth microphone is connected.
    pub bt_mic: bool,
    /// Heavy's model is there.
    pub heavy_model: bool,
}

/// One of Camera's own pages, or one of the shared pages Camera fills (Permissions).
pub fn page(n: &Needs<'_>, id: &str) -> Option<Page> {
    Some(match id {
        page::PHOTOS => photos(n.prefs, n.caps),
        page::PROCESSING => processing(n.prefs, n.caps, n.heavy_model),
        page::MODELS => models(),
        page::VIDEOS => videos(n.prefs, n.caps, n.usb_mic, n.bt_mic),
        page::SCANNING => scanning(n.prefs),
        page::BUTTONS => buttons(n.prefs, n.caps),
        page::WHEN => when_opens(n.prefs),
        page::WHERE => where_saved(n.prefs),
        ids::PERMISSIONS => permissions(n.allowed),
        _ => return None,
    })
}

/// Privacy and security: Plenty Core's page, then **Pictures** (handover §7.10): Add where photos were taken,
/// Remove the place when sharing, the note, and Our promise.
pub fn privacy(p: &Prefs, lock_on: bool, lock_after: i64, hide: bool) -> Page {
    let mut page = plenty_ui::settings::privacy(lock_on, lock_after, hide, &[]);
    page.sections.push(Section {
        label: Some(w("cam_section_pictures")),
        rows: vec![
            make::toggle(
                &w("cam_add_place"),
                Some(&w("cam_add_place_info")),
                key::LOCATION,
                p.on(key::LOCATION),
                None,
            ),
            make::toggle(
                &w("cam_remove_place"),
                Some(&w("cam_remove_place_info")),
                key::REMOVE_LOCATION,
                p.on(key::REMOVE_LOCATION),
                None,
            ),
            make::note(&w("cam_privacy_note")),
        ],
    });
    page
}

/// Sets one of Camera's settings from a page. False when it isn't Camera's (or the value isn't allowed).
pub fn set(p: &mut Prefs, k: &str, v: &Value) -> bool {
    if !k.starts_with("plenty_camera_") {
        return false;
    }
    let s = match v {
        Value::Bool(b) => plenty_backup::settings::Setting::Bool(*b),
        Value::Int(i) => plenty_backup::settings::Setting::Int(i32::try_from(*i).unwrap_or(0)),
        Value::Text(t) => plenty_backup::settings::Setting::Text(t.clone()),
    };
    p.set(k, s)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use camera::lenses::{Lens, LensKind};

    fn titles(p: &Page) -> Vec<String> {
        p.sections
            .iter()
            .flat_map(|s| &s.rows)
            .map(|r| r.title().to_string())
            .collect()
    }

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
            ],
            back: true,
            front: true,
            raw: true,
            faces: true,
            max_mp: 48.0,
            high_speed: true,
            slow_rates: vec![120, 240],
            video_sizes: vec!["4k".into(), "1080p".into()],
            hdr10: true,
            sdk: 36,
            ..Caps::default()
        }
    }

    fn n<'a>(p: &'a Prefs, c: &'a Caps) -> Needs<'a> {
        Needs {
            prefs: p,
            caps: c,
            allowed: Allowed {
                sdk: 36,
                ..Allowed::default()
            },
            usb_mic: false,
            bt_mic: false,
            heavy_model: false,
        }
    }

    #[test]
    fn version_matches_android() {
        // the version is read from the build (Cargo), and must be the one Android's release is made from
        let props = include_str!("../../../gradle.properties");
        let name = props
            .lines()
            .find_map(|l| l.strip_prefix("VERSION_NAME="))
            .map(str::trim);
        assert_eq!(name, Some(VERSION));
        assert_eq!(app().version, VERSION);
    }

    #[test]
    fn settings_card_is_short_and_has_no_full_stop() {
        let d = app().description;
        assert!(!d.trim_end().ends_with('.'), "{d}");
        assert!(!d.contains("Plenty "), "{d}");
    }

    #[test]
    fn main_page_in_the_family_order() {
        let a = app();
        assert!(!a.backups && a.bin && !a.notifications && !a.connect);
        let main = plenty_ui::settings::main(&a);
        let t = titles(&main);
        assert!(
            t.contains(&"Photos".to_string()) && t.contains(&"Where photos are saved".to_string())
        );
        assert!(!plenty_ui::settings::has_home_widget(&a.widgets));
    }

    #[test]
    fn photos_shows_only_what_the_phone_does() {
        let p = Prefs::default();
        let c = pixel();
        let t = titles(&page(&n(&p, &c), page::PHOTOS).unwrap());
        assert!(t.contains(&"Also save RAW".to_string()));
        assert!(t.contains(&"Photo size".to_string()));
        assert!(t.contains(&"Spoken framing help".to_string()));
        let plain = Caps {
            sdk: 26,
            ..Caps::default()
        };
        let t = titles(&page(&n(&p, &plain), page::PHOTOS).unwrap());
        assert!(!t.contains(&"Also save RAW".to_string()));
        assert!(!t.contains(&"Mirror selfies".to_string()));
        assert_eq!(t.iter().filter(|x| *x == "Format").count(), 1);
    }

    #[test]
    fn processing_videos_and_the_rest() {
        let mut p = Prefs::default();
        p.set_text(key::PROCESSING, "heavy");
        let c = pixel();
        let pr = page(&n(&p, &c), page::PROCESSING).unwrap();
        let t = titles(&pr);
        assert!(t.contains(&"Processing level".to_string()));
        assert!(!t.contains(&"Use the phone's own Portrait and Night".to_string()));
        let v = titles(&page(&n(&p, &c), page::VIDEOS).unwrap());
        assert!(
            v.contains(&"Slow motion speed".to_string()) && v.contains(&"HDR video".to_string())
        );
        assert!(v.contains(&"Microphone".to_string()));
        for id in [
            page::SCANNING,
            page::BUTTONS,
            page::WHEN,
            page::WHERE,
            page::MODELS,
            ids::PERMISSIONS,
        ] {
            assert!(page(&n(&p, &c), id).is_some(), "{id}");
        }
        assert!(page(&n(&p, &c), "nope").is_none());
        assert!(set(&mut p, key::GRID, &Value::Bool(true)));
        assert!(!set(&mut p, key::SHAPE, &Value::Text("2:1".into())));
        assert!(!set(&mut p, "plenty_bold", &Value::Bool(true)));
        assert_eq!(folder_name(""), "DCIM/Camera");
        assert_eq!(
            folder_name(
                "content://com.android.externalstorage.documents/tree/primary%3ADCIM%2FHoliday"
            ),
            "Holiday"
        );
        let priv_page = privacy(&p, false, 0, true);
        assert!(titles(&priv_page).contains(&"Remove the place when sharing".to_string()));
    }
}
