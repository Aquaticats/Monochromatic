# The cost of the Cargo last-use database check at 2026-12-19T00:49:34-05:00

Status:
unapproved and non-final.
This record reports what was measured and checked,
and the open limits.

## What was measured

The built `cargo-shadow` with the check was compared with the same build with the check's call omitted from the shadow
start,
and with a same-binary control of the with-check build run again in the same round.
Each run started the shadow as `cargo fmt` with a stand-in real cargo that exits at once,
so the measurement is the shadow's own startup plus the check.
The command ran from a folder with no catalog repository and a disposable `CARGO_HOME`.
The three arms were interleaved in rotating order,
sixty rounds per fixture after five warm-up runs of each arm.
The host was shared with other work,
so absolute times are context only;
the ratio to the without-check build and the same-binary control are the result.

The cold run used the build before the verified-record file existed,
so every command ran the full SQLite check.
The stamped run used the build with the record,
so warm-up wrote the record and every later command took the unchanged-database path.

Each ratio below is the per-round ratio's median with its minimum to maximum range in parentheses.
The control ratio is the with-check build against the same-binary control.

## Cold check, no verified record

- No database file:
  without-check 2.240 ms,
  with-check 2.346 ms,
  control 2.407 ms;
  with-check over without-check 1.015 (0.553 to 2.341);
  with-check over control 0.974 (0.577 to 2.042).
  The added work is one `stat` and is inside the run-to-run spread.
- Healthy 57344-byte database:
  without-check 2.101 ms,
  with-check 2.650 ms,
  control 2.556 ms;
  with-check over without-check 1.207 (0.650 to 2.251);
  with-check over control 1.007 (0.605 to 2.306).
  The full check adds about 0.55 ms at this size.
- Healthy 1830912-byte database:
  without-check 2.542 ms,
  with-check 6.364 ms,
  control 6.290 ms;
  with-check over without-check 2.564 (0.854 to 4.624);
  with-check over control 0.979 (0.608 to 1.528).
  `PRAGMA quick_check` reads every page,
  so the full check adds about 3.8 ms at this size.

## Stamped check, verified record present

- No database file:
  without-check 3.536 ms,
  with-check 3.691 ms,
  control 3.496 ms;
  with-check over without-check 1.042 (0.653 to 1.818);
  with-check over control 1.032 (0.558 to 1.854).
- Healthy 57344-byte database:
  without-check 3.585 ms,
  with-check 3.618 ms,
  control 3.730 ms;
  with-check over without-check 1.026 (0.539 to 1.346);
  with-check over control 0.979 (0.545 to 1.540).
- Healthy 1830912-byte database:
  without-check 3.881 ms,
  with-check 4.041 ms,
  control 4.177 ms;
  with-check over without-check 1.034 (0.472 to 1.601);
  with-check over control 0.976 (0.404 to 1.526).

The shared host was slower during the stamped run than the cold run,
so the absolute medians are not compared across the two runs.
Within each run the with-check build is within the spread of the without-check build and the same-binary control once the
record exists,
and the large-database cost of the full check is gone from repeat commands.

## After the gate review at 2026-12-19T01:49:33-05:00

The check was measured again after the record comparison moved before Cargo's lock and the check stopped taking
`.package-cache-mutate`.
The same built binary ran in five arms interleaved in rotating order,
sixty rounds per arm after five warm-up runs:
`skipped` with the private-namespace marker so the check did nothing,
`no_database` with no database file,
`stamped` with a current verified record,
`cold_full_check` with the record removed,
and `skipped_control` as a same-binary control of `skipped`.
Each run started the shadow as `cargo metadata --no-deps` with a stand-in cargo,
a disposable `CARGO_HOME`,
`CARGO_BUILD_BUILD_DIR` and `CARGO_TARGET_DIR` under scratch.

- `skipped`:
  median 2.405 ms.
- `no_database`:
  median 2.384 ms;
  ratio to `skipped` median 1.048 (0.557 to 1.756).
- `stamped`:
  median 2.265 ms;
  ratio to `skipped` median 1.006 (0.542 to 2.093).
- `cold_full_check` of the 57344-byte database:
  median 2.892 ms;
  ratio to `skipped` median 1.211 (0.592 to 2.994).
- `skipped_control`:
  median 2.297 ms;
  ratio to `skipped` median 0.997 (0.509 to 1.581).

The stamped arm is within the spread of the skipped base and its same-binary control;
the full check of the 57344-byte database adds about half a millisecond when the record is absent or stale.

## Probe evidence behind the record

A real Cargo run on this machine,
with a disposable `CARGO_HOME` and a disposable workspace,
left `.global-cache`'s size,
modification time,
change time and SHA-256 unchanged across two `cargo check` runs,
both without and with a registry dependency (`itoa`).
Cargo therefore often leaves the database file unchanged between commands,
which is the state the verified record covers.

## Limits and open work

- A corruption that changes the database bytes without changing its device,
  inode,
  size,
  modification time or change time is not seen until the next change to any of those fields.
  On this host's ZFS a stat between two same-size in-place writes saw identical modification and change times in
  1989 of 2000 pairs,
  and two back-to-back writes between stats saw identical times in 1980 of 2000 pairs;
  the filesystem's timestamp quantum is about one millisecond.
  Ordinary writes by Cargo or another program change the size or a timestamp,
  and the next such change runs the full check.
- The measurements used a stand-in cargo that does no work,
  so they isolate the shadow's added time and do not measure a whole cargo build.
- The record file adds one dot file beside the database only after a healthy check through the shim;
  the shipped repair function writes no other file besides the record it is given.
