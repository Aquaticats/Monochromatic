# A cleanup removes a build unit whole once it was not built for a day

Status:
unapproved and non-final.
The owner declares completion.
This page proposes;
it decides nothing.
No code was changed for it,
no build of any repository package was run,
and nothing in a build folder was deleted or written.

## Three gate reads have followed this page's texts

The first read the first text of this page at `main` `4453b51eb0`,
on 2026-11-28 between about 21:15 and 21:40,
and found **4 High**,
**11 Medium** and **10 Low** findings;
its verdict was that the page was not ready to be put to the owner.
The second read the text that followed that one,
at `main` `df4efcf731`,
and wrote its text at 2026-11-28T23:08:59-05:00;
it found **7 High**,
**11 Medium** and **14 Low** findings,
with the same verdict.
The third read the text that followed that one,
at `main` `c3bff2f326`,
and finished at 2026-11-29T06:58:58-05:00;
it found **4 High**,
**13 Medium** and **11 Low** findings,
and its verdict was that the thirteen questions were not ready to be put to the owner,
with the fewest changes that would make them ready spelled out at its end.
All three readers are of the same model vendor as the session that coordinated the work,
so each is a second pass and not an independent review.
All three reads' texts stood in scratch that expires a day after its last change,
so each one's findings stand below,
in its own words,
under its own heading:
the second read's under "What the second gate read found in this revision,
not yet applied",
and the third read's under "What the third gate read found,
and what this revision did with it",
where every finding of it now carries this revision's verdict and what changed.
The third read's own reading of each of its seven asks stands there too,
because what it checked and what it could not check is what tells a later reader how much of this page was looked at.
No decision in this page has been taken,
by anyone,
at any point.

Date of this revision:
2026-11-29T07:44:11-05:00,
the clock's reading when this text was assembled.
The revision before it was dated 2026-11-29T05:55:43-05:00
and stood at `main` `c3bff2f326`,
which is the text the third gate read read.

## The order the questions must be answered in

Two questions decide the rest,
and one of them is not this page's to build at all.

**Before any work on this proposal starts:
Question 5 and Question 6,
and no others.**
Question 5 is what "not built for a day" reads,
and Question 6 is what floors that reading.
Every other question about the bar is about a rule whose reading those two decide,
so a builder who starts before them writes a planner against a time nobody chose.
No other question blocks a first build:
Questions 1,
3,
4,
7,
9,
10,
11 and 12 each have an answer that is either what the tool already does
or what the owner has already said,
and a first build takes that narrower answer as proposed while the broader one waits.

**Before the cleanup service is switched on:
Question 2,
whether or not this proposal is ever built.**
The owner has already decided to switch the unit on once the fix of issue 6676 is installed and a dry run is repeated
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"then enable and start the unit with all five cleanups").
Switching it on arms the retired-toolchain arm the tool ships today,
which is the fact this page's first screen states,
so Question 2's answer changes what the tool does at that moment with no build of this page's proposal involved.

**Questions that follow from an earlier answer,
and are not asked twice.**
Question 6 follows Question 5,
because it floors the time Question 5 names.
Question 8 follows Question 7,
because it is about the number Question 7 sets.
Questions 9 and 11 each have a narrower answer that is today's behaviour or nothing at all.

**Questions that can wait.**
Question 13,
whose subject was measured nowhere;
Question 12,
on which no first build depends;
Question 11,
an addition to the planner;
Question 9's options B and C,
both unbuilt;
and Question 8,
which is additive and whose dry-run form is how Question 7's number would be measured over the real folder.

**The answers a first build may take as proposed while the owner has not spoken.**
One planner after the sweep and before the cap,
one day,
the shared build folder,
the shipped lock protocol,
units only,
and the journal as it is today.
Those are this page's narrower answers to Questions 3,
7,
4,
10,
11 and 12,
and each is either what ships today or the owner's own word.

## What changed since the revision the third gate read examined

Read at 2026-11-29T07:05-05:00 in a worktree made from `main` after merging `origin/main`,
and read again at 2026-11-29T07:47:00-05:00 after a second merge of `origin/main`,
which is the reading below.
The revision the read examined was merged as `c3bff2f326` at 2026-11-29T06:24:27-05:00.

### `main` moved, and no merge touched anything this page rests on

Eight merges have landed on `main` since that one,
in this order,
with the paths each brought in:

- `13254d38e6` (2026-11-29T07:36:09-05:00),
  65 files,
  `package/git-policy/cli`,
  `package/container-limit/core`,
  `package/pi-shared/subagent-driver`,
  `doc/decision/`,
  `doc/handover/`,
  `doc/planning/` and `doc/troubleshooting/`.
- `7935651326` (2026-11-29T06:27:24-05:00),
  6 files,
  `package/mvm/cli` and `doc/troubleshooting/testing.md`.
- `ba801071d4` (2026-11-29T06:43:37-05:00),
  15 files,
  `package/git-policy/cli`,
  `package/monorepo-task/core-exec` and two workflow files.
- `ed23f5ecb1` (2026-11-29T06:44:22-05:00),
  29 files,
  `package/linter/monochromatic-lint`.
- `1f09fcc519` (2026-11-29T06:45:18-05:00),
  14 files,
  `package/zfs/request-to-openzfs-kernel-device`.
- `22d197b24f` (2026-11-29T06:55:56-05:00),
  9 files,
  `package/monorepo-task/core-exec`,
  one action folder,
  one workflow and two docs.
- `45e99d5bbb` (2026-11-29T07:00:36-05:00),
  31 files,
  `package/mvm/cli` and `package/mcp/mvm`.
- `9e8f585dc7` (2026-11-29T07:02:08-05:00),
  11 files,
  `package/git-policy/cli` and one plan under `doc/planning/`.

`git diff --name-only c3bff2f326 HEAD` names 195 paths.
Not one of them is under `package/cargo-shadow`,
and not one is `doc/planning/lean-build-dirs.md`,
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`
or `doc/troubleshooting/cargo-and-a-build-folder-a-cleanup-by-age-has-partly-emptied.md`.
Four files of `package/git-policy/cli/src/native/repair/` did change in the last merge,
and the three this page cites for a tree the wrapper copied
(`package_repair_tree_clone.rs`,
`package_repair_tree_clone_placing.rs` and `package_repair_tree_clone_walk.rs`) are not among them.
`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md` changed too,
and the rule this page names in it for the length of a journal read is still there.
So the answer to what each merge does to each option is the same for all eight:
**nothing to any of them**.
The two paths the last merge added under `doc/planning/`,
and this page with its folder,
are this revision's own work
and not the merges'.
Every quotation this page makes of a record was found unchanged in its file after the merges,
by `check-quotes-against-records.ts` under "What this page's figures rest on",
and every line this page cites of the tool's own source was checked against the file in the worktree.

### The repository and the folder moved between the page's readings

These are the page's own numbers,
each read by a named command at a named time,
and they move while rounds are made and removed:

- This repository's checkouts,
  which are the main checkout and every registered worktree whose directory exists:
  22 at 2026-11-29T05:54:49-05:00 (the revision this read examined),
  26 at 2026-11-29T06:28-05:00 (the read's own probe),
  and 23 at 2026-11-29T07:27:52-05:00 (this revision,
  whose pin reading is committed with this page),
  because a round that ends takes its worktree with it.
  Seven checkouts pin `nightly-2026-11-16` at all three readings,
  one pins `nightly-2026-11-28`,
  and the rest pin `nightly-2026-11-29`.
- The shard directories of `/home/user/.cargo/build/toolchain/nightly-2026-11-29/`:
  72 at the read's listing and 74 at this revision's.
- The two-hex-digit shard directories of the build folder's template shape:
  256 at both.

So a figure that counts this repository's checkouts is a moment's reading and says so where it stands,
and nothing here orders an option differently because a checkout was added.

### What the read says this page no longer says truly, and what the correction did to each option

The eleven items below are the ones that touch an option,
not only a sentence.
Each finding's own verdict and reason stand in the third read's record at the end of this page.

- **"at least 144 of the 12,514 are already past seven days ... so the true count is at least that and this figure is a floor"**.
  The tool reads more timestamps than the counting script did,
  so it can find **at most** 144 idle,
  not at least.
  The correction changes no option:
  the fact that a live workspace's tree goes once its nightly is unpinned is the same,
  and what changes is only how many of them go at the first pass.
- **The toolchain step was missing from the first screen.**
  The same pass asks the same pin question of `rustup` and uninstalls a dated nightly nothing pins,
  with no seven-day idle clock after the last pin leaves.
  It changes Question 2:
  option B's claim that a build naming a retired nightly "keeps its cache" is withdrawn,
  and option A's cost is corrected from "a cold tree" to "a toolchain rustup no longer has".
- **The service's state and the owner's recorded decision on switching it on were missing.**
  `cargo-shadow-lean.service` is `disabled` and `inactive` at 2026-11-29T07:07:08-05:00,
  and the owner has already answered that it is switched on once the fix of issue 6676 is installed.
  It changes Question 2's place in the order:
  it must be answered before the service starts,
  whether or not this proposal is ever built.
- **Five ledger-only counts and the claim behind Question 2 B were not measured.**
  The 12,035 and 12,078 ledger-only trees were never read to see which workspace they name,
  and the repository's own counts bound how many can belong to a tracked workspace.
  It changes Question 2's A-over-B reason and Question 13's example:
  both now state the bound and say the ledgers were not read.
- **"The folder reached 3.2 TiB with these two rules as its only unit rules;
  ... which is what it did to 3.2 TiB."**
  Neither rule has finished a pass over this folder.
  The only runs this page knows of are the dry run the owner's record names before the unit was installed,
  whose totals were 318 container images of 693,
  no run record and no toolchain,
  and the first run of 2026-11-07 the tool's own doc measures,
  whose units pass reached about 700 of several thousand profile directories in 40 minutes
  (`lean_run/mechanisms_and_options.rs:66-73`).
  It changes Question 3:
  option C's con and its example are withdrawn,
  and A over C rests on what a cap bounds rather than on a rule that was tried and failed.
- **Question 13's option B could not work as stated.**
  The shadow writes the ledger before it starts cargo,
  so at that moment it cannot know whether the run built anything.
  It changes Question 13:
  B is replaced by an option about the tree pass removing a tree that holds only a ledger,
  and the question is marked as one that can wait.
- **Question 5 B's transition did not say what happens to deletion.**
  It changes Question 5:
  B is now two options,
  one with a paused first bar and one without,
  and the ranking says which of them the figures carry.
- **Question 8 B bundled a dry-run override with a real-run override.**
  It changes Question 8:
  B is now B1 (dry runs only) and B2 (both),
  with "both,
  in this order" reachable.
- **Question 10's options C and D contradict the owner's words.**
  The owner asked for removal "under cargo's own lock".
  It changes Question 10:
  both options are kept and each now says it departs from that answer.
- **Three sentences said the tool keeps a live workspace's cache.**
  It is false of the shipped sweep,
  the caps and the retired-toolchain arm.
  It changes Question 2 B,
  Question 13 and the failure list:
  each now says "the tree pass keeps a tree whose workspace exists while its nightly is pinned".
- **Question 9 A's cost was quoted without the record's reason.**
  The record says the cascade was "less than a cold build because the rebuilt units kept their incremental sessions"
  (`doc/troubleshooting/cargo-and-a-build-folder-a-cleanup-by-age-has-partly-emptied.md:516-519`).
  It changes Question 9:
  the clause is carried,
  and the option now says Question 11 B raises that cost.

## What this revision is

This revision answers the third read finding by finding.
Its verdicts stand in the third read's record at the end of this page;
what follows is what changed beyond the edits each finding asks for.

- The questions are rewritten so that each stands alone.
A list of terms at the head of that section explains every name the questions use,
including the three samples,
  the measurement record's arms,
  the copy,
  the ledger and the shadow,
and no question refers to a later one.
Each question now ends with what its answer settles or makes moot,
and its ranking reasons name what each option delivers.
- Two options that bundled two choices are split:
Question 8's override is now B1 (a dry run only) and B2 (a real run too),
and the bar's own option for incremental state keeps its do-nothing reading as A.
- Two options that could not work as written are replaced or corrected:
Question 13's "write the ledger only when the run built something" became an arm of the tree pass,
because the shadow writes the ledger before it starts cargo,
and Question 5's transition now says that deletion by age pauses for one bar.
- Two options that amend the owner's own words say so in their text:
Question 10's C and D,
  which take no lock.
- The first screen gained the two facts that make it the first screen:
the toolchain step that uninstalls the same nightly at the first run after the last pin leaves,
and the service's state with the owner's recorded decision to switch it on.
The 144 became a ceiling,
  which is what the code says it is.
- Every count the page keeps now names the script that took it and the file that holds what it printed,
in `doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age-figures/`,
and the counts this revision could not re-take say so at the figure.
- The ranking of the bar stays withdrawn,
  and the page now says what would order it.

What was done across the texts of this page:

- The machine's build folder was measured read-only over three bounded samples (the first text's measurement,
  2026-11-28),
and every tree of the build folder was counted once per directory and `stat`ed on 2026-11-29
by `count-build-base-trees.ts`.
Those readings are not repeated by this revision,
  which its rules do not allow.
- This revision listed the names of single named folders and read every checkout's toolchain pin file,
with `count-worktree-toolchain-pins.ts`,
  at 2026-11-29T07:07:47-05:00.
- cargo's own source was fetched again at the commit this page names,
and `cargo-sweep`'s at the commit this page cites,
  and every cited range was checked against it.
- Four probes of a toy workspace measured what a build writes,
what a fresh build writes,
and what a build does when another process holds its lock (the first text's probes).
- Two directories and a handful of files of one named tree were listed and `stat`ed,
  read-only (an earlier revision).
- One fixture of an earlier revision's own measured what two age readings do to a file.

What is open is under "The questions for the owner" and "What was not measured".

## The decisions that already bind the answer

Some of what this page asks about is already decided,
here or in another record of this project,
and an option that goes another way says so where it stands.
Every line below was copied from its file and found there again after `origin/main` was merged,
by the script named under "What this page's figures rest on";
the count it prints covers every quotation this page makes.
`package/cargo-shadow/cli` holds no `SPEC.md`;
its behaviour is recorded in its `README.md`.

### The owner asked for a unit, a day, and cargo's own lock

`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1965-1969`:

> Then I write a proposal for cargo-shadow's cleanup to remove a build unit whole (fingerprint and outputs
> together) once it was not built for a day,
> under cargo's own lock,
> have it gate-read,
> and bring it to you.

That answer names the object,
the period and the lock.
Question 1's option A is the object it names,
Question 7's option A is the period it names,
and Question 10's options C and D depart from the lock it names.

### The same answer leaves three things to be stated and accepted

The same record,
`:1989-1994`:

> The proposal is not written.
> The answer accepts no design:
> what "not built for a day" reads,
> which lock is taken and what a build that meets it does,
> and what happens to a unit another unit still links against are the proposal's to state and the owner's to
> accept.

Those three are Questions 5 and 6,
Question 10,
and Question 9.

### It leaves the tree rule's fate open, and this page asks it as its own question

The same record,
`:1995-1997`:

> Whether the cleanup service keeps its other rule for build trees,
> a worktree gone and seven idle days,
> beside removal by age.

That is Question 2.
No option of Question 1 decides it,
and no answer to it decides what a removal takes.

### The service is switched on with all five cleanups once the fix is installed

`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:903-912`:

> How:
> the unit stays disabled.
> When the fix is merged,
> cargo-shadow 0.1.5-alpha.20 is released and installed,
> I run the dry run again,
> compare it with today's,
> then enable and start the unit with all five cleanups.
> Gives up:
> nothing is cleaned until then.
> Leaves open:
> nothing;
> the unit runs as installed afterwards.

What it binds:
the service is off now,
and switching it on runs the mechanisms the tool ships,
including the retired-toolchain tree arm of the first screen and the toolchain step under it.
Question 2 is therefore on the path of switching the service on,
not of this page's build.

### The six mechanisms and the toolchain and container removals are the owner's of 2026-11-07

`doc/planning/lean-build-dirs.md:711-715`:

> A to F,
> B allowed (Recommended)":
> all six mechanisms in order,
> in cargo-shadow (`package/cargo-shadow/cli`),
> with `doc/decision/cargo-build-dir-host-cache.md` amended so the sweep (B) may read Cargo's fingerprint files,
> for that sweep only;

And the same list,
`:717-726`:

> the tools' first run,
> under their own locks,
> cleans what exists today;
> grace periods and size caps are measured and recorded as coordinator picks with the owner's veto open.
> - "Rust toolchains (Recommended)" and "Podman images,
>   volumes (Recommended)":
>   remove nightlies that no checkout's lock,
>   environment file or `rust-toolchain` file pins,
>   and images and volumes no container uses and no current image tag of this repository names,
>   each after the grace period.

What it binds:
the sweep,
the caps,
the tree pass,
the run records,
the toolchain step and the Podman step are all decided and shipped,
so Question 3's options B and C and Question 2's option C amend a decision already taken rather than filling a gap,
and their text says so.

### What the tool's own record says the toolchain step does

`package/cargo-shadow/cli/README.md:1672-1680`:

> Beyond the build folders,
> `lean run` also retires dated nightly toolchains that no checkout pins (`toolchain.lock.json`,
> `.cache/toolchain.env.json`,
> `rust-toolchain` and `rust-toolchain.toml` files,
> rustup's default and overrides),
> and removes Podman images and volumes that no container uses and no current source names,
> as the user and never as root,
> each after `GRACE_SECONDS`.

And the same README,
`:1688-1691`,
on what a pin the reader cannot see costs:

> The TOML form of an extension-less `rust-toolchain` stopped being read in `0.1.5-alpha.22`,
> so a nightly pinned only that way was retired and its keyed trees went at seven days although their workspaces
> exist (High 1 of the second-pass read of that release);
> both forms are read again.

What it binds:
Question 2's option B,
which would remove the retired-toolchain arm,
would leave the toolchain step of the same pass uninstalling the nightly whose trees B keeps.
The plan's own words,
`doc/planning/lean-build-dirs.md:785-787`,
say the run takes no lock of its own:

> The claim is the rename:
> `cargo-shadow lean` takes no lock of its own,
> and it never starts `cargo` or itself (`lean_no_recursion_tests.rs` fails if a lean source does).

That is the lock protocol Question 10's option A keeps.

### A test runner is protected by the grace alone

`doc/planning/lean-build-dirs.md:1091-1094`:

> Readers that do not take the lock (a test runner executing a binary from `deps/`,
> nextest) are protected only by the grace period and by sweeping older-compiler units,
> which a run under the newest compiler does not use.

What it binds:
Question 7's options and Question 11's,
because a bar shorter than the seven-day grace takes the protection away,
and no option of this page offers a test runner the lock instead.

## The removal already shipped, that the owner has not been told of

This is a fact about the tool as it ships today,
not a proposal of this page,
and it is here before any question because switching the cleanup service on switches it on.

`cargo-shadow lean` removes a whole tree,
whatever its workspace is doing,
when the dated nightly the tree is filed under is one that no checkout pins,
and the tree's own last write is more than seven days old.
That test is the tree pass's first arm:
it is asked before the test that keeps a tree whose workspace still exists,
and the code says why:
"a tree under a toolchain nothing pins cannot be built again whatever its leads name"
(`package/cargo-shadow/cli/src/lean_idle_trees/tree_qualification.rs:116-125`,
before the workspace arm at `:137-145`;
the seven days are `TREE_IDLE_SECONDS`,
`package/cargo-shadow/cli/src/lean_policy.rs:38-41`).
A dated nightly counts as retired when its short name is not among the names the repository's checkouts pin
(`retired_toolchain_names`,
`package/cargo-shadow/cli/src/lean_run/retired_toolchains.rs:43-67`;
the four files a checkout pins it in are read at
`package/cargo-shadow/cli/src/lean_rustup_toolchains/pins.rs:309-366`),
and a pin file the pass could not read keeps every dated nightly rather than retiring one
(`retired_toolchains.rs:48-58`).

**The same pass takes a second step under this one,
and it acts first.**
A run takes five mechanisms in a fixed order,
and the toolchains step is second,
before the trees and before the units
(`RUN_ORDER`,
`package/cargo-shadow/cli/src/lean_run/mechanisms_and_options.rs:76-82`).
That step asks the same pin question of the same pin files,
and passes a dated nightly to `rustup toolchain uninstall` when no checkout pins it
(`retire_nightlies` and `judge`,
`package/cargo-shadow/cli/src/lean_rustup_toolchains.rs:257-292` and `:311-417`;
the uninstall is `RealRustup`,
`package/cargo-shadow/cli/src/lean_run/toolchain_step.rs:131-174`).
Three things keep a nightly there instead:
a pin,
a process naming it in `RUSTUP_TOOLCHAIN`,
and its directory changed within `GRACE_SECONDS`
(`package/cargo-shadow/cli/src/lean_rustup_toolchains.rs:346-372`).
There is no seven-day idle clock after the last pin leaves:
on the first run after it,
a nightly whose directory is older than the grace is uninstalled.
So on the day the last checkout moves off a nightly,
the tool uninstalls that nightly at the next run,
and deletes its trees seven idle days later,
which is what the trees step does with a tree nothing pins any more.

**The service that runs these passes is off,
and the owner has already decided to switch it on.**
`systemctl --user is-enabled cargo-shadow-lean.service` answers `disabled`,
and `is-active` answers `inactive`,
at 2026-11-29T07:07:08-05:00.
The owner's answer of 2026-11-28T17:17:20-05:00 keeps it off until the fix of issue 6676 is released and installed,
and then starts it with all five mechanisms
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:903-912`,
quoted under "The decisions that already bind the answer,
above,).
So the removal described here is not armed by anything this page asks for:
it is armed by a decision already taken,
and Question 2 is on the path of switching the service on rather than of building this page's proposal.

What that rule has in front of it today,
read at 2026-11-29T05:53:59-05:00:

- The build folder holds 17,174 trees.
- Under `toolchain/nightly-2026-11-16` it holds 12,514,
  of which 479 hold a profile directory;
**7 of this repository's checkouts still pin that nightly**,
so the rule is not armed for that folder now.
- Under `toolchain/nightly-2026-11-28` it holds 133,
  of which 90 hold a profile directory;
**one checkout pins that nightly**.
- Under `toolchain/nightly-2026-11-29`,
  the nightly every other checkout pins,
it holds 80,
  of which 40 hold nothing but the ledger file.
- The rest,
  4,447 trees,
  are not filed under a dated nightly:
  4,445 in Cargo's own template shape and 2 under `toolchain/nightly-x86_64-unknown-linux-gnu`.
  This rule never reaches the template shape (a tree of that shape is never retired,
`tree_qualification.rs:111-114`),
  and the short name of the other folder is not a dated nightly,
  so that folder is neither retired nor judged by the toolchain step.

So the rule removes nothing today,
and each tree goes seven days after its own last write once its nightly is unpinned,
or at the first pass after that if it is already older than seven days.
On that pass it removes every tree under that nightly,
ledger-only,
built,
live workspace or not:
the 12,514 under `nightly-2026-11-16` or the 133 under `nightly-2026-11-28`.
**At most 144 of the 12,514 are already past seven days** by the measure the counting script takes
(their own directory,
their profile directories and the directories inside a profile directory),
and those would go at the first pass after the last pin moves.
That 144 is a ceiling and not a floor:
the tool's own `last_activity` reads more timestamps than the script did
(the mtime of every entry directly in the tree,
and of every entry of every unit's fingerprint directory),
and a newest-of-more-timestamps can only be newer,
so the pass finds at most that many idle,
never more.
The 479 built trees among them are the 175.42 GiB of units that sample 3 measured
(under "Sample 3:
the trees the previous toolchain was actually built into").

The counts above are one moment's reading of a folder and of a repository that other rounds are writing to:
the tree counts were read at 2026-11-29T05:54:19-05:00 by `count-build-base-trees.ts`,
the pins at 2026-11-29T05:54:49-05:00 by `count-worktree-toolchain-pins.ts`,
both in `doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age-figures/` with what they printed;
the same reading on 2026-11-28 counted 16,800 trees,
79 under `nightly-2026-11-28` and none under `nightly-2026-11-29`,
and the checkout count moves as rounds are made and removed:
22 at the reading above,
26 half an hour later,
and 28 at this revision's own reading,
with the same seven checkouts pinning `nightly-2026-11-16` at all three.

## What was decided, and what this page decides

The owner suspended the account's 24-hour rule over the whole build folder
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The 24-hour rule is suspended,
and age-based removal is to be proposed inside the cleanup tool"),
and said what comes next:

> Then I write a proposal for cargo-shadow's cleanup to remove a build unit whole (fingerprint and outputs
> together) once it was not built for a day,
> under cargo's own lock,
> have it gate-read,
> and bring it to you.

That answer accepts no design.
The same section names what it leaves open:

> what "not built for a day" reads,
> which lock is taken and what a build that meets it does,
> and what happens to a unit another unit still links against are the proposal's to state and the owner's to
> accept.

Those three are this page's to lay out and the owner's to answer.
The first is decisions 5 and 6,
the second is decision 10,
and the third is decision 9.
The same section leaves a fourth thing open,
and no earlier text of this page carried it:

> Whether the cleanup service keeps its other rule for build trees,
> a worktree gone and seven idle days,
> beside removal by age.

That is decision 2,
and its answer is separate from what a removal takes.
It is also the one question whose answer changes what the tool does the moment the cleanup service is switched on,
which the owner has already decided to do;
see "The decisions that already bind the answer,
above,
and,
for the order,
this page's head.
This page adds eight more that the measurements and the reads raise:
what is removed together (decision 1),
what becomes of the mechanisms `lean` already has (decision 3),
whether the bar reaches the checkouts' own `target/` directories (decision 4),
what the bar is and whether it is also a per-run option (decisions 7 and 8),
whether the bar reaches incremental state (decision 11),
what a person can read afterwards (decision 12),
and what the pass does about the trees that hold nothing but a ledger (decision 13).

## What this machine's build folder holds today

Read on 2026-11-28 from the folder's own listing and from `df`,
between 20:18:31-05:00 and 20:21:31-05:00:

- The build folder is `/home/user/.cargo/build`,
  its own ZFS dataset (`zpcachyos/nosnap/cargo-build`),
  4.6 TiB in size,
  3.2 TiB used,
  1.5 TiB free,
  mounted `rw,noatime,xattr,posixacl,casesensitive`,
  with 35,272,159 inodes in use.
  `~/.cargo/config.toml` sets `build-dir = "/home/user/.cargo/build/{workspace-path-hash}"`.
  The dataset's own name carries `nosnap`,
  which is what it is called and not a listing of its snapshots:
  none was listed in this work.
- **16,800 trees**,
  counted by listing each shard directory once.
  A tree is one workspace's build folder.
  Four shapes exist,
  and the shape decides what any rule can reach:

  - 4,233 trees in Cargo's own template shape,
    `<base>/<xx>/<key>`,
    every one of them holding at least one profile directory.
    These are the trees a build out of the shadow,
    or a build from before mechanism A,
    wrote into.
  - 12,486 trees under `toolchain/nightly-2026-11-16/`,
    the toolchain this machine pinned until 2026-11-28.
    479 of them hold a profile directory;
    12,007 hold nothing but the shadow's ledger file.
  - 79 trees under `toolchain/nightly-2026-11-28/`,
    the toolchain pinned when that text was written.
    38 hold a profile directory;
    41 hold only a ledger.
  - 2 trees under `toolchain/nightly-x86_64-unknown-linux-gnu/`.

The same count was taken again at 2026-11-29T05:54:19-05:00,
by `count-build-base-trees.ts`,
which lists each shard directory once,
`stat`s each tree,
and lists each tree to three directories deep to find its profile directories,
which is what `profile_dirs_read` does;
it reads nothing below a profile directory.
It stands,
with what it printed,
in `doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age-figures/`:

- **17,174 trees.**
- 4,445 in Cargo's own template shape,
  every one holding a profile directory.
- 12,514 under `toolchain/nightly-2026-11-16/`,
479 of them holding a profile directory.
- 133 under `toolchain/nightly-2026-11-28/`,
90 holding a profile directory.
- 80 under `toolchain/nightly-2026-11-29/`,
40 holding a profile directory.
- 2 under `toolchain/nightly-x86_64-unknown-linux-gnu/`.

This revision did not take that count again.
Its own rules forbid reading inside the build folder,
so the 17,174 and its split stand as a one-time reading of 2026-11-29T05:54:19-05:00,
and what can be repeated is the script,
in the folder above.
The one thing this revision listed is the names of single named folders:
the build folder's own names (256 two-hex-digit shards,
one `toolchain` folder and one stray probe file),
the four toolchain folders,
and how many shard directories each of them holds
(256,
107,
74 and 2 at 2026-11-29T07:07:18-05:00,
against 256,
107,
72 and 2 at the read's listing),
which is `build-base-names-2026-11-29.txt` in that folder.

**The folder is account-wide,
and the pins are one repository's.**
`unit_profiles` and the tree pass read `/home/user/.cargo/build`,
which every repository's builds write into,
while the pin set the toolchain step and the retired arm judge comes from this repository's checkouts and rustup's settings
(`list_checkouts`,
`package/cargo-shadow/cli/src/lean_checkouts.rs:67-93`;
`pins_in`,
`package/cargo-shadow/cli/src/lean_rustup_toolchains/pins.rs:309-366`).
A tree of a workspace in another repository,
filed under a dated nightly that only `RUSTUP_TOOLCHAIN` names,
therefore counts as retired by this repository's pins alone.
How many such trees exist was not measured:
the ledgers say,
and this work did not read them.

The folder is live:
other rounds are building in it,
so two readings of it a day apart differ by about four hundred trees and by forty in the newest toolchain's folder.
Every figure below that rests on the 2026-11-28 reading says so at the figure,
and the toolchain folders of 2026-11-29 are new to the 2026-11-29 reading.

The ledger-only trees are mechanism A's own shape:
the shadow sets `CARGO_BUILD_BUILD_DIR` and leaves `.cargo-shadow-workspace` in the folder
for every workspace a shadowed `cargo` runs in,
including the ones where nothing is built (a `cargo metadata`,
a `cargo --version`).
They cost a directory and a small file each,
and they cost the units pass one listing of the tree and one probe for a lock file,
which is not a judgement and removes nothing
(a ledger-only tree holds neither a lock file nor any of the five directories cargo writes inside a profile directory,
so the walk finds no profile directory in it,
`lean_build_trees/profile_directories.rs:146-190`;
`unit_profiles` lists profile directories only,
`lean_run/unit_profile_listing.rs:44-65`).
What they cost the pass is measured nowhere,
and decision 13 is about them.

Three samples were read for the numbers this page uses.
Each sample's rule is under "A bar's removals,
measured".

## What a build unit is, here

On this machine cargo 1.102.0-nightly writes one directory per unit:

```text
<base>/[toolchain/<toolchain>/]<xx>/<key>/<profile>/build/<package>/<unit-hash>/{fingerprint,out}/
```

Measured,
in the toy workspace the earlier text built,
the unit directory of a single binary holds:

```text
fingerprint/bin-toy-app        the fingerprint hash as sixteen hex digits
fingerprint/bin-toy-app.json   the fingerprint itself
fingerprint/bin-toy-app.timestamp  the time the build started, in its mtime
fingerprint/dep-bin-toy-app    the dep-info file, its mtime rewound to that start
fingerprint/output-bin-toy-app the compiler's messages, replayed when the unit is fresh
out/toy_app                    the executable
out/toy_app.d                  rustc's dep-info
```

Each of those five fingerprint files has its place in cargo's source:
the hash and the JSON are what `write_fingerprint` writes
(`src/compiler/fingerprint/mod.rs:1970-1988`),
the timestamp file is the fingerprint name with `.timestamp` added
(`src/compiler/build_runner/compilation_files.rs:318-321`),
the dep-info's rewind is at `src/compiler/fingerprint/mod.rs:251-258`,
and `output-<kind>-<name>` is `message_cache_path`
(`src/compiler/build_runner/compilation_files.rs:362-365`),
not a record of which files the unit wrote.

`invoked.timestamp` exists too,
in the units a cargo of this machine's older nightlies wrote,
and this cargo names the file `<kind>-<name>.timestamp` instead.
The example tree is the copy this page's section on a copied tree stands on,
and it holds both shapes of name in one unit's fingerprint directory:
`invoked.timestamp` beside `lib-zerovec`,
`lib-zerovec.json` and `dep-lib-zerovec`.
`lean`'s reader looks for `invoked.timestamp`,
and falls back to the first `*.json` file in the fingerprint directory,
sorted by name,
when it is absent
(`compiler_in`,
`package/cargo-shadow/cli/src/lean_unit_reader.rs:147-163`),
which on a unit this cargo wrote is the fingerprint JSON,
written when the build finished.
So the age `lean` reads today is the finish of the last build that wrote the unit,
within a few milliseconds.

In Cargo's older layout the unit is not one directory:
it is `.fingerprint/<package>-<hash>/`,
`build/<package>-<hash>/`,
and every `deps/<name>-<hash>.*` file with the same hash.
`lean`'s reader already groups those into one unit
(`read_old_layout`,
`package/cargo-shadow/cli/src/lean_unit_reader.rs:222-259`),
which is what lets a cleaner express "remove a build unit whole" in both layouts today.
In the new layout the unit is one path,
`build/<package>/<hash>/`
(`read_new_layout`,
`package/cargo-shadow/cli/src/lean_unit_reader.rs:269-311`).

## What cargo does with a build directory's lock

From cargo's source at `ae8f06eb41b8c4a534d0f280f1b9d287f45ead73`,
the commit the installed `cargo 1.102.0-nightly (ae8f06eb4 2026-11-21)` reports:

- A build takes an exclusive lock on `<build-dir>/<profile>/.cargo-build-lock`
  when it builds its output layout,
  before it computes any fingerprint,
  and holds it until that layout is dropped,
  which is the end of the build
  (`src/compiler/layout.rs:261-296`,
  `open_rw_exclusive_create(".cargo-build-lock", ...)` at `:272-276`).
  The order is visible in the build's own code:
  `BuildRunner::compile` prepares the units,
  and so takes the lock,
  at `src/compiler/build_runner/mod.rs:179`,
  through `prepare_units` at `:417` and `Layout::new` at `:436`,
  and computes the fingerprints in the loop after it at `:192-195`.
  `compile` takes `mut self` (`:169`),
  so the layout,
  and with it the lock,
  drops when `compile` returns,
  before any test of the same run starts.
  The function's own doc says,
  "will block if the directory is already locked" (`src/compiler/layout.rs:225`).
- The lock is `flock`:
  the shim calls `File::lock` and `File::try_lock`
  (`src/util/flock.rs:494-506`),
  and a contended attempt prints `Blocking waiting for file lock on build directory`,
  and then blocks
  (`src/util/flock.rs:418-445`).
- `-Zfine-grain-locking` makes it a shared lock instead,
  and only where the caller does not demand it exclusively
  (`src/compiler/layout.rs:264-271`),
  and a directory on an NFS mount is not locked at all
  (`src/compiler/layout.rs:261-262`).
  Neither applies here:
  the unstable setting is not configured,
  and the folder is local ZFS.
- Two more locks belong to the target directory,
  not the build directory:
  `<target-dir>/<profile>/.cargo-lock`,
  taken shared,
  and `.cargo-artifact-lock`,
  taken exclusively and only when the caller asks for it
  (`src/compiler/layout.rs:284-305`).
  `.cargo-lock` is there to exclude an older cargo that does not take `.cargo-build-lock`
  (`src/compiler/layout.rs:284-286`).
  A full `cargo clean` takes no lock at all and removes both the artifact and build directories
  (`src/ops/cargo_clean.rs:126-139`);
  `cargo clean -p` asks for both locks and therefore waits for a running build
  (`src/ops/cargo_clean.rs:201`).
- The granularity is the profile directory,
  never the unit.
  A build of `debug` does not lock `release`,
  and two builds of the same profile serialize.
  A path for a per-unit lock exists in this version's source
  (`src/compiler/build_runner/compilation_files.rs:324-329`),
  and the earlier text's round found no build path that takes it in the sources it read;
  nothing here rests on it either way.

Measured on this machine,
in a systemd scope,
over the toy workspace built into a scratch build folder:

- While a process held `flock` on `<build>/debug/.cargo-build-lock`,
  `cargo build` printed `Blocking waiting for file lock on build directory`
  and waited 6.96 s for a lock released after about 11 s,
  then exited 0 with a `Finished` line whose profile reported 6.93 s,
  and nothing broken.
- While `cargo build` compiled a unit,
  200 non-blocking `flock` attempts on the same file,
  taken 20 ms apart,
  were refused twice,
  and accepted in the other 198.
  What that shows is that the lock was held at some moment inside the four seconds the attempts cover,
  and that it was not held at every moment of them;
  the attempts say nothing about how long one unit's compile holds it,
  and this page uses no figure for that.
  The source reading under "What cargo does with a build directory's lock" is what says the lock is held for the whole of `compile`.

Consequence for this page:
a cleaner that takes this lock excludes every cooperating build of that profile directory,
and a build that meets the cleaner's lock waits and then builds against whatever the cleaner left.
Waiting breaks nothing;
the measurement record's arm 4 breaks a build because a deletion ran without the lock
(`doc/troubleshooting/cargo-and-a-build-folder-a-cleanup-by-age-has-partly-emptied.md`,
"Arm 4").

## What cargo writes when it builds, and when it finds a unit fresh

From the same source:

- When a unit is out of date,
  cargo truncates the fingerprint hash file first,
  then writes the hash and the JSON after the unit's work finishes
  (`src/compiler/fingerprint/mod.rs:1970-1988`,
  `write_fingerprint`;
  `src/compiler/fingerprint/mod.rs:549-556`,
  the truncation).
  The `.timestamp` file's mtime is the start of the build,
  and the dep-info file's mtime is rewound to it
  (`src/compiler/fingerprint/mod.rs:140-144` and `:251-258`).
- When a unit is fresh,
  the fingerprint check returns a no-op job and **nothing is written**
  (`src/compiler/fingerprint/mod.rs:503`,
  `Job::new_fresh`).
- The one exception is an opt-in experiment:
  `-Z mtime-on-use`,
  or `unstable.mtime_on_use` in the Cargo configuration,
  updates the mtime of the unit's fingerprint hash file every time the unit is used,
  and the documented purpose is "to make it easier for tools like cargo-sweep to detect which files are stale"
  (`doc/book/src/reference/unstable.md:174-183`;
  `src/compiler/fingerprint/mod.rs:2016-2028`).
  The touch is `paths::set_file_time_no_err(old_hash_path, t)` at `:2027`,
  and it happens before the comparison,
  so a dirty unit's hash file is touched and then truncated and rewritten.
  The file it touches is `<fingerprint>/<kind>-<name>`,
  the extensionless hash file,
  never the `.json`,
  the `.timestamp`,
  the dep-info or the message cache.
  The book also says the config flag "is ignored by stable" (`doc/book/src/reference/unstable.md:181-183`),
  so on a stable toolchain the configuration route writes nothing
  while `-Z mtime-on-use` on the command line is an error.

Measured,
in the same toy workspace:

- A build that found every unit fresh wrote **no file at all** inside the build folder:
  `find <build> -newer <marker> -type f` printed nothing and counted 0,
  and not even `<build>/.rustc_info.json` moved.
  So in this machine's folder `not built` and `not used` are the same timestamp,
  and the timestamp is the last build,
  not the last use.
- With `-Z mtime-on-use`,
  a build that found the unit fresh updated exactly one file,
  `fingerprint/bin-toy-app`,
  and left the other four files and `out/` untouched.

That is the whole difference between "not built" and "not used":
with `mtime-on-use` off,
a unit that a build used an hour ago,
and last compiled a week ago,
reads as a week old,
which is the unit an age bar deletes first.
With it on,
the same unit reads as an hour old,
and so does every dependency unit of the same build,
because cargo checks every unit of the dependency closure,
each through `fingerprint::prepare_target` (`src/compiler/mod.rs:243`)
before it recurses into that unit's own dependencies (`:286-291`).

## What a removed unit does to the units above it

This is the fact the owner's answer names and leaves open,
and it is not a broken build but a cost.

- A unit's fingerprint records its dependencies:
  `deps: Vec<DepFingerprint>` (`src/compiler/fingerprint/mod.rs:599-611`),
  each entry carrying the dependency's crate name and its whole fingerprint (`:1411-1437`),
  and the JSON is written with the rest of the fingerprint (`:1970-1988`).
  So the relation between a unit and the units above it is readable from the files a build leaves,
  per profile directory,
  without asking cargo anything.
- The dependant goes stale when a dependency's fingerprint differs
  (`DirtyReason::UnitDependencyInfoChanged`,
  `src/compiler/fingerprint/mod.rs:1225-1229`),
  when a dependency's own filesystem status is stale
  (`FsStatus::StaleDepFingerprint`,
  `:1294-1310`),
  and when a dependency was built after the dependant
  (`FsStatus::StaleDependency`,
  `:1316-1330`).
  A removed dependency unit is rebuilt,
  and its dep-info file's mtime is rewound to the start of that rebuild
  (`:251-258`),
  which is later than the dependant's own,
  so the dependant is rebuilt in turn.
- Measured,
  in the measurement record's arm 2:
  three dependency unit folders were deleted whole,
  the binary stayed,
  and the next build printed `Dirty bin-prints ...: info of dependency 'build-script-writes-a-constant' changed`,
  and compiled the binary again.
  Cost:
  279 ms against 30 to 60 ms warm,
  a factor of 5 to 9,
  and the build succeeded at exit 0.

What that means for a bar:
the units a bar reaches first are the ones nothing rewrites,
which on this machine are the registry crates,
and every unit above one of them in the same tree is rebuilt the next time that tree is built.
The cost is paid per tree and per bar,
not once for the folder:
a rebuilt unit is young for a bar and old again after it.

## What cargo's own cleanups remove, and what `cargo-sweep` reads

- Cargo's garbage collection removes only the global cache.
  `Gc::gc` runs the global cache tracker,
  and its comment says the rest is not built yet,
  "In the future,
  other gc operations go here,
  such as target cleaning" (`src/workspace/gc.rs:282-288`).
  On this machine `cargo clean gc --help` offers one option per global cache
  (source,
  crate,
  index,
  git checkout,
  git clone,
  downloads),
  and no target or build directory option at all.
  So nothing cargo ships today reaches a build directory,
  and `cache.auto-clean-frequency` has nothing to clean there.
- `cargo-sweep` reads the `target_directory` that `cargo metadata` reports
  (`src/main.rs:63-67`,
  `is_cargo_root`),
  which on this machine is the package's `target/`,
  and it judges a unit's age by the **access** time of the files in `.fingerprint/<package>-<hash>/`,
  taking the newest of them
  (`src/fingerprint.rs:109-123`,
  `last_used_time`,
  which calls `accessed()`).
  Two things follow.
  The base is mounted `noatime`,
  so a file that was created and never rewritten has an access time equal to its modification time;
  a file cargo rewrites in place keeps its creation time as its access time,
  which is older than its modification time,
  so the two times agree only for a file written once.
  And a tool judging by access time cannot tell a file read a minute ago from one never read at all.
  Its target directory holds only final artifacts under this machine's configuration,
  so an age bar there removes nothing that costs a rebuild.

## The four ways a deletion inside a build folder breaks something

Two are measured and recorded;
two come from the earlier text's reading of the sources.

1. **A build running while the deletion lands.**
   The measurement record's arm 4:
   a deletion that did not take the lock removed the unit folders of three dependencies
   that the running build had already judged `Fresh`,
   and the build failed with exit 101,
   printing one line each for `zmij`,
   `itoa` and `memchr`,
   of the form `extern location for ... does not exist at <build-dir>/.../out/lib<name>-<unit-hash>.rmeta`,
   which names files rather than sources.
   The next build succeeded.
   The deletion in that arm removed whole unit folders,
   so this failure is not one a unit-granular removal avoids;
   what avoids it is the lock of decision 10.
2. **A build script's output folder gone while its fingerprint stays.**
   Arm 3D:
   cargo does not re-run a build script whose fingerprint still matches,
   so every later build fails with "couldn't find file `<build-dir>/.../out/generated_constant.rs`"
   until that unit's `fingerprint/` folder is deleted.
   Removing a unit whole cannot produce this state,
   because the fingerprint and the outputs leave together:
   in the new layout the unit is one path,
   and in the old layout the fingerprint directory is the first path claimed,
   so a half-claimed unit leaves outputs without a fingerprint,
   which is the state arm 3B measured cargo to rebuild from (`DirtyReason::FreshBuild`).
3. **A tree the wrapper copied from another.**
   The wrapper clones a workspace's build state and keeps every file's time
   (`package/git-policy/cli/src/native/repair/package_repair_tree_clone.rs:1-20`,
   "modes and times kept",
   and its reason:
   "Cargo decides what is fresh from file times,
   so the clone keeps them").
   It sets mode and times on each file it places (`package_repair_tree_clone_placing.rs:91-100`),
   and only modes on directories (`package_repair_tree_clone_walk.rs:230-257`),
   so a copy's files carry the origin's modification times and the copy's status-change and birth times,
   and a copy's directories carry the copy's own times.
   The copy's units are usable in the new workspace as far as the wrapper's own record goes,
   which says the state "is reused by the new worktree's registry and git dependencies"
   and does not say that every unit of the origin validates in the copy;
   cargo hashes a path source relative to the workspace root
   (`src/workspace/source_id.rs:562-579`,
   called from `hash_metadata`,
   `src/compiler/build_runner/compilation_files.rs:974-980`),
   which is why a copy's unit hashes are the origin's.
   An age bar run over such a copy deletes exactly the units the copy was made to keep,
   at the first pass after the copy,
   and nothing tells the person who made it.
   The second-pass read of `0.1.5-alpha.20` found the neighbouring case for whole trees:
   a copy's lead can still name a file inside its origin.
4. **A test binary a runner is about to start.**
   `cargo nextest` lists the test executables and then starts them,
   holding no build lock between runs,
   and the cleaner's process scan sees only what is held now.
   The plan names this exposure and what protects it today:
   "Readers that do not take the lock (a test runner executing a binary from `deps/`,
   nextest) are protected only by the grace period and by sweeping older-compiler units"
   (`doc/planning/lean-build-dirs.md:1089-1094`),
   and both planners keep every unit invoked within the seven-day grace
   (`lean_sweep_plan.rs:81-85`,
   `lean_size_caps.rs:120-127`).
   The crate's README records the measured failure:
   26 of 30 tests passed and four failed,
   each with `[double-spawn] failed to exec ... No such file or directory`,
   when a build relinked the binaries under a run.

A removal of one unit,
under the profile's lock,
with a process scan,
answers 1 through the lock of decision 10 and 2 through the unit granularity of decision 1.
It answers 3 only if something else keeps a fresh copy's units (decisions 5,
2 and 4),
and 4 only by luck of timing,
unless the unit's hash file was touched by the build that listed the binaries (decision 5 B)
or the bar is longer than the gap between a test binary's last build and its next run (decision 7).

