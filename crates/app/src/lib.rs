//! Plenty Camera in Rust (design handover 1.0.0): the screens wired to the engine (`camera`), the app logic
//! (`camera-logic`) and Plenty Core (`plenty-ui`, and the camera in `plenty-shell`). The live picture is the shell's,
//! under the see-through viewfinder; Rust decides what's shown, asks for pictures and does the work after the
//! shutter on its own thread.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[cfg(target_os = "android")]
mod android;
mod help;
pub mod phone;
pub mod work;

use camera::caps::Caps;
use camera::lenses::{self, Lens, LensKind};
use camera::meter::{self, Exposure, Limits, Meter};
use camera::names::{self, Stamp};
use camera::plan::{self, LONG};
use camera::settings::{self as cs, key, Processing};
use camera::visit::{Taken, Visit};
use camera_logic::keep::{self, Kept};
use camera_logic::pages::{self, Allowed, Needs};
use camera_logic::scan::{self, Found, Step};
use camera_logic::view::{self, Filming, Framing, Opened, Shutter, View};
use camera_logic::words::{fill, w};
use phone::{Phone, Pick};
use plenty_shell::camera::{Event, Frame, Manual, Open};
use plenty_store::takeover::BinEntry;
use plenty_ui::quick::{Quick, QuickRow};
use plenty_ui::settings::{ids, Page, Value};
use plenty_ui::shared::{Ctx, Nav, Shared, Tapped};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use work::{Done, Job, Worker};

// Slint's generated code isn't held to the app's own lints
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
}
pub use ui::*;

plenty_ui::slint_glue!(CameraWindow, app_icon);
plenty_ui::colour_glue!(CameraWindow, 6);
plenty_ui::lock_glue!(CameraWindow);

/// The app's own icons (from 0.3.3's, `ui/icons`).
fn app_icon(name: &str) -> Option<&'static [u8]> {
    Some(match name {
        "cam_photo" => include_bytes!("../ui/icons/cam_photo.svg"),
        "cam_video" => include_bytes!("../ui/icons/cam_video.svg"),
        "cam_scan" => include_bytes!("../ui/icons/cam_scan.svg"),
        "cam_pro" => include_bytes!("../ui/icons/cam_pro.svg"),
        "cam_gallery" => include_bytes!("../ui/icons/cam_gallery.svg"),
        "cam_sparkle" => include_bytes!("../ui/icons/cam_sparkle.svg"),
        "cam_tune" => include_bytes!("../ui/icons/cam_tune.svg"),
        "cam_volume_keys" => include_bytes!("../ui/icons/cam_volume_keys.svg"),
        "cam_timer" => include_bytes!("../ui/icons/cam_timer.svg"),
        "cam_settings" => include_bytes!("../ui/icons/cam_settings.svg"),
        _ => return None,
    })
}

const APP_LOGO: &[u8] = include_bytes!("../ui/logo.svg");

/// The app's own colours: a true black bar, the gold accent.
const BAR: u32 = 0x000000;
const ACCENT: u32 = 0xF5B33A;

/// Focus peaking's colour: a red that shows on most pictures.
const PEAKING: [u8; 3] = [0xFF, 0x2D, 0x55];

/// Android's camera permission.
const CAMERA_PERM: &str = "android.permission.CAMERA";

/// Camera is in front (Android's start and stop): the camera closes when it isn't.
static LIVE: AtomicBool = AtomicBool::new(true);

/// Android's start and stop.
pub fn lifecycle(on: bool) {
    LIVE.store(on, Ordering::SeqCst);
}

/// What the next photo the shell hands back is for.
#[derive(Debug, Clone, PartialEq)]
enum For {
    Photo,
    Burst,
    DualFirst,
    DualSecond,
    Frame,
    Pano,
    Page,
    Text,
    Answer,
}

/// A run of pictures (Long exposure, Astro, Camera's own Night, Panorama).
#[derive(Debug, Clone)]
struct Run {
    kind: &'static str,
    frames: Vec<PathBuf>,
    until_ms: i64,
    gap_ms: i64,
    next_ms: i64,
    last_bearing: Option<f32>,
    /// The run ends with this many frames.
    max_frames: usize,
    /// The joined picture is brought up this much.
    gain: f32,
    /// Frames are lined up with the first before joining.
    align: bool,
}

/// What Undo puts back.
#[derive(Debug, Clone)]
enum Undo {
    Deleted {
        at: usize,
        taken: Taken,
        entry: BinEntry,
    },
    Pages(Vec<plenty_ui::picture::Picture>),
}

/// Pro's choices (None is Auto).
#[derive(Debug, Clone, Default)]
struct Pro {
    tab: usize,
    ev: i32,
    iso: Option<usize>,
    shutter: Option<usize>,
    focus: Option<i32>,
    wb: usize,
}

/// The camera's newest grey frame, handed from the frame reader's thread to the screen's.
type FrameSlot = Arc<Mutex<Option<Frame>>>;

/// Reads the camera's grey frames on a thread of their own while the camera is open. A frame read on the screen's
/// thread was never handed back to Java (that thread never returns to Java, so what each read made stays): 300 kB a
/// frame filled Java's memory in about three minutes, and then photos failed. A thread of its own lets each read go.
fn start_frames(phone: Arc<dyn Phone>, on: Arc<AtomicBool>, slot: FrameSlot) {
    std::thread::spawn(move || loop {
        if on.load(Ordering::SeqCst) {
            if let Some(f) = phone.frame() {
                if let Ok(mut s) = slot.lock() {
                    *s = Some(f);
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    });
}

/// Pickers' answers waiting for the screen: what was asked, and the address (None: backed out).
type Picked = Arc<Mutex<Vec<(String, Option<String>)>>>;

/// Everything on screen and kept.
struct Ui {
    phone: Arc<dyn Phone>,
    k: Kept,
    files: Option<PathBuf>,
    caps: Caps,
    facts: plenty_shell::camera::Facts,
    view: View,
    visit: Visit,
    nav: Nav,
    shown: usize,
    cam_open: bool,
    allowed: bool,
    found: Option<Found>,
    pages: Vec<plenty_ui::picture::Picture>,
    undo: Option<Undo>,
    confirming: Option<String>,
    expecting: VecDeque<For>,
    burst: Vec<PathBuf>,
    bursting: bool,
    /// A photo was just taken: the shutter dims for a moment.
    blink: bool,
    dual_first: Option<PathBuf>,
    run: Option<Run>,
    pro: Pro,
    framing: Framing,
    buttons: Vec<f32>,
    zoom_range: (f32, f32),
    law: bool,
    worker: Worker,
    /// The camera's newest grey frame, read on its own thread ([`start_frames`]).
    frame_slot: FrameSlot,
    /// Frames are read while this is on (the camera is open).
    frames_on: Arc<AtomicBool>,
    tree: Arc<Mutex<String>>,
    last_code: Option<(String, i64)>,
    countdown_at: Option<i64>,
    ring_until: i64,
    ocr: Option<Arc<plenty_ocr::TextReader>>,
    picked: Picked,
    read_text: Arc<Mutex<Option<Option<String>>>>,
    thumb: Option<slint::Image>,
    choosing_own: Option<String>,
    /// The microphone was asked for in this visit (filming with sound asks once, then films without it).
    mic_asked: bool,
    /// Camera was in front at the last tick (App lock counts from leaving).
    was_live: bool,
    /// Camera's own exposure meter (Pro's automatic half, Long exposure, Astro, Night).
    meter: Meter,
    /// The last frame's light (linear), for Pro's meter reading.
    last_light: Option<f32>,
    /// A finger sliding across the picture: the zoom it started from.
    slide_from: Option<f32>,
    /// The big zoom number goes when this time passes (0: nothing to clear).
    zoom_big_until: i64,
}

impl Ui {
    fn now(&self) -> i64 {
        self.phone.now_ms()
    }

    fn stamp(&self) -> Stamp {
        let now = self.now();
        Stamp::from_ms(now + self.phone.offset_ms(now))
    }

    fn keep(&mut self) {
        self.view.keep(&mut self.k.prefs);
        if let Some(f) = &self.files {
            keep::save(f, &self.k);
        }
        if let Ok(mut t) = self.tree.lock() {
            *t = self.k.prefs.text(key::SAVE_FOLDER);
        }
    }

    fn shared(&self) -> Shared {
        Shared::from_prefs(&self.k.prefs.plain())
    }

    /// App lock, kept in the shared `Prefs` under the family's keys (as 0.3.3's commons kept it).
    fn lock(&self) -> plenty_ui::lock::Lock {
        plenty_ui::lock::Lock::from_prefs(&self.k.prefs.plain())
    }

    /// Keeps App lock, each key as the kind Android keeps it.
    fn put_lock(&mut self, l: &plenty_ui::lock::Lock) {
        use plenty_backup::settings::Setting;
        for (k, v) in l.to_prefs() {
            let setting = match v {
                serde_json::Value::Bool(b) => Setting::Bool(b),
                serde_json::Value::String(s) => Setting::Text(s),
                serde_json::Value::Number(n) => {
                    let i = n.as_i64().unwrap_or(0);
                    if k.ends_with("_ms") {
                        Setting::Long(i)
                    } else {
                        i32::try_from(i).map_or(Setting::Long(i), Setting::Int)
                    }
                }
                _ => continue,
            };
            self.k.prefs.map.insert(k, setting);
        }
        self.keep();
    }

    fn cache_file(&self, what: &str) -> Option<PathBuf> {
        let dir = self.phone.cache()?.join("camera");
        let _ = std::fs::create_dir_all(&dir);
        Some(dir.join(format!("{what}-{}.jpg", self.now())))
    }

    fn tabs(&self) -> Vec<&'static str> {
        self.caps.tabs(self.view.opened.limited())
    }

    fn palm_model(&self) -> bool {
        false
    }

    fn heavy_model(&self) -> bool {
        false
    }
}

thread_local! {
    static STATE: RefCell<Option<Rc<RefCell<Ui>>>> = const { RefCell::new(None) };
}

fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        v.into_iter().map(SharedString::from).collect::<Vec<_>>(),
    ))
}

fn icon(svg: &[u8]) -> slint::Image {
    slint::Image::load_from_svg_data(svg).unwrap_or_default()
}

fn named_icon(name: &str) -> slint::Image {
    app_icon(name)
        .or_else(|| plenty_ui::icons::svg(name))
        .map(icon)
        .unwrap_or_default()
}

/// The facts as the engine's rules read them.
fn caps_of(f: &plenty_shell::camera::Facts, own: &[String]) -> Caps {
    let back: Vec<&plenty_shell::camera::CameraFacts> =
        f.cameras.iter().filter(|c| c.facing == "back").collect();
    let front = f.front();
    let mm = |c: &plenty_shell::camera::CameraFacts| {
        lenses::equivalent_mm(c.focal, c.sensor.0, c.sensor.1)
    };
    let kinds: Vec<(String, f32, LensKind)> = back
        .iter()
        .map(|c| {
            (
                c.id.clone(),
                mm(c),
                lenses::kind_of_back(mm(c), c.closest, c.mp),
            )
        })
        .collect();
    let main_mm = kinds
        .iter()
        .find(|k| k.2 == LensKind::Main)
        .map_or(0.0, |k| k.1);
    let mut list: Vec<Lens> = kinds
        .iter()
        .map(|(id, m, k)| Lens {
            id: id.clone(),
            kind: *k,
            mm: *m,
            zoom: lenses::zoom_for(*k, *m, main_mm),
        })
        .collect();
    if let Some(c) = front {
        list.push(Lens {
            id: c.id.clone(),
            kind: LensKind::Front,
            mm: mm(c),
            zoom: 1.0,
        });
    }
    // a logical camera that zooms out below 1 is the ultra-wide too
    if let Some(main) = f.back() {
        if main.zoom.0 < 0.95 && !list.iter().any(|l| l.kind == LensKind::UltraWide) {
            list.push(Lens {
                id: main.id.clone(),
                kind: LensKind::UltraWide,
                mm: 0.0,
                zoom: lenses::round_zoom(main.zoom.0),
            });
        }
    }
    let m = f.back();
    Caps {
        lenses: list,
        back: m.is_some(),
        front: front.is_some(),
        // RAW (DNG) through CameraX, slow motion through its high-speed session (Plenty Core 0.24.0)
        raw: m.is_some_and(|c| c.raw),
        manual: m.is_some_and(|c| c.manual),
        max_mp: m.map_or(0.0, |c| c.max_mp),
        high_speed: m.is_some_and(|c| !c.slow.is_empty()),
        slow_rates: m.map(|c| c.slow.clone()).unwrap_or_default(),
        video_sizes: m.map(|c| c.videos.clone()).unwrap_or_default(),
        hdr10: false,
        ultra_hdr: m.is_some_and(|c| c.ultra_hdr),
        flash: m.is_some_and(|c| c.flash),
        portrait: own.iter().any(|o| o == "portrait"),
        night: own.iter().any(|o| o == "night"),
        faces: m.is_some_and(|c| c.faces),
        fov: m.map_or(65.0, |c| if c.fov > 1.0 { c.fov } else { 65.0 }),
        // HEIC from Android 9, through the shell's HeifWriter (Plenty Core 0.24.0)
        sdk: f.sdk,
    }
}

// ============================================================================ start

