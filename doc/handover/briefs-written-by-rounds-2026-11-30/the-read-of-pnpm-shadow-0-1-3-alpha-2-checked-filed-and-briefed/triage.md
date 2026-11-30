# The nineteen findings of the read of `pnpm-shadow` `0.1.3-alpha.2`: checked, filed, and a brief for each piece of work

Unapproved and non-final:
the owner declares completion.

Status:
every finding of the read was checked against `main` in this round's worktree,
sixteen issues were filed,
and ten briefs were written for the pieces of work those findings make.
Nothing in the repository's code,
its tests,
its lint configuration or its release path was changed by this round.

Checked against `main` at `f3a0686461`
(`git log -1 --format='%H %cI' origin/main` when the round began,
2026-11-30T09:24:21-05:00 on the clock);
`git diff --stat ac73325ea6 f3a0686461 -- package/pnpm-shadow/` answers nothing,
so the worktree's `package/pnpm-shadow` is the crate the release commit `ac73325ea6` holds.

`origin/main` moved twice while the round ran and was merged at the end;
the merge commit is the one named in the commit that carries this folder.
After the merge,
`git diff --stat f3a0686461 HEAD -- package/pnpm-shadow/` still answers nothing,
so every line these verdicts cite stands at the same number,
and each one was read again against the merged tree.
The one main-side change this folder had to follow was the rename of the brief files' processor field,
made on `main` in `b17145d1d6` because a line opening with the old three letters is a reserved rule code:
every brief here carries `PROCESSOR:`.

## How each finding was checked

The read itself lies in the scratch folder of the round that made it,
which expires a day after its last change,
and is not cited as evidence here;
its evidence folder,
`keep/evidence/`,
was read where a capture settled what a sentence said,
and the issue bodies quote only what was checked against `main` here.

Each finding was checked two ways:

- by reading the lines it cites in the worktree's own copy,
  and
