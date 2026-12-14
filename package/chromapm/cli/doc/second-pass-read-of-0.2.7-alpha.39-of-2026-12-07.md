# Second pass of `monochromatic-mpm-shadow` 0.2.7-alpha.39, read on 2026-12-07

Unapproved and non-final.
One Claude Sonnet reader wrote this for the coordinating session,
which is an agent and not the owner.
The reader is of the same vendor as the code's writers,
so this is a second pass and never an independent review,
and the owner declares completion.
Every finding says whether a real run met its state.
Paths under `keep/` are in `~/temp/agent/mpm-shadow-second-pass-read-of-0.2.7-alpha.39-2026-12-07/keep/`,
which expires;
the quoted lines are what this page rests on.
Nothing was built,
no test suite or linter was run,
nothing was written in the repository or committed
(`git status --short` at the end shows only the two untracked files it showed at the start),
and no systemd unit was installed,
enabled,
started or removed.

## What a later branch answered

Recorded 2026-12-07T07:48:51-05:00.
This section was written by the branch
`fix/mpm-shadow-cli-the-global-refusal-names-install-g-and-the-retirement-keeps-an-edited-unit-file`,
which is unapproved and non-final like the rest of this page.
Every finding below is answered on that branch and on no release.

- M1 is answered.
  The refusal for a farm link that is not there now prints the install of the scope the run was asked for,
  through `the_command(scope.kind, "install", "")`,
  so a machine-wide run names `mpm-shadow install -g`.
- L1 is answered in words.
  The install's line for a retired pair names the store the earlier path unit watched,
  which its own `PathExists=` spells;
  when that is the other store it also names the command that starts that store's pass again,
  and the README says the same of the pair and of the store that loses it.
- L2 is answered.
  Each of the three names is judged before anything is removed,
  and one is removed only when its bytes are the text this build's own writer makes of the values the file spells.
  A file a person edited,
  a link into their dotfiles folder and a folder at the name therefore stay,
  each named in the report with the reason it stayed.
  The comment that gave the owner's answer the retirement now says the retirement is this package's own design.
- L3 is answered in words.
  The README says the whole retirement runs before the install asks the manager for anything,
  so a removal that fails leaves this store's own pair written and nothing enabled.
- L4 is answered in words.
  The README gives the start second as the pass counts it and says the count can be one second early.
- L5 is answered in words.
  The README says a name goes when two names it keeps are provably newer than it,
  so a pair it cannot order between themselves is deleted when two other names outrank both,
  and its line about a pair it cannot order is said only when it keeps that pair.
- L8 is answered in words.
  The README cites the "No age floor" bullet as lines 8220 to 8228,
  and the three older pages' notes name commit `0b1280d8f6` and its time,
  which is 2026-12-07T06:00:00-05:00 by author and committer date.

L6 and L7 and L9 and L10 are not this branch's task,
and they stand as this page states them.

## What was read

