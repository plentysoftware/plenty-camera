# screens-ui-0230: failure

- commit: 3c08b1a44989ce40643be85684bfabe4e5a2753f
- ref: ui-0230
- run: https://github.com/plentysoftware/plenty-camera/actions/runs/50554244137
- time: 2026-12-19T23:36:01Z

## Errors
```
FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:processDebugNavigationResources' (registered by plugin 'com.android.internal.application').
> Could not resolve all files for configuration ':app:debugRuntimeClasspath'.
   > Could not resolve com.google.guava:guava:31.1-android.
     Required by:
         project ':app' > project ':shell' > androidx.health.connect:connect-client:1.1.0
```
## End of the log
```
   Compiling rand v0.10.5
   Compiling pbkdf2 v0.13.0
   Compiling salsa20 v0.11.0
   Compiling unicode-normalization v0.1.26
   Compiling secrecy v0.10.3
   Compiling strsim v0.11.1
   Compiling io_tee v0.1.1
   Compiling unicode-properties v0.1.5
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
   Compiling ecb v0.2.1
   Compiling cbc v0.2.1
   Compiling md-5 v0.11.0
   Compiling weezl v0.2.1
   Compiling rangemap v1.10.0
   Compiling ureq v3.6.0
   Compiling lopdf v0.48.0
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling plenty-ui v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-ui)
   Compiling age v0.13.0
   Compiling plenty-store v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-store)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-camera/slint/api/rs/build)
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
   Compiling plenty-codes v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-codes)
   Compiling slint v1.20.0 (/home/runner/work/plenty-camera/slint/api/rs/slint)
   Compiling camera-logic v0.22.0 (/home/runner/work/plenty-camera/plenty-camera/crates/logic)
   Compiling plenty-shell v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-shell)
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
warning: plenty-camera@0.22.0:     --> /home/runner/work/plenty-camera/plenty-camera/crates/app/ui/camera.slint:622:17
warning: plenty-camera@0.22.0:      |
warning: plenty-camera@0.22.0:  622 |                 viewport-height: max(self.height, allow-lay.preferred-height);
warning: plenty-camera@0.22.0:      |                 ^^^^^^^^^^^^^^^
warning: plenty-camera@0.22.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-camera@0.22.0:     --> /home/runner/work/plenty-camera/plenty-camera/crates/app/ui/camera.slint:625:37
warning: plenty-camera@0.22.0:      |
warning: plenty-camera@0.22.0:  625 |                     height: allow-f.viewport-height;
warning: plenty-camera@0.22.0:      |                                     ^^^^^^^^^^^^^^^
   Compiling plenty-ocr v0.33.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-ocr)
    Finished `release` profile [optimized] target(s) in 1m 58s
     Copying libraries to /home/runner/work/plenty-camera/plenty-camera/crates/app/jniLibs
plenty-ocr models ready in android/app/src/main/assets
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build 
> Task :app:preBuild UP-TO-DATE
> Task :app:preDebugBuild UP-TO-DATE
> Task :app:mergeDebugNativeDebugMetadata NO-SOURCE
> Task :app:generateDebugResources
> Task :app:packageDebugResources
> Task :shell:preBuild UP-TO-DATE
> Task :shell:preDebugBuild UP-TO-DATE
> Task :shell:processDebugNavigationResources
> Task :shell-camera:preBuild UP-TO-DATE
> Task :shell-camera:preDebugBuild UP-TO-DATE
> Task :shell-camera:processDebugNavigationResources
> Task :app:processDebugNavigationResources FAILED
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1797723347025.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-camera/plenty-camera/android/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:processDebugNavigationResources' (registered by plugin 'com.android.internal.application').
> Could not resolve all files for configuration ':app:debugRuntimeClasspath'.
   > Could not resolve com.google.guava:guava:31.1-android.
     Required by:
         project ':app' > project ':shell' > androidx.health.connect:connect-client:1.1.0
      > Could not resolve com.google.guava:guava:31.1-android.
         > Could not get resource 'https://repo.maven.apache.org/maven2/com/google/guava/guava/31.1-android/guava-31.1-android.pom'.
            > Could not GET 'https://repo.maven.apache.org/maven2/com/google/guava/guava/31.1-android/guava-31.1-android.pom'.
               > Received status code 429 from server: Too Many Requests
> There are 2 more failures with identical causes.

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 17s
5 actionable tasks: 5 executed
```
