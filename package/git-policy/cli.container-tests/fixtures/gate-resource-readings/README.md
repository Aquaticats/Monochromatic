# Gate container resource reading fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit;
open:
the Rust port and its test binding.

## Boundary and revision

`cases.json` freezes the behavior of these TypeScript modules at commit
`392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`:

- `package/git-policy/cli/bin/native-gate-container-cgroup-memory.ts`:
  `containerCgroupPathOf`,
  `fieldsOf` and `readContainerMemory` including the not-there and not-whole readings.
- `package/git-policy/cli/bin/native-gate-container-memory.ts`:
  `containerMemoryKilled`,
  `containerMemoryKilledLine` and `watchContainerMemory`.
- `package/git-policy/cli/bin/native-gate-container-peaks-the-peak-reading.ts`:
  `pollOnce` state,
  carried log lines,
  role IDs,
  kept samples and written JSON lines.
- `package/git-policy/cli/bin/native-gate-container-peaks.ts`:
  `recordGateContainerPeaks` outcomes and its command line on a deadline and on a missing option.
- `package/git-policy/cli/bin/native-gate-container-processes.ts`:
  `processLabelOf` and `containerProcesses` over sterile control-group listings.
- The supporting behavior those modules call:
  `package/git-policy/cli/bin/native-gate-evidence-directory.ts` for
  `evidenceDirectoryOf`,
  `appendedLogText` and `readContainerId`.

The cases cover the terms of these TypeScript test files:

- `package/git-policy/cli/bin/native-gate-container-memory.unit.test.ts`:
  cgroup scope paths,
  full kernel figures,
  missing and partial scopes,
  empty groups,
  readings that lose a kept part,
  kill counters and kill lines for both roles,
  and the memory watch over a running,
  absent and partly removed control group.
- `package/git-policy/cli/bin/native-gate-container-peaks.unit.test.ts`:
  sampling both roles beside named processes,
  ending a role whose scope goes,
  keeping the last whole reading when events are lost,
  watching a role whose directory remains,
  and reaching the deadline.
- `package/git-policy/cli/bin/native-gate-container-processes.unit.test.ts`:
  nextest names,
  program and first argument labels,
  programs without arguments,
  empty argument arrays,
  and heaviest-first process reads over fake scope listings.

## Fixture shape

`cases.json` holds one list of cases,
each with `id`,
`group`,
`operation`,
`input` and `expected`.
`index.json` records the captured source and test files with their bytes and SHA-256 digests,
the fixture digest and the normalized fields.
No case holds a clock reading,
process number or resident set size that varies.

## Normalizations and limits

- The disposable case directory is recorded as `<case-dir>`.
- A poll log offset subtracts the disposable case directory byte length when the log text names that directory.
- A sample's ISO 8601 millisecond timestamp is recorded as `<read-at>` after its shape is checked.
- An inert child process number is recorded as `{{HELD_PID}}`;
  its positive resident set size is recorded as `<POSITIVE_RSS>`.
  The label `node -e` is the captured basename and first argument of the inert stand-in.
- A rejected command line records whether its stderr contains the usage sentence;
  Node stack paths are not recorded.
- Recorded recording scenarios keep order-independent facts about their outcome and lines,
  because a poll loop's sample count depends on scheduling.
- No real container,
  control group,
  service manager or host change is used.
- Process reading in the corpus uses a sterile fake scope listing and the matching Rust
  integration point supplies fixed process observations.
- The kernel's `ENODEV` answer for a file it is removing is covered by the shared
  whole-reading and file-error modules,
  not by a fixture file on an ordinary filesystem.

## Reproduction

See `REPRODUCE.md` for the verification command.
The corpus was generated twice into separate disposable directories and byte compared with
no differences.
No TypeScript generator is committed;
`REPRODUCE.md` reads this fixture directory and checks the current TypeScript against it.
