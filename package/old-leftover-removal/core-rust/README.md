# monochromatic-old-leftover-removal

What `cargo-shadow` and `podman-shadow lean` both need to remove old leftovers:

- `clock` and `clock_record`:
  the rule that a wall clock set forward makes nothing old,
  told from ordinary time by the machine's own boot clock.
  Each program hands in its record's names and how it writes a file.
- `deadline`:
  the bound a pass ends on.
- `free_room`:
  the free room of a drive,
  the bound below which more than age asks for is removed,
  and sizes in GiB.
- `process_table`:
  the listing of the process table,
  never a shorter list,
  and the readers of a process's status.
- `small_files`:
  reading a record without anything at its name holding the caller.
- `time_stamps`:
  RFC 3339 text and milliseconds since 1970.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.
No release of this crate is out.

The clock rule's controls stand with `cargo-shadow` (`package/cargo-shadow/cli/src/lean_clock_tests.rs`),
which reaches the rule through its own names;
the `test-only-switches` feature lets a test of a program make a deadline pass.
