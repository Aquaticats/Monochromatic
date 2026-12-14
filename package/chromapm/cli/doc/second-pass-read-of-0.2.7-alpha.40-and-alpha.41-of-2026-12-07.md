# Second pass of `monochromatic-mpm-shadow` 0.2.7-alpha.40 and 0.2.7-alpha.41, read on 2026-12-07T19:06:08-05:00

Status:
unapproved and non-final.
One Claude Sonnet reader wrote this page for the coordinating session,
which is an agent and not the owner.
The reader is of the same vendor as the writers of the code,
so this is a second pass and never an independent review.
Only the owner declares completion.
Nothing was built,
no test or linter was run,
no release was run,
nothing was written in the repository and nothing was committed.
No release archive was downloaded or run,
so every sentence about what the program prints is read from the source at the tag.
Every finding says whether a real run has met its state.
Scratch copies of the files read are in `~/temp/agent/mpm-shadow-second-pass-read-of-alpha-40-and-alpha-41-2026-12-07/`,
which expires.

The severity scale is the one the brief gave.
High means a person loses work or is misled into a wrong action.
Medium means a wrong or missing message,
or an unproven claim.
Low means wording,
or a gap no run has met.
Where a claim is true in the code I read and only its test hold is missing,
I wrote Low.

## What was read

### The tags

- `monochromatic-mpm-shadow-v0.2.7-alpha.39` is the release commit `5c3a8a93fd`.
- `monochromatic-mpm-shadow-v0.2.7-alpha.40` is the release commit `2d55dbebbc` (2026-12-07T13:54:17Z,
  `github-actions[bot]`).
- `monochromatic-mpm-shadow-v0.2.7-alpha.41` is the release commit `b8110af321` (2026-12-07T23:42:27Z,
  `github-actions[bot]`).
- All three are lightweight tags (`git for-each-ref` answers `commit` for the last two).
- The diff of `package/mpm-shadow/cli` between alpha.39 and alpha.41 is 25 files,
  3600 lines added and 260 removed.

### The two ranges

- Alpha.39 to alpha.40 is 16 files,
  2902 lines added and 220 removed.
  It holds merge `6bd59310c5` (2026-12-07T08:48:51-05:00):
  the refusal that names `install -g`,
  and the retirement of an earlier unit pair that keeps what a person wrote.
  Source:
  `the_service_install_verb.rs`,
  the two new files `the_retirement_of_an_earlier_pair.rs` and `the_retirement_of_an_earlier_pair/what_an_earlier_release_wrote_at_a_name.rs`,
  `commands.rs`,
  `the_unit_grammar_a_path_goes_into.rs`,
  `the_units_that_start_the_pass.rs`.
  Tests:
  `tests/the_marker_an_install_leaves_and_the_units_that_start_the_pass.rs`,
  `tests/printed_remedy/every_command_the_source_prints_is_a_listed_site.rs`.
  Docs:
  the README,
  the alpha.39 read page,
  the sections page,
  and one-line notes on three older pages.
- Alpha.40 to alpha.41 is 13 files,
  700 lines added and 42 removed.
  It holds merge `da621b4ae2` (musl,
  2026-12-07T16:58:30-05:00),
  merges `825516d1a6` and `f130b090ad` (the launcher's exit status sentence,
  17:46:03 and 18:35:33),
  merge `769d8a5cd4` (the shared start control,
  16:33:04) and merge `05b6ef1c29` (the `buildAndLint:types` task,
  17:14:31).
  Source:
  `update_github_assets.rs`,
  `start_failure.rs`,
  `toolchain/launcher/starting_it.rs`,
  `mise.toml`.
  Tests:
  `update_resolve_tests.rs`,
  `update_tests.rs`,
  `shadow_identity_tests.rs`,
  `tests/launcher.rs`.
  Docs:
  the README,
  the sections page,
  and five added lines on `the-guard-that-no-printed-line-shows-a-path-without-the-rule-2026-12-01.md`.
