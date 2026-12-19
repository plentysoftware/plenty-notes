# Plenty Notes: status

## 0.22.0 released (19 Dec 2026)

- **Released:** https://github.com/plentysoftware/plenty-notes/releases/tag/v0.22.0 (pre-release, beta), from `main` 5f6e2b2, Release run 50434534931.
- **Signing:** all three APKs (arm64, armv7, x86_64) checked with `apksigner verify --print-certs`: SHA-256 `1a5e1a45d5a311f2806e65d273ced968aea737f7d70c9c5c8eb4bfe62a45d83b`, the family key.
- **F-Droid:** plenty-fdroid repo.yml 50436263675 green; https://apps.plentysoftware.org/repo/index-v1.json lists 0.22.0.
- **Website:** plentysoftware.org deploy.yml 50438771366 green; plentysoftware.org/apps/notes/ shows 0.22.0.
- **Old releases:** 0.20.4 deleted; 0.21.0 kept as the fallback. Tags kept.

## Alignment round (18 Dec): 0.22.0 ready on `rust` (not released)

**0.22.0 ready:** on Plenty Core v0.33.0 (the submodule at the tag, b75dbcd), `VERSION_CODE` 23, release note `.github/release-note.md`. **All green on `rust` b138750 (19 Dec):** Build 50380488150, Screens 50380488192 (all six screens), Household 50380488653. `android/gradle.properties` gives Gradle 4 GB (packaging ran out of memory before).

- **Core 0.32.0 (from 0.18.0):** Transfer between devices' six buttons and What's stored through `Tapped::Move` (Notes already answered each); Help, Plenty Software and the privacy policy through `Tapped::Open`; Format's Region default names Monday for Australia (Core 0.29.0; alignment part 1, Notes 1); photos through Android's photo picker (`Pick::Image`, one at a time: see Left); licence `GPL-3.0-only`; Slint from `plenty-core/tools/slint.sh` (Build, Release, Screens, `tools/build-rust.sh`); Household on `rust` too; Screens with 180 minutes a screen. With the move come Plenty Core's fixes for every app: About shows the Core version and Privacy is last; wrapped rows no longer drawn over the next; scrolling shared pages keep clear of the gesture bar; tap to type (a swipe over a text box no longer opens the keyboard); first open's buttons scroll with the words at large text; bottom-bar labels keep their room; the screens walk reaches Settings' end and reports one that stops early.
- **The New note button for screen readers:** Core's `MainAction` inside Notes' hold-for-templates button had no `clicked`, so a screen reader's double tap made nothing. It makes a new note now. (The phone check's "two identical New note buttons" were most likely that button and its tap area read twice: check at the next phone round.)
- **Settings' header** says "how Notes looks" (it said Plenty Notes; alignment 5).

### Feature parity (0.22.0)

Against 0.20.4 and everything agreed since; REWRITE.md has each line's marks.

- [x] Three tabs (Notes, Folders, Tags); your folder anywhere (Nextcloud, Syncthing, Dropbox) or inside the app; folders in folders, pins, #tags, search every word
- [x] Sort and views (list, compact, grid); the formatting row (13 tools) and the formatted view; tables
- [x] Find in note; details and word count; photos and files (take a photo, choose photos, choose a file)
- [x] Locked notes (AES-256), old versions (this phone and Plenty Connect), templates, export (Markdown, text, PDF), print
- [x] Widgets (New note, A note, Pinned notes), the tile and shortcuts (placing them on the home screen not tried: off limits)
- [x] Plenty Connect, Sync with another device and through a folder (not tried with a server or a second phone)
- [x] Your data, Backups (the bin and its photos in backups, 17 Dec), the recycle bin, App lock
- [~] **Choose photos picks one photo at a time** (it picked several through the file picker). Plenty Core 0.32.0 asks for the photo picker only, and its `Pick::Image` gives one photo; a several-photos pick in the shell is a Core item (reported).
- Held, waiting for Declan's go (not in 0.20.4): recording inside a note; reading the words in a photo; letters outside Western European in a PDF.

### Left, and why

