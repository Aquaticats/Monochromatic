# `@monochromatic-dev/github-actions-step-test-fixture`

The disposable runner and recording stand-ins that tests of GitHub Actions workflow step programs use.

A test gets a scratch checkout,
a temporary runner folder,
the four files a step appends to (`GITHUB_OUTPUT`,
`GITHUB_ENV`,
`GITHUB_PATH` and `GITHUB_STEP_SUMMARY`),
and a folder of stand-in programs that comes first on `PATH`.
A run returns the status,
both output streams,
the four runner files and the records the stand-ins kept.
Nothing here reaches the network,
a registry or a developer's own tools,
and every secret in it is a fake.

The stand-ins claim nothing about the real programs:
a test that needs a real program's output says where it copied it
from.

## Exports

Import the TypeScript source with the `/ts` subpath,
such as `@monochromatic-dev/github-actions-step-test-fixture/ts`.
- `createStepFixture()`:
  makes the disposable runner,
  with `answerCurl`,
  `writeLock`,
  `makeArchive`,
  `writeProgram` and `run`,
  and removes its folder when the `await using` scope ends.
- `binstallSource()`,
  `releaseProgramSource()`,
  `npmSource()` and `policyCliSource()`:
  the source of the stand-in programs a test packs into an archive or writes onto `PATH`.
- `FAKE_RECORD_DIRECTORY_VARIABLE`,
  `FAKE_CURL_SCENARIO_VARIABLE`,
  `CURL_CALLS_FILE`,
  `CURL_CONFIG_FILE`,
  `PODMAN_CALLS_FILE`,
  `PODMAN_LOGIN_INPUT_FILE`,
  `NPM_CALLS_FILE` and `NPM_PROGRAM_CALLS_FILE_SUFFIX`:
  the names the stand-ins read their scenario and record their calls with.
- `interpreterLine()`,
  `writeScript()`,
  `readIfPresent()` and `collect()`:
  write executable stand-ins,
  read a runner file that may be absent,
  and run a command and collect its status and output.
- `writeRecorder()`,
  `callsOf()` and `runStepProgram()`:
  write a stand-in that records its arguments,
  read those records,
  and run a step program of the test's package with the runner's environment.
- `CurlRule`,
  `StepRun`,
  `StepFixture`,
  `ArchiveRequest`,
  `ArchiveResult`,
  `ProgramFile` and `RunRequest`:
  the shapes the runner takes and gives back.

## Verification

`pants --no-pantsd export-codegen //package/github-actions-step/test-fixture:test.unit` runs the unit tests.
`pants --no-pantsd export-codegen //package/github-actions-step/test-fixture:lint` runs the package's lint checks.
