# Plenty Camera status

**Released:** 0.3.3 (beta, Kotlin). **On `rust`:** 0.21.0, VERSION_CODE 6 (Rust on Plenty Core `camera-core` e47539a). Part A done 15 Dec 2026. Part B (the Pixel 9a) done 15/16 Dec **without the camera**: see "Not checked". Outline: inbox `4-Apps/Camera/20261215 Plenty Camera Rust outline 1.0.1.md`. Inventory: `docs/REWRITE.md`.

## Part B (Pixel 9a, Android 17)
**Checked (debug build from GitHub, camera not allowed, made-up files only):**
- Takeover from 0.3.3-shaped `Prefs.xml` (all 65 settings) and a bin with two photos placed before first open: log said "65 settings, 2 in the bin"; Time-lapse as the last mode and Video as the last tab came across; the folder (DCIM/Holiday & more, no permission) fell back to DCIM/Camera with the one-time note.
- Every Settings page opens and Back returns to its parent: Your data (Choose what to export/import open Android's pickers, Transfer between devices), Recycle bin, Photos (Quality dialog), Picture processing, Models, Videos, Scanning, Buttons and gestures, When Camera opens, Where photos are saved, Permissions, Make it yours, Accessibility, Language and region, Format, Privacy and security, About (App version 0.21.0, Core version 0.20.0), Plenty Software, Help (opens GitHub, as the link says). Quick settings opens and Back closes it. Photo, Video, Scan, Pro screens draw; Allow the camera shows.
- Scan **From a photo**: the test card's QR code read (example.org link, opened straight away when that switch is on, otherwise the Link card with Open, Copy, Share); text read from a text-only picture in about 10 s: "The quick brown fox jumps over the lazy dog. / Invoice 4821 total 130.50 test only" (plus a stray "IIA" from the colour patches).
- Hide from screenshots is on until the question is answered (the debug build needs `plenty_screenshots_asked` set in `camera.json` to take screenshots).

**Fixed (5ba86ab):**
- The Recycle bin page was wider than the screen (a long file name with no spaces, such as `IMG_20261214_103005_BURST001_COVER.jpg`, can't be word-wrapped, so the whole page grew). The bin's titles now carry zero-width spaces after `_` and `.`.
- A scan result (code or words) read from a chosen picture was drawn under the "Allow the camera" card while the camera isn't allowed. The action card now draws above it.
- Time-lapse was shown but filmed ordinary video. It is hidden (chip and its speed setting) behind `camera::caps::LAPSE_READY = false`; the helper who adds time-lapse sets it to true.

**Not checked, and why:**
- **The live picture (see-through), a photo into DCIM/Camera with Light, the shutter time, video with pause, live QR and live text, Pro with a picture, the lock-screen camera, Just taken, the modes (Panorama, Astro, Long exposure, Dual exposure).** All need the camera pointed at something. Nobody could aim the phone at a laptop test card, and pointing it at the room, a window or papers is not allowed, so the camera permission was never granted and nothing was taken (no photos, videos or media-index entries were made). The test card is at `/srv/plenty-inbox/4-Apps/Camera/20261216 Camera 0.21.0 Pixel screenshots/`. **Do this first next time:** put the phone on a stand facing the laptop showing `test-card-laptop.jpg` full screen, allow the camera in the debug app, and check the picture shows under the controls. If it is black or the controls vanish, use the fallback in the outline (§2): the picture in its own box with the controls around it.
- Risk to look at if the picture does not show: `PlentyActivity` is a `NativeActivity`; the shell sets the window translucent and adds a `PreviewView` under it. It needs the EGL surface to carry alpha and Slint to clear to transparent.
- Take over of the chosen folder with a granted permission (needs the 0.3.3 grant); Send feedback; the share sheet for scanned PDFs; Bring it back from the bin (it would write into DCIM/Camera).

## Decisions made for Declan
- 15 Dec: 0.21.0, not 0.4.0 (family answer 73); VERSION_CODE 6 (APKs 61 to 63).
- 15 Dec: the camera bridge is Java in Plenty Core's shell (its own library); the lock-screen camera is an alias of the one screen (`SecureCameraActivity`'s name kept).
- 15 Dec: text is ocrs (`plenty-ocr`), codes are rxing (`plenty-codes`); Micro QR isn't read. Photo details are our own small EXIF code.
- 15 Dec: the settings file leaves out `plenty_camera_volume_keys`, as 0.3.3 did.
- 15 Dec: what this first cut can't do yet is hidden, never greyed: Heavy, Palm, RAW, HEIC, Slow motion. 16 Dec: Time-lapse joins them (it was shown by mistake).
- 16 Dec: no camera test on the Pixel (above), rather than point the camera at an unknown scene.

## Held (suggestion built where possible)
- Slow motion and Time-lapse: need Camera2 high-speed and a MediaCodec encoder in the shell (`record_slow`, `lapse_frame`/`lapse_finish`). Set `LAPSE_READY` when time-lapse records.
- RAW (DNG) and HEIC: `DngCreator`/`HeifWriter` in the shell. HEIC chosen in 0.3.3 saves JPEG.
- Palm timer: a hand model (MediaPipe palm detector as ONNX, pinned in CI). Hidden.
- App lock (the row does nothing yet) and Transfer between devices: copy Calculator's wiring (`lock_glue!`, `everything.rs`).
- Scanned PDFs go out through the share sheet; Documents/Scans needs a MediaStore "Documents" save. The Scanning page's words already say Documents/Scans: change them or build it.
- Spoken framing help (faces, reading aloud) is unchecked: it needs the camera.
- Plenty Core: `Row` labels can't wrap a long word and widen the whole page; fix once in `plenty-ui` (char-wrap or elide) rather than per app.
- `screens.yml` still builds the Kotlin app: it must build the Rust one before release.

## Open questions
- The thumbnail opens Just taken (as designed); with nothing taken it opens the phone's gallery. Say if it should always open Gallery.
