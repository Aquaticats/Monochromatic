# The guard that no printed line shows a path without the rule

Unapproved and non-final.
The owner declares completion.
This file is the round's report,
one section per step of its task.
It was written before the first check and is kept current as the round goes,
and the last section names what is still open.

The round's task is issue 6871:
every sentence of that issue's "Done means" holds on this branch.
The issue starts from the earlier round's finding
(`package/mpm-shadow/cli/doc/paths-in-the-lines-this-tool-prints-2026-12-01.md`):
228 places route a path through `shown_in_a_sentence` and 8 through `quoted_for_a_shell`,
and nothing fails when a new line interpolates a path without either,
so a printed path can carry a folder's own line end only by nobody's noticing,
and a probe named 48 `.display()` sites that nobody had classified.

## Where the work rests

The work rests on `main` at `88c4b70e2f`,
read with `git log -1 --format=%H` in this worktree at `2026-12-01T23:08:34-05:00` before the first edit,
which is also the commit the worktree was made from.
`origin/main` was merged twice:
`origin/main` was `bbf7cec743` the first time,
and the second merge is the last section.
Every measurement below ran in this worktree,
in a `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax` of 1024,
`IOWeight=1` and `RuntimeMaxSec` set,
and no container or guest was needed.

## Step 1: the four things read whole, and what each decided

`src/a_path_in_a_printed_line.rs` decides what a path looks like when it is printed.
`quoted_for_a_shell` spells a path as one word a POSIX shell reads back,
in single quotes where the bytes are text with nothing nobody can see,
and in the `$'...'` form where a line break or a byte that is no text would leave one line.
`shown_in_a_sentence` spells every character a reader cannot see as `\n`,
`\r`,
`\t`,
`\u{..}` or `\xHH`,
and leaves a backslash and a backtick as they are.
Its own doc states the design this round had to work with:

  So the sentence rule is stated once and applied where a line becomes bytes.

That sentence is why a line written by the notice writer is already shown,
and why the guard below has to treat "the writer escapes the whole line" as a route.

`tests/no_shipped_code_reads_the_environment_as_text.rs` is the sibling guard,
and it decided the shape of this one.
It walks a folder rather than a list of names,
it keeps a file of unit tests out by the `_tests` suffix,
it strips a comment before reading a line,
it removes every whitespace before matching a call,
it fails when the walk read too few files,
and it names three files and one wanted reader so that a walk over nothing cannot pass.
It also gave the two-test shape:
one test that the walk reached the crate,
and one that the finding list is empty.

`notices::say_on` and `notices::report_line_on` decided what "a printed line" means here.
Both build their text with the same one line:

    let words: String = format!("{}\n", shown_in_a_sentence(Path::new(line)));

so every line `notices::say` or `notices::report_line` writes is shown as a whole,
whatever was interpolated into it.
`notices::report` is the other writer,
and its doc says it writes its text as it was given,
because a report's own line ends are its reader's grammar.
That difference is the whole reason the nine lines of step 4 were a defect:
a path interpolated into a line that reaches `notices::report` has no escape in front of it at all.

`tests/shadow_identity_copies.rs` decided what a change to the shared folder would cost.
It compares `src/shadow_identity` and three listed files byte for byte across four crates,
which are `cargo-shadow`,
`mpm-shadow`,
`pnpm-shadow` and `search-shadow`,
and every crate runs its own copy of the test.
The two sites the probe named in `src/shadow_identity/vetted_program.rs` are printed by `notices::say`,
so this round changed nothing in that folder,
and step 5 records the check that the four copies still agree.

The earlier round's report and the issue with its whole body were read too.
The report's own claim that no path reaches `notices::report` is what step 4 corrects.

## Step 2: what counts as a path interpolation, and the guard

The new test is `tests/no_shipped_line_spells_a_path_without_the_rule.rs`,
and its top doc states the subject as three spellings and two routes.

### The three spellings

A line of a shipped source file interpolates a path when it holds one of these,
and when the text it makes passes through neither `shown_in_a_sentence` nor `quoted_for_a_shell`:

- `.display()`,
  which is `Path::display` and turns a path into text,
  lossily where a byte is no text.
- `.to_string_lossy()`,
  which is operating-system text read as text,
  and which in this crate is a path's own bytes or one of its components.
- `path:?}`,
  a `Debug` placement whose own name says the value is a path,
  which is how `shadow_identity`'s `path_text` spells one.

The third spelling is written as a piece of a placement rather than as `{:?}` alone,
because a `{:?}` of a name or a version is not a path,
and 43 lines of `src` hold a `Debug` placement of something else.

