20261214 · Plenty Camera design handover · 1.0.0

# Plenty Camera: design handover for the Rust rewrite

**For:** the build session, building Plenty Camera again in Rust on Plenty Core. **From:** the Plenty Camera design chat, 14 December 2026. It read the repo (`main` at 0.3.3, `a05954a`, and the screenshots on `ci-results` in `screens/`), the Standard 2.4.0, the app layout sheet 1.0.0, the new-app starter 2.4.0, the Plenty Calculator design handover 1.0.0, Plenty Core's look changes 1.2.0 (`plenty-core/docs/UI-CHANGES.md`), the app's card and its logo. **Replaces:** `20261212 Plenty Camera rewrite handover 1.2.0.md`. Move that one to `9-Old/`.

## Contents

1. Read this first
2. Decisions Declan made (14 December 2026)
3. The app: what stays the same
4. Today's app against the Standard: every difference and its fix
5. The screens
6. New in the rewrite release
7. Settings
8. Camera rules the code must keep
9. Data: what's kept, the takeover, import and export
10. Inventory: the definition of done
11. Where the code lives, and crates
12. For Plenty Core and the Plenty Connect chat
13. Order of work
14. Checks
15. Still open, and bugs in today's app
16. Pictures and where the files go

---

## 1. Read this first

- **Rules that never bend:** no assistant credit anywhere (no `Co-Authored-By`, no session lines, nothing in commits, PRs, notes, files or comments). Commits are made as `Declan Plenty <support@plentysoftware.org>`. Hold new ideas and bugs in `docs/STATUS.md` under Held until Declan says "go". Plain Australian English, "people" never "users". Every document for Declan is named `YYYYMMDD Title X.Y.Z`, with the same as its first line. Commands are exact copy-paste with real values.
- **Outline first** (Standard §17 rule 7): what you'll build, in what order, the crates, how long. Wait for Declan's go. This handover is what the outline is built from.
- **Our own code.** Today's Kotlin is a guide to what the app does. Don't copy it, or any other project's code. Setting keys, file names and the bin's kind must stay exactly as they are (§9).
- **Android first.** No iPhone work, designs or documents.
- **Click-testing** is Declan's, on his Pixel 9a. Run every code check yourself, fully.
- **Pictures:** the mock-ups are in `4-Apps/Camera/Designs/` (listed in §16), drawn in the true black theme, the default. Where a screen has no picture, today's app is the design, as §5 describes. Today's screenshots are on `ci-results` in `screens/shots/`. The emulator there has no Pro tab, because it has no manual control.
- **Calculator set the pattern.** Settings, the bin, Make it yours, first open and the sub-page style follow `plenty-ui` exactly as Calculator does. Where this handover and `plenty-ui` disagree, fix `plenty-ui` first (Standard §17 rule 9).

## 2. Decisions Declan made (14 December 2026)

| Decision | Why |
|---|---|
| **The viewfinder's top bar gets the tab's name as its title**, then Flash · Timer · ⋮ · cog. **Shape and Picture processing move into Quick settings.** | The Standard puts the screen's name on the left. Four icons fit on the smallest phone at the largest text size; today's two text chips wouldn't. Shape shows in the frame itself anyway. |
| **The five settings that work but have no row get rows:** Also save RAW, the phone maker's Portrait and Night, Slow motion speed, Time-lapse speed, Microphone | They're already built. Declan decided earlier that the phone maker's modes are off by default and can be turned on in Settings. Today there's no switch, so Portrait and Night never show. |
| **The camera itself lives in the shell** (Kotlin, CameraX): opening the camera, the live picture, taking photos, filming, the phone maker's modes, Ultra HDR, RAW, HEIC and slow motion | Those are only reachable through Android's Java camera, not from Rust. This is Declan's yes for camera code outside Rust (Standard §17, "Anything else needs Declan's yes"). Rust does every screen and all the picture work (§11). |
| **Three new features go into the rewrite release itself:** spoken framing help, dual exposure and the palm timer (§6) | Declan's call. It's an exception to Standard §19.6, like Calculator's new tools. Build and check everything today's app does first, then add these before release. The release note says both. |
| **The outline go covers the crates** in §11 once they're tested on a real phone | Standard §17 "Our own code". |
| Approved earlier and still standing | No Plenty Connect, no sync and no internet permission. Photo / Video / Scan / Pro (Pro only where the phone allows manual control). Hide what the phone or this version can't do, never grey it out. Location off by default and removed from anything shared. The lock-screen camera sees only that visit's photos. A picture is never lost. Shutter sound forced on in Japan and South Korea. Defaults: JPEG, shutter sound off, location off, "remember" switches off, photos to DCIM, phone maker's modes off. |

## 3. The app: what stays the same

- **Name:** Plenty Camera · home screen "Camera" · Quick Settings tile "Camera"
- **App ID:** `org.plentysoftware.camera` (debug adds `.debug`), with the same release key (alias `plenty-maps`), so it updates in place.
- **Colours:** app #000000 (true black bars) · accent #F5B33A. **Icon:** `Designs/Plenty Camera.svg`, unchanged (six pastel shutter blades on black). Keep the themed one-colour icon (`ic_launcher_monochrome`).
- **Version:** next after 0.3.3. Use **0.4.0 (beta)** unless Declan says otherwise. `VERSION_CODE` must go up.
- **No Plenty Connect, no Other ways to sync, no sharing records.** Nothing for the server. Settings move by Your data and Transfer between devices.
- **Internet:** none. No internet permission.
- **System roles:** the phone's camera (`STILL_IMAGE_CAMERA`, `VIDEO_CAMERA`), answering other apps (`IMAGE_CAPTURE`, `VIDEO_CAPTURE`, with or without `EXTRA_OUTPUT`) and the lock-screen camera (`STILL_IMAGE_CAMERA_SECURE`, `IMAGE_CAPTURE_SECURE`), all as today.

## 4. Today's app against the Standard: every difference and its fix

