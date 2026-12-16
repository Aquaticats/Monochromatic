# Round 021 of 098 documentation issues with verdicts and classes

This file records the verdict,
evidence,
real-run status and loss class of the twenty open `documentation` issues that round 021 of 098 read from the
2026-10-31 repository review.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.
Every issue was read against `origin/main` at `ab3492243abad446265856bbf73c8c88f28647fc`,
and nothing in the repository or on GitHub was changed.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 2752

Verdict:
`holds`.
Evidence:
`package/music-player/design/open-questions.md:57` still reads
`The template editor design remains an independent queue item.`
and that section is headed at line 25 `## 0b. Live design backlog (updated 2026-09-29)`.
Line 1075 reads `The design round for templates is closed;`
after line 1074 records the human accepting the editor (D98) and approving it as built (D99).
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader slicing work from section 0b may reopen a design round the same file records as closed,
repeating work already done.

### Issue 2753

Verdict:
`holds`.
Evidence:
`open-questions.md:459` still reads `- D83 replaces the error bar with transient dismissible overlays.`
Line 460 reads `Messages target two lines;`
and the file never mentions D122 or D123.
`decisions.md:3495` reads
`### D122. The report of a file that cannot be played is a system notification, not an overlay (2026-10-14)`
and `decisions.md:3553` reads
`### D123. On Android the analysis-failure message is a system notification, never an in-app message (2026-10-14)`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A designer building from the status summary makes overlays for error classes decisions.md moved to system notifications.

### Issue 2754

Verdict:
`holds`.
Evidence:
`open-questions.md:725` still reads `## 4. Desktop toolkit, settled: Slint, hand-porting accepted (D19 section, A4)`
while `decisions.md:836` is `### D19. No album art, permanently`.
The Slint settlement is `decisions.md:99`,
`### A4. Desktop toolkit = Slint (settled 2026-09-03)`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the D19 pointer opens the album-art decision and must search for A4 to find the toolkit settlement.

### Issue 2755

Verdict:
`holds`.
Evidence:
`open-questions.md:907` still reads `In the annotated screenshot Screenshot_20260904_191909.png,` with no path base.
The file is not tracked in `origin/main`,
whose tracked screenshots sit only under `package/music-player/design/uploads/`,
while `decisions.md:1106` carries the absolute path `<a path under the home folder>`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited evidence path is not in the repository,
so a reader cannot open the annotated screenshot the section rests on.

### Issue 2756

Verdict:
`holds`.
Evidence:
`open-questions.md:289` reads `indexed in package/music-player/design/evidence/gboard-geometry.md.`
while the file's other references use the package-relative base,
as `:37` reads `recorded in evidence/search-talkback-native-baseline.md.`
and `:38` reads `recorded in evidence/search-filename-presentation-frontier.md.` Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must work out which base each reference uses and try the other base for the one repository-relative path.

### Issue 2757

Verdict:
`holds`.
Evidence:
`open-questions.md:11` through `:14` declares `Section headings carry the status:`,
`**Settled** cites the decision that closed it,`,
`**Dissolved** means the question disappeared,`
and `and an unmarked heading is still open.` Line 786 reads `## 8. Rendering fidelity: fixed this round`
and line 798 reads `## 8b. Consequences of "this is a product, not a personal tool" (2026-09-03): NEW`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
By the file's own convention both headings read as still open,
so a reader checks their bodies or repeats work already recorded as fixed.

### Issue 2758

Verdict:
`holds`.
Evidence:
`open-questions.md:25` still reads `## 0b. Live design backlog (updated 2026-09-29)`,
while line 380 in that section reads `other track hits start playback (changed by D127 on 2026-10-14:`
and line 56 records `D84 removed the true-peak analysis row and D85 the closing sentence.`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The stale heading makes the live backlog read as older than its content,
so a reader must inspect the body to learn which entries are current.