/// Starts Camera on its window.
pub fn run(win: &CameraWindow, phone: Arc<dyn Phone>) {
    phone.log("start");
    let files = phone.files();
    plenty_shell::privacy_round::start(files.clone(), privacy_pieces());
    let (mut k, report) = files.as_deref().map(keep::load).unwrap_or_default();
    if let Some(r) = &report {
        phone.log(&format!(
            "takeover: {} settings, {} in the bin",
            r.settings, r.binned
        ));
    }
    let now = phone.now_ms();
    for f in k.sweep_bin(now) {
        if let Some(dir) = &files {
            let _ = std::fs::remove_file(dir.join(camera::data::BIN_DIR).join(f));
        }
    }
    let action = phone.opened_action().unwrap_or_default();
    let opened = match action.as_str() {
        "android.media.action.STILL_IMAGE_CAMERA_SECURE"
        | "android.media.action.IMAGE_CAPTURE_SECURE" => Opened::Locked,
        "android.media.action.IMAGE_CAPTURE" => Opened::AskedPhoto,
        "android.media.action.VIDEO_CAPTURE" => Opened::AskedVideo,
        _ => Opened::Normal,
    };
    let start = match action.as_str() {
        "android.media.action.VIDEO_CAMERA" => Some("video"),
        "org.plentysoftware.camera.SCAN" => Some("scan"),
        _ => None,
    };
    let facts = phone.facts();
    let caps = caps_of(&facts, &[]);
    let view = View::new(&k.prefs, &caps, opened, start);
    let law = cs::shutter_sound_required(
        &phone
            .countries()
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
    );
    let tree = Arc::new(Mutex::new(k.prefs.text(key::SAVE_FOLDER)));
    let worker = Worker::start(phone.clone(), tree.clone());
    let frame_slot: FrameSlot = Arc::new(Mutex::new(None));
    let frames_on = Arc::new(AtomicBool::new(false));
    start_frames(phone.clone(), frames_on.clone(), frame_slot.clone());
    // the chosen folder must still be ours; else DCIM/Camera, said once
    let folder = k.prefs.text(key::SAVE_FOLDER);
    let mut folder_note = false;
    if !folder.is_empty() && !phone.folder_ok(&folder) {
        k.prefs.set_text(key::SAVE_FOLDER, "");
        if !k.folder_told {
            k.folder_told = true;
            folder_note = true;
        }
    }
    let st = Rc::new(RefCell::new(Ui {
        phone: phone.clone(),
        k,
        files,
        caps,
        facts,
        view,
        visit: Visit::new(opened == Opened::Locked),
        nav: Nav::default(),
        shown: 0,
        cam_open: false,
        allowed: phone.has(CAMERA_PERM),
        found: None,
        pages: Vec::new(),
        undo: None,
        confirming: None,
        expecting: VecDeque::new(),
        burst: Vec::new(),
        bursting: false,
        blink: false,
        dual_first: None,
        run: None,
        pro: Pro::default(),
        framing: Framing::default(),
        buttons: vec![1.0],
        zoom_range: (1.0, 1.0),
        law,
        worker,
        frame_slot,
        frames_on,
        tree,
        last_code: None,
        countdown_at: None,
        ring_until: 0,
        ocr: None,
        picked: Arc::new(Mutex::new(Vec::new())),
        read_text: Arc::new(Mutex::new(None)),
        thumb: None,
        choosing_own: None,
        mic_asked: false,
        was_live: true,
        meter: Meter::default(),
        last_light: None,
        slide_from: None,
        zoom_big_until: 0,
    }));
    // Help and Send feedback
    {
        let p2 = phone.clone();
        let open_link = move |u: &str| {
            p2.open_link(u);
        };
        help::wire(win, pages::app, open_link, |w: &CameraWindow, t: String| {
            w.set_message(t.into())
        });
    }
    // Share privately and plain file names, from the start
    let _ = plenty_shell::privacy_round::apply(&st.borrow().shared());
    STATE.with(|s| *s.borrow_mut() = Some(st.clone()));
    {
        let mut s = st.borrow_mut();
        s.zoom_range = s.facts.back().map_or((1.0, 1.0), |c| c.zoom);
        set_buttons(&mut s);
        s.keep();
        apply_look(win, &s);
        words(win, &s);
        if s.shared().hide_screens && opened != Opened::Locked {
            s.phone.secure(true);
        }
        if opened == Opened::Locked {
            s.phone.over_lock(true);
        }
        win.set_locked(opened.limited());
        if !s.k.first_done && opened == Opened::Normal {
            win.set_screen(2);
        } else {
            win.set_screen(0);
            show_view(win, &mut s);
        }
        // App lock asks first (never over the lock-screen camera or for another app, which open straight away)
        let lock = s.lock();
        if !opened.limited() && lock.locks(s.now()) {
            close_camera(win, &mut s);
            open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
        }
        if folder_note {
            win.set_message(w("cam_nt_folder_gone").into());
        }
    }
    wire(win, &st);
    // Android's "app settings" link opens Settings
    if action == "android.intent.action.APPLICATION_PREFERENCES" {
        if let Ok(mut s) = st.try_borrow_mut() {
            open_settings(win, &mut s);
        }
    }
    // the camera's events, the work done, frames, the countdown, the level: read ten times a second
    let timer = slint::Timer::default();
    let weak = win.as_weak();
    let st2 = st.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(100),
        move || {
            if let Some(win) = weak.upgrade() {
                if let Ok(mut s) = st2.try_borrow_mut() {
                    tick(&win, &mut s);
                }
            }
        },
    );
    std::mem::forget(timer);
}

fn apply_look(win: &CameraWindow, s: &Ui) {
    let sh = s.shared();
    apply_theme(win, &sh.choices, true, BAR, ACCENT);
    win.set_long_messages(sh.choices.long_messages);
}

fn words(win: &CameraWindow, s: &Ui) {
    win.set_allow_title(w("cam_nt_allow_title").into());
    win.set_allow_body(w("cam_nt_allow_body").into());
    win.set_allow_button(w("cam_allow_camera").into());
    win.set_from_photo_label(w("cam_scan_from_photo").into());
    win.set_close_label(w("cam_close").into());
    win.set_dual_again(w("cam_nt_dual_again").into());
    win.set_w_use(w("plenty_core_lock_ok").into());
    win.set_fo_title(w("app_launcher_name").into());
    win.set_fo_body(w("cam_nt_promise").into());
    win.set_fo_main(w("cam_nt_start_fresh").into());
    win.set_fo_second(w("cam_nt_bring_backup").into());
    win.set_fo_link(w("cam_nt_read_privacy").into());
    win.set_jt_send_label(w("cam_send_to").into());
    win.set_jt_gallery(w("cam_open_in_gallery").into());
    win.set_jt_share_label(w("cam_share").into());
    win.set_jt_delete_label(w("cam_delete").into());
    win.set_jt_previous_label(w("cam_previous").into());
    win.set_jt_next_label(w("cam_next").into());
    let tabs: Vec<Tab> = s
        .tabs()
        .iter()
        .map(|t| {
            let (word, ic) = match *t {
                "video" => ("cam_tab_video", "cam_video"),
                "scan" => ("cam_tab_scan", "cam_scan"),
                "pro" => ("cam_tab_pro", "cam_pro"),
                _ => ("cam_tab_photo", "cam_photo"),
            };
            Tab {
                label: w(word).into(),
                icon: named_icon(ic),
                action: false,
            }
        })
        .collect();
    win.set_tabs(ModelRc::new(VecModel::from(tabs)));
}

// ============================================================================ the viewfinder

/// The camera opens (or opens again) for the tab and mode on screen.
fn open_camera(win: &CameraWindow, s: &mut Ui) {
    if !s.allowed || win.get_screen() != 0 || !LIVE.load(Ordering::SeqCst) || win.get_lock_shown() {
        return;
    }
    place_picture(win, s);
    let p = &s.k.prefs;
    let video = s.view.is_video();
    let scan = s.view.tab == "scan";
    let vmode = if s.view.tab == "video" {
        s.view.video_mode.as_str()
    } else {
        "video"
    };
    // Night is the phone maker's only where it has one and that setting is on; otherwise it's Camera's own
    let ext = match (s.view.tab.as_str(), s.view.photo_mode.as_str()) {
        ("photo", "night") if makers_night(s) => "night",
        ("photo", "portrait") => "portrait",
        _ => "",
    };
    let (x, y, wd, h) = physical(win);
    let o = Open {
        front: s.view.front,
        what: if video && vmode == "slow" {
            "slow"
        } else if video && vmode == "lapse" {
            "lapse"
        } else if video {
            "video"
        } else if scan {
            "scan"
        } else {
            "photo"
        }
        .into(),
        place: (x, y, wd, h),
        // frames for Scan, the palm, and Camera's own meter (Pro, Long exposure, Astro, Night)
        frames: scan
            || (s.view.quick.timer == "palm" && s.view.front && s.palm_model())
            || photo_metered(s)
            || pro_metered(s),
        frame_gap_ms: 200,
        quality: cs::jpeg_quality(p.int(key::PHOTO_QUALITY)),
        ultra_hdr: p.text(key::PHOTO_FORMAT) == "ultrahdr" && s.caps.ultra_hdr && !video,
        extension: ext.into(),
        video: s.caps.video_size_for(&p.text(key::VIDEO_RES)),
        faces: p.on(key::FRAMING_HELP) && s.caps.faces && !video,
        flash: s.view.shell_flash(),
        raw: p.on(key::ALSO_RAW)
            && s.caps.raw
            && !video
            && !scan
            && s.view.tab != "pro"
            && ext.is_empty(),
        slow_fps: {
            let speeds = s.caps.slow_speeds();
            let want = u32::try_from(p.int(key::SLOW_FPS)).unwrap_or(120);
            if speeds.contains(&want) {
                want
            } else {
                speeds.first().copied().unwrap_or(120)
            }
        },
        lapse_every_ms: u32::try_from(plan::lapse_interval_ms(
            plan::LAPSE
                .get(s.view.lapse_choice)
                .copied()
                .unwrap_or("auto"),
            &p.text(key::TIMELAPSE),
        ))
        .unwrap_or(1000),
    };
    s.phone.cam_open(&o);
    s.phone
        .sense(s.view.quick.level || s.view.photo_mode == "panorama");
    s.cam_open = true;
    s.frames_on.store(true, Ordering::SeqCst);
    win.set_cam_live(true);
    let hand = p.text(key::VOLUME_KEYS) != "off";
    s.phone.volume_keys(hand);
}

fn close_camera(win: &CameraWindow, s: &mut Ui) {
    if s.cam_open {
        s.phone.cam_close();
        s.phone.sense(false);
        s.phone.volume_keys(false);
        s.cam_open = false;
        s.frames_on.store(false, Ordering::SeqCst);
    }
    win.set_cam_live(false);
}

/// Night is the phone maker's own (its extension), not Camera's.
fn makers_night(s: &Ui) -> bool {
    s.caps.makers_night(s.k.prefs.on(key::OWN_MODES))
}

/// The Photo mode whose frames Camera exposes itself, from its own meter: Astro (real long shutter times, CAM-02).
/// Only where the camera takes manual control.
///
/// Measured on the Pixel 3a (20 Dec): with a shutter set by hand, Android's camera library takes a photo only after
/// the live picture's frames already queued at that shutter (about six of them), so a 1 s frame takes about 8 s. Fine
/// for Astro on a tripod, too slow for Long exposure and a hand-held Night: those keep the camera's own quick frames
/// until Plenty Core's camera can take a photo with its own exposure while the picture stays quick (Core 0.34.0).
fn photo_metered(s: &Ui) -> bool {
    s.caps.manual && !s.view.front && s.view.tab == "photo" && s.view.photo_mode == "astro"
}

/// Pro's photos: Camera's own meter finds the ISO or shutter left on Auto, and draws the histogram and focus peaking
/// (CAM-05).
fn pro_metered(s: &Ui) -> bool {
    s.view.tab == "pro" && !s.view.is_video() && !s.view.front
}

/// The back camera's ISO and shutter ranges.
fn limits(s: &Ui) -> Limits {
    s.facts.back().map_or_else(Limits::default, |c| Limits {
        iso: c.iso,
        shutter: c.shutter,
    })
}

/// Sets the camera's exposure by hand (its automatic exposure off) and tells the meter.
fn set_exposure(s: &mut Ui, e: Exposure, focus: Option<f32>) {
    s.phone.manual(&Manual {
        iso: Some(e.iso),
        shutter_ns: Some(e.shutter_ns),
        focus,
        awb: None,
    });
    let now = s.now();
    s.meter.set(e, now);
}

/// The live picture in a metered Photo mode: what the meter wants, no longer than 1/30 s so it stays smooth (a
/// first known exposure until the meter has read a frame).
fn meter_preview(s: &mut Ui) {
    let lim = limits(s);
    if !lim.known() {
        return;
    }
    let e = match s.meter.want() {
        Some(a) => lim.split(a, meter::PREVIEW_LONGEST_NS, lim.iso.1),
        None => lim.start(),
    };
    set_exposure(s, e, None);
}

/// The lens buttons for the back camera's zoom range (CAM-01): only what it really reaches.
fn set_buttons(s: &mut Ui) {
    let (lo, hi) = s.zoom_range;
    s.buttons = lenses::reachable(&lenses::buttons(&s.caps.lenses), lo, hi);
}

/// Zooms the camera, inside what it reaches, and shows it.
fn set_zoom(win: &CameraWindow, s: &mut Ui, z: f32) {
    let z = lenses::clamp_zoom(z, s.zoom_range.0, s.zoom_range.1);
    s.view.zoom = z;
    s.phone.zoom(z);
    show_view(win, s);
}

/// Pro's Brightness in stops.
fn pro_ev_stops(s: &Ui) -> f64 {
    let (_, _, step) = s.phone.exposure_range();
    f64::from(s.pro.ev as f32 * step)
}

/// The picture's place in physical pixels (the shell's).
fn physical(win: &CameraWindow) -> (i32, i32, i32, i32) {
    let f = win.window().scale_factor();
    let px = |v: f32| (v * f).round() as i32;
    (
        px(win.get_pic_x()),
        px(win.get_pic_y()),
        px(win.get_pic_w()),
        px(win.get_pic_h()),
    )
}

/// Where the picture goes for the shape, between the top bar and the controls.
fn place_picture(win: &CameraWindow, s: &Ui) {
    let top = win.get_room_top();
    let bottom = win.get_room_bottom();
    let width = win.window().size().width as f32 / win.window().scale_factor().max(0.1);
    let room = (0.0, top, width, (bottom - top).max(1.0));
    let shape = if s.view.tab == "photo" || s.view.tab == "pro" {
        s.view.quick.shape.as_str()
    } else {
        "full"
    };
    // the full shape fills the whole screen behind the bars and the controls (centre-crop, as Android's camera; the
    // shell keeps the picture's own shape); the others sit in their box between the bars
    let height = win.window().size().height as f32 / win.window().scale_factor().max(0.1);
    let (x, y, wd, h) = if shape == "full" {
        (0.0, 0.0, width.max(1.0), height.max(1.0))
    } else {
        view::picture_place(shape, room)
    };
    win.set_pic_x(x);
    win.set_pic_y(y);
    win.set_pic_w(wd);
    win.set_pic_h(h);
    // the live picture's measurements (sizes only): Slint's window, its scale, the room between the bars and the
    // see-through place it leaves, for the shell's own PlentyCamLayout lines beside them
    let size = win.window().size();
    s.phone.log(&format!(
        "PlentyCamLayout slint shape {shape} tab {} window {}x{} scale {} insets {} {} room {top}..{bottom} place {x},{y} {wd}x{h}",
        s.view.tab,
        size.width,
        size.height,
        win.window().scale_factor(),
        win.get_inset_top(),
        win.get_inset_bottom(),
    ));
}