- by one command where one settled it:
  the installed `0.1.3-alpha.2` program the toolchain holds under the account's data folder,
  whose sha256 is `cb3c2e54908c7c305762e69c4bfaca270d2d211cba506c71b6336d22fd23d515`,
  the digest the read measured for the published archive,
  run in a fixture under this round's scratch folder with its own `HOME`,
  a `PATH` built for it and `DBUS_SESSION_BUS_ADDRESS` unset,
  inside `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
  `CPUQuota`,
  `TasksMax`,
  `IOWeight=1` and `RuntimeMaxSec`.
  The stand-ins were shell scripts,
  `true`,
  a compiled eight-line C program that prints `argv[0]`,
  and,
  for finding 1,
  the published `0.1.2` archive whose sha256 checked against that release's `sha256sums.txt`.

No test suite ran,
nothing was built,
and no `mise` task of the packages in question ran.
Two findings needed a compiled stand-in and one a downloaded older release;
both are named in their sections.
The `pandoc` render and the repository linter were run on the files this round wrote.

## The verdicts, in one list

- Finding 1:
  holds,
  issue 6750,
  brief `6750`.
- Finding 2:
  holds,
  issue 6751,
  brief `6751`.
- Finding 3:
  holds,
  issue 6752,
  brief `6751`.
- Finding 4:
  holds,
  issue 6753,
  brief `6753`.
- Finding 5:
  holds,
  issue 6754,
  brief `6751`.
- Finding 6:
  holds,
  issue 6755,
  brief `6753`.
- Finding 7:
  holds,
  issue 6764,
  brief `6753`.
- Finding 8:
  holds,
  issue 6756,
  brief `6756`.
- Finding 9:
  holds,
  issue 6765,
  brief `6756`.
- Finding 10:
  holds,
  issue 6766,
  brief `6766`.
- Finding 11:
  holds,
  issue 6767,
  brief `6766`.
- Finding 12:
  holds,
  issue 6759,
  brief `6753`.
- Finding 13:
  holds,
  issue 6757,
  brief `6757`.
- Finding 14:
  holds,
  issue 6758,
  brief `6758`.
- Finding 15:
  holds,
  issue 6760,
  brief `6760`.
- Finding 16:
  holds,
  issue 6761,
  brief `6760`.
- Finding 17:
  holds,
  issue 6762,
  brief `6760`.
- Finding 18:
  holds for the tag and not for the prerelease half,
  issue 6763,
  brief `6763`.
- Finding 19:
  holds,
  issue 6768,
  brief `6768`.

No finding was already filed:
`gh issue list --search '<words> in:title,body' --state all` was run for each subject
(`pnpm-shadow`,
`search-shadow`,
`shadow identity`,
`non-UTF-8 PATH`,
`refused start`,
`VetRefusal`,
`arrival marker`,
`is_same_file`,
`launch record relative`,
`release tag prerelease`),
and the nearest answers were #6609 and #6606,
both closed and both about the four copies and `mpm-shadow`'s refusal,
which finding 16 cites rather than repeats.

## Finding 1 (Medium, holds): a published `0.1.2` copy ends every pnpm verb at status 2

Issue 6750.
Brief `6750-an-older-shadow-cannot-lead-back-to-the-shadow.brief.txt`.

What showed it:
the published `0.1.2` archive,
unpacked,
on `PATH` second to this shadow's link,
with a stand-in `pnpm` behind it;
`pnpm list` printed the arrival-stop line and exited 2,
the stand-in never ran,
and `pnpm --version` reached the stand-in in three hops and printed three notice lines,
the middle one naming `0.1.2` shadowing the `0.1.3-alpha.2` link.
`readelf -S -W` finds no `.monochromatic_shadow_identity` section in that binary,
and it is the section the identity skip reads
(`package/pnpm-shadow/cli/src/shadow_identity/elf_section.rs:91`);
the guard the instance hands on carries only the path it chose
(`package/pnpm-shadow/cli/src/shim.rs:333` to `349`),
never its own,
so the older release's lookup finds the link again and this shadow stops on arrival
(`package/pnpm-shadow/cli/src/shim.rs:275`).
With the older copy first and this shadow second,
the stand-in runs,
so the state needs this shadow's link ahead of the older copy.
`0.1.2`'s own source tree at its tag holds no identity module at all
(`git ls-tree -r --name-only monochromatic-pnpm-shadow-v0.1.2 -- package/pnpm-shadow/cli/src`),
and the identity text arrived in `60c11621d4` (2026-11-07T14:36:51-05:00),
after that release was cut.

## Finding 2 (Medium, holds): a `PATH` that is not valid UTF-8 reports no pnpm found, with status 127

Issue 6751.
Brief `6751-the-lookup-finds-what-the-system-finds.brief.txt`.

What showed it:
a `PATH` built by `python3` with one entry whose name holds the bytes `\xff\xfe` and a stand-in `pnpm` after it;
through the shadow,
`list` and `--version` both printed `pnpm-shadow: no real pnpm found on PATH` and exited 127,
while the same `PATH` without the shadow ran the stand-in (exit 0).
`package/pnpm-shadow/cli/src/shim.rs:318` reads `PATH` with `env::var`,
which answers `Err` for such a value,
and `find_in_path` takes `&str` (`src/real_binary.rs:108`).
The read recorded that this file system refused a folder name that is not valid UTF-8;
this check found it does not:
the fixture holds such a folder,
and the answer is the same.

## Finding 3 (Medium, holds): a `pnpm` executable only for another class stops the call at 126

Issue 6752.
Brief `6751-the-lookup-finds-what-the-system-finds.brief.txt`.

What showed it:
a file named `pnpm` of mode 0010,
owned by the calling account,
first on `PATH`,
with a stand-in after it;
through the shadow,
`list` and `--version` printed
`pnpm-shadow: could not start <that file>: Permission denied (os error 13)` and exited 126,
while `env`'s own search over the same `PATH` skipped it and ran the stand-in.
The test is `mode & 0o111` (`package/pnpm-shadow/cli/src/real_binary.rs:74` to `83`,
used at `:119`),
which asks whether any execute bit is set,
not whether this caller may execute the file.

## Finding 4 (Medium, holds): a missing interpreter is reported as a missing file

Issue 6753.
Brief `6753-every-refused-start-says-what-to-do.brief.txt`.

What showed it:
a 45-byte script named `pnpm`,
mode 0755,
whose first line names `/nonexistent/interpreter`,
with a stand-in after it on `PATH`;
both start paths printed
`pnpm-shadow: could not start <that script>: No such file or directory (os error 2)` and exited 126,
bash's own search ran the stand-in,
and bash names the interpreter when it is what a script cannot reach.
`execve` answers `ENOENT` for both cases and the line is one format
(`package/pnpm-shadow/cli/src/refused_start.rs:40` to `48`,
printed at `src/shim.rs:373` and `:411`);
the kind that would tell the cases apart is kept by `into_error` (`:62`) and read by nothing.

## Finding 5 (Low, holds): the not-found line names no entry it passed over

Issue 6754.
Brief `6751-the-lookup-finds-what-the-system-finds.brief.txt`.

What showed it:
three fixtures with an entry named `pnpm` that is a dangling link,
a folder,
and a file of mode 0644;
each printed `pnpm-shadow: no real pnpm found on PATH` and exited 127.
The lookup keeps nothing of what it passed over
(`package/pnpm-shadow/cli/src/real_binary.rs:113` to `141`),
and the one line is `src/shim.rs:324`.

## Finding 6 (Low, holds): a refused start offers no remedy and no word about the status

Issue 6755.
Brief `6753-every-refused-start-says-what-to-do.brief.txt`.

What showed it:
the lines for mode 0010,
a file held open for writing and a script with a missing interpreter,
all collected in findings 3 and 4,
each ending at 126 with the system's words only;
`describe_refused_start` is one format with no arm per kind
(`package/pnpm-shadow/cli/src/refused_start.rs:40` to `48`),
while `Vetted::command`'s doc says the kind is kept so an arm can be chosen by it
(`src/shadow_identity/vetted_program.rs:70` to `75`),
and `mpm-shadow` prints a cause and a `what to do:` line for the same events
(`package/mpm-shadow/cli/src/toolchain/launcher/starting_it.rs:308` to `332`).

## Finding 7 (Low, holds): the double-open arm names the program twice

Issue 6764.
Brief `6753-every-refused-start-says-what-to-do.brief.txt`.

What showed it:
the two format strings.
`package/pnpm-shadow/cli/src/shadow_identity/vetted_program.rs:151` to `158` embeds `program.display()` in the cause,
and `describe_refused_start` (`package/pnpm-shadow/cli/src/refused_start.rs:40` to `48`) prefixes the same path again,
against the module's own sentence at `refused_start.rs:10`.
The read's capture holds that line
(`keep/evidence/01b-refusal-line-alpha1-vs-alpha2.txt`,
`03c-refused-start-injected.txt`),
and it reads
`could not start P: P cannot be opened (Permission denied (os error 13); by path only: Permission denied (os error 13))`,
word for word the same in `0.1.3-alpha.1` and `0.1.3-alpha.2`.
This round did not reproduce it:
the state needs the check's own second open to fail,
which the read produced by fault injection.

## Finding 8 (Low, holds): no test reads a refused start's line or status, and the kept kind has no reader

Issue 6756.
Brief `6756-refusal-arms-held-by-tests-that-read-the-built-program.brief.txt`.

What showed it:
`rg -n "126|EXEC_FAILED_EXIT_CODE" package/pnpm-shadow/cli/tests package/pnpm-shadow/cli/src/*_tests.rs`
answers nothing;
`refused_start_tests.rs:30` to `81` calls the formatter to build its expectation;
`shim_tests.rs:75` asserts `is_err()` only;
`rg -n "into_error" package/pnpm-shadow/cli` answers the declaration,
the import and one production call,
and no test;
and no test names the hop-limit branch,
which is `src/shim.rs:299` to `305`.

## Finding 9 (Low, holds): a comment names the wrong state as the commonest refusal

Issue 6765.
Brief `6756-refusal-arms-held-by-tests-that-read-the-built-program.brief.txt`.

What showed it:
`package/pnpm-shadow/cli/src/refused_start_tests.rs:70` says "This is the commonest refusal:
an install or an upgrade moved the program aside,
and the next start finds nothing",
and the three fixtures of finding 5,
where the program is moved aside,
each ended at status 127 through the lookup
(`src/shim.rs:324`) and never reached that arm.

## Finding 10 (Low, holds): the arrival-stop line names identities, not the program

Issue 6766.
Brief `6766-the-arrival-stop-names-its-program.brief.txt`.

What showed it:
two different states printed one and the same line and exited 2:
an execute-only copy of this program second on `PATH` (finding 11's fixture),
and a wrapper script that narrows `PATH` and execs `pnpm` by name onto this shadow's link.
With the same crate and version on both sides of the line it reads as a self-start.
The line is `package/pnpm-shadow/cli/src/shadow_identity/arrival_marker.rs:174` to `186`.

## Finding 11 (Low, holds): an execute-only copy of a shadow ends every call behind it at status 2

Issue 6767.
Brief `6766-the-arrival-stop-names-its-program.brief.txt`.

What showed it:
a copy of the installed program of mode 0100,
second on a `PATH` whose first entry is this shadow's link and whose third is a stand-in;
both start paths printed the arrival line and exited 2,
the stand-in never ran,
and the same `PATH` without the copy ran the stand-in.
The identity of such a file cannot be read,
so `shadow_behind` answers nothing
(`package/pnpm-shadow/cli/src/shadow_identity/launcher_chain.rs:70` to `71`,
`src/shadow_identity/elf_section.rs:91`),
the lookup gets no verdict (`src/real_binary.rs:134`),
and `vet` opens it by `O_PATH` and starts it by its path
(`src/shadow_identity/vetted_program.rs:136` to `166`,
`:207` to `219`).
This crate's README never says the state exists;
the rule is written in `package/search-shadow/cli/README.md:135` to `137`,
which this README points to without repeating.

## Finding 12 (Low, holds): a file with no interpreter line runs on one path and is refused on the other

Issue 6759.
Brief `6753-every-refused-start-says-what-to-do.brief.txt`.

What showed it:
an empty file of mode 0755 named `pnpm`,
first on `PATH` after this shadow's link;
`pnpm list` exited 0 and printed nothing,
and `pnpm --version` printed `pnpm-shadow: could not start <that file>: Exec format error (os error 8)` and exited 126.
The exec path is `command.exec()` (`package/pnpm-shadow/cli/src/shim.rs:372`) and the waiting path is `command.status()`
(`src/shim.rs:196`),
and the first falls back to `/bin/sh` on `ENOEXEC`.

## Finding 13 (Low, holds): the README never says what a call receives

Issue 6757.
Brief `6757-readme-says-what-a-pnpm-call-receives.brief.txt`.

What showed it:
a stand-in `pnpm` that prints the two variables and its child's copy,
run through the shadow and through a control with no shadow:
through the shadow both are set and both reach the child,
and nothing was stripped;
and a compiled 16,000-byte stand-in printed its absolute path as `argv[0]` through the shadow
and `pnpm` through the control.
The README names each variable once,
in two separate sections (`README.md:187`,
`:217`),
and never says what a program receives.

## Finding 14 (Low, holds): four records are stale

Issue 6758.
Brief `6758-four-stale-records-named-for-what-they-are.brief.txt`.

What showed it:
the four quotations,
read in the worktree:
`README.md:238` opens "Measured on 2026-11-01 on this repository",
`README.md:240` and `src/verb.rs:35` and `:101` name `pnpm 12.16.1`,
`Cargo.toml:62` names `src/shadow_identity.rs` where the reader is `src/shadow_identity/launcher_chain.rs`,
and `mise.toml:2` and `:6` say they build the `mpm-shadow` binary;
and `mise exec -- pnpm --version` in the worktree printed `12.23.0`,
the installed shadow naming itself `0.1.3-alpha.2` on the next line.
The read measured no cost and neither did this round.

## Finding 15 (Low, holds): `is_same_file` has no caller among shipped code

Issue 6760.
Brief `6760-one-shared-rule-used-and-compared-in-four-crates.brief.txt`.

What showed it:
`rg -n "is_same_file" package/pnpm-shadow/cli` answers,
outside tests,
the function's own doc line and declaration (`src/shadow_identity/same_file.rs:18`,
`:21`) and its re-export (`src/shadow_identity.rs:106`);
the remaining answers are one test's import and three assertions (`src/shadow_identity_tests.rs:605` to `607`).
The file is one of the nine the four crates carry,
so it exists four times.

## Finding 16 (Low, holds): `cargo-shadow` does not start through the shared check

Issue 6761.
Brief `6760-one-shared-rule-used-and-compared-in-four-crates.brief.txt`.

What showed it:
`package/cargo-shadow/cli/src/real_binary.rs:296` declares `pub fn vet(program: &Path) -> Result<Vetted, String>`,
and production calls it at `src/shim.rs:204` and `:373` and at `src/cargo_run.rs:182`,
while the crate's copy of the shared check
(`src/shadow_identity/vetted_program.rs:136`) is used only by its own tests;
its refusal line is `eprintln!("cargo-shadow: {reason}")`,
where `pnpm-shadow` and `search-shadow` print through
`describe_refused_start` (`package/pnpm-shadow/cli/src/refused_start.rs:40`,
`package/search-shadow/cli/src/refused_start.rs:40`).
The read named commit `1c7203a659` as what this state contradicts,
a commit whose subject runs "every shadow crate judges and refuses a start the same way".

## Finding 17 (Low, holds): the copies test never compares `search-shadow`

Issue 6762.
Brief `6760-one-shared-rule-used-and-compared-in-four-crates.brief.txt`.

What showed it:
`package/pnpm-shadow/cli/tests/shadow_identity_copies.rs:40` lists `["cargo-shadow", "mpm-shadow", "pnpm-shadow"]`,
so this crate's copy compares the crate with itself and with two others,
and the README states the effect (`README.md:177` to `182`).

## Finding 18 (Low, holds for the tag): the tag names a merge commit

Issue 6763.
Brief `6763-a-release-tag-names-the-commit-that-put-it-on-main.brief.txt`.

What showed it:
`gh release view monochromatic-pnpm-shadow-v0.1.3-alpha.2` answers
`"target":"2028f91a694d6c88256d76ae38edf1d11199101e"`,
`git rev-list -n 1` on the tag answers the same commit,
and `git log --format='%H %p %cI'` shows it is a merge whose first parent is the release commit `ac73325ea6`
and whose other branch is the planning-documents branch,
six seconds after the release commit;
`git diff --stat ac73325ea6 2028f91a69 -- package/pnpm-shadow/` answers nothing.
The previous release's tag names its release commit `1eb57682c6`.
The workflow passes `${{ github.sha }}` (`SHA: ${{ github.sha }}` at `.github/workflows/cargo-publish.yml:2119`,
used by `gh release create ... --target "$SHA"` in the same job's `ps-create-release`),
the commit the publish run was dispatched on,
and `doc/decision/releases-run-in-ci.md` does not decide which commit a tag names.

The finding's second half does not hold:
that alpha releases are not flagged prereleases is the recorded convention,
with its reason,
at `package/crate-release/cli/README.md:156` to `:160`
(the `@latest` resolution of `mpm-shadow` skips flagged and draft releases),
so it is stated and deliberate.
The issue files only the tag's target,
and says so.

## Finding 19 (Low, holds): a relative record target is resolved against the working folder

Issue 6768.
Brief `6768-a-relative-launch-record-resolves-beside-it.brief.txt`.

What showed it:
a copy of `/usr/bin/true` named `pnpm`,
with a record reading `{"real":"pnpm-shadow"}` and a link of that name to this shadow beside it,
run from a folder that holds neither name:
the launcher ran and exited 0 and the stand-in behind it never ran,
while the same arrangement with the absolute path in the record was skipped and the stand-in ran.
`record_target` turns the field into a `PathBuf` as written
(`package/pnpm-shadow/cli/src/shadow_identity/launcher_chain.rs:55` to `57`)
and `shadow_behind` canonicalizes it (`:75`),
which resolves a relative path against the process's working folder.
The toolchain's own records on this machine hold absolute paths,
so this is a latent state rather than one this machine is in.

## The briefs

Ten briefs,
in this folder,
one file per piece of work,
each naming the issues it covers.
Each was checked by a script that reads its `QUOTE` line,
collapses the whitespace of the file it names and finds the sentence there.

- `6750-an-older-shadow-cannot-lead-back-to-the-shadow.brief.txt`:
  issues 6750 (finding 1).
- `6751-the-lookup-finds-what-the-system-finds.brief.txt`:
  issues 6751,
  6752,
  6754 (findings 2,
  3 and 5).
- `6753-every-refused-start-says-what-to-do.brief.txt`:
  issues 6753,
  6755,
  6759,
  6764 (findings 4,
  6,
  7 and 12).
- `6756-refusal-arms-held-by-tests-that-read-the-built-program.brief.txt`:
  issues 6756,
  6765 (findings 8 and 9).
- `6757-readme-says-what-a-pnpm-call-receives.brief.txt`:
  issue 6757 (finding 13).
- `6758-four-stale-records-named-for-what-they-are.brief.txt`:
  issue 6758 (finding 14).
- `6760-one-shared-rule-used-and-compared-in-four-crates.brief.txt`:
  issues 6760,
  6761,
  6762 (findings 15,
  16 and 17).
- `6763-a-release-tag-names-the-commit-that-put-it-on-main.brief.txt`:
  issue 6763 (finding 18).
- `6766-the-arrival-stop-names-its-program.brief.txt`:
  issues 6766,
  6767 (findings 10 and 11).
- `6768-a-relative-launch-record-resolves-beside-it.brief.txt`:
  issue 6768 (finding 19).

Every issue is covered by exactly one brief,
and every brief names at least one issue.

## Two filings this round mended

Both are recorded here rather than left to be found:

- issue 6755 was first filed with a body that carried two defects (the missing remedy,
  and the doubled name),
  and issue 6764 then filed the doubled name on its own.
  6755's body was narrowed to the missing remedy and its title corrected,
  and 6764 holds the doubled name.
- issues 6777 and 6778 were filed twice,
  one second apart,
  because two body files stood in one `gh issue create` call.
  Both are closed as not planned,
  each with a comment naming 6766 and 6767,
  which hold their findings.

## What this round did not verify, and why

- Finding 7's state:
  it needs the check's own second open to fail,
  which the read reached by fault injection.
  The doubling is in two format strings and needs no run;
  the read's capture is quoted in the issue.
- The cost of the shadow:
  re-measuring it is the subject of brief `6758`,
  under the repository's interleaved method,
  and this round generated no load.
- Finding 1's state on this machine:
  the toolchain's `PATH` holds no shadow older than `0.1.3-alpha.1`
  (the read measured four entries named `pnpm`,
  none of them an older shadow),
  so the finding describes a state this workstation is not in,
  and the fixture is the evidence.
- A `pnpm` whose interpreter is a compiled loader that is missing:
  the script case was run;
  the compiled analogue was read,
  not built.
- Finding 16's printed line:
  read from the code at `package/cargo-shadow/cli/src/shim.rs:373`;
  no `cargo-shadow` was built or run.
- Finding 17:
  read from the copies file;
  no suite was run,
  so the failure a divergent `search-shadow` copy would cause is what the test's own code says,
  not a run.
- Finding 18's next tag:
  a release is a workflow dispatch,
  which this round did not make.
