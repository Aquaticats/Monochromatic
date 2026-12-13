# Git wrapper 0.6.1-alpha.86 can follow a linked holder folder or remove a replacement file

Codex reproduced the writer on the installed release at 2026-12-13T02:55:11+00:00.
The directory and file replacement checks used the unit test executable.
This is an unapproved record.
There is no report of a loss in a real checkout.
The names in the source excerpts are relative to `package/git-policy/cli/src/`.

## Symptom

`git status --short --untracked-files=no` succeeds.
If `.git/cli-git-lock-holders` is a link to a separate empty directory,
a file with the wrapper's holder header can appear in that other directory.
The command emits no error.

In a disposable repository,
a link to a directory of valid records also supplied proof about a PID.
When Codex replaced a directory between reading a finished holder's record and cleanup,
cleanup removed a new file under the old name.
Replacing the file alone reproduced that loss too.
These controls concern the wrapper's process records.
No control altered a user's Git lock or process record.

## Root cause

The reader is in `waiting_your_turn_to_change_git_files/`,
in the subfolder `clearing_the_locks_left_by_processes_that_have_ended`.
At `82112bc3d3`,
`lock_holder_record_reads.rs:123` started a proof by listing the path.

```rust
// lock_holder_record_reads.rs
let Ok(entries) = std::fs::read_dir(folder) else {
    return Vec::new();
};
```

The cleanup fallback at `lock_holder_record_reads.rs:248` could reach that listing after a refused open.

```rust
// lock_holder_record_reads.rs
return Self::read(common_dir);
```

The same file at lines 154,
168 and 331 stored a pathname and resolved it again at removal.

```rust
// lock_holder_record_reads.rs
let path: PathBuf = folder.join(name);
// After parsing the record.
records.push((path, holders));
// Later in sweep.
let _removed = std::fs::remove_file(path.as_path());
```

A new file at that name could have a different owner or different contents.

The writer is in `waits_logs_names_and_checksums_used_everywhere/`,
in the subfolder `the_proof_that_says_which_process_holds_a_lock`.
At `d37f0b11c8`,
`lock_holder_records.rs:364` to `:369` used the path for creation.
Lines 383 to 385 used it again for an append.

```rust
// lock_holder_records.rs
if !path.exists() {
    std::fs::create_dir_all(folder)?;
    let mut made: std::fs::File = match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path.as_path())
```

```rust
// lock_holder_records.rs
let mut file: std::fs::File = std::fs::OpenOptions::new()
    .append(true)
    .open(path.as_path())?;
```

Exclusive creation protected a new file name.
It could still use a linked parent,
and appending could follow a link at the file name itself.

## Verification

Use the package controls with disposable fixtures.
The following filters select the replacement checks and the writing checks.

```sh
# package/git-policy/cli/mise.toml
mise run //package/git-policy/cli:native:test:host -- \
  a_pass_that_read_a_finished_holder \
  a_link_to_another_record_folder \
  the_name_of_a_finished_holder_cannot \
  lock_holder_records::tests::
```

- At `e797f938c9` both the folder and proof controls failed.
  The proof assertion said `the linked directory proves nothing`.
  The check for the new file reported `keep the replacement` and `No such file or directory`.
- At `82112bc3d3` the replacement in the same folder failed with `keep the new record`
  and `No such file or directory`.
- At `d37f0b11c8` the normal writer produced a header and both lines.
  Both the linked folder and the linked file tests failed.
- At `a96c2e0b18` the focused ZFS run passed all 48 selected tests.
  The Btrfs run passed all 17 selected tests,
  including an actual snapshot and the refusal cases.
  The hard link control removes the second name and checks that a normal append works again.

## Verified workarounds

Use the source repairs `1ea95502cb` and `a96c2e0b18` together.
The reader keeps the directory it opened.
In `lock_holder_record_reads.rs:339` to `:345` it checks the current file number and type before removal.

```rust
// lock_holder_record_reads.rs
let Ok(current) = statat(folder, &record.name, AtFlags::SYMLINK_NOFOLLOW) else {
    continue;
};
if current.st_ino == record.inode
    && FileType::from_raw_mode(current.st_mode) == FileType::RegularFile
{
    let _removed = remove_entry(folder, &record.name);
}
```

The writer opens that kind of directory in `lock_holder_records.rs:377` to `:385`.
Its append at lines 394 to 405 refuses links and requires a regular file with a single name.

```rust
// lock_holder_records.rs
OFlags::WRONLY
    | OFlags::APPEND
    | OFlags::CLOEXEC
    | OFlags::NOFOLLOW
    | OFlags::NONBLOCK,
```

```rust
// lock_holder_records.rs
if !metadata.is_file() || metadata.nlink() != 1 {
```

A refused write can leave a later command without evidence to clear a lock.
The removal check and unlink are separate operations.
A replacement between them,
in-place changes to one inode or inode number reuse remain outside this check.
The directory handle protects the opened record folder,
including if its path is renamed.
It does not establish the identity of every ancestor of the Git directory.

## What does not work

The [bounded listing][window] alone did not protect these names.
Both `.86` and the first candidate at `f535e6bb85` created one record through the directory link.
After replacing the link with a real directory,
both also wrote the expected local record.
No test requires deleting a user's old records.

## Upstream filing artifact

Nothing to add upstream.
The wrapper owns the reading,
the removal and the write.
Issue 6923 concerns repeated listings and does not establish that a replacement happened on the workstation.

[window]: git-lock-record-cleanup-stays-on-the-same-files.md
