# before-enter as the precedent for a program on the shell's hot path

Status:
unapproved and non-final.
Done and checked by one Pi run on 2026-12-20;
no independent reviewer checked it.
The run read the files named in each section and ran no test for this record.
What is open:
the owner's choices in [the prompt planning record](../bash-prompt-to-replace-starship.md),
section `What is still to choose`.
This record reports precedent only and recommends nothing for the prompt.
The package `package/before-enter/` has no `SPEC.md`;
its design record is [the before-enter design](../warn-about-or-rewrite-a-typed-command-before-it-runs.md).

## Which segments the first version shows

`before-enter` has no answer:
it is not a prompt and has no segments.

## The language of the program

`before-enter` is a Rust program:
the manifest sets `edition = "2024"`,
and builds crate `monochromatic-before-enter`,
library `before_enter` and binary `before-enter`
(`package/before-enter/cli/Cargo.toml:1-6`,
`package/before-enter/cli/Cargo.toml:36-42`).
The design put "one small Rust program does the matching" to the owner,
who did not object
(`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:105-110`).
The design records no comparison of Rust against other languages.
The release profile is shaped for startup latency:
its comment says every submitted line starts the program,
and it sets LTO,
one code generator unit,
optimization level 3,
unwinding panics,
stripping and overflow checks (`package/before-enter/cli/Cargo.toml:74-82`).
The repository's file-enforcer also fixes that release profile for this crate,
and records that a panic which aborts would leave the typed line in core dumps
(`file-enforcer.config.jsonc:114-128`).

## How a segment gets its value

`before-enter` has no answer:
it is not a prompt,
has no segments,
reads no Git or Google Cloud value and asks no tool for a version.

## How the layout is declared and computed

`before-enter` computes the layout of its question in its own code,
without a layout library:
`question_rows` turns a `Question`,
a marked line and a `ScreenSize` into rows of text
(`package/before-enter/cli/src/answering_the_shell_and_the_person/laying_out_the_question.rs:157-180`),
and `cut_into_rows` and `rows_of_pieces` cut text and place pieces into rows' width
(`package/before-enter/cli/src/answering_the_shell_and_the_person/fitting_text_into_rows.rs:57-117`).
The module comment says everything in that file can be tested without a terminal
(`package/before-enter/cli/src/answering_the_shell_and_the_person/laying_out_the_question.rs:1-10`).

## How a value is transformed

`before-enter` has no answer for masking an account email or for a general template language;
its transformation is the `rewrite` of a rule,
where `replace` is a pattern and `with` is its replacement,
with `$1` and `${name}` for captured text and `$$` for a plain dollar sign,
and every match of `replace` in the text the rule sees is replaced
(`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:448-458`;
`package/before-enter/cli/README.md:153-156`).
Parts of patterns and texts can also be named once in a `strings` section and joined exactly with `concat`
(`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:415-434`;
`package/before-enter/cli/README.md:188-213`).

## The crates it depends on

- `clap`,
  with the `derive` feature,
  describes the command line and its options
  (`package/before-enter/cli/Cargo.toml:45-46`).
- `monochromatic-jsonc-edit`,
  pinned to `=0.2.1` with the `serde` feature,
  reads the `.jsonc` rule files into the types in `rules_as_written.rs`
  (`package/before-enter/cli/Cargo.toml:48-49`).
- `regex` matches rule patterns and expands capture groups in rewrite templates
  (`package/before-enter/cli/Cargo.toml:51-52`).
- `rustix`,
  with the `event` and `termios` features,
  reads single keys from the terminal for the question about a held line
  (`package/before-enter/cli/Cargo.toml:54-55`).
- `serde`,
  with the `derive` feature,
  writes the code that fills those types
  (`package/before-enter/cli/Cargo.toml:57-58`;
  `package/before-enter/cli/src/reading_rule_files/rules_as_written.rs:16-28`).
- `tree-sitter`,
  `tree-sitter-bash`,
  `tree-sitter-fish` and `tree-sitter-zsh` parse a typed line into commands with the shell's grammar
  (`package/before-enter/cli/Cargo.toml:60-64`;
  `package/before-enter/cli/src/reading_shell_text/commands_in_a_line.rs:1-7`);
  the parser setup is in the same file at `:126-202`.