## What the cleaner already has

`cargo-shadow lean` is the tool,
and it already holds most of what this proposal needs:

- **A reader of units** in both layouts,
  which yields each unit's paths,
  the compiler recorded in its fingerprint,
  and the time of its last write
  (`package/cargo-shadow/cli/src/lean_unit_reader.rs`).
  The `rustc` field is a 64-bit hash;
  a reader must keep it as text,
  because `15734891128331254522` does not survive a JavaScript number
  (the earlier text's first attempt lost every unit to that,
  and reported 1,729 unreadable units in four trees).
- **A planner interface** with two implementations,
  the older-compiler sweep and the size caps
  (`lean_sweep_plan.rs`,
  `lean_size_caps.rs`),
  driven by one loop over the profile directories
  (`sweep_and_cap` in `lean_run_steps.rs:91-175`).
  An age bar is one more planner in that loop.
  Both existing planners read a unit's `invoked` time already,
  against the seven-day grace
  (`lean_sweep_plan.rs:81-85`,
  `lean_size_caps.rs:120-127`);
  what the tool lacks is a planner whose rule is an age alone.
- **A lock probe** that opens every one of `.cargo-build-lock`,
  `.cargo-artifact-lock` and `.cargo-lock` that exists in the profile directory,
  takes each exclusively and without waiting,
  and refuses a directory that is busy,
  has a waiter queued in `/proc/locks`,
  cannot be locked,
  or has none of the three
  (`lean_lock_probe.rs:48-53` and `:150-200`;
  `lean_guard.rs:103-142`).
  In a host build tree only `.cargo-build-lock` exists
  (the listing of the example tree's `debug/`,
  under the section on a copied tree),
  so what protects a host tree is the build lock,
  and the other two names protect a profile directory under a target directory.
- **A process scan** over `/proc`,
  by path,
  by resolved path,
  and by device and inode across mount namespaces
  (`lean_proc_scan.rs`).
- **A removal protocol** that classifies,
  takes the locks,
  classifies again under them,
  claims each path into a trash directory by an atomic rename that never replaces,
  re-checks device and inode,
  releases the locks,
  and only then deletes,
  with the trash swept at the start of the next pass
  (`lean_unit_removal.rs:320-412`,
  `lean_removal/`).
  The guard is held across the second read,
  the trash sweep and every claim,
  and dropped before the deletes (`lean_unit_removal.rs:349-379`).
- **A report** that says,
  per removal,
  which unit,
  how many paths,
  which compiler,
  the time of its last invocation,
  the rule that removed it,
  and the proof
  (the locks taken,
  the waiter check,
  the process scan),
  one line per removal to standard error,
  and therefore into the service's journal
  (`lean_unit_removal.rs`,
  `lean_run_report.rs`).
- **A recorded position** so a long pass continues where it stopped,
  and a skipped directory is part of what a pass judged,
  so it is retried only when the cycle comes round to it again
  (`lean_progress.rs`;
  `lean_run/mechanism_dispatch.rs:114-146`,
  where `judged` counts every profile directory the loop passed).
  A dry run never moves it.

What it does not have:
any planner that removes by an age alone,
any option that names a bar,
and any record of a pass that outlives the journal entry.

## A bar's removals, measured

Three samples,
each read with `read-units-and-ages.ts`,
which enumerates trees,
profile directories and units,
exactly as `lean_unit_reader.rs` and `lean_build_trees.rs` do,
reads the `rustc` field from the first JSON file of each unit's fingerprint directory,
takes the unit's time from `invoked.timestamp` when it exists and from that JSON otherwise,
and sums each path's allocated blocks (`st_blocks` times 512),
counting a hardlinked inode once per scan.
The script and the three summaries it wrote stand in
`doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age-figures/`,
beside the hand-made base's summary.
They are one-time readings of 2026-11-28 and this revision did not repeat them:
its own rules forbid reading inside the build folder,
so what can be repeated is the script,
not the numbers.
The script was checked against the tool itself before it was used:
over one hand-made build base (two compiler groups,
one unit of each,
a hardlinked pair of files,
an old incremental directory,
one new-layout unit) the tool's own dry run printed `would remove 1 units and 1 incremental directories (0.07 GiB)`,
and the script reported 52,674,560 bytes of unit and 21,067,776 bytes of incremental state,
which is the same 0.07 GiB with the same two entries.
The tool was pointed at that base by a `CARGO_HOME` of the earlier round's own,
never at the real one.

Every scan ran in its own `systemd-run --user --scope --slice=agent-work.slice`,
at `IOWeight=1`,
`CPUQuota` at most 100 percent,
under `nice` and `ionice --class=idle`,
with a wall-clock budget inside the script and `RuntimeMaxSec` around it.
No tree outside the named samples was read,
and nothing was deleted.

Two figures carry a caveat that applies wherever they appear in this page.

- **A tree "written to within a day"** is the script's own measure:
  the newest modification time of the tree directory,
  its profile directories,
  the directories inside a profile,
  and every unit's fingerprint directory,
  within a day of the scan
  (`read-units-and-ages.ts:341-381`).
  It reads directory times as well as file times,
  and a copied tree's directories are made by the copy,
  so **a copy counts as written today although its units may be a week old**.
  The measure says a directory was made or written,
  never that a build ran there.
  Every figure that names such a tree carries this caveat at the figure.
- **A GiB figure** is allocated bytes of the paths named,
  counted once per inode within a sample,
  not the disk a deletion frees.
  Where trees share extents (a snapshot or a reflink copy),
  deleting one tree's copy frees nothing,
  and the figure overstates the disk that comes back.
  The plan's own measurement of the host base found 247 GiB exclusive of 1,251 GiB in the first 770 trees,
  taken with `btrfs filesystem du` before this base was a ZFS dataset
  (`doc/planning/lean-build-dirs.md`,
  the paragraph on what a pass frees);
  whether a ZFS dataset's block cloning shares extents the same way was not measured,
  and no snapshot of this dataset was listed.

### Sample 1: two shard buckets of the whole folder

The sample is every tree under the shard directories `00` and `01` of both layouts:
`/home/user/.cargo/build/00`,
`/home/user/.cargo/build/01`,
and the `00` and `01` shards of every toolchain folder.
A shard is the first two hex digits of the workspace key,
so a shard is a hash bucket over workspace paths and not a choice by size or age,
and the choice of the first two buckets is arbitrary.
147 trees of the folder's 16,800,
one bucket and nothing beside it to estimate a spread,
holding 70 profile directories,
read in 34 s on 2026-11-28T20:32:06-05:00.
That sample holds **30,031 units and 27.00 GiB of unit bytes**,
and 225 incremental directories of 2.51 GiB.
By layout:
29,665 units and 26.80 GiB of them are in the trees of Cargo's own template,
257 units and 0.12 GiB under `toolchain/nightly-2026-11-16/`,
and 109 units and 0.07 GiB under `toolchain/nightly-2026-11-28/`.

What a bar removes over those units:

- **One day:**
  removes 28,819 units,
  25.48 GiB.
  Keeps 1,212 units,
  1.51 GiB.
- **Three days:**
  removes 26,610 units,
  23.52 GiB.
  Keeps 3,421 units,
  3.48 GiB.
- **Seven days:**
  removes 23,560 units,
  20.58 GiB.
  Keeps 6,471 units,
  6.41 GiB.
- **Thirty days:**
  removes nothing,
  at this folder's ages.