### The two routes out of a finding

The first is the site's own:
spell the path with `shown_in_a_sentence(&path)` or `quoted_for_a_shell(&path)` where the path stands,
which is what the 228 and 8 places of the earlier round do.
This round added nine more such calls,
so `src` now holds 237 calls of the showing rule and 8 of the shell rule,
counted with `rg --no-heading -n 'shown_in_a_sentence\(' src --glob '!*_tests.rs' --glob '!a_path_in_a_printed_line.rs' | wc --lines`.

The second is the writer's:
a text that stands in a line `notices::say` or `notices::report_line` writes is shown with the whole line,
so a path interpolated there cannot add a line either.
The guard cannot see that from one line of text,
so each such site is a row of the table with the kind `shown-at-the-line` and the reason naming the writer.
This is the crate's own documented design,
quoted in step 1,
and doubling the escape at 28 more interpolations would have been a second way to say the same thing at a price.

### The walk and the table

The walk reads `src`,
every `.rs` file whose name does not end in `_tests.rs`,
so a part added to a subfolder is scanned instead of skipped.
It fails when it read too few files,
which is measured as more than 200 where the tree holds 244,
and when it never read three files the rule needs,
which are `src/a_path_in_a_printed_line.rs`,
`src/notices.rs` and `src/toolchain/worktrees.rs`,
and when no shipped file holds a call of the showing rule at all.

The round's audit lives beside the test,
in `tests/every_path_this_crate_spells_without_the_rule.txt`,
because 92 rows of annotated Rust would not fit the linter's 300-line limit for a source file and would need a
comment block per field.
The table has a tabbed row per site:
the file,
how many of its flagged lines hold the text,
that text,
the kind of route,
and the reason.
A row is matched by a piece of the line rather than by a line number,
so it survives a file that grows above it,
and the count is what fails when a second copy of the same spelling is added beside the first,
or when a row's lines have been routed and the row is now stale.
The kinds are `shown-at-the-line`,
`not-printed` and `not-a-path`,
and a fourth kind is refused by the parser,
as is a row with no number or a number that stands for no line.

The two tests that read the table are `no_shipped_line_spells_a_path_without_the_rule`,
which fails on a flagged line that no row accounts for,
and `every_row_of_the_table_stands_for_its_lines`,
which fails on a row whose count the source no longer holds.

### What the walk cannot see

Three things,
and the report says so rather than letting the guard look complete:

- A path turned into text by a call that is not one of the three,
  `Path::to_str` above all.
  `rg --no-heading -n '\.to_str\(\)' src --glob '!*_tests.rs'` reads 14 lines,
  and each of them was read by this round:
  they are environment names,
  argument texts and the parser of a namespace file,
  and none prints a path.
- A `{:?}` placement whose name does not end in `path`,
  such as `{spelled:?}` or `{file:?}`.
  The one `{:?}` of a path in `src` is `path_text` itself,
  and the guard reads exactly that one.
- A text carried to a writer through a variable.
  This is how the nine lines of step 4 were found:
  by reading where each text goes,
  not by the walk,
  and a future line built the same way would be found the same way or not at all.

## Step 3: the guard red, and green after each mend

Five runs were made,
and each red keeps its whole output in the round's `keep` folder under a name of its own.

The walk against the tree with an empty table was red on 117 lines of 244 shipped files,
which is the set this round then judged
(`guard-red-against-the-tree-with-an-empty-table-2026-12-01T2320.txt`).

Commit `e226751649` (2026-12-01T23:21:43-05:00) added the guard and the table,
with the nine lines that reach a report deliberately not in it,
so the guard was red on exactly those nine
(`guard-red-the-nine-lines-that-reach-a-report-2026-12-01T2345.txt`),
and the finding for each named the line and its call.

Commit `472cef7e30` (2026-12-01T23:28:38-05:00) routed those nine,
and the guard was green with 108 flagged lines accounted for by 92 rows.
The whole suite was 1429 passed and 6 skipped on that tree.

Commit `7d540a149e` (2026-12-01T23:31:42-05:00) planted `src/a_path_printed_barely.rs`,
a public function whose sentence spells a path with `Path::display`,
declared in `src/lib.rs` so the crate compiles it as real shipped code.
The guard was red on exactly one finding,
`src/a_path_printed_barely.rs:36`,
beside the 108 rows that still accounted for every other line
(`guard-red-on-the-planted-file-2026-12-02T0040.txt`).

