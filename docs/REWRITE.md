# Plenty Notes 0.21.0: the rewrite's inventory

Everything 0.20.4 does (design handover 1.1.0 §9), ticked as the Rust rewrite does it. **E** = in the engine (`crates/notes`) with tests; **C** = in Plenty Core (`notes-core`); **L** = in the app logic (`crates/logic`); **A** = on screen (part 2); **P** = checked on the Pixel 9a (part 3). A line is done when it has A and P.

## Screens

- [ ] Notes (list, compact, grid) · Selecting · Folders · Tags
- [ ] A note: writing, formatted, find, new with Start from, view only, from another app
- [ ] Locked note · Old versions · One old version · Details · Export
- [ ] First open · Settings and every page in handover §7 · Recycle bin · the widget picker

## Features

- [ ] Three tabs in a coloured bar: Notes, Folders, Tags
- [ ] Your folder: any folder, including Nextcloud, Syncthing or Dropbox, or inside the app — E (any `Tree`), C (`plenty_store::tree`, the shell's `DocTree`, `can_write`), L (picked or inside; can't write → the words to pick it again)
- [ ] Folders (and folders inside folders), pins, #tags; search every word of every note (first 200,000 characters) — E
- [ ] Sort by changed (both ways), made, title (both ways); list, compact list, grid — E (views)
- [ ] Formatting row (13 tools) and the formatted view; tables (up to 8 × 30) — C (`plenty_ui::markdown`)
- [ ] Find in note; details and word count — E (counts), C (find)
- [ ] Photos and files: take a photo, choose photos, choose a file; made smaller, location left out; open, send, save a copy, take out — E (`files`)
- [ ] Locked notes (AES-256), lock options, sealed everywhere, out of screenshots — C (`notelock`, vectors from 0.20.4), E (open notes, 5 minutes), C (screen-off count), L (lock, unlock, saving sealed, closing when the screen turns off)
- [ ] Old versions: this phone every 10 minutes and Plenty Connect, 30 days, put back — E (`history`), L (a copy before each save)
- [ ] Templates: five starters, your own, {{date}} {{time}} {{weekday}}, save a note as one — E (`templates`)
- [ ] Export as Markdown (.zip with files), plain text, PDF; print — E (`export`), C (`print`, `plenty_pdf::document`, `markdown::pdf_blocks`)
- [ ] Widgets: New note, A note, Pinned notes; Quick Settings tile; two icon shortcuts (`new`, `search`)
- [ ] Recycle bin, 30 days, back to the folder it was in, photos too — E (`store`, `bin`), L (delete with Undo, Bring it back)
- [ ] Shared notes and folders: household or chosen people, can change or view only, or this phone only; Send once; send a folder as a .zip — E (`shares`, `data::folder_zip`)
- [ ] Plenty Connect: sync and back up, photos and files up to 50 MB; old versions say who and which device — E (`sync`, `history`)
- [ ] Sync with another device and through a folder; too-big notes stay and are named — E (`phonesync`)
- [ ] Your data: choose what to export and import, Transfer between devices, bring in .md, .txt, .zip; Backups (7 a day, answer 20) — E (`data`, `backup`)
- [ ] Open shared text, photos, PDFs as a new note; read or add a .md or .txt from a file app
- [ ] The shared privacy pieces: App lock, Hide from screenshots, locked notes
- [ ] For tinkerers: What's stored, settings as a readable file — E (`settings`)
- [ ] The takeover of 0.20.4: the same folder, settings, pins, sharing, sync state, old versions, made dates, widgets — E (`takeover`), L (read once into `notes-app.json`; the folder left byte for byte)
- [ ] **New in this release:** long-press selects · Old versions screen · Find icon · formatting icons · one-screen first open · Templates page

**Permissions:** internet; camera (Take a photo, scanning codes). Nothing else. **Notifications:** none.
