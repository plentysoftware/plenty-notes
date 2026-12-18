# screens-rust: failure

- commit: ea0c18b3de9508240e0d7acff25fdfabc28de27f
- ref: rust
- run: https://github.com/plentysoftware/plenty-notes/actions/runs/50245751364
- time: 2026-12-18T07:16:52Z

## Errors
```
error: could not compile `notes-logic` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
warning: plenty-notes@0.22.0: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead
warning: plenty-notes@0.22.0:     --> /home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-ui/ui/plenty.slint:5898:175
warning: plenty-notes@0.22.0:      |
```
## End of the log
```
      Adding md-5 v0.10.6
    Updating notes v0.21.0 (/home/runner/work/plenty-notes/plenty-notes/crates/notes) -> v0.22.0
    Updating notes-logic v0.21.0 (/home/runner/work/plenty-notes/plenty-notes/crates/logic) -> v0.22.0
      Adding num-complex v0.4.6
      Adding plenty-audio v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-audio)
    Updating plenty-backup v0.17.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-backup) -> v0.31.2
    Updating plenty-crypto v0.17.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-crypto) -> v0.31.2
    Updating plenty-model v0.17.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-model) -> v0.31.2
    Updating plenty-pdf v0.17.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-pdf) -> v0.31.2
    Updating plenty-protocol v0.17.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-protocol) -> v0.31.2
    Updating plenty-shell v0.17.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-shell) -> v0.31.2
    Updating plenty-store v0.17.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-store) -> v0.31.2
    Updating plenty-sync v0.17.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-sync) -> v0.31.2
    Updating plenty-ui v0.17.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-ui) -> v0.31.2
      Adding regex-lite v0.1.9
      Adding symphonia v0.6.1
      Adding symphonia-bundle-flac v0.6.1
      Adding symphonia-bundle-mp3 v0.6.1
      Adding symphonia-codec-aac v0.6.1
      Adding symphonia-codec-pcm v0.6.1
      Adding symphonia-common v0.6.1
      Adding symphonia-core v0.6.1
      Adding symphonia-format-isomp4 v0.6.1
      Adding symphonia-format-riff v0.6.1
      Adding symphonia-metadata v0.6.1
 Downloading crates ...
  Downloaded extended v0.1.0
  Downloaded md-5 v0.10.6
  Downloaded num-complex v0.4.6
  Downloaded regex-lite v0.1.9
  Downloaded symphonia v0.6.1
  Downloaded symphonia-codec-pcm v0.6.1
  Downloaded symphonia-bundle-flac v0.6.1
  Downloaded symphonia-codec-aac v0.6.1
  Downloaded symphonia-bundle-mp3 v0.6.1
  Downloaded symphonia-format-riff v0.6.1
  Downloaded symphonia-format-isomp4 v0.6.1
  Downloaded symphonia-metadata v0.6.1
  Downloaded symphonia-core v0.6.1
  Downloaded symphonia-common v0.6.1
   Compiling num-traits v0.2.19
   Compiling lazy_static v1.5.1
   Compiling regex-lite v0.1.9
   Compiling i-slint-common v1.20.0 (/home/runner/work/plenty-notes/slint/internal/common)
   Compiling ndk-sys v0.6.0+11769913
   Compiling const-field-offset-macro v0.2.1 (/home/runner/work/plenty-notes/slint/helper_crates/const-field-offset/macro)
   Compiling num-complex v0.4.6
   Compiling euclid v0.22.14
   Compiling moxcms v0.8.2
   Compiling symphonia-core v0.6.1
   Compiling i-slint-compiler v1.20.0 (/home/runner/work/plenty-notes/slint/internal/compiler)
   Compiling lyon_geom v1.0.20
   Compiling const-field-offset v0.2.1 (/home/runner/work/plenty-notes/slint/helper_crates/const-field-offset)
   Compiling plenty-crypto v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-crypto)
   Compiling lyon_path v1.0.19
   Compiling ndk v0.9.0
   Compiling symphonia-metadata v0.6.1
   Compiling plenty-model v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-model)
   Compiling image v0.25.10
   Compiling symphonia-common v0.6.1
   Compiling vtable-macro v0.5.2 (/home/runner/work/plenty-notes/slint/helper_crates/vtable/macro)
   Compiling vtable v0.5.2 (/home/runner/work/plenty-notes/slint/helper_crates/vtable)
   Compiling android-activity v0.6.1
   Compiling chrono v0.4.46
   Compiling lyon_algorithms v1.0.22
   Compiling lyon_extra v1.1.0
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/plenty-notes/slint/internal/renderers/skia)
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/plenty-notes/slint/internal/core-macros)
   Compiling extended v0.1.0
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-notes/slint/internal/backends/android-activity)
   Compiling symphonia-format-riff v0.6.1
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-notes/slint/internal/core)
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-bundle-mp3 v0.6.1
   Compiling symphonia-codec-pcm v0.6.1
   Compiling ureq v3.6.0
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling symphonia v0.6.1
   Compiling plenty-pdf v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-pdf)
   Compiling plenty-store v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-store)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-notes/slint/internal/backends/selector)
   Compiling plenty-protocol v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-protocol)
   Compiling md-5 v0.10.6
   Compiling plenty-ui v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-ui)
   Compiling plenty-audio v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-audio)
   Compiling plenty-sync v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-sync)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-notes/slint/api/rs/build)
   Compiling notes v0.22.0 (/home/runner/work/plenty-notes/plenty-notes/crates/notes)
   Compiling plenty-notes v0.22.0 (/home/runner/work/plenty-notes/plenty-notes/crates/app)
   Compiling plenty-shell v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-shell)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-notes/slint/api/rs/macros)
   Compiling plenty-backup v0.31.2 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-backup)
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
```
