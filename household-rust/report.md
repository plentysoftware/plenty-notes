# Household check: org.plentysoftware.notes.debug

## Problems

- The screenshot for **light: first open 1** came out empty
- The screenshot for **light: first open 2** came out empty
- The screenshot for **light: main screen** came out empty
- The screenshot for **light: tab Add a photo or file** came out empty
- The screenshot for **light: tab Heading** came out empty
- The screenshot for **light: tab Bold** came out empty
- The screenshot for **light: tab Italic** came out empty
- The screenshot for **light: tab Strikethrough** came out empty
- The screenshot for **light: tab Bullet list** came out empty
- The screenshot for **light: tab Checkbox** came out empty
- The screenshot for **light: tab Numbered list** came out empty
- The screenshot for **light: tab Table** came out empty
- The screenshot for **light: settings** came out empty
- Nothing happened after tapping **Settings > Plenty Connect**
- Nothing happened after tapping **Settings > Other ways to sync**
- Nothing happened after tapping **Settings > Your data**
- Nothing happened after tapping **Settings > Backups**
- The screenshot for **Settings > Cancel (changed)** came out empty
- Fresh install: 1 things from Declan's old phone didn't come back (still on the old phone's name: the app doesn't take them over with ConnectRestore yet)
- The screenshot for **reinstalled: first open 1** came out empty
- The screenshot for **reinstalled: after Use Plenty Connect** came out empty
- The screenshot for **reinstalled: first open 2** came out empty
- The screenshot for **reinstalled: first open 3** came out empty
- Reinstall: 5 things are still on the old install's name (not taken back)
- The screenshot for **reinstalled: main screen** came out empty
- The screenshot for **Plenty Connect page** came out empty
- The screenshot for **left Plenty Connect** came out empty
- The screenshot for **join screen** came out empty
- Leave and join again: the app got a new device instead of its own back (its things aren't its own any more)
- Leave and join again: Declan's things went from {'notes': 7} to {'notes': 17} (lost or doubled)
Screen: normal, 1080x2400, text 1x (set up by the workflow)


## Plenty Connect app first


![Plenty Connect app: joined](shots/001-plenty-connect-app-joined.png)  
Plenty Connect app: joined

- the Plenty Connect app joined the test household


## light


![light: first open 1](shots/002-light-first-open-1.png)  
light: first open 1

![light: first open 2](shots/003-light-first-open-2.png)  
light: first open 2

![light: main screen](shots/004-light-main-screen.png)  
light: main screen

![light: tab Add a photo or file](shots/005-light-tab-add-a-photo-or-file.png)  
light: tab Add a photo or file

![light: tab Heading](shots/006-light-tab-heading.png)  
light: tab Heading

![light: tab Bold](shots/007-light-tab-bold.png)  
light: tab Bold

![light: tab Italic](shots/008-light-tab-italic.png)  
light: tab Italic

![light: tab Strikethrough](shots/009-light-tab-strikethrough.png)  
light: tab Strikethrough

![light: tab Bullet list](shots/010-light-tab-bullet-list.png)  
light: tab Bullet list

![light: tab Checkbox](shots/011-light-tab-checkbox.png)  
light: tab Checkbox

![light: tab Numbered list](shots/012-light-tab-numbered-list.png)  
light: tab Numbered list

![light: tab Table](shots/013-light-tab-table.png)  
light: tab Table

![light: settings](shots/014-light-settings.png)  
light: settings

- Settings > Plenty Connect: **nothing happened**

- Settings > Other ways to sync: **nothing happened**

- Settings > Your data: **nothing happened**

- Settings > Backups: **nothing happened**

- Settings > Cancel: changed something on the page

![Settings > Cancel (changed)](shots/015-settings-cancel-changed.png)  
Settings > Cancel (changed)


## Scenarios (checked on the server)


- first install, after the Plenty Connect app: {"devices": [["s1:mIueOdAAXIhD4BRvyk266b2o2SjOSKgnDL3aP8wYAOM6L0p68Q", "dev_-9mp4CQh.", "removed", null], ["s1:78Xfm74NJ__iRveaDa4zE-gJc2XhsLaFQpos3Ds4YjycY9fAd7A", "dev_Ulydck7L.", "on", null], ["s1:w4fWAbSfkrbN5cRFSYlTd7nOz9iizp9MnZ5S9ETHqDJ_IYYypnESQCVO-jah5Ik3o691m0h-", "dev_hVHxJNey.", "on", null]], "records": {"notes": {"dev_-9mp4CQh.": 1, "dev_Ulydck7L.": 1, "dev_hVHxJNey.": 5}}}

![reinstalled: first open 1](shots/016-reinstalled-first-open-1.png)  
reinstalled: first open 1

![reinstalled: after Use Plenty Connect](shots/017-reinstalled-after-use-plenty-connect.png)  
reinstalled: after Use Plenty Connect

![reinstalled: first open 2](shots/018-reinstalled-first-open-2.png)  
reinstalled: first open 2

![reinstalled: first open 3](shots/019-reinstalled-first-open-3.png)  
reinstalled: first open 3

- uninstalled and installed again: {"devices": [["s1:mIueOdAAXIhD4BRvyk266b2o2SjOSKgnDL3aP8wYAOM6L0p68Q", "dev_-9mp4CQh.", "removed", null], ["s1:78Xfm74NJ__iRveaDa4zE-gJc2XhsLaFQpos3Ds4YjycY9fAd7A", "dev_Ulydck7L.", "on", null], ["s1:w4fWAbSfkrbN5cRFSYlTd7nOz9iizp9MnZ5S9ETHqDJ_IYYypnESQCVO-jah5Ik3o691m0h-", "dev_hVHxJNey.", "removed", "dev_schaEcePl-Kn"], ["s1:w4fWAbSfkrbN5cRFSYlTd7nOz9iizp9MnZ5S9ETHqDJ_IYYypnESQCVO-jah5Ik3o691m0h-", "dev_schaEceP.", "on", null]], "records": {"notes": {"dev_-9mp4CQh.": 1, "dev_Ulydck7L.": 1, "dev_hVHxJNey.": 5}}}

![reinstalled: main screen](shots/020-reinstalled-main-screen.png)  
reinstalled: main screen

![Plenty Connect page](shots/021-plenty-connect-page.png)  
Plenty Connect page

![left Plenty Connect](shots/022-left-plenty-connect.png)  
left Plenty Connect

![join screen](shots/023-join-screen.png)  
join screen

- left and joined again: {"devices": [["s1:mIueOdAAXIhD4BRvyk266b2o2SjOSKgnDL3aP8wYAOM6L0p68Q", "dev_-9mp4CQh.", "removed", null], ["s1:78Xfm74NJ__iRveaDa4zE-gJc2XhsLaFQpos3Ds4YjycY9fAd7A", "dev_Ulydck7L.", "on", null], ["s1:w4fWAbSfkrbN5cRFSYlTd7nOz9iizp9MnZ5S9ETHqDJ_IYYypnESQCVO-jah5Ik3o691m0h-", "dev_hVHxJNey.", "removed", "dev_schaEcePl-Kn"], ["s1:w4fWAbSfkrbN5cRFSYlTd7nOz9iizp9MnZ5S9ETHqDJ_IYYypnESQCVO-jah5Ik3o691m0h-", "dev_schaEceP.", "on", null], ["s1:w4fWAbSfkrbN5cRFSYlTd7nOz9iizp9MnZ5S9ETHqDJ_IYYypnESQCVO-jah5Ik3o691m0h-", "dev__At00qOu.", "on", null]], "records": {"notes": {"dev_-9mp4CQh.": 1, "dev_Ulydck7L.": 1, "dev__At00qOu.": 5, "dev_hVHxJNey.": 5, "dev_schaEceP.": 5}}}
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
Plenty Connect 0.33.0 on port 8787, data in /tmp/household-S9mcKE
```
