# A `--no-config` that is a pattern leaves the configuration read standing

Status:
unapproved and non-final.
The owner declares completion.
Measured on 2026-12-11 with ripgrep 16.0.0 (rev `669cb4c755`) and this crate at `0.2.3-alpha.9`.

## What ripgrep itself does

`RIPGREP_CONFIG_PATH` names one file whose words ripgrep prepends to the command line,
so the walk that file widens is the walk that runs.
The flag `--no-config` stops that read,
but only where ripgrep parses it as a flag:

- `rg -e --no-config`,
  `rg --regexp --no-config`,
  `rg -ne --no-config` and `rg -e--no-config` search for the
  word `--no-config`:
  the word after a value-taking flag is that flag's value,
  so the file is still read,
  and with a file holding `--hidden` the run names a hidden file.
- `rg --regexp=--no-config` and `rg -e=--no-config` spell the same value inside one word,
  so no word of ripgrep's grammar is the switch there either,
  and the file is still read.
- `rg -- --no-config` searches for the word too:
  every word after `--` is positional.
- `rg --no-config -e --no-config` reads no file:
  the first word is the flag,
  so only the visible file is searched.
- `rg --glob --hidden --files` lists no file,
  which is how a long flag's value was shown to be the next word even when it starts with a dash.

## What the shadow did before this change

It read the file only when no word of the command line equalled `--no-config`,
so a `--no-config` that was the pattern of `-e` or `--regexp` stopped the read.
The file's `--hidden` then never reached the reading,
the wide-walk refusal saw a bounded walk,
and the real tool walked the repository's hidden files:

- `rg -e --no-config` and `rg --regexp --no-config` exited 0 and named the visible file and the hidden one,
  where the two commands are the very wide walk the refusal exists for.
- A search path beside the same words was never refused,
  so the miss cost a refusal and not a search:
  `rg -e --no-config .` runs either way.

## What it does now

The question is ripgrep's own grammar rather than a comparison of the words:
`rg_flags::command_line_stops_config` walks the command line the way the walk reader does,
steps over the value of a long flag without `=`,
steps over the value of a one-letter cluster ending in a value letter,
and stops at `--`.
It reads the same flag lists as `walk_reader::describe_walk`,
so a flag added to those lists is a value or a flag for both readers and no second list can drift from them.

So the file is read whenever ripgrep reads it,
its `--hidden` widens the walk the shadow refuses,
and the switch still stops both reads where ripgrep parses it as a flag.

## The controls

`src/rg_config_tests.rs` holds `no_config_as_a_value_does_not_stop_the_read`:
eleven command lines whose `--no-config` word is a value,
a word after `--` or part of a value with `=`,
each of which must leave the file's words in the reading,
and one command line whose `--no-config` is the switch,
which must stop it.
Red before the change on `["-e", "--no-config"]`,
which answered `NotRead`.

`tests/shim.rs` holds `a_no_config_pattern_is_not_the_switch_that_stops_the_read`:
with a configuration file holding `--hidden` at a repository root,
`rg -e --no-config`,
`rg --regexp --no-config` and `rg -ne --no-config` must be refused with the exit code 2 and
the real tool not started,
`rg -e --no-config .` must run,
and `rg --no-config -e --no-config` must run.
Red before the change on the first command line,
which exited 0 and reached the real tool.

The typed refusals stand in the same run:
`rg --hidden needle` at a repository root is still refused,
and `rg --hidden needle .` and `rg needle .` still run.

## What is left open

A flag the shadow cannot place ends the walk's value reading where `walk_reader` ends it,
and ripgrep refuses such a command line before it searches,
so no search a person needs turns on that case.
A configuration file that changes between the shadow's read and ripgrep's read can still differ in the same way
as one named by a pipe or a socket,
which the README names beside the unreadable-file limits.
