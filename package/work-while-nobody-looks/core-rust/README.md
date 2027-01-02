# monochromatic-work-while-nobody-looks

Keeps a run's output on disk under a caller's bound,
shows it to any number of readers at their own speed,
and records the end with its status.

UNAPPROVED AND NON-FINAL;
written by Claude on 2027-01-02;
this is the first half of the package:
starting a command (`start_kept_run`,
`end_kept_run`,
`list_kept_runs`) comes later.
No owner acceptance is quoted.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.
This crate stands at `0.1.0-alpha.1` and no release is registered for it.

## What it holds

The kept output knows neither mvm nor machines nor programs.
It takes bytes of two streams from whoever runs something and gives them to readers.

- `create_kept_output` makes the writer,
  its files and the writer lock.
- `KeptOutputWriter::append` appends one whole piece from standard output or standard error.
- `KeptOutputWriter::finish` writes the end status.
- `read_kept_output` takes pieces from a position,
  waiting up to a bound by sleeping,
  and returns them in write order with their stream,
  a `Skipped` count at the place middle bytes are missing,
  a `DiskFull` notice at the place the disk refused a piece,
  and the end when the writer finished or went away.
- `latest_position` names the position after every byte written so far,
  so a reader can start from now.
- `remove_kept_output` removes the files and leaves the folder to its caller.

## Layout and its cost in writes

One folder holds four files,
all private to the account on Unix (mode 0600):

- `begin`:
  the first third of the bound;
- `tail-0` and `tail-1`:
  each the next third,
  taking turns after `begin` fills;
- `state`:
  the writer lock and,
  at the end,
  the status.

A piece is one frame of a 17-byte header and its payload.
Each append writes its frame once to the active file and costs one write call per header and payload.
A rotation truncates the other tail file and seeks it to the start,
one truncate and one seek,
no copy.
So every byte is written once and never rewritten;
the price is two tail files of a third of the bound each and a reader that scans frame headers.
Nothing is forced to the disk with `fsync`:
a power loss ends the run anyway,
and the state file is only a small record a reader checks.

## Boundaries

- A slow or dead reader holds nothing open in the writer,
  so it never holds up the writer or another reader.
- Inside the bound a reader gets every piece.
  Beyond it the beginning and the latest two thirds stay,
  and a reader is told `Skipped { skipped }` where the middle bytes are missing.
- The beginning and latest part live in files,
  never in memory,
  so thirty runs with a gigabyte bound each need no gigabyte of memory.
- A full disk is told to the writer once and to every reader as `DiskFull` at the place it happened;
  the run goes on and later pieces are kept.
- A reader after the end gets every piece and `KeptEnd::Finished(status)`.
- Bytes that are not UTF-8 stay as they are.
- A frame is whole or refused:
  a torn trailing frame is not shown,
  and a killed writer's reader gets the last whole piece and `KeptEnd::Missing`.
- Removal is the caller's call;
  nothing cleans up by itself.

## Build and test

```sh
# From the repository root.
pants --no-pantsd export-codegen //package/work-while-nobody-looks/core-rust:test
pants --no-pantsd export-codegen //package/work-while-nobody-looks/core-rust:lint
```
