# A printed word is read to the same bytes by bash, zsh, ksh and fish

Round started 2026-12-01T17:41:07-05:00 (`date --iso-8601=seconds`).
Unapproved and non-final.
Only the owner declares work complete.
Nothing here was reviewed by anyone but this round.

The issue is 6833,
`git-policy-cli: a printed command that carries a control character or a byte that is not UTF-8 errors in fish,
which does not read the form the wrapper prints`.

The form the round takes is the coordinating session's pick under the owner's standing word on choices that destroy
nothing, and no decision of the owner's own
(`doc/handover/questions-for-the-owner.md`, "Veto open: a printed command is read the same by bash, zsh, ksh and fish",
recorded 2026-12-01T09:50:33-05:00).

## The subject

The wrapper prints commands for a person to paste,
and `worktree/shell_quote.rs` is the one function that decides how a value inside such a command is spelled.
It wrote a control character or a byte that is not UTF-8 in the ANSI-C form `$'...'`,
which its own doc named bash, zsh and ksh as the shells for,
and it wrote text in single quotes with a single quote spelled `'\''`.
Both halves fail a shell the wrapper's printed commands are for:
fish reads no `$'...'` at all,
and it reads `\\` and `\'` inside single quotes as escapes,
where a POSIX shell reads them as two bytes.

## What one word is spelled from

A word of safe bytes is printed as it is,
and the empty value as `''`.
Every other value is a run of three kinds of piece, in the value's own byte order:

- a **literal run**, which is the value's bytes inside one pair of single quotes,
  with a line break kept as the line break itself;
- an **escaped run**, which is `"$(printf '\ooo…')"`,
  one three-digit octal escape per byte,
  for a control character other than the line break and for a byte that is not UTF-8;
- `\'` for a single quote and `\\` for a backslash,
  written outside every quote.

`printf` is a builtin of all four shells, so pasting such a word starts no program outside the shell.
fish reads `$(...)` inside double quotes from 3.4.0
(`fish-shell/CHANGELOG.rst`, "fish 3.4.0",
where `$(cmd)` was given the meaning of `(cmd)` inside double quotes),
and the oldest fish measured here is 3.7.0.
The escapes are octal rather than `\x`
because dash's `printf` writes `\xff` as its own text and ksh reads `\xHH` in the ANSI-C form as one number of up to
four hexadecimal digits.

A word that begins with `=` is quoted:
zsh expands a bare one as a program's name in its search path,
measured as `zsh:1: ab not found` and status 1 where bash, ksh, fish and dash print the word.

## What the old form gave, per shell

The control is `worktree/shell_quote_tests.rs`'s
`every_shell_reads_every_kind_of_word_to_the_same_bytes`,
run on the round's rented machine (Ubuntu 24.04)
with the pre-change quoter put back beside it.
It hands each shell `printf '%s\0' <the printed word>` and compares the bytes before the NUL with the value.
The shells and the versions it printed:

- bash: `GNU bash, version 5.2.21(1)-release (x86_64-pc-linux-gnu)`
- zsh: `zsh 5.9 (x86_64-ubuntu-linux-gnu)`
- ksh: `version         sh (AT&T Research) 93u+m/1.0.8 2024-01-01`,
  the release `dpkg-query --show ksh` names as 20240113;
  ksh writes that line to standard error and exits 2, so the control reads both streams
- fish: `fish, version 3.7.0`
- dash: no version word of its own,
  because it answers `--version` with `dash: 0: Illegal option --`;
  the release `dpkg-query --show dash` names is 0.5.12-6ubuntu5

The words each shell read to the value's own bytes, out of 147: bash 147, zsh 145, ksh 115, fish 106, dash 108.
The kinds, with what each shell gave:

- plain: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a space: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a single quote: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a double quote: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a backslash: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a backslash at the end: bash same bytes, zsh same bytes, ksh same bytes, fish refused, 127, dash same bytes
- two backslashes: bash same bytes, zsh same bytes, ksh same bytes, fish wrong bytes 615c6200, dash same bytes
- a dollar sign: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a backtick: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a quote of each kind: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a tab: bash same bytes, zsh same bytes, ksh same bytes, fish refused, 127, dash wrong bytes 24615c746200
- a line break inside: bash same bytes, zsh same bytes, ksh same bytes, fish refused, 127, dash wrong bytes 24615c6e6200
- a line break at the end: bash same bytes, zsh same bytes, ksh same bytes, fish refused, 127, dash wrong bytes 24615c6e00
- two line breaks at the end: bash same bytes, zsh same bytes, ksh same bytes, fish refused, 127, dash wrong bytes 24615c6e5c6e00
- a byte that is not UTF-8: bash same bytes, zsh same bytes, ksh same bytes, fish refused, 127, dash wrong bytes 24776f726b2d5c78666600
- a byte that is not UTF-8 between text: bash same bytes, zsh same bytes, ksh wrong bytes 61ffe0bfab00, fish refused, 127, dash wrong bytes 24615c7866665c7866656200
- a C1 control: bash same bytes, zsh same bytes, ksh wrong bytes 61c2e0a19b00, fish refused, 127, dash wrong bytes 24615c7863325c7838356200
- empty: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- beginning with a dash: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- beginning with an equals sign: bash same bytes, zsh refused, 1, ksh same bytes, fish same bytes, dash same bytes