Commit `c017cc84e8` (2026-12-01T23:33:56-05:00) deleted that file and its module declaration,
`src/lib.rs` came back byte for byte (`git diff 7d540a149e~1 -- src/lib.rs` is empty),
and the guard was green with 108 flagged lines
(`guard-green-after-the-plant-is-removed-2026-12-02T0045.txt`).

After both merges of `origin/main` the guard was run again and stayed green with the same 108 lines,
and the three guard tests passed inside the whole suite of the last merged tree.

## Step 4: every site the guard flags, with its class and its reason

The walk flags 111 lines of `src` and reads 108 of them as code:
three lines are whole-line comments that show what the bad spelling looked like,
and they are `src/main.rs:128`,
`src/prune.rs:209` and `src/toolchain/runner/the_environment_a_program_gets.rs:127`,
measured by a walk of the folder that drops a comment the way the sibling guard does.
No line of `src` holds a ` // ` inside a string literal before a spelling,
so the removal hid nothing:
that was measured by reading 111 raw flagged lines and finding none whose text before a ` // ` holds an odd
number of double quotes.

Of the 108,
28 are `shown-at-the-line`,
79 are `not-printed`,
and 1 is `not-a-path`.
The nine that were routed are not among them any more,
and the next two sections are about the nine and the 108.

### The reasons, one line each

- `shown-where-the-line-is-written`:
  the text stands in a line `notices::say` or `notices::report_line` writes,
  and that writer shows the whole line through `shown_in_a_sentence` where it becomes bytes.
- `the-rule-itself`:
  the line is `path_text`,
  the shared folder's own spelling of a path by `{:?}`,
  which is the spelling `shown_in_a_sentence` is a copy of.
- `a-parser-label`:
  the text is handed to a parser as the label its refusals name,
  and those refusals are lines `notices::say` shows.
- `a-child-programs-command-or-argument`:
  the text is a program's own command or one of its arguments,
  handed to a child process.
- `an-environment-value`:
  the text is a value of the environment a child process is given.
- `a-documents-string`:
  the text is a string of a JSON document this tool writes,
  which the document's own writer escapes.
- `a-name-compared-or-looked-up`:
  the text is a file's or a version's own name,
  compared with another name or searched for in a folder.
- `a-control-assertion`:
  the text is an assertion's message in the helper the crate's tests write fixture programs with,
  which the test harness prints.
- `an-argument-this-run-parses`:
  the text is an argument of this run's own command line,
  turned into text for the parser that reads it.
- `a-controls-own-names`:
  the text is a name a control hands the folder reader in a chosen order.
- `a-name-in-a-report-line`:
  the text is a rustup toolchain's own directory name,
  which is a name and not a path,
  and which stands in a sentence of the status report,
  and this round records it rather than mending it,
  for the reason the last section gives.

Each line below names the site,
its class,
and its reason.
The row of the table for that site carries the full sentence of its reason,
and the table is the record the issue asked for.

### The nine lines that reached a report without the rule

These nine were flagged,
judged,
and routed through `shown_in_a_sentence` in `472cef7e30`,
and the line numbers are the ones the guard named before that mend.
Before it a hostile name could reach every one of them,
because each text becomes part of a line `notices::report` writes as given,
and the paths are all ones an account names:

- `src/toolchain/postinstall_links.rs:101`,
  `:117`:
  the record of the postinstall links,
  named in a warning that becomes a line of the sync report.
- `src/toolchain/postinstall_links.rs:248`:
  the target a foreign link points at,
  and a link may be pointed anywhere.
- `src/toolchain/postinstall_links.rs:291`,
  `:292`:
  the path and the target of a link the run retired,
  in a retirement line.
- `src/toolchain/postinstall_links.rs:295`:
  the path of a link that could not be removed,
  in a warning.
- `src/toolchain/postinstall_links.rs:302`:
  the path of a link left alone,
  in a warning.
- `src/toolchain/old_copy_apply.rs:320`:
  the path of a link `install` would re-point,
  inside the line `list` prints of an old copy and `install` prints of what it did.
- `src/toolchain/cargo_installs/the_older_lock_sentence.rs:120`:
  the lock a tool's version is read in,
  named by the older-lock sentence that `list`'s status report and `install`'s sync report both carry.

How a hostile folder name reached them:
the postinstall links and the old-copy links live under the exposure folder inside the account's home,
so a home folder whose own name holds a line end puts that line end in every one of those paths,
and a symlink's target may be a path the account chose.
The record file's path and the lock's path are under the same home.
The home folder named with a line break is the one the earlier round reproduced,
and this round did not reproduce it again;
the reach here is read from the two writers,
and the last section says so.

### The 108 lines the walk still flags

