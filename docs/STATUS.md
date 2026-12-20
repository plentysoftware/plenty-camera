# Plenty Camera status

**Released:** 0.22.0 (beta, 19 Dec 2026) on Plenty Core 0.33.0, from `main` 1aecc95; family key checked; F-Droid and website updated. Fallback 0.21.1. Earlier history is in git and the inbox card.

## Working on: 0.23.0 (UI round, outcome letter 1.1.0), branch `ui-0230`

**Part one, on Core 0.33.0: all green on `ui-0230` 985bff3** (Build 50555005787, Screens 50555008357, all six screens). Not on the phone yet: zoom buttons, slide-to-zoom, Pro, Long exposure, Astro and Night want a check on the Pixel 3a.
- Sweeps: "Allow the camera" (W3); short names inside the app (W4); GPL-3.0-or-later (W5); the version read from the build, with a test against `gradle.properties` (W6); workflow actions pinned by commit (W10); this STATUS (P4).
- **Zoom fixed (CAM-01, app half):** the lens buttons are only the zooms the open camera really reaches (an ultra-wide is the camera's own widest zoom, e.g. .7, asked for exactly, so it's never refused); every zoom is kept in range; the zoom is set again each time the camera opens (it reset to 1× after every tab or mode change). The log line `PlentyCamZoom` gives the range and buttons for the phone check.
- **Slide to zoom (CAM-06, app half):** a finger sliding left or right across the picture zooms, four times over the picture's width, smooth. Swipe up no longer opens Quick settings (the ⋮ button does) and sideways swipes no longer change mode (the mode strip does). "No swiping" turns slide-to-zoom off.
- **Camera's own meter** from the camera's grey frames (`camera::meter`):
  - Pro: a fixed shutter with Auto ISO, or a fixed ISO with Auto shutter (CAM-05); Auto shows what the meter chose; with both by hand, Brightness shows the meter reading; a histogram; focus peaking while focusing by hand.
  - Long exposure (CAM-03): each frame a real shutter time as long as the light allows (up to 1 s), stacked beyond; frames back to back, never the flash.
  - Astro (CAM-02): the longest shutter the camera allows (up to 16 s), ISO at most 3200, focus far, frames lined up before joining, brought up by what they lacked. The hint says it's many long pictures, lined up and joined (not Google's Astrophotography).
  - Night (CAM-04): always on the strip. The phone maker's where it has one and that setting is on; otherwise Camera's own: 8 hand-held frames (at most 1/8 s), lined up and joined.
  - Without manual control or frames, each falls back to what 0.22.0 did.
- CAM-04 checked: the maker's Night only shows where the phone offers it. CAM-09: the microphone choice has been applied since 0.22.0; stereo and wind noise still need Core.

**Waits for Core 0.34.0 (part two):** the ultra-wide opened by its own camera id where the default camera can't zoom out to it (CAM-01, Core half); the "open with, and remember" photo viewer, Plenty Gallery first (CAM-07); pinch zoom that holds the page (C8); the Plenty Software row lined up in Settings (CORE-23); kelvin white balance, exposure lock and reading back what the camera used (Core plan track C); stereo and wind noise; menus, top bar and the other C sweeps. README and SECURITY come from plenty-fdroid (P2) after its clean-up.

**Held (as before):** Heavy processing and its Models page; Palm timer (needs a hand finder in `plenty-ml`).

## Decisions made for Declan
- 20 Dec: Pro's histogram is always shown in Pro photos; focus peaking only while focus is set by hand, in red; not on the front camera.
- 20 Dec: an ultra-wide the default camera can't reach is hidden (never greyed) until Core 0.34.0 opens it by id.
- 20 Dec: slide-to-zoom: four times across the picture's width, on a log scale. Quick settings stay on the top bar's ⋮ (the outcome letter says "the bottom bar's menu"; Camera's bottom bar is the tabs).
- 20 Dec: Astro aims a stop under mid-grey so the sky stays dark; Night and Astro are brought up at most 4× and 8×.
- 20 Dec: Camera's own Night replaces nothing: the maker's Night is still used where it exists and "Use the phone's own Portrait and Night" is on.
- 20 Dec: a run's frames never fire the flash.
- Deletes: one photo goes straight to the bin with Undo; only emptying the bin asks (W11, as already built).
- Notifications: none (Settings has no Notifications row, correctly; W12 checked).

## Open questions
- None new. The thumbnail with nothing taken still opens the phone's gallery until CAM-07's chooser comes.
