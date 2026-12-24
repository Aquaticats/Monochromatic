# Every sentence both music player apps can show

This inventory lists every text that `package/music-player/desktop-app` and
`package/music-player/android-app` can show a person,
read from the code on 2026-12-24.
It covers headlines,
messages,
buttons,
notifications,
channels,
labels,
menu items,
tooltips,
screen-reader names,
Settings pages,
template help and the Windows startup message box.
License texts themselves are left out.

## How to read an entry

- Each entry gives the exact words,
  the letter count,
  when it is shown,
  the app,
  the source file and line,
  the kind of text,
  and its standing.
- A quoted line breaks only to fit the page;
  the words are verbatim.
- Paths in Where are relative to `package/music-player/`.
- Letters are Unicode letters,
  counting placeholders as written and not spaces or punctuation.
- Standing is **approved** only when a quoted line of `package/music-player/design/decisions.md` approves it;
  **marked as proposed in the code** only where a source comment says PROPOSED;
  otherwise **neither**.

## Counts

- Total entries 328.
- Approved 92.
- Marked as proposed in the code 7.
- Neither 229.

## Inventory by situation

### First start

- Entries 20.

- **s1-1** (14 letters) `No folder is open`
  - **Shown** At start when the desktop player has no folder open.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/first_run.rs:210`
  - **Kind** where the tracks would be
  - **Standing** neither
    - **Note** Code-authored approval note in first_run_tests.rs;
      no decision line quotes it.

- **s1-2** (67 letters)
  > Open a folder to start.
  > The player lists the audio files in it and in its subfolders.
  - **Shown** Under the no-folder headline before a folder is chosen.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/first_run.rs:212`
  - **Kind** where the tracks would be
  - **Standing** neither

- **s1-3** (11 letters) `Open a folder`
  - **Shown** As the filled button of the no-folder,
    no-audio and denied states.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/first_run.rs:24`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:29`
  - **Kind** button
  - **Standing** approved
    - **Decision** `D150:5353`
    - **Quote** `“One button,”`

- **s1-4** (15 letters) `Choose your music`
  - **Shown** At first start on Android before access was asked for.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:200`
  - **Kind** where the tracks would be
  - **Standing** marked as proposed in the code
    - **Note** Code says the words are PROPOSED (FirstRunState.kt:193).

- **s1-5** (58 letters)
  > This device's music library needs your permission;
  > a folder needs none.
  - **Shown** Under the Android first-start headline before access was asked for.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:201`
  - **Kind** where the tracks would be
  - **Standing** marked as proposed in the code
    - **Note** Code says the words are PROPOSED (FirstRunState.kt:193).

- **s1-6** (11 letters) `Allow access`
  - **Shown** As the filled action on the Android first-start and declined states.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:19`
  - **Kind** button
  - **Standing** approved
    - **Decision** `D151:5398`
    - **Quote**
      > “The first screen shows `Allow access` and `Open a folder` beside each other,”

- **s1-7** (31 letters) `The device music library can't be read`
  - **Shown** When Android access to the device music library was refused.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:214`
  - **Kind** where the tracks would be
  - **Standing** approved
    - **Decision** `D101:2693`
    - **Quote**
      > “- Title `The device music library can't be read`.”

- **s1-8** (93 letters)
  > It is open as your library,
  > but access to music on this device was not granted.
  > Allow access,
  > or open a folder instead.
  - **Shown** Under the Android declined-access headline.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:215`
  - **Kind** where the tracks would be
  - **Standing** approved
    - **Decision** `D101:2694`
    - **Quote**
      > “- Body `It is open as your library,”

- **s1-9** (35 letters) `No audio found in the device music library`
  - **Shown** When the Android device music library was read and holds no audio.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:228`
  - **Kind** where the tracks would be
  - **Standing** neither

- **s1-10** (78 letters)
  > The device music library was checked completely.
  > You can open a folder that is not listed there.
  - **Shown** Under the Android device-library no-audio headline.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:229`
  - **Kind** where the tracks would be
  - **Standing** neither

- **s1-11** (34 letters) `The device music library couldn't be read`
  - **Shown** When the Android device library query failed.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:235`
  - **Kind** where the tracks would be
  - **Standing** neither

- **s1-12** (103 letters)
  > The device did not return its music library.
  > The app tries again when it comes back to the front,
  > or you can open a folder instead.
  - **Shown** Under the Android device-library-unavailable headline.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:236`
  - **Kind** where the tracks would be
  - **Standing** neither

- **s1-13** (18 letters) `No audio found in {name}`
  - **Shown** When a chosen folder was read and holds no playable audio.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/first_run.rs:238`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:268`
  - **Kind** where the tracks would be
  - **Standing** neither

- **s1-14** (88 letters)
  > This folder and its subfolders have no audio files the player can play.
  > Open a different folder to try again.
  - **Shown** Under the desktop no-audio-in-folder headline.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/first_run.rs:240`
  - **Kind** where the tracks would be
  - **Standing** neither

- **s1-15** (111 letters)
  > The chosen folder was checked completely and contains no supported audio files.
  > Opening a different folder changes the music source.
  - **Shown** Under the Android no-audio-in-folder headline.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:269`
  - **Kind** where the tracks would be
  - **Standing** neither

- **s1-16** (26 letters) `The folder “{name}” couldn't be read`
  - **Shown** On Android when a chosen folder could not be read.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:259`
  - **Kind** where the tracks would be
  - **Standing** marked as proposed in the code
    - **Note** Code says the words are PROPOSED (FirstRunState.kt:251).

- **s1-17** (60 letters)
  > The app tries again when it comes back to the front,
  > or you can open a folder.
  - **Shown** Under the Android unreadable-folder headline.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:260`
  - **Kind** where the tracks would be
  - **Standing** marked as proposed in the code
    - **Note** Code says the words are PROPOSED (FirstRunState.kt:251).

- **s1-18** (18 letters) `Loading your library…`
  - **Shown** On Android after a library load has run for half a second without tracks.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPlaceholder.kt:430`
  - **Kind** where the tracks would be
  - **Standing** neither

- **s1-19** (11 letters) `Search music`
  - **Shown** As the accessible name of the desktop search control and the Android search icon and field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/bars.slint:352`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTopBars.kt:327`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:117`
  - **Kind** button,
    field label,
    screen-reader text
  - **Standing** neither

- **s1-20** (19 letters) `Open a folder ({shortcut})`
  - **Shown** As the desktop Open folder tooltip while that shortcut applies.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/bars.slint:195`
  - **Kind** tooltip
  - **Standing** neither

### Choosing a folder

- Entries 22.

- **s2-1** (10 letters) `Open folder`
  - **Shown** On the desktop header button when its label fits.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/bars.slint:138`
  - **Kind** button
  - **Standing** approved
    - **Decision** `D139:4903`
    - **Quote**
      > “keeping its tooltip and its spoken name "Open folder" and its 48 px target (ATS).”

- **s2-2** (4 letters) `Open`
  - **Shown** On the Android header as the visible or spoken folder button.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTopBars.kt:299`
  - **Kind** button
  - **Standing** approved
    - **Decision** `D139:4925`
    - **Quote**
      > “the folder button reads "Open" and keeps that word as its spoken name when the label hides:”

- **s2-3** (15 letters) `Folders ({shortcut})`
  - **Shown** As the desktop folder-title tooltip while that shortcut applies.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/bars.slint:301`
  - **Kind** tooltip
  - **Standing** neither

- **s2-4** (17 letters) `Folder: {folderTitle}`
  - **Shown** As the screen-reader name of the folder trigger.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/bars.slint:289`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTopBars.kt:157`
  - **Kind** screen-reader text
  - **Standing** neither

- **s2-5** (8 letters) `Expanded`
  - **Shown** As the Android folder trigger state while the folder picker is open.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTopBars.kt:168`
  - **Kind** screen-reader text
  - **Standing** neither

- **s2-6** (9 letters) `Collapsed`
  - **Shown** As the Android folder trigger state while the folder picker is closed.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTopBars.kt:168`
  - **Kind** screen-reader text
  - **Standing** neither

- **s2-7** (16 letters) `Settings ({shortcut})`
  - **Shown** As the desktop Settings tooltip while that shortcut applies.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/bars.slint:370`
  - **Kind** tooltip
  - **Standing** neither

- **s2-8** (8 letters) `Settings`
  - **Shown** As the Android top-bar icon label and as the desktop and Android Settings page title.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTopBars.kt:312`
    - `desktop-app/ui/settings.slint:538`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:602`
  - **Kind** button,
    screen-reader text,
    page title
  - **Standing** neither

- **s2-9** (19 letters) `Search music ({shortcut})`
  - **Shown** As the desktop Search tooltip while that shortcut applies.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/bars.slint:354`
  - **Kind** tooltip
  - **Standing** neither

- **s2-10** (12 letters) `Music library`
  - **Shown** On Android as the heading when the device music library is open without a folder.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderDisplayName.kt:105`
  - **Kind** heading
  - **Standing** neither

- **s2-11** (15 letters) `Internal storage`
  - **Shown** On Android as the folder name at the root of shared internal storage.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderDisplayName.kt:28`
  - **Kind** folder name
  - **Standing** neither

- **s2-12** (14 letters) `Selected folder`
  - **Shown** On Android when a folder id names neither a folder nor a volume.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderDisplayName.kt:38`
  - **Kind** folder name
  - **Standing** neither

- **s2-13** (15 letters) `A, あ, А, Α, 가, #, 漢; か, さ, た, な, は, ま, や, ら, わ`
  - **Shown** As the folder letter-rail section and cell glyphs for writing systems present in the library.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_rail.rs:158`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderRail.kt:50`
  - **Kind** rail label
  - **Standing** neither
    - **Note** The other cell glyphs are the uppercased first character of a folder name.

- **s2-14** (110 letters)
  > This computer has no folder chooser for the player to open.
  > Install zenity,
  > or start the player with a folder:
  > music-player /path/to/music
  - **Shown** On Linux desktop when no folder chooser program is available.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/dialog_backend.rs:56`
  - **Kind** message
  - **Standing** neither

- **s2-15** (62 letters)
  > Install zenity,
  > or start the player with a folder:
  > music-player /path/to/music
  - **Shown** As the closing remedy of a folder chooser failure message.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/dialog_backend.rs:43`
  - **Kind** message
  - **Standing** neither

- **s2-16** (36 letters) `The folder chooser closed without a folder.`
  - **Shown** On Linux desktop when the folder chooser exited without choosing a folder.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_chooser.rs:146`
  - **Kind** message
  - **Standing** neither

- **s2-17** (10 letters) `It said: {said}.`
  - **Shown** After the chooser-closed sentence when the chooser wrote a reason.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_chooser.rs:152`
  - **Kind** message
  - **Standing** neither

- **s2-18** (27 letters) `{program} exited with status {code}`
  - **Shown** Inside the chooser failure reason when the chooser exited with a status.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_chooser.rs:503`
  - **Kind** message
  - **Standing** neither

- **s2-19** (29 letters) `{program} was ended before it exited`
  - **Shown** Inside the chooser failure reason when the chooser was stopped by a signal.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_chooser.rs:504`
  - **Kind** message
  - **Standing** neither

- **s2-20** (29 letters) `{program} could not be started: {error}`
  - **Shown** When the chosen folder chooser program could not be started.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_chooser.rs:404`
  - **Kind** message
  - **Standing** neither

- **s2-21** (4 letters) `Back`
  - **Shown** As the screen-reader name of the desktop Back arrow.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:507`
    - `desktop-app/ui/licenses.slint:84`
    - `desktop-app/ui/permissions_page.slint:61`
    - `desktop-app/ui/text_size_page.slint:185`
    - `desktop-app/ui/memory_page.slint:209`
    - `desktop-app/ui/search.slint:173`
    - `desktop-app/ui/template_editor.slint:178`
  - **Kind** screen-reader text
  - **Standing** approved
    - **Decision** `D132:4519`
    - **Quote**
      > “Its header holds the Back arrow (spoken "Back") and the title Licenses.”

- **s2-22** (12 letters) `Back ({shortcut})`
  - **Shown** As the desktop Back tooltip while that shortcut applies.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:514`
  - **Kind** tooltip
  - **Standing** neither

### Reading and searching

- Entries 38.

- **s3-1** (18 letters) `Reading your library`
  - **Shown** On desktop while the opened folder is still being read.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/first_run.rs:186`
  - **Kind** where the tracks would be
  - **Standing** neither

- **s3-2** (99 letters)
  > Looking through your music for audio files.
  > A large library takes a little while,
  > and the list appears here when it is done.
  - **Shown** Under the desktop Reading your library headline.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/first_run.rs:188`
  - **Kind** where the tracks would be
  - **Standing** neither

- **s3-3** (10 letters) `{count} track`
  - **Shown** As the desktop and Android subfolder header count for one track.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_screen_rows.rs:270`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:839`
  - **Kind** list header line
  - **Standing** neither

- **s3-4** (11 letters) `{count} tracks`
  - **Shown** As the desktop and Android subfolder header count for any count but one.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_screen_rows.rs:270`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:839`
  - **Kind** list header line
  - **Standing** neither

- **s3-5** (12 letters) `Can't be played`
  - **Shown** On desktop as the second line of a row whose file could not be opened.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_screen_rows.rs:165`
  - **Kind** where the tracks would be
  - **Standing** approved
    - **Decision** `D122:3582`
    - **Quote** `“the row keeps its "Can't be played" mark,”`

- **s3-6** (15 letters) `Search your music`
  - **Shown** At the top of an empty Search page before any query is typed.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:42`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:30`
  - **Kind** message
  - **Standing** approved
    - **Decision** `D70:1882`
    - **Quote**
      > “The selected A right pane may show the existing “Search your music” /”

- **s3-7** (29 letters) `Type a name to explore your library.`
  - **Shown** Under the search prompt headline.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:54`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:40`
  - **Kind** message
  - **Standing** approved
    - **Decision** `D70:1883`
    - **Quote**
      > ““Type a name to explore your library” prompt while a usable source has no query.”

- **s3-8** (17 letters) `No results for “{query}”`
  - **Shown** After a completed query matches no result.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:68`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:50`
  - **Kind** message
  - **Standing** approved
    - **Decision** `D70:1883`
    - **Quote**
      > “keep the query and Clear in the fixed header and show a no-match title”

- **s3-9** (14 letters) `Try another name.`
  - **Shown** Under a completed no-match headline.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:94`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:70`
  - **Kind** message
  - **Standing** approved
    - **Decision** `D70:1886`
    - **Quote** `“naming the entered text with “Try another name” support.”`

- **s3-10** (19 letters) `Search is unavailable`
  - **Shown** When the current library source cannot be searched.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:108`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:81`
  - **Kind** message
  - **Standing** neither

- **s3-11** (39 letters) `The current library can't be searched right now.`
  - **Shown** Under the Search is unavailable headline.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:121`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:91`
  - **Kind** message
  - **Standing** neither

- **s3-12** (30 letters) `Still looking through your library`
  - **Shown** On an unfinished scan while no search result is known yet.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_search_model.rs:219`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:94`
  - **Kind** message
  - **Standing** neither
    - **Note** Code marks the desktop copy as open for the human review (ui_search_model.rs:218),
      not as proposed.

- **s3-13** (35 letters) `Results appear here as more music is found.`
  - **Shown** Under the scanning headline while results can still arrive.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_search_model.rs:226`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:97`
  - **Kind** message
  - **Standing** neither
    - **Note** Code marks the desktop copy as open for the human review (ui_search_model.rs:218),
      not as proposed.

- **s3-14** (30 letters) `No music found in your audio library.`
  - **Shown** When a usable search source holds no tracks at all.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:134`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:107`
  - **Kind** message
  - **Standing** neither

- **s3-15** (12 letters) `Back to player`
  - **Shown** As the screen-reader name of the Android Search Back arrow.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:127`
  - **Kind** screen-reader text
  - **Standing** approved
    - **Decision** `D64:1794`
    - **Quote** `“The visible Back arrow exits Search directly”`

- **s3-16** (11 letters) `Clear search`
  - **Shown** As the screen-reader name of the Clear control on Search.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:172`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:137`
  - **Kind** screen-reader text
  - **Standing** approved
    - **Decision** `D65:1808`
    - **Quote** `“Clear preserves the current edit-focus state (2026-09-29)”`

- **s3-17** (6 letters) `Folder`
  - **Shown** As the spoken result kind for a folder result.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:254`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:198`
  - **Kind** screen-reader text
  - **Standing** approved
    - **Decision** `D77:2030`
    - **Quote** `“track/folder kind,”`

- **s3-18** (5 letters) `Track`
  - **Shown** As the spoken result kind for a track result.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:267`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:208`
  - **Kind** screen-reader text
  - **Standing** approved
    - **Decision** `D77:2030`
    - **Quote** `“track/folder kind,”`

- **s3-19** (25 letters) `Open folder without autoplay`
  - **Shown** As the spoken action of a folder result.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:185`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:147`
  - **Kind** screen-reader text
  - **Standing** approved
    - **Decision** `D77:2031`
    - **Quote** `“A folder offers Open folder without autoplay under D72.”`

- **s3-20** (11 letters) `Select track`
  - **Shown** As the spoken action of a non-current track result when auto-play is off.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:201`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:158`
  - **Kind** screen-reader text
  - **Standing** approved
    - **Decision** `D129:4284`
    - **Quote** `“"Select track" when off (D127),”`

- **s3-21** (9 letters) `Play track`
  - **Shown** As the spoken action of a paused current track result or an auto-play result.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:214`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:168`
  - **Kind** screen-reader text
  - **Standing** approved
    - **Decision** `D77:2034`
    - **Quote** `“or Play track while paused/unloaded,”`

- **s3-22** (10 letters) `Pause track`
  - **Shown** As the spoken action of the playing current track result.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:228`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:178`
  - **Kind** screen-reader text
  - **Standing** approved
    - **Decision** `D77:2034`
    - **Quote** `“An already-current track offers Pause track while playing,”`

- **s3-23** (16 letters) `Play or pause track`
  - **Shown** As the spoken action of the current track result when its playing state is unknown.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:241`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:188`
  - **Kind** screen-reader text
  - **Standing** neither

- **s3-24** (19 letters) `Current track, playing`
  - **Shown** As the spoken state of the current track result while playing.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:482`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:374`
  - **Kind** screen-reader text
  - **Standing** neither

- **s3-25** (18 letters) `Current track, paused`
  - **Shown** As the spoken state of the current track result while paused.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:483`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:375`
  - **Kind** screen-reader text
  - **Standing** neither

- **s3-26** (12 letters) `Current track`
  - **Shown** As the spoken state of the current track result when playback state is unknown.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/search_page_model.rs:484`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:376`
  - **Kind** screen-reader text
  - **Standing** neither

- **s3-27** (14 letters) `{name}, {kind}, {parent}`
  - **Shown** As the screen-reader label of a search result with a parent folder.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_search_model.rs:172`
  - **Kind** screen-reader text
  - **Standing** neither