- `src/main.rs:129` `not-printed` `an-argument-this-run-parses`
- `src/shadow_identity/arrival_stops.rs:589` `shown-at-the-line` `the-rule-itself`
- `src/shadow_identity/vetted_program.rs:188` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/shadow_identity/vetted_program.rs:210` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/shim.rs:233` `not-printed` `a-name-compared-or-looked-up`
- `src/start_failure/cause_and_remedy.rs:314` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/start_failure/cause_and_remedy.rs:391` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/start_failure/path_commands.rs:202` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/start_failure.rs:202` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/archive_staging/leftovers_of_a_killed_install.rs:297` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/bin_paths.rs:111` `not-printed` `a-documents-string`
- `src/toolchain/bin_paths.rs:120` `not-printed` `a-documents-string`
- `src/toolchain/cargo_git.rs:191` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/cargo_installs.rs:185` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/cargo_installs.rs:218` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/commands/the_bin_verb.rs:63` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/commands/what_every_verb_prints.rs:96` `not-printed` `a-parser-label`
- `src/toolchain/exposure/a_control_plants_the_order_the_folder_is_read_in.rs:178` `not-printed` `a-controls-own-names`
- `src/toolchain/exposure/the_links_no_row_declares.rs:253` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/exposure/the_postinstall_steps.rs:240` `not-printed` `an-environment-value`
- `src/toolchain/exposure/the_postinstall_steps.rs:320` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/exposure.rs:356` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/fixture_programs.rs:85` `not-printed` `a-control-assertion`
- `src/toolchain/fixture_programs.rs:126` `not-printed` `a-control-assertion`
- `src/toolchain/fixture_programs.rs:127` `not-printed` `a-control-assertion`
- `src/toolchain/install_argument/adding_them_to_the_plan.rs:176` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/install_bin.rs:166` `not-printed` `a-documents-string`
- `src/toolchain/install_bin.rs:278` `not-printed` `an-environment-value`
- `src/toolchain/install_bin.rs:282` `not-printed` `an-environment-value`
- `src/toolchain/install_bin.rs:301` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/install_cargo.rs:123` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/install_cargo.rs:259` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/install_managers.rs:135` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/install_managers.rs:194` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/install_managers.rs:200` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/install_managers.rs:278` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/install_managers.rs:288` `not-printed` `an-environment-value`
- `src/toolchain/install_managers.rs:290` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/install_managers.rs:342` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/install_rust_android.rs:215` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/install_rust_android.rs:224` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/install_rust_android.rs:231` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/install_rust_android.rs:247` `not-printed` `an-environment-value`
- `src/toolchain/install_rust_android.rs:251` `not-printed` `an-environment-value`
- `src/toolchain/install_rust_android.rs:254` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/install_support/the_archive_an_installer_unpacks.rs:78` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/install_support/the_archive_an_installer_unpacks.rs:79` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/install_support/the_archive_an_installer_unpacks.rs:136` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/install_support/the_archive_an_installer_unpacks.rs:137` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/install_support/the_archive_an_installer_unpacks.rs:172` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/install_support/the_archive_an_installer_unpacks.rs:173` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/launcher.rs:118` `not-printed` `a-documents-string`
- `src/toolchain/launcher.rs:122` `not-printed` `a-documents-string`
- `src/toolchain/launcher.rs:223` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/launcher_current_link.rs:166` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/launcher_source.rs:109` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/launcher_source.rs:257` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/load.rs:116` `not-printed` `a-parser-label`
- `src/toolchain/load.rs:146` `not-printed` `a-parser-label`
- `src/toolchain/manager_installs/the_manager_answer.rs:118` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/manager_installs/the_manager_answer.rs:132` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/manager_installs/the_manager_answer.rs:202` `not-printed` `an-environment-value`
- `src/toolchain/manager_installs/the_record.rs:387` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/manager_installs/the_record.rs:441` `not-printed` `a-documents-string`
- `src/toolchain/manager_installs/the_removal.rs:201` `not-printed` `an-environment-value`
- `src/toolchain/manager_installs/the_removal.rs:209` `not-printed` `an-environment-value`
- `src/toolchain/manager_installs/what_nothing_records.rs:163` `not-a-path` `a-name-in-a-report-line`
- `src/toolchain/manager_installs/what_nothing_records.rs:298` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/manager_installs/what_the_known_locks_name.rs:542` `not-printed` `a-parser-label`
- `src/toolchain/observe/what_a_program_prints.rs:101` `not-printed` `an-environment-value`
- `src/toolchain/observe/what_a_program_prints.rs:104` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/observe/what_a_program_prints.rs:139` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/observe/what_a_program_prints.rs:181` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/observe/what_a_program_prints.rs:302` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/observe/what_the_file_system_holds.rs:215` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/old_copy_places.rs:156` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/old_copy_remove.rs:85` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/plan.rs:278` `not-printed` `a-parser-label`
- `src/toolchain/postinstall_links.rs:137` `not-printed` `a-documents-string`
- `src/toolchain/postinstall_links.rs:138` `not-printed` `a-documents-string`
- `src/toolchain/postinstall_links.rs:320` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/prune_cargo/the_prune_itself.rs:163` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/prune_cargo/the_version_directories_under_the_toolchain_root.rs:250` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/prune_cargo/the_versions_on_disk.rs:74` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/prune_cargo/the_versions_on_disk.rs:85` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/prune_cargo/what_a_failed_run_says_it_removed.rs:98` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/prune_cargo/what_the_known_locks_name.rs:506` `not-printed` `a-parser-label`
- `src/toolchain/prune_cargo/what_the_known_locks_name.rs:528` `not-printed` `a-parser-label`
- `src/toolchain/prune_cargo/what_the_known_locks_name.rs:575` `not-printed` `a-parser-label`
- `src/toolchain/publish.rs:198` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/publish.rs:201` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/published_archive.rs:219` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/runner/the_environment_a_program_gets.rs:78` `not-printed` `an-environment-value`
- `src/toolchain/runner/the_environment_a_program_gets.rs:144` `not-printed` `an-environment-value`
- `src/toolchain/runner/the_environment_a_program_gets.rs:153` `not-printed` `an-environment-value`
- `src/toolchain/runner/the_environment_a_program_gets.rs:206` `not-printed` `an-environment-value`
- `src/toolchain/tool_env.rs:305` `not-printed` `an-environment-value`
- `src/toolchain/update/the_update_entry_points.rs:143` `not-printed` `a-parser-label`
- `src/toolchain/update/the_update_entry_points.rs:180` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/util.rs:100` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/util.rs:294` `not-printed` `a-name-compared-or-looked-up`
- `src/toolchain/worktrees.rs:141` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/worktrees.rs:168` `not-printed` `a-child-programs-command-or-argument`
- `src/toolchain/worktrees.rs:275` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/worktrees.rs:299` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/worktrees.rs:304` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/worktrees.rs:409` `shown-at-the-line` `shown-where-the-line-is-written`
- `src/toolchain/worktrees.rs:447` `shown-at-the-line` `shown-where-the-line-is-written`

