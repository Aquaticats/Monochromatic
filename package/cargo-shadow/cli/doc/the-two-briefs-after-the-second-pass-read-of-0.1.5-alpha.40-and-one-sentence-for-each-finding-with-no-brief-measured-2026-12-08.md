# The briefs for releasing `cargo-shadow` again and reading it again

Status:
unapproved and non-final.
This page is the report of a read-only round,
copied into the repository by the coordinating session at 2026-12-08T04:46:05-05:00.
The round ran on the writer pool,
read the second-pass read of `0.1.5-alpha.40` against `main`,
changed no file of the repository,
and wrote two briefs.
Only the owner declares completion.

What the coordinating session did with it:

- The first brief,
  on a crate whose folder is the catalog root,
  is queued.
  The state is one a real run met:
  the session ran the installed `0.1.5-alpha.40` in a scratch repository with one crate at its top,
  and `cargo generate-lockfile` through the shim was refused.
- The second brief,
  on what a read stopped at its bound answers,
  waits for the first,
  because both change one source file.
  It holds today's answers by controls and changes neither answer,
  which stays the owner's open question.
- Every finding with no brief has one sentence and the file it belongs in.
  The session writes those sentences by hand after both briefs have merged and before the release that follows.
- The question this report drafts,
  on whether the repository-wide commands see a crate that stands at the catalog root,
  waits for the owner in `doc/handover/questions-for-the-owner.md` until the wrapper's split is finished.

## What the round said of itself

Status:
unapproved and non-final.
Written by the survey round for the task "Read the
cargo-shadow cleanup's first pass and release its next alpha" (task 804).
It read `main` at `76f7e7f956`,
built nothing,
ran no test and changed no file of the repository.
The owner declares completion.

## What this round produced

`keep/briefs.json` holds two briefs.
`keep/` also holds the coordinator's probe outputs
(which would have expired),
the transcript of the one probe this round ran,
and the code-line counts the briefs quote.

Each brief quotes the project's ban on synthetic load in its own words,
as the session's script does not add those rules to a crate round:
"Never generate synthetic host load in any session or subagent:
no `stress-ng`,
busy loops,
`--stress-count`,
or repeated full test runs;
cap the test's own container (`--cpus` sized to the test) instead."
Each also names the crate's own task names,
the private mount namespace its suite already uses,
and every file its round may not touch.

## Each brief, in two lines

