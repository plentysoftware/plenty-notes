# household-rust-release: cancelled

- commit: ea0c18b3de9508240e0d7acff25fdfabc28de27f
- ref: rust
- run: https://github.com/plentysoftware/plenty-notes/actions/runs/50245752214
- time: 2026-12-18T07:18:21Z

## Errors
```
error: could not compile `notes-logic` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
warning: plenty-notes@0.22.0: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead
warning: plenty-notes@0.22.0:     --> /home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-ui/ui/plenty.slint:5898:175
warning: plenty-notes@0.22.0:      |
--
FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:buildRust' (registered in build file 'app/build.gradle.kts').
> Process 'command 'bash'' finished with non-zero exit value 101

* Try:
> Run with --stacktrace option to get the stack trace.
```
## End of the log
```
   Compiling smol_str v0.3.7
   Compiling typed-index-collections v3.5.0
   Compiling allocator-api2 v0.2.22
   Compiling android-properties v0.2.2
   Compiling getrandom v0.4.4
   Compiling by_address v1.2.1
   Compiling ndk-context v0.1.1
   Compiling hashbrown v0.16.1
   Compiling pin-project v1.2.0
   Compiling vtable v0.5.2 (/home/runner/work/plenty-notes/slint/helper_crates/vtable)
   Compiling chrono v0.4.46
   Compiling rustls-webpki v0.103.17
   Compiling parley v0.13.0
   Compiling hashlink v0.10.0
   Compiling lyon_algorithms v1.0.22
   Compiling taffy v0.15.1
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/plenty-notes/slint/internal/renderers/skia)
   Compiling http v1.6.0
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/plenty-notes/slint/internal/core-macros)
   Compiling sys-locale v0.3.2
   Compiling slab v0.4.12
   Compiling fallible-iterator v0.3.0
   Compiling ryu v1.0.23
   Compiling fallible-streaming-iterator v0.1.9
   Compiling extended v0.1.0
   Compiling android-build v0.1.4
   Compiling pin-weak v1.1.0
   Compiling scopeguard v1.2.0
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-notes/slint/internal/backends/android-activity)
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-notes/slint/internal/core)
   Compiling symphonia-format-riff v0.6.1
   Compiling pdf-writer v0.16.0
   Compiling rusqlite v0.37.0
   Compiling ureq-proto v0.7.2
   Compiling skia-safe v0.157.0
   Compiling clru v0.6.3
   Compiling webpki-roots v1.0.12
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling accesskit_consumer v0.39.3
   Compiling symphonia-bundle-mp3 v0.6.1
   Compiling symphonia-codec-pcm v0.6.1
   Compiling utf8-zero v0.8.1
   Compiling typed-path v0.13.0
   Compiling glow v0.18.0
   Compiling zip v9.9.0
   Compiling ureq v3.6.0
   Compiling symphonia v0.6.1
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling plenty-pdf v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-pdf)
   Compiling plenty-store v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-store)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-notes/slint/internal/backends/selector)
   Compiling plenty-protocol v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-protocol)
   Compiling md-5 v0.10.6
   Compiling jiff-core v0.1.8
   Compiling qrcode v0.15.0
   Compiling jiff-tzdb v0.1.10
   Compiling plenty-ui v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-ui)
   Compiling jiff v0.2.46
   Compiling plenty-audio v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-audio)
   Compiling plenty-sync v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-sync)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-notes/slint/api/rs/build)
   Compiling plenty-notes v0.22.0 (/home/runner/work/plenty-notes/plenty-notes/crates/app)
   Compiling plenty-shell v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-shell)
   Compiling notes v0.22.0 (/home/runner/work/plenty-notes/plenty-notes/crates/notes)
   Compiling plenty-backup v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-backup)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-notes/slint/api/rs/macros)
   Compiling slint v1.20.0 (/home/runner/work/plenty-notes/slint/api/rs/slint)
   Compiling notes-logic v0.22.0 (/home/runner/work/plenty-notes/plenty-notes/crates/logic)
error[E0063]: missing field `export` in initializer of `plenty_ui::settings::App`
  --> /home/runner/work/plenty-notes/plenty-notes/crates/logic/src/pages.rs:20:5
   |
20 |     App {
   |     ^^^ missing `export`

For more information about this error, try `rustc --explain E0063`.
error: could not compile `notes-logic` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
warning: plenty-notes@0.22.0: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead
warning: plenty-notes@0.22.0:     --> /home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-ui/ui/plenty.slint:5898:175
warning: plenty-notes@0.22.0:      |
warning: plenty-notes@0.22.0: 5898 | ...px; height: 16px; y: (parent.height - self.height) / 2; rotation-angle: 90deg; accessible-role: none; }
warning: plenty-notes@0.22.0:      |                                                            ^^^^^^^^^^^^^^
warning: plenty-notes@0.22.0:      |
warning: plenty-notes@0.22.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-notes@0.22.0:     --> /home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-ui/ui/plenty.slint:5971:13
warning: plenty-notes@0.22.0:      |
warning: plenty-notes@0.22.0: 5971 |             viewport-height: rows.preferred-height;
warning: plenty-notes@0.22.0:      |             ^^^^^^^^^^^^^^^
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android

> Task :app:buildRust FAILED
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_2-1797578038903.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-notes/plenty-notes/android/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:buildRust' (registered in build file 'app/build.gradle.kts').
> Process 'command 'bash'' finished with non-zero exit value 101

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 4m 15s
1 actionable task: 1 executed
```