## Step 5: the folder four crates share byte for byte

This round changed nothing in `src/shadow_identity/`.
The two sites the probe named there are printed by `notices::say`,
which shows the whole line,
so they are rows of the table with the kind `shown-at-the-line` and they needed no edit,
and the brief's rule that a change there is made in four crates together was never reached.

There is a second reason the crate's rule cannot be spelled at those two sites at all.
Only `mpm-shadow` has `src/a_path_in_a_printed_line.rs`:

    ls package/cargo-shadow/cli/src/a_path_in_a_printed_line.rs
    ls package/pnpm-shadow/cli/src/a_path_in_a_printed_line.rs
    ls package/search-shadow/cli/src/a_path_in_a_printed_line.rs

each answer `No such file or directory`,
so a `shown_in_a_sentence` call in a file of `src/shadow_identity/` would not compile in three of the four crates.
That is why the folder carries its own `path_text`,
which every one of the four has (`grep -c 'fn path_text'` answers 2 in each `src/shadow_identity/arrival_stops.rs`),
and its form is the quoted one the folder's stop line uses.
Routing those two sentences through it would therefore add quotes to a refusal in four crates and change no safety,
because `notices::say` already shows the line they end up in.

The four copies still agree.
Their contents hash the same in every crate:

    find src/shadow_identity src/shadow_identity.rs src/shadow_identity_tests.rs tests/shadow_identity_copies.rs -type f | sort | xargs sha256sum | sha256sum

reads `22fda81190b5bca271fba1e23c796ab9f5ccd1f1bb41c4532e695d4448853d08` in `cargo-shadow`,
`mpm-shadow`,
`pnpm-shadow` and `search-shadow`.
Each crate's own copy of the check passed in its own suite:
`every_shadow_crate_carries_the_same_files_in_the_identity_folder`
in `monochromatic-mpm-shadow::shadow_identity_copies`,
`monochromatic-cargo-shadow::shadow_identity_copies`,
`monochromatic-pnpm-shadow::shadow_identity_copies`,
and `monochromatic-search-shadow::shadow_identity_copies`.

## Step 6: the closing line

