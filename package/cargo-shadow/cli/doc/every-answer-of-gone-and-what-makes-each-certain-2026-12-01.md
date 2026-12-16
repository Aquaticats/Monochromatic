# Every answer of `Gone` the mount rule gives, and what makes each certain

Status:
**unapproved and non-final**.
Written on 2026-12-01 by the round that answered H-1 of the second-pass read of `0.1.5-alpha.31`,
the read kept at
[second-pass-read-of-0.1.5-alpha.31-of-2026-12-01.md](second-pass-read-of-0.1.5-alpha.31-of-2026-12-01.md),
and only the owner declares completion.
Each claim below says what it rests on:
a control of the crate's own suite that ran,
or the crate's source at a file and line.

The line numbers are lines of the tree this branch started from,
`main` at `002d87fb5e`,
which is the tree the read read at the tag `monochromatic-cargo-shadow-v0.1.5-alpha.31`:
the file `src/lean_mounts/absence.rs` is the same in both.

## The state, and the arm that answered it

The rule asks three readings about the folders at and above a path whose entry is not there:
the mount table of this process,
the register of mounts a machine boots from,
and this tool's record of the mount points a pass saw a file system mounted at.
A folder the table names is a mount point,
so the rule asks the kernel whether a file system is mounted there now before it rests on that line.

A bind mount is the state the mend of issue 6843 added to the rule:
its folder is the root of a mount now,
while the folders it shows were taken from a file system that may be away.
So the arm at `src/lean_mounts/absence.rs:421` asks where the bind leads
(`named_where_a_mount_leads`,
`src/lean_mounts/the_walk_over_the_folders_above_a_path.rs:198` to `:238`),
and that question asks the register and the record about the folders at and above where the bind leads.

A reading that could not be read answers nothing to that question:
`src/lean_mounts/a_reading_prepared_for_the_match.rs:140` makes it an empty set of names,
so a record this pass could not read contributed no folder to it.
The arm then had nothing to answer with,
and `src/lean_mounts/absence.rs:446` answered `Gone`,
which is the answer that removes a tree whose workspace is seven days idle.
The arm that keeps an absence for a record this pass could not read is `src/lean_mounts/absence.rs:492` to `:497`,
and it stood after that answer and was never reached for a folder the table names and the kernel says is mounted now.

## The mend

The arm asks whether the record could be read before it answers `Gone`,
and keeps the absence with `TheRecordCouldNotBeRead` when it could not
(`src/lean_mounts/absence.rs`,
the arm that answers for a folder the table names).
Nothing else about the arm changed:
a record that is read,
and that names no folder above where the bind leads,
still answers `Gone`
(control `a_workspace_below_a_bind_mount_of_a_folder_mounted_now_is_still_gone_when_the_record_is_read`).

## Every answer of `Gone`

The rule answers `Gone` in three places,
and the question about a folder that is there answers `None` in a fourth,
which is not a removal of its own but is the answer that retires a dated nightly.
Each is listed with what makes it certain when the record,
the register or the table could not be read.

### `src/lean_mounts/absence.rs:364`: nothing at or above the path is there

`nearest_existing_directory` answers nothing,
and `nearest_existing_entry` answers nothing either,
so no folder at or above the path exists at all.
No reading is asked,
and none can be wrong:
a mount point is a folder that exists,
and every folder the table,
the register and this tool's record name is spelled absolutely,
so a reading cannot name a folder above a path whose own ancestors are not there.
Certain for the record,
the register and the table alike.

### `src/lean_mounts/absence.rs:446`: a file system is mounted at the folder now

The table was read (the arm at `:396` answers `TheMountTableCouldNotBeRead` first),
the kernel says a file system is mounted at the folder now (`:421`),
the record was read (the mend above),
and where the bind leads was asked of the table,
the register and the record.
Certain for the table and the record.

Not certain for the register:
the register is one of the three readings that question asks,
and a register this pass could not read answers nothing to it.
That state is below,
under its own heading,
and this round changed nothing for it.

### `src/lean_mounts/absence.rs:569`: the folder holds entries and no reading names it

Every folder at or above the path was asked of the table,
the register and the record,
and the folder itself holds entries.
Certain for the table (asked first at `:396`) and for the record (asked at `:492`).

Not certain for the register,
for the reason above,
and not certain for a folder this account may search but may not list,
which is the second state below.

### `src/lean_mounts/absence.rs:651`: the question about a folder that is there answers nothing

`file_system_not_mounted_at` answers `None`,
which says that no folder at or above this one is a mount point a register or a pass names that no file system is
mounted at now.
The table was read (`:602`),
the record was asked last (`:645`),
and the folder itself was asked whether it is there (`:639`).
Certain for the table and the record.