- I checked every figure the two sections give for these merges against `git diff --numstat` of each merge against its first parent:
  `6bd59310c5` is eleven files and 1460 lines added and 177 removed outside test files,
  `da621b4ae2` is four files with 138 added and 21 removed,
  `825516d1a6` and `f130b090ad` are four files each,
  `769d8a5cd4` is one file,
  `05b6ef1c29` is three lines.
  All hold,
  and every hash and time the sections give is the commit's own.

### How much was read, and what was not

- Read whole at alpha.41:
  `the_service_install_verb.rs`,
  `the_retirement_of_an_earlier_pair.rs`,
  `what_an_earlier_release_wrote_at_a_name.rs`,
  `the_units_that_start_the_pass.rs`,
  `start_failure.rs`,
  `update_github_assets.rs`,
  `the_command_a_remedy_prints.rs` (header and builders),
  the whole sections page from the alpha.39 section to its end (lines 5350 to 5543),
  and the alpha.39 read page.
- Read in part,
  by the changed hunks and every new control:
  `starting_it.rs` (lines 225 to 464 and the diff),
  `the_unit_grammar_a_path_goes_into.rs` (lines 90 to 269),
  the marker test file (lines 1 to 150 and 1130 to 2065 whole,
  which hold every new control),
  `tests/launcher.rs` (the diff and the new control),
  `shadow_identity_tests.rs` (the diff and the two controls it holds),
  the two resolver test files (the diff),
  and the README,
  which is 5449 lines:
  the diffs of both ranges and,
  whole,
  the passages at lines 440 to 478,
  583 to 650,
  985 to 1110,
  3008 to 3100,
  3160 to 3270,
  5250 to 5265 and 5325 to 5360.
- The README,
  the marker test file,
  `tests/launcher.rs` and `shadow_identity_tests.rs` were not read line by line from top to bottom.
  A claim in a part I did not read is not weighed here.
- I read `scope.rs` for the two store roots,
  `launcher_chain.rs`,
  `a_path_in_a_printed_line.rs`,
  `the_artifact_row_of_this_host.rs`,
  `update_resolve.rs` (lines 198 to 275),
  and `Cargo.toml`,
  to weigh findings.
- I read the messages of the commits `fba70983e6`,
  `9485e870de` and `769d8a5cd4`,
  issue 5613,
  and the lock `toolchain.lock.json` at the alpha.41 tag.
- Two small read-only scripts counted rows of that lock (`python3 -I`,
  standard library only,
  in the scratch folder).

## High

None.

## Medium

### M1: a musl platform gets no row for an asset whose name says no C library, and the sentence it then prints has no remedy that works

Where:
`src/toolchain/update_github_assets.rs` lines 203 to 221 (the guard is lines 215 to 219),
the header lines 1 to 11 and the doc lines 165 to 177;
`README.md` lines 461 to 463 and 586 to 590;
`src/toolchain/install_support/the_artifact_row_of_this_host.rs` lines 47 to 51;
`src/toolchain/update_resolve_tests.rs` lines 729 to 760.
Came in alpha.40 to alpha.41 (merge `da621b4ae2`).
Read,
not run.

What is wrong:
the chooser answers no asset for a platform whose id ends `-musl` unless the asset's name contains `musl`.
It reads a name that says no C library as a glibc build.
The new control's doc puts `caddy`,
`cmake` and `opentofu` in one shape ("assets name no C library at all") and says the archive "cannot start on that machine".
The lock shows they are not one kind of program:
`cmake-4.5.1-linux-x86_64.tar.gz` is Kitware's tarball,
and `caddy_2.11.9_linux_amd64.tar.gz` and `tofu_1.13.11_linux_amd64.tar.gz` are Go programs.
A Go program built without cgo is statically linked and starts on musl,
and a glibc build does not,
and the name says neither.
The commit message of `fba70983e6`,
the section and the README give no probe of any dropped asset,
and I probed none (nothing was downloaded).
The issue the round answers (5613) is about a ripgrep archive whose name says `gnu`.
The rule reaches names that say nothing.
The commit message counts 43 rows of 22 `github:` tools in the committed lock that carry an asset whose name says no `musl` under a `musl` key.
My count of the lock at the alpha.41 tag agrees (43 rows,
22 tools;
53 rows when every route is counted).
They include `bin` (`bin_0.30.0_linux_amd64`),
`caddy`,
`sops` (`sops-v3.13.3.linux.amd64`),
`age`,
`opentofu`,
`hcloud`,
`betterleaks`,
`directory-watcher` and `docker-language-server`.
Nothing re-resolves them until the next `toolchain:update`,
which then removes both musl keys of each.