- `unicode-width` counts character and text width for the question layout
  (`package/before-enter/cli/Cargo.toml:65`;
  `package/before-enter/cli/src/answering_the_shell_and_the_person/fitting_text_into_rows.rs:15-42`).
- `portable-pty`,
  as a development dependency,
  drives real bash,
  zsh and fish sessions through a pseudo-terminal in the hook tests
  (`package/before-enter/cli/Cargo.toml:67-69`).
- `tempfile`,
  as a development dependency,
  gives disposable directories for rule-file fixtures and the reported-mistake state
  (`package/before-enter/cli/Cargo.toml:71-72`).
The manifest is its own Cargo workspace root,
and takes external versions from generated workspace dependencies in the catalog
(`package/before-enter/cli/Cargo.toml:84-100`).

## Configuration: format, parser and file locations

The rule files are `.jsonc` files directly in `${XDG_CONFIG_HOME:-~/.config}/monochromatic-dev/before-enter/`
(`package/before-enter/cli/README.md:88-93`;
`package/before-enter/cli/src/reading_rule_files/reading_the_rule_folder.rs:231-274`).
Every `.jsonc` file directly in that folder is read in byte order of its name;
folders and names starting with a dot are skipped
(`package/before-enter/cli/src/reading_rule_files/reading_the_rule_folder.rs:276-347`).
The files are read again on every Enter,
so an edit counts at the next line
(`package/before-enter/cli/README.md:92-93`;
`package/before-enter/cli/src/answering_the_shell_and_the_person/running_the_command_line.rs:160-170`).
A file holds a `strings` section and a `rules` section;
a rule has `name`,
optional `when`,
`on`,
`warn`,
`rewrite`,
`hold`,
`env` and `notify`,
and groups use `sequence` or `parallel`
(`package/before-enter/cli/src/reading_rule_files/rules_as_written.rs:329-353`,
`:455-491`;
`package/before-enter/cli/README.md:134-233`).
`serde` derives deserialization into those types,
while the JSONC document itself is parsed by the repository's `monochromatic-jsonc-edit` through `parse_jsonc_as`
(`package/before-enter/cli/src/reading_rule_files/reading_the_rule_folder.rs:419-452`;
`doc/decision/jsonc-edit-rust-foundation.md:100-121`).
The program also writes a per-shell state file at
`${XDG_STATE_HOME:-~/.local/state}/monochromatic-dev/before-enter/<shell>.state`
holding which mistakes it has told each session,
never typed text
(`package/before-enter/cli/src/answering_the_shell_and_the_person/mistakes_already_shown.rs:188-294`;
`package/before-enter/cli/README.md:256-257`).

## One process per call, and what starting it costs

`before-enter` starts once for each submitted line and leaves nothing running in between
(`package/before-enter/cli/README.md:259-263`;
`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:744-746`).
Measured in alternation on a machine under heavy load,
a check took these multiples of the same hook with the smallest program there is,
as the middle of each measurement:
bash 1.4 and 1.6;
zsh 1.5 and 1.5;
fish 1.3,
1.4 and 2.3 (`package/before-enter/cli/README.md:259-277`).
Single rounds lay mostly between 0.7 and 3,
and the README calls that a few milliseconds for each Enter
(`package/before-enter/cli/README.md:276-277`).
In the `Monochromatic` checkout on 2026-12-20,
the check `before-enter` makes when Enter is pressed took 0.004 to 0.008 s,
in alternating batches (`doc/planning/bash-prompt-to-replace-starship.md:64-73`).
The prior-art record measured starting `/usr/bin/true` from the shell at a median of 1.26 ms in bash,
1.07 ms in zsh and 0.59 ms in fish,
and a prototype that loaded one grammar and compiled example patterns took about twice as long as `true`
(`doc/research/warning-about-or-rewriting-a-typed-command-before-it-runs-prior-art.md:151-173`).

## How the width of text is counted

