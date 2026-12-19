# Plenty Camera status

## UI round, part one (0.23.0 on Core 0.33.0): paused 20 Dec

Branch `ui-0230` from `rust` c466d25 (Core submodule d69f3c9, v0.33.0 line). Paused for laptop heat before any code change; nothing pushed.

- **Read:** helper rules 1.1.0, Declan's review, outcome letter 1.1.0, audit findings (CAM-01 to CAM-09, section 5), sweeps plan 1.0.0, this STATUS.
- **Found:** zoom buttons come from lens focal lengths but are sent to the default back camera, which refuses ratios outside its own range (likely why 0.6x and 1x look the same); zoom isn't re-applied after the camera rebinds. Core 0.33.0 already has `manual()` (ISO, shutter, focus, AWB) and the microphone choice (applied since 0.22.0: STATUS line below is stale).
- **Planned next (one push):** sweeps W3, W4, W5, W6 (+ version test), W10 (pins: rust-cache v2.9.3 `d1527c8f67ef9af357290475d4af4b0fab8f12e0`, notify `.github` main `b901445698a66ff53301b0c7899943c4b9b8bb0a`), P4 (STATUS under 40 lines); zoom buttons only for what the camera reaches, clamped and re-applied on open; slide-to-zoom on the picture, swipe-up and sideways mode swipes removed; our own exposure meter from preview frames (Pro: fixed shutter with auto ISO and the reverse, Brightness in manual, histogram, focus peaking); real shutter for Long exposure, Astro (long frames, focus far, aligned stack), our own Night where the maker has none.
- **Waits for Core 0.34.0:** lens by id (ultra-wide on its own camera id), the "open with, and remember" viewer chooser (CAM-07: Core 0.33.0 can't open a photo in a chosen app), pinch zoom, the Settings footer's Plenty Software alignment (CORE-23), kelvin white balance, exposure lock and reading back what the camera used.

## 0.22.0 released (19 Dec 2026)

- **Released:** https://github.com/plentysoftware/plenty-camera/releases/tag/v0.22.0 (pre-release, beta), from `main` 1aecc95, Release run 50434531795.
- **Signing:** all three APKs (arm64, armv7, x86_64) checked with `apksigner verify --print-certs`: SHA-256 `1a5e1a45d5a311f2806e65d273ced968aea737f7d70c9c5c8eb4bfe62a45d83b`, the family key.
- **F-Droid:** plenty-fdroid repo.yml 50436263675 green; https://apps.plentysoftware.org/repo/index-v1.json lists 0.22.0.
- **Website:** plentysoftware.org deploy.yml 50438771366 green; plentysoftware.org/apps/camera/ shows 0.22.0.
- **Old releases:** 0.21.0 deleted; 0.21.1 kept as the fallback. Tags kept.

## Alignment round (18 Dec): 0.22.0 ready on `rust` (not released)

**0.22.0 ready:** on Plenty Core v0.33.0 (the submodule at the tag, b75dbcd), `VERSION_CODE` 8, release note `.github/release-note.md`. **All green on `rust` 3e92000 (19 Dec):** Build 50379963065, Screens 50379963097 (all six screens). Camera has no Household check: it doesn't sync. Earlier Builds ran out of Gradle's memory while packaging; `android/gradle.properties` gives it 4 GB.

- **Core 0.32.0 (from 0.27.0):** Transfer between devices' buttons and What's stored through `Tapped::Move` (Camera shows four: Save, Share, From a file, What's stored; no Wi-Fi rows, as Camera has no internet permission); What's stored is now the family's dialog (`plenty_ui::transfer::whats_stored`: Camera's folder sizes and the bin), it was a one-line message; Help, Plenty Software and the privacy policy through `Tapped::Open`; `export` says Camera's file has no password and no Plenty Connect details, so Transfer's warning no longer says "add a password when you're asked" (alignment part 2, Camera 4); Scan › From a photo through Android's photo picker (`Pick::Image`), never the file picker; licence `GPL-3.0-only`; Slint from `plenty-core/tools/slint.sh`; Screens with 180 minutes a screen and its seed through `PLENTY_SCREENS_BEFORE`. With the move come Plenty Core's fixes for every app: About shows the Core version and Privacy is last; wrapped rows no longer drawn over the next; scrolling shared pages keep clear of the gesture bar; tap to type (a swipe over a text box no longer opens the keyboard); first open's buttons scroll with the words at large text; bottom-bar labels keep their room; the screens walk reaches Settings' end and reports one that stops early.
- **Models** hidden from Settings until Heavy processing comes (its page only said there were none yet; alignment 5).
- **About said 0.21.0 on the released 0.21.1** (`crates/logic/src/pages.rs` kept its own version string): it says 0.22.0 now.
- **GitHub's description** follows the family's pattern: "Plenty Camera: photos, video and scanning that stay on your phone. Free, open source, no ads, no tracking. Android." (alignment 9).
- **The phone check's dead Welcome (findings 1.2.0 §16, Build 50074759402) was not reproduced.** On an Android emulator at API 35 and 36, launched from the launcher with nothing granted or answered, Start fresh worked on the released 0.21.1 APK and on that exact debug APK (Clock's branch `diag-first-open`, runs 50243150670 and 50243859414). See Plenty Clock's STATUS for what to capture if it happens again on the phone. The Welcome has no Join Plenty Connect because Camera has no Plenty Connect (no internet permission), by design.

