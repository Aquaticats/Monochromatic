# The holder scan's text keeps a path's bytes

Round started 2026-12-02T11:05:09-05:00,
which is when its scratch folder was made (`stat --format=%w` on it).
Unapproved and non-final.
Only the owner declares work complete.
Nothing in this document was reviewed by anyone but this round.

The subject is issue 6901.
It is named once,
outside the counted findings of the second-pass read of `0.6.1-alpha.60`,
in that page's section "Named once,
not counted":
`doc/second-pass-read-of-0.6.1-alpha.60-of-2026-12-02-commits-pushes-merges-and-the-rest.md:222`
names `clone_holder_scan/holder_scan_text.rs` and its `escape_field`,
which pushed `char::from(byte)` for each byte of the lossy text,
and says the same defect was mended in `service/` only by issue 6807.
Issue 6807 and its round's page are the mend this one copies
(`doc/the-line-about-a-program-that-is-not-this-install-prints-a-paths-own-characters-2026-12-01.md`).

## What the text is, and who reads it

`clone_holder_scan/holder_scan_text.rs` writes one holder scan's result as a line grammar.
`escape_path` (`:250`) and `escape_text` (`:255`) are the two field writers,
and `HolderScan::text` (`:535`) places the fields of an own-mount line,
a holder line and an incomplete read's line.
Three kinds of reader were traced,
and what each does with a mount point that holds a character outside ASCII:

- The one reader of the grammar,
  `parse_holder_scan` (`clone_holder_scan/holder_scan_parse.rs:122`),
  decodes every path with `unescape_path` (`holder_scan_text.rs:266`),
  and every sentence with `unescape_text` (`:274`),
  both over `subvolume/fs_mount_options.rs:465`'s `unmangle_octal`,
  which returns bytes.
  A mojibake field decodes to the bytes of the mojibake,
  so the path read back is not the kernel's path.
  Its only release caller is `ScanFile::read_the_scan_file`
  (`worktree_clone_forced_removal/holder_scan_file.rs:220`,
  the parse at `:296`),
  and nothing in the release calls that:
  only its own tests do.
- The person's copy:
  the root `holder-scan` mode prints `scan.text()` as its answer
  (`worktree_clone_mount_handler/holder_scan_mode.rs:227`,
  printed at `:234`,
  through `report` in `handler_mode_dispatch.rs:159`).
  A non-ASCII path is met here,
  as `Ã©` for `é`.
- The removal's own readers,
  which never touch the text,
  and take the scan's value in memory:
  `holder_report.rs:133`,
  `fresh_holder_scan.rs:122`,
  `the_scan_as_the_arm_asks_about_it.rs:79`,
  `the_holder_refusals_before_the_unmount.rs:124`,
  `worktree_clone_shutdown_unmount_pass/one_mounts_unmount.rs:170`,
  and `health/doctor_zfs_route/clone_facts_gathering_holders.rs:50`.
  The byte comparisons that decide which process holds the clone
  (`the_path_holders_the_commands_namespace_has.rs:318`,
  and `is_under` at `the_tasks_a_holder_namespace_has.rs:358`)
  compare `PathBuf`s from `/proc` with these in-memory ones,
  so no mojibake reaches them.

So no removal can miss or mismatch a holder because of this today:
the text is shown to a person,
and the mismatch waits in a reader no release code calls.
The loss the mend removes is that waiting mismatch,
which the round that wires root's scan file into the wrapper would otherwise meet
as a holder at a path no folder has.

## The mend

`escape_field` walks the text's characters now,
and each falls in one of four classes:

- a space is `\040` and a backslash is `\134`,
  as before;
- a control character is the three octal digits of each byte it is written with,
  and so is a character that takes no room of its own and moves or splits the line:
  a direction mark,
  an embedding,
  an override,
  an isolate,
  U+2028 and U+2029;
- every other character is itself,
  a letter outside ASCII among them;
- bytes that form no character are the replacement character,
  which is the loss the module doc already stated as this spelling's limit.

The second class is a class the byte walk did not have to name before:
with every character outside ASCII written as itself,
a C1 control or a line separator would otherwise reach a terminal as a real escape sequence or a real line break,
which is the one thing this text's escapes keep from happening.
It is also what the service's `escaped` already does,
so the two files write one spelling again.
The `unescape_path` and `unescape_text` side did not change:
the octal escapes it decodes are the same ones,
and a character written as itself crosses the reader as its own bytes.

`acts_on_the_line` is written in this file,
beside the field it escapes,
rather than shared from the service's file.
The layout permits the other direction:
`lib.rs:148` declares `service` and `:698` declares `clone_holder_scan`,
so only the scan may use the service,
and the loop search found no loop
(`layout-allow-list/folder-rule.txt` has no use from `service` that reaches this folder).
The way not taken is to make the service's `escaped` a crate-visible function,
and have the scan call it:
it would draw an edge saying the holder scan is built on the commit-service line,
and it would move the spelling's home out of the file `SPEC.md` names as its home,
for a state that loses nothing.
The cost of choosing as this round did is that the rule stands in two files,
and each of them says the other keeps it.

## Records this change rests on

`SPEC.md:10951` to `:10978` is the holder-scan passage's "The result and its reader",
which is the grammar's description,
and it now says the same spelling the code writes.
`SPEC.md:15137` to `:15141` is the sentence the read cites,
about the line that names a program which is not this install:
it says each of those four paths is written as the characters its name holds,
a letter outside ASCII among them,
and that a control character or one that would move or split the line is written in octal,
in the spelling `clone_holder_scan/holder_scan_text.rs` reads back.
With this change both halves of that sentence are true of both files.

No decision record and no planning record names how a holder scan's path is spelled.
The search over `doc/decision` and `doc/planning` for the holder scan,
for escapes,
for mojibake and for "one spelling" found the scan's own design records,
which decide what the scan reports and not how a field is spelled,
and the 2026-11-30 answer about the service's line,
which `SPEC.md` quotes.

## The controls

Three,
in `clone_holder_scan/holder_scan_text_tests.rs`,
each writing a path through `HolderScan::text`,
and reading it back through `parse_holder_scan`:

- `a_mount_point_with_a_character_outside_ascii_is_written_as_that_character`;
- `a_mount_point_with_a_character_that_moves_the_line_is_written_escaped`;
- `a_mount_point_that_is_not_text_is_carried_as_the_replacement_character`,
  which is the adversarial case the text's syntax boundary asks for.

All three were red on the tree that held them and the byte walk.
Red on the rented machine at commit 413d08820b.
That run's line was `8 tests run: 5 passed, 3 failed`,
and the three failures were these three.
Green on the tree of the mend's commit.
That run's line was `63 tests run: 63 passed` with the filter `holder_scan`,
which holds the whole grammar and the controls of both its release readers,
and the `check` and `clippy` calls ended zero on that tree.

## Size

Outside test files this change adds and removes the lines the round's report counts with the guide's `tokei` command.
The test file is exempt,
and holds the three controls.
Nothing was cut here:
the one function the change rewrites is the only place that spelled a field,
and the class list it now names is the same list the service's file already keeps.