fn show_view(win: &CameraWindow, s: &mut Ui) {
    let v = &s.view;
    win.set_allowed(s.allowed);
    win.set_vf_title(v.title().into());
    let icons: Vec<CamIcon> = v
        .bar_icons(&s.caps)
        .into_iter()
        .map(|b| CamIcon {
            id: b.id.into(),
            icon: named_icon(b.icon),
            spoken: b.spoken.into(),
            lit: b.lit,
        })
        .collect();
    win.set_icons(ModelRc::new(VecModel::from(icons)));
    let tab_index = s.tabs().iter().position(|t| *t == v.tab).unwrap_or(0) as i32;
    win.set_tab(tab_index);
    let modes: Vec<CamMode> = v
        .modes(&s.k.prefs, &s.caps)
        .into_iter()
        .map(|m| CamMode {
            name: View::mode_name(m).into(),
            chosen: m == v.mode(),
        })
        .collect();
    win.set_modes(ModelRc::new(VecModel::from(modes)));
    let lens_on = !v.front && (v.tab == "photo" || v.tab == "video" || v.tab == "pro");
    let chosen = lenses::lens_for(&s.buttons, v.zoom);
    let lens_list: Vec<CamLens> = if lens_on {
        s.buttons
            .iter()
            .map(|b| {
                let on = (*b - chosen).abs() < 0.01;
                let label = if on && (v.zoom - b).abs() > 0.05 {
                    lenses::label(v.zoom, true)
                } else {
                    lenses::label(*b, on)
                };
                CamLens {
                    label: label.into(),
                    chosen: on,
                    spoken: fill("cam_zoom_to", &[&lenses::label(*b, false)]).into(),
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    win.set_lenses(ModelRc::new(VecModel::from(lens_list)));
    win.set_chip(v.chip().unwrap_or_default().into());
    let hint = if v.tab == "photo" && v.photo_mode == "night" && !makers_night(s) {
        Some(w("cam_nt_hint_night"))
    } else {
        v.hint()
    };
    win.set_hint(hint.unwrap_or_default().into());
    win.set_time_pill(v.time_pill().unwrap_or_default().into());
    win.set_filming(v.filming.is_some_and(|f| !f.paused));
    win.set_grid(v.quick.grid);
    win.set_level_on(v.quick.level && s.phone.pointing().is_some());
    win.set_scanning(v.tab == "scan");
    win.set_shutter_kind(match v.shutter() {
        Shutter::Photo => 0,
        Shutter::Record => 1,
        Shutter::Stop => 2,
        Shutter::Scan => 3,
        Shutter::Hidden => 4,
    });
    win.set_shutter_spoken(v.shutter_spoken().into());
    let (right, spoken) = if v.tab == "scan" {
        (3, w("cam_torch"))
    } else if let Some(f) = v.filming {
        if f.paused {
            (2, w("cam_nt_carry_on"))
        } else {
            (1, w("cam_nt_pause_recording"))
        }
    } else if s.caps.both_sides() {
        (0, w("cam_flip"))
    } else {
        (4, String::new())
    };
    win.set_right_kind(right);
    win.set_right_spoken(spoken.into());
    win.set_torch_on(v.torch);
    let badge = v.badge();
    win.set_badge(
        if v.pending > 0 {
            v.pending.to_string()
        } else {
            String::new()
        }
        .into(),
    );
    win.set_badge_spoken(badge.unwrap_or_default().into());
    win.set_thumb_spoken(
        w(if s.visit.list.is_empty() {
            "cam_nothing_yet"
        } else {
            "cam_last_photo"
        })
        .into(),
    );
    match &s.thumb {
        Some(t) => {
            win.set_thumb(t.clone());
            win.set_has_thumb(true);
        }
        None => win.set_has_thumb(false),
    }
    win.set_pro_shown(v.tab == "pro" && !v.is_video());
    show_pro(win, s);
    match &s.found {
        Some(f) => {
            win.set_card_shown(true);
            win.set_card_kind(f.card.kind.clone().into());
            win.set_card_big(f.card.big.clone().into());
            win.set_card_small(f.card.small.clone().into());
            win.set_card_warning(f.card.warning.clone().unwrap_or_default().into());
            win.set_card_buttons(strings(f.card.labels()));
        }
        None => win.set_card_shown(false),
    }
    if !s.pages.is_empty() && s.found.is_none() {
        win.set_card_shown(true);
        win.set_card_kind(scan::pages_title(s.pages.len()).into());
        win.set_card_big(w("cam_pages_body").into());
        win.set_card_small("".into());
        win.set_card_warning("".into());
        win.set_card_buttons(strings(vec![
            w("cam_save_pdf"),
            w("cam_add_page"),
            w("cam_start_again"),
        ]));
    }
    win.set_has_ghost(s.dual_first.is_some() && v.photo_mode == "dual" && v.tab == "photo");
    // Pro's histogram and focus peaking come with its frames; elsewhere they're gone
    if !pro_metered(s) {
        win.set_histogram(ModelRc::default());
    }
    if !pro_metered(s) || s.pro.focus.is_none() {
        win.set_peaking_on(false);
    }
}

fn show_pro(win: &CameraWindow, s: &Ui) {
    let Some(c) = s.facts.back() else {
        return;
    };
    let (lo, hi, step) = s.phone.exposure_range();
    let isos = camera::pro::iso_steps(c.iso.0, c.iso.1);
    let shutters = camera::pro::shutter_steps(c.shutter.0, c.shutter.1);
    let auto = w("cam_auto");
    // with ISO or shutter by hand, Auto shows what Camera's own meter chose; with both, Brightness shows the meter
    let metered = s.meter.used().filter(|_| pro_metered(s));
    let manual_both = s.pro.iso.is_some() && s.pro.shutter.is_some();
    let ev_value = match s.last_light {
        Some(l) if manual_both && pro_metered(s) => fill(
            "cam_nt_pro_meter",
            &[&camera::pro::stops_label(meter::stops_from_grey(l))],
        ),
        _ => camera::pro::brightness_label(s.pro.ev, step),
    };
    let iso_auto = match metered {
        Some(e) if s.pro.shutter.is_some() => format!("{auto} · {}", e.iso),
        _ => auto.clone(),
    };
    let shutter_auto = match metered {
        Some(e) if s.pro.iso.is_some() => {
            format!("{auto} · {}", camera::pro::shutter_label(e.shutter_ns))
        }
        _ => auto.clone(),
    };
    let tabs = vec![
        ProTab {
            name: w("cam_pro_ev").into(),
            value: ev_value.into(),
        },
        ProTab {
            name: w("cam_pro_iso").into(),
            value: s
                .pro
                .iso
                .and_then(|i| isos.get(i))
                .map_or(iso_auto, |v| v.to_string())
                .into(),
        },
        ProTab {
            name: w("cam_pro_shutter").into(),
            value: s
                .pro
                .shutter
                .and_then(|i| shutters.get(i))
                .map_or(shutter_auto, |v| camera::pro::shutter_label(*v))
                .into(),
        },
        ProTab {
            name: w("cam_pro_focus").into(),
            value: s
                .pro
                .focus
                .map_or(auto.clone(), |p| {
                    camera::pro::focus_label(camera::pro::focus_diopters(p, c.closest))
                })
                .into(),
        },
        ProTab {
            name: w("cam_nt_white_balance").into(),
            value: camera::pro::WHITE_BALANCE
                .get(s.pro.wb)
                .map_or(auto.clone(), |(n, _)| (*n).to_string())
                .into(),
        },
    ];
    win.set_pro_tabs(ModelRc::new(VecModel::from(tabs)));
    win.set_pro_tab(s.pro.tab as i32);
    win.set_pro_auto(auto.into());
    let (value, max) = match s.pro.tab {
        0 => ((s.pro.ev - lo) as f32, (hi - lo).max(1) as f32),
        1 => (
            s.pro.iso.unwrap_or(0) as f32,
            isos.len().saturating_sub(1).max(1) as f32,
        ),
        2 => (
            s.pro.shutter.unwrap_or(0) as f32,
            shutters.len().saturating_sub(1).max(1) as f32,
        ),
        3 => (s.pro.focus.unwrap_or(0) as f32, 100.0),
        _ => (
            s.pro.wb as f32,
            (camera::pro::WHITE_BALANCE.len() - 1) as f32,
        ),
    };
    win.set_pro_value(value);
    win.set_pro_max(max);
}

/// Pro's choices to the camera. ISO or shutter by hand turns the camera's own automatic exposure off, so Camera's
/// meter finds the other from the live picture (CAM-05: a fixed shutter with Auto ISO, or the other way round);
/// without frames to meter, the other is a usual value, as before.
fn apply_pro(s: &mut Ui) {
    let Some(c) = s.facts.back() else {
        return;
    };
    let isos = camera::pro::iso_steps(c.iso.0, c.iso.1);
    let shutters = camera::pro::shutter_steps(c.shutter.0, c.shutter.1);
    let closest = c.closest;
    let lim = Limits {
        iso: c.iso,
        shutter: c.shutter,
    };
    let metering = lim.known() && pro_metered(s);
    let want = s.meter.want();
    let iso = s.pro.iso.and_then(|i| isos.get(i).copied());
    let shutter = s.pro.shutter.and_then(|i| shutters.get(i).copied());
    let (iso, shutter) = match (iso, shutter) {
        (Some(i), None) => {
            let t = if metering {
                want.map_or(33_333_333, |a| {
                    lim.shutter_for(a, i, camera::plan::LONG_LONGEST_NS)
                })
            } else {
                16_666_667
            };
            (Some(i), Some(t))
        }
        (None, Some(t)) => {
            let i = if metering {
                want.map_or_else(|| lim.start().iso, |a| lim.iso_for(a, t))
            } else {
                isos.first().copied().unwrap_or(100)
            };
            (Some(i), Some(t))
        }
        other => other,
    };
    let m = Manual {
        iso,
        shutter_ns: shutter,
        focus: s.pro.focus.map(|p| camera::pro::focus_diopters(p, closest)),
        awb: (s.pro.wb > 0).then(|| {
            camera::pro::WHITE_BALANCE
                .get(s.pro.wb)
                .map_or(1, |(_, m)| *m)
        }),
    };
    s.phone.manual(&m);
    let now = s.now();
    match (iso, shutter) {
        (Some(i), Some(t)) => s.meter.set(
            Exposure {
                iso: i,
                shutter_ns: t,
            },
            now,
        ),
        _ => s.meter.forget(),
    }
    s.phone.exposure(s.pro.ev);
}

/// The shutter (the screen's button, the volume keys, a Bluetooth button).
fn shutter(win: &CameraWindow, s: &mut Ui) {
    if !s.cam_open {
        return;
    }
    if s.view.countdown.is_some() {
        return;
    }
    match s.view.shutter() {
        Shutter::Stop => {
            s.phone.stop();
            return;
        }
        Shutter::Record => {
            let sound = s.view.films_sound();
            if sound && !s.phone.has("android.permission.RECORD_AUDIO") && !s.mic_asked {
                // filming with sound asks for the microphone first (once a visit); after a no it films without sound
                // and says so (Video with no sound never asks)
                s.mic_asked = true;
                s.phone.ask(&["android.permission.RECORD_AUDIO"]);
                win.set_message(w("cam_nt_mic_ask").into());
                return;
            }
            let name = names::file_name("VID", "mp4", &s.stamp(), 0);
            let tree = s.k.prefs.text(key::SAVE_FOLDER);
            let path = if tree.is_empty() {
                String::new()
            } else {
                s.cache_file("video")
                    .map(|p| p.with_extension("mp4").to_string_lossy().into_owned())
                    .unwrap_or_default()
            };
            let mic = s.k.prefs.text(key::MICROPHONE);
            s.phone.record(&name, &path, sound, &mic);
            s.view.filming = Some(Filming {
                ms: 0,
                paused: false,
            });
            show_view(win, s);
            return;
        }
        Shutter::Hidden => return,
        Shutter::Scan => {
            let what = if s.view.scan_mode == "text" {
                For::Text
            } else {
                For::Page
            };
            take(s, what);
            return;
        }
        Shutter::Photo => {}
    }
    let secs = s.view.timer_secs();
    if secs > 0 {
        s.view.countdown = Some(secs);
        s.countdown_at = Some(s.now() + 1000);
        win.set_countdown(secs.to_string().into());
        return;
    }
    fire(win, s);
}

/// The picture is taken now (after any timer).
fn fire(win: &CameraWindow, s: &mut Ui) {
    let mode = s.view.photo_mode.clone();
    if s.view.opened == Opened::AskedPhoto {
        take(s, For::Answer);
        return;
    }
    if s.view.tab == "photo" {
        match mode.as_str() {
            "dual" => {
                take(
                    s,
                    if s.dual_first.is_none() {
                        For::DualFirst
                    } else {
                        For::DualSecond
                    },
                );
                return;
            }
            "long" | "astro" => {
                start_run(win, s, if mode == "long" { "long" } else { "astro" });
                return;
            }
            "night" if !makers_night(s) => {
                start_run(win, s, "night");
                return;
            }
            "panorama" => {
                if s.run.is_some() {
                    finish_run(win, s);
                } else {
                    let now = s.now();
                    s.run = Some(Run {
                        kind: "pano",
                        frames: Vec::new(),
                        until_ms: now + 120_000,
                        gap_ms: 0,
                        next_ms: now,
                        last_bearing: None,
                        max_frames: plan::pano::MAX_SHOTS,
                        gain: 1.0,
                        align: false,
                    });
                    take(s, For::Pano);
                }
                return;
            }
            _ => {}
        }
    }
    take(s, For::Photo);
    // screen flash for a selfie in the dark: the screen lights for the moment of the picture
    if s.view.front && s.view.quick.flash == "on" && s.k.prefs.on(key::SCREEN_FLASH) {
        s.ring_until = s.now() + 300;
    }
}

/// Long exposure, Astro or Camera's own Night starts. Astro, with Camera's meter reading the live picture, gets real
/// frames from the camera (CAM-02): as long as the camera allows, the ISO kept down and the focus far, brought up by
/// what the frames lacked. Long exposure and Night take the camera's own quick photos (see [`photo_metered`]); Night
/// lines them up before joining. Without the meter (no manual control, or no frames on this phone) Astro's frames are
/// the camera's own photos too, as before.
fn start_run(win: &CameraWindow, s: &mut Ui, kind: &'static str) {
    let now = s.now();
    let lim = limits(s);
    let want = s
        .meter
        .want()
        .filter(|_| kind == "astro" && s.caps.manual && lim.known() && s.meter.live(now));
    let long = LONG
        .get(s.view.long_choice)
        .copied()
        .unwrap_or(plan::LongChoice {
            kind: plan::StackKind::Average,
            seconds: 8,
        });
    let (run_ms, max_frames, longest, iso_cap, ev, most, align) = match kind {
        "long" => (
            i64::from(long.seconds) * 1000,
            plan::MAX_FRAMES,
            plan::LONG_LONGEST_NS,
            lim.iso.1,
            0.0,
            1.0,
            false,
        ),
        "astro" => (
            i64::from(plan::astro_seconds(
                plan::ASTRO.get(s.view.astro_choice).copied().unwrap_or(0),
            )) * 1000,
            plan::MAX_FRAMES,
            plan::ASTRO_LONGEST_NS,
            plan::ASTRO_ISO_CAP,
            plan::ASTRO_EV,
            plan::ASTRO_MOST_GAIN,
            true,
        ),
        _ => (
            60_000,
            plan::NIGHT_FRAMES,
            plan::NIGHT_LONGEST_NS,
            plan::NIGHT_ISO_CAP,
            0.0,
            plan::NIGHT_MOST_GAIN,
            true,
        ),
    };
    let wanted = want.map(|a| a * 2f64.powf(ev));
    let exposure = wanted.map(|a| lim.split(a, longest, iso_cap));
    let gain = match (wanted, exposure) {
        _ if kind == "long" => 1.0,
        (Some(a), Some(e)) => plan::stack_gain(a, e.amount(), most),
        _ if kind == "astro" => plan::ASTRO_GAIN,
        _ => 1.0,
    };
    let gap_ms = match (exposure, kind) {
        (_, "night") => 0,
        (Some(_), _) => plan::frame_period_ms(run_ms),
        (None, "long") => 500,
        (None, _) => 4000,
    };
    if let Some(e) = exposure {
        set_exposure(s, e, (kind == "astro").then_some(0.0));
        s.phone.log(&format!(
            "PlentyCamRun {kind} iso {} shutter {} ns gain {gain:.2}",
            e.iso, e.shutter_ns
        ));
    } else {
        s.phone
            .log(&format!("PlentyCamRun {kind} automatic frames"));
    }
    s.run = Some(Run {
        kind,
        frames: Vec::new(),
        until_ms: now + run_ms,
        gap_ms,
        next_ms: now,
        last_bearing: None,
        max_frames,
        gain,
        align,
    });
    win.set_status(w("cam_seq_saving").into());
}

fn take(s: &mut Ui, what: For) {
    let Some(path) = s.cache_file("shot") else {
        return;
    };
    let place = if s.view.quick.location && s.view.opened != Opened::Locked {
        s.phone.location()
    } else {
        None
    };
    let mirror = s.view.front && s.k.prefs.on(key::MIRROR);
    // a run's frames never fire the flash (each would light the scene differently)
    let flash = if what == For::Frame {
        "off".to_string()
    } else {
        s.view.shell_flash()
    };
    s.phone.take(&path.to_string_lossy(), &flash, mirror, place);
    // the photo's feedback (Declan, 16 Dec): a short vibration (Settings › Buttons and gestures) and the shutter
    // dims for a moment; only for a photo the person takes, not a run's frames or a scan
    if matches!(what, For::Photo | For::Burst | For::DualFirst | For::Answer) {
        if s.k.prefs.on(key::SHUTTER_VIBRATE) {
            s.phone.click();
        }
        s.blink = true;
    }
    s.expecting.push_back(what);
}

/// The shutter dims for about 150 ms when a photo is taken (Slint's own timer brings it back).
fn blink(win: &CameraWindow, s: &mut Ui) {
    if s.blink {
        s.blink = false;
        win.set_shot_dim(true);
    }
}

fn finish_run(win: &CameraWindow, s: &mut Ui) {
    let Some(r) = s.run.take() else {
        return;
    };
    win.set_status("".into());
    let q = cs::jpeg_quality(s.k.prefs.int(key::PHOTO_QUALITY));
    let name = names::file_name("IMG", "jpg", &s.stamp(), 0);
    let job = match r.kind {
        "pano" => Job::Pano {
            paths: r.frames,
            fov: s.caps.fov,
            step: plan::pano::step_degrees(s.caps.fov),
            name,
            quality: q,
        },
        kind => {
            // Long exposure joins its own way (smooth water or light trails); Astro and Night average
            let stack = if kind == "long" {
                LONG.get(s.view.long_choice)
                    .map_or(plan::StackKind::Average, |c| c.kind)
            } else {
                plan::StackKind::Average
            };
            Job::Stack {
                paths: r.frames,
                kind: stack,
                gain: r.gain,
                align: r.align,
                name,
                quality: q,
            }
        }
    };
    s.view.pending = s.worker.queue(job);
    // the live picture goes back to Camera's meter (or the camera's own exposure)
    if photo_metered(s) {
        meter_preview(s);
    } else if s.view.tab != "pro" {
        s.phone.manual(&Manual::default());
    }
    show_view(win, s);
}

/// A photo the shell took is whole.
fn photo_taken(win: &CameraWindow, s: &mut Ui, path: String) {
    let p = PathBuf::from(&path);
    let what = s.expecting.pop_front().unwrap_or(For::Photo);
    let prefs = &s.k.prefs;
    let q = cs::jpeg_quality(prefs.int(key::PHOTO_QUALITY));
    let chosen = Processing::of(&prefs.text(key::PROCESSING));
    match what {
        For::Photo => {
            let level = cs::level_for(
                chosen,
                s.view.pending,
                prefs.on(key::NEVER_WAIT),
                s.heavy_model(),
            );
            let ext = names::photo_ext(&prefs.text(key::PHOTO_FORMAT), s.caps.sdk);
            let name = names::file_name("IMG", ext, &s.stamp(), 0);
            let as_is = prefs.text(key::PHOTO_FORMAT) == "ultrahdr";
            s.view.pending = s.worker.queue(Job::Photo {
                path: p,
                name,
                level,
                quality: q,
                keep_original: prefs.on(key::KEEP_ORIGINAL),
                as_is,
                // the photo matches the box on screen (Photo and Pro show the shape; 0.3.3 cut it the same way)
                shape: if s.view.tab == "photo" || s.view.tab == "pro" {
                    s.view.quick.shape.clone()
                } else {
                    "full".into()
                },
            });
        }
        For::Burst => {
            s.burst.push(p);
            if s.bursting && s.burst.len() < 20 {
                take(s, For::Burst);
                win.set_status(fill("cam_burst_count", &[&s.burst.len().to_string()]).into());
            } else {
                end_burst(win, s);
            }
        }
        For::DualFirst => {
            if let Some((wd, h, rgba)) = std::fs::read(&p)
                .ok()
                .and_then(|b| camera::pictures::decode(&b, camera::pictures::LIGHT_MAX_PIXELS).ok())
                .map(|r| camera::pictures::ghost(&r, 720))
            {
                let buf =
                    slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&rgba, wd, h);
                win.set_ghost(slint::Image::from_rgba8(buf));
            }
            s.dual_first = Some(p);
            s.view.dual_first = true;
        }
        For::DualSecond => {
            if let Some(first) = s.dual_first.take() {
                let name = names::dual_name(&s.stamp(), "jpg");
                s.view.pending = s.worker.queue(Job::Dual {
                    first,
                    second: p,
                    name,
                    quality: q,
                    keep: prefs.on(key::KEEP_ORIGINAL),
                });
            }
            s.view.dual_first = false;
        }
        For::Frame | For::Pano => {
            if let Some(r) = s.run.as_mut() {
                r.frames.push(p);
                if r.frames.len() >= plan::MAX_FRAMES.min(r.max_frames) {
                    finish_run(win, s);
                }
            } else {
                let _ = std::fs::remove_file(&p);
            }
        }
        For::Page => page_taken(win, s, &p),
        For::Text => text_taken(s, &p),
        For::Answer => {
            s.phone.answer(&path, "");
        }
    }
    show_view(win, s);
}

fn end_burst(win: &CameraWindow, s: &mut Ui) {
    s.bursting = false;
    win.set_status("".into());
    let paths = std::mem::take(&mut s.burst);
    if paths.is_empty() {
        return;
    }
    let prefs = &s.k.prefs;
    let level = cs::level_for(
        Processing::of(&prefs.text(key::PROCESSING)),
        s.view.pending,
        prefs.on(key::NEVER_WAIT),
        false,
    );
    let job = Job::Burst {
        paths,
        stamp: s.stamp().text(),
        level,
        quality: cs::jpeg_quality(prefs.int(key::PHOTO_QUALITY)),
    };
    s.view.pending = s.worker.queue(job);
}

fn page_taken(win: &CameraWindow, s: &mut Ui, p: &std::path::Path) {
    let read = plenty_ui::picture::Read {
        max_side: 2400,
        upright: true,
    };
    let pic = std::fs::read(p)
        .ok()
        .and_then(|b| plenty_ui::picture::decode(&b, &read).ok());
    let _ = std::fs::remove_file(p);
    let Some(pic) = pic else {
        win.set_message(w("cam_scan_nothing").into());
        return;
    };
    if s.pages.len() >= scan::MAX_PAGES {
        win.set_message(w("cam_scan_max_pages").into());
        return;
    }
    let page = match plenty_ui::scan::find_edges(&pic) {
        Some(q) => plenty_ui::scan::straighten(&pic, &q, 0),
        None => pic,
    };
    s.pages.push(plenty_ui::scan::clean(&page, false));
}

fn text_reader(s: &mut Ui) -> Option<Arc<plenty_ocr::TextReader>> {
    if s.ocr.is_none() {
        let (d, r) = s.phone.ocr_models()?;
        s.ocr = plenty_ocr::TextReader::new(d, r).ok().map(Arc::new);
    }
    s.ocr.clone()
}

/// Reads the words in a photo on its own thread; the timer shows the card.
fn text_taken(s: &mut Ui, p: &std::path::Path) {
    let bytes = std::fs::read(p).ok();
    let _ = std::fs::remove_file(p);
    read_words(s, bytes);
}

fn read_words(s: &mut Ui, bytes: Option<Vec<u8>>) {
    let Some(reader) = text_reader(s) else {
        if let Ok(mut r) = s.read_text.lock() {
            *r = Some(None);
        }
        return;
    };
    let out = s.read_text.clone();
    std::thread::spawn(move || {
        let read = plenty_ui::picture::Read {
            max_side: 1600,
            upright: true,
        };
        let text = bytes
            .and_then(|b| plenty_ui::picture::decode(&b, &read).ok())
            .and_then(|pic| {
                reader
                    .read_rgba(
                        &pic.to_rgba(),
                        pic.width,
                        pic.height,
                        plenty_ocr::Layout::Blocks,
                    )
                    .ok()
            })
            .map(|t| scan::join_lines(&t.lines().map(str::to_string).collect::<Vec<_>>()))
            .filter(|t| !t.trim().is_empty());
        if let Ok(mut r) = out.lock() {
            *r = Some(text);
        }
    });
}

fn saved_pdf(win: &CameraWindow, s: &mut Ui) {
    let settings = plenty_ui::scan::Settings {
        max_pages: scan::MAX_PAGES,
        makes: plenty_ui::scan::Makes::Pdf,
        grey: false,
        longest_side: 0,
        read_after: false,
        find_edges: true,
    };
    let base = format!("SCAN_{}", s.stamp().text());
    let made = plenty_ui::scan::finish(&s.pages, &settings, &base);
    let Ok(made) = made else {
        win.set_message(w("cam_cant_save").into());
        return;
    };
    let Some(file) = made.first() else {
        return;
    };
    let name = format!("{base}.pdf");
    let saved = s.phone.shared_path(&name).and_then(|path| {
        std::fs::write(&path, &file.bytes).ok()?;
        Some(path)
    });
    // the PDF goes into Documents/Scans through Android's media store (as the Scanning page says); if the phone
    // won't take it there, the share sheet hands it on so it's never lost
    match saved {
        Some(path) => {
            let kept = s.phone.save_to(
                &path.to_string_lossy(),
                &name,
                "application/pdf",
                "Documents/Scans",
            );
            if kept.is_some() {
                let _ = std::fs::remove_file(&path);
            } else {
                s.phone.share_file(&path, "application/pdf");
            }
            s.pages.clear();
            win.set_message(fill("cam_pdf_saved_body", &[&name]).into());
        }
        None => win.set_message(w("cam_cant_save").into()),
    }
}

/// A frame outside Scan: Camera's own meter (Pro's automatic half and meter reading, the metered Photo modes' live
/// picture), Pro's histogram and focus peaking.
fn metered_frame(win: &CameraWindow, s: &mut Ui, f: &Frame) {
    let now = s.now();
    let Some(light) = meter::light(&f.luma, f.w, f.h) else {
        return;
    };
    s.last_light = Some(light);
    if pro_metered(s) {
        win.set_histogram(ModelRc::new(VecModel::from(meter::histogram(&f.luma, 32))));
        if s.pro.focus.is_some() {
            let up = f.upright();
            if let Some((pw, ph, rgba)) = meter::peaking(&up.luma, up.w, up.h, 360, PEAKING) {
                let buf =
                    slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&rgba, pw, ph);
                win.set_peaking(slint::Image::from_rgba8(buf));
                win.set_peaking_on(true);
            }
        }
        if s.pro.iso.is_some() != s.pro.shutter.is_some() {
            let ev = pro_ev_stops(s);
            if s.meter.read(light, ev, now) {
                apply_pro(s);
            }
        } else {
            s.meter.read(light, 0.0, now);
        }
        show_pro(win, s);
        return;
    }
    if photo_metered(s) && s.run.is_none() {
        if s.meter.used().is_none() || s.meter.read(light, 0.0, now) {
            meter_preview(s);
        }
    } else {
        s.meter.read(light, 0.0, now);
    }
}

/// What a frame from the camera shows (Scan: codes, read live).
fn read_frame(win: &CameraWindow, s: &mut Ui, f: &Frame) {
    if s.view.tab != "scan"
        || s.found.is_some()
        || !s.pages.is_empty()
        || s.view.scan_mode == "documents"
        || s.view.scan_mode == "text"
    {
        return;
    }
    let up = f.upright();
    let Some(code) = plenty_codes::find_luma(&up.luma, up.w, up.h) else {
        return;
    };
    let now = s.now();
    // the same code seen again within two seconds is the same find
    if s.last_code
        .as_ref()
        .is_some_and(|(t, at)| *t == code.text && now - at < 2000)
    {
        return;
    }
    s.last_code = Some((code.text.clone(), now));
    show_code(win, s, &code.text, &code.format);
}

fn show_code(win: &CameraWindow, s: &mut Ui, text: &str, format: &str) {
    let wallet = s.phone.installed("org.plentysoftware.wallet");
    let found = scan::card_for(
        text,
        format,
        s.phone.sdk(),
        wallet,
        s.k.prefs.on(key::SCAN_OPEN_LINKS),
    );
    if let Some(link) = &found.open_now {
        s.phone.open_link(link);
        return;
    }
    s.found = Some(found);
    show_view(win, s);
}

fn do_step(win: &CameraWindow, s: &mut Ui, step: &Step) {
    let ph = s.phone.clone();
    match step {
        Step::Open(l) => {
            ph.open_link(l);
        }
        Step::Copy { text, .. } => {
            ph.copy(text);
            win.set_message(w("cam_copied").into());
        }
        Step::Share(t) | Step::Notes(t) => ph.share_text(t),
        Step::Connect(wf) => {
            let link = format!("WIFI:T:{};S:{};P:{};;", wf.security, wf.name, wf.password);
            if !ph.open_link(&link) {
                win.set_message(w("cam_cant_connect").into());
            }
        }
        Step::AddContact(c) => {
            ph.share_text(&format!("{}\n{}\n{}\n{}", c.name, c.phone, c.email, c.org))
        }
        Step::AddEvent(e) => ph.share_text(&format!("{}\n{}", e.title, e.location)),
        Step::Map(g) => {
            ph.open_link(g);
        }
        Step::Email(a) => {
            ph.open_link(&format!("mailto:{a}"));
        }
        Step::Call(n) => {
            ph.open_link(&format!("tel:{n}"));
        }
        Step::Message(n, m) => {
            ph.open_link(&format!("smsto:{n}?body={m}"));
        }
        Step::Wallet(n, f) => {
            ph.open_link(&format!("plentywallet://add?number={n}&format={f}"));
        }
    }
    s.found = None;
    show_view(win, s);
}

fn tick(win: &CameraWindow, s: &mut Ui) {
    blink(win, s);
    let now = s.now();
    // Android stopped Camera: the camera closes; back in front, it opens again
    let live = LIVE.load(Ordering::SeqCst);
    if live != s.was_live {
        s.was_live = live;
        let mut lock = s.lock();
        if live {
            if !s.view.opened.limited() && !win.get_lock_shown() && lock.locks(now) {
                if s.view.filming.is_some() {
                    s.phone.stop();
                }
                close_camera(win, s);
                open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
            }
        } else if !win.get_lock_shown() && lock.on {
            lock.left(now);
            s.put_lock(&lock);
        }
    }
    if win.get_lock_shown() && s.cam_open && win.get_screen() == 0 {
        close_camera(win, s);
    }
    if !live && s.cam_open {
        if s.view.filming.is_some() {
            s.phone.stop();
        }
        close_camera(win, s);
    } else if live && !s.cam_open && win.get_screen() == 0 && s.allowed {
        open_camera(win, s);
        show_view(win, s);
    }
    if !s.allowed && s.phone.has(CAMERA_PERM) {
        s.allowed = true;
        open_camera(win, s);
        show_view(win, s);
    }
    while let Some(e) = s.phone.event() {
        match e {
            Event::Photo(p) => {
                s.phone.log("PlentyCamTime photo-event");
                photo_taken(win, s, p)
            }
            Event::PhotoFailed => {
                s.expecting.pop_front();
                win.set_message(w("cam_photo_failed").into());
            }
            Event::VideoTime(ms) => {
                if let Some(f) = s.view.filming.as_mut() {
                    f.ms = ms;
                }
                win.set_time_pill(s.view.time_pill().unwrap_or_default().into());
            }
            Event::VideoSaved(uri) => {
                s.view.filming = None;
                video_saved(win, s, uri);
            }
            Event::VideoFailed => {
                s.view.filming = None;
                win.set_message(w("cam_video_failed").into());
                show_view(win, s);
            }
            Event::OpenFailed => {
                win.set_message(w("cam_cant_open").into());
            }
            Event::Opened => {
                s.zoom_range = s.phone.zoom_range();
                if s.caps.portrait == s.caps.night && !s.caps.portrait {
                    let own = s.phone.own_modes();
                    if !own.is_empty() {
                        s.caps = caps_of(&s.facts, &own);
                    }
                }
                // the lens buttons only for zooms this camera really reaches (CAM-01), and the camera, which starts
                // at 1× each time it's bound, goes back to the zoom on screen
                if !s.view.front {
                    set_buttons(s);
                }
                let z = lenses::clamp_zoom(s.view.zoom, s.zoom_range.0, s.zoom_range.1);
                s.view.zoom = z;
                if (z - 1.0).abs() > 0.01 {
                    s.phone.zoom(z);
                }
                s.phone.log(&format!(
                    "PlentyCamZoom range {:.2}..{:.2} buttons {:?} back cameras {} front {}",
                    s.zoom_range.0,
                    s.zoom_range.1,
                    s.buttons,
                    s.facts
                        .cameras
                        .iter()
                        .filter(|c| c.facing == "back")
                        .count(),
                    s.view.front
                ));
                // the exposure starts again: Pro's choices, Camera's own meter, or the camera's own
                s.meter.forget();
                s.last_light = None;
                if s.view.tab == "pro" {
                    apply_pro(s);
                } else if photo_metered(s) {
                    meter_preview(s);
                } else {
                    s.phone.manual(&Manual::default());
                }
                show_view(win, s);
            }
            Event::Raw(path) => {
                // the DNG beside the photo, saved as the camera made it
                let name = names::file_name("IMG", "dng", &s.stamp(), 0);
                s.view.pending = s.worker.queue(Job::File {
                    path: PathBuf::from(path),
                    name,
                    mime: "image/x-adobe-dng".into(),
                });
            }
            Event::VideoNoSound => win.set_message(w("cam_nt_no_sound").into()),
            Event::VideoSoundFailed => win.set_message(w("cam_nt_sound_failed").into()),
            Event::SlowFailed => win.set_message(w("cam_slow_failed").into()),
            Event::VideoMicMissing => win.set_message(w("cam_mic_missing").into()),
            Event::FramesOff | Event::Turned(_) => {}
        }
    }
    // what the worker finished
    for d in s.worker.take() {
        match d {
            Done::Saved(uri, name, mime, size) => {
                let t = Taken {
                    uri: uri.clone(),
                    name,
                    mime,
                    at: now,
                    size,
                };
                s.visit.add(t);
                s.phone.log("PlentyCamTime saved");
            }
            Done::Thumb(t) => {
                s.thumb = t.map(|(tw, th, rgba)| {
                    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                        &rgba, tw, th,
                    );
                    slint::Image::from_rgba8(buf)
                });
                s.phone.log("PlentyCamTime thumb");
            }
            Done::Failed => win.set_message(w("cam_cant_save").into()),
            Done::Pending(n) => s.view.pending = n,
        }
        show_view(win, s);
    }
    // words read
    let read = s.read_text.lock().ok().and_then(|mut r| r.take());
    if let Some(text) = read {
        match text {
            Some(t) => {
                s.found = Some(scan::text_card(
                    &t,
                    s.phone.installed("org.plentysoftware.notes"),
                ));
                show_view(win, s);
            }
            None => win.set_message(w("cam_scan_no_text").into()),
        }
    }
    // pickers' answers
    let picked: Vec<(String, Option<String>)> = s
        .picked
        .lock()
        .map(|mut p| std::mem::take(&mut *p))
        .unwrap_or_default();
    for (what, answer) in picked {
        picked_answer(win, s, &what, answer);
    }
    if s.cam_open {
        // the newest frame: Scan reads codes in it; elsewhere it feeds Camera's own meter
        let newest = s.frame_slot.lock().ok().and_then(|mut f| f.take());
        if let Some(f) = newest {
            if s.view.tab == "scan" {
                read_frame(win, s, &f);
            } else {
                metered_frame(win, s, &f);
            }
        }
        // the timer counting down
        if let (Some(left), Some(at)) = (s.view.countdown, s.countdown_at) {
            if now >= at {
                if left <= 1 {
                    s.view.countdown = None;
                    s.countdown_at = None;
                    win.set_countdown("".into());
                    fire(win, s);
                } else {
                    s.view.countdown = Some(left - 1);
                    s.countdown_at = Some(at + 1000);
                    win.set_countdown((left - 1).to_string().into());
                }
            }
        }
        // a run of pictures: the next frame
        let mut next = false;
        let mut done = false;
        let bearing = s.phone.pointing().map(|p| p.0);
        // the next frame only once the last is in: a long frame takes its time
        let idle = s.expecting.is_empty();
        if let Some(r) = s.run.as_mut() {
            match r.kind {
                "pano" => {
                    let step = plan::pano::step_degrees(s.caps.fov);
                    if let (Some(b), Some(last)) = (bearing, r.last_bearing) {
                        if plan::pano::due(last, b, step) {
                            r.last_bearing = Some(b);
                            next = true;
                        }
                    } else if r.last_bearing.is_none() {
                        r.last_bearing = bearing;
                    }
                    done = now > r.until_ms;
                }
                _ => {
                    if now >= r.until_ms {
                        done = true;
                    } else if now >= r.next_ms && idle {
                        r.next_ms = now + r.gap_ms;
                        next = true;
                    }
                }
            }
        }
        if next {
            let what = if s.run.as_ref().is_some_and(|r| r.kind == "pano") {
                For::Pano
            } else {
                For::Frame
            };
            take(s, what);
        }
        if done && s.expecting.is_empty() {
            finish_run(win, s);
        }
        // the spirit level, and spoken framing help
        if s.view.quick.level {
            if let Some((_, _, roll)) = s.phone.pointing() {
                win.set_level_on(true);
                win.set_level_angle(roll);
            }
        }
        if s.k.prefs.on(key::FRAMING_HELP) && (s.view.tab == "photo" || s.view.tab == "pro") {
            let level = s.view.quick.level && s.phone.pointing().is_some_and(|p| p.2.abs() < 1.0);
            let words = Framing::words(s.phone.faces(), level, false);
            if let Some(say) = s.framing.say(words, now) {
                s.phone.speak(&say);
            }
        }
        // the volume keys and a Bluetooth or headset button
        while let Some(up) = s.phone.volume_key() {
            match s.k.prefs.text(key::VOLUME_KEYS).as_str() {
                "zoom" => {
                    let z = s.view.zoom * if up { 1.25 } else { 0.8 };
                    set_zoom(win, s, z);
                }
                "shutter" => shutter(win, s),
                _ => {}
            }
        }
    }
    if s.zoom_big_until > 0 && now > s.zoom_big_until && s.slide_from.is_none() {
        s.zoom_big_until = 0;
        win.set_zoom_big("".into());
    }
    if s.ring_until > 0 && now > s.ring_until {
        s.ring_until = 0;
        win.set_ring_x(-100.0);
    }
    s.visit.expire(now);
}

fn video_saved(win: &CameraWindow, s: &mut Ui, uri: String) {
    let tree = s.k.prefs.text(key::SAVE_FOLDER);
    let name = names::file_name("VID", "mp4", &s.stamp(), 0);
    // with a chosen folder the shell filmed into a file: now it goes into that folder
    let address = if uri.starts_with("file:") || uri.starts_with('/') {
        let path = uri.trim_start_matches("file://").to_string();
        let a = s.phone.save(&path, &name, "video/mp4", &tree);
        let _ = std::fs::remove_file(&path);
        a
    } else {
        Some(uri)
    };
    match address {
        Some(a) => {
            if s.view.opened == Opened::AskedVideo {
                s.phone.answer("", &a);
            }
            s.visit.add(Taken {
                uri: a,
                name,
                mime: "video/mp4".into(),
                at: s.now(),
                size: (0, 0),
            });
        }
        None => win.set_message(w("cam_video_failed").into()),
    }
    show_view(win, s);
}

/// The thumbnail: a small copy of the newest picture.
fn thumbnail(s: &Ui, uri: &str) -> Option<slint::Image> {
    let tmp = s.cache_file("thumb")?;
    s.phone.copy_out(uri, &tmp.to_string_lossy())?;
    let bytes = std::fs::read(&tmp).ok();
    let _ = std::fs::remove_file(&tmp);
    let read = plenty_ui::picture::Read {
        max_side: 160,
        upright: true,
    };
    let pic = plenty_ui::picture::decode(&bytes?, &read).ok()?;
    let rgba = pic.to_rgba();
    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
        &rgba, pic.width, pic.height,
    );
    Some(slint::Image::from_rgba8(buf))
}

