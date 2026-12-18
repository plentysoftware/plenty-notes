# screens-rust: failure

- commit: b0b58917ad09b783b9769533bef1d591e749e5d4
- ref: rust
- run: https://github.com/plentysoftware/plenty-notes/actions/runs/50378741644
- time: 2026-12-18T20:16:55Z

## Errors
```
error: could not compile `plenty-notes` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
   Compiling arc-swap v1.9.5
   Compiling encoding_rs v0.8.44
   Compiling nom v8.0.0
   Compiling vtable-macro v0.5.2 (/home/runner/work/plenty-notes/slint/helper_crates/vtable/macro)
   Compiling proc-macro-error-attr3 v3.1.1
   Compiling alloc-no-stdlib v2.0.4
   Compiling zip v9.9.0
   Compiling alloc-stdlib v0.2.4
   Compiling hpke v0.15.3
   Compiling android-activity v0.6.1
   Compiling proc-macro-error3 v3.1.1
   Compiling vtable v0.5.2 (/home/runner/work/plenty-notes/slint/helper_crates/vtable)
   Compiling i18n-embed v0.16.0
   Compiling chrono v0.4.46
   Compiling cookie-factory v0.3.3
   Compiling parley v0.13.0
   Compiling lyon_algorithms v1.0.22
   Compiling lyon_extra v1.1.0
   Compiling rand v0.10.5
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/plenty-notes/slint/internal/renderers/skia)
   Compiling pbkdf2 v0.13.0
   Compiling unicode-normalization v0.1.26
   Compiling salsa20 v0.11.0
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/plenty-notes/slint/internal/core-macros)
   Compiling secrecy v0.10.3
   Compiling io_tee v0.1.1
   Compiling strsim v0.11.1
   Compiling multiversion_no_op v1.0.0
   Compiling extended v0.1.0
   Compiling bech32 v0.12.0
   Compiling core_detect v1.0.0
   Compiling unicode-properties v0.1.5
   Compiling stringprep v0.1.5
   Compiling age-core v0.13.0
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-notes/slint/internal/core)
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-notes/slint/internal/backends/android-activity)
   Compiling i18n-embed-fl v0.10.1
   Compiling symphonia-format-riff v0.6.1
   Compiling scrypt v0.12.0
   Compiling rustls v0.23.49
   Compiling brotli-decompressor v5.0.3
   Compiling plenty-pdf v0.33.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-pdf)
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling symphonia-bundle-mp3 v0.6.1
   Compiling symphonia-codec-pcm v0.6.1
   Compiling cbc v0.2.1
   Compiling aes v0.9.4
   Compiling ecb v0.2.1
   Compiling md-5 v0.11.0
   Compiling weezl v0.2.1
   Compiling rangemap v1.9.0
   Compiling ureq v3.6.0
   Compiling plenty-ui v0.33.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-ui)
   Compiling lopdf v0.48.0
   Compiling symphonia v0.6.1
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling age v0.13.0
   Compiling plenty-store v0.33.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-store)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-notes/slint/internal/backends/selector)
   Compiling plenty-protocol v0.33.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-protocol)
   Compiling md-5 v0.10.6
   Compiling plenty-photo v0.33.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-photo)
   Compiling plenty-privacy v0.33.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-privacy)
   Compiling plenty-audio v0.33.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-audio)
   Compiling plenty-sync v0.33.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-sync)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-notes/slint/api/rs/build)
   Compiling plenty-backup v0.33.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-backup)
   Compiling plenty-shell v0.33.0 (/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-shell)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling plenty-notes v0.22.0 (/home/runner/work/plenty-notes/plenty-notes/crates/app)
   Compiling notes v0.22.0 (/home/runner/work/plenty-notes/plenty-notes/crates/notes)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-notes/slint/api/rs/macros)
   Compiling slint v1.20.0 (/home/runner/work/plenty-notes/slint/api/rs/slint)
   Compiling notes-logic v0.22.0 (/home/runner/work/plenty-notes/plenty-notes/crates/logic)
warning: plenty-notes@0.22.0: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead
warning: plenty-notes@0.22.0:     --> /home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-ui/ui/plenty.slint:6304:175
warning: plenty-notes@0.22.0:      |
warning: plenty-notes@0.22.0: 6304 | ...px; height: 16px; y: (parent.height - self.height) / 2; rotation-angle: 90deg; accessible-role: none; }
warning: plenty-notes@0.22.0:      |                                                            ^^^^^^^^^^^^^^
warning: plenty-notes@0.22.0:      |
warning: plenty-notes@0.22.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-notes@0.22.0:     --> /home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-ui/ui/plenty.slint:6377:13
warning: plenty-notes@0.22.0:      |
warning: plenty-notes@0.22.0: 6377 |             viewport-height: rows.preferred-height;
warning: plenty-notes@0.22.0:      |             ^^^^^^^^^^^^^^^
error[E0599]: no method named `invoke_take_back_focus` found for struct `slint_generatedNotesWindow::NotesWindow` in the current scope
      --> src/screens.rs:793:13
       |
   793 |         win.invoke_take_back_focus();
       |             ^^^^^^^^^^^^^^^^^^^^^^
       |
      ::: /home/runner/work/plenty-notes/plenty-notes/crates/app/target/x86_64-linux-android/release/build/plenty-notes/d8d6beb957a04fea/out/notes.rs:174945:6
       |
174945 |      pub struct r#NotesWindow (sp :: VRc < sp :: ItemTreeVTable , InnerNotesWindow >) ;
       |      ------------------------ method `invoke_take_back_focus` not found for this struct
       |
help: there is a method `invoke_release_focus` with a similar name
       |
   793 -         win.invoke_take_back_focus();
   793 +         win.invoke_release_focus();
       |

For more information about this error, try `rustc --explain E0599`.
warning: plenty-notes@0.22.0: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead
warning: plenty-notes@0.22.0:     --> /home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-ui/ui/plenty.slint:6304:175
warning: plenty-notes@0.22.0:      |
warning: plenty-notes@0.22.0: 6304 | ...px; height: 16px; y: (parent.height - self.height) / 2; rotation-angle: 90deg; accessible-role: none; }
warning: plenty-notes@0.22.0:      |                                                            ^^^^^^^^^^^^^^
warning: plenty-notes@0.22.0:      |
warning: plenty-notes@0.22.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-notes@0.22.0:     --> /home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-ui/ui/plenty.slint:6377:13
warning: plenty-notes@0.22.0:      |
warning: plenty-notes@0.22.0: 6377 |             viewport-height: rows.preferred-height;
warning: plenty-notes@0.22.0:      |             ^^^^^^^^^^^^^^^
error: could not compile `plenty-notes` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
