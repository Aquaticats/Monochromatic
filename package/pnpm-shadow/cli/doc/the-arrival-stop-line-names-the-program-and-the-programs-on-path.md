# The arrival stop line names the stopped program by its own path and the programs of that name the shadow's `PATH` holds

Recorded 2026-11-30T21:20:00-05:00.
Unapproved and non-final:
a round of issue 6766 wrote this while changing the line,
and the owner declares it final or not.

## What the line said, and what it says

Before this change,
a stop printed two crate-and-version texts,
a process number and the tool,
and no path:

```text
monochromatic-pnpm-shadow 0.1.3-alpha.3: stopped at once, before doing anything, because it was started by monochromatic-pnpm-shadow 0.1.3-alpha.3 (process <number>) as the real `pnpm`; a shadow never starts a shadow, and the program on PATH that runs it leads back to this shadow under the same name. Put the real `pnpm` before the shadows on PATH, or remove the program on PATH that leads back to a shadow. Exit status 2 means this stop.
```

Two states print that same line and exit 2:
an execute-only copy of the shadow that came second on `PATH`,
and a wrapper script that narrows `PATH` and execs `pnpm` by name onto the shadow's link.
With the same crate and version on both sides it reads as a self-start,
and nothing on it can be looked up,
so a person cannot tell which entry on `PATH` to remove.

The line now carries two more sentences:

- The first sentence names this shadow's own program file,
  and it reads `This shadow is the program at "<path>".` in full.
  The path is `std::env::current_exe()`,
  which is what `/proc/self/exe` answers:
  the file the kernel started,
  after every link on the way to it,
  and never the word anyone typed.
  When the system will not name its own running program,
  the sentence says that instead,
  because a wrong path is worse than none.
- The second sentence lists every program of that name the `PATH` this shadow was given holds,
  and it reads `The programs called `pnpm` on the PATH it was given are "<path>", ...` in full.
  The list is built from that `PATH`,
  split at the colon byte,
  in that `PATH`'s order,
  and each entry is named when it holds a file with an execute bit.
  A `PATH` that holds none says so in words of its own.

The two sentences as a run printed them,
with the paths elided,
are in the README's section "Never starts a shadow".

A stop that a marker with no tool name caused still adds the sentence finding 4 of
`doc/second-pass-read-of-0.1.3-alpha.3-of-2026-11-30.md` asked for.

A later change of 2026-12-01 added three more things to this line,
and the record for it is
`doc/the-stop-at-the-cap-names-the-tool-the-count-and-the-way-out.md`:
a stop at the cap names the tool the marker was written for,
lists the programs of that name as well as of this shadow's own name,
and says the count,
the cap,
the variable the count rides in and the ways past it.
What this record describes is the line before that change.

## Why the entries and not a command

Naming a command that lists them was the other way,
and it was rejected for two reasons:

- Measured on 2026-11-30,
  `type -a pnpm` lists every one of them in `PATH` order in bash,
  in zsh,
  and in this machine's `sh`,
  which is bash;
  dash is not installed here,
  so a POSIX shell is not covered,
  and a person may read this line in one.
- The list has to be of the `PATH` the shadow was given.
  The wrapper state exists because a script cut that `PATH` down to one folder,
  so a command a person runs in their own shell lists that person's entries,
  not the ones that produced the stop.

## What the line gives up

- Length.
  The line was 438 characters before this change in both of the states above,
  and a run of each state after it printed 1347 and 922 characters (`wc --bytes`),
  the second shorter because the wrapper's narrowed `PATH` holds one program of that name.
  It is still one line,
  and it no longer fits a terminal's width.
- Nothing about a non-text entry,
  which was the other cost weighed:
  the list is split on bytes,
  and each entry is printed with the escaping `{:?}` gives a path,
  so a `PATH` entry that is no text is named by its bytes.
  This machine's file system is ZFS,
  and it refuses to create such a name at all:
  `mkdir` answered `Invalid or incomplete multibyte or wide character` for one holding the byte 0xFF.
  So that arm cannot be run here,
  and the shared unit test of `path_text` holds it.

## The escaping