- Several photos at once: Core (above).
- The phone check's "no visible Folders tab": the bottom bar has Notes, Folders and Tags (`crates/app/src/lib.rs`); Plenty Core 0.32.0's walk now pictures every tab, so the next Screens run shows it.
- The fields moving when the keyboard opens (finding 2) is Slint's Android window resize, the same in every form: for the Plenty Core list.
- The Welcome's Join (scan only): left for Core 0.33.0's one Join Plenty Connect flow.

## Version

Released: **0.21.0 (beta), rewritten in Rust** (15 Dec 2026, `v0.21.0 at ee4c34f`), on `main` and `rust`, VERSION_CODE 22 (APKs 221, 222, 223), on **Plenty Core 0.18.0** (da60e6b, Notes' pieces released). Before it: 0.20.4 (beta), Kotlin (VERSION_CODE 21).

## The Rust rewrite (branch `rust`)

- **Part 1 (15 Dec, done):** the outline, the engine (`crates/notes`), Plenty Core's pieces (`notes-core`), the logic started.
- **Part 2 (15 Dec, done):** the logic finished (`crates/logic`: Plenty Connect's round, Sync with another device and through a folder, Your data and Backups, the Notes folder and Templates pages, widgets, tile, shortcuts, a note's PDF, locked notes, old versions); the app (`crates/app`: every screen of handover §5 and §7); `android/` with 0.20.4's names; Build and Release as Budget's. Plenty Core gained `markdown::tick` (a box ticked in the formatted view). Checked here: `cargo ndk check` and clippy for Android; GitHub builds the APKs.
- **Part 3 (15 Dec, the Pixel 9a check, done):** GitHub's debug APK on the Pixel with made-up data; 16 things fixed on `rust` and 5 on Plenty Core's `notes-core` (037402e, Check green; the submodule points at it). Screenshots: `/srv/plenty-inbox/4-Apps/Notes/20261215 Notes 0.21.0 Pixel screenshots/`.
- **Done:** Declan's click-test; `notes-core` merged and released as Plenty Core 0.18.0, the submodule moved to it, then 0.21.0 released.
- **Backups carry the bin (17 Dec, for the next update):** Backups and Transfer between devices now hold `.trash` too (`EVERYTHING` gained `Part::Bin`; the docs said they did); bringing one in puts the notes back in the bin. Test `the_bin_goes_in_the_backup_and_comes_back_to_the_bin`. `rust` 91390eb + e0b3b55, Build 49874442075 green. README's Backups line updated.
- **A binned note's photos go with it (17 Dec, for the next update):** Backups, Transfer and Choose what to export (with the bin ticked) now carry `.trash/.files/<when>/…` too; bringing one in puts them back where the bin expects them, so putting the note back shows its photos. A bin photo already there isn't brought in twice; odd paths there (`..`, a name starting with a dot, a folder that isn't a time) are refused. Test `a_binned_notes_photo_comes_back_with_it`. `rust` a018d64 + ad7d792, Build 49878288644 green.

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
- 17 Dec: the old Kotlin app/ removed on rust; main gets it at the next release. Screens now checks the Rust app with Plenty Core's screens check on the six screens, as Calendar and Camera do. Before the first start, tools/screens-before.sh has the made-up person allow screenshots (shared_prefs/Prefs.xml, taken over at the first start): until that's answered the app hides itself, so every picture was black (Price Tracker's find, 17 Dec); a broken step fails the check, and it adds the test data as before (tools/screens-seed.sh). Household keeps plenty-apps' shared check (its scenarios and the release build), whose one Gradle task, android/'s :app:checkDebug or :app:checkRelease, builds the Rust library for the emulator first (tools/build-rust.sh), as Files and Music do; its pictures are still black (it has no step before the first start). The root settings.gradle.kts, build.gradle.kts and gradle/libs.versions.toml went with app/ (the Rust build uses android/'s own); gradlew, gradle/wrapper and gradle.properties stay. tools/words.py read app/'s strings once; to run it again, take them from the old tag.
- 17 Dec, Declan ("all yes"): **every app's backup carries the bin** (restoring brings back what was binned in the last 30 days). Checked on `rust`: this app's backup already does (`data::tests::the_bin_goes_in_the_backup_and_comes_back_to_the_bin`). Also: Screens pictures keep showing the app already set up for first open; the privacy round's design calls are accepted as in Plenty Core's STATUS.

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
