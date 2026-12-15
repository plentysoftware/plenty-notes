# Plenty Notes: status

## Version

Released: **0.20.4 (beta)**, Kotlin (VERSION_CODE 21). In the works: **0.21.0 (beta), rewritten in Rust** on branch `rust` (VERSION_CODE 22; APKs 221, 222, 223), Plenty Core as a submodule at `notes-core`.

## The Rust rewrite (branch `rust`)

- **Part 1 (15 Dec, done):** the outline, the engine (`crates/notes`), Plenty Core's pieces (`notes-core`), the logic started.
- **Part 2 (15 Dec, done):** the logic finished (`crates/logic`: Plenty Connect's round, Sync with another device and through a folder, Your data and Backups, the Notes folder and Templates pages, widgets, tile, shortcuts, a note's PDF, locked notes, old versions); the app (`crates/app`: every screen of handover §5 and §7); `android/` with 0.20.4's names; Build and Release as Budget's. Plenty Core gained `markdown::tick` (a box ticked in the formatted view). Checked here: `cargo ndk check` and clippy for Android; GitHub builds the APKs.
- **Next:** part 3, the Pixel 9a check (see the report's list), then Plenty Core released with Notes' pieces and the submodule moved to it, then 0.21.0.

## Decisions made for Declan

- 15 Dec: workspace as Warranty's (0.21.0, answer 73); the notes folder is never moved or rewritten; the takeover reads 0.20.4's files once into `files/plenty-notes/notes-app.json`; old versions stay in `files/note_history`; a picked folder that can't be written falls back to the app's own with "Couldn't read the notes folder. Pick it again in Settings."
- 15 Dec: locked notes with RustCrypto in Plenty Core (`notelock`), 0.20.4's format byte for byte; keys are made away from the screen ("Opening…", "Locking…").
- 15 Dec (people may notice): Delete goes straight to the bin with "Moved to the bin · Undo" (answer 36); Empty bin, Take it out of the note and Delete a template still ask once.
- 15 Dec (people may notice): Backups are Plenty Core's page (how often, how many, the folder, a password), the newest 7 kept (answer 20); 0.20.4's Back up every day becomes Daily. The copy on Plenty Connect has no limit where the server lists `backup-any-size`, else 48 MB.
- 15 Dec (people may notice): holding a folder opens its menu (New note in it, New folder inside, Rename, Share and where it's kept, Send a copy, Delete); holding a note selects (handover §4 #1).
- 15 Dec (people may notice): a new note's file is made once something is typed (an empty new note leaves nothing behind); Start from shows until then.
- 15 Dec: the formatted view's ticks change the text through Plenty Core's `markdown::tick` (shared with Recipes and Plants); Find picks each match in the text box, the formatted view shows the count.
- 15 Dec: Plenty Connect's round is 0.20.4's `NotesSync` in Rust (`notes_logic::connect`); only changed records go up (a hash kept per record), so the first round after the update sends each note once more (same ids: nothing doubles).
- 15 Dec: Sync with another device names each photo or file by its place in the notes folder and sends it by hash; 0.20.4's records otherwise.
- 15 Dec: photos and files are tidied once a day (30 days unlinked), except while any note is locked (its links are sealed, so its files can't be told apart).
- 15 Dec: Add the Quick Settings tile shows how (Plenty Core can't ask Android to add a tile yet); the three widgets each have Add rows.
- 15 Dec: a note's PDF is Plenty Core's `pdf-writer`; About follows Plenty Core's family order.

## Held (waiting for Declan's go)

- **Recording inside a note.** Not in 0.20.4 or the handover. Suggested (built): not in 0.21.0; a recording shared from another app goes in as a file; later through Voice Recorder's audio piece.
- **Reading the words in a photo.** Suggested (engine part built, `files::text_under`; not wired): "Add its text to the note" on a photo tile's hold menu, if Declan says yes (about 12 MB more).
- **Letters outside Western European in a PDF.** Suggested (built): Helvetica for 0.21.0 (others print as `?`); `krilla` with a Noto font if wanted.

## Open questions

- None.

## For the Plenty Core chat

- Branch `notes-core`: Notes' pieces plus `markdown::tick`, Check green. To release with Notes' pieces before 0.21.0. Wanted later: asking Android to add a Quick Settings tile (`StatusBarManager.requestAddTileService`).

## For the Plenty Connect chat

- Handover §11 (title-less top bar for things named on their page; printing in the shell list; Declan's exception for three improvements; Old versions screen and Find in `apps.py`; "Transfer between devices" in the listing); backups per answer 21.
