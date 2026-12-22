# Btrfs host command wrapper reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit;
open:
the Rust port and its test binding.

## Boundary and revision

`cases.json` freezes the CLI behavior and rejection paths of
`package/git-policy/cli/bin/native-test-host-btrfs.ts`
at commit `879c2d54de180254dbb6ec76b9501a296f7b9bf3`.

The wrapper imports `package/git-policy/cli/bin/native-rented-gate-summary.ts`
for its not-run marker and summary builder,
so the capture covers both files.
The cases cover the terms of
`package/git-policy/cli/bin/native-test-host-btrfs.unit.test.ts`:

- `prints the distinct controls that did not run and their count after the program's own output`
  is case `unit-test/prints-distinct-controls-after-program-output`.
- `answers the status the program exited with`
  is case `unit-test/answers-the-child-status`.

Additional cases cover the usage refusals,
a missing program,
a non-executable program,
empty output,
both streams passed unchanged,
nonzero exit status,
a signal-ended child,
arguments passed unchanged,
controls from standard output,
controls in stream order,
a marker line without a newline,
markers split across chunks,
unrelated and PID-namespace lines,
multibyte UTF-8,
output past the shared supervisor capture limit,
and invalid UTF-8 bytes.

## Fixture shape

`cases.json` is one document with:

- `schemaVersion` and `about`;
- `captureCommit`;
- `sourceFiles` and `sourceTestFiles`,
  each repository-relative;
- `normalizedFields`;
- `cases`,
  each with `id`,
  `sourceTest`,
  `input` and `expected`.

A case input has a `kind`:

- `usage-no-arguments` or `usage-empty-program`;
- `missing-program`,
  which names the inert absent program word;
- `not-executable`,
  which materializes a non-executable file under the disposable case folder;
- `stand-in`,
  which names the argument words and a scenario with ordered stream steps,
  an exit code and an optional signal.

The expected record holds `status`,
the stream text as `stdout` and `stderr`,
or `stdoutBytes` and `stderrBytes` when a stream does not round-trip through UTF-8,
the stand-in call arguments as `calls`,
or `stdoutRepeat` for the large repeated output.
A failed start's error sentence is compared byte for byte.

## Reproduction

The capture ran on Node `v26.15.1` from the repository top level.
A disposable generator in the run scratch folder imported no repository code
except running the TypeScript wrapper as a child process over an inert Node
stand-in that reads its scenario from the environment.
It wrote `cases.json` with two newlines per document,
and two separate runs produced byte-identical files with `diff -r`.
The generator is not committed.
The final Rust replay command is:

```sh
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- --test btrfs_host_command_reference_corpus --test btrfs_host_command_filter_tests --test btrfs_host_command_cli_tests --test btrfs_host_command_cleanup_tests
```

## Normalization and limits

Two fields are recorded in a compact or normalized form.
The not-executable start case replaces its disposable case-folder path in the
error sentence with `<case-root>`.
The large repeated output is stored as a repeated text rule whose expanded bytes
are the captured stream.
No clock,
random value,
host name or environment value appears in the corpus.
The committed stand-in scenario describes behavior only;
the Rust test materializes it through the crate's native stand-in program,
never through Node or a shell script.