`Closes #6871` stands in the body of `31d7fd4318`,
and in no other commit,
and a later commit of this branch adds measurements to this report and closes nothing.
The issue stays open until the branch lands on `main`:
`gh issue view 6871 --json state` answered `OPEN` after that commit was pushed,
which is what a closing word on a branch other than the default one does.
Each sentence of the issue's "Done means" is answered here:

- The test walks the shipped source folder rather than a list of names,
  and fails when the walk reaches no file:
  `the_walk_reaches_the_shipped_sources` holds the floor and the three files it needs.
- The guard fails on a path interpolation that does not go through the rule,
  and the top doc states the exact three spellings:
  `no_shipped_line_spells_a_path_without_the_rule` failed on 117 lines before the table and on the planted file
  after it.
- The guard is red on a file written to break it,
  which is `7d540a149e` and its kept log,
  and green on the tree,
  which is `c017cc84e8` and every run since.
- Every site it flags is routed through the rule or listed with its reason:
  108 are listed and nine were routed,
  and the second test keeps the list honest in both directions.
- The four-crate folder needed no change,
  and step 5 shows the copies agree.

## What was run, and what it printed

Each line is a task from `package/mpm-shadow/cli/mise.toml` run as
`mise run //package/mpm-shadow/cli:<task>` in a capped scope,
and the suite and test names are read from its output.

- `lint`:
  `cargo check`,
  exit 0,
  no `warning` or `error` line.
  Its log is `mpm-shadow-lint-after-the-merge-of-main-2026-12-02T0145.txt`.
- `lint:types`:
  `cargo check` and then `cargo clippy --release --all-targets -- --deny warnings`,
  exit 0,
  no `warning` or `error` line,
  which is the crate's type gate including every test target.
  Its log is `mpm-shadow-lint:types-after-the-merge-of-main-2026-12-02T0145.txt`.
- `test`:
  `cargo nextest run --release`,
  `Summary [ 23.490s] 1430 tests run: 1430 passed, 6 skipped`,
  and the three tests of the new file are these lines:

    PASS monochromatic-mpm-shadow::no_shipped_line_spells_a_path_without_the_rule every_row_of_the_table_stands_for_its_lines
    PASS monochromatic-mpm-shadow::no_shipped_line_spells_a_path_without_the_rule no_shipped_line_spells_a_path_without_the_rule
    PASS monochromatic-mpm-shadow::no_shipped_line_spells_a_path_without_the_rule the_walk_reaches_the_shipped_sources

  Its log is `mpm-shadow-test-after-the-merge-of-main-2026-12-02T0150.txt`.
  The same task before the merge read `1429 tests run: 1429 passed, 6 skipped`
  (`test-whole-suite-after-the-routing-2026-12-02T0025.txt`).
- `test:filter` with `--no-fail-fast no_shipped_line_spells_a_path_without_the_rule`,
  run for each red and green of step 3,
  and every one of those logs is in `keep` under the name step 3 gives.
- `format:rust`:
  `cargo fmt`,
  which rewrote 167 files of this crate that this round never touched,
  and every one of those rewrites was reverted with `git restore --no-enforce-worktree`,
  keeping only the four files this round owns.
  The whole diff was saved first,
  and the tree holds no reformatting this round did not intend.
- `cargo-shadow`'s `test`:
  `Summary [107.681s] 1438 tests run: 1438 passed, 29 skipped`,
  with `PASS monochromatic-cargo-shadow::shadow_identity_copies every_shadow_crate_carries_the_same_files_in_the_identity_folder`
  (`cargo-shadow-whole-suite-2026-12-02T0100.txt`).
- `pnpm-shadow`'s `test`:
  `Summary [0.731s] 183 tests run: 183 passed, 0 skipped`,
  with its own copy of that test (`pnpm-shadow-whole-suite-2026-12-02T0055.txt`).
- `search-shadow`'s `test`:
  `Summary [3.663s] 328 tests run: 328 passed, 0 skipped`,
  with its own copy of that test (`search-shadow-whole-suite-2026-12-02T0055.txt`).
- `mise exec -- monochromatic-lint` on every file this round touched:
  the four Rust files and the report itself are clean of findings of their own,
  and three warn-level findings stay on lines this round did not write,
  which are `src/toolchain/old_copy_apply.rs:12`,
  `src/lib.rs:10` and `src/lib.rs:24`.
  One finding of severity `error` remains on `package/mpm-shadow/cli/Cargo.toml` of every run:
  `rust/avoidable-closure could not check this package: cargo dylint exited with 1`,
  whose end is `Error: environment variable not found: RUSTUP_TOOLCHAIN` from a build script of the dylint
  library's own build.
  That one is not this round's:
  the same finding comes from an untouched file of the same package (`src/shim.rs`),
  and from a file of another package (`package/linter/monochromatic-lint/src/lib.rs`),
  so the closure rule could not check any package in this environment,
  and its log is `linter-closure-check-failed-2026-12-02T0005.txt`.
