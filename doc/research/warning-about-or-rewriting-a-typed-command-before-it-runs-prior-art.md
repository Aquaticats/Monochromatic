# Warning about or rewriting a typed command before it runs: prior art and measurements

Gathered 2026-12-16T20:02:23-05:00
for a proposed tool that matches a typed command line against regular expressions from `.jsonc` files
in bash,
fish and zsh,
then warns about the line or rewrites it.
Nothing here is a decision.

## How the search was done

- GitHub repository searches for abbreviation,
  guard and line-editor tools,
  most of which returned nothing because the phrases were narrow.
  An empty result there is not evidence that no tool exists.
- Most candidates were named from memory,
  then checked through the GitHub API,
  their README,
  or a clone of their source.
- The `search-fetch` server failed to connect,
  so no general web search was run.

## Tools that act on the typed line

### shellfirm

[shellfirm](https://github.com/kaplanelad/shellfirm) (Rust,
Apache-2.0) is the closest on the warning half.
It supports bash,
zsh and fish,
and reads user regex checks from YAML files.
A matching line gets a challenge:
a small math problem,
Enter,
or typing `yes`.
A check can print a safer `alternative`,
and no line rewriting was found in its README or `docs/config.md`.
Its generated hooks are 1,200 to 1,750 lines for each shell,
much of it closing ways around the check.

### tirith

[tirith](https://github.com/sheeki03/tirith) (Rust,
AGPL-3.0) is a security guard with custom regex rules in YAML.
Its rewriting is limited to a narrow,
verified transform for commands that pipe a download into a shell.
Two of its records matter to any similar tool:

- `docs/troubleshooting.md` describes a full disk locking zsh and fish users out of every command,
  because the hook blocks when it cannot create a temporary file.
- `docs/shell-hook-conformance.md` describes a bash Enter binding that swallowed commands,
  because `bind -x` alone runs a function and never accepts the line.
  The repair is a readline macro:
  run the check,
  then a second key sequence that accepts the line only when the check armed it.

### zabrze

[zabrze](https://github.com/Ryooooooga/zabrze) (Rust,
MIT) expands abbreviations in zsh only.
It starts its program on each Space and Enter,
and supports regex triggers,
a `context` regex over the start of the line,
and a cursor placeholder.

### Others

- [zsh-abbr](https://github.com/olets/zsh-abbr):
  zsh abbreviations expanded on Space or Enter,
  with a key to skip expansion.
- [zsh-you-should-use](https://github.com/MichaelAquilina/zsh-you-should-use):
  reminds the user of an existing alias,
  printed before or after the command runs.
- [ble.sh](https://github.com/akinomyoga/ble.sh):
  replaces bash's line editor and has its own abbreviations.
- [flyline](https://github.com/HalFrgrd/flyline) (Rust,
  GPL-3.0):
  replaces bash's line editor from a loadable builtin.
- [destructive_command_guard](https://github.com/Dicklesworthstone/destructive_command_guard):
  regex rules for coding agents rather than people.

## Shells with the feature built in

- xonsh fires `on_transform_command`,
  whose handler returns the replacement line.
- PowerShell's PSReadLine has `CommandValidationHandler`,
  which may change the line or refuse it.
- fish has `abbr --regex --function`,
  which must match one whole token.

## Where a hook can sit, measured

Versions:
bash 5.3.20,
zsh 5.9.2,
fish 4.9.3,
each driven through a pseudo-terminal.

### When the line is accepted

A prototype warned,
held the line,
and rewrote it in all three shells.
History kept the rewritten line.
It also worked after a copy of this machine's real bash,
zsh and fish configuration had loaded.

- zsh:
  a function replaces the `accept-line` widget,
  so any key that runs that widget is covered.
- bash:
  the Enter key runs a two-step readline macro.
- fish:
  the Enter key runs a function.

On an unfinished multi-line command,
bash and zsh call the hook for each line,
while fish hands over the whole text each time.

Further runs on 2026-12-16T20:46:18-05:00 found:

- A line or a block brought back with Up arrow reaches the hook in all three shells,
  also after a copy of this machine's real configuration had loaded.
- bash and zsh can give the hook every line of an unfinished command,
  and the tree-sitter grammars then do not report a here-document's body as commands.
- The hook also runs for answers typed at `read -e`,
  `vared` and fish's `read`.
  It can tell these apart by `PROMPT_COMMAND` and `PS0` in bash,
  `CONTEXT` in zsh,
  and `status current-command` in fish.
- The fish grammar gives `FOO=1 git push` as one command text,
  without marking the assignment.

### After the line is accepted

- zsh `preexec` and the `fish_preexec` event could warn and could not stop the command.
- bash's `DEBUG` trap with `extdebug` could stop it.
- None of the three was made to rewrite the line.

### While typing

A warning before Enter worked in all three shells.
zsh checked on every redraw;
bash and fish were tested on the Space key only.

### fish abbreviations

A catch-all regex abbreviation was called with one token at a time,
never with the whole line.

## Cost of starting a program for each line

Starting `/usr/bin/true` from the shell added a median of 1.26 ms in bash,
1.07 ms in zsh and 0.59 ms in fish over an empty loop.
The fish runs ranged from below zero to 1.27 ms,
so that figure is within noise.
This is a floor:
a real helper also reads its rules and compiles its expressions,
which the next paragraphs estimate.

On 2026-12-16T20:52:48-05:00 a stand-in program was timed against `/usr/bin/true`,
in interleaved rounds started from Python.
It loads one tree-sitter grammar,
compiles the example patterns,
and splits and matches one line of four commands.
It took about twice as long as `true`
(median ratio 1.92 for the bash grammar,
1.90 for zsh and 1.98 for fish;
rounds from 1.47 to 3.54),
which added about 1 ms.
It does not read rule files,
and it leaves out the shell's own work in the hook,
so the finished program still needs its own measurement.

## Regular expression engine

The Rust `regex` engine rejects look-around,
as `rg` showed for `codex(?!.*--no-daemon)`.
A rule such as "codex without `--no-daemon`" therefore needs a second expression that must not match,
or another engine.
shellfirm solves the same need with a `NotMatches` filter.

### Engines with look-around, measured

Added 2026-12-16T20:10:28-05:00.

- `fancy-regex` 0.21.0 has look-around,
  capture groups and replacement.
  On a pattern made to backtrack it stopped itself after 16 to 21 ms,
  at its default limit.
- `pcre2` 0.2.11 has look-around and capture groups but no replace function.
  It stopped itself after 111 to 149 ms.
- `regress` 0.12.0 has both too,
  took about 375 ms on a 25-character line,
  and no limit was found in its API.
- `resharp` 0.8.2 has look-around,
  intersection and complement without backtracking,
  but no capture groups,
  which a rewrite needs.
- `forbidden-regex`,
  from this repository,
  has intersection and complement,
  but no capture groups,
  look-around,
  `*` or `+`.

## Splitting a line into commands

The tree-sitter grammars for bash (0.25.1),
zsh (0.64.3) and fish (3.6.0) each found every command in the few lines tried,
including one nested in a command substitution and a quoted `;`,
in under 1 ms.
The fish grammar reports an error unless the line ends in a newline.
zsh can also split a line itself with `${(z)BUFFER}`,
and fish with `fish_indent --dump-parse-tree`;
no equivalent was found for bash.