A `wrong bytes` reading is the bytes that shell handed the program, in hexadecimal.
`refused, 127` is fish's own words `fish: Expected a variable name after this $.` or
`fish: Unexpected end of string, quotes are not balanced`.
`refused, 1` is zsh's `zsh:1: ab not found`.

Two of the readings are not in the issue's list of kinds and are worse than it says:
a value holding a backslash is misread by fish through the single-quoted form,
and a value ending in one is refused there.

## What the new form gives, per shell

The same control, unchanged, against the quoter this round built:

- plain: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a space: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a single quote: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a double quote: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a backslash: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a backslash at the end: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- two backslashes: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a dollar sign: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a backtick: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a quote of each kind: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a tab: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a line break inside: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a line break at the end: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- two line breaks at the end: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a byte that is not UTF-8: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a byte that is not UTF-8 between text: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- a C1 control: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- empty: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- beginning with a dash: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes
- beginning with an equals sign: bash same bytes, zsh same bytes, ksh same bytes, fish same bytes, dash same bytes

Every shell read all 147 words to the value's own bytes:
bash 147, zsh 147, ksh 147, fish 147,
and dash 147 measured beside them.
Nothing was skipped on that machine.
So no printed line has to say which shells it is for,
and no kind of word needs a second form.

The line break is the one thing the printed text pays:
a value holding one prints a command of more than one line,
because no escape form is read by all four shells,
so the person pasting it pastes every line of it.
A control character other than the line break is escaped rather than printed,
so a name holding `ESC` or a carriage return cannot drive the terminal the command was printed on.

## dash, measured beside the four and built for by nothing

`dash` 0.5.12 reads the old `$'...'` form as a literal dollar sign and the text its quotes hold:
`$'a\tb'` came back as `24615c7462`,
which is the five characters `$a\tb`.
It reads today's single-quoted form as the same bytes as the others.
It reads every piece of the new form the same way bash does,
because the form uses nothing dash lacks:
single quotes, `\\` and `\'` outside them, a literal line break inside them,
and a `$(printf ...)` whose escapes are three octal digits.
So every kind of word this round's form carries is also carried by dash,
which is a fact about this form and not a promise:
whether the wrapper's printed commands are also meant for dash is the owner's to decide.

`/bin/sh` on the machine measured is bash, not dash.
Ubuntu 24.04's own `/bin/sh` is dash,
and the round's preparation links `/bin/bash` over that path for four controls of this crate that start a holder
through bash's `/dev/tcp` redirection;
`readlink --canonicalize /bin/sh` answers `/usr/bin/bash` there.

## The one program the form needs

`printf`, which every one of the four shells runs as its own builtin.
No machine the wrapper runs on is left out by that, because a shell without `printf` is no POSIX shell.
In a shell whose `printf` is a program rather than a builtin the word still reaches the program,
and where `printf` is missing altogether the printed word writes its octal escapes as text,
which names the wrong file rather than running anything.

## What the round changed

- `worktree/shell_quote.rs`: the three kinds of piece, the bare rule with `=` excluded, and a module doc that names
  the four shells, the versions measured, why each other form fails, the `printf` requirement, the fish floor and the
  literal line break.
- `testing/a_printed_command_and_its_words.rs`: the parser a control reads a printed command with now reads that one
  escaped run and refuses every other command substitution, including the `$'...'` form this release printed before.
- `invocation/startup_gate.rs`: the second printer of the same broken form, whose note now goes through the one quoter.
- `foundation/ref_name.rs`, `lock/stale_ref_lock_message.rs` and `SPEC.md`: the sentences that named the old form.
- `bin/native-rented-machine-prepare.ts`: the four shells and dash, which the control starts.

## The control's red run

The red run is the same control against the pre-change quoter,
which is what makes it a control over the form rather than over the printer.
It failed 75 of the words the four shells must read:
2 in zsh, 32 in ksh, 41 in fish.
With the new form, the same control passes.

## Where the numbers come from

Every claim above is a real invocation on the round's rented machine,
and this page's numbers are the lines the control itself printed.
A later round reproduces them by running
`mise run //package/git-policy/cli:native:rented:test -- <machine> worktree::shell_quote::tests::`
on a machine the preparation has installed the five shells on,
where a passing run prints one `read` line per kind and shell and each shell's own count.
Putting the pre-change `shell_quote` back beside the control is what makes the same run the red one.