- `mise run //package/mvm/cli:scan:branch -- --base origin/main --live-listing <an empty file>`:
  `branch-scan: 1676 added lines, 3 new file names, 162 commit message lines of origin/main...HEAD`,
  `branch-scan: 0 machines alive in the listing it read`,
  `branch-scan: nothing of a refusing class`,
  exit 0.
  The listing is an empty file rather than `--backend ovh`,
  because this round rented no machine and the brief forbids a call to that provider's API;
  `package/mvm/cli/src/branch-scan-main.ts` is what makes a listing when no file is handed,
  so the file keeps the scan off the network.
  The rule of 2026-12-07 replaced that reading:
  a file the round writes itself is not the provider's listing,
  so this scan's `nothing of a refusing class` answered every class but the live-label one,
  which a round that can reach no listing calls unverified and reads no clean line of its own
  (`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`).
- `pandoc --from=gfm --to=html5` on this report,
  rendered once and read.

## What was not verified, and why

- The nine lines of step 4 are a defect of the source as it stood,
  and the mend is established by reading `notices::say_on`,
  `notices::report_line_on` and `notices::report`,
  not by running the built tool with a home folder whose name holds a line end.
  The earlier round measured that such a home folder puts its line end into a printed sentence,
  and this round did not repeat that measurement,
  so the claim "a hostile name could reach these nine" rests on the two writers' code and on the paths' own
  origin in the account's home.
- The 92 rows are this round's judgement of where each text goes,
  read one site at a time,
  and no row was verified by running the tool.
  A row whose text reaches a writer through a longer path than was followed would be wrong,
  and the guard would not notice.
- A rustup toolchain's name,
  and a program's name,
  still reach sentences of the status report unescaped:
  the `not-a-path` row is one of them,
  and `the_sentence_of` in `src/toolchain/manager_installs/what_nothing_records.rs` returns four sentences,
  which carry a program's name and a rustup toolchain's name,
  and two of those sentences print a command that carries the toolchain's name.
  That is a defect of the same family and it is not mended here,
  because the issue is about a path and a name is not a path,
  and because the mend is a decision about how a name is shown in a printed command that no sentence of the issue
  makes.
- The `lint:clippy`,
  `test:debug`,
  `build`,
  `build:debug`,
  `package` and `publish:dry-run` tasks were not run,
  though `lint:types` runs `cargo clippy --release --all-targets -- --deny warnings` itself and `test` runs
  `cargo nextest run --release`.
- The earlier round's throwaway accounts and its seven homes were not rebuilt,
  so nothing of its printed-shape measurement was repeated.
- The linter's `rust/avoidable-closure` rule did not run at all in this environment,
  as the previous section says,
  so nothing this round wrote was checked against it.

## What this round chose, the way not taken, and what each costs

- The table beside the test rather than rows inside it.
  The way not taken is 92 `const` rows in the test file:
  it would cost the linter's 300-line limit for a source file and a full comment block per field,
  which is the dum-dum rule for a constructed value.
  What the table costs is a second file to keep beside the test and a parser that must refuse a bad row.
- Comment stripping,
  as the sibling guard does it.
  The way not taken is to read comments too,
  which would have made three more rows and made a comment that mentions a spelling a finding.
  What the choice costs is the failure mode the sibling has:
  a ` // ` inside a string literal truncates the line.
  This round measured that no line of `src` has that shape,
  and the direction of the failure is red rather than green.
- "The line's own writer shows the whole line" as a route.
  The way not taken is to wrap the 28 `shown-at-the-line` paths in `shown_in_a_sentence` as well,
  which would cost 28 edits in files other rounds own and a second escape that the writer already applies.
  What the choice costs is that 28 rows rest on knowledge of a file other than the row's own,
  and that a change to a writer would make those rows false with no test noticing.
- Three kinds in the table rather than two.
  The way not taken is to call the rustup name `not-printed`,
  which would be false,
  or to route it,
  which the issue does not ask for.
  What the choice costs is one row the guard cannot fail on,
  and a gap that a later round has to carry.