- **s3-28** (8 letters) `{name}, {kind}`
  - **Shown** As the screen-reader label of a search result without a parent folder.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_search_model.rs:173`
  - **Kind** screen-reader text
  - **Standing** neither

- **s6-1** (17 letters) `Analyzing true peak`
  - **Shown** As the title of the true-peak analysis notification or desktop job.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/analysis_notification_wire.rs:63`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AnalysisProgress.kt:21`
  - **Kind** notification title
  - **Standing** approved
    - **Decision** `D107:2962`
    - **Quote**
      > “- The notification is titled `Analyzing true peak`,”

- **s6-2** (11 letters) `{done} of {total}`
  - **Shown** As the analysis progress line with grouped counts such as 412 of 1,218.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/analysis_notification_logic/machine.rs:154`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AnalysisProgress.kt:110`
  - **Kind** notification text
  - **Standing** approved
    - **Decision** `D107:2963`
    - **Quote**
      > “its text is the count `412 of 1,218`,”

- **s6-3** (6 letters) `Resume`
  - **Shown** As the analysis notification button while the analysis is paused.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/analysis_notification_wire.rs:352`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/AnalysisNotification.kt:41`
  - **Kind** notification action
  - **Standing** approved
    - **Decision** `D107:2968`
    - **Quote**
      > “D26's Pause and Resume control stays as the action button on the notification,”

- **s6-4** (16 letters) `True-peak analysis`
  - **Shown** As the Android notification channel name for the analysis progress notification.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/AnalysisNotification.kt:26`
  - **Kind** notification channel name
  - **Standing** neither

- **s6-5** (16 letters) `Analysis problems`
  - **Shown** As the Android notification channel name for failed analysis and unplayable-file notifications.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/AnalysisFailureNotification.kt:36`
  - **Kind** notification channel name
  - **Standing** approved
    - **Decision** `D123:3664`
    - **Quote**
      > “It is a separate notification on its own channel (`analysis-failure`,”

- **s6-6** (20 letters) `Could not analyze {first}.`
  - **Shown** As the Android notification title when one file failed true-peak analysis.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AnalysisFailureNotice.kt:51`
  - **Kind** notification title
  - **Standing** approved
    - **Decision** `D123:3656`
    - **Quote**
      > “`Could not analyze <file>.` as the title and”

- **s6-7** (62 letters)
  > Its file could not be decoded.
  > The app tries again when your library changes.
  - **Shown** As the Android notification text when one file failed true-peak analysis.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AnalysisFailureNotice.kt:52`
  - **Kind** notification text
  - **Standing** approved
    - **Decision** `D123:3657`
    - **Quote**
      > “`Its file could not be decoded. The app tries again when your library changes.` as the text;”

- **s6-8** (39 letters) `Could not analyze {count} files, including {first}.`
  - **Shown** As the Android notification title when several files failed true-peak analysis.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AnalysisFailureNotice.kt:56`
  - **Kind** notification title
  - **Standing** approved
    - **Decision** `D123:3658`
    - **Quote**
      > “`Could not analyze 3 files, including <first>.` with `They could not be decoded.` and the same retry
      > sentence.”

- **s6-9** (59 letters)
  > They could not be decoded.
  > The app tries again when your library changes.
  - **Shown** As the Android notification text when several files failed true-peak analysis.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AnalysisFailureNotice.kt:57`
  - **Kind** notification text
  - **Standing** approved
    - **Decision** `D123:3658`
    - **Quote**
      > “`Could not analyze 3 files, including <first>.` with `They could not be decoded.` and the same retry
      > sentence.”

- **s6-10** (15 letters) `Cannot play a file`
  - **Shown** As the desktop notification title for files that cannot be played.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/unplayable_notification_logic.rs:25`
  - **Kind** notification title
  - **Standing** approved
    - **Decision** `D122:3598`
    - **Quote**
      > “the fixed title `Cannot play a file` (it names no file and no folder),”

### Playing

- Entries 40.

- **s4-1** (11 letters) `Music Player`
  - **Shown** In the desktop window title when paused or idle,
    and as the app name on notifications.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/app_window.slint:33`
    - `desktop-app/src/main_startup_helpers.rs:391`
  - **Kind** window title,
    app name
  - **Standing** neither

- **s4-2** (10 letters) `{track title}`
  - **Shown** In the desktop window title while a track plays.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/app_window.slint:33`
  - **Kind** window title
  - **Standing** neither

- **s4-3** (13 letters) `Previous track`
  - **Shown** As the screen-reader name of the previous button and in its desktop tooltip.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:815`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:960`
  - **Kind** button,
    screen-reader text
  - **Standing** neither

- **s4-4** (9 letters) `Next track`
  - **Shown** As the screen-reader name of the next button and in its desktop tooltip.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:973`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:975`
  - **Kind** button,
    screen-reader text
  - **Standing** neither

- **s4-5** (4 letters) `Play`
  - **Shown** As the play button name while paused and the track menu action.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:890`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:970`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackMenuAction.kt:109`
  - **Kind** button,
    menu item,
    screen-reader text
  - **Standing** approved
    - **Decision** `D7:408`
    - **Quote** `“Play”`

- **s4-6** (5 letters) `Pause`
  - **Shown** As the play button name while playing and the analysis notification button.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:890`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:970`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/AnalysisNotification.kt:38`
  - **Kind** button,
    screen-reader text
  - **Standing** approved
    - **Decision** `D107:2968`
    - **Quote**
      > “D26's Pause and Resume control stays as the action button on the notification,”

- **s4-7** (13 letters) `Track position`
  - **Shown** As the screen-reader name of the seek slider and its desktop tooltip.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:735`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:883`
  - **Kind** screen-reader text
  - **Standing** neither

- **s4-8** (24 letters) `Show folder of playing track`
  - **Shown** As the screen-reader name of the folder part of the deck heading.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:551`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PairedHeading.kt:171`
  - **Kind** screen-reader text
  - **Standing** neither

- **s4-9** (16 letters) `Show playing track`
  - **Shown** As the screen-reader name of the title part of the deck heading.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:576`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PairedHeading.kt:171`
  - **Kind** screen-reader text
  - **Standing** neither

- **s4-10** (38 letters) `Show the folder of the playing track ({shortcut})`
  - **Shown** As the desktop deck folder tooltip while its shortcut applies.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:558`
  - **Kind** tooltip
  - **Standing** neither

- **s4-11** (27 letters) `Show the playing track ({shortcut})`
  - **Shown** As the desktop deck title tooltip while its shortcut applies.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:583`
  - **Kind** tooltip
  - **Standing** neither

- **s4-12** (21 letters) `Previous track ({shortcut})`
  - **Shown** As the desktop previous tooltip while its shortcut applies.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:822`
  - **Kind** tooltip
  - **Standing** neither

- **s4-13** (12 letters) `Play ({shortcut})`
  - **Shown** As the desktop play tooltip while paused and its shortcut applies.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:897`
  - **Kind** tooltip
  - **Standing** neither

- **s4-14** (13 letters) `Pause ({shortcut})`
  - **Shown** As the desktop play tooltip while playing and its shortcut applies.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:897`
  - **Kind** tooltip
  - **Standing** neither

- **s4-15** (17 letters) `Next track ({shortcut})`
  - **Shown** As the desktop next tooltip while its shortcut applies.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:980`
  - **Kind** tooltip
  - **Standing** neither

