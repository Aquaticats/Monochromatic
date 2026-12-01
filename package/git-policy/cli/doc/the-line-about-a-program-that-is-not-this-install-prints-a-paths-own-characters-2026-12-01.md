# The line about a program that is not this install prints a path's own characters

Round started 2026-12-01T09:51:13-05:00,
which is when its scratch folder was made (`stat --format=%w` on it).
Unapproved and non-final.
Only the owner declares work complete.
Nothing in this document was reviewed by anyone but this round.

The subject is issue 6807,
one of the Low findings of the two reads of the release `0.6.1-alpha.59`.
The read is `doc/second-pass-read-of-0.6.1-alpha.59-of-2026-12-01-commits-pushes-merges-and-the-rest.md`
and the finding is its `L3` at line 140.
The page that routed it is `doc/where-each-low-finding-of-the-two-reads-of-0.6.1-alpha.59-went.md`,
whose section for `L3` at line 140 said no round held the file.

## The subject

`src/native/service/service_provision_the_line_a_program_that_is_not_the_install_says.rs`
writes the one line a program that is not the installed wrapper says when it moves the link
this account's commit service is started from.
Its `escaped` turned one path into the text that line carries.
It walked the text's bytes and pushed `char::from(byte)` for each byte it did not escape,
so the two bytes of `é` (`C3` and `A9`) became the characters `Ã` and `©`,
and the line named a path that is not the one on disk.

The line exists by the owner's answer of 2026-11-30.
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
carries it under "Whether a program that is not the install says so when it moves the link",
at lines 2999 to 3011:

```text
- "Print one line (Recommended)":
  "the program writes one line on its error output naming the file it runs and the file the link named before,
  and says that it is not the installed wrapper."
```

## What the mend does

`escaped` walks the text's characters now,
and each character falls in one of three classes.
A space is `\040`,
and a backslash is `\134`,
and both stand as they did before,
because a backslash would read as the start of an escape.
A control character is the three octal digits of each byte it is written with,
and so is a character that takes no room of its own and moves or splits the line.
That second class is a direction mark,
an embedding,
an override,
an isolate,
and U+2028 and U+2029.
The spelling of that class is the one the kernel's own mount table gives a path,
which `clone_holder_scan/holder_scan_text.rs` reads back (`unmangle_octal`).
Every other character is itself,
a letter outside ASCII among them.

The third class is the one the finding is about,
and the project's own records decide it.
`SPEC.md`'s "Messages as printed" says every path this program prints is quoted for a shell
("a plain name as it is,
other printable names in single quotes ...,
names with a control character or a byte that is not UTF-8 as `$'...'`)".
`src/native/worktree/shell_quote.rs` prints a valid and non-control character outside ASCII
as itself inside its single quotes.
So a printed path shows `café`,
not the octal spelling of its bytes.

The way not taken is every byte above printable ASCII as three octal digits.
That is Git's `quote_c_style` for a message read by line
(`src/native/policy/path_bytes.rs`'s `quoted_path_text`,
and `SPEC.md` line 23895 onwards).
It keeps the line pure ASCII whatever the folder is named,
and it costs the reader the name.
It would show `caf\303\251` where the rest of this program shows `café`,
against the rule the same `SPEC.md` section states for a printed path.

The second half of the second class is this round's own addition.
The issue asks only for the mojibake to go,
and printing every character outside ASCII raw would have handed a folder name
the power to reverse the rest of the sentence or to start a second one,
which the base gave such a character by accident as its mojibake.
The way not taken is to leave those raw and to report the hazard separately,
which costs the guarantee this module's escapes exist for.

## The red, and the controls

The read's own red is a control with a path holding `é`.
It was committed before the mend and failed on the base with this line:

```text
the path lands with the character the folder is named with: this command runs
.../builds/cafÃ©/monochromatic-git-policy-cli, which is not the installed wrapper ...
```

That run ended `1 test run: 0 passed, 1 failed`,
on a rented `c3-16-flex` machine.

Four controls were added for the mend in
`src/native/service/service_provision_the_line_a_program_that_is_not_the_install_says_tests.rs`.
`a_path_with_a_character_outside_ascii_lands_as_that_character` holds `é`,
and it is red before the mend and green after it.
`a_path_with_a_character_that_moves_the_line_lands_escaped` holds U+202E and U+2028,
which the base printed raw and the mend escapes,
so it is red before and green after too.
`a_path_with_a_backslash_lands_escaped` passes,
and so does `a_control_character_outside_ascii_lands_escaped`,
whose U+009B is a byte the base printed raw.
The two controls the module already had pass as well.

The measurement is one rented `c3-16-flex` machine,
each call in its own capped scope on the workstation.
The module's nine controls pass,
and the whole `service_provision` family's 94 pass,
its caller's controls among them.
The whole `source_guard` module's 252 pass.
`native:rented:check` and `native:rented:clippy` end 0.
No test of this crate ran on the workstation,
and none of it was compiled there.

## The sentences corrected

The module's `escaped` carries a new "What" and a new "Why".
Its "What" says which characters are escaped and that every other one is itself.
Its "Why" says why a letter outside ASCII is not escaped,
and why a character that moves a line is.
`the_line`'s "Why" said every path is escaped so the line stays one line.
It now says where a path is escaped,
and that the rest of a name travels as the name spells it.
`SPEC.md`'s provisioning passage gained a sentence saying how the four paths are written.
Its list of tests names the four controls the mend adds.
`README.md`'s paragraph about this line says the same in one sentence.
The tests file's module doc names the characters a folder's name may hold.

## What is open

The line reaches a person through `crate::service_warn!` for a command,
and through the journal for the service.
Whether a journal reader renders U+2028 as a break is that reader's behaviour,
and the mend escapes the character without resting on that answer.
A real commit from a build that is not the install was not run end to end.
That needs a provisioned account and a service manager of its own,
and this workstation may not start one.
The whole library suite and the executable's own target were not run.
The package's guide asks for the filter call and the whole `source_guard` module,
and both were run on the merged tree.