- No change to `src/shadow_identity/`.
  The way not taken is to spell `vetted_program.rs`'s two paths with the folder's own `path_text`,
  in four crates at once,
  which would cost a change to four copies and would add the folder's quotes to a refusal in each of them
  while buying no safety,
  since both sentences reach `notices::say`.
  The issue's last clause is read here as the brief reads it,
  which is that a change to that folder is made in four crates together,
  and a row of the table is a listing rather than a change.
  What the choice costs is that those two rows rest on a writer in the host crate,
  and the copies check is what keeps the four copies whole while nothing changes.
- `.to_string_lossy()` in the spellings the guard reads.
  The way not taken is `.display()` alone,
  which is 48 lines rather than 108,
  and would leave every printed path spelled through operating-system text unguarded.
  What the choice costs is 79 rows whose text is no printed line,
  and a walk that flags a new environment value or a new child command until a round judges it.

## What was not run, and why

- No container and no guest:
  nothing this round needed a service manager,
  a mount,
  a network or a second kernel,
  and the brief's ban on synthetic load and on host changes made one pointless.
- No `mise run toolchain:install` and no `pnpm install` in the worktree:
  both are banned for a run,
  and no tool was missing.
- No network call of any kind,
  in particular none to OVHcloud or Hetzner,
  and no machine was rented.
- No `package` or `publish:dry-run` task,
  because neither is a check of the code this round changed.
- No `mise run //package/mpm-shadow/cli:release` or `:publish`,
  which publish a release,
  and the brief leaves publishing to the owner.
- No test of the built binary against a hostile home folder,
  for the reason the previous section gives.

## Left running

Nothing.
Every command this round started ran inside a `systemd-run --user --scope` that ended with the command.
The check at the end of the round read `/proc/*/cwd` for a process whose folder is this worktree,
and the only two it found are this session's own `pi` and the shell it runs its commands in.
`systemctl --user list-units --no-pager 'run-p*'` shows no active scope of this round,
and the one active scope of that family belongs to another round's rented check,
whose machine label this report does not name.

## The merges of origin/main

- `88c4b70e2f` is the commit the worktree was made from and the commit `origin/main` stood at when the work began.
- The first merge is commit `27ddcaadc0` (2026-12-01T23:40:29-05:00) of `origin/main` at `bbf7cec743`.
  It brought 53 files,
  and four of them are in this crate:
  `src/nesting.rs` (its doc and the measurement `MAX_NESTING` cites),
  `src/the_limits_this_crate_ships_tests.rs` (one more control),
  a change to `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
  and a new page `doc/the-depth-a-chain-of-mpm-starts-reads-and-the-measurement-beside-the-nesting-limit-2026-12-01.md`.
  None of the four files this round owns was touched,
  and the merge added no line that spells a path:
  the walk flagged 108 lines before it and 108 after,
  and the guard,
  `lint`,
  `lint:types` and `test` were all green on the merged tree.
- The second merge is not a commit:
  `git merge origin/main` answered `Already up to date.`
  because `origin/main` had not moved since `bbf7cec743`,
  so it brought nothing into any place of mine.
  It ran just before the commit that holds this sentence,
  and that commit's own time is the clock's answer for it (`git log --format=%cI`).
  The checks were run again on the merged tree all the same,
  and the whole suite read `Summary [ 23.471s] 1430 tests run: 1430 passed, 6 skipped`
  with the three tests of the new file passing
  (`mpm-shadow-test-at-the-end-2026-12-02T0215.txt`),
  and the tree whose suite ran reads `28b7d5cbb6e1c28c5f60c4efca63c418b9644de1`.

## The commits

- `238340826f` (2026-12-01T23:09:25-05:00),
  docs:
  this report's skeleton,
  one section per step.
- `e226751649` (2026-12-01T23:21:43-05:00),
  test:
  the guard and the table,
  red on the nine lines that reach a report.
- `472cef7e30` (2026-12-01T23:28:38-05:00),
  fix:
  the nine routed through `shown_in_a_sentence`,
  green.
- `7d540a149e` (2026-12-01T23:31:42-05:00),
  test:
  the planted file that breaks the guard,
  red on one finding.
- `c017cc84e8` (2026-12-01T23:33:56-05:00),
  test:
  the planted file removed,
  green.
- `27ddcaadc0` (2026-12-01T23:40:29-05:00),
  the first merge of `origin/main`.
- `b2468b2d0f` (2026-12-01T23:47:48-05:00),
  docs:
  this report written,
  and the dated correction added to the earlier round's report.
- `31d7fd4318` (2026-12-01T23:50:16-05:00),
  docs:
  the edits this report needed after the second merge,
  and the body that carries `Closes #6871`.
- The commits after it add the branch scan's measurement to this report and this list,
  and none of them carries a closing word.
