# Chinese song names on an English Windows, tried in a guest on 2026-12-28

This is **written by Claude**.
Unapproved and non-final.
This run did the trial and wrote this record;
the owner's request is in `package/music-player/design/decisions.md` D197,
and the coordinating session owns the mend.
The trial changed nothing in the player.

**Result:**
with Slint 1.19.1 on an English Windows where Microsoft YaHei and SimSun are installed,
the player does not fall back to those Chinese fonts for simplified Chinese characters
that the Japanese fallback face lacks.
On the FemtoVG renderer the missing characters show as thin empty boxes.
On the software renderer they leave blank gaps,
because that renderer skips glyph zero.
In both cases the characters are unreadable when a song name uses them.

## The guest, the player and the fonts

**Windows:**
one local `libvirt` guest named `cnfonts-1`,
made on 2026-12-28T09:10:49Z from the `windows-desktop` image,
with 4 vCPUs,
8 GiB of memory and a 64G disk.
It is `Microsoft Windows Server 2025 Standard Evaluation` with Desktop Experience,
version `10.0.26100`,
build `26100`,
64-bit.
The system language is `en-US` (OSLanguage 1033),
and the system locale,
UI culture and culture all read `en-US`.
Administrator was signed in on console session 1.
Its video controller is `Microsoft Basic Display Adapter` (`SeaBIOS VBE(C) 2011`).
The full probe output is in [windows-environment.txt](music-player-chinese-song-names-on-an-english-windows-2026-12-28/windows-environment.txt).

**Player:**
the release file `music-player-0.2.1-alpha.6-windows-x64.exe`
from GitHub release `music-player-v0.2.1-alpha.6`.
Its SHA-256 is `23f7040229c3842984b6f6e42de6833c9ca0a71d482a74f4fd2ced2051257d36`,
which matches the line for that file in the release's `SHA256SUMS`
([sha256-verification.txt](music-player-chinese-song-names-on-an-english-windows-2026-12-28/sha256-verification.txt)).
The binary reports product and file version `0.2.1-alpha.6`.

**Slint and fontique:**
at tag `music-player-v0.2.1-alpha.6` (commit `8c85989661d`),
`package/music-player/desktop-app/Cargo.lock` holds
`slint 1.19.1`,
`i-slint-core 1.19.1`,
`parley 0.12.0` and `fontique 0.12.0`.

**Fonts installed:**
`C:\Windows\Fonts` held 337 files.
The full font registry listing is in
[windows-fonts-installed.txt](music-player-chinese-song-names-on-an-english-windows-2026-12-28/windows-fonts-installed.txt).
Chinese faces present:
Microsoft YaHei and Microsoft YaHei UI (`msyh.ttc`),
SimSun and NSimSun (`simsun.ttc`),
Microsoft JhengHei and Microsoft JhengHei UI (`msjh.ttc`),
MingLiU,
PMingLiU and MingLiU_HKSCS (`mingliu.ttc`).
Japanese faces present:
MS Gothic,
MS UI Gothic and MS PGothic (`msgothic.ttc`),
and Yu Gothic,
Yu Gothic UI and their weight variants (`YuGoth*.ttc`).
Korean faces present:
Malgun Gothic and its weight variants,
and Gulim,
GulimChe,
Dotum and DotumChe (`gulim.ttc`).

## The songs and controls

