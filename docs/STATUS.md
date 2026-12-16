# Plenty Notes: status

## Version

Released: **0.21.0 (beta), rewritten in Rust** (15 Dec 2026, `v0.21.0 at ee4c34f`), on `main` and `rust`, VERSION_CODE 22 (APKs 221, 222, 223), on **Plenty Core 0.18.0** (da60e6b, Notes' pieces released). Before it: 0.20.4 (beta), Kotlin (VERSION_CODE 21).

## The Rust rewrite (branch `rust`)

- **Part 1 (15 Dec, done):** the outline, the engine (`crates/notes`), Plenty Core's pieces (`notes-core`), the logic started.
- **Part 2 (15 Dec, done):** the logic finished (`crates/logic`: Plenty Connect's round, Sync with another device and through a folder, Your data and Backups, the Notes folder and Templates pages, widgets, tile, shortcuts, a note's PDF, locked notes, old versions); the app (`crates/app`: every screen of handover §5 and §7); `android/` with 0.20.4's names; Build and Release as Budget's. Plenty Core gained `markdown::tick` (a box ticked in the formatted view). Checked here: `cargo ndk check` and clippy for Android; GitHub builds the APKs.
- **Part 3 (15 Dec, the Pixel 9a check, done):** GitHub's debug APK on the Pixel with made-up data; 16 things fixed on `rust` and 5 on Plenty Core's `notes-core` (037402e, Check green; the submodule points at it). Screenshots: `/srv/plenty-inbox/4-Apps/Notes/20261215 Notes 0.21.0 Pixel screenshots/`.
- **Done:** Declan's click-test; `notes-core` merged and released as Plenty Core 0.18.0, the submodule moved to it, then 0.21.0 released.

## Checked on the Pixel 9a (15 Dec, part 3)

- **Works:** first open; the takeover of 0.20.4-shaped files put in the app's folder before its first open (settings, pins, "this phone only", made dates, old versions, Daily backups, templates started; the notes folder byte for byte; first open skipped); Notes as list, compact and grid, Sort by and Show as, chips, search ("No notes match."), hold to select (Pin, Move, Delete with Undo, ⋮); Folders (hold for the menu, New folder inside); Tags; hold + for templates; the note: typing with autosave, renaming by the title, all 13 tools on a selection or line, the table dialog (8 columns at most), ticks in the formatted view, photos in place, Find, the keyboard and formatting row together, photo tiles and their hold menu, Choose photos (made smaller to 2560 px, a made-up GPS position dropped), Details, Export (.md as a .zip with its photos, PDF, .txt to the share sheet), Print (preview only, 3 pages), Send once (QR) and the share sheet (opened only), Move to folder (photos and sharing follow), Old versions and One old version with Put back; Settings in the family order ending Help, Send feedback, About, Plenty Software, and every page; the bin's Bring it back; Templates (Change it); Backups (Back up now to a picked folder); Bring in notes (.zip); a picked folder through DocTree (read, tick, a photo into its `.attachments`, back to the inside one); shared text, a shared photo (from the system Files app) and a .md opened from a file app (Add to my notes); both shortcuts; the widgets' and tile's 0.20.4 class names registered; Pick a note for the widget (a made-up widget id).
- **Locked notes:** a note sealed by 0.20.4's Java (vectors) opens here; lock, wrong password, change the password, Close it now, take the lock off, lock again; each new seal opens by 0.20.4's rules (checked with Python's PBKDF2 and AES-GCM). **600,000 rounds take about 1.8 s** to lock or open (made away from the screen); out of screenshots (the window's SECURE flag) while one is on screen, cleared after.
- **Fixed (on `rust` 9ce6b95 and f4e2253; Plenty Core `notes-core` 037402e):** Back right after unlocking a note closed the app; the bottom bar kept the old tab after Back or a folder's tap; a note's title stretched, leaving a gap over the text (Start from's chips far from their label); ☐ ☑ and the folder line's ⏷ showed as empty boxes (Slint's fonts on Android lack them: now □ ✓ and Core's chevron); a link showed its Markdown on a card; the tick pill's text ran over its edge; grid cards spread their lines and ignored the 3-line preview; a note named like another (" 2") was renamed on every save; headings now bold in the formatted view; old versions say "You, on Pixel 9a"; a shared note takes its subject as its title (0.20.4); the Search shortcut puts the cursor in the box; after picking a widget's note, back to the home screen; Send once showed for only locked notes (sending nothing); Templates' note used ⋮; a template's folder line told TalkBack "Tap to move"; Core: Help opened a page that isn't there (all apps with a help page), find's box takes the focus, Previous match is a chevron.
- **Not checked, and why:** closing open locked notes when the screen turns off (the phone mustn't be locked or turned off, and Android refuses a SCREEN_OFF broadcast from adb; `crates/logic`'s tests cover the count); tapping a link in a note and Help (each opens Declan's own browser; Help's row is covered by Plenty Core's test); Take a photo (the camera could show something personal); the update over a real 0.20.4 (a 0.20.4 debug build won't install beside Declan's apps: the shared permission, as Budget and Warranty found), so the takeover was checked with its files placed by hand and by the logic's tests; placing widgets and the tile (home screen and Quick Settings are off limits); Plenty Connect, Transfer, Sync with another device and through a folder (no server or second phone for a debug build); App lock; tablets.

## Decisions made for Declan

- 15 Dec: **released 0.21.0 with one known rough edge**: leaving Notes with the search box focused brings the keyboard back over an empty box on return (Slint's Android backend, family-wide, for the Plenty Core chat). People may notice: tap Back to hide it.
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

- 15 Dec (part 3, people may notice): cards show □ and ✓ for a note's checkboxes (☐ and ☑ aren't in the fonts Slint finds on Android); a card's link shows its words only; old versions on this phone say "You, on <this phone's name>"; a shared note takes the sender's subject as its title, as 0.20.4; after picking a widget's note the app steps back to the home screen, as 0.20.4.
- 15 Dec (part 3): the line tools keep 0.20.4's toggle (a bullet line given Checkbox becomes `- [ ] - …`); switching a list's kind in one tap is a suggestion for the Plenty Core chat, not built. Bring in notes keeps an existing photo of the same name rather than overwriting it (nothing of yours changes), as the engine's rule.
- 15 Dec (part 3): not fixed: leaving Notes with the search box focused (Back out of the app) brings the keyboard up over the empty box on return. `stateAlwaysHidden` and giving the focus back on leaving didn't stop it (Slint's Android backend shows it again; every Rust app): for the Plenty Core chat. Back to Settings' main page opens it at its top (Plenty Core's, as every app).

## Held (waiting for Declan's go)

- **Recording inside a note.** Not in 0.20.4 or the handover. Suggested (built): not in 0.21.0; a recording shared from another app goes in as a file; later through Voice Recorder's audio piece.
- **Reading the words in a photo.** Suggested (engine part built, `files::text_under`; not wired): "Add its text to the note" on a photo tile's hold menu, if Declan says yes (about 12 MB more).
- **Letters outside Western European in a PDF.** Suggested (built): Helvetica for 0.21.0 (others print as `?`); `krilla` with a Noto font if wanted.

## Open questions

- None.

## For the Plenty Core chat

- Branch `notes-core` (037402e): Notes' pieces, `markdown::tick` and part 3's fixes (Help opens the help page in every app; find takes the focus; `search-focus`; `opened_subject`; `done_setting_up`), Check green. To release with Notes' pieces before 0.21.0. Wanted later: asking Android to add a Quick Settings tile (`StatusBarManager.requestAddTileService`).
- Family-wide, seen on the Pixel: ☐ ☑ ⋮ ⏷ ✔ draw as empty boxes in Slint on Android (its font fallback skips Noto Sans Symbols); a text box in a dialog doesn't take the focus when the dialog opens; `BottomBar { current: … }` bound one way loses the binding after a tap (use `<=>`); the keyboard comes back over an empty search box after leaving the app with it focused (Slint's Android backend; `stateAlwaysHidden` doesn't stop it); the Format page says "Region default: 12-hour" while times follow the phone's 24-hour setting; menus have no icons (the Notes design has them); Undo on the message is accent on a light card (low contrast); switching a list line's kind (bullet to checkbox) in one tap.

## For the Plenty Connect chat

- Handover §11 (title-less top bar for things named on their page; printing in the shell list; Declan's exception for three improvements; Old versions screen and Find in `apps.py`; "Transfer between devices" in the listing); backups per answer 21.
