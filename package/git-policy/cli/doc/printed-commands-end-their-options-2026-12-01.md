# A printed command ends its options before the operand a person named

Round started 2026-12-01T09:43:21-05:00 (`date --iso-8601=seconds`).
Unapproved and non-final.
Only the owner declares work complete.
Nothing here was reviewed by anyone but this round,
and its own second pass would be the same vendor's.

The issue is 6832,
`git-policy-cli: a printed command's operand that begins with a dash is read as an option,
eleven printed commands still name an operand bare,
and no guard holds the class`.

Every step is filled in as it is done,
so a run that ends early leaves this record true.

## The subject, and what the two merges before this one left

The wrapper prints commands for a person to paste.
Merge `f8b4133855` quoted the operand at 66 of them through the crate's one `shell_quote`,
and merge `bf4c11e678` did the same for the four `git worktree remove --force` sentences of a foreign volume's
report.
Quoting settles which words reach the program.
It does not settle what the program does with a word that begins with a dash,
and no guard rechecked the class,
so the shape came back in four sentences and could have come back in any new one.

The rule the mend rests on is the repository's:
"Text crossing syntax boundaries obeys destination grammar:
 encode at final interpolation" (`AGENTS.md` rule `SYB`),
and the end-of-options mark is what a program's own grammar needs before a word that may begin with a dash.

## Step 1: every printed command whose operand a person could have named

### The search, and how its counts moved

The search is the one the round merged as `bf4c11e678` kept,
`find-bare-command-operands.ts`:
every backtick-delimited segment of one line of a release source under `src/native`
whose first word is one of 35 programs,
listed with the values it interpolates.

On the tree this branch started from (`972ee2d731`, `main`),
it printed 2,626 files,
72,432 backticked segments,
3,123 that open with a program word,
and 237 that interpolate a value.
After this round's mend,
on `cd3a33907c`,
it prints 2,626 files,
72,483 segments,
3,126 that open with a program word,
and 237 that interpolate a value:
the same 237 places,
which is what a change to how a value is built and not to which values a sentence prints looks like.

The programs those 237 places start,
with how many places each starts (`awk -F'\t'` over the search's rows,
`print $3`, then the first word):

- `git`: 161
- `zfs`: 21
- `rm`: 16
- `btrfs`: 7
- `chmod`: 6
- `systemctl`: 5
- `ssh`: 4
- `mv`: 4
- `umount`: 3
- `ls`: 3
- `chown`: 3
- `mount`: 2
- `sudo`: 1
- `journalctl`: 1

### What each of those programs does with a word that begins with a dash

Measured with the real program in a throwaway folder under this run's scratch folder wherever a run is safe,
and read from the program's own source where it is not (ZFS and Btrfs, whose probes need a device or a pool this
workstation may not open, `systemctl`, whose request a run may not make, and `sudo`, which no command of this round
runs).
The whole capture is in the run's `keep/measured-what-each-program-does-with-a-dash-word.txt`;
what it settles, program by program:

- **git** honours the mark, and the four sentences this round's subject names are measured:
  `git worktree remove --force -rf` answers `error: unknown switch 'r'`,
  and `git worktree remove --force -- -rf` answers `fatal: '-rf' is not a working tree`,
  which is the word read as the worktree.
  The same holds for `git worktree unlock -- <worktree>`, `git worktree repair -- <path>`, `git worktree prune --`,
  `git update-ref -d -- <ref>` and `git push -- <remote> <refspec>`.
  Two shapes need no mark, and one must not have it:
  `git -C <folder>` reads the next word as the folder whatever it begins with
  (`git -C -rf-folder status` answered about that folder, and `git -C -- -rf-folder status` answered
  `cannot change to '--'`),
  `git commit -F <file>` does the same,
  and `git log <commit>` needs none because a commit id is hexadecimal.