A one-second,
8 kHz,
mono,
16-bit silent WAV was copied under these names
in `C:\TrialMusic\songs\`,
with the player's library root at `C:\TrialMusic`:

- `牙医预约.wav`
- `这里说话.wav`
- `聽話的龍.wav`
- `日本語の歌.wav`
- `한국어노래.wav`
- `牙医预约 日本語 한국어.wav`
- `CONTROL 牙 OK.wav`
- `CONTROL 𱍐 BOX.wav`

The last name holds U+31350,
a CJK Unified Ideographs Extension H character
that no installed font covers,
so it serves as the control that must show a missing glyph.
`CONTROL 牙 OK.wav` holds U+7259,
which both the Japanese and the Chinese fonts cover,
so it serves as the control that must render.
The UTF-8 bytes of every name are recorded in
[guest-music-files-created.txt](music-player-chinese-song-names-on-an-english-windows-2026-12-28/guest-music-files-created.txt).

## What the pictures show

### The plain guest, software renderer

![The player on the plain guest, software renderer](https://monochromatic-lfs.aquaticat.workers.dev/09e8b991ccac5126c36d4cbef8220823d0d9c7f32126e60dfcdb06a50f490a4b/doc/audit/music-player-chinese-song-names-on-an-english-windows-2026-12-28/player-plain-windows-software-maximized.png)

The tracks pane of that picture,
enlarged three times:
![Enlarged tracks of the software renderer picture](https://monochromatic-lfs.aquaticat.workers.dev/3f458c1878b9e567030f8df68914a5fc12f7f07f29b203603e932302914366ae/doc/audit/music-player-chinese-song-names-on-an-english-windows-2026-12-28/player-plain-windows-software-tracks-crop-3x.png)

On the plain guest the player's default launch rendered the window area
pixel for pixel the same as a launch with `SLINT_BACKEND=software`.
The software renderer skips glyph zero
(`i-slint-renderer-software-1.19.1/lib.rs:3842-3844`:
`let Some(id) = std::num::NonZero::new(positioned_glyph.id as u16) else { continue; };`),
so these characters leave empty gaps:

- `牙医预约.wav` shows `牙医`,
  with a blank gap where `预` and `约` belong.
- `这里说话.wav` shows only `里`,
  with blank gaps where `这`,
  `说` and `话` belong.
- `牙医预约 日本語 한국어.wav` shows `牙医`,
  a gap,
  then `日本語 한국어`.
- `CONTROL 𱍐 BOX.wav` shows `CONTROL`,
  a gap,
  then `BOX`.

These characters render on the same picture:

- `牙` and `医` in the simplified rows.
- `聽話的龍` in full.
- `日本語の歌` in full.
- `里` in `这里说话.wav`.
- `한국어노래` in full.
- The control `CONTROL 牙 OK.wav`,
  including `牙`.

### The same guest with an OpenGL 2 driver, FemtoVG renderer

![The player with Mesa llvmpipe, FemtoVG renderer](https://monochromatic-lfs.aquaticat.workers.dev/cde1143690d876660587de3fdfdf2dd0a636b6ea673d28c0a219d0ea32757f17/doc/audit/music-player-chinese-song-names-on-an-english-windows-2026-12-28/player-with-opengl2-femtovg-maximized.png)

The tracks pane of that picture,
enlarged three times:
![Enlarged tracks of the FemtoVG renderer picture](https://monochromatic-lfs.aquaticat.workers.dev/e978ffe567c96b8fb9c5716c6d595d01db46c51b699dd23cf0ceb7d99fd0a89b/doc/audit/music-player-chinese-song-names-on-an-english-windows-2026-12-28/player-with-opengl2-femtovg-tracks-crop-3x.png)

The plain guest's player used the software renderer,
and Slint's FemtoVG renderer requires OpenGL 2.0
(`i-slint-backend-winit-1.19.1/renderer/femtovg.rs:57`).
To see the renderer a Windows desktop with a working graphics driver uses,
Mesa llvmpipe `26.3.3` (`opengl32.dll` and `libgallium_wgl.dll`) was put in `C:\Trial\`
beside the player,
with `GALLIUM_DRIVER=llvmpipe` and `MESA_GL_VERSION_OVERRIDE=4.5`.
The running process listed `C:\Trial\opengl32.dll` and
`C:\Trial\libgallium_wgl.dll` among its modules,
and the missing characters now show as
thin,
empty rectangular boxes instead of blank gaps.
The Mesa DLLs are a stand-in for a desktop's graphics driver;
the system `opengl32.dll` was not replaced.

On this picture the boxes stand for these characters:

- `预` (U+9884) in `牙医预约.wav` and in the mixed name.
- `约` (U+7EA6) in `牙医预约.wav` and in the mixed name.
- `这` (U+8FD9) in `这里说话.wav`.
- `说` (U+8BF4) in `这里说话.wav`.
- `话` (U+8BDD) in `这里说话.wav`.
- `𱍐` (U+31350) in the control `CONTROL 𱍐 BOX.wav`.

No box appears for these characters:

- `牙` (U+7259),
  `医` (U+533B) and `里` (U+91CC).
- `聽` (U+807D),
  `話` (U+8A71),
  `的` (U+7684) and `龍` (U+9F8D).
- `日本語の歌`.
- `한국어노래`.
- `CONTROL 牙 OK.wav`.

The exact font coverage of each character was read in the guest with
`System.Windows.Media.FontFamily` and `CharacterToGlyphMap`
([guest-filename-font-coverage.txt](music-player-chinese-song-names-on-an-english-windows-2026-12-28/guest-filename-font-coverage.txt)).
`预`,
`约`,
`这`,
`说` and `话` are present in all the Chinese faces installed
and in none of the Japanese faces installed.
`牙`,
`医`,
`里`,
the traditional characters and the Japanese text are present
in the installed Japanese faces.
The Korean syllables are present only in the installed Korean faces.
U+31350 is present in none of the installed faces.

## Why the Chinese faces are not used

The fontique and Slint source in the lock gives this chain:

- Slint lays text out with the requested family followed by two generic families,
  `SystemUi` and `SansSerif`
  (`i-slint-core-1.19.1/textlayout/sharedparley/shaping.rs:93-107`,
  `i-slint-common-1.19.1/sharedfontique.rs:221-222`).
- Fontique's DirectWrite backend asks Windows for a fallback family by script
  (`fontique-0.12.0/src/backend/dwrite.rs:114-122`),
  and passes the script's sample text and a locale to `IDWriteFontFallback::MapCharacters`
  (`fontique-0.12.0/src/backend/dwrite.rs:204-233`).
- The Han script's sample text is the single character `今`
  (`fontique-0.12.0/src/script.rs:103`).
- Parley sets that fallback key for each itemized segment
  (`parley-0.12.0/src/shape/mod.rs:311`)
  and chooses the best coverage among the families in the query
  (`parley-0.12.0/src/shape/mod.rs:403-436`).
Inferred from the characters that render and the source lines named here,
because fontique's chosen family is not logged:
on this en-US guest the family Windows gives for `今` covers
`牙`,
  `医`,
  `里`,
  `聽`,
  `話`,
  `的`,
  `龍` and the Japanese text,
and does not cover `预`,
  `约`,
  `这`,
  `说` or `话`.
Those five characters therefore end at the first font with glyph zero,
not at the installed Microsoft YaHei or SimSun.

The boxes drawn by FemtoVG are missing glyph zero passed to femtovg
(`i-slint-renderer-femtovg-1.19.1/itemrenderer.rs:1078`).
This matches Slint issue 14829,
which reports the same fault with Slint 1.18.1
and its Skia renderer.

## Can the player add the installed Chinese fonts through `unstable-fontique-012`?

Read from the source of the locked Slint 1.19.1:
yes.
The feature exists in `slint-1.19.1/Cargo.toml:213-216`:

```toml
# slint-1.19.1/Cargo.toml
unstable-fontique-012 = [
    "i-slint-common/shared-fontique",
    "i-slint-core/shared-parley",
]
```

With that feature `slint-1.19.1/lib.rs:747-835` exports
`slint::fontique_012::{fontique, shared_collection, set_shared_collection}`.
`shared_collection()` returns the thread's `fontique::Collection`
and `set_shared_collection` installs one before the Slint platform starts.
`fontique::Collection::register_fonts` accepts the bytes of a font or a font collection,
and `append_fallbacks` attaches it to a `FallbackKey`,
as the Slint test `slint-1.19.1/tests/fontique_shared_collection.rs` does.

In the player that could mean reading an installed Chinese face
such as `C:\Windows\Fonts\msyh.ttc` at startup,
registering its bytes,
and appending its family to the `Hani` fallback key,
or setting it as a generic family.
The source also shows an existing route without the feature:
`SLINT_DEFAULT_FONT` and `SLINT_FONT_PATH` in
`i-slint-common-1.19.1/sharedfontique.rs:92-166` register fonts
and set the generic families.

The feature is described in its own source as unstable and subject to change
in minor releases.
This trial did not build or run the player with the feature,
because the brief for this trial says to change nothing in the player.

## Limits and what is open

- The guest is Windows Server 2025 Standard Evaluation with Desktop Experience,
  not a Windows 11 client.
  It carries the Microsoft YaHei,
  SimSun,
  MingLiU and JhengHei Chinese faces
  and the Japanese faces listed in "The guest,
  the player and the fonts".
  A Windows 11 client was not tried.
- The plain guest's software renderer shows the missing glyphs as blank gaps,
  not boxes.
  The boxes in this record come from the same guest with Mesa llvmpipe as a stand-in
  OpenGL 2 driver,
  which makes the player choose FemtoVG.
  The renderer choice on the plain guest rests on the pixel-identical window area
  against an explicit `SLINT_BACKEND=software` launch.
- A direct WGL version probe was attempted and failed with
  `wglCreateContext failed 2000` from `C:\WINDOWS\SYSTEM32\opengl32.dll`;
  it is not used as evidence.
- The mend itself is not part of this trial.

## How to repeat it

1.  Download `music-player-0.2.1-alpha.6-windows-x64.exe` and `SHA256SUMS`
    from the GitHub release `music-player-v0.2.1-alpha.6`,
    and check `sha256sum --check` for that file.
2.  Make a guest with `mvm --backend libvirt create --image windows-desktop cnfonts-1`.
3.  Copy the program to `C:\Trial\music-player.exe`.
4.  Make a one-second 8 kHz mono 16-bit silent WAV and copy it to
    `C:\TrialMusic\songs\` with the names listed in
    [The songs and controls](#the-songs-and-controls).
5.  Because `mvm exec` runs as `SYSTEM` in session 0,
    start the program in the signed-in Administrator session through Task Scheduler
    (`/RU Administrator /RP mvm /IT`,
    `/SC ONCE /ST 23:59`,
    then `/Run`),
    with working directory `C:\Trial` and argument `C:\TrialMusic`.
6.  Maximize its window and save the screen with
    `mvm --backend libvirt screenshot cnfonts-1 <file>.png`.
7.  To see the FemtoVG boxes,
    extract `x64/opengl32.dll` and `x64/libgallium_wgl.dll`
    from `mesa3d-26.3.3-release-msvc.7z` of `pal1000/mesa-dist-win` release `26.3.3`,
    put them in `C:\Trial\` beside the program,
    start the program with `GALLIUM_DRIVER=llvmpipe` and `MESA_GL_VERSION_OVERRIDE=4.5`,
    maximize and screenshot again.
8.  Destroy the guest with `mvm --backend libvirt destroy cnfonts-1`.

Commands used for the screenshots,
in order,
with their arguments:
`mvm --backend libvirt create --image windows-desktop cnfonts-1`,
`mvm --backend libvirt push cnfonts-1 <host file> <guest path>`,
`mvm --backend libvirt exec cnfonts-1 -- <PowerShell command>`,
`mvm --backend libvirt screenshot cnfonts-1 <host png>`,
`mvm --backend libvirt destroy cnfonts-1`.
The guest `cnfonts-1` was destroyed when this trial ended.

## Files in the record folder

- [windows-environment.txt](music-player-chinese-song-names-on-an-english-windows-2026-12-28/windows-environment.txt)
- [windows-fonts-installed.txt](music-player-chinese-song-names-on-an-english-windows-2026-12-28/windows-fonts-installed.txt)
- [guest-filename-font-coverage.txt](music-player-chinese-song-names-on-an-english-windows-2026-12-28/guest-filename-font-coverage.txt)
- [guest-music-files-created.txt](music-player-chinese-song-names-on-an-english-windows-2026-12-28/guest-music-files-created.txt)
- [sha256-verification.txt](music-player-chinese-song-names-on-an-english-windows-2026-12-28/sha256-verification.txt)
- [player-plain-windows-software-maximized.png](music-player-chinese-song-names-on-an-english-windows-2026-12-28/player-plain-windows-software-maximized.png)
- [player-plain-windows-software-tracks-crop-3x.png](music-player-chinese-song-names-on-an-english-windows-2026-12-28/player-plain-windows-software-tracks-crop-3x.png)
- [player-with-opengl2-femtovg-maximized.png](music-player-chinese-song-names-on-an-english-windows-2026-12-28/player-with-opengl2-femtovg-maximized.png)
- [player-with-opengl2-femtovg-tracks-crop-3x.png](music-player-chinese-song-names-on-an-english-windows-2026-12-28/player-with-opengl2-femtovg-tracks-crop-3x.png)
