20261215 · Plenty Notes Rust outline · 1.0.0

# Plenty Notes in Rust: the outline

**For:** Declan. **From:** the build session, 15 December 2026. **Built from:** `Handovers/20261214 Plenty Notes design handover 1.1.0.md`, the Standard 3.2.0, the layout sheet 2.2.0, the family review answers 1.0.0, the Notes card, today's app (0.20.4, `main` 04b1edb) and the released Rust apps (Warranty is the closest shape: an engine, the app logic, the screens, the shell). Declan said to keep flowing through apps when the answers already exist, so work started straight after this was written, on the family's earlier answers. Anything that truly works differently and couldn't be decided is under "Held" in the repo's `docs/STATUS.md`, with the answer that was built.

## What gets built

Plenty Notes **0.21.0 (beta)** (family answer 73), VERSION_CODE 22 and up (0.20.4 is 21), one APK per processor. Everything 0.20.4 does, on Plenty Core, with the same app ID (`org.plentysoftware.notes`), key, icon, colours and data, plus the handover's six improvements: hold to select, Old versions as a screen, Find as a button, the formatting row's real icons, one-screen first open, Templates as a page.

**The notes folder stays the data.** Notes are plain `.md` files in the folder the person picked (or `files/Notes` inside the app). The rewrite reads that same folder and carries on: nothing is moved, renamed or rewritten on update.

## The hard parts, and how each is done

