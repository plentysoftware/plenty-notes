# Plenty Notes: status

## Released

- **0.22.0 (beta), 19 Dec 2026**, on Plenty Core 0.33.0: [release](https://github.com/plentysoftware/plenty-notes/releases/tag/v0.22.0), signed with the family key, on F-Droid and the website.

## Being worked on

- **0.22.1, the restore fix (UI round, data loss doesn't wait):** branch `fix-0221` from `main`. After a reinstall or on a new phone, Notes now takes back your own notes, shared folders and templates from Plenty Connect, as 0.20.4 did (NOTE-01, SYNC-01: the Rust round dropped every own note made by another install). It uses Plenty Core's restore (`Client::restore`, the server's "move"), planned by `notes_logic::connect::Restore` and written only once the server has moved each record onto this install. Tests: `your_own_notes_from_an_old_install_come_back`, `what_is_here_already_is_known_to_the_restore`.
- **0.23.0 (UI round):** part one on Core 0.33.0 (branch `ui-0230`), part two on Core 0.34.0.

## Held (waiting for Declan's go)

- Recording inside a note; reading the words in a photo; letters outside Western European in a PDF.

## Decisions made for Declan

- 20 Dec (0.22.1): restore as 0.20.4: a note already here at the same place with the same text isn't doubled; one with different text there stays, and yours comes back beside it ("Shopping 2"). Nothing on the phone is changed or deleted; notes kept on this phone only are left alone; your own notes never go into Household or a folder someone shared with you (they come back at the top). Photos and files come back by their hash, with the pin, sharing and last-changed time.
- 20 Dec (0.22.1): the restore takes back from installs Plenty Connect lists as removed or replaced (a reinstall, a new phone). Two phones of yours in use at once staying in step (decision 7) comes with Core 0.34.0's one sync round.
- 15 Dec: Delete goes straight to the bin with "Moved to the bin · Undo"; Empty bin, Take it out of the note and Delete a template ask once (they can't be undone).
- 15 Dec: Backups are Plenty Core's page, the newest 7 kept; they carry the bin and its photos (17 Dec).
- 15 Dec: locked notes keep 0.20.4's format byte for byte; keys are made away from the screen.
- 15 Dec: the notes folder is never moved or rewritten; a picked folder that can't be written falls back to the app's own.
- 15 Dec: only changed records go up to Plenty Connect (a hash kept per record).

History before 0.22.0 is in git and in the inbox's Notes card.