`before-enter` counts width with the `unicode-width` crate:
`UnicodeWidthChar` gives each character's columns,
where a letter takes one column,
a Chinese character two and a combining accent none,
and `UnicodeWidthStr` gives the width of a whole text
(`package/before-enter/cli/src/answering_the_shell_and_the_person/fitting_text_into_rows.rs:15-42`).
`cut_into_rows` cuts text at the row width,
`rows_of_pieces` places pieces with a gap into rows,
and `rows_behind_cursor` counts how many rows of typed text lie behind the cursor
(`package/before-enter/cli/src/answering_the_shell_and_the_person/fitting_text_into_rows.rs:57-156`).
Characters a terminal would obey or hide are replaced by a visible name in `visible`
(`package/before-enter/cli/src/answering_the_shell_and_the_person/fitting_text_into_rows.rs:158-212`).
The question layout tests check no row is wider than the screen over many row and column sizes
(`package/before-enter/cli/tests/question.rs:291-311`).

## How it hooks into bash

The hook is printed by `before-enter init bash`,
kept as a shell file in the package source and embedded in the binary with `include_str!`
(`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_text_for_each_shell.rs:41-49`,
`:75-86`;
`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:1-177`).
The README tells a person to place `eval "$(before-enter init bash)"` at the end of `~/.bashrc`,
after anything else that changes what Enter does
(`package/before-enter/cli/README.md:57-84`).
It loads only in an interactive shell
(`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:175-177`).
Loading it again is idempotent:
it checks for its own key sequences,
`PROMPT_COMMAND` entry and `PS0` mark
before adding them
(`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:141-174`).

Shell variables and functions:

- Shell variables defined:
  `__before_enter_mark`,
  `__before_enter_at_prompt`,
  `__before_enter_prior`,
  `__before_enter_missing`,
  `__before_enter_session`,
  `__before_enter_maps`,
  `__before_enter_keys` and `__before_enter_old`
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:5-21`,
  `:150`).
- Functions defined:
  `__before_enter_binding`,
  `__before_enter_accept`,
  `__before_enter_check`,
  `__before_enter_prompt` and `__before_enter_load`
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:23-177`).
- `__before_enter_session` is `$$-$RANDOM`,
  passed as `--session` so each shell reports a rule mistake once
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:14-17`,
  `:85`).
- `__before_enter_prior` holds the prior lines of an unfinished command,
  and `__before_enter_at_prompt` is 1 while bash waits for a command and 0 at a `read` prompt
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:6-11`,
  `:40-44`,
  `:63-66`,
  `:137-140`).
- It uses `READLINE_LINE` and `READLINE_POINT` to replace the current line and move the cursor to its end
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:63`,
  `:107-109`).
- It hands `$_` through `__before_enter_check` as its last argument to keep bash's `$_` value
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:53-57`,
  `:155-158`).
- It reads `PIPESTATUS[1]` behind a pipeline to keep trailing line ends in the command substitution
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:81-85`).
- It uses `type -P before-enter` so functions and aliases named `before-enter` are ignored,
  and reports the missing program once
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:69-75`).

Bindings:

- It covers `\C-m` (Enter) and `\C-j` (Ctrl+J) in `emacs-standard`,
  `vi-insert` and `vi-command`
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:18-21`).
- It reads each key's current binding through `bind -m <map> -p`,
  `bind -s` and `bind -X` before changing any,
  and stores it in `__before_enter_old` unless it is already this hook's sequence
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:23-37`,
  `:144-151`).
- It binds two synthetic key sequences in each map:
  `\e[99$index;0~` to the shell function `__before_enter_check $index "$_"` through `bind -x`,
  and `\e[99$index;1~` to the action the key had before
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:152-160`,
  `:40-51`).
- It binds Enter and Ctrl+J to the two-step sequence `\e[99$index;0~\e[99$index;1~`,
  because bash cannot accept a line from inside a function
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:2-3`,
  `:157-160`).
- While the check runs,
  the second step is bound to `redraw-current-line` so nothing runs if the function returns early;
  after a drop in `vi-command` it is bound to `vi-insertion-mode`
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:58-60`,
  `:110-116`).
- The hook installs no shell trap;
  its bash integration is readline bindings,
  `PROMPT_COMMAND` and `PS0`
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:1-177`).

`PROMPT_COMMAND` and `PS0`:

- It appends `__before_enter_prompt` to `PROMPT_COMMAND`,
  using array append when `PROMPT_COMMAND` is an array and a newline-separated append when it is a string,
  and only when its text is not already there
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:161-169`).
- `__before_enter_prompt` sets `__before_enter_at_prompt=1` and clears `__before_enter_prior` before each prompt,
  also after Ctrl+C
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:135-140`).
- It appends `${__before_enter_mark:$((__before_enter_at_prompt = 0, 0)):0}` to `PS0` unless the mark is already there;
  `PS0` is read right before a command runs,
  so this sets the prompt flag to 0 and prints nothing
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:170-173`,
  `:4-5`).
- Those two let the hook skip Enter at `read -e`,
  `vared` and fish `read` prompts,
  as recorded in the prior-art measurements
  (`doc/research/warning-about-or-rewriting-a-typed-command-before-it-runs-prior-art.md:120-130`;
  `package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:64-68`).

Invocation and terminal use:

- It calls `command before-enter check` with `--shell=bash`,
  `--hook=HOOK_MARK`,
  `--session="$__before_enter_session"`,
  `--earlier-lines="${#earlier}"` and `--ask`,
  with the command text on standard input
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:76-86`;
  `package/before-enter/cli/README.md:279-291`).
- The `HOOK_MARK` placeholder becomes a hash of the hook text when the program prints the hook,
  so an open shell with an older hook is told once to open a new terminal
  when the program is updated
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_text_for_each_shell.rs:41-60`;
  `package/before-enter/cli/README.md:332-337`).
- An answer has the word `run`,
  `edit` or `drop`,
  followed by a message count,
  the messages,
  the text to use and an exit-code line;
  anything else is no answer and the line runs as typed
  (`package/before-enter/cli/README.md:302-331`;
  `package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:87-118`).
- If the program was asking and ended without an answer,
  or returned exit code 130,
  the hook writes `\e7\r\n\e[J\e8\e[?25h\e[?7h`,
  restores `stty isig iexten opost < /dev/tty` and keeps the line
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:119-133`).
- When a rule holds a line,
  the program itself opens `/dev/tty`,
  makes it raw,
  draws its question below the cursor and restores the terminal;
  the shell gets one final answer and remembers nothing
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/asking_on_the_terminal.rs:1-10`,
  `:454-477`,
  `:541-566`;
  `doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:613-616`,
  `:764-767`).
- `BEFORE_ENTER=off` in front of a command skips rules for that command and whole-line rules;
  exporting it turns the tool off for that shell
  (`package/before-enter/cli/README.md:235-238`;
  `doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:586-591`).

## Failure and state behavior on the hot path

`before-enter` is a nudge and not a guard:
a missing program,
a failing program or a rule mistake lets the line run as typed
(`package/before-enter/cli/README.md:12-16`;
`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:55-58`,
`:657-683`).
Each mistake is reported once for each shell session and again when its file changes;
the shell session is named by `__before_enter_session` and remembered in the per-shell state file
(`package/before-enter/cli/README.md:256-257`,
`:332-337`;
`package/before-enter/cli/src/answering_the_shell_and_the_person/mistakes_already_shown.rs:188-294`).
It stores which mistakes it has told about and never what was typed
(`package/before-enter/cli/README.md:256-257`;
`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:747`).

## How it is tested against a terminal's screen, and in OdyTTY

Tests are Rust integration tests in `package/before-enter/cli/tests/`;
the Pants task `//package/before-enter/cli:test` runs `cargo nextest run --release`
(`package/before-enter/cli/BUILD:105-120`).
The hook tests drive real bash,
zsh and fish through a pseudo-terminal with a
disposable home and count files a command created rather than reading the screen
(`package/before-enter/cli/tests/hooks.rs:1-6`).
`package/before-enter/cli/tests/common/hooks.rs` starts each shell in a fresh
`tempfile` home with only the variables the test gives it,
puts a symlink to the built binary on `PATH`,
writes the rule files under the home's config folder and writes the hook last in the shell's start file
(`package/before-enter/cli/tests/common/hooks.rs:450-511`,
`:534-597`).
It opens a pseudo-terminal of 24 rows and 120 columns,
starts bash with `--noprofile --rcfile <home>/bashrc -i` and zsh or fish with `-i`,
and reads output on a thread while the test types
(`package/before-enter/cli/tests/common/hooks.rs:476-531`,
`:599-640`).
The test terminal is not a screen emulator:
it answers fish's terminal queries for colors,
cursor report,
device attributes and feature names,
and the test sets the cursor column itself through `put_cursor_in_column`
because the comment says this terminal keeps no screen
(`package/before-enter/cli/tests/common/hooks.rs:317-343`,
`:865-929`,
`:955-966`).
Some hook tests do read raw terminal output for text:
question markers,
warning order,
missing-program messages and escape sequences such as `\x1b[6n` and `\x1b7\x1b[2B\r\n`
(`package/before-enter/cli/tests/hooks.rs:590-593`,
`:844-919`,
`:1399-1431`;
helpers in `package/before-enter/cli/tests/common/hooks.rs:1013-1080`).
The question layout tests do not use a terminal;
they call `question_rows` with chosen `ScreenSize` values and compare rows,
including wrapping,
hidden rows,
named invisible characters and widths counted with `unicode-width`
(`package/before-enter/cli/tests/question.rs:1-12`,
`:103-129`,
`:204-311`,
`:355-380`).
Key-encoding tests compare the byte normalization of classic and newer terminal key encodings without a terminal
(`package/before-enter/cli/tests/keys_in_the_newer_encodings.rs:1-119`).
The review documents were written by Claude Sonnet reviewers of the same vendor as the author,
so they are a second pass and not an independent review;
the gate review says each finding was reproduced before it was believed
(`package/before-enter/cli/doc/what-the-gate-review-found-before-the-first-release.md:1-8`;
`package/before-enter/cli/doc/what-the-review-of-the-question-found.md:1-8`).
A key-encoding fault in bash was found in use in `0.1.0-alpha.7` on OdyTTY 0.17.5 with `shell_key_enhancement = on`,
where the Kitty keyboard protocol sent Esc and Ctrl+C in forms the question did not know;
it was fixed,
and the tests now press Esc,
Ctrl+C,
the arrow down and Enter on the number pad in the newer encodings in all three shells
(`package/before-enter/cli/doc/what-the-review-of-the-question-found.md:111-139`).
Real key presses in OdyTTY 0.17.5 were checked in an invisible window of `monochromatic-nested-wayland-session`;
the reviewers had no tmux and no real terminal window,
so resizing with the question at the bottom,
slow connections,
the Linux console and wide-character alignment are listed as untested
(`package/before-enter/cli/doc/what-the-review-of-the-question-found.md:131-148`).
So `before-enter` was checked in OdyTTY by hand after a fault in use,
and no automated OdyTTY test is recorded.

## Where the package lives, how it is named, built and reaches PATH

The package lives at `package/before-enter/cli`;
its crate is `monochromatic-before-enter`,
its library is `before_enter`,
its binary is `before-enter` and its manifest version is `0.1.0-alpha.10`
(`package/before-enter/cli/Cargo.toml:1-6`,
`:36-42`;
`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:685-690`).
The Pants task `//package/before-enter/cli:build` runs `cargo build --release`;
the debug build runs `cargo build`;
lint runs `cargo check`,
and clippy runs `clippy --release --all-targets -- --deny warnings`;
test runs `cargo nextest run --release`;
package runs `cargo package`
(`package/before-enter/cli/BUILD:5-20`,
`:39-71`,
`:105-137`).
The release task `//package/before-enter/cli:release` dispatches
`package/crate-release/cli/bin/dispatch-release.ts --crate monochromatic-before-enter`;
the release wait expects archives for x86-64 and aarch64 Linux with GNU and musl libc
plus a checksum file
(`package/before-enter/cli/BUILD:175-208`).
The crate is listed as releasable with directory `package/before-enter/cli`,
scope `before-enter/cli` and binary check `before-enter`
(`package/crate-release/cli/releasable-crates.json:199-205`).
The README's install path is to take the archive from GitHub releases for the computer
and put `before-enter` in a folder on `PATH`,
and it says the program is not on crates.io yet
(`package/before-enter/cli/README.md:57-64`).
The design status says alpha versions go to GitHub releases and the owner's
machine-wide tools install the newest from there
(`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:36-39`).
On this machine the Flyline evidence records `command -v before-enter` as `~/.local/bin/before-enter`,
a symlink to a `chromapm` launcher at `~/.local/share/monochromatic-dev/toolchain-global/launchers/before-enter`;
copying that launcher alone failed as `chromapm`,
and the real installed program is
`~/.local/share/monochromatic-dev/toolchain-global/cargo-monochromatic-before-enter/current/before-enter`,
version `0.1.0-alpha.10`
(`doc/planning/bash-prompt-to-replace-starship-evidence/before-enter-in-full-under-flyline-2026-12-20.md:172-181`).
The hook is loaded in the owner's shell start file by
`eval "$(before-enter init bash)"` (`package/before-enter/cli/README.md:66-84`),
and the design says bash,
zsh and fish load the hooks on the owner's machine
(`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:38-39`).

## Tried and rejected that a prompt could meet again

- A shell script for the logic was not chosen:
  the design puts one small Rust program plus a thin hook printed by the program to the owner,
  as an exception to the rule against shell scripts
  (`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:105-110`).
- Acting while typing and acting after acceptance were considered;
  rules act when the line is accepted
  (`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:53-54`).
  After acceptance,
  zsh `preexec` and fish `preexec` could warn but not stop,
  bash `DEBUG` with `extdebug` could stop,
  and none could rewrite
  (`doc/research/warning-about-or-rewriting-a-typed-command-before-it-runs-prior-art.md:134-138`).
- A bash `bind -x` alone swallows commands because it runs a function and never accepts the line;
  the recorded repair is a readline macro that runs the check and then a second key sequence
  (`doc/research/warning-about-or-rewriting-a-typed-command-before-it-runs-prior-art.md:51-55`).
- Holding a line in the shell and asking with a second Enter was rejected:
  the owner called returning control to the shell bad design,
  and the hook no longer remembers a held line;
  the program asks on the terminal and returns one answer
  (`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:124-128`,
  `:615-616`,
  `:764-767`).
- Letter keys `r` and `o` for the question were replaced by numbers,
  with `0` for the original line
  (`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:119-136`).
- Delaying the question's keys was tried in `0.1.0-alpha.5` with 0.7 seconds for Enter
  and 0.2 seconds for other keys,
  then withdrawn:
  the owner said not to add artificial delays,
  so a second Enter answers at once;
  only Escape waits 0.05 seconds because arrow keys begin with the same byte
  (`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:153-158`,
  `:634-644`;
  `package/before-enter/cli/doc/what-the-review-of-the-question-found.md:47-55`).
- `{{name}}` inside strings was refused;
  the owner chose plain JSON pieces with `{ "string": ... }` and `{ "concat": [...] }`
  (`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:71-75`,
  `:415-434`).
- A "first match" group was offered and not taken;
  all matching rules apply in order,
  with groups for sequence or parallel
  (`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:80-82`,
  `:518-540`).
- Pattern engines with look-around were measured and rejected:
  `fancy-regex` stopped itself after 16 to 21 ms at its default limit;
  `pcre2` had no replace function and stopped after 111 to 149 ms;
  `regress` took about 375 ms on a 25-character line with no limit found;
  `resharp` and `forbidden-regex` lack capture groups,
  and `forbidden-regex` also lacks look-around,
  `*` and `+`;
  the Rust `regex` crate was chosen
  (`doc/research/warning-about-or-rewriting-a-typed-command-before-it-runs-prior-art.md:175-205`;
  `doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:66-67`).
- The published `jsonc-parser` crate was rejected for this repository's JSONC reader
  because in a trial it accepted a missing comma and unquoted keys;
  the repository's own parser with optional `serde` was kept
  (`doc/decision/jsonc-edit-rust-foundation.md:100-121`).
- A key sequence to skip rules was offered and refused because in fish a pause inside it does something else;
  the chosen skip is `BEFORE_ENTER=off` on the same line or exported
  (`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:89-93`,
  `:586-591`).
- Fish abbreviations and history search recall such as Ctrl+R were declared undefined with the tool;
  Up arrow recall is not exempt,
  and Ctrl+O and bash vi mode's Enter in replace mode are not covered
  (`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:94-97`,
  `:573-584`,
  `:776-779`).
- In fish,
  repainting at Enter before `execute` merged lines typed ahead into one command;
  before-enter prints messages at `fish_preexec` and asks for no repaint
  (`doc/troubleshooting/fish-runs-lines-typed-ahead-as-one-command-after-a-repaint-in-a-key-binding.md:1-16`,
  `:110-155`;
  `doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md:768-775`).