fn picked_answer(win: &CameraWindow, s: &mut Ui, what: &str, answer: Option<String>) {
    let Some(a) = answer else {
        return;
    };
    match what {
        "from_photo" => {
            let Some(bytes) = s.phone.read(&a) else {
                win.set_message(w("cam_scan_nothing").into());
                return;
            };
            let read = plenty_ui::picture::Read {
                max_side: 2000,
                upright: true,
            };
            let Ok(pic) = plenty_ui::picture::decode(&bytes, &read) else {
                win.set_message(w("cam_scan_nothing").into());
                return;
            };
            let codes =
                plenty_codes::find_argb(&pic.pixels, pic.width as usize, pic.height as usize);
            match codes.first() {
                Some(c) => {
                    let (t, f) = (c.text.clone(), c.format.clone());
                    show_code(win, s, &t, &f);
                }
                None if s.view.scan_mode == "codes" => {
                    win.set_message(w("cam_scan_no_code").into())
                }
                None => read_words(s, Some(bytes)),
            }
        }
        "export" => {
            let bytes = camera::data::export(&s.k.prefs);
            if !s.phone.write(&a, &bytes) {
                win.set_message(w("cam_cant_save").into());
            }
        }
        "import" => {
            let bytes = s.phone.read(&a).unwrap_or_default();
            match camera::data::import(&mut s.k.prefs, &bytes) {
                Ok(n) => {
                    s.keep();
                    apply_look(win, s);
                    win.set_message(fill("cam_imported_settings", &[&n.to_string()]).into());
                }
                Err(_) => win.set_message(w("cam_import_not_camera").into()),
            }
            show_settings(win, s);
        }
        "move_save" => {
            let ok = camera_logic::transfer::export(&s.k.prefs, s.now())
                .is_some_and(|bytes| s.phone.write(&a, &bytes));
            if !ok {
                win.set_message(plenty_ui::words::word("plenty_move_failed").into());
            }
        }
        "move_in" => {
            let bytes = s.phone.read(&a).unwrap_or_default();
            match camera_logic::transfer::import(&mut s.k.prefs, &bytes) {
                Some(n) => {
                    s.keep();
                    apply_look(win, s);
                    win.set_message(fill("cam_imported_settings", &[&n.to_string()]).into());
                }
                None => win.set_message(w("cam_import_not_camera").into()),
            }
            show_settings(win, s);
        }
        "folder" => {
            s.k.prefs.set_text(key::SAVE_FOLDER, &a);
            s.keep();
            show_settings(win, s);
        }
        _ => {}
    }
}

