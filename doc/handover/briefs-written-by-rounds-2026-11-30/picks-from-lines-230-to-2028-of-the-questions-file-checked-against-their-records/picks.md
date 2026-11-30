# The picks from lines 230 to 2028 of the questions file, checked against their records

Status:
unapproved and non-final.
Written 2026-11-30T07:39:18-05:00 by a Pi run the coordinating session started,
in the worktree
`.claude/worktrees/pi-handover-the-questions-files-picks-from-line-230-to-2028-are-checked-against-their-records-and-briefed-where-work-follows`,
on the branch of the same name.
It changes nothing in this repository but its own folder,
and it adopts no pick and fixes no code.
The owner declares completion.

## What this file is

`doc/handover/questions-for-the-owner.md` holds the questions parked for the repository's owner,
14,625 lines of them (`wc --lines`,
checked 2026-11-30).
A first sorting of that file
(`ready-to-ask.md`,
by an agent on Claude Sonnet on 2026-11-30,
labelled unapproved and not final,
in scratch that expires under `~/temp/agent/questions-for-the-owner-triaged-2026-11-30/keep/`)
read lines 1 to 4,327 line by line and the rest by headings,
and its section "Kind 4 picks:
the pick that follows,
and from what" gives one line for each heading
whose answer,
it says,
follows from a recorded decision,
so that nobody has to be asked.

Nobody had checked those lines.
This file checks the eight of them whose headings stand at lines 230,
960,
1320,
1570,
1831,
1858,
1905 and 2028 of the questions file,
for each of them reading the whole section,
the sorting's line on it,
and the record or the rule the pick is said to follow from.
It writes one brief for each pick that follows and leaves work in the five packages
(the Git wrapper,
the Pi driver and its plugins,
`mpm-shadow`,
`cargo-shadow` and `mvm`),
and one question for each pick that does not follow.
It checks and it writes;
it adopts nothing and it fixes nothing.

## How a verdict was reached

The four verdicts are the round's brief's:
**follows**,
**does not follow**,
**outside the five packages**,
and **not for a brief of yours**.
A pick **follows** on one of three grounds,
and each section says which:

- a decision record,
  a plan record or a rule of this repository decides it;
- the owner's standing delegation for this session decides it:
  "Please make any non-destructive options
  (when they are the ones I would likely have picked) yourself from now on for this session."
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1208 to :1209`,
  and again at
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:2133`;
  the head of `doc/handover/questions-for-the-owner.md` quotes it).
  It covers a pick the session took with the veto open,
  that is non-destructive,
  and that the entry's own facts make the likely one;
- the pick is the state `main` already holds and the session took it with the veto open.

