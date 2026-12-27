# System monitor design record

What the owner decided about the page,
what was measured for it,
and how it was built.
Everything here is in the program since 2026-12-26.

## The owner's decisions of 2026-12-26

They answer a review of an implementation brief,
and overrule the review where the two differ.
Quoted from the chat:

- Size at the first start:
  "2x1 anyway",
  which is two twelfths of the width and one twelfth of the height.
- Red line:
  "We shouldn't treat mem separately.
  We should only start turning the line since >=90%.
  It can cover my processor's temp:
  We can know the tjmax or whatever.
  No leaving out anything.
  We're not making each subsystem or region of code be too entangled with each other."
- Colours of the lines:
  "Then pick better colors but keep this oklch 0",
  and later:
  "we don't need to contrast against neutral grays,
  we only need to contrast against pure max intensity red".
- Where the red line lies:
  "Draw the reference on top,
  but not necessarily need to be thicker.
  In fact,
  the reference line should also glow (as in glow like LED light) more the more it turns."
- Dashes:
  "you can use a pretext-like algorithm",
  and later:
  "we can and should do better than pretext,
  especially on perf".

- What to build,
  through the question tool:
  "Everything (Recommended)",
  which was this record and the rest of the brief:
  twelfths,
  the order by device,
  the same moment on every graph,
  freezing with a visible sign,
  the load of one minute,
  tighter scales and a message that takes a change back.

Everything below is **Written by Claude** and open to the owner's veto.

## The red line

- One rule for every graph:
  the newest reading divided by its limit.
  Below 90% the line is the grey of the grid.
  From 90% to 100% it turns to `#ff0000` and its light grows.
- A reader in `core-rust` only fills in `Reading.top`,
  which exists already.
  The program turns a share into a colour in one place,
  and knows nothing about memory,
  temperatures or clocks.
- The grey has no chroma.
  Only lightness and chroma change on the way to red.
- The light lies under the data,
  and the line of one dot lies on top of it.
  The light is made of gradients:
  a shadow takes more than half a second to draw at first without a graphics card
  (`ui/values-under-pointer.slint`).
- Above the limit the scale grows and the line stays where the limit is.

- Of several lines with limits of their own the one closest to its limit decides,
  and the line stands at that limit.
  The rule is `src/limit_line.rs`.

### Where limits come from

- Shares,
  memory,
  swap,
  the memory of graphics cards,
  used space,
  ZFS's cache and pressure:
  `Reading.top` has them today.