The sentence after that:
`install` on such a platform prints "the toolchain lock has no artifact for `<tool>` on `<platform>`;
run `mpm-shadow update` on a machine that resolves it,
or add the platform to the plan".
No machine resolves it,
because the chooser reads the release's names and not the host.
`options.asset` does not settle it either:
the commit message says "a glob naming a glibc asset still leaves a musl platform without a row".
The README bullet at lines 461 to 463 says only that the platform has no row,
and the bullet at lines 458 to 460 tells a reader the glob "is the only way to ask for" a GPU build,
so a reader takes the glob as the way out here too.
Neither the sentence nor the README says the release names no `musl` asset or that the plan cannot settle it.

Three smaller parts of the same state:
- README lines 586 to 590 say today's downloaded tools were "each checked by a live `update` in a disposable home against the current lock",
  with the musl exception in the parenthesis.
  No live `update` ran under the new rule (the round ran unit tests over invented asset names),
  and the current lock at the same tag holds the 43 rows the parenthesis says cannot exist.
- An exact request keeps its rows (`update_resolve.rs` lines 258 to 263),
  so `llama.cpp` keeps `llama-b9829-bin-ubuntu-x64.tar.gz` under both musl keys,
  which is the state the round names as its harm.
  The README says "takes only" with no word about pins.
- The header of `update_github_assets.rs` (lines 7 and 8) still says the chooser "prefers the platform's C library".

A concrete input:
a plan entry `github:getsops/sops@latest` on the repository's non-x86-64 fallback image,
which is Alpine (`doc/decision/container-base-distro.md` line 10).
Today's lock has `linux-arm64-musl` at `sops-v3.13.3.linux.arm64`.
After the next `toolchain:update` that key is gone.
`mpm-shadow install` in the image prints the sentence above,
`mpm-shadow update` on any machine writes the same lock,
and the person has no step left.
Whether that program starts on musl was measured by nobody,
so the person may have lost a working install or may have been spared a broken one.

What a person loses:
on a musl machine,
an install that placed a program now refuses with no way out,
if the program started there.
Nothing changes on glibc.
No real run has met it:
the lock has not been re-resolved.

Why Medium:
a rule is stated as fact ("a glibc archive there would be a program that cannot start") that nothing measured for the names it reaches,
and the printed remedy cannot work for the state the rule makes.

The cheapest change:
say in the sentence and the README that the release names no `musl` asset and that the plan cannot settle it,
and either restrict the refusal to names that say a glibc word (`gnu`,
`glibc`,
`ubuntu`) or read the archive's own dynamic linker,
as `src/named_interpreter.rs` already does for a start that failed.

### M2: `cargo package` of this crate is red by the round's own account, no page of the release says so, and the new control's text says the opposite

Where:
`Cargo.toml` lines 7 to 13 (the `include` list);
`src/toolchain/manager_installs/what_a_rustup_name_names.rs` line 55 and `src/toolchain/manager_installs.rs` line 68;
`src/toolchain/runner/the_bounds_on_a_wait_tests.rs` lines 245 to 248;
`src/shadow_identity_tests.rs` the control at line 2270 and the doc above it;
`.github/workflows/cargo-publish.yml` lines 1252 to 1258.
Came in alpha.40 to alpha.41 (merge `769d8a5cd4`).
Read,
not run.