### Issue 2759

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates.md:82` through `:86` still lists mode-d under
`## Chosen: these define the product` at line 70.
The row reads `The mode control question settled: connected button group`,
with `the outlined segmented button (40px) shown beneath for comparison.`
Lines 944 through 946 call mode-d `the component the whole UI hinges on`.
`decisions.md:242` reads `### D1. Mode control = adaptive outlined segmented button (revised 2026-09-08)`
and line 314 reads `### D1 (superseded). Mode control = connected button group (candidate mode-d)`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A new reader following the reading order studies the superseded connected button group as the product's mode control.

### Issue 2760

Verdict:
`holds`.
Evidence:
In the three-column table,
`candidates.md:485` through `:492` gives pk-g four cells,
and line 487 reads `<td>**Chosen (D31).**</td>` before the proposal cell at line 488.
Lines 675 through 678 split desc-d across two cells,
with line 677 ending `<td>Subfolders as headers in one flat list; ▶</td>`
and line 678 starting `<td>walks playback down it. Implements D5/D6 as clarified.</td>`.
Lines 726 through 730 split desc-a across lines 728 and 729 the same way.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The malformed rows break the table's cell structure and sentence layout in HTML renderers,
but the words stay readable and mislead no one.

### Issue 2761

Verdict:
`holds`.
Evidence:
`candidates.md:508` through `:511` still presents scan-ef as
`**scan-F chosen (D26)**: right frame: 56dp bar, count + always-rendered fixed-width Pause, no reflow.`
Lines 522 through 525 present toast-a as
`**Settled behaviour (D29).** Undo as a content-width toast floating above the error bar, both visible;`.
Neither row carries a supersession note where line 518 gives first-run-a its D84 note.
`decisions.md:2918` records D107,
`### D107. True-peak analysis progress is a system notification, never an in-app banner (2026-10-11)`,
and its line 2924 reads `This supersedes D26's 56dp bottom bar`.
`decisions.md:2173` reads `This supersedes D9's layout-reserving bar and D29's bar-specific collision owner,`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader takes the withdrawn 56dp scan bar and the error-bar toast as current settled product behaviour.

### Issue 2762

Verdict:
`holds`.
Evidence:
`candidates.md:108` through `:111` still lists ctx-b under `## Chosen: these define the product`,
described as `Track context menu, eight items in three groups`,
with `Re-analyse, Move to trash.` in the same cell.
Lines 120 through 122 list empty-a as
`Nothing open: explains the hour-long first analysis up front, with Open a folder and Settings.`
Neither row has a later-decision note where lines 127 through 130 annotate settings-a with D84,
D85 and D86.
`decisions.md:3219` says `No rescan or re-analyze command exists anywhere in the user interface,`
and line 3216 says `This supersedes D12's menu entry "Re-analyse true peak"`.
`decisions.md:2668` records D100,
`:2573` D95 and `:2684` D101 replacing the no-source-opened first-run state.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader builds a Re-analyse menu item and a no-source-opened first-run state that decisions.md removed.

### Issue 2763

Verdict:
`holds`.
Evidence:
`candidates.md:27` still reads `66 files in **candidates/**.` Line 28 reads
`Every one is a standalone Design Component (.dc.html) that opens in a browser at its declared preview size.`
`origin/main` holds 99 files directly in `package/music-player/design/candidates/`,
96 `.dc.html` files and the three support scripts `artists.js`,
`buckets.js` and `support.js`,
beside the `_ds` directory.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must list the directory to learn the real file count and which entries are not designs.

### Issue 2764

Verdict:
`holds`.
Evidence:
`candidates.md:749` and `:750` still read
`The descend demos assume parent tracks play before subfolders (unconfirmed, see open-questions.md #3).`
`decisions.md:394` reads `### D6. In order plays the parent's tracks first, then subfolders in name order`
and `open-questions.md:646` reads `## 3. Descending into subfolders: dissolved (decisions.md D5/D6)`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The note sends a reader to a question the same file marks dissolved,
so they must confirm the settled order in D6.

### Issue 2765