fn pick(s: &Ui, what: Pick, tag: &str) {
    let out = s.picked.clone();
    let tag = tag.to_string();
    s.phone.pick(
        what,
        Box::new(move |answer| {
            if let Ok(mut p) = out.lock() {
                p.push((tag, answer));
            }
        }),
    );
}

// ============================================================================ Quick settings

fn quick(s: &Ui) -> Quick {
    s.view
        .quick_panel(&s.k.prefs, s.law, s.palm_model(), s.heavy_model())
}

fn show_quick(win: &CameraWindow, s: &Ui) {
    let q = quick(s);
    let rows: Vec<QuickRowData> = q
        .rows
        .iter()
        .map(|r| match r {
            QuickRow::Chips { label, options, .. } => QuickRowData {
                kind: 0,
                label: label.into(),
                line: "".into(),
                chips: strings(options.iter().map(|(_, w)| w.clone()).collect()),
                chosen: r.chosen_index().map_or(-1, |i| i as i32),
                on: false,
                locked: false,
            },
            QuickRow::Switch {
                label,
                line,
                on,
                locked,
                ..
            } => QuickRowData {
                kind: 1,
                label: label.into(),
                line: line.into(),
                chips: ModelRc::default(),
                chosen: -1,
                on: *on,
                locked: *locked,
            },
        })
        .collect();
    win.set_quick_title(q.title.into());
    win.set_quick_rows(ModelRc::new(VecModel::from(rows)));
    win.set_quick_link(q.link.unwrap_or_default().into());
}