- **s4-16** (43 letters) `Track position ({seek-back} back, {seek-forward} forward)`
  - **Shown** As the desktop seek slider tooltip with the seek shortcuts.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:750`
  - **Kind** tooltip
  - **Standing** neither

- **s4-17** (6 letters) `Repeat`
  - **Shown** As the visible label of the repeat playback mode.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:1045`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:696`
  - **Kind** mode label
  - **Standing** neither

- **s4-18** (7 letters) `In order`
  - **Shown** As the visible label of the in-order playback mode.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:1055`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:697`
  - **Kind** mode label
  - **Standing** neither

- **s4-19** (10 letters) `Shuffle all`
  - **Shown** As the visible label of the shuffle-all-folders mode.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:1065`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:699`
  - **Kind** mode label
  - **Standing** neither

- **s4-20** (13 letters) `Shuffle {folder}`
  - **Shown** As the visible label of the shuffle-this-folder mode.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:1276`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:698`
  - **Kind** mode label
  - **Standing** neither

- **s4-21** (11 letters) `Repeat track`
  - **Shown** As the spoken name of the repeat mode and its desktop tooltip.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:1235`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:712`
  - **Kind** screen-reader text,
    tooltip
  - **Standing** neither

- **s4-22** (11 letters) `Play in order`
  - **Shown** As the spoken name of the in-order mode and its desktop tooltip.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:1257`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:713`
  - **Kind** screen-reader text,
    tooltip
  - **Standing** neither

- **s4-23** (17 letters) `Shuffle all folders`
  - **Shown** As the spoken name of the shuffle-all mode and its desktop tooltip.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:1299`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:715`
  - **Kind** screen-reader text,
    tooltip
  - **Standing** neither

- **s4-24** (13 letters) `No sound output`
  - **Shown** In the line under the playing title for as long as no sound output is open,
    and as a notification title.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck.slint:313`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SystemNotice.kt:90`
  - **Kind** deck line,
    notification title
  - **Standing** approved
    - **Decision** `D150:5365`
    - **Quote** `“**No sound output**:”`

- **s4-25** (14 letters) `{minutes}:{seconds}`
  - **Shown** As the elapsed and total clock labels on the seek row,
    with 0:00 before a track is loaded.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/deck_labels.slint:69`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:736`
  - **Kind** clock text
  - **Standing** neither

- **s6-11** (16 letters) `{name} can't be played.`
  - **Shown** As the desktop unplayable notification body for one file and the overlay answer when a chosen file fails.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/unplayable_notification_logic.rs:68`
    - `desktop-app/src/ui_notices.rs:57`
  - **Kind** notification body,
    message
  - **Standing** approved
    - **Decision** `D122:3575`
    - **Quote**
      > “the in-window message "`name` can't be played."”

- **s6-12** (35 letters) `{count} files can't be played, including {name}.`
  - **Shown** As the desktop unplayable notification body when several files fail.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/unplayable_notification_logic.rs:70`
  - **Kind** notification body
  - **Standing** approved
    - **Decision** `D122:3599`
    - **Quote** `“the old wording as the text (one file named;”`

- **s6-13** (17 letters) `Could not play {first}.`
  - **Shown** As the Android notification title when the player walked past one unplayable file.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AnalysisFailureNotice.kt:141`
  - **Kind** notification title
  - **Standing** approved
    - **Decision** `D131:4441`
    - **Quote**
      > “`Could not play <file>.` with `Its file could not be opened.`,”

- **s6-14** (23 letters) `Its file could not be opened.`
  - **Shown** As the Android walked-past-unplayable notification text for one file.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AnalysisFailureNotice.kt:147`
  - **Kind** notification text
  - **Standing** approved
    - **Decision** `D131:4441`
    - **Quote**
      > “`Could not play <file>.` with `Its file could not be opened.`,”

- **s6-15** (36 letters) `Could not play {count} files, including {first}.`
  - **Shown** As the Android notification title when the player walked past several unplayable files.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AnalysisFailureNotice.kt:143`
  - **Kind** notification title
  - **Standing** approved
    - **Decision** `D131:4442`
    - **Quote**
      > “and for several files `Could not play 3 files, including <first>.` with `They could not be opened.`”

- **s6-16** (20 letters) `They could not be opened.`
  - **Shown** As the Android walked-past-unplayable notification text for several files.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AnalysisFailureNotice.kt:148`
  - **Kind** notification text
  - **Standing** approved
    - **Decision** `D131:4442`
    - **Quote**
      > “and for several files `Could not play 3 files, including <first>.` with `They could not be opened.`”

- **s6-17** (50 letters) `The music library did not answer in time. Try again in a moment.`
  - **Shown** As the Android notification text when the library timed out while opening a track.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AnalysisFailureNotice.kt:146`
  - **Kind** notification text
  - **Standing** neither

- **s6-18** (117 letters)
  > No sound output is available,
  > so nothing will be heard.
  > Start a sound server such as PipeWire,
  > or set up an ALSA sound card,
  > then restart the player.
  - **Shown** On desktop when no sound output opens,
    in the message overlay and the lasting notification body.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_notices.rs:67`
  - **Kind** message,
    notification body
  - **Standing** neither

- **s6-19** (49 letters) `The sound output could not be opened. Press Play to try again.`
  - **Shown** On Android under the No sound output notification title and when a tapped track finds no sound output.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SystemNotice.kt:62`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:246`
  - **Kind** notification body,
    message line
  - **Standing** neither

- **s6-23** (37 letters) `Your system does not let the player read {name}.`
  - **Shown** On desktop in the message overlay when a chosen file cannot be read by the system.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_notices.rs:79`
  - **Kind** message
  - **Standing** marked as proposed in the code
    - **Note** Code says the words are proposed (ui_notices.rs:72).

- **s6-24** (16 letters) `Resuming playback`
  - **Shown** On Android in the silent foreground notification while Play waits for the cache.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/MediaButtonForeground.kt:209`
  - **Kind** notification title
  - **Standing** neither

- **s6-25** (8 letters) `Playback`
  - **Shown** As the Android notification channel name of the Resuming playback notice.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/MediaButtonForeground.kt:199`
  - **Kind** notification channel name
  - **Standing** neither

- **s6-26** (10 letters) `Now playing`
  - **Shown** As the media3 notification channel name of the Android playback notification.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/build.gradle.kts:383`
  - **Kind** notification channel name
  - **Standing** neither
    - **Note** Text comes from the pinned media3-session 1.11.1 resource default_notification_channel_name.

- **s6-27** (11 letters) `{title} / {artist}`
  - **Shown** In the Android media3 playback notification from the current item title and optional artist tag.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/BrainPlayer.kt:697`
  - **Kind** notification content
  - **Standing** neither

- **s6-28** (32 letters) `Seek to previous item; Seek to next item`
  - **Shown** As media3 default screen-reader descriptions of the playback notification transport controls.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/build.gradle.kts:383`
  - **Kind** screen-reader text
  - **Standing** neither
    - **Note** Texts come from the pinned media3-session 1.11.1 resources.

### Drives and folders that go away

- Entries 50.

- **s5-1** (31 letters) `The folder “{name}” is not there right now.`
  - **Shown** When the saved folder is missing while its drive is away.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/first_run.rs:292`
  - **Kind** where the tracks would be
  - **Standing** neither
    - **Note** Planning doc records owner approval;
      decisions.md has no matching line.

- **s5-2** (33 letters) `It opens by itself when its drive is back.`
  - **Shown** Under the folder-not-there headline.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/first_run.rs:293`
  - **Kind** where the tracks would be
  - **Standing** neither
    - **Note** Planning doc records owner approval;
      decisions.md has no matching line.

- **s5-3** (30 letters) `The folder “{name}” is not answering yet.`
  - **Shown** When the saved folder drive has not answered after a short wait.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/first_run.rs:297`
  - **Kind** where the tracks would be
  - **Standing** neither
    - **Note** Planning doc records owner approval;
      decisions.md has no matching line.

- **s5-4** (34 letters) `It opens by itself when its drive answers.`
  - **Shown** Under the folder-not-answering headline.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/first_run.rs:298`
  - **Kind** where the tracks would be
  - **Standing** neither
    - **Note** Planning doc records owner approval;
      decisions.md has no matching line.

- **s5-5** (37 letters) `Your system does not let the player read “{name}”.`
  - **Shown** When the system denies the desktop player access to the saved folder.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/first_run.rs:325`
  - **Kind** where the tracks would be
  - **Standing** marked as proposed in the code
    - **Note** Code says the words are proposed (first_run.rs:311).

- **s5-6** (37 letters) `It opens by itself once the player may read it.`
  - **Shown** Under the desktop denied-folder headline.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/first_run.rs:326`
  - **Kind** where the tracks would be
  - **Standing** marked as proposed in the code
    - **Note** Code says the words are proposed (first_run.rs:311).

- **s5-7** (37 letters) `This is a snapshot, so nothing in it can change.`
  - **Shown** On desktop when the music folder is on a snapshot subvolume.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:58`
  - **Kind** notification title,
    Settings line
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`
    - **Note** D147 adopts the texts of the cache planning doc by reference.

- **s5-8** (50 letters) `Track levels and your place stay in this app, on this computer.`
  - **Shown** Notification body for a snapshot or disk image folder on desktop.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:58`
  - **Kind** notification body
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-9** (38 letters) `This is a disk image, so nothing in it can change.`
  - **Shown** On desktop when the music folder is inside a disk image.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:69`
  - **Kind** notification title,
    Settings line
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-10** (32 letters) `This shared folder is read-only for you.`
  - **Shown** On both apps when a shared folder refuses writes.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:80`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:220`
  - **Kind** notification title,
    Settings line
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-11** (135 letters)
  > Track levels and your place stay in this app,
  > on this computer.
  > If whoever shares it lets you add files,
  > the levels are kept with the music,
  > for everyone who plays from it.
  - **Shown** Desktop notification body for a shared folder that refuses writes.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:80`
  - **Kind** notification body
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-12** (132 letters)
  > Track levels and your place stay in this app,
  > on this phone.
  > If whoever shares it lets you add files,
  > the levels are kept with the music,
  > for everyone who plays from it.
  - **Shown** Android notification body for a shared folder that refuses writes.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:221`
  - **Kind** notification body
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-13** (28 letters) `This drive is connected read-only.`
  - **Shown** On desktop when the drive holding the music folder is mounted read-only.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:91`
  - **Kind** notification title,
    Settings line
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-14** (106 letters)
  > Track levels and your place stay in this app,
  > on this computer.
  > Once it is connected with write access,
  > they are kept with your music.
  - **Shown** Desktop notification body for a drive connected read-only.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:91`
  - **Kind** notification body
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-15** (33 letters) `This folder belongs to another account.`
  - **Shown** On desktop when another account owns the music folder.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:103`
  - **Kind** notification title,
    Settings line
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-16** (49 letters) `Track levels and your place stay in this app, in your account.`
  - **Shown** Desktop notification body for a folder that belongs to another account.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:103`
  - **Kind** notification body
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-17** (30 letters) `This drive has just become read-only.`
  - **Shown** On both apps when the music drive starts refusing writes after working.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:114`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:274`
  - **Kind** notification title,
    Settings line
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-18** (136 letters)
  > Your music keeps playing,
  > and new track levels stay in this app for now.
  > Systems can do this when a drive reports errors,
  > so it is worth checking the drive and your backup.
  - **Shown** Notification body for a drive that has just become read-only.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:114`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:275`
  - **Kind** notification body
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-19** (37 letters) `The app can no longer add files to this folder.`
  - **Shown** On both apps when a folder that once took writes now refuses them.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:125`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:291`
  - **Kind** notification title,
    Settings line
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-20** (79 letters)
  > It still uses the track levels that are there.
  > New ones,
  > and your place,
  > stay in this app until it can.
  - **Shown** Notification body when a folder that took writes can no longer take them.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:125`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:292`
  - **Kind** notification body
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-21** (15 letters) `This drive is full.`
  - **Shown** On both apps when the music drive has no room left.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:136`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:308`
  - **Kind** notification title,
    Settings line
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-22** (55 letters) `New track levels and your place stay in this app until there is room.`
  - **Shown** Notification body when the music drive is full.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:136`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:309`
  - **Kind** notification body
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-23** (30 letters) `The app can't add files to this folder.`
  - **Shown** On both apps when writes fail for any other reason.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:147`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:256`
  - **Kind** notification title,
    Settings line
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-24** (70 letters)
  > Track levels and your place stay in this app,
  > on this device.
  > The system's reason:
  > {reason}
  - **Shown** Notification body when writes fail for any reason the apps do not name.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_write_failure.rs:147`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:257`
  - **Kind** notification body
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-25** (31 letters) `Playing from Android's media library.`
  - **Shown** On Android when the device music library is open and cannot take levels.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:177`
  - **Kind** notification title,
    Settings line
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-26** (124 letters)
  > Track levels and your place stay in this app,
  > on this phone.
  > To keep them with your music and use them on your other devices,
  > open your music folder instead.
  - **Shown** Android notification body while the device music library is the open source.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:178`
  - **Kind** notification body
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-27** (40 letters) `Files from {appName} can be played, but not added to.`
  - **Shown** On Android when another app shares a folder that takes no new files.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:204`
  - **Kind** notification title,
    Settings line
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-28** (49 letters) `Track levels and your place stay in the player, on this phone.`
  - **Shown** Android notification body for a folder shared by another app.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:205`
  - **Kind** notification body
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-29** (24 letters) `This card is write-protected.`
  - **Shown** On Android when a write-protected memory card holds the music.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:237`
  - **Kind** notification title,
    Settings line
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-30** (96 letters)
  > Track levels and your place stay in this app.
  > To keep them with your music,
  > slide the lock on its side and insert it again.
  - **Shown** Android notification body for a write-protected memory card.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt:238`
  - **Kind** notification body
  - **Standing** approved
    - **Decision** `D147:5128`
    - **Quote** `“Both apps post one system notification with the texts of”`

- **s5-31** (9 letters) `Learn more`
  - **Shown** As the Settings line action and the system notification action for a folder that cannot be written.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/folder_write_failure_notice.slint:49`
    - `desktop-app/src/folder_write_notification_logic.rs:98`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/ReadOnlyFolderNoticeView.kt:301`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/ReadOnlyFolderNotification.kt:234`
  - **Kind** button,
    notification action
  - **Standing** approved
    - **Decision** `D147:5134`
    - **Quote** `“**Learn more**,”`

- **s5-32** (15 letters) `Read-only folders`
  - **Shown** As the Android notification channel name for folder write failures that are not changes.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/ReadOnlyFolderNotification.kt:184`
  - **Kind** notification channel name
  - **Standing** neither

- **s5-33** (21 letters) `Read-only folder changes`
  - **Shown** As the Android notification channel name for the three folder write failures that report a change.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/ReadOnlyFolderNotification.kt:204`
  - **Kind** notification channel name
  - **Standing** neither

- **s5-34** (30 letters) `The track is no longer in the library.`
  - **Shown** On desktop when a track menu action runs after its row left the library.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_menu.rs:265`
  - **Kind** message
  - **Standing** neither

- **s5-35** (36 letters) `The folder chooser closed without a folder.`
  - **Shown** On Linux desktop when the chooser failed without a message.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/folder_chooser.rs:146`
  - **Kind** message
  - **Standing** neither

- **s5-36** (34 letters) `True peaks here are waiting for your {word}`
  - **Shown** On desktop as the lasting Settings line while the keyring is locked or silent.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/keystore_notices_model.rs:334`
  - **Kind** Settings line
  - **Standing** neither
    - **Note** word is keyring on Linux,
      keychain on macOS,
      Windows sign-in on Windows.

- **s5-37** (30 letters) `True peaks are waiting for your {word}`
  - **Shown** On desktop as the lasting notification title while the keyring is locked or silent.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_system_notices.rs:218`
  - **Kind** notification title
  - **Standing** neither
    - **Note** word is keyring on Linux,
      keychain on macOS,
      Windows sign-in on Windows.

- **s5-38** (14 letters) `Measuring again`
  - **Shown** As the notification title while true peaks are measured again after a keystore failure.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_system_notices.rs:236`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SystemNotice.kt:54`
  - **Kind** notification title
  - **Standing** neither

- **s5-39** (50 letters) `Your {word} isn't answering, so earlier results can't be read yet`
  - **Shown** On desktop under the Measuring again notification title.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_system_notices.rs:240`
  - **Kind** notification body
  - **Standing** neither
    - **Note** word is keyring on Linux,
      keychain on macOS,
      Windows sign-in on Windows.

- **s5-40** (54 letters) `Your keystore isn't answering, so earlier results can't be read yet`
  - **Shown** On Android under the Measuring again notification title.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SystemNotice.kt:55`
  - **Kind** notification body
  - **Standing** neither

- **s5-41** (29 letters) `The last track couldn't be reopened`
  - **Shown** As the notification title when the saved track could not be opened again.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/keystore_notices_model.rs:342`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/KeystoreNotices.kt:258`
  - **Kind** notification title
  - **Standing** neither

- **s5-42** (60 letters)
  > No {word},
  > so the cache is protected only by your music files' sizes and times
  - **Shown** On desktop in Settings when no keyring is available.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/keystore_notices_model.rs:352`
  - **Kind** Settings line
  - **Standing** neither
    - **Note** word is keyring on Linux and keychain on macOS.

- **s5-43** (79 letters)
  > No Windows sign-in protection,
  > so the cache is protected only by your music files' sizes and times
  - **Shown** On Windows desktop in Settings when no Windows sign-in protection is available.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/keystore_notices_model.rs:347`
  - **Kind** Settings line
  - **Standing** neither

- **s5-44** (64 letters)
  > No keystore,
  > so the cache is protected only by your music files' sizes and times
  - **Shown** On Android in Settings when no keystore is available.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/KeystoreNotices.kt:272`
  - **Kind** Settings line
  - **Standing** neither

- **s5-45** (6 letters) `Unlock`
  - **Shown** On desktop in Settings beside the waiting line and as the waiting notification action.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:664`
    - `desktop-app/src/state_and_event_notification_worker.rs:137`
  - **Kind** button,
    notification action
  - **Standing** approved
    - **Decision** `D148:5238`
    - **Quote** `“with Unlock on desktop,”`

- **s5-46** (8 letters) `Keystore`
  - **Shown** As the Android notification channel name for Measuring again.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SystemNoticeBoard.kt:79`
  - **Kind** notification channel name
  - **Standing** neither

- **s5-47** (16 letters) `Playback problems`
  - **Shown** As the Android notification channel name for sound output loss and removed tracks,
    and for the last-track notice.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SystemNoticeBoard.kt:73`
  - **Kind** notification channel name
  - **Standing** neither

- **s6-20** (12 letters) `Track removed`
  - **Shown** As the notification title when the selected track file left the folder.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_system_notices.rs:184`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SystemNotice.kt:74`
  - **Kind** notification title
  - **Standing** neither

- **s6-21** (44 letters) `{name} was removed from the folder, so playback stopped.`
  - **Shown** When the playing track file left the folder.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_notices.rs:44`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SystemNotice.kt:77`
  - **Kind** notification body,
    message
  - **Standing** neither

- **s6-22** (27 letters) `{name} was removed from the folder.`
  - **Shown** When the selected but paused track file left the folder.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_notices.rs:46`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SystemNotice.kt:79`
  - **Kind** notification body,
    message
  - **Standing** neither

### Deleting and file actions

- Entries 46.

- **s7-1** (20 letters) `Start shuffle from here`
  - **Shown** As a track menu action.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/track_menu.rs:119`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackMenuAction.kt:110`
  - **Kind** menu item
  - **Standing** approved
    - **Decision** `D7:408`
    - **Quote** `“Start shuffle from here”`

- **s7-2** (11 letters) `File details`
  - **Shown** As a track menu action and as the File details dialog title.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/track_menu.rs:120`
    - `desktop-app/ui/file_details.slint:84`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackMenuAction.kt:111`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:260`
  - **Kind** menu item,
    dialog title
  - **Standing** approved
    - **Decision** `D7:410`
    - **Quote**
      > “File details            (with the dB value shown inline,
      > e.g.
      > −0.8 dBTP)”

- **s7-3** (17 letters) `Show in file manager`
  - **Shown** As a track menu action.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/track_menu.rs:121`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackMenuAction.kt:112`
  - **Kind** menu item
  - **Standing** approved
    - **Decision** `D7:413`
    - **Quote** `“Show in file manager”`

- **s7-4** (12 letters) `Copy filename`
  - **Shown** As a track menu action.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/track_menu.rs:122`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackMenuAction.kt:113`
  - **Kind** menu item
  - **Standing** approved
    - **Decision** `D7:414`
    - **Quote** `“Copy filename”`

- **s7-5** (11 letters) `Move to trash`
  - **Shown** As a track menu action.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/track_menu.rs:123`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackMenuAction.kt:114`
  - **Kind** menu item
  - **Standing** approved
    - **Decision** `D7:415`
    - **Quote** `“Move to trash           (destructive, error colour)”`

- **s7-6** (5 letters) ` · {value}`
  - **Shown** After the File details menu row when a peak value or file size is shown.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/track_menu.rs:266`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMenuPopup.kt:278`
  - **Kind** menu item secondary text
  - **Standing** neither

- **s7-7** (7 letters) ` (sampled)`
  - **Shown** After a sampled peak in the File details menu value and the desktop File details peak.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_menu.rs:321`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackMeasure.kt:111`
  - **Kind** menu item secondary text,
    dialog value
  - **Standing** neither

- **s7-8** (5 letters) `Close`
  - **Shown** As the Close button of the File details dialog.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/file_details.slint:149`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:264`
  - **Kind** button
  - **Standing** neither

- **s7-9** (16 letters) `Close file details`
  - **Shown** As the screen-reader name of the desktop File details Close button.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/file_details.slint:160`
  - **Kind** screen-reader text
  - **Standing** neither

- **s7-10** (8 letters) `File size`
  - **Shown** As a File details label.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/file_details.slint:119`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:323`
  - **Kind** dialog label
  - **Standing** neither

- **s7-11** (8 letters) `Duration`
  - **Shown** As a File details label.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/file_details.slint:120`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:324`
  - **Kind** dialog label
  - **Standing** neither

- **s7-12** (10 letters) `Sample rate`
  - **Shown** As a File details label.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/file_details.slint:121`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:325`
  - **Kind** dialog label
  - **Standing** neither

- **s7-13** (8 letters) `Channels`
  - **Shown** As a File details label.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/file_details.slint:122`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:326`
  - **Kind** dialog label
  - **Standing** neither

- **s7-14** (8 letters) `True peak`
  - **Shown** As a File details label and a template field label.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/file_details.slint:123`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:327`
    - `desktop-app/src/template_model.rs:82`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:67`
  - **Kind** dialog label,
    field label
  - **Standing** neither

- **s7-15** (7 letters) `Reading…`
  - **Shown** As a File details value while the header is read.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_menu.rs:372`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:318`
  - **Kind** dialog value
  - **Standing** neither

- **s7-16** (7 letters) `Unknown`
  - **Shown** As a File details value when the header lacks a duration,
    rate or channel count.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_menu.rs:374`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:318`
  - **Kind** dialog value
  - **Standing** neither

- **s7-17** (14 letters) `Not measured yet`
  - **Shown** As the desktop File details true peak value before measurement.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_menu.rs:378`
  - **Kind** dialog value
  - **Standing** neither

- **s7-18** (14 letters) `not measured yet`
  - **Shown** As the Android File details true peak value and File details menu value before measurement.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackMeasure.kt:61`
  - **Kind** dialog value,
    menu item secondary text
  - **Standing** neither

- **s7-19** (11 letters) `Library root`
  - **Shown** As the Android File details folder line for a file at the library root.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:341`
  - **Kind** dialog value
  - **Standing** neither

- **s7-20** (6 letters) `{rate} Hz`
  - **Shown** As a File details sample rate value.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_menu.rs:403`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:331`
  - **Kind** dialog value
  - **Standing** neither

- **s7-21** (24 letters) `Copied {name} to the clipboard`
  - **Shown** On desktop after Copy filename succeeds.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_menu_model.rs:166`
  - **Kind** message
  - **Standing** neither

- **s7-22** (38 letters) `Opened the folder of {name} in your file manager`
  - **Shown** On desktop after Show in file manager starts the file manager.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_menu_model.rs:176`
  - **Kind** message
  - **Standing** neither

- **s7-23** (19 letters) `Moved {name} to the trash`
  - **Shown** On desktop after Move to trash succeeds.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_menu_model.rs:186`
  - **Kind** message
  - **Standing** neither

- **s7-24** (16 letters) `Moved {name} to trash`
  - **Shown** On Android after Move to trash succeeds.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:203`
  - **Kind** message
  - **Standing** neither

- **s7-25** (4 letters) `Undo`
  - **Shown** As the action on the trash message.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_overlays.rs:222`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:216`
  - **Kind** message action
  - **Standing** approved
    - **Decision** `D8:427`
    - **Quote** `“"Moved to trash · Undo",”`

- **s7-26** (56 letters)
  > That folder can't be kept open.
  > Choose it again,
  > or pick another folder.
  - **Shown** On Android when a chosen folder cannot be kept for later launches.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackHost.kt:332`
  - **Kind** message
  - **Standing** neither

- **s7-27** (38 letters) `Could not copy {name}.⏎Nothing was moved to trash.`
  - **Shown** On Android when the cache copy before a trash fails.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:175`
  - **Kind** message
  - **Standing** neither

- **s7-28** (43 letters) `Could not move {name} to trash.⏎The file was not changed.`
  - **Shown** On Android when deleting or Android trash request fails and the file stays.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:176`
  - **Kind** message
  - **Standing** neither

- **s7-29** (57 letters)
  > Could not move {name} to trash.
  > / Choose the folder again to allow changes.
  - **Shown** On Android when the held folder grant does not cover the file or lacks write access.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:178`
  - **Kind** message
  - **Standing** neither

- **s7-30** (57 letters)
  > Could not move {name} to trash.
  > / Its folder could not be read,
  > so it was kept.
  - **Shown** On Android when the containing folder cannot be confirmed for Undo.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:179`
  - **Kind** message
  - **Standing** neither

- **s7-31** (62 letters)
  > Could not put {name} back.
  > / Its copy stays in app storage until the app restarts.
  - **Shown** On Android when Undo cannot recreate the file.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:181`
  - **Kind** message
  - **Standing** neither

- **s7-32** (45 letters) `Could not restore {name}.⏎It is still in the Android trash.`
  - **Shown** On Android when the Android restore request cannot start.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:183`
  - **Kind** message
  - **Standing** neither

- **s7-33** (51 letters) `Could not move {name} to trash.⏎This Android version cannot do it.`
  - **Shown** On Android when this Android version has no trash request.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:184`
  - **Kind** message
  - **Standing** neither

- **s7-34** (48 letters) `Could not open the folder of {name}.⏎No file manager opened it.`
  - **Shown** On Android when no file manager opens the track folder.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:185`
  - **Kind** message
  - **Standing** neither

- **s7-35** (63 letters)
  > Could not open the folder of {name}.
  > / The app has no folder route for this library.
  - **Shown** On Android when the media library track has no folder route.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:187`
  - **Kind** message
  - **Standing** neither

- **s7-36** (29 letters) `Could not copy the file name of {name}.`
  - **Shown** On Android when Copy filename cannot write the clipboard.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:188`
  - **Kind** message
  - **Standing** neither

- **s7-37** (39 letters) `Could not play {name}.⏎Its file could not be opened.`
  - **Shown** On Android when a tapped track file cannot be opened.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:242`
  - **Kind** message
  - **Standing** neither

- **s7-38** (66 letters)
  > Could not play {name}.
  > / The music library did not answer in time.
  > Try again in a moment.
  - **Shown** On Android when opening a tapped track times out.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:244`
  - **Kind** message
  - **Standing** neither

- **s7-39** (65 letters)
  > Could not play {name}.
  > / The sound output could not be opened.
  > Press Play to try again.
  - **Shown** On Android when a tapped track finds no sound output or loses it.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:246`
  - **Kind** message
  - **Standing** neither

- **s7-40** (21 letters) `{name} has no folder to open`
  - **Shown** On desktop when Show in file manager is asked for a path with no parent folder.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_files.rs:90`
  - **Kind** message
  - **Standing** neither

- **s7-41** (37 letters) `The file manager could not be started: {detail}`
  - **Shown** On desktop when the file manager cannot be started.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_files.rs:96`
  - **Kind** message
  - **Standing** neither

- **s7-42** (35 letters) `The clipboard could not be written: {detail}`
  - **Shown** On desktop when the clipboard refuses a write.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_files.rs:103`
  - **Kind** message
  - **Standing** neither

- **s7-43** (38 letters) `The file could not be moved to the trash: {detail}`
  - **Shown** On desktop when moving a file to the desktop trash fails.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_files.rs:109`
  - **Kind** message
  - **Standing** neither

- **s7-44** (43 letters) `{name} could not be put back: the trash could not be read.`
  - **Shown** On desktop when Undo cannot read the trash.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_files.rs:362`
  - **Kind** message
  - **Standing** neither

- **s7-45** (47 letters) `{name} is not in the trash any more, so it could not be put back.`
  - **Shown** On desktop when Undo finds no trashed copy from that path.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_files.rs:379`
  - **Kind** message
  - **Standing** neither

- **s7-46** (33 letters) `{name} could not be put back from the trash.`
  - **Shown** On desktop when restoring from the trash fails.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/ui_files.rs:387`
  - **Kind** message
  - **Standing** neither

### Settings and its pages

- Entries 112.

- **s8-1** (12 letters) `Back to player`
  - **Shown** As the screen-reader name of the Android Settings Back arrow.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:602`
  - **Kind** screen-reader text
  - **Standing** neither

- **s8-2** (14 letters) `Back to Settings`
  - **Shown** As the screen-reader name of Android Back on the Templates,
    Permissions and Licenses pages.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt:387`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/PermissionsModel.kt:20`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:107`
  - **Kind** screen-reader text
  - **Standing** approved
    - **Decision** `D132:4540`
    - **Quote**
      > “The header is the Settings header with a Back button spoken "Back to Settings" and the title Licenses.”

- **s8-3** (12 letters) `Settings list`
  - **Shown** As the Android pane title of the Settings list on an unfolded screen.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:536`
  - **Kind** screen-reader text
  - **Standing** neither

- **s8-4** (14 letters) `Settings editor`
  - **Shown** As the Android pane title of the Settings detail pane on an unfolded screen.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:537`
  - **Kind** screen-reader text
  - **Standing** neither

- **s8-5** (9 letters) `Templates`
  - **Shown** As the heading above the two template rows in Settings.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:708`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:720`
  - **Kind** heading
  - **Standing** approved
    - **Decision** `D99:2645`
    - **Quote**
      > “Settings lists two templates under `Templates`:”

- **s8-6** (9 letters) `Track rows`
  - **Shown** As the first template row name and the editor title for that template.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:195`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:117`
  - **Kind** row title,
    editor title
  - **Standing** approved
    - **Decision** `D99:2647`
    - **Quote**
      > “- `Track rows`,”

- **s8-7** (12 letters) `Playing track`
  - **Shown** As the second template row name and the editor title for that template.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:196`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:120`
  - **Kind** row title,
    editor title
  - **Standing** approved
    - **Decision** `D99:2650`
    - **Quote**
      > “- `Playing track`,”

- **s8-8** (16 letters) `$tf(mi(len), m:ss)$ $mi(peak)$`
  - **Shown** As the default Track rows template in the editor field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:128`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:118`
  - **Kind** editor field text
  - **Standing** approved
    - **Decision** `D99:2649`
    - **Quote**
      > “with the default `$tf(mi(len), m:ss)$ $mi(peak)$` (D93).”

- **s8-9** (22 letters) `$mi(track)$ of $mi(total)$ $mi(peak)$`
  - **Shown** As the default Playing track template in the editor field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:141`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:120`
  - **Kind** editor field text
  - **Standing** approved
    - **Decision** `D99:2652`
    - **Quote**
      > “with the default `$mi(track)$ of $mi(total)$ $mi(peak)$`,”

- **s8-10** (8 letters) `Playback`
  - **Shown** As the Settings group heading above Auto-play on select.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:828`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:805`
  - **Kind** heading
  - **Standing** approved
    - **Decision** `D129:4258`
    - **Quote**
      > “The Settings page gets a third row in its own group headed "Playback",”

- **s8-11** (16 letters) `Auto-play on select`
  - **Shown** As the title of the Settings switch row.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:845`
    - `desktop-app/src/row_activation.rs:61`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:273`
  - **Kind** row title
  - **Standing** approved
    - **Decision** `D129:4261`
    - **Quote** `“the title "Auto-play on select",”`

- **s8-12** (19 letters) `Select and play at once`
  - **Shown** Under Auto-play on select while the switch is on.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/row_activation.rs:75`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/RowActivation.kt:62`
  - **Kind** row supporting line
  - **Standing** approved
    - **Decision** `D129:4276`
    - **Quote** `“"Select and play at once" or "Select first,”`

- **s8-13** (19 letters) `Select first, then Play`
  - **Shown** Under Auto-play on select while the switch is off.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/row_activation.rs:77`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/RowActivation.kt:62`
  - **Kind** row supporting line
  - **Standing** approved
    - **Decision** `D129:4277`
    - **Quote** `“then Play".”`

- **s8-14** (10 letters) `Appearance`
  - **Shown** As the Settings group heading above Invert theme.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:871`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:816`
  - **Kind** heading
  - **Standing** approved
    - **Decision** `D110:3138`
    - **Quote** `“Put only Invert theme under Appearance there”`

- **s8-15** (11 letters) `Invert theme`
  - **Shown** As the title of the Settings switch row.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:889`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:820`
  - **Kind** row title
  - **Standing** approved
    - **Decision** `D110:3138`
    - **Quote** `“Put only Invert theme under Appearance there”`

- **s8-16** (17 letters) `Follow system theme`
  - **Shown** Under Invert theme while the theme follows the system.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:892`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:821`
  - **Kind** row supporting line
  - **Standing** neither

- **s8-17** (21 letters) `Opposite of system theme`
  - **Shown** Under Invert theme while the theme is inverted.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:892`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:821`
  - **Kind** row supporting line
  - **Standing** neither

- **s8-18** (8 letters) `Text size`
  - **Shown** On desktop as the Settings row title and as its page title.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:953`
    - `desktop-app/ui/text_size_page.slint:224`
  - **Kind** row title,
    page title
  - **Standing** approved
    - **Decision** `D146:5101`
    - **Quote**
      > “The human sent a picture of the Text size row with its down arrow and wrote:”

- **s8-19** (12 letters) `Default sizes`
  - **Shown** Under the desktop Text size row while all four sizes are at their defaults.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/text_size.rs:251`
  - **Kind** row supporting line
  - **Standing** neither

- **s8-20** (11 letters) `Custom sizes`
  - **Shown** Under the desktop Text size row when any size differs from its default.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/text_size.rs:253`
  - **Kind** row supporting line
  - **Standing** neither

- **s8-21** (48 letters)
  > {label} {n} pixels,
  > {label} {n} pixels,
  > {label} {n} pixels,
  > {label} {n} pixels
  - **Shown** As the desktop Text size row screen-reader description naming all four sizes in row order.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/text_size.rs:272`
  - **Kind** screen-reader text
  - **Standing** neither

- **s8-22** (6 letters) `Memory`
  - **Shown** As the Settings group heading above Memory for track levels.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:1009`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackLevelMemoryLimit.kt:73`
  - **Kind** heading
  - **Standing** approved
    - **Decision** `D144:5040`
    - **Quote** `“The draft text is "Memory for track levels",”`

- **s8-23** (20 letters) `Memory for track levels`
  - **Shown** As the Settings row title and the desktop Memory page title.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:1072`
    - `desktop-app/src/memory_limit.rs:129`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackLevelMemoryLimit.kt:83`
  - **Kind** row title,
    page title
  - **Standing** approved
    - **Decision** `D144:5040`
    - **Quote** `“The draft text is "Memory for track levels",”`

- **s8-24** (28 letters) `Automatic, up to {n} MB on this device`
  - **Shown** Under Memory for track levels while the limit is Automatic.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/memory_limit.rs:492`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackLevelMemoryLimit.kt:525`
  - **Kind** row supporting line
  - **Standing** approved
    - **Decision** `D144:5041`
    - **Quote** `“with a supporting line that says Automatic or the chosen size.”`

- **s8-25** (7 letters) `Up to {n} MB`
  - **Shown** Under Memory for track levels when a whole-MB limit is chosen.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/memory_limit.rs:491`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackLevelMemoryLimit.kt:526`
  - **Kind** row supporting line
  - **Standing** approved
    - **Decision** `D144:5041`
    - **Quote** `“with a supporting line that says Automatic or the chosen size.”`

- **s8-26** (11 letters) `Permissions`
  - **Shown** As the Settings row title and the Permissions page title on both apps.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:1191`
    - `desktop-app/ui/permissions_page.slint:96`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/PermissionsModel.kt:14`
  - **Kind** row title,
    page title
  - **Standing** approved
    - **Decision** `D152:5429`
    - **Quote**
      > “"Make 'Permissions' there on every system and leave it empty if a system needs none."”

- **s8-27** (22 letters) `What the player may access`
  - **Shown** Under the desktop Permissions row.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:1211`
  - **Kind** row supporting line
  - **Standing** neither

- **s8-28** (21 letters) `Music and notifications`
  - **Shown** Under the Android Permissions row.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/PermissionsModel.kt:17`
  - **Kind** row supporting line
  - **Standing** neither

- **s8-29** (8 letters) `Licenses`
  - **Shown** As the Settings row title and the Licenses page title.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:1291`
    - `desktop-app/ui/licenses.slint:116`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:87`
  - **Kind** row title,
    page title
  - **Standing** approved
    - **Decision** `D132:4496`
    - **Quote** `“The group holds one row,”`

- **s8-30** (17 letters) `Third-party notices`
  - **Shown** Under the desktop Licenses row.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:1302`
  - **Kind** row supporting line
  - **Standing** approved
    - **Decision** `D132:4511`
    - **Quote**
      > “"Third-party notices" on desktop and "Open-source libraries used by this app" on Android.”

- **s8-31** (32 letters) `Open-source libraries used by this app`
  - **Shown** Under the Android Licenses row.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:97`
  - **Kind** row supporting line
  - **Standing** approved
    - **Decision** `D132:4511`
    - **Quote**
      > “"Third-party notices" on desktop and "Open-source libraries used by this app" on Android.”

- **s8-32** (5 letters) `About`
  - **Shown** As the Settings group heading above Permissions and Licenses.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/settings.slint:1129`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:858`
  - **Kind** heading
  - **Standing** approved
    - **Decision** `D132:4495`
    - **Quote** `“headed "About",”`

- **s8-33** (2 letters) `MB`
  - **Shown** In the desktop Memory page number field and the Android limit row,
    beside a megabyte value.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/memory_page.slint:377`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackLevelMemoryLimit.kt:563`
  - **Kind** page unit label
  - **Standing** neither

- **s8-34** (10 letters) `{n} megabytes`
  - **Shown** As the screen-reader reading of the Memory page number field and stepper.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/memory_page.slint:332`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackLevelMemoryLimit.kt:596`
  - **Kind** screen-reader text
  - **Standing** neither

- **s8-35** (7 letters) `Smaller`
  - **Shown** On the desktop Memory page smaller-value button.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/memory_page.slint:342`
  - **Kind** button
  - **Standing** neither

- **s8-36** (6 letters) `Larger`
  - **Shown** On the desktop Memory page larger-value button.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/memory_page.slint:378`
  - **Kind** button
  - **Standing** neither

- **s8-37** (16 letters) `Reset to Automatic`
  - **Shown** On the desktop Memory page and the Android Memory setting when the limit is not Automatic.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/memory_page.slint:332`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackLevelMemorySetting.kt:832`
  - **Kind** button
  - **Standing** neither

- **s8-38** (10 letters) `Pane titles`
  - **Shown** As the screen-reader label of the desktop Text size slider for pane titles.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/text_size_page.slint:199`
  - **Kind** screen-reader text
  - **Standing** neither

- **s8-39** (18 letters) `Group heading letter`
  - **Shown** As the screen-reader label of the desktop Text size slider for group headings.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/text_size_page.slint:202`
  - **Kind** screen-reader text
  - **Standing** neither

- **s8-40** (11 letters) `Folder names`
  - **Shown** As the screen-reader label of the desktop Text size slider for folder names.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/text_size_page.slint:205`
  - **Kind** screen-reader text
  - **Standing** neither

- **s8-41** (11 letters) `Track titles`
  - **Shown** As the screen-reader label of the desktop Text size slider for track titles.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/text_size_page.slint:208`
  - **Kind** screen-reader text
  - **Standing** neither

- **s8-42** (14 letters) `Reset text sizes`
  - **Shown** On the desktop Text size page button.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/text_size_page.slint:224`
  - **Kind** button
  - **Standing** neither

- **s8-43** (7 letters) `Allowed`
  - **Shown** On the Android Permissions page beside a permission the app holds.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/PermissionsModel.kt:23`
  - **Kind** page status
  - **Standing** neither

- **s8-44** (10 letters) `Not allowed`
  - **Shown** On the Android Permissions page beside a permission the app does not hold.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/PermissionsModel.kt:24`
  - **Kind** page status
  - **Standing** neither

- **s8-45** (27 letters) `Allows the app to play your music.`
  - **Shown** On the Android Permissions page explaining the music permission.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/PermissionsModel.kt:31`
  - **Kind** page description
  - **Standing** neither

- **s8-46** (31 letters) `Allows the app to show notifications.`
  - **Shown** On the Android Permissions page explaining the notification permission.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/PermissionsModel.kt:32`
  - **Kind** page description
  - **Standing** neither

- **s8-47** (15 letters) `Loading licenses`
  - **Shown** On the Android Licenses page while the notices load.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:102`
  - **Kind** page message
  - **Standing** neither

- **s8-48** (86 letters)
  > The license notices could not be read from this app.
  > Every release also lists them in a file next to the app.
  - **Shown** On the Android Licenses page when the notices cannot be read.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:103`
  - **Kind** page message
  - **Standing** neither

- **s8-49** (8 letters) `Template`
  - **Shown** As the label of the desktop template text field and the Android template field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/template_editor.slint:407`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt:725`
  - **Kind** field label
  - **Standing** neither

- **s8-50** (7 letters) `Preview`
  - **Shown** As the preview heading while the typed template applies.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/template_editor.slint:297`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt:461`
  - **Kind** heading
  - **Standing** neither

- **s8-51** (29 letters) `Preview of the last valid template`
  - **Shown** As the desktop preview heading,
    while the typed text is invalid and the rows keep showing the last valid one.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/template_editor.slint:297`
  - **Kind** heading
  - **Standing** neither

- **s8-52** (45 letters) `Your library has no tracks yet. These are sample values.`
  - **Shown** Under the preview when the open library has no track to preview.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_editor.rs:79`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TemplateEditorState.kt:29`
  - **Kind** note
  - **Standing** neither

- **s8-53** (55 letters) `Track durations and peaks are not read yet. These are sample values.`
  - **Shown** Under the Android preview while the tracks are still being read.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TemplateEditorState.kt:35`
  - **Kind** note
  - **Standing** neither

- **s8-54** (15 letters) `From your library.`
  - **Shown** Under the preview when the rows come from the open library.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_editor.rs:90`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TemplateEditorState.kt:45`
  - **Kind** note
  - **Standing** neither

- **s8-55** (28 letters) `Rows keep the last valid template.`
  - **Shown** Under the preview while the typed text is invalid.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_editor.rs:102`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TemplateEditorState.kt:55`
  - **Kind** note
  - **Standing** neither

- **s8-56** (50 letters) `Rows keep the last valid template, which shows no second line.`
  - **Shown** Under the desktop preview,
    while the typed text is invalid and the last valid template shows no second line.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_editor.rs:116`
  - **Kind** note
  - **Standing** neither

- **s8-57** (6 letters) `Fields`
  - **Shown** As the heading above the list of template field values.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/template_editor.slint:528`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt:515`
  - **Kind** heading
  - **Standing** neither

- **s8-58** (16 letters) `None for this track`
  - **Shown** In the Fields list beside a field that has no value for the preview track.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/template_editor.slint:562`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TemplateEditorState.kt:66`
  - **Kind** field value
  - **Standing** neither

- **s8-59** (14 letters) `Reset to default`
  - **Shown** On the template editor button that restores the default template.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/template_editor.slint:123`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt:549`
  - **Kind** button
  - **Standing** neither

- **s8-60** (5 letters) `Title`
  - **Shown** As a Fields list label for the title field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:52`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:54`
  - **Kind** field label
  - **Standing** neither

- **s8-61** (28 letters) `The name the row shows as its title.`
  - **Shown** As the description of the Title field in the Fields list.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:53`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:54`
  - **Kind** field description
  - **Standing** neither

- **s8-62** (8 letters) `File name`
  - **Shown** As a Fields list label for the file name field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:57`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:55`
  - **Kind** field label
  - **Standing** neither

- **s8-63** (30 letters) `The file name without its extension.`
  - **Shown** As the description of the File name field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:58`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:55`
  - **Kind** field description
  - **Standing** neither

- **s8-64** (9 letters) `Extension`
  - **Shown** As a Fields list label for the extension field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:62`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:56`
  - **Kind** field label
  - **Standing** neither

- **s8-65** (16 letters) `The file extension.`
  - **Shown** As the description of the Extension field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:63`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:56`
  - **Kind** field description
  - **Standing** neither

- **s8-66** (6 letters) `Folder`
  - **Shown** As a Fields list label for the folder field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:67`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:57`
  - **Kind** field label,
    column heading
  - **Standing** neither

- **s8-67** (25 letters) `The folder that holds the file.`
  - **Shown** As the description of the Folder field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:68`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:57`
  - **Kind** field description
  - **Standing** neither

- **s8-68** (4 letters) `Path`
  - **Shown** As a Fields list label for the path field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:72`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:58`
  - **Kind** field label
  - **Standing** neither

- **s8-69** (25 letters) `The path from the library root.`
  - **Shown** As the description of the Path field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:73`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:58`
  - **Kind** field description
  - **Standing** neither

- **s8-70** (8 letters) `Duration`
  - **Shown** As a Fields list label for the duration field,
    and a File details label.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:77`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:61`
  - **Kind** field label
  - **Standing** neither

- **s8-71** (31 letters) `The duration in seconds; tf formats it.`
  - **Shown** As the desktop description of the Duration field.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:78`
  - **Kind** field description
  - **Standing** neither

- **s8-72** (103 letters)
  > The length of the track,
  > shown here as minutes and seconds.
  > In a template it is a number of seconds,
  > and tf formats it,
  > as in tf(mi(len)).
  - **Shown** As the Android description of the Duration field.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:62`
  - **Kind** field description
  - **Standing** neither

- **s8-73** (64 letters)
  > The true peak with its unit,
  > such as −1.2 dBTP,
  > or nothing before the file is analyzed.
  - **Shown** As the description of the True peak field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:83`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:68`
  - **Kind** field description
  - **Standing** neither

- **s8-74** (13 letters) `Place in folder`
  - **Shown** As the Playing track Fields list label for the track number field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:103`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:83`
  - **Kind** field label
  - **Standing** neither

- **s8-75** (38 letters) `Where the track is in its folder, counting from 1.`
  - **Shown** As the description of the Place in folder field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:104`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:84`
  - **Kind** field description
  - **Standing** neither

- **s8-76** (14 letters) `Tracks in folder`
  - **Shown** As the Playing track Fields list label for the folder track count.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:108`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:86`
  - **Kind** field label
  - **Standing** neither

- **s8-77** (27 letters) `How many tracks the folder holds.`
  - **Shown** As the description of the Tracks in folder field.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:109`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:86`
  - **Kind** field description
  - **Standing** neither

- **s8-78** (7 letters) `mi(field)`
  - **Shown** As the signature in the template help for the mi function.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:313`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:167`
  - **Kind** help text
  - **Standing** neither

- **s8-79** (39 letters) `Field: one of title, file, ext, folder, path, len, peak.`
  - **Shown** As the help for the mi field parameter on desktop.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:318`
  - **Kind** help text
  - **Standing** neither

- **s8-80** (39 letters) `Field: one of title, file, ext, folder, path, len, peak.`
  - **Shown** As the help for the mi field parameter on Android.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:173`
  - **Kind** help text
  - **Standing** neither

- **s8-81** (15 letters) `tf(seconds, [format])`
  - **Shown** As the signature in the template help for the tf function.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:323`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:178`
  - **Kind** help text
  - **Standing** neither

- **s8-82** (27 letters) `Seconds: a duration, such as mi(len).`
  - **Shown** As the help for the tf seconds parameter.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:329`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:182`
  - **Kind** help text
  - **Standing** neither

- **s8-83** (131 letters)
  > Format:
  > h,
  > m and s for hours,
  > minutes and seconds;
  > a doubled letter pads with a zero;
  > text between apostrophes is kept,
  > and any other letter is a mistake.
  > Without it,
  > m:ss.
  - **Shown** As the desktop help for the tf format parameter.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:334`
  - **Kind** help text
  - **Standing** neither

- **s8-84** (104 letters)
  > Format:
  > h,
  > m and s for hours,
  > minutes and seconds;
  > a doubled letter pads with a zero;
  > text between apostrophes is kept.
  > Without it,
  > m:ss.
  - **Shown** As the Android help for the tf format parameter.
  - **App** Android
  - **Where** paths below are relative to `package/music-player/`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:185`
  - **Kind** help text
  - **Standing** neither

- **s8-85** (16 letters) `tc(mode, text, [length])`
  - **Shown** As the signature in the template help for the tc function.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:342`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:191`
  - **Kind** help text
  - **Standing** neither

- **s8-86** (53 letters) `Mode: low, up or cap to change case; cut to keep the first characters.`
  - **Shown** As the help for the tc mode parameter.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:349`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:197`
  - **Kind** help text
  - **Standing** neither

- **s8-87** (20 letters) `Text: the text to convert.`
  - **Shown** As the help for the tc text parameter.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:354`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:199`
  - **Kind** help text
  - **Standing** neither

- **s8-88** (31 letters) `Length: how many characters cut keeps.`
  - **Shown** As the help for the tc length parameter.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_model.rs:358`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:200`
  - **Kind** help text
  - **Standing** neither

- **s8-89** (54 letters)
  > {subject} has no field called {field}.
  > Pick a name from the Fields list.
  - **Shown** Under the template field when a function names a field that does not exist.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_plain.rs:96`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:368`
  - **Kind** mistake sentence
  - **Standing** neither

- **s8-90** (84 letters)
  > {subject} does not know the format letter {letter}.
  > Use h,
  > m or s,
  > and put any other words between apostrophes.
  - **Shown** Under the template field when a format has an unknown letter.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_plain.rs:100`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:371`
  - **Kind** mistake sentence
  - **Standing** neither

- **s8-91** (42 letters) `{subject} has no mode called {mode}. Use low, up, cap or cut.`
  - **Shown** Under the template field when tc names an unknown mode.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_plain.rs:104`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:374`
  - **Kind** mistake sentence
  - **Standing** neither

- **s8-92** (58 letters)
  > {subject} needs a number of seconds,
  > not {given}.
  > Use mi(len) for the duration.
  - **Shown** Under the template field when tf is given something other than seconds.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_plain.rs:108`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:376`
  - **Kind** mistake sentence
  - **Standing** neither

- **s8-93** (17 letters) `{subject} takes {shape}.`
  - **Shown** Under the template field when a function is given the wrong number of values.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_plain.rs:112`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:378`
  - **Kind** mistake sentence
  - **Standing** neither

- **s8-94** (70 letters)
  > Unexpected {token} in a formula.
  > Join values with + or put each one in its own pair of $ signs.
  - **Shown** Under the template field when a formula has a value where none belongs.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_plain.rs:116`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:380`
  - **Kind** mistake sentence
  - **Standing** neither

- **s8-95** (72 letters)
  > A value is missing before {next} in a formula.
  > Put a field such as mi(title),
  > or some text,
  > there.
  - **Shown** Under the template field when an operator has no left value.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_plain.rs:121`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:383`
  - **Kind** mistake sentence
  - **Standing** neither

- **s8-96** (55 letters)
  > The $ at character {number} has no closing $.
  > Add a $ where the formula ends.
  - **Shown** Under the template field when a formula opens with $ and never closes.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_plain.rs:127`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:386`
  - **Kind** mistake sentence
  - **Standing** neither

- **s8-97** (32 letters) `{subject} is not a function. Use mi, tf or tc.`
  - **Shown** Under the template field when an unknown function name is called.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_plain.rs:131`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:388`
  - **Kind** mistake sentence
  - **Standing** neither

- **s8-98** (54 letters)
  > {subject} is missing its closing bracket.
  > Add a ) after its last value.
  - **Shown** Under the template field when a function call has no closing bracket.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_plain.rs:133`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:390`
  - **Kind** mistake sentence
  - **Standing** neither

