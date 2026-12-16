# Picks of the questions file from line 2701 to line 13083, checked against their records

Unapproved and non-final:
the owner declares completion.

One round read and checked nine headings of `doc/handover/questions-for-the-owner.md` on 2026-11-30,
wrote the two briefs beside this file,
and adopted nothing.

## What this file is

Nine headings of `doc/handover/questions-for-the-owner.md`,
the file as this branch holds it
(`wc --lines` reads 14625 at commit `86db907e4b`),
each one that the first sorting of 2026-11-30 put under "Kind 4 picks:
the pick that follows,
and from what".
That sorting was an agent on Claude Sonnet,
its own file lies in scratch that expires,
and it labels itself unapproved and not final.

For each heading this file says whether its pick follows from what is recorded,
quotes the sentence that decides with its path and line,
and says whether `main` already holds it.
Where a pick does not follow,
the question for the owner is written out here.
Where it follows and leaves work in the five packages rounds work,
a brief stands beside this file.
Those five are the Git wrapper (`package/git-policy/cli`),
the Pi driver (`package/pi-shared/subagent-driver` and the Pi plugins),
`mpm-shadow`,
`cargo-shadow` and `mvm`,
by `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Two answers of 2026-11-30 at about 06:00:
which packages rounds work,
and the bar for the cleanup timer",
section "Which packages rounds work:
\"Named packages only\"".

The first sorting's own line for each heading is quoted under it,
because that line is what this round checked.

Nothing here is a decision record.
A pick stated as following is for the coordinating session to adopt and record with the veto open,
as the first sorting says of its kind 4.

## Line 2701: What each shadow package's copies test compares

The first sorting's line:
"Line 2701 (what each shadow's copies test compares):
as now (A)."

### Verdict: follows

`main` already holds it,
and no work is left.

The sentence that decides is in the file the test itself is a copy of,
`package/mpm-shadow/cli/tests/shadow_identity_copies.rs:14`:
"a copy that changes alone fails the suite of the crate it was changed in,".
The file states that promise in its own header,
and every one of the four crates carries the same bytes:
`md5sum` reads `06d531100a55e333994b0bf9bc499916` for `package/cargo-shadow/cli/tests/shadow_identity_copies.rs`,
`package/mpm-shadow/cli/tests/shadow_identity_copies.rs`,
`package/pnpm-shadow/cli/tests/shadow_identity_copies.rs` and
`package/search-shadow/cli/tests/shadow_identity_copies.rs`,
measured today.

### The pick

Each shadow crate keeps the copies test as it is,
so that a copy changed alone fails the suite of the crate it was changed in,
which is what the four READMEs promise and what the file says of itself.

Why A and B differ only in cost,
which is what makes this a pick and not a question:
each crate's suite compares its own copy with the three crates `OTHER_SHADOW_CRATES` names
(`cargo-shadow`,
`mpm-shadow` and `pnpm-shadow`,
line 40 of each copy),
so a change in any of those three fails all four suites,
and a change in `search-shadow` alone fails `search-shadow`'s suite and no other.
Every drift is therefore already caught by the crate it was made in,
and B,
where every suite compares all four,
adds no detection and three more red suites for a change they did not cause.

Where `main` stands:
the four copies landed as `aa95b4838d`
(2026-11-27T11:24:22-05:00,
"every shadow crate carries the copies test its own task runs"),
and the three other READMEs' sentences as `8152f80362` (2026-11-27T15:42:17-05:00).
Nothing is left to build.
One inaccuracy stays for whoever next edits the file:
the constant is called `OTHER_SHADOW_CRATES` and names the crate it sits in for three of the four.

The first sorting named no decision record here,
and this round found none:
`rg --files doc/decision | rg -i shadow` lists five owner-answer records,
and none of them names the copies test.

## Line 2810: The driver: who makes a run's scratch folder, and who clears one a launcher never reached

The first sorting's line:
"Line 2810 (scratch folder of a run):
the launcher makes and names the folder (B),
and `remove-finished-worktrees` also clears folders a killed launcher left (A);
they are complements,
and agree with the rule that a run's starter deletes its folder."

The heading holds two choices,
and they decide different things,
so this round judged each.

### The first choice: the launcher makes the folder and names it

#### Verdict: follows

`main` does not hold it,
and work is left in the Pi driver.

The sentence that decides is in
`doc/decision/owner-instructions-of-2026-11-13-after-the-restart-the-cap-of-four-and-the-scratch-rules.md:109`:
"So the launcher gives each run one scratch folder and deletes it when the run ends,
except a `keep/` subfolder for its report,
logs and measurements;
a subagent's brief names one folder the same way and its starter deletes it on return;".
`AGENTS.md:763` carries the same two halves as rule `1SF`:
"Each run or subagent gets one scratch folder of its own;
its starter deletes that folder when it ends,
keeping only its `keep/` subfolder of reports,
logs and measurements."

The record's sentence gives the folder to the launcher twice:
it gives the folder,
and it deletes it.
`main` holds only the deleting half.
The launcher computes `agentScratchFolder`
(`package/pi-shared/subagent-driver/src/start-pi-run-in-a-worktree.ts:122`) and clears the folder in `finishTheRun`
(`package/pi-shared/subagent-driver/src/finish-a-run.ts:352`),
while every brief still names the folder to its run
(`package/pi-shared/subagent-driver/README.md:1300`).
So B makes the record's sentence true as written,
and A leaves it half true.

#### The pick

The launcher makes each run's scratch folder and names it to the run,
so that a folder the launcher can always find and clear is the folder the run writes in.

The brief:
`2810-subagent-driver-the-launcher-makes-and-names-the-runs-scratch-folder.brief.txt`.

### The second choice: `remove-finished-worktrees` also clears a folder no launcher reached

#### Verdict: does not follow

The record decides who clears a folder whose launcher survives,
and says nothing about one whose launcher was killed,
and the two options deliver different things.

What the record decides is the sentence quoted under `Verdict: does not follow`,
which names the launcher and the run's end as the pair.
The two options differ in what a person keeps.
A keeps a killed run's `keep/` until a coordinator runs the sweep.
B lets the daily expiry take the folder with everything in it,
`keep/` included,
which is today's behaviour in the driver's own words
(`package/pi-shared/subagent-driver/README.md:1376`):
"A launcher killed before its unit ends clears nothing,
so that run's scratch folder stays whole until `~/temp` expires it,
a day after its last write."
A also gives the folder a second owner,
where `AGENTS.md:1201` rule `NLK` reads "Concurrency is lock-free first (atomic rename,
`O_EXCL`,
one owner per item);".
`package/pi-shared/subagent-driver/README.md:1744` records today's side as a design statement:
"A run's scratch folder is not this command's to remove:
the launcher clears it when the run ends".
That is a decision about what the sweep is for,
and A changes it.

So the question is written out in section `The question written out`.

## Line 3681: Should `add-explicit` judge a pathspec by its spelling or by what it selects?

The first sorting's line:
"Line 3681 (`add-explicit` and pathspecs):
extend the fixed list with the five spellings
(already picked;
the entry says to write \"ask Git\" to change it)."

### Verdict: does not follow

The record answers it the other way,
`main` already holds that answer,
and there is no question to ask and no brief.

The sentence that decides is the package's record of the owner's answer of 2026-11-10T08:04:14-05:00,
`package/git-policy/cli/README.md:10838`:
"However spelled (Recommended)":
"Any spelling that selects everything is refused,
and the message says how many files it selected."
Ordinary named paths skip the check.

The owner was asked this exact question and chose "ask Git",
not the fixed list.
`main` implements it.
The header of `package/git-policy/cli/src/native/command/rule_add_explicit.rs:11` says
"a fixed list of spellings cannot name every form that reaches the whole tree,
so the policy asks the repository what a spelling selects and rejects the ones that select everything",
the two listings are built in `whole_worktree_query_arguments` (`:506`),
and `package/git-policy/cli/src/native/binary/binary_builtin_tests.rs:446` holds
`whole_tree_pathspec_spellings_are_rejected`,
which runs the five spellings through the wrapper and asserts that none is let through.
They landed as `e9f349911c` (2026-11-10T11:21:52-05:00),
whose message names the fixed list of nine spellings it replaced.

The entry is stale in three ways.
It describes a fixed list of four byte strings.
It reports that five whole-tree spellings pass.
Its pick would narrow `main` to a list the owner already refused.
The audit it rests on
(`doc/planning/cli-git-policy-and-candidate-route-findings-on-main.md`,
finding 2,
"`add-explicit` judges four fixed spellings,
and five that select the whole tree pass") describes a tree older than the one it sits in.
So the coordinating session's action is to remove the entry,
not to brief it.

## Lines 3838 and 3846: A lock whose own read was refused, and a lock cut short with no lock at all

The first sorting's line:
"Lines 3838 and 3846 (`doctor`'s managed-lock line):
keep the design's own mapping
for a lock whose read was refused and for a lock cut short or absent."

### Verdict for 3838: follows

`main` holds it,
and no work is left.

The sentence that decides is in `doc/planning/cli-git-zfs-add-time-git-lock-design.md:2228`:
"A lock whose read is refused (a link,
a pipe,
a directory at `locked`) is S3 with its own cause named,
because `file_exists` still protects it (F1) and the wrapper cannot compare bytes it refuses to read."

The design folds that cause into S3,
whose sentence carries the cause in parentheses,
and that is what `main` prints.
`package/git-policy/cli/src/native/worktree_clone_managed_lock/lock_state_words.rs:41` maps
`TheWordsCause::TheReadRefused` to the parenthetical,
`package/git-policy/cli/src/native/health/doctor_zfs_route/managed_lock_checks.rs:129`
answers `NotTheAddsWords` with `finding("lock", words)`,
and the classification reads the refused read as that cause in
`package/git-policy/cli/src/native/worktree_clone_managed_lock/lock_classification.rs:111`.

### Verdict for 3846: follows

`main` holds it,
and no work is left.

The design gives a cut-short lock and no lock a sentence each,
S2 at `doc/planning/cli-git-zfs-add-time-git-lock-design.md:2046` and S4 at `:2084`,
and it fixes the words and not their severity.
The severity is the doctor's own model's,
which has three answers and no note,
`package/git-policy/cli/src/native/health/doctor_zfs_route/check_outcome.rs:1`:
"a pass with what it read,
a finding naming the failing field or path component,
or unknown with the reason the check could not read or prove the fact".
The design's own doctor section is built on the proposal's sentence,
`doc/planning/cli-git-zfs-worktree-design-proposal.md:2615`:
"Distinguish healthy,
known drift and unreadable or unsupported checks;".
A cut-short lock and a missing lock are known drift,
so both are findings,
which is what `managed_lock_checks.rs:129` answers for `CutShort` and `NoLock`.
The alternative,
printing them as notes,
has no state to print from.

Both lines are wired and built.
The doctor line landed as `10106d7d6b`
(2026-11-25T18:58:45-05:00,
"the managed Git lock's doctor line,
built beside step 18's checks"),
it is called from the route's checks
(`package/git-policy/cli/src/native/health/doctor_zfs_route/route_checks.rs:409`),
and the classification that feeds it as `e119f66e42`.
The heading's own condition,
that no command prints the line until step 18 is wired,
no longer holds,
so nothing waits.

## Line 4291: Open: should the package.json repository rule also cover paused and deprecated packages?

The first sorting's line:
"Line 4291 (paused and deprecated manifests):
leave them out;
a pause means no work and the rule reaches a package the day it returns."

### Verdict: follows

`main` holds it,
and no work is left.

The sentence that decides is in the message of commit `def79174b0` (2026-11-10T12:20:27-05:00),
which added the rule:
"package-paused/ stays out because a pause means no work;
package-deprecated/ is out for the same reason the repository already excludes it from every repo-wide pass
and from the pnpm workspace glob."

The rule is scoped to `package/*/*/package.json` (`file-enforcer.config.jsonc:281`),
so neither `package-paused/` nor `package-deprecated/` is reached,
and the eight manifests that carry the pre-transfer URL stand as the entry says.
`git grep --files-with-matches 'github.com/Aquaticat/Monochromatic' -- '*package.json'` lists eight today,
and the entry's own list of eight paths is unchanged.

### The pick

The repository and homepage rules stay scoped to `package/*/*/package.json`,
so a paused or deprecated manifest keeps the URL it has
until its package moves back under `package/`.

Searched before writing any question:
`rg -n "package-paused" doc/decision/` reaches five records,
none about this rule,
and `rg -n "issue 1124" doc/decision/` reaches none.
The decision is the commit above,
whose reason the entry quotes.

## Lines 4472 and 4492: "another install published that version meanwhile", and "the older version that was installed before this run"

The first sorting's line:
"Lines 4472 and 4492 (two words in `mpm-shadow`'s report):
say what the run read (\"a finished copy appeared at its name meanwhile\";
\"an unfinished copy that was there before this run\")."

### Verdict: follows

`main` does not hold it,
and work is left in `mpm-shadow`.

The sentence that decides is in the message of commit `0a6caffe73`
(2026-11-27T16:01:35-05:00),
the round the heading calls merged as `a49bf155cd`.
Its reason is that no run reads that an install was killed,
so four sentences named a cause they could not know,
and its fix made those four say only what the run read.
`package/mpm-shadow/cli/src/toolchain/the_sentences_about_a_killed_install_tests.rs:728`
states the rule as a control's own words:
"the sentence says what went and only what the run read at the version's name:
{report:?}".

Both sentences the heading names still name a cause the run does not read.

- `package/mpm-shadow/cli/src/toolchain/sync/what_the_sync_did.rs:381` prints
  "dropped the copy of {id} {version} that an earlier install left,
  because another install published that version meanwhile",
  where the run read only that a finished copy stood at the name which this run did not put there.
- `package/mpm-shadow/cli/src/toolchain/sync/what_the_sync_did.rs:448` says
  "that was installed before this run",
  where the newest-only rule (`remove_older_archives`,
  `package/mpm-shadow/cli/src/toolchain/published_archive.rs:334`)
  removes a version directory without reading whether it held a finished copy.

### The pick

Both sentences say only what the run read.
One says a finished copy appeared at the name meanwhile.
One says whether the older directory held a finished copy,
and otherwise calls it an unfinished copy that was there before this run.

The second sentence's two possible wordings are not equal in what they deliver,
which is why the informative one is picked and no question is put for it.
Saying which it was keeps the fact that the older version had been working,
where one wording for both loses it,
and the only cost is one more read of a directory about to be removed.

The brief:
`4472-mpm-shadow-two-install-report-sentences-say-what-the-run-read.brief.txt`,
which covers both headings.

## Line 12389: A create its bound kills leaves no machine (round report)

The first sorting's line:
"Line 12389 (a provider refusing to delete a building machine):
wait for the build and retry the destroy;
\"Budget on OVH Cloud is no constraint\" is the owner's rule in
`owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`."

### Verdict: outside the five packages, and its measurement needs a rented machine

No brief of mine covers it,
and no question of mine stands for it.

The code is `package/zfs/request-to-openzfs-kernel-device/e2e/what-a-failed-create-leaves.ts`,
whose own comment at `:193` states the choice the round made:
"The destroy is asked once,
because a second ask would need a state this step cannot read from a listing alone,
and a machine the provider is still building can refuse a delete it will take once the build ends."
That package is none of the five.

The owner's rule the first sorting names is real,
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:2305`,
in the section "The question,
and the answer":
"Wherever results in fewest total minutes overall to build and release features.
Budget on OVH Cloud is no constraint."
It decides a ranking between routes by clock minutes,
and it lifts no bound of the standing yes for billed runs,
which the coordinating session's own reading of that record says in the lines after it.
Whether a retry is the route with fewer minutes is what the round could not read.
It says the provider's answer to a delete of a machine in `BUILD` was never measured,
and that measurement needs a real rented machine,
so this heading is also outside what a round of mine may take.