- The release.
  Release commit `5c3a8a93fd55124fccb44d3a1495c18c072085ac` (2026-12-07T11:33:43Z,
  `github-actions[bot]`),
  made by `crate-release` run 47811153759 (success,
  jobs `release` and `publish`;
  head `30a338e4ce`,
  the release commit's parent),
  after the dry run 47810877824 (success).
  `cargo-publish` run 47811341061 (success) built from `5c3a8a93fd`
  (`keep/notes/workflow-run-47811153759.json`,
  `keep/notes/workflow-run-47811341061-ms-jobs.json`,
  and `release-wait-1.log` in the session's `~/temp/agent/mpm-shadow-alpha-39-release-2026-12-07/keep/`).
  The tag `monochromatic-mpm-shadow-v0.2.7-alpha.39` is a lightweight tag on that commit itself.
  The previous release is `0.2.7-alpha.38`,
  release commit `78b7acd896`,
  whose tag points at the merge `fa2784e302` (the alpha.38 page's L4).
- The assets.
  Both archives and the checksum file,
  downloaded with `gh release download` into `keep/downloaded-release-assets-untrusted`,
  extracted into `keep/extracted-x86_64-untrusted` and `keep/extracted-aarch64-untrusted`.
  The alpha.38 x86_64 archive went the same way into `keep/control-0.2.7-alpha.38-downloaded-untrusted`
  and `keep/control-0.2.7-alpha.38-extracted-x86_64-untrusted`,
  and its program is the control.
  I also downloaded the alpha.37 x86_64 archive into `keep/control-0.2.7-alpha.37-downloaded-untrusted`
  and `keep/control-0.2.7-alpha.37-extracted-x86_64-untrusted`,
  for a reason the pipe case under What holds states.
- The diff.
  `git diff` between the two tags for `package/mpm-shadow/cli` without `doc`:
  9 files,
  713 insertions,
  136 deletions,
  read whole (`keep/notes/crate-diff-alpha.38-to-alpha.39-without-doc.diff`,
  `keep/notes/diff-files-against-commits.txt`).
  The README hunks,
  the crate's `doc` hunks of the round,
  the section "The rounds `0.2.7-alpha.39` carries" of
  `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` (lines 5350 to 5396,
  in the tag),
  the section "What `0.2.7-alpha.39` did on this machine when its units went in" (lines 5398 to 5430,
  written after the tag in `5147d94a3f`,
  re-broken in `00ff17de6c`,
  read in the checkout at `00ff17de6c`)
  and the alpha.38 page (`doc/second-pass-read-of-0.2.7-alpha.38-of-2026-12-06.md`) were read.
- The commits.
  `git log --full-history` of the crate between `78b7acd896` and `5c3a8a93fd` holds 8 commits that are not merges
  and 51 merges (`keep/notes/crate-commits-between-the-release-commits.txt`).
- The program.
  The extracted x86_64 program and the alpha.38 control,
  each started by absolute path or,
  for shadow mode,
  through a fixture link named `mpm` to that absolute path.
  Every start but one used `env --ignore-environment`,
  a throwaway `HOME`,
  the `XDG_*` folders,
  `TMPDIR`,
  `CARGO_HOME`,
  `PNPM_HOME`,
  `UV_TOOL_BIN_DIR` and `XDG_RUNTIME_DIR` under `keep/cases/`,
  a `PATH` of fixture folders only,
  and standard input from `/dev/null`.
  The one exception:
  the first version of the fixture helper ran `--version` of the extracted new program once in the shell's own
  environment (a probe folder,
  deleted afterwards);
  it printed the version and exited,
  read no store,
  and the helper was patched before any other `service-install` case.
  `keep/cases/INDEX.txt` lists every status and duration;
  each result folder holds `command.txt`,
  `stdout.txt`,
  `stderr.txt`,
  `status.txt` and `duration.txt`;
  `keep/scripts/` holds the scripts.
  The `service-install` cases (`s1`,
  `s1b`,
  `s3` and `r1` to `r7`) ran a copy of the extracted program placed as an
  install under the fixture's machine-wide toolchain root,
  because the program links itself into a scope's exposure farm only when it runs from such an install
  (`keep/cases/*/installed-copy-sha256.txt` shows the copy's SHA-256 equal to the extracted program's).
  The `systemctl` of those cases is a stand-in file of the fixture that logs its arguments
  and,
  for `enable --no-reload`,
  makes the link a manager makes under `default.target.wants/`;
  the real `systemctl` is not on the fixture `PATH`.
  Commands ran in the harness shell's own cgroup and not in a `systemd-run` scope,
  because the brief forbids starting a unit;
  each was short.
- The README and the crate's docs at the tag:
  every hunk of the diff and the sentences the round makes false or leaves standing
  (`keep/notes/phrases-the-round-could-make-false.txt`,
  `keep/notes/earlier-unit-names-at-the-tag.txt`).

## High

None.

## Medium

### M1: the refusal of `service-install --global` names a command that cannot give the machine-wide farm its link

What is wrong:
`service-install` refuses when the scope's exposure farm holds no `mpm-shadow` link,
and says "run `mpm-shadow install` first,
which links the installed program into this scope's exposure folder"
(`src/toolchain/commands/the_service_install_verb.rs` lines 125 to 130 at the tag).
The text is the same for both scopes.
For a checkout it is right.
For `--global` the scope is the machine-wide one,
and `mpm-shadow install` without `--global` syncs the checkout's scope and leaves the machine-wide farm as it was.
In the fixture:
`service-install --global` refused with that sentence (exit 1);
the sentence's own command,
run from a checkout,
ended 0 and linked only the checkout's farm
(`.cache/toolchain-bin/mpm-shadow` appeared,
the machine-wide `exposure/` folder did not exist);
the same command from a folder that is no checkout ended 2 with
"no toolchain.plan.jsonc in ... or any parent directory;
run mpm-shadow inside the repository,
set MONOCHROMATIC_WORKTREE_ROOT,
or use --global";
`service-install --global` then refused again with the identical sentence;
only `install --global --frozen-lockfile` made the machine-wide link,
and the next `service-install --global --no-enable` wrote both files
(`keep/cases/s1-global-refusal-and-the-remedy-its-sentence-names/result-1-*` to `result-6-*`,
`farms-0-before.txt`,
`farms-2-after-install-without-global.txt`,
`farms-5-after-install-global.txt`).
The other refusals of the program spell the scope in the command they name
(`mpm-shadow update -g npm:left-pad`,
`mpm-shadow install -g`:
`keep/cases/a1-plan-and-lock-disagree/result-new-list-global/stderr.txt`,
`keep/cases/a3-lock-preparation/result-new-install-no-frozen-global/stderr.txt`).
The sentence is not in this release's diff:
the previous release prints it byte for byte
(`keep/cases/s1b-the-previous-release-prints-the-same-refusal/`),
and this release's per-store flow reaches it as the first step of the machine-wide store's install.
A real run met it:
on this machine the session's own `service-install --global` printed the sentence
(`service-install-global.txt` in the session's release `keep/`,
2026-12-07T06:37:49),
and the session then ran `install --global --frozen-lockfile` (`global-sync.txt`),
a command the sentence does not name.
What a person loses:
time and the unit.
A person who types what the sentence says gets the same refusal back,
or an unrelated exit 2 outside a checkout,
and no pass is installed for the machine-wide store until they work out `--global` themselves.
Nothing is deleted or written wrongly.
The cheapest change is the scope's own spelling in the sentence (`mpm-shadow install -g` for the machine-wide store),
as the other refusals do.

## Low

### L1: the retirement of the previous pair says nothing about the store that pair served

What is wrong:
the pair a previous release wrote (`mpm-shadow-prune.path`,
`mpm-shadow-prune.service`) served one store,
the one whose `service-install` ran last.
The new `service-install` removes it whichever store installs first
(`the_service_install_verb.rs` line 200,
`retire_the_earlier_pair` lines 248 to 357),
without reading it
(its text names the store in `PathExists=`,
and the crate's control says "the removal never reads them").
The program's report says only "removed ...,
left by an earlier release's pair,
whose two names carried no store word",
and the README's sentence on the retirement (`README.md` lines 1036 to 1052 at the tag) says only that the install
retires the pair an earlier release wrote.
Neither says that the other store then has no unit.
Staged with the previous release's own program writing the pair through the stand-in `systemctl`:
the pair for the machine-wide store was retired by the checkout's install,
and the pair for the checkout's store by the machine-wide one;
after each,
the unit folder held the installing store's pair alone,
the other store's marker `an-install-finished` stood in its store,
and nothing watched it
(`keep/cases/r1-*` and `keep/cases/r2-*`,
`keep/notes/r1-and-r2-after-state-markers-and-units.txt`,
`state-1-before.txt` against `state-2-after.txt`,
`result-new-installs-the-*-pair/stdout.txt`).
The same store's install replaced its own pair (`keep/cases/r3-*`);
with no previous pair the two stores' pairs stood side by side and a repeat replaced only its own
(`keep/cases/r4-*`).
The retirement also runs under `--no-enable`,
which the README (line 1080) describes as "writes both files and asks no manager" (`keep/cases/r5-*` ran with it).
The section already names the other-store state as "Named and not held";
what this read adds is that the report and the README do not say it either.
No real run has met it:
no pair without a store word stood on this machine
(`keep/notes/real-state-read-only-after-the-session-installed-its-units.txt`).
What a person loses:
the other store's cleanup pass stops until they run that store's `service-install`,
so old versions accumulate there;
no version or file of the person's is lost,
and `mpm-shadow prune --toolchain` by hand still works.
A running manager keeps the retired path unit loaded until it reloads
(the README says so),
which this read could not stage.
The cheapest change is one report line naming the store the retired path unit watched and the command for the other
store,
and one README sentence.

### L2: the retirement removes by name, and its source comment gives the owner's answer a decision it does not hold

What is wrong:
the retirement unlinks `mpm-shadow-prune.path`,
`mpm-shadow-prune.service` and the `default.target.wants/mpm-shadow-prune.path` link by name,
whatever they hold.
A service file with a hand-added `Nice=19` line and a path unit that was a link into a dotfiles folder were both
reported as "left by an earlier release's pair";
the edited file was gone with no copy,
the link target in the dotfiles folder stayed
(`keep/cases/r5-earlier-names-hold-a-persons-own-files/state-before.txt`,
`state-after.txt`,
`hand-edited-service-before.txt`).
The comment at `the_service_install_verb.rs` line 193 says "the owner's answer of 2026-12-07 makes this command the
one that retires the earlier names".
The recorded answer
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "`mpm-shadow`'s cleanup unit is one pair per store",
lines 8610 to 8640 at the tag) is "One pair per store (Recommended)" with the option's text
("Unit names carry their store:
four unit files for two stores ...");
a search of the record at the tag for "retire" and "earlier pair" finds no sentence about removing the previous pair
(the only hits are lines 1995 and 2228,
about other subjects;
`keep/notes/owner-answers-record-at-the-tag.txt`).
The retirement is the round's own design,
which the section and the README state as behaviour,
and the README's word for the files is "the pair an earlier release wrote".
No real run has met a hand-edited file here.
What a person loses:
edits they made to the previous unit files,
if they made any.
The comment misleads a reader of the source about who decided the removal.

### L3: a failed retirement ends the install with nothing enabled, and the third name leaves the pair half removed

What is wrong:
the README says "The pair is written before the earlier one goes,
so a removal that fails leaves two pairs rather than none,
and the install says which path stayed and ends 1" (`README.md` lines 1042 to 1044 at the tag).
The removals run in the order enable link,
path unit,
service (`retire_the_earlier_pair`),
and the whole retirement runs before the install's two manager calls
(`the_service_install_verb.rs` line 200 against the `no-enable` branch at line 211),
so a failure returns before anything is enabled.
Staged with a directory at the previous service's name (the third removal fails,
`keep/cases/r6-*`):
the install ended 1 and named the path,
the new pair was written,
the link and the previous path unit were gone,
the service name still a directory,
and the stand-in logged no call.
With a directory at the previous path unit's name (the second fails,
`keep/cases/r7-*`):
the link was gone,
the path unit and the service stayed,
the new pair was written,
and no call was logged
(`state-1-before.txt`,
`state-2-after.txt`,
`result-new-installs-the-global-pair/stderr.txt` in each).
So the sentence holds for files in `r7`,
and in `r6` the previous pair is no longer a pair;
in both,
no path unit is enabled afterwards:
the previous link is gone and the new pair was never enabled.
The crate's own control for a failed removal plants a directory at the path unit's name and no link
(`tests/the_marker_an_install_leaves_and_the_units_that_start_the_pass.rs`,
`an_earlier_pair_that_cannot_be_removed_makes_the_install_refuse`),
so the link removed first and the third-name failure are not held by a test.
No real run has met it.
What a person loses:
until they remove the cause and run `service-install` again,
no pass starts for that store after the manager next reloads
(a running manager keeps the previous path unit it loaded);
no file of theirs is lost.
The cheapest change is one README clause saying the install ends before it enables anything.

### L4: the hidden-process sentence promises more than the comparison keeps

What is wrong:
`README.md` lines 3213 and 3214 say "the pass keeps every version that existed before such a process started,
and every version born in the whole second it started in".
The code places the process's start by adding two truncated readings,
the boot moment `btime` from `/proc/stat` (whole seconds)
and the process's start ticks divided by `CLK_TCK` (whole seconds),
and keeps a version unless that sum plus one is at most the version's birth second
(`prune_cargo/what_the_running_processes_hold/one_version_directories_answer.rs` lines 205 and 215,
`the_machines_own_answers.rs` line 164).
Each truncation can put the start earlier than it was,
so the computed second can be one second before the real one.
Ran a dry run (`prune --global --toolchain --dry-run`,
fixture store only) in 8 trials:
a version was made,
then a process that hides what it runs (`PR_SET_DUMPABLE` 0) was started,
then two newer versions were made.
Without such a process the version was named for deletion (trial 0,
the control).
In trials 1,
2,
3,
6,
7 and 8 the version was kept;
in trials 4 and 5 the computed start was the second before the version's birth second,
though the version existed before the process,
and the dry run named it for deletion with the process alive
(`keep/cases/h-trial-4-with-a-hidden-process/trial.txt`,
`keep/cases/h-trial-5-with-a-hidden-process/trial.txt`,
`keep/cases/h-trial-0-without-one/trial.txt`,
`keep/cases/h-trial-1-with-a-hidden-process/trial.txt`).
The sentence's second clause,
"born in the whole second it started in",
is true of the computed second.
The owner's accepted gap is about versions born after the start,
and the README says the reading is the session's.
Only the staged timing has met it;
no real run has.
What a person loses:
a version made within about a second before such a process starts,
outside the two newest and unpinned,
may be deleted although that process could hold it.
The cheapest change is the sentence saying "in the whole second it started in,
as the pass counts it,
which may be a second early".

### L5: the number-order sentence is false for a pair that two other names outrank

What is wrong:
`README.md` line 3155 says the pass "never deletes the newer of two names it cannot tell apart".
In a fixture store with `1.0.0`,
`2.0.0`,
`3.0.0`,
`4.0.0` (pinned) and two 40-character revisions `aaaa...` and `bbbb...`,
the dry run names both revisions for deletion,
and with only the two revisions and `1.0.0` it keeps both and prints
"this cleanup cannot tell which of them is the newer"
(`keep/cases/o-o1-two-revisions-beside-dotted-versions/outcome.txt`,
`keep/cases/o-o2-two-revisions-and-one-dotted-version/outcome.txt`).
So the pass can tell nothing about the two revisions between themselves and still deletes both,
which is what its rule says
(a name goes when two names that stay are provably newer,
`the_versions_the_pass_keeps.rs` line 305),
and one of them is the newer of that pair.
The rest of the paragraph holds:
`v2.0.0` against `v1.9.0` and `r-b1001` against `r-b999` are still ordered wrongly
(`keep/cases/o-o4-v0-9-v1-0-v1-9-v2-0/outcome.txt`,
`keep/cases/o-o5-r-b999-r-b1000-r-b1001-r-b1002/outcome.txt`).
Only the fixture has met it;
the README says no store of this account holds such names.
What a person loses:
nothing in a store whose names follow one scheme;
the sentence is stronger than the rule.

### L6: the help text types both service names, and no test reads it

What is wrong:
the `about` text of `service-install` types `mpm-shadow-prune-repo.service` and `mpm-shadow-prune-global.service`
(`src/toolchain/verb_grammar.rs` line 277 at the tag),
while the written names are built by `unit_name` and `ScopeKind::store_word`
(`src/toolchain/the_units_that_start_the_pass.rs` line 106).
A search of `src` and `tests` for `service-install --help`,
for `--help` beside `service-install`,
and for `about()` finds none,
and the two literals appear in `verb_grammar.rs` and in controls that read written files.
Today the two agree:
the extracted program's help names both services,
and the pairs it wrote are `mpm-shadow-prune-repo.*` and `mpm-shadow-prune-global.*`
(`keep/cases/d-help-and-version/result-new-service-install-help/stdout.txt`,
`keep/cases/r4-*/state-1-both.txt`).
The section names this as "Named and not held".
No real run has met a drift.
What a person loses,
if the word or the format ever changes:
the help and the README name a unit the program no longer writes,
and a control on the written files still passes.

### L7: two commits that change shipped files have no section

What is wrong:
the section names one round,
`752738da4a`.
Of the 8 non-merge commits between the release commits,
three belong to it (`73ecd4de24`,
`0b1280d8f6`,
`639651d0c9`),
`a226f7d3dc` is the section itself,
`ff161ceb4e` is the alpha.38 page and its correcting note,
and `5c3a8a93fd` is the release commit.
Two others have no section:
`6a372fdb37` (2026-12-06T15:13:11-05:00) removes three stray `///` markers from doc comments in
`src/shadow_identity/start_name_directory.rs`,
the file the four shadow crates share,
and `1944639193` (15:16:37) adds three lines to `README.md` about the one window in which the sweep still waits at a
pipe.
Both were committed straight on `main`,
and no section names either hash (`git grep` for the two hashes in the crate at the tag finds nothing).
The diff shows `6a372fdb37` changes comments only;
no build was made to show the binary equal.
The README's "What a release note must hold" asks for a section for every round between the release commits.
A real run met it:
this release (the alpha.38 page's L3 was the same shape).
What a person loses:
a `git blame` of those lines has no record of why they changed.

### L8: record facts the round states wrongly

What is wrong:

- The section says `0.2.7-alpha.38`'s "release commit is `fa2784e302`"
  (`doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` line 5357).
  `fa2784e302` is "Merge origin/main into main",
  the commit the alpha.38 tag points at;
  the release commit is `78b7acd896` by the bot,
  its second parent (the alpha.38 page's L4).
  The section's line for alpha.37 (line 5245,
  `556f2c5b40`) names a release commit.
- The notes the round added to three old pages say "Since 2026-12-07T05:51:43-05:00 the pair is named for its store"
  (`doc/second-pass-read-of-0.2.7-alpha.35-of-2026-12-06.md`,
  `doc/what-a-container-showed-the-marker-the-units-and-the-wheel-a-pass-can-take-2026-12-05.md`,
  `doc/what-a-container-showed-the-path-unit-does-with-an-installs-marker-and-the-start-limit-2026-12-04.md`).
  That second is the author or committer date of no commit on any ref (`git log --all`);
  the commit that names the pair for its store,
  `0b1280d8f6`,
  is dated 2026-12-07T06:00:00-05:00 (author and committer),
  and the release that carries it was installed here at 06:37.
- `README.md` line 3220 cites the "No age floor" bullet as lines 8219 to 8226 of the record;
  at the tag the bullet is lines 8220 to 8228
  (`keep/notes/owner-answers-record-at-the-tag.txt`).
  The cited clause (lines 8225 and 8226) is inside the range.

A real run met each:
this release.
What a person loses:
a reader who follows the hash or the timestamp lands on the wrong commit or on none.

### L9: which alpha.38 findings this release answers, and which stand

What is wrong:
the alpha.38 page's findings stand or fall as follows.

- Answered by the correcting note of `ff161ceb4e` (section lines 5328 to 5348,
  in this release's range):
  L1's first half (the `cargo binstall` refusal reaches a person through the install report),
  L3 (the note names `58f6037591` and `0dba8d02e6`),
  and L5 (the note says alpha.37's L6 is open).
- Answered by the tag:
  L4 (the tag is the release commit this time,
  and the attestation's source digest,
  the `cargo-publish` run's head and the tag are one hash).
- Still open:
  L1's second half:
  a line break inside a tool id still splits the `cargo binstall` refusal's sentence on standard output
  (`keep/cases/a4b-binstall-finds-no-archive-id-holds-a-line-break/result-new-install/stdout.txt`,
  byte-identical to the control's).
  L2:
  a manager's two-line answer still reaches a person as one line holding the two characters `\n`
  (`keep/cases/s3-service-install-when-the-manager-answers-two-lines/result-new/stderr.txt` against `result-old`;
  `ask_the_manager` still puts `outcome.failure_text()` in one part,
  `the_service_install_verb.rs` lines 424 to 430).
  L6:
  between the tags `git diff --name-only` for `src` and `tests` shows only
  `tests/the_marker_an_install_leaves_and_the_units_that_start_the_pass.rs`,
  so no assertion at the built program was added for the frozen refusal,
  the lock preparation and the `cargo binstall` refusal.
  And alpha.37's L6 itself:
  `src/shadow_identity_tests.rs` line 525 is still `relative_shadow.is_file()`,
  and the alpha.39 section does not say it is open.

A real run met L1's second half and L2 only in fixtures with stand-ins:
no real plan has a line break in an id,
and the real `systemctl` answers in one line.
What a person loses:
as the alpha.38 page says,
no word is lost,
and a change to those refusals,
or to the relative-record control,
has no test turning red.

### L10: the release binaries are not built by the lock's compiler, though the alpha.38 page listed it as an input

What is wrong:
the alpha.38 page listed the `rust` row of `toolchain.lock.json` among the build's inputs.
For the job that builds the binaries (`ms-build-binary` in `.github/workflows/cargo-publish.yml`,
line 1328 at the tag) it is not one:
the job runs `rustup target add` and prints the runner's own compiler,
`rustc 1.100.1 (20ddd0171 2026-11-25)`,
for alpha.39 (job 146602685667) and for alpha.38 (job 146215188604),
while other jobs of the workflow install the toolchain the lock names
(`keep/notes/build-job-x86_64-rustc-version-lines.txt`,
`keep/notes/build-job-alpha.38-x86_64-rustc-version-lines.txt`,
`keep/notes/cargo-publish.yml.at-the-tag.txt`).
The comments on the job speak of the runner's glibc and of gating,
not of the compiler,
and a search of the README and `doc/` for the step's name,
"Show the toolchain that builds the release",
finds no statement that the binaries are meant to be built by the runner's stable compiler.
That may be intended;
the owner decision the `rust-toolchain-setup` action cites for the lock's nightly
(2026-11-15,
"Everything nightly") speaks of jobs that compile with the lock's toolchain.
A real run met it:
both releases.
What a person loses:
a build from the lock's nightly is not the compiler that built the shipped binary,
so a check against it compares two compilers.
No behaviour difference between the two releases follows from it:
both used the same compiler.

## What holds

- The assets are what the lock names.
  `sha256sum --check` passes for both archives (`keep/notes/sha256sum-check-alpha.39.txt`).
  `gh attestation verify --repo Aquaticats/Monochromatic` exits 0 for both;
  the saved JSON shows SLSA provenance v1,
  issuer `https://token.actions.githubusercontent.com`,
  `cargo-publish.yml@refs/heads/main`,
  run 47811341061 attempt 1,
  source digest `5c3a8a93fd55124fccb44d3a1495c18c072085ac` (the tag's commit),
  and subject digests equal to the two archive hashes
  (`keep/notes/attestation-verify-alpha.39-x86_64.json`,
  `attestation-verify-alpha.39-aarch64.json`).
  The four artifact rows of the `mpm-shadow` lock row in `toolchain.lock.json` (lines 821 to 861,
  commit `774b8b39d4`,
  which changed that one file) carry the URL of the tag and the hash of these two archives
  (`keep/notes/lock-row-against-release-assets-alpha.39.txt`).
  The control archives pass their checksums
  (`keep/notes/sha256sum-check-alpha.38-control.txt`,
  `keep/notes/sha256sum-check-alpha.37-extra-control.txt`) and `gh attestation verify` exits 0 for both
  (alpha.38:
  run 47691530763,
  source `fa2784e302`;
  alpha.37:
  run 47666342753,
  source `556f2c5b40`;
  `keep/notes/attestation-verify-alpha.38-control-x86_64.json`,
  `keep/notes/attestation-verify-alpha.37-control-x86_64.json`).
  The release page is not a draft and not marked a prerelease,
  and carries the two archives and `monochromatic-mpm-shadow-0.2.7-alpha.39-sha256sums.txt`.
- The installed program is the archive's.
  `command -v mpm-shadow` resolves through `.cache/toolchain-bin/mpm-shadow` to a launcher file
  whose SHA-256 equals the extracted x86_64 program's
  (read,
  not run;
  `keep/notes/installed-program-against-archive.txt`).
  The extracted `--version` prints `mpm-shadow 0.2.7-alpha.39`.
  The archives hold `mpm-shadow`,
  `README.md` and the two licence texts;
  the README in both archives is byte-equal to the README at the tag;
  the x86_64 program is an x86-64 ELF and the aarch64 one an aarch64 ELF
  (`keep/notes/archive-listings.txt`,
  `keep/notes/file-type-and-hash-of-extracted-programs.txt`).
- The diff holds what the commits say.
  Every one of the 9 files maps to commits of the range with equal line counts,
  except the test file,
  whose three commits add and then re-lay-out the same lines
  (`keep/notes/diff-files-against-commits.txt`).
  The shipped change is the per-store names (`scope.rs`,
  `the_units_that_start_the_pass.rs`),
  the verb with the retirement (`the_service_install_verb.rs`),
  the help text (`verb_grammar.rs`),
  three doc-comment lines (`start_name_directory.rs`),
  the README,
  and the version lines of `Cargo.toml` and `Cargo.lock`.
  No file is added to shipped source and no dependency changed.
  `package/jsonc-edit/core-rust`,
  `rust-catalog.toml`,
  `.cargo`,
  `rustfmt.toml`,
  root `Cargo.toml` and `Cargo.lock`,
  and both workflow files are identical at the two tags
  (`keep/notes/build-inputs-changed-between-the-tags.txt`).
  The section's figures hold:
  `752738da4a` is dated 2026-12-07T06:28:01-05:00,
  and the round's ten files hold 450 added and 71 removed lines outside the test file
  (`keep/notes/merge-752738da4a-crate-stat-against-first-parent.txt`).
- Case (a):
  the plan and lock disagreement (3 lines at both scopes),
  the frozen policy (4 lines),
  and the lock preparation (3 lines) print as several lines on standard error,
  and a break in a tool id keeps its escape as `\n` on one line
  (`keep/cases/a1-*`,
  `a1b-*`,
  `a2-*`,
  `a2b-*`,
  `a3-*`,
  `a3b-*`).
  The nesting refusal with a real `mpm` folder whose name holds a line break keeps its escape in the first line and in
  the candidate line,
  with no raw break
  (`keep/cases/n1-nesting-refusal-real-mpm-folder-name-holds-a-line-break/result-new/stderr.txt`).
  The `cargo binstall` refusal was staged with a stand-in `cargo` and prints 12 lines on standard output
  (`keep/cases/a4-binstall-finds-no-archive/result-new-install/stdout.txt`).
  Each of these is byte-identical to the control's (`keep/notes/new-against-control-byte-comparison.txt`,
  and `cmp` on the `a3` and `a4` pairs),
  as the round's change to them is in alpha.38.
  All four were staged;
  the lock preparation made one read-only lookup request per start to `registry.npmjs.org`
  for a package name no registry holds.
- Case (b),
  the pipe case:
  the source first.
  The start-folder sweep reads the base named in `root_folder`
  (`src/shadow_identity/start_name_directory.rs` lines 412 to 457):
  the candidates are `XDG_RUNTIME_DIR` (line 444),
  `TMPDIR` (line 447),
  `$HOME/.cache` (line 450) and `/tmp` (line 453),
  each with `monochromatic-shadow-start-names-<uid>` appended (lines 69 and 457),
  and the first one `usable_root` (lines 503 to 531) accepts wins
  (made with mode `0700`,
  owned by this account,
  no group or other bits).
  `sweep_abandoned` (lines 583 to 634) takes each name that starts with `start-`,
  and `open_start_folder` (lines 672 to 737) reads the name's own record first and opens only a folder.
  A fixture `XDG_RUNTIME_DIR` this account owns with mode `0700` therefore moves the base into the fixture,
  and the script refuses to run `mkfifo` unless `realpath` of the base is under `keep/cases/`
  and its parent is that runtime folder
  (`keep/scripts/case-p1-a-named-pipe-called-like-a-start-folder.sh`).
  The positive control ran first:
  an aged real start folder in the fixture base is removed by a start of each of the three programs,
  so each sweep reads that base
  (`keep/cases/c0-the-sweep-reads-the-fixture-base-*`).
  With a pipe `start-pipe-1` and an aged folder `start-aged-1` in each base,
  each start bounded by `timeout 30` and nothing else:
  the alpha.39 program returned at once (status 0,
  0.005 seconds,
  the aged folder removed,
  the pipe still a pipe),
  and so did the previous release's (status 0,
  0.006 seconds).
  The brief expects the previous release to wait at the pipe;
  it does not,
  because the sweep's mend (`87d9c27e05`) shipped in alpha.38.
  The extra alpha.37 arm waited until `timeout` ended it (status 124,
  30.004 seconds),
  so this staging can make a program wait
  (`keep/cases/p1-a-named-pipe-called-like-a-start-folder-new`,
  `...-old`,
  `...-older`).
  Afterwards the three pipes and the three fixture bases were removed by literal path,
  `find` shows no named pipe under `keep/`,
  and `ps` shows no program of this read and no `timeout 30` process left
  (`keep/notes/pipe-case-cleanup-check.txt`).
- Case (c):
  a link named like a start folder is left alone.
  The fixture base held `start-link-1`,
  a link to a folder aged two hours that holds `keepme.txt`;
  after a start of the alpha.39 program and of the alpha.38 program the link,
  the folder and the file are all there (`state-before.txt` equals `state-after.txt`);
  the alpha.37 arm deleted `keepme.txt`,
  so the case can fail (`keep/cases/c1-a-link-named-like-a-start-folder-new`,
  `...-old`,
  `...-older`).
- Case (d):
  `--version` prints `mpm-shadow 0.2.7-alpha.39` (control `0.2.7-alpha.38`),
  and `--help` differs from the control's in one line,
  the `service-install` summary
  (`keep/notes/help-diff-previous-against-new.txt`).
- The session's case 1 in part:
  the same store's install replaces its pair and the two stores' pairs stand side by side
  (L1's `r3` and `r4`);
  the refusal for a missing farm link is checked before any file is written or removed
  (`the_service_install_verb.rs` line 125 against line 200).
- The session's case 3 in part:
  the help text names the two services the program writes today (L6).
- The session's case 4 in part.
  The hidden-process rule's code matches the README's rule apart from L4:
  a birth that cannot be read,
  a process whose start cannot be read and a boot moment that cannot be read each keep the version
  (`one_version_directories_answer.rs` lines 183 to 195),
  and a process that holds a path in the version keeps it.
  The number-order paragraph's mechanics hold:
  a name goes only when two kept names are provably newer (`the_versions_the_pass_keeps.rs` line 305),
  a pair the rule cannot place is kept with one line naming the tool and the names
  (`keep/cases/o-o2-*`,
  `o-o3-*`),
  and the two examples the README names are still ordered wrongly (L5).
  The record lines the README cites for the unit answer (8308,
  8344 to 8345,
  8357 to 8358,
  7186 to 7187) hold at the tag;
  the record changed between the tags by appended lines only.
- The section on this machine holds.
  The real unit folder holds `mpm-shadow-prune-repo.*` and `mpm-shadow-prune-global.*` with the two enable links,
  and no file with the previous release's names
  (`keep/notes/real-state-read-only-after-the-session-installed-its-units.txt`).
  The user journal shows each pass deleting exactly the entries of its dry listing:
  two for the checkout's store at 06:37:49 and four for the machine-wide store at 06:38:54,
  each `Finished` (`keep/notes/journal-of-the-two-services-read-only.txt`
  against `dry-listing-checkout-store.txt` and `dry-listing-global-store.txt` in the session's release `keep/`).
  The program was installed at 06:37:47 to 06:37:49 (launcher born 06:37:47.9,
  install log closed 06:37:49.06).
  The passes of the checkout's service at 06:39:12,
  06:47:24 and 06:54:49 are not explained by this read:
  every start of this read but the one probe named a fixture store (the `command.txt` of each case),
  and the markers its installs left are inside the fixtures.

## Not checked

- The aarch64 program was extracted and its file type read,
  but it was not run:
  this machine is x86-64.
- No test suite,
  `cargo` build or linter was run,
  so the section's 1511 of 1511 (8 skipped) is the section's own,
  the crate's own control for a failed removal was not run,
  and no build was made to show the binary of `6a372fdb37`'s comment-only change equal.
- A running user manager:
  no unit was installed,
  enabled,
  started or removed,
  and the real `systemctl` was never started.
  What a manager does with the retired path unit it still has loaded,
  and whether a pass of the retired pair and a pass of the new one meet,
  needs a manager and was not staged.
- The `cargo binstall` refusal was staged with a stand-in `cargo` that prints the report shape the crate's unit test
  quotes,
  not with the real `cargo-binstall`.
- The lock preparation's lookup text depends on the network:
  `registry.npmjs.org` answered no response within 30 seconds in all four starts of `a3` and `a3b`,
  so the lookup text may differ elsewhere and the refusal's shape does not.
- The two windows the source states and the section names as states nobody has met
  (a folder replaced by a pipe or a link between the record read and the open) need a process racing the program,
  which is a synthetic load this read may not make.
- The dry runs of the `h` and `o` cases read this account's live process table (read-only);
  a hidden process of another session that started after a fixture version's birth would keep that version,
  and trial 0 of `h` shows none did.
- The 51 merges between the release commits were not read for other packages' changes;
  only the crate's diff between the tags and the build inputs were.
- The installed `mpm-shadow` was compared by hash and not run,
  since running it would use this machine's real `HOME`.
- `crates.io` was not checked:
  an alpha label is not published there by design.
- The real `XDG_RUNTIME_DIR` start-folder base of this account was not looked at:
  every case of this read named its own fixture base.
- The hidden-process trials ran 8 times with a process of this read's own,
  which is too few to give a rate for L4;
  they show the state exists.