| Part | How |
|---|---|
| **The editor and formatting** | Notes stay Markdown as typed (no hidden rich-text format), so other apps and computers read them. The text box is Plenty Core's, keeping the selection; the 13 tools (Add a photo or file, Heading, Bold, Italic, Strikethrough, Bullet list, Checkbox, Numbered list, Table, Quote, Code, Dividing line, Link) are plain Rust on the text and selection, in Plenty Core (`plenty_ui::markdown`), so Recipes and Plants use the same. The formatted view reads Markdown with `pulldown-cmark` into blocks Slint draws (headings, lists, ticks in the accent with the words crossed out, tables, quotes, code, links, photos in place; web pictures never fetched). Find in a note is the same piece ("3 of 7", marked in both views). Saves by itself 1.5 seconds after typing stops. |
| **Photos and files** | They stay where 0.20.4 put them: `.attachments/` next to the note, linked the ordinary Markdown way, so other Markdown apps still show them. Photos made smaller (longest side 2560 px) and saved again as JPEG at 85 with Plenty Core's `picture` (the `image` crate: the re-encode drops where and with what phone they were taken; EXIF turning applied first); small PNGs, GIFs and small WebPs kept as they are. Up to 50 MB each; over 8 MB streamed. Tiles under the text (96dp) use Plenty Core's tile strip. |
| **Locked notes (encryption)** | **RustCrypto's `aes-gcm`, `pbkdf2` and `sha2`** (MIT or Apache-2.0), already in Plenty Core's `plenty-crypto` for every Plenty file lock. Why: pure Rust (no C), audited, constant-time AES on phones with the ARM crypto instructions, and they do exactly what 0.20.4's Java does (AES-256-GCM, PBKDF2-HMAC-SHA256). **Today's locked notes stay readable** because the format is kept byte for byte: the notice line, then `<!-- plenty-lock v1 <rounds> <salt> <iv> <sealed> -->` (base64url, no padding), 600,000 rounds for new locks, 100,000 to 5,000,000 accepted, a 16-byte salt per note, a 12-byte IV, AAD `plenty-notes-lock-v1`, the password as UTF-8 (as Java's PBKDF2 does); photos and files in a locked note as `PNLOCK1` + IV + sealed bytes with `PNLOCK1` as AAD. Test vectors are made by the same Java calls 0.20.4 makes (a small generator in `tools/`, run with the JDK on this computer) and checked both ways in Plenty Core (`plenty_crypto::notelock`): Rust opens what Java sealed, and Java's rules open what Rust seals. Unlocked notes are only in memory and close 5 minutes after leaving them or when the screen turns off. Locked notes are kept out of screenshots. |
| **Recording** | Not in 0.20.4 and not in the design handover, so **not in 0.21.0** (a rewrite isn't a feature release). A recording shared or picked from another app already goes in as a file. Recording inside Notes would use the shared audio piece Voice Recorder brings to Plenty Core (turn 11): **Held**, with that as the suggested answer. |
| **Reading text (OCR)** | Not in 0.20.4 or the handover either. Plenty Core 0.17.0 brings `plenty-ocr` (`ocrs` and `rten`, pure Rust, models pinned by SHA-256) for Budget. Suggested answer, built behind the photo tile's hold menu once 0.17.0 is on `main`: **"Add its text to the note"** on a photo in a note, the words read on the phone and put under the photo (nothing leaves the phone). **Held** as new, so Declan can say no; it costs nothing until used (the models download with the app's first use, as Budget's). |

## The crates

| Crate | Where | What |
|---|---|---|
| `notes` (the engine) | `crates/notes` | The notes folder (through a `Tree` trait, so it's tested on a plain folder): notes, titles and file names, folders, pins, #tags, previews, ticks, word counts and details, search (first 200,000 characters), sorts, chips and views; photos and files (`.attachments`, names, links, moving with the note, the bin, tidying); the bin (`.trash`, its names, `.trash/.files/<when>`, 30 days, back where it was); templates (`.templates`, the five starters, `{{date}}` `{{time}}` `{{weekday}}`); old versions (`note_history/`, every 10 minutes, 50 per note, 30 days; the server's versions and who made them); made dates (`notes_made.json`); locked notes (Plenty Core's sealing, and the open-notes memory); sharing and "this phone only" (`plenty_note_shares`); Plenty Connect's record shapes (collection `notes`, ids from the path's hash, files by hash, `null` clears, templates private, refusals in words); Sync with another device's records (`n/`, `f/`, `t/`, too big); import and export (the .zip layout both ways, a folder's .zip, `.md`/`.txt`, limits); export as Markdown, plain text and PDF rows; backups' names; the settings keys; the takeover of 0.20.4's files; the words (0.20.4's exactly, plus the new ones). No screens, no phone calls. |
| `notes-logic` | `crates/logic` | What's kept beside the folder, the takeover into it, every change people make (with the bin and Undo), autosave, the lock timer, old versions, sync rounds with files, Your data and Backups, widgets and shortcuts, tested on the computer through a `Phone` trait with a fake (as Warranty). |
| `app` | `crates/app` | Slint screens on `plenty-ui` (part 2). |
| `android/` | | The shell's manifest with 0.20.4's names (`NotesActivity`, `NoteEditorActivity`, `NotesSettingsActivity`, `.SettingsEntry`, the three widget receivers, the tile service, `FileProvider`), one APK per processor (part 2). |

**Plenty Core pieces first** (branch `notes-core` from `main` 0.16.1; Budget's `budget-core` adds plenty-ocr, step screens, charts and CSV, which aren't built again):

1. `plenty-crypto::notelock`: the `plenty-lock v1` text and `PNLOCK1` file formats, with Java-made vectors.
2. `plenty-ui::markdown`: the 13 line tools, the formatted view's blocks (pulldown-cmark), plain text, find in text; the Slint `FormatRow` (13 icons, 48dp, scrolls sideways, curved top corners in the app colour), `MarkdownView` and the `GroupedMenu` (the note's grouped ⋮, and Sort by / Show as with ticks).
3. `plenty-store::tree`: a folder tree (nested folders, read, write, rename, move, delete, sizes and times, streamed), with a plain-folder version for tests and the inside-the-app folder.
4. The shell: the picked folder as that tree through Android's document providers (and whether a taken-over permission can still write), printing a PDF through Android's print service (Declan's yes), the screen-off signal for closing locked notes.
5. `plenty-pdf`: a note as A4 pages (headings, paragraphs, lists, ticks, quotes, code, tables, photos in place, page numbers).
6. Sample screens in Core's sample app and the docs (SHELL.md, UI-CHANGES.md, STATUS.md).

Already in Plenty Core and reused: selecting (`SelectBar`), the picker pieces, `FormScreen` with its pinned Save, `ChooserScreen`, the bin page, the first-open screen, Settings pages, files by hash, photos (`picture`), `Pick::Photo`, `Pick::OpenMany`, sharing in and out, `secure_while` (out of screenshots), widgets and shortcuts, the phone and folder sync runner, backups.

**Other people's crates** (each `cargo deny`-checked, credited in About and the README):

| Job | Crate | Licence | Note |
|---|---|---|---|
| Markdown | `pulldown-cmark` | MIT | CommonMark with tables, task lists, strikethrough; pure Rust; in `plenty-ui` |
| Sealing | `aes-gcm`, `pbkdf2`, `sha2` (in Core) | MIT or Apache-2.0 | RustCrypto, as every Plenty lock |
| Photos | `image` (in Core) | MIT or Apache-2.0 | Already Core's `picture` |
| .zip | `zip` + `flate2` (pure-Rust deflate) | MIT, MIT or Apache-2.0 | As Warranty |
| PDF | `pdf-writer` (Core's `plenty-pdf`) | MIT or Apache-2.0 | The family's one writer (Core decision, 15 Dec), not `krilla`/`printpdf`; Helvetica's letters only, see Held |
| Dates | `jiff` | MIT or Unlicense | The family's |
| JSON, hashes | `serde_json`, `sha2`, `base64` | MIT or Apache-2.0 | As Plenty Core |
| Text reading | `plenty-ocr` (Core 0.17.0: `ocrs`, `rten`) | MIT or Apache-2.0 | Held (above) |

Nothing wraps C or C++. No Markwon, commonmark-java or Fossify code: the About credits list the crates.

## Order

1. This outline; branch `rust` (workspace as Warranty's, Plenty Core as a submodule); GitHub's Build running the engine's tests.
2. Plenty Core's sealing (`notelock`) and folder tree first, as the engine stands on them.
3. The engine, with its tests and vectors from 0.20.4 (locks, ids, names, previews, tags, the bin's names, templates, the zip both ways, records).
4. Plenty Core's editor pieces, PDF, print and screen-off, sample screens, docs; Core's Check green.
5. `crates/logic` (what's kept, the takeover, the `Phone` trait with a fake).
6. Part 2: the app crate (every screen in §5 and §7), `android/`, workflows, GitHub's APK.
7. Part 3: Pixel 9a checks; Plenty Core released with Notes' pieces; then 0.21.0 (beta).

## How long

Part 1 (outline, engine, Plenty Core pieces, logic): about a day. Part 2 (screens, Android, workflows): about two days (the editor and formatted view are the biggest screens in the family so far). Part 3 (phone checks, fixes, release): about half a day, plus Declan's click-test.

## Decisions taken from the family's earlier answers (recorded in STATUS)

- Version 0.21.0, as every rewrite (answer 73).
- No delete questions (answer 36, Standard §6.5): deleting a note goes straight to the bin with "Moved to the bin · Undo" (the handover's §5.7 dialog predates it). Empty bin, Take it out of the note (the file is gone for good) and Delete a template (templates have no bin) still ask, as "gone for good asks once".
- Backups: once a day, newest 7 (answer 20), not the handover's 8; no size limit for the copy on Plenty Connect when the server lists `backup-any-size`, older servers keep the 48 MB limit (answer 21, Plenty Core 0.11.0).
- Hide from screenshots on by default with the one-time question (answer 23); locked notes always out of screenshots.
- "Device" in pairing and Transfer words (Plenty Core's `replaces`, the family's answer to the handover's §14 question).
- About in Plenty Core's family order (as every Rust app), not "Privacy last"; the tab pill as Plenty Core's.
- PDFs written with Plenty Core's `pdf-writer` (the handover's §14 open question: one writer for the family).
