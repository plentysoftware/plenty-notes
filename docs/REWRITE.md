# Plenty Notes 0.21.0: the rewrite's inventory

Everything 0.20.4 does (design handover 1.1.0 §9), ticked as the Rust rewrite does it. **E** = in the engine (`crates/notes`) with tests; **C** = in Plenty Core (`notes-core`); **L** = in the app logic (`crates/logic`); **A** = on screen (part 2); **P** = checked on the Pixel 9a (part 3). A line is done when it has A and P.

## Screens

- [x] Notes (list, compact, grid) · Selecting · Folders · Tags — A (`screens.rs`) · P
- [x] A note: writing, formatted, find, new with Start from, view only, from another app — A (`note.rs`) · P
- [x] Locked note · Old versions · One old version · Details · Export — A · P
- [x] First open · Settings and every page in handover §7 · Recycle bin · the widget picker — A (the picker: Notes in "Pick a note for the widget") · P

## Features

- [x] Three tabs in a coloured bar: Notes, Folders, Tags — A · P
- [x] Your folder: any folder, including Nextcloud, Syncthing or Dropbox, or inside the app — E (any `Tree`), C (`plenty_store::tree`, the shell's `DocTree`, `can_write`), L (picked or inside; can't write → the words to pick it again), A (Settings › Notes folder; Android's `DocTree`) · P
- [x] Folders (and folders inside folders), pins, #tags; search every word of every note (first 200,000 characters) — E, L, A · P
- [x] Sort by changed (both ways), made, title (both ways); list, compact list, grid — E (views), A (Sort by and Show as, grouped) · P
- [x] Formatting row (13 tools) and the formatted view; tables (up to 8 × 30) — C (`plenty_ui::markdown`, `tick`), A · P
- [x] Find in note; details and word count — E (counts), C (find), A · P
- [x] Photos and files: take a photo, choose photos, choose a file; made smaller, location left out; open, send, save a copy, take out — E (`files`), L, A (tiles, hold menu) · P (Take a photo not tried: the camera could show something personal)
- [x] Locked notes (AES-256), lock options, sealed everywhere, out of screenshots — C (`notelock`, vectors from 0.20.4), E (open notes, 5 minutes), C (screen-off count), L (lock, unlock, change, take off, saving sealed, closing when the screen turns off), A (the locked card, Lock options, `secure_while`) · P (closing when the screen turns off: the logic's tests only)
- [x] Old versions: this phone every 10 minutes and Plenty Connect, 30 days, put back — E (`history`), L (a copy before each save, put back, Plenty Connect's), A (the screen) · P
- [x] Templates: five starters, your own, {{date}} {{time}} {{weekday}}, save a note as one — E (`templates`), L, A (Start from, hold +, Settings › Templates) · P
- [x] Export as Markdown (.zip with files), plain text, PDF; print — E (`export`), C (`print`, `plenty_pdf::document`, `markdown::pdf_blocks`), L (`print`), A · P
- [ ] Widgets: New note, A note, Pinned notes; Quick Settings tile; two icon shortcuts (`new`, `search`) — L (`widgets`), A (0.20.4's class names, `PlentyWidget`, `PlentyTile`) · P partly (the classes registered and Pick a note for the widget; placing them waits for Declan: the home screen was off limits)
- [x] Recycle bin, 30 days, back to the folder it was in, photos too — E (`store`, `bin`), L (delete with Undo, Bring it back), A · P
- [x] Shared notes and folders: household or chosen people, can change or view only, or this phone only; Send once; send a folder as a .zip — E (`shares`, `data::folder_zip`), A (the share sheet) · P
- [ ] Plenty Connect: sync and back up, photos and files up to 50 MB; old versions say who and which device — E (`sync`, `history`), L (`connect`), A · not P (no server for a debug build)
- [ ] Sync with another device and through a folder; too-big notes stay and are named — E (`phonesync`), L (`devices`), A · not P (no second phone or folder sync for a debug build)
- [x] Your data: choose what to export and import, Transfer between devices, bring in .md, .txt, .zip; Backups (7 a day, answer 20) — E (`data`, `backup`), L (`data`), A · P (Back up now, Bring in notes; Transfer not tried)
- [x] Open shared text, photos, PDFs as a new note; read or add a .md or .txt from a file app — A (`inbound`) · P
- [x] The shared privacy pieces: App lock, Hide from screenshots, locked notes — A (Close open locked notes) · P (App lock not tried)
- [x] For tinkerers: What's stored, settings as a readable file — E (`settings`), L, A · P
- [x] The takeover of 0.20.4: the same folder, settings, pins, sharing, sync state, old versions, made dates, widgets — E (`takeover`), L (read once into `notes-app.json` with the shared settings and App lock; the folder left byte for byte), A (first open skipped) · P (0.20.4-shaped files placed before the first open; a 0.20.4 debug build won't install beside Declan's apps)
- [x] **New in this release:** long-press selects · Old versions screen · Find icon · formatting icons · one-screen first open · Templates page — A (each) · P

**Permissions:** internet; camera (Take a photo, scanning codes). Nothing else. **Notifications:** none.