- **rm**, **rmdir**, **chmod**, **chown**, **mv**, **ls**, **mount** and **umount** honour the mark,
  each measured: without it the word is an option (`rm: invalid option -- '-'`, `chmod: invalid mode: '-rf-mode'`),
  and with it the word is the path (`chown: changing ownership of '-rf-chown': Operation not permitted`,
  `umount: <path>: not mounted.`, `mount: <path>: must be superuser to use mount.`).
- **ssh** honours the mark: `ssh -rf-host true` answers `unknown option -- r`,
  and `ssh -- -rf-host true` answers `hostname contains invalid characters`, which is the host read as a host.
- **journalctl** does not reach the mark at all: its `-u` consumes the next word
  (`journalctl -u -rf-unit` answered `-- No entries --`), and `journalctl -u -- -rf-unit` answered
  `unrecognized option '--'`, so no mark is written before a unit name.
- **zfs** reads its words with POSIX `getopt` and `getopt_long`
  (`cmd/zfs/zfs_main.c` at 2223, 3892 and 4101 among others),
  which consumes `--` and ends option reading at it,
  so the mark would be honoured.
  It is not written there anyway, because a dataset, snapshot or bookmark name cannot begin with a dash in the
  commands this crate prints:
  OpenZFS's own name checker (`module/zcommon/zfs_namecheck.c`, `valid_char` at 49 to 55 and `entity_namecheck` at
  173) accepts a `-` and a space anywhere in a component,
  but every name this crate prints is a whole dataset name,
  whose first component is the name its pool was made with,
  and a pool's name is one a person chose at `zpool create`...
  **this is wrong as written and the round has to settle it before it ends**: see "What is open".
- **systemctl** (read, version 262): a unit name may begin with a dash,
  and systemd's own tools read their words with `getopt_long`, which honours the mark.
  Every `systemctl` sentence of this crate prints a unit name out of the crate's own constants or a slot number,
  so no mark is written there.
- **btrfs** is read the same way: `cmds/subvolume.c` reads its words with `getopt_long`,
  so `btrfs subvolume delete -- <path>` names the path.

### The places left, each with its reason

The guard's own list is the whole of this,
and its entries are of three kinds:

- one class per reason a place needs no mark: a unit name, a reference name or a commit id,
  the words of a command, the value of an option that consumes its next word,
  and a name another program's grammar decides;
- `issue-6818-s-folder`: the sentences of `src/native/worktree_clone_forced_removal/`,
  which issue 6818 and seven running rounds own;
- `a-folder-the-layout-rule-closes`: the eight folders with no `uses` link to this crate's quoter.

## Step 2: the builder, and the places that use it

`worktree/shell_quote.rs` gains two functions beside the quoter:

- `operand_after_the_end_of_options(value: &[u8]) -> String` writes the mark a program honours and then the value
  quoted for a shell: `-- '<value>'`.
- `operand_under_a_dot_slash(value: &[u8]) -> String` writes a relative path whose first bytes are a folder:
  `'./-rf'`. It is the form for a program whose own option reader refuses the mark.

Both are one sentence each, and a sentence that prints an operand takes its whole operand part from one of them,
so a new sentence cannot print the mark without the quoting or the quoting without the mark.

## Step 3: the control over the builder

`worktree/shell_quote_tests.rs` gains three controls:

- `the_end_of_options_mark_and_the_value_are_the_two_words_a_program_reads`,
  which asks a real `bash` for `printf '%s\0' <built>` and compares the words with `--` and the value,
  for a plain value, `-rf`, a value with a space and a value that is not UTF-8;
- `a_dot_slash_puts_a_folder_in_front_of_every_value`;
- `real_git_reads_the_operand_the_mark_names_rather_than_the_option_it_looks_like`,
  which makes a worktree folder called `-rf` in a fixture, shows that the bare sentence is read by Git as an option
  (`unknown switch`), and then that the built sentence removes the folder.

The last one is red against the code before the builder by construction:
its first half is the sentence as the crate printed it before this round.