// ============================================================================ Just taken

fn show_taken(win: &CameraWindow, s: &mut Ui) {
    let n = s.visit.list.len();
    if n == 0 {
        win.set_screen(0);
        return;
    }
    s.shown = s.shown.min(n - 1);
    let Some(t) = s.visit.list.get(s.shown).cloned() else {
        return;
    };
    let (place, total) = s.visit.place(s.shown);
    win.set_jt_title(
        if s.visit.locked {
            fill("cam_n_of", &[&place.to_string(), &total.to_string()])
        } else {
            w("cam_nt_just_taken")
        }
        .into(),
    );
    let video = t.mime.starts_with("video/");
    win.set_jt_video(video);
    let pic = if video { None } else { big_picture(s, &t.uri) };
    win.set_jt_picture(pic.unwrap_or_default());
    let st = Stamp::from_ms(t.at + s.phone.offset_ms(t.at));
    let kind = if video {
        "MP4".to_string()
    } else {
        t.name
            .rsplit('.')
            .next()
            .unwrap_or("jpg")
            .to_uppercase()
            .replace("JPG", "JPEG")
    };
    let mut line = format!("{:02}:{:02} · ", st.hour, st.minute);
    if t.size.0 > 0 {
        line.push_str(&camera::visit::megapixels(t.size));
        line.push_str(" · ");
    }
    line.push_str(&kind);
    line.push_str(" · ");
    line.push_str(&fill(
        "cam_nt_from_visit",
        &[&place.to_string(), &total.to_string()],
    ));
    win.set_jt_line(line.into());
    let send: Vec<String> = [
        ("org.plentysoftware.plants", "cam_app_plants"),
        ("org.plentysoftware.notes", "cam_app_notes"),
        ("org.plentysoftware.warranty", "cam_app_warranty"),
        ("org.plentysoftware.recipes", "cam_app_recipes"),
    ]
    .iter()
    .filter(|(p, _)| s.phone.installed(p))
    .map(|(_, k)| w(k))
    .collect();
    win.set_jt_send(strings(send));
    win.set_screen(4);
}

fn big_picture(s: &Ui, uri: &str) -> Option<slint::Image> {
    let tmp = s.cache_file("big")?;
    s.phone.copy_out(uri, &tmp.to_string_lossy())?;
    let bytes = std::fs::read(&tmp).ok();
    let _ = std::fs::remove_file(&tmp);
    let read = plenty_ui::picture::Read {
        max_side: 1600,
        upright: true,
    };
    let pic = plenty_ui::picture::decode(&bytes?, &read).ok()?;
    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
        &pic.to_rgba(),
        pic.width,
        pic.height,
    );
    Some(slint::Image::from_rgba8(buf))
}

/// A copy to share: the place removed when that's on (Send to always removes it). Share privately and plain file
/// names are applied by Plenty Core's share as it goes out (privacy_round).
fn share_copy(s: &Ui, t: &Taken, always_clear: bool) -> Option<PathBuf> {
    let path = s.phone.shared_path(&t.name)?;
    s.phone.copy_out(&t.uri, &path.to_string_lossy())?;
    if always_clear || s.k.prefs.on(key::REMOVE_LOCATION) {
        let b = std::fs::read(&path).ok()?;
        std::fs::write(&path, camera::exif::without_place(&b)).ok()?;
    }
    Some(path)
}

/// Delete from Just taken: straight to the bin with Undo (handover §4 #7).
fn delete_shown(win: &CameraWindow, s: &mut Ui) {
    let Some(t) = s.visit.list.get(s.shown).cloned() else {
        return;
    };
    let Some(files) = s.files.clone() else {
        return;
    };
    let dir = files.join(camera::data::BIN_DIR);
    let _ = std::fs::create_dir_all(&dir);
    let id = uuid_like(s.now());
    let path = dir.join(&id);
    let size = s.phone.copy_out(&t.uri, &path.to_string_lossy());
    let ok =
        size.is_some_and(|n| n > 0 && n <= camera::data::BIN_MAX_BYTES) && s.phone.delete(&t.uri);
    if !ok {
        let _ = std::fs::remove_file(&path);
        win.set_message(w("cam_cant_delete").into());
        return;
    }
    let data = camera::data::BinPhoto {
        file: id.clone(),
        name: t.name.clone(),
        mime: t.mime.clone(),
    }
    .to_data();
    let mb = size.unwrap_or(0) as f64 / 1_000_000.0;
    let entry = BinEntry {
        id: id.clone(),
        kind: camera::data::BIN_KIND.into(),
        title: t.name.clone(),
        detail: fill("cam_bin_detail", &[&format!("{mb:.1} MB")]),
        at: s.now(),
        data,
    };
    s.k.bin.push(entry.clone());
    let first = !s.k.bin_told;
    s.k.bin_told = true;
    s.keep();
    if let Some((at, taken)) = s.visit.remove(&t.uri) {
        s.undo = Some(Undo::Deleted { at, taken, entry });
    }
    s.thumb = s.visit.last().and_then(|l| thumbnail(s, &l.uri.clone()));
    win.set_message(
        if first {
            w("cam_nt_bin_once")
        } else {
            w("cam_nt_moved_undo")
        }
        .into(),
    );
    win.set_message_undo(true);
    show_taken(win, s);
}

/// A bin photo goes back into the camera folder, the same bytes.
fn restore(s: &mut Ui, entry: &BinEntry) -> Option<String> {
    let p = camera::data::BinPhoto::from_data(&entry.data)?;
    let path = s.files.as_ref()?.join(camera::data::BIN_DIR).join(&p.file);
    let tree = s.k.prefs.text(key::SAVE_FOLDER);
    let uri = s
        .phone
        .save(&path.to_string_lossy(), &p.name, &p.mime, &tree)?;
    let _ = std::fs::remove_file(&path);
    s.k.bin.retain(|e| e.id != entry.id);
    s.keep();
    Some(uri)
}

fn uuid_like(now: i64) -> String {
    let n = now as u64 ^ 0x9E37_79B9_7F4A_7C15;
    let h = |x: u64| format!("{:016x}", x.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    let (a, b) = (h(n), h(n.rotate_left(17)));
    let part = |t: &str, x: usize, y: usize| t.get(x..y).unwrap_or("0").to_string();
    format!(
        "{}-{}-4{}-a{}-{}",
        part(&a, 0, 8),
        part(&a, 8, 12),
        part(&a, 13, 16),
        part(&b, 0, 3),
        part(&b, 4, 16)
    )
}

// ============================================================================ Settings

fn ctx(s: &Ui) -> Ctx {
    let st = s.stamp();
    Ctx {
        app: pages::app(),
        bar: BAR,
        accent: ACCENT,
        phone_country: s.phone.countries().first().cloned().unwrap_or_default(),
        phone_first_day: None,
        today: (st.year, st.month, st.day),
        licence: "GPL-3.0-or-later".into(),
        credits: pages::credits(),
        internet: false,
        your_data: Vec::new(),
        lock: {
            let l = s.lock();
            (l.on, l.after_ms)
        },
        online: Vec::new(),
        // the privacy round's pieces Camera turns on (Plenty Core's docs/PRIVACY-ROUND.md): Share privately and plain
        // file names for the photos it shares, and Is this app genuine? in About. Camera never goes online (no internet
        // permission), so no offline mode, proxy or What this app sent.
        privacy: plenty_shell::privacy_round::privacy(
            privacy_pieces(),
            s.phone.genuine(),
            s.now(),
            0,
        ),
    }
}

/// The privacy round's pieces Camera turns on (Plenty Core's docs/PRIVACY-ROUND.md): Share privately and plain file
/// names for the photos it shares. Camera never goes online (no internet permission): no offline mode, proxy or What
/// this app sent.
fn privacy_pieces() -> plenty_ui::privacy::Pieces {
    plenty_ui::privacy::Pieces {
        share_privately: true,
        plain_names: true,
        ..Default::default()
    }
}

fn allowed(s: &Ui) -> Allowed {
    let p = &s.phone;
    Allowed {
        camera: p.has(CAMERA_PERM),
        microphone: p.has("android.permission.RECORD_AUDIO"),
        location: p.has("android.permission.ACCESS_COARSE_LOCATION"),
        nearby: p.has("android.permission.BLUETOOTH_CONNECT"),
        storage: p.has("android.permission.WRITE_EXTERNAL_STORAGE"),
        sdk: p.sdk(),
    }
}

fn current_page(s: &Ui) -> Page {
    let sh = s.shared();
    let cx = ctx(s);
    let mics = s.phone.mics();
    let n = Needs {
        prefs: &s.k.prefs,
        caps: &s.caps,
        allowed: allowed(s),
        usb_mic: mics.iter().any(|m| m == "usb"),
        bt_mic: mics.iter().any(|m| m == "bluetooth"),
        heavy_model: false,
    };
    let prefs = s.k.prefs.clone();
    let hide = sh.hide_screens;
    let lock = s.lock();
    let own = move |id: &str| -> Option<Page> {
        if id == ids::PRIVACY {
            return Some(pages::privacy(&prefs, lock.on, lock.after_ms, hide));
        }
        pages::page(&n, id)
    };
    s.nav.page(&sh, &cx, &own)
}

fn show_settings(win: &CameraWindow, s: &Ui) {
    let p = current_page(s);
    let sh = s.shared();
    let cx = ctx(s);
    let mics = s.phone.mics();
    let n = Needs {
        prefs: &s.k.prefs,
        caps: &s.caps,
        allowed: allowed(s),
        usb_mic: mics.iter().any(|m| m == "usb"),
        bt_mic: mics.iter().any(|m| m == "bluetooth"),
        heavy_model: false,
    };
    let own = |id: &str| pages::page(&n, id);
    let (img, has, is_app) = settings_header_icon(&s.nav.header_icon(&sh, &cx, &own), APP_LOGO);
    win.set_settings_title(
        if s.nav.depth() == 0 {
            w("cam_settings")
        } else {
            p.title.clone()
        }
        .into(),
    );
    win.set_settings_header(
        if s.nav.depth() == 0 {
            w("app_home_name")
        } else {
            p.title.clone()
        }
        .into(),
    );
    win.set_settings_line(p.description.clone().into());
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&p));
}

fn open_settings(win: &CameraWindow, s: &mut Ui) {
    if s.view.opened.limited() {
        return;
    }
    close_camera(win, s);
    s.nav = Nav::default();
    show_settings(win, s);
    win.set_screen(1);
}

fn set_value(win: &CameraWindow, s: &mut Ui, k: &str, v: &Value) {
    if k == "unlock_timeout_duration_ms" {
        if let Value::Int(ms) = v {
            let mut l = s.lock();
            l.after_ms = (*ms).max(0);
            s.put_lock(&l);
        }
        show_settings(win, s);
        return;
    }
    let mut sh = s.shared();
    if sh.set(k, v) {
        // only that key is written, with the kind Android keeps it as
        if let Some(j) = sh.to_prefs().get(k) {
            let setting = match j {
                serde_json::Value::Bool(b) => Some(plenty_backup::settings::Setting::Bool(*b)),
                serde_json::Value::Number(n) => n
                    .as_i64()
                    .and_then(|i| i32::try_from(i).ok())
                    .map(plenty_backup::settings::Setting::Int),
                serde_json::Value::String(t) => {
                    Some(plenty_backup::settings::Setting::Text(t.clone()))
                }
                _ => None,
            };
            if let Some(x) = setting {
                s.k.prefs.map.insert(k.to_string(), x);
            }
        }
        if k == "plenty_secure_screen" {
            s.phone.secure(sh.hide_screens);
        }
        if k.starts_with("plenty_share") || k == "plenty_plain_names" {
            let _ = plenty_shell::privacy_round::apply(&sh);
        }
        apply_look(win, s);
    } else if !pages::set(&mut s.k.prefs, k, v) {
        return;
    }
    if k == key::LOCATION && matches!(v, Value::Bool(true)) {
        s.phone.ask(&[
            "android.permission.ACCESS_COARSE_LOCATION",
            "android.permission.ACCESS_FINE_LOCATION",
        ]);
        s.view.quick.location = true;
    }
    s.keep();
    show_settings(win, s);
}