- **s8-99** (50 letters) `{subject} sits inside too many calls. Take some of the calls out.`
  - **Shown** Under the template field when calls are nested too deeply.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_plain.rs:136`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:391`
  - **Kind** mistake sentence
  - **Standing** neither

- **s8-100** (59 letters)
  > A formula is missing a value.
  > Put a field such as mi(title),
  > or some text,
  > in it.
  - **Shown** Under the template field when a formula has no value.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_plain.rs:139`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:393`
  - **Kind** mistake sentence
  - **Standing** neither

- **s8-101** (49 letters) `A quotation mark is not closed. Add a closing quotation mark.`
  - **Shown** Under the template field when a quoted word has no closing quotation mark.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_plain.rs:142`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:394`
  - **Kind** mistake sentence
  - **Standing** neither

- **s8-102** (34 letters) `tc needs a length to cut to, as in tc(cut, text, 10).`
  - **Shown** Under the template field when cut is given no length.
  - **App** desktop and Android
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/template_plain.rs:145`
    - `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt:395`
  - **Kind** mistake sentence
  - **Standing** neither

- **s8-103** (24 letters) `Music Player could not start`
  - **Shown** As the title of the Windows message box when the desktop connection or the window could not be created.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/startup_failure.rs:104`
  - **Kind** message box title
  - **Standing** neither

