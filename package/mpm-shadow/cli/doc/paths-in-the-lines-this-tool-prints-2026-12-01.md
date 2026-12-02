# Paths in the lines this tool prints

Unapproved and non-final.
The owner declares completion.
This file is the round's report,
one section per step of its task.
It was written before the first measurement and is kept current as the round goes.
The run that wrote it was ended once by a provider's server error and resumed,
and the work it reports is the same work it would have done without that pause.

The round's task:
every path `mpm-shadow` prints inside a command a person pastes is quoted for a shell,
no path can add a line to what the tool prints,
and a control holds each.
The finding it starts from is the last item of the earlier round's record:
`package/mpm-shadow/cli/doc/the-repairs-a-record-that-cannot-be-read-or-written-prints-2026-12-01.md`,
section "What was not verified,
and why".
That item says a path holding a newline or a terminal escape was not measured,
and that it is not mended.
The repository's rules for this are two quotes.
"Text crossing syntax boundaries obeys destination grammar:
encode at final interpolation."
And "Tests for code emitting another syntax include adversarial boundary cases:
delimiters,
escapes,
quotes,
newlines,
traversal tokens,
command separators,
source-escaped variants."

The work rests on `main` at `023d805db5`,
and the branch merged `origin/main` three times,
the last of them `df0c5005dd`.
Everything below ran in a worktree of this repository,
in throwaway accounts under this round's scratch folder,
with no `mpm`,
`mpm-shadow` or `mise` verb that installs,
upgrades,
prunes or removes anything on this workstation.

## Step 1: the reproduction, before the mend

One script ran this branch's start build,
`mpm-shadow 0.2.7-alpha.32`,
in seven throwaway accounts.
Each account's home folder is named `home` followed by the value under test,
so the machine-wide plan,
the lock,
the record of locks,
the checkout and its worktrees all carry it.
`HOME`,
`PATH=/usr/bin:/bin` and nothing else is given to the program.
Three surfaces were measured in each account.

- The record sentence:
  the machine-wide plan declares no tool,
  and the record is written by hand and made `chmod 000`,
  so `mpm-shadow install --global --lockfile-only` stops at the record.
- The worktree remedy's commands:
  a checkout whose plan declares no tool and whose lock this tool wrote,
  a `git worktree` locked and its directory moved aside,
  so `mpm-shadow prune --toolchain` refuses and names
  `git worktree unlock <the worktree>` and `git worktree remove <the worktree>`.
- The lock remedy's command:
  a second checkout whose plan declares no tool and whose lock holds `not a lock at all`,
  so `mpm-shadow prune --toolchain` refuses,
  and its sentence names `git checkout HEAD -- <the lock>`

What the seven values printed,
before the mend,
in the words a real shell's own parser makes of each printed command
(`bash --norc --noprofile -c 'set -- <the arguments>'`,
which starts nothing):

- `a space`:
  the record sentence named both files and stood on one line.
  The two worktree commands came out as `git worktree unlock …/accounts-before-the-mend/1/homea space/treea space`,
  and bash read **five** words of the arguments:
  `…/homea`,
  `space/treea`,
  `space`.
  The command named two paths that do not exist and left the worktree locked.
  The lock command read seven words for the same reason.
- `it's`:
  bash read the two worktree arguments as three words and dropped the quote:
  the last word was `…/homeits/treeits`,
  not the folder's name.
  The lock command read three words with the quotation mark gone.
- `a "double" quote`:
  the commands were read as seven words,
  the path cut where the second double quote began.
- `a\nline`:
  the record sentence came out as **five** lines.
  Its second line began `line/.config/monochromatic-dev/toolchain/toolchain.lock.json: the record …`,
  and with the seventh value,
  a home folder named `a\nmpm-shadow install --global`,
  the second line began `mpm-shadow install --global/.config/…`:
  the path had written a line that starts with a command.
  The worktree command's path was cut at the newline by git itself
  (`git worktree list --porcelain` writes a worktree's path as it is,
  so git reported only `worktree …/homea`
  and put the rest of the name on the next line),
  which is a limit of git and not of this tool.
  The lock command,
  whose path this tool builds itself,
  carried the raw newline,
  and the sentence became three lines.
- `an\u{1b}[31mescape`:
  the printed command carried the escape byte itself,
  so the terminal that showed the line coloured everything after it,
  and bash did read one word with the byte in it.
  The record sentence carried the raw byte as well.
- `a $dollar $(id) sign` and `a soft\u{00ad}hyphen` (the two further values the controls use):
  both stood on one line before the mend,
  and the `$` and `(` reached the printed command unquoted,
  where a shell reads them as syntax.
