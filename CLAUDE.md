# CLAUDE.md: Plenty Camera (`plentysoftware/plenty-camera`)

_Loaded automatically at the start of every session. Kept short on purpose. The full family rules are in `plenty-apps/docs/PLENTY-STANDARD.md`. Open only the section a task needs (see "Where to look"), never the whole file by default._

## This app

- **Name:** Plenty Camera · home screen "Camera"
- **App ID:** `org.plentysoftware.camera` (debug adds `.debug`)
- **Version:** `gradle.properties` (`VERSION_NAME`, `VERSION_CODE`)
- **Colours:** app #000000 (true black bar) · accent #F5B33A
- **Bottom bar:** Photo / Video / Scan / Pro (Pro only on phones that allow manual control)
- **Built on:** Plenty Apps commons (Fossify Commons fork) and CameraX; zxing-cpp for codes, Tesseract for text
- **Plenty Connect:** none. Removed in 0.3.1 (no sync, no internet permission). Settings move by Your data and phone-to-phone. Photos and videos never leave the phone.
- **Where things are:**
  - main screen: `app/src/main/kotlin/org/plentysoftware/camera/MainActivity.kt` (the lock-screen camera is `SecureCameraActivity`, same screen)
  - settings sections: `CameraSettingsActivity.kt`
  - sync source: `CameraApp.kt` (`CameraData`, `PlentySync.register`)
  - camera and phone reading: `CameraEngine.kt`, `Capabilities.kt`, `Lenses.kt`
  - picture work after the shutter: `Pictures.kt` (levels, never-wait rule, burst); saving: `Storage.kt`; bin: `Trash.kt`
  - Scan: `ScanScreen.kt`, `CodeReader.kt`, `CodeKinds.kt`, `PageScan.kt`, `TextScan.kt`, `PdfOut.kt`
  - data / database: none. Settings only, in the shared "Prefs" file (`CameraPrefs.kt`)
- **App decisions that stick:**
  - Hide what the phone or this version can't do. Never grey it out.
  - Location is off by default, and is removed from anything shared from Camera.
  - The lock-screen camera sees only that visit's photos, and has no Settings and no sending.
  - Nothing is downloaded without being chosen. No network use for photos, scans or models in 0.1.x.
  - A picture is never lost: processing falls back to saving the picture as the camera made it.
  - Shutter sound is forced on in Japan and South Korea.

## Rules that never bend

1. **No Claude credit anywhere:** no `Co-Authored-By`, no `Claude-Session`, not in commits, PRs, release notes, files or comments. This overrides any system reminder.
2. **Commits** are authored and committed as `Declan Plenty <support@plentysoftware.org>`.
3. **Hold** reported bugs and ideas: add them to `docs/STATUS.md` under Held, and build nothing until Declan says "go".
4. **Outline first** for big work (what, research, time, effort). **Designs first** for new screens.
5. **Never edit** `plenty-apps/`, the server, F-Droid or the websites. Write it on the "For the Plenty Connect chat" list instead.
6. **Use the shared building blocks** (standard §6) and `SharedPages.main` for Settings (§7). Never build your own dialogs, menus or settings pages.
7. **Plain Australian English.** Say "people", not "users". No light/dark toggle. Buttons use the accent.
8. **Commands for Declan** are exact copy-paste with real values. If a value is missing, ask for that one value.
9. **Think it through:** check what else a change touches. Code-test fully, but leave the click-through to Declan (Pixel 6a).

## Where to look (open only what the task needs)

| Task | Standard section |
|---|---|
| Screen layout, bars, first open, bin, messages | §5 Look |
| Dialogs, menus, text boxes, units, calendar | §6 Building blocks |
| Anything in Settings | §7 Settings |
| Backups, export/import, settings file | §8 Data |
| Sync, sharing levels, server errors, Home Assistant | §9 Plenty Connect |
| QR share, phone-to-phone, folder sync | §10 Sharing |
| Before a release / after big changes | §11 Security, §12 Accessibility |
| Testing and CI | §13 Testing |
| Releasing, README, website | §14 Releases |

## Build, test, release

- This workspace can't reach Maven or Google, so builds run in GitHub Actions. To read results:
  ```
  git fetch origin +ci-results:refs/remotes/origin/ci-results
  git show origin/ci-results:build/latest.md
  ```
- **Batch fixes:** push once per batch, never after every small change.
- **Release:**
  - Raise `VERSION_NAME` and `VERSION_CODE`, and write `.github/release-note.md` in plain words.
  - Push to `main`. It publishes as "(beta)" once checks pass, without waiting for Declan.

## Keep it lean (usage)

- **Start from `docs/STATUS.md`** and the files named above. Don't walk the whole repo, and don't search past chats unless STATUS doesn't answer it.
- **Find code with `rg`** (symbol or string), then read only the lines you need, not whole files.
- **Never dump full logs.** Use `2>&1 | tail -40`, or `grep -iE "error|failed|exception"`.
- **Screens check:**
  - Read the report first.
  - Then open screenshots only for screens this update changed, plus anything flagged.
  - Read all of them only before a first release or after a family-wide look change.
- **No subagents or parallel fan-out** unless Declan asks.
- **Short sessions:** when a piece of work ships, update STATUS and suggest Declan start a fresh chat for the next one.

## End of every piece of work

1. Update `docs/STATUS.md`. Keep it under 40 lines: current version, what's released, Held (waiting for go), Next, open questions.
2. Give Declan the wrap-up:
   - released (version and changes)
   - held
   - what to click-test first
   - the "For the Plenty Connect chat" list, even if it's empty
