<p align="center">
  <img src="docs/icon.svg" width="112" alt="Plenty Notes icon">
</p>

<h1 align="center">Plenty Notes</h1>

<p align="center">
  <strong>Write it down, find it later.</strong><br>
  Free and open source, for Android. Private by design: no account, no ads, no tracking.
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-notes/releases"><img alt="Beta version" src="https://img.shields.io/github/v/release/plentysoftware/plenty-notes?include_prereleases&label=beta&color=ffcd00"></a>
  <img alt="Android 8.0 or newer" src="https://img.shields.io/badge/Android-8.0%2B-0B6E4F">
  <img alt="Licence: GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-0F1F3A">
  <img alt="No account, no ads, no tracking" src="https://img.shields.io/badge/no%20account%20·%20no%20ads%20·%20no%20tracking-grey">
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-notes/releases"><img alt="Download the APK from GitHub" src="docs/badge-download-apk.svg" height="54"></a>
  <a href="https://plentysoftware.org/apps/notes/#install"><img alt="Get it on F-Droid from the Plenty Apps repo" src="docs/badge-fdroid.svg" height="54"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-notes"><img alt="Get it on Obtainium" src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" height="62"></a>
</p>

<p align="center">
  <a href="#install">Get it</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#build">Build it</a> ·
  <a href="#help">Help</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="SECURITY.md">Security</a> ·
  <a href="https://plentysoftware.org/apps/notes/">Website</a> ·
  <a href="#part-of-plenty-apps">All Plenty apps</a>
</p>


<p align="center">
  <img src="https://plentysoftware.org/apps/notes/shots/1.webp" width="200" alt="Plenty Notes: main screen">
  <img src="https://plentysoftware.org/apps/notes/shots/2.webp" width="200" alt="Plenty Notes: Folders, tab 2 of 3">
  <img src="https://plentysoftware.org/apps/notes/shots/3.webp" width="200" alt="Plenty Notes: Tags, tab 3 of 3">
  <img src="https://plentysoftware.org/apps/notes/shots/4.webp" width="200" alt="Plenty Notes: opened">
</p>

Every note in Plenty Notes is a plain Markdown (.md) file in a folder you choose, so any app or computer can open it, today and in twenty years. Rebuilt in Rust from 0.21.0.

> **Beta.** Plenty Notes is in beta (versions 0.x; the badge above shows the newest). It works and people use it every day, but expect the odd rough edge, and back up anything important. Releases are marked "(beta)".
>
> **0.22.0 (beta), next:** a fix-up release on Plenty Core 0.33.0, the same shared code as every other Plenty app. It is built and checked on GitHub, and not released yet.

## What it does