- `plain`,
  the control account:
  one line for the sentence,
  and one word for each command's path.

The whole of each stream is in the round's scratch folder,
`keep/logs/1-space-…` through `keep/logs/7-newline-then-a-command-…`,
and the words bash read out of every printed command are in the file
`keep/logs/the-words-a-shell-makes-before-the-mend.txt`.

The same seven accounts were run again against the build this branch leaves,
and the difference is in `keep/logs/after-the-mend/` and in the file
`keep/logs/the-words-a-shell-makes-after-the-mend.txt`:

- Every record sentence is one line
  (`1 line ends` for all seven),
  and each path is shown with its line break as `\n` and its escape as `\u{1b}`:
  `…/accounts-after-the-mend/7/homea\nmpm-shadow install --global/.config/…`.
- Every worktree command is quoted:
  `git worktree unlock '…/homea space/treea space'`,
  `git worktree unlock '…/homeit'\''s/treeit'\''s'`,
  `git worktree unlock $'…/homean\x1b[31mescape/treean\x1b[31mescape'`,
  and bash read exactly two words,
  `unlock` and the worktree's own bytes,
  for all four values git can report.
- The lock command reads `checkout`,
  `HEAD`,
  `--` and the lock's own bytes,
  for the space,
  the two quotes,
  the escape and the soft hyphen.
  Its newline arm is held by the unit control below,
  because git cannot report a worktree whose path holds one.

## Step 2: every printed line that holds a path

There are two places a path becomes text of a line,
and they are the two the task asks about.

- **Inside a command a person pastes**,
  which is a backticked span of a sentence:
  `git worktree unlock <path>`,
  `git worktree remove <path>` and `git worktree remove --force <path>`
  (`src/toolchain/worktrees.rs`,
  four sentences),
  `git checkout HEAD -- <path>`
  (`src/toolchain/manager_installs/what_the_known_locks_name.rs`),
  `chmod +x <path>` (`src/start_failure/path_commands.rs`),
  `chmod +x <path>` (`src/start_failure/cause_and_remedy.rs`),
  `cp --archive <path>/. <path>`
  (`src/toolchain/install_archive/a_failed_download_names_the_copy_it_cannot_publish.rs`),
  and the tool id inside `mpm update <id>` and `mpm-shadow update -g <id>`,
  which is a tool id and not a path but is the same question to a shell
  (`shell_word` in `src/toolchain/cargo_installs/the_older_lock_sentence.rs`,
  which now delegates to the one rule).
  No printed command of this crate names a path and was overlooked:
  the search was every `format!` of `src` whose text holds both a backtick and a `.display()`,
  and every backticked span of `src` that holds a `{}` placeholder,
  and each of those is listed above or is a name and not a path
  (`pnpm remove --global <package>`,
  `uv tool uninstall <tool>`,
  `rustup toolchain uninstall <name>`,
  `bin remove <name>`,
  `rustup toolchain install <channel>`).
- **Inside a sentence**:
  two hundred and twenty-six such interpolations stand in sixty-seven files of `src`
  (`grep -rn 'shown_in_a_sentence('` over `src` without the crate's test modules and without the rule's
  own file reads 228 calls,
  of which the two line writers are the other two),
  and each shows its path with the sentence rule where the path is interpolated,
  so the sentence's own line cannot grow a second line from it.

What does not go through those two:
`notices::report` writes a report's text as given,
because a report is a document whose line ends are its reader's grammar.
No path reaches it any more:
the JSON document of `bin --json` escapes its own strings,
the lock's text and the sync,
status and update reports interpolate none,
and the two lines the shadow adds to mpm's `--version` and `--help` name the real mpm's path and
show it themselves (`src/shadow_notice.rs`).

A later round's correction of 2026-12-01T23:28:38-05:00.
Nine lines did reach it with a path spelled by `Path::display`:
seven in `src/toolchain/postinstall_links.rs`,
one in `src/toolchain/old_copy_apply.rs`,
and one in `src/toolchain/cargo_installs/the_older_lock_sentence.rs`,
which the sync report and the status report both carry.
They are routed through `shown_in_a_sentence` now,
and the round that found them is
`package/mpm-shadow/cli/doc/the-guard-that-no-printed-line-shows-a-path-without-the-rule-2026-12-01.md`.

## Step 3: the two functions and where they are called

Both live in `src/a_path_in_a_printed_line.rs`,
which is the crate's one statement of each grammar a printed path obeys.

