# Plenty Camera: the Rust rewrite's inventory

Everything 0.3.3 does, and the rewrite release's extras (handover §10), ticked as the new app does it. Marks:
**E** the engine (`crates/camera`) has its rules and tests; **L** the app logic (`crates/logic`); **S** on screen
(`crates/app`); **P** seen working on the Pixel 9a (part B, 15 and 16 Dec). A tick goes in only when every mark is there.

**Part B checked without the camera.** The live picture, photos and video need the camera pointed at a safe target,
and nobody could be there to hold the phone at a test card, so those were not run (STATUS, "Not checked"). Everything
the phone could check without a picture of the room was checked: the takeover, every screen and Settings page, Back,
reading codes and words from chosen pictures. Items that need the camera have no **P**.

**16 Dec, Declan on the Pixel 9a at a test card (debug build):** photos take, save and look right; the thumbnail
works; Scan reads the QR code and the words live; video records and plays back. He found the live picture squashed
with black bars (fixed: it now keeps the camera's shape and fills the screen behind the controls) and videos with no
sound (fixed: the microphone is asked for before filming with sound, and a video filmed without sound says so). The
final laptop pass (16 Dec) built everything that was held except the palm timer. Its new pieces have no **P** yet.

## Data (handover §9)

- [x] `Prefs.xml` (65 settings, every Camera key) taken over once, the old file only read — E L P
- [x] Settings file byte for byte against 0.3.3's export (folder and models' check now this phone's own) — E L
- [x] The bin's `photo` entries and their files in `files/bin_photos/` kept where they are — E L P
- [ ] Bring it back from the bin saves the same bytes into the camera folder — E L
- [x] The chosen folder checked on first open, else DCIM/Camera with a one-time note — E L P
- [ ] Tesseract's `files/tessdata` deleted on first start — L
- [x] Hide from screenshots starts on, until the question is answered — S P

## Screens

- [x] Viewfinder shell: Photo, Video, Scan, Pro tabs, top bar, mode strips, thumbnail, shutter, switch camera — S P (camera not allowed)
- [x] Allow the camera — S P
- [x] Quick settings (switches, Volume buttons choice, All settings; Back closes it) — S P
- [x] Scan: modes, From a photo, the code card (link: Open, Copy, Share), Words read card — S P
- [x] Pro (Brightness, ISO, Shutter, Focus, White balance rows) — S P (no live picture)
- [ ] Live picture under the screen (its shape fixed 16 Dec, not yet seen), tap to focus, zoom, lens buttons — S
- [x] Photo saved into DCIM/Camera with Light — E L S P (Declan, 16 Dec; shutter time against 0.3.3 not timed)
- [ ] Video with pause and carry on — S P (records and plays back, Declan 16 Dec; sound fixed after)
- [ ] Panorama, Astro, Long exposure, Dual exposure — E L S
- [ ] The Video strip: Video · Video with no sound · Time-lapse · Slow motion (Declan, 16 Dec), the last remembered; Slow motion only where the phone films fast — E L S
- [ ] Just taken (and its locked form) — S (the thumbnail works, Declan 16 Dec)
- [ ] The lock-screen camera — S
- [ ] Answering another app (photo and video requests) — S
- [x] First open and the Recycle bin (two taken-over photos) — S P
- [x] Settings main page and every page: Your data, Recycle bin, Photos, Picture processing, Models, Videos, Scanning, Buttons and gestures, When Camera opens, Where photos are saved, Permissions, Make it yours, Accessibility, Language and region, Format, Privacy and security, Help, About, Plenty Software — S P
- [x] About shows App version 0.21.0 and Core version 0.20.0 — S P

## Features (handover §10)

- [ ] Quick to the shutter: zoom, tap to focus, timer, grid, level, flash (Auto, On, Off and Always on, the torch, new 16 Dec), shape; volume keys, Bluetooth button, headset button — E L S
- [ ] Reads the phone: real lenses only, hold and slide to zoom, sizes and modes found on the phone, hidden not greyed — E L S
- [ ] Picture processing None, Light, Medium; Never make me wait; Keep the original too; never lose a picture — E L
- [ ] Bursts with the sharpest as the cover; burst merge in Medium — E L
- [ ] Formats: JPEG, Ultra HDR, HEIC (the shell's HeifWriter, as 0.3.3), RAW beside the JPEG (CameraX RAW+JPEG) — E S
- [ ] H.264 and HDR video — E
- [x] Scan: a QR code read from a chosen picture, the right next step (link card, Open, Copy, Share, safe link opened straight away when that switch is on) — E L S P
- [x] Scan: text read from a chosen picture ("Words read": Copy, Share) — E L S P
- [ ] Scan: live codes (QR read live, Declan 16 Dec), Wi-Fi, contact, event, place, email, phone, message, member card to Wallet — E L P
- [ ] Scan: pages straightened and cleaned into a PDF in Documents/Scans (the share sheet only if the phone won't take it there) — E L S
- [ ] Lock-screen camera with only that visit's photos — E L S
- [ ] Default camera; answers other apps' photo and video requests — S
- [ ] Private: location off by default and removed when sharing; nothing downloaded; no internet permission — E L
- [ ] Send to Plants, Notes, Warranty, Recipes; Share; Edit; Favourite; Open in Gallery; delete to the bin with Undo — L S
- [ ] Shutter sound forced on in Japan and South Korea; screen flash for selfies; mirror selfies — E L
- [ ] Microphone choice: phone, USB, Bluetooth; pause and carry on while filming — E L S
- [ ] Quick Settings tile; Record video and Scan shortcuts — S
- [x] The shared parts: Your data, Recycle bin, Permissions, Make it yours, Accessibility, Language and region, Format, Privacy and security, Help (opens the help page), Send feedback (not opened), About — S P
- [ ] App lock (as Calculator's: PIN, pattern, fingerprint; not over the lock-screen camera) and Transfer between devices (Camera's settings to a file or the share sheet, in from a file; no Wi-Fi) — L S
- [ ] **New rows:** Also save RAW · Use the phone's own Portrait and Night · Slow motion speed · Time-lapse speed · Microphone — S
- [ ] **New features:** Spoken framing help · Dual exposure · Palm timer (held)