- **s8-104** (18 letters) `Music Player stopped`
  - **Shown** As the title of the Windows message box when the running window failed or the main thread panicked.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/startup_failure.rs:105`
  - **Kind** message box title
  - **Standing** neither

- **s8-105** (361 letters)
  > Music Player could not start:
  > it could not open its connection to the Windows desktop,
  > so it cannot show a window.
  > Windows reported:
  > {detail} What you can do:
  > Start Music Player again from the Start menu,
  > from File Explorer or from a shortcut while you are signed in.
  > A program started by a service,
  > or by a scheduled task set to run whether you are signed in or not,
  > has no desktop to show a window on.
  > Restart Windows,
  > then start Music Player again.
  > {log_hint}
  - **Shown** In the Windows message box when the desktop connection failed.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/startup_failure.rs:137`
  - **Kind** message box body
  - **Standing** neither
    - **Note** {log_hint} is entry s8-109.

- **s8-106** (258 letters)
  > Music Player could not start:
  > it could not create its window.
  > It tries to draw the window with the graphics card first and with the processor second,
  > and creating the window failed.
  > Windows reported:
  > {detail} What you can do:
  > Start Music Player again.
  > {driver_advice} Restart Windows,
  > then start Music Player again.
  > {log_hint}
  - **Shown** In the Windows message box when the window could not be created.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/startup_failure.rs:145`
  - **Kind** message box body
  - **Standing** neither
    - **Note** {log_hint} is entry s8-109;
      {driver_advice} is entry s8-110.

- **s8-107** (319 letters)
  > Music Player stopped:
  > its window stopped working,
  > so the program ended.
  > Windows reported:
  > {detail} What you can do:
  > Start Music Player again.
  > {driver_advice} Let Music Player draw its window with the processor instead of the graphics card.
  > Open Command Prompt and type these two lines:
  > set SLINT_BACKEND=software "{executable}" The setting lasts until that Command Prompt window is closed.
  > {log_hint}
  - **Shown** In the Windows message box when the event loop failed.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/startup_failure.rs:153`
  - **Kind** message box body
  - **Standing** neither
    - **Note** {log_hint} is entry s8-109;
      {driver_advice} is entry s8-110.

- **s8-108** (246 letters)
  > Music Player stopped because of an internal error.
  > This is a defect in Music Player,
  > not a problem with your computer or your music files.
  > Details:
  > {detail} What you can do:
  > Start Music Player again.
  > If the error comes back,
  > keep this text and the log lines that lead up to it when you report the problem.
  > {log_hint}
  - **Shown** In the Windows message box when the main thread panicked.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/startup_failure.rs:162`
  - **Kind** message box body
  - **Standing** neither
    - **Note** {log_hint} is entry s8-109;
      {driver_advice} is entry s8-110.

- **s8-109** (150 letters)
  > To see this message with the program's log lines,
  > start Music Player from Command Prompt by typing its path in quotes:
  > "{executable}" The log lines then appear in the Command Prompt window.
  - **Shown** At the end of every Windows startup-failure message box.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/startup_failure.rs:130`
  - **Kind** message box body
  - **Standing** neither

- **s8-110** (112 letters)
  > Install the newest graphics driver,
  > through Windows Update or from the website of the company that made your graphics card or computer.
  - **Shown** As a remedy line in the Windows window-failure and stopped message boxes.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/src/startup_failure.rs:133`
  - **Kind** message box body
  - **Standing** neither

- **s8-111** (7 letters) `Notices`
  - **Shown** As the heading below the Made with Slint widget on the desktop Licenses page.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/licenses.slint:172`
  - **Kind** heading
  - **Standing** neither

- **s8-112** (14 letters) `License notices`
  - **Shown** As the screen-reader name of the desktop Licenses notice list.
  - **App** desktop
  - **Where** paths below are relative to `package/music-player/`
    - `desktop-app/ui/licenses.slint:185`
  - **Kind** screen-reader text
  - **Standing** neither

## Sentences that say the same thing in different words

### Opening a folder

- **s1-3** (both) `Open a folder`
- **s2-1** (desktop) `Open folder`
- **s2-2** (android) `Open`
- **s3-19** (both) `Open folder without autoplay`

The same action appears as “Open a folder”,
“Open folder”,
“Open”,
and “Open folder without autoplay”.

### A folder with no audio

- **s1-9** (android) `No audio found in the device music library`
- **s1-13** (both) `No audio found in {name}`
- **s1-14** (desktop)
  > This folder and its subfolders have no audio files the player can play.
  > Open a different folder to try again.
- **s1-15** (android)
  > The chosen folder was checked completely and contains no supported audio files.
  > Opening a different folder changes the music source.
- **s3-14** (both) `No music found in your audio library.`

The empty-folder result is worded five ways across the desktop app,
Android,
the device library,
and search.

### A folder or library that cannot be read

- **s1-11** (android) `The device music library couldn't be read`
- **s1-16** (android) `The folder “{name}” couldn't be read`
- **s5-5** (desktop) `Your system does not let the player read “{name}”.`
- **s6-23** (desktop) `Your system does not let the player read {name}.`

The same read failure names the device library,
a chosen folder,
or a general path in different words.

### Folder chooser closed

- **s2-16** (desktop) `The folder chooser closed without a folder.`
- **s5-35** (desktop) `The folder chooser closed without a folder.`

The exact same sentence is stored twice on desktop.

### Track controls, spoken and as tooltips

- **s4-8** (both) `Show folder of playing track`
- **s4-10** (desktop) `Show the folder of the playing track ({shortcut})`
- **s4-9** (both) `Show playing track`
- **s4-11** (desktop) `Show the playing track ({shortcut})`
- **s4-3** (both) `Previous track`
- **s4-12** (desktop) `Previous track ({shortcut})`
- **s4-13** (desktop) `Play ({shortcut})`
- **s4-14** (desktop) `Pause ({shortcut})`
- **s4-15** (desktop) `Next track ({shortcut})`
- **s4-16** (desktop) `Track position ({seek-back} back, {seek-forward} forward)`

The same controls gain “the” and a shortcut suffix in tooltips.

### Playback modes, button and spoken

- **s4-17** (both) `Repeat`
- **s4-21** (both) `Repeat track`
- **s4-18** (both) `In order`
- **s4-22** (both) `Play in order`
- **s4-19** (both) `Shuffle all`
- **s4-23** (both) `Shuffle all folders`

Button labels drop the words the spoken mode names add.

### Read-only folder reason

- **s5-7** (desktop) `This is a snapshot, so nothing in it can change.`
- **s5-9** (desktop) `This is a disk image, so nothing in it can change.`
- **s5-19** (both) `The app can no longer add files to this folder.`
- **s5-23** (both) `The app can't add files to this folder.`

The same cannot-change state is stated as a snapshot,
a disk image,
or the app being unable to add files.

### Keyring or keystore silence

- **s5-39** (desktop) `Your {word} isn't answering, so earlier results can't be read yet`
- **s5-40** (android) `Your keystore isn't answering, so earlier results can't be read yet`
- **s5-42** (desktop)
  > No {word},
  > so the cache is protected only by your music files' sizes and times
- **s5-43** (desktop)
  > No Windows sign-in protection,
  > so the cache is protected only by your music files' sizes and times
- **s5-44** (android)
  > No keystore,
  > so the cache is protected only by your music files' sizes and times

The same missing secret store repeats “isn’t answering” and “protected only by your music files’ sizes and
times” with different names.

### Unplayable or unanalysable files

- **s6-10** (desktop) `Cannot play a file`
- **s6-11** (desktop) `{name} can't be played.`
- **s6-12** (desktop) `{count} files can't be played, including {name}.`
- **s6-13** (android) `Could not play {first}.`
- **s6-14** (android) `Its file could not be opened.`
- **s6-15** (android) `Could not play {count} files, including {first}.`
- **s6-16** (android) `They could not be opened.`
- **s6-7** (android)
  > Its file could not be decoded.
  > The app tries again when your library changes.
- **s6-9** (android)
  > They could not be decoded.
  > The app tries again when your library changes.

Desktop says “Cannot play a file” and Android says “Could not play” or “Could not analyze”,
with “decoded” and “opened” for the same failure.

### No sound output

- **s4-24** (both) `No sound output`
- **s6-18** (desktop)
  > No sound output is available,
  > so nothing will be heard.
  > Start a sound server such as PipeWire,
  > or set up an ALSA sound card,
  > then restart the player.
- **s6-19** (android) `The sound output could not be opened. Press Play to try again.`

The state is “No sound output”,
then “No sound output is available”,
then “The sound output could not be opened”.

### Moved to trash

- **s7-23** (desktop) `Moved {name} to the trash`
- **s7-24** (android) `Moved {name} to trash`

Desktop keeps “the” and Android drops it.

### Could not undo or restore

- **s7-31** (android)
  > Could not put {name} back.⏎Its copy stays in app storage until the app restarts.
- **s7-32** (android) `Could not restore {name}.⏎It is still in the Android trash.`
- **s7-44** (desktop) `{name} could not be put back: the trash could not be read.`
- **s7-45** (desktop) `{name} is not in the trash any more, so it could not be put back.`
- **s7-46** (desktop) `{name} could not be put back from the trash.`

Desktop says “put back” while Android says “put back” and “restore” in the same flow.

### Licenses row supporting line

- **s8-30** (desktop) `Third-party notices`
- **s8-31** (android) `Open-source libraries used by this app`

The same row is “Third-party notices” on desktop and “Open-source libraries used by this app” on Android.

### Template preview notes

- **s8-52** (both) `Your library has no tracks yet. These are sample values.`
- **s8-53** (android) `Track durations and peaks are not read yet. These are sample values.`
- **s8-55** (both) `Rows keep the last valid template.`
- **s8-56** (desktop) `Rows keep the last valid template, which shows no second line.`

The desktop and Android notes differ only by the extra sentence about tracks not read yet or no second line.

### Template field help

- **s8-71** (desktop) `The duration in seconds; tf formats it.`
- **s8-72** (android)
  > The length of the track,
  > shown here as minutes and seconds.
  > In a template it is a number of seconds,
  > and tf formats it,
  > as in tf(mi(len)).
- **s8-83** (desktop)
  > Format:
  > h,
  > m and s for hours,
  > minutes and seconds;
  > a doubled letter pads with a zero;
  > text between apostrophes is kept,
  > and any other letter is a mistake.
  > Without it,
  > m:ss.
- **s8-84** (android)
  > Format:
  > h,
  > m and s for hours,
  > minutes and seconds;
  > a doubled letter pads with a zero;
  > text between apostrophes is kept.
  > Without it,
  > m:ss.

Desktop and Android describe Duration and Format with different lengths and wording.

## Sentences that break a design rule

The rules are quoted where each group is stated.
Rewrites for every listed sentence are in the rewrite section.
A rule with no listed sentence is recorded as checked.

### D83: try to fit the message in two visible lines

- **Rule source** `package/music-player/design/decisions.md:2171`
- **Rule** “Try to fit the message in two visible lines.
  When more detail would need additional lines,
  direct the user to capture Android logs rather than expanding the message or reserving player space.”
- **Offending sentences** 22
- **s1-8** (approved)
  > It is open as your library,
  > but access to music on this device was not granted.
  > Allow access,
  > or open a folder instead.
  - **Rewrite**
    > This library is open,
    > but the device did not allow access.
    > Allow access or open a folder.
  - **Leaves out** “as your” and “instead”
- **s1-10** (neither)
  > The device music library was checked completely.
  > You can open a folder that is not listed there.
  - **Rewrite** `The device library is empty. You can open another folder.`
  - **Leaves out** “was checked completely” and “not listed there”
- **s1-12** (neither)
  > The device did not return its music library.
  > The app tries again when it comes back to the front,
  > or you can open a folder instead.
  - **Rewrite**
    > The device did not return its library.
    > Try again later or open a folder.
  - **Leaves out** “when it comes back to the front” and “instead”
