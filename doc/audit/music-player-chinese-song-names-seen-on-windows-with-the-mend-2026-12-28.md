# Chinese song names with the mend on an English Windows, tried in a guest on 2026-12-28

This is **written by Claude**.
Unapproved and non-final.
This run did the trial and wrote this record;
the owner's request is in `package/music-player/design/decisions.md` D197,
and the mend is branch `fix/music-player-desktop-app-windows-draws-every-installed-chinese-character`,
merged into this branch as commit `54977325f22`.
The trial changed nothing in the player beyond the README correction named in the Changes section.

**Result:**
the Windows program built from the branch with the mend draws every character of `牙医预约` and `这里说话`
with both renderers on the same English Windows guest setup as the trial without the mend.
The control U+31350 is still missing:
a blank gap on the software renderer and a thin empty box on FemtoVG.
The title pixels of the rows `聽話的龍`,
`日本語の歌` and `한국어노래`,
and of both control rows,
are identical to the released alpha.6 in both renderers.

## What the pictures show

### The software renderer

![The player with the mend on the software renderer](https://monochromatic-lfs.aquaticat.workers.dev/9e74700e39d8353aeb08f1a9895b1b4e62be2db3c84949209ba119bf0fe18341/doc/audit/music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-mend-software-maximized.png)

The tracks pane of that picture,
enlarged three times:
![Enlarged tracks of the software renderer picture](https://monochromatic-lfs.aquaticat.workers.dev/04ad1ad66239f9d04f40b1218afa14294f130e59da7c467d49688fcfc97e005c/doc/audit/music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-mend-software-tracks-crop-3x.png)

The two changed rows,
enlarged six times:
![The two changed rows with the mend on the software renderer](https://monochromatic-lfs.aquaticat.workers.dev/3686c24463e515b8c4df3f2dcecdbad7e59c803d7ce8b6d5e1cd6d4943bf082d/doc/audit/music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-mend-software-changed-rows-6x.png)

On the plain guest the default launch rendered with the software renderer,
as in the trial without the mend.
With the mend:

- `牙医预约.wav` shows `牙医预约` in full.
  The first two characters `牙医` are pixel-identical to the released picture.
  The join between two faces falls between `医` and `预`:
  the old fallback face draws `牙医` and the appended Chinese family draws `预` and `约`,
  and in this renderer the old glyphs are about 12 px high while `预` and `约` are about 14 px high.
- `这里说话.wav` shows `这里说话` in full.
  Two joins fall inside the name:
  `这` uses the appended Chinese family,
  `里` keeps the old fallback face,
  and `说` and `话` use the appended Chinese family again.
  In this renderer `里` is about 12 px wide and 11 px high against about 14 px for the new glyphs,
  so the middle character looks smaller than its neighbours.
- `牙医预约 日本語 한국어.wav` shows every character.
  A join falls between `医` and `预`;
  after `预约`,
  `日本語` keeps the Japanese fallback face and `한국어` keeps the Korean fallback face,
  as they do in their own rows.
- `CONTROL 牙 OK.wav` still shows `牙`.
- `CONTROL 𱍐 BOX.wav` still has a blank gap between `CONTROL` and `BOX`.
- `聽話的龍.wav`,
  `日本語の歌.wav` and `한국어노래.wav` show the same glyphs as the released picture.

### FemtoVG

![The player with the mend on the FemtoVG renderer](https://monochromatic-lfs.aquaticat.workers.dev/a1074fd68998fa704ba9a2edd69623efc51171997cf1dab65e4a5231409c6af8/doc/audit/music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-mend-femtovg-maximized.png)

The tracks pane of that picture,
enlarged three times:
![Enlarged tracks of the FemtoVG picture](https://monochromatic-lfs.aquaticat.workers.dev/eb1e460db62e5afdee967ccf2dbaa32e59987683650cddf3ec33f84062120e8c/doc/audit/music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-mend-femtovg-tracks-crop-3x.png)

The two changed rows,
enlarged six times:
![The two changed rows with the mend on FemtoVG](https://monochromatic-lfs.aquaticat.workers.dev/08755845286ba427cb95cefaa6ae9b64f3e6b4645d170dca3279d378acf72d76/doc/audit/music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-mend-femtovg-changed-rows-6x.png)

With Mesa llvmpipe as the OpenGL 2 driver in the same guest,
the mend removes every thin empty box from the five simplified characters:

- `牙医预约.wav` shows `牙医预约`.
  `牙医` is pixel-identical to the released picture and `预` and `约` are drawn by the appended Chinese family;
  the join between the two faces falls between `医` and `预`.
- `这里说话.wav` shows `这里说话`.
  The joins fall between `这` and `里`,
  and between `里` and `说`:
  `这`,
  `说` and `话` come from the appended Chinese family while `里` keeps the old fallback face,
  visibly narrower than its neighbours in this renderer.
- `牙医预约 日本語 한국어.wav` shows every character,
  with the Japanese and Korean words on their own fallback faces.
- `CONTROL 牙 OK.wav` still shows `牙`.
- `CONTROL 𱍐 BOX.wav` still shows one thin empty box for U+31350 between `CONTROL` and `BOX`.
- `聽話的龍.wav`,
  `日本語の歌.wav` and `한국어노래.wav` show the same glyphs as the released picture.

## The guest, the player and the fonts

**Windows:**
one fresh local `libvirt` guest made on 2026-12-28 from the `windows-desktop` image,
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
The probe output is in [windows-environment.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/windows-environment.txt).
`C:\Windows\Fonts` held 337 files,
and the registry listing is in
[windows-fonts-installed.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/windows-fonts-installed.txt).
The Chinese faces were Microsoft YaHei and Microsoft YaHei UI,
SimSun and NSimSun,
Microsoft JhengHei and Microsoft JhengHei UI,
MingLiU,
PMingLiU and MingLiU_HKSCS;
the Japanese faces were MS Gothic,
MS UI Gothic,
MS PGothic,
Yu Gothic and Yu Gothic UI;
the Korean faces were Malgun Gothic,
Gulim,
GulimChe,
Dotum and DotumChe.

**Player pictures:**

- The released `music-player-0.2.1-alpha.6-windows-x64.exe` from GitHub release `music-player-v0.2.1-alpha.6`,
  whose SHA-256 is `23f7040229c3842984b6f6e42de6833c9ca0a71d482a74f4fd2ced2051257d36`,
  matching `SHA256SUMS`
  ([sha256-verification.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/sha256-verification.txt)).
- The Windows program built from branch `docs/music-player-chinese-song-names-seen-on-windows-with-the-mend`
  at merge commit `54977325f22`
  with `pants --no-pantsd export-codegen //package/music-player/desktop-app:build.windows-gnu`
  on Linux in its container target,
  SHA-256 `de976d5bbee232c90dd9b024f7a8aea6df3f20d79ba8466c6b24cabfe0c08268`
  ([player-hashes.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-hashes.txt)).
  The product and file version stayed `0.2.1-alpha.6`.

**The added font families:**
the mend logs one line on every Windows start
([font-log-line.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/font-log-line.txt)):

```text
# doc/audit/music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/font-log-line.txt
2026-12-28T11:04:05.864487Z  INFO music_player::main_startup_backend: added the installed Chinese fonts to Slint's fallback for Han characters families=Microsoft YaHei UI, Microsoft YaHei, Microsoft JhengHei UI, SimSun
```

The same line appears in the FemtoVG run's log.
The old fallback family that draws `牙医` and `里` is not logged;
that those characters keep it rests on the append order in `slint_han_fallback_fonts.rs`
and on their glyphs matching the released picture.

## The songs and controls

The same one-second,
8 kHz,
mono,
16-bit silent WAV was copied under the same names as in the trial without the mend,
with the library root at `C:\TrialMusic`:

- `牙医预约.wav`
- `这里说话.wav`
- `聽話的龍.wav`
- `日本語の歌.wav`
- `한국어노래.wav`
- `牙医预约 日本語 한국어.wav`
- `CONTROL 牙 OK.wav`
- `CONTROL 𱍐 BOX.wav`

The UTF-8 bytes of every name are in
[guest-music-files-created.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/guest-music-files-created.txt).

## The released pictures in the same guest

The released build was run in the same guest as the mend build,
with the same library and window size,
and its pictures are kept beside the mend pictures:

- Software renderer:
  [player-release-software-maximized.png](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-release-software-maximized.png)
  and
  [player-release-software-tracks-crop-3x.png](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-release-software-tracks-crop-3x.png).
- FemtoVG:
  [player-release-femtovg-maximized.png](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-release-femtovg-maximized.png)
  and
  [player-release-femtovg-tracks-crop-3x.png](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-release-femtovg-tracks-crop-3x.png).

A pixel comparison of the title boxes of the rows `聽話的龍`,
`日本語の歌`,
`한국어노래`,
`CONTROL 牙 OK` and `CONTROL 𱍐 BOX` between the released and mend pictures found no differing pixel
in either renderer.
The released software and FemtoVG pictures show the same blank gaps and thin boxes as the trial without the mend.

Mesa llvmpipe `26.3.3` (`opengl32.dll` and `libgallium_wgl.dll`) sat in `C:\Trial\` beside both programs,
with `GALLIUM_DRIVER=llvmpipe` and `MESA_GL_VERSION_OVERRIDE=4.5` for the FemtoVG runs.
The running process listed both DLLs among its modules in both FemtoVG runs
([loaded-modules-femtovg.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/loaded-modules-femtovg.txt)).

## Startup time

The measurement helper ran in the signed-in Administrator session 1 through Task Scheduler.
For each run it started the program with argument `C:\TrialMusic`,
started a stopwatch immediately before `Process.Start`,
and polled the Win32 top-level windows of that process every turn until a visible window with a non-empty title appeared.
It recorded the elapsed milliseconds to the first such window,
then killed the process and waited 600 ms before the next run.
The runs alternated released then mend,
five pairs,
after the screenshot runs had filled the library cache.
Every run reached its window.
The raw output is in
[startup-times.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/startup-times.txt).

Times from process start to first window,
in run order:

- Run 1:
  released `515.60` ms,
  mend `107.42` ms.
- Run 2:
  released `80.58` ms,
  mend `65.52` ms.
- Run 3:
  released `93.64` ms,
  mend `51.64` ms.
- Run 4:
  released `50.85` ms,
  mend `68.50` ms.
- Run 5:
  released `102.39` ms,
  mend `101.43` ms.

The released times have median `93.64` ms and range `464.75` ms,
where the range comes from the first run at `515.60` ms;
without that first run its range is `51.54` ms.
The mend times have median `68.50` ms and range `55.78` ms.
The difference of medians is `25.14` ms,
smaller than the spread between equal runs in either arm,
including the released arm without its first run,
so this trial measures no startup-time difference.

## Limits and what is open

- The guest is Windows Server 2025 Standard Evaluation with Desktop Experience,
  not a Windows 11 client.
- Mesa llvmpipe is a stand-in for a hardware OpenGL driver;
  the plain guest used the software renderer,
  whose missing glyph U+31350 is a blank gap rather than a box.
- The old fallback family is not named by the log;
  the record infers which characters keep it from the append order and from pixel identity with the released build.
- The first released timing run was slower than the other released runs;
  the conclusion holds both with its full range and without it.
- No player code was changed in this trial;
  the mend itself is the branch named in the Changes section.

## Changes

- `package/music-player/desktop-app/README.md`:
  corrected the Typeface sentence that said the addition had not yet been seen on a real Windows
  to state what this guest run saw.
- This record and its evidence files under `doc/audit/music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/`.

Nothing in `doc/decision/` or `doc/handover/` was edited,
and the player version was not changed.

## Files in the record folder

- [font-log-line.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/font-log-line.txt)
- [guest-music-files-created.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/guest-music-files-created.txt)
- [loaded-modules-femtovg.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/loaded-modules-femtovg.txt)
- [player-hashes.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-hashes.txt)
- [player-mend-femtovg-changed-rows-6x.png](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-mend-femtovg-changed-rows-6x.png)
- [player-mend-femtovg-maximized.png](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-mend-femtovg-maximized.png)
- [player-mend-femtovg-tracks-crop-3x.png](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-mend-femtovg-tracks-crop-3x.png)
- [player-mend-software-changed-rows-6x.png](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-mend-software-changed-rows-6x.png)
- [player-mend-software-maximized.png](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-mend-software-maximized.png)
- [player-mend-software-tracks-crop-3x.png](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-mend-software-tracks-crop-3x.png)
- [player-release-femtovg-maximized.png](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-release-femtovg-maximized.png)
- [player-release-femtovg-tracks-crop-3x.png](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-release-femtovg-tracks-crop-3x.png)
- [player-release-software-maximized.png](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-release-software-maximized.png)
- [player-release-software-tracks-crop-3x.png](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/player-release-software-tracks-crop-3x.png)
- [sha256-verification.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/sha256-verification.txt)
- [startup-times.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/startup-times.txt)
- [windows-environment.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/windows-environment.txt)
- [windows-fonts-installed.txt](music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28/windows-fonts-installed.txt)
