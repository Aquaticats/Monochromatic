# Native check-scope accounting fixtures

These fixtures capture the pure TypeScript behavior of the native check-scope accounting group for issue 6360.
The captured source revision is `ce365d5d720bc7de3d96568c809fa2a108bbd734`.
`index.json` records every captured source file and every fixture file with its SHA-256 digest and size.

The boundary covers:

- `package/git-policy/cli/bin/native-check-scope-accounting.ts` and its unit test.
- `package/git-policy/cli/bin/native-check-scope-bound-lines.ts` and its unit test.
- `package/git-policy/cli/bin/native-check-scope-leftover-processes.ts` and its unit test.
- `package/git-policy/cli/bin/native-check-scope-watch-accounting.ts` and its unit test.
- `package/git-policy/cli/bin/native-check-scope-program-exit.ts` and `native-check-scope-command-outcome.ts`.
- The dependency behavior those files call:
  `cgroup-whole-readings.ts`,
  `native-gate-arguments.ts`,
  `native-gate-container-cgroup-memory.ts`,
  `native-gate-container-processes.ts`,
  `command-deadline.ts` and the shared stand-in cgroup fixture.

## Fixture groups

- `whole-readings.json`:
  `partsOf`,
  `answersEveryPartOf` and `isRemoved` from the shared whole-reading rule,
  with numbered and numeric part records and removed-file rejections.
- `paths.json`:
  `checkScopeCgroupPath` with destination roots and user ids.
- `accounting.json`:
  `readScopeAccounting` over sterile file trees,
  covering full readings,
  local and subtree event counters,
  malformed texts,
  CPU quota shapes,
  empty and missing groups,
  rejected non-directory and directory shapes,
  and replacement readings that lose or add parts.
- `bound-lines.json`:
  `countedText`,
  `refusedForkLine`,
  `memoryKillLine`,
  `throttledLine` and `boundLinesOf` over explicit samples,
  including singular counts,
  missing figures,
  thresholds,
  formatting and ordering.
- `leftover-processes.json`:
  pure leftover line and program-name records,
  `processLabelOf` explicit argument arrays,
  reader cases over fake control-group trees,
  and deadline wait cases.
- `watch-accounting.json`:
  the watch keeps a whole reading after the control group goes,
  does not replace it with a partial reading held at its file,
  and stays unread for a missing group.
- `program-exit.json`:
  `startScopeClient` with status,
  both streams,
  signal ending,
  missing start,
  deadline timeout,
  working directory and explicit environment.

## Normalizations

- The disposable control-group path and the ISO read timestamp are recorded as `<cgroup-path>` and `<read-at>`;
  the capture and verifier check that the timestamp has JavaScript millisecond precision before replacing it.
- Rejected filesystem readings record the error `code` and `name` only,
  such as `ENOTDIR` or `EISDIR`.
- Leftover process fixtures replace the inert child's process number with `{{HELD_PID}}`.
  The child is a `node -e` process that waits until the fixture kills it.
  `observedProcesses` records its argument array,
  with the executable recorded as `node` (the basename `processLabelOf` reads),
  so Rust tests inject the observation instead of reading `/proc`.
- The watch held-file case uses a named pipe only to choose when the control group goes away;
  the output is the kept whole reading.
- Program exit records the `node` executable name rather than its absolute path.
  The working-directory output is `<working-directory>`.
  A refused start records `<start-error>` because Node and Rust phrase the operating system refusal differently.
- No timing value is compared;
  the timeout case uses a 100 ms deadline and a child that prints nothing,
  so no scheduled output decides its result.

## Limitations and gaps

- No systemd manager or service is started,
  and no live controller is run.
- The reader fixtures cover the process observation shapes recorded in `observedProcesses`,
  not every `/proc/<pid>/cmdline` encoding a real host can hold.
- The program-exit fixture does not include a descendant that keeps both streams open after the client exits,
  the five-second output grace,
  or the sixteen mebibyte stream capture limit with a writing child;
  the timeout,
  failed start and both captured streams are covered.
- The watch fixture uses fixed polling intervals in a disposable directory and does not measure scheduling.
- No mutation campaign,
  container run,
  network access or machine change was performed.

## Reproduction

See `REPRODUCE.md` for the exact verification command.
The corpus was generated twice into separate disposable directories and byte compared with no differences.
No TypeScript generator is committed;
`REPRODUCE.md` reads the fixtures and checks the current TypeScript against them.
