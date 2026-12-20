# Plenty Camera status

**Released:** 0.22.0 (beta, 19 Dec 2026) on Plenty Core 0.33.0, from `main` 1aecc95; family key checked; F-Droid and website updated. Fallback 0.21.1. Earlier history is in git and the inbox card.

## Working on: 0.23.0 (UI round, outcome letter 1.1.0), branch `ui-0230`

**Part one, on Core 0.33.0: green on d891cb6** (Build 50563130156, Screens 50563132691, all six screens). Fixed after the phone check: frames read on their own thread (01fabb9); Long exposure and Night on quick photos (d891cb6).

**Phone check (20 Dec, debug build; values read from the camera service):**
- Pixel 3a, one back lens: zoom 1–7, no lens buttons; a 600 px slide gave 2.16×, back down to 1×; the zoom kept through tab changes; swipe-up does nothing, ⋮ opens Quick settings.
- Pro: ISO by hand → metered shutter; shutter by hand → Auto ISO; Auto and leaving Pro give the camera its own exposure back. Astro: 3.94 s frames at ISO 433, focus far, 5 frames in 2 min, saved. Night: 8 photos in 2.6 s, lined up, saved. Long exposure: 16 photos in 8 s, saved. Java memory steady (12–40 MB).
- Found and fixed: frames read on the screen's thread stayed in Java's memory (out of memory in minutes, then photos failed; Scan had it too). Core's `with()` leak itself is fixed in Core 0.34.0 (track C).
- Found: with a shutter set by hand, a photo waits behind the live picture's queued frames (1 s frame ≈ 8 s), so only Astro uses real long frames (decided 20 Dec).
- Pixel 9a (`.debug` only, no photo, uninstalled): zoom 0.55–8, buttons .6 and 1; .6 is the ultra-wide (camera 3), 1× the main (camera 2).
- Not seen: the Pro panel and histogram on screen. On the 3a, screenshots of any debug build (0.22.0's too) show nothing under the top bar while the camera is live; the released app shows everything. Declan's look on the phone.
- Sweeps: "Allow the camera" (W3); short names inside the app (W4); GPL-3.0-or-later (W5); the version read from the build, with a test against `gradle.properties` (W6); workflow actions pinned by commit (W10); this STATUS (P4).
- **Zoom fixed (CAM-01, app half):** the lens buttons are only the zooms the open camera really reaches (an ultra-wide is the camera's own widest zoom, e.g. .7, asked for exactly, so it's never refused); every zoom is kept in range; the zoom is set again each time the camera opens (it reset to 1× after every tab or mode change). The log line `PlentyCamZoom` gives the range and buttons for the phone check.
- **Slide to zoom (CAM-06, app half):** a finger sliding left or right across the picture zooms, four times over the picture's width, smooth. Swipe up no longer opens Quick settings (the ⋮ button does) and sideways swipes no longer change mode (the mode strip does). "No swiping" turns slide-to-zoom off.
- **Camera's own meter** from the camera's grey frames (`camera::meter`):
  - Pro: a fixed shutter with Auto ISO, or a fixed ISO with Auto shutter (CAM-05); Auto shows what the meter chose; with both by hand, Brightness shows the meter reading; a histogram; focus peaking while focusing by hand.
  - Long exposure (CAM-03): quick photos as before (see above), back to back, never the flash; real shutter times wait for Core 0.34.0.
  - Astro (CAM-02): the longest shutter the camera allows (up to 16 s), ISO at most 3200, focus far, frames lined up before joining, brought up by what they lacked. The hint says it's many long pictures, lined up and joined (not Google's Astrophotography).
  - Night (CAM-04): always on the strip. The phone maker's where it has one and that setting is on; otherwise Camera's own: 8 quick hand-held photos, lined up and joined.
  - Without manual control or frames, each falls back to what 0.22.0 did.
- CAM-04 checked: the maker's Night only shows where the phone offers it. CAM-09: the microphone choice has been applied since 0.22.0; stereo and wind noise still need Core.

**Waits for Core 0.34.0 (part two):** the ultra-wide opened by its own camera id where the default camera can't zoom out to it (CAM-01, Core half); the "open with, and remember" photo viewer, Plenty Gallery first (CAM-07); pinch zoom that holds the page (C8); the Plenty Software row lined up in Settings (CORE-23); kelvin white balance, exposure lock and reading back what the camera used (Core plan track C); stereo and wind noise; menus, top bar and the other C sweeps. README and SECURITY come from plenty-fdroid (P2) after its clean-up.

**Held (as before):** Heavy processing and its Models page; Palm timer (needs a hand finder in `plenty-ml`).

## Decisions made for Declan
- 20 Dec: Pro's histogram is always shown in Pro photos; focus peaking only while focus is set by hand, in red; not on the front camera.
- 20 Dec: an ultra-wide the default camera can't reach is hidden (never greyed) until Core 0.34.0 opens it by id.
- 20 Dec: slide-to-zoom: four times across the picture's width, on a log scale. Quick settings stay on the top bar's ⋮ (the outcome letter says "the bottom bar's menu"; Camera's bottom bar is the tabs).
- 20 Dec: Astro aims a stop under mid-grey so the sky stays dark, brought up at most 8×; Long exposure and Night use quick photos until Core 0.34.0 (confirmed by the coordinator); a run's frames never fire the flash.
- 20 Dec: Camera's own Night replaces nothing: the maker's Night is still used where it exists and "Use the phone's own Portrait and Night" is on.
- Deletes: one photo goes straight to the bin with Undo; only emptying the bin asks (W11, as already built).
- Notifications: none (Settings has no Notifications row, correctly; W12 checked).

**Open questions:** none new. The thumbnail with nothing taken opens the phone's gallery until CAM-07's chooser comes.
