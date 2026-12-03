# Music Player

Music Player plays a library that is already sorted into folders.
It reads the directory tree and the filenames as the library,
so a collection that is already ordered stays navigable without tags,
albums,
artwork,
a server,
or an import step.

Search answers from the folder and track names,
every track's true peak is measured before it plays,
and both apps follow the operating system's light or dark setting and its accent colour.

Status:
under active development.
Pre-release builds are attached to the GitHub releases,
and the source is here to build.
[Download a pre-release](#install) or [build from source](#build-from-source).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="asset/readme/desktop-library-two-pane-dark.avif">
  <img src="asset/readme/desktop-library-two-pane-light.avif" width="620" alt="The two-pane desktop window with a track playing">
</picture>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="asset/readme/android-library-fold-cover-dark.avif">
  <img src="asset/readme/android-library-fold-cover-light.avif" width="360" alt="The cover display of a folded phone with a track playing">
</picture>

## Highlights

- The folder tree and the filenames are the library,
  so an existing collection needs no tags,
  no artwork and no import step.
- [Search](#search) ranks folders and tracks in one list,
  and answers while a scan is still adding tracks.
- Every track's true peak is measured automatically,
  and [playback](#playback) only ever attenuates,
  to a ceiling of `-1 dBTP`.
- Both apps take the system's light or dark setting and its accent colour,
  and derive every other colour from the accent.
- Nearly every action has a [keyboard shortcut](#track-menu-and-keyboard),
  and the desktop draws the key on each control it triggers.
- One behaviour on two platforms:
  a [desktop application](#the-desktop-app) for Linux,
  macOS and Windows,
  and an Android app whose panes follow the window from a phone to an open foldable.

## Gallery

Every image is a screenshot of the current build,
driven on Linux in the repository's nested Wayland compositor and on an Android emulator,
from a generated library of invented names:
artist folders across the alphabet,
Japanese,
Chinese and Korean names,
a one-character name,
a very long name,
and loose tracks at the root.
The audio is generated too,
and every capture holds the application's own area,
with no system bars,
no notifications and no path of anyone's own.

Each view appears in light and in dark.
The narrow windows and the phones put the two schemes side by side near their own size,
and every other view stacks them at the width of GitHub's README column,
where each image keeps three pixels for every CSS pixel it is shown at.
The capture method,
every image's pixel size and the AVIF settings of each file are in
[`readme-gallery/README.md`](readme-gallery/README.md) and the capture list it writes,
[`readme-gallery/doc/captures.md`](readme-gallery/doc/captures.md).

### The desktop app

Wide windows show the folder list and the transport deck on one side,
and the selected folder's tracks on the other.
Each pane scrolls on its own,
and the folder list carries a rail that jumps by letter.

#### The library window

The playing track carries bold text,
a soft fill and a bar on its leading edge,
so it does not rely on colour alone.
Every row shows its title,
its length and its true peak,
and a folder's subfolders appear as headings with their track counts.
The line under the deck's title comes from the Playing track template,
and the mode control sits under the seek bar.

![The two-pane window in light appearance, with a track playing](https://monochromatic-lfs.aquaticat.workers.dev/052958c5b028456405d460589dde8976bbad3e92405fc982c86f15cf5b633fb3/package/music-player/asset/readme/desktop-library-two-pane-light.avif)

![The two-pane window in dark appearance, with a track playing](https://monochromatic-lfs.aquaticat.workers.dev/16c8b32e667b450fe92b0ae7f47bc5b60553613c1aa375bc028d5137eead184e/package/music-player/asset/readme/desktop-library-two-pane-dark.avif)

#### The track menu

The menu was opened on the playing row with the `Menu` key.
It holds Play,
Start shuffle from here,
File details,
Show in file manager,
Copy filename and Move to trash,
each with an underlined access letter,
and the rows that have a shortcut show it.

![The track menu opened with the keyboard in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/eb16168168961fa1fff7d18e934d7afc936866883af3d92938554d0a4466bfc1/package/music-player/asset/readme/desktop-menu-two-pane-light.avif)

![The track menu opened with the keyboard in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/5b33fe3ab2569601d36bf7c32facd4c3fd2b86a08a0d3a770786f0ef2591b0be/package/music-player/asset/readme/desktop-menu-two-pane-dark.avif)

#### Key hint badges

Holding `Ctrl` for 300 ms badges every control that a `Ctrl` chord triggers:
`F` on Search,
`G` on the playing track's title,
`M` on the mode control,
and `Left` and `Right` on previous and next.
The ring on the playing row shows keyboard focus.

![The key hint badges while Ctrl is held, in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/3f7edfedf7c7ef08121c5fcc4dd1a648a1b1f09864aaae508c9e71d000cdddd5/package/music-player/asset/readme/desktop-hints-two-pane-light.avif)

![The key hint badges while Ctrl is held, in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/704ec4aac63f0f6e5b1bb403a39f07f3fee817553723d0aba2d07b9622fe7746/package/music-player/asset/readme/desktop-hints-two-pane-dark.avif)

#### Search over the track list

Search replaces the track pane with its own page:
one header that holds Back,
the query and Clear,
then folders and tracks in one ranked list.
The query `lan` finds a loose track,
two folders and three tracks,
each result with its glyph and its matching text highlighted,
and the ring on the first result shows keyboard focus.

![Search results for the query lan in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/b426da188fc74dce12cdfd1040e7d371c56140a6da21914025d8cb1949f273f5/package/music-player/asset/readme/desktop-search-two-pane-light.avif)

![Search results for the query lan in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/c98e946cfde32073eed61dad21da3e772bc2b96d4fca439692a3ec0b7b46eb67/package/music-player/asset/readme/desktop-search-two-pane-dark.avif)

#### Settings and templates

The Track rows template is selected when Settings opens,
and its editor,
a preview from the open library and the list of insertable fields fill the second pane.
The list holds the two templates,
the Playback group with the Auto-play on select switch,
and the Text size group that sets the pane titles,
the group heading letter,
the folder names and the track titles.
The page is drawn on the one canvas colour,
pure white in light and pure black in dark.

![Settings with the Track rows template, in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/26dd4cded917080f7ebe0a6d41754313e39bf229e63313c5aa7757cd0672b521/package/music-player/asset/readme/desktop-settings-two-pane-light.avif)

![Settings with the Track rows template, in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/0086a2534b5a22db5173df56c4abcac58fd4dde6ef250ede1c95c3d7dea93874/package/music-player/asset/readme/desktop-settings-two-pane-dark.avif)

#### A library with nothing to play

A folder without playable audio says so,
names the folder it read,
and offers Open a folder and Settings.

![The empty library state in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/72127a4660a2e000b81879380919263e9ac56688eb9a42176931159bb32d5948/package/music-player/asset/readme/desktop-empty-two-pane-light.avif)

![The empty library state in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/e3e75a0396192dd3e0b8905bcf0553ccfdbdb6cef14a2454eff8c402fa3929c8/package/music-player/asset/readme/desktop-empty-two-pane-dark.avif)

#### A narrow window

A window narrower than 600 pixels shows one pane,
with the folder title,
Search,
Open folder and Settings in the header,
and the deck under the track list.

<img src="asset/readme/desktop-player-narrow-light.avif" width="443" alt="The narrow window in light appearance, with the track list and the deck">
<img src="asset/readme/desktop-player-narrow-dark.avif" width="443" alt="The narrow window in dark appearance, with the track list and the deck">

The folder button opens the folder list in place of the track list,
and the deck stays in view.

<img src="asset/readme/desktop-folders-narrow-light.avif" width="443" alt="The narrow window in light appearance, with the folder list open">
<img src="asset/readme/desktop-folders-narrow-dark.avif" width="443" alt="The narrow window in dark appearance, with the folder list open">

Search takes the whole window here.

<img src="asset/readme/desktop-search-narrow-light.avif" width="443" alt="Search results in the narrow window, in light appearance">
<img src="asset/readme/desktop-search-narrow-dark.avif" width="443" alt="Search results in the narrow window, in dark appearance">

#### An ultrawide window

At 3440 by 1440 each pane takes half the window,
with the deck under the folder list,
so the extra width never stretches a line of text.
The window is wide enough for the mode control to share a line with the transport buttons,
where it hugs its content.

![The player in an ultrawide window in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/aa3af477048302353182b3c590c1b692da58fe8ddc5878becc7465eb82e0c06f/package/music-player/asset/readme/desktop-player-ultrawide-light.avif)

![The player in an ultrawide window in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/bf7cd7db70971f3d4ecb6b2adba3062c36f7665f78642f6296f2f5d9ff9e4c87/package/music-player/asset/readme/desktop-player-ultrawide-dark.avif)

![Search in an ultrawide window in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/56525bd526fae64c2940842b81c2ff6a458c6b03f13cf666cf47f5c51567d479/package/music-player/asset/readme/desktop-search-ultrawide-light.avif)

![Search in an ultrawide window in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/2a186ae8548069be5dce2054ed506da52f91e6a0ca73d94c64166098cc66e4f9/package/music-player/asset/readme/desktop-search-ultrawide-dark.avif)

#### A portrait monitor

At 1440 by 2560 the window is tall,
each pane keeps half its width,
and the folder list shows many letters at once.
The deck is narrow enough that the mode control falls back to a two by two block,
where a folder name wider than its cell is shortened with an ellipsis in its middle.

![The player on a portrait monitor in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/6483419a497c96bbc5f2323fdf6715f0d35677938df227a08babcc24216e5559/package/music-player/asset/readme/desktop-player-portrait-light.avif)

![The player on a portrait monitor in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/ddce005d9348aca3231ac085ae72ead313ebe8d879d820f50d5795c507dd6cc0/package/music-player/asset/readme/desktop-player-portrait-dark.avif)

![Search on a portrait monitor in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/3dd5433d6ceca15f81434f3a9ae59e28d7a99b24f837212f91ce46b40e38ca26/package/music-player/asset/readme/desktop-search-portrait-light.avif)

![Search on a portrait monitor in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/95ef77c4b97b8540d531a48deb570fdfb52ecefeacf60c0f7a2916f1191835b1/package/music-player/asset/readme/desktop-search-portrait-dark.avif)

#### The smallest window

At the smallest width the app allows,
360 pixels,
one pane remains,
and the mode control falls back to one mode per row.
The Open folder button keeps its icon only here,
because that is what lets the folder title show whole.

<img src="asset/readme/desktop-player-smallest-light.avif" width="360" alt="The smallest window in light appearance, with the track list and the deck">
<img src="asset/readme/desktop-player-smallest-dark.avif" width="360" alt="The smallest window in dark appearance, with the track list and the deck">

<img src="asset/readme/desktop-search-smallest-light.avif" width="360" alt="Search results in the smallest window, in light appearance">
<img src="asset/readme/desktop-search-smallest-dark.avif" width="360" alt="Search results in the smallest window, in dark appearance">

#### The accent colour

Only the accent differs between these three views of the same library,
so the playing row's fill,
the selection and the check mark follow the accent while the canvas stays white.
The three accents are the baseline `#4E5E8B`,
`#2563EB` and `#0F766E`.

<img src="asset/readme/desktop-library-two-pane-light.avif" width="330" alt="The two-pane window with the baseline accent #4E5E8B">
<img src="asset/readme/desktop-library-two-pane-light-2563EB.avif" width="330" alt="The two-pane window with the blue accent #2563EB">
<img src="asset/readme/desktop-library-two-pane-light-0F766E.avif" width="330" alt="The two-pane window with the teal accent #0F766E">

#### A track outside every folder

The template editor over a library whose files all lie loose at its root:
the Folder field of the example track reads None for this track,
while its title,
file name,
extension and path keep their values.

![The Track rows editor over loose files, light appearance](https://monochromatic-lfs.aquaticat.workers.dev/0e42a03a66631dae22b1b3160c556bef82bb14a5e6c26485e88ca2002f13ba83/package/music-player/asset/readme/desktop-template-none-two-pane-light.avif)

![The Track rows editor over loose files, dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/26af72b4372971416e00188377a00cd902dad473d541a14c7e3731da31a9a2aa/package/music-player/asset/readme/desktop-template-none-two-pane-dark.avif)

### The Android app

The main Android device is the Fold,
which shows every view on its cover display,
and its inner display,
a 360 dp phone,
that phone in landscape,
and the Fold half open in tabletop posture each add the player and Search.

#### The cover display

On the closed foldable the app draws one pane:
the track list above the deck,
with the folder button in the header.
Rows sit under their subfolder headings with a track count,
each row shows its duration and its true peak,
and the playing track carries bold text and a soft fill.

<img src="asset/readme/android-library-fold-cover-light.avif" width="360" alt="The cover display in light appearance, with a track playing">
<img src="asset/readme/android-library-fold-cover-dark.avif" width="360" alt="The cover display in dark appearance, with a track playing">

The folder button opens the folder list in place of the track list,
with the letter rail on the left and the selected folder underlined,
while the deck stays in view.

<img src="asset/readme/android-folders-fold-cover-light.avif" width="360" alt="The folder list on the cover display in light appearance">
<img src="asset/readme/android-folders-fold-cover-dark.avif" width="360" alt="The folder list on the cover display in dark appearance">

#### The row menu on the cover display

The menu opens on a long press of the playing row,
with Play,
Start shuffle from here,
File details,
Show in file manager,
Copy filename and Move to trash,
each with its underlined access letter,
and Move to trash in red with its trash icon.

<img src="asset/readme/android-menu-fold-cover-light.avif" width="360" alt="The row menu on the cover display in light appearance">
<img src="asset/readme/android-menu-fold-cover-dark.avif" width="360" alt="The row menu on the cover display in dark appearance">

#### Search on the cover display

Search is its own page:
one header with Back,
the query and Clear,
then results with their glyph discs and the matching text highlighted.
The keyboard was closed before the capture,
so the results fill the display.

<img src="asset/readme/android-search-fold-cover-light.avif" width="360" alt="Search results on the cover display in light appearance">
<img src="asset/readme/android-search-fold-cover-dark.avif" width="360" alt="Search results on the cover display in dark appearance">

#### Settings on the cover display

Settings lists the two templates with a preview line each,
the Auto-play on select switch under the Playback heading,
the Text size group,
and the Licenses row under the About heading.

<img src="asset/readme/android-settings-fold-cover-light.avif" width="360" alt="Settings on the cover display in light appearance">
<img src="asset/readme/android-settings-fold-cover-dark.avif" width="360" alt="Settings on the cover display in dark appearance">

#### A track outside every folder on Android

The same template editor over a library of loose files only,
where the Folder field reads None for this track.

<img src="asset/readme/android-template-none-fold-cover-light.avif" width="360" alt="The template editor over loose files on the cover display in light appearance">
<img src="asset/readme/android-template-none-fold-cover-dark.avif" width="360" alt="The template editor over loose files on the cover display in dark appearance">

#### Before the music permission

The first launch asks for audio access before the library is read,
and a device whose music permission is refused says so and offers to open a folder instead.

<img src="asset/readme/android-empty-fold-cover-light.avif" width="360" alt="The first-run pane on the cover display in light appearance">
<img src="asset/readme/android-empty-fold-cover-dark.avif" width="360" alt="The first-run pane on the cover display in dark appearance">

#### The inner display

Unfolded,
the left pane holds the folder list with the deck beneath it,
and the right pane holds the selected folder's tracks under their subfolder headings.
The mode control has a row of its own here,
so its outer edges line up with the elapsed time and the total time.

<img src="asset/readme/android-player-fold-inner-light.avif" width="692" alt="The Fold's inner display in light appearance, with a track playing">
<img src="asset/readme/android-player-fold-inner-dark.avif" width="692" alt="The Fold's inner display in dark appearance, with a track playing">

Search keeps the two panes and covers the track side.

<img src="asset/readme/android-search-fold-inner-light.avif" width="692" alt="Search on the Fold's inner display in light appearance">
<img src="asset/readme/android-search-fold-inner-dark.avif" width="692" alt="Search on the Fold's inner display in dark appearance">

#### A 360 dp phone

A 360 dp phone shows the cover layout in one pane,
with the deck under the track list.

<img src="asset/readme/android-player-phone-360-light.avif" width="360" alt="The 360 dp phone in light appearance, with a track playing">
<img src="asset/readme/android-player-phone-360-dark.avif" width="360" alt="The 360 dp phone in dark appearance, with a track playing">

<img src="asset/readme/android-search-phone-360-light.avif" width="360" alt="Search on the 360 dp phone in light appearance">
<img src="asset/readme/android-search-phone-360-dark.avif" width="360" alt="Search on the 360 dp phone in dark appearance">

#### A phone in landscape

Turned on its side,
the phone is 640 dp wide,
so the app draws its two panes.

<img src="asset/readme/android-player-phone-landscape-light.avif" width="600" alt="The phone in landscape in light appearance, with a track playing">
<img src="asset/readme/android-player-phone-landscape-dark.avif" width="600" alt="The phone in landscape in dark appearance, with a track playing">

<img src="asset/readme/android-search-phone-landscape-light.avif" width="600" alt="Search on the phone in landscape, in light appearance">
<img src="asset/readme/android-search-phone-landscape-dark.avif" width="600" alt="Search on the phone in landscape, in dark appearance">

#### The Fold in tabletop posture

Half open,
the Fold keeps both panes,
and only the row whose text would touch the hinge moves:
the row hops past the band whole,
with the rows after it,
so a strip at the hinge stays empty.

<img src="asset/readme/android-player-fold-tabletop-light.avif" width="680" alt="The Fold in tabletop posture in light appearance, with a track playing">
<img src="asset/readme/android-player-fold-tabletop-dark.avif" width="680" alt="The Fold in tabletop posture in dark appearance, with a track playing">

<img src="asset/readme/android-search-fold-tabletop-light.avif" width="680" alt="Search on the Fold in tabletop posture, in light appearance">
<img src="asset/readme/android-search-fold-tabletop-dark.avif" width="680" alt="Search on the Fold in tabletop posture, in dark appearance">

## What works today

Version `0.1.13` ships a Slint desktop application and a Jetpack Compose Android application.
They provide corresponding product behaviour through separate platform implementations and share true-peak metering.
Their platform UIs,
storage access and audio output remain native to each platform.

### Library sources

A desktop library is a source root and the audio files beneath it.
Desktop recursively enumerates that root and derives each displayed row from its relative path.
Desktop watches the root while the app runs and applies the files that were added,
removed,
or renamed after a short quiet time.
It saves the root,
the selected track,
the position,
the playback mode,
the two template texts,
and the Auto-play on select setting,
but not the queue,
so a relaunch rebuilds the queue from disk.

An Android library is either a selected Storage Access Framework tree or the device-wide MediaStore collection.
The selected tree is recursive.
MediaStore queries the operating system's indexed collection rather than walking one source-root directory.
Choosing a folder through the Storage Access Framework gives that persisted folder grant priority,
including when that folder is empty.
Both Android sources preserve source-relative display paths while using opaque content URIs for playback.
Android follows its source without a user action:
a `ContentObserver` watches the MediaStore audio collection,
and a library from a folder grant is read again when the app returns to the front.

The MediaStore source admits only rows Android marks as music.
An audio-looking file whose MediaStore row lacks that classification is not part of this source,
even if its filename has an otherwise accepted extension.
Choosing a Storage Access Framework tree instead filters by the player's extension allowlist.

A library is always open.
When no session is stored,
desktop opens the operating system's music folder,
and an empty folder shows an explicit empty state.
Neither app has a refresh or re-analysis action:
the library and the true-peak measurements follow the files by themselves.

The current UI has no tag-derived browser,
facets,
artist view,
album view,
or album art.
Folder names and filenames are the visible library data.

### Browsing folders

A top-level directory is one folder in the folder list.
Tracks directly in the root are listed under virtual folders named `A` through `Z` and `#`,
chosen by the first letter of the filename.
Folders sort before the letter folders,
ignoring case,
and `#` comes last.
Directories below a folder appear as subfolder headers with their track counts in that folder's track list.
Deeper directories remain visible in a track's relative path.

A window 600 pixels wide or wider (600 dp on Android) shows two panes:
the folder list with the transport deck on one side,
and the selected folder's tracks on the other.
Each pane scrolls on its own.
A narrower window shows one pane,
with a folder button in the header that opens the folder list over the track list while the deck stays in view.
The folder list carries a rail that jumps by letter.

When the folder title in a narrow header is cut,
and showing Open folder as its icon alone would let the title show whole,
the button drops its label and keeps its tooltip,
its spoken name and its target.
When the title would stay cut even then,
the label stays.
On Android the action reads Open and keeps that spoken name.

Desktop rows show a title cleaned from the filename,
without the extension and without text that every file of the folder starts with,
and a supporting line.
The supporting line is the track length and the true peak by default.
The Settings page edits it.

### Foldables and tabletop posture

A foldable reports its hinge to the app,
and the app keeps the track list continuous across it.
A row whose text would touch the hinge band moves past the band whole,
with its fill,
its focus ring and its tap target,
and the rows after it follow,
so an empty strip stays at the hinge.
Every text the hinge crosses moves the same way,
in the folder list,
in the letter rail and in the deck.
The band is the platform's fold bounds widened to a floor of 7.5 mm,
and a row that crosses it while the list scrolls holds for a moment and then jumps.

### Search

Search opens from the header button,
from `Ctrl+F`,
and on desktop from a double tap of `Shift`.
It is its own page with one header that holds Back,
the query,
and Clear.
Folders and tracks appear in one list ranked by relevance,
and the matching text is highlighted.
Matches start at the beginning of a word in a name.

Search answers from an in-memory index in each app and stays usable while a scan is still adding tracks:
the open results update in place and keep the query,
the caret,
and the scroll position.

### Playback

Both applications provide selection,
play and pause,
previous and next,
seeking,
and light and dark appearance.
Neither has a volume control in the app:
the operating system's mixer sets the level.
The transport deck shows the playing track with its folder,
the seek bar,
and the playback mode.

On both platforms,
clicking or tapping a track row that is not the current track selects it and leaves it paused,
and any track that was playing stops (D124),
when the Auto-play on select setting is off;
the setting is on by default,
and with it on the click also starts the track at once.
Clicking or tapping the current row toggles play and pause,
which also starts a track restored from the last session.
A track that failed to open stays selected on both platforms and the next click or tap tries it again (D128);
Next,
Previous and the end of a track still skip unreadable files and report them.
`Enter` on the focused row does the same.
A Search result for a track follows the same rule (D127):
the first activation selects the track and leaves it paused,
and the second toggles play and pause,
or,
with Auto-play on select on,
the first activation also starts it.
The Play item of the track menu starts a track at once with the setting on or off.

One playback mode of four applies on both platforms,
and the app saves it:

- Repeat replays the current track.
- In order plays the selected folder in name order and stops at its end,
  with the first track of that folder loaded and paused.
- Shuffle the folder shuffles the folder on screen.
- Shuffle all shuffles the whole library.

A manual Next at the last track still wraps to the first.

The mode control is one connected segmented control of outlined radio segments,
in a single row when its four labels fit,
else a two by two block,
else one mode per row.
Its labels read Repeat,
In order,
Shuffle followed by the folder's name,
and Shuffle all.
Where the control has a row of its own,
its outer edges line up with the elapsed time and the total time labels,
and the Shuffle segment takes the width the other three leave,
so it shows a folder name whole when it fits and shortens a longer one with an ellipsis in its middle.
Where it shares a line with the transport buttons it hugs its content.
Every segment keeps room for the check mark,
so a label keeps its width whichever mode is selected.

Android keeps playback resumption always on,
and it is not a setting:
when the system has stopped the app in the background,
a Play from the media controls resumes the saved track at the saved position,
and the app shows that track while it reads the library again.

### Track menu and keyboard

Every track row has a menu with six rows:
Play,
Start shuffle from here,
File details,
Show in file manager,
Copy filename,
and Move to trash.
On desktop a right click opens it at the pointer,
and with a keyboard the `Menu` key or `Alt+Enter` opens it on the focused row.
On Android a long press opens it,
and the same two keys work with an attached keyboard.
Every row has an access letter,
drawn underlined,
that runs the row while the menu is open.
Desktop shows a row's shortcut beside it when the row has one.

Nearly every action has a keyboard shortcut,
chosen as JetBrains would choose it (D106).
Desktop draws a small key badge on each control that the held modifiers trigger,
after the modifiers have been held for 300 ms.
Keyboard focus draws a ring around the element and changes nothing else about it (D117).
The tables of keys are in [`desktop-app/README.md`](desktop-app/README.md#keyboard) and
[`android-app/README.md`](android-app/README.md#keyboard-and-focus).

### Settings

Settings lists two templates,
Track rows and Playing track,
which shape the supporting line of a track row and the line under the playing track's title.
The template language has fields and formatting functions,
and a preview shows the result for the tracks of the open library.
The preview and the field list use the first two tracks of the library that sit in a folder,
so a library whose files all lie loose at its root still shows every field with a value,
and a field whose value the example track does not have reads None for this track.
A window that is wide enough for two panes (the player's width test) shows the list on one side and the selected
template's editor on the other,
so selecting a row never navigates.
A narrower window shows the list,
and a row opens that template's editor page.
Under the templates,
a Playback group holds one switch row,
Auto-play on select,
which is on by default.
With it on,
a click,
tap or `Enter` on a track that is not the current track,
and a Search result for one,
selects the track and starts it at once.
The row toggles in place by click,
tap,
`Space` or `Enter`,
opens no editor and leaves the selected template as it is;
in a narrow list pane the switch sits under the supporting line.
The page ends with a Licenses row under an About heading,
which opens the notices the app carries.
The page is drawn on the one canvas colour,
pure white in light and pure black in dark.

### Appearance

Both apps follow the operating system's light or dark setting and its accent colour.
The accent is the only colour taken from the platform:
every other colour is derived from it in OKLCH (D108),
and every text role is fitted to WCAG AA contrast on the surfaces it is drawn on.
Without an accent the root is the baseline `#4E5E8B`.
Dark uses a pure black canvas and light a pure white one.

### Audio safety

Playback targets attenuate-only true-peak normalisation to a `-1 dBTP` ceiling.
A track that already fits under that ceiling is not boosted.
The shared [`truepeak-core`](truepeak-core) crate owns meter and gain calculations used by both applications.

True-peak analysis is automatic and not optional.
It never shows an in-app banner (D107).
On Linux desktop it reports progress as a Plasma job on KDE,
or else as one freedesktop notification replaced in place,
and with neither it runs without an indicator.
Android posts a progress notification,
and runs without one if the notification permission is declined.
macOS and Windows have no indicator yet.
Desktop stores opaque peak-cache fingerprints rather than filenames,
paths,
or tags.
It measures non-current tracks in a background sweep and uses a bounded current-track measurement path.

### Platform integration

The desktop build uses Slint with winit on every desktop target.
Linux targets Wayland and uses PipeWire,
with no PulseAudio backend.
The Alpine build also falls back to the default ALSA device when no PipeWire daemon answers.
macOS targets Apple Silicon and uses CoreAudio.
Windows targets `x86_64` and `aarch64` with Visual Studio's `link.exe`,
plus a GNU `x86_64` build that needs no Microsoft toolchain,
and uses WASAPI through cpal;
`desktop-app/README.md` (section "Windows") has the toolchains and tasks.
The `test-windows` job of `.github/workflows/music-player-release.yml` builds all three and runs the test suite on
GitHub's Windows runners,
on a release or a manual run of that workflow.
Apart from that,
only the Linux `x86_64` build has been run by the project;
the other desktop targets are built by CI and have not been tested by hand on their platform.

The desktop source implements LauncherEntry D-Bus taskbar progress on Linux and native taskbar progress on Windows.
These shell integrations are best-effort and are not shown in the gallery.

The Android build declares API 26 as its minimum SDK and API 37 as its target SDK.
Its Kotlin layer owns permissions,
MediaStore and Storage Access Framework access,
persistence,
a MediaSession,
audio focus,
and foreground-service lifecycle.
Its Rust engine decodes,
measures true peak,
and drives AAudio.
Background playback is available through Android media controls,
including the notification and the lock screen,
and the media keys resume the saved track after the system has stopped the app.
The window manager reports the fold of a foldable,
and the app keeps its text off the hinge band.
The first launch asks for audio access before the library is read.
If access is declined,
the app says so and offers to open a folder instead.

## Install

Pre-release builds are attached to the GitHub releases of
[`Aquaticats/Monochromatic`](https://github.com/Aquaticats/Monochromatic/releases),
because this package still lives in that repository.
Look for a release titled `Music Player <version> (pre-release)` with a tag named `music-player-v<version>`;
the latest one is `music-player-v0.1.13`.
The same page lists releases of other packages.
If it lists no Music Player release yet,
[build from source](#build-from-source).

Every release is a pre-release,
because the project is under active development.
A release holds one file per platform and a `SHA256SUMS` file:

- Windows:
  `music-player-<version>-windows-x64.exe` and `music-player-<version>-windows-arm64.exe`.
  `music-player-<version>-windows-x64-gnu.exe` is the same source for x64 built with MinGW-w64 and GNU ld,
  without Microsoft's toolchain;
   it needs no Visual C++ runtime either.
- macOS:
   `music-player-<version>-macos-arm64.dmg`,
   for Apple silicon Macs only.
  Intel Macs have no download:
   build from source.
- Linux:
   `music-player-<version>-linux-x64.tar.gz` and `music-player-<version>-linux-arm64.tar.gz`.
- Alpine Linux:
   `music-player-<version>-linux-musl-x64.tar.gz` and `music-player-<version>-linux-musl-arm64.tar.gz`.
  These are for Alpine 3.24 or newer (musl libc) on x86_64 or aarch64;
  the Linux archives above do not run on Alpine.
- Android:
  `music-player-<version>-android-arm64-v8a.apk` for phones,
  tablets and foldables (64-bit ARM),
  and `music-player-<version>-android-x86_64.apk` for x86_64 devices and emulators.
- License notices:
   `music-player-<version>-desktop-third-party-licenses.txt` and
   `music-player-<version>-android-third-party-licenses.txt`
  (see [Third-party licenses](#third-party-licenses)).

### What has been tested

The project has run the Linux `x86_64` build on Wayland with PipeWire,
and the Android app on emulators and on one Pixel phone.
Every other file is built by CI,
not yet tested on this platform:
CI starts each desktop program once with `--version` and does nothing more.
No build has run on a real Android device other than that phone,
on macOS or on Windows.
The Alpine files have more checking than the other CI-built files,
though not on real hardware:
the `test-alpine` job of the release workflow runs the unit tests and a headless window and sound check
in Alpine containers on both architectures,
on debug builds,
and the release run starts each Alpine program with `--version` in an Alpine image.
Treat those downloads as unverified and report what you find as issues.

### Windows

Download the `.exe` that matches your processor and run it.
On an x64 processor,
 `windows-x64.exe` (built with Visual Studio's linker) and `windows-x64-gnu.exe` (built with
MinGW-w64 and GNU ld) are built from the same source;
 choose the GNU file if you want a build without Microsoft's toolchain.
On an arm64 processor,
 use `windows-arm64.exe`.
Each file is one standalone program that needs no installer and no Visual C++ runtime.
It is not signed with a developer identity,
so SmartScreen may show "Windows protected your PC":
choose "More info",
then "Run anyway".
The executable opens no console window when you double-click it.
Started from a terminal (Command Prompt or PowerShell),
it attaches to that terminal,
so `music-player.exe --version` and `--help` print there and its log lines appear there;
`cmd.exe` and PowerShell return to the prompt at once instead of waiting for the program to end.
In `cmd.exe` and in bash,
`> file.txt` and a pipe work as usual.
PowerShell never reads the output of a GUI program,
so `music-player.exe --version > file.txt` leaves an empty file there;
use `music-player.exe --version | Out-File file.txt`,
`| Out-String`,
or `Start-Process -Wait -NoNewWindow -RedirectStandardOutput file.txt music-player.exe --version`.
Started by a double-click,
the program has no console,
so its log lines are not shown anywhere.
When such a start fails (the program cannot open its connection to the desktop,
cannot create its window,
its window stops working,
or it hits an internal error),
a Windows message box names the step that failed,
what Windows reported,
and what you can do.
Started from a terminal,
the program prints the same text there instead and shows no box
(after an internal error it prints the standard panic message).
Log lines are colored only on a console that shows the colors;
redirected to a file or a pipe,
they are plain text.
The program takes one optional folder or file to open:
`music-player.exe C:\Music`.

### macOS

Open the `.dmg` and drag Music Player to Applications.
The app is not notarized by Apple and has only an ad-hoc signature (no developer identity),
so the first launch needs your confirmation:

1.  Try to open Music Player once.
    macOS shows a warning and does not start it.
2.  Open System Settings,
    go to Privacy & Security,
    scroll down and click "Open Anyway".
3.  Click "Open" when the warning appears again.

macOS remembers the choice after that.
These are the steps in [Apple's guide](https://support.apple.com/en-us/102445).
The app needs macOS 11 or newer.

### Linux

Extract the archive and run `bin/music-player`,
or follow `INSTALL.txt` inside it to add a menu entry and an icon for your user.
It needs a Wayland or X11 session,
PipeWire,
and fontconfig.
The program is built on Ubuntu 24.04 and needs a glibc of that age or newer.
There is no AppImage:
the program links PipeWire from the host,
so an AppImage would depend on the host as much as the archive does.

### Alpine Linux download

Use the `linux-musl` archive that matches your processor (`x86_64` is `x64`,
`aarch64` is `arm64`).
Install the runtime packages as root,
then extract the archive and run `bin/music-player`:

```sh
apk add fontconfig font-dejavu pipewire-libs libgcc wayland-libs-client wayland-libs-egl libxkbcommon \
  mesa-egl mesa-gles mesa-dri-gallium alsa-lib
```

`INSTALL.txt` inside the archive shows the runtime directory a plain Alpine install lacks and how to add a menu entry.
Without PipeWire the player plays through the default ALSA device.
It needs a Wayland compositor;
the X11 path is untested.
The binary is dynamically linked against musl and runs only on musl systems.
The other differences from a Fedora desktop (fonts,
the folder chooser,
notifications) are in [`desktop-app/README.md`](desktop-app/README.md#alpine-linux).

### Android

Download the `.apk` on the device,
open it,
and allow installing from that app when Android asks.
It needs Android 8.0 (API 26) or newer,
and the `arm64-v8a` or `x86_64` instruction set.

The APK is signed with the project's release key,
and an update installs over it only if it carries the same key.
The certificate's SHA-256 fingerprint is `9de6e9a475f182c36f2513179fd4b14763b0e00fe068c9b8f3e6f08103616926`;
compare it with `apksigner verify --print-certs <file>.apk`.
A debug build made from source uses a different key,
so Android refuses to update one into the other:
uninstall first.

### Verify a download

Every file is attested with GitHub build provenance,
which binds its exact bytes to the workflow run that built it:

```bash
# Fails if the file was changed after the workflow built it.
gh attestation verify <file> --repo Aquaticats/Monochromatic

# Releases up to 0.1.4 were attested under the earlier owner name, so verify those with --owner Aquaticat.

# Compare against the checksum file attached to the release.
sha256sum --check --ignore-missing SHA256SUMS
```

The runbook [`doc/runbook/release-the-music-player.md`](../../doc/runbook/release-the-music-player.md)
describes how releases are made,
and [`doc/decision/music-player-releases.md`](../../doc/decision/music-player-releases.md) records why.

## Build from source

[Mise](https://mise.jdx.dev/) owns the supported build,
 test,
 lint,
 install,
 and run commands.
Run these commands from the repository root.

### The desktop application

```bash
# Build a release binary.
mise run //package/music-player/desktop-app:build

# Run against a folder, which becomes the source root.
mise run //package/music-player/desktop-app:run -- path/to/music-folder

# Run desktop unit and UI-binding tests.
mise run //package/music-player/desktop-app:test
```

Linux builds use host development libraries when available and otherwise use the package's CachyOS container,
and the application itself runs on the host session.
macOS builds target Apple Silicon,
and Windows builds target `x86_64` and `aarch64` (MSVC) and `x86_64` (GNU),
all natively on Windows,
with the GNU one also cross-compiling in a container.
See [`desktop-app/README.md`](desktop-app/README.md) for platform prerequisites,
 codecs,
 container behaviour,
Alpine builds,
session locations,
 build verification,
 and signing work.

### The Android application

```bash
# Provision the repository-managed Android tools and required SDK components.
mise install
mise run prepare:android

# Assemble and install the debug app on a connected device or emulator.
mise run //package/music-player/android-app:install

# Run pure Kotlin unit tests.
mise run //package/music-player/android-app:test:unit
```

The Android build produces `arm64-v8a` and `x86_64` native libraries.
Use an API 26 or later device or emulator.
 The first application launch requests audio-library permission.

See [`android-app/README.md`](android-app/README.md) for native-build details,
 release builds,
 instrumented tests,
 non-destructive device testing,
 lint commands and control-sizing guidance.

### The shared true-peak core

```bash
mise run //package/music-player/truepeak-core:test
mise run //package/music-player/truepeak-core:lint:clippy
```

[`truepeak-core/README.md`](truepeak-core/README.md) explains its policy identity,
 cache boundary,
 public surface and staged migration status.
 [`truepeak-core.bench/README.md`](truepeak-core.bench/README.md) documents
the corpus evaluation used to choose the current shared policy.

## Architecture

### Desktop application

[`desktop-app`](desktop-app) is a Rust library plus a thin binary.
The Slint UI sends commands to an engine worker thread,
which owns queue state,
decoding,
output,
session reconciliation and peak-cache interaction.
A single-producer,
single-consumer ring buffer separates that worker from the audio callback.

The desktop Source Root is recursive and watched.
The folders and the rows of the selected one come from a page index that the window state builds once per queue,
and the queue builds the same index to scope In order and Shuffle the folder to one folder.

### Android application

[`android-app`](android-app) is a Gradle application with a nested Rust `cdylib`.
Jetpack Compose renders the interface.
Kotlin owns Android-specific file access,
persisted folder grants,
MediaSession integration,
activity and service lifecycle,
background work and user preferences.
Kotlin passes media file descriptors and coarse commands across JNI;
decoded audio and realtime buffers stay in Rust.

`PlaybackService` owns the player controller,
so audio can continue when the activity is recreated or backgrounded.
`LibrarySource` selects a live persisted Storage Access Framework tree before falling back to MediaStore,
ensuring foreground playback and background peak work see the same library identity.

### Shared true-peak core

[`truepeak-core`](truepeak-core) holds the streaming true-peak meter,
 gain math,
 source contract,
window-placement math,
 and versioned policy identity.
The shared core keeps meter and gain calculations aligned while leaving platform source access and higher-level
playback policy at their appropriate boundaries.

## Design record

The accepted interface decisions,
the candidates behind them,
and the open questions live in the [`design`](design) package,
with the decision history in [`design/decisions.md`](design/decisions.md).
Folders and filenames stay canonical.
Metadata browsing,
tag-derived facets,
and album art remain outside the product (D19).

The scale the design targets is about 1,000 folders (D30) and a library of 1,000,000 tracks.
[`desktop-app/README.md`](desktop-app/README.md#search-and-scale) records the measurements taken on desktop at 1,000,000
tracks,
and `ScaleSearchTest` in the Android app's unit tests builds a library of 1,000,000 tracks for its search index.
Those numbers come from that README and that test,
and this README does not restate them as guarantees.

### Shared core direction

[`PROPOSAL.shared-core.md`](PROPOSAL.shared-core.md) describes the proposed migration to a shared Rust domain core with
thin desktop and Android adapters.
Only the shared true-peak meter and gain math have migrated so far.
Queueing,
pagination,
session handling,
decoding,
output,
and platform integration still have platform-specific implementations.

## Contributing

Start with the child README for the component you are changing,
 then run its narrow test and lint tasks through Mise.
 The package boundaries are deliberate:

- Change desktop UI,
   filesystem watching,
   desktop output,
   or desktop session behaviour in [`desktop-app`](desktop-app).
- Change Android Compose UI,
   Android services,
   media sources,
   permissions,
   or Kotlin queue behaviour in [`android-app`](android-app).
- Change shared peak measurement or gain math in [`truepeak-core`](truepeak-core),
  with its tests and corpus evaluation considered together.
- Keep platform behaviour distinct until the shared-core migration explicitly moves ownership.
- Change exploratory interface decisions and visual candidates in [`design`](design),
   then update its handover as the work proceeds.

Use synthetic audio and folder names when creating visual fixtures.
Every image in the gallery comes from [`readme-gallery`](readme-gallery),
which builds the invented library,
drives both apps and picks the AVIF settings of each capture.
The method and the record of each frame are in [`readme-gallery/README.md`](readme-gallery/README.md)
and [`readme-gallery/doc/captures.md`](readme-gallery/doc/captures.md).

## Related documentation

- [Android port decision](../../doc/decision/music-player-android-port.md)
- [Source Root session decision](../../doc/decision/music-player-session-source-root.md)
- [Live-update rescan decision](../../doc/decision/music-player-live-update-rescan.md)
- [Just-in-time shuffle decision](../../doc/decision/music-player-jit-shuffle.md)
- [Shared true-peak planning](../../doc/planning/music-player-shared-truepeak-core.md)
- [True-peak integration handover](../../doc/handover/music-player-truepeak-core-integration.md)
- [Shared-core proposal](PROPOSAL.shared-core.md)

## License

Music Player is licensed under the [GNU Lesser General Public License, version 3 or later](../../LICENSE).

### Third-party licenses

Every release ships the license notices of everything built into each program:
the program's own license texts,
the bundled typeface and icons,
the Rust standard library,
every Rust crate,
and for Android every Android library with its NOTICE files.

- Desktop:
   the Licenses row of Settings shows them,
   and `music-player --licenses` prints them;
   the Linux and Alpine archives hold them as `THIRD-PARTY-LICENSES.txt`,
   the disk image beside the app and in `Contents/Resources`,
   and the release file `music-player-<version>-desktop-third-party-licenses.txt` serves the single-file Windows
  programs.
  On Windows,
   PowerShell leaves an empty file for `music-player.exe --licenses > licenses.txt`;
   use `music-player.exe --licenses | Out-File licenses.txt`,
   `cmd.exe` redirection,
   or the release file.
- Android:
   the APK holds them as `assets/THIRD-PARTY-LICENSES.txt`,
   and the release file is `music-player-<version>-android-third-party-licenses.txt`.
  Settings has a Licenses row under the About heading that opens them in the app.
  Every build packs the asset:
   a build without the `notices` task's output holds a short note in its place,
   and only a build with `MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES=true` (the release workflow) fails on a missing
   file.

The desktop programs are built with Slint,
which this project uses under the Slint Royalty-free Desktop,
Mobile,
and Web Applications License 2.0,
so the code of this repository stays LGPL-3.0-or-later.
That license asks for the "Made with Slint" widget in an About screen,
which the Licenses page in the desktop Settings shows,
or for the Slint attribution badge on the page the binaries are downloaded from;
the notes of every GitHub release carry the badge too.
Dependencies are checked against allow-lists:
cargo-about with `desktop-app/about.toml` and `android-app/rust/about.toml` for the Rust crates,
and licensee in `android-app/app/build.gradle.kts` for the Android libraries.
A dependency under any other license fails the `notices` tasks and the release.
Write the notices locally with `mise run //package/music-player/desktop-app:notices` or
`mise run //package/music-player/android-app:notices`.
Decision,
allow-lists and open questions:
[`doc/decision/music-player-third-party-licenses.md`](../../doc/decision/music-player-third-party-licenses.md).

### Third-party icons

The Settings rows of both apps carry Material Symbols icons.
They come from the [`google/material-design-icons`](https://github.com/google/material-design-icons) repository,
which is licensed under the Apache License,
Version 2.0 (`LICENSES/Apache-2.0.txt` at the repository root).
Each icon is the Outlined style at weight 400,
grade 0 and optical size 24,
unfilled,
from `symbols/web/<name>/materialsymbolsoutlined/<name>_24px.svg` at commit `49d4db35df873165d6bd6ba09b063c7dafbac2f4`:

- `queue_music`,
  for the Track rows template.
- `play_circle`,
  for the Playing track template.
- `autoplay`,
  for the Auto-play on select row,
  and `check` and `close`,
  for the marks in the switch thumb.
- `license`,
  for the Licenses row of both apps.

Each app embeds the path data as vector code,
with no icon font and no network access at run time.
The Android copy is `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsIcons.kt`.
The desktop copy is `desktop-app/ui/settings.slint`.