`quoted_for_a_shell(path: &Path) -> String` is the command rule:
a path whose bytes are all letters,
digits or `@%+=:,./_-` is written as it is;
a path that is text with no character nobody can see is written inside single quotes,
with each single quote closed,
escaped and reopened (`'…it'\''s…'`);
and a path holding a line break,
a tab,
a carriage return or a byte that is no text is written in the `$'...'` form
(`$'…\x1b[31m…'`),
which is the one spelling of such a byte that stays on one line.
It is called at the eight places listed in step 2
(`grep -rn 'quoted_for_a_shell('` over `src` reads eight calls,
two of them the pair of paths in one `cp` command),
and `shell_word` delegates to it so the tool id inside a printed command cannot be quoted two ways.

`shown_in_a_sentence(path: &Path) -> String` is the sentence rule:
every line break,
carriage return,
tab,
C0 control,
DEL and C1 control becomes `\n`,
`\r`,
`\t` or `\u{..}`,
a byte that is no text becomes `\xHH`,
and every other character is as it is.
It is called at the two hundred and twenty-six interpolations of step 2,
and once more inside `notices::say_on` and `notices::report_line_on`,
which pass the whole line they were handed as a path:
that is what makes "no path can add a line to what the tool prints" hold for the operating
system's own words and for a tool id as well as for a path,
and it is why a line written twice through the rule is unchanged
(the rule is idempotent).

What the sentence rule leaves as it is,
and why,
is written beside it:
a backslash,
because a printed line carries commands whose `$'...'` spelling is made of backslashes that
belong to the shell's grammar;
a backtick,
because the backticks of a sentence delimit the commands in it;
and a character no terminal acts on such as a soft hyphen.
So the shown form is not one a reader can read back byte for byte,
and a path holding a backtick still ends the backticked span it stands in.

The git wrapper's crate did the same for its printed commands in merge `f8b4133855`,
and this round took its shape from there:
the rule is stated once,
the quoting of a value is decided by its bytes,
and a control reads the printed text with a shell's own parser rather than comparing it with a
string the printer built.

## Step 4: the controls, red first

Two controls in `tests/printed_remedy/`,
with the reader they share in `the_words_a_shell_makes_of_a_printed_command.rs`:

- `a_path_in_a_printed_sentence_cannot_end_the_line` runs the built binary's
  `install --global --lockfile-only` in an account whose home folder's name holds each of the seven values,
  and asserts that everything the run printed is one line,
  that no control character stands inside it,
  and that the value is shown (`home a\nline` as `homea\nline`).
- `a_path_in_a_printed_command_reaches_a_shell_as_one_word` runs `prune --toolchain` in a checkout
  whose locked worktree's directory is gone,
  takes the two commands out of the line the tool printed,
  and asserts that the parser and a real `bash` both read `worktree`,
  `unlock` and the worktree's own bytes.
- `a_lock_the_remedy_names_reaches_a_shell_as_one_word` reads
  `the_remedy_for_a_lock_that_is_not_a_lock` for each of the seven values,
  asserts the sentence is one line,
  and asserts that `checkout`,
  `HEAD`,
  `--` and the lock's own bytes are what a shell reads;
  this is the arm that holds a path holding a line break,
  which git cannot report a worktree for.

All three failed on the tree the branch started from,
and their failure output is `keep/logs/red-before-the-mend-of-the-three-controls.log`:
`Summary [ 0.096s] 3 tests run: 0 passed, 3 failed`,
the first with `the sentence is one line for a home folder named "a\nline"`,
the second with `assertion left == right failed: the printed command 'git worktree unlock …/homea space/treea space' reads as […5 words…]`,
and the third with
`the printed command 'git checkout HEAD -- …' is not one a shell reads: a single quote is never closed`.
After the mend the same three read `Summary [ 0.354s] 9 tests run: 9 passed`
(`keep/logs/green-after-the-mend-of-the-three-controls.log`),
which is the three controls with the six unit controls of the two rules beside them.

The two controls of `f1068a30ee` stay green:
`the_record_repair_runs_as_printed_once_the_record_is_mended_and_not_before` and
`the_keep_line_names_the_plan_before_the_command_that_needs_it` are in
`tests/printed_remedy/the_record_repairs_run_as_printed_where_they_are_pasted.rs`,
and both pass in the suite runs above.

Six unit controls beside the rules read the two functions on their own:
a plain path stays bare,
an empty path is an empty word,
each awkward path is one word a real `bash` reads back,
a path of bytes that are no text keeps every byte,
an awkward path is shown with the unseeable escaped,
and no shown path holds a character nobody can see.
`notices_tests::a_line_this_crate_says_carries_no_character_a_reader_cannot_see` holds the
two writers that carry a sentence.

