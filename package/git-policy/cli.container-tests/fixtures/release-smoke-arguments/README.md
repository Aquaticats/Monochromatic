# Release smoke command reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript release smoke command;
open:
the Rust implementation and its test binding.

## Boundary

These fixtures freeze the behavior of:

- `package/git-policy/cli/bin/native-release-smoke-arguments.ts`:
  option parsing and its misuse diagnostics.
- `package/git-policy/cli/bin/native-release-smoke-checks.ts`:
  route constants,
  the three checks,
  line and prefix matching,
  findings,
  the three-route verdict,
  and the missing-executable refusal.
- `package/git-policy/cli/bin/native-release-smoke-archive.ts`:
  real GNU tar release archive extraction,
  executable discovery,
  and its refusals.
- `package/git-policy/cli/bin/native-release-smoke-run.ts`:
  only `answerTextOf`,
  because findings quote its answer text.
- `package/git-policy/cli/bin/native-release-smoke-error.ts`:
  the two error names the captured refusals carry.

The capture does not cover starting a real wrapper,
`runReleaseSmokeCommand` process spawning,
the top-level program loop or its exit codes,
or live release smoke verification.

## Revision and capture

- Capture revision:
  `a7c5042df5536aaa9debc6f8c26679c8d3376b61`.
- Each fixture records the SHA-256 of the five captured TypeScript sources.
- The capture invoked the TypeScript functions directly with Node 26.15.1.
- Archive cases staged real folders and packed them with GNU tar 1.35
  and gzip.
- Each run ran twice in separate disposable fixture folders.
- The two captures were byte-identical after the normalizations below.
- No TypeScript generator is committed.

## Normalizations

- The disposable fixture root path is replaced with `<work-root>`.
- The random `mkdtemp` suffix of the extraction folder,
  which always has the `native-release-smoke-` prefix and six letters or digits,
  is replaced with `native-release-smoke-<random>`.
- Nothing else is normalized:
  no durations,
  process identifiers,
  platform metadata or machine names are recorded.

## Fixtures

- `arguments.json`:
  33 `commandLine` cases,
  accepted forms and every misuse branch,
  including the equals form,
  values starting with a dash,
  option-like values,
  help flags,
  and the option terminator.
- `checks.json`:
  71 cases:
  `carriesLine`,
  `carriesExactLine`,
  route names and constants,
  `smokeChecks` without and with the expected release,
  `checkFindings` on passing,
  failing and malformed answers,
  `answerTextOf`,
  `runReleaseSmokeChecks` over a fake runner and one regular stand-in file,
  and the missing-file refusal.
- `archive.json`:
  eight `extractReleaseArchive` cases over real tar archives:
  a good archive,
  an executable nested below the top folder,
  an executable without execute mode,
  no executable,
  two executables,
  an executable that is a symlink,
  an executable that is a directory,
  and a file that is not an archive.

## Reproduce

From the repository root at the capture revision,
run the following with a disposable `HOME` and output folders under `${HOME}/temp/agent`:

```sh
# repository root
node package/git-policy/cli/bin/native-release-smoke-archive.unit.test.ts
node package/git-policy/cli/bin/native-release-smoke-arguments.unit.test.ts
node package/git-policy/cli/bin/native-release-smoke-checks.unit.test.ts
```

The capture also used a disposable Node driver that called the exported TypeScript functions over fixed inputs.
It is not committed.

## Limitations

- Archive extraction cases need GNU tar with gzip support.
  A different tar program may quote a different unpacking diagnostic.
- The duplicate-executable diagnostic lists paths in Node's readdir order.
  The capture recorded the top-level executable before the nested one;
  the Rust port orders entries deterministically instead of relying on directory order.
- The fake runner in `checks.json` replaces the real wrapper binary.
  It proves the route selection and diagnostic text,
  not that a released wrapper answers those lines.
- The `runReleaseSmokeChecks` cases materialize a plain regular file,
  so the refusal of a path that is not a file is captured separately.
- Process spawning,
  deadlines,
  output limits,
  scratch cleanup and the CLI exit statuses are not captured here.
