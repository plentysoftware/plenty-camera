<p align="center">
  <img src="docs/icon.svg" width="112" alt="Plenty Camera icon">
</p>

<h1 align="center">Plenty Camera</h1>

<p align="center">
  <strong>Take the picture. Keep it private.</strong><br>
  Free and open source, for Android. Private by design: no account, no ads, no tracking.
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-camera/releases"><img alt="Beta version" src="https://img.shields.io/github/v/release/plentysoftware/plenty-camera?include_prereleases&label=beta&color=ffcd00"></a>
  <img alt="Android 8.0 or newer" src="https://img.shields.io/badge/Android-8.0%2B-0B6E4F">
  <img alt="Licence: GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-0F1F3A">
  <img alt="No account, no ads, no tracking" src="https://img.shields.io/badge/no%20account%20·%20no%20ads%20·%20no%20tracking-grey">
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-camera/releases"><img alt="Download the APK from GitHub" src="docs/badge-download-apk.svg" height="54"></a>
  <a href="https://plentysoftware.org/apps/camera/#install"><img alt="Get it on F-Droid from the Plenty Apps repo" src="docs/badge-fdroid.svg" height="54"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-camera"><img alt="Get it on Obtainium" src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" height="62"></a>
</p>

<p align="center">
  <a href="#install">Get it</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#build">Build it</a> ·
  <a href="#help">Help</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="SECURITY.md">Security</a> ·
  <a href="https://plentysoftware.org/apps/camera/">Website</a> ·
  <a href="#part-of-plenty-apps">All Plenty apps</a>
</p>


Plenty Camera is a camera that reads what your phone can do and shows only that. Photos, videos and scans never leave your phone, and it can keep its settings on your own Plenty Connect server so a new phone is set up straight away.

> **Beta.** Plenty Camera is in beta (versions 0.x; the badge above shows the newest). It works, but expect rough edges. Releases marked "(beta)" may not have been tried on every phone yet.

> **0.21.1 (beta)** fixes 0.21.0's known problems: the live picture is the right shape in every shape and in Video, you feel a buzz when a photo is taken (Settings › Buttons and gestures), and the flash button has its own icon for each choice.
>
> **0.22.0 (beta), next:** a fix-up release on Plenty Core 0.33.0, the same shared code as every other Plenty app. It is built and checked on GitHub, and not released yet.

## What it does

- **Photo, Video, Scan and Pro**: four tabs along the bottom. Photo and Video are quick to the shutter. Scan reads codes, turns pages into PDFs and reads text. Pro (on phones that allow it) puts brightness in your hands.
- **It reads your phone**: lenses, photo and video sizes and what the camera can do are found on the phone itself, and anything it can't do isn't shown, rather than being greyed out.
- **Picture processing**: None keeps exactly what the camera made. Light tidies colour and sharpness in the background, and "Never make me wait" keeps the shutter ready if you shoot fast.
- **Bursts**: hold the shutter to take a run of pictures. The sharpest is marked as the cover.
- **Scan**: QR codes and barcodes are read on your phone and each kind gets the right next step (a link is shown with its real address first, a Wi-Fi network can be added, a contact or event can be saved, a member card can go to Plenty Wallet). Pages are straightened and saved as a PDF. Text is read on your phone, too.
- **Lock-screen camera**: opens over the lock screen and only ever shows what you took in that visit.
- **Default camera**: other apps can ask Camera for a photo or a video (a profile picture, a scanned receipt).
- **Private**: no ads, no account, no tracking. Where a photo was taken is off unless you turn it on, and it's taken out of anything you share from Camera.

More arrives in 0.2 and 0.3: Medium and Heavy processing, Night, Portrait, Astro, Long exposure, Panorama, Time-lapse, Slow motion and every photo and video format.

## Install