## Step 5: the README sentence

In "The record of the locks this tool has read or written …",
after the sentence that says the command comes last,
the README now says:

"A path in such a sentence is shown with every character nobody can see escaped,
so a folder named with a line break or a terminal escape cannot end the line the sentence is on,
and a path inside one of these commands is quoted as one word a shell reads back,
so a folder named with a space or a quote still reaches the program as one path
(`src/a_path_in_a_printed_line.rs`,
and `tests/printed_remedy/a_path_in_a_printed_line_is_quoted_for_a_shell_or_shown_on_one_line.rs`
reads the words a shell makes of each printed command)."

## What was run, and what it printed

- `mise run //package/mpm-shadow/cli:lint` (`cargo check`) exits 0 on this tree.
- `mise run //package/mpm-shadow/cli:lint:types`
  (`cargo check`,
  then `cargo clippy --release --all-targets -- --deny warnings`) exits 0 with no warning.
- `mise run //package/mpm-shadow/cli:test` (`cargo nextest run --release`) reads
  `Summary [ 52.627s] 1365 tests run: 1365 passed, 6 skipped` before the merge of `origin/main`,
  `Summary [ 47.149s] 1391 tests run: 1391 passed, 6 skipped` after the first merge of `origin/main`
  (`keep/logs/the-whole-suite-after-the-merge-of-origin-main.log`),
  `Summary [ 47.364s] 1391 tests run: 1391 passed, 6 skipped` after the linter's findings were mended
  (`keep/logs/the-whole-suite-final.log`),
  and `Summary [ 47.377s] 1391 tests run: 1391 passed, 6 skipped` after the second
  (`keep/logs/the-whole-suite-after-the-second-merge.log`).
- The suite names that run include
  `monochromatic-mpm-shadow::printed_remedy a_path_in_a_printed_line_is_quoted_for_a_shell_or_shown_on_one_line::…`
  with its three controls,
  `monochromatic-mpm-shadow a_path_in_a_printed_line::a_path_in_a_printed_line_tests::…` with its six,
  `notices::tests::a_line_this_crate_says_carries_no_character_a_reader_cannot_see`,
  `toolchain::across_roots_tests::the_hint_names_the_tool_as_one_shell_word_and_names_no_mise_task`,
  and `printed_remedy::the_record_repairs_run_as_printed_where_they_are_pasted` with both of the
  earlier round's controls.
- `monochromatic-lint` was run from this worktree's root on each of the seventy-nine files the branch touches.
  No finding stands on a line this branch wrote:
  the check compares each Markdown finding's line with the lines the branch's own diff adds,
  and it read `findings on the branch's own lines: 0`.
  What is left in those files is one hundred and sixty warnings of `markdown/semantic-line-breaks-at-no-boundary`,
  eighteen errors of `markdown/semantic-line-breaks`,
  and two errors of `rust/max-lines`,
  every one of them on a line another round wrote:
  `src/shim.rs` has 303 code lines and `src/toolchain/manager_installs/the_sentences.rs` 302 on
  `origin/main` as well (`rust/max-lines`,
  measured on `git show origin/main:` copies of both files),
  and the branch keeps those counts by naming the rule by its full path in them.
  `monochromatic-lint` cannot run its `rust/avoidable-closure` rule on this machine:
  it answers `core/processing-failure`,
  `could not compile libc (build script)` with `Error: environment variable not found: RUSTUP_TOOLCHAIN`,
  for every file it is given,
  including files this branch does not touch.
- Each Markdown file this branch writes was rendered once with `pandoc --from=gfm --to=html5` and read.

## What was not verified, and why

- A path holding a backtick still ends the backticked span it is printed inside.
  No escaping of a line can mend that,
  because the backtick is the delimiter the sentence uses for its commands,
  and escaping every backtick would end those spans itself.
  The git wrapper's crate reached the same limit and recorded it.
- A path that is not valid UTF-8 is shown as `\xHH` in a sentence,
  and was not printed by a real run:
  no account of this round could be named with such a byte through the shell that made it.
- The shell named in the README sentence is a POSIX shell,
  and the `$'...'` form a path with a control character is quoted in is read by bash,
  zsh and ksh and not by `dash`:
  a person whose `/bin/sh` is `dash` and whose path holds a line break sees
  `$'…'` arrive as a word with a literal `$` in it.
  No control of this round ran `dash`.
- The worktree command surface was not reachable with a path holding a line break,
  because git's own `worktree list --porcelain` writes the path as it is and the tool reads only
  the part before the break;
  the unit control holds the crate's own command instead.
