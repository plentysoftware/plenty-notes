# Plenty Notes: status

## Released

- **0.22.0 (beta), 19 Dec 2026**, on Plenty Core 0.33.0: [release](https://github.com/plentysoftware/plenty-notes/releases/tag/v0.22.0), signed with the family key, on F-Droid and the website.
- **0.22.1, the restore fix** (branch `fix-0221`, 0cdfc9b, for the coordinator to release): your own notes, shared folders and templates come back after a reinstall or on a new phone (NOTE-01, SYNC-01), through Plenty Core's restore, as 0.20.4. Tests `your_own_notes_from_an_old_install_come_back`, `what_is_here_already_is_known_to_the_restore`.

## Being worked on: 0.23.0 (UI round, standing go from the outcome letter 1.1.0)

**Part one, on Core 0.33.0 (branch `ui-0230`, with 0.22.1 merged in):**
- Sweeps: W1 (Settings card line, no full stop; test `settings_card_is_short_and_has_no_full_stop`), W4 (short name inside the app: Inside Notes, the folder inside Notes, When you open Notes), W5 (GPL-3.0-or-later in Cargo and About), W6 (version read from the build; test `version_matches_android`), W10 (release.yml's actions pinned by commit), W11 and W12 (checked: no change, see Decisions), P4 (this file).
- NOTE-04: the unused "10 minutes" constant gone. NOTE-03's part: background sync every 15 minutes for new installs (was 60).
- Small screens (Pixel 3a check): Start from's template chips wrap into rows that fit (they ran off the edge; test `start_from_chips_wrap_to_the_width`); the formatting row wraps onto a second row where 13 tools don't fit (Table was cut off).

**Part two, waits for Core 0.34.0:** the Sort menu centred with a light blur, Cancel and tap-outside (NOTE-05, C1); the top bar in the family order, and the title's room (C2; the 3a's "squeezed title" is Core's TopBar); the loading bar (C3); the search field (C4); honest "Synced" with what came down (NOTE-02) and the join runner (C9); your two phones in step (decision 7) and the sync time owned by Core (NOTE-03); several photos at once (NOTE-07); then 0.23.0's version, release note and phone check.

## Held (waiting for Declan's go)

- Recording inside a note; reading the words in a photo; letters outside Western European in a PDF.

## Decisions made for Declan

- 20 Dec (0.22.1): restore as 0.20.4: the same note isn't doubled; one with different text at the same place stays, and yours comes back beside it ("Shopping 2"). Nothing on the phone is changed or deleted; notes kept on this phone only are left alone; yours never go into Household or a folder someone shared (they come back at the top). It takes back from installs Plenty Connect lists as removed or replaced; two phones in use at once come with Core 0.34.0.
- 20 Dec (W11): single notes go straight to the bin with Undo. Still asked, because they can't be undone: Empty the bin, Delete a template, Clear old versions on this phone, Take a photo or file out of a note (the file is deleted). Folders are deleted only when empty.
- 20 Dec (W12): Notes sends no notifications, so Settings has no Notifications row (by design).
- 20 Dec: the 3a's `_hello from the 3a_` is the Italic tool doing its job: with nothing selected it puts `__` in with the cursor between, so a tap on Italic before typing gives that. Not a fault.
- 20 Dec: the 3a's "Settings rows under the gesture bar" came from layout bounds: Core's Settings page keeps the gesture bar's room outside its scroll, so the rows there are ones scrolled past the end of the view. To look at on the phone.
- 20 Dec: the formatting row is Notes' own copy of Core's (same look and tools) until Core's FormatRow wraps too (for the Core list; Recipes and Plants share it).
- 15 Dec: locked notes keep 0.20.4's format byte for byte; Backups are Core's page, the newest 7 kept, bin included; the notes folder is never moved or rewritten; only changed records go up.

History before 0.22.0 is in git and in the inbox's Notes card.