- **s1-14** (neither)
  > This folder and its subfolders have no audio files the player can play.
  > Open a different folder to try again.
  - **Rewrite** `This folder has no playable audio. Open another folder.`
  - **Leaves out** “and its subfolders”,
    “files” and “to try again”
- **s1-15** (neither)
  > The chosen folder was checked completely and contains no supported audio files.
  > Opening a different folder changes the music source.
  - **Rewrite**
    > This folder has no playable audio.
    > Open another folder to change the source.
  - **Leaves out** “was checked completely”,
    “supported” and “music”
- **s2-14** (neither)
  > This computer has no folder chooser for the player to open.
  > Install zenity,
  > or start the player with a folder:
  > music-player /path/to/music
  - **Rewrite**
    > No folder chooser is available.
    > Install zenity or start with a folder:
    > music-player /path/to/music
  - **Leaves out** “for the player to open” and “the player”
- **s3-2** (neither)
  > Looking through your music for audio files.
  > A large library takes a little while,
  > and the list appears here when it is done.
  - **Rewrite**
    > Looking for audio files.
    > Large libraries take a while;
    > the list appears when done.
  - **Leaves out** “through your music”,
    “and” and “here”
- **s5-11** (approved)
  > Track levels and your place stay in this app,
  > on this computer.
  > If whoever shares it lets you add files,
  > the levels are kept with the music,
  > for everyone who plays from it.
  - **Rewrite**
    > Levels and place stay in this app.
    > If the share allows changes,
    > they are saved with the music.
  - **Leaves out** “on this computer”,
    “whoever”,
    “lets you add files”,
    “kept” and “for everyone who plays from it”
- **s5-12** (approved)
  > Track levels and your place stay in this app,
  > on this phone.
  > If whoever shares it lets you add files,
  > the levels are kept with the music,
  > for everyone who plays from it.
  - **Rewrite**
    > Levels and place stay in this app.
    > If the share allows changes,
    > they are saved with the music.
  - **Leaves out** “on this phone” and the long sharing clause
- **s5-14** (approved)
  > Track levels and your place stay in this app,
  > on this computer.
  > Once it is connected with write access,
  > they are kept with your music.
  - **Rewrite**
    > Levels and place stay in this app.
    > With write access they are saved with your music.
  - **Leaves out** “on this computer”,
    “Once it is connected”,
    “they are kept”
- **s5-18** (approved)
  > Your music keeps playing,
  > and new track levels stay in this app for now.
  > Systems can do this when a drive reports errors,
  > so it is worth checking the drive and your backup.
  - **Rewrite**
    > Music keeps playing;
    > new levels stay in this app for now.
    > The drive may have errors,
    > so check it and your backup.
  - **Leaves out** “Your”,
    “Systems can do this when” and “reports”
- **s5-20** (approved)
  > It still uses the track levels that are there.
  > New ones,
  > and your place,
  > stay in this app until it can.
  - **Rewrite**
    > It uses the levels already there.
    > New levels and place stay in this app until it can save them.
  - **Leaves out** “still”,
    “ones”,
    “your”,
    “it”
- **s5-24** (approved)
  > Track levels and your place stay in this app,
  > on this device.
  > The system's reason:
  > {reason}
  - **Rewrite** `Levels and place stay in this app. Reason: {reason}`
  - **Leaves out** “Track”,
    “on this device”,
    “The system’s”
- **s5-26** (approved)
  > Track levels and your place stay in this app,
  > on this phone.
  > To keep them with your music and use them on your other devices,
  > open your music folder instead.
  - **Rewrite**
    > Levels and place stay in this app.
    > Open your music folder to share them across devices.
  - **Leaves out** “on this phone”,
    “To keep them with your music” and “instead”
- **s5-30** (approved)
  > Track levels and your place stay in this app.
  > To keep them with your music,
  > slide the lock on its side and insert it again.
  - **Rewrite**
    > Levels and place stay in this app.
    > Unlock the card and insert it again to save them with the music.
  - **Leaves out** the detailed lock description
- **s5-43** (neither)
  > No Windows sign-in protection,
  > so the cache is protected only by your music files' sizes and times
  - **Rewrite** `No Windows sign-in: levels are protected only by file sizes and times`
  - **Leaves out** “protection”,
    “the cache is” and “your music”
- **s6-18** (neither)
  > No sound output is available,
  > so nothing will be heard.
  > Start a sound server such as PipeWire,
  > or set up an ALSA sound card,
  > then restart the player.
  - **Rewrite**
    > No sound output,
    > so nothing will be heard.
    > Start PipeWire or set up an ALSA sound card,
    > then restart.
  - **Leaves out** “is available”,
    “such as” and “the player”
- **s7-31** (neither)
  > Could not put {name} back.⏎Its copy stays in app storage until the app restarts.
  - **Rewrite** `Could not restore {name}. Its copy stays in app storage until restart.`
  - **Leaves out** “put back” and “the app”
- **s7-34** (neither) `Could not open the folder of {name}.⏎No file manager opened it.`
  - **Rewrite** `Could not open the folder of {name}. No file manager did.`
  - **Leaves out** nothing
- **s7-35** (neither)
  > Could not open the folder of {name}.⏎The app has no folder route for this library.
  - **Rewrite**
    > Could not open the folder of {name}.
    > This library has no folder to open.
  - **Leaves out** “The app”,
    “route”
- **s7-38** (neither)
  > Could not play {name}.⏎The music library did not answer in time.
  > Try again in a moment.
  - **Rewrite** `Could not play {name}. The library did not answer. Try again shortly.`
  - **Leaves out** “in time” and “in a moment”
- **s7-39** (neither)
  > Could not play {name}.⏎The sound output could not be opened.
  > Press Play to try again.
  - **Rewrite**
    > Could not play {name}.
    > Could not open the sound output.
    > Press Play to retry.
  - **Leaves out** “The”,
    “try again”
- **Check** These are messages or notices that measure over two lines at 360 width.

### D123: Android analysis failure wording

- **Rule source** `package/music-player/design/decisions.md:3655`
- **Rule** “The wording is the old message word for word:
  `Could not analyze <file>.` as the title and `Its file could not be decoded. The app tries again when your
  library changes.` as the text;”
- **Offending sentences** 4
- **s6-6** (approved) `Could not analyze {first}.`
  - **Rewrite** `Cannot measure {first}`
  - **Leaves out** the period and “Could not”
- **s6-7** (approved)
  > Its file could not be decoded.
  > The app tries again when your library changes.
  - **Rewrite** `The file could not be read. The app retries when your library changes.`
  - **Leaves out** “decoded” and “tries again”
- **s6-8** (approved) `Could not analyze {count} files, including {first}.`
  - **Rewrite** `Cannot measure {count} files, including {first}.`
  - **Leaves out** “Could not”
- **s6-9** (approved)
  > They could not be decoded.
  > The app tries again when your library changes.
  - **Rewrite**
    > The files could not be read.
    > The app retries when your library changes.
  - **Leaves out** “decoded” and “tries again”
- **Check** The wording is fixed by D123.
  The plain-word rewrites below need D123 amended first.

### D148: who caused a message decides where it appears

- **Rule source** `package/music-player/design/decisions.md:5182`
- **Rule** “A new message is sorted this way before it is built.”
- **Offending sentences** none
- **Check** No sentence in this inventory changes where a message appears;
  placement is in code.

### D149: no huge layout change without need

- **Rule source** `package/music-player/design/decisions.md:5308`
- **Rule** “Huge unnecessary layout changes are banned.”
- **Offending sentences** none
- **Check** No wording rule follows from this layout rule.

### D150: player without tracks, no sound output, no new text sizes

- **Rule source** `package/music-player/design/decisions.md:5352`
- **Rule** “One button,
  "Open a folder",
  and none in the two states in which the folder opens by itself.”
- **Offending sentences** none
- **Check** No sentence offers a second button in the two self-opening states in this inventory.

### D151: a permission is asked once and a refusal costs nothing else

- **Rule source** `package/music-player/design/decisions.md:5404`
- **Rule** “A refusal takes away what the permission is needed for and nothing else.”
- **Offending sentences** none
- **Check** The permission sentences keep a folder usable without the device library permission.

### D152: the Permissions page says what each permission is for and what goes without it

- **Rule source** `package/music-player/design/decisions.md:5451`
- **Rule** “For each permission a person can give or take it says what it is for,
  what goes without it,
  and whether it is allowed now.”
- **Offending sentences** 2
- **s8-45** (neither) `Allows the app to play your music.`
  - **Rewrite** `Plays your music.`
  - **Leaves out** “Allows the app to”
- **s8-46** (neither) `Allows the app to show notifications.`
  - **Rewrite** `Shows notifications.`
  - **Leaves out** “Allows the app to”
- **Check** Both sentences give only what the permission is for;
  neither says what goes without it.

### D153: the desktop player ships as a Flatpak and works under AppArmor and SELinux

- **Rule source** `package/music-player/design/decisions.md:5473`
- **Rule** “Work on the desktop player from now on takes both into account:
  a new call to the system,
  a new program it starts or a new place it writes to is checked against them before it is built.”
- **Offending sentences** none
- **Check** This is a build rule.
  No sentence here asks for a new system call.

### Blame: name what the person can do, not who is at fault

- **Rule source** `review brief quoting the visual-design-review criteria`
- **Rule** “blame”
- **Offending sentences** 10
- **s1-12** (neither)
  > The device did not return its music library.
  > The app tries again when it comes back to the front,
  > or you can open a folder instead.
  - **Rewrite**
    > The device did not return its library.
    > Try again later or open a folder.
  - **Leaves out** “when it comes back to the front” and “instead”
- **s1-17** (marked as proposed in the code)
  > The app tries again when it comes back to the front,
  > or you can open a folder.
  - **Rewrite** `Try again when you return, or open a folder.`
  - **Leaves out** “The app tries” and “comes back to the front”
- **s2-14** (neither)
  > This computer has no folder chooser for the player to open.
  > Install zenity,
  > or start the player with a folder:
  > music-player /path/to/music
  - **Rewrite**
    > No folder chooser is available.
    > Install zenity or start with a folder:
    > music-player /path/to/music
  - **Leaves out** “for the player to open” and “the player”
- **s5-5** (marked as proposed in the code) `Your system does not let the player read “{name}”.`
  - **Rewrite** `Your system blocks reading “{name}”.`
  - **Leaves out** “does not let the player”
- **s5-15** (approved) `This folder belongs to another account.`
  - **Rewrite** `Another account owns this folder.`
  - **Leaves out** nothing
- **s5-19** (approved) `The app can no longer add files to this folder.`
  - **Rewrite** `This folder cannot take new files now.`
  - **Leaves out** “The app” and “add”
- **s5-23** (approved) `The app can't add files to this folder.`
  - **Rewrite** `This folder cannot take files.`
  - **Leaves out** “The app” and “add”
- **s6-23** (marked as proposed in the code) `Your system does not let the player read {name}.`
  - **Rewrite** `Your system blocks reading {name}.`
  - **Leaves out** “does not let the player”
- **s7-33** (neither) `Could not move {name} to trash.⏎This Android version cannot do it.`
  - **Rewrite** `Could not trash {name}. This Android version cannot do it.`
  - **Leaves out** “move … to”
- **s7-35** (neither)
  > Could not open the folder of {name}.⏎The app has no folder route for this library.
  - **Rewrite**
    > Could not open the folder of {name}.
    > This library has no folder to open.
  - **Leaves out** “The app”,
    “route”
- **Check** These sentences fault the device,
  the system,
  the app,
  or an Android version instead of saying what happens and what the person can do.

### Jargon: use plain words, not internal or technical names

- **Rule source** `review brief quoting the visual-design-review criteria; AGENTS.md DGT`
- **Rule** “User-facing diagnostics name the affected input and calls plainly and explain uncertainty and every valid
  way to fix it,
  with no unexplained implementation terms,
  at any length.”
- **Offending sentences** 26
- **s1-15** (neither)
  > The chosen folder was checked completely and contains no supported audio files.
  > Opening a different folder changes the music source.
  - **Rewrite**
    > This folder has no playable audio.
    > Open another folder to change the source.
  - **Leaves out** “was checked completely”,
    “supported” and “music”
- **s2-14** (neither)
  > This computer has no folder chooser for the player to open.
  > Install zenity,
  > or start the player with a folder:
  > music-player /path/to/music
  - **Rewrite**
    > No folder chooser is available.
    > Install zenity or start with a folder:
    > music-player /path/to/music
  - **Leaves out** “for the player to open” and “the player”
- **s5-7** (approved) `This is a snapshot, so nothing in it can change.`
  - **Rewrite** `This is a snapshot. It cannot change.`
  - **Leaves out** “so nothing in it can”
- **s5-9** (approved) `This is a disk image, so nothing in it can change.`
  - **Rewrite** `This is a disk image. It cannot change.`
  - **Leaves out** “so nothing in it can”
- **s5-11** (approved)
  > Track levels and your place stay in this app,
  > on this computer.
  > If whoever shares it lets you add files,
  > the levels are kept with the music,
  > for everyone who plays from it.
  - **Rewrite**
    > Levels and place stay in this app.
    > If the share allows changes,
    > they are saved with the music.
  - **Leaves out** “on this computer”,
    “whoever”,
    “lets you add files”,
    “kept” and “for everyone who plays from it”
- **s5-12** (approved)
  > Track levels and your place stay in this app,
  > on this phone.
  > If whoever shares it lets you add files,
  > the levels are kept with the music,
  > for everyone who plays from it.
  - **Rewrite**
    > Levels and place stay in this app.
    > If the share allows changes,
    > they are saved with the music.
  - **Leaves out** “on this phone” and the long sharing clause
- **s5-14** (approved)
  > Track levels and your place stay in this app,
  > on this computer.
  > Once it is connected with write access,
  > they are kept with your music.
  - **Rewrite**
    > Levels and place stay in this app.
    > With write access they are saved with your music.
  - **Leaves out** “on this computer”,
    “Once it is connected”,
    “they are kept”
- **s5-18** (approved)
  > Your music keeps playing,
  > and new track levels stay in this app for now.
  > Systems can do this when a drive reports errors,
  > so it is worth checking the drive and your backup.
  - **Rewrite**
    > Music keeps playing;
    > new levels stay in this app for now.
    > The drive may have errors,
    > so check it and your backup.
  - **Leaves out** “Your”,
    “Systems can do this when” and “reports”
- **s5-24** (approved)
  > Track levels and your place stay in this app,
  > on this device.
  > The system's reason:
  > {reason}
  - **Rewrite** `Levels and place stay in this app. Reason: {reason}`
  - **Leaves out** “Track”,
    “on this device”,
    “The system’s”
- **s5-25** (approved) `Playing from Android's media library.`
  - **Rewrite** `Playing from the device library.`
  - **Leaves out** “Android’s media”
- **s5-29** (approved) `This card is write-protected.`
  - **Rewrite** `This card is locked.`
  - **Leaves out** “write-protected”
- **s5-36** (neither) `True peaks here are waiting for your {word}`
  - **Rewrite** `True peaks wait for your {word}`
  - **Leaves out** “here are”
- **s5-37** (neither) `True peaks are waiting for your {word}`
  - **Rewrite** `True peaks wait for your {word}`
  - **Leaves out** “are”
- **s5-39** (neither) `Your {word} isn't answering, so earlier results can't be read yet`
  - **Rewrite** `Your {word} is not answering, so old results cannot be read`
  - **Leaves out** “‘t” and “yet”
- **s5-40** (neither) `Your keystore isn't answering, so earlier results can't be read yet`
  - **Rewrite** `Your keystore is not answering, so old results cannot be read`
  - **Leaves out** “‘t” and “yet”
- **s5-42** (neither)
  > No {word},
  > so the cache is protected only by your music files' sizes and times
  - **Rewrite** `No {word}: levels are protected only by file sizes and times`
  - **Leaves out** “the cache is” and “your music”
- **s5-43** (neither)
  > No Windows sign-in protection,
  > so the cache is protected only by your music files' sizes and times
  - **Rewrite** `No Windows sign-in: levels are protected only by file sizes and times`
  - **Leaves out** “protection”,
    “the cache is” and “your music”
- **s5-44** (neither)
  > No keystore,
  > so the cache is protected only by your music files' sizes and times
  - **Rewrite** `No keystore: levels are protected only by file sizes and times`
  - **Leaves out** “the cache is” and “your music”
- **s6-1** (approved) `Analyzing true peak`
  - **Rewrite** `Measuring peaks`
  - **Leaves out** “true”
- **s6-4** (neither) `True-peak analysis`
  - **Rewrite** `Peak analysis`
  - **Leaves out** “True-”
- **s6-7** (approved)
  > Its file could not be decoded.
  > The app tries again when your library changes.
  - **Rewrite** `The file could not be read. The app retries when your library changes.`
  - **Leaves out** “decoded” and “tries again”
- **s6-9** (approved)
  > They could not be decoded.
  > The app tries again when your library changes.
  - **Rewrite**
    > The files could not be read.
    > The app retries when your library changes.
  - **Leaves out** “decoded” and “tries again”
- **s6-18** (neither)
  > No sound output is available,
  > so nothing will be heard.
  > Start a sound server such as PipeWire,
  > or set up an ALSA sound card,
  > then restart the player.
  - **Rewrite**
    > No sound output,
    > so nothing will be heard.
    > Start PipeWire or set up an ALSA sound card,
    > then restart.
  - **Leaves out** “is available”,
    “such as” and “the player”
- **s6-28** (neither) `Seek to previous item; Seek to next item`
  - **Rewrite** `Previous item; next item`
  - **Leaves out** “Seek to”
- **s7-35** (neither)
  > Could not open the folder of {name}.⏎The app has no folder route for this library.
  - **Rewrite**
    > Could not open the folder of {name}.
    > This library has no folder to open.
  - **Leaves out** “The app”,
    “route”
- **s8-107** (neither)
  > Music Player stopped:
  > its window stopped working,
  > so the program ended.
  > Windows reported:
  > {detail} What you can do:
  > Start Music Player again.
  > {driver_advice} Let Music Player draw its window with the processor instead of the graphics card.
  > Open Command Prompt and type these two lines:
  > set SLINT_BACKEND=software "{executable}" The setting lasts until that Command Prompt window is closed.
  > {log_hint}
  - **Rewrite**
    > Music Player stopped:
    > its window stopped working.
    > Windows reported:
    > {detail} Start it again.
    > [driver advice] Use the processor renderer:
    > run set SLINT_BACKEND=software "{executable}" in Command Prompt.
    > It lasts until that window closes.
    > [log hint]
  - **Leaves out** “so the program ended”,
    repeated steps
