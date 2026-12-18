//! Camera on the phone: [`Phone`] through Plenty Core's shell, and the start that Android's NativeActivity calls.

use std::path::{Path, PathBuf};
use std::time::Duration;

use plenty_shell::camera::{self as cam, Event, Facts, Frame, Manual, Open};
use plenty_shell::phone::Phone as ShellPhone;
use plenty_sync::calendar_bridge::Zone;

use crate::phone::{Phone, Pick};
use crate::CameraWindow;

/// The text reader's models are read whole from the APK (each a few MB).
const MAX_ASSET: usize = 32 * 1024 * 1024;

/// The phone, through the shell.
pub struct Android(pub &'static ShellPhone);

impl Phone for Android {
    fn genuine(&self) -> Option<bool> {
        plenty_shell::privacy_round::genuine(self.0)
    }
    fn files(&self) -> Option<PathBuf> {
        self.0.files()
    }
    fn cache(&self) -> Option<PathBuf> {
        self.0.cache()
    }
    fn now_ms(&self) -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64)
    }
    fn offset_ms(&self, at: i64) -> i64 {
        plenty_shell::zone::PhoneZone::new(self.0).offset(at)
    }
    fn sdk(&self) -> i32 {
        plenty_shell::phone::sdk(self.0)
    }
    fn countries(&self) -> Vec<String> {
        plenty_shell::phone::country(self.0).into_iter().collect()
    }
    fn installed(&self, package: &str) -> bool {
        plenty_shell::family::app_label(self.0, package).is_some()
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
    fn click(&self) {
        plenty_shell::files::click(self.0);
    }
    fn opened_action(&self) -> Option<String> {
        plenty_shell::widget::opened_action(self.0)
    }
    fn facts(&self) -> Facts {
        cam::facts(self.0)
    }
    fn cam_open(&self, o: &Open) {
        let _ = cam::open(self.0, o);
    }
    fn cam_place(&self, x: i32, y: i32, w: i32, h: i32) {
        let _ = cam::place(self.0, x, y, w, h);
    }
    fn cam_close(&self) {
        let _ = cam::close(self.0);
    }
    fn take(&self, path: &str, flash: &str, mirror: bool, place: Option<(f64, f64)>) {
        let _ = cam::take(self.0, path, flash, mirror, place);
    }
    fn record(&self, name: &str, path: &str, sound: bool, mic: &str) {
        // 0.3.3's "phone" is the phone's own microphone
        let id = if mic == "phone" { "builtin" } else { mic };
        let _ = cam::record_with(self.0, name, path, sound, cam::Mic::from_id(id));
    }
    fn mics(&self) -> Vec<String> {
        plenty_shell::audio::mics(self.0)
            .into_iter()
            .map(|m| m.kind.id().to_string())
            .collect()
    }
    fn pause(&self) {
        let _ = cam::pause(self.0);
    }
    fn resume(&self) {
        let _ = cam::resume(self.0);
    }
    fn stop(&self) {
        let _ = cam::stop(self.0);
    }
    fn torch(&self, on: bool) {
        let _ = cam::torch(self.0, on);
    }
    fn flash(&self, mode: &str) {
        let _ = cam::flash(self.0, mode);
    }
    fn zoom(&self, ratio: f32) {
        let _ = cam::zoom(self.0, ratio);
    }
    fn zoom_range(&self) -> (f32, f32) {
        cam::zoom_range(self.0)
    }
    fn focus(&self, x: f32, y: f32) {
        let _ = cam::focus(self.0, x, y);
    }
    fn exposure(&self, index: i32) {
        let _ = cam::exposure(self.0, index);
    }
    fn exposure_range(&self) -> (i32, i32, f32) {
        cam::exposure_range(self.0)
    }
    fn manual(&self, m: &Manual) {
        let _ = cam::manual(self.0, m);
    }
    fn faces(&self) -> Option<(u32, Option<f32>)> {
        cam::faces(self.0)
    }
    fn event(&self) -> Option<Event> {
        cam::event(self.0)
    }
    fn frame(&self) -> Option<Frame> {
        cam::frame(self.0)
    }
    fn own_modes(&self) -> Vec<String> {
        cam::own_modes(self.0)
    }
    fn sense(&self, on: bool) {
        let _ = cam::sense(self.0, on);
    }
    fn pointing(&self) -> Option<(f32, f32, f32)> {
        cam::pointing(self.0)
    }
    fn save(&self, path: &str, name: &str, mime: &str, tree: &str) -> Option<String> {
        cam::save(self.0, path, name, mime, tree)
    }
    fn folder_ok(&self, tree: &str) -> bool {
        cam::folder_ok(self.0, tree)
    }
    fn heic(&self, from: &str, to: &str, quality: i32) -> bool {
        cam::heic(self.0, from, to, quality)
    }
    fn save_to(&self, path: &str, name: &str, mime: &str, folder: &str) -> Option<String> {
        plenty_shell::media::save(self.0, path, name, mime, folder, false).ok()
    }
    fn copy_out(&self, uri: &str, path: &str) -> Option<u64> {
        cam::copy_out(self.0, uri, path)
    }
    fn delete(&self, uri: &str) -> bool {
        cam::delete(self.0, uri)
    }
    fn answer(&self, path: &str, saved: &str) {
        let _ = cam::answer(self.0, path, saved);
    }
    fn has(&self, permission: &str) -> bool {
        plenty_shell::permission::has(self.0, permission)
    }
    fn ask(&self, permissions: &[&str]) {
        let _ = plenty_shell::permission::ask(self.0, permissions);
    }
    fn open_link(&self, link: &str) -> bool {
        plenty_shell::files::open_link(self.0, link).is_ok()
    }
    fn copy(&self, text: &str) {
        let _ = plenty_shell::files::copy_text(self.0, "Plenty Camera", text);
    }
    fn share_text(&self, text: &str) {
        let _ = plenty_shell::files::share_text(self.0, "", text);
    }
    fn share_file(&self, path: &Path, mime: &str) {
        let _ = plenty_shell::files::share_file(self.0, path, mime, "");
    }
    fn shared_path(&self, name: &str) -> Option<PathBuf> {
        plenty_shell::files::shared_file(self.0, name)
    }
    fn pick(&self, what: Pick, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let p = match what {
            Pick::Open(m) => plenty_shell::files::Pick::Open(m),
            Pick::Create(m, n) => plenty_shell::files::Pick::Create(m, n),
            Pick::Folder => plenty_shell::files::Pick::Folder,
            Pick::Image => plenty_shell::files::Pick::Image,
        };
        let _ = plenty_shell::files::pick(self.0, &p, then);
    }
    fn read(&self, address: &str) -> Option<Vec<u8>> {
        plenty_shell::files::read(self.0, address).ok()
    }
    fn write(&self, address: &str, bytes: &[u8]) -> bool {
        plenty_shell::files::write(self.0, address, bytes).is_ok()
    }
    fn speak(&self, words: &str) {
        let r = plenty_shell::speech::Reading {
            lines: vec![words.to_string()],
            voice: String::new(),
            speed: 1.0,
            pause_ms: 0,
            channel: String::new(),
            title: String::new(),
            stop: String::new(),
        };
        let _ = plenty_shell::speech::speak(self.0, &r);
    }
    fn secure(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn over_lock(&self, on: bool) {
        let _ = plenty_shell::screen::over_lock(self.0, on);
    }
    fn volume_keys(&self, on: bool) {
        let _ = plenty_shell::screen::volume_keys(self.0, on);
    }
    fn volume_key(&self) -> Option<bool> {
        plenty_shell::screen::take_volume_key(self.0)
            .map(|k| k == plenty_shell::screen::VolumeKey::Up)
    }
    fn location(&self) -> Option<(f64, f64)> {
        plenty_shell::location::recent(self.0, Duration::from_secs(600)).map(|p| (p.lat, p.lon))
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn ocr_models(&self) -> Option<(Vec<u8>, Vec<u8>)> {
        let d = plenty_shell::files::asset(self.0, plenty_ocr::DETECTION.name, MAX_ASSET).ok()?;
        let r = plenty_shell::files::asset(self.0, plenty_ocr::RECOGNITION.name, MAX_ASSET).ok()?;
        Some((d, r))
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        let title = plenty_ui::words::word("plenty_core_lock_fingerprint").to_string();
        let cancel = plenty_ui::words::word("cancel").to_string();
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(match a {
                plenty_shell::biometric::Answer::Yes => 1,
                plenty_shell::biometric::Answer::No => 0,
                plenty_shell::biometric::Answer::NotHere => -1,
            });
        });
    }
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    let listened = slint::android::init_with_event_listener(app, |e| {
        use slint::android::android_activity::{MainEvent, PollEvent};
        match e {
            PollEvent::Main(MainEvent::Stop) => crate::lifecycle(false),
            PollEvent::Main(MainEvent::Start) | PollEvent::Main(MainEvent::Resume { .. }) => {
                crate::lifecycle(true)
            }
            _ => {}
        }
    });
    if listened.is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    if let Ok(w) = CameraWindow::new() {
        crate::run(&w, std::sync::Arc::new(Android(phone)));
        let _ = slint::ComponentHandle::run(&w);
    }
}

plenty_shell::app_hooks! {
    background: plenty_shell::defaults::background,
    door: plenty_shell::defaults::door,
    notification: plenty_shell::defaults::notification,
}