1. `cargo-shadow-cli-a-crate-whose-folder-is-the-catalog-root-has-its-base-lockfile-read`
   (kind `driver-host`,
   branch type `fix`).
   One thing:
   a crate whose folder is the catalog root has its base lockfile read,
   and the line
   that names that crate root names it.
   Sized `fix with a control`,
   because a real run met it
   (the coordinator's probe of 2026-12-08T03:43 with the installed `0.1.5-alpha.40`).
   It waits for nothing.
2. `cargo-shadow-cli-a-read-stopped-at-its-bound-answers-what-the-code-answers-today`
   (kind `driver-host`,
   branch type `test`).
   One thing:
   each of the two Git calls' stopped answer is held by a control of its own,
   and a test can reach either stop without waiting out the minute the bound is.
   Sized `fix with a control`:
   the first answer has a recorded run (five stops of 2026-11-26,
   and the refused build of `doc/troubleshooting/cargo-shadow-base-lockfile-read-times-out.md`),
   and no control holds either answer.
   It waits for brief 1,
   because both change `src/git_base.rs` and `src/git_base_tests.rs`.

There is no third brief.
A third state was found on the way,
the install step's silent skip of a crate whose folder is the catalog root,
and it is one line under "Seen on the way" below,
with what `SZ2` would size it as,
because no run has met that route in that layout and the note did not name it.

## The note's pieces of work, and what became of each

Nothing of the note's work is already met by `main`.
No commit since the release `950f8c6564` touches the crate's sources,
its tests,
its README or its manifest:

```sh
git log --oneline 950f8c6564..HEAD -- package/cargo-shadow/cli/src \
  package/cargo-shadow/cli/tests package/cargo-shadow/cli/README.md package/cargo-shadow/cli/Cargo.toml
```

printed nothing,
so the second-pass read's line numbers are `main`'s.

- M-1,
  a control for each of the two calls with the bound as an argument:
  brief 2.
  Confirmed on `main`:
  the stop's arm answers `Absent` (`src/git_base.rs:279-295`),
  any failure of the second call answers `Unreadable` (`:399-409`),
  the bound is the constant (`:263`,
  `:373`,
  60 seconds at `src/git_refs_environment.rs:127`),
  `git_lock_reader_at` takes no bound (`:231-234`),
  and `rg --line-number 'treated as absent at the base' package/cargo-shadow/cli/src package/cargo-shadow/cli/tests`
  answers only `src/git_base.rs:291` and `:406`,
  both in the crate's own code.
  So no test holds either answer,
  as the read said.
- The catalog-root defect the same probe met:
  brief 1.
  Confirmed on `main` with file and line in the brief's "What this is",
  and reproduced at the level of Git by this round's own probe
  (`keep/my-probe-of-the-git-path-spellings-2026-12-08.md`):
  `git ls-tree <commit> -- /Cargo.lock` ends 128,
  and `Cargo.lock`,
  `./Cargo.lock`,
  `.//Cargo.lock` all end 0 with an entry and end 0 with no output when the base holds none.
- L-10,
  the TLS library of the registry client:
  no brief,
  one stated sentence.
  The cheapest control of that state would construct the real client against a server the test trusts,
  and this crate has no dependency that can serve TLS or mint a certificate (`Cargo.toml`'s
  `[dev-dependencies]` are `tempfile` and `rustix`;
  the URLs are constants at `src/registry.rs:173`,
  `:176` and `:221`),
  so such a control changes `Cargo.toml` and `Cargo.lock`,
  and the briefs of this round may change neither.
  By itself the state is a gap no run has met:
  the handshake worked at 2026-12-08T03:43 in the coordinator's probe.
  The sentence belongs in the doc of `UreqFetcher::new` (`src/http.rs:213-232`):
  "No control constructs this client:
  `ureq` 3.6.0 defaults its `rustls` provider to `aws-lc-rs`,
  the crate sets no provider,
  and the one observed handshake with crates.io is the 0.1.5-alpha.40 release's probe of 2026-12-08T03:43."
  The first clause rests on the change log the read of alpha.40 quotes,
  and the round that writes the sentence checks it against the installed `ureq`.
  It is not mended by brief 1 or 2,
  which change neither the client nor a network call.
- L-1,
  no control asserts the lead `cargo-shadow: ` on the unreadable-base line:
  not mended by either brief.
  Stated and left.
  The sentence belongs beside `assert_base_read_refusal`
  (`src/install_tests.rs:913-928`):
  "The three controls of this line assert the crate root,
  `could not be read` and the policy clause,
  and none asserts the lead `cargo-shadow: ` or the sentence that points at the warning above,
  so either could be lost with every control green."
  No run has met a state where it matters,
  and the first words of the line still name the lockfile.
- L-2,
  the local route's control reaches no restore with anything to put back:
  not mended by either brief.
  Stated and left.
  The sentence belongs beside that control
  (`src/install_tests.rs:956-983`):
  "This fixture's lockfile already satisfies its manifests,
  so the restore runs with nothing to put back;
  the state that reaches it with something to put back is a stale lockfile,
  `trustLockfile = true`,
  no remembered pass and an unreadable base."
  No run has met an unreadable base outside a stand-in `git`,
  and nothing is lost.
- L-3,
  "no version new since the base was checked" is imprecise for one local state:
  not mended by either brief.
  Stated and left.
  The sentence belongs beside the local route's line
  (`src/install_stale_roots.rs:547-549`):
  "On the local route with a stale lockfile the offline
  update's newly locked versions were judged against the same policy at
  `src/install_stale_roots.rs:514` before this line prints."
- L-4,
  the docs of the consequence leave out `cargo update` under the shim and the local `cargo-shadow install`:
  not mended by either brief.
  Stated and left.
  The sentence belongs in the README's list of failures (`package/cargo-shadow/cli/README.md:645-652`) and in the two
  copies of that paragraph (`src/git_base.rs:200-206`,
  `src/verify.rs:474-482`):
  "Under the shim `cargo update` and `cargo generate-lockfile` take the update route and end `1` on this line,
  and `cargo-shadow install` ends `1` on it,
  so `--locked` is added only where the install step feeds a cargo command that resolves dependencies."
  No run has met it and the line a person reads is not wrong.
- L-5,
  "for trust" where the code also checks release age:
  not mended by either brief.
  Stated and left.
  The sentence belongs in `src/verify.rs:466-469` and at `package/cargo-shadow/cli/README.md:629-630`:
  "`verify_added_since_base_outcome` calls `check_policy`,
  which runs the release-age check as well as the trust check,
  so the versions new since the base are judged by both,
  as the line merged in `c4988cd448` says."
  Wording only.
- L-6,
  four test docs headed `Issue 6555:` read as if the state were fixed:
  not mended by either brief.
  Stated and left.
  The sentence belongs at `src/install_tests.rs:930-932`:
  "This holds for `Unreadable`;
  a read that stopped at its bound still answers `Absent` and still checks every version,
  which the owner has not decided yet."
  The same sentence belongs at `src/update_tests.rs:2312-2314` and `src/verify_tests.rs:245-249`.
- L-7,
  the README does not say that widening on the local route may write `Cargo.lock`:
  not mended by either brief.
  Stated and left.
  The sentence belongs at `package/cargo-shadow/cli/README.md:640-644`:
  "On the local install route this widening judges every locked version and may move a refused one to an older release,
  which writes `Cargo.lock`;
  the frozen install writes nothing."
  The record shows no run that met it,
  and Git restores the file.
- L-8,
  the quoted `git show` needs a work tree and the warning names no folder:
  not mended by either brief.
  Stated and left.
  The sentence belongs beside the reader's own doc
  (`src/git_base.rs:246-248`):
  "`./` makes both calls read the path from the catalog root,
  which is a work tree,
  so a quoted command is right only from that folder,
  and the warning does not name it."
  No run has met it:
  a catalog root holds `rust-catalog.toml` on disk,
  so it is inside a work tree.
- L-9,
  the glibc sentence's control can drift:
  not mended by either brief.
  Stated and left.
  The sentence belongs in that control's own header
  (`package/mpm-shadow/cli/tests/the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs:1-30`):
  "This control asks once whether the whole build matrix holds `ubuntu-24.04` and looks for
  `-musl` only before a job's `runs-on:` line,
  skips a README that is not there,
  and lives in `mpm-shadow`,
  so `cargo-shadow`'s own test task never runs it."
  The sentence it holds is true today (`.github/workflows/cargo-publish.yml:3106-3109` names `ubuntu-24.04`,
  `ubuntu-24.04-arm` and no `musl` target).

A state met on the way,
which is not briefed.
The install step drops a crate whose folder is the
catalog root before it reads anything (`src/install_step.rs:339-350`,
`:503-513`),
and `preflight_of` maps that skip to "run the command" with no line (`src/shadow_step.rs:894`),
so in that layout `cargo build` gets no check and no word.
It is not among the states the note or its issue names,
and no run has met that route there (the note's probe ran `cargo generate-lockfile`,
which takes the update route),
so by the round's own rule it gets one line under "Seen on the way" and no brief.
A session that wants to size it:
`SZ2` would give it the cheapest change that makes it safe (answer `.` for a crate root that is the catalog root,
in `relative_crate_dir`,
so the step reads and compares instead of skipping) and one control in `src/install_step_tests.rs`,
which is what this round would have written as a brief;
the sentence for that is under "Seen on the way".

## not_briefed

Each of these gets one stated sentence and no brief:
no run has met its state and nothing is lost when it is met.
The sentence and its home are given beside each.

- L-10,
  the registry client's TLS library:
  the sentence in `src/http.rs:213-232`,
  because the cheapest control needs a dependency this crate does not have.
- L-1,
  no control asserts the lead on the unreadable-base line:
  beside `src/install_tests.rs:913-928`.
- L-2,
  the local route's restore has nothing to put back:
  beside `src/install_tests.rs:956-983`.
- L-3,
  "no version new since the base was checked" on one local state:
  beside `src/install_stale_roots.rs:547-549`.
- L-4,
  the consequence leaves out `cargo update` and the local `cargo-shadow install`:
  in `package/cargo-shadow/cli/README.md:645-652`,
  `src/git_base.rs:200-206` and `src/verify.rs:474-482`.
- L-5,
  "for trust" where release age is checked too:
  in `src/verify.rs:466-469` and `package/cargo-shadow/cli/README.md:629-630`.
- L-6,
  four `Issue 6555:` test docs read as if the state were fixed:
  in `src/install_tests.rs:930-932`,
  `src/update_tests.rs:2312-2314` and `src/verify_tests.rs:245-249`.
- L-7,
  the README does not say widening may write `Cargo.lock` on the local route:
  in `package/cargo-shadow/cli/README.md:640-644`.
- L-8,
  the quoted `git show` needs a work tree and the warning names no folder:
  beside `src/git_base.rs:246-248`.
- L-9,
  the glibc control's drift:
  in that control's own header,
  `package/mpm-shadow/cli/tests/the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs:1-30`.

Two more are not this round's to brief:
the release `0.1.5-alpha.41` and the read after it are the coordinating session's own steps,
after these two briefs merge;
nothing the note lists is already met by `main`;
and the install step's skip is under "Seen on the way",
not here,
because it is a state found on the way and not one the note names.

## A question this report drafts, and no brief for it

The repository-wide commands do not see a crate whose folder is the catalog root:
`locked_crate_dirs` walks `package/` two and three folders deep (`src/crates.rs:77-80`,
`:252-283`) and the README says so (`package/cargo-shadow/cli/README.md:607-610`).
So `cargo-shadow install`,
`cargo-shadow update` and `cargo-shadow verify` find no crate root at all in a repository with one crate at its top,
and nothing says so.
The briefs mend the shim's routes for that layout,
not these commands,
because widening them would undo a documented scope
and a scope is the owner's to set.

- Option 1 (recommended):
  the commands take the catalog root itself as a crate root when it holds a `Cargo.toml` and a `Cargo.lock`.
  How it works:
  one more candidate,
  at depth zero,
  with the crate dir spelled `.`;
  the README's sentence gains the catalog root and the stamp and journal
  name it as the shim's own install step would (`.`).
  What it gives up:
  the commands' notion of a first-party crate
  grows from this repository's own layout to any repository the tool is installed in.
- Option 2:
  the documented scope stays,
  and the README says in one sentence that a repository
  whose crate is the catalog root is checked by the shim's install step only.
  How it works:
  no code change,
  one README sentence.
  What it gives up:
  a person with a single crate gets no whole-repository verb,
  which is most of what `cargo-shadow install` and `update` are for.

Ranking:
option 1,
then option 2.
Option 1 over option 2:
both leave the shim's check in place,
and option 1 also makes the three commands work in the layout where they find nothing today;
option 2 is one sentence and costs a person the commands.
Nobody has met either state,
so no brief follows from the question.

## Every recorded decision quoted, with its path and lines

- `doc/decision/rust-dependency-catalog.md:79-88`,
  "The update lives in the cargo shadow,
  `package/cargo-shadow/cli` ... and runs an install step before every cargo command that
  resolves dependencies (the `verifyDepsBeforeRun: install` counterpart)":
  the state the install step skips today,
  and the one line under "Seen on the way".
- `doc/decision/rust-dependency-catalog.md:109` and `:113`,
  "the CI check covers only registry
  versions that no `Cargo.lock` held at a base revision" and "so committed lockfiles are part of the trusted base":
  the comparison whose base read brief 1 mends.
- `doc/decision/rust-dependency-catalog.md:29`,
  "`rust-catalog.toml` at the repository root":
  the file whose folder is the catalog root in both briefs.
- `package/cargo-shadow/cli/README.md:639`,
  "A lockfile that did not exist at the base counts as new in full":
  the answer brief 1 makes reachable.
- `package/cargo-shadow/cli/README.md:640-652`,
  the two stopped answers and the unreadable base:
  what brief 2 holds by control.
- `package/cargo-shadow/cli/README.md:607-610`,
  "The crate roots those commands work on are the folders exactly two and three levels below `package/`":
  the scope the drafted question is about.
- `package/cargo-shadow/cli/README.md:4417`,
  "`tests/shim.rs` starts the built binary as `cargo` against a fake cargo":
  how brief 1 reproduces the probe.
- `AGENTS.md:1324-1329` (rule `DGT`),
  "User-facing diagnostics:
  name the affected input and calls plainly":
  the line brief 1 mends for an empty crate root.
- `AGENTS.md:240-243` (rule `WDQ`),
  "Wondering whether something we control is a defect?
  It is:
  fix it":
  why the install step's skip is named at all.
- `AGENTS.md:1686-1693` (rule `GFP`),
  "A guard test proves nothing until shown to fail":
  how brief 2 shows its two controls hold.
- `doc/handover/questions-for-the-owner.md:68-73`,
  what a read stopped at its bound answers,
  "The options are the third question of `doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md`":
  the owner's open question,
  which no brief answers.
- `doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md:1292-1375`,
  "Question 3:
  what should a stopped call lead to?",
  with its three options "Refuse both",
  "Refuse only the lockfile read" and "Leave it as it is",
  ranked in that order:
  the same question,
  in its options.
- `monochromatic-lint.config.jsonc:21-24` (`rust/max-lines`,
  300,
  error) and `:165-196` (the `rust-exemptions` block):
  the size budget the briefs quote.

## Where a record is older than the code it speaks of

- `doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md`,
  "What follows each stop" (around its lines 730 to 760),
  says "Every other failure of that read,
  a signalled Git,
  a non-zero status,
  a refused route,
  is read as an absent lockfile with no warning at all".
  That was true before `fcd7e68c1c` (2026-12-07T20:18:59-05:00),
  which made every other failure `Unreadable` with a line.
  `doc/handover/questions-for-the-owner.md:73` already names the update as owed.
  No brief of this round undoes the newer code;
  brief 2 keeps its answers.
- The same page cites `package/cargo-shadow/cli/src/git_base.rs:166`,
  `:208` and `:216` for sentences that stand at other lines today:
  `:166` is a line of `LockBaseRead`'s doc,
  `:208` is the enum's closing brace,
  and `:216` is a doc line of `git_lock_reader_at`.
  The page was last changed by `a88feb9daa` and the crate by the releases after it.
  Nothing this round writes depends on the page's line numbers.

## What a second pass changed in this round's own work

After the two briefs were written,
an advisor model of another vendor read this round's
conversation (not the files) and answered four questions about them.
Three of its findings were right and were mended here,
and one was answered rather than mended:

- It found that brief 1's control for a base that holds the lockfile would be green today,
  not red:
  `git show <commit>:.//Cargo.lock` answers status 0 when the lockfile is committed (this round's own probe shows it).
  The brief now says so and asks for a plant instead of a red.
- It found that brief 1's control name fixed the `.` spelling as a requirement,
  and that brief 2's "one thing" made the bound-as-argument the requirement rather than the reachable stop.
  Both are now worded as what the project decides (a named crate root,
  a reachable stop) with the mechanism offered as a suggestion.
- It found that the install step's silent skip,
  which was brief 3 of this round's first draft,
  is a state found on the way and not one the note or its issue names.
  The brief was dropped and the state is one line under "Seen on the way",
  with what `SZ2` would size it as,
  so the session decides whether it becomes a round.
- It asked whether any brief's `files` list misses a file its task needs,
  and found none,
  and whether the `waits_for` order covers every shared file,
  which it does (brief 2 waits for brief 1 on `src/git_base.rs` and `src/git_base_tests.rs`).

This pass is not an independent review:
it read this round's own account of the files and ran nothing.

## What I could not judge by reading

- Whether brief 1's controls pass once written.
  I read the fixture helpers the brief points at
  and probed Git's own answers,
  and I ran no test.
- Whether brief 1 can reproduce the probe with a build of its own.
  The rules file says a program built in a worktree has no rule in this machine's application firewall;
  `/var/log/opensnitchd.log` holds no `cargo-shadow` line at all (the file is 3884 bytes and the last entry is
  2026-12-07T11:52:12),
  so a fresh build's first connection is the state the log's other entries describe,
  a saved `deny` for that path.
  The brief asks the round to keep the refusal and let the controls be the evidence.
- Whether brief 2's `ls-tree` stand-in reaches the stop as written:
  it needs a stand-in that answers `show` and not `ls-tree`,
  and I did not build one.
- Whether the install step's skip could be mended as cheaply as this report says:
  it needs a control in `src/install_step_tests.rs` that counts a base read,
  and I read `src/install_stale_roots.rs:474-566` and `src/install_step.rs:475-560` and ran nothing.
- L-9's control:
  I read its header (`the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs:1-30`)
  and the read's account of it,
  not the whole 289 lines,
  so the sentence I state rests on those two.
- The one walk over the remote refs answers `package/cargo-shadow/cli` with 32 non-merge commits
  and none of them touches any file the two briefs name
  (`git log --remotes --not origin/main --no-merges --format='%h %D %s' -- <path>` printed
  nothing for each of the eight files).
  I did not read those 32 commits,
  only their paths.
- Whether a round's `mise run //package/cargo-shadow/cli:test` needs the network:
  the crate's own dependencies are in this machine's cargo home,
  and I ran no build to find out.

## The machine and this round's own state

- Among the commands this round ran were `git`,
  `rg`,
  `grep`,
  `awk`,
  `sed`,
  `ls`,
  `wc`,
  `cat`,
  `cp`,
  `mkdir`,
  `chmod`,
  `date`,
  `ps`,
  `python3`,
  `gh issue view`,
  `gh issue list` and `systemctl --user list-units`.
  It ran no build,
  no test,
  no container,
  no linter and no `mise` task.
- One probe ran,
  on a throwaway repository under this round's scratch folder,
  with its own `HOME` and `XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS` unset.
  Its transcript is `keep/my-probe-of-the-git-path-spellings-2026-12-08.md`.
  It changed nothing outside that folder.
- No process,
  unit,
  container or guest of this round is left running.
  This round started no `systemd-run` unit,
  no container and no guest,
  and installed,
  enabled,
  masked or removed nothing.
- Two commands of mine were refused by this repository's guards,
  and I did not route around either:
  a deletion written as `rm -rf "$S/probe"` inside a shell was refused because every
  deletion path is written literally,
  so the literal path was used;
  and a `git commit` in the probe repository was told to name a pathspec,
  so it ran with `--no-only`.
- The application firewall asked nothing and refused nothing this round.
  `systemctl` was called twice,
  with `--user`,
  `--no-ask-password` and `list-units`,
  and `systemd-run` not at all.

## Seen on the way

- The install step skips a crate whose folder is the catalog root before it reads anything
  (`src/install_step.rs:339-350` and `:503-513`,
  whose `Skipped` `src/shadow_step.rs:894` turns into "run the command" with no line),
  so in that layout `cargo build` gets no check and no word where `cargo update` is refused by brief 1's defect.
  One line and no brief:
  it is not a state the note or its issue names,
  and no run has met that route there.
  Sized by `SZ2` it would be the cheapest change that makes it safe and one control,
  and the report paragraph above says what that change and control are.
- `git` refuses a call made from a folder below the repository's top on this machine (the
  wrapper's `require-root` policy,
  met by this round's probe and quoted in `keep/my-probe-of-the-git-path-spellings-2026-12-08.md`),
  which is why the crate's own controls read a catalog root below the top with a link to the system's Git first on the
  child's search path (`src/git_base_tests.rs:332-395`).
  It is the read's L-8 and no brief of this round asks a round to change it.
- `cargo-shadow install`,
  `update` and `verify` find no crate root in a repository whose crate is the catalog root,
  and print nothing about it:
  the drafted question above,
  and no brief.
