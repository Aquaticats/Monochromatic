# Music Player

Open your music folder and start listening.
Music Player uses your folder names and filenames as the library.
It needs no tags,
server or import step.

[Download Music Player 0.1.20][release] for Windows,
macOS,
Linux or Android.
The app is under active development and the downloads are pre-releases.
See [which file to install](#install) or [build from source](#build-from-source).

[release]: https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.1.20

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://monochromatic-lfs.aquaticat.workers.dev/7e8fa6c3d9a635e5583cb302e57fe8ab55fe55f71dc92b4ac385940d02d05122/package/music-player/asset/readme/desktop-library-two-pane-dark.avif">
  <img src="https://monochromatic-lfs.aquaticat.workers.dev/be64aa5b153408879042c35f5071fc3653dac353853d6c53a62343f0755f30eb/package/music-player/asset/readme/desktop-library-two-pane-light.avif" width="620" align="top" alt="The two-pane desktop window with a track playing">
</picture>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://monochromatic-lfs.aquaticat.workers.dev/5edfcc149180d358e56d27b4832402ef66215f7fc207db422f62e2d65fa75333/package/music-player/asset/readme/android-library-fold-cover-dark.avif">
  <img src="https://monochromatic-lfs.aquaticat.workers.dev/24d87c851563124e32b9949908214368a5a95ef46a39f94609e15194fcd899d0/package/music-player/asset/readme/android-library-fold-cover-light.avif" width="360" align="top" alt="The cover display of a folded phone with a track playing">
</picture>

## Highlights

- The [playback deck](#the-playing-folder-and-track) lets you jump back to the playing folder or track.
  Long names wrap before the player shortens them.
- [Search](#search) ranks folders and tracks in one list,
  and answers while a scan is still adding tracks.
- Every track's true peak is measured automatically,
  and [playback](#playback) only ever attenuates,
  to a ceiling of `-1 dBTP`.
- Both apps follow your system colours by default.
  [Invert theme](#appearance) lets you keep the player dark when the rest of the screen is light,
  or the other way around.
- Nearly every action has a [keyboard shortcut](#track-menu-and-keyboard),
  and the desktop draws the key on each control it triggers.
- One behaviour on two platforms:
  a [desktop application](#the-desktop-app) for Linux,
  macOS and Windows,
  and an Android app whose panes follow the window from a phone to an open foldable.

## Gallery

These screenshots show Music Player on Linux and on Android emulators.
The music library uses generated audio and invented names,
including Japanese,
Chinese and Korean titles,
folders of different lengths and tracks outside any folder.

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

![The copy notice in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/d40ce82a9b57a9fd5470bf4147bf80faa3e0273049ef12b27f5adb5cb2b3e0f8/package/music-player/asset/readme/desktop-copy-two-pane-light.avif)

![The copy notice in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/eef21db969502c1dde8e078a2f01c23acf70d740da30c5a2c54d2340327b8d7a/package/music-player/asset/readme/desktop-copy-two-pane-dark.avif)

File details reports the file's name,
its size and the folders above it.

![The file details notice in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/260c3ff253c7ad17c840e772eb8b149620545ed761c3958cc2485d5d631f0fc1/package/music-player/asset/readme/desktop-details-two-pane-light.avif)

![The file details notice in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/8102f72e3554700d0535a6ecc88f29b81d11ebbc77d9b0071605784c71e1c07a/package/music-player/asset/readme/desktop-details-two-pane-dark.avif)

Move to trash moves the file to the system trash,
leaves the folder one track short and offers Undo;
the deck stops,
because the track it played is gone.

![The Undo message after Move to trash in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/29b5efd637d3fa8d2625b0a6d65a1d626f3d9897e70a00861c068a4c226ab96b/package/music-player/asset/readme/desktop-trash-two-pane-light.avif)

![The Undo message after Move to trash in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/62f60a08ba9bd12e295967cf808b9a78653bb2af982f30d12ed450529d533c5a/package/music-player/asset/readme/desktop-trash-two-pane-dark.avif)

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

![Search with no results in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/8b21855565b6b4dc2aab1c76855251851d33237bad1f457a9c6a58a8adb8a6b6/package/music-player/asset/readme/desktop-search-none-two-pane-dark.avif)

#### Settings and templates

The Track rows template is selected when Settings opens,
and its editor,
a preview from the open library and the list of insertable fields fill the second pane.
Under Playback you can turn off **Auto-play on select**.
Under Appearance you can invert the theme or expand **Text size** to adjust pane titles,
group heading letters,
folder names and track titles.

![Settings with the Track rows template, in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/20b2a7be44dbd046df399fef3e43e18e1edea0a497313c4102ad355cf69ec8f5/package/music-player/asset/readme/desktop-settings-two-pane-light.avif)

![Settings with the Track rows template, in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/8ff9930b1fd91d2d4d43faa4dd7721066c281b605a759578fea1a055845edc4e/package/music-player/asset/readme/desktop-settings-two-pane-dark.avif)

Select **Licenses** to read the notices in the right pane while keeping the settings list in view.
The command `music-player --licenses` prints the same notices.

![The Licenses page in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/4abc12859c678620ebcb4a3ecb7e04f8c40215c9c5bbc5c3070eb5605c2041de/package/music-player/asset/readme/desktop-licenses-two-pane-light.avif)

![The Licenses page in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/e11694914d41bb2272b1f54c0fba9882a0576138990ad1145cddcffcf3952c4b/package/music-player/asset/readme/desktop-licenses-two-pane-dark.avif)

A window too narrow for two panes opens a template as a page of its own,
with the same preview,
template field and field list.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/178b4af189cd25a63358da8f3375664cb09d5202eab89fd34c6b0dddea09ec67/package/music-player/asset/readme/desktop-editor-narrow-light.avif" width="443" alt="The template editor page of the narrow window in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/fe84c5b11be9fc29db886d766b517cde1a3a0bfcc94a4d99482074f0fbca51de/package/music-player/asset/readme/desktop-editor-narrow-dark.avif" width="443" alt="The template editor page of the narrow window in dark appearance">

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

<img src="https://monochromatic-lfs.aquaticat.workers.dev/2428d0f42e7e10005af4fe349fd14f8edc4c952c4ba86f85fe76f69e3ff36151/package/music-player/asset/readme/desktop-player-narrow-light.avif" width="443" alt="The narrow window in light appearance, with the track list and the deck"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/a19960401a7e4bf9908e758c92bc6d1526a50742e80b73b872d0c717d67f0e3c/package/music-player/asset/readme/desktop-player-narrow-dark.avif" width="443" alt="The narrow window in dark appearance, with the track list and the deck">

The folder button opens the folder list in place of the track list,
and the deck stays in view.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/8490188060b1f75ffb87faa7b8a2d5fa7c2813fee7880821f2b9ae61681e7a28/package/music-player/asset/readme/desktop-folders-narrow-light.avif" width="443" alt="The narrow window in light appearance, with the folder list open"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/79ad98915061441ecd32d6533969a7662c34a7b7ee4728dee0d25291ce82e061/package/music-player/asset/readme/desktop-folders-narrow-dark.avif" width="443" alt="The narrow window in dark appearance, with the folder list open">

Search takes the whole window here.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/805d9003de4d7a13228364a7d4b194e736e829bda21f2f810e1eb9eafad33604/package/music-player/asset/readme/desktop-search-narrow-light.avif" width="443" alt="Search results in the narrow window, in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/ab0e4cfb00a314eaec2e6440a9875c261908cf09c5fe8e81d60027d89c95f67d/package/music-player/asset/readme/desktop-search-narrow-dark.avif" width="443" alt="Search results in the narrow window, in dark appearance">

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

![Search on a portrait monitor in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/458340282b8c0adfc0c488aac8ab65f989290bc2d6533f95ed45c86cedfa5caa/package/music-player/asset/readme/desktop-search-portrait-dark.avif)

#### The smallest window

At the smallest width the app allows,
360 pixels,
one pane remains,
and the mode control falls back to one mode per row.
The Open folder button keeps its icon only here,
which is what lets the folder title show whole.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/5c02ee858af3b2071e81d11a91eab493ceb7d46f73f4e8ed1e16846fa8d471ce/package/music-player/asset/readme/desktop-player-smallest-light.avif" width="360" alt="The smallest window in light appearance, with the track list and the deck"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/418d82f8db716761d3f091904e250270ffc4a1c4d9f05f36f595171b056d6838/package/music-player/asset/readme/desktop-player-smallest-dark.avif" width="360" alt="The smallest window in dark appearance, with the track list and the deck">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/b28525cb155b1bef2e68dad66640d9feaac9f89ca625c8f17c6226eb03783c93/package/music-player/asset/readme/desktop-search-smallest-light.avif" width="360" alt="Search results in the smallest window, in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/d4a2037cc819640a7742f6e1475e98163c1626bbf307e684128ba4625fc3f08c/package/music-player/asset/readme/desktop-search-smallest-dark.avif" width="360" alt="Search results in the smallest window, in dark appearance">

#### The accent colour

Only the accent differs between these three views of the same library,
so the playing row's fill,
the selection and the check mark follow the accent while the canvas stays white.
The three accents are the baseline `#4E5E8B`,
`#2563EB` and `#0F766E`.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/be64aa5b153408879042c35f5071fc3653dac353853d6c53a62343f0755f30eb/package/music-player/asset/readme/desktop-library-two-pane-light.avif" width="330" alt="The two-pane window with the baseline accent #4E5E8B"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/777dbe1a9c1acb3e4c39e1087a78cde3ecef5ca3cda2bd9f474f6dd51c6b9420/package/music-player/asset/readme/desktop-library-two-pane-light-2563EB.avif" width="330" alt="The two-pane window with the blue accent #2563EB"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/f7826136bbf5e10aeb496146fd3c5273a0ab2cb8ee17d227eb2e0ad146ec01b6/package/music-player/asset/readme/desktop-library-two-pane-light-0F766E.avif" width="330" alt="The two-pane window with the teal accent #0F766E">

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

<img src="https://monochromatic-lfs.aquaticat.workers.dev/24d87c851563124e32b9949908214368a5a95ef46a39f94609e15194fcd899d0/package/music-player/asset/readme/android-library-fold-cover-light.avif" width="360" alt="The cover display in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/5edfcc149180d358e56d27b4832402ef66215f7fc207db422f62e2d65fa75333/package/music-player/asset/readme/android-library-fold-cover-dark.avif" width="360" alt="The cover display in dark appearance, with a track playing">

The folder button opens the folder list in place of the track list,
with the letter rail on the left and the selected folder underlined,
while the deck stays in view.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/a1a03c9217440ba670b90b52f6cc1aa94372fb2a04042ea3a9ed08527d3869b1/package/music-player/asset/readme/android-folders-fold-cover-light.avif" width="360" alt="The folder list on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/2d28571480f49da2c9cff33965369c84b7a2f4451861b6933023968df4402f2c/package/music-player/asset/readme/android-folders-fold-cover-dark.avif" width="360" alt="The folder list on the cover display in dark appearance">

Paused,
the deck's centre control becomes Play and the playing row keeps its fill.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/6ab1b271155350d39ce026072fcb03ae0c110fe8cc5ba019003b6a4127b6bb8b/package/music-player/asset/readme/android-paused-fold-cover-light.avif" width="360" alt="The paused deck on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/f0dc47b40b7edbeb308ba5e054d7f6a69bdf8e74ed27116767a5d66d2d81f162/package/music-player/asset/readme/android-paused-fold-cover-dark.avif" width="360" alt="The paused deck on the cover display in dark appearance">

The mode control marks the selected mode with a check mark,
and the Shuffle segment carries the folder's name.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/422b1ab1007c9ec5b56d33f1655d3cbe3671ece22ff8ec39d4b0a5d6915d750d/package/music-player/asset/readme/android-mode-shuffle-folder-fold-cover-light.avif" width="360" alt="Shuffle the folder selected on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/57b3b38c5c3908ace07f2fc4e170693fc321b8af7f4693be0e8f999ed460318f/package/music-player/asset/readme/android-mode-shuffle-folder-fold-cover-dark.avif" width="360" alt="Shuffle the folder selected on the cover display in dark appearance">

#### The row menu on the cover display

The menu opens on a long press of the playing row,
with Play,
Start shuffle from here,
File details,
Show in file manager,
Copy filename and Move to trash,
each with its underlined access letter,
and Move to trash in red with its trash icon.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/a8c184ab2982373b0a15165670e5cf60910865b279f10fcce1cd4617a37f807c/package/music-player/asset/readme/android-menu-fold-cover-light.avif" width="360" alt="The row menu on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/6a84db67ac35effcccf3ffdf657ab68cf59631c709416f813c59b576919294da/package/music-player/asset/readme/android-menu-fold-cover-dark.avif" width="360" alt="The row menu on the cover display in dark appearance">

File details reports the file's name,
its size and the folders above it.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/66dc4c23a2f2ea288f81e4899193e36e564cbc0dbc44a470c1a1c3983d6c5566/package/music-player/asset/readme/android-details-fold-cover-light.avif" width="360" alt="The file details notice on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/811201d348ecbc65658ba4b8b4b8cae7fdec01276fea0f5448afb56781740617/package/music-player/asset/readme/android-details-fold-cover-dark.avif" width="360" alt="The file details notice on the cover display in dark appearance">

Move to trash asks the platform's own confirmation,
then takes the row out of the folder and offers Undo.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/8754f9f292d4d78710682b88b1a99f6814db3128efd385e72f69ea29ef92777a/package/music-player/asset/readme/android-trash-fold-cover-light.avif" width="360" alt="The Undo message after Move to trash on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/c5e5176e72b751a384eaa9246a7a29ee78e3defacebf4633c024a8a08c63c46a/package/music-player/asset/readme/android-trash-fold-cover-dark.avif" width="360" alt="The Undo message after Move to trash on the cover display in dark appearance">

#### Search on the cover display

Search is its own page:
one header with Back,
the query and Clear,
then results with their glyph discs and the matching text highlighted.
The keyboard was closed before the capture,
so the results fill the display.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/68e5e504a31f7b45bb2d5367a34f6ae62d3f02e61cf03cf7ee5078436a7cfbdb/package/music-player/asset/readme/android-search-fold-cover-light.avif" width="360" alt="Search results on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/cd7787977e2d60896db7566589c99bcc4cd59adcc7af0af7561d75c5326c6721/package/music-player/asset/readme/android-search-fold-cover-dark.avif" width="360" alt="Search results on the cover display in dark appearance">

A query that matches nothing says so,
with the query in its headline.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/d116168db86e7bdb59c97f32f82a3e743114892280f0dca57bb7d1bd1e93e195/package/music-player/asset/readme/android-search-none-fold-cover-light.avif" width="360" alt="Search with no results on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/ff40f6d9977cf2625c9c62c1b410b2a53655b89c5b7ca82a8f0feb7ac9881333/package/music-player/asset/readme/android-search-none-fold-cover-dark.avif" width="360" alt="Search with no results on the cover display in dark appearance">

#### Settings on the cover display

Settings shows a preview of each template.
Playback holds **Auto-play on select** and Appearance holds **Invert theme**.
Android uses the phone's text size.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/e99957407f2da6f414bc90485ea605470e5587ba5245de179aebd1f1565bb408/package/music-player/asset/readme/android-settings-fold-cover-light.avif" width="360" alt="Settings on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/873906f0ce579dfcd0239479b2f386a33857b9bf86c14dfea2056ee7b62b0830/package/music-player/asset/readme/android-settings-fold-cover-dark.avif" width="360" alt="Settings on the cover display in dark appearance">

Tap **Licenses** under About to see the notices.
On this narrow display **Back** returns to Settings.
When two panes fit,
the notices open beside the list.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/6e37513d035877d2ac91fcccfe2e4ac73a11218ad1d291e1b4bd60ccd728cc4a/package/music-player/asset/readme/android-licenses-fold-cover-light.avif" width="360" alt="The Licenses page on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/76e98fe81102329e6967bec8c1070ad1996ab93d4f3b9648770c9735e199b8c1/package/music-player/asset/readme/android-licenses-fold-cover-dark.avif" width="360" alt="The Licenses page on the cover display in dark appearance">

#### A track outside every folder on Android

The same template editor over a library of loose files only,
where the Folder field reads None for this track.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/2aba655746dcfbf3e67512f2e19e6956009402ebaafdd38cb9d0ac06ef2777fa/package/music-player/asset/readme/android-template-none-fold-cover-light.avif" width="360" alt="The template editor over loose files on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/65b21cef020380954cefec5f7f1d83b4b4023a6b9734cd5e27be2fb2bc53f44c/package/music-player/asset/readme/android-template-none-fold-cover-dark.avif" width="360" alt="The template editor over loose files on the cover display in dark appearance">

#### Before the music permission

The first launch asks for audio access before the library is read,
and a device whose music permission is refused says so and offers to open a folder instead.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/cbb729e6b45d9e9eeca94ae6e8794b0684095eaa9ac58e460060125a8e6f24f4/package/music-player/asset/readme/android-empty-fold-cover-light.avif" width="360" alt="The first-run pane on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/99e2d06f8a85d242701e53498d4dcbce7fea833d2d8b852e09492c057b0b2dbf/package/music-player/asset/readme/android-empty-fold-cover-dark.avif" width="360" alt="The first-run pane on the cover display in dark appearance">

#### The media card

The playback session is what the platform draws its media card from:
the notification shade holds the card above the other notifications,
and the lock screen shows it on its own.
Both captures keep only the card,
which the platform reports as one node of its own,
and the platform draws it in its own container colour,
so the light and dark files of the card are the same picture.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/1e7d4b88972c04551026a830dea641cb7e22272f1b62c5f20a22e31dd042d74d/package/music-player/asset/readme/android-notification-fold-cover-light.avif" width="334" alt="The media card in the notification shade"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/2280d1b2854ae521eda10c19494869d04f53e99036e1b3f3f941bc2c5d8390a6/package/music-player/asset/readme/android-lock-screen-fold-cover-light.avif" width="334" alt="The media card on the lock screen">

#### The inner display

Unfolded,
the left pane holds the folder list with the deck beneath it,
and the right pane holds the selected folder's tracks under their subfolder headings.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/1a1477db6f2343c7a40f6c98a74f3b2ec11515e56ebb593c933e008baa96e8fc/package/music-player/asset/readme/android-player-fold-inner-light.avif" width="500" alt="The Fold's inner display in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/dbd5460b5474cd254b4ff20496081ec02505fb96d9da76be20f35da016a935be/package/music-player/asset/readme/android-player-fold-inner-dark.avif" width="500" alt="The Fold's inner display in dark appearance, with a track playing">

Search opens as its own page here too.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/f2a387b12b3717247006315d7c327057877a5eefcb3e4c4bac533041c1cee133/package/music-player/asset/readme/android-search-fold-inner-light.avif" width="500" alt="Search on the Fold's inner display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/de2c66099a4fa2b5d2f300930c9502378d113692c0005032c1ffc5238dfc963c/package/music-player/asset/readme/android-search-fold-inner-dark.avif" width="500" alt="Search on the Fold's inner display in dark appearance">

#### A 360 dp phone

A 360 dp phone shows the cover layout in one pane,
with the deck under the track list.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/81f56cd139fe09e5693af3fc5f4c4df0940d1fa88fd7722f874c5a63e1efca7d/package/music-player/asset/readme/android-player-phone-360-light.avif" width="360" alt="The 360 dp phone in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/3c344786fcfb5d38bfdf5bd53079d0ed3b162bc9b71095ad1e504b976f308074/package/music-player/asset/readme/android-player-phone-360-dark.avif" width="360" alt="The 360 dp phone in dark appearance, with a track playing">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/56749bd9148d970d8b752708ba93c5823285022b836b2a361b6a64b6be29cd42/package/music-player/asset/readme/android-search-phone-360-light.avif" width="360" alt="Search on the 360 dp phone in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/4f0c20c3a9888d01256680c61d38027f2bb66c7cbedfb5b650972896fadd9f64/package/music-player/asset/readme/android-search-phone-360-dark.avif" width="360" alt="Search on the 360 dp phone in dark appearance">

#### A phone in landscape

Turned on its side,
the phone is 640 dp wide,
so the app draws its two panes.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/29f89b194ea9ca47de1a5a9beb030399db47ff410a372a11d86e3df7468f1a71/package/music-player/asset/readme/android-player-phone-landscape-light.avif" width="500" alt="The phone in landscape in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/0ea0c9b0cb0f716da3c3ccd8476b3784cc3d25e9f29fca46021ce025429922ce/package/music-player/asset/readme/android-player-phone-landscape-dark.avif" width="500" alt="The phone in landscape in dark appearance, with a track playing">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/7502a177d8a6cbe8f3c8e77f8fe257a806598edb4508c05707608ba569ad9660/package/music-player/asset/readme/android-search-phone-landscape-light.avif" width="500" alt="Search on the phone in landscape, in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/111810bb68f95936997fa099077c6b5d58623040c50ee18b335bf4d4acda4671/package/music-player/asset/readme/android-search-phone-landscape-dark.avif" width="500" alt="Search on the phone in landscape, in dark appearance">

#### The Fold in tabletop posture

Half open,
the Fold keeps both panes,
and only the row whose text would touch the hinge moves:
the row hops past the band whole,
with the rows after it,
so a strip at the hinge stays empty.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/878b37e334aea295ad9888d753d0c0f065f03b8d38d64544aff0eb3f986b7402/package/music-player/asset/readme/android-player-fold-tabletop-light.avif" width="500" alt="The Fold in tabletop posture in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/2ac25437793e622172c81f995f47d5d8549508346f82abe346ee4e61e7d9190e/package/music-player/asset/readme/android-player-fold-tabletop-dark.avif" width="500" alt="The Fold in tabletop posture in dark appearance, with a track playing">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/1ce538270c6d266862dc6c9e0bde3129c18602de7f6d2784fe155337a27788f4/package/music-player/asset/readme/android-search-fold-tabletop-light.avif" width="500" alt="Search on the Fold in tabletop posture, in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/85d8dbf1fa79880373dcf0b27b235fad4ba79f764159f74fc464cadcf9e0d45c/package/music-player/asset/readme/android-search-fold-tabletop-dark.avif" width="500" alt="Search on the Fold in tabletop posture, in dark appearance">

## What works today

The [desktop and Android downloads][release] share the same folder-based library model,
playback controls and true-peak policy.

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

### The playing folder and track

The deck shows **folder / track**.
Select the folder to find it in the library or the title to jump to the playing track.
Both lines of a wrapped name respond to the same action.

The names share the available width.
A short folder leaves more room for the title,
and a short title leaves more room for the folder.
If a single line would hide text,
either name can wrap to a second line.
The player prefers breaks between words,
including where the capital letters divide `summerNightRecordings`.
When a name still runs out of room,
a middle ellipsis keeps both ends visible so you can tell versions apart.
Screen readers get the full names.

The slash has equal space on each side,
measured from the visible letters.
On desktop a second line grows the deck upwards.
Android reserves the second line so the controls stay in place as tracks change.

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
The selected button centers its check and label together.
The others center their labels alone.
When the mode changes,
the two affected labels slide as their checks fade.
Button edges and the cut in a long name stay put.

The deck shows a play control while the track is paused,
and the playing row stays selected.

![The paused deck in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/57bb7404950b4f59f60bba068e8c8a6e10977107641a77808dc2fd00d76982b0/package/music-player/asset/readme/desktop-paused-two-pane-light.avif)

![The paused deck in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/48550f6ba8c8c05de33546870cfcf8990023e869d9d95e22e2df23684f5bba4a/package/music-player/asset/readme/desktop-paused-two-pane-dark.avif)

The mode control marks the selected mode with a check mark and a filled segment.
Repeat:

![Repeat selected in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/10dda047d906b3221354031be0c832cb47218bcf8b35edefa51967b014632a21/package/music-player/asset/readme/desktop-mode-repeat-two-pane-light.avif)

![Repeat selected in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/f2929923a2ef88e67d7acdb72440b857306e6d4bc83e76ac8cdbae48ab3844cd/package/music-player/asset/readme/desktop-mode-repeat-two-pane-dark.avif)

Shuffle the folder,
whose segment carries the folder's name:

![Shuffle the folder selected in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/83f16efe83c7c89f32968f28f1ea005c39fddf7cdc01f07c4cf6afef71a1f5f7/package/music-player/asset/readme/desktop-mode-shuffle-folder-two-pane-light.avif)

![Shuffle the folder selected in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/b825e46b9652102d8baeecff943e8435b2dcc1f8ffcf27618f0c1f9e8965eb52/package/music-player/asset/readme/desktop-mode-shuffle-folder-two-pane-dark.avif)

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
Under Appearance,
Invert theme switches between following the system and using the opposite theme.
On desktop,
expand Text size to see the size controls.
Under About,
select Licenses to read the notices.
In a wide window the list stays on the left and the notices appear on the right.
In a narrow window Back returns from the notices to the list.
The page is drawn on the one canvas colour,
pure white in light and pure black in dark.

### Appearance

Both apps follow the operating system's light or dark setting by default.
With Invert theme on,
a system change to light turns the player dark and vice versa.
The preference survives a restart.
The Settings icons use fixed colors by category.
The player derives its palette from the system accent in OKLCH (D108),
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
It measures other tracks in a background sweep.
For a selected track,
the desktop normally samples long audio and scans short audio in full.
If Symphonia cannot play HE-AAC in MP4,
the desktop can use [an installed FFmpeg](desktop-app/README.md#play-an-he-aac-file).
That decoder streams the track once to measure its peak and leaves the original file unchanged.
Linux remembers accepted "Cannot play a file" notifications across restarts
until the file changes or decodes successfully.
The row still marks a failed file.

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
The `music-player-windows-tests` action runs the suite on GitHub's Windows runners.
The release workflow runs it for each selected Windows target.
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

Open the [Music Player pre-release][release] and choose a file under **Assets**.
The filename includes the version and processor.
The same page provides [checksums](#verify-a-download) and license notices.

- Windows:
  `music-player-<version>-windows-x64.exe` and `music-player-<version>-windows-arm64.exe`.
  `music-player-<version>-windows-x64-gnu.exe` is the same source for x64 built with MinGW-w64 and GNU ld,
  without Microsoft's toolchain;
   it needs no Visual C++ runtime either.
- macOS:
   `music-player-<version>-macos-arm64.dmg`,
   for Apple silicon Macs only.
  Intel Macs are not supported.
- Linux:
   `music-player-<version>-linux-x64.tar.gz` and `music-player-<version>-linux-arm64.tar.gz`.
- Alpine Linux:
   `music-player-<version>-linux-musl-x64.tar.gz` and `music-player-<version>-linux-musl-arm64.tar.gz`.
  Use the `musl` build on Alpine 3.25 or newer.
  The regular Linux archives require glibc.
- Android:
  `music-player-<version>-android-arm64-v8a.apk` for phones,
  tablets and foldables (64-bit ARM),
  and `music-player-<version>-android-x86_64.apk` for x86_64 devices and emulators.
- License notices:
   `music-player-<version>-desktop-third-party-licenses.txt` and
   `music-player-<version>-android-third-party-licenses.txt`
  (see [Third-party licenses](#third-party-licenses)).

### What has been tested

The published Linux x64 and Android arm64 downloads were installed and checked on a Wayland desktop with PipeWire
and a Pixel 6 with text at 150%.
The [release record](../../doc/runbook/release-the-music-player.md) covers the installed apps and build checks.
Windows and Alpine builds run automated tests.
Alpine also gets a window and sound check in containers.
The macOS disk image passes a disk image verification step.
Interactive playback on Windows,
macOS,
Linux arm64 and physical Alpine machines remains unverified for this release.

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

### Application icons

The [play triangle](desktop-app/asset/icon.svg) has equal sides.
Its center of mass sits at the center of the square,
so the tip has a narrower margin than the vertical side.
The white outline has a transparent center and surround.
Android adaptive icons use a black background under the same outline,
and themed launchers can tint the monochrome layer.

Run `mise run //package/music-player/desktop-app:gen:icons` after changing the vector.
Commit the regenerated macOS and Windows icons and the legacy Android launcher PNGs.
Keep the matching path in [the Android vector](android-app/app/src/main/res/drawable/ic_stat_analysis.xml)
in sync for notifications and the adaptive foreground.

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

### The shared heading layout

Run `task-run //package/music-player/paired-text:test` to check line breaks,
spacing and shortening on both sides of the slash.
The [paired text library](paired-text/README.md) explains how to supply measurements from a renderer.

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

### Shared heading layout

[`paired-text`](paired-text) chooses where to wrap or shorten the two names and where to draw them.
The [Slint desktop app](desktop-app/README.md) and [Compose Android app](android-app/README.md)
measure the visible letters in their own fonts and keep each name independently selectable.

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
The apps share the true-peak meter,
gain math and deck heading layout.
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
- Change the rules for fitting two names in [`paired-text`](paired-text).
  Check the rendered result in both apps when changing font measurement or positioning.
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
