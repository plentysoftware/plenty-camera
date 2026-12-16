# Plenty Camera status

**Released:** 0.3.3 (beta, Kotlin). **On `rust`:** 0.21.0, VERSION_CODE 6, on Plenty Core `camera-core` (Core main 0.23.0 merged in; its note is for **0.24.0**). Part A 15 Dec, part B 15/16 Dec, Declan's own camera check 16 Dec, final laptop pass 16 Dec. Outline: inbox `4-Apps/Camera/20261215 Plenty Camera Rust outline 1.0.1.md`. Inventory: `docs/REWRITE.md`. Ready for the main session to release Core 0.24.0, then Camera 0.21.0.

## Declan's check (16 Dec, debug build, Pixel 9a at a test card)
- Worked: photos take, save and look right; the thumbnail; Scan reads the QR code and the words live; video records and plays back.
- Found, and fixed in the final pass: **the live picture was squashed** with black bars and didn't sit behind the controls; **videos had no sound**.

## Final pass (16 Dec, laptop only, no phone)
- **Live picture:** see-through kept (it worked; only the shape was wrong). The shell now sizes the picture to the camera's real shape and covers the place it's given, centred (centre-crop); PreviewView's own scaling never reached the NativeActivity window, which squashed it. The Full shape now fills the whole screen behind the bars and controls (they turn see-through dark, with a fade behind the controls); 4:3, 16:9 and 1:1 sit in their box.
- **Sound:** filming with sound asks for the microphone first (once a visit); without it, it films without sound and says so; a microphone failure while filming is said too. Video with no sound never asks.
- **Video strip (Declan):** Video · Video with no sound · Time-lapse · Slow motion; the last one remembered (when "Remember mode" is on, as 0.3.3); Slow motion hidden where the phone can't film fast.
- **Flash Always on (Declan):** Auto → On → Off → Always on (the torch), only with a flash on the back camera; remembered like the others; carries into Video's torch; off in the background.
- **Built from Held:** Slow motion (CameraX high-speed, 120/240) and Time-lapse (the camera's frames into 0.3.3's MediaCodec encoder; `LAPSE_READY` on); RAW beside the JPEG (CameraX RAW+JPEG) and real HEIC (HeifWriter; before, a ".heic" held JPEG bytes); App lock and Transfer between devices (settings only, file and share sheet); scanned PDFs into Documents/Scans; Core's `Row` breaks long words (the app's own zero-width-space fix removed).
- `screens.yml` builds the Rust app (Gallery's pattern); `android/app/proguard-rules.pro` added and referenced by the release build.

## Not checked on the phone, and why
- Everything from the final pass (no phone in this pass): the picture's shape and Full behind the controls, sound, the four video modes, Always on, slow motion, time-lapse, RAW, HEIC, App lock, Transfer, PDFs in Documents/Scans.
- From before: the lock-screen camera, Pro with a picture, Panorama/Astro/Long/Dual with a picture, spoken framing help, the chosen-folder takeover with a granted permission, Send feedback, Bring it back from the bin.

## Declan's recheck on the Pixel (16 Dec, about 11:35, debug build from Build 49689025557)
**Not ready to release.** Declan, pointing the phone at the test card:
- **Live view still wrong in every shape.** Full: the picture still looks squashed, with an even bigger black bar at the bottom ("massive"). 1:1: a smaller black bar, but it looks wrong. 16:9: looks bad. **Video's live view is worse.** Saved photos look right.
- **No feedback when a photo is taken.** Wanted: a short vibration (with a Settings switch to turn it off) and a visible change on the shutter button (not a big animation).
- **Flash icons (Declan):** Always on currently has no icon, so the button disappears. Wanted, one icon for each choice:
  - a lightning bolt with an A for **Auto**;
  - a lightning bolt with a small camera for **On when taking a photo**;
  - a plain lightning bolt for **Always on** (like a torch);
  - a lightning bolt with a line through it for **Off**.

  Draw them as Core icons (Android's fonts lack such symbols), and never let the button go blank.
- Scan works.
- Not reached in this check: video sound, the Video mode row, time-lapse, slow motion, Always on flash.
- Test photos deleted (only the debug app's own, found by owner package); debug app uninstalled.

**Next session, before any more code:** let the helper *see* the live view. In the debug build, turn off Hide from screenshots in its kept file (`plenty_screenshots_asked`), have the phone on a stand facing the test card on the laptop, and take adb screenshots after each change. Measure the camera's output size, the window size and the drawn rectangle, and log them, rather than guessing. Likely suspects: the preview's target resolution and rotation (sensor orientation 90° on the Pixel: width and height swapped), the surface's buffer size against the view's size, and the Slint window's insets (the bottom bar's height being taken off twice).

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

## Held (suggestion built where possible)
- **Palm timer:** needs a hand finder on the phone. Suggestion: MediaPipe's palm detector (Apache-2.0, about 2 MB) converted to ONNX once in CI with tf2onnx, pinned by SHA-256 and fetched like the text reader's models, run through `plenty-ml` (which would gain a small detector: anchors and box decoding). About a day; left out of 0.21.0 so it doesn't hold the release. Palm stays hidden; a stored `palm` reads as 3 s.
- Spoken framing help, the lock-screen camera and Pro need a check with the camera.
- Microphone choice (USB, Bluetooth), stereo and wind noise are kept as settings but not yet applied to the recorder.

## Open questions
- The thumbnail opens Just taken (as designed); with nothing taken it opens the phone's gallery. Say if it should always open Gallery.

## Declan's 2-minute check (debug build from the next green Build)
1. Photo tab, Full shape: the picture fills the screen behind the buttons, in its true shape (round things stay round); try 4:3 in Quick settings: it sits in its box, not stretched.
2. Video tab: the row shows Video · Video with no sound · Time-lapse · Slow motion. Film 5 s in Video (allow the microphone when asked; tap Record again), play it back: sound. Film in Video with no sound: no question, no sound.
3. Time-lapse ×10 for 10 s, and Slow motion 3 s (if shown): both play back.
4. Photo: tap Flash four times to Always on: the light stays on; take a photo; go to Video: the light is still on; press Home: the light goes off.
