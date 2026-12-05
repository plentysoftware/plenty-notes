**New in 0.9.0**

- **Locked notes**: give any note a password of its own (the note's menu, Lock with a password). Sealed with AES-256 on your phone: the file, backups and your Plenty Connect server only ever hold the sealed note. It closes again 5 minutes after you leave it, or when you lock the phone.
- **Photos and files in notes**: take a photo, or add photos and files (📎 in the formatting row). They sit next to the note in `.attachments`, show in the formatted view and sync with Plenty Connect (up to 8 MB each). Photos are made smaller and lose where they were taken.
- **Old versions**: a note's menu, Old versions. Your phone keeps copies as you write, and Plenty Connect keeps every version it's sent, both for 30 days. Put one back with a tap.
- **Templates**: start a note from a shopping list, meeting notes, a journal page or one of your own (under the title of a new note, or hold +). `{{date}}`, `{{time}}` and `{{weekday}}` are filled in.
- **Export and print**: a note as Markdown (with its photos, a .zip), plain text or a PDF, or printed.
- **Find in note**, and **Details**: words, characters, lines, reading time, when it was made and changed.
- **Sort and view**: sort by changed (newest or oldest first), date made, A to Z or Z to A; show as a list, titles only or a grid.
- **More in the editor**: strikethrough, tables, code and a dividing line.
- **Open .md and .txt files** from a file app: read them, or add them to your notes. Share text, photos or PDFs to Plenty Notes to make a note.
- **Widgets**: New note, one note you pick, and Pinned notes. A New note tile for Quick Settings, and New note and Search notes when you hold the icon.
- **Search** looks through the whole of every note, not just the first lines.
- **Your data** holds it all: backups, Export notes (tick what goes in), Bring in notes, Move your data and the settings file. **Send feedback** lets you email support or open a GitHub issue.

**Fixed**

- A note put back from the recycle bin goes back to the folder it was in (it went to the top before), with its photos.
- Pins stay on notes when their folder is renamed.
- Shared notes you can only view can't be changed with the formatting buttons any more.
- The search bar's hint is easier to read.
- About 1 in 64 notes didn't pick up changes someone they were shared with made. That's fixed.