- **Three tabs**: Notes, Folders and Tags, in a coloured bar at the bottom.
- **Your folder**: Pick any folder, including a Nextcloud, Syncthing or Dropbox folder, or keep notes inside the app.
- **Organise**: Folders, pins and #tags. Search looks through every word of every note.
- **Sort and view**: by when it was changed or made, or by title; as a list, a compact list of titles, or a grid of cards.
- **Write**: A formatting row for headings, bold, strikethrough, lists, checkboxes, tables, quotes, code and links, and a formatted view.
- **Photos and files**: Take a photo or add photos and files to a note. They sit next to it (in `.attachments`), so the note still shows them in any Markdown app. Photos are made smaller and lose where they were taken.
- **Locked notes**: Give any note a password of its own (AES-256). Not another app, not your server, not us can read it without the password, and someone you share it with needs it too.
- **Find in note**, and **details**: words, characters, lines, reading time, when it was made and changed.
- **Old versions**: Your phone keeps a copy as you write, and Plenty Connect keeps every version it's sent, both for 30 days. Look at one and put it back.
- **Templates**: Start a note from a shopping list, meeting notes, a journal page or your own. `{{date}}`, `{{time}}` and `{{weekday}}` are filled in.
- **Export and print**: A note as Markdown (with its photos, a .zip), plain text or a PDF, or printed.
- **Open .md and .txt files** from any file app: read them, or add them to your notes. Share text, photos or PDFs to Plenty Notes to make a note.
- **Widgets**: New note, one note you pick, and your pinned notes. A **New note** tile for Quick Settings, and shortcuts on the app's icon.
- **Recycle bin**: Deleted notes (with their photos) wait 30 days, and go back to the folder they were in.
- **Shared notes**: Share a folder or a single note with the household or just some people (each can change it or only read it) through Plenty Connect, or keep it on this phone only.
- **Plenty Connect**: sync and back up with your household's own server, over an encrypted link, photos and files included (up to 50 MB each). Scan its QR code once and every Plenty app on the phone can join; an app installed later says Welcome back and joins with a tap. Syncs every 15 minutes (or as often as you pick) and a few seconds after you change something. Old versions say who changed the note and on which phone.
- **Sync with another device**, no server needed: pair two phones once with a QR code, and your notes, folders and templates (photos and files too) stay the same on both, encrypted, over your Wi-Fi. Or sync through a folder, locked with a password. Locked notes stay locked all the way.
- **Your data**: Choose what to export (notes, photos and files, templates, the recycle bin, settings), Choose what to import, Move to a new phone, and Bring in notes from .md and .txt files. **Backups** (notes, photos, templates and the recycle bin with its notes' photos, to a folder and your server, locked with your backup password if you set one) have their own row.
- **Make it yours** and **Accessibility**: its own colours or the Plenty Apps family colours, any colour from a wheel, corners, spacing, date format, light, dark or true black, text size, contrast and more.
- **Privacy and security**: App lock (fingerprint, PIN or pattern), Hide from screenshots, and locked notes.
- **For tinkerers**: see exactly what the app stores (**Settings › Your data › What's stored**), and save your settings as a readable file.
- **Send feedback**: email Plenty Software (no account needed) or report it on GitHub; the app and phone details go in only if you tick them.

## Install

| | |
|---|---|
| **F-Droid** (recommended) | Add the Plenty Apps repo: on your phone, open [https://plentysoftware.org/apps/notes/](https://plentysoftware.org/apps/notes/) and tap **Add the Plenty Apps repo**, or in F-Droid go to Settings → Repositories → + and paste the link below. Then search for Plenty Notes. |
| **Obtainium** | [Add Plenty Notes to Obtainium](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-notes), or add `https://github.com/plentysoftware/plenty-notes`. |
| **APK** | Download it from [Releases](https://github.com/plentysoftware/plenty-notes/releases). |

```
https://apps.plentysoftware.org/repo?fingerprint=DA44D65827E471D60B6237021C0DF362D208F990466E1C71A360FDCD469E2A87
```

Every Plenty app is signed with the same key, so all three give you exactly the same app. To check you have the
real thing (SHA-256):

- App signing certificate: `1A:5E:1A:45:D5:A3:11:F2:80:6E:65:D2:73:CE:D9:68:AE:A7:37:F7:D7:0C:9C:5C:8E:B4:BF:E6:2A:45:D8:3B`
- F-Droid repo key: `DA:44:D6:58:27:E4:71:D6:0B:62:37:02:1C:0D:F3:62:D2:08:F9:90:46:6E:1C:71:A3:60:FD:CD:46:9E:2A:87`

## Help

### Plenty Notes

<details>
<summary><b>Where are my notes kept? Can I open them on my computer?</b></summary>

Every note is a plain Markdown (.md) file in a folder you choose (in **Settings**, under **Notes**), or inside the app if you haven't picked one. Any app or computer can open them, and they'll still open in twenty years.

</details>

<details>
<summary><b>Can I sync notes with Nextcloud, Syncthing or my computer?</b></summary>

Yes: pick a folder that Nextcloud, Syncthing, Dropbox or OneDrive keeps in step (**Settings › Notes folder**), and Plenty Notes uses it directly. To keep two of your own phones the same without a server, use **Settings › Plenty Connect › Other ways to sync › Sync with your other phone** (scan a code once; it syncs over your Wi-Fi, encrypted). Or join Plenty Connect to keep notes on your household's server and share them.

</details>

<details>
<summary><b>I changed the notes folder and my notes are gone</b></summary>

They're not gone: notes made before stay in the old folder. Switch back to it, or move the .md files into the new folder with a file manager.

</details>

<details>
<summary><b>What formatting can I use?</b></summary>

Markdown: `# Heading`, `**bold**`, `_italic_`, `- lists`, `- [ ] checkboxes`, `> quotes` and links. The formatting row above the keyboard adds them for you, and the formatted view shows the note as it reads.

</details>

<details>
<summary><b>How do I share a note or a folder?</b></summary>

With Plenty Connect: open the note or folder and tap **Share**, then pick everyone or some people, each able to change it or only read it. Shared notes from others appear in their own folders.

</details>

<details>
<summary><b>Can I get back an older version of a note?</b></summary>

Yes: open the note, then its menu, **Old versions**. Your phone keeps a copy as you write (at most every 10 minutes), and with Plenty Connect the server keeps every version it's sent, both for 30 days. Tap one to read it, and **Put this version back** if you want it. Deleted notes wait in the recycle bin for 30 days.

</details>

<details>
<summary><b>Are my notes backed up?</b></summary>

Turn on daily backups (**Settings › Backups**): every note, its photos and files, and your templates in one .zip in a folder you pick (the newest 10 kept), and with Plenty Connect on your server too (the last 10 from each phone).

</details>

<details>
<summary><b>Can I lock a single note?</b></summary>

Yes: open the note, then its menu, **Lock with a password**. The note (and its photos and files) is sealed with AES-256 on your phone, so the file, a backup and your Plenty Connect server only ever hold the sealed note. It stays open 5 minutes after you leave it, and closes when you lock the phone. Share a locked note and the other person needs the password too. If you forget the password, the note can't be opened: nobody can get it back for you. The note's title isn't locked (it's the file's name).

</details>

<details>
<summary><b>How do I add a photo or a file to a note?</b></summary>

Tap 📎 at the start of the formatting row: take a photo, choose photos, or choose any file. It goes in where the cursor is, and shows in the formatted view. The note's photos and files are along the top of the note: tap one to open it, hold it to send it, save a copy or take it out. They're kept next to the note in a `.attachments` folder, so other Markdown apps show them too. Files up to 50 MB go to Plenty Connect and your other phone with the note (big ones in pieces; a server older than 0.12 takes 8 MB at most).

</details>

<details>
<summary><b>How do templates work?</b></summary>

Start a new note and pick one from **Start from** under the title, or hold **+**. Make your own from any note (its menu, **Save as template**), or from **Folders › Templates**. Put `{{date}}` in a template's name (like `Journal {{date}}`) and each new note gets that day's date as its title. `{{time}}` and `{{weekday}}` work too. Templates are plain .md files in `.templates` in your notes folder.

</details>

<details>
<summary><b>Can I export a note as a PDF, or print it?</b></summary>

Yes: the note's menu has **Export** (Markdown, PDF or plain text, then save it to a folder or send it to an app) and **Print** (which can also save a PDF). A locked note goes out unlocked: the app says so first.

</details>

<details>
<summary><b>Can I open a .md file from my file manager?</b></summary>

Yes: open it with Plenty Notes, then **Just read it** (nothing is saved) or **Add to my notes**. Sharing text, photos or a PDF to Plenty Notes makes a new note with them in it.

</details>

<details>
<summary><b>Is there a widget?</b></summary>

Three: **New note**, **A note** (one note you pick: hold the widget to pick another) and **Pinned notes**. There's a **New note** tile for Quick Settings too, and **New note** and **Search notes** when you hold the app's icon. With App lock on, widgets show titles only; a locked note only ever shows its title.

</details>

### Every Plenty app

The same in every app, so you only learn it once. Also on [the help page](https://plentysoftware.org/apps/help/).

**Getting started**

<details>
<summary><b>Is it really free? What's the catch?</b></summary>

There isn't one. Every Plenty app is free and open source (GPL-3.0): no ads, no account, no analytics, no tracking and nothing to pay for. The code is all on GitHub for anyone to read and check.

</details>

<details>
<summary><b>Do I need a server or an account?</b></summary>

No. Every app works fully on its own phone, offline. **Plenty Connect** is an optional server you can run at home so your phones and your household stay in step and backed up. Two phones of your own can also stay in step with no server at all (**Settings › Plenty Connect › Other ways to sync**). Nobody needs an account anywhere.

</details>

<details>
<summary><b>Which Android do I need?</b></summary>

Android 8 or newer, on any phone or tablet. No Google Play services needed, so they run on GrapheneOS, CalyxOS, /e/OS and LineageOS too.

</details>

<details>
<summary><b>How do I get updates?</b></summary>

If you installed from the [Plenty F-Droid repo](https://plentysoftware.org/apps/#install), F-Droid updates them for you. If you installed by hand from GitHub, download the newest APK from the app's releases and open it: it installs over the old one and keeps everything.

</details>

<details>
<summary><b>Why is it called "beta"?</b></summary>

Versions starting with 0 (like 0.20.0) are beta releases: they work, and people use them every day, but expect the odd rough edge and keep a backup of anything important. Version 1.0 means the app is finished and checked on real phones.

</details>

<details>
<summary><b>Android says the app is from an unknown source, or blocks a setting</b></summary>

That's normal for apps not from the Play Store. Allow your app store (or browser) to install apps when Android asks. On Android 13 and newer, some settings (like being the default phone app, or reading notifications) are blocked for side-loaded apps until you allow them: open **Settings › Apps ›** the app, tap the three dots at the top right, then **Allow restricted settings**, and confirm with your screen lock.

</details>

<details>
<summary><b>I had the apps before December 2026, and now there are two of each</b></summary>

The apps moved to Plenty Software, so each one has a new app ID (`org.plentysoftware.…`; it was `family.plenty.…`) and Android treats it as a new app. Install the new one, bring your things across (join Plenty Connect again, or **Move your data** in the old app and bring it in on the new one), check everything is there, then uninstall the old one. If you used the F-Droid repo, remove the old repo and add the new one: the fingerprint is the same.

</details>

**Your data**

<details>
<summary><b>Where is my data kept? Is any of it sent anywhere?</b></summary>

On your phone. It only leaves when you send it: to your own Plenty Connect server, your other phone if you pair them, an account you added (like Nextcloud or Jellyfin), or a person you share with. There is no analytics, crash reporting or advertising ID in any Plenty app.

</details>

<details>
<summary><b>How do I back up?</b></summary>

Open **Settings › Your data › Choose what to export**: tick what goes in (your data, your settings, your Plenty Connect details) and save one file, locked with a password if you like. Keep it somewhere safe, like a USB stick or a cloud folder. **Settings › Backups** makes automatic backups to a folder you pick. With Plenty Connect, your things are on your server too, and the server backs itself up every night.

</details>

<details>
<summary><b>How do I move to a new phone?</b></summary>

**With Plenty Connect:** install the apps on the new phone and join (scan the QR code in the Plenty Connect app and tap **Join all my apps**, or answer **Use Plenty Connect?** when an app starts for the first time). Everything of yours comes straight down.

**Without a server:** on the old phone, open **Settings › Your data › Move to a new phone**, and follow the steps on both phones. Both phones need the same Wi-Fi (or one phone's hotspot). It's encrypted and goes straight from phone to phone. Or save a file with **Choose what to export** on the old phone and bring it in with **Choose what to import** on the new one.

</details>

<details>
<summary><b>Can my two phones stay the same without a server?</b></summary>

Yes. In **Settings › Plenty Connect › Other ways to sync**, choose **Sync with your other phone** on both phones and scan the code one shows with the other (check both show the same six numbers). After that they stay in step whenever they're on the same Wi-Fi, encrypted from phone to phone. The last change wins, and something deleted on one phone goes to the other's recycle bin. **Sync through a folder** does the same through a folder both phones can see (a USB stick, Syncthing, a cloud folder), locked with a password. Each app's page says what it keeps in step.

</details>

<details>
<summary><b>Does bringing something in replace what I have?</b></summary>

No. Bringing things in always adds: anything with the same name is kept twice rather than written over, and nothing you have is removed. With **Choose what to import**, you tick exactly what comes back.

</details>

<details>
<summary><b>I deleted something by mistake</b></summary>

Look in **Settings › Recycle bin** (some apps have it in their menu too): deleted things wait there for 30 days. With Plenty Connect, an admin can also put back anything deleted in the last 30 days from **Recently deleted** on the server's web page or in the Plenty Connect app, and it comes back on every phone it was on.

</details>

<details>
<summary><b>What does the backup password do? I forgot it.</b></summary>

It locks every automatic backup (in **Settings › Backups**), so a copied backup is no use to anyone else. It's kept sealed by your phone's secure hardware. If you forget it, backups made with it can't be opened: nobody (us included) can get it back. Set a new one and make a fresh backup straight away.

</details>

**Plenty Connect (optional)**

<details>
<summary><b>How do I join my household's server?</b></summary>

Easiest: install the **Plenty Connect** app, scan the QR code from the server's web page (**Add a device**), then tap **Join all my apps**. Every Plenty app on the phone joins as you. Apps installed later ask **Use Plenty Connect?** when they start, or say **Welcome back**: one tap and they're in. You can also join one app on its own from its **Settings › Plenty Connect › Scan the QR code**.

</details>

<details>
<summary><b>How do I share something with my family?</b></summary>

Join Plenty Connect first. Then open the list, calendar, note, card or recipe and tap **Share** (**Who sees it**), and choose **Shared with family**: **Everyone in the household** or the people you pick, each able to edit or view only. (**On your account** keeps it to yourself on all your phones; **This phone only** keeps it off the server altogether.) You stay the owner: only you can change who it's shared with, or delete it. Taking a share away takes it off their phones. Without a server, **Share with someone** sends one thing to a phone nearby with a QR code, or through any app.

</details>

<details>
<summary><b>Something shared with me says "View only"</b></summary>

Whoever shared it chose view only. Ask them to change you to **Can edit**.

</details>

<details>
<summary><b>How do I stop syncing, or leave the server?</b></summary>

In the app's **Settings › Plenty Connect**: **Disconnect this app** stops only that app (your data stays on the server). **Leave the server** takes you off on every phone: choose to keep your data on the server, or have it deleted in 30 days. What's on your phones stays on your phones either way.

</details>

<details>
<summary><b>An app asks me to join again</b></summary>

From version 0.20.0 the link between phone and server must be encrypted, and phones that joined before Plenty Connect 0.2.0 can't do that. Scan a new code (the server's **Add a device**, or **Join all my apps** in the Plenty Connect app) and everything carries on: nothing on the phone or the server is lost.

</details>

<details>
<summary><b>Is it safe? Who can see my things on the server?</b></summary>

Only you, and the people you share with. The link between phone and server is encrypted (even at home), the data is encrypted on the server's disk, and each app signs every request with its own key. Admins run the server, but each person has their own space.

</details>

<details>
<summary><b>Where do I find the full guide?</b></summary>

The [Plenty Connect guide](https://github.com/plentysoftware/plenty-connect/blob/main/docs/guide.md) covers setting the server up, people and admins, passphrases, phones, sharing, backups, updates, Home Assistant and getting to it away from home.

</details>

**Settings and privacy**

<details>
<summary><b>Every app's settings are in the same order</b></summary>

On purpose: **Plenty Connect** (with **Other ways to sync**), **Your data**, **Backups** and the **Recycle bin**, then the app's own settings, **Notifications**, **Permissions**, **Make it yours**, **Accessibility**, **Language and region**, **Format**, **Privacy and security**, and **Help**, **Send feedback** and **About**. An app with real technical settings has **Advanced** just before Help; rows an app has nothing for aren't there (Plenty Calculator has no Plenty Connect). **Search settings** at the top finds any setting.

</details>

<details>
<summary><b>How do I lock the app?</b></summary>

Open **Settings › Privacy and security › App lock** and choose fingerprint or face, a PIN or a pattern, and how long it stays unlocked after you leave it. The PIN and pattern are kept on the phone as a salted hash. Turn on **Hide from screenshots** there too: it also blanks the app's preview in your recent apps.

</details>

<details>
<summary><b>What does the Permissions page show?</b></summary>

**Settings › Permissions** lists every permission the app uses, what it's for in plain words and whether it's allowed. Tap one to allow it, or to open Android's page for it. **App permissions** at the bottom opens all of them in Android's settings.

</details>

<details>
<summary><b>Where are units, dates and the 12 or 24-hour clock?</b></summary>

**Settings › Format**: units and measurements, currency, how dates are written, 12 or 24-hour time and the first day of the week. Each starts from your region (**Settings › Language and region**), and you can change any of them. They're the same setting in every Plenty app.

</details>

<details>
<summary><b>Can I copy my look and settings to another app or phone?</b></summary>

Yes: **Settings › Your data › Choose what to export**, tick only **Settings**, then bring the file in on the other phone with **Choose what to import**. It holds settings only (colours, layout, accessibility), never your data or anything secret. **Reset all settings** (**Your data › On this phone**) puts every setting back without touching your data or app lock.

</details>

<details>
<summary><b>Reminders or notifications come late, or not at all</b></summary>

Some phones close apps in the background to save battery. In the app's **Settings › Permissions**, allow notifications and **Alarms and reminders** if it lists them, and set battery use to **Unrestricted**. [dontkillmyapp.com](https://dontkillmyapp.com/) has steps for each phone brand.

</details>

**Problems and ideas**

<details>
<summary><b>The app closed unexpectedly</b></summary>

Sorry about that. The next time you open it, it says so and offers **Copy details**. Those details stay on your phone: nothing is sent anywhere. Paste them into **Settings › Send feedback** (email Plenty Software, or report it on GitHub) and we'll fix it.

</details>

<details>
<summary><b>How do I report a problem or suggest something?</b></summary>

**Settings › Send feedback**: **Email Plenty Software** (no account needed; tick the box to add the app and Android versions and the phone's model, and it shows exactly what goes in), or **Report on GitHub** (needs a GitHub account; everyone can see it). Or email [support@plentysoftware.org](mailto:support@plentysoftware.org) yourself. Security problems: please follow the app's **SECURITY.md** instead of a public issue.

</details>

<details>
<summary><b>Can I help?</b></summary>

Yes: report bugs, suggest ideas, or send a pull request. Every app builds with Android Studio from its GitHub repo (see **Build** on its page).

</details>

Still stuck? [Open an issue](https://github.com/plentysoftware/plenty-notes/issues/new) or email [support@plentysoftware.org](mailto:support@plentysoftware.org).

## Build

Plenty Notes is written in Rust on [Plenty Core](https://github.com/plentysoftware/plenty-core) (its screens in
[Slint](https://slint.dev)). GitHub Actions builds every APK (`.github/workflows/build.yml`); to build one yourself:

```
git clone --recurse-submodules https://github.com/plentysoftware/plenty-notes
cd plenty-notes
cargo test --workspace
(cd crates/app && cargo ndk --platform 26 -t arm64-v8a -o jniLibs build --release)
./gradlew -p android assembleDebug
```

## Credits

With thanks to [ideas from Joplin and FUTO Notes (the code is new)](https://joplinapp.org/), and everyone who worked on them.

| Also uses | Licence |
|---|---|
| [Plenty Core](https://github.com/plentysoftware/plenty-core) | GPL-3.0 |
| [Slint](https://slint.dev/) | GPL-3.0 |

Every library it uses, with its licence: [the credits page](https://plentysoftware.org/apps/credits/).

## Privacy

No ads, no account, no analytics, no tracking. Your data stays on your phone, on your own Plenty Connect server if you join one, and on your other phone if you pair one (straight over your Wi-Fi, encrypted; nothing goes through the internet). Plenty Notes never fetches pictures from the internet that a note links to. A locked note can't be read by anyone without its password, the server included, and photos added to notes lose where they were taken.

## Part of Plenty Apps

<p align="center"><a href="https://plentysoftware.org/apps/"><img src="https://plentysoftware.org/apps/brand/plenty-apps-logo.svg" width="300" alt="Plenty Apps"></a></p>

<p align="center">A family of free, open-source, local-first Android apps. Private by design, open for anyone to
check, and built to keep working for years without anyone's cloud.</p>

<p align="center"><a href="https://plentysoftware.org/apps/talk/"><img src="https://plentysoftware.org/apps/brand/icons/talk.svg" width="52" alt="Plenty Talk" title="Plenty Talk"></a> <a href="https://plentysoftware.org/apps/phone/"><img src="https://plentysoftware.org/apps/brand/icons/phone.svg" width="52" alt="Plenty Phone" title="Plenty Phone"></a> <a href="https://plentysoftware.org/apps/messages/"><img src="https://plentysoftware.org/apps/brand/icons/messages.svg" width="52" alt="Plenty Messages" title="Plenty Messages"></a> <a href="https://plentysoftware.org/apps/contacts/"><img src="https://plentysoftware.org/apps/brand/icons/contacts.svg" width="52" alt="Plenty Contacts" title="Plenty Contacts"></a> <a href="https://plentysoftware.org/apps/calendar/"><img src="https://plentysoftware.org/apps/brand/icons/calendar.svg" width="52" alt="Plenty Calendar" title="Plenty Calendar"></a> <a href="https://plentysoftware.org/apps/to-do/"><img src="https://plentysoftware.org/apps/brand/icons/to-do.svg" width="52" alt="Plenty To Do" title="Plenty To Do"></a> <a href="https://plentysoftware.org/apps/clock/"><img src="https://plentysoftware.org/apps/brand/icons/clock.svg" width="52" alt="Plenty Clock" title="Plenty Clock"></a> <a href="https://plentysoftware.org/apps/calculator/"><img src="https://plentysoftware.org/apps/brand/icons/calculator.svg" width="52" alt="Plenty Calculator" title="Plenty Calculator"></a> <a href="https://plentysoftware.org/apps/voice-recorder/"><img src="https://plentysoftware.org/apps/brand/icons/voice-recorder.svg" width="52" alt="Plenty Voice Recorder" title="Plenty Voice Recorder"></a> <a href="https://plentysoftware.org/apps/wallet/"><img src="https://plentysoftware.org/apps/brand/icons/wallet.svg" width="52" alt="Plenty Wallet" title="Plenty Wallet"></a> <a href="https://plentysoftware.org/apps/music/"><img src="https://plentysoftware.org/apps/brand/icons/music.svg" width="52" alt="Plenty Music" title="Plenty Music"></a> <a href="https://plentysoftware.org/apps/recipes/"><img src="https://plentysoftware.org/apps/brand/icons/recipes.svg" width="52" alt="Plenty Recipes" title="Plenty Recipes"></a> <a href="https://plentysoftware.org/apps/files/"><img src="https://plentysoftware.org/apps/brand/icons/files.svg" width="52" alt="Plenty Files" title="Plenty Files"></a> <a href="https://plentysoftware.org/apps/weather/"><img src="https://plentysoftware.org/apps/brand/icons/weather.svg" width="52" alt="Plenty Weather" title="Plenty Weather"></a> <a href="https://plentysoftware.org/apps/warranty/"><img src="https://plentysoftware.org/apps/brand/icons/warranty.svg" width="52" alt="Plenty Warranty" title="Plenty Warranty"></a> <a href="https://plentysoftware.org/apps/gallery/"><img src="https://plentysoftware.org/apps/brand/icons/gallery.svg" width="52" alt="Plenty Gallery" title="Plenty Gallery"></a> <a href="https://plentysoftware.org/apps/mail/"><img src="https://plentysoftware.org/apps/brand/icons/mail.svg" width="52" alt="Plenty Mail" title="Plenty Mail"></a> <a href="https://plentysoftware.org/apps/maps/"><img src="https://plentysoftware.org/apps/brand/icons/maps.svg" width="52" alt="Plenty Maps" title="Plenty Maps"></a> <a href="https://plentysoftware.org/apps/plants/"><img src="https://plentysoftware.org/apps/brand/icons/plants.svg" width="52" alt="Plenty Plants" title="Plenty Plants"></a> <a href="https://plentysoftware.org/apps/camera/"><img src="https://plentysoftware.org/apps/brand/icons/camera.svg" width="52" alt="Plenty Camera" title="Plenty Camera"></a> <a href="https://plentysoftware.org/apps/budget/"><img src="https://plentysoftware.org/apps/brand/icons/budget.svg" width="52" alt="Plenty Budget" title="Plenty Budget"></a> <a href="https://plentysoftware.org/apps/connect/"><img src="https://plentysoftware.org/apps/brand/icons/connect.svg" width="52" alt="Plenty Connect" title="Plenty Connect"></a></p>

<p align="center"><a href="https://plentysoftware.org/apps/">See all the apps</a> · <a href="https://github.com/plentysoftware/plenty-apps">The shared code</a></p>

## Licence

GPL-3.0. See [LICENSE](LICENSE).
