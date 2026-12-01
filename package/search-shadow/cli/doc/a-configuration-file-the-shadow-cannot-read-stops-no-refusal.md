# A ripgrep configuration file the shadow cannot read stops no refusal

Status:
unapproved and non-final.
The owner declares completion.
Measured on 2026-12-01 with ripgrep 16.0.0 (rev `669cb4c755`) and this crate at `0.2.3-alpha.4`.
The finding this file is about is M1 of `second-pass-read-of-0.2.3-alpha.4-of-2026-12-01.md`.
Mended by commit `ee18d2d3b5`,
committed at 2026-12-01T06:54:09-05:00,
on the branch that wrote this file:
`fix/search-shadow-cli-a-ripgrep-configuration-file-that-cannot-be-read-leaves-every-refusal-standing`.

## What ripgrep itself does with each state of the file

Every state below was measured by running the installed ripgrep in a repository holding a visible file,
a hidden file,
an ignored file and a file in a subdirectory,
with `RIPGREP_CONFIG_PATH` naming that state and standard input at `/dev/null`:

- **Unset**:
  no file is read.
- **A regular file holding `--hidden`**:
  the word applies,
  so a hidden file is searched.
- **Missing**:
  one warning,
  `rg: failed to read the file specified in RIPGREP_CONFIG_PATH: <path>: No such file or directory (os error 2)`,
  and then the search runs with the command line alone.
- **Mode `000`**:
  one warning naming `Permission denied (os error 13)`,
  then the same search with the command line alone.
- **A directory**:
  one warning naming `Is a directory (os error 21)`,
  then the same search with the command line alone.
- **Bytes that are not valid UTF-8**:
  ripgrep parses the file's bytes,
  not its text.
  A byte that is not UTF-8 on a `#` comment line is skipped,
  and the `--hidden` below that line applies.
  Such a byte inside a word is the word ripgrep then uses,
  and where that word is the pattern ripgrep stops:
  `rg: pattern given is not valid UTF-8`,
  exit code 2.
- **A pipe fed `--hidden`**:
  ripgrep reads the pipe and the word applies.

So a missing file,
an unreadable file and a directory each leave ripgrep searching the command line as it was typed,
and with every one of these states `rg -rl PATTERN` prints `l` in place of each match and exits 0.

## What the shadow did before this change

It read the file only when it was a regular file whose bytes were valid UTF-8,
and for every other state it declined to decide at all,
so the three refusals it exists for no longer ran:
`rg -rl PATTERN` printed `l`,
a `--hidden` walk with no search path walked the repository,
and a pipe beside a named path was dropped without a word.

## What it does now

The words the refusals decide on are the command line's whenever the file is not a regular file the shadow can read,
because those are the words ripgrep itself parses in every such state.
The `-r` refusal therefore stands in all of them,
and so do the pipe refusal and the wide-walk refusal for a file that cannot be read at all.

The reading refuses no search a person needs because the command line is exactly what ripgrep runs:
a search that names its path and widens nothing is never refused,
and a file that cannot be read cannot narrow anything either,
since ripgrep discards all of it.
It lets through none the rule stops because the rule is about words a person types,
and a configuration file can neither undo a `-r` (`rg --no-replace` answers `unrecognized flag`,
measured) nor make a typed `--hidden` with no path a bounded walk.

One state is treated differently,
because ripgrep reads words the shadow must not read:
a pipe,
a socket or a device is neither a regular file nor a directory,
and its bytes go to one reader only.
There the `-r` refusal still decides,
since no file's word can turn replacement off,
and the pipe refusal and the wide-walk refusal decline,
because either would rest on a word the shadow never saw.

## The controls

`tests/shim.rs` holds one end-to-end control per state the finding names,
each of them red before this change:

- `the_typed_refusals_stand_when_the_configuration_file_is_missing`
- `the_typed_refusals_stand_when_the_configuration_file_may_not_be_read`
- `the_typed_refusals_stand_when_the_configuration_file_is_not_valid_text`

Each drives `rg -rl needle`,
`rg --hidden needle` at a repository root and a pipe beside a named path,
and holds each to exit code 2 with the real tool not started,
then holds `rg needle .` to exit 0,
which is the search a person needs that the state must not cost.

`src/rg_config_tests.rs` holds the reader's own answers,
one test per state,
and `src/policy_tests.rs` holds that a file that cannot be read leaves the wide-walk refusal standing,
that a path whose words cannot be known leaves it declining,
and that a typed `-r` is refused in both.

## What is left open

A pipe,
a socket or a device named by `RIPGREP_CONFIG_PATH` can add a widening flag the shadow never saw,
so a wide walk beside one is not refused.
A regular file that changes between the shadow's read and ripgrep's read can differ in the same way.
The README names both.