| | |
|---|---|
| **F-Droid** (recommended) | Add the Plenty Apps repo: on your phone, open [https://plentysoftware.org/apps/camera/](https://plentysoftware.org/apps/camera/) and tap **Add the Plenty Apps repo**, or in F-Droid go to Settings → Repositories → + and paste the link below. Then search for Plenty Camera. |
| **Obtainium** | [Add Plenty Camera to Obtainium](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-camera), or add `https://github.com/plentysoftware/plenty-camera`. |
| **APK** | Download it from [Releases](https://github.com/plentysoftware/plenty-camera/releases). |

```
https://apps.plentysoftware.org/repo?fingerprint=DA44D65827E471D60B6237021C0DF362D208F990466E1C71A360FDCD469E2A87
```

Every Plenty app is signed with the same key, so all three give you exactly the same app. To check you have the
real thing (SHA-256):

- App signing certificate: `1A:5E:1A:45:D5:A3:11:F2:80:6E:65:D2:73:CE:D9:68:AE:A7:37:F7:D7:0C:9C:5C:8E:B4:BF:E6:2A:45:D8:3B`
- F-Droid repo key: `DA:44:D6:58:27:E4:71:D6:0B:62:37:02:1C:0D:F3:62:D2:08:F9:90:46:6E:1C:71:A3:60:FD:CD:46:9E:2A:87`

## Help

### Plenty Camera

<details>
<summary><b>Why can't I see an option my friend's phone has?</b></summary>

Camera only shows what your phone's camera can do. A phone with no telephoto lens has no telephoto button, and a phone that can't record 4K doesn't offer it. Settings has a "Why are some options missing?" note on the Photos and Videos pages.
</details>

<details>
<summary><b>What does the number on the thumbnail mean?</b></summary>

How many photos are still being finished in the background. You can keep shooting. If you shoot faster than they finish, "Never make me wait" uses a lighter level for the next ones.
</details>

<details>
<summary><b>How do I scan a document?</b></summary>

Open the Scan tab, pick Documents (or leave it on Auto), and take the picture. Camera finds the page, straightens it and cleans it up. Add more pages if you want, then tap Save PDF. The PDF is in Documents/Scans.
</details>

<details>
<summary><b>Is it safe to scan a QR code?</b></summary>

Camera never opens anything by itself unless you turn that on. A link is shown with the real website name first, with a warning if it looks odd (no https, a number instead of a name, look-alike letters). A Wi-Fi password is copied marked as sensitive.
</details>

<details>
<summary><b>How do I use Camera from the lock screen?</b></summary>

Use your phone's lock-screen camera shortcut (on many phones, double-press the power button or swipe the camera icon). Camera opens over the lock screen and shows only the photos you take in that visit. It has no Settings and can't send anything anywhere.
</details>

<details>
<summary><b>How do I make Camera my default camera?</b></summary>

Open Android's Settings, Apps, Default apps, and choose Plenty Camera as the camera app if your phone offers that. Other apps that ask for a photo or video will then open Camera.
</details>

<details>
<summary><b>Where are my photos?</b></summary>

In DCIM/Camera, like any camera, so every gallery app finds them. You can pick another folder in Settings, Where photos are saved. Deleting from Camera moves a photo to the Plenty recycle bin for 30 days.
</details>

### Every Plenty app

The same in every app, so you only learn it once. Also on [the help page](https://plentysoftware.org/apps/help/).

**Getting started**

<details>
<summary><b>Is it really free? What's the catch?</b></summary>

There isn't one. Every Plenty app is free and open source (GPL-3.0): no ads, no account, no analytics, no tracking and nothing to pay for. The code is all on GitHub for anyone to read and check.

</details>

<details>
<summary><b>Do I need a server or an account?</b></summary>

No. Every app works fully on its own phone, offline. **Plenty Connect** is an optional server you can run at home so your phones and your household stay in step and backed up. Nobody needs an account anywhere.

</details>

<details>
<summary><b>Which Android do I need?</b></summary>

Android 8 or newer, on any phone or tablet. No Google Play services needed, so they run on GrapheneOS, CalyxOS, /e/OS and LineageOS too.

</details>

<details>
<summary><b>How do I get updates?</b></summary>

If you installed from the [Plenty F-Droid repo](https://plentysoftware.org/apps/#install), F-Droid (or Droid-ify, Neo Store) updates them for you. With Obtainium, use the **Add to Obtainium** button on each app's page. From GitHub, download the newest APK from the app's releases and open it: it installs over the old one and keeps everything.

</details>

<details>
<summary><b>Why is it called "beta"?</b></summary>

Versions starting with 0 (like 0.20.0) are beta releases: they work, and people use them every day, but expect the odd rough edge and keep a backup of anything important. Version 1.0 means the app is finished and checked on real phones.

</details>

<details>
<summary><b>Android says the app is from an unknown source, or blocks a setting</b></summary>

That's normal for apps not from the Play Store. Allow your app store (or browser) to install apps when Android asks. On Android 13 and newer, some settings (like being the default phone app, or reading notifications) are blocked for side-loaded apps until you allow them: open **Settings › Apps ›** the app, tap the three dots at the top right, then **Allow restricted settings**, and confirm with your screen lock.

</details>

<details>
<summary><b>I had the apps before December 2026, and now there are two of each</b></summary>

The apps moved to Plenty Software, so each one has a new app ID (`org.plentysoftware.…`; it was `family.plenty.…`) and Android treats it as a new app. Install the new one, bring your things across (join Plenty Connect again, or **Move your data** in the old app and bring it in on the new one), check everything is there, then uninstall the old one. If you used the F-Droid repo, remove the old repo and add the new one: the fingerprint is the same.

</details>

**Your data**

<details>
<summary><b>Where is my data kept? Is any of it sent anywhere?</b></summary>

On your phone. It only leaves when you send it: to your own Plenty Connect server, an account you added (like Nextcloud or Jellyfin), or a person you share with. There is no analytics, crash reporting or advertising ID in any Plenty app.

</details>

<details>
<summary><b>How do I back up?</b></summary>

Open **Settings › Backups and moving**. **Export everything** saves one file with all your data, settings and look, locked with a password if you like: keep it somewhere safe, like a USB stick or a cloud folder. Some apps (Notes, To Do and others) also make automatic backups to a folder you pick. With Plenty Connect, your things are on your server too, and the server backs itself up every night.

</details>

<details>
<summary><b>How do I move to a new phone?</b></summary>

**With Plenty Connect:** install the apps on the new phone and join (scan the QR code in the Plenty Connect app and tap **Join all my apps**, or answer **Use Plenty Connect?** when an app starts for the first time). Everything of yours comes straight down.

**Without a server:** on the old phone, open **Settings › Backups and moving › Move your data › Send to a phone nearby**. On the new phone, open the same app, then **Move your data › Scan another phone's code**. Both phones need the same Wi-Fi (or one phone's hotspot). It's encrypted and goes straight from phone to phone. Or save a file on the old phone and bring it in on the new one.

</details>

<details>
<summary><b>Does bringing something in replace what I have?</b></summary>

No. Bringing things in always adds: anything with the same name is kept twice rather than written over, and nothing you have is removed. With **Export everything**, you tick exactly what comes back.

</details>

<details>
<summary><b>I deleted something by mistake</b></summary>

Look in the app's **Recycle bin** (in Settings, or the app's menu): deleted things wait there for 30 days. With Plenty Connect, an admin can also put back anything deleted in the last 30 days from **Recently deleted** on the server's web page or in the Plenty Connect app, and it comes back on every phone it was on.

</details>

<details>
<summary><b>What does the backup password do? I forgot it.</b></summary>

It locks every automatic backup, so a copied backup is no use to anyone else. It's kept sealed by your phone's secure hardware. If you forget it, backups made with it can't be opened: nobody (us included) can get it back. Set a new one and make a fresh backup straight away.

</details>

**Plenty Connect (optional)**

<details>
<summary><b>How do I join my household's server?</b></summary>

Easiest: install the **Plenty Connect** app, scan the QR code from the server's web page (**Add a device**), then tap **Join all my apps**. Every Plenty app on the phone joins as you. Apps installed later ask **Use Plenty Connect?** when they start, or say **Welcome back**: one tap and they're in. You can also join one app on its own from its **Settings › Plenty Connect › Scan the QR code**.

</details>

<details>
<summary><b>How do I share something with my family?</b></summary>

Join Plenty Connect first. Then open the list, calendar, note, card or recipe and tap **Share** (**Who sees it**), and choose **Shared with family**: **Everyone in the household** or the people you pick, each able to edit or view only. (**On your account** keeps it to yourself on all your phones; **This phone only** keeps it off the server altogether.) You stay the owner: only you can change who it's shared with, or delete it. Taking a share away takes it off their phones. Without a server, you can still send one thing to a phone nearby with a QR code.

</details>

<details>
<summary><b>Something shared with me says "View only"</b></summary>

Whoever shared it chose view only. Ask them to change you to **Can edit**.

</details>

<details>
<summary><b>How do I stop syncing, or leave the server?</b></summary>

In the app's **Settings › Plenty Connect**: **Disconnect this app** stops only that app (your data stays on the server). **Leave the server** takes you off on every phone: choose to keep your data on the server, or have it deleted in 30 days. What's on your phones stays on your phones either way.

</details>

<details>
<summary><b>Is it safe? Who can see my things on the server?</b></summary>

Only you, and the people you share with. The link between phone and server is encrypted (even at home), the data is encrypted on the server's disk, and each app signs every request with its own key. Admins run the server, but each person has their own space.

</details>

<details>
<summary><b>Where do I find the full guide?</b></summary>

The [Plenty Connect guide](https://github.com/plentysoftware/plenty-connect/blob/main/docs/guide.md) covers setting the server up, people and admins, passphrases, phones, sharing, backups, updates, Home Assistant and getting to it away from home.

</details>

**Settings and privacy**

<details>
<summary><b>How do I lock the app?</b></summary>

Open **Settings › Privacy and security › App lock** and choose fingerprint or face, a PIN or a pattern, and how long it stays unlocked after you leave it. The PIN and pattern are kept on the phone as a salted hash. Turn on **Hide from screenshots** there too: it also blanks the app's preview in your recent apps.

</details>

<details>
<summary><b>Every app's settings are in the same order</b></summary>

On purpose: **Plenty Connect** (and other ways to sync), **Your data**, **Backups** and the **Recycle bin**, then the app's own settings, **Notifications**, **Permissions**, **Make it yours**, **Accessibility**, **Language and region**, **Format**, **Privacy and security**, and **Help**, **Send feedback** and **About**.

</details>

<details>
<summary><b>Can I copy my look and settings to another app or phone?</b></summary>

Yes: **Settings › Your data › Choose what to export**, tick **Settings**, then bring the file in on the other phone with **Choose what to import**. It holds settings only (colours, layout, accessibility), never your data or anything secret. **Reset settings** puts every setting back without touching your data or app lock.

</details>

<details>
<summary><b>Reminders or notifications come late, or not at all</b></summary>

Some phones close apps in the background to save battery. In the app's settings, allow **Alarms and reminders** if it asks, turn notifications on, and set the app's battery use to **Unrestricted** (**Settings › Apps ›** the app **› Battery**). [dontkillmyapp.com](https://dontkillmyapp.com/) has steps for each phone brand.

</details>

**Problems and ideas**

<details>
<summary><b>The app closed unexpectedly</b></summary>

Sorry about that. The next time you open it, it says so and offers **Copy details**. Those details stay on your phone: nothing is sent anywhere. Paste them into a GitHub issue (or **Settings › Help and About › Send feedback**) and we'll fix it.

</details>

<details>
<summary><b>How do I report a problem or suggest something?</b></summary>

Open an issue on the app's GitHub page (**Issues › New issue**): say what you did, what you expected and what happened, with your app and Android versions. Or email [support@plentysoftware.org](mailto:support@plentysoftware.org). Security problems: please follow the app's **SECURITY.md** instead of a public issue.

</details>

<details>
<summary><b>Can I help?</b></summary>

Yes: report bugs, suggest ideas, or send a pull request. Every app builds with Android Studio from its GitHub repo (see **Build** on its page).

</details>

Still stuck? [Open an issue](https://github.com/plentysoftware/plenty-camera/issues/new) or email [support@plentysoftware.org](mailto:support@plentysoftware.org).

## Build

Plenty Camera (0.21 and later) is written in Rust on [Plenty Core](https://github.com/plentysoftware/plenty-core) (its screens in
[Slint](https://slint.dev)); the camera itself is Android's CameraX, in Plenty Core's shell. GitHub Actions builds every APK
(`.github/workflows/build.yml`); to build one yourself:

```
git clone --recurse-submodules https://github.com/plentysoftware/plenty-camera
cd plenty-camera
cargo test --workspace
(cd crates/app && cargo ndk --platform 26 -t arm64-v8a -o jniLibs build --release)
sh plenty-core/tools/ocr-models.sh android/app/src/main/assets
./gradlew -p android assembleDebug
```

## Credits

- [Plenty Core](https://github.com/plentysoftware/plenty-core) (GPL-3.0): everything shared by the Plenty apps, the camera bridge included.
- [Slint](https://slint.dev/) (GPL-3.0): the screens.
- [rxing](https://github.com/rxing-core/rxing) (Apache 2.0): reading QR codes and barcodes.
- [ocrs](https://github.com/robertknight/ocrs) and [RTen](https://github.com/robertknight/rten), by Robert Knight (MIT or Apache-2.0): reading text on the phone.
- [Ocrs models](https://github.com/robertknight/ocrs-models) by Robert Knight (CC BY-SA 4.0, trained on the HierText dataset by Google Research): built into the app, checked against their SHA-256.
- [pdf-writer](https://github.com/typst/pdf-writer) and [image](https://github.com/image-rs/image) (MIT or Apache-2.0): scanned PDFs and the picture work.

And the libraries in every Plenty app: [every one, with its licence](https://plentysoftware.org/apps/credits/).

## Privacy

No ads, no account, no analytics, no tracking. Your photos, videos and scans stay on your phone and are never uploaded or sent to Plenty Connect.

Camera's only network use is syncing its settings through your own Plenty Connect server, or to your other phone, if you turn that on. Reading codes and text, and tidying pictures, all happen on your phone.

## Part of Plenty Apps

<p align="center"><a href="https://plentysoftware.org/apps/"><img src="https://plentysoftware.org/apps/brand/plenty-apps-logo.svg" width="300" alt="Plenty Apps"></a></p>

<p align="center">A family of free, open-source, local-first Android apps. Private by design, open for anyone to
check, and built to keep working for years without anyone's cloud.</p>

<p align="center"><a href="https://plentysoftware.org/apps/talk/"><img src="https://plentysoftware.org/apps/brand/icons/talk.svg" width="52" alt="Plenty Talk" title="Plenty Talk"></a> <a href="https://plentysoftware.org/apps/phone/"><img src="https://plentysoftware.org/apps/brand/icons/phone.svg" width="52" alt="Plenty Phone" title="Plenty Phone"></a> <a href="https://plentysoftware.org/apps/messages/"><img src="https://plentysoftware.org/apps/brand/icons/messages.svg" width="52" alt="Plenty Messages" title="Plenty Messages"></a> <a href="https://plentysoftware.org/apps/contacts/"><img src="https://plentysoftware.org/apps/brand/icons/contacts.svg" width="52" alt="Plenty Contacts" title="Plenty Contacts"></a> <a href="https://plentysoftware.org/apps/calendar/"><img src="https://plentysoftware.org/apps/brand/icons/calendar.svg" width="52" alt="Plenty Calendar" title="Plenty Calendar"></a> <a href="https://plentysoftware.org/apps/notes/"><img src="https://plentysoftware.org/apps/brand/icons/notes.svg" width="52" alt="Plenty Notes" title="Plenty Notes"></a> <a href="https://plentysoftware.org/apps/to-do/"><img src="https://plentysoftware.org/apps/brand/icons/to-do.svg" width="52" alt="Plenty To Do" title="Plenty To Do"></a> <a href="https://plentysoftware.org/apps/clock/"><img src="https://plentysoftware.org/apps/brand/icons/clock.svg" width="52" alt="Plenty Clock" title="Plenty Clock"></a> <a href="https://plentysoftware.org/apps/calculator/"><img src="https://plentysoftware.org/apps/brand/icons/calculator.svg" width="52" alt="Plenty Calculator" title="Plenty Calculator"></a> <a href="https://plentysoftware.org/apps/voice-recorder/"><img src="https://plentysoftware.org/apps/brand/icons/voice-recorder.svg" width="52" alt="Plenty Voice Recorder" title="Plenty Voice Recorder"></a> <a href="https://plentysoftware.org/apps/wallet/"><img src="https://plentysoftware.org/apps/brand/icons/wallet.svg" width="52" alt="Plenty Wallet" title="Plenty Wallet"></a> <a href="https://plentysoftware.org/apps/music/"><img src="https://plentysoftware.org/apps/brand/icons/music.svg" width="52" alt="Plenty Music" title="Plenty Music"></a> <a href="https://plentysoftware.org/apps/recipes/"><img src="https://plentysoftware.org/apps/brand/icons/recipes.svg" width="52" alt="Plenty Recipes" title="Plenty Recipes"></a> <a href="https://plentysoftware.org/apps/files/"><img src="https://plentysoftware.org/apps/brand/icons/files.svg" width="52" alt="Plenty Files" title="Plenty Files"></a> <a href="https://plentysoftware.org/apps/weather/"><img src="https://plentysoftware.org/apps/brand/icons/weather.svg" width="52" alt="Plenty Weather" title="Plenty Weather"></a> <a href="https://plentysoftware.org/apps/warranty/"><img src="https://plentysoftware.org/apps/brand/icons/warranty.svg" width="52" alt="Plenty Warranty" title="Plenty Warranty"></a> <a href="https://plentysoftware.org/apps/gallery/"><img src="https://plentysoftware.org/apps/brand/icons/gallery.svg" width="52" alt="Plenty Gallery" title="Plenty Gallery"></a> <a href="https://plentysoftware.org/apps/mail/"><img src="https://plentysoftware.org/apps/brand/icons/mail.svg" width="52" alt="Plenty Mail" title="Plenty Mail"></a> <a href="https://plentysoftware.org/apps/maps/"><img src="https://plentysoftware.org/apps/brand/icons/maps.svg" width="52" alt="Plenty Maps" title="Plenty Maps"></a> <a href="https://plentysoftware.org/apps/plants/"><img src="https://plentysoftware.org/apps/brand/icons/plants.svg" width="52" alt="Plenty Plants" title="Plenty Plants"></a> <a href="https://plentysoftware.org/apps/connect/"><img src="https://plentysoftware.org/apps/brand/icons/connect.svg" width="52" alt="Plenty Connect" title="Plenty Connect"></a></p>

<p align="center"><a href="https://plentysoftware.org/apps/">See all the apps</a> · <a href="https://github.com/plentysoftware/plenty-apps">The shared code</a></p>

## Licence

GPL-3.0. See [LICENSE](LICENSE).
