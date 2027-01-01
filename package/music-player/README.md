# Music Player

Open your music folder and start listening.
Music Player uses your folder names and filenames as the library.
It needs no tags,
server or import step.

[Download Music Player 0.2.0][release] for Windows,
macOS,
Linux or Android.
The app is under active development and the downloads are pre-releases.
See [which file to install](#install) or [build from source](#build-from-source).

[release]: https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.2.0

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://monochromatic-lfs.aquaticat.workers.dev/65b7f142a27c095ad8be27484e06872c58d251481151b73dafe3828c8e489756/package/music-player/asset/readme/desktop-library-two-pane-dark.avif">
  <img src="https://monochromatic-lfs.aquaticat.workers.dev/ae8cb01d62fc96393b2109f0dffa59729001031895a9da2dfd73cfd0f40123e7/package/music-player/asset/readme/desktop-library-two-pane-light.avif" width="620" align="top" alt="The two-pane desktop window with a track playing">
</picture>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://monochromatic-lfs.aquaticat.workers.dev/06a0bbe242025e1248b1bd7b03826abaa105d7ed2ae9caff3b6b43a79630862a/package/music-player/asset/readme/android-library-fold-cover-dark.avif">
  <img src="https://monochromatic-lfs.aquaticat.workers.dev/5c5d2c6a87fb68308ff61142ec14b270a3829096d86709b99b25fce0d8095be3/package/music-player/asset/readme/android-library-fold-cover-light.avif" width="360" align="top" alt="The cover display of a folded phone with a track playing">
</picture>

## Highlights

- The [playback deck](#the-playing-folder-and-track) lets you jump back to the playing folder or track.
  Long names wrap before the player shortens them.
- [Search](#search) ranks folders and tracks in one list the same way in both apps,
  and answers while a scan is still adding tracks.
- Every track's true peak is measured automatically,
  and [playback](#playback) only ever attenuates,
  towards a ceiling of `-1 dBTP`;
  the first play of a song whose level is not yet known starts at `-3 dB` and can go over it.
- Both apps follow your system colours by default.
  [Invert theme](#appearance) lets you keep the player dark when the rest of the screen is light,
  or the other way around.
- Nearly every action has a [keyboard shortcut](#track-menu-and-keyboard),
  and the desktop draws the key on each control it triggers.
- Use a single list on a phone or a narrow desktop window.
  Widen the window or unfold the phone to see folders and tracks side by side.

## Gallery

Jump to [desktop](#the-desktop-app),
[Android](#the-android-app),
[playback](#the-playing-folder-and-track),
[settings](#settings) or [installation](#install).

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
In a short window,
where the deck would leave less than two track rows in view above it,
a round button stands in its place and opens the deck over the list.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/96423806b5a9697dfc8c2956284ce311e3618d02f4dafec6c5e7a4a9e7866550/package/music-player/asset/readme/desktop-round-button-short-light.avif" width="370" alt="The round playback button in the short window in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/14424a19b3573445eaecae74607f24a327027789a0edeac1f5ce1b02c57d70db/package/music-player/asset/readme/desktop-round-button-short-dark.avif" width="370" alt="The round playback button in the short window in dark appearance, with a track playing">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/ba4d8b58883028641aec3ba97a1384e61be6aa6f66c7d496503a626af7743343/package/music-player/asset/readme/desktop-deck-open-short-light.avif" width="370" alt="The open deck over the track list in the short window in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/6f8e5ad6cf07cb138c786fa314bd15a3447e6b135b9e22a3e6040cf4679029cb/package/music-player/asset/readme/desktop-deck-open-short-dark.avif" width="370" alt="The open deck over the track list in the short window in dark appearance">


#### The library window

The playing track carries bold text,
a soft fill and a bar on its leading edge,
so it does not rely on colour alone.
Each row shows the title and duration.
The true peak appears when analysis finishes.
Subfolder headings include track counts.
The line under the deck's title comes from the Playing track template,
and the mode control sits under the seek bar.

![The two-pane window in light appearance, with a track playing](https://monochromatic-lfs.aquaticat.workers.dev/ae8cb01d62fc96393b2109f0dffa59729001031895a9da2dfd73cfd0f40123e7/package/music-player/asset/readme/desktop-library-two-pane-light.avif)

![The two-pane window in dark appearance, with a track playing](https://monochromatic-lfs.aquaticat.workers.dev/65b7f142a27c095ad8be27484e06872c58d251481151b73dafe3828c8e489756/package/music-player/asset/readme/desktop-library-two-pane-dark.avif)

When both names are too long for one line,
each wraps to a second line and trims the middle to keep both ends visible.

![The two-pane window with wrapped folder and track names in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/bff39e61202f4f32b2cfd259ae7c119b0e727fe58866e8270075df2597c676a5/package/music-player/asset/readme/desktop-wrapped-two-pane-light.avif)

![The two-pane window with wrapped folder and track names in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/0a2b9a37eae724ae9e53a44a97dd7303e29f17f1477a8e073aeaf7e52e788aad/package/music-player/asset/readme/desktop-wrapped-two-pane-dark.avif)

#### The track menu

The menu was opened on the playing row with the `Menu` key.
It holds Play,
Start shuffle from here,
File details,
Show in file manager,
Copy filename and Move to trash,
each with an underlined access letter,
and the rows that have a shortcut show it.

![The track menu opened with the keyboard in the light appearance.](https://monochromatic-lfs.aquaticat.workers.dev/e5f7030011b2262ae82f136a3dc658ce6b3e482f1d468b474653216f571abda4/package/music-player/asset/readme/desktop-menu-two-pane-light.avif)

![The track menu opened with the keyboard in the dark appearance.](https://monochromatic-lfs.aquaticat.workers.dev/4c0f5fd6a2e0255b48dda4d3c6ab59466a39b428de171e15ebff6afe8d58d50a/package/music-player/asset/readme/desktop-menu-two-pane-dark.avif)

Copy filename puts the file name on the clipboard and says so over the track list.

![The copy notice in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/5f864d7b14d17c0b21788cc14ef7eb91ca1e8aa8748d6f4da2a79595a6cee827/package/music-player/asset/readme/desktop-copy-two-pane-light.avif)

![The copy notice in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/f6c38614c9a7407e7dde0cc8db9d6f86ad957635009278ab14b9b3e5ea6c82ad/package/music-player/asset/readme/desktop-copy-two-pane-dark.avif)

Choose **File details** to see everything the file says about itself:
its name and folder,
every tag,
the format with its bit depth,
the bit rate,
who took part,
the release,
levels written in the file,
comments and lyrics,
chapters,
and links and numbers such as the ISRC.
It also says when the file was changed,
and by how much the player turns the song down.
Short facts stand side by side in columns.
You can scroll the rest while **Close** stays in reach.
Press `Escape`,
click outside the popup or choose **Close** to return to the list.

![The desktop File details dialog in the light theme, showing the tagged song's facts in columns.](https://monochromatic-lfs.aquaticat.workers.dev/fb4f6612f5e68c9cd81e033deea62f0cbe2f1f59908d633c06fbf958b0339c41/package/music-player/asset/readme/desktop-details-two-pane-light.avif)

![The desktop File details dialog in the dark theme, showing the tagged song's facts in columns.](https://monochromatic-lfs.aquaticat.workers.dev/f8e4560c3b9462f7c14348a75efa45ac6c6efcb70461c84dc8b1e2abd0e0028c/package/music-player/asset/readme/desktop-details-two-pane-dark.avif)

![The desktop File details dialog scrolled to the song's levels, lyrics and links in the light theme.](https://monochromatic-lfs.aquaticat.workers.dev/3016d6491b63584ba2f379dffdad34958ae07eb02c9e0e8bb4a770ee5199d5f7/package/music-player/asset/readme/desktop-details-scrolled-two-pane-light.avif)

![The desktop File details dialog scrolled to the song's levels, lyrics and links in the dark theme.](https://monochromatic-lfs.aquaticat.workers.dev/8e49e3da9c62cdd31abc9e4e090ed2cb0d2bf1f4e545433d0296666347d4b829/package/music-player/asset/readme/desktop-details-scrolled-two-pane-dark.avif)

Move to trash moves the file to the system's trash (the Trash on macOS,
the Recycle Bin on Windows,
whose names the menu and messages use),
leaves the folder one track short and offers Undo;
the deck stops,
because the track it played is gone.

![The Undo message after Move to trash in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/cc8509419347ae1859bd6f4c03faa7b8841bb2dc6203de9d3b38c55776251a86/package/music-player/asset/readme/desktop-trash-two-pane-light.avif)

![The Undo message after Move to trash in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/456ef825882406091c83f99b9f15491a1aa4b2fcb7448abc8ad718d53b8571af/package/music-player/asset/readme/desktop-trash-two-pane-dark.avif)

#### Key hint badges

Holding `Ctrl` for 300 ms badges every control that a `Ctrl` chord triggers:
`F` on Search,
`G` on the playing track's title,
`M` on the mode control,
and `Left` and `Right` on previous and next.
The ring on the playing row shows keyboard focus.

![The key hint badges while Ctrl is held, in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/1179eaece827b473119c5dbe3adb9325a2a8493c552258f6f8972daf48ad8e8f/package/music-player/asset/readme/desktop-hints-two-pane-light.avif)

![The key hint badges while Ctrl is held, in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/dcf1cb025a930accb31c9600a760cce26627d251ef6818a074ed74e6a57d9c57/package/music-player/asset/readme/desktop-hints-two-pane-dark.avif)

#### Search over the track list

Search replaces the track pane with its own page:
one header that holds Back,
the query and Clear,
then folders and tracks in one ranked list.
The query `lan` finds a loose track,
two folders and three tracks,
each result with its glyph and its matching text highlighted,
and the ring on the first result shows keyboard focus.

![Search results for the query lan in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/8de380571026e3d1905571a3887fba0de7c48083817bbe7ff704280e135bf088/package/music-player/asset/readme/desktop-search-two-pane-light.avif)

![Search results for the query lan in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/e9b4f624e99330b5ca680d2ebbe7edb7f3d3663c119028c0b9ee72e540b4d782/package/music-player/asset/readme/desktop-search-two-pane-dark.avif)

A query that matches nothing says so,
names the query and tells the reader what to try instead.

![Search with no results in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/53b56cd42dbd82f57e97899f8436bdf662c735231c60b6ce0d272d174079070d/package/music-player/asset/readme/desktop-search-none-two-pane-light.avif)

![Search with no results in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/c8b8626aeb583c14f4148b87e259fa15c1318087d0bda6e9943219d9fb0f9a2f/package/music-player/asset/readme/desktop-search-none-two-pane-dark.avif)

#### Settings and templates

The Track rows template is selected when Settings opens,
and its editor,
a preview from the open library and the list of insertable fields fill the second pane.
Under Playback you can turn off **Auto-play on select** and set the app's own **Volume** slider.
Under Appearance you can invert the theme or open **Text size** to adjust pane titles,
group heading letters,
folder names and track titles.
Under Memory you can open **Memory for track levels** to choose how much memory the app may use for saved track levels.
Under About,
**Permissions** opens the page that says what the player may access,
and **Licenses** shows the third-party notices.

![Settings with the Track rows template, the Volume slider under Playback, the Memory group and the Permissions row, in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/d9be60fb648fcacda21e5e15297890f338e7f1a42911fcd4d7e3942ef05e4c3a/package/music-player/asset/readme/desktop-settings-two-pane-tall-light.avif)

![Settings with the Track rows template, the Volume slider under Playback, the Memory group and the Permissions row, in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/c6751efbf4226cf8ff89bfb243303a427a515c99309e96c4ccb536039ed5c063/package/music-player/asset/readme/desktop-settings-two-pane-tall-dark.avif)

Open **Text size** to adjust each size separately or reset all four to their defaults.
In a wide window the four rows and Reset appear beside the settings list with the Text size row selected;
in a narrow window they fill the page and Back returns to the list.
Each row has a minus button,
a number you can type in pixels between the buttons,
and a plus button.

![The Text size page beside the settings list with the Volume slider under Playback, in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/362833fa8e97a3d81695379b96e51394acb6db8b4fec6bf45cd333ddc4cf625a/package/music-player/asset/readme/desktop-text-size-two-pane-tall-light.avif)

![The Text size page beside the settings list with the Volume slider under Playback, in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/38b3845dfe1c5aa527575cff556a0d398823415339907a3d87bde3633e8cda5a/package/music-player/asset/readme/desktop-text-size-two-pane-tall-dark.avif)

Open **Memory for track levels** to set the memory the app may use for saved track levels.
In a wide window the number stepper and **Reset to Automatic** appear beside the settings list
with the Memory row selected;
in a narrow window they fill the page and Back returns to the list.
Automatic is the default,
and choosing a size makes **Reset to Automatic** active.

![The Memory for track levels page with a chosen 128 MB limit and Reset to Automatic active, beside the settings list with the Volume slider under Playback, in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/fdd3e5a8c7cfe59074c5a8ebdaa48f464589841c4e98edebac6f5dc0af7e02e2/package/music-player/asset/readme/desktop-memory-two-pane-tall-light.avif)

![The Memory for track levels page with a chosen 128 MB limit and Reset to Automatic active, beside the settings list with the Volume slider under Playback, in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/5d62772b16401648a91d0bc82d1e8b93fc3352b08c90d60705373bd5cf646e93/package/music-player/asset/readme/desktop-memory-two-pane-tall-dark.avif)

Select **Licenses** to read the notices in the right pane while keeping the settings list in view.
The command `music-player --licenses` prints the same notices.

Select **Permissions** to see what the player may access in the right pane while keeping the settings list in view.

![The Licenses page beside the settings list with the Volume slider under Playback, in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/108bbcc4f3b7185d9891da07661d0531c841b0d50a69251cfc735a9751ecf3fd/package/music-player/asset/readme/desktop-licenses-two-pane-tall-light.avif)

![The Licenses page beside the settings list with the Volume slider under Playback, in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/d8008b894a494890a335175faaca3924e9121d393ac0c185326effc7fed73aeb/package/music-player/asset/readme/desktop-licenses-two-pane-tall-dark.avif)

A window too narrow for two panes opens a template as a page of its own,
with the same preview,
template field and field list.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/9125b26e5036b6666893b449f68a2b4396ead6d24b3bb1033baa08ca6453b27d/package/music-player/asset/readme/desktop-editor-narrow-light.avif" width="443" alt="The template editor page of the narrow window in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/101f5780a3cb5003429e785f8a501e85b42953ecc9abff25e64c82f132a18d02/package/music-player/asset/readme/desktop-editor-narrow-dark.avif" width="443" alt="The template editor page of the narrow window in dark appearance">

#### A library with nothing to play

A folder without playable audio says so,
names the folder it read,
and offers Open a folder.

![The empty library state in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/32a6c72c8ce70c68e3fad7c38ef19fc12cf69eb30b1807eb12a27a2e2c4015f0/package/music-player/asset/readme/desktop-empty-two-pane-light.avif)

![The empty library state in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/67b12ac4b298faecba28eb046cb048dc6eeae8eb4c463185a0df40bd4edcbeba/package/music-player/asset/readme/desktop-empty-two-pane-dark.avif)

#### A narrow window

A window narrower than 600 pixels shows one pane,
with the folder title,
Search,
Open folder and Settings in the header,
and the deck under the track list.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/dad7c2cf0eeb44848df60076ac9287598be51918acf445fd5c9fd76966e2a596/package/music-player/asset/readme/desktop-player-narrow-light.avif" width="443" alt="The narrow window in light appearance, with the track list and the deck"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/661c48f938821ebccdf781c3e60e8e2aa40ab81242f77a87b92f2d166e2baba1/package/music-player/asset/readme/desktop-player-narrow-dark.avif" width="443" alt="The narrow window in dark appearance, with the track list and the deck">

The folder button opens the folder list in place of the track list,
and the deck stays in view.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/04e6a47232fd5eb1cebd21733eec2528765c6ce5181da02a406dfb7b6191b5c1/package/music-player/asset/readme/desktop-folders-narrow-light.avif" width="443" alt="The narrow window in light appearance, with the folder list open"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/b617a8d8b142625f867363cc6c995f972aa2bb27af884606a7a7f769ac02e663/package/music-player/asset/readme/desktop-folders-narrow-dark.avif" width="443" alt="The narrow window in dark appearance, with the folder list open">

Search takes the whole window here.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/805d9003de4d7a13228364a7d4b194e736e829bda21f2f810e1eb9eafad33604/package/music-player/asset/readme/desktop-search-narrow-light.avif" width="443" alt="Search results in the narrow window, in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/ab0e4cfb00a314eaec2e6440a9875c261908cf09c5fe8e81d60027d89c95f67d/package/music-player/asset/readme/desktop-search-narrow-dark.avif" width="443" alt="Search results in the narrow window, in dark appearance">

#### An ultrawide window

At 3440 by 1440 each pane takes half the window,
with the deck under the folder list,
so the extra width never stretches a line of text.
The window is wide enough for the mode control to share a line with the transport buttons,
where it hugs its content.

![The player in an ultrawide window in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/65ac52eedc57d880221009c998ab8406b26729b10abda923c48cd937600ff849/package/music-player/asset/readme/desktop-player-ultrawide-light.avif)

![The player in an ultrawide window in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/b6a458699e68d317c5bda75ad05bcb920a8fad612d2efd9678a0d4de126de9df/package/music-player/asset/readme/desktop-player-ultrawide-dark.avif)

![Search in an ultrawide window in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/f6c565ac4e55931f39e0e4dec4504c9266ea271c8ac60404ecc111d82fe97e56/package/music-player/asset/readme/desktop-search-ultrawide-light.avif)

![Search in an ultrawide window in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/a2425e7dd1534f7f43a06b8def7cc7e4468986ba1fd797e2435e34afcad2de56/package/music-player/asset/readme/desktop-search-ultrawide-dark.avif)

#### A portrait monitor

At 1440 by 2560 each pane keeps half the window's width.
Many letter groups fit on screen at once.
The playback buttons and mode control fit side by side,
with the middle of a long Shuffle label shortened to make room.

![The player on a portrait monitor in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/f9b95bff9e80481fbb39c40c762e71b32ab7b3a20b3a5d12c494d35f9db9e89f/package/music-player/asset/readme/desktop-player-portrait-light.avif)

![The player on a portrait monitor in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/c2e3e82a16d8d1678a7fc1290311cf89cf5495048eb41077bc4a7aedfeffa152/package/music-player/asset/readme/desktop-player-portrait-dark.avif)

![Search on a portrait monitor in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/75bd2fcf0cc0873342165c59174d2dab0df1e8d3924903254c9c9001d75dad91/package/music-player/asset/readme/desktop-search-portrait-light.avif)

![Search on a portrait monitor in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/561ebd7f9d4f7b654bcd3d6a258439508d3088b7a7399511b4a1c323dd355146/package/music-player/asset/readme/desktop-search-portrait-dark.avif)

#### The smallest window

At the smallest width the app allows,
360 pixels,
one pane remains,
and the mode control falls back to one mode per row.
The Open folder button shows its icon alone whenever the folder title is cut and gains room from it.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/4aff2fc2706c642b850d69c5079ccd3be2b6bc2968fcaa09cfe4b1d15d9d7aee/package/music-player/asset/readme/desktop-player-smallest-light.avif" width="360" alt="The smallest window in light appearance, with the track list and the deck"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/e25d0a26a7549b9e55bf92e5e3364154c32606b7053cd137da3c1e374f294dcd/package/music-player/asset/readme/desktop-player-smallest-dark.avif" width="360" alt="The smallest window in dark appearance, with the track list and the deck">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/b28525cb155b1bef2e68dad66640d9feaac9f89ca625c8f17c6226eb03783c93/package/music-player/asset/readme/desktop-search-smallest-light.avif" width="360" alt="Search results in the smallest window, in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/d4a2037cc819640a7742f6e1475e98163c1626bbf307e684128ba4625fc3f08c/package/music-player/asset/readme/desktop-search-smallest-dark.avif" width="360" alt="Search results in the smallest window, in dark appearance">

#### The accent colour

Only the accent differs between these three views of the same library,
so the playing row's fill,
the selection and the check mark follow the accent while the canvas stays white.
The three accents are the baseline `#4E5E8B`,
`#2563EB` and `#0F766E`.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/ae8cb01d62fc96393b2109f0dffa59729001031895a9da2dfd73cfd0f40123e7/package/music-player/asset/readme/desktop-library-two-pane-light.avif" width="330" alt="The two-pane window with the baseline accent #4E5E8B"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/f2495850861a8122008fbb80cf515b6a9bfedfb43e399bf5d0c290e8120366dd/package/music-player/asset/readme/desktop-library-two-pane-light-2563EB.avif" width="330" alt="The two-pane window with the blue accent #2563EB"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/b7220b7d6717ec3a74cb2be2a4841b7cb623aede7bd614145ea28450c4881748/package/music-player/asset/readme/desktop-library-two-pane-light-0F766E.avif" width="330" alt="The two-pane window with the teal accent #0F766E">

#### A track outside every folder

The template editor over a library whose files all lie loose at its root:
the Folder field of the example track reads None for this track,
while its title,
file name,
extension and path keep their values.

![The Track rows editor over loose files, with the Volume slider under Playback, light appearance](https://monochromatic-lfs.aquaticat.workers.dev/6c9d64186792d23c66a0180fe35f6d717d8407d18dedef1703d73ad712d6845f/package/music-player/asset/readme/desktop-template-none-two-pane-tall-light.avif)

![The Track rows editor over loose files, with the Volume slider under Playback, dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/50eb5ad7a74901488803249575c3041af45e4f612d130f05d533d08eac684039/package/music-player/asset/readme/desktop-template-none-two-pane-tall-dark.avif)

### The Android app

The main Android device is the Fold,
whose cover display shows every view.
Its inner display,
a 360 dp phone,
a Pixel 8 phone in landscape and the Fold half open in tabletop posture each add the player and Search.

#### The cover display

On the closed foldable the app draws one pane:
the track list above the deck,
with the folder button in the header.
Rows sit under their subfolder headings with a track count,
each row shows its duration and its true peak,
and the playing track carries bold text,
a soft fill and a 4 dp accent bar on its leading edge.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/5c5d2c6a87fb68308ff61142ec14b270a3829096d86709b99b25fce0d8095be3/package/music-player/asset/readme/android-library-fold-cover-light.avif" width="360" alt="The cover display in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/06a0bbe242025e1248b1bd7b03826abaa105d7ed2ae9caff3b6b43a79630862a/package/music-player/asset/readme/android-library-fold-cover-dark.avif" width="360" alt="The cover display in dark appearance, with a track playing">

A long folder and a long track title each wrap to two lines and keep their ends visible.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/d66afc899d739d19408f08f47ea0b92a253d18ccdf97aba5c0be43e3e3fb3a1e/package/music-player/asset/readme/android-wrapped-fold-cover-light.avif" width="360" alt="The cover display in light appearance, with wrapped folder and track names"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/56e417cb2f4c92f2942ca0b57f3b8e89ad78544ceff0e98fdb7e98bb05277d04/package/music-player/asset/readme/android-wrapped-fold-cover-dark.avif" width="360" alt="The cover display in dark appearance, with wrapped folder and track names">

The folder button opens the folder list in place of the track list,
with the letter rail on the left and the selected folder underlined,
while the deck stays in view.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/ea1a09e37200477f87cf5c2662a68a93235e0b70cca9179ecdb2bfd7be2bbec5/package/music-player/asset/readme/android-folders-fold-cover-light.avif" width="360" alt="The folder list on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/869d2a215af1417b4039905a8a875ad3f880df957e2c9b760f2fd2773ad1b7a9/package/music-player/asset/readme/android-folders-fold-cover-dark.avif" width="360" alt="The folder list on the cover display in dark appearance">

Paused,
the deck's centre control becomes Play and the playing row keeps its fill.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/8ee6254fcee903b2c2c22953e733548ed69703e8cea2e81fb79f51d4f431b0fb/package/music-player/asset/readme/android-paused-fold-cover-light.avif" width="360" alt="The paused deck on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/ea7a8702ded405919b2e9aad5be5c227899ee1aad60bb1bb63539d4ac5ad1fbc/package/music-player/asset/readme/android-paused-fold-cover-dark.avif" width="360" alt="The paused deck on the cover display in dark appearance">

The mode control marks the selected mode with a check mark,
and the Shuffle segment carries the folder's name.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/e8b1004a107d85dae5d83b1c410ca1969bb562bcabf43f028af7ea5f1f4ea859/package/music-player/asset/readme/android-mode-shuffle-folder-fold-cover-light.avif" width="360" alt="Shuffle the folder selected on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/03feb137d91330f350b0ed84e0022ca8b611f95e339b8dd8d07dd39a92f64f5c/package/music-player/asset/readme/android-mode-shuffle-folder-fold-cover-dark.avif" width="360" alt="Shuffle the folder selected on the cover display in dark appearance">

#### The row menu on the cover display

The menu opens on a long press of the playing row,
with Play,
Start shuffle from here,
File details,
Show in file manager,
Copy filename and Move to trash,
each with its underlined access letter,
and Move to trash in red with its trash icon.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/31ed4c3efc39bef6c5b16d7c2c1c4236167372a455d816ebad101a2dfa0b6371/package/music-player/asset/readme/android-menu-fold-cover-light.avif" width="360" alt="The row menu on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/186dd1332f93bd77fc81cf800c273630cc8b7aa99efa48c6816131ea4b5522e5/package/music-player/asset/readme/android-menu-fold-cover-dark.avif" width="360" alt="The row menu on the cover display in dark appearance">

Long press a track and choose **File details** to see everything the file says about itself:
its name and folder,
every tag,
the format with its bit depth,
the bit rate,
who took part,
the release,
levels written in the file,
comments and lyrics,
chapters,
and links and numbers such as the ISRC.
It also says when the file was changed,
and by how much the player turns the song down.
Short facts stand side by side in columns.
You can scroll the rest while **Close** stays in reach.
Tap **Close**,
tap outside the popup or use Back to return to the list.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/d578c12f5f1939dc8a33740dde3dc00bb5fbb5aebc7b2f1ee5b38476fa5baa00/package/music-player/asset/readme/android-details-fold-cover-light.avif" width="360" alt="The File details dialog on the cover display in the light theme, with the song's facts in columns."> <img src="https://monochromatic-lfs.aquaticat.workers.dev/4fa2d5dc5362ec8493772e7976b99060cb8b30f3748411a733760e2bb62181b0/package/music-player/asset/readme/android-details-fold-cover-dark.avif" width="360" alt="The File details dialog on the cover display in the dark theme, with the song's facts in columns.">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/c3caf38265f7b6ca4f146cbc98564459a0c1f17e70c8b1ec759ca383e47df831/package/music-player/asset/readme/android-details-scrolled-fold-cover-light.avif" width="360" alt="The File details dialog scrolled to the levels, lyrics and links on the cover display in the light theme."> <img src="https://monochromatic-lfs.aquaticat.workers.dev/042bac4fed72fbd3f42dbb5d81aa9b30d26edff2df71c934682116d8d7eb5efc/package/music-player/asset/readme/android-details-scrolled-fold-cover-dark.avif" width="360" alt="The File details dialog scrolled to the levels, lyrics and links on the cover display in the dark theme.">

Move to trash asks the platform's own confirmation,
then takes the row out of the folder and offers Undo.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/bf11e92c65ac84d67ad284ba0f339b3b87cbdfe03f6336b808d774d394bd5b29/package/music-player/asset/readme/android-trash-fold-cover-light.avif" width="360" alt="The Undo message after Move to trash on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/95cf37a0e2132cea773097d230ff7532da01bb2cca4c5c6c8df7cea563711d06/package/music-player/asset/readme/android-trash-fold-cover-dark.avif" width="360" alt="The Undo message after Move to trash on the cover display in dark appearance">

#### Search on the cover display

Search is its own page:
one header with Back,
the query and Clear,
then results with their glyph discs and the matching text highlighted.
The keyboard was closed before the capture,
so the results fill the display.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/a387e1a5edd1680aff9c40ec64eba687f1cc06fd2c72f64ec8ade6badd2e7b71/package/music-player/asset/readme/android-search-fold-cover-light.avif" width="360" alt="Search results on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/bbf600e27dc6b1ca03fa6745371a1bbecbc754838d6a22a658c246e4a2665d0e/package/music-player/asset/readme/android-search-fold-cover-dark.avif" width="360" alt="Search results on the cover display in dark appearance">

A query that matches nothing says so,
with the query in its headline.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/2bb5e429afd1b43bcbb62bb3c4a581ae1b510c94ba686aa50b25dd6613b88a2a/package/music-player/asset/readme/android-search-none-fold-cover-light.avif" width="360" alt="Search with no results on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/c361ba8bcaa6388cb4c561567af09ee5c58c3a35221e5672f658a26173578533/package/music-player/asset/readme/android-search-none-fold-cover-dark.avif" width="360" alt="Search with no results on the cover display in dark appearance">

#### Settings on the cover display

Settings shows a preview of each template.
The list opens with the notice that the player reads Android's media library,
with its **Learn more** action.
Playback holds **Auto-play on select** and the **Volume** slider,
Appearance holds **Invert theme** and **Text size**,
and Memory holds **Memory for track levels**.
The Memory row shows Automatic and its limit in MB,
with minus,
the chosen number,
plus and **Reset to Automatic** in the row itself.
About holds **Permissions** above **Licenses**.
The sizes under **Text size** come on top of the phone's own text size.

Tap **Permissions** under About to see what the app may do.
Each entry says what the permission is for,
what goes without it,
and whether it is **Allowed** or **Not allowed**.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/5770ab4abfce3b7630373b2c7b2d3553249d2d2701f98ae4965bddd8186508fa/package/music-player/asset/readme/android-permissions-fold-cover-light.avif" width="360" alt="The Permissions page on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/99af089e7f41d3337d2cd7e0ea6a11e484a421b08e036c99253bf3afce3edc14/package/music-player/asset/readme/android-permissions-fold-cover-dark.avif" width="360" alt="The Permissions page on the cover display in dark appearance">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/0e4c48bd312fa0a494e3f1a50ccc0754f53b3a0fc1fcdb05788ea051fb7a69bb/package/music-player/asset/readme/android-settings-fold-cover-light.avif" width="360" alt="Settings on the cover display with the Volume slider and the Memory group in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/1e438e6333a8a91cd426a9f565a3bcad40789b4b1bc9e35a425bca1a8462a34a/package/music-player/asset/readme/android-settings-fold-cover-dark.avif" width="360" alt="Settings on the cover display with the Volume slider and the Memory group in dark appearance">

Tap **Licenses** under About to see the notices.
On this narrow display **Back** returns to Settings.
When two panes fit,
the notices open beside the list.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/7b08c8a7fb88d471ff686b60c336872f8da7048adef62a80ad03a0724b8f2c14/package/music-player/asset/readme/android-licenses-fold-cover-light.avif" width="360" alt="The Licenses page on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/c5fe0835f5eeef080b89ce29c98684961625a36ea04ebd35d6175e670d673ad2/package/music-player/asset/readme/android-licenses-fold-cover-dark.avif" width="360" alt="The Licenses page on the cover display in dark appearance">

#### A track outside every folder on Android

The same template editor over a library of loose files only,
where the Folder field reads None for this track.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/e223df95a936ae4ca4a232b93520209272ec612ae0771ec81d37b183f2ff5ace/package/music-player/asset/readme/android-template-none-fold-cover-light.avif" width="360" alt="The template editor over loose files on the cover display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/d67064a5ec204a216f2e9926571ed521462541a8765f393d6bcec7894a8d7c1d/package/music-player/asset/readme/android-template-none-fold-cover-dark.avif" width="360" alt="The template editor over loose files on the cover display in dark appearance">

#### The media card

Android uses the playback session to show a media card in the notification shade and on the lock screen.
These pictures include only the card.
Android chooses its background colour,
so it can stay dark in both themes.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/675312f62791e7ff31e1986c756089f12aa0de4aaa8233a7357bbeabd7adeca8/package/music-player/asset/readme/android-notification-fold-cover-light.avif" width="334" alt="The media card in the notification shade"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/04c501244c250a247eed65ca4d2f036b95a21309a6ff21668e35b0bcecd11929/package/music-player/asset/readme/android-lock-screen-fold-cover-light.avif" width="334" alt="The media card on the lock screen">

#### The inner display

Unfolded,
the left pane holds the folder list with the deck beneath it,
and the right pane holds the selected folder's tracks under their subfolder headings.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/1032b9e4a1f0cbb9036f62e85e3c9a1176ab6b9a91da8601faa1bc7aca238149/package/music-player/asset/readme/android-player-fold-inner-light.avif" width="500" alt="The Fold's inner display in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/029f1cb04b67c5e72e148269e89a35a6c955a7cdda70b30ffe01667c8863ee1f/package/music-player/asset/readme/android-player-fold-inner-dark.avif" width="500" alt="The Fold's inner display in dark appearance, with a track playing">

Search replaces the track list on the right.
The folder list and the playing track stay visible on the left.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/53bf008cc1db5a282bbfd32d1029e23faa4639508b10ed76610c81e41599757b/package/music-player/asset/readme/android-search-fold-inner-light.avif" width="500" alt="Search on the Fold's inner display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/59d76ff0f17ba659d7f774294ecfb3aad9eb7ba0187c0427f5ce33a2f519e765/package/music-player/asset/readme/android-search-fold-inner-dark.avif" width="500" alt="Search on the Fold's inner display in dark appearance">

With both panes open,
**Licenses** appears beside the settings list,
with its Playback and Memory groups,
instead of replacing it.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/96e506f96865a48fd27fded87dae635e8b4838eabb51fb97e5d0522c68aa389f/package/music-player/asset/readme/android-licenses-fold-inner-light.avif" width="500" alt="Licenses beside Settings on the Fold's inner display in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/702108d0e0333764aaf2224a23e5441a949d53e1c3ae22254f3d43b2cf00ac59/package/music-player/asset/readme/android-licenses-fold-inner-dark.avif" width="500" alt="Licenses beside Settings on the Fold's inner display in dark appearance">

#### A 360 dp phone

A 360 dp phone shows the cover layout in one pane,
with the deck under the track list.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/797c96f7930a6a2c78e1e0052b21d41463b6c774f83b427c0436b4656a78a2d5/package/music-player/asset/readme/android-player-phone-360-light.avif" width="360" alt="The 360 dp phone in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/90ddb862f90118c7dd856dce51d52e4a4d29a8355a6e6713c2d66edf2079553b/package/music-player/asset/readme/android-player-phone-360-dark.avif" width="360" alt="The 360 dp phone in dark appearance, with a track playing">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/bc9ae9afb806bd0c6bea2b87fc026b6e6861463fa60fa53d9a4856ff6e25d276/package/music-player/asset/readme/android-search-phone-360-light.avif" width="360" alt="Search on the 360 dp phone in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/ea73af304dc13688e00d467481ba05976f773bf614b075a0fa772a121e7d79e4/package/music-player/asset/readme/android-search-phone-360-dark.avif" width="360" alt="Search on the 360 dp phone in dark appearance">

#### A phone in landscape

Turned on its side,
a Pixel 8 is 914 dp wide and 411 dp high,
so the app draws its two panes.
Its height leaves less room than two track rows beside the full deck,
so the deck becomes a round button over the list.
The button shows four quarters:
the album letter,
the track letter,
play or pause,
and the current mode.
Pressing it opens the full deck over the list,
and a press or scroll beside it closes it again and acts.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/5d62fb99ab829ced12b131117bef74615115122de230680dac6756dd67ed14f8/package/music-player/asset/readme/android-deck-opened-phone-landscape-light.avif" width="500" alt="The deck opened from the round button in landscape in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/347b756089fbd11d35cbaed8337afd549fccc0509906575de39833188b0650e3/package/music-player/asset/readme/android-deck-opened-phone-landscape-dark.avif" width="500" alt="The deck opened from the round button in landscape in dark appearance">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/f8b3aa1777242c36e67823f5614f0e02247e7690ac854f6914fb6795735d82e4/package/music-player/asset/readme/android-player-phone-landscape-light.avif" width="500" alt="The phone in landscape in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/55d7d02ce3b44597025cbf1e99984a52c518d537691013c27bb59e05eaf26b99/package/music-player/asset/readme/android-player-phone-landscape-dark.avif" width="500" alt="The phone in landscape in dark appearance, with a track playing">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/571d46c1d483c66f38acec47863cb6618d61152f69064b784707b48ecfe6af7a/package/music-player/asset/readme/android-search-phone-landscape-light.avif" width="500" alt="Search on the phone in landscape, in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/10aa50834d871515f5185676b9e1c0dfd751f8df7791275bf1a21d31f316f1cc/package/music-player/asset/readme/android-search-phone-landscape-dark.avif" width="500" alt="Search on the phone in landscape, in dark appearance">

#### The Fold in tabletop posture

Half open,
the Fold keeps both panes,
and only the row whose text would touch the hinge moves:
the row hops past the band whole,
with the rows after it,
so a strip at the hinge stays empty.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/234230e1b7be6483b6835565ab00359dad75004e0581ee483f06e93b40c10827/package/music-player/asset/readme/android-player-fold-tabletop-light.avif" width="500" alt="The Fold in tabletop posture in light appearance, with a track playing"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/dc97878aeba328ff2e7252505be36e15f1f1f36ee1ecb5bce5020dd4f3b4899f/package/music-player/asset/readme/android-player-fold-tabletop-dark.avif" width="500" alt="The Fold in tabletop posture in dark appearance, with a track playing">

<img src="https://monochromatic-lfs.aquaticat.workers.dev/f80f0e346a731624f41c1e27fb167d84e8bd5a2e20f9854d692a2f47ffb0570f/package/music-player/asset/readme/android-search-fold-tabletop-light.avif" width="500" alt="Search on the Fold in tabletop posture, in light appearance"> <img src="https://monochromatic-lfs.aquaticat.workers.dev/f51bd4f8fb9dfa81bf73b1a26963b2f5ef2f5b9cd5248e9198270a1c60eb5ff4/package/music-player/asset/readme/android-search-fold-tabletop-dark.avif" width="500" alt="Search on the Fold in tabletop posture, in dark appearance">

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

On the desktop,
songs you open from a file manager (or name on the command line) open the folder that holds them all,
with the first one selected.
Whether it plays follows "Auto-play on select".
This is a visit:
your next start shows the folder you chose with "Open folder",
where you stopped in it.
[The desktop app's README](desktop-app/README.md#songs-and-folders-opened-from-outside) says the rest.

On Android,
songs handed over by another app open the deepest granted folder that holds them,
or a virtual folder named **Opened songs**,
as a visit too.
[The Android app's README](android-app/README.md#songs-opened-from-another-app) says the rest.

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

### Cache in the music folder

Both apps keep the cache of a library in a hidden folder named `.monochromatic-music-player`
at the root of the music folder.
It holds one installation's facts file with the track list,
lengths,
sizes,
times and measured levels,
and one listening-state file with the last track and position.
The files are readable beside the music,
and the player leaves the hidden folder out of its lists.
Each installation writes only its own files and reads the facts files of the others,
so a level measured on one device can be used on the other when it recognizes the file.

A folder that can be written uses its file as the only place for levels.
A folder that cannot be written keeps levels in the encrypted private cache and warns about the folder.
When a folder's facts file has the list,
the player shows it at once and checks it with one walk;
Android's chosen folder on a device the media index covers lists at once from the index
and reconciles with an unseen walk.
A level whose measuring identity differs from this build,
or that is missing from a writable folder's file,
is measured again.
Nothing moves a level from the private cache into the music folder,
so the first start after this update measures every track again.

### Browsing folders

A top-level directory is one folder in the folder list.
Tracks directly in the root are listed under letter pages named `A` through `Z` and `#`,
chosen by the first letter of the filename.
Folders sort before the letter pages,
ignoring case,
and `#` comes last.
Directories below a folder appear as subfolder headers with their track counts in that folder's track list.
Subfolder headers and the folder rail's cells use the same Unicode root order as Search ties,
which ignores case and accents.
A folder whose name begins with an accented Latin letter stands under the plain letter (D216).
The rail keeps every letter whose folder names are in view whole,
moving by the shortest distance (D206).
A folder's own tracks come first,
then each subfolder header and its tracks.
Playback follows the queue's walk order.
Deeper directories remain visible in a track's relative path.

A window 600 pixels wide or wider (600 dp on Android) shows two panes:
the folder list with the transport deck on one side,
and the selected folder's tracks on the other.
Each pane scrolls on its own.
A narrower window shows one pane,
with a folder button in the header that opens the folder list over the track list while the deck stays in view.
The folder list carries a rail that jumps by letter.

When the folder title in a narrow header is cut,
the button shows its icon alone and gives the title the room without it;
its tooltip,
spoken name and target stay.
On Android the action reads **Open** and keeps that spoken name.

Desktop rows show a title cleaned from the filename,
without the extension and without text that every file of the folder starts with,
and a supporting line.
The supporting line is the track length and the true peak by default.
The Settings page edits it.

### A short window

Both apps replace the deck with a round button in a short window,
where the deck would leave fewer than two track rows in view above it.
The button shows the first character of the folder and of the title,
whether the track plays,
and the mode.
Pressing it opens the deck over the list without darkening it,
and a click or scroll outside closes the deck and does there what it always does.
Escape and Back close it too,
and shortcuts work without opening it.
With the system's less motion setting the button and the deck change places at once,
while small animations stay,
except where the system turns all animations off (D172).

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
Matches start at the beginning of a word in a name,
and anywhere inside a run of Chinese,
Japanese or Korean characters;
`cam` does not match inside `Scamper`.

Both apps use the same Search implementation for the index,
matching,
ranking and result order.
Matching ignores case and accents.
Results that tie follow Unicode's root order,
so both apps order them the same way on every device.

Search stays usable while a scan is still adding tracks.
Open results update in place and keep the query,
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

Use the deck to play,
pause,
skip tracks or seek within a track.
Use the system mixer for the device's volume,
or the **Volume** slider under Settings,
Playback for the volume of the app itself.

**Auto-play on select** is on by default.
Click or tap a new track,
or press `Enter` on its row,
to start it.
Turn the setting off to load a new track paused and stop the previous one.
The same choice applies to Search results.
Selecting the current track toggles playback,
including after a restart.
**Play** in the track menu always starts playback.

If a file fails to open,
the row stays selected so you can try again.
Previous,
Next and automatic advance skip unreadable files.

The player remembers your playback mode.

- Repeat replays the current track.
- In order plays the selected folder in name order and stops at its end,
  with the first track of that folder loaded and paused.
- Shuffle the folder shuffles the folder on screen.
- Shuffle all shuffles the whole library.

A manual Next at the last track still wraps to the first.

The mode buttons share a row with the playback controls when space permits.
As the window narrows,
they move to their own row,
then a two-by-two grid and finally a single column.
When the mode buttons have a row of their own,
the outer edges line up with the clocks.
The folder's Shuffle button uses the remaining space and shortens the middle of the name if necessary.

The selected button centres its check mark and label together.
The others centre their labels alone.
When you change modes,
the two affected labels slide as their check marks fade.
The button edges stay put and the same amount of the folder name stays visible.

The deck shows a play control while the track is paused,
and the playing row stays selected.

![The paused deck in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/a08ec83eade145edea78a7949f3cf99528486b3427596cbfcc4d5d2a7212f34e/package/music-player/asset/readme/desktop-paused-two-pane-light.avif)

![The paused deck in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/f5971520934c4518776982bd6634790334e86a99b9d90c871f78dab864ec7295/package/music-player/asset/readme/desktop-paused-two-pane-dark.avif)

The mode control marks the selected mode with a check mark and a filled segment.
Repeat:

![Repeat selected in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/5cb81b7d29eae7ce558167936eaf7ce52ea0ba09688e1f7bc880f51c54c7d34c/package/music-player/asset/readme/desktop-mode-repeat-two-pane-light.avif)

![Repeat selected in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/62bbc91da650e69f5495d61f79259c59dd15edcc2bd9992c97afe869e785d361/package/music-player/asset/readme/desktop-mode-repeat-two-pane-dark.avif)

Shuffle the folder,
whose segment carries the folder's name:

![Shuffle the folder selected in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/5e3ed900cd388de9e4898f47d669b0f0b2f066f1256cbd9734e5c05f52b88887/package/music-player/asset/readme/desktop-mode-shuffle-folder-two-pane-light.avif)

![Shuffle the folder selected in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/41da5f397d654202568a6099279012341ee87b9f8aef7731b7dc25d17052c392/package/music-player/asset/readme/desktop-mode-shuffle-folder-two-pane-dark.avif)

Shuffle all:

![Shuffle all selected in light appearance](https://monochromatic-lfs.aquaticat.workers.dev/df72f2f28815717dfea299b0e26c9de7de8c2c2279bfa5bd3b54dbfceb741e6d/package/music-player/asset/readme/desktop-mode-shuffle-all-two-pane-light.avif)

![Shuffle all selected in dark appearance](https://monochromatic-lfs.aquaticat.workers.dev/cb062c5e54c3130b202abddd8436e3a2c9257f613a6ca50399dcaf8bcebed9f2/package/music-player/asset/readme/desktop-mode-shuffle-all-two-pane-dark.avif)

Desktop can reopen the saved track before the folder scan finishes.
It stays paused at the saved position.
When the music folder holds this device's listening state,
its track and newer position are used without waiting for the key store;
otherwise the encrypted cache opens a selection saved with its key.
The track's page appears first and the remaining tracks fill in during the scan.
A session that names the saved track only in plain text,
as versions before 0.1.21 wrote,
keeps its folder and position and restores no track.
Android restores the saved track and position from the newer of the music folder's record and the app's own,
paused at that place.

Android keeps playback resumption always on.
It is not a setting.
When the system has stopped the app in the background,
a Play from the media controls resumes the saved track at the saved position,
and the app shows that track while it reads the library again.
Whether the place is kept when the phone itself restarts is untested,
and nothing is promised about it.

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

Choose **File details** or press `D` in the menu to inspect that track without changing playback.
The popup stays open as the player reads the file.
An unavailable field reads **Unknown**.
The true peak updates when analysis finishes,
and **(sampled)** marks an estimate.
While the Undo message is shown,
`Ctrl+Z` runs its **Undo** action on both platforms with a keyboard,
and desktop also takes `Command` and `Z` on a Mac.

Nearly every action has a keyboard shortcut,
chosen as JetBrains would choose it (D106).
Desktop draws a small key badge on each control that the held modifiers trigger,
after the modifiers have been held for 300 ms.
Keyboard focus draws a ring around the element and changes nothing else about it (D117).
The tables of keys are in [`desktop-app/README.md`](desktop-app/README.md#keyboard) and
[`android-app/README.md`](android-app/README.md#keyboard-and-focus).

### Settings

- In **Templates**,
  choose **Track rows** or **Playing track** to edit the extra line shown under the title.
  Pick a field or formatting function and check its effect in the live preview.
  The preview favours tracks inside folders.
  If all files sit at the library root,
  the Folder field reads **None for this track**.
- **Playback** controls [whether choosing a track starts it](#playback) and holds **Volume**,
  a slider for the volume of the app itself from 0% to 100% (D194).
  A change is heard while the slider moves,
  and at 0% the app is silent and plays on.
  The setting stays on this device.
- **Appearance** holds **Invert theme** on both platforms.
  On desktop,
  open **Text size** to change pane titles,
  group heading letters,
  folder names and track titles independently by stepping the buttons or typing a size.
  **Reset text sizes** restores their defaults.
  Android follows the device's font size.
- **Memory** holds **Memory for track levels**,
   the most memory the app may use for saved track levels.
   On desktop it opens a page;
   on Android the controls are in the row itself.
   Automatic is the default and uses the smaller of 100 MB and one hundred twenty-eighth of the device's memory.
   Minus and plus move to the next smaller or larger power of two in MB,
   the number between them can be typed as whole MB from 1 to the device's memory,
   and **Reset to Automatic** returns to the default.
   A change applies at once and survives a restart.
- **About** holds **Permissions**,
  which opens a page saying what the player may access,
  whether it is allowed and where to change it,
  on every system;
  the page is empty where the system has no permission to list.
  **Licenses** shows the third-party notices,
  including the Slint attribution on desktop.

In wide windows the template editor,
the Text size page,
the Memory page,
the Permissions page or license notices appear beside the list.
Select a different template to switch back to editing.
On a narrow screen,
use **Back** to return to the list.
The switches take effect immediately and leave the selected template in place.

### Appearance

Music Player follows the system theme by default.
Turn on **Invert theme** for the opposite setting.
If the system switches to light,
the player switches to dark and vice versa.
The player remembers this choice after a restart.

The dark deck is a little lighter than the black library background.
The light theme uses a white background.
The player derives its palette from the system accent in OKLCH,
falling back to `#4E5E8B`.
Settings uses fixed icon colours so you can recognise the groups across themes.

### Audio safety

Playback targets attenuate-only true-peak normalisation to a `-1 dBTP` ceiling.
A track that already fits under that ceiling is not boosted.
Both apps keep the gains of measured tracks in memory,
so a track that was measured before starts at its own level and never waits for the cache.
On Android the saved session also keeps the selected track's known gain sealed with its address,
so a resume by media key and the launch restore start at that gain at once;
a saved gain still asks the cache,
and a different answer when the file was replaced arrives as a late gain.
A song whose level is not known yet starts at `-3 dB`,
and the first play of such a song can go over the `-1 dBTP` ceiling;
from there its level moves by at most one decibel a second to the song's own.
When the measured gain arrives before its first sample was heard it becomes the level the track starts at.
The shared [`truepeak-core`](truepeak-core) crate owns meter and gain calculations used by both applications.

True-peak analysis is automatic and not optional.
It never shows an in-app banner (D107).
On Linux desktop it reports progress as a Plasma job on KDE,
or else as one freedesktop notification replaced in place,
and with neither it runs without an indicator.
Android posts a progress notification,
and runs without one if the notification permission is declined.
On macOS the indicator is one notification and on Windows one toast with a progress bar.
Both apps keep measured peaks in the encrypted private cache when the music folder cannot be written
or a library has no writable folder,
sealed by the operating system keystore and by locks built from the music files.
The private cache reveals no track names,
paths or tags in readable form.
The measuring identity comes from the measuring code and the decoder versions at build time;
a level of another identity is measured again.
Desktop tries each folder's time locks as that folder finishes listing.
Android tries the time and Opus locks of a view when it registers,
and both apps write time and Opus locks for later launches.
Both apps read a page's cached peaks together when they fit in one read.
On a page too wide for that,
the rows on screen load first,
and the app reads ahead in the scroll direction and behind as you scroll.
If the keystore cannot open the cache,
browsing,
Search and playback keep working.
Desktop shows a notice with an Unlock button while true peaks wait for the keyring.
Both apps show a notice when an older cache could not be opened and rows measure again.
Android's keystore needs no user unlock,
so it shows no waiting notice;
both apps' Settings show when no keystore answered.
When the old cache's key is lost,
a new cache starts beside it,
and the old measurements return if its key opens later.
It measures other tracks in a background sweep.
For a selected track,
the desktop normally samples long audio and scans short audio in full.
Both apps decode and measure the audio in the player.
The [shared decoder](../audio-decode/core-rust/README.md) handles HE-AAC,
including stereo reconstructed from a mono core.
There is no media program to install.
When [File details](../audio-file-facts/core-rust/README.md) cannot read a field,
it keeps what the app already knows and shows “Unknown” for missing information.
Linux remembers accepted "Cannot play a file" notifications across restarts
until the file changes or decodes successfully.
The row still marks a failed file.

### Messages and notices

Messages about what you just did,
such as Undo and Copy filename,
are answered in the window.
Problems that came about by themselves are system notifications:
a lasting state is posted once when it begins,
withdrawn when it ends,
and one you dismiss comes back only when the state has ended and begun anew.
Without notifications or with the permission refused nothing takes their place in the app.

The line under the track title says **No sound output** while no output is open,
and the player keeps trying to open one.
Both apps open into the player without tracks:
the header and the switched-off controls stay in place,
the headline and sentence stand where the first track title would be,
and the buttons offer **Open a folder**,
plus **Allow access** on Android before the first ask.

A folder that cannot be written posts a system notification.
It has a **Learn more** action where the notification system supports actions,
and Settings shows the same line for as long as the folder cannot be written.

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
only the Linux `x86_64` build has been tried by hand;
the other desktop targets run automated tests on CI runners and have not been tried by hand on their platform.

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
The Android app asks for nothing at first launch.
The first screen offers **Allow access** and **Open a folder**,
and music access is requested only when you press **Allow access**;
notifications are requested once at the first measuring (D151,
D170).
A chosen folder plays without the music permission.

## Install

Open the [Music Player pre-release][release] and choose a file under **Assets**.
The filename includes the version and processor.
The same page provides [checksums](#verify-a-download) and license notices.

- Windows setup:
  `music-player-<version>-windows-x64-setup.exe` for an x64 PC,
  and `music-player-<version>-windows-arm64-setup.exe` for an arm64 PC.
  Run it once:
  it installs for your account only and asks no rights question,
  and adds Music Player to the Start menu,
  Open with and Default apps.
  Your settings and cache stay when you remove it under Installed apps.
  The plain programs are named in [Windows](#windows).
- Windows plain program:
  `music-player-<version>-windows-x64.exe` and `music-player-<version>-windows-arm64.exe`.
  `music-player-<version>-windows-x64-gnu.exe` is the same source for x64 built with MinGW-w64 and GNU ld,
  without Microsoft's toolchain;
   it needs no Visual C++ runtime either.
  `music-player-<version>-windows-x64-gnu-setup.exe` is the setup carrying that build.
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
- Flatpak (x86_64 only):
  `flatpak install --user https://music-player-flatpak.aquaticat.workers.dev/music-player.flatpakref`
  or `flatpak install --user dev.monochromatic.musicplayer.flatpak` installs it,
  and `flatpak update` brings newer releases from the player's own repository after either.
  The single file carries the repository's address,
  the runtime repository and the public signing key,
  so it installs while the repository does not answer,
  and later updates come from that repository too.
  The runtime comes from Flathub.
  It can read your Music folder from the installation on,
  and asks the system about drives so an eject lets go of them.
  The [desktop app's README](desktop-app/README.md#flatpak) says how the file and the repository are built.
- Android:
  `music-player-<version>-android-arm64-v8a.apk` for phones,
  tablets and foldables (64-bit ARM),
  and `music-player-<version>-android-x86_64.apk` for x86_64 devices and emulators.
- License notices:
   `music-player-<version>-desktop-third-party-licenses.txt` and
   `music-player-<version>-android-third-party-licenses.txt`
  (see [Third-party licenses](#third-party-licenses)).

### Platform testing

The [release record](../../doc/runbook/release-the-music-player.md) lists the devices and checks for each version.
[Limits of platform testing](../../doc/runbook/release-the-music-player.md#limits-of-platform-testing)
lists what the Windows,
macOS,
Alpine and Flatpak checks run and what they leave unverified.
CI runs automated tests on Windows under MSVC,
GNU and arm64,
runs the desktop tests and disk image check on macOS,
runs the Alpine tests and a window and sound check in containers,
and runs the desktop tests and a headless window check on the Flatpak.
Interactive playback on Windows,
macOS,
Linux arm64 and physical Alpine machines is outside these automated checks.

### Windows

Download `music-player-<version>-windows-x64-setup.exe` for an x64 PC,
or `music-player-<version>-windows-arm64-setup.exe` for an arm64 PC,
and run it once.
It installs for your account only and asks no rights question;
it adds Music Player to the Start menu,
Open with and Default apps,
and the media panel names it.
No program starts with Windows.
Your settings and cache stay when you remove it under Installed apps.
While Music Player runs,
setup and removal ask you to close it first.
The setup stores the program under `%LOCALAPPDATA%\Programs\Music Player`,
an uninstaller beside it,
a shortcut and registry entries under your account;
the plain programs named in this section store none of that.

Or download the plain `.exe` that matches your processor and run it.
On an x64 processor,
`windows-x64.exe` (built with Visual Studio's linker) and `windows-x64-gnu.exe` (built with
MinGW-w64 and GNU ld) are built from the same source;
choose the GNU file if you want a build without Microsoft's toolchain.
On an arm64 processor,
use `windows-arm64.exe`.
The x64 GNU build has its own setup file,
`music-player-<version>-windows-x64-gnu-setup.exe`.
Each plain file is one standalone program that needs no installer and no Visual C++ runtime.
Neither the setup nor the plain program is signed with a developer identity,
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
It needs a Wayland desktop,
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
apk add fontconfig font-dejavu pipewire-libs libgcc wayland-libs-client wayland-libs-egl libxkbcommon mesa-egl mesa-gles mesa-dri-gallium alsa-lib
```

`INSTALL.txt` inside the archive shows the runtime directory a plain Alpine install lacks and how to add a menu entry.
Without PipeWire the player plays through the default ALSA device.
It needs a Wayland compositor.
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
To update a release installation,
open the newer signed APK on the same device.
A locally signed debug build uses a different key.
Follow the [Android build instructions](android-app/README.md#build-install-and-run) to install it alongside the release
and keep the release app's data.

### Verify a download

Every file is attested with GitHub build provenance,
which binds its exact bytes to the workflow run that built it:

```bash
# Fails if the file was changed after the workflow built it.
gh attestation verify <file> --repo Aquaticats/Monochromatic

# Compare against the checksum file attached to the release.
sha256sum --check --ignore-missing SHA256SUMS
```

The runbook [`doc/runbook/release-the-music-player.md`](../../doc/runbook/release-the-music-player.md)
describes how releases are made,
and [`doc/decision/music-player-releases.md`](../../doc/decision/music-player-releases.md) records why.

## Build from source

[Pants](../../doc/runbook/pants.md) runs the supported build,
test,
lint,
install,
and run commands.
Run these commands from the repository root.

### Application icons

The [play triangle](desktop-app/asset/icon.svg) has equal sides.
Its center of mass sits at the center of the square,
so the tip has a narrower margin than the vertical side.
On computers a light outline lies on the same triangle in a thicker dark stroke,
so the icon shows on light and on dark surfaces;
its center and surround are transparent.
On Android the outline is white on the black background of the adaptive icon,
and themed launchers can tint the monochrome layer.

Run `pants --no-pantsd export-codegen //package/music-player/desktop-app:gen.icons` after changing the vector.
Commit the regenerated macOS and Windows icons.
Android's notifications and the adaptive foreground draw
[a vector of their own](android-app/app/src/main/res/drawable/ic_stat_analysis.xml).

### The desktop application

```bash
# Build a release binary.
pants --no-pantsd export-codegen //package/music-player/desktop-app:build

# Run against a folder, which becomes the source root.
pants --no-pantsd run //package/music-player/desktop-app:run -- path/to/music-folder

# Run desktop unit and UI-binding tests.
pants --no-pantsd run //package/music-player/desktop-app:test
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
pants --no-pantsd export-codegen //:prepare.android

# Install a separate debug copy on a development device or emulator.
# Pants's generated target receives only the variables it declares, so set the suffix in the target's declared environment.
env ORG_GRADLE_PROJECT_debugApplicationIdSuffix=.duck pants --no-pantsd export-codegen //package/music-player/android-app:install

# Run pure Kotlin unit tests.
pants --no-pantsd export-codegen //package/music-player/android-app:test.unit
```

The Android build produces `arm64-v8a` and `x86_64` native libraries.
Use an API 26 or later device or emulator.
The first screen offers **Allow access** and **Open a folder**;
music access is requested only when you press **Allow access**.

See [`android-app/README.md`](android-app/README.md) for native-build details,
release builds,
instrumented tests,
non-destructive device testing,
lint commands and control-sizing guidance.

### The shared true-peak core

```bash
pants --no-pantsd export-codegen //package/music-player/truepeak-core:test
pants --no-pantsd export-codegen //package/music-player/truepeak-core:lint.clippy
```

[`truepeak-core/README.md`](truepeak-core/README.md) explains its policy identity,
cache boundary,
public surface and staged migration status.
[`truepeak-core.bench/README.md`](truepeak-core.bench/README.md) documents
the corpus evaluation used to choose the current shared policy.

### The shared heading layout

Run `pants --no-pantsd export-codegen //package/music-player/paired-text:test` to check line breaks,
spacing and shortening on both sides of the slash.
The [paired text library](paired-text/README.md) explains how to supply measurements from a renderer.

### The shared Search core

Run `pants --no-pantsd export-codegen //package/music-player/search-core:test` to check the shared index,
matcher,
result ordering and root-order keys.
The [Search core library](search-core/README.md) explains its public surface,
UniFFI bindings and root-order data.

### The shared theme roles

Run `pants --no-pantsd export-codegen //package/music-player/theme-roles:test` to check the theme color roles,
their contrast fitting and the fixture shared with Android.
The [theme roles library](theme-roles/README.md) explains its public surface.

### The shared row templates

Run `pants --no-pantsd export-codegen //package/music-player/row-templates:test` to check the template parser,
evaluator,
mistake sentences,
typing help,
parsed-template cache and measure text.
The [row templates library](row-templates/README.md) explains its public surface.

### The shared folder rail

Run `pants --no-pantsd export-codegen //package/music-player/folder-rail:test` to check the folder rail sections,
accented-letter folding and letter-follow rule.
The [folder rail library](folder-rail/README.md) explains its public surface.

### The shared license notice blocks

Run `pants --no-pantsd export-codegen //package/music-player/license-notice-blocks:test` to check the notice splitter,
its block bounds and its linear-time growth test.
The [license notice blocks library](license-notice-blocks/README.md) explains its public surface.

### The shared play queue

Run `pants --no-pantsd export-codegen //package/music-player/play-queue:test` to check the playback modes,
page scope,
shuffle order and peek rule.
The [play queue library](play-queue/README.md) explains its public surface and UniFFI bindings.

### The shared playback session

Run `pants --no-pantsd export-codegen //package/music-player/play-session:test` to check the session record,
its stored names and defaults,
its tolerant reader and the start-place rules.
The [play session library](play-session/README.md) explains its public surface and UniFFI bindings.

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
Subfolder headers and the folder rail use the shared Search core's root-order keys.
The app restores the saved track before the rest of the folder walk finishes,
and tries folder time locks as each folder finishes listing.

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
Android calls the shared Search core through UniFFI's JNI backend,
and its folder rail and folder index use the shared root-order keys.
See [Android Search and folder order](android-app/README.md#shared-search-and-folder-order).
The cache service registers each view,
tries its time and Opus locks,
and reads a page at a time and ahead while scrolling.

### Shared heading layout

[`paired-text`](paired-text) chooses where to wrap or shorten the two names and where to draw them.
Each app measures the visible letters in its own fonts and keeps each name independently selectable.
See the [desktop measurements](desktop-app/README.md#how-the-heading-fits)
and the [Android measurements](android-app/README.md#how-the-heading-fits).

### Shared true-peak core

[`truepeak-core`](truepeak-core) holds the streaming true-peak meter,
gain math,
source contract,
window-placement math,
versioned policy identity,
and the encrypted peak-cache store and the cache files kept in the music folder.
It also holds the shared keystore notice decision and quiet retry schedule,
and each app keeps its own cache service,
platform keystore adapter and playback policy.
**The rule for peaks in both apps**:
measure and cache on disk and cache in memory aggressively,
and only evict what doesn't fit.
The shared core keeps meter,
gain and cache records aligned and leaves platform source access and higher-level
playback policy at their appropriate boundaries.

### Shared Search core

[`search-core`](search-core) holds the in-memory Search index,
matcher,
ranking,
results and ICU4X root-order collation keys shared by both apps.
The desktop app depends on it by path,
and Android calls it through UniFFI's JNI backend and the generated Kotlin bindings.
Search ties,
subfolder headers and the folder rail sort with its root-order keys.
See the [Search core library](search-core/README.md) for its public surface,
UniFFI bindings and root-order data.

### Shared theme roles

[`theme-roles`](theme-roles) holds the theme color roles and OKLCH color math the desktop app derives its colors from.
The desktop app depends on it by path,
and Android calls it through UniFFI's JNI backend and the generated Kotlin bindings.
The shared fixture is checked by the crate's tests.
See the [theme roles library](theme-roles/README.md) for its public surface.

### Shared row templates

[`row-templates`](row-templates) holds the row template parser,
evaluator,
mistake sentences,
typing help,
parsed-template cache and measure text.
The desktop app depends on it by path,
and Android calls it through JNI in its Rust crate;
its Kotlin template copy is gone.
See the [row templates library](row-templates/README.md) for its public surface.

### Shared folder rail

[`folder-rail`](folder-rail) holds the folder rail's writing-system sections,
cells,
accented-Latin folding and letter-follow rule.
The desktop app depends on it by path,
and Android calls it through UniFFI's JNI backend and the generated Kotlin bindings;
the Kotlin copies are gone.
See the [folder rail library](folder-rail/README.md) for its public surface.

### Shared license notice blocks

[`license-notice-blocks`](license-notice-blocks) holds the one splitter that turns the third-party notice text into
section titles,
subsection titles,
wrapped prose and preformatted lines,
each block bounded in line count.
The desktop app depends on it by path,
and Android calls it through UniFFI's JNI backend and the generated Kotlin bindings;
the Kotlin splitter is gone.
See the [license notice blocks library](license-notice-blocks/README.md) for its public surface.

### Shared play queue

[`play-queue`](play-queue) holds the playback modes,
page scope,
play order,
shuffle history and peek rule shared by both apps.
The desktop app depends on it by path,
and Android calls it through UniFFI's JNI backend and the generated Kotlin bindings;
the Kotlin queue copies are gone.
See the [play queue library](play-queue/README.md) for its public surface.

### Shared playback session

[`play-session`](play-session) holds the playback session record,
its stored field names and defaults,
the tolerant reader that refuses one broken field without losing the others,
and the start-place and Play-request song rules shared by both apps.
The desktop app depends on it by path,
and Android calls it through UniFFI's JNI backend and the generated Kotlin bindings;
each app keeps where its own file or preferences live and Android keeps its key store.
See the [play session library](play-session/README.md) for its public surface.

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
The apps share Search,
the true-peak meter,
gain math,
the encrypted peak-cache store,
the keystore notice and retry rules,
and deck heading layout.
Queueing,
pagination,
session handling,
decoding,
output,
and platform integration still have platform-specific implementations.

## Contributing

Start with the child README for the component you are changing,
then run its test and lint targets through Pants.
The package boundaries are deliberate:

- Change desktop UI,
   filesystem watching,
   desktop output,
   or desktop session behaviour in [`desktop-app`](desktop-app).
- Change Android Compose UI,
   Android services,
   media sources,
   permissions,
   or Android playback control behaviour in [`android-app`](android-app).
- Change shared peak measurement,
  gain math,
  the encrypted peak-cache store or keystore notice rules in [`truepeak-core`](truepeak-core),
  with its tests and corpus evaluation considered together.
- Change shared Search indexing,
  matching,
  ranking,
  folder order or root-order collation data in [`search-core`](search-core),
  with its desktop and Android bindings considered together.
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
- [Shared Search plan](../../doc/planning/music-player-shared-search-on-uniffis-jni-backend.md)
- [Shared Search owner answers](../../doc/decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md)
- [Peak cache repository plan](../../doc/planning/music-player-peak-cache-repo-plan.md)
- [Peak cache owner answers](../../doc/decision/owner-answers-of-2026-12-20-the-peak-caches-missing-parts.md)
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
whose desktop crates come from the project's fork [`Aquaticat/slint`](https://github.com/Aquaticat/slint) (D218),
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
Write the notices locally with `pants --no-pantsd export-codegen //package/music-player/desktop-app:notices` or
`pants --no-pantsd export-codegen //package/music-player/android-app:notices`.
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
- `volume_up` and `volume_off`,
  for the Volume row of both apps,
  the second at 0%.
- `format_size`,
  for the Android Text size row,
  scaled onto the same 960 unit grid as the other Android icons.
- `memory`,
  for the Memory for track levels row of both apps.
- `license`,
  for the Licenses row of both apps.
- `shield`,
  for the Android Permissions row,
  and `library_music` and `notifications`,
  for its page's entries.

Each app embeds the path data as vector code,
with no icon font and no network access at run time.
Both apps read it from the desktop's shared Slint files,
including `desktop-app/ui/settings.slint`,
`desktop-app/ui/setting_switch.slint`,
`desktop-app/ui/memory_page.slint`
and `desktop-app/ui/permissions_page.slint`.