A pick **does not follow** when the record decides less or something else,
when the options deliver different things that no record settles,
or when the heading's own text leaves the choice to the owner
(the first sorting's own rule carves those out of the kind it put them in:
"unless it is destructive,
outward,
a security matter,
or its own text says it waits for the owner's word").

For each heading the searches are named.
`doc/decision/` (278 files,
`ls doc/decision | wc --lines`) and `doc/planning/` were searched with `rg` for the words the section names,
and the package's own `SPEC.md`,
`README.md` and `doc/` where the pick's work lies there.
Every figure and every statement of what was decided below is marked **checked**,
with the path and line or the command it was read from today.
Nothing below is marked **could not be checked**:
each source was readable.

## Line 230: the accidental local image rebuild

The entry is lines 230 to 272 of the questions file,
added 2026-11-28T23:26:28-05:00 (entry line 232).
The sorting's line (line 66 of `ready-to-ask.md`) reads:
"the Windows template stays unbuilt,
by the standing 'ignore Windows until told otherwise' the entry quotes;
the downloaded files stay,
as cache,
by 'Standard cache folder (Recommended)' in the 2026-11-29 record".

What was checked:

- The phrase "ignore Windows until told otherwise" is in the entry only (entry line 270).
  `rg -n "ignore Windows|until told otherwise" doc/decision doc/planning package`
  answers that entry line and one research page,
  `doc/research/wrapper-git-free-jobs-and-published-crates.md:326`
  ("the owner said to ignore Windows and macOS"),
  which cites no owner record for it.
  **So the sorting cites the entry as its own record,
  and that ground does not stand.**
- A rule does cover it,
  in the document that binds every run:
  `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md:477`:
  "Windows and macOS are out of scope for now,
  and mutation campaigns are paused:
  run none."
  (checked,
  line 477).
- The cache answer decides where `mvm` keeps what it downloads and what it bakes,
  not whether the files already there stay:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:1473` to :1474,
  "Standard cache folder (Recommended)",
  whose option text puts `mvm`'s images under
  `$XDG_CACHE_HOME/mvm/images` and moves what is still in the old place once (checked,
  :1475 to :1488).
  The session narrowed it for hand-built templates at :1512 to :1518.
- The folder the entry read still holds what it found:
  `ls /home/user/.local/share/mvm/images | wc --lines` answered 12 entries at 2026-11-30T07:39:18,
  three of whose names hold "win" (the evaluation ISO,
  `winfsp.msi` and `virtio-win.iso`) and none of
  which is a Windows template (checked by that command).
  The folder has not been moved to the cache folder yet,
  because no `mvm` command has run since that merge (`c6739de660`,
  2026-11-29T22:05:12,
  an ancestor of `main`,
  checked with `git merge-base --is-ancestor`).
- The accident's cause is closed on `main`:
  `mvm` refuses a command that names no backend since the merge `14185915d0` (2026-11-29T05:59:05,
  an ancestor of `main`),
  as the entry above it says at questions-file lines 226 to 228 (both checked).

**Verdict:
follows**,
on the owner's standing delegation and the Windows rule.
Both answers change nothing:
no bake,
no deletion.
The Windows template is not baked again (the rule at line 477,
and a bake starts a local guest,
which the entry records as a rule no round may break),
and the images already there stay where `mvm` keeps them (the answer at :1474,
and keeping a cache is the non-destructive pick).

The pick,
in one sentence a decision record can carry:
**the Windows template is not baked again,
and the images `mvm` has downloaded stay in the folder `mvm` keeps them in;
nothing is deleted and nothing is rebuilt for the accident of 2026-11-28.**

Where `main` stands:
nothing to do,
and no work in the five packages.
A bake would write this machine's image folder and start a local guest,
so it is a change to this machine outside the repository,
and the coordinating session decides it if the owner ever asks for it.

## Line 960: the exit status a refused route gives a cleanup pass

The entry is lines 960 to 966.
The sorting's line (line 78) reads:
"cargo-shadow lean run keeps exit 0 for a refused route:
the round's reason (a dry run must not fail on a busy manager) and the README decide;
stands".

What was checked:

- The behaviour ships,
  and the package's own record says no record decides it:
  `package/cargo-shadow/cli/README.md:2649`,
  "and `cargo-shadow lean run` exits 0.",
  and :2668 to :2669,
  "Nothing in this package's records decides that a refused route should give a `lean` pass a failing status,
  so it does not."
  (checked).
  That is the whole of the sorting's basis,
  and it says of itself that it is not a decision.
- The entry gives no record either:
  "The round argued for keeping 0,
  because a failing status would make a dry run fail on a host whose manager is busy.
  The other way is a non-zero status."
  (entry lines 963 to 966,
  checked).
- The repository's exit-code decision does not reach this case:
  `doc/decision/cli-output-and-exit-codes.md:40` to :50 gives 0 for success,
  1 for a failed operation
  and 2 for a caller or configuration fault,
  and names no partial pass (checked).
- `rg -n "exit status|exit 0|refused route" doc/decision` finds no other hit on the subject.

**Verdict:
follows**,
on the owner's standing delegation:
keeping the shipped status is non-destructive,
the README argues for it,
and no record argues for the other way.
The sorting's wording overstates its ground:
the README is not a decision,
and the sentence it rests on says so.

The pick,
in one sentence a decision record can carry:
**`cargo-shadow lean run` exits 0 when a route it needs is refused,
and prints the refusal as a refusal;
the status says the pass ran,
not that every mechanism could be asked.**

Where `main` stands:
shipped (`README.md:2649` and :2668).
No work,
and no brief.

## Line 1320: a push the server refuses with GH009

The entry is lines 1320 to 1395,
carried over on 2026-11-29T07:05:13-05:00 from the round that revised
`doc/planning/cli-git-push-refused-by-the-server-with-gh009.md`.
The sorting's line (line 88) treats the heading as one pick,
and this check splits it into the four questions the page itself asks in an order.

### Question 1 is answered by the owner, and `main` holds it

- `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:1162` to :1163:
  "The owner's answer:
  "Keep trying (Recommended)"" (checked),
  and :1166 to :1172:
  "a refusal that carries GitHub's GH009 words stops being read as a decline and takes the schedule
  every unclassified refusal already gets:
  pauses of 10,
  20,
  40,
  80 seconds and on,
  up to ten minutes,
  until the push lands or the branch moves."
  (checked).
- `main` holds it:
  commit `7499bb14d9` (2026-11-29T21:28:55,
  an ancestor of `main`,
  checked with `git merge-base --is-ancestor`),
  the classifier at `package/git-policy/cli/src/native/push/push_retry_failure.rs:155` and :203,
  its control `a_github_lfs_integrity_refusal_is_not_a_decline_and_is_tried_again` at
  `package/git-policy/cli/src/native/push/push_retry_failure_tests.rs:389`,
  and the words a person reads at `package/git-policy/cli/SPEC.md:11464` and
  `package/git-policy/cli/README.md:6800` (checked).

**Verdict:
follows,
and no work is left.**

The pick,
in one sentence a decision record can carry:
**a push GitHub answers with GH009 and its own
words is tried again with narrowed pauses and no count until it lands or the branch moves,
while every other hook decline stays final.**

### Questions 2 and 3 are not asked

The page says of them:

- `doc/planning/cli-git-push-refused-by-the-server-with-gh009.md:59` to :61:
  "Question 2,
  whether a plan born of a bare `(failed)` refusal is bounded too,
  is asked only if question 1 is a bounded answer."
- :66 to :68:
  "Question 3,
  what a stop record names,
  is asked only if question 1 is not the answer that never stops."
- The 2026-11-29 record,
  :1188:
  "The follow-up about a last try was for a counted answer and is not asked."

The owner chose the answer that never stops,
so both of their conditions fail (checked).
Nothing is left to ask,
and the sorting is right that they fall away with question 1.

### Question 4 does not follow

The page leaves it to the owner in its own words,
at :73 to :79:
"Question 4,
whether the service offers the repository's LFS objects again on a refusal,
is asked last
and stands on its own:
no answer to question 1 changes it and it changes no answer to question 1.
The page's own default is its first answer,
no upload,
because the measurement here says the step has nothing to send."
(checked).

- Its default is the page's own,
  not a decision of the owner's.
- `rg -n "LFS objects again|upload add-on|lfs push --all" doc/decision doc/handover/questions-for-the-owner.md`
  answers the questions file's own lines 1375 to 1378 and nothing in `doc/decision/`:
  no record answers it (checked).
- The owner's answer of 2026-11-29 covers question 1 and says nothing about an upload.
- The two answers deliver different things,
  and not only different costs:
  the first adds nothing,
  and the second offers every object any local ref reaches,
  including objects the refused push does not reference (page :2306 to :2308 and :2316 to :2319,
  checked).

**Verdict:
does not follow.**
It is a question for the owner,
written out here.

### The question for the owner: `GH009 LFS`

Header:
`GH009 LFS`.

Question:
The commit service in this repository's Git wrapper pushes each branch by itself after a commit lands.
GitHub can refuse such a push with its own `GH009: Git LFS object integrity could not be checked` words:
on 2026-11-26 three rounds inside one minute had a push refused that way and each landed it with a plain
`git push` by hand (issue 6559,
checked with `gh issue view 6559`,
whose title reports the three and their one minute).
Since the owner's answer of 2026-11-29 the service keeps trying such a push on the schedule every
unclassified refusal gets (pauses of 10,
20,
40 and 80 seconds and on,
up to ten minutes) until it lands
or the branch moves (record :1166,
checked).
Every push the service makes already uploads the LFS objects the commits it carries point to
(`package/git-policy/cli/README.md:371`,
checked),
and the package's own record says the cause is GitHub's own integrity check,
which runs on the server after those objects were uploaded,
so that nothing this computer sends can make it pass (`package/git-policy/cli/SPEC.md:11467` to :11469,
checked).
What is not decided is whether the service should also run `git lfs push --all <remote>` on such a refusal,
which offers every object any local ref reaches,
before or instead of whatever it does next.
Should the commit service offer the repository's LFS objects again when a push is refused with `GH009`?
The ranking is 1 over 2 over 3:

1. **No upload (Recommended)** How:
   nothing is added,
   and the service only tries the push again on the schedule the owner chose.
   For good:
   every push still uploads the objects its own commits point to,
   and no new step sits on the push path.
   Gives up:
   a repository whose store is missing an object that no pushed ref reaches would not be told,
   which today's upload would not tell it either.
   Example:
   the 2026-11-26 refusal,
   where the refused push's commits carried no LFS path;
   the service waits ten seconds,
   tries again,
   and the commit lands with no upload of its own.
2. **One offer on a refusal** How:
   one bounded `git lfs push --all <remote>` when a `GH009` refusal arrives,
   before the next try.
   For good:
   every object any local ref reaches is offered again,
   in at least twenty-two requests at the
   client's default batch of a hundred objects if every stored object is reachable (page :2316 to :2319,
   checked).
   Gives up:
   those requests on the refusal path,
   a record line that can read as "the cause was looked at",
   and a second refusal of its own when the store is incomplete.
   Example:
   a branch whose store holds an object an older tag still references and the pushed commit does not;
   the offer sends it,
   and the retry then carries the commit.
3. **An offer before every try** How:
   as 2,
   at each try the schedule allows.
   For good:
   the same offer,
   more often.
   Gives up:
   the same requests multiplied,
   with an upload on the path of every try,
   and on a branch refused for two hours under the uncounted schedule that is an offer every ten minutes.
   Example:
   a branch whose push stays refused for two hours makes twelve offers instead of one.

Why this ranks so:
1 beats 2 because the objects a refused push needs were already sent by that push's
own upload and no refusal on record carried an LFS path,
so 2 adds requests and a misleading record line
for a case no measurement shows;
2 beats 3 because it makes the same offer once rather than at every try,
and the schedule's pauses widen to ten minutes,
so 3 multiplies the requests and puts the upload on every try's path.

## Line 1570: whether a stuck pipe ends a control's wait at once

The entry is lines 1570 to 1584,
for issue 6548.
The sorting's line (line 93) reads:
"coordinator's ranking leave it > probe;
the gate's verdict is unchanged;
stands".

What was checked:

- The borrowed ten-second patience is gone:
  the fix merged as `407adb173c` (2026-11-27T05:35:36,
  an ancestor of `main`,
  checked),
  and the window the control uses is
  `package/git-policy/cli/src/native/worktree_copying/worktree_copy_settling_tests.rs:577`,
  `const COPY_CEILING: Duration = Duration::from_secs(4 * 60);` (checked).
- Its own doc says what ends a stuck test in the gate,
  at :567 to :569:
  "the test runner's own limit still ends a test that reaches this ceiling (`package/git-policy/cli/.config/nextest.toml`:
  `slow-timeout` 60 s and `terminate-after` 5,
  which is five minutes)" (checked).
- No record decides whether a probe should end the wait at once:
  `rg -n "named pipe|fifo|6548|rendezvous" doc/decision doc/planning` answers nothing on this choice
  (checked).
- The coordinator's ranking is in the entry,
  :1581 to :1584:
  "leave it > probe,
  because the gate's verdict is unchanged and a false failure costs more than a slow one" (checked).

**Verdict:
follows**,
on the owner's standing delegation and because it is the state `main` holds.
The sorting's ground is a fact about the gate and not a record;
the pick rests on the delegation.

The pick,
in one sentence a decision record can carry:
**the control that proves a copy does not wait on
a file replaced by a named pipe keeps its window over the whole run and adds no probe of the pipe's state;
the gate's own bound ends a stuck test,
and a false failure would cost more than a slow one.**

Where `main` stands:
`407adb173c`,
with the ceiling at line 577.
No work,
and no brief.

## Line 1831: where `mpm-shadow`'s two plan-insert modules live

The entry is lines 1831 to 1856,
in the section "Open:
four choices the release passes of 2026-11-27 left,
with five picks beside them" (heading at line 1823).
The sorting's line (line 99) reads:
"B plainly better (the compiler holds the reach);
stands".

What was checked,
on `main` as this branch merged it:

- The two modules sit beside the plan insert and are declared in
  `package/mpm-shadow/cli/src/toolchain/mod.rs:96` and :99 (`mod plan_insert_place;` and `mod plan_insert_spans;`),
  while `pub mod plan_insert;` is at :92 and the plan insert's tests at :408
  (checked).
- Their own module docs say the reach is meant to be the plan insert and is not:
  `package/mpm-shadow/cli/src/toolchain/plan_insert_place.rs:12` to :13,
  "Only `plan_insert` reads this module,
  which is why every name here is `pub(super)`.",
  and `.../plan_insert_spans.rs:10` to :11,
  "Only `plan_insert` and the place reader beside it read this module,
  which is why every name here is `pub(super)`."
  (both checked).
  With the files beside `plan_insert.rs`,
  `pub(super)` means all of `toolchain`.
- The narrowing of 2026-11-27 is on `main`:
  `cc61079f82` (2026-11-27T08:48:10,
  an ancestor,
  checked),
  the entries' seventeen declarations from `pub` to `pub(super)`.
- Nothing reads the two modules but `plan_insert.rs` (its `use super::plan_insert_place::{...}` at
  `plan_insert.rs:40` to :46) and,
  from the place module,
  `plan_insert_spans` (`plan_insert_place.rs:25` to :30),
  and the plan insert's tests read only `plan_insert::plan_with_entries` (`plan_insert_tests.rs:14`);
  all checked.
  So the move changes module paths and two `use` lines,
  and no test's reach.
- `rg -n "plan_insert|plan-insert" doc/decision` answers nothing,
  and neither does `rg -n "visibility|narrowest" doc/decision`:
  no record decides which folder a module lives in,
  and the entry says the layout rules the move would trip are not switched on for this crate (entry :1845 to :1846,
  checked).
- The pick is the session's own,
  taken with the veto open,
  the section heading's "five picks beside them" (entry :1823 and :1853 to :1856).

**Verdict:
follows**,
on the owner's standing delegation:
the move is non-destructive,
changes no behaviour,
and the entry's ranking makes it the likely pick.

The pick,
in one sentence a decision record can carry:
**`mpm-shadow`'s place and spans modules of the plan insert move into a `plan_insert/` folder,
so that `pub(super)` on their names means the plan insert
again and the compiler refuses any other module of `toolchain` that reaches them.**

Where `main` stands:
the two files are still beside `plan_insert.rs`,
so work is left.
The brief is `1831-mpm-shadow-the-plan-insert-s-place-and-spans-modules-move-into-its-own-folder.brief.txt`
in this folder.

## Line 1858: how far `mpm-shadow`'s five test-only names reach

The entry is lines 1858 to 1871,
in the same section.
The sorting's line (line 100) reads:
"A narrower reach,
no behaviour change;
stands".

What was checked:

- The entry counts five names (entry :1860):
  "Five names are `pub(crate)` only so tests under `src/toolchain/` can read them."
  (checked).
- Searching the crate for a `pub(crate)` name whose only readers outside its own file are test files
  answered three in the crate's own production modules,
  each documented as existing for its controls:
  - `package/mpm-shadow/cli/src/toolchain/runner.rs:434`,
    `pub(crate) fn wait_for_the_program(`,
    with :412 saying "`say` and `now` are arguments so a control can pass a bound it can wait out,
    read what was said,"
    (checked);
  - `package/mpm-shadow/cli/src/toolchain/util.rs:390`,
    `pub(crate) fn write_atomically_at(`,
    with :383 saying "One implementation serves the real writes and the controls that prove what a reader
    and a kill see" (checked);
  - `package/mpm-shadow/cli/src/toolchain/the_bin_names_the_exposure_folder_can_hold.rs:92`,
    `pub(crate) fn the_bytes_a_temporary_name_adds() -> usize {` (checked).
  The crate's control-planting modules (`toolchain/archive_staging/a_control_plants_these_steps.rs`,
  `toolchain/sync/a_control_holds_the_instant_between_the_two_steps.rs`,
    `toolchain/fakes/`) hold further `pub(crate)` names read only by tests;
    whether the entry counts those among its five is not recorded,
    and the brief for this pick asks its round to say so.
- `rg -n "plan_insert|visibility|narrowest|pub\(crate\)" doc/decision` answers no rule about how far a
  name is reachable in this crate (checked).
- The pick is the session's own,
  taken with the veto open (entry :1869 to :1871).

**Verdict:
follows**,
on the owner's standing delegation:
narrowing a name's reach changes no behaviour,
destroys nothing,
and the entry's ranking makes it the likely pick.

The pick,
in one sentence a decision record can carry:
**each `pub(crate)` name of `mpm-shadow` that only a test under `src/toolchain/` reads is `pub(in crate::toolchain)`,
so the same tests compile and nothing outside `toolchain` can read it.**

Where `main` stands:
the names are still `pub(crate)`,
so work is left.
The brief is `1858-mpm-shadow-the-five-test-only-names-reach-only-inside-the-toolchain.brief.txt` in this folder.

## Line 1905: whether the two fence measurement scripts of 2026-11-21 stay

The entry is lines 1905 to 1926,
in the same section.
The sorting's line (line 102) reads:
"A (remove):
the record keeps the results;
stands".

What was checked:

- The switch the harnesses set is read by nothing in the crate:
  `rg -n "MONOCHROMATIC_CLONE_SIZE_READ_BESIDE" package/git-policy/cli/src` answers nothing,
  and `package/git-policy/cli/src/native/worktree/worktree_clone_conversion_fence_measurement_routes.rs:139`
  reads only `MONOCHROMATIC_CLONE_FENCE` (both checked).
- The record says the same,
  and why the scripts mislead:
  `doc/planning/cli-git-fence-size-read-beside-source-check.md:1824` to :1834,
  its section "The harness
  after 2026-11-27",
  which lists the two harnesses and their modules,
  and :1832 to :1834:
  "So both arms of the control run one behaviour,
  and a run of it says the two arms agreed without having compared two behaviours."
  (checked).
- The same record says the numbers rest on the row files and not on a run today,
  at :1846 to :1848:
  "The two harnesses are therefore kept for their shape and not for a figure:
  every number this document states still rests on the row files under "Where the numbers are",
  which no run of today can reproduce."
  (checked).
- The set the record names is on `main` today:
  the 16 files named `fence-size-read-beside-the-check-2026-11-21-*` under `package/git-policy/cli/perf/`
  (10 `.ts` scripts,
  5 `.jsonl` row files and 1 `.py` guest harness),
  the three pure-logic modules
  and their three unit tests under `package/git-policy/cli/bin/`,
  all checked with `ls`.
  The record lists three harnesses and the five row files its numbers come from
  (`doc/planning/cli-git-fence-size-read-beside-source-check.md:1712` to :1728,
  checked);
  the entry's "two scripts" are the two host harnesses of that list.
- Outside those paths,
  the only mentions are the record and `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md:1302`,
  whose sentence names the identical-fence control as one of two readers that follow a link (checked).
  So the removal changes that sentence too.
- `rg -n "fence measurement|perf/|measurement script" doc/decision` answers one unrelated hit (round 237
  of the wrapper's own perf script),
  and nothing decides this (checked).
- The pick is the session's own,
  taken with the veto open (entry :1923 to :1926).

**Verdict:
follows**,
on the owner's standing delegation:
removing a script that cannot run its own measurement is non-destructive for the record,
which keeps the row files and the figures,
and the entry's ranking makes it the likely pick.

The pick,
in one sentence a decision record can carry:
**the two host fence harnesses of 2026-11-21,
and the three modules under `bin/` that only they use with their unit tests,
are removed from `package/git-policy/cli`,
and the five row files,
the guest harness and the record's figures stay.**

Where `main` stands:
the harness is still there,
so work is left.
The brief is `1905-git-policy-cli-the-2026-11-21-fence-harness-leaves-and-its-rows-stay.brief.txt` in this folder.

## Line 2028: whether `mpm-shadow` repeats a start refused as busy

The entry is lines 2028 to 2073,
in the section "Open:
five choices and three proposals from the rounds that ended by 09:45 on 2026-11-27".
The sorting's line (line 106) reads:
"B > A on a measured ETXTBSY window;
stands".

What was checked:

- The released behaviour explains and does not repeat:
  `0.2.7-alpha.13` (issue 6585,
  `c513ee060c`,
  2026-11-27T09:02:09,
  an ancestor of `main`,
  checked),
  and the code says so at `package/mpm-shadow/cli/src/start_retry.rs:13` to :16:
  "A start refused because another program holds the program's file open for writing (`ETXTBSY`,
  `ErrorKind::ExecutableFileBusy`) is not retried,
  and `is_refusal` stays what its name says."
  (checked).
  The same module retries the other refusal,
  a host at its process limit,
  inside `START_RETRY_BUDGET` of 5 s (`start_retry.rs:57`,
  checked).
- The record does not decide it,
  and says so twice:
  `doc/troubleshooting/mpm-shadow-a-start-refused-because-the-program-is-being-written.md:875` to :877,
  "Neither is chosen here:
  the pick recorded with issue 6585 is before the owner again,
  and this record only says what the measurements now support."
  (checked),
  and :957,
  "What is open is the owner's review and the choice between the two options above."
  (checked).
- The figures the question rests on,
  from the same record:
  the fork-held window is "about 1 to 3 ms" (:485),
  and the threaded probe was refused in 5 and 10 of 20 starts in two runs and 8 and 12 of 20 in two earlier ones,
  with 0 of 20 in each of two control runs (:524 to :532,
  checked);
  `go install` held its published path open for 3.5 ms and a prober starting that path was refused seven
  times inside it (`start_retry.rs:17` to :32,
  and the record's own sections,
  checked).
  The counter-argument stands beside the ranking at :950 to :953:
  the window is measured in probes and test processes,
  never in a production writer.
- The entry's own figures differ from the record's in one place:
  the entry says "0.5 to 3 ms" (:2035) where the record says 1 to 3 ms,
  and the entry says "5 to 12 of 20" (:2046),
  which is the range of the record's four runs and not one run's count (checked).
- `rg -n "ETXTBSY|Text file busy|6585" doc/decision` answers nothing:
  no decision record settles it
  (checked).

**Verdict:
does not follow.**
The record the sorting points at says of itself that neither option is chosen and that the choice is
before the owner,
so the heading is the owner's and it is written out here.
The sorting's ground (the record's ranking) is the record's ranking and not its decision.

### The question for the owner: `Busy retry`

Header:
`Busy retry`.

Question:
`mpm-shadow` starts other programs (`rustup`,
`cargo binstall`,
`tar`,
`unzip`,
`gh`,
and as `mpm`'s stand-in the launchers it installs).
Linux refuses to start a program file that another process holds open for writing,
and answers "Text file busy" (`ETXTBSY`).
Since `0.2.7-alpha.13` (2026-11-27,
commit `c513ee060c`) `mpm-shadow` explains such a refusal with its cause and the advice to run the command again,
and does not try again,
while the other refusal it knows,
a host at its process limit,
is tried again inside a 5-second budget (`package/mpm-shadow/cli/src/start_retry.rs`,
checked).
The one window a retry could carry is not a writer's:
a `fork` copies a write descriptor,
and the child holds that copy until its own `execve`,
which this crate's records put at about 1 to 3 ms;
with one thread writing a program and another forking,
a probe was refused in 5 and 10 of 20 starts in two runs
and 8 and 12 of 20 in two earlier ones,
and in none of 20 in either run without the forking thread
(`doc/troubleshooting/mpm-shadow-a-start-refused-because-the-program-is-being-written.md`,
checked).
`go install` held a published path open for 3.5 ms across file systems and a prober starting that path
was refused seven times inside it,
though no start `mpm-shadow` makes resolves that path;
the counter argument the record puts beside its ranking is that this window is measured in probes and test
processes and never in a production writer.
The record sets out two answers,
ranks the first higher,
and leaves the choice to the owner.
Should `mpm-shadow` try a start the kernel refuses with "Text file busy" again within a measured bound,
or explain it at once as it does today?
The ranking is 1 over 2:

1. **Retry,
   then explain (Recommended)** How:
   a start the kernel refuses with `ETXTBSY` is tried again with pauses inside a budget sized from
   the measured 1 to 3 ms,
   and the message alpha.13 prints is printed when the budget runs out;
   the budget carries its measurement beside it.
   For good:
   `is_refusal` gains the busy-file kind,
   so the retry budget and its words take on this cause too,
   and the tests that pin "a busy file is refused at once" are rewritten with it.
   Gives up:
   every holder that does not clear in time waits the budget before it reads the same message
   (a person's `cp` over the file,
   an editor,
   an installer writing in place),
   a real refusal looks like a stall for the length of the budget,
   and the bound would be sized from probes and test processes alone.
   Example:
   a test process whose sibling thread forked while a `tar` it starts is exec'd;
   today the start fails with the busy-file message and passes when the same test is run again,
   and with this it starts on the second try a few milliseconds later.
2. **Explain only,
   as released** How:
   nothing changes;
   the refusal is reported at once with its cause and the advice to run the command again.
   For good:
   nothing new is stored and `is_refusal` keeps one meaning for one cause.
   Gives up:
   the measured window reaches a person as a hard failure with advice to run the command again,
   when a few milliseconds of waiting would have started the program,
   and the decision rests on a claim
   about writers while the failure can come from something that is not a writer at all.
   Example:
   each refusal above prints the message and stops,
   and the person types the command again,
   after a cause that had ended before the message was read.

Why this ranks so:
1 beats 2 because the only measured window is 1 to 3 ms and refusing it is a failure a person cannot act on,
while the cost of the bound falls on a holder that ends in the same message either way.

## Briefs written by this round

- `1831-mpm-shadow-the-plan-insert-s-place-and-spans-modules-move-into-its-own-folder.brief.txt`,
  from line 1831.
- `1858-mpm-shadow-the-five-test-only-names-reach-only-inside-the-toolchain.brief.txt`,
  from line 1858.
- `1905-git-policy-cli-the-2026-11-21-fence-harness-leaves-and-its-rows-stay.brief.txt`,
  from line 1905.

No heading was left to the coordinating session:
none of the eight needs a rented machine,
reaches code that ends processes or destroys ZFS datasets or snapshots,
or changes this machine outside the repository,
and none lies outside the five packages.

## What this file did not verify

- The first sorting's reading of the file's own text was taken as it stands:
  this round checked the eight entries' sections and the records they name,
  not whether the sections' summaries of earlier rounds are right about those rounds.
- No build,
  lint or test was run for any of the three briefs.
  What each brief says about the code is read from the files at the lines it names,
  and what it says about tests to run is read from each package's `mise.toml`.
- The figure a bake would cost (15 to 30 minutes and a 5.7 GiB download) is the 2026-11-29 record's own,
  quoted in `package/mvm/cli/doc/where-mvm-keeps-images-and-guests.md:141` to :146,
  and was not measured here.
- Whether `main`'s `mvm` suite can still reach a real backend was not established beyond its own harness's
  guard (`package/mvm/cli/src/cli.unit.test.ts:40` to :46,
  a `PATH` of an empty directory so a command
  that reached a backend fails),
  and the accident's cause is separately closed by `14185915d0`.
- The eleven-day-old question of why one figure in the entry for line 2028 says "0.5 to 3 ms" where the
  record says 1 to 3 ms was not traced to a source.
