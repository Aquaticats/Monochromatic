# monochromatic-system-monitor-app

Monochromatic System Monitor draws everything a Linux computer reports about itself as line graphs on one page.

It exists because KDE's System Monitor cannot show the used space of a ZFS pool
([KDE bug 420018](https://bugs.kde.org/show_bug.cgi?id=420018)).
[The numbers](../core-rust/README.md) come from a package of their own.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://monochromatic-lfs.aquaticat.workers.dev/71d2b8059f901a3320095b26435538994bb8efe7a4f762f5b1480bbce7273f10/package/system-monitor/app/asset/readme/page-dark.avif">
  <img src="https://monochromatic-lfs.aquaticat.workers.dev/121ce2ee11fc93700bcb1e80689d1e6c9fe9e485c53ebd77b4141d47527c9184/package/system-monitor/app/asset/readme/page-light.avif" alt="The window at the first start, with a graph for everything the computer reports">
</picture>

Graphs can be moved,
resized,
merged,
copied and hidden:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://monochromatic-lfs.aquaticat.workers.dev/9a8af10e2f7565706e4dad4a6eec54ac2ea070500035d030edb8e1ad66f1c05c/package/system-monitor/app/asset/readme/arranged-dark.avif">
  <img src="https://monochromatic-lfs.aquaticat.workers.dev/b3418e3fc04d053949f533b584c6f0af4f6901107c173d254a29e6c20dd48fa5/package/system-monitor/app/asset/readme/arranged-light.avif" alt="Six large graphs: processor, memory, use and temperatures of a graphics card, a disk and Wi-Fi">
</picture>

## Releases

[Every release](https://github.com/Aquaticats/Monochromatic/releases?q=system-monitor-v&expanded=true)
has a program for Intel and AMD computers and one for ARM.
Each one is tested,
built and published by
[a workflow](https://github.com/Aquaticats/Monochromatic/actions/workflows/system-monitor-release.yml).
All of them are marked as pre-releases,
because the program is still changing,
so GitHub never shows one as the latest release.
[How to install one](#install),
and [how one is made](../../../doc/runbook/release-the-system-monitor.md).

## Start

It needs a desktop that runs Wayland or X11,
a Vulkan driver,
`libfontconfig.so.1`
and,
for a downloaded program,
glibc 2.39 or newer.
Without a graphics card,
`SLINT_WGPU_CPU=1` allows Mesa's software driver,
which costs more.

```sh
cd package/system-monitor/app
cargo run --release
```

## Options

- `--version` prints `monochromatic-system-monitor <version>`,
  and exits with status 0.
- `--licenses` prints the license notices embedded in the program,
  byte for byte,
  and exits with status 0.
- `--help` prints the options,
  and exits with status 0.
- Both `--version` and `--licenses` answer before the program asks for a display,
  a graphics card or a home folder.
- An unknown argument is refused on standard error,
  with a failing status.

## Install

Download the archive for your computer from
[the releases](https://github.com/Aquaticats/Monochromatic/releases?q=system-monitor-v&expanded=true):
`linux-x64` for Intel and AMD,
`linux-arm64` for ARM.

```sh
# in the folder of the download
tar --extract --gzip --file system-monitor-<version>-linux-x64.tar.gz
cd system-monitor-<version>-linux-x64
install -D --mode=755 bin/monochromatic-system-monitor ~/.local/bin/monochromatic-system-monitor
install -D --mode=644 share/applications/monochromatic.system-monitor.desktop ~/.local/share/applications/monochromatic.system-monitor.desktop
```

Or build it yourself,
and install the same two files:

```sh
cd package/system-monitor/app
cargo build --release
install -D --mode=755 target/release/monochromatic-system-monitor ~/.local/bin/monochromatic-system-monitor
install -D --mode=644 share/applications/monochromatic.system-monitor.desktop ~/.local/share/applications/monochromatic.system-monitor.desktop
```

The second file puts the program into the desktop's menu and gives its window an icon:
on Wayland a desktop looks for the icon in the menu entry with the name of the window's app id.
Without it the window has the desktop's icon for unknown programs.

## What it shows

One reading a second,
from the moment the window opens.
Readings are gone when it closes.
A minimized window goes on reading and stops drawing.

At the first start every line has a graph:
the processor as a whole and the memory first,
then each graphics card,
disk and connection with everything about it side by side,
then each thread of the processor.
The page scrolls.

- Lines that are parts of one whole stand on top of each other.
- Lines that can cross differ in their dashes and not only in their colour,
  and the short piece in front of a name shows them.
  No peak and no valley ever falls into a gap
  ([how](../../dash-layout/core-rust/README.md)).
- Where a reading has a limit,
  the line at the limit turns red and lights up from 90% of it on.
  The limit is told by the computer,
  like the size of the memory or the temperature at which a disk switches off,
  or by the maker of an AMD processor.
  It is never guessed:
  the speed of a disk or of Wi-Fi has none,
  and its graph stays grey.
  A reading above its limit makes the scale longer,
  and the line stays where the limit is.
- The load is the average of the last minute.
- The use of an AMD graphics card has a second line for its memory,
  which tells whether the memory holds the card back.
  The clock speed of that memory does not:
  with several screens it stays at its highest step while the card has nothing to do.
  Its graph starts hidden,
  and the settings bring it back.
- A graph that is too small for all of its text drops the scale first,
  then the names of the lines.
  The title and one value always stay.
- The numbers of a scale are in a font whose signs are all equally wide.
  The longest starts under the title,
  the others end where it ends,
  and the lines start right after them.
  Their room has a fixed length for each kind of number,
  so the lines stay where they are when MiB turn into GiB.
  Only a number that is longer than usual,
  like 20,000 RPM,
  takes more.
- No number has only a colour to say which line it belongs to.
  Where one name fits,
  it is that of the highest line,
  and where none fits,
  the graph says "up to 16%".
- The pointer marks the same moment on every graph that shows it,
  also on one that shows another length of time.
- The box beside the pointer has the value of every line at that moment.
  The line under the pointer gets thicker and its name bold,
  which tells sixty lines apart where eight colours cannot.
- A ZFS pool that cannot be read is not left out in silence:
  a bar at the bottom says why.
  That happens when a new release of ZFS changes how it is asked.
- Memory shows what programs hold.
  Caches,
  ZFS's own one included,
  are parts of their own,
  because the kernel gives them back when a program needs the room.

## Arranging the page

A click on a graph selects nothing at first,
because most of the time a person only looks.
Once a graph is selected,
selecting works as in the file view of Dolphin,
KDE's file manager.
Dolphin has no resizing,
merging or moving between items,
so those follow this program's own rules.

- Select:
  click the mark in the lower left corner of a graph,
  which shows under the pointer,
  Ctrl+click to add or take away,
  Shift+click for all in between,
  or drag a box from the space between graphs.
  While anything is selected,
  a plain click on another graph selects that one instead.
  A click between graphs selects nothing again.
  The space bar turns on selecting with plain clicks.
- Move:
  drag a graph,
  selected or not.
  A bar shows where it goes.
- Resize:
  drag the lower right corner,
  selected or not.
  A size is a number of twelfths of the window,
  and keeps that share when the window changes.
  There is no least size,
  so at 1280 × 720 a graph can be 96 × 51 dots.
  A graph becomes as high as the highest one in its row.
- Merge:
  select graphs and press Ctrl+M.
  All of their lines are in one graph then,
  each at the number it had.
  Nothing is added up and nothing is left out.
  Only lines that count the same thing fit into one graph,
  and the menu says so where they do not.
- Un-merge:
  Ctrl+Shift+M gives back the graphs that were merged,
  each with the lines,
  the size and the choices it had.
  A graph that was never merged,
  like that of one thread,
  falls into its lines.
- Show as total:
  in the menu,
  offered where a sum has a meaning.
  It puts one line in place of the lines of a graph,
  and switching it off brings them back.
  Totals first and then a merge give one line for each thread;
  a merge first and then a total give one line for all of them.
  Memory,
  swap and the memory of graphics cards have a total together,
  for example for a language model that is split between them.
- Stack:
  in the menu too,
  for the same lines that can have a total.
  Several threads count as shares of the whole processor then,
  so the top of the graph is 100%.
- Duplicate:
  Ctrl+D.
  Each copy stands right after its original,
  with everything that was set for it,
  and the copies are selected then.
  So one graph can show the last minute beside one with the last hour.
  A graph can be merged with its own copy,
  but then it has no total and no stack,
  because that would count each line twice.
- Hide:
  Delete.
  The settings and the menu bring graphs back.
  A graph that has a copy with the same lines is removed instead,
  so copies do not pile up among the hidden graphs.
- Undo and redo:
  Ctrl+Z and Ctrl+Shift+Z.
  After hiding,
  merging and resetting,
  a message at the bottom offers to take just that back.
  It leaves after ten seconds or with the next change.
- Reset:
  in the menu and in the settings.
  It puts every graph back to how it was at the first start,
  and asks before it does.
- Freeze:
  Ctrl+F or the menu stops the whole page at a moment,
  to look at it in peace.
  Reading goes on,
  so nothing is missing afterwards.
  The title of the window and the menu button say that it stands still.

The menu opens with the right button,
which selects the graph under it,
with the button at the upper right,
with F10 or with the menu key.
Everything in it and everything above works with the keyboard alone:
arrow keys walk between graphs,
Ctrl+Space selects,
Alt with an arrow key moves
and Alt+Shift with an arrow key resizes.

## Settings

Ctrl+Alt+S or Ctrl+Shift+comma opens them.
They are kept in `~/.config/monochromatic-dev/system-monitor/settings.jsonc`
(or below `$XDG_CONFIG_HOME`),
which can be edited too.
It is JSON with remarks,
and it only says what was changed:

```jsonc
// ~/.config/monochromatic-dev/system-monitor/settings.jsonc
{
  "span_seconds": 600,
  "used_space": "amount", // or "percent"
  // These come first, all other graphs follow in their usual order.
  "order": ["space", "merged/1", "processor"],
  "hidden": ["pressure/cpu"],
  // Graphs that start hidden and were brought back.
  "shown": ["memory-clock/amdgpu-0000:03:00.0"],
  "graphs": {
    "processor": { "width_twelfths": 4, "height_twelfths": 2, "stacked": false },
    // A copy that shows an hour.
    "processor#2": { "span_seconds": 3600 },
    // Two threads in one graph, one line for each.
    "merged/1": { "made_of": ["thread/0", "thread/1"] },
    "thread/0": { "total": true },
    "thread/1": { "total": true },
    // A graph for each of its lines, like memory/programs.
    "memory": { "split": true },
  },
}
```

- The window follows the file within a second.
- Anything left out is as it was at the first start.
  Taking a change back in the window takes it out of the file too.
- "Copy name for the settings file" in the menu of a graph copies its name,
  like `"processor"`.
  With several graphs selected it copies all their names,
  ready for a list like `order`.
- What is said about a disk that is not plugged in stays,
  and holds again when it is.
- A remark stays beside what it is about,
  and goes when that goes,
  also when the change is undone later.
- Blank lines do not stay:
  the window writes one value in each line.
- A file with a mistake is never written over.
  The window says in which line the mistake is.
- Sizes are twelfths of the window.
- Versions before 0.3.0-alpha.3 kept their settings in `settings.toml`.
  That file is not read any more.

The size of the window and whether it was maximized are kept in
`~/.local/state/monochromatic-dev/system-monitor/window.toml`
(or below `$XDG_STATE_HOME`).
Where it was is kept too,
if the desktop lets a program place its own window.
X11 does,
and Wayland does not.

## How it starts

The program does everything at once that can be done at once:

- A thread takes the first look at the readings,
  and names every line that there is.
- A second one opens the graphics card.
- Meanwhile the program reads its settings.
  Its fonts are inside it.

The window is made when both are done,
so the first picture already has every graph with its newest values.
If the first look takes longer than a second,
for example because a network folder no longer answers,
the window opens without waiting for it.
Speeds and shares of time need two looks,
so a second one follows after 200 ms,
and then one each second.

Measured on 2026-12-27 on a computer with 32 processor threads and two AMD graphics cards,
which was busy with other work,
in a hidden session of KWin,
from the start of the program to the picture with all of its 107 graphs:
105 ms in the middle of 15 starts,
86 ms at best and 281 ms at worst.
Version 0.1.0 took 460 ms,
411 ms and 1,606 ms,
in turns with it.
When far more other work went on,
0.2.0 took 231 ms in the middle.
[Where the time goes](design/README.md#the-launch).

## How it is drawn

The program brings its fonts along:
[Roboto Flex](../../font/roboto-flex/roboto-flex-license.txt) for text
and [Roboto Mono](font/roboto-mono-license.txt) for scales.
The check marks in its menu come from [one of its own](font/how-the-check-mark-font-was-made.md).
So it never has to look through the fonts of a computer before its first picture,
and the page looks the same everywhere.
Only a name with letters of another script,
like a disk called `写真`,
makes it look for a font that has them.

Slint 1.19 with FemtoVG on wgpu,
as in `package/ide/app`.
Each line is one Slint `Path`,
thinned to about one point for every two dots:
of all readings that share a column,
the lowest and the highest stay,
so no peak is lost.

The program opens the graphics card itself and asks for no extra features.
wgpu's own choice asks for some that Mesa calls experimental on newer Radeons.
`WGPU_ADAPTER_NAME` chooses another card by a part of its name.

## How much it costs

Measured on 2026-12-25 on a server with four processor threads and no graphics card,
in a window of 1920 × 1080 with five minutes of history and no screen reader.
Each share is of one processor thread.
Without a card Mesa draws on the processor,
and its share is what a graphics card would do instead.

- 91 graphs of a made-up computer with 32 threads,
  50 of them in view:
  10.5% for the window,
  28% for Mesa and 0.1% for reading;
  431 MB of memory.
- The 36 graphs of the server itself:
  5.9%,
  17% and 0.1%;
  308 MB.
- One graph,
  the others hidden:
  0.5%,
  1% and 0.1%;
  280 MB.

Memory grows until the graphs in view have a full history and then stays:
two minutes later it was the same.

On a Radeon RX 7600 the card works 9.4 ms of each second for the window
([how that was measured](design/README.md#the-graphics-card)).

## What is not tested

- Graphics cards from Nvidia and Intel:
  nobody has run the program on a computer with one.
  An Intel card gets no memory graph,
  because the only number at hand is what this program itself has allocated.
- ARM computers:
  nobody has started the program on one.
- X11:
  the automatic tests run on Wayland only,
  and nobody has looked whether the window comes back to its place there.
- Used space of ZFS pools has no automatic test against a real pool,
  because the computers that run the tests have none.
  The tests cover the parts around the question to the kernel,
  and the number was compared with `zfs list` by hand on one pool.
- The automatic window test draws with Mesa's software driver,
  because the computers that run it have no graphics card.
  It cannot find a fault that only a real card or its driver has.
- Fans and ZFS's cache were not compared with another program.
