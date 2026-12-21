# Household check: org.plentysoftware.notes

## Problems

- The Plenty Connect app didn't join the test household
- Reinstall: the new install didn't get a device of its own (it would write over the old install's things)
- Leave and join again: the app wasn't joined to Plenty Connect after the reinstall (its Plenty Connect page offers to join)
- screenshots allowed in org.plentysoftware.notes before its first start (su)

Screen: normal, 1080x2400, text 1x (set up by the workflow)


## Plenty Connect app first


- screenshots allowed in org.plentysoftware.connect before its first start (su)

![Plenty Connect app: didn't join](shots/001-plenty-connect-app-didn-t-join.png)  
Plenty Connect app: didn't join


## light


![light: first open 1](shots/002-light-first-open-1.png)  
light: first open 1

![light: main screen](shots/003-light-main-screen.png)  
light: main screen

![light: tab Notes](shots/004-light-tab-notes.png)  
light: tab Notes

![light: tab Folders](shots/005-light-tab-folders.png)  
light: tab Folders

![light: tab Folders: Not in a folder, 0 notes](shots/006-light-tab-folders-not-in-a-folder-0-notes.png)  
light: tab Folders: Not in a folder, 0 notes

- light: tab Folders: opened Not in a folder, 0 notes

![light: tab Folders: Not in a folder, 0 notes > Sort (changed)](shots/007-light-tab-folders-not-in-a-folder-0-notes-sort-changed.png)  
light: tab Folders: Not in a folder, 0 notes > Sort (changed)

![light: tab Folders: Not in a folder, 0 notes > Settings (changed)](shots/008-light-tab-folders-not-in-a-folder-0-notes-settings-changed.png)  
light: tab Folders: Not in a folder, 0 notes > Settings (changed)

![light: tab Folders: Not in a folder, 0 notes > Pinned (changed)](shots/009-light-tab-folders-not-in-a-folder-0-notes-pinned-changed.png)  
light: tab Folders: Not in a folder, 0 notes > Pinned (changed)

![light: tab Tags](shots/010-light-tab-tags.png)  
light: tab Tags

![light: settings](shots/011-light-settings.png)  
light: settings

![Settings > Plenty Connect](shots/012-settings-plenty-connect.png)  
Settings > Plenty Connect

- Settings > Plenty Connect: opened a new screen

![Settings > Plenty Connect > Join Plenty Connect](shots/013-settings-plenty-connect-join-plenty-connect.png)  
Settings > Plenty Connect > Join Plenty Connect

- Settings > Plenty Connect > Join Plenty Connect: opened a new screen

![Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect](shots/014-settings-plenty-connect-join-plenty-connect-yes-use-plenty-c.png)  
Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect

- Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect: opened a new screen


## Scenarios (checked on the server)


- first install, after the Plenty Connect app: {"devices": [["s1:7IlwYYamQ_6eOtS1MzRzXJfp-atHt7sa7tERSWopQTyQXTSz5g", "dev_1u4FhhHU.", "removed", null], ["s1:va8Bwyhj2aw-NmUfCnJNhxQCa1RUHaGMH4JRWSUNUaPzEmBzKwk", "dev_qswO_k_D.", "on", null], ["s1:UByrqQl4wCV7dk4CBC7b8gPfOCm494e0mOu7XVV_JvzO1vmFj79ma5j_MfHisnUftsbLdPfx", "dev_RU7_XCvL.", "on", null]], "records": {"notes": {"dev_RU7_XCvL.": 6, "dev_qswO_k_D.": 1}}}

- screenshots allowed in org.plentysoftware.notes before its first start (su)

![reinstalled: first open 1](shots/015-reinstalled-first-open-1.png)  
reinstalled: first open 1

- uninstalled and installed again: {"devices": [["s1:7IlwYYamQ_6eOtS1MzRzXJfp-atHt7sa7tERSWopQTyQXTSz5g", "dev_1u4FhhHU.", "removed", null], ["s1:va8Bwyhj2aw-NmUfCnJNhxQCa1RUHaGMH4JRWSUNUaPzEmBzKwk", "dev_qswO_k_D.", "on", null], ["s1:UByrqQl4wCV7dk4CBC7b8gPfOCm494e0mOu7XVV_JvzO1vmFj79ma5j_MfHisnUftsbLdPfx", "dev_RU7_XCvL.", "on", null]], "records": {"notes": {"dev_RU7_XCvL.": 6, "dev_qswO_k_D.": 1}}}

![reinstalled: main screen](shots/016-reinstalled-main-screen.png)  
reinstalled: main screen

![Plenty Connect page](shots/017-plenty-connect-page.png)  
Plenty Connect page

![Plenty Connect page: no Disconnect this app](shots/018-plenty-connect-page-no-disconnect-this-app.png)  
Plenty Connect page: no Disconnect this app
# The test household

- Declan (admin): the app on the emulator joins as him.
- Sam: shares a calendar (Sam's footy), a note (Holiday ideas) and a list (Camping gear) with Declan, can edit;
  keeps a diary note and a text to himself (Declan must not see them).
- The household: Family calendar (with Dinner at Nan's), School terms (a calendar link, from the server),
  Groceries shopping list, a Wi-Fi note (view only), Aunty May (a family contact), a library card in Wallet.
- Declan's old phone (removed from the server): one of each thing for every app, "From your old phone (…)". They must come back.
- Declan's work phone (still on the server): one of each, "From your other phone (…)". They stay that phone's.
- Recordings (with their audio): from the old phone, a plain one, a WAV meeting with a description, transcript and markers, a FLAC
  song idea and a 41 MB WAV lecture (sent in pieces); one from the work phone; and "Sam's voice memo" shared with Declan, view only.
- Recipes: a meal on the plan with each recipe. Warranty: a warranty. Plants: a home with a plant in it. Files: Declan's settings with two clouds, from the old phone.
- Talk: a contact, a call and a text from each phone (and the same for Contacts, Phone and Messages on their own).

## Server log
```
plenty-connect: not set up yet. Open the web page and use this setup code: TEST-HOUS-EHLD
Plenty Connect 0.35.0 on port 8787, data in /data
```
