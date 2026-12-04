# Music Player

Music Player plays a library that is already sorted into folders.
It reads the directory tree and the filenames as the library,
so a collection that is already ordered stays navigable without tags,
albums,
artwork,
a server,
or an import step.

Search answers from the folder and track names,
every track's true peak is measured automatically,
and both apps follow the operating system's light or dark setting and its accent colour.

Status:
under active development.
Pre-release builds are attached to the GitHub releases,
and the source is here to build.
[Download a pre-release](#install) or [build from source](#build-from-source).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://monochromatic-lfs.aquaticat.workers.dev/bce67f7dd2a058187ef84b20560ede6f91022c6c7dac167dd46cb9832896ed34/package/music-player/asset/readme/desktop-library-two-pane-dark.avif">
  <img src="https://monochromatic-lfs.aquaticat.workers.dev/3eb18377e1aa246ddeabce587f6f16332783d31352ecf4aa29533a22b449420f/package/music-player/asset/readme/desktop-library-two-pane-light.avif" width="620" align="top" alt="The two-pane desktop window with a track playing">
</picture>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://monochromatic-lfs.aquaticat.workers.dev/8e8067983dd86b3870d726395982ff626acda2dc2a4283bd5d4e3e58a90d2f63/package/music-player/asset/readme/android-library-fold-cover-dark.avif">
  <img src="https://monochromatic-lfs.aquaticat.workers.dev/99eeb3a57729a23c525a0db86f487694af1c201b56963d72ba56f73ad6afd8c3/package/music-player/asset/readme/android-library-fold-cover-light.avif" width="360" align="top" alt="The cover display of a folded phone with a track playing">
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

![The two-pane window in light appearance, with a track playing](https://monochromatic-lfs.aquaticat.workers.dev/be64aa5b153408879042c35f5071fc3653dac353853d6c53a62343f0755f30eb/package/music-player/asset/readme/desktop-library-two-pane-light.avif)

![The two-pane window in dark appearance, with a track playing](https://monochromatic-lfs.aquaticat.workers.dev/7e8fa6c3d9a635e5583cb302e57fe8ab55fe55f71dc92b4ac385940d02d05122/package/music-player/asset/readme/desktop-library-two-pane-dark.avif)

#### The track menu

The menu was opened on the playing row with the `Menu` key.
It holds Play,
Start shuffle from here,
File details,
Show in file manager,
Copy filename and Move to trash,
each with an underlined access letter,
and the rows that have a shortcut show it.

![The track menu opened with the keyboard in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/cc49ecb5cd00c57c29041de8fce94a2b523d20351f6893f9f5ef4a4ca49a870f/package/music-player/asset/readme/desktop-menu-two-pane-light.avif)

![The track menu opened with the keyboard in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/e069cf7e96d9283eed5a5fbfbb2929a060e6414bb4f0baaf43dd41fe4adbac4a/package/music-player/asset/readme/desktop-menu-two-pane-dark.avif)

Copy filename puts the file name on the clipboard and says so over the track list.

![The copy notice in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/237545559bfb3a6651f7c2f89a4d99e2d037dce179ea72c0b6e8dab605bf35b3/package/music-player/asset/readme/desktop-copy-two-pane-light.avif)

![The copy notice in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/638a29d7e8aaea005f75b9fc7dd85e4dbe5cdd1d8dcab5e036c997ed5266a6fb/package/music-player/asset/readme/desktop-copy-two-pane-dark.avif)

File details reports the file's name,
its size and the folders above it.

![The file details notice in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/3ddbc9647c2786349f5cc55a5fbd6e7ba184d0fcc72a6ffabc64f2ce7dc638ae/package/music-player/asset/readme/desktop-details-two-pane-light.avif)

![The file details notice in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/13fb338a8c16da036290fb6ef4c2661afed3aed5faaf7e1e93ad3400e29daeb2/package/music-player/asset/readme/desktop-details-two-pane-dark.avif)

Move to trash moves the file to the system trash,
leaves the folder one track short and offers Undo;
the deck stops,
because the track it played is gone.

![The Undo message after Move to trash in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/58c1a0ce41d8651393b85c59bec34a0dd5ca848622faae2082870bba89f47911/package/music-player/asset/readme/desktop-trash-two-pane-light.avif)

![The Undo message after Move to trash in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/10528f10854451026392a45003c8f90aa89c34bb3913aa8770d3f5df97f37cb1/package/music-player/asset/readme/desktop-trash-two-pane-dark.avif)

#### Key hint badges

Holding `Ctrl` for 300 ms badges every control that a `Ctrl` chord triggers:
`F` on Search,
`G` on the playing track's title,
`M` on the mode control,
and `Left` and `Right` on previous and next.
The ring on the playing row shows keyboard focus.

![The key hint badges while Ctrl is held, in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/6e4e4ece8ade43c390ed065e1151364d845f3d2e3175dd7ab44fae2a7d802d5b/package/music-player/asset/readme/desktop-hints-two-pane-light.avif)

![The key hint badges while Ctrl is held, in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/481d877c93b6bc8a2cacde249cdc4231596a2f30d83ba3b0d459a7f63bb9a290/package/music-player/asset/readme/desktop-hints-two-pane-dark.avif)

#### Search over the track list

Search replaces the track pane with its own page:
one header that holds Back,
the query and Clear,
then folders and tracks in one ranked list.
The query `lan` finds a loose track,
two folders and three tracks,
each result with its glyph and its matching text highlighted,
and the ring on the first result shows keyboard focus.

![Search results for the query lan in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/d451488b13ca391fb44eb8650d07c187970a37987522d175d3381760fb231152/package/music-player/asset/readme/desktop-search-two-pane-light.avif)

![Search results for the query lan in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/29226860900145d926ad38fbc0de9dfc197fb2e92d94ef3d5fb822d777a5f2c4/package/music-player/asset/readme/desktop-search-two-pane-dark.avif)

A query that matches nothing says so,
names the query and tells the reader what to try instead.

![Search with no results in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/b9eb24850477aeb80fa094cadcdd62425e8d25e883eb2a0879f6f6fb45fdbe09/package/music-player/asset/readme/desktop-search-none-two-pane-light.avif)

![Search with no results in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/abeacfec1138258c99265168f821833d03acfa04d43f8519b2adfcf7df39b954/package/music-player/asset/readme/desktop-search-none-two-pane-dark.avif)

#### Settings and templates

The Track rows template is selected when Settings opens,
and its editor,
a preview from the open library and the list of insertable fields fill the second pane.
The list holds the two templates,
the Playback group with the Auto-play on select switch,
and the Text size group that sets the pane titles,
the group heading letter,
the folder names and the track titles.

![Settings with the Track rows template, in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/20b2a7be44dbd046df399fef3e43e18e1edea0a497313c4102ad355cf69ec8f5/package/music-player/asset/readme/desktop-settings-two-pane-light.avif)

![Settings with the Track rows template, in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/8ff9930b1fd91d2d4d43faa4dd7721066c281b605a759578fea1a055845edc4e/package/music-player/asset/readme/desktop-settings-two-pane-dark.avif)

The Licenses row opens the notices the program carries:
its own license,
the Slint license and every library built into it,
which `music-player --licenses` prints as one text.

![The Licenses page in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/3159132a9b8d66300658ab7f6b733e1d648096bc5ca8af3592a73372db06b890/package/music-player/asset/readme/desktop-licenses-two-pane-light.avif)

![The Licenses page in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/5577c91605ca6f9c247958b886b7ea39dc3a18533ae2738b161c39594dccdcce/package/music-player/asset/readme/desktop-licenses-two-pane-dark.avif)

A window too narrow for two panes opens a template as a page of its own,
with the same preview,
template field and field list.

<img src="asset/readme/desktop-editor-narrow-light.avif" width="443" alt="The template editor page of the narrow window in light appearance"> <img src="asset/readme/desktop-editor-narrow-dark.avif" width="443" alt="The template editor page of the narrow window in dark appearance">

#### A library with nothing to play

A folder without playable audio says so,
names the folder it read,
and offers Open a folder and Settings.

![The empty library state in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/6ac4481cf80f8bc61fd19911995478d4bc97a7b465b6f3151c6a6d33745bc35a/package/music-player/asset/readme/desktop-empty-two-pane-light.avif)

![The empty library state in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/927d11eaf86a8cf4506b4331f916f3c62c8bd58e5148c27c1e19ae0f14b1c2f9/package/music-player/asset/readme/desktop-empty-two-pane-dark.avif)

#### A narrow window

A window narrower than 600 pixels shows one pane,
with the folder title,
Search,
Open folder and Settings in the header,
and the deck under the track list.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/064d21acb0e69769e49dd6ceab6c503d3132537be17bcd6fd77e54326e014fc8/package/music-player/asset/readme/desktop-player-narrow-light.avif" width="443" alt="The narrow window in light appearance, with the track list and the deck"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/17c4d00ce0745ce31c71d241703031d4ba64bf653d9f6d244c41e4b8d453370d/package/music-player/asset/readme/desktop-player-narrow-dark.avif" width="443" alt="The narrow window in dark appearance, with the track list and the deck">

The folder button opens the folder list in place of the track list,
and the deck stays in view.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/3992a36c07eaefc5cbbe9c2813504e7b8fa3b5b4efba1bc7d76596eb81c93766/package/music-player/asset/readme/desktop-folders-narrow-light.avif" width="443" alt="The narrow window in light appearance, with the folder list open"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/2af4fa0f0ae19298c38d166627705d2ac69db2cab27552b4110fca1dec11aec1/package/music-player/asset/readme/desktop-folders-narrow-dark.avif" width="443" alt="The narrow window in dark appearance, with the folder list open">

Search takes the whole window here.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/2a7a072d224937c9bea0c48a235ea8432d236d0ff389c56fba4d7c6763aa3cfe/package/music-player/asset/readme/desktop-search-narrow-light.avif" width="443" alt="Search results in the narrow window, in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/7c09bb1b1f1f1c578104141a250d1f4fc2e503b9fa966d47c8e164dfd95b8d65/package/music-player/asset/readme/desktop-search-narrow-dark.avif" width="443" alt="Search results in the narrow window, in dark appearance">

#### An ultrawide window

At 3440 by 1440 each pane takes half the window,
with the deck under the folder list,
so the extra width never stretches a line of text.
The window is wide enough for the mode control to share a line with the transport buttons,
where it hugs its content.

![The player in an ultrawide window in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/16d6de285f6ce4e8bad9fa5416b81d8c315dbfc10a72cf9d967700d30af5e8ae/package/music-player/asset/readme/desktop-player-ultrawide-light.avif)

![The player in an ultrawide window in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/9bbbe3e2f4cc834a8e0d49924d4ca98c019b536419e588be859bf253ba9fbdd8/package/music-player/asset/readme/desktop-player-ultrawide-dark.avif)

![Search in an ultrawide window in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/313a6f936a7bff2e51497f6f23bdaf42b5089f0d3710b0836f8808772911277e/package/music-player/asset/readme/desktop-search-ultrawide-light.avif)

![Search in an ultrawide window in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/c26f1aa620aee703c39b7287441fbb7606945ffc5ebe4d82cbbe17932e047bd2/package/music-player/asset/readme/desktop-search-ultrawide-dark.avif)

#### A portrait monitor

At 1440 by 2560 the window is tall,
each pane keeps half its width,
and the folder list shows many letters at once.
The deck is narrow enough that the mode control falls back to a two by two block,
where a folder name wider than its cell is shortened with an ellipsis in its middle.

![The player on a portrait monitor in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/e856d25b32fbaa54e8e111df5522ae16640aefcabbfdf5f697bf1f27aedae592/package/music-player/asset/readme/desktop-player-portrait-light.avif)

![The player on a portrait monitor in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/983cdcd45bed36899251c66e400874665e1cccfefc7c80ef193dc232c158debd/package/music-player/asset/readme/desktop-player-portrait-dark.avif)

![Search on a portrait monitor in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/ba3ecbb3e147d5ea70cfff890938ac2e9e15a39a5706407232151c25e70bc92c/package/music-player/asset/readme/desktop-search-portrait-light.avif)

![Search on a portrait monitor in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/64f1cd5694755e3a0728efea23a1b099e2c7027d62c47bd38f07493d13610ddb/package/music-player/asset/readme/desktop-search-portrait-dark.avif)

#### The smallest window

At the smallest width the app allows,
360 pixels,
one pane remains,
and the mode control falls back to one mode per row.
The Open folder button keeps its icon only here,
which is what lets the folder title show whole.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/c2522f05f58bb2b73ee3712ca8146cca94c075154ad024278c979422f61a35f3/package/music-player/asset/readme/desktop-player-smallest-light.avif" width="360" alt="The smallest window in light appearance, with the track list and the deck"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/56f4a7edb82278d11bca6b438e4b557ac9d3f6fc22bdaaf6d3390546f8b3341c/package/music-player/asset/readme/desktop-player-smallest-dark.avif" width="360" alt="The smallest window in dark appearance, with the track list and the deck">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/a8ac3738795f7e8a3b654eeee05c12aca7439cd773b8db8cd68330d12dcf407d/package/music-player/asset/readme/desktop-search-smallest-light.avif" width="360" alt="Search results in the smallest window, in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/0792c4ad23ab8374c043e6cc2b7c4f897253f41ae0393c95cbb785abb7ff8c7f/package/music-player/asset/readme/desktop-search-smallest-dark.avif" width="360" alt="Search results in the smallest window, in dark appearance">

#### The accent colour

Only the accent differs between these three views of the same library,
so the playing row's fill,
the selection and the check mark follow the accent while the canvas stays white.
The three accents are the baseline `#4E5E8B`,
`#2563EB` and `#0F766E`.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/3eb18377e1aa246ddeabce587f6f16332783d31352ecf4aa29533a22b449420f/package/music-player/asset/readme/desktop-library-two-pane-light.avif" width="330" alt="The two-pane window with the baseline accent #4E5E8B"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/6738cf77a92200f375b73b1320eb9eaf4431fc3118823d06668e040049647807/package/music-player/asset/readme/desktop-library-two-pane-light-2563EB.avif" width="330" alt="The two-pane window with the blue accent #2563EB"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/1b9ffb7cb113d3db3ca9969670765f076461fd894a353d2d3fa980f17efa771c/package/music-player/asset/readme/desktop-library-two-pane-light-0F766E.avif" width="330" alt="The two-pane window with the teal accent #0F766E">

#### A track outside every folder

The template editor over a library whose files all lie loose at its root:
the Folder field of the example track reads None for this track,
while its title,
file name,
extension and path keep their values.

![The Track rows editor over loose files, light appearance](https://monochromatic-lfs.aquaticat.workers.dev/f3e5f8de03b8a0d6253912efc9c5b3cf556bc9d509766e7642e818d3b6f639b6/package/music-player/asset/readme/desktop-template-none-two-pane-light.avif)

![The Track rows editor over loose files, dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/ae526478cec6e0153cd9598b74b9eb8b35b76a8209491b12b4981b910d0c81d2/package/music-player/asset/readme/desktop-template-none-two-pane-dark.avif)

### The Android app

The main Android device is the Fold,
whose cover display shows every view.
Its inner display,
a 360 dp phone,
that phone in landscape and the Fold half open in tabletop posture each add the player and Search.

#### The cover display

On the closed foldable the app draws one pane:
the track list above the deck,
with the folder button in the header.
Rows sit under their subfolder headings with a track count,
each row shows its duration and its true peak,
and the playing track carries bold text and a soft fill.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/99eeb3a57729a23c525a0db86f487694af1c201b56963d72ba56f73ad6afd8c3/package/music-player/asset/readme/android-library-fold-cover-light.avif" width="360" alt="The cover display in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/8e8067983dd86b3870d726395982ff626acda2dc2a4283bd5d4e3e58a90d2f63/package/music-player/asset/readme/android-library-fold-cover-dark.avif" width="360" alt="The cover display in dark appearance, with a track playing">

The folder button opens the folder list in place of the track list,
with the letter rail on the left and the selected folder underlined,
while the deck stays in view.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/49513984fa7a1b9d34bb1fdc0a0aa67329cd3cc8d89fe67be769f9a47354073a/package/music-player/asset/readme/android-folders-fold-cover-light.avif" width="360" alt="The folder list on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/490db2dccdd825131cd11d244e7fdcb091a138623b5dd2700b21c42fe1b5063d/package/music-player/asset/readme/android-folders-fold-cover-dark.avif" width="360" alt="The folder list on the cover display in dark appearance">

Paused,
the deck's centre control becomes Play and the playing row keeps its fill.

<img src="asset/readme/android-paused-fold-cover-light.avif" width="360" alt="The paused deck on the cover display in light appearance"> <img src="asset/readme/android-paused-fold-cover-dark.avif" width="360" alt="The paused deck on the cover display in dark appearance">

The mode control marks the selected mode with a check mark,
and the Shuffle segment carries the folder's name.

<img src="asset/readme/android-mode-shuffle-folder-fold-cover-light.avif" width="360" alt="Shuffle the folder selected on the cover display in light appearance"> <img src="asset/readme/android-mode-shuffle-folder-fold-cover-dark.avif" width="360" alt="Shuffle the folder selected on the cover display in dark appearance">

#### The row menu on the cover display

The menu opens on a long press of the playing row,
with Play,
Start shuffle from here,
File details,
Show in file manager,
Copy filename and Move to trash,
each with its underlined access letter,
and Move to trash in red with its trash icon.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/fca956417fb0c8ef7398f8c9a1868640a1d04f65a3582edc483b98118e754897/package/music-player/asset/readme/android-menu-fold-cover-light.avif" width="360" alt="The row menu on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/e7ecb6a0cfc9a971004a01dd6a7edd77e13e85df296b95f9aa4f3146e075064b/package/music-player/asset/readme/android-menu-fold-cover-dark.avif" width="360" alt="The row menu on the cover display in dark appearance">

File details reports the file's name,
its size and the folders above it.

<img src="asset/readme/android-details-fold-cover-light.avif" width="360" alt="The file details notice on the cover display in light appearance"> <img src="asset/readme/android-details-fold-cover-dark.avif" width="360" alt="The file details notice on the cover display in dark appearance">

Move to trash asks the platform's own confirmation,
then takes the row out of the folder and offers Undo.

<img src="asset/readme/android-trash-fold-cover-light.avif" width="360" alt="The Undo message after Move to trash on the cover display in light appearance"> <img src="asset/readme/android-trash-fold-cover-dark.avif" width="360" alt="The Undo message after Move to trash on the cover display in dark appearance">

#### Search on the cover display

Search is its own page:
one header with Back,
the query and Clear,
then results with their glyph discs and the matching text highlighted.
The keyboard was closed before the capture,
so the results fill the display.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/ee112f8b28a8f054f6910240043f7a3ce9db254f2a2ff3abb8685a350dc4845a/package/music-player/asset/readme/android-search-fold-cover-light.avif" width="360" alt="Search results on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/89b1b012ee8d63d52bf6428c42ecc5287f542e46195b290b44c4676b146137e2/package/music-player/asset/readme/android-search-fold-cover-dark.avif" width="360" alt="Search results on the cover display in dark appearance">

A query that matches nothing says so,
with the query in its headline.

<img src="asset/readme/android-search-none-fold-cover-light.avif" width="360" alt="Search with no results on the cover display in light appearance"> <img src="asset/readme/android-search-none-fold-cover-dark.avif" width="360" alt="Search with no results on the cover display in dark appearance">

#### Settings on the cover display

Settings lists the two templates with a preview line each,
the Auto-play on select switch under the Playback heading,
the Text size group,
and the Licenses row under the About heading.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/7e0148bdebc21fe389406e7a538e148eb80010bcda7f3edb3c9901d390885c08/package/music-player/asset/readme/android-settings-fold-cover-light.avif" width="360" alt="Settings on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/af1e5becfb8cf558ab41481c9b90cae95797e72d8cd31145e15bae3598451e26/package/music-player/asset/readme/android-settings-fold-cover-dark.avif" width="360" alt="Settings on the cover display in dark appearance">

The Licenses row opens the notices the app carries.

<img src="asset/readme/android-licenses-fold-cover-light.avif" width="360" alt="The Licenses page on the cover display in light appearance"> <img src="asset/readme/android-licenses-fold-cover-dark.avif" width="360" alt="The Licenses page on the cover display in dark appearance">

#### A track outside every folder on Android

The same template editor over a library of loose files only,
where the Folder field reads None for this track.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/aae51c3ec7edc5fc35d07fd34cc85eba0126de4a163df27ca0ed3bc460e9232c/package/music-player/asset/readme/android-template-none-fold-cover-light.avif" width="360" alt="The template editor over loose files on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/ce5d01b26c9bcafbf2fb493700aaa86fba11e750fa26c986509c5eb0b2888f92/package/music-player/asset/readme/android-template-none-fold-cover-dark.avif" width="360" alt="The template editor over loose files on the cover display in dark appearance">

#### Before the music permission

The first launch asks for audio access before the library is read,
and a device whose music permission is refused says so and offers to open a folder instead.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/d49e7716e7b9cd35b8cbfc85bcb1700771fc7781a2fc1e494b73143421e6253b/package/music-player/asset/readme/android-empty-fold-cover-light.avif" width="360" alt="The first-run pane on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/394fc8dcc55f1c393c0a6928325d08946fa18ea16bc0aaf7bf2d9ed616bf7570/package/music-player/asset/readme/android-empty-fold-cover-dark.avif" width="360" alt="The first-run pane on the cover display in dark appearance">

#### The media card

The playback session is what the platform draws its media card from:
the notification shade holds the card above the other notifications,
and the lock screen shows it on its own.
Both captures keep only the card,
which the platform reports as one node of its own,
and the platform draws it in its own container colour,
so the light and dark files of the card are the same picture.

<img src="asset/readme/android-notification-fold-cover-light.avif" width="334" alt="The media card in the notification shade"> <img src="asset/readme/android-lock-screen-fold-cover-light.avif" width="334" alt="The media card on the lock screen">

#### The inner display

Unfolded,
the left pane holds the folder list with the deck beneath it,
and the right pane holds the selected folder's tracks under their subfolder headings.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/cfbd1d4c1e23bac632bd6843cd613ee77de706bb4e09f5256f174d352c08a06f/package/music-player/asset/readme/android-player-fold-inner-light.avif" width="500" alt="The Fold's inner display in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/69f667cf8be09c67dac0f61b2b50e8fd1842b63618ba13eaaf89d96c0e79ac22/package/music-player/asset/readme/android-player-fold-inner-dark.avif" width="500" alt="The Fold's inner display in dark appearance, with a track playing">

Search opens as its own page here too.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/9a9be406febd17070f3488f02b0a859d16e8133a6cb9c620c79a57630103d6ee/package/music-player/asset/readme/android-search-fold-inner-light.avif" width="500" alt="Search on the Fold's inner display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/f526c72d6464e97f2228f2b61d60980703029d7cfd0cc8cbdba1e8699843eddc/package/music-player/asset/readme/android-search-fold-inner-dark.avif" width="500" alt="Search on the Fold's inner display in dark appearance">

#### A 360 dp phone

A 360 dp phone shows the cover layout in one pane,
with the deck under the track list.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/48dfe9492d14dd75fed515eedbc42dce3dba865e6927060de2f9ab88477ff9a7/package/music-player/asset/readme/android-player-phone-360-light.avif" width="360" alt="The 360 dp phone in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/437df85b464dc2b5343fa308566743d1dabf01909e80799f9230abd69377d8fd/package/music-player/asset/readme/android-player-phone-360-dark.avif" width="360" alt="The 360 dp phone in dark appearance, with a track playing">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/75a756452265c403ea5b7ef5ad2e0485b52dcb0859743e828ddcca91ab9d02e1/package/music-player/asset/readme/android-search-phone-360-light.avif" width="360" alt="Search on the 360 dp phone in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/6d3ffd93249095933e11f8ddfa870880c2df96a4ce31ac3c3b97a1d0a2c4794d/package/music-player/asset/readme/android-search-phone-360-dark.avif" width="360" alt="Search on the 360 dp phone in dark appearance">

#### A phone in landscape

Turned on its side,
the phone is 640 dp wide,
so the app draws its two panes.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/93033d56cf700fab999ce34dca24b0a41badea4bf0d666a52d38bf0968c040d7/package/music-player/asset/readme/android-player-phone-landscape-light.avif" width="500" alt="The phone in landscape in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/ad7b539dfa3628742af7e240bc242b12e8065d15003a2775f207818618f32cd5/package/music-player/asset/readme/android-player-phone-landscape-dark.avif" width="500" alt="The phone in landscape in dark appearance, with a track playing">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/646f5b1d7b614ec4e1524c69c0dd90482b2ff7cae20d407088f42fb760e092c7/package/music-player/asset/readme/android-search-phone-landscape-light.avif" width="500" alt="Search on the phone in landscape, in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/6e956eecbe9f834679be5a49c15a5c19cd1bbced6ce521ff11181e02bb52dc87/package/music-player/asset/readme/android-search-phone-landscape-dark.avif" width="500" alt="Search on the phone in landscape, in dark appearance">

#### The Fold in tabletop posture

Half open,
the Fold keeps both panes,
and only the row whose text would touch the hinge moves:
the row hops past the band whole,
with the rows after it,
so a strip at the hinge stays empty.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/81104e21b3103abee142d3e4e7ee73b8925bb621cc84f5f8c1a3d636520d156b/package/music-player/asset/readme/android-player-fold-tabletop-light.avif" width="500" alt="The Fold in tabletop posture in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/4b847da370ad983c8e61e87b5b968a98eda05f08f61f606be103e037c84aafc8/package/music-player/asset/readme/android-player-fold-tabletop-dark.avif" width="500" alt="The Fold in tabletop posture in dark appearance, with a track playing">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/277d895608b85908f016564e0348accfad2b04f742bb14820d81465654ca44ac/package/music-player/asset/readme/android-search-fold-tabletop-light.avif" width="500" alt="Search on the Fold in tabletop posture, in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/ad48f471407907c5da3f999f6246c6b14a68ef0f60393a3280bca8f8b1c005e4/package/music-player/asset/readme/android-search-fold-tabletop-dark.avif" width="500" alt="Search on the Fold in tabletop posture, in dark appearance">

## What works today

Version `0.1.14` ships a Slint desktop application and a Jetpack Compose Android application.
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

The deck shows a play control while the track is paused,
and the playing row stays selected.

![The paused deck in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/9af750f12e4c112d86b739637a829444c060e09a5513555eb7389e3c55fb5c4a/package/music-player/asset/readme/desktop-paused-two-pane-light.avif)

![The paused deck in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/48550f6ba8c8c05de33546870cfcf8990023e869d9d95e22e2df23684f5bba4a/package/music-player/asset/readme/desktop-paused-two-pane-dark.avif)

The mode control marks the selected mode with a check mark and a filled segment.
Repeat:

![Repeat selected in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/10dda047d906b3221354031be0c832cb47218bcf8b35edefa51967b014632a21/package/music-player/asset/readme/desktop-mode-repeat-two-pane-light.avif)

![Repeat selected in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/f2929923a2ef88e67d7acdb72440b857306e6d4bc83e76ac8cdbae48ab3844cd/package/music-player/asset/readme/desktop-mode-repeat-two-pane-dark.avif)

Shuffle the folder,
whose segment carries the folder's name:

![Shuffle the folder selected in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/83f16efe83c7c89f32968f28f1ea005c39fddf7cdc01f07c4cf6afef71a1f5f7/package/music-player/asset/readme/desktop-mode-shuffle-folder-two-pane-light.avif)

![Shuffle the folder selected in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/f27b47936244c3aef98d03bf954724720b65d9fcb2c805a259724f8588fa7b0b/package/music-player/asset/readme/desktop-mode-shuffle-folder-two-pane-dark.avif)

Shuffle all:

![Shuffle all selected in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/cc6ddee04ff1abc34f915a1fcf5ac68d977fd2b9daf3c2249affe5d9853bd58a/package/music-player/asset/readme/desktop-mode-shuffle-all-two-pane-light.avif)

![Shuffle all selected in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/cbb3d866a56580f2fc6e16bf47f28d3c8443626dd9e8a184f6fee31b4dba4e5d/package/music-player/asset/readme/desktop-mode-shuffle-all-two-pane-dark.avif)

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
the latest one is `music-player-v0.1.14`.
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