fn settings_action(win: &CameraWindow, s: &mut Ui, id: &str) {
    match id {
        "bin" => {
            show_bin(win, s);
            win.set_screen(5);
            return;
        }
        "choose_folder" => {
            pick(s, Pick::Folder, "folder");
            return;
        }
        "usual_folder" => {
            s.k.prefs.set_text(key::SAVE_FOLDER, "");
            s.keep();
            show_settings(win, s);
            return;
        }
        "why_missing" => {
            win.set_message(w("cam_why_missing_info").into());
            return;
        }
        "add_tile" => {
            win.set_message(w("cam_nt_shortcuts_note").into());
            return;
        }
        "choose_export" => {
            let st = s.stamp();
            pick(
                s,
                Pick::Create(
                    "application/json".into(),
                    camera::data::export_name(st.year, st.month, st.day, st.hour, st.minute),
                ),
                "export",
            );
            return;
        }
        "choose_import" => {
            pick(s, Pick::Open("application/json".into()), "import");
            return;
        }
        // What's stored (Plenty Core 0.32.0): the family's dialog, with Camera's own lines
        "whats_stored" => {
            let own = vec![format!(
                "{}: {}",
                plenty_ui::words::word("plenty_bin"),
                s.k.bin.len()
            )];
            let (title, body) = plenty_ui::transfer::whats_stored(s.files.as_deref(), &own);
            s.confirming = Some("ok".into());
            win.set_confirm_title(title.into());
            win.set_confirm_body(body.into());
            win.set_confirm_button(plenty_ui::words::word("ok").into());
            win.set_confirm_danger(false);
            win.set_dialog(5);
            return;
        }
        // What's stored's OK: nothing more to do
        "ok" => return,
        "app_lock" => {
            let lock = s.lock();
            let purpose = if lock.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            open_lock(win, purpose, &lock);
            return;
        }
        // Transfer between devices: Camera's settings in the family's file, out to a file or the share sheet, in
        // from a file (Camera can't use the Wi-Fi, so no phone nearby)
        "move_save" => {
            let st = s.stamp();
            let day = format!("{:04}-{:02}-{:02}", st.year, st.month, st.day);
            pick(
                s,
                Pick::Create(
                    "application/octet-stream".into(),
                    camera_logic::transfer::file_name(&day),
                ),
                "move_save",
            );
            return;
        }
        "move_share" => {
            let st = s.stamp();
            let day = format!("{:04}-{:02}-{:02}", st.year, st.month, st.day);
            let name = camera_logic::transfer::file_name(&day);
            let made = camera_logic::transfer::export(&s.k.prefs, s.now()).and_then(|bytes| {
                let path = s.phone.shared_path(&name)?;
                std::fs::write(&path, bytes).ok()?;
                Some(path)
            });
            match made {
                Some(path) => s.phone.share_file(&path, "application/octet-stream"),
                None => win.set_message(plenty_ui::words::word("plenty_move_failed").into()),
            }
            return;
        }
        "move_from_file" => {
            pick(s, Pick::Open("*/*".into()), "move_in");
            return;
        }
        "camera" => s.phone.ask(&[CAMERA_PERM]),
        "microphone" => s.phone.ask(&["android.permission.RECORD_AUDIO"]),
        "location" => s.phone.ask(&[
            "android.permission.ACCESS_COARSE_LOCATION",
            "android.permission.ACCESS_FINE_LOCATION",
        ]),
        "nearby" => s.phone.ask(&["android.permission.BLUETOOTH_CONNECT"]),
        "storage" => s.phone.ask(&["android.permission.WRITE_EXTERNAL_STORAGE"]),
        _ => {}
    }
    let app = pages::app();
    match plenty_ui::actions::action(id, &app, &s.phone.sdk().to_string()) {
        Some(plenty_ui::actions::Do::Open(link)) => {
            s.phone.open_link(&link);
        }
        Some(plenty_ui::actions::Do::Copy(t)) => {
            s.phone.copy(&t);
            win.set_message(w("cam_copied").into());
        }
        Some(plenty_ui::actions::Do::System(sys)) => s.phone.open_system(match sys {
            plenty_ui::actions::System::Accessibility => "accessibility",
            plenty_ui::actions::System::Notifications => "notifications",
            plenty_ui::actions::System::AppDetails => "app",
        }),
        // Help and Send feedback, the app's own pages (Plenty Core 0.33.0)
        Some(plenty_ui::actions::Do::Help) => crate::help::open_help(win),
        Some(plenty_ui::actions::Do::Feedback) => {
            crate::help::open_feedback(win, &app, &s.phone.sdk().to_string())
        }
        Some(plenty_ui::actions::Do::Confirm {
            title,
            body,
            button,
            danger,
            then,
        }) => {
            s.confirming = Some(then);
            win.set_confirm_title(title.into());
            win.set_confirm_body(body.into());
            win.set_confirm_button(button.into());
            win.set_confirm_danger(danger);
            win.set_dialog(5);
        }
        Some(plenty_ui::actions::Do::ResetSettings) => {
            s.k.prefs.reset_camera();
            s.keep();
            apply_look(win, s);
            show_settings(win, s);
        }
        None => {}
    }
}

fn show_bin(win: &CameraWindow, s: &Ui) {
    let items: Vec<BinItem> =
        s.k.bin_photos()
            .iter()
            .map(|(e, _)| BinItem {
                title: e.title.clone().into(),
                line: e.detail.clone().into(),
            })
            .collect();
    win.set_bin_items(ModelRc::new(VecModel::from(items)));
    let bw = plenty_ui::bin::words();
    win.set_bin_title(bw.title.into());
    win.set_bin_explain(bw.explain.into());
    win.set_bin_nothing(bw.nothing.into());
    win.set_bin_empty_label(bw.empty.into());
    win.set_bin_restore(bw.restore.into());
    win.set_bin_use_label(bw.use_label.into());
    win.set_bin_use_info(bw.use_info.into());
    win.set_bin_export_label(bw.export.into());
    win.set_bin_use(s.shared().use_bin);
}

// ============================================================================ wiring

macro_rules! on {
    ($win:ident, $st:ident, $name:ident, |$w:ident, $s:ident $(, $a:ident : $t:ty)*| $body:block) => {{
        let weak = $win.as_weak();
        let st = $st.clone();
        $win.$name(move |$($a: $t),*| {
            let Some($w) = weak.upgrade() else { return };
            let Ok(mut guard) = st.try_borrow_mut() else { return };
            let $s: &mut Ui = &mut guard;
            $body
        });
    }};
}