### Feature parity (0.22.0)

Against 0.3.3 (the Kotlin app before the rewrite) and everything agreed since; REWRITE.md has each line's marks (E engine, L logic, S screen, P seen on the Pixel).

- [x] Photo, Video, Scan and Pro; zoom, tap to focus, timer, grid, level, flash (Auto, On, Off, Always on); shape; volume keys, Bluetooth and headset buttons
- [x] Real lenses only; sizes and modes the phone has; hidden, never greyed
- [x] Picture processing None, Light, Medium; Never make me wait; Keep the original too
- [x] Bursts with the sharpest as cover; Panorama, Astro, Long exposure, Dual exposure
- [x] JPEG, Ultra HDR, HEIC, RAW beside the JPEG; H.264 and HDR video; Video, Video with no sound, Time-lapse, Slow motion
- [x] Scan: live codes (Wi-Fi, contact, event, place, email, phone, message, member card to Wallet), words, pages into a PDF in Documents/Scans; From a photo
- [x] Just taken; Send to Plants, Notes, Warranty, Recipes; Share; Edit; Favourite; Open in Gallery; delete to the bin with Undo
- [x] The lock-screen camera with only that visit's photos; answers other apps' photo and video requests; the default camera
- [x] Private: location off by default and removed when sharing; nothing downloaded; no internet permission
- [x] Shutter sound forced on in Japan and South Korea; screen flash; mirror selfies
- [x] Quick Settings tile; Record video and Scan shortcuts; App lock; Transfer between devices
- [ ] **Microphone choice (USB, Bluetooth), stereo and wind noise.** In 0.3.3. Kept as settings but not applied, so hidden: the recorder in Plenty Core's camera shell (`android-camera`) needs an audio-source choice. Shared code: reported to the main session.
- [ ] **Heavy processing and its Models page.** New in the rewrite, not in 0.3.3: needs its model in Plenty Core's `plenty-ml`; hidden until then.
- [ ] **Palm timer.** New in the rewrite, not in 0.3.3: needs a hand finder (STATUS Held: MediaPipe's palm detector through `plenty-ml`, about a day of Core work); hidden until then.

### Left, and why

- The three above.
- Declan's 5-minute check items (below) and the rest of the camera's pictures need the phone at the test card: the main session's phone round.
- Open question (still): the thumbnail opens Just taken; with nothing taken it opens the phone's gallery.

**Released:** **0.21.1 (beta)** (16 Dec 2026, VERSION_CODE 7 (APKs 71, 72, 73), on **Plenty Core 0.27.0** (5602622): the live picture's true shape, shutter feedback, four flash icons, saved photos cut to the chosen shape, and the speed pass (a photo taken 0.1 s after the tap). Declan's hand-held check passed. Fallback: 0.21.0 (`v0.21.0` at 409ac3c, on Plenty Core 0.24.0). Before it: 0.3.3 (beta), Kotlin.

**Alignment round, first pass (18 Dec):** Settings › Make it yours › App colour and Accent open Plenty Core's colour picker (they did nothing: `Tapped::Colour` was dropped); the Allow camera card scrolls above the mode strip at large text (it lay over Panorama, Photo, Astro); the microphone choice is hidden until the recorder uses it (stereo and wind noise were never shown). 6d5ea51 and 54ff48c (cargo fmt): Build 50074759402 and Screens 50074759454 green; Screens shows App colour and Accent opening their list of 10.

## Fixed in 0.21.1
- **The live picture's shape (all shapes, worst in Video).** Cause, measured: CameraX's PreviewView lays its SurfaceView out at the camera's buffer size (1600 x 1200 for photos, 1920 x 1080 for video, sideways) and corrects it with setScaleX/Y; a NativeActivity window draws no views, so that scale never reached the screen and the picture sat squashed in a landscape box at the top, with black below. Now the shell feeds its own SurfaceView whose size is the picture's shape, and logs every size (`adb logcat -s PlentyCamLayout plenty`).
- **Shutter feedback:** a short vibration (Settings › Buttons and gestures › Vibrate when taking a photo, on) and the shutter dims and shrinks for 150 ms.
- **Flash icons:** Core's four (bolt with A, bolt with a camera, plain bolt, bolt struck through); the button is never blank.
- **The saved photo matches the box again** (as 0.3.3): in 16:9 and 1:1 the photo is cut from the middle of the camera's 4:3 picture; Full and 4:3 keep it whole. HEIC gets the same cut (it's made from the cut JPEG); the details give the new size and drop the old whole-picture preview. RAW (DNG) stays whole, as camera RAW always is. Ultra HDR, bursts, Dual, Panorama, Astro and Long keep the whole picture.

## Speed and smoothness pass (16 Dec evening, after Declan's "a little bit laggy")
Measured on the Pixel 9a indoors in the evening (dim), as text only: `am start -W`, SurfaceFlinger's frame times and TimeStats (the app draws with Slint, so gfxinfo sees nothing), CameraX's and the app's own log times (`PlentyCamTime`), accessibility events for the thumbnail. Flash Off for the shutter numbers. Before = 45458b9, after = 58d5a72 (Build 49768489741).

| | Before | After |
|---|---|---|
| Cold start: first window frame / first preview frame | 0.28–0.30 s / 0.71–0.74 s | 0.28–0.30 s / 0.70–0.74 s |
| Warm start | 32–40 ms | 29–46 ms |
| Shutter → photo taken | 0.44–0.45 s | 0.10–0.15 s (also the first after changing Flash) |
| Shutter → thumbnail shown | 1.28–1.52 s | 0.46–0.64 s |
| Shutter → saved | 0.94–1.07 s | 0.71–0.79 s |
| Tab change → new picture | 0.38–0.56 s, screen black meanwhile | 0.43–0.49 s, last picture held |
| Preview, Photo and Scan (dim room) | 16.5–17 a second | 25 a second |
| Preview, Video | 30 a second | 30 a second |
| App window: dropped / janky frames (tabs, shapes, Settings, scrolling) | 0 / 0 % | 0 / 0 % |

What made the difference:
- **The shutter waited 0.3 s for the flash setting** (set again before every photo). It's now set only when it changes, and straight away when Flash is tapped.
- **The thumbnail was made on the screen's thread** after the save, by reading the whole saved photo back (0.4 s). It's now made from the camera's own file, beside the photo's processing.
- **The picture dropped to 16.7 a second in dim light** (the camera's default range is 15 to 30). Photo, Pro and Scan now ask for 24 to 30.
- **Changing tab closed the camera and its view**, so the screen went black. The view now stays, showing the last picture until the new one comes. Swapping the use cases as one CameraX SessionConfig was tried too: CameraX still closed and reopened the camera, so it gained nothing and was dropped.
- Looked at and fine already: start-up (no models loaded until needed), Slint redraws (about 2 a second; the picture never makes it redraw), the vibration (it doesn't hold the shutter up), the preview's size (1600 × 1200 and 1920 × 1080 for a 1080 × 2424 screen).
- Not ours: with Flash Auto in a dim room, CameraX meters for the flash first (2.3 s before the photo). That's the flash working.

## Measured on the Pixel 9a (16 Dec, debug build of 23f4895; preview only, no screenshots, no photos)
Screen 1080 x 2424, Slint scale 2.625, bars 152 top and 63 bottom (Slint's insets 57.9 and 24, taken once; content frame at 0,0), display rotation 0, sensor 90. SurfaceFlinger's own transform for the picture, read as text:
- **Full** (photo, buffer 1600 x 1200, turned 90): view 1818 x 2424 at -369,0; scale 1.515 x 1.515; covers the screen, centre crop.
- **4:3:** box 1080 x 1440 at 0,324; scale 0.900 x 0.900; exact fit.
- **16:9:** box 838 x 1490 at 121,299; view 1118 x 1490; scale 0.932 x 0.931 (rounding); trimmed at the sides.
- **1:1:** box 1080 x 1080 at 0,504; view 1080 x 1440 at 0,324; scale 0.900 x 0.900; trimmed top and bottom.
- **Video, Video with no sound, Time-lapse, Slow motion** (buffer 1920 x 1080): view 1364 x 2424 at -142,0; scale 1.263 x 1.263; covers the screen. Slow motion and Time-lapse bind without failing.

## Checked on the Pixel (as text, no capture)
- The Video row: Video · Video with no sound · Time-lapse · Slow motion, each switching the camera.
- Flash cycles Auto → On when taking a photo → Off → Always on → Auto, the button there every time.
- Settings › Buttons and gestures shows "Vibrate when taking a photo", on; it saves. Photos offers HEIC and Also save RAW. App lock's set-up opens (Pattern, PIN, Fingerprint; no PIN entered). Transfer's page opens (Take a copy, Bring in a copy; pickers not opened).
- **Not checked (needs a photo or video, so Declan with the phone at the test card):** see the list below. Hide from screenshots stayed on; nothing was saved; the debug app is uninstalled.

## Declan's 5-minute check of 0.21.1 (debug build from the final Build, phone held at the test card)
1. **Live view, Photo tab** (Quick settings › Shape): **Full** fills the whole screen behind the bars, round things stay round; **4:3** sits in its box between the bars, nothing stretched, no black bar at the bottom; **16:9** and **1:1** the same in their boxes.
   Take one photo in 16:9 and one in 1:1: the saved photo matches the box (open it from the thumbnail).
2. **Live view, Video tab:** fills the screen, true shape, no black bar.
3. **Shutter feedback:** take a photo: a short buzz and the shutter dims for a moment. Settings › Buttons and gestures › "Vibrate when taking a photo" off: no buzz.
4. **Flash icons:** tap Flash four times: bolt with A (Auto) → bolt with a camera (On when taking a photo) → plain bolt (Always on: the light stays on) → bolt struck through (Off). The button is never empty.
5. **Always on:** with Always on, take a photo, go to Video: the light is still on; press Home: it goes off.
6. **Video sound:** Video, 5 s (allow the microphone when asked, tap Record again), play back: sound. Video with no sound: no question, no sound.
7. **Time-lapse** ×10 for 10 s and **Slow motion** 3 s (if shown): both play back.
8. **RAW and HEIC:** Settings › Photos: format HEIC, take one photo: a .heic in the gallery. "Also save RAW" on: a .dng beside the next photo.
9. **Scans:** Scan › a page › save as PDF: it lands in Documents/Scans.

## Decisions made for Declan
- 15 Dec: 0.21.0, not 0.4.0 (family answer 73); VERSION_CODE 6 (APKs 61 to 63).
- 15 Dec: the camera bridge is Java in Plenty Core's shell (its own library); the lock-screen camera is an alias of the one screen.
- 15 Dec: text is ocrs, codes are rxing; Micro QR isn't read. Photo details are our own small EXIF code. The settings file leaves out `plenty_camera_volume_keys`, as 0.3.3 did.
- 15/16 Dec: what can't be done yet is hidden, never greyed (now only Heavy and Palm).
- 16 Dec: see-through kept, not the outline's fallback box: the window composited fine on the Pixel; only the picture's scaling was wrong, so the shell sizes it itself.
- 16 Dec: the Video strip is in Declan's order (Video first), not 0.3.3's (Slow motion, Video, Time-lapse); `mute` is a new remembered value a 0.3.3 phone ignores.
- 16 Dec: filming with sound and no microphone asks once and doesn't start that time ("Allow the microphone…, then tap Record again"); after a no it films without sound and says so, rather than film silently.
- 16 Dec: Always on is the fourth flash choice (after Off); on the front camera it shows as Off (no torch there).
- 16 Dec: HEIC is made as 0.3.3 made it (pixels turned upright, no EXIF copied); if it can't be made, the photo is saved as JPEG with a .jpg name.
- 16 Dec: App lock doesn't ask over the lock-screen camera or when another app asks for a photo (they must open at once); the camera closes while the lock shows.
- 16 Dec: Transfer between devices carries Camera's settings in the family's `.plenty` file with no password question (no data or secrets in it); no phone-nearby rows, as Camera has no internet permission.
- 16 Dec: a PDF that Documents/Scans won't take goes to the share sheet, so a scan is never lost.
- 16 Dec (0.21.1): the live picture is the shell's own SurfaceView, not CameraX's PreviewView, and not the outline's TextureView fallback (a TextureView can't draw in a NativeActivity window either: nothing there is drawn by Android's views).
- 16 Dec (0.21.1): Full covers the screen (centre crop); 4:3, 16:9 and 1:1 fill their box between the bars, centred, one uniform scale (4:3 matches the camera exactly; 16:9 and 1:1 trim the picture to the box). The bars' insets are taken once, by Slint (the content frame starts at 0,0).
- 16 Dec (0.21.1): the shutter vibrates with Android's own "click" (firmer than the keyboard's tick) for a photo, a burst, Dual's first picture and another app's photo request; not for Panorama/Astro/Long frames or scans. New setting `plenty_camera_shutter_vibrate`, on (a 0.3.3 phone ignores it).
- 16 Dec (0.21.1): flash icons are Plenty Core's (`flash-auto`, `flash-photo`, `flash-always`, `flash-off`), line icons like the rest of Core; Video's torch on shows `flash-always`. The spoken name of On is now "On when taking a photo".
- 16 Dec (audit, Declan's answers): the old Kotlin `app/` tree (with Tesseract's model) and the Kotlin-only root `settings.gradle.kts`, `build.gradle.kts` and `gradle/libs.versions.toml` removed; every workflow builds `-p android` (the Rust app), screens.yml included. The working notes are no longer tracked (kept locally), and the handovers are in neutral words. The `plenty-apps` submodule stays for now (nothing builds it).
- 16 Dec (0.21.1): the saved photo is cut to the shape again in 16:9 and 1:1 (Photo and Pro single photos), because the family rule is that a rewrite keeps what 0.3.3 did. The cut keeps the picture's long side and trims the short side, from the middle, on the picture as the camera stored it, so it's right however the phone was held. RAW stays whole (camera RAW always is); Ultra HDR stays whole (cutting would lose its brightness layer); bursts, Dual, Panorama, Astro and Long stay whole for now. A photo too big to work on (over 24 MP) is saved whole rather than lost.
- 16 Dec (0.21.1, speed): Photo, Pro and Scan ask the camera for 24 to 30 pictures a second (it allowed 15 to 30), so the picture stays smooth in dim light. In dim light a photo's exposure is then at most 1/24 s rather than 1/15 s (a little more grain in a dim room; daylight is the same). Night mode is there for the dark. Video, Slow motion, Time-lapse and the phone maker's modes are unchanged.
- 16 Dec (0.21.1, speed): the thumbnail comes from the camera's own picture as soon as it's taken (cut to the shape like the photo), not from the saved file; a video's or a multi-shot's still comes from the saved file, off the screen's thread.

## Held (suggestion built where possible)
- **Palm timer:** needs a hand finder on the phone. Suggestion: MediaPipe's palm detector (Apache-2.0, about 2 MB) converted to ONNX once in CI with tf2onnx, pinned by SHA-256 and fetched like the text reader's models, run through `plenty-ml` (which would gain a small detector: anchors and box decoding). About a day; left out of 0.21.0 so it doesn't hold the release. Palm stays hidden; a stored `palm` reads as 3 s.
- Spoken framing help, the lock-screen camera and Pro need a check with the camera.
- Microphone choice (USB, Bluetooth), stereo and wind noise are kept as settings but not yet applied to the recorder, so none of them is shown (the microphone row hidden 18 Dec).
- The Transfer page says "add a password when you're asked", but Camera's Transfer asks none (decision 16 Dec): Core's shared words; for the Plenty Core chat.

## Open questions
- The thumbnail opens Just taken (as designed); with nothing taken it opens the phone's gallery. Say if it should always open Gallery.

## Screens pictures (17 Dec 2026)

- Screens screenshots were black (the app hides itself from screenshots until "Allow screenshots?" is answered, and the check never answered it). Fixed on `rust` d451351: `tools/screens_seed.sh` writes `files/camera.json` with only the two screenshot settings before the first start, on the emulator's debug build only (run-as), so first open is still a new person's; a broken seed fails the check. Screens 49888194216 green; the pictures on ci-results `screens-rust*` show the app (the viewfinder in its no-camera state). Release builds still start hidden.