- **Check** Terms such as decoded,
  true peak,
  snapshot,
  disk image,
  write access,
  keystore,
  cache,
  PipeWire,
  ALSA,
  and SLINT_BACKEND are internal or technical names unexplained to a person.

### Two thoughts in one sentence

- **Rule source** `review brief quoting the visual-design-review criteria`
- **Rule** “two thoughts in one sentence”
- **Offending sentences** 23
- **s1-5** (marked as proposed in the code)
  > This device's music library needs your permission;
  > a folder needs none.
  - **Rewrite** `This library needs your permission. A folder does not.`
  - **Leaves out** the semicolon and “none”
- **s1-8** (approved)
  > It is open as your library,
  > but access to music on this device was not granted.
  > Allow access,
  > or open a folder instead.
  - **Rewrite**
    > This library is open,
    > but the device did not allow access.
    > Allow access or open a folder.
  - **Leaves out** “as your” and “instead”
- **s1-12** (neither)
  > The device did not return its music library.
  > The app tries again when it comes back to the front,
  > or you can open a folder instead.
  - **Rewrite**
    > The device did not return its library.
    > Try again later or open a folder.
  - **Leaves out** “when it comes back to the front” and “instead”
- **s1-14** (neither)
  > This folder and its subfolders have no audio files the player can play.
  > Open a different folder to try again.
  - **Rewrite** `This folder has no playable audio. Open another folder.`
  - **Leaves out** “and its subfolders”,
    “files” and “to try again”
- **s1-15** (neither)
  > The chosen folder was checked completely and contains no supported audio files.
  > Opening a different folder changes the music source.
  - **Rewrite**
    > This folder has no playable audio.
    > Open another folder to change the source.
  - **Leaves out** “was checked completely”,
    “supported” and “music”
- **s1-17** (marked as proposed in the code)
  > The app tries again when it comes back to the front,
  > or you can open a folder.
  - **Rewrite** `Try again when you return, or open a folder.`
  - **Leaves out** “The app tries” and “comes back to the front”
- **s2-14** (neither)
  > This computer has no folder chooser for the player to open.
  > Install zenity,
  > or start the player with a folder:
  > music-player /path/to/music
  - **Rewrite**
    > No folder chooser is available.
    > Install zenity or start with a folder:
    > music-player /path/to/music
  - **Leaves out** “for the player to open” and “the player”
- **s3-2** (neither)
  > Looking through your music for audio files.
  > A large library takes a little while,
  > and the list appears here when it is done.
  - **Rewrite**
    > Looking for audio files.
    > Large libraries take a while;
    > the list appears when done.
  - **Leaves out** “through your music”,
    “and” and “here”
- **s5-11** (approved)
  > Track levels and your place stay in this app,
  > on this computer.
  > If whoever shares it lets you add files,
  > the levels are kept with the music,
  > for everyone who plays from it.
  - **Rewrite**
    > Levels and place stay in this app.
    > If the share allows changes,
    > they are saved with the music.
  - **Leaves out** “on this computer”,
    “whoever”,
    “lets you add files”,
    “kept” and “for everyone who plays from it”
- **s5-12** (approved)
  > Track levels and your place stay in this app,
  > on this phone.
  > If whoever shares it lets you add files,
  > the levels are kept with the music,
  > for everyone who plays from it.
  - **Rewrite**
    > Levels and place stay in this app.
    > If the share allows changes,
    > they are saved with the music.
  - **Leaves out** “on this phone” and the long sharing clause
- **s5-18** (approved)
  > Your music keeps playing,
  > and new track levels stay in this app for now.
  > Systems can do this when a drive reports errors,
  > so it is worth checking the drive and your backup.
  - **Rewrite**
    > Music keeps playing;
    > new levels stay in this app for now.
    > The drive may have errors,
    > so check it and your backup.
  - **Leaves out** “Your”,
    “Systems can do this when” and “reports”
- **s5-20** (approved)
  > It still uses the track levels that are there.
  > New ones,
  > and your place,
  > stay in this app until it can.
  - **Rewrite**
    > It uses the levels already there.
    > New levels and place stay in this app until it can save them.
  - **Leaves out** “still”,
    “ones”,
    “your”,
    “it”
- **s5-26** (approved)
  > Track levels and your place stay in this app,
  > on this phone.
  > To keep them with your music and use them on your other devices,
  > open your music folder instead.
  - **Rewrite**
    > Levels and place stay in this app.
    > Open your music folder to share them across devices.
  - **Leaves out** “on this phone”,
    “To keep them with your music” and “instead”
- **s5-30** (approved)
  > Track levels and your place stay in this app.
  > To keep them with your music,
  > slide the lock on its side and insert it again.
  - **Rewrite**
    > Levels and place stay in this app.
    > Unlock the card and insert it again to save them with the music.
  - **Leaves out** the detailed lock description
- **s6-7** (approved)
  > Its file could not be decoded.
  > The app tries again when your library changes.
  - **Rewrite** `The file could not be read. The app retries when your library changes.`
  - **Leaves out** “decoded” and “tries again”
- **s6-9** (approved)
  > They could not be decoded.
  > The app tries again when your library changes.
  - **Rewrite**
    > The files could not be read.
    > The app retries when your library changes.
  - **Leaves out** “decoded” and “tries again”
- **s8-48** (neither)
  > The license notices could not be read from this app.
  > Every release also lists them in a file next to the app.
  - **Rewrite**
    > Could not read the licenses here.
    > Every release has them in a file beside the app.
  - **Leaves out** “notices”,
    “from this app”,
    “also lists”
- **s8-72** (neither)
  > The length of the track,
  > shown here as minutes and seconds.
  > In a template it is a number of seconds,
  > and tf formats it,
  > as in tf(mi(len)).
  - **Rewrite**
    > The length in minutes and seconds.
    > In a template it is seconds;
    > tf formats it,
    > as in tf(mi(len)).
  - **Leaves out** “of the track,
    shown here as”,
    “a number of”,
    “formats”
- **s8-83** (neither)
  > Format:
  > h,
  > m and s for hours,
  > minutes and seconds;
  > a doubled letter pads with a zero;
  > text between apostrophes is kept,
  > and any other letter is a mistake.
  > Without it,
  > m:ss.
  - **Rewrite**
    > Format:
    > h,
    > m,
    > s;
    > double letters pad with zero;
    > quoted text is kept;
    > other letters are errors.
    > Default:
    > m:ss.
  - **Leaves out** “hours,
    minutes and seconds”,
    “a”,
    “between apostrophes”,
    “any”,
    “a mistake”,
    “Without it”
- **s8-90** (neither)
  > {subject} does not know the format letter {letter}.
  > Use h,
  > m or s,
  > and put any other words between apostrophes.
  - **Rewrite**
    > {subject} does not know format letter {letter}.
    > Use h,
    > m or s;
    > quote other words.
  - **Leaves out** “the”,
    “and put”,
    “apostrophes”
- **s8-95** (neither)
  > A value is missing before {next} in a formula.
  > Put a field such as mi(title),
  > or some text,
  > there.
  - **Rewrite**
    > A value is missing before {next}.
    > Put a field such as mi(title),
    > or text,
    > there.
  - **Leaves out** “in a formula” and “some”
- **s8-107** (neither)
  > Music Player stopped:
  > its window stopped working,
  > so the program ended.
  > Windows reported:
  > {detail} What you can do:
  > Start Music Player again.
  > {driver_advice} Let Music Player draw its window with the processor instead of the graphics card.
  > Open Command Prompt and type these two lines:
  > set SLINT_BACKEND=software "{executable}" The setting lasts until that Command Prompt window is closed.
  > {log_hint}
  - **Rewrite**
    > Music Player stopped:
    > its window stopped working.
    > Windows reported:
    > {detail} Start it again.
    > [driver advice] Use the processor renderer:
    > run set SLINT_BACKEND=software "{executable}" in Command Prompt.
    > It lasts until that window closes.
    > [log hint]
  - **Leaves out** “so the program ended”,
    repeated steps
- **s8-108** (neither)
  > Music Player stopped because of an internal error.
  > This is a defect in Music Player,
  > not a problem with your computer or your music files.
  > Details:
  > {detail} What you can do:
  > Start Music Player again.
  > If the error comes back,
  > keep this text and the log lines that lead up to it when you report the problem.
  > {log_hint}
  - **Rewrite**
    > Music Player stopped after an internal error,
    > not a problem with your computer or files.
    > Details:
    > {detail} Start it again.
    > If it returns,
    > keep this text and nearby log lines when reporting it.
    > [log hint]
  - **Leaves out** “This is a defect in”,
    “because of”,
    “What you can do”
- **Check** Each joins two separate statements,
  usually with a semicolon,
  “and”,
  “but”,
  or a second sentence.

### Tells what the app did instead of what the person can do

- **Rule source** `review brief quoting the visual-design-review criteria`
- **Rule** “a sentence that tells what the app did instead of what the person can do”
- **Offending sentences** 13
- **s1-10** (neither)
  > The device music library was checked completely.
  > You can open a folder that is not listed there.
  - **Rewrite** `The device library is empty. You can open another folder.`
  - **Leaves out** “was checked completely” and “not listed there”
- **s1-12** (neither)
  > The device did not return its music library.
  > The app tries again when it comes back to the front,
  > or you can open a folder instead.
  - **Rewrite**
    > The device did not return its library.
    > Try again later or open a folder.
  - **Leaves out** “when it comes back to the front” and “instead”
- **s1-15** (neither)
  > The chosen folder was checked completely and contains no supported audio files.
  > Opening a different folder changes the music source.
  - **Rewrite**
    > This folder has no playable audio.
    > Open another folder to change the source.
  - **Leaves out** “was checked completely”,
    “supported” and “music”
- **s1-17** (marked as proposed in the code)
  > The app tries again when it comes back to the front,
  > or you can open a folder.
  - **Rewrite** `Try again when you return, or open a folder.`
  - **Leaves out** “The app tries” and “comes back to the front”
- **s5-19** (approved) `The app can no longer add files to this folder.`
  - **Rewrite** `This folder cannot take new files now.`
  - **Leaves out** “The app” and “add”
- **s5-23** (approved) `The app can't add files to this folder.`
  - **Rewrite** `This folder cannot take files.`
  - **Leaves out** “The app” and “add”
- **s5-24** (approved)
  > Track levels and your place stay in this app,
  > on this device.
  > The system's reason:
  > {reason}
  - **Rewrite** `Levels and place stay in this app. Reason: {reason}`
  - **Leaves out** “Track”,
    “on this device”,
    “The system’s”
- **s6-7** (approved)
  > Its file could not be decoded.
  > The app tries again when your library changes.
  - **Rewrite** `The file could not be read. The app retries when your library changes.`
  - **Leaves out** “decoded” and “tries again”
- **s6-9** (approved)
  > They could not be decoded.
  > The app tries again when your library changes.
  - **Rewrite**
    > The files could not be read.
    > The app retries when your library changes.
  - **Leaves out** “decoded” and “tries again”
- **s6-18** (neither)
  > No sound output is available,
  > so nothing will be heard.
  > Start a sound server such as PipeWire,
  > or set up an ALSA sound card,
  > then restart the player.
  - **Rewrite**
    > No sound output,
    > so nothing will be heard.
    > Start PipeWire or set up an ALSA sound card,
    > then restart.
  - **Leaves out** “is available”,
    “such as” and “the player”
- **s7-33** (neither) `Could not move {name} to trash.⏎This Android version cannot do it.`
  - **Rewrite** `Could not trash {name}. This Android version cannot do it.`
  - **Leaves out** “move … to”
- **s7-35** (neither)
  > Could not open the folder of {name}.⏎The app has no folder route for this library.
  - **Rewrite**
    > Could not open the folder of {name}.
    > This library has no folder to open.
  - **Leaves out** “The app”,
    “route”
- **s8-48** (neither)
  > The license notices could not be read from this app.
  > Every release also lists them in a file next to the app.
  - **Rewrite**
    > Could not read the licenses here.
    > Every release has them in a file beside the app.
  - **Leaves out** “notices”,
    “from this app”,
    “also lists”
- **Check** These describe the app’s internal action or failure without naming an action available to the person.

## Longer than two lines at 360 width

Measured with Noto Sans 14 px in a 360 px wide window with 24 px side padding (312 px of text width),
wrapping at word boundaries and substituting typical placeholder values.
Entries over two lines:

- Count 27.

- **s1-8** (3 lines approved)
  > It is open as your library,
  > but access to music on this device was not granted.
  > Allow access,
  > or open a folder instead.
- **s1-10** (3 lines neither)
  > The device music library was checked completely.
  > You can open a folder that is not listed there.
- **s1-12** (3 lines neither)
  > The device did not return its music library.
  > The app tries again when it comes back to the front,
  > or you can open a folder instead.
- **s1-14** (3 lines neither)
  > This folder and its subfolders have no audio files the player can play.
  > Open a different folder to try again.
- **s1-15** (3 lines neither)
  > The chosen folder was checked completely and contains no supported audio files.
  > Opening a different folder changes the music source.
- **s2-14** (3 lines neither)
  > This computer has no folder chooser for the player to open.
  > Install zenity,
  > or start the player with a folder:
  > music-player /path/to/music
- **s3-2** (3 lines neither)
  > Looking through your music for audio files.
  > A large library takes a little while,
  > and the list appears here when it is done.
- **s5-11** (4 lines approved)
  > Track levels and your place stay in this app,
  > on this computer.
  > If whoever shares it lets you add files,
  > the levels are kept with the music,
  > for everyone who plays from it.
- **s5-12** (4 lines approved)
  > Track levels and your place stay in this app,
  > on this phone.
  > If whoever shares it lets you add files,
  > the levels are kept with the music,
  > for everyone who plays from it.
- **s5-14** (3 lines approved)
  > Track levels and your place stay in this app,
  > on this computer.
  > Once it is connected with write access,
  > they are kept with your music.
- **s5-18** (4 lines approved)
  > Your music keeps playing,
  > and new track levels stay in this app for now.
  > Systems can do this when a drive reports errors,
  > so it is worth checking the drive and your backup.
- **s5-20** (3 lines approved)
  > It still uses the track levels that are there.
  > New ones,
  > and your place,
  > stay in this app until it can.
- **s5-24** (3 lines approved)
  > Track levels and your place stay in this app,
  > on this device.
  > The system's reason:
  > {reason}
- **s5-26** (4 lines approved)
  > Track levels and your place stay in this app,
  > on this phone.
  > To keep them with your music and use them on your other devices,
  > open your music folder instead.
- **s5-30** (3 lines approved)
  > Track levels and your place stay in this app.
  > To keep them with your music,
  > slide the lock on its side and insert it again.
- **s5-43** (3 lines neither)
  > No Windows sign-in protection,
  > so the cache is protected only by your music files' sizes and times
- **s6-18** (4 lines neither)
  > No sound output is available,
  > so nothing will be heard.
  > Start a sound server such as PipeWire,
  > or set up an ALSA sound card,
  > then restart the player.
- **s7-31** (3 lines neither)
  > Could not put {name} back.
  > / Its copy stays in app storage until the app restarts.
- **s7-34** (3 lines neither) `Could not open the folder of {name}. / No file manager opened it.`
- **s7-35** (3 lines neither)
  > Could not open the folder of {name}.
  > / The app has no folder route for this library.
- **s7-38** (3 lines neither)
  > Could not play {name}.
  > / The music library did not answer in time.
  > Try again in a moment.
- **s7-39** (3 lines neither)
  > Could not play {name}.
  > / The sound output could not be opened.
  > Press Play to try again.
- **s8-48** (3 lines neither)
  > The license notices could not be read from this app.
  > Every release also lists them in a file next to the app.
- **s8-72** (3 lines neither)
  > The length of the track,
  > shown here as minutes and seconds.
  > In a template it is a number of seconds,
  > and tf formats it,
  > as in tf(mi(len)).
- **s8-83** (4 lines neither)
  > Format:
  > h,
  > m and s for hours,
  > minutes and seconds;
  > a doubled letter pads with a zero;
  > text between apostrophes is kept,
  > and any other letter is a mistake.
  > Without it,
  > m:ss.
- **s8-84** (3 lines neither)
  > Format:
  > h,
  > m and s for hours,
  > minutes and seconds;
  > a doubled letter pads with a zero;
  > text between apostrophes is kept.
  > Without it,
  > m:ss.
- **s8-90** (3 lines neither)
  > {subject} does not know the format letter {letter}.
  > Use h,
  > m or s,
  > and put any other words between apostrophes.

## Suggested rewrites for non-approved and rule-breaking sentences

Single words,
button labels,
field names and screen-reader names are not sentences and need no rewrite.
Every non-approved sentence and every rule-breaking approved sentence is listed here.
Each rewrite is shorter in letters and says what it leaves out.

- **s1-1** (neither) `No folder open`
  - **Leaves out** the word “is”
- **s1-2** (neither)
  > Open a folder.
  > The player lists the audio files in it and its subfolders.
  - **Leaves out** “to start” and “in”
- **s1-5** (marked as proposed in the code) `This library needs your permission. A folder does not.`
  - **Leaves out** the semicolon and “none”
- **s1-9** (neither) `No audio in the device library`
  - **Leaves out** “found”,
    “music”,
    “this device’s”
- **s1-10** (neither) `The device library is empty. You can open another folder.`
  - **Leaves out** “was checked completely” and “not listed there”
- **s1-11** (neither) `The device library could not be read`
  - **Leaves out** “music” and “‘t”
- **s1-12** (neither)
  > The device did not return its library.
  > Try again later or open a folder.
  - **Leaves out** “when it comes back to the front” and “instead”
- **s1-13** (neither) `No audio in {name}`
  - **Leaves out** “found”
- **s1-14** (neither) `This folder has no playable audio. Open another folder.`
  - **Leaves out** “and its subfolders”,
    “files” and “to try again”
- **s1-15** (neither)
  > This folder has no playable audio.
  > Open another folder to change the source.
  - **Leaves out** “was checked completely”,
    “supported” and “music”
- **s1-16** (marked as proposed in the code) `Could not read “{name}”`
  - **Leaves out** “The folder” and “‘t”
- **s1-17** (marked as proposed in the code) `Try again when you return, or open a folder.`
  - **Leaves out** “The app tries” and “comes back to the front”
- **s1-20** (neither) `Open folder ({shortcut})`
  - **Leaves out** “a”
- **s2-14** (neither)
  > No folder chooser is available.
  > Install zenity or start with a folder:
  > music-player /path/to/music
  - **Leaves out** “for the player to open” and “the player”