- `report`'s own line ends were not escaped,
  and a report of several lines that interpolated a path was not measured:
  no such report exists after this branch,
  and the sentence rule is applied at the path instead.
  A future report that interpolates a bare path would break the claim,
  which the control on the two line writers cannot see.
- `monochromatic-lint`'s `rust/avoidable-closure` rule could not run on this machine (above),
  so nothing here rests on it.

## What this round chose, the way not taken, and what each costs

- The sentence rule is applied at every path interpolation,
  and once more to the whole line in the two writers a sentence leaves by.
  The way not taken is the writer alone,
  which needs one call and covers every line,
  and which cannot tell a report's own line ends from a character a path carries:
  it would have had to escape a report's structure or leave `report` out,
  and leaving it out is what broke the claim for the shadow's `--version` and `--help` lines.
  The cost of the way taken is two hundred and twenty-six call sites and the discipline to keep them.
- The sentence rule shows a control character and does not quote the path,
  so a person reading a sentence cannot paste the path from it.
  The way not taken is to quote it in the sentence as `path_text` does in `shadow_identity`
  (between double quotes),
  which reads better in prose and costs a change to every sentence's words and to every control
  that pins one.
  The commands are where a path is pasted from,
  and those are quoted for a shell.
- A path holding a line break is quoted in the `$'...'` form even when it is text,
  rather than inside single quotes with the break kept.
  The way not taken keeps a POSIX-only spelling and costs a raw line end in the middle of a printed command,
  which is the defect this round mends.
- The rule lives at the crate root (`src/a_path_in_a_printed_line.rs`) rather than under `toolchain`,
  because the shim,
  the notice writer and the toolchain all print paths,
  and a module under `toolchain` would put the shim's rule behind the toolchain's tree.
- Nothing was changed in `src/shadow_identity/`,
  which four crates share byte for byte:
  its `path_text` is the rule this round's sentence function follows,
  and the diff of that folder is empty.

## What was not run, and why

- No release,
  no publish and no workflow dispatch.
- No `mise run toolchain:install` and no `pnpm install` in the worktree:
  this branch adds no workspace package and changes no `package.json` dependency,
  so no `pnpm-lock.yaml` entry is owed.
- No lint configuration was changed.
- No container and no rented machine:
  this crate's check,
  clippy and tests ran on the workstation,
  as the project's decision allows for this crate.
- No command of this round carried `sudo`,
  and every `systemctl` or `systemd-run` was `--user` with `--slice=agent-work.slice`;
  every build,
  test and fixture run was a `systemd-run --user --scope` with `MemoryMax`,
  `CPUQuota`,
  `TasksMax`,
  `IOWeight=1` and `RuntimeMaxSec`.
- No `mpm`,
  `mpm-shadow` or `mise` verb that installs,
  upgrades,
  prunes or removes anything on this workstation:
  every `mpm-shadow` this round ran was the worktree's own build,
  in a throwaway `HOME` under the scratch folder.

## Left running

No process,
`systemd-run` unit,
container or guest of this round is left.
`systemctl --user list-units` names one unit of this run's own name,
which is the driver service this run is,
and nothing else;
`ps` shows no `mpm-shadow`,
`cargo` or `monochromatic-lint` of this round,
and no process has this worktree as its working folder but this run's own shell.

The two scripts that produced the logs are in the scratch folder's `keep/logs/`:
`reproduce-the-five-kinds-of-path.sh` and `read-the-printed-commands.py`.
The pause this run was ended by cleared everything in the scratch folder beside `keep/`,
so both were written again from the round's own record after it,
and the one reader was run once more over the logs before this line was written.

## The commits

- `3bbedfa48d` is the report file,
  which came before the first measurement.
- `cc3478154b` and `c30c55c700` are the report's commit list and its closing section,
  which came after the pause.
- `3a426a796e` is the three controls and the reader they share,
  red on the tree they were written against.
- `540a3b792b` is the two rules and the command sites.
- `f62efa8596` is the showing rule at every printed path of `src`.
- `0458666a7c` is the README sentence.
- `0cbf1c1aca` is the first merge of `origin/main`,
  whose one conflict was the version-directory prune `origin/main` restructured:
  it is taken as `origin/main` wrote it,
  with the showing rule applied to the four paths it prints.
- `f2c4e64345` is the borrow clippy found in that merge's one line.
- `69934c08ab` is the linter's findings on this branch's own lines,
  mended.
- `17d201eefa` is this report.
- `df0c5005dd` is the second merge of `origin/main`,
  which reported no conflict.