What is wrong:
the new control's doc says a crate ships what its `include` list names,
that the list is `src/**/*.rs`,
`Cargo.toml`,
`Cargo.lock`,
`README.md` and `LICENSES/*.txt`,
and that `src` is the one folder a packaged copy carries.
It holds every `include_str!` of one file inside `src`.
A `.txt` under `src` is not in the list.
Library code includes one:
`what_a_rustup_name_names.rs` line 55 reads `include_str!("rustup_target_tuple_parts.txt")`,
in a module `manager_installs.rs` declares with no `cfg(test)`.
The merge note of `769d8a5cd4` says the round's `cargo package` task of this crate is red at the base and after the change for that path,
"named in one line for the coordinator to size,
not mended here",
and that the new control "forbids a path outside src but not a path inside src of a kind the include list leaves out".
The alpha.41 section,
the README and the control's own doc do not say it.
The file `rustup_target_tuple_parts.txt` came with alpha.27 (commit `1c7ec8f252`,
2026-11-29),
after the last stable tag `monochromatic-mpm-shadow-v0.2.6`.
Two things stand outside the one file the control reads:
`the_bounds_on_a_wait_tests.rs` lines 245 to 248 include `../../../doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
a page that is not shipped,
and `manager_installs_tests.rs` (lines 4108 and 4158) and `what_a_rustup_name_names_tests.rs` (line 75) include `.txt` files.
The control reads `include_str!` calls only,
not `include_bytes!`,
`include!` or `#[path]`.
The workflow runs the verify-by-compile `cargo package` only for a version that goes to crates.io,
so no alpha label meets it.

A concrete input:
the first non-alpha version of this crate.
The job "Build .crate package (verifies by compile)" compiles the unpacked library,
which lacks `rustup_target_tuple_parts.txt`,
and fails before anything is attested or published.