- **s2-15** (neither) `Install zenity or start with a folder: music-player /path/to/music`
  - **Leaves out** “the player” and “,
    or”
- **s2-16** (neither) `No folder was chosen.`
  - **Leaves out** “The folder chooser closed”
- **s2-17** (neither) `Said: {said}.`
  - **Leaves out** nothing
- **s2-18** (neither) `{program} exited with code {code}`
  - **Leaves out** “status”
- **s2-19** (neither) `{program} ended early`
  - **Leaves out** “was ended before it exited”
- **s2-20** (neither) `Could not start {program}: {error}`
  - **Leaves out** nothing
- **s3-2** (neither)
  > Looking for audio files.
  > Large libraries take a while;
  > the list appears when done.
  - **Leaves out** “through your music”,
    “and” and “here”
- **s3-11** (neither) `This library cannot be searched now.`
  - **Leaves out** “current” and “right”
- **s3-12** (neither) `Still reading your library`
  - **Leaves out** “looking through”
- **s3-13** (neither) `More results appear as music is found.`
  - **Leaves out** “here”
- **s3-14** (neither) `No music in your library.`
  - **Leaves out** “found” and “audio”
- **s3-23** (neither) `Play or pause`
  - **Leaves out** “track”
- **s4-8** (neither) `Show track folder`
  - **Leaves out** “of playing”
- **s4-10** (neither) `Show track folder ({shortcut})`
  - **Leaves out** “the”,
    “of the playing”
- **s4-11** (neither) `Show playing track ({shortcut})`
  - **Leaves out** “the”
- **s4-16** (neither) `Position ({seek-back} back, {seek-forward} forward)`
  - **Leaves out** “Track”
- **s5-1** (neither) `“{name}” is not here now.`
  - **Leaves out** “The folder”,
    “there” and “right”
- **s5-2** (neither) `It opens when its drive returns.`
  - **Leaves out** “by itself” and “is back”
- **s5-3** (neither) `“{name}” is not answering yet.`
  - **Leaves out** “The folder”
- **s5-4** (neither) `It opens when its drive answers.`
  - **Leaves out** “by itself”
- **s5-5** (marked as proposed in the code) `Your system blocks reading “{name}”.`
  - **Leaves out** “does not let the player”
- **s5-6** (marked as proposed in the code) `It opens when the player may read it.`
  - **Leaves out** “by itself” and “once”
- **s5-34** (neither) `This track left the library.`
  - **Leaves out** “is no longer in”
- **s5-35** (neither) `No folder was chosen.`
  - **Leaves out** “The folder chooser closed”
- **s5-36** (neither) `True peaks wait for your {word}`
  - **Leaves out** “here are”
- **s5-37** (neither) `True peaks wait for your {word}`
  - **Leaves out** “are”
- **s5-39** (neither) `Your {word} is not answering, so old results cannot be read`
  - **Leaves out** “‘t” and “yet”
- **s5-40** (neither) `Your keystore is not answering, so old results cannot be read`
  - **Leaves out** “‘t” and “yet”
- **s5-41** (neither) `The last track could not reopen`
  - **Leaves out** “be”
- **s5-42** (neither) `No {word}: levels are protected only by file sizes and times`
  - **Leaves out** “the cache is” and “your music”
- **s5-43** (neither) `No Windows sign-in: levels are protected only by file sizes and times`
  - **Leaves out** “protection”,
    “the cache is” and “your music”
- **s5-44** (neither) `No keystore: levels are protected only by file sizes and times`
  - **Leaves out** “the cache is” and “your music”
- **s6-17** (neither) `The music library did not answer. Try again shortly.`
  - **Leaves out** “in time” and “in a moment”
- **s6-18** (neither)
  > No sound output,
  > so nothing will be heard.
  > Start PipeWire or set up an ALSA sound card,
  > then restart.
  - **Leaves out** “is available”,
    “such as” and “the player”
- **s6-19** (neither) `Could not open the sound output. Press Play to retry.`
  - **Leaves out** “The” and “try again”
- **s6-21** (neither) `{name} left the folder, so playback stopped.`
  - **Leaves out** nothing
- **s6-22** (neither) `{name} left the folder.`
  - **Leaves out** nothing
- **s6-23** (marked as proposed in the code) `Your system blocks reading {name}.`
  - **Leaves out** “does not let the player”
- **s6-28** (neither) `Previous item; next item`
  - **Leaves out** “Seek to”
- **s7-21** (neither) `Copied {name}`
  - **Leaves out** “to the clipboard”
- **s7-22** (neither) `Opened {name} in the file manager`
  - **Leaves out** “the folder of” and “your”
- **s7-23** (neither) `Moved {name} to trash`
  - **Leaves out** “the”
- **s7-24** (neither) `Trashed {name}`
  - **Leaves out** nothing
- **s7-26** (neither) `That folder cannot stay open. Choose it again or pick another.`
  - **Leaves out** “‘t be kept”,
    “folder”
- **s7-27** (neither) `Could not copy {name}. Nothing was trashed.`
  - **Leaves out** “moved to”
- **s7-28** (neither) `Could not trash {name}. The file was not changed.`
  - **Leaves out** “move … to trash”
- **s7-29** (neither) `Could not trash {name}. Choose the folder again to allow changes.`
  - **Leaves out** “move … to trash”
- **s7-30** (neither) `Could not trash {name}. Its folder could not be read, so it was kept.`
  - **Leaves out** “move … to”
- **s7-31** (neither) `Could not restore {name}. Its copy stays in app storage until restart.`
  - **Leaves out** “put back” and “the app”
- **s7-32** (neither) `Could not restore {name}. It is still in the trash.`
  - **Leaves out** “Android”
- **s7-33** (neither) `Could not trash {name}. This Android version cannot do it.`
  - **Leaves out** “move … to”
- **s7-34** (neither) `Could not open the folder of {name}. No file manager did.`
  - **Leaves out** nothing
- **s7-35** (neither)
  > Could not open the folder of {name}.
  > This library has no folder to open.
  - **Leaves out** “The app”,
    “route”
- **s7-36** (neither) `Could not copy the name of {name}.`
  - **Leaves out** “file”
- **s7-37** (neither) `Could not play {name}. Its file would not open.`
  - **Leaves out** nothing
- **s7-38** (neither) `Could not play {name}. The library did not answer. Try again shortly.`
  - **Leaves out** “in time” and “in a moment”
- **s7-39** (neither)
  > Could not play {name}.
  > Could not open the sound output.
  > Press Play to retry.
  - **Leaves out** “The”,
    “try again”
- **s7-40** (neither) `{name} has no folder`
  - **Leaves out** “to open”
- **s7-41** (neither) `Could not start the file manager: {detail}`
  - **Leaves out** “The”
- **s7-42** (neither) `Could not copy to the clipboard: {detail}`
  - **Leaves out** “The” and “be written”
- **s7-43** (neither) `Could not trash the file: {detail}`
  - **Leaves out** “The”,
    “be moved to the trash”
- **s7-44** (neither) `Could not restore {name}: the trash could not be read.`
  - **Leaves out** “put back”
- **s7-45** (neither) `{name} left the trash, so it could not be restored.`
  - **Leaves out** “is not … any more”,
    “put back”
- **s7-46** (neither) `Could not restore {name} from the trash.`
  - **Leaves out** “put back”
- **s8-17** (neither) `Opposite of system`
  - **Leaves out** “theme”
- **s8-21** (neither) `{label} {n} px, {label} {n} px, {label} {n} px, {label} {n} px`
  - **Leaves out** spelled “pixels”
- **s8-27** (neither) `What the player can read`
  - **Leaves out** “may”
- **s8-45** (neither) `Plays your music.`
  - **Leaves out** “Allows the app to”
- **s8-46** (neither) `Shows notifications.`
  - **Leaves out** “Allows the app to”
- **s8-48** (neither)
  > Could not read the licenses here.
  > Every release has them in a file beside the app.
  - **Leaves out** “notices”,
    “from this app”,
    “also lists”
- **s8-51** (neither) `Preview of the last good template`
  - **Leaves out** nothing
- **s8-52** (neither) `No tracks yet. These are sample values.`
  - **Leaves out** “Your library has”
- **s8-53** (neither) `Durations and peaks are not read yet. These are samples.`
  - **Leaves out** “Track” and “values”
- **s8-54** (neither) `From the library.`
  - **Leaves out** nothing
- **s8-55** (neither) `Rows keep the last good template.`
  - **Leaves out** nothing
- **s8-56** (neither) `Rows keep the last valid template, which has no second line.`
  - **Leaves out** “shows”
- **s8-58** (neither) `None`
  - **Leaves out** “for this track”
- **s8-61** (neither) `The row title.`
  - **Leaves out** “The name … shows as its”
- **s8-63** (neither) `The name without its extension.`
  - **Leaves out** “The file”
- **s8-65** (neither) `The extension.`
  - **Leaves out** “file”
- **s8-67** (neither) `The file’s folder.`
  - **Leaves out** “that holds”
- **s8-69** (neither) `Path from the library root.`
  - **Leaves out** nothing
- **s8-71** (neither) `Duration in seconds; tf formats it.`
  - **Leaves out** “The”
- **s8-72** (neither)
  > The length in minutes and seconds.
  > In a template it is seconds;
  > tf formats it,
  > as in tf(mi(len)).
  - **Leaves out** “of the track,
    shown here as”,
    “a number of”,
    “formats”
- **s8-73** (neither)
  > True peak with its unit,
  > such as −1.2 dBTP,
  > or nothing before analysis.
  - **Leaves out** “The”,
    “the file is”
- **s8-75** (neither) `Where the track is in its folder, from 1.`
  - **Leaves out** “counting”
- **s8-77** (neither) `How many tracks it holds.`
  - **Leaves out** nothing
- **s8-79** (neither) `Field: title, file, ext, folder, path, len, or peak.`
  - **Leaves out** “one of”
- **s8-80** (neither) `Field: title, file, ext, folder, path, len, or peak.`
  - **Leaves out** “one of”
- **s8-82** (neither) `Seconds, such as mi(len).`
  - **Leaves out** “a duration”
- **s8-83** (neither)
  > Format:
  > h,
  > m,
  > s;
  > double letters pad with zero;
  > quoted text is kept;
  > other letters are errors.
  > Default:
  > m:ss.
  - **Leaves out** “hours,
    minutes and seconds”,
    “a”,
    “between apostrophes”,
    “any”,
    “a mistake”,
    “Without it”
- **s8-84** (neither)
  > Format:
  > h,
  > m,
  > s;
  > double letters pad with zero;
  > quoted text is kept.
  > Default:
  > m:ss.
  - **Leaves out** “hours,
    minutes and seconds”,
    “a”,
    “between apostrophes”,
    “Without it”
- **s8-86** (neither) `Mode: low, up or cap changes case; cut keeps the first characters.`
  - **Leaves out** “to”,
    “to”
- **s8-87** (neither) `Text to convert.`
  - **Leaves out** “The”,
    “the”
- **s8-88** (neither) `How many characters cut keeps.`
  - **Leaves out** “Length:”
- **s8-89** (neither) `{subject} has no field {field}. Pick a name from Fields.`
  - **Leaves out** “called” and “the … list”
- **s8-90** (neither)
  > {subject} does not know format letter {letter}.
  > Use h,
  > m or s;
  > quote other words.
  - **Leaves out** “the”,
    “and put”,
    “apostrophes”
- **s8-91** (neither) `{subject} has no mode {mode}. Use low, up, cap or cut.`
  - **Leaves out** “called”
- **s8-92** (neither) `{subject} needs seconds, not {given}. Use mi(len) for duration.`
  - **Leaves out** “a number of”,
    “the”
- **s8-93** (neither) `{subject} uses {shape}.`
  - **Leaves out** nothing
- **s8-94** (neither)
  > Unexpected {token} in a formula.
  > Join with + or use one $ pair per value.
  - **Leaves out** “values”,
    “put each one in its own”
- **s8-95** (neither)
  > A value is missing before {next}.
  > Put a field such as mi(title),
  > or text,
  > there.
  - **Leaves out** “in a formula” and “some”
- **s8-96** (neither) `The $ at character {number} is not closed. Add a closing $.`
  - **Leaves out** “has no”,
    “where the formula ends”
- **s8-97** (neither) `Not a function: {subject}. Use mi, tf or tc.`
  - **Leaves out** nothing
- **s8-98** (neither) `{subject} is missing ). Add it after the last value.`
  - **Leaves out** “its closing bracket”
- **s8-99** (neither) `{subject} has too many nested calls. Remove some.`
  - **Leaves out** “sits inside”,
    “of the calls”
- **s8-100** (neither)
  > A formula is missing a value.
  > Put a field such as mi(title),
  > or text,
  > in it.
  - **Leaves out** “some”
- **s8-101** (neither) `A quotation mark is not closed. Add the closing mark.`
  - **Leaves out** “quotation”
- **s8-102** (neither) `tc needs a cut length, as in tc(cut, text, 10).`
  - **Leaves out** “to cut to”
- **s8-103** (neither) `Music Player did not start`
  - **Leaves out** nothing
- **s8-105** (neither)
  > Music Player could not start:
  > it could not reach the Windows desktop.
  > Windows reported:
  > {detail} Start it again from the Start menu,
  > File Explorer or a shortcut while signed in.
  > A service or signed-out task has no desktop.
  > Restart Windows and try again.
  > [log hint]
  - **Leaves out** “open its connection”,
    “so it cannot show a window”,
    long service wording
- **s8-106** (neither)
  > Music Player could not start:
  > creating its window failed with the graphics card and the processor.
  > Windows reported:
  > {detail} Start it again.
  > [driver advice] Restart Windows and try again.
  > [log hint]
  - **Leaves out** “It tries to draw the window … second”
- **s8-107** (neither)
  > Music Player stopped:
  > its window stopped working.
  > Windows reported:
  > {detail} Start it again.
  > [driver advice] Use the processor renderer:
  > run set SLINT_BACKEND=software "{executable}" in Command Prompt.
  > It lasts until that window closes.
  > [log hint]
  - **Leaves out** “so the program ended”,
    repeated steps
- **s8-108** (neither)
  > Music Player stopped after an internal error,
  > not a problem with your computer or files.
  > Details:
  > {detail} Start it again.
  > If it returns,
  > keep this text and nearby log lines when reporting it.
  > [log hint]
  - **Leaves out** “This is a defect in”,
    “because of”,
    “What you can do”
- **s8-109** (neither)
  > For log lines,
  > start Music Player from Command Prompt by typing its quoted path:
  > "{executable}"
  - **Leaves out** “To see this message with”,
    “The log lines then appear in the Command Prompt window”
- **s8-110** (neither)
  > Install the newest graphics driver through Windows Update or the graphics card maker’s website.
  - **Leaves out** “from the website of the company that made your … computer”
- **s1-8** (approved)
  > This library is open,
  > but the device did not allow access.
  > Allow access or open a folder.
  - **Leaves out** “as your” and “instead”
- **s5-7** (approved) `This is a snapshot. It cannot change.`
  - **Leaves out** “so nothing in it can”
- **s5-9** (approved) `This is a disk image. It cannot change.`
  - **Leaves out** “so nothing in it can”
- **s5-11** (approved)
  > Levels and place stay in this app.
  > If the share allows changes,
  > they are saved with the music.
  - **Leaves out** “on this computer”,
    “whoever”,
    “lets you add files”,
    “kept” and “for everyone who plays from it”
- **s5-12** (approved)
  > Levels and place stay in this app.
  > If the share allows changes,
  > they are saved with the music.
  - **Leaves out** “on this phone” and the long sharing clause
- **s5-14** (approved)
  > Levels and place stay in this app.
  > With write access they are saved with your music.
  - **Leaves out** “on this computer”,
    “Once it is connected”,
    “they are kept”
- **s5-15** (approved) `Another account owns this folder.`
  - **Leaves out** nothing
- **s5-18** (approved)
  > Music keeps playing;
  > new levels stay in this app for now.
  > The drive may have errors,
  > so check it and your backup.
  - **Leaves out** “Your”,
    “Systems can do this when” and “reports”
- **s5-19** (approved) `This folder cannot take new files now.`
  - **Leaves out** “The app” and “add”
- **s5-20** (approved)
  > It uses the levels already there.
  > New levels and place stay in this app until it can save them.
  - **Leaves out** “still”,
    “ones”,
    “your”,
    “it”
- **s5-23** (approved) `This folder cannot take files.`
  - **Leaves out** “The app” and “add”
- **s5-24** (approved) `Levels and place stay in this app. Reason: {reason}`
  - **Leaves out** “Track”,
    “on this device”,
    “The system’s”
- **s5-25** (approved) `Playing from the device library.`
  - **Leaves out** “Android’s media”
- **s5-26** (approved)
  > Levels and place stay in this app.
  > Open your music folder to share them across devices.
  - **Leaves out** “on this phone”,
    “To keep them with your music” and “instead”
- **s5-29** (approved) `This card is locked.`
  - **Leaves out** “write-protected”
- **s5-30** (approved)
  > Levels and place stay in this app.
  > Unlock the card and insert it again to save them with the music.
  - **Leaves out** the detailed lock description
- **s6-1** (approved) `Measuring peaks`
  - **Leaves out** “true”
- **s6-6** (approved) `Cannot measure {first}`
  - **Leaves out** the period and “Could not”
- **s6-7** (approved) `The file could not be read. The app retries when your library changes.`
  - **Leaves out** “decoded” and “tries again”
- **s6-8** (approved) `Cannot measure {count} files, including {first}.`
  - **Leaves out** “Could not”
- **s6-9** (approved)
  > The files could not be read.
  > The app retries when your library changes.
  - **Leaves out** “decoded” and “tries again”

## Coverage

- Desktop sources searched:
  `package/music-player/desktop-app/src` and `ui`,
  for string literals,
  `text:`,
  `accessible-label`,
  `tip`,
  `title`,
  notification and channel names.
- Android sources searched:
  `package/music-player/android-app/app/src/main` and `build.gradle.kts`,
  for string constants,
  Compose `text =`,
  `contentDescription`,
  notification channels,
  actions,
  media3 resources and resource strings.
- Decisions read:
  D7,
  D8,
  D26,
  D27,
  D28,
  D29,
  D69,
  D70,
  D71,
  D77,
  D82,
  D83,
  D84,
  D95,
  D99,
  D101,
  D107,
  D122,
  D123,
  D129,
  D131,
  D132,
  D139,
  D144,
  D146,
  D147,
  D148 to D153.
- Unrelated repository docs were not used as a source of words;
  the code is the source.
