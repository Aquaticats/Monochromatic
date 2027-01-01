# Service measurement reference fixtures

Reference corpus for the latency program,
its Git,
shape,
service,
evidence,
scratch,
root and measure modules of the Git wrapper benchmark at revision `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.

## Boundary

These fixtures freeze the current TypeScript behavior of:

- `package/git-policy/cli/bin/native-perf-scenarios.ts`:
  the forwarded scenario list.
- `package/git-policy/cli/bin/native-perf-git.ts`:
  `straceArguments`,
  `environment`,
  `timed`,
  `setup`,
  `repository` and `enableSshSigning`.
- `package/git-policy/cli/bin/native-perf-shape.ts`:
  `sampleEditsOf` validation,
  paths and prepare effects,
  `evictRepositoryCache` commands,
  and `shapedRepository` copy,
  hook and remote refusal.
- `package/git-policy/cli/bin/native-perf-root.ts`:
  `makeRoot` directory layout,
  binary mode and links.
- `package/git-policy/cli/bin/native-perf-evidence.ts`:
  `parseRecords` and `collectEvidence`.
- `package/git-policy/cli/bin/native-perf-scratch.ts`:
  the default holder deadline,
  `findHolders` for quiet and held trees,
  and `removeScratchRoot` removal and holder refusal.
- `package/git-policy/cli/bin/native-perf-service.ts`:
  `makeSigningKey` success and command failure,
  `makeService` two served worktrees,
  a service that ends without listening
  and a socket path over 107 bytes,
  and `assertServiceAnswers` acceptance,
  refusal and signal-ended refusal.
- `package/git-policy/cli/bin/native-perf-measure.ts`:
  paired sample order,
  wrapped and direct failures,
  trace file names,
  prepare events,
  runtime delivery and the page-cache eviction path.
- `package/git-policy/cli/bin/native-perf.ts`:
  three rejections before measurement,
  a no-scenario run's report document
  and a commit-service run with fixed clocks,
  a stand-in wrapper and a stand-in service.

Every JSON file names its repository-relative source paths and `capturedAtRevision`.
Each case has a stable `id`,
an `operation`,
its `input`,
and its `expected` result.
A returned value appears under `expected.value`.
A thrown error appears under `expected.error` with the error `name` and `message`.

## Reproduction

The capture generator was run under Node `v26.15.1` on a disposable fixture tree
outside this repository and is not committed.
Its steps were:

1. Load the TypeScript modules from `package/git-policy/cli/bin` by file URL.
2. Create each fixture repository,
   signing key,
   root,
   holder and stand-in command under one disposable scratch directory.
3. Replace `process.hrtime.bigint` with a fixed sequence of start and end nanoseconds
   for every captured `timed` and `measure` case.
4. Replace `Math.random` with the fixed value `0.5` for the prepare case.
5. Replace the CLI process's `Date` with `2026-01-02T03:04:05.678Z` through a Node preload module,
   and use a fixed `process.hrtime.bigint` pair sequence there.
6. Supply stand-in native programs for `ssh-keygen`,
   `dd`,
   `strace`,
   the wrapped `git` and the commit service.
   The stand-in service listens on the socket it is given and records its arguments.
   The stand-in commit wrapper records a fixed timing line.
   The injected clock supplies all reported sample durations.
7. Normalize only the placeholders documented below and write each JSON document
   with two-space indentation and one trailing newline.

The generator ran twice into separate output directories.
`diff -ru` of the two output directories was empty and both runs exited 0.
The corpus was copied from the first run.

## Normalization limits

- The absolute disposable fixture root is replaced by `<root>`.
- The absolute capture scratch directory is replaced by `<scratch>`.
- The random service runtime directory name is replaced by `<runtime>`.
- The two worktree instance names hashed from the disposable paths are replaced by `<instance-first>`,
  `<instance-second>` or `<instance>`.
- A holder process id is replaced by `<pid>`.
- The committed wrapper stand-in path in the CLI document is replaced by `<binary>`.
- Inputs that name an absolute path for a pure function keep their literal path
  (`/scratch/root` in `environment` cases and `/runtime/rt` in one runtime case).
- The command failure message for `makeSigningKey` records the error's `name` and `message` separately,
  without Node stack frames.
- The three CLI rejection cases record the exit status,
  stdout and the error's `Error: ...` message line,
  without Node stack frames.
- `parseRecords` records the returned records.
  The diagnostic sentence printed to stderr for the torn line is not part of the expected value,
  because its wording comes from Node's JSON parser.
- The traced measure case records the trace file names and the wrapped trace file's arguments.
  The direct side runs the installed `/usr/bin/strace`,
  whose record contains host timestamps and syscalls,
  so its file content is not captured.
- The cold measure case runs the installed `dd` with `iflag=nocache` and records the resulting report;
  `dd`'s process outcomes are not part of the report.

No random source,
clock,
process id,
host name or absolute account path appears in the corpus.

## Limits

All timing values come from injected clocks.
No wrapper latency or host performance was measured while capturing.
The stand-in service listens on a Unix socket but implements no commit service protocol.
The commit scenario's direct side runs real Git in a disposable repository,
and its wrapped side runs the stand-in wrapper.
