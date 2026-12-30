# The compiled baseline rules of forbidden-strings are a committed file, 2026-12-30

**Written by Claude**.
The owner asked on 2026-12-30:
"A permanent fix of the error caused by lack of memory?
Surely there is an elegant way?"
The answer was to calculate the table once and store it.
The owner has not accepted or rejected this page.

## What holds

`package/forbidden-strings/cli/data/builtin-rules-precompiled.bin` and `builtin-rules-names.txt` beside it
are compiled from `builtin-rules.txt`,
committed,
and embedded in every program that uses the scanner.
No Cargo build compiles the rules.

After a change of the rules or of the engine,
`pants --no-pantsd export-codegen //package/forbidden-strings/cli:generate.precompiled` writes both files again.
The test `package/forbidden-strings/cli/tests/builtin_precompiled.rs` compiles the rules,
compares every byte,
and names that command when a file is stale.

## Why

A build script compiled the rules in each Cargo workspace that depends on the scanner.
Measured on 2026-12-30 with eight processors,
that took 4.1 GB of memory,
99.7 seconds of processor time and 16.7 seconds.
Six workspaces did it at once on a machine with 32 GB,
and one of the scripts was killed
([run 52727029901](https://github.com/Aquaticats/Monochromatic/actions/runs/52727029901)).
The log names signal 9 and no reason,
so the lack of memory is well supported and not proven.

The result is always the same:
two builds on an Intel machine and one on an AMD machine gave the same bytes.
Arm was not compared.
The rules had changed twice since 2026-11-01,
so the file of 3.5 MB adds little to the history.

## What was not chosen

- A build script that needs less memory:
  every build would still do the same work again.
- Starting fewer builds at once by their measured memory:
  the work stays,
  and a build waits for it.
  It is the next place to look when the log names a kill for memory again.
