# Plenty Notes: status

## Version

Released: **0.20.4 (beta)**, December 2026, Kotlin on plenty-apps 3c7eaa8 (VERSION_CODE 21). In the works: **0.21.0 (beta), rewritten in Rust** on Plenty Core (branch `rust`; VERSION_CODE 22 and up, set in part 2 with `android/`).

## The Rust rewrite (branch `rust`)

- **15 Dec:** the outline (`docs/20261215 Plenty Notes Rust outline 1.0.0.md`, also in the inbox) was written, and work went straight ahead on the family's earlier answers (Declan's "keep flowing when the answers exist"), without waiting for a go.
- **Part 1 (15 Dec, done):** the engine (`crates/notes`, 49 tests and 22 examples), Plenty Core's pieces (branch `notes-core`: locked notes' sealing with vectors from 0.20.4's own `NoteLock.kt`, the folder tree and the shell's picked folder, print, the screen-off count, the Markdown editor's pieces, a note's PDF, the sample's Notes pieces screen), the app logic (`crates/logic`: what's kept, the takeover, the changes with the bin and Undo, locked notes closing by themselves; 5 tests through a fake phone, one of them the takeover of a 0.20.4 folder byte for byte).
- **Next:** part 2 (the app crate with every screen of handover §5 and §7, `android/` with 0.20.4's names, Build and Release as Warranty's, GitHub's APK), part 3 (the Pixel 9a check), then 0.21.0 once Plenty Core is released with Notes' pieces.
- `docs/REWRITE.md` is the inventory (handover §9) with what each line has so far.

## Decisions made for Declan

- 15 Dec: workspace as Warranty's (0.21.0, family answer 73; GPL-3.0-or-later; `crates/notes`, `crates/logic`; Plenty Core as a submodule at `notes-core`, moving to the Plenty Core release that carries Notes' pieces before 0.21.0 goes out). The Kotlin app stays at the root until part 2, as Warranty's did.
- 15 Dec: the notes folder is the data and is never moved or rewritten; the takeover reads 0.20.4's seven settings files and four files once (never changing them) into `files/plenty-notes/notes-app.json`; old versions stay where they are (`files/note_history`). A picked folder that can't be written any more falls back to the one inside the app with "Couldn't read the notes folder. Pick it again in Settings.", as 0.20.4 did.
- 15 Dec: locked notes use RustCrypto's `aes-gcm`, `pbkdf2` and `sha2` in Plenty Core (`plenty_crypto::notelock`), byte for byte 0.20.4's format; vectors were made by compiling 0.20.4's own `NoteLock.kt` (Gradle once on this computer, as the App lock's vectors were). With 0.20.4's IV, Rust's seal is the same bytes.
- 15 Dec (people may notice): no "Delete …?" question: Delete goes straight to the bin with "Moved to the bin · Undo" (family answer 36, Standard §6.5; the handover's §5.7 dialog predates it). Empty bin, Take it out of the note (the file is gone for good) and Delete a template (templates have no bin) still ask once.
- 15 Dec (people may notice): backups once a day, the newest 7 kept (answer 20; 0.20.4 and the handover kept 10 and 8); the copy on Plenty Connect has no size limit where the server lists `backup-any-size` (answer 21), older servers keep 48 MB. The words say 7 (`words/changed.json`).
- 15 Dec (people may notice): "No pinned notes. Select a note and tap Pin." (handover §5.1, as holding a note now selects); "Sync with another device" in the too-big words (handover §4 #13).
- 15 Dec: files in a picked folder are made as `application/octet-stream`, so a cloud provider keeps the name as given (0.20.4 picked the type from the name, then renamed when a provider changed it).
- 15 Dec: Export › Plain text keeps 0.20.4's rules (☐ ☑ •, links as "words (address)", photos as [name], ———); exact edge cases of 0.20.4's regular expressions (`***` alone) aren't copied, as the text is for people.
- 15 Dec: the formatted view draws with Slint 1.20's `StyledText`; Find picks each match in the text box (a part of a text box can't be coloured in Slint), and the formatted view shows the count.
- 15 Dec: a note's PDF is Plenty Core's `pdf-writer` (`plenty_pdf::document`, the family's one writer), not `krilla` or `printpdf` (the handover's §14 open question): checkboxes print as `[ ]` and `[x]`.
- 15 Dec: the formatting row's tools, the formatted view, find and the PDF are in Plenty Core (`plenty_ui::markdown`), so Recipes and Plants use the same (handover §11); the line tools act exactly as 0.20.4's (a second Heading takes `## ` off; Code uses three backticks on their own lines when the selection has a line break; Link picks `https://` to type over; Table 1–8 columns, 1–30 rows).
- 15 Dec: About will follow Plenty Core's family order (as every Rust app), not the handover's "Privacy last"; the tab pill is Plenty Core's.

## Held (waiting for Declan's go)

- **Recording inside a note.** The card lists recording among turn 6's hard parts, but 0.20.4 and the design handover have none. Suggested (built): not in 0.21.0 (a rewrite isn't a feature release); a recording shared or picked from another app already goes in as a file; Record a voice note could come later through the audio piece Voice Recorder brings to Plenty Core.
- **Reading the words in a photo.** Also not in 0.20.4 or the handover. Plenty Core 0.17.0's `plenty-ocr` (pure Rust, nothing leaves the phone) is now in `notes-core`. Suggested (engine part built: `files::text_under` puts the words under the photo's link): "Add its text to the note" on a photo tile's hold menu, wired in part 2 only if Declan says yes (the two model files add about 12 MB to the app).
- **Letters outside Western European in a PDF.** Helvetica has no Greek, Cyrillic, Asian letters or emoji, so they print as `?` (0.20.4 used Android's fonts). Suggested (built): Helvetica for 0.21.0; if Declan wants other alphabets, `krilla` with a bundled Noto font inside `plenty-pdf` (bigger app).

## Open questions

- None.

## For the Plenty Core chat

- Branch `notes-core` (from main 0.16.1, with 0.17.0 merged in), Check green: see Plenty Core's STATUS. To release with Notes' pieces before 0.21.0.

## For the Plenty Connect chat

- Handover §11: a thing whose name is typed at the top of its page has no title in its top bar, and its own icons sit before ⋮ (layout sheet page 3, Standard §5.1); printing in the shell list (Standard §17, Declan's yes); Declan's exception for Notes (three improvements in the rewrite release, Standard §19.6); when 0.21.0 is released: Old versions screen and Find in `apps.py`, "Move to a new phone" → "Transfer between devices" in the listing. Backups follow answer 21 (no limit where `backup-any-size` is listed).
