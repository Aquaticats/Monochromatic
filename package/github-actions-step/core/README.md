# `@monochromatic-dev/github-actions-step-core`

The support every GitHub Actions workflow step program shares:
the runner files a step appends to,
running a program with the exit status the shell would have given,
the lines a step prints,
the JSON and path readings a step makes,
and the Windows program lookup and `cmd.exe` quoting.

The source imports only `node:` modules,
so `package/monorepo-task/core-exec` programs that run in a job before any dependency is installed load it from source by path.

## Exports

Import the TypeScript source with the `/ts` subpath,
such as `@monochromatic-dev/github-actions-step-core/ts`.
- `runStep(work)`:
  runs the step's work and turns a `StepExitError` into its own exit status,
  printing any other error to standard error and setting status 1.
- `say(line)` and `sayOnStandardError(line)`:
  print one line to standard output or standard error.
- `annotationDataOf({ text })`:
  escapes `%`,
  a carriage return and a line feed for the data of a GitHub Actions command.
- `failWith({ message, status })` and `refuseOnStandardOutput(message)`:
  print an error line and end the step with the given status.
- `requiredEnvironment(name)`:
  reads an environment variable the step cannot work without.
- `appendToRunnerFile({ variable, text })`:
  appends text to the file a runner variable names.
- `readJsonFile(path)`,
  `jsonAt({ value, keys })`,
  `rawJsonText(value)` and `rawJsonTextOrEmpty(value)`:
  read JSON and follow a `jq` path with the exit status `jq` gives.
- `withoutTrailingLineBreaks(text)`:
  drops trailing line breaks as `$(...)` does.
- `pathFacts(path)`,
  `isExecutable(path)` and `readTextIfPresent(path)`:
  look at paths as the shell's file tests do.
- `runProgram(request)`,
  `runProgramOrEnd(request)`,
  `StepExitError`,
  `COMMAND_NOT_FOUND_STATUS`,
  `ProgramRequest`,
  `ProgramResult`:
  run a program with the arguments passed as they are,
  and return or end with its status.
- `windowsProgramLaunch({ file, args, cwd, environment, platform? })`,
  `escapeWindowsBatchArgument(argument)`,
  `escapeWindowsBatchFile(file)` and `ProgramLaunch`:
  resolve a program along `PATH` and `PATHEXT` on Windows and quote batch arguments and paths for `cmd.exe`.

## Verification

`pants --no-pantsd export-codegen //package/github-actions-step/core:test.unit` runs the unit tests.
`pants --no-pantsd export-codegen //package/github-actions-step/core:lint` runs the package's lint checks.
