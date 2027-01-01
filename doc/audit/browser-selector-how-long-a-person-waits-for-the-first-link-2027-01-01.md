# How long a person waits for the first link, 2027-01-01

Unapproved and non-final.
Written by Claude on 2027-01-01T03:20:00-05:00.
Decided by none.
Checked by Claude with the measurements in this record.
Read the branch `perf/browser-selector-desktop-app-the-font-thread-of-the-first-link-is-held-by-a-count`
at commit `54703626050`.

## The answer in plain words

On this computer,
with 3,205 font faces installed,
the first link's wall time from the client's start to KWin's first picture of the window
was 137.53 ms at the median with the font prefetch
and 162.68 ms without it.
The ranges were 85.16 to 219.56 ms and 66.89 to 219.66 ms.
On a rented Beam machine with 8 font faces,
the medians were 42.76 ms with the prefetch and 43.31 ms without it,
with ranges 40.99 to 43.65 ms and 41.67 to 44.82 ms.
Each build ran twice in every round,
so each build was met against itself:
its slowest over fastest turn was 2.58 with the mend and 3.28 without it here,
and 1.06 and 1.08 on the rented machine.
The computer was heavily loaded (load average 48),
which makes its ranges overlap even though its medians differ;
the rented machine's 8 fonts cost so little that its two arms nearly agree.

## How the wait was measured

The release builds were the mended build at commit `54703626050`
and a build whose only change was deleting `let _prefetch = i_slint_core::font_collection::prefetch();`
from `src/focus_permission_through_winit_on_linux.rs` in a rented machine's checkout.
Each build had its own client,
server and file-pages helper,
so each build's client and server agreed on their build identity.

The ignored test `first_link_wait::print_the_wait_of_the_first_link_of_two_builds`
in `package/browser-selector/desktop-app/tests/link_to_window_in_a_hidden_kwin`
started the first link of each build in one hidden KWin session per machine.
It timed from `SystemTime::now()` just before the client was spawned
until the timestamp KWin wrote for the first frame callback of the window's first picture
in the server's `WAYLAND_DEBUG` log.
Each round ran both turns of the mended build and both turns of the build without the mend,
in a rotating order that changes every round;
one warm-up round was discarded and the five counted rounds are the numbers below.
The server was asked to leave between turns,
so each turn started a fresh server.

## The last five counted rounds

On this computer with 3,205 font faces,
each in milliseconds:

- round 1:
  with the mend 86.90 and 219.56,
  without it 78.54 and 157.66;
- round 2:
  with the mend 140.76 and 198.09,
  without it 161.78 and 163.57;
- round 3:
  with the mend 184.04 and 130.18,
  without it 219.66 and 66.89;
- round 4:
  with the mend 184.35 and 134.30,
  without it 182.80 and 168.27;
- round 5:
  with the mend 104.12 and 85.16,
  without it 181.60 and 103.62.

On the rented Beam machine (4 vCPUs,
8 GiB,
8 font faces),
each in milliseconds:

- round 1:
  with the mend 41.45 and 42.76,
  without it 43.31 and 43.65;
- round 2:
  with the mend 43.65 and 43.06,
  without it 44.82 and 43.31;
- round 3:
  with the mend 41.96 and 42.99,
  without it 43.79 and 42.58;
- round 4:
  with the mend 42.57 and 42.76,
  without it 42.24 and 42.15;
- round 5:
  with the mend 43.33 and 40.99,
  without it 43.89 and 41.67.

## What else was checked

The count test `the_server_reads_fonts_off_its_main_thread`
passed with the prefetch in the rented machine's release build
and failed with the line deleted,
when the server's main thread opened 80 font configuration and font cache files.
The Browser Selector speed test `a_link_is_answered_within_times_of_an_empty_window`
with the mend on the rented machine passed,
with first-link ratio 0.334 against the bound 0.5115,
and running-server ratio 0.065 against 0.114.

## What was not shown

- The hidden KWin session is not a real desktop:
  it has no screen refresh wait,
  no graphics-card animation and a warm page cache,
  and its first link is not after a boot.
- Only 8 and 3,205 font faces were measured.
- The owner's computer was under other work during the run,
  so its spread is much wider than the rented machine's.
- No processor-time figure for the wall wait was taken in this run.

See [the troubleshooting record of the mend](../troubleshooting/slint-winit-backend-builder-skips-font-prefetch.md).
