# screens-rust: failure

- commit: aee2db545fda15635c9c0e818b65c18911c125b2
- ref: rust
- run: https://github.com/plentysoftware/plenty-camera/actions/runs/50374309379
- time: 2026-12-18T19:47:37Z

## Errors
```
error: could not compile `plenty-camera` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
   Compiling i18n-embed v0.16.0
   Compiling cookie-factory v0.3.3
   Compiling rand v0.10.5
   Compiling pbkdf2 v0.13.0
   Compiling salsa20 v0.11.0
   Compiling unicode-normalization v0.1.26
   Compiling secrecy v0.10.3
   Compiling unicode-properties v0.1.5
   Compiling strsim v0.11.1
   Compiling io_tee v0.1.1
   Compiling bech32 v0.12.0
   Compiling i18n-embed-fl v0.10.1
   Compiling age-core v0.13.0
   Compiling stringprep v0.1.5
   Compiling scrypt v0.12.0
   Compiling plenty-pdf v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-pdf)
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling rustls v0.23.49
   Compiling brotli-decompressor v5.0.3
   Compiling plenty-backup v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-backup)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-camera/slint/internal/backends/selector)
   Compiling aes v0.9.4
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling ecb v0.2.1
   Compiling cbc v0.2.1
   Compiling md-5 v0.11.0
   Compiling weezl v0.2.1
   Compiling rangemap v1.9.0
   Compiling plenty-ui v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-ui)
   Compiling lopdf v0.48.0
   Compiling ureq v3.6.0
   Compiling age v0.13.0
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-camera/slint/api/rs/build)
   Compiling plenty-store v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-store)
   Compiling form_urlencoded v1.2.3
   Compiling plenty-protocol v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-protocol)
   Compiling md-5 v0.10.6
   Compiling psl-types v2.0.11
   Compiling plenty-photo v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-photo)
   Compiling plenty-privacy v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-privacy)
   Compiling psl v2.1.281
   Compiling rxing v0.9.4
   Compiling plenty-audio v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-audio)
   Compiling plenty-sync v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-sync)
   Compiling plenty-camera v0.22.0 (/home/runner/work/plenty-camera/plenty-camera/crates/app)
   Compiling camera v0.22.0 (/home/runner/work/plenty-camera/plenty-camera/crates/camera)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-camera/slint/api/rs/macros)
   Compiling camera-logic v0.22.0 (/home/runner/work/plenty-camera/plenty-camera/crates/logic)
   Compiling slint v1.20.0 (/home/runner/work/plenty-camera/slint/api/rs/slint)
   Compiling plenty-shell v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-shell)
   Compiling plenty-codes v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-codes)
warning: plenty-camera@0.22.0: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead
warning: plenty-camera@0.22.0:     --> /home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-ui/ui/plenty.slint:6304:175
warning: plenty-camera@0.22.0:      |
warning: plenty-camera@0.22.0: 6304 | ...px; height: 16px; y: (parent.height - self.height) / 2; rotation-angle: 90deg; accessible-role: none; }
warning: plenty-camera@0.22.0:      |                                                            ^^^^^^^^^^^^^^
warning: plenty-camera@0.22.0:      |
warning: plenty-camera@0.22.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-camera@0.22.0:     --> /home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-ui/ui/plenty.slint:6377:13
warning: plenty-camera@0.22.0:      |
warning: plenty-camera@0.22.0: 6377 |             viewport-height: rows.preferred-height;
warning: plenty-camera@0.22.0:      |             ^^^^^^^^^^^^^^^
warning: plenty-camera@0.22.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-camera@0.22.0:     --> /home/runner/work/plenty-camera/plenty-camera/crates/app/ui/camera.slint:589:17
warning: plenty-camera@0.22.0:      |
warning: plenty-camera@0.22.0:  589 |                 viewport-height: max(self.height, allow-lay.preferred-height);
warning: plenty-camera@0.22.0:      |                 ^^^^^^^^^^^^^^^
warning: plenty-camera@0.22.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-camera@0.22.0:     --> /home/runner/work/plenty-camera/plenty-camera/crates/app/ui/camera.slint:592:37
warning: plenty-camera@0.22.0:      |
warning: plenty-camera@0.22.0:  592 |                     height: allow-f.viewport-height;
warning: plenty-camera@0.22.0:      |                                     ^^^^^^^^^^^^^^^
   Compiling plenty-ocr v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-ocr)
error[E0004]: non-exhaustive patterns: `plenty_shell::camera::Event::VideoMicMissing` not covered
    --> src/lib.rs:1499:15
     |
1499 |         match e {
     |               ^ pattern `plenty_shell::camera::Event::VideoMicMissing` not covered
     |
note: `plenty_shell::camera::Event` defined here
    --> /home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-shell/src/camera.rs:14:1
     |
  14 | pub enum Event {
     | ^^^^^^^^^^^^^^
...
  42 |     VideoMicMissing,
     |     --------------- not covered
     = note: the matched value is of type `plenty_shell::camera::Event`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
     |
1551 ~             Event::FramesOff | Event::Turned(_) => {},
1552 +             plenty_shell::camera::Event::VideoMicMissing => todo!()
     |

For more information about this error, try `rustc --explain E0004`.
warning: plenty-camera@0.22.0: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead
warning: plenty-camera@0.22.0:     --> /home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-ui/ui/plenty.slint:6304:175
warning: plenty-camera@0.22.0:      |
warning: plenty-camera@0.22.0: 6304 | ...px; height: 16px; y: (parent.height - self.height) / 2; rotation-angle: 90deg; accessible-role: none; }
warning: plenty-camera@0.22.0:      |                                                            ^^^^^^^^^^^^^^
warning: plenty-camera@0.22.0:      |
warning: plenty-camera@0.22.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-camera@0.22.0:     --> /home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-ui/ui/plenty.slint:6377:13
warning: plenty-camera@0.22.0:      |
warning: plenty-camera@0.22.0: 6377 |             viewport-height: rows.preferred-height;
warning: plenty-camera@0.22.0:      |             ^^^^^^^^^^^^^^^
warning: plenty-camera@0.22.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-camera@0.22.0:     --> /home/runner/work/plenty-camera/plenty-camera/crates/app/ui/camera.slint:589:17
warning: plenty-camera@0.22.0:      |
warning: plenty-camera@0.22.0:  589 |                 viewport-height: max(self.height, allow-lay.preferred-height);
warning: plenty-camera@0.22.0:      |                 ^^^^^^^^^^^^^^^
warning: plenty-camera@0.22.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-camera@0.22.0:     --> /home/runner/work/plenty-camera/plenty-camera/crates/app/ui/camera.slint:592:37
warning: plenty-camera@0.22.0:      |
warning: plenty-camera@0.22.0:  592 |                     height: allow-f.viewport-height;
warning: plenty-camera@0.22.0:      |                                     ^^^^^^^^^^^^^^^
error: could not compile `plenty-camera` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
