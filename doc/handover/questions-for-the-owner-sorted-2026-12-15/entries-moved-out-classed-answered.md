# Entries moved out of the owner's questions file on 2026-12-15, classed answered

Each entry below stood in `doc/handover/questions-for-the-owner.md` at commit `d49a2ab2e6`.
A Pi run on the project's writer gave it its class,
and the file named under its heading gives the reason and the evidence.
The text in each block is the entry as it stood,
whole and unchanged.

Unapproved and non-final.
The coordinating session read a sample of each class and did not check every entry,
and the owner has reviewed none of it.
This file holds 26 entries.

## On the split's own path, not asked: whether twelve oversized files may be split (lines 150 to 202)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
## On the split's own path, not asked: whether twelve oversized files may be split before the move (recorded 2026-12-08T10:54:03-05:00)

Not asked,
because the owner's own answer covers it;
written here because it is the one part of the split where no round runs.

What was measured.
Round 2 of the split reads 19 files over the code-line budget on `main`.
Twelve of them stand in `invocation/` and `health/`,
folders that hold child folders,
where every file directly in the folder is a `group-file` finding that only a line of the allow list tolerates.
A split into a new sibling there adds a line:
nineteen lines for the twelve files,
beside 62 such lines today.
The move of every folder deletes those lines again,
because a file that moves into a child folder stops being such a finding.

What decides it today.
The owner's answer of 2026-11-26:
"Keep 300,
split everything",
with "a file whose split would add an allow-list line waits for the loop break that frees it".
The owner's rule of 2026-11-25:
the list "may only shrink".
So the twelve wait for the move,
and no round of round 2 can start before it.

The options,
as the round that read this wrote them,
with how each works and what each costs:
`package/git-policy/cli/doc/why-no-file-of-split-round-2-can-be-split-before-the-move-and-the-measured-seams-of-twelve-2026-12-08.md`,
section `The question that is owed, with its options, how each works, and what each costs`.

- A:
  wait for the move (the state today).
- B:
  the owner grants the exception,
  and each split adds one `group-file` line for each sibling it makes,
  which the move deletes.
  The twelve briefs can be written from that page at once,
  one branch a file.
- C:
  split into a sibling that already stands
  (that round's suggestion,
  not a record of the project).
- D:
  split a file into a child folder of its own group folder.

That round ranks B first,
for clearing the budget soonest.
The session keeps A,
because it is the owner's answer.
~~~~~~