The coordinating session writes this brief,
if the owner wants the retry.

## Line 13083: Every release that uploads archives writes its checksums file

The first sorting's line:
"Line 13083 (the checksums round):
remove the smoke step's third pipe and keep the `no-pipe` ratchet
where it is,
since lint rules are never loosened without approval;
the other two release workflows get a round of their own."

### Verdict for the pipe: follows, and `main` already holds it

For the two other workflows the work is outside the five packages,
so no brief of mine covers it.

The rule the first sorting rests on,
`AGENTS.md`,
rule `LN7`:
"Never loosen lint rules without prior approval."
The two options the round offered were a rewrite of the three checks so the step holds two pipes,
and raising the ratchet's limit to three.
Under `LN7` the second needs the owner's word,
so the first is what follows.

`main` holds more than a rewrite.
`58b97c8c6d` (2026-11-29T06:08:30-05:00,
"the release smoke step's checks become one command,
three routes,
each with its own control") replaced the step's piped checks with one `node package/git-policy/cli/bin/native-release-smoke.ts` command
(`.github/workflows/cargo-publish.yml:2721`).
`/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint .github/workflows/cargo-publish.yml`
exits 0 with no finding on today's tree.
The round's own pre-existing red is therefore closed,
and the entry's first question is stale.

The rest of the heading is other work:
a control over `.github/workflows/ide-release.yml` and `.github/workflows/music-player-release.yml`,
which write `checksums/SHA256SUMS` today,
in each workflow's "Check the asset set and write SHA256SUMS" step,
and the `dprint` drift the round left in `cargo-publish.yml` and in 402 files across the tree.
Neither workflow belongs to the five packages,
and the checksums work's own package is `package/monorepo-task/core-exec`,
so no brief of mine covers it.
I put no question for it either:
the two workflows already carry the behaviour a control would hold,
so covering them delivers more than leaving them,
which is not a trade the owner's values decide.
The coordinating session routes both.

## The question written out

One question stands from the nine headings,
at line 2810's second choice.

### Header: `SWEEP-ORPHAN`

Searched before writing it:
`rg -n -i "scratch" doc/decision/`,
which reaches `scratch-expires-after-a-day-and-the-coordinator-keeps-what-lasts.md` and
`owner-instructions-of-2026-11-13-after-the-restart-the-cap-of-four-and-the-scratch-rules.md`;
`rg -n "remove-finished-worktrees" doc/decision/`,
which answers nothing;
and `rg -n -i "killed launcher|launcher killed" doc/decision/ doc/planning/`,
which reaches one planning page about slices that names no scratch folder.
No record decides who clears a scratch folder whose launcher never reached its end-of-run step.

The question,
in the words the owner would read:

#### The question

The Pi driver starts each agent run as a systemd unit,
and every brief names its run one scratch folder under `~/temp/agent/<the run's name>-scratch`,
where the run writes its build folders,
checkouts and fixtures,
and keeps a `keep/` subfolder for its report,
logs and measurements.
When a run ends,
its launcher deletes everything in that folder beside `keep/`
(`package/pi-shared/subagent-driver/README.md:1298`,
and the owner's "At run end,
all but keep/" of 2026-11-13).
A launcher that is killed before its unit ends deletes nothing,
and a run started by hand with `drive-pi-subagent` deletes nothing either.
Before the launcher learned to clear these folders,
346 of them stood under `~/temp/agent` by 2026-11-27
(issue 6618),
and the daily expiry of `~/temp` takes a folder it reaches,
`keep/` and all,
a day after that folder's last write
(`doc/decision/scratch-expires-after-a-day-and-the-coordinator-keeps-what-lasts.md`,
quoting `/etc/tmpfiles.d/temp.conf`).
Today `remove-finished-worktrees`,
the sweep that removes the worktree of every finished run,
reads every fact the clearing needs and removes no scratch folder,
and the driver's README says that is not its job
(`package/pi-shared/subagent-driver/README.md:1744`).
Should that sweep also clear a scratch folder whose launcher never reached its end-of-run step?
Ranking:
close it at the sweep > let the expiry take it,
because the sweep keeps a killed run's `keep/` for a reader while the expiry keeps nothing of it,
and the sweep's version is the one that makes "the scratch folder is to be cleaned by rule,
not by the owner" true for a folder no launcher reached.

#### Close it at the sweep (Recommended)

`remove-finished-worktrees` calls the same `clearScratchFolderOfARun` the launcher calls,
for each run whose unit has ended,
whose run finished its work,
and in whose folder no process works,
which are the readings that command already makes.
It stores nothing new.
It changes one thing for good:
a run's scratch folder then has two owners,
the launcher at the run's end and the sweep at the next sweep,
so the README's "A run's scratch folder is not this command's to remove" and
`AGENTS.md` rule `NLK` ("one owner per item") change with it.
It gives up that single-owner property,
and it adds a sweep that now reads and removes paths outside the worktrees it was made for.
Example:
a run whose unit is stopped twice leaves `~/temp/agent/copy-route-scratch/` holding `keep/report.md`
and a `cargo` build folder.
Today the next sweep leaves the folder whole,
and the 24-hour expiry takes `keep/report.md` with it.
Under this option the sweep leaves `keep/report.md` and removes the build folder.

#### Let the expiry take it

Nothing is built.
A folder a killed launcher left goes when `~/temp`'s daily cleanup reaches it,
a day after its last write,
`keep/` and all.
It stores nothing and changes nothing for good,
and it keeps one owner per folder and a sweep that touches only worktrees.
It gives up the report,
logs and measurements of any run whose launcher was killed
or that was started by hand,
which are the files the `keep/` subfolder exists to hold for a reader,
and it leaves that case outside the driver's own rule.
Example:
the same `~/temp/agent/copy-route-scratch/` stands a day,
then `keep/report.md` is gone,
and nothing in the repository ever read it.