`path_text` is `format!("{path:?}")`.
It was in `src/shadow_identity/arrival_marker.rs` when this note was written,
and commit `8b55d6861c` moved the stops to a part of their own,
so it is `src/shadow_identity/arrival_stops.rs` today.
One run of the same format on 2026-11-30 printed,
for a path holding each of the characters a terminal acts on:

```text
"/tmp/plain/pnpm"
"/tmp/a b/pn\"q"
"/tmp/new\nline"
"/tmp/tab\there"
"/tmp/esc\u{1b}[31mred"
"/tmp/bad\xFFbyte"
```

So a folder named with a newline cannot turn the one stop line into two,
a quote cannot unbalance the quoted path,
and a byte that is no text is named rather than replaced,
which would make two folders that differ by it read alike.

The line shows three texts this program did not write itself,
and from 2026-12-01 all three are escaped by that one rule:

- a path,
  quoted,
  as above;
- the tool's name,
  shown between the backticks the sentence already puts around it,
  by the same escaping with a backtick of the name's own escaped as well;
- the identity text the arriving marker carries,
  shown unquoted,
  by the same escaping without the quote characters a path is shown between.

Before that change the name and the marker's identity text reached the terminal as they were,
so a name holding a newline ended the one line,
and a name holding a right-to-left override reordered the rest of it.
The paths were already escaped,
which was measured rather than assumed:
a `PATH` whose folder name held a right-to-left override,
a zero-width space or a newline printed one line,
with each character escaped,
in the sentence naming the stopped program and in the list of programs of that name.
A marker whose starter text held each of the three printed two lines before the change and one after it.
One probe over the code points a terminal can hide,
reorder or act on (a direction mark,
a zero-width space and joiner,
the embedding and isolate controls,
a soft hyphen,
a combining mark,
the non-ASCII spaces,
the private-use range,
a byte order mark) found the standard library's escaping covers every one of them,
and that the only such code point it leaves as it is is `U+2800` BRAILLE PATTERN BLANK,
which a font draws as nothing.
So the rule here is the standard library's,
and a character it calls printable stays as it is,
even where a font draws it blank.

## The runs and the tests that hold them

Two states,
run in a folder of the round's own with a `HOME` and a `PATH` of its own,
printed one line each and exit 2 after the change as before it.
Seven hostile folder names (a newline,
a carriage return,
a tab,
a double quote,
a backslash,
an escape character and a backtick) each printed one line,
with the hostile character escaped.
The eighth,
a folder named with the byte 0xFF,
could not be made on this file system,
so the whole line that holds such a name is held by the unit test of `path_text` alone.

The line is held end to end in this crate,
by `tests/never_start_another_shadow/the_arrival_stop_line.rs`,
three arms over the built shadow,
and by seven unit tests of the shared `src/shadow_identity_tests.rs`:

- `the_line_names_the_stopped_programs_own_path_when_a_wrapper_narrowed_path_and_execed_the_name`
- `the_line_names_the_stopped_programs_own_path_when_an_unreadable_copy_came_second_on_path`
- `a_newline_or_a_control_character_in_the_stopped_programs_path_does_not_break_the_one_line`
- `a_path_carrying_a_line_break_a_quote_or_a_control_character_arrives_escaped`
- `the_arrival_line_is_one_line_naming_the_stopped_programs_own_path_and_the_programs_on_its_path`
- `the_arrival_line_names_the_programs_of_the_tool_that_the_path_it_was_given_holds`
- `the_older_release_reason_adds_the_repair_that_updating_the_starting_shadow_is_and_the_others_do_not`

Each of the first three was red before the change that wrote them,
for the reason the issue gives:
the line named no path.

Three more hold the escaping of the two texts that are not paths,
and all three are in the shared unit tests:

- `a_tool_name_carrying_a_direction_override_a_zero_width_space_a_line_break_or_a_backtick_arrives_escaped`
- `a_tool_name_is_shown_escaped_as_a_path_is_shown`
- `a_marker_carrying_a_direction_override_a_zero_width_space_or_a_line_break_arrives_escaped`

The first was red before this change,
with the raw `U+202E` in the line it printed;
the second could not be,
because the helper it calls did not exist yet;
and the third fails on the same raw text the first does.