23 of the 147 trees were written to within a day by the directory measure,
and a copy counts in that number.
Of the units a one-day bar removes,
5,861 units and 5.49 GiB sit in 6 of those 23 trees.
At three days the same 5,861 units and 5.49 GiB sit in the same 6 trees;
at seven days,
5,495 units and 5.23 GiB sit in 5 of them.
Which of those trees are copies was not measured,
and the tree this page's own example stands on,
`00/9f3e5b99417829`,
is one tree of this sample and is a copy (see "A copied tree,
and the tree this page stands on").

### Sample 2: every tree of the toolchain this machine pinned on 2026-11-28

All 79 trees under `toolchain/nightly-2026-11-28/`,
38 of them holding a profile directory,
43 profile directories among them,
read in 20 s on 2026-11-28T20:33:02-05:00:
**13,086 units,
12.96 GiB of unit bytes**,
445 incremental directories of 26.92 GiB,
and 10 units whose fingerprint the round could not read.

A bar of one,
three,
seven or thirty days removes **nothing** here.
That sample was taken on the first day of that toolchain's folder;
the same folder held 133 trees at the 2026-11-29 reading,
and none of those was scanned.
Every unit in this folder is younger than a day,
because mechanism A gave this toolchain a folder of its own when it was pinned on 2026-11-28.
That is a first-day fact and not a steady state:
once this toolchain has been pinned for longer than a bar,
this folder will hold units older than it,
and what the bar removes there has not been measured.

### Sample 3: the trees the previous toolchain was actually built into

The 479 trees under `toolchain/nightly-2026-11-16/` that hold a profile directory,
out of the 12,486 in that folder,
read in 5 min 20 s on 2026-11-28T20:34:14-05:00:
566 profile directories,
**155,304 units,
175.42 GiB of unit bytes**,
2,480 incremental directories of 20.52 GiB,
and 624 units whose fingerprint could not be read
(a JSON whose first field is not the `rustc` number this reader looks for,
or a directory it could not open).

What a bar removes over those units:

- **One day:**
  removes 132,030 units,
  147.03 GiB.
  Keeps 23,274 units,
  28.39 GiB.
- **Three days:**
  removes 10,277 units,
  10.39 GiB.
  Keeps 145,027 units,
  165.03 GiB.
- **Seven days:**
  removes 6,705 units,
  7.27 GiB.
  Keeps 148,599 units,
  168.15 GiB.
- **Thirty days:**
  removes nothing.

Thirty days is a row of that table and not an option of decision 7;
it removes nothing in either sample,
so no option needs it.

82 of the 479 trees were written to within a day by the directory measure,
and a copy counts in that number.
Of the units a one-day bar removes,
7,377 units and 5.25 GiB sit in 39 of those 82 trees,
and at three days or beyond,
none of **this** sample's removed units is in a tree written within a day.
That is false for sample 1,
where 5,861 units and 5.49 GiB of the three-day removals sit in 6 such trees.

### What the three samples are, and what they are not

- **Share of the folder's trees:**
  the denominator is 16,800,
  the reading the samples were taken from,
  and the folder held 17,174 at the next one;
  sample 1 is 147 of those trees (0.88 percent),
  sample 2 is 79 (0.47 percent),
  sample 3 is 479 (2.85 percent),
  and the three together are 705 (4.2 percent).
- **Share of the folder's bytes:**
  the three samples' unit bytes are 215.38 GiB,
  which is 6.6 percent of the 3,276.8 GiB the dataset reported used.
  That 3,276.8 GiB is 3.2 TiB times 1024,
  and 3.2 TiB is a rounded `df` reading,
  so the share is good to about a tenth of a point at best.
  The denominator also holds incremental state,
  final artifacts under target directories,
  and the lock files,
  so the share of the folder's *unit* bytes that the samples cover was not measured.
- **The samples overlap.**
  Sample 1 reads the `00` and `01` shards of every toolchain folder,
  and samples 2 and 3 read their toolchain folders whole,
  so those two samples' shards 00 and 01 are inside sample 1 as well.
  The layout split on this page sizes that overlap at 257 + 109 units,
  0.12 + 0.07 GiB,
  so the 215.38 GiB double-counts at most 0.19 GiB.
  How many trees the three share was not counted.
- **What cannot be said from them:**
  what a bar would remove from the folder.
  No scan covered the folder,
  sample 1 is one hash bucket with nothing beside it to estimate a spread,
  and scaling a single bucket up to 16,800 trees is arithmetic this page will not do,
  because one bucket says nothing about the other buckets' ages,
  their compilers,
  or their shares of copied trees.
  What the samples do say is what each bar removes inside each of three named sets of trees,
  and those are the figures every statement about the bars in this page uses.
- **What the samples do not say either:**
  what a removed unit costs to rebuild in the tree it left.
  The only rebuild figures are the measurement record's toy workspace (factors of 5 to 9 for a dependency cascade,
  27 to 32 for a build whose outputs went and whose fingerprints stayed,
  29 to 35 for the whole cold build of its four crates,
  36 to 41 for one small real crate)
  and its 135-package crate (85 to 103 seconds cold against about a third of a second warm,
  both cold builds having waited on another session's package-cache lock).
- **One comparison the samples make:**
  inside sample 3,
  a one-day bar removes 147.03 GiB,
  a three-day bar 10.39 GiB and a seven-day bar 7.27 GiB,
  and inside sample 1 they remove 25.48,
  23.52 and 20.58 GiB.
  Those are the yields of the bars in those two sets of trees.
  A yield is not a benefit:
  nothing measured says what the removed units would have been used for.
- **How `lean`'s own sweep compares:**
  the earlier round's script applies one sample-wide sweep rule:
  keep the newest compiler of the whole sample,
  remove every older-compiler unit invoked before the seven-day grace
  (`read-units-and-ages.ts:385-406`).
  That is not what the tool does.
  The tool applies the sweep per profile directory,
  keeps that directory's newest compiler group,
  and leaves a directory with one group alone
  (`lean_sweep_plan.rs:59-98`;
  `sweep_and_cap` calls it per profile,
  `lean_run_steps.rs:107-132`).
  The script's rule over sample 3 selects 6,705 units and 7.27 GiB,
  and over sample 1 23,560 units and 20.58 GiB,
  which is the seven-day bar's set in both.
  Nothing here establishes why the two rules coincide in this folder,
  and the tool's own sweep would select no more than the script's and can select less;
  the figure this page prints for "the sweep" is the script's rule applied sample-wide.
- **Incremental state** is not part of a unit and is left out of every bar figure in this page:
  20.52 GiB in sample 3,
  26.92 GiB in sample 2,
  2.51 GiB in sample 1.
  A fresh build never refreshes it,
  so a bar over units cannot bound it.

## A copied tree, and the tree this page stands on

The first text of this page said that "this round found no timestamp in a build tree that says when the tree was made",
and used tree `/home/user/.cargo/build/00/9f3e5b99417829` as its example of "a tree in daily use",
written to within 0.7 days,
with all of its 1,857 units older than a day.
The sentence is wrong,
and the example is failure 3 and not a tree in daily use.

What I listed and `stat`ed,
read-only,
inside that one tree,
on 2026-11-28 between 21:53:38-05:00 and 21:54:51-05:00,
with `ls -la --time-style=full-iso` and `stat`:

- The tree's own directory:
  modification time 2026-11-28 03:30:44.293614955,
  status-change time 03:30:47.468606265,
  birth time 03:30:44.099615486.
  The tree was made at 03:30:44 that morning.
- `CACHEDIR.TAG`:
  modification time 2026-11-17 17:02:45.396012001,
  status-change and birth times 2026-11-28 03:30:44.293614955.
  A file created that morning carrying a modification time eleven days older.
- `debug/`:
  directories `build`,
  `incremental`,
  and `.cargo-build-lock`,
  with `build` at 03:30:47.430606369 holding 355 package directories.
- `debug/build`'s newest entry is `i-slint-backend-selector` at 03:30:44.693613860,
  and its oldest is `ab_glyph` at 03:30:44.099615486:
  three tenths of a second span the 355 package directories.
- One unit,
  `debug/build/zerovec/3f903e32025e6326`:
  its `fingerprint/` directory at 03:30:45.628611300,
  holding `dep-lib-zerovec`,
  `invoked.timestamp`,
  `lib-zerovec`,
  `lib-zerovec.json` and `output-lib-zerovec`,
  every one of them with a modification time between 2026-11-19 12:18:19.380107068 and 12:18:19.869104241,
  and with status-change and birth times of 2026-11-28 03:30:45.628611300.

So the files carry the modification times of a build made on 2026-11-19,
and the copies' own status-change and birth times.
That is what the wrapper's clone produces:
it sets mode and times on each file it places (`package_repair_tree_clone_placing.rs:91-100`),
and only modes on directories (`package_repair_tree_clone_walk.rs:230-257`),
so the directories of a clone are as new as the clone.
The tree is a clone made about seventeen hours before the scan,
from an origin built on 2026-11-19.
Two consequences:

- **The tree this page uses as its example is a copy,
  and its units are nine days old at the scan.**
  A one-day,
  three-day and seven-day bar all remove its units at the first pass after the copy,
  which is failure 3 of the four,
  not a tree in daily use.
  Every example in this page that names that tree says what it is.
- **The directory measure of "written to within a day" counts copies**,
  because a copy's directories carry the copy's time.
  So sample 1's 23 trees and sample 3's 82 trees include copies,
  and the units such a figure attributes to "trees written to within a day" may be as old as the origin.

Is there a timestamp in a build tree that says when the tree was made?
The tree directory's own birth time says when any tree was made,
copied or not,
and the example tree's is 2026-11-28 03:30:44.099615486.
What is special about a copy is the relation between the times:
its files' status-change and birth times are the copy's,
while their modification times are the origin's.
No tool can set a status-change time,
so the two read together tell a copy from a build that ran.
That is what decision 6 offers.

## The decisions, in the order they must be answered

Each decision states what it needs from the ones before it,
its options with how each works,
what each changes for good,
what each gives up,
a concrete example from this machine,
pros and cons,
and a ranking whose every adjacent pair says why.
Ranking is by what an option delivers for this machine's workload:
a dozen rounds building at once in worktrees of their own,
many trees copied from another,
and a folder of 3.2 TiB that a person commits inside.
Where the measurements cannot order two options,
the ranking says so instead of ordering them.
A cost of building an option is stated where it belongs and is never the reason for a rank.

### 1. When a removal happens, what does it take with it

This decision needs nothing from the ones before it,
and decision 9's options change nothing in it.
It is about the object a bar removes,
and it says nothing about trees:
whether the tree rule the tool already has stays is decision 2.

#### A. One unit, whole, in both layouts

**How it works.**
A unit's fingerprint directory,
its `out/` directory and its `run/` directory leave together in the new layout;
in the old layout its `.fingerprint/<package>-<hash>/` directory,
its `build/<package>-<hash>/` directory and every `deps/<name>-<hash>.*` file with the same hash leave together.
`lean`'s reader already returns exactly those paths per unit,
and its removal already claims every path of a unit into the trash under one lock
(`claim_all`,
`lean_unit_removal.rs:189-308`;
the claim is one atomic rename per path that never replaces,
`lean_removal/claim_into_trash.rs:128-160`).
**What it changes for good.**
A unit is the smallest thing cargo can rebuild alone,
and its two halves never separate,
so failure 2 cannot be produced by a removal at all.
**What it gives up.**
Nothing a rebuild cannot restore:
the cost of any wrong removal is one unit's compile and the units above it,
and a unit is smaller than most of the space a pass wants back.
**Example from this machine.**
The 1,857 units of tree `00/9f3e5b99417829` are 1,857 removals of one path each in the new layout;
removing one takes one claim.
A claim that the deletion then cannot finish is reported rather than silently split
(`Refusal::PartlyRemoved`,
`lean_unit_removal.rs:385-407`),
and in the new layout that means the one path the claim moved:
a new-layout unit cannot be half claimed,
because it is one path.
**Pros.**
It is what the owner asked for,
in both layouts the folder actually holds,
and the protocol already exists with its proof in its own log lines.
**Cons.**
A unit is smaller than most of the space:
in sample 3 the largest single unit is a fraction of the 175.42 GiB,
so a pass moves many thousands of entries,
each with a claim and a log line.

#### B. A whole tree, when the tree's newest entry is older than the bar

**How it works.**
Remove the tree directory when the tree,
not a unit,
is older than the bar.
An age bar could call the tree pass with a bar in place of its idle period.
**What it changes for good.**
The removal is one claim per tree and the report is one line per tree.
**What it gives up.**
The cache of every unit in that tree,
including the ones a build used this morning,
and the tree pass's rule that a tree whose workspace exists is kept
(which is asked after its retired-toolchain arm,
decision 2).
**Example from this machine.**
Sample 1's 147 trees hold 27.00 GiB in units,
and 46 of them hold a unit older than a day
(that 46 is the earlier round's script's set of trees holding an old unit,
which is not the same set as the trees this rule removes).
Under the rule as stated,
a tree is removed only when its newest entry is older than the bar,
so the 6 trees of sample 1 that were written to within a day and hold 5,861 of the units a one-day bar removes (5.49 GiB) are spared,
and the most this rule takes of sample 1's units is 25.48 GiB minus those 5.49 GiB,
which is 19.99 GiB.
That 19.99 GiB is an upper bound read off this page's own figures,
and not a measurement of the tool's `last_activity`,
which reads each unit's fingerprint directory too and can only spare more trees.
Beyond the age,
the rule can take no unit younger than the bar.
Which of those trees have live workspaces is not in the sample.
**Pros.**
Cheap in claims and in log lines.
**Cons.**
It contradicts the owner's words,
removes units a build would have used,
and replaces the tree pass's evidence rules with a directory timestamp that a copy also moves.

**Ranking:
A > B**,
because:

- A over B:
  A removes what the owner named and keeps every unit a build still used under decision 5 B,
  which is the reading this page recommends,
  while B would remove,
  under its own rule,
  at most 19.99 GiB of sample 1's 27.00 GiB,
  which is less than A's 25.48 GiB and so is not a byte gain at all,
  and it reaches units whose own times are within the bar through the tree's older ones;
  under decision 5 A the two keep the same units,
  so A's advantage there is the object the owner named and not a byte;
  B's saving is claims and log lines,
  a cost stated and not a reason for the rank.

### 2. Does the cleanup keep the tree rule it ships

The tree rule is the part of `lean` that removes a whole tree,
and it is what removes the trees named in the section above,
"The removal already shipped,
that the owner has not been told of".
The owner's answer of 2026-11-28 leaves its fate open in so many words
("Whether the cleanup service keeps its other rule for build trees,
a worktree gone and seven idle days,
beside removal by age").
This decision needs nothing from decision 1,
and decision 3 assumes an answer to it,
because a bar's planner and the tree rule are two rules over the same bytes.

#### A. Keep the tree rule as it ships

**How it works.**
A tree is removed whole when its own newest write is seven days old and one of three things holds:
the dated nightly it is filed under is one no checkout pins,
its workspace is gone,
or nothing identifies it
(`qualifies`,
`package/cargo-shadow/cli/src/lean_idle_trees/tree_qualification.rs:102-198`;
seven days for the first two,
`TREE_IDLE_SECONDS`,
`lean_policy.rs:38-41`;
twenty-one days for the third,
`UNIDENTIFIED_TREE_IDLE_SECONDS`,
`lean_policy.rs:43-48`).
The retired-toolchain test is asked first,
before the test that keeps a tree whose workspace exists,
so it decides alone for a tree under a retired nightly.
The removal takes the tree's profile directories' locks,
reads the tree's activity again under them,
scans every process,
claims the tree into a trash directory and deletes it
(`collect_one`,
`package/cargo-shadow/cli/src/lean_idle_trees/qualified_tree_removal.rs:75-191`),
and a tree that has a profile directory holding no Cargo lock file is skipped rather than removed
(`profile_without_a_lock_file`,
`package/cargo-shadow/cli/src/lean_build_trees/profile_directories.rs:193-207`).
**What it changes for good.**
Nothing;
this is the rule the tool runs today.
**What it gives up.**
The units of a live workspace whose nightly has moved on.
That is today's 12,514 trees under `nightly-2026-11-16` and 133 under `nightly-2026-11-28`,
the day the last pin of each moves.
What it costs a build is smaller than it looks,
and one part of it is no longer a cold tree at all:
a checkout that moves to a new nightly builds into that nightly's own folder,
so the units left under the old one are not read by any ordinary build again;
but a build that names the retired nightly explicitly,
as `cargo +nightly-2026-11-16` does,
meets a toolchain rustup no longer has,
because the toolchains step of the same pass uninstalls it at the first run after the last pin leaves
(see the first screen).
**Example from this machine.**
At 2026-11-29T07:27:52-05:00 seven of this repository's 23 checkouts pin `nightly-2026-11-16` and one pins `nightly-2026-11-28`,
so neither folder is retired and nothing goes.
The reading at 2026-11-29T05:53:59-05:00 found **at most 144** of the 12,514 already past seven days by the tree's own directories;
the tool's own activity measure reads more timestamps than the counting script did,
so the pass finds at most that many idle.
Those go at the first pass after the last pin moves,
and the rest within seven days of their own last writes.
**Pros.**
It is written,
tested and reported already,
it is the only rule in the tool that removes a tree at all,
and after a nightly moves it removes bytes no ordinary build will read.
**Cons.**
It removes a live workspace's tree,
which is not what the rest of the tool does;
its clock is armed by an ordinary act,
a checkout moving to a new nightly,
and nothing in the journal or the report distinguishes that removal from a workspace that is gone.

#### B. Keep the tree rule, without its retired-toolchain arm

**How it works.**
The same rule with the first arm removed:
a tree goes when its workspace is gone (seven days) or nothing identifies it (twenty-one days),
and a tree under a nightly nothing pins stays while its workspace exists.
Its units are then reached only by the units pass,
and a tree that holds nothing but a ledger holds no units at all.
**What it changes for good.**
A checkout moving to a new nightly no longer arms a removal of its old tree,
so the tool removes a tree only for a workspace that is really gone.
**What it gives up.**
Everything the retired arm removes and no other arm does:
the 12,514 trees under `nightly-2026-11-16`,
12,035 of them holding nothing but the ledger,
and the 133 under `nightly-2026-11-28` with 43 ledger-only,
stay while their workspaces exist.
**The toolchain step of the same pass is not part of this option and still runs**:
`rustup toolchain uninstall` takes that nightly at the first run after the last pin leaves,
so what B keeps is the trees,
not the toolchain,
and a build that names the retired nightly finds nothing to build with.
What B keeps is bytes and directories nothing ordinary reads again,
and no rule of the tree pass bounds them.
The units pass reaches the built one only once a bar exists (decision 3).
**Example from this machine.**
The 479 built trees of sample 3 hold 175.42 GiB of units;
under A those leave within seven days of the last pin moving,
under B they stay as long as their workspaces do,
which for the checkouts that exist (23 at 2026-11-29T07:27:52-05:00) is until each checkout is removed from this repository,
unless a bar removes their units first.
**Pros.**
It keeps the tree pass's evidence rule for a tree whose nightly is not yet unpinned,
and it is the only option here that removes a tree only when the workspace it names is really gone.
**Cons.**
The folder keeps one nightly's worth of dead trees per nightly that any checkout has left behind,
which is 12,647 trees at this reading,
and nothing says when they go.

#### C. Drop the tree rule, and let the units pass be the only rule

**How it works.**
Delete the tree rule.
A tree is never removed whole;
the units pass empties a tree whose workspace is gone,
and the tree's directories and its ledger file stay.
**What it changes for good.**
Nothing in the tool can remove a tree at all,
so no reading of a workspace,
a ledger or a toolchain stands between a person's folder and a deletion.
**What it gives up.**
Every tree whose workspace is gone,
and the directories of every ledger-only tree,
because the units pass needs a profile directory and a lock file and a ledger-only tree has neither.
At this reading that is 12,035 ledger-only trees under `nightly-2026-11-16`,
43 under `nightly-2026-11-28`,
40 under `nightly-2026-11-29`,
and every empty tree any finished work leaves behind.
**Example from this machine.**
A round's worktree that is removed leaves its tree in the folder;
today the tree rule removes it seven days later once its workspace is confirmed gone,
and under C it stays,
with its ledger,
and nothing reports it.
**Pros.**
The smallest rule surface of the three:
nothing decides about a tree,
so nothing can decide wrongly about one.
**Cons.**
The folder keeps everything,
which is the state the owner suspended a rule over;
and a tree that is emptied by the units pass is a directory tree with a ledger and nothing else,
which grows the 17,174 trees and the inode count without bound.

**Ranking:
A > B > C**,
because:

- A over B:
  A removes the bytes a nightly move leaves behind,
  which no ordinary build in this repository reads again,
  where B keeps 12,647 trees and sample 3's 175.42 GiB until each checkout is removed,
  or until a bar removes their units if decision 3 answers A;
  A's cost is that a build naming a retired nightly finds no toolchain,
  which no checkout's pin does.
- B over C:
  B removes every tree C removes,
  and the trees whose workspace is gone as well,
  so C's only gain is that no rule reads a workspace at all,
  which leaves every empty and ledger-only tree in the folder for good.

### 3. Is there an age rule at all, and what becomes of the sweep and the caps

This decision needs decision 1,
because a planner's object is what decision 1 chose,
and it assumes decision 2's answer about the tree rule,
because a tree rule and a bar can reach the same bytes.
It is asked before the bar's number (decision 7),
because a number for a rule that does not exist is not a question yet.

#### A. The age bar is a third planner in the units pass

**How it works.**
`OlderCompilerSweep` and `SizeCap` already run in one loop over the same profile directories
(`sweep_and_cap`,
`package/cargo-shadow/cli/src/lean_run_steps.rs:91-175`).
An age planner runs between them:
after the sweep,
before the cap,
so the cap sizes what the bar leaves.
The two calls it would sit beside are in the loop's body,
the sweep first and the cap second
(`package/cargo-shadow/cli/src/lean_run_steps.rs:106-132`),
**What it changes for good.**
One pass,
one protocol,
one recorded position,
and the bar and the sweep answer different questions on the same directory:
the sweep removes units of a compiler the directory no longer uses,
and the bar removes units nothing has used for a bar.
**What it gives up.**
One more planner per profile directory.
What that costs is known from the code and is not a lock cycle for every directory:
`apply_removals` plans before it takes any lock and returns when the plan is empty
(`lean_unit_removal.rs:332-345`),
so a planner that removes nothing in a directory costs no lock there
(two lock cycles per directory is an upper bound,
not the count);
what every planner always costs is one lock-free read of the profile directory's unit list
(`read_profile`),
and the cap also sizes every unit's bytes on top of that.
**Example from this machine.**
Sample 3:
the earlier round's script's sweep rule selects 6,705 units (7.27 GiB) and a seven-day bar selects the same 6,705;
a one-day bar selects 132,030,
of which the script's rule would keep 125,325.
Sample 2:
neither selects anything.
**Pros.**
The sweep keeps working where it is the only rule that does,
which for units is never on these samples but for incremental directories is real (decision 11),
and the bar covers what the sweep cannot reach (a folder whose compiler has not changed in a month).
**Cons.**
The units pass grows by a planner and by one more read of every unit's fingerprint head per profile directory.

#### B. The bar replaces the older-compiler sweep

**How it works.**
One rule in the units pass:
remove by age,
whatever compiler wrote the unit,
and keep the size caps.
The sweep is deleted.
**What it changes for good.**
One rule to read in the log,
and one number to explain.
**What it gives up.**
The one thing the sweep removes that a bar over units does not:
the incremental directories written before the newest compiler's first unit
(`lean_sweep_plan.rs:87-92`).
Its unit set is already inside a bar's.
The sweep removes a unit of an older compiler only when that unit was invoked more than seven days ago
(`lean_sweep_plan.rs:81-86`),
so on one reading of a unit's time every bar this page offers (one,
three or seven days) removes every unit the sweep would,
at the same time or earlier.
Sample 3 shows it:
a seven-day bar selects exactly the 6,705 units the sweep's own rule selects.
It also stops reading the `rustc` field of the fingerprint,
which the sweep uses and the cap does not.
**Example from this machine.**
The 479 built trees under `toolchain/nightly-2026-11-16/` hold the units the sweep would remove after a toolchain change;
the bar over those same directories removes what is old instead,
which on sample 3 at one day is a larger set (132,030 units against 6,705).
**Pros.**
Fewer rules,
and one number instead of two.
**Cons.**
It deletes a rule that still removes something (incremental state) and keeps one that needs its number re-chosen at every toolchain change.

#### C. Keep the two rules the units pass has, and add no age bar

**How it works.**
Nothing new in the units pass:
the older-compiler sweep and the size caps stay,
and no planner reads an age.
**What it changes for good.**
Nothing.
**What it gives up.**
Any bound by age.
What does bound a profile directory today is one cap per profile directory,
24 GiB in a host tree and 12 GiB in a checkout's own `target/`
(`HOST_PROFILE_CAP_BYTES` and `IN_TREE_PROFILE_CAP_BYTES`,
`lean_policy.rs:70-92`),
and the sweep,
which reaches a directory only after its compiler changes.
Legacy trees are not the gap an earlier text of this page said they were:
`unit_profiles` lists the profile directories of every tree `list_trees` returns,
both layouts,
legacy included (`lean_run/unit_profile_listing.rs:44-65`),
so the sweep and the 24 GiB host cap judge them,
and sample 1 holds 29,665 of its 30,031 units in such trees.
The gap is that a cap bounds one profile directory and nothing bounds the count of them.
**Example from this machine.**
Neither of these rules has finished a pass over this folder.
The only runs this page has any record of are the dry run the owner's record names,
whose mechanisms reached the container images and no run record and no toolchain
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1828-1838`),
and the first run of 2026-11-07 the tool's own doc measures,
whose units pass reached about 700 of several thousand profile directories in 40 minutes
(`lean_run/mechanisms_and_options.rs:66-73`).
So the 3.2 TiB is not evidence that these two rules were tried and left it;
it is what the folder is with nothing having run over all of it.
The tool's dry run over the earlier round's fixture base removed nothing under the caps.
**Pros.**
No new rule at all.
**Cons.**
A folder of 17,174 trees grows by every build in every live workspace that stays under its cap,
and nothing in these two rules is a bound on the count of directories.

**Ranking:
A > C > B**,
because:

- A over C:
  A adds the one rule C lacks,
  an age,
  which bounds a folder whose compiler does not change;
  C's cap bounds one profile directory at 24 GiB and its sweep reaches a directory only after a toolchain change,
  and nothing measured says these two rules leave the folder at its present size:
the units pass has never finished here.
- C over B:
  C keeps the sweep,
  and the sweep is the only rule here that removes older-compiler incremental directories,
  26.92 GiB of incremental state in sample 2 alone;
  B trades that for one fewer rule and gains no removal,
  since its bar already removes every unit the sweep would.

**One code reading joins this decision to decision 2.**
A removal by the bar is a rename out of a tree's `build/<package>/` directory,
and the tree pass reads a tree's idleness as the newest write among the tree directory,
its profile directories,
the directories inside a profile,
and the entries of every unit's fingerprint directory
(`last_activity`,
`package/cargo-shadow/cli/src/lean_build_trees.rs:261-292`).
A rename moves the mtime of the directory it leaves,
so a tree the bar has just emptied reads as written at that moment,
and the tree pass's retired and workspace-gone arms then wait a further idle period before they look at it again.
That is a delay of at most one idle period and not a wrong removal,
and it is the one way these two decisions touch the same bytes.
The sweep and the caps already have that effect;
the bar would have it for most units.

### 4. Does the age rule reach each checkout's own `target/` directory

The units pass does not read one list of directories but two.
`unit_profiles` returns the profile directories of the shared build folder
and,
before them,
the profile directories of every checkout's own `target/` directory,
each with the cap that applies to it
(`package/cargo-shadow/cli/src/lean_run/unit_profile_listing.rs:44-65`;
12 GiB in a checkout,
24 GiB in the shared folder,
`lean_policy.rs:70-92`).
A third planner in `sweep_and_cap` (decision 3 A) reaches every one of those directories,
container-built ones included.
The owner's words name "cargo's build folder",
and no earlier text of this page asked whether the bar should reach the checkouts too.

#### A. The bar reaches only the shared build folder

**How it works.**
The age planner is given the profile directories of the shared folder alone;
the checkouts' own `target/` directories keep the sweep and their 12 GiB cap,
as today.
**What it changes for good.**
A deletion by age stays outside the working trees a person commits in,
and the rule applies where the 3.2 TiB sits and where the owner's words point.
**What it gives up.**
A bound by age on the checkouts' directories.
They are bounded per profile directory at 12 GiB and nothing bounds their count:
this repository has 23 checkouts at 2026-11-29T07:27:52-05:00,
so up to about 276 GiB if every one of them sat at its cap.
Whether any of them does was not measured.
**Example from this machine.**
The largest in-tree profile directory the cap was set from held 7.35 GiB in 2026-11-07
(`package/nested-wayland-session/cli/target/debug`,
`lean_policy.rs:72-79`),
which is under the 12 GiB cap,
so the cap evicts nothing there today.
**Pros.**
The rule is spent where the bytes are,
and a person's own working tree is never touched by it.
**Cons.**
A checkout's `target/` can sit just under 12 GiB for every checkout and no age rule sees it.

#### B. The bar reaches both

**How it works.**
The age planner is given every directory `unit_profiles` returns:
the checkouts' `target/` directories and the shared folder,
each judged by the bar and then by its own cap.
**What it changes for good.**
One rule bounds every profile directory a build writes,
wherever it is.
**What it gives up.**
A deletion inside a checkout's working tree,
where the build it could strand is the person's own `cargo build` in that checkout.
The lock is the same file name,
so a cooperating build is still excluded (decision 10),
but a build that bypasses the shadow's configuration writes no `mtime-on-use` touch,
so under decision 5 B its units keep their build times there and the age reads "last built" (the unsafe direction).
**Example from this machine.**
This repository's checkouts (23 at 2026-11-29T07:27:52-05:00) each hold a `target/` directory;
none was counted or sized in this work,
so what this option would remove today is unknown.
**Pros.**
No profile directory a build writes is outside a bound by age.
**Cons.**
It puts the rule inside directories a person works in,
and its object was never measured.

**Ranking:
not ordered.**
Every sample this page has counts the shared build folder and nothing else;
none counted a checkout's `target/` directory,
its units or its ages,
so what B would remove on this machine is unknown,
and what A gives up is a set of directories whose size was not measured either.
The owner's words name the build folder,
which is A;
answering B is a departure from them,
and the departure is what this question asks about.

### 5. Does the age read a unit's last build or its last use

This decision fixes the timestamp every later decision measures.

#### A. The unit's own last write, as cargo leaves it

**How it works.**
Read the modification time of `invoked.timestamp` where cargo wrote one,
and of the first `*.json` file,
sorted by name,
where it did not,
which is exactly what `lean`'s reader does today
(`compiler_in`,
`package/cargo-shadow/cli/src/lean_unit_reader.rs:147-163`).
No change to cargo's configuration,
no new file written anywhere,
no change to the reader.
**What it changes for good.**
Nothing.
The timestamp means what it means today:
the finish of the last build that wrote the unit,
within a few milliseconds.
**What it gives up.**
"Not used" is not knowable,
so the bar cannot tell a unit a build used an hour ago from one nothing has touched since it was built.
On sample 3 that is 5.25 GiB of units sitting in the 39 trees written to within a day,
and 5.49 GiB in 6 such trees of sample 1,
with the caveat that a copied tree counts among those trees.
**Example from this machine.**
In a tree whose directories are newer than its units,
a one-day bar removes 5.25 GiB of sample 3's units and 5.49 GiB of sample 1's,
and those are floors,
not counts:
the earlier round's measure of "written to within a day" counts a copied tree as written today,
which overstates what was written;
what it understates is the units a build read in a tree that a build also wrote to,
which it cannot see at all.
The `zerovec` unit of the copy at `00/9f3e5b99417829` is the second case:
its fingerprint files are dated 2026-11-19,
so a one-day bar removes it,
and so does a seven-day bar,
although the tree is a copy made on 2026-11-28 and no build has run in it since.
**Pros.**
Reads correctly on every tree of this machine today,
including the 12,514 of the folder's trees that hold nothing but a ledger,
against no configuration and no new file;
the tool already implements it.
**Cons.**
It measures `last built`,
and the owner's words name `not built`,
so in a tree in daily use it removes the units a build used this morning and the build pays for it every day.
It also cannot tell a copy from an untouched original.

#### B. The unit's last use, through cargo's `mtime-on-use` experiment

**How it works.**
Set the `mtime-on-use` experiment for the builds the shadow starts,
and read the modification time of the unit's fingerprint hash file,
`<fingerprint>/<kind>-<name>`,
which is the one file cargo touches on a use
(`src/compiler/fingerprint/mod.rs:2023-2028`).
The experiment has three spellings,
and cargo's book names all three
(`doc/book/src/reference/unstable.md:176-184`):
`-Z mtime-on-use` on the command line,
`unstable.mtime_on_use` in the Cargo configuration,
or the corresponding environment variable.
Only the last two reach every build without changing a command line,
and the configuration spelling reaches every cargo on the machine that reads that file,
not only the shadow's,
where the environment spelling stays with the child the shadow starts,
as `CARGO_BUILD_BUILD_DIR` already does
(`lean_keyed_folder.rs:3-5`).
`-Z mtime-on-use` is an error on a stable toolchain and the configuration flag is ignored there
(`doc/book/src/reference/unstable.md:181-184`),
so a shadow forwarding to a stable toolchain writes nothing under any spelling.
That is not the file `lean`'s reader reads today:
the reader reads `invoked.timestamp`,
or the first `*.json`,
and never the hash file
(`lean_unit_reader.rs:147-163`).
So this option changes the reader in one function,
and both layouts with it,
because both call that one function with the fingerprint directory
(`read_old_layout` at `package/cargo-shadow/cli/src/lean_unit_reader.rs:222-259` passes `.fingerprint/<package>-<hash>`,
`read_new_layout` at `package/cargo-shadow/cli/src/lean_unit_reader.rs:269-311` passes `build/<package>/<hash>/fingerprint`).
Either spelling reads the same directory:
take the newest modification time of the files in the fingerprint directory,
which under the experiment is the hash file a use touched and otherwise is the JSON the build wrote,
or name the hash file by its prefix,
`<kind>-<name>`,
the entry that is neither `.json`,
nor `.timestamp`,
nor `dep-`,
nor `output-`.
The reader keeps reading the `rustc` field from the JSON,
unchanged.
Measured:
a fresh build with the experiment on updates exactly one file,
the unit's fingerprint hash file,
and leaves everything else in the unit alone.
**The first bar after the experiment is switched on reads last build,
not last use.**
Cargo touches that file only when a build runs under the experiment,
so every file already in the folder carries its build's time until a touching build runs.
A unit compiled a week ago and read by a build yesterday is not touched by yesterday's build,
because yesterday's build ran before the experiment existed;
it reads a week old,
and a one-day bar removes it at the first pass,
exactly as under A.
For one bar's length after the switch,
B is A in every tree;
for builds that bypass the shadow's configuration it is A for good.
**So this option pauses deletion by age for one whole bar after the switch.**
Until a bar has passed since the experiment was configured,
the age planner removes nothing at all,
and a dry run in that period is what shows what it would remove.
That is not the same as "removes nothing it would not have removed under A":
B *is* A for every minute of that period,
so the pause is what keeps B's first pass from being A's first pass,
which on the samples is 147.03 GiB in one sample and 25.48 GiB in another.
A builder who reads the option differently can take the variant with no pause,
and that variant is one line of the option's text,
not a separate design:
it is what happens if the pause is left out.
**What it changes for good.**
The hash file's modification time means "last used",
which makes the folder's own evidence answer the question a cleaner needs,
for `lean` and for any other tool,
and every dependency unit of a build is touched too,
because cargo checks every unit of the closure.
It also changes the meaning of the one time the shipped sweep and the caps read:
`Unit.invoked` is that time,
and the sweep and the cap judge it against the same seven-day grace
(`lean_sweep_plan.rs:83`,
`lean_size_caps.rs:107,123`),
so after this change their grace reads last use too,
not last build,
which removes less and is therefore safe,
but is a change to shipped behaviour.
**What it gives up.**
The property that a build writes nothing when everything is fresh:
every build now writes one file for every fresh unit it checks,
which is one small write per unit per build.
It also leaves the nightly-only experiment's stability to cargo,
and `-Z mtime-on-use` on the command line is an error on a stable toolchain,
while the configuration flag is ignored there
(`doc/book/src/reference/unstable.md:181-183`),
so a build that reaches a stable toolchain through the shadow keeps writing nothing.
A build that does not read the shadow's configuration (an IDE launching cargo itself)
and a container build keep writing nothing too.
For those,
the age stays "last built",
which is the unsafe direction for the goal:
a unit such a build used can still be removed while in use.
And the pause costs one whole bar:
for a bar after the switch the age planner removes nothing,
so the folder keeps whatever it held at the switch for that long.
**Example from this machine.**
In the toy workspace,
`cargo build` with the experiment off wrote nothing at all,
and with it on wrote `fingerprint/bin-toy-app` and nothing else.
The toolchain sample 2 measured holds 13,086 units;
under B every one of them gains one write every time a build uses it.
**Pros.**
It answers the question a cleaner has,
how recently a unit was used,
with cargo's own mechanism,
at cargo's own documented purpose for that mechanism;
it needs no new file from any repository tool;
and in a tree in daily use the units a build used are the units it keeps.
**Cons.**
It depends on an experiment being honoured by this machine's nightly cargo,
and configured for every build the shadow starts;
the reader changes;
and a person reading the folder can no longer tell "compiled" from "used" by a file's modification time.

**Ranking:
B > A**,
because:

- B over A:
  B measures the fact a cleaner needs,
  a unit's last use,
  and A measures a proxy that is wrong exactly where this machine's folder is used:
  in a tree whose directories are newer than its units,
  A and B remove the same 5.25 GiB of sample 3 and 5.49 GiB of sample 1,
  and where a build wrote to a tree more recently than it built the units in it,
  A removes them and B does not;
  B's price is one small write per used unit per build,
  plus one bar in which the age planner removes nothing;
  A costs nothing to build and nothing to configure,
  which is a cost stated,
  not a reason for the rank.

### 6. Does a file's status-change time floor that age

This decision adds a floor to the timestamp decision 5 names,
so it follows decision 5 and applies to the file decision 5 reads.

#### A. No floor

**How it works.**
The age is the timestamp decision 5 names,
and nothing else.
**What it changes for good.**
Nothing.
**What it gives up.**
A copied tree is judged by its origin's times,
so the first pass after a copy removes the units the copy was made to keep.
**Example from this machine.**
Tree `00/9f3e5b99417829` is a copy made at 2026-11-28 03:30:44 from an origin built on 2026-11-19.
Every bar of one day or more removes its 1,857 units at the first pass after the copy.
**Pros.**
One number per file,
and the reading a person can check with `ls -l`.
**Cons.**
A copy is indistinguishable from an untouched original,
which is failure 3 in its cheapest form.

#### B. The newer of that timestamp and the file's status-change time

**How it works.**
Read the same file's status-change time as well,
and take the newer of the two as the unit's time.
Measured twice on this machine's ZFS,
and both readings agree on every line below:
once on 2026-11-28,
by a fixture whose script did not outlive the scratch it was written in,
and again at 2026-11-29T07:22:04-05:00 by `measure-age-fields.ts`,
which stands with what it printed in `doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age-figures/`.
The fixture made each state with ordinary file operations:

- A file written a moment ago:
  modification and status-change times equal,
  so A and B both read 0.00 days,
  and a one-day bar keeps it.
- A file whose modification time was put nine days back with `utimes`:
  modification 9.00 days,
  status change 0.00 days,
  so A reads 9.00 days and removes it,
  and B reads 0.00 days and keeps it.
- A file copied with `cp --archive` from such a file:
  the same pair,
  9.00 days and 0.00 days,
  the same two answers,
  and a plain copy followed by `utimes` gave the same pair again,
  which is what the wrapper's clone does to the files it places.
- A `chmod` on a file whose modification time is nine days old:
  the modification time did not move at all,
  and the status-change time moved forward,
  by 9 ms in the 2026-11-28 reading and by the whole separation between the two operations in the 2026-11-29 one.
  A day is far too coarse to see it,
  so the repeatable reading prints that step in microseconds.
  **A fixture cannot give a file an old status-change time**,
  because only the kernel writes it and no tool can set it,
  so what this arm measures is the direction a metadata change moves it:
  forward to now.
  On a real unit nine days old,
  one `chmod` or one new hard link therefore makes B read 0.00 days and A still read 9.00 days.
- A second name hardlinked to the same inode:
  both names report one inode,
  one status-change time and one modification time,
  and a `chmod` through either name moves the status-change time both report.
  That is the case B cannot help:
  a copy that keeps the origin's inodes has the origin's status-change time,
  so B reads the origin's age for it,
  exactly as A does.
  A dataset snapshot on this host is that kind of copy,
  and this page did not make one.
- Two whole trees copied (2026-11-28 only;
  the repeatable fixture copies files and not whole trees),
  one with `cp --archive` and one the way the wrapper copies:
  the `--archive` copy's directory kept 9.00 days and its file 9.00 days,
  and the wrapper-style copy's directory read 0.00 days while its file read 9.00 days.
  That is the same split my `stat` of the example tree found,
  and it is why the directory measure of "written to within a day" counts a copy.

**What it changes for good.**
A copied tree's units are young for one bar after the copy,
because the copy's status-change times are the copy's,
and a build that runs in the copy then makes them young for the next bar by itself.
A person reading the folder gains a second time to look at,
which is the pair that tells a copy from a write.
**What it gives up.**
The plain reading that an old unit is old:
a unit whose files had a metadata change since their build reads young,
so the bar keeps it and the folder keeps its bytes for one more bar.
How often that happens to a real unit on this machine was not measured:
the one tree this page read is a copy,
and no organically built unit's status-change time was read against its modification time.
It costs one extra field of a `stat` the reader already makes
(the reader calls `fs::symlink_metadata` for the timestamp file,
`lean_unit_reader.rs:157-160`,
and the returned metadata holds both times),
and it changes what a person must know to read an age from the folder.
Because the floor sits in the reader,
which produces the one time the sweep and the caps judge against their seven-day grace
(`lean_sweep_plan.rs:83`,
`lean_size_caps.rs:107,123`),
a floored time keeps those rules' units for a bar longer too,
which is safe and is a change to shipped behaviour.
**Example from this machine.**
The example tree's `zerovec` unit:
under A its files read 2026-11-19 and every bar removes it;
under B its files read 2026-11-28 03:30:45,
seventeen hours before the scan,
and a one-day bar keeps it,
a three-day and seven-day bar keep it too.
**Pros.**
It protects the case this machine actually produces,
the copied tree,
at no extra system call,
and it is the only reading of the two that can tell a copy from an untouched original.
**Cons.**
It is blind to a snapshot,
which keeps the origin's inodes;
it makes any metadata change on a survivor look like a write;
and it cannot tell a person when the tree was made without also reading the birth time,
which is a third field.

**Ranking:
B > A**,
because:

- B over A:
  A removes a copy's units at the first pass after the copy,
  and this machine's folder holds copies
  (the example tree is one,
  and the tree it sits in is one of sample 1's 23 trees written to within a day),
  while B keeps them for one bar at a cost of one field of a `stat` already made and no policy change;
  A's advantage is that an old unit always reads old,
  which B's floor gives up deliberately.

### 7. How long the age is

The bar is the number of days after which a unit is removed.
Whether there is a bar at all is decision 3;
this decision assumes decision 3 answered yes,
and it asks what the number is.
The measurements give three candidates on the same three samples,
and the samples cannot order them for this folder.
**The owner's words name a day** ("once it was not built for a day").
Recommending any bar other than a day is a departure from those words,
and the departure is what the question under "The questions for the owner" asks about.
A bar's cost on this machine has two parts:
the units it removes now (measured in the options that follow),
and what their recompile costs later (measured only for a toy workspace and one real crate).
Those recompile figures,
each with what it measured:

- 5 to 9 times warm,
  for a dependency cascade in the toy workspace (arm 2).
- 27 to 32 times warm,
  for a build whose compiled outputs were deleted and whose fingerprints stayed (arm 3A).
- 29 to 35 times warm,
  for the whole cold build of the toy workspace's four crates (arm 1).
- 36 to 41 times warm,
  for the cold build of one small real crate (arm 4).
- 85 to 103 seconds cold against about a third of a second warm,
  for the 135-package crate (roughly 250 to 300 times);
the record's two cold builds of it both printed `Blocking waiting for file lock on package cache`,
so neither is a clean figure.

One measured fact bears on all three:
how long this machine's worktrees are left alone.
`lean_policy.rs:27-36` records one measurement,
on 2026-11-07:
the 342 worktrees that existed were then idle (the newest write among their top-level entries) a median of 5.4 days,
and 6.9 days at the 75th percentile.
That is how long each had been idle at one moment,
not the gap between two builds of one worktree,
so it is a proxy for how often the build folder is used,
not a measurement of it.
Read as a proxy:
a one-day bar is well below the median idle age,
so most trees here have units a one-day bar would take;
a seven-day bar is just above the 75th percentile,
so about a quarter of those worktrees had been idle longer than that.
A second measured fact bears on the short bars:
a test binary built between one and seven days ago is protected today by the seven-day grace that the sweep and the caps apply,
and a bar shorter than seven days removes its unit between its build and a runner's use of it
(`doc/planning/lean-build-dirs.md:1089-1094`;
the crate's own record has the measured failure,
in which four of thirty tests failed,
each with `[double-spawn] failed to exec ... No such file or directory`).

#### A. One day

**How it works.**
Remove a unit whose time is more than 24 hours old.
**What it changes for good.**
The folder stays near one day's worth of builds per tree.
**What it gives up.**
The warm cache of the previous working day.
In sample 3 that is 147.03 GiB of the 175.42 GiB;
in sample 1 it is 25.48 GiB of the 27.00 GiB;
in sample 2 it is nothing.
Of sample 3's removals,
7,377 units and 5.25 GiB sit in 39 trees whose directories were written to within a day
(the measure counts a copied tree as written today,
so some of those 39 were not written at all),
and of sample 1's,
5,861 units and 5.49 GiB sit in 6 such trees.
It is also below the seven-day grace that protects a test binary from being removed between its build and its run
(`doc/planning/lean-build-dirs.md:1089-1094`),
so it takes the unit of a test binary built a day,
three days or six days ago.
**Example from this machine.**
Tree `00/9f3e5b99417829`,
a copy made on 2026-11-28 from an origin built on 2026-11-19,
loses all 1,857 of its units at the first pass after the copy,
under this bar and under every longer one.
**Pros.**
The most space of any bar that keeps a build finished today warm;
it is the number the owner named;
and every unit a build wrote today stays.
**Cons.**
On sample 3 it removes 147.03 GiB where three days removes 10.39 GiB;
it removes units in trees whose directories were written to within a day in both samples;
it is the shortest protection a test binary can have from a bar;
and it is the one bar that deletes the previous working day's builds.

#### B. Three days

**How it works.**
The same rule with a 72-hour bar.
**What it changes for good.**
A tree compiled on Friday survives the weekend.
**What it gives up.**
136.64 GiB of sample 3's units and 1.96 GiB of sample 1's,
against a one-day bar.
**Example from this machine.**
Sample 3:
10.39 GiB removed instead of 147.03 GiB,
and no unit removed from a tree written within a day.
Sample 1:
23.52 GiB removed,
and 5.49 GiB of it in 6 trees written to within a day,
which the one-day bar also removes.
**Pros.**
It keeps every unit a build wrote in the last three days,
which covers a weekend,
and in sample 3 it removes no unit in a tree whose directories were written within a day.
**Cons.**
It is a departure from the day the owner named;
it still leaves the folder at 165.03 GiB of units in sample 3;
it takes the unit of a test binary built one to three days ago,
which the seven-day grace protects today;
and it is below the median idle age of this machine's worktrees (5.4 days,
2026-11-07),
so most worktrees here are left alone longer than three days and lose their units between two builds.

#### C. Seven days

**How it works.**
The same rule with a week's bar,
the grace period every other mechanism in `lean` already uses (`GRACE_SECONDS` in `lean_policy.rs:36`).
**What it changes for good.**
One number in the tool instead of two,
and the bar is the same period as the grace the sweep and the caps already apply.
**What it gives up.**
139.76 GiB of sample 3's units and 4.90 GiB of sample 1's,
against a one-day bar.
**Example from this machine.**
Sample 3:
7.27 GiB removed;
sample 1:
20.58 GiB removed;
sample 2:
nothing.
**Pros.**
It matches the tool's other periods,
so a person can predict it,
and it keeps a tree built once a week warm,
and a test binary built a week ago safe from removal between its build and its run.
**Cons.**
It leaves 168.15 GiB of units in sample 3,
so a folder of 3.2 TiB keeps the growth the owner suspended the 24-hour rule over.

**Ranking:
withdrawn.**
The samples order none of these three against the others for this folder,
and the ranking this page's first text gave is not carried by them:

- **A against B:**
  the samples give a yield (147.03 GiB against 10.39 GiB on sample 3) and no benefit,
  because nothing measured says what the removed units would have been used for;
  and the figure the first text leaned on,
  that three days "removes no unit from a tree written within a day on either sample",
  is false for sample 1,
  where 5,861 units and 5.49 GiB of the three-day removals sit in 6 such trees.
- **B against C:**
  the samples order their yields (10.39 GiB against 7.27 GiB on sample 3) and cannot order their costs,
  which are the recompiles of units between the bar and the seven-day grace,
  measured nowhere.
- **Every bar against the owner's day:**
  A *is* the owner's day,
  and B and C depart from it.
  The two axes the record does order run against each other:
  the longer the bar,
  the fewer bytes it frees,
  and the wider the protection it gives a test binary built before its run.

What the samples do order is what each bar removes and keeps inside each of the three samples,
and those are the figures in this decision.
What they cannot order is what any bar delivers for a folder whose unit-byte total was never measured.

### 8. May one run name a different age

This decision follows decision 7.
It is a second decision because a bar and an override of it are two answers to two questions,
and the bar's number does not depend on this one:
the figures decision 7 uses were taken by a read-only scan,
not by a run of the tool.

#### A. One number in the tool, and no per-run override

**How it works.**
The bar is a constant,
like `GRACE_SECONDS`,
and every pass uses it:
the service's,
a person's dry run,
and a person's real run.
**What it changes for good.**
One number,
and a pass's report and a dry run's report can be compared directly.
**What it gives up.**
A person who wants another bar's removals over the real folder has two ways left,
both of them outside a run of the tool:
change the constant and build again,
or scan the folder read-only with a script of their own,
as the earlier round did for this page's three samples.
**Example from this machine.**
The service's pass and a hand-run dry run over sample 3 would print the same removals;
with the constant at three days,
a dry run of a one-day pass is not expressible.
**Pros.**
Nothing about a pass's evidence depends on remembering which number was passed.
**Cons.**
The tool itself offers no way to see another bar's removals without a release.

#### B. A stated number, and an override for a dry run only

**How it works.**
The constant is the service's number,
and `--age-days <n>` overrides it for one run that removes nothing,
which is a dry run.
A real run,
and the service's,
always use the constant,
and the run's report names the number it used either way.
**What it changes for good.**
A person can see what another bar would remove over the real folder,
and over the pass's own list of directories,
without a build and without a script of their own,
and no run that deletes can name a number the service does not use.
**What it gives up.**
A dry run and a real run can still be compared,
because each names its number,
but the same number lives in two places:
the constant and the flag.
What the override cannot give is a folder-wide figure in one run:
a dry run takes the same five-hour default deadline a real run takes
(`RUN_DEADLINE_SECONDS`,
`lean_command.rs:201-210`),
a pass over every profile directory is longer than that on the plan's own dated figure (9.9 hours on 2026-11-10,
today's length unknown),
a dry run also sizes every path it would remove
(`bytes_of_removals`,
`lean_unit_removal.rs:144-160`),
and a dry run never moves the recorded position,
so each one starts where the last real pass stopped and ends at its deadline
(`lean_run.rs:255-262`).
A folder-wide figure needs a long `--deadline-minutes` and hours of reading,
and it is several runs,
each over the range the last one reached.
Nor can a run's lines be added up:
`apply_removals` plans each planner against the folder as it stands,
so the sweep's line and the bar's line name overlapping sets
(`lean_run_steps.rs:107-132`).
**Example from this machine.**
`cargo-shadow lean run --dry-run --only units --age-days 1 --deadline-minutes 1800` over the folder,
against the service's pass,
would give the one-day figure for the share of the folder it reached in that time,
and the next run would reach a different share.
**Pros.**
It delivers a bar's removals from the tool,
over the folder as it stands today,
without a build,
and it costs one option and one report field;
a real run's number is still one number,
so no deletion happens at a number nobody chose.
**Cons.**
It is a second place a number lives;
a folder-wide answer is hours of reading in several runs,
not one command;
and a person who wants a real run at another number still has to change the constant and build again.

#### C. A stated number, and an override for a dry run and for a real run

**How it works.**
The same flag,
honoured by a real run as well:
`--age-days <n>` decides what that run removes.
The report and the record name the number used.
**What it changes for good.**
A person can delete by a bar other than the service's without a build,
which is the only way to compare two bars on bytes that actually come back.
**What it gives up.**
Any guarantee that a deletion happened at the number the service uses:
a hand run at one day removes what the service's seven-day pass would have kept.
It also makes the flag a deletion switch,
so a mistyped number is a deletion and not a report.
**Example from this machine.**
A person who passed `--age-days 1` on a real run over sample 3 would remove 147.03 GiB where the service's own number would have kept it.
**Pros.**
Every bar's removal is available from the tool,
over the real folder,
without a release.
**Cons.**
The number in the report and the number in the service no longer agree by construction,
and a real run at another number is a deletion nobody reviewed.

**Ranking:
B > C > A**,
because:

- B over C:
  B delivers the measurement C delivers and keeps every deletion at the service's own number,
  where C buys the same measurement with deletions at numbers no service pass uses;
  C's advantage is that it can empty a folder at a shorter bar by hand,
  which is a thing a person can also do by changing the constant and building once.
- C over A:
  A delivers only a number that cannot be examined by the tool's own means,
  and C at least produces the figure A cannot,
  at the price of a deletion at an unreviewed number.

### 9. What happens to a unit that another unit links against

The owner's answer asks this and states no design.
It needs decisions 5 and 6 only for the numbers it reads.

The relation is in cargo's own files.
Each unit's fingerprint JSON records its dependencies:
the serialized dependency is a tuple of the dependency's hashed package id,
the crate name it is used under,
whether it is public,
and the dependency's own fingerprint hash
(`impl Serialize for DepFingerprint`,
`src/compiler/fingerprint/mod.rs:761-773`;
the struct at `:599-611`).
That last field is the same sixteen hex digits a unit's own hash file holds
(`fingerprint/mod.rs:1977`),
so a pass can index every unit of a directory by its hash file and resolve a recorded dependency by that number,
without a name match.
It reads the JSONs the build already wrote,
and no cargo query.

**The relation does not always stay inside one profile directory.**
`prepare_units` makes one layout for the host and one for each target kind
(`src/compiler/build_runner/mod.rs:417-448`),
each its own `<build>/[<triple>/]<profile>` directory with its own `.cargo-build-lock`
(`layout.rs:239-243` and `:272-276`),
and a unit's fingerprint directory is chosen by its kind
(`fingerprint_dir`,
`compilation_files.rs:312-315`).
So when a build names a target,
its build scripts and proc macros are units of the host profile directory and the units that link them are under `<triple>/<profile>`.
A pass that resolves the relation itself would have to read,
and lock,
two profile directories at once,
and the tool's loop judges one profile directory at a time
(`sweep_and_cap` at `lean_run_steps.rs:91-175`).
Option A does not need the relation at all;
options B and C do,
and this is a mechanism each of them needs.

#### A. Remove on the bar's evidence alone, and let the units above rebuild

**How it works.**
The bar removes a unit whose time is older than the bar,
whatever depends on it.
The next build in that tree finds the dependency gone,
rebuilds it,
and rebuilds the units above it because their dependency's information changed.
**What it changes for good.**
Nothing;
one rule,
read from one file per unit.
**What it gives up.**
The warm units above every removed unit,
every time a bar removes a unit they depend on.
The measurement record's arm 2 measured exactly this:
three dependency unit folders deleted whole,
the binary kept,
`Dirty bin-prints ...: info of dependency 'build-script-writes-a-constant' changed`,
and a build of 279 ms against 30 to 60 ms warm,
"a factor of 5 to 9,
and less than a cold build because the rebuilt units kept their incremental sessions"
(`doc/troubleshooting/cargo-and-a-build-folder-a-cleanup-by-age-has-partly-emptied.md:516-519`).
That clause is a condition of the figure:
decision 11 B,
which lets the bar remove incremental state too,
takes the sessions away and leaves the nearer figure,
arm 1's 29 to 35 times warm.
**Example from this machine.**
The `zerovec` unit of tree `00/9f3e5b99417829` is nine days old and nothing above it in that tree is younger,
so it goes under any bar,
and so do the units above it;
in a tree in daily use the same removal costs the closure above `zerovec` a recompile it would not otherwise have paid.
**Pros.**
Needs no index and no second read of any JSON;
never leaves a half relation;
and the rebuild is what cargo does correctly by itself.
**Cons.**
It removes precisely the units that are most reused (the registry crates nothing rewrites),
and it charges their recompile to every tree the bar touches,
5 to 9 times warm for a dependency cascade in the toy workspace.

#### B. Remove a unit only when no unit within the bar depends on it

**How it works.**
Read every unit's fingerprint JSON in the profile directory,
index each unit by the fingerprint hash its hash file holds,
and resolve each recorded dependency by the dependency hash the tuple carries.
A unit older than the bar is removed only if no unit that depends on it,
directly or through others,
is within the bar.
**What it changes for good.**
Under a last-build reading (decision 5 A),
the units a build would reuse stay:
the units that would be rebuilt because of their removal are exactly the ones that stay warm,
so the cascade of option A does not arise from a removal this rule allows.
**What it gives up.**
The bytes in a tree in daily use:
an old registry unit with a young dependant is kept until every dependant is older than the bar too,
which in a live tree is never.
Under a last-use reading (decision 5 B) it gives up almost nothing and delivers almost nothing:
a build that uses a unit touches its hash file,
and it touches every unit of its dependency closure,
so an old unit with a young dependant is a unit no build has used while using that dependant.
**Example from this machine.**
In tree `00/9f3e5b99417829` every unit of the copy is nine days old,
so nothing above `zerovec` is within the bar and B removes it exactly as A does;
in a tree a build touched this morning under a last-build reading,
`zerovec` is kept while the app's own unit is young.
**Pros.**
It answers the owner's question in the direction of not making builds cold,
and it is read from files that already exist.
**Cons.**
It is unbuilt.
The read is one JSON per unit per profile directory,
which no planner does today,
and a unit's dependants can sit in another profile directory when the build names a target,
so the rule needs two directories held at once,
which the loop does not do.
Its byte gain over A is nil under a last-use reading and unmeasured under a last-build one.

#### C. Remove a unit together with the units that depend on it

**How it works.**
The same relation as B,
used the other way:
when an old unit goes,
every unit that depends on it,
directly or through others,
goes in the same claim.
**What it changes for good.**
Nothing stale is left behind,
and the folder's byte count drops by the closure and not by one unit.
**What it gives up.**
The young units the bar exists to keep:
the dependants of an old unit are the units a recent build wrote,
and they are removed although their own times are within the bar.
The rebuild cost is the same as A's,
since those units are recompiled next time either way.
**Example from this machine.**
In tree `00/9f3e5b99417829` the closure above `zerovec` is the whole tree's unit set,
so C would empty the tree's units in one pass where A removes all of them anyway;
in a live tree,
C removes this morning's units because an old registry crate is under them.
**Pros.**
One pass leaves no stale dependant and no young dependant without its dependency.
**Cons.**
It removes units that are within the bar,
which is the one thing a bar is for keeping;
it makes the removal set depend on a graph read across two profile directories at once,
so a mistake in the graph removes more than the rule says.

**Ranking:
A > B > C**,
because:

- A over B:
  A bounds a tree in daily use,
  which is where the folder grows and where sample 3's 175.42 GiB sit,
  under a last-build reading,
  where B's rule keeps every old unit that has a young dependant and so removes almost nothing there;
  and under a last-use reading,
  where B and A remove nearly the same set,
  B buys that near-identical removal with a JSON read per unit and a two-directory lock.
  A's price is the rebuild arm 2 measured,
  5 to 9 times warm for a toy workspace,
  paid once per bar per tree.
- B over C:
  B keeps every unit within the bar and C removes them,
  and C's byte gain over A does not change the rebuild cost,
  which is the same recompile either way;
  so C trades units within the bar for bytes,
  and B trades bytes for them;
  this machine's folder had 1.5 TiB free at the 2026-11-28 reading,
  against a bar's worth of cold builds.

### 10. Which lock the cleanup takes, and what a build meeting it does

This decision needs decision 1,
because what is claimed and the lock that guards it are one protocol.
The owner's answer names a lock:
"under cargo's own lock".
It leaves open "which lock is taken and what a build that meets it does",
so the real question is which file is taken and whether the cleaner waits for it.
Options C and D take no lock at all,
and each says so in its own text:
they amend the owner's words rather than fill what those words left open.

#### A. The profile directory's lock files, taken without waiting, and a busy directory skipped

**How it works.**
Exactly what `lean` does today:
open every one of `.cargo-build-lock`,
`.cargo-lock` and `.cargo-artifact-lock` that exists in the profile directory,
try each exclusively with `flock` and no wait,
and skip the directory if any is held,
has a waiter in `/proc/locks`,
cannot be locked,
or none exists
(`lean_lock_probe.rs:48-53` and `:150-200`).
Then classify under the locks,
claim into the trash,
release,
delete
(`lean_unit_removal.rs:320-412`).
A dry run takes no lock at all,
because the removal returns before the guard is asked,
so a dry run's answer is an upper bound on what a real pass would remove.
The lock is taken only when a planner has something to remove in that directory:
`apply_removals` reads and plans first and returns when the plan is empty
(`lean_unit_removal.rs:332-345`).
**What it changes for good.**
Nothing;
it is the shipped protocol.
**What it gives up.**
A busy profile directory waits for the next cycle of the pass.
That is a whole cycle,
not the rest of this one:
`sweep_and_cap` counts every directory it passed as judged,
a skipped one included
(`judged += 1`,
`lean_run_steps.rs:133`),
and the recorded position is the last judged directory
(`lean_run/mechanism_dispatch.rs:114-146`),
so a skipped directory is behind the position the next pass starts from.
The tool's own summary line calls them directories "retried by the next run",
a wording this page reads as a defect of the tool rather than a description of it
(`lean_run_steps.rs:166-168`).
The length of one cycle is unknown today:
the only figure this page has is the plan's measurement of 2026-11-10,
9.9 hours over the 68,755 profile directories of that day's list,
and the units pass also lists the target directories of the checkouts,
which no sample counted.
A profile that builds continuously is therefore never cleaned.
**Example from this machine.**
The toy probe:
while a process held `flock` on `debug/.cargo-build-lock`,
a build printed `Blocking waiting for file lock on build directory` and finished after the release with nothing broken.
The reverse,
a build holding it while the cleaner tries,
is what `lean`'s guard answers with a reason naming the lock file,
which the pass reports as a directory it skipped.
A build that meets the cleaner's lock waits for everything the guard covers,
which is the second read of the directory,
the sweep of an earlier run's trash,
and every claim,
and not only the last rename.
**Pros.**
It answers the record's arm 4 completely for cooperating builds,
needs no new protocol,
and a container's cargo is excluded through the same lock file,
probed on 2026-11-04.
**Cons.**
A profile that is always building is never cleaned;
a build that meets the lock waits for the whole claim loop;
and a directory with something to remove is locked once per planner that has something there,
which today is at most the sweep and the cap,
and three with an age planner.
That is an upper bound:
a planner with an empty plan takes no lock.

#### B. The same locks, taken with a bounded wait

**How it works.**
Try as A,
and when the lock is busy,
wait up to a stated bound for it,
then classify and remove.
**What it changes for good.**
No directory is skipped for being busy.
**What it gives up.**
The cleaner now queues behind builds,
and each queued cleaner is itself a waiter in `/proc/locks`,
which is the state the shipped probe refuses as a build about to start.
A cleaner that waits also holds the pass's deadline while it waits,
and a pass that waits is a pass that is not removing.
**Example from this machine.**
A build of a 135-package crate took 85 to 103 seconds from cold and 0.345 s warm
(the measurement record).
A bound shorter than a cold build turns every wait into a skip with extra delay;
a bound longer than it makes the service's five-hour pass wait behind other sessions' builds.
**Pros.**
Nothing is skipped for being busy.
**Cons.**
It buys a directory the cycle after this one would have reached anyway,
and it spends the pass's own bound on waiting.
How much that costs depends on today's cycle length,
which is unknown;
the 9.9-hour figure is a measurement of 2026-11-10 over that day's 68,755 profile directories
(`lean_policy.rs:114-145`).

#### C. No lock, with the process scan alone as the proof

**This option departs from the owner's words**,
which ask for removal "under cargo's own lock".

**How it works.**
Remove without taking the lock,
relying on the `/proc` scan and on the checks the protocol makes before and after the claim.
**What it changes for good.**
Nothing.
**What it gives up.**
The record's arm 4 is exactly this,
and it failed a build:
the deletion ran while a build had already judged three units fresh,
and the build failed with exit 101.
The arm used a marker file and `find`,
with no process scan and no lock;
what it shows is that a deletion with no lock can strand a running build,
and that a process scan observes what is held now,
which is not what a build has already decided.
**Example from this machine.**
Same arm:
the running build printed `Fresh zmij`,
`Fresh itoa`,
`Fresh memchr`,
and then the build failed,
printing one line each for `zmij`,
`itoa` and `memchr`,
of the form `extern location for ... does not exist at <build-dir>/.../out/lib<name>-<unit-hash>.rmeta`.
**Pros.**
None on this machine:
the lock costs one `open` and one `flock` per lock file per directory.
**Cons.**
It reintroduces a failure already measured,
and the process scan cannot see a unit a build has judged and will link later.

#### D. No lock, and the lock table read immediately before each claim

**This option departs from the owner's words**,
which ask for removal "under cargo's own lock".

**How it works.**
Do not lock;
instead read `/proc/locks` and the process table,
and remove only when no lock is held anywhere in the tree and no process names it,
re-reading both immediately before each claim.
**What it changes for good.**
The cleaner never queues and never blocks a build.
**What it gives up.**
The window between the last read and the claim,
which cannot be closed without the lock.
How wide that window is was not measured.
A build that starts inside it links against files the cleaner is moving.
**Example from this machine.**
The lock is a single `flock` on a file that already exists,
so D saves one system call per lock file per directory (70 profile directories in sample 1,
566 in sample 3),
and risks the exact state arm 4 measured.
**Pros.**
No effect on build latency at all.
**Cons.**
An unclosable race for a saving of one system call per lock file per directory.

**Ranking:
A > B > D > C**,
because:

- A over B:
  A and B take the same lock,
  and A spends no pass time waiting.
  The price of a skip is one cycle,
  which is long,
  and the price of a wait is the pass's own bound,
  which on a directory that is always building is every pass;
  a skipped directory keeps its units,
  which is what the bar was meant to remove,
  and a waited-for one does not.
  So A gives up bytes for pass time and B gives up pass time for bytes.
- B over D:
  B keeps the proof and pays only in time,
  where D gives up the proof for a saving of one system call per lock file per directory.
- D over C:
  both take no lock,
  so both leave a window between the last read and the claim,
  and neither window was measured;
  D narrows it by reading the lock table immediately before each claim,
  where C relies only on the checks the protocol makes anyway,
  so D is ranked above C for the one thing it delivers,
  a smaller window,
  and not by a measured amount of it.
  Neither ranks above B:
  a window nobody measured is not a proof.

### 11. Does the age rule reach incremental state

Incremental state is not part of a unit.
Cargo writes it per crate,
in `<profile>/incremental/<crate>-<hash>/<session>/`,
and a build that finds everything fresh does not touch it,
so no rule over units reaches it.
Something else does bound it,
and an earlier text of this page said nothing did:
the size cap evicts incremental directories oldest first,
beyond the seven-day grace,
when a profile directory passes its cap
(`SizeCap::plan`,
`lean_size_caps.rs:91-139`;
`Entry::Incremental` at `:67-70`),
and the sweep removes the ones written before the newest compiler's first unit and before the grace
(`lean_sweep_plan.rs:87-92`).
The cap is per profile directory:
24 GiB in a host tree,
12 GiB in a checkout
(`lean_policy.rs:70-92`).
So incremental state is bounded per directory and by no rule in total.
Measured:
2.51 GiB in sample 1,
26.92 GiB in sample 2 (445 directories across 43 profile directories),
20.52 GiB in sample 3.
The age of any one incremental directory was not measured,
so this page makes no claim about which of them a bar would reach.

#### A. Leave it, and decide the report line under decision 12

**How it works.**
The bar removes units and nothing else.
What the report says about what stayed is decision 12's,
not this one,
so this option is one answer:
leave incremental state out.
**What it changes for good.**
Nothing.
**What it gives up.**
A bar over the bytes that,
in sample 2,
are twice the folder's units:
26.92 GiB against 12.96 GiB.
What still bounds them is the 24 GiB cap on each of those 43 profile directories,
and the sweep after a compiler change.
**Example from this machine.**
Sample 2:
12.96 GiB of units and 26.92 GiB of incremental state in the 79 trees it read,
the state in 445 directories across 43 profile directories.
Average per profile directory is about 0.63 GiB,
well under the 24 GiB cap,
so the cap removes nothing there today.
**Pros.**
No new rule,
and the record's arm 3C measured that losing an incremental folder costs nothing at that moment
(the next build printed `Fresh` for every unit and finished in 53 ms).
**Cons.**
The largest single category of bytes in the current toolchain's folder is bounded only per directory,
and its cost when it is lost is deferred to the next recompile,
which nothing measured.

#### B. Extend the bar to an incremental directory whose own write is older than the bar

**How it works.**
The same planner,
one more entry kind:
an incremental directory whose modification time is older than the bar is claimed with the units.
`lean`'s planner interface already returns incremental directories beside units (`Removals`),
and the sweep and the cap both use that field.
**What it changes for good.**
The bar bounds both categories with one number.
**What it gives up.**
The next recompile of a crate in a tree that is otherwise used is slower,
which is the cost arm 3C could not see at the moment of deletion.
It also risks arm 3C's neighbours:
the record's arm 5 deleted 18 files inside incremental sessions that were newer than its marker,
and nothing observable changed,
but that is one tree's evidence.
**Example from this machine.**
Sample 2's 26.92 GiB in 445 directories,
whose ages were not measured,
so what this rule would remove there today is unknown and is what a dry run would show.
**Pros.**
One number,
two categories,
and the biggest bytes in the newest folder.
**Cons.**
An incremental session is not a unit and has no fingerprint,
so age is its only evidence,
and its deletion cost is deferred rather than immediate,
which makes a wrong removal invisible until a later recompile.

**Ranking:
not ordered.**
The two options differ in a cost this page has no measurement of:
B's price is the recompile of a session it removed,
which arm 3C saw as nothing and arm 5 did not measure,
and A's price is 26.92 GiB of sample 2's bytes left to the cap and the sweep.
Decision 7 withdraws its ranking for the same reason,
and this decision cannot use a stricter standard than that one.

### 12. What a person can read afterwards, and what the pass says it left

This decision covers both questions the earlier texts split and bundled:
where a pass's record goes,
and what the report says about what a pass decided not to remove.
It is one decision because both answer one question,
what a person can learn about a pass after it ran.

#### A. The journal line only, as today, and no line for what was skipped

**How it works.**
Each removal writes one line to standard error,
which under the service lands in `journalctl --user --unit=cargo-shadow-lean.service`:
the unit or directory,
its paths,
its compiler,
its last invocation,
the rule and its reason,
and the proof.
Directories a pass skipped,
and the incremental state it left,
are not named.
**What it changes for good.**
Nothing.
**What it gives up.**
A record that outlives the journal's retention and that a person can read without a `journalctl` bound
(the rule that bounds every journal read is in `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
"Bound every read of the journal",
and it is there because one unbounded read took over eight minutes).
And any answer to the question a person asks of a full directory,
since a skipped directory and an untouched incremental directory leave no line at all.
**Example from this machine.**
The lines the tool writes today are built from this format string in `lean_unit_removal.rs`:
`removed unit {} ({} paths, compiler {}, last invoked {}): {}; proof: {}`,
filled with the unit's label,
its path count,
its compiler,
its last invocation time,
the rule that removed it,
and the proof.
Sample 3's one-day bar writes 132,030 such lines and not one of them says a directory was skipped.
**Pros.**
It exists,
and it carries the proof of every removal.
**Cons.**
A pass that removes 132,030 units writes 132,030 lines,
which is not something a person reads,
nothing says which bar removed what across passes,
and a directory the pass left full is silent.