| # | Where | Today | The rewrite |
|---|---|---|---|
| 1 | Viewfinder top bar | No title. Flash, Timer, a Shape chip ("Full"), a Processing chip ("Medium") and an option chip, then the cog | **Title = the tab's name** ("Photo", "Video", "Scan", "Pro"). Then only what applies: Flash (Photo, Video, Pro) · Timer (Photo, Pro) · ⋮ (opens Quick settings; not on Scan) · cog, always last. Shape and Picture processing are in Quick settings. The mode's option chip moves over the picture (#3). |
| 2 | Quick settings | Opens only with a swipe up. "No swiping" in Accessibility doesn't stop it, and nothing else opens it | **⋮ opens it too** (Standard §5.3: anything a swipe does can be done another way). The swipe up stays. |
| 3 | The mode's choices (Long exposure, Astro, Time-lapse) | A chip in the top bar | A chip over the picture, just above the mode strip: "Smooth water · 8 s", "2 min", "×30". Tap to change; the new choice is spoken. |
| 4 | Mode strip | The chosen mode is accent-coloured text only | The chosen mode has a **filled pill** too, so it reads without colour (as the bottom bar does). The strip scrolls when the modes don't fit. |
| 5 | Bottom bar | The chosen tab's pill is filled in the accent | The pill in the bar's own lighter shade (translucent white on black), with white icon and words. The accent is never on a bar (Standard §5.1). |
| 6 | Quick settings and Just taken | Sheets drawn by the app | Quick settings: the shared quick panel (§12, Plenty Core #1). Just taken: **its own screen** (§5.6), as Calculator's History became one. |
| 7 | Deleting a photo | "Delete this photo?" dialog first | **No question.** It goes straight to the bin with "Moved to the bin · Undo" (Standard §5.3: prefer Undo). The first delete explains the 30 days once. |
| 8 | Scan result card | The app's own card: a filled first button, text buttons, a "Close" line | The shared action card (§12, Plenty Core #2): the kind in the accent, the content, the main step filled in the accent, the rest outlined, ✕ top right (48dp). When a link has a warning, **nothing is filled**. |
| 9 | Scan pages card | "Start again" sits beside Save PDF as a plain button | **Start again** is red text. It clears the pages with "Pages cleared · Undo". |
| 10 | First open | Four pages: Welcome, a privacy page with "I agree, carry on", Bring in a backup, and **"Join your household server?"** (Camera has no Plenty Connect) | **One screen** (`first_open::one_screen`): the icon, "Plenty Camera", the promise, **Start fresh** (main), **Bring in a backup** (outlined), "Read the privacy policy" (opens it in the browser and stays). No Join. |
| 11 | Asking for the camera | "Camera needs the camera" | **"Allow the camera"** · "Plenty Camera needs it to show you the picture and take photos. Nothing leaves your phone." · **Allow camera**. Asked when the viewfinder first opens, never on first open. |
| 12 | Settings main page | A big "⚙ Settings" title on the plain background, no header card | Top bar "Settings" with the search bar in it, then the centred header card (the app's icon, **Camera**, "Photos, videos, scanning and how the buttons work"), then the rows (§7.1). |
| 13 | Settings sub-pages | A back arrow only, then the header card, then the search bar | The page's name and the search bar in the top bar, the header card under them (layout sheet page 5). |
| 14 | Main-page icons | "When Camera opens" uses the ⓘ icon | A clock (`clock`). ⓘ means "explain this" everywhere else. |
| 15 | Photos page | Two "Format" rows (one is a read-only stand-in on Android 8) | One Format row. Where only JPEG is possible, the row shows "JPEG" and can't be tapped. |
| 16 | Picture processing page | The row is called "Level" | **"Processing level"**. "Level" is also the spirit level in Quick settings. |
| 17 | Recycle bin page | Its own style (title in the bar, a bin icon to empty) | `plenty-ui`'s bin: header card, **Bring it back** on each item, **Empty bin** in red at the bottom behind a dialog. |
| 18 | Make it yours | "Light or dark: Follow phone", "True black in dark mode", "Theme colour", "Use the Plenty Apps colours" | `settings::make_it_yours`: Theme (Light / Dark / True black), App colour, Accent, Same colours in every Plenty app; Widgets at the top holding "Add the Quick Settings tile" and the shortcuts note. No Widget style (Camera has no home-screen widget: §12, Plenty Core #4). Style, Corners and Spacing kept, as Plenty Core keeps them. Names under the tabs stays (Camera has a bottom bar). On takeover, keep whatever theme the person had chosen. |
| 19 | About | Privacy is third; Fossify, Tesseract4Android and others are credited | Version (tap to copy) · Made by Plenty Software · GPL-3.0 · Source code · What's new · Credits · **Privacy last**. Credits: CameraX and AndroidX HeifWriter (the shell) and each crate in §11. No Fossify, Tesseract4Android or zxing-cpp unless they're really in the build. |
| 20 | Leftover Plenty Connect screens | Join activities kept in the manifest, closed with a note | Gone. Transfer between devices never offers or takes Plenty Connect details (`everything::offered`). |
| 21 | Pro labels | "White" | **"White balance"**. "Fluoro 4000K" and the other presets keep their words. |
| 22 | Lock-screen viewer | Its own screen: a picture and Previous / Back to camera / Next buttons | The Just taken screen in its locked form (§5.7): back arrow, "1 of 3", swipe or the ‹ › buttons, no actions. |
| 23 | Picture processing levels | Heavy is offered though no model exists yet | **Heavy shows only once a model is there** ("Hide what this version can't do"). Until then the choices are None, Light, Medium. A stored "heavy" is used as Medium. |
| 24 | Shutter colour | White for photos, red to film, accent in Scan | Kept. It's the screen's main action but follows the camera convention people know. On the Plenty Connect chat list as Camera's exception (§12). |

## 5. The screens

**The frame every camera screen shares** (`Designs/20261214 Plenty Camera Photo.png`): the top bar in the app colour (black), edge to edge, curved bottom corners, behind the status bar. Under it the live picture, sized to the chosen shape between the bars. Under that, on black: the mode strip, then the shutter row (the last picture on the left, the shutter in the middle, Switch camera on the right), then the bottom bar (Photo / Video / Scan / Pro, with icon and word, the chosen one with a filled pill). Nothing on the viewfinder screen that isn't needed to take the picture: the shutter must be instant (§8).

### 5.1 Photo (`…Photo.png`)

- **Top bar:** "Photo" · Flash (Auto, On, Off; tap cycles; spoken "Flash: Auto") · Timer (tinted in the accent when set; spoken "Timer: 3 seconds") · ⋮ (Quick settings) · cog.
- **Over the picture:** lens buttons (only the lenses the phone really has, for example 0.5 · 1× · 2; hold and slide to zoom between them, with the zoom shown big while sliding); the focus ring where you tap; grid and spirit level when on; hints ("Move slowly to the right", "Prop it up or use a tripod. A photo can take a few minutes"); a status pill while a run goes on ("Putting it together in the background").
- **Mode strip:** Panorama · Portrait · **Photo** · Night · Astro · Long exposure · Dual exposure (§6.2). Portrait and Night only when "Use the phone's own Portrait and Night" is on and the phone offers them. Swipe the picture sideways or tap a mode.
- **Shutter row:** the last picture (tap: Just taken, §5.6), with a count in an accent badge while photos are still being finished ("2 photos still being finished") · the shutter (tap; hold for a burst when that's on: "12 in the burst") · Switch camera (hidden when the phone has only one side).
- **Gestures:** pinch to zoom, tap to focus, double-tap to switch camera (setting), swipe up for Quick settings, sideways to change mode (off with "No swiping").

### 5.2 Quick settings (`…Quick settings.png`)

The shared quick panel, rising from the bottom over the picture, at most two thirds of the screen, the rest scrolling. Opens from ⋮ or a swipe up; closes with ✕, Back or a tap above it. Not in the lock-screen camera.

- **Title:** "Quick settings" · ✕.
- **Picture processing:** None · Light · Medium (· Heavy once there's a model) as chips. Only on Photo.
- **Shape:** 4:3 · 16:9 · 1:1 · Full. Photo and Pro.
- **Timer:** Off · 3 s · 10 s · **Palm** (new, §6.3). Photo and Pro.
- **Help:** Grid · Level · Add where it was taken (asks for location the first time) · Shutter sound (on and locked where the law needs it, with "Needed in this country" under it).
- **Volume buttons:** Shutter · Zoom · Off.
- **All settings** (accent link) opens Settings.
- Choices last until Camera closes, unless "Remember quick settings" is on.

### 5.3 Video (`…Video filming.png`, `…Time-lapse.png`)

- **Top bar:** "Video" · Flash (Off or On: the torch) · ⋮ · cog. No Timer.
- **Mode strip:** Slow motion (only where the phone films fast) · **Video** · Time-lapse.
- **Filming:** the time in a pill at the top with a red dot ("0:12", or "Paused 0:12"); the shutter becomes Stop; Switch camera becomes **Pause / Resume** (spoken "Pause recording" / "Carry on recording"). Today's code can pause but nothing calls it; like the five hidden settings, the rewrite makes it reachable. Microphone asked for the first time someone films.
- **Time-lapse:** its chip over the picture: Auto · ×5 · ×10 · ×30 · ×120 · Walking. "Prop it up or lean on something steady" while it isn't Walking.
- **Slow motion:** the fastest the phone can film at the chosen Slow motion speed (§7.4), slowed down to play at 30 pictures a second; if that fails, the recording is kept as filmed.

### 5.4 Scan (`…Scan code found.png`, `…Scan link warning.png`)

- **Top bar:** "Scan" · cog.
- **Mode strip:** **Auto** · Codes · Documents · Text (Start Scan in sets which opens first).
- **Over the picture:** a reticle; **From a photo** (bottom left, 48dp) picks a picture to read.
- **Shutter row:** the last picture · the shutter (in the accent; hidden in Codes, where the live picture is read by itself) · **Torch** in place of Switch camera.
- **A code found:** the action card (§4 #8). Each kind keeps today's words and steps:
  - Link: the real site big, the whole address under it, any warning in words (not https; a number, not a name; look-alike letters; a sign-in in the address; very long). **Open** (main) · Copy · Share. With a warning: **Open anyway** and Copy, both outlined. "Open safe links straight away" skips the card for an https link with nothing odd about it.
  - Wi-Fi network: name and password · **Connect** (Android 11 and up, not WEP) · Copy password (kept out of the clipboard preview).
  - Contact: name, phone, email, organisation · **Add contact** · Copy.
  - Event: title, place · **Add to calendar** · Copy.
  - Place: label or coordinates · **Show on map** · Copy.
  - Email address · **Write email** · Copy. Phone number · **Call** · Copy. Text message · **Write message** · Copy.
  - Could be a member card: the number in groups of three and the barcode type ("EAN-13") · **Add to Wallet** (when Plenty Wallet is installed) · Copy.
  - Anything else (Text): the text · **Copy** · Share.
- **Documents:** each page is found, straightened and cleaned (black and white for text, cleaned-up colour otherwise), then the card "3 pages" · "Add more pages, or save them as one PDF." · **Save PDF** · Add a page · Start again (red, §4 #9). Up to 20 pages ("That's the most pages for one document"). Saved: "PDF saved" · "SCAN_20261214_103000.pdf is in Documents/Scans." · **Open** · Share · Done.
- **Text:** the words read, joined where only the page's width broke them · **Copy** · Share · Send to Notes (when Plenty Notes is installed).
- **Problems, in words:** "Couldn't read that" · "No code found in that picture" · "No words found".

### 5.5 Pro (`…Pro.png`)

Only on phones that allow manual control.

- **Top bar:** "Pro" · Flash · Timer · ⋮ · cog.
- **Mode strip:** **Photo** · Video.
- **The panel over the top of the picture:** five tabs, each showing its value: Brightness · ISO · Shutter · Focus · White balance. The open one has a filled pill. Under them, the slider for the open one and **Auto** (accent) to hand it back. Each starts on Auto; you take over only what you touch. Shutter shows "1/125", "0.5"", "4""; Focus "12 cm" or "Far"; White balance Auto, Daylight 5200K, Cloudy 6500K, Shade 7500K, Fluoro 4000K, Tungsten 2850K. A tap to focus hands focus back to Auto for that spot.

### 5.6 Just taken (new screen) (`…Just taken.png`)

Opens from the thumbnail. A sub-screen:

- **Top bar:** back arrow · "Just taken" · Share (place removed when that's on) · Delete (to the bin, with Undo: §4 #7) · ⋮ (Edit, Favourite on Android 11 and up).
- The picture, big, in a rounded card. Swipe sideways through what was taken **in this visit** (since Camera opened).
- A line under it: "Today, 10:30 am · 12 MP · JPEG · 2 of 2 from this visit" (region format).
- **Send to:** chips for the Plenty apps that are installed (Plants · Notes · Warranty · Recipes); the place is always removed. None installed: the row hides.
- **Open in Gallery** (main, full width, accent). Without a gallery app: "No gallery app found".
- Nothing taken yet: the thumbnail opens Plenty Gallery (or the phone's gallery).

### 5.7 The lock-screen camera

The same screens, with no cog, no ⋮, no Quick settings, no Scan and no Pro (Photo and Video only). Settings never open. The thumbnail opens Just taken in its **locked form**: back arrow · "1 of 3" · the picture · ‹ › and swipe. No Share, Delete, Edit, Send to or Gallery. It shows only that visit's pictures, kept in memory only, and forgets them when the phone is unlocked, when Android closes Camera, or five minutes after the last picture.

### 5.8 Answering another app

When another app asks for a photo or video (Wallet, Plants, a profile picture), Camera opens on that tab with no Scan or Pro, takes one, and hands it back: to the place the app gave, or a small picture inside the answer when none was given.

### 5.9 First open (`…First open.png`) and Allow the camera (`…Allow the camera.png`)

- The icon, "Plenty Camera", and: "Your photos, videos and scans stay on this phone. Nothing is sent anywhere, and there are no ads or tracking. Where a photo was taken is only added if you turn it on."
- **Start fresh** · **Bring in a backup** · "Read the privacy policy".
- Then straight to Photo, where the camera is asked for with the card in §4 #11. The microphone is asked for the first time someone films; location the first time "Add where it was taken" is turned on; Nearby devices the first time a Bluetooth microphone is chosen.

### 5.10 Tile and shortcuts (shell)

- **Quick Settings tile:** "Camera", opens the app.
- **Icon shortcuts:** Record video · Scan. Keep the shortcut ids `video` and `scan`, and the action `org.plentysoftware.camera.SCAN`, so pinned shortcuts keep working.
- No home-screen widget, as today.

## 6. New in the rewrite release

Build after the rest checks out against the inventory (§13). Each follows the rules in §8: hidden where the phone can't do it, and never slowing the shutter.

### 6.1 Spoken framing help

- **Setting:** Settings › Photos › Help while framing › **Spoken framing help** (switch, off). Line: "Says where faces are and when the picture is level". ⓘ: "Camera speaks while you line up a photo, which helps if you can't see the screen well. It uses the phone's own speech, and nothing is sent anywhere."
- **What it says**, on Photo and Pro, at most every two seconds and only when something changes: "One face, centred" · "Two faces" · "Face near the left edge" · "No faces" · "Level" (when the spirit level settles) · "Too dark" (when the camera says so). When TalkBack is on, it speaks through TalkBack instead of over it.
- **Where it comes from:** the camera's own face finding (Camera2's face statistics, through the shell), so no model and no download. Hidden on phones whose camera can't find faces.
- Key: `plenty_camera_framing_help` (it already exists, default false).

### 6.2 Dual exposure

- **A Photo mode** at the end of the strip: "Dual exposure". Hint: "Take the first picture".
- **First tap:** takes the first picture. It then lies over the live picture at half strength. Hint: "Line up the second picture". A ✕ chip over the picture starts again.
- **Second tap:** takes the second picture and blends the two, the lighter of each pixel winning (like film), in the background. The two pictures are kept too only when "Keep the original too" is on.
- Works with either camera, and switching camera between the two is allowed (a face over a landscape).
- Saved as one picture, named `IMG_…_DUAL.jpg` (or the chosen format).

### 6.3 Palm timer

- **A Timer choice:** Off · 3 s · 10 s · **Palm**, in Quick settings and on the Timer button's cycle. Only on the front camera; on the back camera Palm acts as 3 s.
- With Palm set, show a palm to the front camera and hold it still: a 3-second countdown starts, with the big numbers today's timer uses. Hint while waiting: "Show your palm to start".
- **Where it comes from:** a small hand-finding model built into the app (§11), run only while Palm is set and the camera is open. Nothing is downloaded.
- Value `palm` for `plenty_camera_timer` (already allowed in the settings file's rules).

## 7. Settings

### 7.1 The main page (`…Settings main page.png`)

Built by `plenty-ui`'s shared main page, in the fixed order. Top bar: back arrow, "Settings", search bar "Search settings". Then the header card: the app's icon, **Camera**, "Photos, videos, scanning and how the buttons work". No words under rows. Icons in the accent. › on rows that open a page.

1. ~~Plenty Connect~~: none
2. **Your data · Recycle bin.** Backups is hidden: Camera keeps only settings, and its photos are in the phone's own camera folder. (Calculator kept Backups because it holds people's sums.)
3. **Camera** (label): **Photos** (`cam photo`) · **Picture processing** (sparkle) · **Models** (tune) · **Videos** (`cam video`) · **Scanning** (`cam scan`) · **Buttons and gestures** (volume keys) · **When Camera opens** (`clock`) · **Where photos are saved** (`cam gallery`)
4. ~~Notifications~~: hidden, none
5. **Permissions**: Camera, Microphone, Location, Nearby devices (Storage on Android 8 and 9), each with today's reason
6. **Look and feel** (label): **Make it yours · Accessibility · Language and region · Format**
7. **Privacy and security**
8. ~~Advanced~~: none
9. **Help and About** (label): **Help · Send feedback · About**

### 7.2 Photos (`…Settings Photos.png`)

Header: "Photos" · "The size and quality of your photos, and how the lenses and selfies work".

| Section | Row | Values · default | Key | ⓘ / short line |
|---|---|---|---|---|
| Pictures | Format | JPEG / Ultra HDR / HEIC · **JPEG** (Ultra HDR only where the phone has it; HEIC from Android 9) | `plenty_camera_photo_format` (`jpeg`, `ultrahdr`, `heic`) | Today's words, updated: "JPEG opens everywhere. Ultra HDR keeps extra brightness for HDR screens. HEIC makes smaller files." |
| | Also save RAW (**new row**) | switch · **off** | `plenty_camera_also_raw` | Line: "A DNG beside each photo, for editing". Hidden where the camera can't make RAW. Ignored with Ultra HDR and the phone maker's modes (the ⓘ says so). |
| | Photo size | Usual (about 12 MP) / Full size (N MP) · **Usual** | `plenty_camera_photo_size` | Only when the sensor is over 13 MP. |
| | Quality | Good / Better / Best · **Better** | `plenty_camera_photo_quality` (1, 2, 3) | "Higher quality makes bigger files." |
| Lenses and selfies | Switch lenses when zooming | switch · **on** | `plenty_camera_switch_lenses` | Only with more than one back lens. |
| | Mirror selfies | switch · **on** | `plenty_camera_mirror_selfies` | Only with a front camera. |
| | Light the screen for selfies | switch · **on** | `plenty_camera_screen_flash` | Only with a front camera. |
| Help while framing | Spoken framing help (**new**, §6.1) | switch · **off** | `plenty_camera_framing_help` | |
| | Why are some options missing? | — | — | Today's words. |

### 7.3 Picture processing (`…Settings Picture processing.png`)

Header: "Picture processing" · "How much work goes into a photo after you take it. It happens on this phone, in the background."

| Section | Row | Values · default | Key |
|---|---|---|---|
| After the shutter | Processing level | None / Light / Medium (/ Heavy once a model exists) · **Medium** | `plenty_camera_processing` |
| | Never make me wait | switch · **on** | `plenty_camera_never_wait` |
| | Keep the original too | switch · **off** | `plenty_camera_keep_original` |
| The phone maker's modes | Use the phone's own Portrait and Night (**new row**) | switch · **off** · line "Off: Camera uses only its own code" · ⓘ "Some phones have their own Portrait and Night. They're closed code from the phone's maker, so they're off unless you turn them on." Hidden when the phone has neither. | `plenty_camera_own_modes` |

Note at the foot: "The number on the thumbnail is how many photos are still being finished."

### 7.4 Videos

Header: "Videos" · "Resolution, frame rate and sound for video".

| Section | Row | Values · default | Key |
|---|---|---|---|
| Recording | Resolution | only what the phone records: 4K / 1080p / 720p · **1080p** | `plenty_camera_video_resolution` |
| | Frames per second | 30 / 60 · **30** | `plenty_camera_video_fps` |
| | HDR video | switch · **off** (only where the phone films 10-bit HDR) | `plenty_camera_hdr_video` |
| | Format | shows H.264, or H.265 HDR when HDR video is on; can't be tapped | — |
| Slow motion and time-lapse (**new rows**) | Slow motion speed | 120 / 240 pictures a second, only the ones the phone can do · **120** | `plenty_camera_slow_fps` |
| | Time-lapse speed | ×10 / ×30 · **×10** · line "What Auto means on the Time-lapse chip" | `plenty_camera_timelapse_default` (`auto` and `x10` mean ×10, `x30` means ×30) |
| Sound (**new row**) | Microphone | The phone / A USB microphone / A Bluetooth microphone · **The phone**. USB and Bluetooth show only while one is connected; Bluetooth asks for Nearby devices | `plenty_camera_microphone` (`phone`, `usb`, `bluetooth`) |
| | Why are some options missing? | — | — |

### 7.5 Models

Header: "Models" · "The models behind the heavier picture processing". Today's note: "There are no models yet. They arrive with Heavy processing in a later version, and nothing is downloaded until you choose it." The palm model (§6.3) is part of the app, not listed here.

### 7.6 Scanning

Header: "Scanning" · "Codes, documents and text. Everything is read on this phone."
- Scan › **Start Scan in**: Auto / Codes / Documents / Text · **Auto** · `plenty_camera_scan_mode`. ⓘ "What Scan does when you open it. Auto looks for codes, then pages, then text."
- Scan › **Open safe links straight away**: switch · **off** · `plenty_camera_scan_open_links`. Today's ⓘ.
- Note: "Scanned pages are made into a PDF in Documents/Scans. Nothing is sent anywhere."

### 7.7 Buttons and gestures

Header: "Buttons and gestures" · "Volume buttons, Bluetooth buttons and touch gestures."
- Volume buttons: Shutter / Zoom / Off · **Shutter** · `plenty_camera_volume_keys`
- Bluetooth shutter buttons: switch · **on** · `plenty_camera_bluetooth_shutter` (also the headset button)
- Hold the shutter for a burst: switch · **on** · `plenty_camera_hold_burst`
- Double-tap to switch camera: switch · **on** · `plenty_camera_double_tap_flip` (only with both cameras)

### 7.8 When Camera opens

Header: "When Camera opens" · "What Camera starts with each time."
- Remember quick settings: switch · **off** · `plenty_camera_remember_quick`
- Remember the last tab: switch · **off** · `plenty_camera_remember_mode`
- Note: "The lock-screen camera and other apps asking for a photo always start fresh."

### 7.9 Where photos are saved

Header: "Where photos are saved" · "The folder your photos and videos go into."
- Folder: shows "DCIM/Camera" or the chosen folder's name; tap opens the system folder picker · `plenty_camera_save_folder` (**this phone's own**: `phoneOnly`)
- Use the usual folder: shows only when a folder is chosen
- Note: "Scanned PDFs go in Documents/Scans."

### 7.10 The shared pages, as they apply here

- **Your data:** Choose what to export (tick boxes: **Settings**) · Choose what to import · **Transfer between devices** · On this phone: What's stored · Reset all settings (red). No Plenty Connect details anywhere.
- **Recycle bin:** deleted photos, each brought back to the camera folder (or the chosen one) whole. 30 days.
- **Make it yours:** §4 #18. Widgets: "Add the Quick Settings tile" and the shortcuts note ("Hold the Camera icon for Record video and Scan").
- **Privacy and security:** App lock · Hide from screenshots · then **Pictures:** Add where photos were taken (switch, off; asks for location) · Remove the place when sharing (switch, **on**) · the note "Photos, videos and scans never leave this phone. Camera has no ads and doesn't track you. It has no accounts and sends nothing anywhere." · Our promise. App lock never applies to the lock-screen camera (it's already behind the phone's lock and shows nothing older).
- **Language and region / Format:** shared. Dates and times on Just taken follow them.
- **Help:** the repo's `#help`. **Send feedback:** shared. **About:** §4 #19.

## 8. Camera rules the code must keep

- **The shutter is instant.** The live picture is drawn by the shell straight from the camera, never copied through Rust. A tap reaches the camera before anything else happens; saving and processing run after, in the background. Nothing new on the viewfinder screen may add work before the picture is taken.
- **Never make me wait:** when pictures pile up faster than they're finished, the next ones use Light so the camera is always ready. The thumbnail badge counts what's still being finished.
- **A picture is never lost.** If processing fails (out of memory, an unreadable file), save the picture exactly as the camera made it. Ultra HDR pictures are always saved as made (tidying would lose the extra brightness). Pictures bigger than the Light limit are saved as made.
- **Levels:** None keeps exactly what the camera made. Light tidies colour, contrast and adds a gentle sharpen. Medium also merges a burst before Light. Heavy needs a model and isn't shown until there is one.
- **Bursts:** hold the shutter, up to 20 pictures. Each is scored for sharpness; the sharpest is the cover. Names: `IMG_20261214_103000_BURST001.jpg`, the cover `…_BURST001_COVER.jpg` (the name gallery apps know).
- **File names:** `IMG_YYYYMMDD_HHMMSS.jpg` (`_2`, `_3` when two land in the same second), `VID_…`, `SCAN_….pdf`; RAW beside its photo under the same name `.dng`.
- **Long exposure:** Smooth water (averaged) 4, 8 or 15 s; Light trails (lightest wins) 8, 15 or 30 s. **Astro:** Auto (2 min), 1, 2, 3 or 4 min, joined and brought up two stops. **Panorama:** move slowly to the right; a picture every half picture-width of turning; up to the most pictures in one sweep as today; joined on a cylinder and trimmed of black edges. If joining fails, every picture is kept as taken. Up to 60 pictures in a run.
- **Time-lapse:** one picture every speed ÷ 30 s, never faster than the camera keeps up; plays at 30 pictures a second; 1080p at most. Walking takes a picture every half second at ×8.
- **Hide, never grey:** every lens, size, format, mode and row is shown only when the phone and this version can do it (`Capabilities`: lenses, the main lens first, the ultra-wide by zooming below 1, video sizes 720p / 1080p / 4K the camera really records, high speed, 10-bit HDR, Ultra HDR, RAW, manual control, the phone maker's modes, face finding).
- **Location:** looked at only at the moment of the shutter, never tracked. Removed from every copy that leaves Camera when "Remove the place when sharing" is on (Send to always removes it). The copy on the phone keeps it.
- **Shutter sound:** forced on where the law needs it (Japan, South Korea), by the phone's region.
- **The front camera has no flash:** "On" lights the screen white for the moment of the picture.
- **Scan reads on the phone.** Never fetches a link to check it.

## 9. Data: what's kept, the takeover, import and export

**What today's app keeps** (the takeover reads these once, checks them, and moves them into Plenty Core's store):

| Where | Holds | Kept? |
|---|---|---|
| Shared preferences file `Prefs` | Every `plenty_camera_*` key in §7, plus the quick-settings keys (`_shape`, `_timer`, `_flash`, `_grid`, `_level`, `_location`, `_shutter_sound`), `_last_tab`, `_last_photo_mode`, `_last_video_mode`, `_models_checked`, and the shared Plenty settings (theme, colours, accessibility, region, format, app lock) | Yes, every key, values as today |
| Keys with no use yet: `plenty_camera_motion_photos`, `_auto_level`, `_stabilisation`, `_stereo`, `_wind_noise`, `_scan_auto_capture` | Defaults only; nothing reads them | Carry them across unchanged; no rows (not built) |
| `filesDir/bin_photos/<id>` and the shared bin's entries of kind `photo` (data `{"file","name","mime"}`) | Deleted photos waiting 30 days (512 MB a photo at most) | Yes: Plenty Core's bin takeover; keep the kind `photo` so they can be brought back |
| The chosen folder's persisted permission | Write access to the chosen folder | Kept by Android (same app ID); check it's still ours on first open, else fall back to DCIM/Camera and say so once |
| The lock-screen visit's list | In memory only | Nothing to carry |
| `assets/tessdata/eng.traineddata` and its copy in app storage | Tesseract's English model | Not carried; delete the old copy if the new text reader doesn't use it |

- **Settings file:** the shared readable JSON. `plenty_camera_save_folder` and `plenty_camera_models_checked` are **`phoneOnly`** (today they're marked `protect`, which is the wrong rule: §15). No setting is `protect`ed: none is a security setting.
- **Rules a settings file must pass** (anything else is ignored): Format `jpeg`, `ultrahdr`, `heic`, `avif`; Photo size `default`, `12mp`, `full`; Processing `none`, `light`, `medium`, `heavy`; Resolution `4k`, `1080p`, `720p`; Video format `h264`, `h265`, `av1`; Stabilisation `off`, `standard`, `extra`; Time-lapse `auto`, `x10`, `x30`; Microphone `phone`, `usb`, `bluetooth`; Scan mode `auto`, `codes`, `documents`, `text`; Volume keys `shutter`, `zoom`, `off`; Shape `4:3`, `16:9`, `1:1`, `full`; Timer `off`, `3`, `10`, `palm`; Flash `auto`, `on`, `off`; Last tab `photo`, `video`, `scan`, `pro`; Last photo mode `panorama`, `portrait`, `photo`, `night`, `astro`, `long` (add `dual`); Last video mode `slow`, `video`, `lapse`; Quality 1 to 3; Frames per second 30 or 60; Slow motion 120 or 240.
- **The app's own export format stays readable both ways:** `plenty-camera-YYYY-MM-DD-HHmm.json`, `{"app":"camera","version":1,"settings":{…}}`. Import refuses files over 1 MB and anything that isn't Camera's ("That isn't a Plenty Camera settings file.") and says what it did ("Brought in 34 settings."). Old files must import into the new app, and new files into 0.3.3 (new keys such as `dual` are simply ignored there).
- **Photos, videos and PDFs** live in the phone's own folders (DCIM/Camera or the chosen one; Documents/Scans). They're never in Your data, never in a settings file and never sent anywhere.

## 10. Inventory: the definition of done

Copy this into `docs/REWRITE.md` and tick each one off against the new app.

**Screens:** Photo (every mode) · Quick settings · Video (filming, Slow motion, Time-lapse) · Scan (each kind of code, Documents and the PDF card, Text, From a photo, the link warnings) · Pro (photo and video) · Just taken (and its locked form) · the lock-screen camera · answering another app · Allow the camera · First open · Settings and every page in §7 · Recycle bin.

**Features (the website listing, checked against the code):**
- [ ] Photo, Video, Scan, Pro tabs; Pro only where manual control is allowed
- [ ] Quick to the shutter: zoom, tap to focus, timer, grid, level, flash, shape; shutter from the volume keys, a Bluetooth button or the headset button
- [ ] Reads the phone: real lenses only, hold and slide to zoom, sizes and modes found on the phone, hidden not greyed
- [ ] Modes: Panorama, Portrait and Night (phone maker's, when on), Astro, Long exposure (Smooth water, Light trails), Slow motion, Time-lapse (with Walking)
- [ ] Picture processing None, Light, Medium (Heavy later); Never make me wait; Keep the original too; never lose a picture
- [ ] Bursts with the sharpest as the cover; burst merge in Medium
- [ ] Formats: JPEG, Ultra HDR, HEIC; RAW (DNG); H.264, HDR video (H.265 10-bit)
- [ ] Scan: QR codes and barcodes with the right next step for each kind, link checks, Wi-Fi, contact, event, place, email, phone, message, member card to Wallet; pages straightened and cleaned into a PDF; text read, copied, shared, sent to Notes; From a photo
- [ ] Lock-screen camera with only that visit's photos
- [ ] Default camera; answers other apps' photo and video requests
- [ ] Private: location off by default and removed when sharing; nothing downloaded; no internet permission
- [ ] Send to Plants, Notes, Warranty, Recipes; Share; Edit; Favourite; Open in Gallery; delete to the bin with Undo
- [ ] Shutter sound forced on in Japan and South Korea; screen flash for selfies; mirror selfies
- [ ] Microphone choice: phone, USB, Bluetooth; pause and carry on while filming
- [ ] Quick Settings tile; Record video and Scan shortcuts
- [ ] The shared parts: Your data (settings export and import), Transfer between devices, Recycle bin, Permissions, Make it yours, Accessibility, Language and region, Format, Privacy and security (App lock, Hide from screenshots), Help, Send feedback, About
- [ ] For tinkerers: settings as readable JSON, What's stored
- [ ] **New rows:** Also save RAW · Use the phone's own Portrait and Night · Slow motion speed · Time-lapse speed · Microphone
- [ ] **New features:** Spoken framing help · Dual exposure · Palm timer

**Permissions:** Camera; Microphone (asked when first filming); Location (only for "Add where it was taken"); Nearby devices (only for a Bluetooth microphone); storage on Android 8 and 9 only. No internet.

**Notifications:** none.

## 11. Where the code lives, and crates

**The shell (Kotlin, Declan's yes, 14 December 2026)** keeps only what Android's Java camera alone can do, as small as possible, each piece handing straight to Rust:
- Opening the camera and the live picture (CameraX `PreviewView` under the Rust screen), taking photos, bursts, video recording and pause, the torch, zoom, focus and metering, Pro's manual controls (Camera2 interop).
- The phone maker's modes (CameraX Extensions), Ultra HDR, RAW (`DngCreator`), HEIC (`HeifWriter`), slow motion (Camera2 high-speed recording and the copy that slows it down), the time-lapse encoder (MediaCodec and MediaMuxer).
- The camera's own face finding (for framing help) and Android's speech (`TextToSpeech`).
- Reading what the phone can do (the facts behind `Capabilities`), sensors (spirit level, panorama turning), one location fix at the shutter, MediaStore saving and the folder picker, the lock-screen window flags.
- System roles (camera, secure camera, capture intents), the tile and shortcuts.

**Rust** does everything else: every screen, the settings and takeover, Capabilities' rules (what to show), picture processing (Light, Medium's burst merge, burst sharpness), Long exposure and Astro stacking, panorama joining, dual exposure, page finding and straightening, the PDF, code reading and what each code means, link checks, text reading, removing the place from shared copies, the palm model, the Just taken and lock-screen visit lists, and the bin.

**Crates** (candidates: test each on the Pixel 9a, run `cargo deny`, credit each in About and the README, name them in the outline):

| Job | Crate | Licence | Notes |
|---|---|---|---|
| QR codes and barcodes | `rxing` | Apache-2.0 | Pure Rust. Must read every kind today's zxing-cpp reads (QR, EAN, UPC, Code 128, Code 39, Data Matrix, PDF417, Aztec). Use Plenty Core's reader if it already has one (Wallet, Files). |
| Text reading | `ocrs` (pure Rust), compared with Tesseract through `leptess` (wraps the C++ library) | MIT / Apache-2.0; `leptess` MIT, Tesseract Apache-2.0 | Standard §17 names an OCR crate. Pick by accuracy on receipts and printed pages on the Pixel 9a. The outline says if the choice wraps C++. Share with Recipes and Budget through Plenty Core. |
| PDF from scanned pages | `pdf-writer` | MIT or Apache-2.0 | One page per picture, A4-proportioned as today. |
| Pictures: decode, resize, the maths | `image`, `zune-jpeg`, `fast_image_resize` | MIT or Apache-2.0 (zune also Zlib) | Light, stacking, panorama, page cleaning and dual exposure are our own maths on top. |
| Saving JPEG | `jpeg-encoder` | MIT or Apache-2.0 | Or the shell's encoder if it's faster on the phone. The outline says which. |
| Photo details (EXIF): copy onto tidied pictures, remove the place | `little_exif` | MIT or Apache-2.0 | Must remove every GPS tag today's code removes. |
| The palm model, and later Heavy's models | `tract` or `rten` | MIT or Apache-2.0 | Pure Rust. The palm model must have a licence that fits GPL-3.0 (an Apache-2.0 hand-finding model is fine); built into the app, a few MB at most. |
| JSON (export, import) | `serde`, `serde_json` | MIT or Apache-2.0 | Already in Plenty Core. |

## 12. For Plenty Core and the Plenty Connect chat

**Plenty Core first (Standard §17 rule 9), because other apps need them too:**
1. `plenty-ui` **quick panel**: a panel rising from the bottom over the screen, with a title and ✕, chip rows and switch rows, at most two thirds of the screen, scrolling; closes on ✕, Back or a tap outside. (Camera's Quick settings now; Gallery's and Music's sheets later.)
2. `plenty-ui` **action card**: a card over a live view: a kind label in the accent, a big line, a smaller line, an optional warning box, buttons (one filled main, the rest outlined, or all outlined), ✕. (Camera's Scan; Wallet, Plants and Warranty scanning.)
3. **A live camera view under a Rust screen:** the shell's camera surface drawn below `plenty-ui`, with the bars and controls over it and touches passed through to the picture. Wallet, Plants, Warranty, Budget and Files scan too, so this belongs in Plenty Core's shell, with Camera's own camera bridge (§11) built on it.
4. `settings::make_it_yours`: **Widget style only when the app has a home-screen widget.** A tile and shortcuts alone (Camera) show the Widgets section without Widget style.
5. **Bottom bar:** the chosen tab's pill is the bar's own lighter shade, never the accent, including on a black bar.
6. **Bin takeover** of the kind `photo` with its files in `filesDir/bin_photos/`.
7. **Speech** (`TextToSpeech`) as a shell bridge, if Plenty Core hasn't one: Camera's framing help now, others later.

**For the Plenty Connect chat** (it owns the Standard, the layout sheet and the listings):
1. Standard §5.1: Camera's Flash and Timer are the app's own screen icons in the top bar (like Calculator's History), before ⋮.
2. Standard §5.1: Camera's shutter keeps the camera convention (white, red to film, accent in Scan) as its main action. Note the exception.
3. Standard §17, the shell list: add "the camera itself for Plenty Camera (CameraX)", Declan's yes, 14 December 2026.
4. Standard §19.6: note Declan's exception for Plenty Camera (spoken framing help, dual exposure and the palm timer in the rewrite release).
5. Standard §8 and layout sheet page 4: Backups is hidden in apps that keep no people's things (Camera, settings only).
6. Standard §18: Camera's "Built on" becomes "New code on Plenty Core; CameraX in the shell" once 0.4.0 is out.
7. `apps.py` and the website listing at release: add dual exposure, the palm timer, spoken framing help, RAW and the microphone choice to Camera's features.

## 13. Order of work

1. **Outline** to Declan (crates, order, time); wait for go.
2. **Plenty Core gaps** in §12 first, each with tests, in a new Plenty Core release.
3. **The camera bridge** in the shell: open, preview, photo, burst, video, torch, zoom, focus, Capabilities' facts. Check the shutter time on the Pixel 9a against 0.3.3 before going on (§14).
4. **Photo and Video** screens, lens buttons, gestures, Quick settings, the timer, saving, the thumbnail and Just taken.
5. **Picture work:** levels, Never make me wait, bursts, RAW, Ultra HDR, HEIC, location and its removal.
6. **The modes:** Panorama, Astro, Long exposure, Time-lapse, Slow motion, the phone maker's Portrait and Night.
7. **Pro.**
8. **Scan:** codes and their cards, Documents and the PDF, Text, From a photo.
9. **Settings**, every page in §7, and the lock-screen camera and answering other apps.
10. **Data:** the takeover (§9), export and import both ways, the bin, Transfer between devices.
11. **Shell:** tile, shortcuts.
12. **Check against the inventory (§10)** with every check green, before anything new.
13. **The new features** (§6): spoken framing help, dual exposure, the palm timer.
14. **Release 0.4.0 (beta)** when every check passes. Release note: "Rewritten in Rust on Plenty Core. Everything is where it was, with three new things: Dual exposure, a palm timer for selfies, and spoken framing help. Settings now has switches for RAW, the phone's own Portrait and Night, the microphone and the slow-motion and time-lapse speeds." Then the wrap-up, STATUS and the card.

## 14. Checks

- **Unit tests** for every piece of logic, with today's tests as a guide to the cases (not copied): lens picking, what each code means and the link checks, panorama sums and joining, stacking, burst sharpness and merge, Pro's values and words, the settings rules, the shutter-sound law, Light's colour sums, the time-lapse sums (including `x30` meaning ×30), and the takeover.
- **Build, screens** (all six: phone, small phone, tablet, sideways, large text, dim dark). Read every screenshot, because this is Camera's first release on Plenty Core. The emulator has no manual control, so Pro is checked on the phone.
- **Shutter check:** on the Pixel 9a, the time from tap to picture, and between pictures with Never make me wait, is no slower than 0.3.3. Write the numbers in STATUS.
- **Takeover test:** install 0.3.3, change settings on every page, choose a folder, put two photos in the bin, take a burst; update to the new app; every setting, the folder and the bin are there, and the bin's photos come back whole.
- **Lock-screen test:** over the lock screen, only that visit's photos show, no cog, no ⋮, no Scan or Pro; after unlocking, the next visit starts empty.
- **No household check** (nothing syncs).
- **Accessibility:** every icon and control spoken (flash, timer, lens buttons "Zoom to 2", shutter "Take photo" / "Start recording" / "Stop recording" / "Scan", the thumbnail and its count, Pro's values); 48dp targets; contrast in all three themes; nothing cut off at the largest text; "No swiping" stops the sideways swipe and ⋮ still opens Quick settings.

## 15. Still open, and bugs in today's app

**Still open (Declan's to decide; none blocks the outline):**
- **The thumbnail** opens Just taken today (today's STATUS asks whether it should go straight to Gallery). This design keeps Just taken, as its own screen with Open in Gallery as the main button. Say if it should open Gallery instead.
- **PhotonCamera's approach** (today's STATUS, "before 0.4"): the rewrite's processing is our own Rust. Heavy and its models wait for the release after.

**Bugs found in today's app (0.3.3)**, for Held. Today's app gets fixes only. Each is fixed in the rewrite anyway, so fix them in Kotlin only on Declan's go:
1. First open asks to join a household server, though Camera has no Plenty Connect.
2. Quick settings opens only with a swipe up, so it can't be reached any other way.
3. There's no switch for the phone maker's Portrait and Night, so they never show. There's no row for RAW either, though 0.3.1 lists RAW as released.
4. Time-lapse speed `x30` is never read as ×30 (the code looks for `30`).
5. The chosen folder is marked `protect` instead of `phoneOnly`.
6. Heavy is offered with no model behind it.
7. Video can pause in the code, but there's no button for it.

## 16. Pictures and where the files go

**Declan puts these in the inbox:**
- This handover → `/srv/plenty-inbox/4-Apps/Camera/Handovers/`
- The pictures below → `/srv/plenty-inbox/4-Apps/Camera/Designs/`
- `20261212 Plenty Camera rewrite handover 1.2.0.md` → `/srv/plenty-inbox/9-Old/` (the build session does this, updates the card and adds a line to `Inbox-log.md`)

**The pictures** (390 px wide at 2×, true black theme):

| Picture | Shows |
|---|---|
| `20261214 Plenty Camera Photo.png` | Photo: title, Flash · Timer · ⋮ · cog, real lenses, mode pill, Dual exposure in the strip, the badge (§5.1) |
| `20261214 Plenty Camera Quick settings.png` | The quick panel with Picture processing, Shape and the Palm timer (§5.2) |
| `20261214 Plenty Camera Video filming.png` | Filming: time pill, Stop, Pause (§5.3) |
| `20261214 Plenty Camera Time-lapse.png` | A mode's choice chip over the picture (§4 #3) |
| `20261214 Plenty Camera Scan code found.png` | The action card for a link (§5.4) |
| `20261214 Plenty Camera Scan link warning.png` | A link with a warning: nothing filled (§5.4) |
| `20261214 Plenty Camera Pro.png` | Pro's panel, "White balance" (§5.5) |
| `20261214 Plenty Camera Just taken.png` | Just taken as a screen (§5.6) |
| `20261214 Plenty Camera First open.png` | First open, one screen (§5.9) |
| `20261214 Plenty Camera Allow the camera.png` | Asking for the camera (§4 #11) |
| `20261214 Plenty Camera Settings main page.png` | The main page in the fixed order (§7.1) |
| `20261214 Plenty Camera Settings Photos.png` | A sub-page, with Also save RAW and Spoken framing help (§7.2) |
| `20261214 Plenty Camera Settings Picture processing.png` | Processing level and the phone maker's modes (§7.3) |

The live design canvas these came from is Declan's, in the design chat ("Plenty Camera design").
