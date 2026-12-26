# The read counters of a Linux process hold what its ended children read

**Written by Claude**.
Met on 2026-12-26 on kernel `7.3.9-2-cachyos`.

## Symptom

`/proc/<pid>/io` of an agent's process (`pi`) showed 2 to 50 GB read from the disk within an hour,
in jumps of tens of thousands of read calls,
although the process held hardly a file open while they came.
The file finder of an extension was blamed for it:
wrongly,
since no running `pi` had that library mapped.

## Root cause

The file counts for the whole process,
and the kernel adds the counters of a child to its parent's when the parent waits for the ended child.
The manual page `proc_pid_io(5)` says that the file counts for the process [and its waited-for children][io].
So a program that starts commands and waits for them shows their reads as its own,
all at once,
at the moment each one ends.

## Verification

A shell started a program that read a file of 80,000,000 bytes and printed its own counters,
then the shell printed its own:

```text
parent before:                            rchar: 8622       syscr: 14
  the child itself:                       rchar: 80108642   syscr: 1261
parent after the child was waited for:    rchar: 80118060   syscr: 1286
```

`cat` shows nothing here:
it copies without the calls that `rchar` counts.

## Verified workarounds

- Take the difference over a moment in which no child ended,
  or leave out programs that start others
  (agents,
  shells,
  launchers,
  build tools).
- Ask whether the process holds the files open:
  `ls -l /proc/<pid>/fd`,
  many times a second while the counter rises.
- Whether a library is loaded at all stands in `/proc/<pid>/maps`.
  Look there before blaming it.

## What does not work

- Matching a count by its size.
  Two such matches on that morning
  (the number of log files,
  the number of tracked files) were chance.

## Upstream filing decision

Nothing to file:
the kernel does this on purpose.

[io]: https://man7.org/linux/man-pages/man5/proc_pid_io.5.html#:~:text=waited%2Dfor%20children