#### B. A per-pass record in the tool's state directory, with what the pass left

**How it works.**
Write one file per pass under the state directory `lean` already uses for its progress,
with the pass's start and end,
the bar,
the rules,
one line per removal,
and one line per directory the pass skipped or judged clean,
with what stayed there and why,
at 0600,
and a retention of the last few passes.
A dry run writes a record too,
marked as one.
**What it changes for good.**
A person can answer four questions from the record alone,
what went,
when,
why,
and what stayed,
and can set a real pass's removals beside the dry run's over the same range.
**What it gives up.**
Disk in the state directory,
and one more file shape a later version must keep or migrate.
**Example from this machine.**
The decision record's dry run before the service was switched on was kept only as a terminal transcript,
and it named what it would have removed:
1,382 of 16,646 trees judged and 37 that a real pass would have removed (21.15 GiB).
A record per pass would have kept that comparison readable a day later.
**Pros.**
It is the smallest thing that answers "what went,
what stayed,
and why" after the fact,
and it makes a dry run comparable to the pass that follows it.
**Cons.**
A new file shape to keep,
and 132,030 lines per pass is a file a person still cannot read.

#### C. A per-pass record whose first section is a per-tree summary

**How it works.**
B's record,
whose first section is per tree and per rule (units,
bytes,
the bar,
the reason,
the bytes left and why),
and whose second section holds the per-unit lines,
capped at a stated count per tree.
**What it changes for good.**
A single file per pass that a person can open,
and that a diff between two passes can be read in.
**What it gives up.**
The completeness of the per-unit lines when the cap is reached,
which the record must say it reached.
**Example from this machine.**
Sample 3's one-day pass would name 436 trees and 132,030 units;
per tree the summary is a line each,
which is a page,
and the per-unit lines are a sample with a stated cap.
**Pros.**
It answers both questions at a size a person can read.
**Cons.**
Two shapes in one file,
and a cap a reader must notice.

**Ranking:
C > B > A**,
because:

- C over B:
  C keeps B's coverage and adds the per-tree summary without which 132,030 lines answer nothing,
  and the price is one stated cap;
  B's advantage is one shape in the file,
  a cost stated and not a reason for the rank.
- B over A:
  B is the first thing here that outlives the journal and the first that says what the pass left,
  and A can answer neither at any size.

### 13. What the pass does about trees holding only a ledger

12,035 trees under `toolchain/nightly-2026-11-16/` hold nothing but the shadow's ledger file,
at the 2026-11-29T05:53:59-05:00 reading,
and so do 43 under `nightly-2026-11-28` and 40 under `nightly-2026-11-29`.
The units pass lists each tree once and judges no profile directory in it:
a ledger-only tree holds neither a Cargo lock file nor any of the five directories cargo writes inside a profile directory,
so the walk finds no profile directory at all
(`profile_dirs_read`,
`package/cargo-shadow/cli/src/lean_build_trees/profile_directories.rs:146-190`;
`profile_dirs_of` at `:124-126`).
What such a tree costs the units pass is a listing and a probe per tree,
not a judgement.
The ledger is also the evidence the tree pass uses:
a tree whose ledger names a workspace is `Workspace::Known`
(`workspace_of`,
`package/cargo-shadow/cli/src/lean_build_trees.rs:371-473`;
`ledger_of` at `:313-346`),
and `qualifies` keeps it while that workspace exists,
except under a retired toolchain,
where its first arm decides first (decision 2 A).
**Which workspaces these trees name was not read.**
This work was not allowed to read inside a tree,
so no ledger-only tree's file was opened,
and the page does not claim that any of them belongs to a checkout of this repository.
What can be said from the repository alone is the bound:
39 tracked Cargo workspace roots per checkout
(`git grep --files-with-matches '^\[workspace\]' -- '*Cargo.toml'`),
against 12,078 ledger-only trees under the two older nightlies,
so at most 897 of them can belong to a tracked workspace of the 23 checkouts that exist.
An untracked workspace inside a checkout,
a removed worktree,
a fixture elsewhere,
or a workspace of another repository in the same account-wide folder would account for the rest,
and none of those was counted.

#### A. Leave both as they are

**How it works.**
The shadow keeps leaving a ledger wherever a shadowed cargo runs,
and the units pass keeps listing every tree.
**What it changes for good.**
Nothing.
**What it gives up.**
A directory and a small file for every workspace a shadowed cargo ran in,
and one listing per tree per pass,
which is 17,174 listings at this reading and is not measured as a cost.
**Example from this machine.**
The 12,035 ledger-only trees under `nightly-2026-11-16` are kept while their workspaces exist,
which under decision 2 A lasts until that nightly is retired;
and a `cargo metadata` in a workspace nothing builds in leaves one more.
**Pros.**
No new rule,
and under decision 2 A the retired-toolchain arm already clears a whole nightly's worth of them.
**Cons.**
Under decision 2 B or C nothing bounds them,
and they are the majority of the trees any pass walks.

#### B. Let the tree pass remove a tree that holds only a ledger, once it is idle

**How it works.**
A new arm in the tree pass,
or a fourth reason to remove a tree:
a tree that holds nothing but the ledger file,
and whose own newest write is older than the idle period,
goes whole.
It holds no unit and no profile directory,
so it costs a rebuild nothing:
the next shadowed `cargo` in that workspace writes the folder and the ledger again.
No other rule changes,
and the shadow's own writes are untouched.
**What it changes for good.**
A record of a workspace is no longer kept for the workspace's whole life,
and the tree pass gains a rule that reaches trees nothing identifies,
which today wait twenty-one days
(`UNIDENTIFIED_TREE_IDLE_SECONDS`,
`lean_policy.rs:43-48`).
**What it gives up.**
The ledger is the evidence the tree pass reads for a built tree as well,
so the rule has to be written as "nothing but a ledger" and not as "a tree without a profile directory":
a tree whose profile directory was emptied by the units pass would otherwise lose its evidence,
though its ledger is written again by the next run.
A build in that workspace also pays one folder creation and one ledger write.
**Example from this machine.**
The 12,078 ledger-only trees under the two older nightlies,
and the 40 under `nightly-2026-11-29`,
would go at the first pass after their own idle period,
and a `cargo metadata` in a live workspace would leave one more that goes the same way.
Which workspaces they name was not read:
see this decision's opening paragraph and "What was not measured".
**Pros.**
It removes the directories nothing needs without touching the shadow's own write,
and it is the only option here that bounds them under decision 2 B or C.
**Cons.**
It is a new rule in the tree pass,
the pass whose record a person reads when a working folder is gone,
and the cost it saves,
one listing and one probe per tree per pass,
was never measured.

#### C. Stop leaving a ledger where nothing was built

**How it works.**
A different write,
at a different moment:
the shadow writes the ledger after the child `cargo` ends and only if that run wrote something into the tree.
That is not a change of condition but a change of where the write sits:
today the shadow writes the ledger *before* it starts the child
(`leave_ledger(&folder, &root);` then `command.env(BUILD_DIR_VARIABLE, &folder);`,
`package/cargo-shadow/cli/src/lean_keyed_folder.rs:339-340`),
so at that moment it cannot know whether the run will build anything.
**What it changes for good.**
Future runs in a workspace that builds nothing leave no tree at all,
so the folder stops gaining such trees.
**What it gives up.**
Everything already there:
the 12,078 and 40 ledger-only trees keep the ledgers they have,
so this option removes no existing directory,
and nothing it does is visible for a bar.
Whatever the next `cargo metadata` writes is written again by the run after it,
unless cargo itself creates the folder,
which the shadow cannot tell from outside.
And a tree that it did create would then be a tree nothing identifies,
removed twenty-one days after its last write.
**Example from this machine.**
A `cargo metadata` in a workspace nothing builds in leaves one tree today;
under C it leaves none,
and the 12,078 already there stay exactly as they are.
**Pros.**
The shadow's ledger becomes a record of a build and not of a run,
which is what the tree pass assumes it is.
**Cons.**
It changes the program that every build goes through,
it reaches no existing tree,
and its saving is unmeasured in the same way option B's is.

**Ranking:
B > A > C**,
because:

- B over A:
  B removes the directories A keeps,
  and it does so without changing the shadow or the evidence a built tree is judged by,
  where A's only gain is that no rule reads a ledger for a tree holding nothing else;
  A's cost is one listing and one probe per tree per pass,
  which was measured nowhere,
  so the reason is the removal and not the cost.
- A over C:
  A removes nothing and changes nothing,
  and C also removes nothing that exists,
  while C changes the write every build goes through,
  so A delivers the same bytes for no change at all.
  C's advantage is future trees that are never made,
  which nothing measured and which no bar shows.

## How each option meets the four failures

Failure 1,
a build running while the deletion lands:

- Decision 10 A:
  met for every cooperating build,
  because the cleaner holds the same lock the build takes before it computes any fingerprint,
  and a build that meets it waits and then builds against what is left.
- Decision 10 B:
  met,
  at the cost of the pass waiting.
- Decision 10 D:
  met only down to the race between the last read and the claim,
  whose width was not measured.
- Decision 10 C:
  not met;
  it is the measured failure.
- Decision 1 A does **not** make a race harmless:
  the record's arm 4 deleted whole unit folders under a running build and the build failed with exit 101,
  so what protects the build is the lock and never the unit granularity.

Failure 2,
a build script's output gone while its fingerprint stays:

- Decision 1 A:
  cannot occur by design.
  A unit's paths are claimed in the order the reader lists them,
  and in the old layout the fingerprint directory is the first of them
  (`read_old_layout`,
  `package/cargo-shadow/cli/src/lean_unit_reader.rs:222-259`;
  the claim moves them in that order,
  `items_of_unit` and `claim_all`,
  `lean_unit_removal.rs:126-134` and `:206-227`),
  so a claim that stops halfway leaves outputs without a fingerprint,
  which cargo rebuilds from.
  In the new layout a unit is one path,
  so a half claim cannot happen at all.
- Decision 1 B:
  cannot occur either,
  since the whole tree goes.
- Any option that removed `out/` alone would reproduce it,
  and none here does.

Failure 3,
a tree copied from another:

- Every option of decision 1 removes that copy's units on the first pass after it is made,
  because the wrapper keeps the origin's modification times,
  so a copy's units are as old as the origin's.
  What differs is what can be done about it:
  - decision 6 B keeps the copy's units for one bar after the copy,
    because the copy's status-change times are the copy's;
  - decision 5 B makes them young again the first time a build uses them,
    so one build in the copy protects them,
    and a copy nobody builds in is the one nothing needs;
  - the tree this page stands on is such a copy,
    and its 1,857 units are removed by every bar of a day or more under decision 6 A.
  Whatever is chosen,
    the first pass after a copy is the pass that decides whether copies are warm,
    and the record of that pass (decision 12) is where a person would see it.

Failure 4,
a test binary a runner is about to start:

- No option here closes it.
  The process scan sees what is held,
  and `cargo nextest` holds nothing between starting tests.
  What the options change is how often it can happen:
  - any bar shorter than seven days removes the unit of a test binary built between the bar's age and seven days ago,
    which the seven-day grace protects today;
  - a bar of a day also removes the units in trees whose directories were written to today,
    at most 5.25 GiB in 39 trees of sample 3,
    which are the trees a runner is likeliest to run in;
  - a bar of three days removes none of the units in sample 3's trees whose directories were written within a day,
    and a bar of seven days is the grace that protects today;
  - decision 5 B makes a binary the build just listed young for a whole bar,
    because listing the binaries is that build's use of their units;
  - the README's own remedy stands:
    run the tests before a second build of the same workspace,
    or give that build its own build folder.

## The questions for the owner, in the order they must be answered

Thirteen questions in five groups.
This page's head says which of them must be answered before any work starts,
which before the cleanup service is switched on,
which follow from an earlier answer,
and which can wait.
Each question below is written so that it can be read on its own,
and the list of terms after this paragraph is what makes that possible:
every name the questions use is explained there once,
and nowhere else.
No question refers to a later one.
The body of this page,
under "The decisions,
in the order they must be answered",
is where each question's measurements and source lines live.

The bar at the centre of most of them is one rule:
remove a build unit whole,
its fingerprint and its outputs together,
once it was not built for a day.
The owner's own words named a day,
so any other number departs from them,
and every question that offers another number says so where its option stands.

### The terms these questions use

The folder.
`/home/user/.cargo/build` is the account's shared build folder,
and it is account-wide:
every repository's builds write into it.
A tree is one workspace's build folder inside it,
named `<base>/<xx>/<key>/`,
or `<base>/toolchain/<nightly>/<xx>/<key>/` when `cargo-shadow`'s wrapper,
called the shadow,
filed it under a dated nightly.
A profile directory is the `debug`,
`release` or `<triple>/debug` folder inside a tree:
it holds `build/`,
`deps/`,
`incremental/`,
`.fingerprint/` and `examples/`,
and a Cargo lock file that a pass takes before it removes anything from it.
A build unit is one crate's compilation in one profile directory.
In today's layout its fingerprint (the record cargo compares to decide whether the unit is up to date) and its compiled output are one directory,
`<profile>/build/<package>/<unit-hash>/{fingerprint,out}`;
in cargo's older layout they are `.fingerprint/<package>-<hash>/`,
`build/<package>-<hash>/` and the same-hash files under `deps/`.
A fingerprint head is the first part of a unit's fingerprint JSON,
the part that names the compiler that wrote it.
Incremental state is the per-crate scratch cargo keeps beside units,
in `<profile>/incremental/<crate>-<hash>/<session>/`;
it is not part of a unit.

The pass and its rules.
The units pass is the part of `cargo-shadow lean run` that walks profile directories and lets a planner remove things there;
the tree pass is the part that removes whole trees.
The sweep and the caps are the two planners the units pass has today:
the sweep removes units written by a compiler the directory no longer uses,
once they are older than a seven-day grace,
and incremental directories of those older compilers;
the caps evict the oldest units and incremental directories when a profile directory passes its size cap,
which is 24 GiB in the shared folder and 12 GiB in a checkout's own `target/` directory.
The journal is where a pass writes one line per removal,
which under the service is `journalctl --user --unit=cargo-shadow-lean.service`.
The claim is how a removal happens:
every path is renamed into a trash directory,
never replacing anything there,
the path's device and inode are checked again,
and only then is it deleted;
the trash sweep deletes what an earlier pass claimed,
at the start of the next pass.
The recorded position is where the last pass stopped,
so the next one resumes there.
A status-change time,
`ctime`,
is the third time the kernel keeps on a file:
only the kernel writes it,
and a metadata change moves it forward to now.
`mtime-on-use` is cargo's own opt-in experiment,
spelled `-Z mtime-on-use` on a command line or `unstable.mtime_on_use` in a Cargo configuration,
which touches one file of a unit every time a build uses that unit;
it is ignored on a stable toolchain.
A ledger is the small `.cargo-shadow-workspace` file the shadow leaves in a tree,
naming the workspace it belongs to;
a ledger-only tree holds that file and nothing else.

The measurements.
The three samples are this page's own read-only scans of 2026-11-28,
and their scripts with what they printed stand in `doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age-figures/`:
sample 1 is every tree under the build folder's `00` and `01` shard directories,
147 trees holding 30,031 units and 27.00 GiB of them;
sample 2 is every tree under `toolchain/nightly-2026-11-28/` as it stood that day,
79 trees holding 13,086 units and 12.96 GiB,
scanned on that folder's first day;
sample 3 is the 479 trees under `toolchain/nightly-2026-11-16/` that hold a profile directory,
holding 155,304 units and 175.42 GiB.
The measurement record is `doc/troubleshooting/cargo-and-a-build-folder-a-cleanup-by-age-has-partly-emptied.md`,
five arms in which a deletion by age was imitated on a toy workspace and on one small real crate:
arm 1 is a cold build of its four crates,
arm 2 deletes three dependency units and rebuilds,
arm 3 deletes outputs and fingerprints in four orders,
arm 4 deletes under a running build,
and arm 5 deletes eighteen files inside incremental sessions.
The copy is the tree `00/9f3e5b99417829`:
a build state the wrapper copied from another worktree on 2026-11-28,
whose files keep the origin's modification times from a build of 2026-11-19.

### Group 1: what is removed, by what rule, and where

#### Question 1. When a unit goes, what goes with it

The question is whether the cleanup removes one build unit,
or a whole tree.

**A.
One unit,
in both of the layouts this folder holds.**
It removes the unit's fingerprint directory,
its `out/` directory and its `run/` directory together,
and in cargo's older layout the `.fingerprint/<package>-<hash>`,
`build/<package>-<hash>` and same-hash `deps/` files together.
Nothing is stored and nothing changes for good;
the tool's reader already returns exactly those paths,
and its removal already claims them under the profile directory's lock.
It gives up nothing a rebuild cannot restore:
a wrong removal costs one unit's compile,
and a unit is smaller than most of the space a pass wants back,
so a pass moves many thousands of entries.
Example:
the copy is 1,857 units,
so 1,857 removals of one path each.

**B.
A whole tree,
once the tree's newest entry is older than the day.**
It removes the tree directory when nothing in it was written for a day,
one claim and one log line per tree instead of thousands.
It changes nothing for good and stores nothing.
It gives up the warm units in a tree that a build used this morning,
and it replaces the tree pass's evidence rules (does the workspace exist,
is the toolchain pinned) with a directory timestamp
that a copied tree also moves.
Example:
under this rule the most it takes of sample 1's 27.00 GiB is 19.99 GiB,
because the 6 trees whose directories were written within a day,
holding 5,861 of the units a day would remove,
are spared;
that is less than the 25.48 GiB the unit rule removes,
so it is not a byte gain.

**Ranking:
A > B.**
A removes what the owner named,
and it is the object that keeps every unit a build still used under the reading this page recommends for what an age means;
B takes no more bytes than A while reaching units whose own times are within the day through a tree's older ones.
B's only gain is claims and log lines,
which is effort saved and not a reason to rank it first.

**What this answer settles or makes moot.**
B answers the next question by itself:
a cleanup that removes trees by age has replaced the tree rule,
so Question 2's options A and B would contradict it.
B also makes Questions 3,
5,
6,
9 and 11 moot,
because each of them is about units or about which files an age on a tree would read.
A leaves all of them open.

#### Question 2. Does the cleanup keep the tree rule it has today

`cargo-shadow lean` today removes whole trees,
and one of its reasons is a dated nightly that no checkout pins.
This is a fact about the tool as it ships,
and it is what waits for the answer below:
at 2026-11-29T07:27:52-05:00 seven of this repository's 23 checkouts still pin `nightly-2026-11-16` and one pins `nightly-2026-11-28`,
so the rule removes nothing now.
The day the last checkout of a group moves to a newer nightly,
that nightly is uninstalled by another step of the same pass at the first run after the move,
and every tree under it goes seven days after its own last write,
live workspace or not:
12,514 trees under `nightly-2026-11-16`,
of which 479 are built,
or 133 under `nightly-2026-11-28`.
At most 144 of the 12,514 are already past those seven days.
The owner's answer of 2026-11-28 leaves this rule's fate open in so many words.

**A.
Keep it as it ships.**
It removes a tree when its workspace is gone (seven days),
when its dated nightly is pinned by no checkout (seven days,
asked first),
or when nothing identifies it (twenty-one days),
under the tree's profile locks,
a fresh activity read and a process scan.
Nothing is stored and nothing changes.
It gives up the cache of a live workspace whose checkout has moved to a new nightly;
a build that names that nightly explicitly then finds a toolchain rustup no longer has.
Example:
the 479 built trees under `nightly-2026-11-16` hold sample 3's 175.42 GiB,
and they leave within seven days of the last pin moving.

**B.
Keep it,
without the retired-toolchain part.**
A tree goes only when its workspace is gone (seven days) or nothing identifies it (twenty-one days).
Nothing is stored and nothing changes.
It gives up everything the retired part removes and no other part does:
12,647 trees at this reading,
12,035 of them holding nothing but the shadow's ledger file,
stay while their workspaces exist,
and no rule of the tree pass bounds them.
The toolchains step of the same pass still uninstalls the nightly,
so B keeps the trees and not the toolchain.
Example:
the 12,035 ledger-only trees under `nightly-2026-11-16` stay until the checkout each names is removed from this repository,
unless a bar removes their units first.