fn wire(win: &CameraWindow, st: &Rc<RefCell<Ui>>) {
    // App lock: the lock screen's answers (kept in the shared Prefs), and Settings shown again when they change
    {
        let st_get = st.clone();
        let st_put = st.clone();
        let w2 = win.as_weak();
        let phone = st.borrow().phone.clone();
        wire_lock(
            win,
            move || st_get.try_borrow().map(|s| s.lock()).unwrap_or_default(),
            move |lock, outcome| {
                let Ok(mut s) = st_put.try_borrow_mut() else {
                    return;
                };
                s.put_lock(&lock);
                if let Some(win) = w2.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == 1 {
                        show_settings(&win, &s);
                    }
                }
            },
            move |then| phone.ask_fingerprint(Box::new(move |a| then(a == 1))),
        );
    }
    on!(win, st, on_room_changed, |win, s| {
        if win.get_screen() == 0 {
            place_picture(&win, s);
            if s.cam_open {
                let (x, y, wd, h) = physical(&win);
                s.phone.cam_place(x, y, wd, h);
            }
        }
    });
    on!(win, st, on_screen_changed, |win, s, screen: i32| {
        if screen == 0 {
            open_camera(&win, s);
            show_view(&win, s);
        } else {
            close_camera(&win, s);
        }
    });
    on!(win, st, on_allow_pressed, |_win, s| {
        s.phone.ask(&[CAMERA_PERM]);
    });
    on!(win, st, on_icon_tapped, |win, s, id: SharedString| {
        match id.as_str() {
            "flash" => {
                let was = s.view.shell_flash() == "torch";
                s.view.cycle_flash(s.caps.torch());
                let now = s.view.shell_flash() == "torch";
                if was != now {
                    s.phone.torch(now);
                }
                // straight to the camera, so the next photo doesn't wait for it (0.35 s measured)
                if !s.view.is_video() {
                    s.phone.flash(&s.view.shell_flash());
                }
            }
            "timer" => s.view.cycle_timer(s.palm_model()),
            "more" => {
                show_quick(&win, s);
                win.set_quick_open(true);
            }
            "settings" => {
                open_settings(&win, s);
                return;
            }
            _ => {}
        }
        s.keep();
        show_view(&win, s);
    });
    on!(win, st, on_tab_chosen, |win, s, i: i32| {
        let tabs = s.tabs();
        let Some(t) = tabs.get(i.max(0) as usize) else {
            return;
        };
        if s.view.filming.is_some() || s.run.is_some() {
            return;
        }
        let changed = s.view.tab != *t;
        if changed {
            s.view.set_tab(t);
        }
        s.found = None;
        if changed {
            // the camera is bound again in place: the picture and its view stay (measured: closing it first left
            // the screen black and reopened the camera, about 150 ms more a tab)
            open_camera(&win, s);
        }
        s.keep();
        show_view(&win, s);
    });
    on!(win, st, on_mode_chosen, |win, s, i: i32| {
        let modes = s.view.modes(&s.k.prefs, &s.caps);
        let Some(m) = modes.get(i.max(0) as usize) else {
            return;
        };
        if s.view.filming.is_some() || s.run.is_some() {
            return;
        }
        let was = s.view.mode().to_string();
        s.view.choose_mode(m);
        s.found = None;
        s.dual_first = None;
        // the phone maker's modes, slow motion and time-lapse each need the camera opened their own way
        // Long exposure, Astro and Night bring frames for Camera's own meter
        let reopen = matches!(
            was.as_str(),
            "night" | "portrait" | "slow" | "lapse" | "long" | "astro"
        ) || matches!(
            *m,
            "night" | "portrait" | "slow" | "lapse" | "long" | "astro"
        ) || s.view.tab == "pro";
        if reopen {
            // bound again in place, as a tab change
            open_camera(&win, s);
        } else {
            s.phone
                .sense(s.view.quick.level || s.view.photo_mode == "panorama");
        }
        s.keep();
        show_view(&win, s);
    });
    // a finger sliding left or right across the picture zooms, smooth and gentle (Declan, 19 Dec; CAM-06). Swipes no
    // longer change mode (the mode strip does) or open Quick settings (the ⋮ button does). "No swiping" turns it off.
    on!(win, st, on_picture_slide_start, |_win, s| {
        s.slide_from = if s.shared().choices.no_swiping || s.found.is_some() {
            None
        } else {
            Some(s.view.zoom)
        };
    });
    on!(win, st, on_picture_slid, |win, s, dx: f32| {
        let Some(from) = s.slide_from else {
            return;
        };
        let z = lenses::drag_zoom(
            from,
            dx,
            win.get_pic_w().max(1.0),
            s.zoom_range.0,
            s.zoom_range.1,
        );
        win.set_zoom_big(format!("{z:.1}×").into());
        s.zoom_big_until = s.now() + 800;
        set_zoom(&win, s, z);
    });
    on!(win, st, on_picture_slide_end, |_win, s| {
        s.slide_from = None;
        s.zoom_big_until = s.now() + 800;
    });
    on!(win, st, on_lens_chosen, |win, s, i: i32| {
        if let Some(z) = s.buttons.get(i.max(0) as usize).copied() {
            set_zoom(&win, s, z);
        }
    });
    on!(win, st, on_lens_slid, |win, s, i: i32, dx: f32| {
        let start = s.buttons.get(i.max(0) as usize).copied().unwrap_or(1.0);
        let z = lenses::drag_zoom(start, dx, 240.0, s.zoom_range.0, s.zoom_range.1);
        win.set_zoom_big(format!("{z:.1}×").into());
        s.zoom_big_until = s.now() + 800;
        set_zoom(&win, s, z);
    });
    on!(win, st, on_chip_tapped, |win, s| {
        if let Some(c) = s.view.next_chip() {
            win.set_message(c.into());
        }
        // time-lapse's gap between pictures is set as the camera opens
        if s.view.tab == "video" && s.view.video_mode == "lapse" && s.view.filming.is_none() {
            close_camera(&win, s);
            open_camera(&win, s);
        }
        show_view(&win, s);
    });
    on!(win, st, on_picture_tapped, |win, s, x: f32, y: f32| {
        win.set_zoom_big("".into());
        if s.found.is_some() {
            return;
        }
        let (pw, ph) = (win.get_pic_w().max(1.0), win.get_pic_h().max(1.0));
        s.phone.focus(x / pw, y / ph);
        win.set_ring_x(win.get_pic_x() + x);
        win.set_ring_y(win.get_pic_y() + y);
        s.ring_until = s.now() + 1200;
        // a tap to focus hands Pro's focus back to Auto for that spot
        if s.view.tab == "pro" && s.pro.focus.is_some() {
            s.pro.focus = None;
            apply_pro(s);
            show_pro(&win, s);
        }
    });
    on!(win, st, on_picture_double_tapped, |win, s| {
        if s.k.prefs.on(key::DOUBLE_TAP_FLIP) && s.caps.both_sides() && s.view.filming.is_none() {
            s.view.front = !s.view.front;
            s.view.zoom = 1.0;
            close_camera(&win, s);
            open_camera(&win, s);
            show_view(&win, s);
        }
    });
    on!(win, st, on_shutter_pressed, |win, s| {
        shutter(&win, s);
        blink(&win, s);
        show_view(&win, s);
    });
    on!(win, st, on_shutter_held, |win, s| {
        if s.k.prefs.on(key::HOLD_BURST)
            && s.view.tab == "photo"
            && s.view.photo_mode == "photo"
            && !s.view.is_video()
        {
            s.bursting = true;
            s.burst.clear();
            take(s, For::Burst);
            blink(&win, s);
            win.set_status(fill("cam_burst_count", &["1"]).into());
        } else {
            shutter(&win, s);
        }
    });
    on!(win, st, on_shutter_let_go, |_win, s| {
        s.bursting = false;
    });
    on!(win, st, on_thumb_tapped, |win, s| {
        if s.visit.list.is_empty() {
            if !s.view.opened.limited()
                && !s.phone.open_link("content://media/external/images/media")
            {
                win.set_message(w_no_gallery().into());
            }
            return;
        }
        s.shown = s.visit.list.len() - 1;
        show_taken(&win, s);
    });
    on!(win, st, on_right_pressed, |win, s| {
        if s.view.tab == "scan" {
            s.view.torch = !s.view.torch;
            s.phone.torch(s.view.torch);
        } else if let Some(f) = s.view.filming.as_mut() {
            f.paused = !f.paused;
            if f.paused {
                s.phone.pause()
            } else {
                s.phone.resume()
            }
        } else if s.caps.both_sides() {
            s.view.front = !s.view.front;
            s.view.zoom = 1.0;
            s.dual_first.take();
            close_camera(&win, s);
            open_camera(&win, s);
        }
        show_view(&win, s);
    });
    on!(win, st, on_from_photo, |_win, s| {
        // Android's photo picker, never the file picker (whose Recents shows people's own file names)
        pick(s, Pick::Image, "from_photo");
    });
    on!(win, st, on_card_pressed, |win, s, i: i32| {
        if let Some(f) = s.found.clone() {
            if let Some(step) = f.step(i.max(0) as usize) {
                do_step(&win, s, step);
            }
            return;
        }
        // the pages card: Save PDF · Add a page · Start again (red, with Undo)
        match i {
            0 => saved_pdf(&win, s),
            1 => {}
            _ => {
                s.undo = Some(Undo::Pages(std::mem::take(&mut s.pages)));
                win.set_message(w_pages_cleared().into());
                win.set_message_undo(true);
            }
        }
        show_view(&win, s);
    });
    on!(win, st, on_card_closed, |win, s| {
        s.found = None;
        show_view(&win, s);
    });
    on!(win, st, on_dual_again_pressed, |win, s| {
        if let Some(p) = s.dual_first.take() {
            let _ = std::fs::remove_file(p);
        }
        s.view.dual_first = false;
        show_view(&win, s);
    });
    on!(win, st, on_pro_tab_chosen, |win, s, i: i32| {
        s.pro.tab = i.clamp(0, 4) as usize;
        show_pro(&win, s);
    });
    on!(win, st, on_pro_moved, |win, s, v: f32| {
        let i = v.round().max(0.0) as usize;
        match s.pro.tab {
            0 => {
                let (lo, _, _) = s.phone.exposure_range();
                s.pro.ev = lo + i as i32;
            }
            1 => s.pro.iso = Some(i),
            2 => s.pro.shutter = Some(i),
            3 => s.pro.focus = Some(i as i32),
            _ => s.pro.wb = i,
        }
        apply_pro(s);
        show_pro(&win, s);
    });
    on!(win, st, on_pro_auto_pressed, |win, s| {
        match s.pro.tab {
            0 => s.pro.ev = 0,
            1 => s.pro.iso = None,
            2 => s.pro.shutter = None,
            3 => s.pro.focus = None,
            _ => s.pro.wb = 0,
        }
        apply_pro(s);
        show_pro(&win, s);
    });
    on!(win, st, on_quick_chip, |win, s, r: i32, c: i32| {
        if let Some((k, v)) = quick(s).tap_chip(r.max(0) as usize, c.max(0) as usize) {
            let reopen = k == key::SHAPE;
            let mut prefs = std::mem::take(&mut s.k.prefs);
            s.view.quick_set(&mut prefs, &k, Some(&v), None);
            s.k.prefs = prefs;
            s.keep();
            if reopen {
                place_picture(&win, s);
                let (x, y, wd, h) = physical(&win);
                s.phone.cam_place(x, y, wd, h);
            }
        }
        show_quick(&win, s);
        show_view(&win, s);
    });
    on!(win, st, on_quick_switched, |win, s, r: i32| {
        if let Some((k, on)) = quick(s).tap_switch(r.max(0) as usize) {
            let mut prefs = std::mem::take(&mut s.k.prefs);
            s.view.quick_set(&mut prefs, &k, None, Some(on));
            s.k.prefs = prefs;
            if k == key::LOCATION && on {
                s.phone.ask(&[
                    "android.permission.ACCESS_COARSE_LOCATION",
                    "android.permission.ACCESS_FINE_LOCATION",
                ]);
            }
            if k == key::LEVEL {
                s.phone.sense(on);
            }
            s.keep();
        }
        show_quick(&win, s);
        show_view(&win, s);
    });
    on!(win, st, on_quick_link_tapped, |win, s| {
        open_settings(&win, s);
    });
    on!(win, st, on_quick_closed, |win, s| {
        show_view(&win, s);
    });
    on!(win, st, on_undo, |win, s| {
        match s.undo.take() {
            Some(Undo::Deleted { at, taken, entry }) => {
                if let Some(uri) = restore(s, &entry) {
                    s.visit.put_back(
                        at,
                        Taken {
                            uri: uri.clone(),
                            ..taken
                        },
                    );
                    s.thumb = thumbnail(s, &uri);
                }
            }
            Some(Undo::Pages(p)) => s.pages = p,
            None => {}
        }
        win.set_message_undo(false);
        if win.get_screen() == 4 {
            show_taken(&win, s);
        } else {
            show_view(&win, s);
        }
    });
    // Just taken
    on!(win, st, on_taken_back, |win, s| {
        win.set_screen(0);
        let _ = s;
    });
    on!(win, st, on_taken_step, |win, s, d: i32| {
        let n = s.visit.list.len() as i32;
        s.shown = (s.shown as i32 + d).clamp(0, (n - 1).max(0)) as usize;
        show_taken(&win, s);
    });
    on!(win, st, on_taken_share, |_win, s| {
        if let Some(t) = s.visit.list.get(s.shown).cloned() {
            if let Some(p) = share_copy(s, &t, false) {
                s.phone.share_file(&p, &t.mime);
            }
        }
    });
    on!(win, st, on_taken_send, |_win, s, _i: i32| {
        if let Some(t) = s.visit.list.get(s.shown).cloned() {
            // Send to always removes the place
            if let Some(p) = share_copy(s, &t, true) {
                s.phone.share_file(&p, &t.mime);
            }
        }
    });
    on!(win, st, on_taken_delete, |win, s| {
        delete_shown(&win, s);
    });
    on!(win, st, on_taken_gallery, |win, s| {
        if let Some(t) = s.visit.list.get(s.shown) {
            if !s.phone.open_link(&t.uri) {
                win.set_message(w_no_gallery().into());
            }
        }
    });
    // first open
    on!(win, st, on_fo_start, |win, s| {
        s.k.first_done = true;
        s.keep();
        win.set_screen(0);
    });
    on!(win, st, on_fo_backup, |win, s| {
        s.k.first_done = true;
        s.keep();
        pick(s, Pick::Open("application/json".into()), "import");
        win.set_screen(0);
    });
    on!(win, st, on_fo_privacy, |_win, s| {
        s.phone.open_link(plenty_ui::actions::PRIVACY);
    });
    // settings
    on!(win, st, on_settings_back, |win, s| {
        if !s.nav.back() {
            win.set_screen(0);
            return;
        }
        show_settings(&win, s);
    });
    on!(
        win,
        st,
        on_settings_searched,
        |win, s, text: SharedString| {
            s.nav.query = text.to_string();
            show_settings(&win, s);
        }
    );
    on!(win, st, on_settings_tapped, |win, s, sec: i32, row: i32| {
        let page = current_page(s);
        let Some(r) = page
            .sections
            .get(sec.max(0) as usize)
            .and_then(|x| x.rows.get(row.max(0) as usize))
            .cloned()
        else {
            return;
        };
        match s.nav.tap(&r) {
            Tapped::Opened => show_settings(&win, s),
            Tapped::Choose {
                title,
                options,
                chosen,
            } => {
                win.set_choice_title(title.into());
                win.set_choice_options(strings(options));
                win.set_choice_index(chosen as i32);
                win.set_dialog(1);
            }
            Tapped::Set(k, v) => set_value(&win, s, &k, &v),
            Tapped::Action(id) => settings_action(&win, s, &id),
            // App colour and Accent: Plenty Core's colour picker, as the other apps open it
            Tapped::Colour => {
                if let plenty_ui::settings::Row::Colour {
                    title,
                    key,
                    palette,
                    chosen,
                    ..
                } = r.base().clone()
                {
                    open_colour(&win, &title, key, &palette, chosen);
                }
            }
            // Transfer between devices' buttons and What's stored (Plenty Core 0.32.0): Camera's own answers
            Tapped::Move(m) => settings_action(&win, s, m.id()),
            // Help and About's links (Plenty Software, Help, the privacy policy)
            Tapped::Open(url) => {
                s.phone.open_link(&url);
            }
            // Camera has no Plenty Connect (no internet permission): no Join row to answer
            Tapped::Join => {}
            Tapped::Nothing => {}
        }
    });
    {
        let weak = win.as_weak();
        let st2 = st.clone();
        wire_colour(win, move |key, c| {
            let Some(win) = weak.upgrade() else { return };
            let Ok(mut guard) = st2.try_borrow_mut() else {
                return;
            };
            let s: &mut Ui = &mut guard;
            set_value(&win, s, key, &Value::Int(i64::from(c)));
            show_settings(&win, s);
        });
    }
    on!(
        win,
        st,
        on_settings_toggled,
        |win, s, sec: i32, row: i32, _on: bool| {
            let page = current_page(s);
            let Some(r) = page
                .sections
                .get(sec.max(0) as usize)
                .and_then(|x| x.rows.get(row.max(0) as usize))
                .cloned()
            else {
                return;
            };
            if let Tapped::Set(k, v) = s.nav.tap(&r) {
                set_value(&win, s, &k, &v);
            }
        }
    );
    on!(win, st, on_chose, |win, s, i: i32| {
        let _ = s.choosing_own.take();
        if let Some((k, v)) = s.nav.chose((i >= 0).then_some(i as usize)) {
            set_value(&win, s, &k, &v);
        }
    });
    on!(win, st, on_confirmed, |win, s| {
        if let Some(then) = s.confirming.take() {
            if then == "empty_bin" {
                if let Some(dir) = s.files.as_ref().map(|f| f.join(camera::data::BIN_DIR)) {
                    let _ = std::fs::remove_dir_all(dir);
                }
                s.k.bin.clear();
                s.keep();
                show_bin(&win, s);
            } else {
                settings_action(&win, s, &then);
            }
        }
    });
    on!(win, st, on_bin_restored, |win, s, i: i32| {
        let entry =
            s.k.bin_photos()
                .get(i.max(0) as usize)
                .map(|(e, _)| (*e).clone());
        if let Some(e) = entry {
            if restore(s, &e).is_none() {
                win.set_message(w("cam_cant_save").into());
            }
        }
        show_bin(&win, s);
    });
    on!(win, st, on_bin_empty, |win, s| {
        s.confirming = Some("empty_bin".into());
        win.set_confirm_title(w("plenty_bin_empty").into());
        win.set_confirm_body(w("plenty_bin_empty_sure").into());
        win.set_confirm_button(w("plenty_bin_empty").into());
        win.set_confirm_danger(true);
        win.set_dialog(5);
    });
    on!(win, st, on_bin_use_toggled, |win, s, on: bool| {
        set_value(&win, s, "plenty_use_recycle_bin", &Value::Bool(on));
        show_bin(&win, s);
    });
    on!(win, st, on_bin_export, |_win, _s| {});
    on!(win, st, on_ss_allowed, |win, s| {
        set_value(&win, s, "plenty_secure_screen", &Value::Bool(false));
        win.set_screen(0);
    });
    on!(win, st, on_ss_kept_off, |win, _s| {
        win.set_screen(0);
    });
    let _ = win.get_settings_sections().row_count();
}

fn w_no_gallery() -> String {
    w("cam_no_gallery")
}

fn w_pages_cleared() -> String {
    w("cam_nt_pages_cleared")
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn facts_become_the_engine_s_caps() {
        let f = plenty_shell::camera::Facts::from_json(
            r#"{"sdk":36,"cameras":[{"id":"0","facing":"back","focal":6.8,"sensor_w":9.8,"sensor_h":7.3,"manual":true,"max_mp":48,"videos":["4k","1080p"],"zoom_min":0.5,"zoom_max":20,"flash":true},{"id":"1","facing":"front"}]}"#,
        );
        let c = caps_of(&f, &["night".to_string()]);
        assert!(c.manual && c.front && c.night && !c.portrait);
        assert_eq!(lenses::buttons(&c.lenses), vec![0.5, 1.0]);
        // HEIC from Android 9 (the shell's HeifWriter); RAW and slow motion only where the camera says so
        assert_eq!(c.formats(), vec!["jpeg", "heic"]);
        assert!(!c.high_speed && !c.raw && c.torch());
        let fast = plenty_shell::camera::Facts::from_json(
            r#"{"sdk":27,"cameras":[{"id":"0","facing":"back","raw":true,"slow":[120,240],"flash":false}]}"#,
        );
        let c = caps_of(&fast, &[]);
        assert!(c.high_speed && c.raw && !c.torch());
        assert_eq!(c.slow_speeds(), vec![120, 240]);
        assert_eq!(c.formats(), vec!["jpeg"]);
        assert_eq!(c.video_modes(false), vec!["video", "mute", "lapse", "slow"]);
    }

    #[test]
    fn bin_ids_look_like_0_3_3_s() {
        let id = uuid_like(1_765_700_000_000);
        assert_eq!(id.len(), 36);
        assert!(camera::data::BinPhoto::from_data(&format!(
            r#"{{"file":"{id}","name":"IMG_1.jpg","mime":"image/jpeg"}}"#
        ))
        .is_some());
    }

    #[test]
    fn the_window_builds() {
        // needs a display: only where Slint has one (the build's own test step sets up fonts)
        if std::env::var("PLENTY_WINDOW_TEST").is_err() {
            return;
        }
        let win = CameraWindow::new().unwrap();
        run(&win, Arc::new(phone::Desk::default()));
        assert_eq!(win.get_screen(), 2);
    }
}