## The owner's answers of 2026-11-15 on the libraries govern the split (lines 249 to 252)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The owner's answers of 2026-11-15 on the libraries govern the split,
  and the four libraries are lifted in the order that section gives
  (section "Which libraries are lifted";
  which libraries are lifted is the owner's own answer of 2026-11-07).
~~~~~~

## Until its lift a library's folders stand under one folder named for it (lines 253 to 255)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Until its lift a library's folders stand under one folder named for it,
  and one round after the last lift registers the four for release together.
  The first release that would put a new crate name on crates.io stays the owner's decision.
~~~~~~

## Outside the split (lines 277 to 281)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Outside the split:
  the driver's command for a run's time to first answer prints no fixed count of left-out names;
  an unreadable base lockfile in `cargo-shadow` warns and runs the command with `--locked`,
  as the rule for an operational failure says;
  no README of a shadow tool states what a sibling prints.
~~~~~~

## The owner asked why the work was slow and whether effort was scaled. (lines 2729 to 2741)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The owner asked why the work was slow and whether effort was scaled.
  It was not,
  for runs and reads.
  Measured over 21 rounds merged that night:
  half took more than 2.6 hours,
  and ten took three or more runs.
  Of their 27 extra runs,
  17 were started because a base had moved.
  The owner asked for the rule in `AGENTS.md`,
  general and in at most three rules.
  Rules `BG1`,
  `BG2` and `BG3` are in it since `aa3757e7cc`,
  with the reasons in `doc/philosophy/agents.md`.
~~~~~~

## XFS takes the limits measured on ZFS (lines 3781 to 3795)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
- **XFS takes the limits measured on ZFS**.
  The round asked whether that is meant.
  It is,
  by your answer in the decision record on the clone rung
  (`doc/decision/cli-git-clone-rung-partial-clone-of-a-dirty-source.md`):
  "Clone as main does on btrfs;
  keep the rule on ZFS and on filesystems nobody measured."
  What was missing is the measurement,
  so issue 6837 has a round measure the clone against Git's own checkout on XFS,
  changing no limit.

To veto,
write under this heading what you want,
or say so in the session.
~~~~~~

## A process of a holder's namespace that cannot be read (issue 6821) (lines 3829 to 3844)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
- **A process of a holder's namespace that cannot be read** (issue 6821).
  The reader asked for a question here and recommended stopping the removal.
  The session took the other way instead,
  because it changes nothing that is ended or destroyed compared with today and matches your answer of the same day:
  the removal goes on,
  that process is left alone,
  and the report names it with the file the kernel refused.
  If it was the one keeping the clone,
  the last destroy fails after the snapshots are gone,
  as it would today,
  and now a line says which process to look at.
  The other way is that the removal stops before it touches anything.

To veto any of the four,
write under this heading what you want,
or say so in the session.
~~~~~~

## Settled by the session at 2026-12-02T04:53:10-05:00, veto open: the writer keeps its members while two of them are held, and ended rounds are started again (What changed by 2026-12-01T12:41:17-05:00, lines 3873 to 3917)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
### What changed by 2026-12-01T12:41:17-05:00

The pick was too loose once more rounds ran,
and the session tightened it without adding a provider.
Between 11:00 and 12:00 on 2026-12-01,
17 runs ended because the pool was full,
and 11 of them in the quarter of an hour before 12:05:
the loop put every ended round straight back,
into a pool where one provider answered.
Since 12:05:43 the loop starts ended rounds again only as fast as the pool stops ending them,
and since 12:28:30 a round that is ready is no longer started by hand:
a unit starts held rounds one at a time,
and only after a quarter of an hour in which the pool ended no run.
With that,
the count of runs the pool ended in a quarter of an hour fell from 11 to 10,
3,
2 and then none.
Two rounds started at 12:28:30 brought the count running to 35,
and two runs ended on a full pool within the ten minutes after.
At both of those ends three of the four providers were held,
two for longer than a day and the third for longer than an hour,
so one provider carried every round,
and it takes 22 requests at a time.
About 33 rounds is what it carried without ending a run.
Standard Neuralwatt stays closed for writers.
What this gives up:
7 batches of rounds are briefed and held at this time,
and they start only as running rounds end.
Among them are the two rounds on the removals that keep `cargo-shadow`'s cleanup timer off (issues 6842 and 6844).
How long that takes cannot be told from what was measured.
The same veto stands:
a provider and model named here,
with its place in the order,
is added by the session.

Answered by the owner on 2026-12-01:
carry on with one provider.
The answer is in the decision record of 2026-11-29,
in its section on writer rounds carrying on with the one provider that answers.


To veto,
write under this heading which provider and model to add and where in the order,
or say so in the session.
~~~~~~

## The old NVMe's two small boot partitions were neither copied nor erased (lines 4175 to 4176)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
- The old NVMe's two small boot partitions were neither copied nor erased,
  on the reading that "no need to even preserve old boot parts" strikes the copy and orders no erasure.
~~~~~~

## `nfs-utils` was removed alone (lines 4177 to 4180)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
- `nfs-utils` was removed alone:
  its three dependencies that nothing else requires (`rpcbind`,
  `nfsidmap`,
  `gssproxy`) stay installed.
~~~~~~

## A round rebuilt the local `mvm` image cache and started a local guest, by accident (lines 4221 to 4263)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
### A round rebuilt the local `mvm` image cache and started a local guest, by accident

Added 2026-11-28T23:26:28-05:00.
This is a report of what a round did to this machine,
and a question only if the owner wants one.

While showing its new tests red against `main`'s code,
the round on `mvm`'s default backend ran the MCP suite with a stand-in for one backend only.
On `main`'s code a call that names no backend takes `libvirt`,
so between 22:51 and 23:02 on 2026-11-28,
by the round's own report,
the suite ran a real `update` in the real home.
It deleted and downloaded again every registered image under `~/.local/share/mvm/images`:
the Alpine,
Fedora and Ubuntu cloud images and their templates,
`winfsp.msi`,
the Windows Server evaluation ISO and the `virtio-win` ISO.
It then defined and started a local guest named `template-setup` to build the Windows template,
and the run's time bound ended it there.
The round destroyed that guest by name,
and changed its suite so that every backend is a stand-in;
that change is on its unmerged branch.
This broke the rule that no round makes a local guest.

Read by this session at 2026-11-28T23:24:33-05:00,
changing nothing:
`mvm --backend libvirt list` answers that no guest exists;
no emulator runs;
the images folder holds 11,790 MiB,
its three templates dated 22:52 to 22:56 of that evening;
`rawhide.qcow2` and `cachyos-7.3.5-1-zfs-2.4.4.qcow2` keep their older dates and were not touched;
and no Windows template file stands there.
Whether one stood there before is not known to this session.
Nothing was deleted or rebuilt in answer:
the cache is the owner's,
and guest work runs on OVHcloud.

For the owner to say,
if anything:
whether the Windows template is built again
(the standing word is to ignore Windows until told otherwise),
and whether the downloaded files stay.
~~~~~~

## Open: where the wrapper package's TypeScript unit tests and lint run (issue 6584, lines 5346 to 5423)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
## Open: where the wrapper package's TypeScript unit tests and lint run (issue 6584, recorded 2026-11-27T08:32:56-05:00)

On 2026-11-27 the wrapper package's TypeScript side was found red on `main` with nothing running it:
`test:unit` failed two files and `lint:oxlint` reported 850 errors.
The unit tests are fixed (issues 6579 and 6580);
the lint has four rounds (issue 6581).
The release gate runs the Rust suite and Clippy,
and what the gate runs is recorded as the owner's.
The proposal is `doc/planning/git-policy-cli-where-the-typescript-unit-tests-and-lint-run.md`.

What the three checks cost,
measured once on this host:
`lint:types` 2.8 s and 0.45 GB,
`lint:oxlint` 12.8 s and 1.0 GB,
`test:unit` 22.2 s and 4.5 GB,
37.8 s one after another.

- A:
  inside the release gate,
  as a third check beside the suite and Clippy,
  run on the host inside the gate's unit.
  It runs whenever a batch's gate runs,
  and a refusal names it.
  A TypeScript failure then turns a batch's gate red.
- C:
  at the coordinator's tip check after a batch of merges,
  through the package's `native:ts-checks`.
  It answers before the gate starts;
  it is a routine,
  and a routine that lapses does so silently,
  which is what happened.
- B:
  a unit beside the gate,
  started with it.
  A second verdict to read,
  with nothing tying the two together.
- E:
  a CI workflow of its own,
  filtered by path.
  It reports without anyone deciding to run it,
  on a surface that was not read:
  `forbidden-strings` failed on `main` on each of the last three pushes.
- D:
  the advisory CI workflow's fast subset,
  whose budget of eight runs a day misses most merges.
- F:
  in every round that changes the package,
  before its branch merges.
  It cannot see a break two branches make together.
- G:
  required checks on pull requests,
  as comparable repositories do,
  which the recorded merge bar rules out.

Ranking,
the round's:
A > C > B > E > D > F > G,
by how soon and how surely a red check is seen by someone who was not watching.
A beats C because the gate is what a release waits for,
so its step cannot lapse unnoticed.
C beats B because it adds one command to a step that happens anyway and answers first.
B beats E because its answer is read where the batch's green is declared.
E beats D because it runs on every matching push.
D beats F because it needs no brief to be obeyed.
F beats G because G cannot run without pull requests.

The proposal's other questions:
whether a red check may hold a merge;
whether the placement lands before or after issue 6581 is fixed,
since a gate that runs the lint while it is red refuses every batch;
what memory bound the step gets;
and whether `native:ts-checks` should run `lint:oxlint` by default.

Until an answer,
the coordinator runs C by hand:
`test:unit`,
`lint:types` and `lint:oxlint` on `main` with each batch check.
~~~~~~

## `Plant one reload (Recommended)`: the reload proof's control arm (lines 5558 to 5575)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
What proves the reload remedy,
now that no release this host holds comes from before it,
is its own proposal:
`doc/planning/git-wrapper-reload-proofs-control-arm-without-a-pre-remedy-release.md`
(issue 6587's second round).
The reload proof's control arm must end a desktop stand-in by a manager-wide reload,
and every release since the remedy of 2026-11-12 asks for none.
Its options:
A keeps two pre-remedy releases for the arm,
B has a stand-in ask the manager for the reload,
C retires the arm and plants one reload in the arm that remains,
which must then survive the steps;
D,
separable,
writes an earlier release's unit text into the machine,
since no arm meets one today.
Its ranking is C > A > B,
and D > A for the earlier text.
~~~~~~

## What the five seconds of the start retry rest on (lines 5628 to 5655 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### What the five seconds of the start retry rest on

`START_RETRY_BUDGET` is five seconds in `mpm-shadow` and in the wrapper's `push/start_retry.rs`:
how long a start the system refused for want of a process is repeated.
It came with the design `doc/planning/cli-git-spawn-and-sync-reduction.md`,
"Process-start retry (slice R)",
which gives no measurement,
and no decision record names it (issue 6597).
The repository's rule asks a shipped bound to cite a measurement or a decision.
How long such a refusal lasts here cannot be measured on purpose,
since making that load is banned.

- C:
  both,
  in this order:
  record five seconds as decided now,
  and size it again from the first refusal met in ordinary work.
- A:
  record five seconds as decided,
  and leave it.
- B:
  leave it uncited until a refusal is met and measured.

Ranking:
C > A > B.
C beats A because it keeps the value answerable to a measurement when one exists.
A beats B because B leaves a shipped bound resting on nothing for an unknown time.
~~~~~~

## What clears a scope unit a killed `cargo-shadow` leaves (lines 5696 to 5711 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### What clears a scope unit a killed `cargo-shadow` leaves

A shadow killed while its launcher has not become a member of the scope leaves the unit loaded and empty,
and nothing in the package sweeps it (issue 6578,
whose two rounds fixed every path a living shadow controls).
`doc/planning/cargo-shadow-a-scope-unit-a-killed-shadow-leaves.md` gives five options,
ranked D > A > E > C > B:
D has a recovery stop the unit its own journal recorded,
A sweeps when a run starts,
E sweeps in the lean service,
which this host has disabled,
C leaves it and documents it,
and B,
a unit property that makes the manager collect an empty scope,
does not exist.
~~~~~~

## What the `cargo-shadow` and...: `cargo-shadow`'s `0.1.5-alpha.13` pass read in systemd's source... (lines 5941 to 5964 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- `cargo-shadow`'s `0.1.5-alpha.13` pass read in systemd's source three cases
  in which the manager never ends a scope that emptied.
  That is a second road to the leftover unit the section
  "What clears a scope unit a killed `cargo-shadow` leaves" puts to the owner:
  option D there,
  a recovery that stops the unit its journal recorded,
  may not reach a run that ended normally.
  A round showed the state in a guest and added it to the proposal
  (merged as `17a5efdf9a`,
  recorded 2026-11-27T12:25:24-05:00):
  with the account's inotify watches used up,
  the released `0.1.5-alpha.13` left its four scopes loaded and empty and exited 0;
  a re-execution of the manager collects such units and,
  in one of two timed attempts,
  lost two of forty.
  Option D cannot reach a run that finished,
  the two sweeps can,
  and the round keeps the ranking D > A > E > C > B with its first pair closer than before.
  It adds one question:
  whether a run's own last step should ask the manager about the unit it just started,
  which reaches this road before the run ends
  and brings back the question per scoped run that alpha.13 removed.
  The choice stays the owner's and stays open.
~~~~~~

## The wrapper reads root's scan file for its report first, then refuses a destroy without it (taken... (lines 6665 to 6683 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### The wrapper reads root's scan file for its report first, then refuses a destroy without it (taken 2026-12-07T11:23:43-05:00, veto open)

Once the root handler writes the scan file beside its receipt (the round queued at 504),
nothing in the wrapper reads it yet.
A read-only round of 2026-12-07 ranked four ways and put the report alone above the report and the refusal together,
because the second costs another round;
the session counts that as a cost and not a reason,
and took both,
in this order:

- the removal's report and `doctor` name the holders root's scan found,
  and say when the file is absent or stale;
- then a destroy refuses where the scan file is missing,
  as the design's V2 states.

Not taken:
the refusal alone (a stop that cannot name what the scan found);
neither (a published file nobody reads).
~~~~~~

## Should `add-explicit` judge a pathspec by its spelling or by what it selects? (lines 7298 to 7335 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### Should `add-explicit` judge a pathspec by its spelling or by what it selects?

The session picked the audit's recommendation,
extending the fixed list,
because it starts no process and is non-destructive.
A fix agent is queued for it.
Write "ask Git" here to change that.

The policy exists so `git add` names the paths it stages
(`package/git-policy/cli/src/native/command/rule_add_explicit.rs:1-20`).
It reads the arguments alone and compares each positional pathspec with four byte strings,
`.`,
`./`,
`*` and `:/`
(`package/git-policy/cli/src/native/command/command_add.rs:113`).
Five spellings that Git resolves to the whole tree pass that list and staged every file in a reproduction:
`:/*`,
`:/**`,
`:(top)`,
`**` and `:(glob)**`
(`doc/planning/cli-git-policy-and-candidate-route-findings-on-main.md`,
finding 2).
`:(top)` is the one a person writes expecting a scope rather than a sweep.
A sixth,
`:(top)/*`,
fails inside Git 2.56.0 (`fatal: oops in prep_exclude`) and is reported as `content-unavailable`,
which is Git's own failure and not this choice.

Recommended:
extend the list with those five and name them in the rejection text,
because the decision stays argument-only and starts no process before Git does,
and the accidents this policy is about are the common spellings.
The alternative asks Git what the pathspec selects,
which catches every form including ones added to Git later,
at the cost of one Git start per `git add`
and a decision that no longer follows from the arguments.
~~~~~~

## `rust/avoidable-closure` runs on no host run on this machine (lines 8956 to 8962)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- `rust/avoidable-closure` runs on no host run on this machine,
  because its Dylint driver is absent and the linter downloads none.
  Who puts the driver on a machine,
  and whether a skipped rule fails a check,
  is undecided:
  issue 6643,
  whose round writes the proposal and builds nothing.
~~~~~~

## The proposal of issue 6642's round (lines 9057 to 9066)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The proposal of issue 6642's round,
  `doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`,
  asks three things:
  whether a break at no semantic boundary becomes a finding at all;
  whether its removal fix ships in the same release;
  and whether the bound a join uses is the rule's own or the repository's 120 characters.
  It ranks first the reporting of only those breaks a removal fix can join.
  The round itself chose that a fragment is one or two words,
  that a join happens only where this pass's own break cut it,
  and that no line the author wrote is rewritten.
~~~~~~

## The `mpm-shadow` round on the Rust row asks whether `list` gets a deadline for its `rustup` questions (lines 9110 to 9119)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The `mpm-shadow` round on the Rust row asks whether `list` gets a deadline for its `rustup` questions.
  None ships.
  It ranks none first,
  because it cannot report a part unreadable that is fine;
  then a bound of 60 s,
  which only a hang would reach and which needs the owner's decision under the rule on shipped limits;
  and last a multiple of the measured cost,
  which this machine's own slow runs would trip.
  It added `Context::the_toolchains_bin_dir` and `Context::find_bin_of_in` and a sixth parameter to `layout::bin_search_dirs`,
  and one of its commit subjects is wrong and has a corrective commit comment.
~~~~~~

## Veto open: what the cheapest size that fits comes to (lines 9431 to 9465)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
## Veto open: what the cheapest size that fits comes to (recorded 2026-11-28T07:45:46-05:00)

The owner decided on 2026-11-28 that among sizes that fit the cheapest is taken,
and merge `b7f9f7ed2c` builds it.
What that decision was not shown,
from the build's report and the proposal's second gate read:

- for small asks the cheapest size is a `d2` one,
  which OVHcloud's own table calls Discovery:
  shared resources,
  for testing and proof of concept.
  The billed run asked for two cores and 4 GiB and got `d2-4` at 0.033 CAD an hour;
  `c3-4`,
  with the same numbers and cores of its own,
  is 0.0732;
- the hourly figures the proposal lists leave out two billed lines the price page shows:
  a public IPv4 address at 0.00432 CAD an hour,
  and local storage on the `b3`,
  `c3` and `r3` sizes at 0.011665 CAD an hour for each 50 GB.
  Whether the build's price read counts them is not checked;
- `--memory` is compared with the catalogue's own memory number with no unit change,
  so `--memory 4` is met by a size listed with 4.
  A billed run has since read it:
  the guest of such a size counts 3,906,272 kB,
  about 3.73 GiB,
  7.4 percent under the number asked for and printed (merge `95f65ed945`);
- the build leaves the storage family `i1` out,
  where the proposal's allow-list kept it;
- a clone that is given either number refuses,
  where it used to ignore nothing because the numbers did not exist.

Guest rounds meanwhile name a size outright,
`b3-16`,
which is the session's pick.
~~~~~~

## The slot's cleanliness read, the index Git writes there, and arm 6c (lines 13062 to 13137)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### The slot's cleanliness read, the index Git writes there, and arm 6c

Round:
`zfs-slot-cleanliness-reads-the-index-git-writes-at-the-slot`.
Branch:
`fix/git-policy-cli-zfs-slot-cleanliness-reads-the-index-git-writes-at-the-slot`.
Merge into `main`:
`949bc9d7c9`.

Its finding is issue 6674,
which is closed as completed.

What it chose that its brief did not decide:

- What "the wrapper's own add" can be shown as.
  Cost of taking it:
  another defence of a fixture
  that would then depend on the add's preflight,
  the store and the handler,
  with a second defect inside the arm as the likely outcome;
  cost of what I did:
  the arm shows the add's own step and not an add command's exit status,
  which the report says plainly.
- Fixing arm 6c instead of the release.
  The issue's "Wanted" line assumed the release was wrong;
  the measurement says it is not.
  The way not taken:
  let an index ahead of `HEAD` pass the removal's proof.
  Cost:
  the wrapper would delete a worktree Git refuses to delete,
  and the shared proof every copy path uses would lose a refusal.
- Naming the path in a staged deletion's refusal (a shared function,
  two other callers).
  Way not taken:
  leave the count sentence and weaken the new control.
  Cost of that:
  a person reads a count where a file name belongs.
- The exchange in the shared attach rather than in each of eleven arms.
  Way not taken:
  eleven copies of four lines.
  Cost of what I did:
  a file the other three rounds also run;
  measured as neutral by building the pre-fix fixture and comparing.
- Running the other eight arms once.
  Way not taken:
  run only 6a and 6b as asked.
  Cost of what I did:
  about two minutes of machine time,
  and one more build to have a measured "before".

What it asks the owner:

- The issue's premise is wrong and its "Wanted" line still says the release is.
  The issue text is not mine to edit:
  someone should correct it,
  or close it with `344a5dd399` as the answer.
- The cleanliness gradation is still the building round's reading with the owner's veto open.
  It is now also measured against Git's own removal,
  and the two agree on the four changes the arms use;
  a submodule,
  an unmerged index and a skip-worktree entry are refused by the crate where
  Git's `status` refuses a populated submodule and a conflict outright,
  which nobody has measured.

What it leaves for a later round or the coordinating session:

- The issue text is not mine to edit:
  someone should correct it,
  or close it with `344a5dd399` as the answer.

- Note:
  issue 6674 is closed as completed in the tracker,
  and its text still says the release is wrong.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The cleanliness refusal names the kind that stopped the proof (lines 13543 to 13643)

Class and reason:
`lines-13139-to-14739.md`.

~~~~~~md
### The cleanliness refusal names the kind that stopped the proof

Round:
`git-policy-cli-the-cleanliness-refusal-names-the-kind-that-stopped-the-proof`.
Branch:
`fix/git-policy-cli-git-policy-cli-the-cleanliness-refusal-names-the-kind-that-stopped-the-proof`.
Merge into `main`:
`d79b498537`.

What it chose that its brief did not decide:

- Split the kind or read the words.
  The sentence needs the flag's name,
  and the alternative was to keep `NotPlain` and match on the reason text.
  Way not taken:
  one `NotPlain` kind and a prefix match on its words.
  Cost:
  the enum's own doc forbids deciding by the reason,
  and a renamed reason would silently print the wrong sentence.
  Way taken:
  five kinds;
  cost:
  a wider enum,
  and the slow route's one arm now names six kinds instead of one.
- Carry the kind through the content walk,
  or not.
  Way not taken:
  leave `StatVerdict::Differs` and `tree_differs_from_index_by_content` on words alone
  and accept that an assume-unchanged entry is called a modified file.
  Cost:
  the issue's own second headline shape stays mislabelled.
  Way taken:
  the refusal travels;
  cost:
  three more files touched and a wider return type.
- Name an intent-to-add entry before the staged-addition reading.
  Way not taken:
  leave the order.
  Cost:
  a person is told to unstage a file whose content no commit has.
  Way taken:
  the flag is read first;
  cost:
  a worktree holding both a staged addition and an intent-to-add entry reports the second before the first.
- Keep Git's own words for a modified tracked file.
  Way not taken:
  give the modified file its own phrase like every other kind.
  Cost:
  the sentence would stop echoing stock Git for the one shape where stock Git's words are exactly right,
  and the modified-file guest arm would change too.
  Way taken:
  it keeps "modified or untracked files";
  cost:
  one kind of thirteen does not name itself as narrowly as the others.
- Where the sentence and its controls live.
  Way not taken:
  extend `a_bound_slots_removal_sentences.rs`,
  which would cross the 300-line rule,
  or hang the controls on `the_slots_cleanliness_tests.rs`,
  which would mix the reading's subject with the sentence's.
  Way taken:
  a new file beside it;
  cost:
  two entries in `mod.rs` and in the folder's own list.
- Fix `each_arm_says_what_it_promises` here.
  Way not taken,
  per section 8:
  its owner is measured by another round at this moment.
  Cost:
  `main`'s `worktree_copying::` module stays one test red until that round lands.

What it asks the owner:

- The nine shapes in section 2,
  where the proof is stricter than Git.

Note:
this question already stands in this file,
in the section "Open:
five questions the reads and rounds of the late evening of 2026-11-28 raised",
under "Nine shapes Git removes without a force and the wrapper's cleanliness proof refuses".

What it leaves for a later round or the coordinating session:

- The guest arms.
  This round has no guest and no rented machine,
  so `binary_zfs_removal_force_guest_*` was compiled (`cargo check --all-targets`) and not run;
  its two updated assertions are for the arms' run on the merged tree.
- It is one string in a control this round does not own,
  and another round is running that very control now,
  so it was left alone.
- Twelve `rust/folder-uses-links` errors that are not this round's:
  `invocation/management.rs`,
  `invocation/management_arguments.rs`,
  `invocation/wrapped_command.rs` and eight in `worktree_clone_cancel_and_settle_commands/`.
  They reproduce on the base commit's own source tree,
  which was extracted from `422e461d59` and linted with the same binary and config,
  so they are pre-existing on `main` and name no file this round wrote.

Kept files a file in this repository cites by path:
none.
~~~~~~

## A stage whose worktree add is provably dead is reaped, and one that cannot be judged is named (lines 14288 to 14368)

Class and reason:
`lines-13139-to-14739.md`.

~~~~~~md
### A stage whose worktree add is provably dead is reaped, and one that cannot be judged is named

Answered in part on 2026-11-29 (noted 2026-11-29T06:54:52-05:00):
the owner chose "Let them go (Recommended)" for the fourteen folders that stood,
recorded in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The fourteen leftover stage folders go with the wrapper's next install".
The rule for a later folder is still open and comes with the revised owed-copy proposal.

Round:
`git-policy-cli-a-stage-whose-worktree-add-is-provably-dead-is-reaped-and-one-that-cannot-be-judged-is-named`.
Branch:
`fix/git-policy-cli-git-policy-cli-a-stage-whose-worktree-add-is-provably-dead-is-reaped-and-one-that-cannot-be-judged-is-named`.
Merge into `main`:
`0f31ac0d9f`.

What it chose that its brief did not decide:

- Where the boot's spelling lives.
  The identity the lock marker uses is spelled in `landing/service_index_identity.rs`,
  a folder `src/native/worktree_copying` may not use
  (`layout-allow-list/folder-rule.txt`,
  and the linter refused it).
  Taken:
  a `.maker` file that spells `birth#boot#scope` beside the claim,
  with the boot read once,
  bounded,
  from `/proc/sys/kernel/random/boot_id` in the same file,
  and the rule it follows named in the doc.
  Costs:
  one duplicate of a boot read and of the `#` separator,
  which a release that widens one must widen in both.
  Not taken:
  move the maker record and its judgement into `src/native/process`
  (which `worktree_copying` may use) and call `holder_state_in` from there;
  that is the cleaner home and the one I would propose next,
  at the cost of a module whose subject is a stage living in a folder about processes.
  Also not taken:
  a fourth field on `CopyOwner`'s token,
  which the installed release reads as a dead owner and would use to remove a live add's snapshot stage.
- The machine part.
  Not written:
  a stage belongs to one machine's filesystem.
  Cost:
  a record of another machine would be read as "another boot",
  which removes;
  that state cannot arise here.
- A person's entry in a plain-copy stage.
  The maker proof removes the folder whole,
  and the `.made` accounting is what protects a person's entry for the snapshot route only.
  Taken:
  the brief's rule,
  with the README saying it and telling a person to copy out what they want.
  Not taken:
  keep any stage holding an entry nothing accounts for,
  which is what `worktree_removal`/`worktree_copy_owed_copy` guards did and would have kept all fourteen.
  Cost of the way taken:
  an entry written into such a stage after its maker died goes with it.

What it asks the owner:
nothing the report names.

What it leaves for a later round or the coordinating session:

- No merge of `origin/main` before ending,
  and no fetch.
  The round's context ran out;
  the tree is the one every run above was made on,
  at `ac4ac6433d`,
  pushed.
  The coordinating session should merge and,
  if `main` moved,
  re-run the three modules and `source_guard`.
- `worktree_removal_said_before_it_runs::tests::each_arm_says_what_it_promises` fails on `main` and is
  not this round's:
  `2154b865e2` (2026-11-28T18:51:37-05:00) replaced the sentence the control still expects,
  and this round touched neither file.
- `monochromatic-lint` reports `rust/folder-uses-links` errors in `invocation/` and
  `worktree_clone_cancel_and_settle_commands/` that this round did not write and did not fix;

Kept files a file in this repository cites by path:
none.
~~~~~~

## No guest task names a backend: the run's own word decides (issue 6700, second round), lines 15279 to 15378

Class and reason:
`lines-14740-to-16512.md`.

~~~~~~md
### No guest task names a backend: the run's own word decides (issue 6700, second round)

Round:
`guest-tasks-name-no-backend-so-the-runs-own-word-decides-and-omission-is-refused`.
It ended at 2026-11-28T22:20:58-05:00.
Branch:
`fix/git-policy-cli-guest-tasks-name-no-backend-so-the-runs-own-word-decides-and-omission-is-refused`.
Merge into `main`:
`a4cffe6940`.

#### What I chose that the brief did not decide

1. **Five drivers resolve the backend before their step table.**
   `zfs-step-21-guest.ts`,
   `cancel-and-settle-commands-guest.ts`,
   `removal-lineage-proof-guest.ts`,
   `lost-event-triggers-guest.ts` and `propagation-step-guest.ts` refused only inside a step,
   so a run that named no backend and a step word no driver has was told `unknown step` instead of
   how to name a machine.
   The brief's item 3 expects the refusal's sentence from every task,
   and a run that names nothing should hear about that first.
   Way not taken:
   leave the five and record `unknown step` in two rows of the table.
   Cost of taking that:
   the decision holds only once a step the driver knows is named,
   and a misspelled step hides the missing backend.
   *Cost of what I did:*
   five small edits and 17 driver starts in the unit suite (about 1.5 s).
2. **A behavioural control,
   not only a text reading.**
   The brief asked for a control over the tasks' commands;
   the driver-entry control starts each of the 17 drivers with no backend named.
   Way not taken:
   text only.
   Cost:
   the suite pays 17 short `node` starts;
   without it,
   nothing would notice a new driver that resolves lazily.
3. **A fifth way of starting a task (column E).**
   `unknown step 'no-such-step'` reads the same whichever backend won,
   so column D alone proves only that the run was not refused.
   Column E (`--backend not-a-backend` beside an exported `libvirt`) produces `unknown backend 'not-a-backend'`,
   which only the command line's word can produce.
   Way not taken:
   claim precedence from D alone.
   Cost:
   five more runs per package,
   and an exported `libvirt` in the table.
4. **Which word an example names.**
   I read "a passage about the local backend" as a passage whose subject is the local guest,
   and named `libvirt` there only:
   the `zfs-step-22-measurements-guest.ts` example,
   the two dated records of local guests,
   and the passage that shows the command line beating an exported `libvirt`.
   Every other example names `ovh`.
   Way not taken:
   name `ovh` everywhere.
   Cost:
   the step-22 example would name a backend that driver refuses.
5. **The historical records keep their commands** and gain the word the run
   drove plus a line saying the task named `libvirt` for it then and names none
   since,
   rather than being rewritten silently.
   Way not taken:
   replace the commands.
   Cost:
   two sentences a reader may find wordy.
6. **`e2e/` is read whole,
   not one file.**
   The literal control reads every `.ts` file of `git-policy/cli/e2e/` (152 files,
   1.0 MB) instead of the one file the earlier report named,
   so a new call site is a finding the day it lands.
7. **The answer to `mise`'s scope of the local guest.**
   The two dated records and the `zfs-step-22` example now name a local guest,
   which no round may start
   since 2026-11-28.
   They are records of runs made before that,
   and the examples are the ones that would refuse on `ovh`;
   I left them with the word they drove rather than pretend they were cloud runs.
   Way not taken:
   delete them.
   Cost:
   an example a reader must not run today,
   which its note says.

#### Open, for the coordinating session

- `doc/handover/questions-for-the-owner.md:6592` still shows
  `mise run //package/git-policy/cli:e2e:removal-force -- build --name <guest> --log-dir <dir> --fresh`
  without a backend;
  a handover is not mine to edit,
  and that example would now be refused.
- `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`
  names this defect as issue 6700;
  the issue is not closed by this branch (no `Closes` line,
  as the brief asks).
- The earlier round's report is not in the tree;
  its two consequences (a local guest by omission,
  and the shadowed variable) are answered by `56b5a11333` and by the documents above.
~~~~~~
