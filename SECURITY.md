# Security and privacy

Plenty Notes is built on one rule: **your data is yours.** This page says exactly what that means, so you (or anyone)
can check it against the code.

## What it promises

- **No ads, no analytics, no tracking, no crash reporting, no account.** The app contains no advertising or
  analytics libraries and never talks to Plenty Apps or anyone else on its own.
- **Your data stays on the phone**, in the app's private storage, which other apps can't read.
- **No accidental cloud copies.** Android's cloud backup and device-to-device copy are switched off for the app
  (`allowBackup="false"` and `dataExtractionRules` excluding everything), so nothing ends up in Google's cloud.
  You move data yourself with *Move your data*, or through your own Plenty Connect server.
- **Encrypted when it leaves.** To a Plenty Connect server: every request is signed with a key made in the phone's
  hardware keystore (it can't be copied out), and the content is encrypted (P-256 key agreement, HKDF-SHA256,
  AES-256-GCM) to the server's key, which the phone checks against the fingerprint in the QR code. To another
  phone: encrypted with a one-time key that's only in the QR code, and only to a phone on the same Wi-Fi.
- **Sync with your other phone** (Other ways to sync): the two phones pair once by QR code and both confirm a
  six-digit code; every round after that is mutually authenticated and encrypted with fresh keys (ECDH P-256,
  HKDF, AES-256-GCM), only on your own Wi-Fi, and only while a round runs. Each photo or file is checked against
  its SHA-256 before it's kept. Notes shared with you, Household and notes kept on this phone only never go; a
  locked note goes sealed, its photos and files too. Sync through a folder locks its files with a password
  (PBKDF2-SHA256, 600,000 rounds, AES-256-GCM).
- **No plain http on the internet.** http:// is only used for addresses on your own network (192.168..., 10...,
  .local, Tailscale); anything going out to the internet must be https.
- **App lock**: fingerprint, PIN or pattern (Settings, Privacy and security). PINs and patterns are stored as a
  salted PBKDF2-SHA256 hash, not the PIN itself.
- **Hide from screenshots**: keeps the app out of screenshots, screen recordings and the recent-apps preview.
- **Only the permissions it needs**, each explained when it's asked for.
- **Settings files never hold secrets**: saving your settings to a file leaves out PINs, keys, tokens, passwords
  and server addresses.
- **Locked notes**: a note (and its photos and files) can be sealed with a password of its own: AES-256-GCM with
  a key from PBKDF2-SHA256 (600,000 rounds, a salt for each note), done on the phone. The file, backups, exports
  you didn't unlock, your other phone and the Plenty Connect server only ever hold the sealed note, so the server
  can't read it (and its web page never shows or changes a locked note).
  The key is only kept in memory while the note is open: it's forgotten 5 minutes after you leave the note, when
  the screen goes off, and with **Close open locked notes**. A note from someone else can't make the phone work
  without end (the rounds it asks for are capped). The note's title (its file name) isn't locked.
- **Photos lose where they were taken**: a photo added to a note is decoded and saved again as JPEG, which drops
  its EXIF data (GPS position, phone, time). Other files go in unchanged.
- **Old versions** kept on the phone are in the app's private storage (never in the notes folder) and deleted
  after 30 days. A locked note's old versions are sealed too.
- **Files from the server are checked**: a note's photo or file downloaded from Plenty Connect must match the
  sha256 the note names, or it's thrown away. Names from someone else's note are cleaned (no folders, nothing
  hidden), and a .zip brought in can't write outside the notes folder or fill the phone.
- **Backups are locked** with your backup password when you set one: the copy in your backup folder and the one on
  Plenty Connect alike.
- **Opening a note's file in another app** gives that app a read-only copy for that one file, and the copies are
  deleted when you leave the note (and when the app starts). Only those copies (and a photo the camera is taking)
  can ever be handed to another app: never the notes folder.
- **Other apps can only ask for the main screen**: Android's "App settings" button opens Settings at its first
  page, a .md file from a file app is only read (never a file: address, never one of Plenty Notes' own files),
  and a widget's link only ever opens one of your notes by its place in the notes folder.
- **Widgets** show only titles when App lock is on, and a locked note only ever shows its title.

## What it can't protect against

- Someone who has your unlocked phone, or a phone that's rooted or has malware with full access.
- What happens to data after you send it somewhere yourself (a file you share, an account you add).
- Your Plenty Connect server can read the household's data (that's how its web page shows it). It's encrypted on
  the server's disk, so a copied disk or backup can't be read without its key. See plenty-connect's SECURITY.md.

Notes are plain files in the folder you choose: if that folder syncs somewhere (Nextcloud, Syncthing), the notes go there too, as you chose.

## Reporting a problem

Found a way to get at someone's data, or anything else that weakens the promises below? Please tell us privately
first: open a [security advisory](https://github.com/plentysoftware/plenty-notes/security/advisories/new) on this repo
(only the maintainers can see it). Say what you found and how to repeat it. You'll get an answer within a week,
and credit in the release notes if you'd like it.

Please don't open a public issue for security problems until they're fixed.
