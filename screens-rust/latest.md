# screens-rust: failure

- commit: ccbcf78ccec6965a547c63a901dc28bcfd72dab6
- ref: rust
- run: https://github.com/plentysoftware/plenty-camera/actions/runs/49755104837
- time: 2026-12-16T08:38:47Z

## Errors
```
error: could not compile `plenty-camera` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
warning: Environment variable `ANDROID_NDK_HOME = "/usr/local/lib/android/sdk/ndk/30.0.16248370"` doesn't match `ANDROID_NDK_ROOT = "/usr/local/lib/android/sdk/ndk/27.3.13750724"`
    Building x86_64 (x86_64-linux-android)
     Locking 14 packages to highest compatible versions
    Updating camera v0.21.0 (/home/runner/work/plenty-camera/plenty-camera/crates/camera) -> v0.21.1
    Updating camera-logic v0.21.0 (/home/runner/work/plenty-camera/plenty-camera/crates/logic) -> v0.21.1
    Updating plenty-audio v0.23.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-audio) -> v0.26.0
    Updating plenty-backup v0.23.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-backup) -> v0.26.0
    Updating plenty-codes v0.23.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-codes) -> v0.26.0
    Updating plenty-crypto v0.23.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-crypto) -> v0.26.0
    Updating plenty-model v0.23.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-model) -> v0.26.0
    Updating plenty-ocr v0.23.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-ocr) -> v0.26.0
    Updating plenty-pdf v0.23.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-pdf) -> v0.26.0
    Updating plenty-protocol v0.23.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-protocol) -> v0.26.0
    Updating plenty-shell v0.23.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-shell) -> v0.26.0
    Updating plenty-store v0.23.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-store) -> v0.26.0
    Updating plenty-sync v0.23.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-sync) -> v0.26.0
    Updating plenty-ui v0.23.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-ui) -> v0.26.0
   Compiling plenty-crypto v0.26.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-crypto)
   Compiling plenty-model v0.26.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-model)
   Compiling plenty-pdf v0.26.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-pdf)
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/vendor/accesskit_android-0.9.1)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/_temp/slint/internal/backends/android-activity)
   Compiling plenty-ui v0.26.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-ui)
   Compiling plenty-backup v0.26.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-backup)
   Compiling plenty-store v0.26.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-store)
   Compiling plenty-protocol v0.26.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-protocol)
   Compiling plenty-audio v0.26.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-audio)
   Compiling plenty-camera v0.21.1 (/home/runner/work/plenty-camera/plenty-camera/crates/app)
   Compiling plenty-sync v0.26.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-sync)
   Compiling camera v0.21.1 (/home/runner/work/plenty-camera/plenty-camera/crates/camera)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/_temp/slint/internal/backends/selector)
   Compiling slint v1.20.0 (/home/runner/work/_temp/slint/api/rs/slint)
   Compiling plenty-ocr v0.26.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-ocr)
   Compiling plenty-shell v0.26.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-shell)
   Compiling camera-logic v0.21.1 (/home/runner/work/plenty-camera/plenty-camera/crates/logic)
   Compiling plenty-codes v0.26.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-codes)
error[E0061]: this function takes 9 arguments but 8 arguments were supplied
   --> src/work.rs:374:28
    |
374 |                   out.extend(photo(
    |  ____________________________^^^^^-
375 | |                     phone,
376 | |                     p,
377 | |                     &name,
...   |
382 | |                     tree,
383 | |                 ));
    | |_________________- argument #9 of type `&str` is missing
    |
note: function defined here
   --> src/work.rs:246:4
    |
246 | fn photo(
    |    ^^^^^
...
255 |     tree: &str,
    |     ----------
help: provide the argument
    |
374 |                 out.extend(photo(
...
382 |                     tree,
383 ~                     /* &str */,
384 ~                 ));
    |

For more information about this error, try `rustc --explain E0061`.
error: could not compile `plenty-camera` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