- Temperatures:
  `temp*_crit` of the chip.
  On Intel processors that is the TjMax
  ([coretemp](https://docs.kernel.org/hwmon/coretemp.html)).
- AMD processors since Zen:
  the kernel's driver hides both limits
  (`k10temp_is_visible` in `drivers/hwmon/k10temp.c`),
  so the number comes from the "Max.
  Operating Temperature (Tjmax)" that AMD publishes for each model.
  For the Ryzen 9 7950X
  [it is 95 °C](https://www.amd.com/en/products/processors/desktops/ryzen/7000-series/amd-ryzen-9-7950x.html).
  A model that is not in the table has no limit.
  `core-rust/bin/highest-temperatures-amd-publishes.ts` writes the table from AMD's list.
- Clock speeds:
  `cpuinfo_max_freq` for threads,
  the last level of `pp_dpm_sclk` and `pp_dpm_mclk` for AMD graphics cards.
- Power and fans of graphics cards:
  `power1_cap` and `fan1_max`.
- Nothing reports a limit for the speed of disks,
  Wi-Fi and tunnels,
  operations,
  errors,
  the load,
  the motherboard's sensors,
  the chipset,
  the Wi-Fi chip and the Radeon 610M's temperature.
  Their line stays grey,
  because there is nothing to be at 90% of.

### How often it would be lit

Read once a second for five minutes on the owner's computer,
partly while this work compiled:

- The clock graphs of all threads were at 90% or more in 65% of the seconds on average,
  because the processor runs near its highest clock whenever it works.
- Memory was at 90% or more in 63% of the seconds.
- The processor's temperature was at 90% of 95 °C or more in 20% of the seconds,
  and reached 97 °C.
- The use of a single thread in 8%,
  of the whole processor in 6%.
- Everything else with a limit stayed below 90%,
  apart from single seconds of the graphics card's use.

The built program showed one more:
the memory of the owner's RX 7600 runs at the highest of its clock speeds even while the card has little to do.
In one graph with the core it kept the line red,
and hid how close the core was to its own limit.
The owner chose "Split into two graphs (Recommended)" in the question tool,
so the core and the memory of a card have a clock graph each.

## The colours of the lines

The first line keeps its blue.
The orange,
the pink and the red of today were 9 to 14 away from `#ff0000` (OKLab distance times 100);
now no line is closer than 20.
Both sets pass the checks for lightness,
chroma,
neighbours for people who see fewer colours,
and contrast with the background.

- Dark:
  `#338ced`,
  `#c6951a`,
  `#00b993`,
  `#b05ea6`,
  `#01940c`,
  `#ac8dd6`,
  `#807f0f`,
  `#00879e`.
- Light:
  `#1f6fcb`,
  `#a27527`,
  `#00633e`,
  `#b5228d`,
  `#009300`,
  `#6e4683`,
  `#647600`,
  `#008aa4`.

## Dashes that never hide a peak

[Pretext](https://github.com/chenglou/pretext) cuts a text where a line may break,
measures the pieces once,
and then only adds up widths.
Here the pieces are the stretches between a peak and the next valley:

- A stretch gets a whole number of repetitions,
  as a justified row of text gets whole words.
  The ink takes up the difference and a gap keeps its length,
  so both ends are ink.
- A stretch that is too short for the pattern gets one gap halfway,
  or none.
- A stretch is laid out when the line turns,
  and never again while it moves to the left,
  so the pattern does not flicker.

Slint draws dashes of its own (`stroke-dash-array`),
which are counted along the line whatever they hit.

### Measured

### The prototype

Real readings of the owner's computer at the two sizes a graph has on its screens,
three patterns,
on that computer while it was busy.
Middle values of all lines:

- Peaks and valleys that fell into a gap:
  857 of 2,091 with ordinary dashes,
  none with this layout.
  No finished gap moved later.
- One new reading:
  14 ns.
  Pretext 1.0.0 has to prepare a changed text again:
  16,000 ns for 147 pieces,
  with a stand-in for the browser's text measuring.
- A whole line,
  as after a change of size:
  750 ns,
  against 1,640 ns for the dashes of Slint's renderer.
  **Pretext is faster here**,
  with 200 ns for 147 pieces:
  it adds up widths that stay the same,
  while the length of a sloping line changes with the size of its graph.
- Writing the outline as text for Slint:
  2,300 ns for a dashed line and 1,370 ns for a solid one.
  This is the larger part of the cost now.

- One redraw of a full screen with 48 graphs,
  processor time of the prototype,
  four rounds in turns:
  7.7 ms with solid lines,
  8.9 ms with ordinary dashes,
  8.9 ms with this layout
  and 9.3 ms with this layout and every graph lit.
  The same solid lines measured twice differed by up to 9% from their mean.
  The program redraws once a second,
  so the most expensive case adds 0.16% of one processor thread.
  The time of the graphics card is not measured.

### The finished crate

The first comparison ran on other lines than these,
so the prototype,
the finished crate and Slint's dashes took turns on the same ones:
the readings of the page to look at,
at two sizes,
with 183 points and gaps in the middle line.
Middle values of four rounds:

- One new reading:
  12 ns for both.
- A whole line:
  1,470 ns for the crate,
  1,270 ns for the prototype and 2,700 ns for Slint's dashes.
- What a pen has to do for a whole line:
  330 ns.

### The graphics card

The whole program at 1280 by 720 dots and scale 2,
three rounds of 30 seconds,
two windows of the new program and one of version 0.1.0 at the same time.
The Radeon 610M drew all of them,
and the kernel counts the time each program keeps it busy (`drm-engine-gfx`):

- The new program:
  8.6 to 10.4 ms each second,
  9.4 ms on average.
- Version 0.1.0:
  8.4 to 8.9 ms,
  8.6 ms on average.

The light is one of several things that are new,
so it costs less than the difference,
which is about a thousandth of what this chip can do.

### The screen reader

Orca was run on the built program and what it said was recorded.
At first it said "Undo" after a graph was hidden:
everything inside a region that is read out by itself is read out,
and the last of it cut off the rest.
Now only the sentence is such a region,
and it has the title of the graph,
so hiding a second graph is heard too.

### Limits

Where several lines jump up and down every two dots,
no pattern tells them apart without colour.
The line under the pointer still gets thicker.

## The rest of the brief

- The first place of a graph is the part of the computer,
  the device and what the graph shows (`FirstPlace` in `core-rust/src/a_line.rs`).
  Each reader builds it from what it knows.
  Everything about a graphics card stands together because both of its readers know the address of its slot,
  and the temperature of the Wi-Fi chip stands beside its connection because both are on the same device.
- A scale ends at 1,
  1.2,
  1.5,
  2,
  2.5,
  3,
  4,
  5,
  6 or 8 with zeros after it.
  No graph is more than a third empty above its highest reading,
  apart from the least scale each unit has.
- The previous scale is not held on to:
  a peak keeps the scale up for as long as the graph shows it.
- A frozen view is a copy of the past readings.
  Reading goes on behind it with the same limit of memory.
- The message at the bottom belongs to one change.
  `Page::steps` could not tell whether that is still the newest one,
  because a changed settings file is no step and can be taken back too.

## Page to look at

[Dashes and the glowing limit](2026-12-26-dashes-and-the-glowing-limit.html) plays the real readings with both kinds of dashes,
marks each hidden peak,
and has a slider for the limit line.
The browser draws it,
not the program's renderer.

## Pictures

Drawn by a prototype with the program's own renderer,
in `package/nested-wayland-session/cli`.
The levels of the red line are real readings multiplied to reach them,
apart from the graph above the limit,
which is as it was read.

- [Dashes, dark](screenshots/2026-12-26-red-line-and-dashes/dashes-on-real-readings-dark.png)
  and [light](screenshots/2026-12-26-red-line-and-dashes/dashes-on-real-readings-light.png)
- [Red line, dark](screenshots/2026-12-26-red-line-and-dashes/red-line-from-88-percent-to-over-the-limit-dark.png)
  and [light](screenshots/2026-12-26-red-line-and-dashes/red-line-from-88-percent-to-over-the-limit-light.png)

- [The built program with the pointer on the first graph](screenshots/2026-12-26-built/pointer-on-the-processor.png):
  every graph marks the same moment

The prototype became [`package/dash-layout/core-rust`](../../../dash-layout/core-rust/README.md).
[Its measurement](evidence/dash-layout-measurement.rs.txt) stays as the record of the numbers under "Measured".