What a person loses:
nothing today.
The release of the first stable version stops at a gate that no page of the package says is red.
A run has met the red gate (the round's own),
which is why this is Medium and not Low.

The cheapest change:
add `src/**/*.txt` to the `include` list,
name the red gate in the section until it is mended,
and make the control check the list or every include kind.

## Low

### L1: the retirement is proven against stand-ins, and the source comment about the link's spelling contradicts the repository's own record

Where:
`what_an_earlier_release_wrote_at_a_name.rs` lines 489 to 515;
the marker test lines 96 to 114,
1159 to 1164,
1326 to 1330 and 1556;
`doc/what-a-container-showed-the-path-unit-does-with-an-installs-marker-and-the-start-limit-2026-12-04.md` line 295.
Came in alpha.39 to alpha.40.
Read,
not run.

What is wrong,
first part:
the comment says "`enable` writes the relative form" `../<name>`.
The record of the real manager's `enable --no-reload` prints `Created symlink '/root/.config/systemd/user/default.target.wants/mpm-shadow-prune.path' -> '/root/.config/systemd/user/mpm-shadow-prune.path'`,
an absolute target.
The judge accepts that form only as its third spelling,
`unit_directory.join(name)`,
by text equality.
Every control that plants a link plants the relative form (or an unrelated target),
so no control plants the spelling a real manager makes.
In the standard case the text should be equal,
since the manager and the program read the same environment,
so the hold is likely true and unproven.

What is wrong,
second part:
`the_earlier_path_unit_text` and `the_earlier_service_unit_text` plant the "earlier release's" pair with `path_unit_text` and `service_unit_text`,
the writers the judge compares with.
`git diff` of `the_units_that_start_the_pass.rs` and `the_unit_grammar_a_path_goes_into.rs` between alpha.35 and alpha.38 is empty,
and the format strings at alpha.38 equal those at alpha.41 (read),
so today the judge recognises what alpha.35 to alpha.38 wrote.
A later reword of one comment line in either writer keeps every retirement control green,
while an account holding an earlier pair gets "left ... where it is,
because its lines are not the ones an earlier release wrote" and two pairs enabled.

A concrete input:
an account whose `~/.config` is a link into a dotfiles folder,
where the manager spells the link's target by the resolved folder.
The link is judged "points somewhere other than the earlier path unit";
the pair goes,
the link stays dangling,
and the line gives the wrong reason.
I could not stage a manager,
so this is unproven either way.

What a person loses:
a dangling enable link and a wrong reason on one line.
No file of a person.

The cheapest change:
one control that plants the absolute link as the record prints it,
one that plants the bytes of the alpha.38 pair as literals,
and the comment corrected.

### L2: the README and the module doc say the three names go together, but a link that stays leaves the pair to go, and a kept pair stays enabled with nothing said

Where:
`README.md` lines 1058 to 1060;
`the_retirement_of_an_earlier_pair.rs` lines 119 to 120 and 169 to 170;
the control `a_link_a_person_made_at_the_earlier_path_units_name_stays` (marker test lines 1455 to 1511).
Came in alpha.39 to alpha.40.
Read,
not run.

What is wrong:
the README says "The three names go together or not at all ... so a name that stays keeps the other file of its pair and the link with it".
`the_pair_stays` is true only when the path unit or the service is somebody else's (lines 169 to 170).
A link that points elsewhere stays alone and the pair is removed,
which the control's own doc says ("so it goes,
and only the link stays").
A person who reads the README expects nothing to go when their link is there,
and both unit files go.
Separately,
when the pair does stay (an edited service),
the earlier path unit and its link stay enabled beside the new pair on one marker.
The alpha.40 section names that ("one marker may start two passes"),
but the README and the report lines ("left ... where it is,
because ...") do not.

What a person loses:
nothing of theirs;
a reader is misled about what stays.
No real run has met either state.

The cheapest change:
one README clause saying a file or folder that stays keeps the pair and a link that is not the manager's stays alone,
and one clause saying a kept pair is still enabled.

### L3: a failed removal prints that "an earlier release's pair" stands beside the store's own, and says nothing of the unit not being enabled

Where:
`the_retirement_of_an_earlier_pair.rs` lines 350 to 356;
`the_service_install_verb.rs` lines 214 to 217 and 221;
`README.md` lines 1061 to 1066;
the control `an_earlier_pair_that_cannot_be_removed_makes_the_install_refuse` (marker test lines 1533 to 1604).
The text of the message is unchanged since alpha.39;
the README clause is new in alpha.40.
Read,
not run.

What is wrong:
the message is "cannot remove X,
so this install leaves an earlier release's pair beside the store's own:
`<error>`".
It does not say the store's own pair was written and not enabled,
nor to run the command again once the cause is gone.
The sentence for a refusing manager says both ("the two unit files are written,
so a person can enable ... and nothing cleans this store until one does",
`the_service_install_verb.rs` lines 322 to 327).
The removals run in the order link,
path unit,
service,
so after the link has gone a failure at the path unit leaves no pair in the sense of the message.
The control passes `--no-enable` (marker test lines 1569 to 1570),
so "nothing enabled" holds there whatever the code does,
and no control runs without it against a stand-in manager that logs its calls.
The only failure the control stages is the first removal (the link);
a failure at the path unit after the link has gone,
or at the service,
is staged by none,
which the alpha.39 read's L3 had named.

A concrete input:
the earlier path unit made immutable with `chattr +i`.
The install ends 1 with "cannot remove .../mpm-shadow-prune.path ...:
Operation not permitted".
The link is already gone,
the new pair is written and not enabled,
and the message says none of it.

What a person loses:
no pass for that store until they run the install again.
The README now says so,
which is where the alpha.39 read asked for the mend.
No real run has met it.

The cheapest change:
add the two facts to the message,
and run the control once without `--no-enable` with a logging stand-in.

### L4: the launcher's refusal for a loop of records ends 126 with no status sentence, which the README and the section say every 126 has

Where:
`src/toolchain/launcher/starting_it.rs` lines 334 to 343 (the arm),
387 and 412 (the two arms that print the sentence);
`README.md` lines 3010 to 3016,
3075 and 5347;
the alpha.41 section ("the launcher's two arms that end 126").
Came in alpha.40 to alpha.41.
Read,
not run.

What is wrong:
a launcher whose record leads back to itself,
in a circle,
or through more than eight launchers returns `EXEC_FAILED_EXIT_CODE` (126) after "Nothing was started.
Repair the record ...",
and prints no `exit status:` part.
The README says "A refusal that ends `126` then says what that status means" and the section says two arms end 126.
Three arms end 126 (lines 342,
387 and 412).
The README's list of exit statuses (line 5347) says a launcher's 126 means "the program its record names was found and the kernel did not start it",
which is not true of the loop refusal,
since no start was asked of the kernel.
No control runs the loop refusal's text for the third part.

What a person loses:
nothing:
the loop refusal names its repair.
The number is explained everywhere except there.

The cheapest change:
print the sentence in that arm too,
or write the exception in the README at line 3075 and line 5347.

### L5: four launcher controls compare a printed line with the builder of that line, and two arms of the retirement's lines have no control

Where:
`tests/launcher.rs` the added `&the_status_part(...)` assertions in four busy-start controls (lines 332,
428,
617 and 776) and the helper at lines 211 to 229;
`start_failure_tests.rs` lines 174 to 192;
`the_retirement_of_an_earlier_pair.rs` lines 547 to 551 and 566 to 569.
Came in alpha.40 to alpha.41 and alpha.39 to alpha.40.
Read,
not run.

What is wrong,
first part:
`the_status_part` is `exit_status_sentence` with `mpm-shadow: ` in front,
the function that builds the printed line.
The four assertions prove the line appears and names the program the test chose;
they pass whatever words the sentence holds.
The words are held by one control,
the `EACCES` one,
which types two clauses ("the shell convention for a program that was found but could not be started" and "not an exit status of `<program>`'s own"),
and by nothing typed for the number or for "the command you ran therefore reports".
The shadow mode's sentence is held only by `assert_has_the_common_parts` (the digits and the phrase "could not be started",
which also stands in the message's first line).
The section says so ("No control pins the shadow mode's own clause").
It is byte-equal to the old literal today:
the new builder takes `shown_in_a_sentence(Path::new("mpm"))`,
which is `mpm`,
and the two format strings differ only there.

What is wrong,
second part:
only the arm where a checkout's install retires the machine-wide pair,
and the arm where the store is the install's own,
have a control (marker test lines 1138 to 1280).
The arm where a machine-wide install retires a checkout's pair ("a checkout's store,
and nothing starts its pass again until a person runs `mpm-shadow service-install` inside that checkout") and the arm for a store that is neither have none.
The printed-remedy listing counts the text of the two `the_command(...)` calls but does not run the line.
The README (lines 1046 to 1052) states both directions.

What a person loses:
nothing today.
A reworded sentence or a swapped arm can pass.

The cheapest change:
type the number and the last clause once in a control,
and add the missing arms' controls.

### L6: the record half of the bounds control compares a constant with literals of its own file

Where:
`src/shadow_identity_tests.rs` lines 1979 to 1985 (the constant) and 2012 to 2094 (the control).
Came in alpha.40 to alpha.41 (merge `769d8a5cd4`).
Read,
not run.

What is wrong:
`record` is now `THE_RECORDED_RUN_SAID`,
five lines held in the same file.
Three of the control's four assertions read it (no `hop=2`,
contains "the real tool never started",
contains "two shadow starts") and hold by construction.
Only the assertion on the bounds' doc block can fail.
The constant's doc says so openly and relies on a round that "changes this copy in the same commit";
no test compares the copy with the page.
The copy equals lines 416 to 420 of `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md` at the tag,
and `9da9c5aead` (2026-12-01T23:11:49-05:00) is that page's last change (both checked),
so nothing has drifted.

A concrete input:
a later measurement is written into the page with a `hop=2` marker in its printed lines.
The control stays green,
where the earlier version of it read the page and would have failed.

What a person loses:
nothing today.
The page and the sentence beside the bounds can drift apart unseen.

The cheapest change:
the file `tests/shadow_identity_copies.rs` exists in this crate,
and `tests/` is not in the `include` list,
so a comparison of the copy with the page fits there without breaking a packaged build.

### L7: the README's new passage on names the order cannot place is circular in one clause, and no control holds it

Where:
`README.md` lines 3192 to 3205.
Came in alpha.39 to alpha.40.
Read,
not run.

What is wrong:
line 3193 says "a name this still cannot place is kept while the two names that outrank it are the two it keeps",
which defines the keeping by the keeping.
Line 3203 says such a name is "kept when no dotted name that stays outranks it",
which reads as if one outranking name deleted it,
while the rule needs two names that stay (the alpha.39 read's fixture `o-o2` kept two revisions beside one dotted name).
The new sentence that two kept names outranking both of an unorderable pair delete both,
the newer one included,
is true by the alpha.39 read's staging and by the rule at `the_versions_the_pass_keeps.rs` line 305.
Of the controls in `tests/the_cleanup_keeps_the_names_it_cannot_order.rs` none stages a dotted store beside two revisions,
so the sentence is held by a fixture of a read and by no control.
The alpha.40 section says only that the README says it.

What a person loses:
a reader cannot tell from the page which mixed store loses a revision.
Nothing is lost that the rule did not already delete.

The cheapest change:
one rewrite of the two sentences and one control of a dotted store beside two revisions.

### L8: the README says `--no-enable` "asks no manager", and the retirement still removes the working earlier pair under it

Where:
`README.md` line 1101;
`the_service_install_verb.rs` lines 214 to 227 (the retirement runs before the `no-enable` branch).
Came in alpha.39 to alpha.40 (the alpha.39 read raised it inside its L1,
and the mend did not reach it).
Read,
not run.

What is wrong:
under `--no-enable` the install writes the new pair,
removes the earlier pair and its enable link,
and enables nothing.
The printed line then says nothing starts this store's pass until a person enables the path unit.
The README sentence says only "writes both files and asks no manager",
and says nothing of the removal.
A running manager keeps the earlier unit loaded until it reloads,
so the pass stops silently at the next reload or login.

What a person loses:
a working pass for that store until they run the printed command.
The line names the unit to enable,
which is what a person needs.
No real run has met it.

The cheapest change:
one README clause saying `--no-enable` still retires the earlier pair.

## The earlier read's findings

The page is `doc/second-pass-read-of-0.2.7-alpha.39-of-2026-12-07.md`.
Its top section says each finding is answered on a branch and on no release;
that branch is in alpha.40.

- M1,
  the refusal for a missing farm link names `install` for both scopes:
  mended in alpha.40.
  `the_service_install_verb.rs` lines 117 to 143 build the command with `the_command(scope.kind, "install", "")`.
  The control at marker test lines 2005 to 2047 asserts the literals `mpm-shadow install -g` for `--global` and `mpm-shadow install` with no ` -g` for a checkout.
- L1,
  the retirement says nothing of the store the pair served:
  mended in alpha.40 in the line and the README (lines 1046 to 1052;
  `the_line_of_a_removal`).
  Two parts remain:
  one arm of the line has no control (this page's L5),
  and `--no-enable` is not mentioned (L8).
- L2,
  the retirement removes by name:
  mended in code.
  Each name is judged by bytes before anything is removed,
  and a file a person edited,
  a link into a dotfiles folder and a folder stay,
  each named.
  Its proof against a real manager's link and an earlier release's own bytes is open (L1).
- L3,
  a failed retirement ends with nothing enabled:
  mended in the README only (line 1063).
  The message and the control are as before (L3 on this page).
- L4,
  the hidden-process sentence promises more than the comparison keeps:
  mended in words.
  The README (lines 3258 to 3263) says the counted second can be one second before the real one,
  and the code (`one_version_directories_answer.rs` lines 183 to 215,
  keep unless the start plus one second is at most the birth second) agrees.
- L5,
  the number-order sentence is false for a pair two other names outrank:
  mended in words,
  with a circular clause left (L7).
- L6,
  the help text types both service names and no test reads it:
  open.
  `verb_grammar.rs` line 277 still types both,
  and no control reads the help.
- L7,
  two commits with no section:
  mended.
  The alpha.40 section names `6a372fdb37` and `1944639193`.
- L8,
  record facts stated wrongly:
  mended.
  The README cites the "No age floor" bullet as lines 8220 to 8228,
  and the record at the tag holds it exactly there.
  The three old pages say "Since commit `0b1280d8f6` (2026-12-07T06:00:00-05:00)",
  which is that commit's author and committer date.
- L9,
  which alpha.38 findings the release answers:
  still as stated.
  The line break inside a tool id still splits the `cargo binstall` refusal's sentence (no change in range).
  `ask_the_manager` still puts `outcome.failure_text()` in one part (`the_service_install_verb.rs` line 326).
  No assertion was added at the built program for the frozen refusal,
  the lock preparation or the `cargo binstall` refusal (the range changes only the three test files named above).
  `shadow_identity_tests.rs` line 525 is still `relative_shadow.is_file()`.
- L10,
  the release binaries are not built by the lock's compiler:
  open.
  `.github/workflows/cargo-publish.yml` and `.github/actions` are unchanged between alpha.39 and alpha.41,
  and the step "Show the toolchain that builds the release" is still at lines 664,
  1073 and 1364.

## What holds

- The two sections' figures,
  hashes and times hold (see What was read).
- The judge's text comparison matches what the releases that wrote the earlier pair made.
  The two unit-text files are identical between alpha.35 and alpha.38,
  and the format strings at alpha.38 equal those at alpha.41.
- The shadow mode's `exit status:` part is byte-equal to its old literal.
  `shown_in_a_sentence(Path::new("mpm"))` is `mpm`,
  the indent is the same two spaces,
  and the diff of `describe_start_failure` replaces one literal line by a builder call.
- The launcher's `EACCES` control can fail:
  it types two clauses and a negative one ("an exit status of mpm's own" must not appear),
  and it names the launcher's program and not `mpm`.
- The README's rewrite at line 3070 ("It tries that start again first") corrects an older false sentence ("The launcher does not retry it either");
  the code retries (`retry_busy_refused_start`,
  `starting_it.rs` line 361) and did so in alpha.39.
  The alpha.41 section does not name that README change.
- The README's hidden-process passage (lines 3258 to 3263) agrees with the code.
- `THE_RECORDED_RUN_SAID` equals lines 416 to 420 of the page it copies today.

## Not checked

- No archive of either release was downloaded,
  so the binary's behaviour,
  its checksum and its attestation were not read,
  and no claim here is about the shipped bytes.
- No manager was run:
  the link spelling (L1),
  the second pass of a kept pair (L2) and the pass after a failed removal (L3) are read from source and the record page only.
- No dropped asset of M1 was downloaded or probed for its linking.
- `cargo package` was not run,
  so M2 rests on the merge note of `769d8a5cd4` and the include list.
- The suite counts the sections give (1516 passed,
  8 skipped for alpha.40) were not reproduced.
- The README and three large test files were read in part (see What was read).
- The 106 merges between the alpha.39 and alpha.41 release commits (`git rev-list --merges --count`) were not read for changes outside this package;
  only this package's diff and the lock at the alpha.41 tag were.
- `package/pnpm-shadow`,
  `package/cargo-shadow` and `package/search-shadow` hold copies of the shared test file;
  this page read the copy in this package.
- The `buildAndLint:types` task (`mise.toml` lines 17 to 19) was read as a three-line addition and not run;
  its template is defined outside this package.
