# The line for no real `pnpm` names each entry the search passed over, and why

Recorded 2026-12-01T09:19:00-05:00.
Unapproved and non-final:
the owner declares completion.
This is what issue 6754 changed,
what it decided where the issue left a choice,
and what each decision costs.

## The defect

Before this change the search answered one of two things and kept nothing else.
A dangling link,
a folder,
a file of mode 0644,
a candidate that resolved into the skip list and one that is or leads to a shadow all ended at
`pnpm-shadow: no real pnpm found on PATH` and status 127,
so the person reading it had nothing to remove or repair.
Measured 2026-12-01T08:49:26-05:00 against the release binary built from `a65ac1bb01`,
each state the only candidate behind the shadow's own link:
the three fixtures printed that one line and the same status.

## What the search keeps now

`find_in_path` (`src/real_binary.rs`) answers `Lookup { found, passed_over }`,
and each `PassedOver` (`src/lookup_skip.rs`) is one entry with a `SkipReason`.
The line itself is built in `src/passed_over_line.rs`,
so the words are one function a test reads whole.

The two reasons that need more than a look at the file's kind and mode are decided in the lookup itself:
an entry an earlier start of the chain already picked,
and a program that is a shadow,
that leads to one through the record beside a launcher,
or that is the first of a chain of such records which never reaches a program.
The last of those three shapes is why the line says **is or leads to** a shadow rather than "is one":
the file it names is not always the shadow itself.

The reason each entry carries is decided in `judge`:
one look at the candidate answers a folder,
a socket,
a pipe or a device,
a file without an execute bit,
a path the system will not describe (with the system's own sentence),
a link that leads to no file,
or nothing at all at the path.

## What the line leaves out, and why

One state a candidate can be in is never named:
a `PATH` folder that holds no `pnpm` in it.
It is no entry named after the tool,
and naming it would put one line for every ordinary folder on `PATH` in front of the entry the person has to fix.
The line's closing line says that omission,
so a short list does not read as an incomplete one.

The way not taken:
turn a missing `pnpm` into a line of its own,
together with the kind of failure.
A `LeadsToNowhere` judgement was built that way and thrown away in this round.
Cost:
a block with one line per ordinary `PATH` folder,
reading `No such file or directory` for each,
which buries the entries that matter.

A link that resolves to this shadow's own program is named,
not hidden.
The issue's own words list "a candidate that resolves into the skip list" among the states that give the same one line,
and the shadow's own program was the first entry of that list,
so this round names it with a sentence that says what it is and what to do about it:
keep it,
and put the folder holding the real `pnpm` on `PATH` behind it.
Cost:
one line on every failing run for the entry the reader cannot remove,
and a line whose advice sends them to the rest of `PATH` rather than to a repair.
The way not taken was silence about it;
that keeps the line shorter but leaves the person unable to reconcile the count with the `PATH` they wrote,
and the closing line would then have to explain an entry the list refused to name.

## What a path may not do to the line

Every path comes through `path_text` (`src/shadow_identity/arrival_stops.rs`),
the rule this crate already shows a path with in the stop lines:
quotes around the path,
a newline and a carriage return named,
every other control character as `\u{..}`,
and a byte that is no text as `\xNN`.
The identity text a shadow carries and the system's own sentence are escaped by the same rule without the quotes,
so neither can end the line or reorder what follows it.

`src/shadow_identity/` is the folder four crates share byte for byte,
and this change does not touch it:
`path_text` was already `pub` there,
and `tests/shadow_identity_copies.rs` passes unchanged.

## A case this line cannot name

A candidate whose identity cannot be read (an execute-only copy of a shadow,
mode 0100) is not passed over:
`shadow_behind` answers nothing for "cannot tell",
so the search chooses it and the arrival stop ends the call at status 2 (issue 6767).
That path never reaches this line,
and the README sentence about it belongs to issue 6767's round.
The judgement here would have to answer a third state for the search to skip it,
which is a change to what the search chooses,
not to what it says.

## What is measured

Every claim in the README section "The line when no real pnpm is found" rests on a run of the built binary or on a
control this round wrote:

- the transcript is a real run of `package/pnpm-shadow/cli/target/release/pnpm-shadow` over a fixture with its own
  `HOME` and `PATH`,
  taken 2026-12-01T09:19:00-05:00;
- a working stand-in `pnpm` behind a passed-over entry runs with its own output and status 0 and leaves standard error
  empty (`a_working_pnpm_behind_a_passed_over_entry_runs_and_prints_nothing_of_the_skip`);
- a folder whose name holds a newline costs the same one line as any other name
  (`an_entry_whose_name_holds_a_newline_is_shown_escaped_on_one_line`).