**C.
Drop the tree rule.**
A tree is never removed;
the units pass empties a tree whose workspace is gone,
and its directories and ledger stay.
Nothing is stored.
It gives up every empty tree and every ledger-only tree,
because the units pass needs a profile directory and a lock file
and a ledger-only tree has neither:
12,035 ledger-only trees under `nightly-2026-11-16`,
43 under `nightly-2026-11-28`,
40 under `nightly-2026-11-29`.
Example:
a round's worktree that is removed leaves its tree,
and under C it stays with its ledger and nothing reports it.

**Ranking:
A > B > C.**
A removes the bytes a nightly move leaves behind and no ordinary build reads again,
where B keeps 12,647 trees and sample 3's 175.42 GiB until each checkout is removed,
or until a bar removes their units if Question 3 answers A;
A's price is that a build naming a retired nightly finds no toolchain,
which no checkout's pin does.
B removes everything C removes and the trees whose workspace is gone as well,
so C's only gain is that no rule reads a workspace,
at the cost of every empty tree in the folder.

**What this answer settles or makes moot.**
This is the one question whose answer changes what the tool does the moment the cleanup service is switched on.
A makes Question 3's bar a second rule over bytes the tree pass may remove first,
and in sample 3 it removes all of them within seven days of the last pin moving.
B and C leave those bytes to the units pass,
and C also leaves every empty and ledger-only tree in the folder.
Nothing here decides what a removal takes,
which is Question 1.

#### Question 3. Is there an age rule at all, and what becomes of the two rules the units pass has

The units pass today runs two rules over each profile directory:
the sweep and the caps,
as the terms above describe them.

**A.
Add the day as a third rule,
after the sweep and before the cap.**
It runs where the other two already run,
on the same directories,
in the same pass,
with the same recorded position.
Nothing is stored and nothing changes for good.
It gives up one more read of every unit's fingerprint head per profile directory (a planner with nothing to remove takes no lock),
and the pass grows by a rule.
Example:
sample 3's seven-day bar selects exactly the 6,705 units the sweep's own rule selects,
and a one-day bar selects 132,030.

**B.
Replace the sweep with the day.**
One rule over units,
whatever compiler wrote them,
and the caps stay.
Nothing is stored.
It gives up the sweep's other removal:
the incremental directories written before the newest compiler's first unit,
20.52 GiB in sample 3 and 26.92 GiB in sample 2.
For units it gives up nothing,
because the sweep removes a unit only when it is more than seven days old,
so a bar of one,
three or seven days removes every unit the sweep would.
Example:
sample 3's sweep set and a seven-day bar's set are the same 6,705 units.

**C.
Keep the two rules and add no age rule.**
Nothing new runs.
Nothing is stored and nothing changes.
It gives up any bound by age:
a cap bounds one profile directory,
and the sweep reaches a directory only after its compiler changes,
so a folder of 17,174 trees grows by every build in every live workspace that stays under its cap.
Example:
no rule has ever run over all of this folder,
so its growth is not something these two were tried on and failed.

**Ranking:
A > C > B.**
A adds the one rule C lacks,
and C's cap bounds one directory while its sweep needs a toolchain change.
C keeps the sweep,
which is the only rule that removes older-compiler incremental state (26.92 GiB in sample 2),
where B trades that away for one fewer rule and gains no unit removal,
since its bar already removes every unit the sweep would.

**What this answer settles or makes moot.**
C makes Questions 4,
7,
8,
9 and 11 moot:
with no age rule,
nothing asks where the bar reaches,
how long it is,
whether a run may name another number,
what happens to the units above a removed one,
or whether it reaches incremental state.
A and B both leave all five open,
and the two of them differ only in what becomes of the sweep.

#### Question 4. Does the day reach each checkout's own `target/` directory, or only the shared build folder

The units pass reads two lists of directories:
the shared build folder,
and each checkout's own `target/` directory,
which the same loop visits with the 12 GiB cap.
A new age rule in that loop reaches both unless it is told not to.

**A.
The shared folder only.**
The age rule is given the shared folder's profile directories;
the checkouts keep the sweep and their 12 GiB cap.
Nothing is stored.
It gives up a bound by age on the checkouts' directories,
which are bounded per directory at 12 GiB and in no other way:
23 checkouts at their cap would be about 276 GiB,
and whether any sits at its cap was not measured.
Example:
the largest in-tree profile directory the cap was set from held 7.35 GiB in 2026-11-07,
so the cap evicts nothing there today.

**B.
Both.**
The age rule is given every directory the pass already lists,
each judged by the day and then by its own cap.
Nothing is stored.
It gives up a deletion inside a checkout's working tree,
where the build it could strand is the person's own;
the lock still excludes a cooperating build,
but a build that bypasses the shadow's configuration writes no use time there,
so a unit's age there is its build time and nothing else.
Example:
none of the 23 checkouts' `target/` directories was counted or sized in this work,
so what this option would remove is unknown.

**Ranking:
not ordered,
because nothing measured option B's object.**
Every sample on this page counts the shared folder and nothing else,
so neither what B would remove nor what A gives up was measured.
What would order them is a count and an age of the checkouts' `target/` directories,
which is a read-only scan of named paths and no walk of the shared folder.
The owner's words name "cargo's build folder",
which is A;
answering B departs from them.

**What this answer settles or makes moot.**
Nothing later turns on it except the reach of the rule the bar's number and its lock are asked about,
which are the same either way.
It is one of the two answers a first build takes narrowly (A) while the broader one waits.

### Group 2: what the day reads

#### Question 5. Does "not built for a day" read the unit's last build, or its last use

What the tool reads today is the unit's own last build time,
which cargo writes when the build finishes.
Cargo has an experiment that instead touches one file of a unit each time a build uses the unit,
which would let the same rule read "not used for a day".

**A.
The last build,
as the tool reads it today.**
It reads the modification time of `invoked.timestamp` where cargo wrote one and of the fingerprint JSON otherwise.
Nothing is stored,
no configuration changes,
and the reader does not change;
every build keeps writing nothing when everything is fresh.
It gives up knowing whether a unit was used:
in a tree whose directories are newer than its units,
a day removes 5.25 GiB of sample 3 and 5.49 GiB of sample 1,
which are floors and not counts.
Example:
the `zerovec` unit of the copy reads 2026-11-19,
so every bar of a day or more removes it,
although no build has run in that copy since it was made.

**B.
The last use,
through cargo's `mtime-on-use` experiment.**
Cargo touches the unit's fingerprint hash file on every build that uses the unit,
and the reader then reads that file's modification time instead.
It changes for good what the folder's evidence means:
a unit's time becomes its last use,
and the sweep's and caps' seven-day grace reads last use too,
which keeps more units.
It gives up the property that a fresh build writes nothing (one small write per used unit per build),
and it depends on a nightly-only experiment;
a build that bypasses the shadow's configuration,
and a container build,
keep writing nothing and read "last built".
It also pauses deletion by age for one whole bar:
until a bar has passed since the experiment was configured,
the age planner removes nothing at all,
because until then every file in the folder carries its build's time and not a use's.
Example:
in the toy workspace,
a fresh build with the experiment off wrote nothing at all,
and with it on wrote one file.

**Ranking:
B > A.**
B measures the fact a cleaner needs,
and A measures a proxy that is wrong where this folder is used most,
in a tree a build wrote to after it built the units;
B's price is one small write per used unit per build plus one bar in which nothing is removed by age,
and A's advantage is that it needs no configuration and pauses nothing,
which is effort saved and not a reason to rank it first.

**What this answer settles or makes moot.**
It fixes which file an age is read from,
and so it decides the next question's subject:
what floors that reading.
It also decides what the number in Question 7 counts and what the sweep's own grace means,
because the reader produces one time for all of them.

#### Question 6. Does the file's status-change time floor the day

A copied tree keeps the origin's modification times,
so a copy's units look as old as the origin's.
The kernel also keeps a status-change time on each file,
which no tool can set,
and a copy's files get the copy's.

**A.
No floor.**
The day is the time the question above names,
and nothing else.
Nothing is stored and nothing changes.
It gives up copied trees:
a copy's units read as old as the origin's,
so the first pass after a copy removes what the copy was made to keep.
Example:
the copy was made on 2026-11-28 from an origin built on 2026-11-19,
and every bar of a day or more removes its 1,857 units.

**B.
The newer of that time and the file's status-change time.**
The reader takes whichever is later.
It changes for good that a copied tree's units are young for one day after the copy,
and it gives a person a second time to read:
the pair tells a copy from a write.
It gives up the plain reading that an old unit is old,
because any metadata change on a survivor (a `chmod`) makes it read young;
how often that happens to a real unit here was not measured.
It is blind to a dataset snapshot,
which keeps the origin's inodes and so the origin's status-change time.
Example:
the same `zerovec` unit under B reads 2026-11-28 03:30:45,
seventeen hours before the scan,
so a day keeps it.

**Ranking:
B > A.**
A removes a copy's units at the first pass after the copy,
and this folder holds copies;
B keeps them for one day at the cost of one field of a `stat` the reader already makes,
and A's advantage,
that an old unit always reads old,
is exactly what B gives up on purpose.

**What this answer settles or makes moot.**
Nothing later turns on it except the meaning of the sweep's and the caps' grace,
which it also floors.
It is the second of the two answers a first build needs before it can read an age at all.

### Group 3: the day itself

#### Question 7. What the day is

The owner's words name a day.
Any other number is a departure from them,
and this question is where that departure would be taken.
What each number does on this machine,
in the two samples that hold units old enough to measure:
a day removes 147.03 GiB of sample 3's 175.42 GiB and 25.48 GiB of sample 1's 27.00 GiB;
three days removes 10.39 GiB and 23.52 GiB;
seven days removes 7.27 GiB and 20.58 GiB.
None of them removes anything in sample 2,
and that is a first-day fact about a folder made when its toolchain was pinned.
Two things belong beside those figures.
Sample 3 is the built trees under a nightly that seven checkouts still pin,
and Question 2's option A removes every one of those trees seven idle days after the last pin leaves,
so a bar's numbers there are what it removes before that rule empties the folder.
And in both samples the seven-day bar selects exactly the set the shipped sweep selects,
so the seven-day row is what the tool already removes at its first units pass,
before any bar exists.
Two measured facts run against each other and neither is a count of what the folder needs:
the longer the day,
the fewer bytes come back;
and the shorter the day,
the more likely a test binary is removed between its build and its run,
because today the sweep and the caps protect any unit used within seven days.
One more measurement,
a proxy and not a count:
this machine's worktrees were idle,
at one moment on 2026-11-07,
a median of 5.4 days and 6.9 days at the 75th percentile.

**A.
One day.**
Removes a unit more than 24 hours old.
It changes for good that the folder stays near a day's builds per tree.
It gives up the warm cache of the previous working day,
and it is below the seven-day protection a test binary has today.
Example:
the copy loses all 1,857 units at the first pass after it is made.

**B.
Three days.**
The same rule at 72 hours.
Nothing is stored.
It gives up the units a build wrote two or three days ago,
and it still removes the unit of a test binary built one to three days ago.
Example:
sample 3 keeps 165.03 GiB of units instead of 28.39 GiB.

**C.
Seven days.**
The same rule at a week,
which is the grace the sweep and the caps already use.
Nothing is stored.
It gives up 139.76 GiB of sample 3's units against a day,
and it leaves the folder at 168.15 GiB there,
so a folder of 3.2 TiB keeps the growth the owner suspended a 24-hour rule over.
Example:
sample 3 removes 7.27 GiB,
and a test binary built six days ago is kept.

**Ranking:
withdrawn.**
The samples order what each day removes and keeps inside three sets of trees,
and they cannot order what any of them delivers,
because nothing measured says what the removed units would have been used for,
and the recompile cost was measured only for a toy workspace and one real crate.
A is the owner's day;
B and C depart from it,
and that departure is what this question asks.
Two measurements would order them and neither is taken:
a read-only scan of the whole folder at each number,
which Question 8's options exist to get from the tool itself,
and a record of the gap between two builds of one tree,
which turns the idle statistic above from a proxy into a rate of use.
Until one of them exists,
the owner's own preference between a shorter bar and a longer one is what decides.

**What this answer settles or makes moot.**
It sets the number the next question is about overriding,
and it is the number a real run and the service's pass use.

#### Question 8. May one run name a different day

However the question above is answered,
the tool holds one number at a time.
This asks whether a person may pass another number to one run.

**A.
One number in the tool,
and no per-run option.**
The number is a constant,
and the service,
a dry run and a real run all use it.
Nothing is stored.
It gives up the tool's own way to see another day's removals:
a person must change the constant and build again,
or scan the folder read-only with a script.
Example:
with the constant at three days,
a dry run of a one-day pass is not expressible.

**B1.
A stated number,
and an option a dry run may use.**
`--age-days <n>` overrides the constant for one run that removes nothing.
A real run and the service's pass always use the constant,
and every report names the number it used.
It changes nothing for good beyond that,
and it stores the number in the report.
It gives up a second place a number lives,
and the tool still offers no way to delete by another number without a build.
It does not give a folder-wide answer in one command:
a dry run has the same five-hour default deadline a real run has,
a pass over every profile directory is longer than that,
and a dry run never moves the recorded position,
so each one covers only the range it reached.
Example:
`cargo-shadow lean run --dry-run --only units --age-days 1 --deadline-minutes 1800` would give the one-day figure for the share of the folder it reached.

**B2.
The same option,
honoured by a real run too.**
Everything B1 does,
and a real run also removes by the number it was given.
It changes for good that a person can delete by another bar without a build.
It gives up the guarantee that a deletion happened at the number the service uses:
a hand run at one day removes what the service's seven-day pass would have kept,
and a mistyped number is a deletion.
Example:
a real run at one day over sample 3 would remove 147.03 GiB where the service's own number would have kept it.

**Ranking:
B1 > B2 > A.**
B1 delivers the measurement B2 delivers and keeps every deletion at the service's own number,
where B2 buys the same measurement with deletions at numbers no service pass uses.
B2 delivers the figure A cannot,
at the price of an unreviewed deletion,
and A delivers only a number that cannot be examined by the tool's own means.

**What this answer settles or makes moot.**
It decides how Question 7's number is examined over the real folder,
and nothing else turns on it.

### Group 4: how a removal is carried out

#### Question 9. What happens to a unit that another unit links against

A unit's fingerprint records the units it was built from,
so a pass can tell that removing one unit makes the units above it rebuild.
The question is whether it should care.

**A.
Remove on the day's evidence alone,
and let the units above rebuild.**
One rule,
one file read per unit.
Nothing is stored.
It gives up the warm units above every removed unit:
arm 2 of the measurement record measured a cascade rebuilding a binary in 279 ms against 30 to 60 ms warm,
5 to 9 times,
and that figure holds because the rebuilt units kept their incremental sessions;
where incremental state goes too,
the nearer figure is arm 1's 29 to 35.
It also removes exactly the registry units that nothing rewrites.
Example:
in the copy nothing is newer than `zerovec`,
so it goes and the units above it rebuild.

**B.
Remove a unit only when no unit within the day depends on it.**
It reads every unit's fingerprint JSON in the directory,
indexes units by the hash their own hash file holds,
and resolves each recorded dependency by the hash the dependency record carries,
so no name match is needed.
It changes for good that a build's warm chain is never broken by a removal this rule allows.
It gives up bytes in a tree in daily use:
an old unit with a young dependant stays until the dependant is old too.
It is unbuilt,
it needs one JSON read per unit per directory,
and when a build names a target,
a unit's dependants sit in another profile directory,
so it needs two directories held at once.
Example:
in a tree a build touched this morning,
`zerovec` stays while the app's unit is young;
under a last-use reading it delivers almost nothing,
because a build touches every unit of the chain.

**C.
Remove the unit together with the units above it.**
The same relation used the other way.
Nothing is stored.
It gives up the units the day exists to keep:
the dependants of an old unit are the ones a recent build wrote,
and they go although their own times are within the day.
Example:
in a live tree it removes this morning's units because an old registry crate sits under them.

**Ranking:
A > B > C.**
A bounds a tree in daily use,
where the folder grows,
and under a last-use reading B removes nearly the same set at the price of a JSON read per unit and two directories locked at once;
A's price is the measured cascade,
paid once per bar per tree.
B keeps every unit within the day and C removes them,
and C's byte gain does not change the rebuild cost,
which is the same recompile either way.

**What this answer settles or makes moot.**
It decides whether the bar needs a second read of every unit,
and so what the planner costs.
It is one of the two answers a first build takes narrowly (A) while the broader one waits.

#### Question 10. What lock is taken, and what a build that meets the cleanup does

Cargo takes an exclusive lock on a profile directory's `.cargo-build-lock` for the whole time it computes fingerprints and builds,
so a cleaner can take the same lock,
or not.
The owner's words ask for removal "under cargo's own lock" and leave open which lock and how a build meets it,
so the two options that take no lock say where they stand.

**A.
The profile directory's lock files,
taken without waiting,
and a busy directory skipped.**
Exactly what the tool does today:
open each of `.cargo-build-lock`,
`.cargo-lock` and `.cargo-artifact-lock` that exists,
try each exclusively,
and skip the directory if any is held,
has a waiter,
cannot be locked,
or none exists.
Nothing is stored and nothing changes.
It gives up a busy directory for a whole cycle of the pass,
because a skipped directory counts as judged and the pass resumes past it.
Example:
in the toy probe a build printed `Blocking waiting for file lock on build directory` and finished after the release with nothing broken;
the reverse,
a build meeting the cleaner's lock,
waits for the second read,
the trash sweep and every claim.

**B.
The same locks,
with a bounded wait.**
When the lock is busy,
wait up to a stated time,
then classify and remove.
Nothing is stored.
It gives up the pass's own time,
and each waiting cleaner becomes a waiter in `/proc/locks`,
which is the state the tool refuses as a build about to start.
Example:
a cold build of a 135-package crate takes 85 to 103 seconds,
so a shorter bound turns every wait into a skip.

**C.
No lock,
with the process scan alone as the proof.**
This option departs from the owner's words,
which ask for a lock.
It removes without the lock,
relying on the scan and on checks before and after the claim.
Nothing is stored.
It gives up what arm 4 of the measurement record measured:
a deletion under a running build that had already judged three units fresh failed with exit 101.
Example:
that arm used a marker file and `find`,
with no process scan and no lock.

**D.
No lock,
and the lock table read immediately before each claim.**
This option departs from the owner's words as well.
It reads `/proc/locks` and the process table and re-reads both immediately before each claim.
Nothing is stored.
It gives up the window between the last read and the claim,
whose width was not measured,
for a saving of one system call per lock file per directory.
Example:
sample 1's 70 profile directories and sample 3's 566 would each save that call and keep the risk.

**Ranking:
A > B > D > C.**
A and B take the same lock and A spends no pass time waiting;
the price of a skip is one cycle,
while the price of a wait is the pass's own bound,
every pass,
on a directory that always builds.
B keeps the proof and pays only in time,
where D gives up the proof for one system call per lock file.
D and C take no lock at all,
and D narrows the window it leaves by one read before each claim;
that narrowing was not measured,
so neither ranks above B,
whose proof is the lock.

**What this answer settles or makes moot.**
It decides the proof every removal carries in the journal,
which is what Question 12's record would show.
It is one of the two answers a first build takes narrowly (A) while the broader one waits.

#### Question 11. Does the day reach incremental state

Cargo also writes per-crate incremental state beside the units,
and a build that finds everything fresh does not touch it.
It is not part of a unit,
so a rule over units does not reach it.
Something does bound it today:
the caps evict incremental directories oldest first when a profile directory passes its cap,
and the sweep removes the ones written before the newest compiler's first unit.
Neither bounds it in total.

**A.
Leave it.**
The day removes units only.
Nothing is stored.
It gives up 26.92 GiB in sample 2,
twice that sample's 12.96 GiB of units,
to the 24 GiB per-directory cap and to the sweep.
Example:
sample 2's 26.92 GiB sit in 43 profile directories,
about 0.63 GiB each,
well under the cap,
so the cap removes none of it today.

**B.
Extend the day to an incremental directory whose own write is older than it.**
The same rule,
one more kind of entry;
the planner interface already returns incremental directories beside units.
Nothing is stored beyond the removal.
It gives up a deferred cost:
the next recompile of a crate in a tree that is otherwise used is slower,
and arm 3C saw that cost as nothing while arm 5 deleted 18 files and saw nothing change.
Example:
sample 2's 445 directories were not aged,
so what this rule would remove there is what a dry run would show.

**Ranking:
not ordered.**
The two differ in a cost this page has no measurement of,
and Question 7 withdrew its ranking for the same reason.
What would order them is the age of sample 2's incremental directories and one recompile after a removal,
neither of which was taken.

**What this answer settles or makes moot.**
It decides whether the cascade cost in Question 9 is the record's 5 to 9 or its 29 to 35,
and nothing else turns on it.
It is the answer a first build takes narrowly (A).

### Group 5: what is left behind and what a person can read

#### Question 12. What a person can read after a pass, and what the pass says it left

**A.
The journal line only,
as today,
and no line for a skipped directory or left incremental state.**
Each removal writes one line to standard error,
which under the service lands in the journal,
with the proof of each removal.
Nothing is stored.
It gives up a record that outlives the journal's retention,
and any answer to the question a person asks of a full directory.
Example:
sample 3's one-day pass writes 132,030 lines,
and not one says a directory was skipped.

**B.
A per-pass record in the tool's state directory,
with what the pass left.**
One file per pass,
with the day,
the rules,
one line per removal and one line per directory skipped or judged clean,
at 0600,
keeping the last few.
It changes for good that a person can answer "what went,
what stayed,
and why" without the journal.
It gives up disk and one more file shape to keep,
and 132,030 lines is still a file a person cannot read.
Example:
the dry run the owner's record names before the service was installed was kept only as a terminal transcript,
naming 1,382 of 16,646 trees judged and 37 that would be removed (21.15 GiB).

**C.
B's record with a per-tree summary first.**
The first section is per tree and per rule,
the second the per-unit lines under a stated cap.
Nothing more is stored.
It gives up completeness of the per-unit lines when the cap is reached,
which the record must say.
Example:
sample 3's one-day pass becomes a page of per-tree lines and a capped sample.

**Ranking:
C > B > A.**
C keeps B's coverage and adds the per-tree summary without which 132,030 lines answer nothing,
for one stated cap;
B is the first thing here that outlives the journal and the first that says what a pass left,
and A can answer neither.

**What this answer settles or makes moot.**
Nothing else turns on it,
and no first build depends on it:
A is what ships today.

#### Question 13. What the pass does about trees that hold nothing but the shadow's ledger file

Wherever a shadowed `cargo` runs,
the shadow leaves a small file naming the workspace in the tree's folder,
even when nothing was built there.
At this reading 12,035 trees under `nightly-2026-11-16` hold nothing but that file,
and 43 and 40 under the two newer nightlies.
Such a tree has no profile directory,
so the units pass spends a listing on it and judges nothing.
Which workspaces those trees name was not read:
39 tracked workspace roots per checkout,
against 12,078 ledger-only trees under the two older nightlies,
means at most 897 of them can belong to a tracked workspace of this repository's 23 checkouts.

**A.
Leave both as they are.**
The shadow keeps writing the file and the units pass keeps listing every tree.
Nothing is stored and nothing changes.
It gives up a directory and a small file per workspace a shadowed cargo ran in,
and a listing per tree per pass (17,174 at this reading),
which was measured nowhere.
Example:
the 12,035 ledger-only trees under `nightly-2026-11-16` are kept while their workspaces exist,
which under Question 2's option A lasts until that nightly is retired.

**B.
Let the tree pass remove a tree that holds only a ledger,
once it is idle.**
A new arm in the tree pass:
a tree that holds nothing but the ledger file,
and whose own newest write is older than the idle period,
goes whole.
It holds no unit and no profile directory,
so it costs a rebuild nothing,
and the next shadowed `cargo` writes it again.
It changes for good that a record of a workspace is no longer kept for the workspace's whole life.
It gives up the evidence a built tree is judged by,
for those trees only,
so the rule has to read "nothing but a ledger" and not "a tree without a profile directory";
and a build in that workspace pays one folder creation and one ledger write.
Example:
the 12,078 ledger-only trees under the two older nightlies and the 40 under `nightly-2026-11-29` would go at the first pass after their own idle period.

**C.
Stop leaving a ledger where nothing was built.**
The shadow writes the ledger after the child `cargo` ends,
and only if that run wrote something into the tree.
That is a different write at a different moment:
today the shadow writes the ledger before it starts the child,
so at that moment it cannot know what the run will build.
It changes for good that a future run which builds nothing leaves no tree at all.
It gives up everything already there:
the 12,078 and the 40 keep the ledgers they have,
so no existing directory goes,
and nothing it does is visible for a bar.
Example:
a `cargo metadata` in a workspace nothing builds in leaves one tree today;
under C it leaves none,
and the trees already there stay as they are.

**Ranking:
B > A > C.**
B removes the directories A keeps,
and it does so without changing the shadow or the evidence a built tree is judged by,
where A's gain is that no rule reads a ledger for a tree holding nothing else.
A removes nothing and changes nothing,
and C also removes nothing that exists,
while C changes the write every build goes through;
C's advantage is future trees that are never made,
which nothing measured and no bar shows.

**What this answer settles or makes moot.**
Nothing else turns on it.
The cost it weighs was measured nowhere,
so it can wait until that cost exists,
and a first build takes A.

## What was not measured

- Nothing was walked inside a tree on this revision.
  The folder's tree count comes from `count-build-base-trees.ts`,
  which lists each shard once,
  `stat`s each tree,
  and lists each tree to three directories deep to find its profile directories,
  and so do its per-toolchain split and its ledger-only counts.
  That reading,
  and the three samples' scans,
  are of 2026-11-28 and 2026-11-29 and were not repeated here:
  this revision's rules forbid reading inside the build folder,
  so what it measured itself is the names of single named folders (`build-base-names-2026-11-29.txt`) and the checkouts' pins.
- Which workspace each of the 12,078 ledger-only trees names was not read,
  so how many of them belong to a workspace that exists is unknown;
  the page states the repository's own bound on how many can belong to a tracked workspace,
  and nothing more.
- No ledger-only tree's file was opened,
  so the count of trees a ledger-only arm of the tree pass would remove is unknown.
- The checkouts' own `target/` directories were not counted,
  aged or sized,
  so decision 4's option B has no figure at all.
- The tree pass was not run,
  in a dry run or otherwise,
  so which of those 12,514 trees it would find idle was not measured;
  the 144 this page names is a ceiling taken from the trees' own directories,
  because the pass reads each unit's fingerprint directory as well and can only find fewer idle.
- Which trees the pass would find with their workspace gone was not measured either,
  so how much of the 4,445 template-shape trees its workspace arm would reach is unknown.
- No unit was removed on the real folder,
  so the pass's cost in a real removal is not measured;
  the plan's figures (0.71 s per tree,
  0.52 s per profile directory) are the only ones.
- The cost of a rebuild a bar causes was not measured for any real crate but the 135-package one:
  the record's factors (5 to 9 times warm for a dependency cascade in the toy workspace,
  27 to 32 for a build whose outputs went and whose fingerprints stayed,
  29 to 35 for the whole cold build of the toy workspace's four crates,
  36 to 41 for one small real crate,
  and roughly 250 to 300 for the 135-package crate) are the whole of it,
  and none of them was taken on a tree a bar had emptied.
- No scan covered the whole folder:
  the three samples are 147,
  79 and 479 trees of 16,800,
  and the folder-wide figures this page quotes (16,800 trees,
  3.2 TiB used,
  35,272,159 inodes) are listings and `df`,
  not measurements of units.
  So what any bar would remove from the folder is unknown.
- Which trees of the samples are copies of another tree was not measured,
  so the share of "trees written to within a day" that is copies is unknown.
  One tree was read and is a copy (the example),
  and that is the whole of the evidence.
- The GiB figures are allocated bytes,
  not freed disk;
  where trees share extents,
  deleting one copy frees nothing,
  and that was not measured.
- The age of an incremental directory was not measured,
  and neither was the cost of losing one beyond arm 3C's 53 ms and arm 5's 18 files.
- Whether a copied tree's units actually validate in their new workspace was not run;
  it rests on cargo's source (a path source hashes relative to the workspace root)
  and on the wrapper's own record that it reuses the state for registry and git dependencies.
- Whether `-Z mtime-on-use` writes anything outside the fingerprint hash file in a larger workspace,
  and what it costs on a build of 155,304 units,
  was not measured;
  the probe was one unit in a toy workspace.
- How long one unit's compile holds the build lock was not measured;
  the 200-attempt probe shows only that the lock was held at some moment in four seconds.
- The dependency relation was not resolved by a program of this work:
  the tuple carries the dependency's own fingerprint hash,
  which is what a unit's hash file holds,
  but no reader was written,
  so decision 9's option B is unbuilt and its cost in reads is an estimate.
- The reader change decision 5 option B needs was not written or tried.
- The fixture of this revision cannot give a file an old status-change time,
  because only the kernel writes it;
  what it measures is the direction a metadata change moves it.
  No snapshot was made on this host,
  so what a dataset snapshot keeps is stated from the kernel's rules and not measured here.
- The 624 unreadable units of sample 3 and the 10 of sample 2 were counted,
  not diagnosed.
  They stay under any bar as well:
  the reader refuses a unit whose first JSON field is not the `rustc` number,
  and a refused unit is reported and never removed
  (`ProfileUnits.unreadable`,
  `lean_unit_reader.rs:75-90`).
- No probe ran a container's cargo against a lock the host holds;
  that rests on the plan's probe of 2026-11-04.
- Whether a bar's own removals count as activity for the tree pass was read from the code and not probed:
  a claim is a rename,
  and a rename moves the mtime of the directory it leaves,
  so a tree the bar has emptied should read as written at that moment and wait a further idle period.
  No run of the tool was made to watch that happen.
- The service's own journal was not read,
  and no unit of the service was started.
- No pass was run beside a concurrent build,
  so what a skipped directory costs across a series of passes is not measured,
  and today's length of one cycle of the units pass is unknown.
- Of the folder,
  only one tree was listed at all (the example),
  read-only,
  and only the directories and files this page names.
- How often a metadata change makes an organically built unit read young under decision 6 B was not measured.
- Whether the build folder's dataset carries snapshots was not listed;
  its name ends in `nosnap`,
  which is a name and not a reading.

## The outside sources, with their links

Cargo at `ae8f06eb41b8c4a534d0f280f1b9d287f45ead73`,
the commit the installed `cargo 1.102.0-nightly (ae8f06eb4 2026-11-21)` reports.
Each link is to the passage this page cites,
and each line range was fetched again at that commit while this text was written,
as ten files whose sha256 sums this revision recorded and checked (`fetched-source-sha256.txt`).

