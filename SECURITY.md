# Security and privacy

Plenty Camera is built on one rule: **your photos are yours.** This page says exactly what that means, so you (or anyone)
can check it against the code.

## What it promises

- **No ads, no analytics, no tracking, no crash reporting, no account.** The app contains no advertising or
  analytics libraries and never talks to Plenty Apps or anyone else on its own.
- **Photos, videos and scans stay on the phone.** They're saved to the phone's own photo folder (or a folder you
  pick) and are never uploaded, synced or sent to Plenty Connect. Reading codes and text happens on the phone.
- **Only Camera's settings can sync**, and only if you turn on Plenty Connect, phone-to-phone or folder sync.
  Settings files leave out the save folder and anything that's about this phone.
- **Where a photo was taken is off by default.** If you turn it on, the place is only looked up when you take a
  photo (never tracked), and it's taken out of any photo you share from Camera.
- **The lock-screen camera is walled off.** Over the lock screen Camera shows only what was taken in that visit, has
  no Settings, and can't send anything anywhere.
- **Codes never act on their own.** Links from a code are checked and shown with their real address first; they only
  open by themselves if you turn that on and the link is https with nothing odd about it. Wi-Fi passwords are copied
  marked as sensitive.
- **No accidental cloud copies.** Android's cloud backup and device-to-device copy are switched off for the app.
- **Encrypted when it leaves.** Settings sent to a Plenty Connect server are signed and encrypted the same way as in
  every Plenty app (see Plenty Connect's SECURITY.md).
- **App lock** and **hide from screenshots** are in Settings, Privacy and security.
- **Only the permissions it needs**, each explained when it's asked for: Camera (the picture), Microphone (sound for
  videos, asked at the first recording), Location (only if you turn it on), Bluetooth (for Bluetooth shutter buttons).
- **No network use for pictures.** Camera has the internet permission only for Plenty Connect settings sync.

## What it can't protect against

- Someone who has your unlocked phone, or a phone that's rooted or has malware with full access.
- What happens to a photo after you share or send it (the app you send it to decides that).
- Other apps that are allowed to read your photo folder. That's Android's own setting.

## Reporting a problem

Found a way to get at someone's photos, or anything else that weakens the promises above? Please tell us privately
first: open a [security advisory](https://github.com/plentysoftware/plenty-camera/security/advisories/new) on this repo
(only the maintainers can see it). Say what you found and how to repeat it. You'll get an answer within a week.