Not certain for the register,
and the consequence is the one the next heading gives:
a build base whose file system is away and whose mount point a register names reads as a base whose file system is
there,
and the nightly a ledger of it pins is retired.

## A state this round names and does not mend: a register of mounts it cannot read

The register at `/etc/fstab` is read like the two other readings,
and `src/lean_mounts/absence.rs` asks whether it could be read nowhere.
Every arm above asks its silence as though it named nothing,
so a pass whose register could not be read may answer `Gone` at `:446` and at `:569`,
and may answer `None` at `:651`,
where a pass that read the same register would keep the absence.

A state someone can build:

- the mount table holds the two lines of the crate's own bind fixture,
  `36 35 8:1 / / rw,relatime - ext4 /dev/sda1 rw` and `106 46 8:1 /data/x/y /mnt/b rw,relatime - ext4 /dev/sda1 rw`,
  with `/mnt/b` a folder that is there and `/mnt/b/ws` a folder that is not;
- the kernel says a file system is mounted at `/` and at `/mnt/b` now;
- the record names `/data` and is read;
- the register is a file this process may not read,
  so its reading is `DeclaredMounts::NotRead` and its spellings are empty;
- a ledger names `/mnt/b/ws` and its tree has been idle eight days.

`absence_of("/mnt/b/ws")` answers `Gone` there,
while the same state with a register that names `/data` answers `MaybeNotMounted` with `ARegisterNamesIt`:
the fold the register would have named above where the bind leads is the whole difference.
No control of the crate holds it;
the controls that hand in a register at all hand in one that is read.

This is not the defect this round mended.
The register's silence was never guarded in any arm,
before or after `0.1.5-alpha.31`,
and the README states the state as the project's own:
"a pass whose record or table cannot be read keeps everything and says which file it was,
where a register it cannot read keeps nothing".
Mending it would need a fact of its own in `WhyNotConfirmed`,
a sentence and a remedy in `Absence::why_not_confirmed`,
and the sentence of the README above rewritten,
which is a change of design the owner has not been asked for.
The round names it so that it can be filed and weighed.

## A state this round names and does not mend: a folder this account may search but may not list

The last arm asks whether the folder that held the path holds anything
(`holds_nothing`,
`src/lean_mounts/absence.rs:667` to `:672`).
A listing that fails answers that the folder holds something,
so a folder this account may search (mode `0o111`,
which lets a lookup of a name below it succeed) and may not list is read as a folder with entries in it,
and the arm answers `Gone`.

A state someone can build:
a folder of mode `0o111` that no reading names,
with a path below it that is not there,
and the three readings read.
`absence_of` answers `Gone` there,
where the same folder with mode `0o755` and nothing in it answers `TheFolderHoldsNothing`.

This is a fault state of the folder and not of a reading,
so it is outside what this round's issue asks,
and nothing here changes for it.
No control of the crate holds it,
and this round did not run it.

## What holds the mend

Four controls of the crate's own suite,
in `src/lean_mounts_tests.rs`,
under the heading `A record this pass could not read, below a bind mount`:

- `a_workspace_below_a_bind_mount_is_kept_when_a_link_stands_at_the_records_name`,
  which is red before the mend;
- `a_workspace_below_a_bind_mount_is_kept_when_the_record_is_a_text_without_its_final_line_feed`,
  which is red before the mend;
- `a_workspace_below_a_bind_mount_is_kept_when_the_record_is_a_file_this_account_may_not_read`,
  which is red before the mend,
  and which a run as root skips,
  because root reads a file whatever its mode says;
- `a_workspace_below_a_bind_mount_of_a_folder_mounted_now_is_still_gone_when_the_record_is_read`,
  which is green before the mend and after it,
  and holds what the mend must not change.

Each of the three ways the record can be unreadable is built as a state of the file a pass of this tool writes,
and the reason the rule is handed is the one that file's own reader answered,
not a reason a control wrote.

What those controls answered on 2026-12-01,
with `cargo nextest run --no-fail-fast a_workspace_below_a_bind_mount` on the machine this round rented:
`4 tests run: 1 passed, 3 failed` on the tree before the mend,
each failure saying `left: Gone`,
and `4 tests run: 4 passed` on the tree after it.
The crate's whole suite answered `1442 tests run: 1442 passed, 29 skipped` on the workstation,
with the four among the tests that passed,
and `cargo check` and `cargo clippy --release --all-targets -- --deny warnings` answered status 0.

## The two sentences of the README

`README.md` says "A record this pass cannot read keeps every absence it would have qualified open",
and "a pass whose record or table cannot be read keeps everything".
Both are true of the code after the mend:
the record is asked before every answer of `Gone`,
in the arm that answers for a folder the table names and in the walk over the folders above a path,
and the table is asked before every one of them as well.
The register remains the one reading whose silence keeps nothing,
which is the heading above and is stated in the same README section.