- The build directory's lock,
  its fine-grain variant,
  the NFS case,
  the target directory's two lock files and their purpose,
  and the words about blocking:
  [src/compiler/layout.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/layout.rs#L261-L305),
  [the triple it pushes for a named target](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/layout.rs#L239-L243)
  and [its doc comment](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/layout.rs#L225).
- `flock`,
  the message a contended attempt prints,
  and the shim over `File::lock`:
  [src/util/flock.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/util/flock.rs#L418-L445)
  and [the shim](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/util/flock.rs#L494-L506).
- The order a build takes the lock and then computes fingerprints,
  and the runner that consumes itself so the lock drops:
  [src/compiler/build_runner/mod.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/build_runner/mod.rs#L169-L195)
  and [the layouts it prepares, one host and one per target kind](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/build_runner/mod.rs#L417-L448).
- What a build writes,
  the timestamp file,
  the rewind,
  the truncation,
  and the fresh no-op:
  [the fingerprint files](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L140-L144),
  [the rewind](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L251-L258),
  [the truncation](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L549-L556),
  [the write](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L1970-L1988)
  and [the fresh arm](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L503).
- `mtime-on-use` in the code and in the book:
  [the comparison and the touch](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L2016-L2028)
  and [the unstable reference](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/doc/book/src/reference/unstable.md#L174-L183).
- The dependency graph a fingerprint records,
  and the three ways a dependant goes stale:
  [the dependency record](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L599-L611),
  [its constructor](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L1411-L1437),
  [what the JSON carries of it, the dependency's own fingerprint hash](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L761-L773),
  [a dependency's changed information](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L1225-L1229),
  [a stale dependency's files](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L1294-L1310)
  and [a dependency built after the dependant](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L1316-L1330).
- Every unit of the closure checked,
  and the recursion into dependencies:
  [src/compiler/mod.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/mod.rs#L243-L291).
- The unit directory's file names,
  the per-unit lock path,
  the message cache and the metadata hash:
  [src/compiler/build_runner/compilation_files.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/build_runner/compilation_files.rs#L318-L329),
  [the directory a unit's fingerprint goes in, by its kind](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/build_runner/compilation_files.rs#L312-L315),
  [the message cache](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/build_runner/compilation_files.rs#L362-L365)
  and [the metadata hash](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/build_runner/compilation_files.rs#L974-L980),
  with [src/workspace/source_id.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/workspace/source_id.rs#L562-L579).
- Garbage collection reaching only the global cache:
  [src/workspace/gc.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/workspace/gc.rs#L282-L288).
- `cargo clean` without a spec taking no lock,
  and `cargo clean -p` asking for both:
  [src/ops/cargo_clean.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/ops/cargo_clean.rs#L126-L139)
  and [the package clean](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/ops/cargo_clean.rs#L201).

`cargo-sweep` at `94a7cf012d40d314896c0fa6986132b0a1e931ba`,
which is the head of its `master` branch as read on 2026-11-29,
and that commit is dated 2026-05-26T07:25:59Z:

- The age judgement by access time:
  [src/fingerprint.rs](https://github.com/holmgr/cargo-sweep/blob/94a7cf012d40d314896c0fa6986132b0a1e931ba/src/fingerprint.rs#L109-L123).
- The directory it reads,
  which is `cargo metadata`'s target directory:
  [src/main.rs](https://github.com/holmgr/cargo-sweep/blob/94a7cf012d40d314896c0fa6986132b0a1e931ba/src/main.rs#L63-L67).

## What this page's figures rest on

Every count and every fixture this page uses now has its script and what it printed in one place,
`doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age-figures/`,
whose `README.md` gives each file's command and its reading.
What follows is which file carries which figure,
and what nothing carries.

- Cargo's behaviour rests on its source at `ae8f06eb41b8c4a534d0f280f1b9d287f45ead73`.
Every cited range of it was fetched again at that commit while this text was written,
and the sha256 sum of each fetched file is in this round's scratch,
  not in the repository.
The toolchain whose cargo that is:
  `nightly-2026-11-28` reports `ae8f06eb4`,
`nightly-2026-11-29` (the one the checkouts pin) reports `39eba940b`,
and `nightly-2026-11-16` and the floating default report `ede6cefea`.
Four of the files this page cites are byte-identical between `ae8f06eb4` and `39eba940b`,
so every claim holds for the nightly in use now;
they differ from `ede6cefea` chiefly in the `invoked.timestamp` naming,
  which this page handles where it appears,
and the units of sample 3 were written by that older cargo.
- The four probes of a toy workspace are the first text's,
  and their scripts did not outlive their scratch:
  the lock's name and blocking behaviour,
  the empty write of a fresh build,
  the single write of `mtime-on-use`,
  and the unit directory's file names.
  What they measured is stated where each figure stands,
  and no figure here rests on more than that statement.
- The unit and tree counts,
  the GiB figures and the bar results rest on `read-units-and-ages.ts` with its three summaries,
  and on `count-build-base-trees.ts` with its output,
  all read-only,
  all in the folder above.
  The script's rules are also stated under "A bar's removals,
  measured",
  so a reader can re-implement them.
- The tool's own numbers rest on two dry runs of the installed `cargo-shadow lean run --dry-run --only units`
  against a `CARGO_HOME` of the earlier round's own,
  one over a mixed base and one over the hand-made base alone;
  their totals are quoted in the owner's record at
  `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1828-1838`,
  and the hand-made base's own summary is `hand-made-base-cross-check-of-the-scan-2026-11-28.json` in the folder above.
- The folder's tree count,
  its per-toolchain split and its ledger-only counts on 2026-11-29 rest on
  `count-build-base-trees.ts` with `build-base-trees-2026-11-29.txt`;
  the checkouts' pins rest on `count-worktree-toolchain-pins.ts` with `checkout-pins-2026-11-29.txt`;
  and the names of single named folders rest on `build-base-names-2026-11-29.txt`.
- What a copied tree's times look like rests on one tree listed and `stat`ed read-only (the copy),
  and on the wrapper's own source at the lines cited beside it.
- What a status-change time does rests on `measure-age-fields.ts` with `measure-age-fields-2026-11-29.txt`,
  and on the kernel's rule that only it writes a status-change time.
- Nothing here rests on a stand-in for another program's output.
  The copies in the fixture stand in for the wrapper's clone and say so where they are made.

Two checks were run on this page itself and are not committed,
because they answer a question about one text:
a script that finds every sentence this page quotes from a repository record in that record,
with whitespace collapsed,
and `check-cited-lines.ts`,
which stands in the folder above and checks every `path:line` this page cites against the file in this worktree,
and every range the claims lean on for a token the claim depends on.

## What the second gate read found in this revision, not yet applied

Lifted 2026-11-28T23:16:29-05:00 by the coordinating session's script from the read's own text,
which stood in scratch that expires.
The words under this heading are the reader's and not this page's,
so "I" in them is the reader.
The read was made at `main` `df4efcf731`,
by a reader of the same model vendor as the session that coordinated the work,
so it is a second pass and not an independent review,
and its text was written at 2026-11-28T23:08:59-05:00.
Its counts are **7 High**,
**11 Medium** and **14 Low**.
**Two later revisions have applied them,
and this section is left as it was written.**
So "this revision" below means the revision that read examined,
which stood at `main` `df4efcf731` and then `c3bff2f326`,
and not the one dated at this page's head:
where it says the page states a figure or keeps a sentence,
that is a record of what the page said then.
The questions of this page have not been put to the owner.

### Verdict


**The page is not ready to be put to the owner.**
The structure is sound,
what it says about cargo is right (thirty-eight cited ranges fetched and held),
and the four earlier High findings are closed.
But seven things would make a decision rest on a false,
missing or bundled statement,
and eleven ranking reasons need repair.

Counts:
**High 7,
Medium 11,
Low 14.**
I graded by the brief's own rule:
High is a false,
missing or bundled statement,
or a mechanism an option would need that the page does not say.
By that rule High 3 to 7 are High although each is a bounded edit and the recommended answer survives in most of them;
High 1 and 2 are the two I would block on whatever else were fixed.

Must change before the owner is asked:

1. **Correct what the page says the tree pass does,
   and what state `nightly-2026-11-16` is in** (High 1).
2. **Make the questions in the last section stand alone** (High 2).
3. **State what decision 1 B does for the first bar after it is switched on** (High 3).
4. **Fix decision 3's premise that every dependency is in the same profile directory** (High 4).
5. **Say what a folder-wide dry run needs,
   and stop calling it the only way** (High 5).
6. **Separate the fate of the tree rule from question 4,
   and remove or reorder the duplicate options** (High 6).
7. **Ask whether the bar covers the checkouts' `target/` directories** (High 7).
8. Repair the ranking reasons the page's own data or the tool's code contradict (Medium 1 to 11).

The four earlier High findings:
**all four closed**,
with residue noted under each.

### The four earlier High findings


**(a) The units another unit links against:
closed.**
Decision 3 exists,
has three options with how each works,
what it stores,
what it gives up,
an example and a ranking,
and its consequences come from cargo's source that I fetched
(`DepFingerprint` 599-611,
the three ways a dependant goes stale 1225-1229,
1294-1310,
1316-1330,
the rebuild's dep-info rewind 251-258).
The recorded measurement (arm 2,
279 ms against 30 to 60 ms,
`Dirty bin-prints ...: info of dependency ... changed`) is in the record.
Residue,
not a reopening:
its premise about profile directories is false for builds that name a target (High 4),
and its A-over-B reason assumes the other answer to decision 1 (Medium 2).

**(b) The example tree,
the withdrawn sentence,
the status-change rule:
closed.**
The section "A copied tree,
and the tree this page stands on" is accurate against my `stat`;
the withdrawn sentence is quoted and corrected;
decision 2 B weighs the rule with what it cannot protect (a snapshot-kept copy,
any metadata change on a survivor)
and with a fixture whose output (`measure-age-fields-output.txt`) matches the page's text.
Residue:
"is there a timestamp that says when a tree was made" is answered "for a copied tree",
but the tree directory's birth time says that for any tree (Low 8);
the rate of metadata changes on organically built units was not looked at (Low 14).

**(c) Reading a unit's last use:
closed.**
Decision 1 B now says what the reader reads today (`invoked.timestamp`,
else the first `*.json` by name,
`lean_unit_reader.rs:147-163`,
verified),
what `mtime-on-use` touches (the extensionless hash file,
`fingerprint/mod.rs:2023-2028`),
and that the change is one function called from both layouts (`read_old_layout` 222-259,
`read_new_layout` 269-311,
verified).
Residue:
the first bar after switch-on still reads last build (High 3),
and the reader's `invoked` also feeds the sweep and the caps (Medium 1).

**(d) The bar:
closed.**
Question 6 has no recommendation,
restates each bar's removals and keeps from the samples,
and says in plain words that any bar
other than a day departs from the owner's words and that the departure is what the owner is asked to weigh (2321-2326).
Residue:
two examples still presume a three-day service bar (Low 6),
and question 6 does not stand alone (High 2).

### High


#### High 1: the tree pass is said to keep every live workspace's tree, and `qualifies` does not; and the page calls a pinned toolchain retired

Page lines 1340-1341,
1373,
1383,
1867,
1887-1888,
1893,
1906,
2117-2120,
2135-2143,
2174-2178, 2335.
Quotes:
"The tool's strongest property stays:
a tree whose workspace is alive is never removed."
(1340-1341);
"`qualifies` keeps it while that workspace exists" (2119-2120);
"The 12,007 ledger-only trees of the retired toolchain,
and the 41 of the toolchain pinned today,
are kept by the tree pass while their workspaces exist" (2135-2138);
"Nothing bounds them,
and they are the majority of the trees any pass walks."
(2142-2143);
"Any bound inside a tree whose workspace is alive,
which on sample 3 is 175.42 GiB in 479 trees whose workspaces may all be alive" (1887-1888);
"where D leaves 175.42 GiB of sample 3 and 12.96 GiB of sample 2 with no rule at all" (1906).

Expected,
from the code.
`qualifies` (`lean_idle_trees/tree_qualification.rs:42-143`) has `_ if toolchain_retired => (policy.idle_seconds, "its toolchain is retired")`
as its **first** arm,
before `Workspace::Known(root) if !missing(root)`,
the arm that keeps a tree whose workspace exists.
`toolchain_retired` is true for a `Keyed` tree whose dated nightly no checkout pins and no rustup setting names
(`lean_run/retired_toolchains.rs:36-52`,
`pins_in` and `pinned_by`,
`lean_rustup_toolchains.rs:135-294`).
So every tree under a retired toolchain,
ledger or not,
workspace alive or not,
is removed once idle seven days (`lean_policy.rs:41`).
The code comment says so:
"a tree under a toolchain nothing pins cannot be built again whatever its leads name".
This order is not new:
`git diff 1b34064291 HEAD` (the page's base against `main`) shows the retired arm as unchanged context.
The earlier review's Medium 6 said the same ("go seven days after that toolchain is retired,
whatever its workspaces do"),
the revising report marks it held,
and the page still states the opposite for the trees of that toolchain.
The page states the rule correctly once,
at 1325-1326,
and contradicts it elsewhere.

What I read today (`keep/evidence-worktree-pins.txt`,
23:06):
seven of the nineteen registered worktrees still pin `nightly-2026-11-16` in the files `pins_in` reads;
the main checkout and eleven worktrees pin `nightly-2026-11-28`;
rustup's `settings.toml` names no nightly.
So by the tool's own definition `nightly-2026-11-16` is **not retired today**,
and builds in those seven checkouts can still write into its folders.
Then:

- The page's repeated label "retired" ("the retired toolchain",
  "sample 3's retired-toolchain trees",
  2135, 2335) is wrong today.
  Its sentences about those trees are true today only because seven checkouts have not yet rebased.
- The moment the last of the seven is rebased or removed,
  the tool starts a seven-day clock on all 12,486 trees under that toolchain,
  ledger-only or built,
  and removes each after seven idle days whatever its workspace does,
  including the 479 built trees of sample 3 and their 175.42 GiB of units.
  That is a mass removal by an existing rule,
  and the page nowhere says it is coming.
  What a one-day bar adds in sample 3 is then at most those days.
- Decision 11's premise ("Nothing bounds them"),
  its ranking reason (A over B:
  "A keeps a live workspace's tree"),
  decision 4 A's "strongest property" sentence,
  decisions 4 B and 8 C's "contradicts the rule that a live workspace's tree is never removed",
  and decision 8 D's "no rule at all" for sample 3 (and "no rule may touch" for sample 2, 1893) and the A-over-D reason built on them,
  all describe the tree rule as keeping a live workspace's tree whatever the toolchain.
  Sample 3 has rules:
  the tree rule once its toolchain is retired,
  and the sweep (the page's own 7.27 GiB).
- The "live tree" reading of sample 3 in decisions 6 and 8 holds today only through those seven worktrees.
  Sample 1's template-shape trees are never retired and may be live;
  sample 2 has nothing older than a day.

How checked:
read `tree_qualification.rs`,
`retired_toolchains.rs`,
`pins_in`,
`pinned_by`,
the tree loop at `lean_idle_trees.rs:230-300`;
`git diff 1b34064291 HEAD` for the three files;
grepped the page for "retired",
"workspace is alive",
"workspace exists";
read the pin files of each worktree with `rg` over named files.
Caveat:
my pin read matched the date in any of the four files per worktree,
and did not say which file carried it.
I did not run `lean` (a `--only trees` dry run would answer which trees are idle and under which toolchain).

#### High 2: the questions do not stand alone

Page lines 2253-2384.
The section gives,
for each decision,
only the recommended option,
named in the page's own labels,
plus what a yes leaves undecided.
It lists no other option,
no mechanism,
and no cost.
The owner "will be asked those questions",
and the answer is built into a tool that deletes unattended.
Eight of eleven questions use terms the question never defines.
Per question,
what it lacks:

- **1** ("What does "not built for a day" read:
  the unit's last write,
  or its last use?"):
  what the last write is (the finish of the last build),
  what `mtime-on-use` is and that it is a nightly-only cargo experiment,
  what B costs (one write per unit per build,
  a reader change,
  nothing for builds that bypass the shadow),
  and the reason for B (units a build used reading old).
  "The shadow" and "a stable child" are internal.
- **2** ("Does the fingerprint file's status-change time floor the age?"):
  what a status-change time is,
  why a floor (copied trees),
  and what the floor gives up (any metadata change reads as a write).
- **3** ("What happens to a unit another unit still links against?"):
  what "rebuild" costs (the page's 5 to 9 times warm,
  on a toy),
  and the two options not recommended.
- **4** ("What is removed together?"):
  "both layouts" and "the tree pass" are undefined;
  the alternative (a whole tree by age) is not named.
- **5** ("Which lock is taken,
  and what does a build that meets the cleanup do?"):
  "lock file of the profile directory",
  the three other options,
  and the consequence that a directory that is always building is never cleaned.
- **6** ("What is the bar?"):
  "sample 1/2/3" and "retired-toolchain trees" are not defined anywhere in the section;
  it lists thirty days (not an option) and omits D,
  no bar (Low 10);
  it omits what a bar under seven days adds for a test binary built one to seven days ago (Medium 11) and the idle statistic.
- **7** ("Is the bar also an option a person can pass on one run?")
  is nearly standalone;
  it lacks what the override costs ("a real run with an override is a deletion at a number the service does not use",
  1777).
- **8** ("What becomes of the mechanisms beside the bar?"):
  "the older-compiler sweep",
  "size caps",
  "units pass" are undefined;
  the three other options are not named.
- **9** ("Does the bar reach incremental state?"):
  "incremental state" and "the record's arm 3C and arm 5" are undefined.
- **10** ("What can a person read afterwards?")
  is nearly standalone;
  the alternatives (journal only;
  a record without a summary) and the "stated cap" are not stated.
- **11** ("What does the pass do about the trees that hold nothing but a ledger?"):
  "ledger" and "tree pass" are undefined;
  option B changes another program (the shadow).

Expected:
each question with every option in one or two plain sentences (how it works,
what it costs,
why it ranks where it does),
and every term defined where it is used,
as the project's own rules on asking for decisions require.
How checked:
read the section as the only text,
term by term.

#### High 3: decision 1 B reads last build, not last use, for a whole bar after switch-on

Lines 1006 ("The bar then reads "not used for a day""),
1039 ("in a tree in daily use the units a build used are the units it keeps"),
question 1 (2267-2275).
Expected:
cargo touches the hash file only when a build runs with the experiment on (`fingerprint/mod.rs:2023-2028`);
every existing hash file carries its build time until a touching build runs.
A unit built a week ago and used yesterday reads a week old,
and a one-day bar removes it at the first pass,
exactly as under A,
before any build has refreshed it.
For a bar's length after the experiment is enabled (and for good for builds that bypass the shadow),
B is A.
The recommendation,
and the figure that ranks B over A (5.25 GiB),
describe the steady state only,
and the owner is shown "reads not used" with no transition.
What a builder must decide alone:
when the bar may start deleting after the experiment is on (a delay of one bar,
or a dry-run-only first period).
Question 1's list of what a yes leaves undecided omits it.
How checked:
cargo source above;
`lean_unit_reader.rs:147-163`.

#### High 4: decision 3's premise about profile directories fails for builds that name a target

Lines 1192-1193 ("every unit of a profile directory is in that directory and so is every dependency of every unit there"),
1231-1233,
1255-1259.
Expected:
`prepare_units` makes a host layout and one layout per target kind (`build_runner/mod.rs:435-448`),
each its own `<build>/[<triple>/]<profile>` directory with its own `.cargo-build-lock` (`layout.rs:239-243,272`).
With a target,
build scripts and proc macros live in the host profile directory and their dependants in `<triple>/debug`.
The tool's own `profile_dirs_of` doc names `<triple>/debug` and `dylint/debug` as shapes it finds.
Options B and C would need to read,
and lock,
two profile directories at once,
and the tool's loop judges one profile directory at a time (`apply_removals` takes one).
That is a mechanism the option would need and the page does not say.
The recommended A does not depend on it.
Related,
inside option B:
"How it works" resolves a dependency by the hash in its hash file (1231-1233),
which works because the JSON's dependency tuple is `(pkg_id, name, public, dependency fingerprint hash)` (`fingerprint/mod.rs:761-773`),
the value a unit's hash file holds (`:1977`);
the Cons say "a pass must match by crate name" (1256-1259),
which omits the field the "How it works" uses,
and "What was not measured" (2426-2428) then calls the relation unresolved.
How checked:
cargo source (fetched);
`lean_build_trees.rs:230-253`.

#### High 5: decision 7 B's only claimed benefit is not deliverable as described, and its order is circular

Lines 1773 ("It is the only way to get a bar's folder-wide figure before the owner commits to a bar"),
1784-1785,
1725,
1769-1771, 601.
Expected:
(a) not the only way:
the first round's script computed all four bars read-only over three sets of trees and could be pointed at more.
(b) a dry run has the same five-hour default deadline as a real run (`lean_command.rs:205-208`,
`RUN_DEADLINE_SECONDS`),
a pass over every profile directory is,
on the page's own dated figure (1829,
the plan's 2026-11-10 measurement;
today's length is unknown,
1436),
longer than that,
a dry run also sizes every unit it would remove (`bytes_of_removals`,
`lean_unit_removal.rs:145-160`),
and "a dry run never moves" the recorded position (`lean_run.rs:127-130, 232-233`;
page 601),
so each dry run starts where the last real run stopped and ends at its deadline.
A folder-wide figure needs a long `--deadline-minutes` and hours of reads,
which the page does not say.
(c) each planner's dry-run line is computed against the unremoved folder,
so lines for several planners overlap and cannot be summed.
(d) decision 7 "follows decision 6" (1725),
yet its stated value is to inform decision 6:
the owner is asked the number before the option that would let him measure it.
How checked:
read `lean_run.rs`,
`lean_command.rs`,
`sweep_and_cap`.

#### High 6: question 4 bundles the unit rule with the fate of the tree rule, which the owner named as open

Lines 74-91 and 2298-2306;
the owner's record (1922-1924 at the merge):
"Whether the cleanup service keeps its other rule for build trees,
a worktree gone and seven idle days,
beside removal by age."
The page's account of what is open (74-91) quotes only the middle bullet and never mentions this one.
The question is carried inside decision 4 A ("one unit whole in both layouts,
and a tree only on the evidence the tree pass already requires"),
so the owner cannot say "unit whole,
and drop the tree rule" or "unit whole,
and also a tree bar".
The tree rule and the bar also interact in a way the page does not show (High 1:
for a retired toolchain the tree rule removes trees).
Related,
and in the same repair:
8 C is 4 B again ("The age bar becomes a third idle period in the tree pass",
1861,
against 1367);
8 D is 6 D again ("Leave the units pass alone",
1877,
against "No bar,
size caps only",
1674);
the number of the bar (6) and its override (7) are asked before whether the bar exists as a planner of the units pass (8),
so 6 A with 8 D,
and 4 A with 8 C,
are answers that contradict each other,
and the page itself says 8 C "contradicts decision 4's ranking" (1875).
How checked:
the owner's section;
the question list.

#### High 7: scope over the checkouts' `target/` directories is never asked

Lines 1439-1440 ("the units pass also lists the target directories of the checkouts,
which no sample counted"),
1022-1027,
1795-1815,
question 8.
Expected:
`unit_profiles(base, checkouts)` returns the host base's profile directories and every checkout's
(`lean_run/unit_profile_listing.rs:44-65`;
the in-tree cap is 12 GiB,
`lean_policy.rs:79`).
A third planner in `sweep_and_cap` (decision 8 A) reaches all of them,
container-built `target/` directories included,
where decision 1 B writes nothing and the age stays "last built" (the page's own "unsafe direction",
1026-1027).
The owner's words are about "cargo's build folder";
whether the bar covers the checkouts' directories is a decision the page leaves to the builder,
and question 8's "A yes leaves undecided" does not list it.
How checked:
read the listing and the page's 1022-1027.

### Medium


#### Medium 1: the reader change also changes the sweep and the caps

Lines 986-991 ("So this option changes the reader in one function,
and both layouts with it"),
1144-1148 ("It costs one extra field of a `stat` the reader already makes"),
questions 1 and 2.
Expected:
`Unit.invoked` is the one time the reader produces,
and the sweep and the caps judge it against the seven-day grace
(`lean_sweep_plan.rs:83`,
`lean_size_caps.rs:107,123`).
Changing `compiler_in` (decision 1 B) or flooring it with the status-change time (decision 2 B) makes the grace of the shipped planners mean
last use or the floored time too,
not only the new bar.
That keeps more units,
which is safe,
but it is a change to shipped behaviour the page does not state,
and a builder would choose between one reader and two.
How checked:
read the three files.

#### Medium 2: decision 3's A-over-B reason assumes the other answer to decision 1

Lines 1184 ("It needs decision 1 and 2 only for the numbers it reads."),
1243-1244 ("which in a live tree is never"),
1300-1301
("B's rule keeps every old unit that has a young dependant and so removes almost nothing in a tree in daily use");
against 358-361 and 2225-2227.
Expected:
under the recommended 1 B,
a build that uses a unit touches the hash file of every unit in its dependency closure
(`compiler/mod.rs:243` and 286-291;
the page says so itself).
An old dependency then has no young dependant that a shadowed build used,
so B and A remove nearly the same set in shadow-built trees,
and "almost nothing in a live tree" is true only under 1 A.
It is also unmeasured:
the relation was never resolved (2426-2428).
The recommended A is still defensible,
but the reason given is not one the page's other recommendation supports,
and the page says decision 3 does not depend on decision 1 when its ranking does.
How checked:
cargo source;
the page's own failure-3 passage.

#### Medium 3: decision 4 B's figures contradict its own rule

Lines 1361-1367 (rule:
"Remove the tree directory when the tree,
not a unit,
is older than the bar"),
1375-1383 ("46 of them hold a unit older than a day,
so tree removal takes the whole of those 46 trees ... at least the 25.48 GiB ...
at most 27.00 GiB"),
1396-1398 ("B removes at least 25.48 GiB and at most 27.00 GiB"),
and the same criterion at 1869-1871
(8 C:
"46 trees of sample 1 and 436 trees of sample 3 hold a unit older than a day ... under C every one of them goes whole").
Expected:
a tree is removed under the rule only if its newest entry is older than a day.
The tool's own measure of that (`last_activity`,
`lean_build_trees.rs:285-324`) reads the modification time of each unit's fingerprint directory and of the files one level below it,
so a tree holding a unit younger than the bar is not idle,
and the rule can take no unit younger than the bar.
By the first round's measure (a close cousin,
which also reads file times),
6 of sample 1's 23 trees written to within a day hold 5,861 removed units and 5.49 GiB of the 25.48 GiB,
and the rule spares them:
at most 25.48 - 5.49 = 19.99 GiB of sample 1's units,
not "at least 25.48",
and not the 1.51 GiB beyond the age that line 1381 says it can take.
(The criterion "holds a unit older than a day" is the set the earlier round's script counted,
46 and 436,
and is not the rule.
The two measures were not compared tree by tree,
so 19.99 is an upper bound from the page's own figures,
not a measurement of the tool.)
Option A still ranks first on other grounds (the unit is the object;
the tree rule's evidence is not used);
the byte comparison in the ranking sentence is wrong,
and the owner is told B takes more than A when under its stated rule it takes less.
How checked:
the JSON of sample 1 (`hash-sample-00-01-summary.json`),
the rule text,
`last_activity`.

#### Medium 4: decision 5's reasons for A over B misdescribe the tool and use a stale figure as current

Lines 1556-1559 ("which matters because the pass over this folder already costs more than its bound;
a skipped directory is reached again in the same cycle as any other directory the pass has not got to,
and one that is stale is not lost"),
1493-1495 ("a pass already needs 9.9 hours").
Expected:
(a) a skipped directory is not reached again in the same cycle:
`sweep_and_cap` counts it as judged (`judged += 1`,
`lean_run_steps.rs:184`),
the recorded position is the last judged directory (`lean_run/mechanism_dispatch.rs:125-134`),
and the page says so itself at 1431-1435 and 1441 ("A profile that builds continuously is therefore never cleaned").
A directory not yet reached this cycle is reached on the next pass;
a skipped one waits a whole cycle.
(b) "already costs more than its bound" is the plan's 2026-11-10 measurement:
33,804 trees and 68,755 profile directories (`lean_policy.rs:114-145`).
The folder now has 16,800 trees (page line 106),
the page says today's cycle length is "unknown" (1436,
2443),
and the units pass reaches only the trees that hold a profile directory.
The undated present tense in the ranking sentence and in 5 B's Cons (1493-1495) is not supported;
8 A (1828-1829) dates it correctly.
(c) 5 D over C (1563-1567) says C "does neither" (read the lock table and re-check before each claim),
while C's own text says it relies on "the `/proc` scan and on checks before and after the claim" (1501);
D's window "microseconds wide" (1538) was not measured.
How checked:
read the loop and the dispatch;
read `lean_policy.rs`.

#### Medium 5: "two lock cycles per directory today" is an upper bound written as the count

Lines 1463-1465 ("so two lock cycles per directory today (sweep,
then caps) and three if an age planner is added"),
1813-1815.
Expected:
`apply_removals` reads the profile and plans **before** the guard and returns when the plan is empty
(`lean_unit_removal.rs:333-342`);
the lock is taken only for a planner that has something to remove in that directory.
What each planner always costs is one more lock-free read of every unit's fingerprint head (`read_profile`),
and the cap also sizes every unit's bytes.
The page prices the extra planner in lock cycles and omits the read.
How checked:
read `apply_removals` and `SizeCap::plan`.

#### Medium 6: decision 6 D says legacy trees "have no unit rule at all"

Line 1685 ("12,007 ledger-only trees and 4,233 legacy trees have no unit rule at all").
Expected:
`unit_profiles` lists the profile directories of every tree `list_trees` returns,
and `list_trees` returns both layouts
(`lean_run/unit_profile_listing.rs:49-64`,
`lean_build_trees.rs:166-190`),
`TreeKind::Legacy` included.
The sweep and the host cap (24 GiB) judge those directories.
Sample 1 holds 29,665 of its 30,031 units in such trees.
What is true is that the tree rule never calls a `Legacy` tree retired (`tree_qualification.rs`,
`TreeKind::Legacy => false`) and that the cap is far above what a profile directory holds.
The sentence overstates what D gives up.
How checked:
read the two files.

#### Medium 7: the idle statistic is read as a gap between builds, and applied to one bar only

Lines 1641-1645 ("below the median idle gap of this machine's worktrees ... so about half of live worktrees lose their units between two builds").
Expected:
`lean_policy.rs:31-33` records that 342 worktrees were idle (newest write among their top-level entries) a median of 5.4 days and 6.9 days at the 75th percentile,
measured once,
on 2026-11-07.
That is how long each worktree had been idle at one moment,
not the gap between two builds,
and it is a proxy for use of the build folder.
Read consistently,
a one-day bar is below the median by more than four days,
and a seven-day bar is above the 75th percentile by only a tenth of a day
(a quarter of those worktrees had been idle for longer than 6.9 days).
The page puts the figure in option B's Cons and nowhere else.
How checked:
read the policy comment.

#### Medium 8: decision 8's reasons for D over B, and A's pros, say what the sweep's own grace forbids

Lines 1841-1846 (B:
"where an age bar keeps them for the whole bar or removes them early if the bar is short"),
1824-1825 (A:
"the sweep keeps working where it is the only rule that does"),
1909-1913 (D over B),
question 8 (2352-2353).
Expected:
the sweep removes a unit of an older compiler only when `unit.invoked < now - GRACE_SECONDS` (`lean_sweep_plan.rs:81-86`),
seven days.
A bar of one,
three or seven days removes every such unit too,
at the same time or earlier,
provided the bar and the sweep read the same time (one reader,
Medium 1;
if the bar read a status-change floor or a last-use time that the sweep did not,
a copy's units would be in the sweep's set and not the bar's).
On one reader,
the sweep's unit set is inside the bar's for every bar the page offers (the page's own figures show it:
sample 3's seven-day bar selects the same 6,705 units),
so B gives up nothing on units,
and A's "only rule that does" is never true of units.
The sweep's real remaining role is the incremental directories it removes (`lean_sweep_plan.rs:87-92`),
which the bar does not touch (decision 9 A);
that cost of B is not stated,
and 9 A's "the sweep keeps removing" would be false under 8 B.
D over B also puts D above an option that bounds live growth,
in the same ranking whose first pair prefers A over D for exactly that reason.
The page half-saw this ("whether the sweep keeps its seven-day grace while the bar is shorter" is listed as undecided).
How checked:
read `OlderCompilerSweep::plan`;
the page's sample 3 figures.

#### Medium 9: decision 9 calls incremental state "unbounded", and ranks on a standard decision 6 withdrew

Lines 1925 ("so no unit-level rule bounds it"),
1953 ("stays unbounded"),
1996-1998,
question 9 (2361),
1957-1964 ("the sweep uses that field").
Expected:
`SizeCap` evicts incremental directories oldest first,
beyond the seven-day grace,
when a profile directory is over its cap
(`lean_size_caps.rs:109-114,126-130`),
24 GiB for a host profile directory (`lean_policy.rs:90`),
and the sweep removes older-compiler incremental directories.
The bound exists and is large;
the page should state its value against sample 2's figures.
The A-over-B reason ("B spends a deferred cost the record measured only once and only as zero",
"needs no evidence this page has") ranks by caution,
while decision 6 withdraws its ranking because costs are unmeasured;
the two decisions use different standards for the same gap.
How checked:
read `SizeCap::plan`.

#### Medium 10: "a measured cost" of 5.25 GiB, and a runner's likeliest trees, rest on a figure the page says counts copies

Lines 1050-1056 ("a proxy that is wrong exactly where this machine's folder is used,
at a measured cost on sample 3 of 5.25 GiB"),
2241-2243 ("the units of trees builds wrote to today (5.25 GiB in 39 trees of sample 3),
which are the trees a runner is likeliest to run in"),
against 637-651,
710,
2406-2409.
Expected:
the page says the directory measure counts copies,
says it never measured which trees are copies,
and says one tree was read and is one.
Calling the figure a measured cost of A,
and its trees ones builds wrote to today,
is the earlier review's Medium 10 again at the one place the ranking uses it.
B's price (one write per used unit per build) is also unmeasured (2420-2423).
The ranking may well stand;
the sentence that carries it should say "at most" and "trees whose directories were written".
How checked:
read the caveat block and the ranking sentences.

#### Medium 11: the withdrawn ranking leaves out the axis the record does order, and question 6 omits it

Lines 1601-1602 ("It is also below the seven-day grace that protects a test binary from being removed between its build and its run"),
2237 ("No option here closes it."),
2243-2246,
2319-2335.
Expected:
withdrawing a total order is right.
But the page's own record orders two things in opposite directions:
yield (a day removes most,
seven days least) and exposure of a test binary built one to seven days ago,
which the seven-day grace protects today
(`lean-build-dirs.md:1089-1094`;
the README's measured four failures of thirty tests) and which any bar under seven days removes.
Question 6 gives only the yield figures;
the exposure,
and the idle statistic read correctly (Medium 7),
are the trade the owner is being asked to weigh.
How checked:
the failure 4 passage and the plan's lines.

### Low


#### Low 1: line citations to three files no longer fit `main`

`main` has moved since the page's base (`1b34064291`).
`lean_build_trees.rs:200-227` for `profile_dirs_of` is now 218-253;
`lean_build_trees.rs:353-372` for `Workspace::Known` is now `ledger_of` 348-380 and the `Known` return at 403-411;
`lean_idle_trees/tree_qualification.rs:42-97` is now 42-143.
At the base `profile_dirs_of` took only lock-file directories;
on `main` a directory holding `build`,
`deps`,
`incremental`,
`.fingerprint` or `examples` also counts.
So 136-137 ("returns nothing for a tree without a lock file") and 2111-2113 ("a tree with no lock file has no profile directory") are inexact on `main`
(true for a ledger-only tree,
which holds none of those either).
How checked:
`git show 1b34064291:package/cargo-shadow/cli/src/lean_build_trees.rs` against the working tree.

#### Low 2: "A yes leaves undecided" lists what the option text already decides, or is the option

Question 7 (2342-2343:
"whether a real run may use an override at all") against 1757 ("for a dry run as for a real one") and 1777;
question 10 (2369-2371:
"where the record lives",
"whether a dry run's record is written at all") against 2039 ("the state directory `lean` already uses") and 2046-2047 ("A dry run writes a record too");
question 11's first item ("whether the shadow should stop leaving a ledger where it built nothing (option B)") is option B;
question 1's third item ("whether depending on a nightly experiment is acceptable") is what a yes to B is;
question 3's second item ("what the report says when a removal is followed by a cascade in the next build") asks the cleaner to report on a build it cannot see.
Question 6 says "A yes leaves undecided" (2333) with no option to say yes to.

#### Low 3: "29 to 35 for a whole toy unit" mislabels a figure

Line 2394 ("29 to 35 for a whole toy unit") against 803 and 1581 ("27 to 32 times warm for a whole unit's output").
The record has both:
arm 1's whole cold build of four crates is 29 to 35 times warm (831 ms against 24 to 29),
arm 3A's outputs-gone build is 27 to 32 (1,012 ms against 32 to 37).
The page uses 27 to 32 as "a whole unit's output" in two places and "29 to 35 ... a whole toy unit" in the third.
How checked:
the measurement record,
arms 1 and 3A.

#### Low 4: the samples overlap and the 3.2 TiB is rounded

Lines 778-789 ("the three together are 705 (4.2 percent)",
"6.6 percent of the 3,276.8 GiB the dataset reported used").
Sample 1 reads the `00` and `01` shards of both toolchain folders,
which samples 2 and 3 also read
(the page's layout split puts 257 + 109 units there).
The unit-byte overlap is at most 0.19 GiB,
so 215.38 GiB is nearly right;
the tree overlap is not stated,
and sample 1's 147 trees probably include many ledger-only keyed trees,
which also makes the per-tree shares of sample 1 harder to read.
3,276.8 GiB is 3.2 TiB times 1024,
with 3.2 TiB a rounded `df` reading,
so 6.6 percent is good to a tenth of a point at best.
How checked:
the page's own layout split;
arithmetic.

#### Low 5: the `mtime-on-use` spellings leave out the one the shadow already uses

Question 1 (2268-2270:
"sets `unstable.mtime_on_use` in the Cargo configuration its `cargo` reads,
or passes `-Z mtime-on-use` to the child only") offers the Cargo configuration or `-Z` on the child.
The cited book passage (`unstable.md:181-183`) also names "the corresponding ENV variable",
and `lean_keyed_folder.rs:3-5` shows the shadow already sets `CARGO_BUILD_BUILD_DIR` for the child only.
A user-config edit would also reach every other cargo run on the machine (`~/.cargo/config.toml` has only a `[build]` table,
no `[unstable]`).
The probe (1002-1006) used the `-Z` form,
not the configuration key.
How checked:
the fetched book,
`lean_keyed_folder.rs`,
`rg` over the named config file.

#### Low 6: two examples still presume the withdrawn three-day bar

Lines 1743-1745 ("with a bar of three days in the tool,
a dry run of a one-day pass is not expressible") and 1769-1771 ("against the service's three-day pass,
would give the one-day figure for today's folder without a build").
How checked:
`rg` for "three-day" and "three days" over the page.

#### Low 7: smaller tool statements

- 9 A's sweep rule ("the incremental directories written before the newest compiler group first ran", 1938) omits the grace clause
  `first_of_newest.min(grace_start)` (`lean_sweep_plan.rs:87-92`).
- 4 A's example calls `Refusal::PartlyRemoved` "half-claimed" (1348-1350:
  "a half-claimed unit is reported rather than silently split");
  it is raised by the deletion step after the claim (`lean_unit_removal.rs:388-409`),
  and a new-layout unit is one path,
  so it cannot be half-claimed.
- 10 B's example says "37 removed (21.15 GiB)" (2058);
  the record says "would be removed" for a dry run (the owner's record,
  1758 at the merge).
- 10 A's "(the rules here bound every journal read,
  because one unbounded read took over eight minutes)" (2017-2018) cites no rule;
  a grep of `AGENTS.md`,
  `CLAUDE.md` and `doc/troubleshooting` finds none.
- The tool's own summary line says busy directories are "retried by the next run" (`lean_run_steps.rs:217-219`),
  which the page correctly contradicts and does not flag as a wording defect of the tool.

#### Low 8: "Is there a timestamp in a build tree that says when the tree was made? Yes, for a copied tree"

Lines 903-910.
The tree directory's birth time says when any tree was made (the example's is 03:30:44.099615486),
copied or not;
what is special about a copy is that its files' modification times are older than their status-change and birth times.
How checked:
my `stat` of the example tree.

#### Low 9: the plan's exclusive-bytes figure is from the btrfs era

Lines 657-660 ("247 GiB exclusive of 1,251 GiB in the first 770 trees") cite a figure the plan took on btrfs (`lean-build-dirs.md:100-106`),
before the base was a ZFS dataset.
Whether ZFS block cloning shares the same way was not measured.
The page also does not say whether snapshots of the build dataset exist (decision 2 B's snapshot case,
1125-1126);
its name carries `nosnap`.
How checked:
the plan's lines.

#### Low 10: question 6 and decision 6 do not list the same options

Question 6 ("and thirty days removes nothing in either", 2330) gives yields for one,
three,
seven and thirty days;
decision 6 offers one,
three,
seven days and "#### D.
No bar,
size caps only" (1674).
Thirty days is only a sample row,
and "no bar" is missing from the question.
How checked:
read both.

#### Low 11: the label "Both" in decision 10 C

"#### C.
Both,
with a per-tree summary a person reads first" (2067) is B plus a summary section;
it does not say both of what.
Whether the journal line stays under B and C is not stated.
How checked:
read 2000-2105.

#### Low 12: decisions 9 A and 11 A each bundle a no-op with a report line

"#### A.
Leave it,
and say in the report what is kept" (1933) and "#### A.
Leave both as they are,
and report how many trees held no profile directory" (2122) are two choices each (do nothing;
add a report line).
Cheap to separate;
no answer is lost.
How checked:
read both.

#### Low 13: unreadable units stay under any bar

The reader refuses a unit whose first JSON field is not the `rustc` number (`compiler_in`,
`compiler_of`;
`ProfileUnits.unreadable` is "reported and never removed"),
so an age-only planner built on this reader never removes the 624 and 10 unreadable units of samples 3 and 2.
The page counts them "not diagnosed" (2435-2436:
"The 624 unreadable units of sample 3 and the 10 of sample 2 were counted,
not diagnosed") and does not say they stay.
How checked:
read `lean_unit_reader.rs:42-117`.

#### Low 14: decision 2 B's price beyond one `chmod` was not measured

Lines 1142-1148 ("a unit whose files had a metadata change since their build reads young,
so the bar keeps it and the folder keeps its bytes for one more bar",
"It costs one extra field of a `stat` the reader already makes").
The ranking B over A rests on one copied tree and a fixture that moves ctime with `chmod`.
No organically built unit's ctime was read against its mtime on any tree (the one tree the page has is a copy),
so how often metadata changes on a real unit is a stated possibility,
not a rate.
How checked:
the fixture output,
the page's section;
I did not look at other writers on the machine and did not run a build.

### What I did not review, and why


- The folder's figures were not re-measured (not allowed);
  I checked the page against the first round's saved JSON.
  The 1,857 units of the example tree need a walk,
  so I did not check that count.
- Which file of the four per worktree carried the `nightly-2026-11-16` pin was not distinguished (High 1).
- I did not run `cargo-shadow lean`,
  cargo,
  any build,
  or any test,
  so:
  whether a fresh build moves the status-change time of any file
  (cargo's `link_targets` calls `link_or_copy` for root units on fresh builds too,
  `compiler/mod.rs:704-729`;
  I did not read what that does to a status-change time),
  whether `unstable.mtime_on_use` in a configuration file (not the `-Z` form) behaves as the book says on this cargo,
  and what a bar costs a real build were not measured.
- The README and the other crates' sources were read only where the page cites them.
- The quote check,
  the line-break lint and the rendering of the page were not re-run.
- `lean_proc_scan.rs` and `lean_removal/deletion_walk.rs` were read only in outline;
  the page's statements about them are doc-level and agree with the module docs.
- No call to a hosting provider,
  no container,
  no guest,
  no service command.

### What this revision did with each finding

The decision numbers in the findings above are the ones of the revision they read.
This page's decisions are now ordered 1 to 13,
so an entry below names the new number where a finding's subject is a decision,
and gives the verdict,
then what changed.
Three findings are held and left open,
and each says what closing it needs.

**High 1:
held.**
The retired-toolchain arm is asked first and does remove a live workspace's tree,
so every sentence that promised otherwise is corrected,
in decision 1,
in decision 3,
in decision 12 and in the failure list.
The rule is now stated as a fact before any question,
under "The removal already shipped,
that the owner has not been told of",
with this machine's own counts:
7 of 23 checkouts still pin `nightly-2026-11-16` and one pins `nightly-2026-11-28`,
12,514 and 133 trees wait on those pins,
and at least 144 of the 12,514 are already past seven days by the tree's own directories.
The label "retired" for a pinned toolchain is gone,
sample 2 now says which nightly was pinned when it was read,
and the fate of the rule is decision 2,
which the owner's answer of 2026-11-28 left open and this page's earlier texts dropped.

**High 2:
held.**
The questions section is rewritten:
thirteen questions in five groups of at most four,
each readable alone,
each option with how it works,
what it changes for good,
what it gives up and an example from this machine,
and a ranking whose every adjacent pair gives its reason by what the option delivers for this machine's workload.
Every term the earlier questions used without defining it is defined where it is used:
the sweep,
the cap,
a profile directory,
a tree,
a ledger file,
incremental state,
a status-change time.

**High 3:
held.**
Decision 5 B now states that the first day after the experiment is switched on reads exactly as option A does,
because cargo touches the file only in a build that runs under the experiment,
and it says that the switch has to be followed by a bar,
or by dry runs,
in which the bar removes nothing A would not.
The ranking no longer presents 5.25 GiB as what B saves,
only as what A and B both remove.

**High 4:
held.**
Decision 9 has a paragraph on the layouts:
`prepare_units` makes a host layout and one per target kind,
a unit's fingerprint directory follows its kind,
and a unit's dependants sit in another profile directory when a build names a target.
Options B and C therefore need two directories read and locked at once,
which the loop does not do.
The same option's Cons no longer say "match by crate name":
the dependency tuple carries the dependency's own fingerprint hash,
which is what a unit's hash file holds.

**High 5:
held.**
Decision 8 B no longer claims to be the only way to get a bar's removals:
a read-only script is named as the other,
it is how this page's own figures were taken,
and the option's value is now that the tool can do it itself.
The option also states what a folder-wide dry run costs:
the same five-hour default deadline as a real run,
hours of reading over several runs,
because a dry run never moves the recorded position,
and the fact that two planners' lines name overlapping sets and cannot be added up.
The circular order is gone:
the bar's number no longer rests on this option.

**High 6:
held.**
The tree rule's fate is its own decision (2),
and decision 1 is about what a removal takes and says nothing about trees.
The duplicate options are gone:
the old option that made the bar reach only trees was old decision 8's C,
and is now decision 1's B,
as one option about the object,
and "no bar,
size caps only" was old decision 6's D,
and is now decision 3's C,
as one option about whether a rule exists.
Whether a bar exists (3) is asked before the bar's number (7) and its override (8),
so an answer of "no bar" no longer contradicts a later answer about the number.

**High 7:
held.**
Whether the bar reaches each checkout's own `target/` directory is decision 4,
with two options,
the mechanism of each,
what each gives up,
and no ranking,
because no sample counted those directories.

**Medium 1:
held.**
Decisions 5 B and 6 B state that the reader produces the one time the sweep and the caps judge against their seven-day grace,
so a last-use reading or a floored one changes shipped behaviour there too,
which keeps more units.

**Medium 2:
held.**
Decision 9's ranking now names the reading it rests on:
under a last-use reading,
B removes nearly the same set as A,
because a build touches every unit of its chain,
so B buys that with a JSON read per unit and two directories locked,
and under a last-build reading B keeps old units that young dependants need.
Decision 9 also no longer says it needs decisions 5 and 6 only for its numbers.

**Medium 3:
held.**
Decision 1 B's figures are recomputed from its own rule:
a tree is removed only when its newest entry is older than the day,
so the 6 trees of sample 1 whose directories were written within a day are spared,
and the most the rule takes of sample 1's 27.00 GiB is 19.99 GiB,
which is less than the 25.48 GiB the unit rule takes.
That 19.99 GiB is labelled an upper bound from this page's figures,
not a measurement of `last_activity`,
and the 46 trees are labelled the earlier script's set of trees holding an old unit,
which is not the rule.

**Medium 4:
held.**
Decision 10 A now says a skipped directory waits a whole cycle,
and cites the count that makes it so,
and it flags the tool's own summary line,
which calls such directories "retried by the next run".
The 9.9 hours are dated at every use,
and today's cycle length is called unknown.
The D over C reason no longer says C checks nothing before the claim;
it says both have a window and that D's was not measured.
"Microseconds wide" was not measured and is gone.

**Medium 5:
held.**
Decision 3 A says the lock is taken only when a planner has something to remove in that directory,
cites the early return,
calls two lock cycles per directory an upper bound,
and names what every planner always costs:
one lock-free read of the unit list per directory.

**Medium 6:
held.**
Decision 3 C no longer says legacy trees have no unit rule.
It says `unit_profiles` lists every tree's profile directories,
both layouts,
legacy included,
so the sweep and the 24 GiB host cap judge them,
and sample 1 holds 29,665 of its 30,031 units in such trees.
What is true and now stated is that a cap bounds one profile directory and nothing bounds their count.

**Medium 7:
held.**
Decision 7's intro gives the idle statistic as one moment's reading (2026-11-07,
342 worktrees,
median 5.4 days,
75th percentile 6.9 days),
calls it a proxy for use and not a gap between two builds,
and reads it consistently:
a day is well below the median,
seven days is just above the 75th percentile.

**Medium 8:
held.**
Decision 3 B states that the sweep removes a unit of an older compiler only when it is older than the seven-day grace,
so every bar this page offers removes every unit the sweep would,
and that what B really gives up is the sweep's incremental removal.
Decision 3 A's "the only rule that does" now says it is never true of units on these samples and is real for incremental state.

**Medium 9:
held.**
Decision 11 opens by naming what bounds incremental state today,
the cap's oldest-first eviction and the sweep's incremental clause,
gives the cap's values against sample 2's figures,
and says the total is unbounded while each directory is not.
Its ranking is withdrawn rather than ordered by caution,
by the same standard decision 7 uses.

**Medium 10:
held.**
Decision 5 A calls its 5.25 and 5.49 GiB floors rather than counts and says what the measure understates as well as what it overstates,
decision 7 A says at most,
and names its measure as trees whose directories were written to within a day,
and decision 5's ranking says both bars remove those figures and that their difference is elsewhere.

**Medium 11:
held.**
Decision 7's intro gives both axes the record orders,
the bar's removals and the exposure of a test binary built before its run,
and each option's Cons names the exposure it carries.

**Low 1:
held.**
The citations are read at `main`:
`profile_dirs_of` and `profile_dirs_read` are cited in `profile_directories.rs`,
`workspace_of` and `ledger_of` in `lean_build_trees.rs` at their present lines,
and `qualifies` as `tree_qualification.rs:102-198`.
The earlier claim that `profile_dirs_of` returns nothing for a tree without a lock file is replaced by the present test:
a ledger-only tree holds neither a lock file nor any of the five directories cargo writes inside a profile directory.

**Low 2:
held.**
The "A yes leaves undecided" construction is gone.
Where an option leaves something open,
the option's own text says so,
and no list of open items restates the option or asks the cleaner to report on a build it cannot see.

**Low 3:
held.**
Each recompile factor is labelled with the arm that measured it:
5 to 9 (arm 2,
a dependency cascade),
27 to 32 (arm 3A,
outputs gone and fingerprints kept),
29 to 35 (arm 1,
the whole cold build of the toy workspace's four crates),
36 to 41 (arm 4,
one small real crate),
and roughly 250 to 300 for the 135-package crate,
whose two cold builds both waited on another session's lock.

**Low 4:
held.**
The samples' overlap is stated with the figure the page's layout split gives it (at most 0.19 GiB),
the tree overlap is called uncounted,
and the 6.6 percent is qualified as resting on a rounded `df` reading.

**Low 5:
held.**
Decision 5 B names all three spellings and cargo's book's own words for the environment variable,
says the configuration spelling reaches every cargo on the machine that reads that file,
says the environment spelling stays with the child as `CARGO_BUILD_BUILD_DIR` already does,
and says the earlier probe used the `-Z` form.

**Low 6:
held.**
The two examples that presumed a three-day service bar are rewritten,
and the service has no bar at all while this page is unapproved.

**Low 7:
held.**
The sweep's incremental clause is given with `first_of_newest.min(grace_start)`,
`Refusal::PartlyRemoved` is described as the deletion step's refusal,
the dry run's figure is given as 37 trees that a real pass would have removed,
the claim about the rules bounding journal reads now cites the file that holds the rule,
and the tool's summary line is flagged as a wording this page contradicts.

**Low 8:
held.**
The answer now begins with the tree directory's own birth time,
which says when any tree was made,
and states what is special about a copy:
its files' modification times are older than their status-change and birth times.

**Low 9:
held.**
The plan's exclusive-bytes figure is marked as taken on btrfs,
before the base was this ZFS dataset,
and the dataset's `nosnap` name is stated to be a name,
with no snapshot listed.

**Low 10:
held.**
The bar's options and its question now list the same three numbers,
thirty days is labelled a sample row and not an option,
and "no bar" is decision 3's C,
where it is a question about whether a rule exists.

**Low 11:
held.**
Decision 12's option C is headed by what it is,
a per-pass record whose first section is a per-tree summary,
and the journal line's fate under B and C is stated where the option is.

**Low 12:
held.**
Old decision 9 A and old decision 11 A each bundled doing nothing with a report line.
Both are now one choice,
and the report lines they carried are in decision 12,
which is the decision about what a person reads.

**Low 13:
held.**
"What was not measured" now says the 624 and 10 unreadable units stay under any bar,
because the reader refuses a unit whose first JSON field is not the `rustc` number,
and a refused unit is reported and never removed.

**Low 14:
held and left open.**
The possibility that a metadata change makes a live unit read young is now stated as a possibility and not a rate,
and decision 6 B's Cons and "What was not measured" both say so.
Closing it needs a read of some organically built units' status-change times against their modification times over a week or two.
Nothing here can supply that read,
because it needs time on the folder as it is used.

## What the third gate read found, and what this revision did with it

The words under this heading are the third read's,
not this page's.
Its own status,
what it read and ran,
its findings,
its verdict and what it did not review stand here verbatim,
followed by what this revision did with each finding.
The heading names the document so that a later reader knows whose voice the quotations are.

### What the read says of itself

> This is a same-vendor second pass,
> not an independent review.
> The reader is Claude Sonnet,
> the same model vendor as the session that wrote and revised the page.
> It is unapproved and non-final:
> only the owner declares work complete.
> Nothing in the repository or on GitHub was changed.
> `cargo-shadow lean` was never run,
> in any form,
> and neither was the installed `cargo-shadow` or a released binary of it.
> Nothing under the build folder was walked,
> sized or `stat`ed;
> only the names of five single directories were listed.
> The page read is `doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age.md` at `c3bff2f326`
> (5,091 lines;
> the file as `git show c3bff2f326:<path>`;
> commit time of its last revision 2026-11-29T06:20:30-05:00).
> Line numbers below are lines of that file.
> This review was started at about 2026-11-29T06:25-05:00 and finished at the time on the last line of this
> file.

### What it read and what it ran

> Read,
> whole:
> the page (all 5,091 lines,
> including the embedded record of the second read and its dispositions);
> the brief;
> the owner's answers of 2026-11-28
> (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
> the sections on the service and on the 24-hour rule);
> the measurement record `doc/troubleshooting/cargo-and-a-build-folder-a-cleanup-by-age-has-partly-emptied.md`
> (arms 1 to 5 and the real-crate section).
> Read from the tool at `c3bff2f326` (extracted with `git archive` into scratch,
> read there):
> `lean_idle_trees/tree_qualification.rs`,
> `lean_idle_trees.rs` (tree loop),
> `lean_run/retired_toolchains.rs`,
> `lean_rustup_toolchains.rs` (`retire_nightlies`,
> `judge`),
> `lean_rustup_toolchains/pins.rs`,
> `lean_run/toolchain_step.rs`,
> `lean_run/mechanisms_and_options.rs`,
> `lean_run.rs`,
> `lean_checkouts.rs`,
> `lean_keyed_folder.rs`,
> `lean_build_trees.rs` (`last_activity`,
> `ledger_of`),
> `lean_run_steps.rs`,
> `lean_run/mechanism_dispatch.rs`,
> `lean_unit_removal.rs` (`apply_removals`),
> `lean_unit_reader.rs`,
> `lean_lock_probe.rs`,
> `lean_size_caps.rs`,
> `lean_policy.rs`,
> `lean_command.rs`,
> and every range the page cites in them (`keep/probe-tool-citations-ranges.txt` holds the first and last lines
> of each).
> Fetched with `gh api` (reads only) at the cited commits:
> cargo `ae8f06eb41b8c4a534d0f280f1b9d287f45ead73` (ten files the page cites;
> every path resolves;
> every cited range checked,
> `keep/probe-cargo-citations-ranges.txt`),
> cargo `39eba940bf913a566c4763c836cbe24b9f975200` and `ede6cefea9731cb595942338824c2f9a610b8189` (four files
> each,
> to compare),
> and `holmgr/cargo-sweep` `94a7cf012d40d314896c0fa6986132b0a1e931ba` (two files;
> it is still the head of `master`).
> Probes of my own,
> all read-only (each has a file in `keep/`):
> - `keep/probe-checkout-pins.sh` and `keep/probe-checkout-pins-output.txt`:
>   for each of the checkouts the tool's `list_checkouts` would find,
>   the dated nightly each of the four pin files names.
> - `keep/probe-rustup-toolchains-and-service.txt`:
>   `~/.rustup` listing,
>   the two lines of `settings.toml` that name a toolchain,
>   the four installed toolchains and the date in each manifest,
>   and `systemctl --user` state of `cargo-shadow-lean.service`.
> - `keep/probe-build-folder-toolchain-names.txt`:
>   `ls` of `/home/user/.cargo/build/toolchain` and of each of its four children (names counted,
>   nothing opened).
> - Counts by `git grep` and `git ls-files` of the repository's Cargo workspace roots.
> After my findings were written down I read the revising round's scratch (`.../keep/count-build-base-trees.ts`,
> `build-base-trees.txt`,
>   `worktree-toolchain-pins.txt`) as data.
> I formed finding High 1 from the tool's source before I opened that script;
> the script's own comment then confirmed it.
>   I never read the revising round's `report.md`.
> Everything that was more than a read ran in `systemd-run --user --scope --slice=agent-work.slice` with
> `MemoryMax`,
>   `CPUQuota`,
>   `TasksMax`,
>   `IOWeight=1` and `RuntimeMaxSec`.

### Its findings


### High


#### High 1: "at least 144 ... a floor" is a ceiling

> Passage:
> the first screen,
> lines 151-156 ("At this reading at least 144 of the 12,514 are already past seven days by the tree's own
> directories ... so the true count is at least that and this figure is a floor");
> repeated at 1254,
> 2994 and 3658 ("a floor from the trees' own directories").
> Evidence.
> The tool's idleness test is `idle = now - activity`,
> and a tree is kept when `idle <= needed` (`tree_qualification.rs:110,177`).
> `activity` is `last_activity` (`lean_build_trees.rs:261-292`),
> the **newest** of the mtimes it reads:
> the tree directory and the mtime of every entry directly in it (`newest_in`,
> `:214-228`,
> which includes the ledger file),
> each profile directory and the five directories inside it,
> and,
> for every unit,
> the `fingerprint` directory and the mtime of every entry in it.
> The page's script reads fewer of them:
> its function `treeOwnActivity` takes the tree directory,
> the profile directories and the five directories inside a profile,
> and its own header comment says it is "a lower bound on what that function reads,
> so a tree this counts as older than the idle period may still be kept" (`count-build-base-trees.ts`,
> in the revising round's scratch).
> A maximum over more timestamps can only be newer,
> so fewer trees are idle than the script counts.
> The count of trees the pass finds idle is **at most** 144 (among the 12,514),
> not at least.
> Its gap from 144 is unknown:
> for the 12,035 ledger-only trees the two readings agree to within the moment between creating the ledger's
> name and finishing its write,
> because the ledger is written once and never rewritten (`leave_ledger`,
> `lean_keyed_folder.rs:228-246`),
> so any difference lies in the 479 built trees,
> whose unit fingerprint directories are the likeliest to be newer.
> Why it matters.
> It is the one number the owner reads about the imminent removal,
> and it is the only number on the first screen that says what goes at the first pass.
> "At least 144 go the day the last pin moves" overstates;
> "at most 144,
> and all within seven days of each tree's own last write" is what the code says.
> The headline fact (a live workspace's tree goes,
> ledger-only or built) does not change.
> How sure:
> high on the direction (the code and the script's own comment agree);
> unknown on the size of the gap.
> What settles it:
> say "at most",
> or re-count with the tool's own `last_activity` rule (it reads the fingerprint directories the script left
> out;
> this needs the walk the brief forbids me).

**Held.**
The counting script's own header calls its measure "a lower bound on what that function reads,
so a tree this counts as older than the idle period may still be kept",
and this revision found that line in the file.
What changed:
the first screen,
the tree-rule decision and "What was not measured" now say at most 144 and say why a newest-of-more-timestamps can only be newer.
The headline fact is unchanged:
a live workspace's tree goes once its nightly is unpinned.
#### High 2: the questions do not all stand alone, and the page says they do

> Passage:
> "every term it uses is explained where it is used" (2908-2911) and "each question can be read without the
> others" (2908-2910).
> Evidence,
> reading each question as the only text.
> - **`sample 1`,
>   `sample 2`,
>   `sample 3`** are never defined as a set in the questions section;
>   each gets one gloss,
>   and Questions 2,
>   3,
>   5,
>   7,
>   10,
>   11 and 12 use the names without one.
>   Question 1 glosses sample 1 in a parenthesis ("two shard buckets of the folder",
>   2968),
>   Question 2 A ties sample 3 to "the 479 built trees" by example (3012),
>   and Question 7 glosses sample 2 as "the folder of the nightly pinned when that sample was read" (3268).
>   Question 7,
>   the question about the day,
>   opens with "in the page's samples" (3264) and gives 147.03 GiB of "sample 3's 175.42 GiB" with no gloss of
>   sample 3;
>   a reader with nothing else cannot tell that sample 3 is the 479 built trees under the previous nightly,
>   nor that sample 2 was a toolchain's first day.
> - **"the record's arm 2",
>   "arm 4",
>   "arm 3C",
>   "arm 5"** (3388,
>   3484,
>   3545) are named without saying the record is a measurement of a toy workspace and a small real crate.
>   Question 11 B,
>   "arm 3C saw that cost as nothing while arm 5 deleted 18 files and saw nothing change",
>   cannot be read alone.
> - **"the copy at `00/9f3e5b99417829`"** (Questions 1 A,
>   5 A,
>   6, 9) is used in Question 1,
>   five questions before Question 6 says what a copy is.
> - **`ledger` and "the shadow"** are used in Question 2 B ("the shadow's ledger file",
>   3022) and first explained in Question 13 (3610-3614).
> - **"the units pass"** is used in Question 2 C and first explained in Question 3.
> - **"profile directory",
>   "claim",
>   "claims",
>   "second read",
>   "trash sweep",
>   "waiter in `/proc/locks`",
>   "recorded position",
>   "fingerprint head"** appear in Questions 1,
>   2,
>   3,
>   8 and 10 without a definition at first use.
> - **Forward references that break "each group can be answered without the next"**:
>   Question 4 B (3139-3142) reads "under Question 5's option B its units read 'last built'" (group 2,
>   not yet seen);
>   Question 11 A (3525-3526) defers to Question 12 (group 5).
> Why it matters.
>   The second read's High 2 was exactly this;
> the rewrite fixed the options (each now has a mechanism,
>   a permanent effect,
> a cost and an example) but not the vocabulary.
> The owner who reads Question 7 without the section above it cannot weigh the 147 GiB.
> How sure:
>   high (I can quote each).
>   What settles it:
> define "sample 1/2/3" once at the head of the questions section (what trees,
>   which date,
>   why chosen),
> name the record in Questions 9 to 11,
>   and say what the copy is at its first use;
> move or restate Question 4 B's and Question 11 A's forward references.

**Held.**
Every use the read names was found where it says.
What changed:
the questions section opens with three paragraphs of terms that define the three samples with their dates and sizes,
the measurement record's five arms,
the copy,
the ledger,
the shadow,
the tree pass,
the units pass,
the sweep,
the caps,
the claim,
the trash sweep,
the recorded position,
the fingerprint head,
incremental state,
the status-change time and `mtime-on-use`.
The two forward references are restated in their own words,
and each question now ends with what its answer settles or makes moot.
#### High 3: "the 12,035 ledger-only trees belong to checkouts that exist" is unmeasured, and the repository's own count says most cannot belong to a checkout's tracked workspace

> Passage:
> Question 2 B,
> 3026-3027 ("the 12,035 ledger-only trees under `nightly-2026-11-16` belong to checkouts that exist,
> so under B they stay until each checkout is removed from this repository");
> decision 2 B (1282-1294,
> "for the 17 checkouts that exist");
> Question 13 A and B (3625,
> 3636,
> "the 40 ledger-only trees under `nightly-2026-11-29` belong to workspaces that exist");
> and the ranking "A over B" of both (1342-1347,
> 3044-3050),
> which counts "12,647 trees and 175.42 GiB" as what B keeps.
> Evidence.
> A tree is one workspace's build folder,
> and a checkout can hold many workspaces.
> The repository has 39 Cargo workspace roots per checkout (`git grep --files-with-matches '^\[workspace\]'
> c3bff2f326 -- '*Cargo.toml'` gives 39,
> from 39 tracked `Cargo.toml`).
> With 26 checkouts that is at most 1,014 workspace roots in existing checkouts,
> against 12,078 ledger-only trees under the two older nightlies.
> At least about eleven thousand of them cannot belong to a tracked workspace of an existing checkout of this
> repository (untracked workspaces inside checkouts are possible and the page does not say).
> Whether the remainder belong to workspaces that are gone is also unmeasured here:
> removed worktrees and throwaway fixtures are gone (and the workspace-gone arm removes those at seven idle days
> **under B as well**,
> `tree_qualification.rs:146-149`),
> but workspaces can also live elsewhere on the account (the folder that holds every agent scratch folder,
> `/home/user/temp/agent`,
> has a link count of 3,197 at 2026-11-29T06:57:50-05:00,
> so thousands of folders,
> any of which could be a workspace root;
> `keep/probe-evidence-notes.txt`).
> The bound is on checkouts only;
> the existence of the remainder is unknown,
> which is the point.
> The page's own list of what was not measured says the workspace-gone arm "was not measured either",
> but only for the 4,445 template-shape trees (3659-3662);
> nothing says the same of these 12,078,
> and the ledgers that would settle it were not read (the brief for the page forbade walking inside trees).
> Why it matters.
> Question 2 A against B is ranked on "A removes ...
> where B keeps 12,647 trees and sample 3's 175.42 GiB until each checkout is removed".
> If most of those trees are of gone workspaces,
> B and A remove nearly the same trees,
> and A's real advantage is the live-workspace remainder;
> the page states that remainder as the whole,
> and it is unmeasured either way.
> The same unmeasured premise carries Question 13's "A over B" and its "12,118 directories" and "would churn".
> The owner is being asked to rank on a figure the page could not have measured and the repository's own counts
> contradict.
> How sure:
> high that the figure is unmeasured;
> high that the 1,014 bound holds for tracked workspaces;
> medium on how many live workspaces exist untracked.
> What settles it:
> one bounded read of the ledger file of each ledger-only tree (one small read per tree,
> no walk) with an `exists` test of the root it names;
> or the tool's own `lean run --dry-run --only trees --why-tree <path>` over a sample,
> which the brief forbade me to run.

**Held.**
This revision ran the repository's own count and got 39 tracked workspace roots per checkout,
and the checkouts number 23 at its own reading,
so at most 897 of the 12,078 ledger-only trees can belong to a tracked workspace of this repository.
What changed:
the claim is withdrawn wherever it stood and the bound is stated with the command that gives it,
together with the fact that the ledgers were not read.
#### High 4: answers bind each other, and the page does not say so

> Passage:
> the lead-in of the questions (2906-2928),
> "Each group can be answered without the next".
> Evidence,
> each checked in the question text.
> - **Question 1 B decides Question 2.**
>   Question 1 B "replaces the tree pass's evidence rules (does the workspace
>   exist,
>   is the toolchain pinned) with a directory timestamp" (2963-2965).
>   Decision 1 says it "says nothing about trees" and "whether the tree rule the tool already has stays is
>   decision 2" (1102-1103).
>   An owner who answers 1 B has dropped the tree rule,
>   and Question 2 A or B is then a contradiction,
>   unsaid.
> - **Question 1 B moots Questions 3,
>   5,
>   6,
>   9 and 11**,
>   which are all about units;
>   **Question 3 C ("no age rule") moots Questions 4 to 11** (all about the bar);
>   the page says it only of Question 7 ("this decision assumes decision 3 answered yes",
>   1888-1890).
> - **Question 2's ranking presumes Question 3 C.**
>   "B keeps ...
>   sample 3's 175.42 GiB until each checkout is removed" (3044-3045, 1345) is true only if no age rule exists.
>   With any age rule (Question 3 A or B),
>   the units pass reads every profile directory of those trees,
>   and nothing rebuilds units under an unpinned nightly,
>   so every unit there passes any bar within one bar's length;
>   the page's own figures say a one-day bar takes 147.03 of the 175.42 GiB at the first pass (3265-3267).
>   So under 3 A the claim "until each checkout is removed" holds for at most a bar's length,
>   and the byte claim in 2's ranking holds only under 3 C;
>   the page says (1208 and 1358) that 3 assumes 2's answer,
>   and not that 2's ranking assumes 3's.
> - **Question 1's ranking presumes Question 5 B.**
>   "A removes what the owner named and keeps every unit a build
>   used" (2977;
>   1188 "still used").
>   Under Question 5 A (the reading the tool has),
>   a day removes units a build used this morning:
>   the page says so itself (5.25 GiB and 5.49 GiB,
>   3175).
> - **Question 4 B reads Question 5 B** (3139-3142),
>   a forward reference into the next group.
> - **Question 9 A's cost figure presumes Question 11 A** (Medium 12).
> - **Question 11 A defers to Question 12** (3525-3526),
>   a forward reference into the last group.
> - **Question 10 C and D contradict the owner's standing words** ("under cargo's own lock") and are not flagged
>   (Medium 6).
> Why it matters.
>   The page's design is five groups answerable in order.
> An owner who answers in order can give answers that cannot both hold (1 B then 2 A),
> or can rank 2 on bytes that 3 empties.
>   Each is a sentence to add.
> How sure:
>   high for each (the quotes are the evidence).
>   What settles it:
>   a short "this answer settles,
> or makes moot,
>   these others" line under each question,
>   and removal of the forward references.

### Medium

**Held.**
Both unsaid bindings the read found were real:
Question 2's ranking presumed Question 3's option C,
and Question 1's presumed Question 5's option B.
What changed:
every question ends with what its answer settles or makes moot;
Question 1's ranking says which reading of an age its reason rests on;
Question 2's ranking says the bytes stay until each checkout is removed,
or until a bar removes their units if Question 3 answers A;
and Question 10's options C and D say in their own text that they depart from the owner's words.
#### Medium 1: the first screen leaves out the toolchain step, which uninstalls the same nightly on the same test, with no seven-day clock

> Passage:
> 101-120 (the first screen) and Question 2 A's cost sentence (1247-1250,
> 3007-3010,
> 3046-3047:
> "a cold tree for a build that names a retired nightly").
> Evidence.
> A run takes five mechanisms in a fixed order:
> records,
> **toolchains**,
> Podman,
> trees,
> units (`RUN_ORDER`,
> `lean_run/mechanisms_and_options.rs:76-82`).
> The toolchains step (`retire_nightlies`,
> `judge`,
> `lean_rustup_toolchains.rs:257-431`) asks the same question of `Pins`,
> with the same pin reader:
> a dated nightly no checkout's lock pins,
> and no rustup setting names,
> is passed to `rustup toolchain uninstall` (`toolchain_step.rs`,
> `RealRustup`),
> after three keeps:
> a process names it in `RUSTUP_TOOLCHAIN`,
> its directory was changed within seven days (`lean_rustup_toolchains.rs:354-363`),
> a process uses it.
> There is no seven-day idle clock after the pin moves.
> Here the directory of `nightly-2026-11-16` was last changed 2026-11-17T16:36:50-05:00
> (`keep/probe-rustup-toolchains-and-service.txt`),
> so it is already past the grace and goes at the first run after the last pin leaves;
> `nightly-2026-11-28` (changed 2026-11-28T17:59:50-05:00) is kept by the grace until about 2026-12-05.
> The README says both halves plainly (`package/cargo-shadow/cli/README.md:1673-1690`:
> "so a nightly pinned only that way was retired and its keyed trees went at seven days although their
> workspaces exist").
> Why it matters.
> On the day the last pin moves,
> the tool first uninstalls the nightly and then,
> seven idle days later,
> deletes every tree under it.
> A build that "names the retired nightly explicitly" does not meet a cold tree;
> it meets a toolchain that rustup no longer has.
> That makes Question 2 B's "a build that names the retired nightly keeps its cache" (1286-1287) moot,
> and it strengthens A over B,
> but the page's account of what A gives up is incomplete.
> The owner chose the toolchain mechanism on 2026-11-07,
> so this is not new to them;
> what is missing is that it is the same trigger,
> in the same pass,
> and earlier.
> How sure:
> high (code,
> README and my listing agree).
> What settles it:
> one sentence on the first screen,
> and a corrected cost sentence in Question 2 A and B.

**Held.**
This revision read `RUN_ORDER` at `mechanisms_and_options.rs:76-82`,
`retire_nightlies` and `judge` in `lean_rustup_toolchains.rs`,
and `RealRustup` in `lean_run/toolchain_step.rs`,
and all three say what the read says.
What changed:
the first screen has a paragraph on the toolchains step with the order,
the three keeps and the absence of an idle clock,
and the tree-rule decision no longer says a build that names a retired nightly finds its tree gone and starts cold.
#### Medium 2: the first screen does not say the service is off, nor that the owner has already decided to switch it on

> Passage:
> 97-100 ("it is here before any question because switching the cleanup service on switches it on").
> Evidence.
> `systemctl --user is-enabled cargo-shadow-lean.service` says `disabled`,
> `is-active` says `inactive` (probe file,
> read at 2026-11-29T06:35:03-05:00).
> The owner's standing answer (`owner-answers-of-2026-11-28...md`,
> 715-742 for the first,
> and the heading at 900 with the quoted answer at 905-912,
> recorded 2026-11-28T17:17:20-05:00) is to "enable and start the unit with all five cleanups" once the fix is
> installed and a dry run repeated.
> The page says neither,
> and does not name the five cleanups.
> Why it matters.
> The retired arm is armed by a decision the owner has already taken,
> not by anything this proposal asks.
> Question 2 therefore sits on the path of switching the service on,
> not on the path of this proposal's build,
> and the page should say so.
> It also changes Question 2's urgency relative to the others (Verdict,
> below).
> How sure:
> high.
> What settles it:
> two sentences on the first screen.

**Held.**
This revision ran both commands at 2026-11-29T07:07:08-05:00 and got `disabled` and `inactive`,
and read the answer in the decision record.
What changed:
the first screen states the service's state and the owner's decision,
names the five mechanisms,
and quotes the answer under "The decisions that already bind the answer,
above,;
this page's head puts Question 2 on that path.
#### Medium 3: six ranges of `lean_run_steps.rs`, cited in seven places, point at the wrong lines, and the disposition says citations were re-read at `main`

> Passage:
> 684,
> 990-991,
> 1367-1368,
> 2128,
> 2193,
> 2364, 2370.
> Evidence.
> At `c3bff2f326` `sweep_and_cap` is `lean_run_steps.rs:91-175`;
> the per-profile calls to `apply_removals` are 107-132;
> `judged += 1` is line 133;
> the "retried by the next run" summary line is 166-168;
> `run_records` begins at 187.
> The page cites:
> `sweep_and_cap` at `:142-200` (684,
> 1367-1368:
> lands in the last third of `sweep_and_cap` and in `run_records`);
> the per-profile call at `:155-171` (990-991:
> that is the summary lines);
> the plan-against-the-folder-as-it-stands claim at `:154-166` (2128);
> `sweep_and_cap` at `:106-142` (2193:
> mid-function);
> `judged += 1` at `:184` (2364:
> a doc comment of `run_records`);
> the summary line at `:162-164` (2370:
> the size-caps line).
> The cause is visible in history:
> `59ad0333ec` (2026-11-28T23:50:34-05:00) split the file,
> and `sweep_and_cap` moved from line 131 to line 80.
> The citations to the files that commit also touched (`lean_unit_removal.rs`,
> `lean_idle_trees/tree_qualification.rs`,
> `profile_directories.rs`,
> `lean_run/mechanism_dispatch.rs`) were re-read and are right.
> The second read's Low 1 is marked "held ...
> read at `main`";
> for this file it is not.
> Two minor offsets besides:
> `pins.rs:309-370` runs 4 lines past `pins_in` (which ends at 366),
> and `tree_qualification.rs:111-118` stops one line before the arm ends (119).
> Why it matters.
> A builder who follows these citations lands in the wrong function;
> `judged += 1` and the retry wording are the two that carry Question 10's argument.
> The fix is mechanical.
> How sure:
> high (each range printed in `keep/probe-tool-citations-ranges.txt`).

**Held.**
This revision checked every one of the six against the file in its worktree and found the same offsets,
and the two per-profile calls at `lean_run_steps.rs:107-132`.
What changed:
all six are corrected,
the two minor offsets as well,
and the corrected ranges are the ones the claims lean on,
so a script checks each of them for a token the claim depends on.
#### Medium 4: Question 3 C's "the folder reached 3.2 TiB with these two rules as its only unit rules" is not supported

> Passage:
> 1464-1470 and 3095-3099 ("The folder reached 3.2 TiB with these two rules as its only unit rules;
> ...
> which is what it did to 3.2 TiB").
> Evidence.
> The sweep and the caps run in the units pass of `lean run`,
> and the service is disabled (Medium 2).
> The page's own figures for that pass say it judges about 1,782 of 68,755 profile directories in the time a
> pass has (`lean_policy.rs:114-145`) and "reached about 700 of several thousand in 40 minutes" on the first run
> (`mechanisms_and_options.rs`,
> doc of `RUN_ORDER`).
> Nothing on the page shows a pass that completed over this folder;
> the 24-hour rule that stood until 2026-11-28 is a different rule,
> and whether it ever deleted here the page does not show.
> So the 3.2 TiB is not evidence of what the sweep and the caps leave when they run over everything.
> Why it matters.
> It is the con of C and the example that carries A over C ("which is what it did to 3.2 TiB").
> The ranking may stand on other grounds (a cap bounds one directory,
> not their count),
> but this sentence says the rules were tried and failed,
> and the page has no record that they were.
> How sure:
> medium-high (I did not read the service's journal,
> which the page also did not).
> What settles it:
> say the rules have barely run on the folder,
> or cite a journal line of a completed units pass.

**Held.**
The tool's own doc says what the read says (`mechanisms_and_options.rs:66-73`),
and the service is disabled.
What changed:
the rule-without-an-age option's example and con are replaced by what is so,
that neither rule has finished a pass here,
and the ranking's reason rests on what a cap bounds instead.
#### Medium 5: Question 5 B's transition is stated with a logic slip, presumes a one-day bar, and leaves the pause undecided

> Passage:
> 1678-1686 and 1748 (decision 5 B),
> 3194-3197 and 3208 (Question 5 B).
> Evidence.
> Decision 5 B:
> "the switch has to be followed by a period in which the bar removes nothing it would not have removed under A,
> and this page proposes that period as one bar,
> or as dry runs only."
> During the transition B **is** A,
> so "removes nothing it would not have removed under A" is true of every minute of it and prevents nothing.
> The intended meaning is probably "removes nothing at all".
> The sentence also offers two periods ("one bar" or "dry runs only") inside one option,
> which are separable choices.
> Question 5 B says "for a whole day after the experiment is switched on it reads exactly as A does" (3196) and
> "one day of transition" (3208),
> which holds only if Question 7 is answered A;
> the decision's body says "one bar".
> Neither says whether deletion by age pauses in that period.
> If it does not pause,
> B's first day removes the same 5.25 and 5.49 GiB that A does,
> the very thing B is ranked above A for avoiding.
> Why it matters.
> Question 5 is the question the page ranks B first on,
> and the transition is its main cost.
> The owner cannot tell if "B" includes a deletion pause.
> How sure:
> high for the slip and the presumption;
> the pause is a gap,
> not an error.
> What settles it:
> say "no deletion by age until a whole bar has passed after the switch",
> or put the pause to the owner as its own choice.

**Held.**
The sentence was a slip and the pause was unstated.
What changed:
option B now says deletion by age pauses for one whole bar after the switch,
what that costs,
and that leaving the pause out is one variant of the same option;
its con,
the ranking's cost sentence and Question 5 B carry it.
#### Medium 6: Question 10 offers two options that contradict the owner's own words and does not say so

> Passage:
> Question 10 C and D (3477-3496;
> decision 10 C and D,
> 2464-2500);
> the owner's words at 178 ("under cargo's own lock").
> Evidence.
> The owner's answer reads "remove a build unit whole ... once it was not built for a day,
> under cargo's own lock" (quoted at 175-179).
> The page says of the day (Question 7) and of the folder (Question 4) that the other answers depart from the
> owner's words;
> Question 10 offers "No lock" (C) and "No lock,
> and the lock table read" (D) and ranks them last without saying they depart.
> The owner's answer left open "which lock is taken and what a build that meets it does",
> not whether to take one.
> Why it matters.
> Two of Question 10's four options are already decided against by the owner's own words;
> the lock question that is really open is skip (A) against bounded wait (B).
> Offering C and D as live options asks the owner to settle again what they settled.
> How sure:
> high.
> What settles it:
> one line under Question 10 that C and D depart from "under cargo's own lock".

**Held.**
What changed:
the lock decision's opening says which lock is asked about and that C and D amend the owner's words,
and each of the two options says so before it says how it works;
Question 10's head repeats it.
#### Medium 7: Question 13 B's mechanism does not follow from the code, and the obvious third option is missing

> Passage:
> decision 13 B (2787-2810) and Question 13 B (3628-3640).
> Evidence.
> The shadow writes the ledger **before** it starts cargo (`apply_keyed_build_dir`:
> `leave_ledger(&folder, &root); command.env(...)`,
> `lean_keyed_folder.rs:338-340`),
> and `leave_ledger` creates the folder (`create_dir_all`) and writes the file only if it is not already right
> (`:228-246`).
> So at that moment the shadow cannot know whether the run "built something in the tree";
> "write the ledger only when the run built something" is a different design (a write after the child ends),
> and the page does not say how it works (the rule it quotes asks for the mechanism).
> Further,
> the 12,078 and 40 existing ledger-only trees keep the ledgers they have,
> so B changes nothing for them:
> "the 40 ledger-only trees ... would churn" (3636-3637) and "12,118 directories ...
> and makes the folder churn" (3644) do not follow;
> only future runs are affected,
> and a `cargo metadata` that builds nothing would then create no tree at all (unless cargo itself creates the
> folder),
> so there is nothing to remove "three weeks later and re-create".
> A third option the page does not weigh:
> let the tree pass remove a tree that holds only a ledger (no unit,
> no profile directory) once idle,
> since it holds no cache and the next shadowed cargo re-creates it.
> The page itself says what these trees cost the units pass "is measured nowhere" (the cost of a listing and a
> probe per tree),
> so the question is about an unmeasured cost.
> Why it matters.
> The owner is asked to choose between "leave" and a change whose stated consequences do not follow,
> with the natural option absent.
> How sure:
> high on the ordering of `leave_ledger` and cargo's start;
> medium on what a redesigned shadow would do.
> What settles it:
> restate B with its mechanism,
> or replace it with the idle-ledger-only-tree option;
> mark the question as one that can wait until the cost is measured.

**Held.**
This revision read `leave_ledger` and `apply_keyed_build_dir` at `lean_keyed_folder.rs:228-246` and `:339-340` and confirmed the order the read describes.
What changed:
the option is replaced by the third option the read named,
as B,
and the "stop leaving a ledger" design is kept as C with its mechanism spelled out as a write after the child ends and with the fact that it removes nothing that exists.
The ranking is B > A > C and the question is marked as one that can wait.
#### Medium 8: Question 7's sample 3 yields are, in large part, bytes that the shipped tree rule removes anyway; and seven days is what the shipped sweep removes

> Passage:
> Question 7 (3258-3322),
> decision 7 (1885-2057),
> Question 3 A and B examples (3071,
> 3088).
> Evidence.
> Sample 3 is the 479 built trees under `nightly-2026-11-16`;
> Question 2 A says those leave "within seven days of the last pin moving" (3012-3014),
> and the first screen says the same.
> The headline of Question 7,
> "a day removes 147.03 GiB of sample 3's 175.42 GiB;
> three days 10.39;
> seven days 7.27",
> is therefore,
> for sample 3,
> the difference between what a bar removes before the tree rule removes everything.
> Where a bar is the only rule going forward is the template-shape trees (never retired;
> sample 1 holds 29,665 of its 30,031 units in them) and the current nightly's folder (sample 2,
> unmeasured after its first day).
> Separately,
> the page found (Question 3 A and B examples) that the seven-day bar selects exactly the units the shipped
> sweep's rule selects in both samples (6,705 units,
> 7.27 GiB in sample 3;
> 23,560 units,
> 20.58 GiB in sample 1),
> and that the tool's per-profile sweep selects no more than the script's rule.
> So on switch-on the shipped tool already removes,
> at most,
> the "seven days" row;
> Question 7 C adds only what the per-profile sweep leaves of that set,
> which is unmeasured,
> and nothing outside it.
> Neither fact is in Question 7 or on the first screen.
> Why it matters.
> The owner reads Question 7 as a choice among 147,
> 10 and 7 GiB of reclaimed space.
> For sample 3,
> all three are moot if the tree rule fires (everything under the nightly goes),
> and the seven-day row is what the shipped sweep removes anyway.
> How sure:
> medium-high (a reading of the page's own figures and of the rule order).
> What settles it:
> two sentences in Question 7:
> which of the samples' bytes the tree rule removes anyway,
> and that seven days is the shipped sweep's own set in these samples.

**Held.**
What changed:
Question 7's lead states both facts,
and says that sample 2's "nothing" is a first-day fact.
#### Medium 9: the three rankings that are withdrawn or not ordered do not say what would order the options

> Passage:
> Question 4 (3146-3153),
> Question 7 (3315-3322),
> Question 11 (3548-3553).
> Evidence.
> Each says what was not measured and stops ("because nothing measured option B's object";
> "the samples ... cannot order what any of them delivers";
> "differ in a cost this page has no measurement of").
> None says what measurement,
> or which of the owner's own preferences,
> would order them (for Question 4:
> a count and size of the 26 checkouts' `target/` directories;
> for Question 7:
> the gap between a tree's builds,
> or a dry run at each number over the real folder,
> which is what Question 8 B is for;
> for Question 11:
> the age and recompile cost of incremental directories).
> Question 8 B would give the measurement Question 7 lacks,
> and the page does not link them.
> Why it matters.
> A withdrawn ranking is useful only if the owner can see what would restore it.
> How sure:
> high.
> What settles it:
> one clause each.

**Held.**
What changed:
Question 4 names a count and an age of the checkouts' `target/` directories,
Question 7 names a folder-wide scan at each number and a record of the gap between two builds of one tree,
and Question 11 names the age of sample 2's incremental directories and one recompile after a removal.
#### Medium 10: Question 8 B bundles a dry-run override with a real-run override

> Passage:
> Question 8 B (3340-3356) and decision 8 B ("for a dry run as for a real one").
> Evidence.
> B says `--age-days <n>` overrides the constant "for a dry run and for a real run".
> It also lists as a con that "a real run with an override is a deletion at a number the service does not use".
> The safer variant,
> an override for dry runs only,
> which keeps everything B is ranked for and avoids that con,
> cannot be chosen;
> the second read's Low 2 asked for exactly this to be separate ("whether a real run may use an override at
> all"),
> and the rewrite folded it into B.
> Why it matters.
> The rule that separable decisions are not bundled,
> and "both,
> in this order" must be reachable,
> applies.
> How sure:
> high.
> What settles it:
> split B into B1 (dry runs only) and B2 (both).

**Held.**
What changed:
the option is split into B1,
an override a dry run may use,
and B2,
the same honoured by a real run,
and the ranking is B1 > B2 > A with the reason for each adjacent pair in what each delivers.
#### Medium 11: three sentences still describe the tree pass or the tool as keeping a live workspace's cache

> Passage:
> 1296-1297 ("The tool never removes a live workspace's cache,
> which is the property its other rules were written around");
> 2816-2817 and 3641-3642 ("A keeps a live workspace's tree,
> which is the rule the tree pass was written around").
> Evidence.
> The first is false of the shipped tool:
> the sweep and the caps evict units of live workspaces' trees,
> and the retired arm removes whole live trees (the page's own first screen).
> The second and third are true only of trees under a nightly that is still pinned.
> The disposition of the second read's High 1 says "every sentence that promised otherwise is corrected";
> these three were not.
> Why it matters.
> They are the "Pros" of Question 2 B and the ranking reason of Question 13,
> i.e.
> the places the owner is told what to value.
> How sure:
> high.
> What settles it:
> "the tree pass keeps a tree whose workspace exists while its nightly is pinned".

**Held.**
What changed:
the tree-rule decision's option B pros now say what is true of it,
and the ledger question's ranking no longer says it keeps a live workspace's tree.
A grep for the phrase finds it nowhere in this page's own text.
#### Medium 12: Question 9 A's cost (5 to 9 times warm) comes from an arm whose rebuilt units kept their incremental sessions, and the page does not say so

> Passage:
> 538-541 (the cascade),
> decision 9 A (2213-2230),
> Question 9 A (3386-3391).
> Evidence.
> The record's arm 2 says of the 279 ms figure:
> "a factor of 5 to 9,
> and less than a cold build because the rebuilt units kept their incremental sessions" (`measurement-record`,
> arm 2,
> "Cost").
> The page quotes 5 to 9 and omits the reason.
> Under Question 11 B (the bar also removes incremental directories),
> or under the size cap,
> the cascade rebuilds without incremental state,
> and the nearer figure is arm 1's cold 29 to 35.
> So Question 9 A's cost is conditional on Question 11 A,
> and neither question says so.
> Why it matters.
> The page ranks A over B on the cost of "the measured cascade".
> How sure:
> high (the record says it).
> What settles it:
> carry the record's clause,
> and say Question 11 B raises the cost.

**Held.**
The record's line is at `doc/troubleshooting/cargo-and-a-build-folder-a-cleanup-by-age-has-partly-emptied.md:516-519` and says exactly what the read says.
What changed:
Question 9 A carries the clause and says that where incremental state goes too the nearer figure is arm 1's 29 to 35,
and Question 11's "settles or makes moot" line says it decides which figure applies.
#### Medium 13: the figures on the first screen rest on two scripts that live only in scratch the machine deletes a day after its last change

> Passage:
> "What this page's figures rest on" (3830-3836:
> "`count-build-base-trees.ts` and `count-worktree-toolchain-pins.ts`,
> both in this round's scratch folder with their output").
> Evidence.
> `git ls-tree -r c3bff2f326` has no file named `count-build-base-trees`,
> `count-worktree-toolchain-pins`,
> `read-units-and-ages`,
> `measure-age-fields` or `fetched-source-sha256`;
> the folder that holds the first two was last changed 2026-11-29T06:22 and is deleted by the machine a day
> later.
> The counts they produced (17,174;
> 12,514;
> 479;
> 144;
> 133;
> 90;
> 80; 40) are the first screen's evidence.
> The page restates the rules of the earlier round's script in prose so a reader can re-implement them;
> it does not do so for these two.
> Why it matters.
> After tomorrow the first screen's numbers cannot be re-derived from the repository.
> How sure:
> high.
> What settles it:
> commit the two scripts and their output beside the page (or in a doc under `doc/planning/`),
> or say in the page that they were scratch.

### Low

**Held.**
What changed:
every script behind a count this page keeps,
and what it printed,
now stand in `doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age-figures/`,
with a `README.md` giving each one's command and reading.
The fixture and the checkouts' pins were run again by this revision and their new output stands there too.
The readings it could not repeat say so at the figure,
and "What this page's figures rest on" says which file carries which figure.
#### Low 1: "the one rustup's default resolves to" is false here

> Passage:
> 132-133 ("`nightly-2026-11-29`,
> the nightly every other checkout pins and the one rustup's default resolves to").
> Evidence:
> `~/.rustup/settings.toml` has `default_toolchain = "nightly-x86_64-unknown-linux-gnu"`.
> That is a separate install (installed 2026-11-17),
> whose manifest date is `2026-11-17` and whose cargo is `ede6cefea 2026-11-11`;
> `nightly-2026-11-29` has date `2026-11-29` and cargo `39eba940b 2026-11-27`.
> The shadow does not key by rustup's default at all:
> the toolchain comes from a leading `+toolchain` or `RUSTUP_TOOLCHAIN` (`lean_keyed_folder.rs:127-159`),
> and with neither "no known toolchain" sets nothing (`:21`),
> so such a run goes to a template-shape tree.
> The revising round's own pins output says rustup's settings "name no dated nightly".
> Effect on the owner:
> none on the rule (a floating name pins no dated folder);
> the sentence is simply wrong.

**Held.**
This revision read that line and got the same value.
What changed:
the phrase is gone,
and the paragraph on the folder's shapes says that a folder whose name is not a dated nightly is neither retired nor judged by the toolchains step.
#### Low 2: three timestamps for one reading, one of them impossible

> Passage:
> 122 (reading "at 05:53:59"),
> 162-163 (counts "at 05:54:19",
> pins "at 05:54:49"),
> 249 ("again on 2026-11-29T06:54:19-05:00").
> The last is after the page's own commit time (2026-11-29T06:17:41-05:00 for the revision's first commit) and
> the scratch output it names says `10:54:19.912Z`,
> which is 05:54:19-05:00.
> So 249 should read 05:54:19,
> and the one reading is labelled with three different times.

**Held.**
The committed output says `2026-11-29T10:54:19.912Z`.
What changed:
the count reads `2026-11-29T05:54:19-05:00` where it stands,
and the output beside the page is the one that says so.
#### Low 3: counts that did not move together

> - 1294:
>   "the 17 checkouts that exist";
>   elsewhere 22 (127,
>   1252,
>   2988).
> - 1320:
>   "41 under `nightly-2026-11-29`";
>   elsewhere 40 (2746,
>   3613,
>   and 80 - 40).
> - 2561:
>   sample 2 "in 80 trees";
>   sample 2 is 79 trees (80 is the 11-29 folder).
> - 239-242:
>   in the 2026-11-28 reading,
>   "12,486 trees ... 479 hold a profile directory;
>   12,035 hold nothing but the ledger":
>   12,486 - 479 = 12,007;
>   12,035 is the 2026-11-29 figure.
> - 230-231:
>   "Three shapes exist",
>   and four are listed.
> - 137:
>   "The rest,
>   4,445 trees ... are never filed under a toolchain":
>   the rest is 4,447 (two sit under `toolchain/nightly-x86_64-unknown-linux-gnu`).
> - 127,
>   1252,
>   1517,
>   1549,
>   2988,
>   3126,
>   3143:
>   "22 checkouts" (and the 264 GiB bound) were 26 at 2026-11-29T06:28-05:00.
> - The shares at 930-945 divide by 16,800 (the 11-28 count) next to a folder of 17,174,
>   without saying so at the figure.

**Held.**
Every one of the arithmetic slips was found where the read says.
What changed:
12,007 for the 2026-11-28 reading,
40 ledger-only trees under `nightly-2026-11-29`,
79 trees for sample 2,
"Four shapes exist",
4,447 with the two under the floating toolchain folder named,
23 checkouts with the 276 GiB bound,
and the shares' 16,800 denominator stated at the figure.
#### Low 4: "three lines of `extern location for zmij does not exist`"

> Passage:
> 597,
> 2456, 3485.
> The record's error block (lines 79-81 of the record) has three lines naming three crates:
> `zmij`,
> `itoa`,
> `memchr`.
> The page's quotation reads as three lines about `zmij`.

**Held.**
What changed:
both places now say the build printed one line each for `zmij`,
`itoa` and `memchr`,
in the record's own form.
#### Low 5: the disposition of the second read's Low 9 is not true

> The disposition says the plan's exclusive-bytes figure "is marked as taken on btrfs,
> before the base was this ZFS dataset".
> The page does not contain "btrfs" (797-802 give the figure with no filesystem).
> The plan's figure is from `btrfs filesystem du` (`lean-build-dirs.md:101-105`).

**Held.**
What changed:
the figure's paragraph now says it was taken with `btrfs filesystem du` before this base was a ZFS dataset,
and that whether ZFS block cloning shares extents the same way was not measured.
#### Low 6: "its clock starts on the day the last checkout moves" is not how the rule works

> Passage:
> 143,
> 2991 ("starts a seven-day clock on every tree under the old one").
> There is no clock set by a pin moving;
> the test is each tree's own idle time.
> The page then says correctly that trees already idle go at the first pass,
> so the two sentences read against each other.
> "Each tree goes seven days after its own last write,
> or at the first pass if it is already older" is the rule.

**Held.**
What changed:
the first screen and Question 2 say each tree goes seven days after its own last write,
or at the first pass after the pin moves if it is already older.
#### Low 7: "the installed cargo" is four cargos, and the one the page reads is not the one that wrote sample 3

> The page reads cargo `ae8f06eb41` "the commit the installed `cargo 1.102.0-nightly (ae8f06eb4 2026-11-21)`
> reports".
> Four toolchains are installed:
> `nightly-2026-11-28` reports `ae8f06eb4`,
> `nightly-2026-11-29` (the one checkouts pin now) `39eba940b 2026-11-27`,
> and `nightly-2026-11-16` and the floating `nightly` (the default) `ede6cefea 2026-11-11`.
> The four files I compared are byte-identical between `ae8f06eb4` and `39eba940b`,
> so every claim holds for the nightly in use now.
> They differ from `ede6cefea` in 12 lines of `layout.rs`,
> 10 of `compilation_files.rs` and 173 of `fingerprint/mod.rs`,
> chiefly the `invoked.timestamp` naming,
> which the page already handles;
> sample 3's units were written by that older cargo.
> Say which toolchain's cargo the source is.

**Held.**
What changed:
"What this page's figures rest on" names which toolchain's cargo the source is,
that four cited files are identical between the two newer commits,
and that sample 3's units came from the older one.
#### Low 8: "without walking inside a tree" overstates the counting script

> Passage:
> 3648-3652 ("Nothing was walked inside a tree on this revision");
> the script's `profileDirs` lists each tree's entries to a depth of three directories to find profile
> directories (as the tool does,
> `profile_dirs_read`).
> It does not size or `stat` below a profile directory,
> so the claim is close;
> it is a bounded listing inside each tree,
> not none.

**Held.**
What changed:
the sentence now says the script lists each tree to three directories deep and reads nothing below a profile directory.
#### Low 9: two ranking sentences hold a standard the page withdraws elsewhere

> Decision 10 ranks D over C (2505-2512) although it says "how much smaller D's window is was not measured",
> while Questions 4,
> 7 and 11 withdraw a ranking for an unmeasured cost.
> Question 9's A over B,
> "B's rule keeps every old unit that has a young dependant and so removes almost nothing there",
> is an inference the page's Cons mark unmeasured ("unmeasured under a last-build one").

**Held.**
What changed:
the rank of D over C says it rests on the one thing D delivers and not on a measured width,
and says neither ranks above B because a window nobody measured is not a proof.
Question 9's reason for A over B names the reading it rests on,
and its cons say that under a last-use reading the two remove nearly the same set,
which this page did not measure.
#### Low 10: the folder is account-wide and the pins are one repository's

> `list_checkouts(start)` returns the main checkout and its registered worktrees (`lean_checkouts.rs:67-93`);
> the pins come from those and rustup's settings (`lean_run.rs:184,240-241`).
> A tree of a workspace in another repository,
> filed under a dated nightly named by `RUSTUP_TOOLCHAIN`,
> is judged retired by this repository's pins alone.
> The page says "the repository's checkouts" and never that other repositories' trees share the folder.
> I could not tell how many such trees exist (the ledgers say,
> and the brief forbade reading them).

**Held.**
This revision read `list_checkouts` at `lean_checkouts.rs:67-93` and the pin set at `pins.rs:309-366`.
What changed:
a paragraph on the folder's shapes says the folder is account-wide while the pin set is one repository's,
and that how many trees of other repositories live in it was not measured.
#### Low 11: the bar's own removals would count as activity for the tree pass

> Not on the page.
> `last_activity` reads directory mtimes (`newest_in`,
> `lean_build_trees.rs:214-228`),
> including `build/` inside each profile directory and the mtime of each entry in it (`:270-289`).
> A unit removed by a claim into the trash is a rename out of `build/<package>/`,
> which moves that directory's mtime.
> So after a bar empties a tree's units,
> the tree pass reads the tree as written at that moment,
> and the retired and workspace-gone arms wait up to seven days more.
> The size cap and the sweep already do this;
> the bar would do it for most units.
> It is a code reading,
> not a probe (I did not run the tool):
> the effect is a delay of at most the idle period,
> not a wrong removal.
> Question 2 and Question 3 are said to reach "the same bytes" (1208,
> 1358);
> this is the way they touch.

**Held.**
What changed:
the age-rule decision ends with that reading as a paragraph of its own,
saying what it delays and that it was read from the code and not probed,
and "What was not measured" says so as well.


### Its closing asks, in its own words

#### Whether each question stands alone, and whether answers bind

> do rankings give delivered reasons
> Group sizes are 4,
> 2,
> 2,
> 3 and 2,
> so "at most four" holds.
> "Each group can be answered without the next" does not hold twice:
> group 1 needs group 2 (Question 4 B names Question 5 B,
> 3139-3142) and group 4 needs group 5 (Question 11 A names Question 12,
> 3525-3526).
> Question by question,
> and I give the finding each rests on:
> - **Question 1.**
>   Nearly alone;
>   "the profile directory's lock",
>   "the tree pass",
>   "the copy at ..." are used before they are explained.
>   Option B decides Question 2 and moots Questions 3,
>   5,
>   6,
>   9 and 11 (High 4).
>   The ranking is in delivered terms (what the owner named;
>   no byte gain;
>   effort is named as not a reason),
>   but its "keeps every unit a build used" is true only under Question 5 B.
> - **Question 2.**
>   Not alone ("sample 3",
>   "ledger",
>   "the shadow",
>   "the units pass").
>   Each option has its mechanism,
>   permanent effect,
>   cost and an example.
>   The ranking A > B > C is in delivered terms but A over B rests on an unmeasured premise (High 3),
>   presumes Question 3 C (High 4),
>   and leaves out the toolchain uninstall (Medium 1).
>   B over C is sound.
> - **Question 3.**
>   Alone in vocabulary except "sample 3" and "fingerprint head".
>   A over C leans on a sentence that the sweep and the caps were tried and left 3.2 TiB (Medium 4);
>   C over B is sound.
> - **Question 4.**
>   Needs Question 5 B.
>   The ranking is withdrawn and says what is unmeasured,
>   not what would order the options (Medium 9).
>   The owner's words settle A,
>   and the page says B departs.
> - **Question 5.**
>   Mostly alone (it explains `mtime-on-use` well);
>   "the copy" and "sample" are undefined.
>   B over A is in delivered terms,
>   with the 5.25 and 5.49 GiB honestly as floors;
>   the transition is the gap (Medium 5).
> - **Question 6.**
>   Alone (it defines a copy and a status-change time) and says it takes Question 5's file.
>   B over A is in delivered terms and the loss (a `chmod` reads young;
>   a snapshot is missed) is stated.
> - **Question 7.**
>   Not alone ("the page's samples").
>   The ranking is withdrawn with a reason;
>   what would order the options is not said (Medium 9);
>   the figures overlap other questions (Medium 8).
>   The departure from the owner's day is stated plainly twice (2926-2928,
>   3258-3262).
> - **Question 8.**
>   Alone;
>   B over A is in delivered terms;
>   B bundles two choices (Medium 10).
> - **Question 9.**
>   Not alone ("the record's arm 2").
>   A over B rests,
>   under a last-use reading,
>   on cost alone (a JSON read per unit and a two-directory lock,
>   for nearly the same removal):
>   the rule allows cost only as a tie-break,
>   and the page presents it as the reason.
>   Under a last-build reading it rests on an unmeasured claim (Low 9);
>   A's cost figure omits a condition (Medium 12).
> - **Question 10.**
>   Words such as "claim",
>   "second read" and "waiter" are not defined at first use.
>   Two options depart from the owner's words unsaid (Medium 6).
> - **Question 11.**
>   Not alone ("arm 3C",
>   "arm 5");
>   refers forward to Question 12;
>   the ranking is not ordered with no word on what would order (Medium 9).
> - **Question 12.**
>   Alone;
>   C over B over A is in delivered terms (what survives the journal;
>   what a person can read).
> - **Question 13.**
>   Alone in vocabulary (it explains the ledger and the shadow);
>   B's stated consequences do not follow from the code and the premise is unmeasured (Medium 7,
>   High 3).
> Rankings that are withdrawn or "not ordered":
>   Questions 4,
>   7 and 11.
> Each says plainly that it is withdrawn and why.
>   None says what would order the options (Medium 9).
> Each of the other ranked questions gives a reason for every adjacent pair,
>   in what the option delivers,
> and states effort as a cost,
>   not a reason,
>   wherever effort differs;
> I found no ranking reason that is only effort.

#### The owner's own words named a day

> Handled correctly and plainly:
> "so any other number departs from them,
> and every question that offers another number says so" (2926-2928);
> Question 7 says it twice,
> and ranks nothing.
> Question 7 gives what each age removes in samples 3 and 1 and says it removes nothing in sample 2.
> It does not recommend what the samples cannot carry.
> What it leaves out (all in Medium 8):
> the sample 2 "nothing" is a first-day fact (stated in the decision,
> 874-880,
> and not in the question);
> sample 3's bytes are bytes the tree rule also removes;
> and seven days is what the shipped sweep removes in these samples.
> The question also does not carry the decision's remark that the owner's second open item,
> "what 'not built for a day' reads" (Question 5),
> is itself open in the owner's words.

#### Whether the owner can decide from it

> Which questions are settled by the owner's standing words,
> which follow from an earlier answer,
> which can wait,
> and which must be answered.
> Settled by the owner's words,
> so they can be adopted and recorded as proposed with the veto open (the repository's rule for settled
> decisions determining one answer):
> - Question 1:
>   "a build unit whole (fingerprint and outputs together)" is option A.
> - Question 4:
>   "cargo's build folder" is option A;
>   B is the departure.
> - Question 7:
>   "a day";
>   any other number is the departure.
> - Question 10,
>   in part:
>   "under cargo's own lock" removes C and D;
>   A against B remains.
> - Question 3,
>   in part:
>   the owner asked for an age rule in the cleanup tool,
>   so "no rule" (C) is not the owner's request;
>   A (add) is the additive reading,
>   B (replace the sweep) is broader.
> Follow from an earlier answer:
> - Question 6 follows Question 5 (it floors Question 5's file).
> - Question 8 follows Question 7 (it is about the constant Question 7 sets).
> - Questions 9 and 11 each have a narrower option (A,
>   "no relation" and "leave it") that is the do-nothing-extra reading;
>   the broader B and C are proposals.
> - Question 12 A is today's behaviour.
> Can wait:
> - Question 13 (the page itself says the cost it addresses is measured nowhere),
>   and Question 12 (nothing in a first build depends on it),
>   Question 11 (an addition to the planner),
>   Question 9's B and C (unbuilt,
>   and the page says so),
>   Question 8 (additive,
>   and its dry-run form is the way to measure Question 7).
> Must be answered,
>   in order of what depends on it:
> - **Question 2,
>   before the cleanup service is switched on,
>   whether or not this proposal is built.**
>   The owner has already decided to switch the unit on once the fix is
>   installed (Medium 2).
>   That makes the retired arm live;
>   the pins that hold it back are seven worktrees (listed in `keep/probe-checkout-pins-output.txt`;
>   by their names several are older integration or review rounds),
>   so the arming can come with the next round's cleanup of worktrees.
>   Question 2 is the one question whose answer changes what the tool already does.
> - **Questions 5 and 6,
>   before deletion by age is enabled on the real folder.**
>   They decide what "not built for a day" reads,
>   and the first pass over the real folder at a day would,
>   on the page's own samples,
>   remove units a build used this morning (5.25 and 5.49 GiB at least) and the units of every copied tree.
> The fewest that unblock a build:
>   **Question 5 and Question 6,
>   and no other**,
> with Question 2 as a separate item that must be answered before the service is switched on.
> The discriminator I used:
>   a question blocks a build when the owner's words do not settle it,
> the page's own recommended answer changes behaviour that already ships,
>   and that change is costly to undo.
> Questions 5 B and 6 B meet all three:
> the reader's one time is also what the shipped sweep and caps judge against their grace (the page says so),
> and 5 B changes the configuration of every build the shadow starts.
> The owner's record names "what 'not built for a day' reads" as open.
> The owner's record names Questions 9 and 10 as open in the same sentence ("what happens to a unit another unit
> still links against",
>   "which lock is taken and what a build that meets it does"),
> but for those the page's recommended answer is what already ships (9 A:
>   no relation is read;
>   10 A:
> the shipped lock protocol;
>   likewise 11 A,
>   units only,
>   and 12 A,
>   today's journal line),
> so a first build proceeds on it and the broader answers are proposals.
> Question 8 B adds an option and Question 3 A adds a planner;
>   both are additive and undone by removing them.
> So a narrow first build is possible on the owner's words with the rest taken as proposed (a planner after the
> sweep and before the cap,
>   one day,
>   the shared folder,
>   the shipped lock protocol,
>   units only,
> the journal as it is),
> which is the repository's rule for readings that differ only in how far to go (do the narrower,
> propose the broader);
>   Questions 5 and 6 are the two that say what the reader reads.
> Question 2 does not block the build,
>   but the cleanup service's switch-on arms it.

#### What the page still does not say, and should

> - That the service is off and the owner's standing answer is to switch it on with all five cleanups once the fix
>   is in (Medium 2);
>   and what the five are.
> - That the toolchain step uninstalls the same nightly at the first run after the last pin leaves,
>   without the seven-day clock (Medium 1).
> - That the shipped sweep and caps,
>   on switch-on,
>   already remove at most what the page calls the seven-day row (Medium 8).
> - How deletion by age would be rolled out:
>   a first build that only reports (a dry run of the new planner over the real folder),
>   then a read of what it would remove,
>   then deletion.
>   The owner used that pattern for the cleanup service itself ("run the dry run again,
>   compare it with today's,
>   then enable").
>   Nothing in the page proposes it for the bar,
>   and what a one-day bar removes from the whole folder is unknown (the page's own "what was not measured").
> - That the bar's own removals count as activity for the tree pass (Low 11).
> - That the folder is account-wide while the pins are one repository's (Low 10).
> - That the counting scripts are not in the repository (Medium 13).

#### Its verdict

> **The thirteen questions are not ready to be put to the owner.**
> The structure is sound (an object,
> then a reading,
> then the number,
> then the carrying out,
> then the record),
> the cargo reading is right at every range I checked,
> and the arithmetic holds.
> Four things would make the owner decide on something false,
> missing or contradicting itself:
> the figure on the first screen that is a ceiling written as a floor (High 1),
> questions that use words they never define while saying they do not (High 2),
> a premise about live workspaces that the repository's own counts contradict (High 3),
> and answers that bind each other unsaid (High 4).
> The fewest changes that would make them ready,
> in the order I would do them: 1.
> On the first screen:
> change "at least 144 ... a floor" to "at most 144";
> add that the toolchain step uninstalls the same nightly at the first run after the last pin leaves;
> add that the service is off and the owner has decided to switch it on;
> drop "and the one rustup's default resolves to" (High 1,
> Medium 1,
> Medium 2,
> Low 1). 2.
> Define "sample 1/2/3",
> the record's arms,
> "the copy",
> "ledger" and "the shadow" at the head of the questions section or at first use,
> and remove the two forward references (High 2). 3.
> Replace "belong to checkouts that exist" with "the ledgers were not read;
> the 26 checkouts hold at most 1,014 tracked workspace roots against 12,078 ledger-only trees",
> or measure it by one bounded read of the ledgers,
> and reword Question 2's B example and A-over-B reason and Question 13's accordingly (High 3). 4.
> Add one line under each question saying which later answers it settles or moots,
> and fix Question 2's ranking sentence that presumes Question 3 C and Question 1's that presumes Question 5 B
> (High 4). 5.
> Fix Question 13 B's mechanism or replace it (Medium 7);
> say what Question 5 B's transition does to deletion (Medium 5);
> say that Question 10 C and D depart from "under cargo's own lock" (Medium 6);
> split Question 8 B (Medium 10).
> 6.
> Correct the six `lean_run_steps.rs` citations and the counts that did not move together (Medium 3,
> Low 3).
> Citations and arithmetic are otherwise clean;
> Medium 4,
> 8,
> 9,
> 11,
> 12 and 13 are one-sentence additions or corrections.

#### What it did not review, and why

> - **Every count that needs a look inside the build folder** (17,174 trees;
>   the split per toolchain;
>   479,
>   90,
>   40 profile-directory trees;
>   the ages):
>   not allowed by the brief (no walk,
>   no size).
>   I listed only the names of `toolchain/` and of its four children,
>   and counted shard directories (256,
>   107,
>   72,
>   2),
>   which are consistent with the page's counts and prove none of them.
> - **Samples 1,
>   2 and 3 and the figures from them** (30,031 units;
>   13,086;
>   155,304;
>   every GiB):
>   they rest on scans of the real folder in scratch that is gone or expiring;
>   I checked their arithmetic and their use,
>   not their values.
> - **The 1,857 units of the example tree**,
>   its birth and change times,
>   and the fixture of status-change times:
>   they need `stat` inside a tree or a fixture run.
> - **Whether `mtime-on-use` in a configuration file behaves as the book says on this cargo**,
>   and what a fresh build does to any file's status-change time:
>   no build was allowed.
> - **The service's journal**:
>   not read (it would settle Medium 4);
>   no unit was started.
> - **The rest of the tool beyond what the page cites**:
>   `lean_proc_scan.rs`,
>   `lean_removal/deletion_walk.rs`,
>   the Podman and records mechanisms were not read;
>   only the pass order and their names were.
> - **The README,
>   the plan and the other crates' sources**:
>   read only where a passage cited them or where I looked for an earlier statement of the retired arm
>   (`README.md:1448,1576,1673-1690`,
>   `doc/handover/cargo-shadow-lean-build-folders.md:492`,
>   `doc/planning/lean-build-dirs.md:846`).
> - **The revising round's `report.md`**:
>   not read.
> - **Quote checks and rendering of the page** (the repository's own tools for them):
>   not run (no `mise` task allowed).
> - **The remaining Mediums and Lows of the second read** beyond the sample listed under ask 2.

### What this revision did with each finding

Every one of the read's findings is held:
the claim it made was checked here against the file or the command it names,
and every one is answered in the page.
Four were answered by withdrawing a claim the page could not support (High 1's direction,
High 3's premise,
Medium 4's example and Medium 11's three sentences);
three by replacing an option that could not work as written (Medium 5's slip,
Medium 7's mechanism and Medium 10's bundle);
and the rest by adding what was missing where the figure or the question stands.
Two things this revision could not do:
measure the whole folder,
whose readings therefore stand as one-time readings with their scripts committed beside this page;
and read inside a tree,
so which workspaces the ledger-only trees name is still unknown,
and the page says that instead of asserting it.
Its verdict,
that the thirteen questions were not ready,
is the state this revision leaves them in the owner's hands.