Verdict:
`holds`.
Evidence:
`candidates.md:308` still reads
`plus the 16dp horizontal picker/transport divider marked in Screenshot_20260904_191909.png must also be white.`
with no path base.
The file is not tracked in `origin/main`,
whose tracked screenshots sit only under `package/music-player/design/uploads/`,
while `decisions.md:1106` gives `<a path under the home folder>`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited evidence path is not in the repository,
so a reader cannot open the screenshot the verdict rests on.

### Issue 2766

Verdict:
`holds`.
Evidence:
`open-questions.md:806` still reads `built in pk-d.` for the D28 adaptive per-script rail.
`candidates.md:548` through `:551` marks pk-d
`Void, bounded the extent by re-introducing prefix ranges (Ca / Ch / Cr) as a rail accordion,`
and ends `Do not build on it.`
`candidates.md:474` through `:476` credits the D28 adaptive rail to `buckets.js` in unf-j.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader sent to pk-d must search the candidates document for the build that actually carries the rail,
unf-j and `buckets.js`.

### Issue 2767

Verdict:
`holds`.
Evidence:
`review-notes.md:136` through `:138` still instructs
`filter to a letter (and to a 2-letter bucket when a letter has more than ~24 names),`
then `then lay the names out as wrapped, content-width chips.`
`decisions.md:570` through `:571` gives D17's first NO as `1. **No sub-letter segmentation, in any form.**`
and line 576 gives the second as `2. **No chip styling on the names**`.
`review-notes.md:893` declares `Every rule in this file and in decisions.md is to be read as binding,`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A session applying the review-notes rule builds the 2-letter buckets and chip styling that D17's binding NO list forbids.

### Issue 2768

Verdict:
`holds`.
Evidence:
`HANDOFF.md:827` cites the quoted rule as `standing standard 6:`.
Lines 828 through 830 read `rules here are recorded absolutely and are never to be softened, hedged,`
and end `or narrowed to the one candidate that prompted them (5f).` `review-notes.md:848` numbers standard 6 as `6. **Every option is presented with my own assessment:`
and the quoted rule is `review-notes.md:887`,
`8. **Rules are recorded absolutely, never softly** (see 5f).`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A newcomer following the citation reads the pros-and-cons assessment standard and must search review-notes.md for the rule actually quoted.

### Issue 2769

Verdict:
`holds`.
Evidence:
`HANDOFF.md:843` still reads `inventory of the ~45 exploratory files in candidates/.`
and line 2668 reads `candidates/ ~45 exploratory Design Components`.
`origin/main` holds 99 files directly in `package/music-player/design/candidates/`,
96 `.dc.html` files and three support scripts.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A newcomer must count the directory to learn the archive's real scale,
which the reading order understates by more than half.

### Issue 2770

Verdict:
`holds`.
Evidence:
`HANDOFF.md:890` still says `**There is no database and no tag reading.**`
and lines 897 through 898 say `No search field yet, Ctrl+F is **reserved** for one (D25),`.
The production handoff at line 25 declares itself `newer than every section below it`,
and line 51 records `Ctrl+F opens Search and typing finds results,`.
Lines 2399 through 2400 record `Track order = tag track number, filename fallback (D24).`
`decisions.md:2741` closes Search as a design item under D103.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A newcomer told the product lacks Search and tag reading plans against a product the verified production build says has both.

### Issue 2771

Verdict:
`holds`.
Evidence:
`HANDOFF.md:1142` still heads section 4 `## 4. Current status (updated 2026-09-04, resumed session 5)`
and lines 1153 through 1154 say
`The immediate next action is to build, verify and provide the self-contained light-theme questionnaire.`
Lines 2379 and 2459 label sections 4b and 4c `Previous status`.
The production handoff at line 25 declares itself newer than every section below it,
and line 27 records `The human closed the design rounds (D102 keyboard map accepted,`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the surviving Current status heading repeats a closed step,
building and verifying a questionnaire the same section records as produced.
