# Gate assembly reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript of the assembled gate entry point
before any Rust edit for the gate-assembly port group of issue 6360.
Open:
owner review and the live container exercise.

## Boundary and revision

The captured source revision is `4983ae4e1cd1b695c5c2e947b24bc057c12e966e`.

The corpus freezes the top-level behavior of
`package/git-policy/cli/bin/test-native-container.ts`
and the modules it imports for one gate run:

- startup option parsing for the gate limits and the test filter,
- the process bound raise line and the memory bound line,
- the sidecar lock check before any build,
- the image tag and the local image listing before the build,
- the disposable build context and the evidence directory,
- the run containers and the seccomp profile derived from the host profile,
- the gate base image ensure,
  pull and build,
- the source snapshot,
  dependency stand-ins,
  vendoring and generated Containerfile,
- the test image build,
  inspection and replaced image cleanup,
- the run manifest writes before,
  during and after the container pair,
- the Clippy toolchain lookup and printed line,
- the suite and Clippy container commands,
  deadline handling and removal,
- the pass line,
  the refusal sentences and the exit status,
- and the `passed.json` record written only after both checks pass.

Each expected case records:

- `status`:
  `accepted` or `rejected`.
- `error`:
  the caught error class name and exact message,
  or null.
- `exitStatus`:
  the exit status of the driver process.
- `stdout` and `stderr`:
  every printed line in order,
  with disposable paths normalized.
- `calls`:
  every external command in call order,
  each with its program,
  complete argument array and `TMPDIR`,
  plus the generated Containerfile text for the test image build.
- `evidenceFiles`:
  null when no evidence directory was made,
  an empty object when the directory holds no file,
  or each evidence file name and exact text.
- `leftoverContexts`:
  every entry left in the package scratch base after the run.

## Inputs and normalization

`inputs/` holds the stable repository texts the gate reads:
the gate and end-to-end Containerfiles,
the browserslist data lock and download program,
and the host seccomp profile the stand-in podman reports.

The capture normalized only these fields:

- the disposable case root is recorded as `<root>`;
- the test build context is recorded as `<context>`
  and the derived base build context as `<base-context>`;
- the evidence directory path is recorded as `<evidence>`,
  and its random run id as `<run-id>`;
- a JSON parser detail in the podman security report refusal
  is recorded as `<json-error>`;
- `CONTAINER_LIMIT_DISK_WEIGHT` is `off` during the capture,
  so the container bounds carry no host control-group probe;
- concurrent dependency stand-in `cargo metadata` calls
  are ordered by manifest path;
- concurrent suite and Clippy container run and removal calls
  are ordered suite before Clippy;
- concurrent container start and ID lines
  are ordered start lines then ID lines,
  suite before Clippy.

Two complete capture runs into separate output folders produced
byte-identical `cases.json` files.
The TypeScript capture driver and stand-in programs were kept in scratch
and are not committed.

## Cases

- `accepted-defaults`:
  no gate options,
  a base image build,
  a test image build replacing an earlier image,
  both containers passing,
  and `passed.json` written.
- `accepted-overrides-filter`:
  `--memory 3g`,
  `--cpus 2`,
  `--pids-limit 100` and
  `--test-filter alpha::test`,
  with an existing base and a replaced image podman refused to remove.
- `rejected-unknown-option`:
  an option outside the gate grammar is refused before any command runs.
- `rejected-malformed-memory`:
  a malformed memory size is refused with the shared tooling error.
- `rejected-test-filter-empty`:
  an empty test filter is refused before any command runs.
- `rejected-sidecar-lock`:
  a stale sidecar lock is refused after the two startup lines.
- `rejected-security-report`:
  podman reports its security settings in unreadable text after the image listing.
- `rejected-test-build`:
  the test image build exits nonzero.
- `rejected-suite-failure`:
  the suite container exits nonzero and the manifest keeps both recorded IDs.
- `rejected-clippy-failure`:
  Clippy exits nonzero with captured stderr and the manifest keeps both recorded IDs.

## Terms covered by TypeScript behavior

The top-level script has no unit test of its own.
The corpus covers the behavior of the imported modules whose tests are:

- `native-gate-container.unit.test.ts`:
  container identity lines,
  ID file reporting,
  removal on success and failure,
  capture for Clippy and streaming for the suite.
- `native-gate-checks.unit.test.ts`:
  starting both checks together,
  the pass line,
  the failure sentences and both failures in order.
- `native-gate-run-manifest.unit.test.ts`:
  manifest field order,
  the container record IDs written as each client reports them,
  and the final write after a failure.
- `native-gate-container-limits.unit.test.ts`:
  default and overridden container bounds,
  the raised process line and the memory line.
- `native-gate-test-filter.unit.test.ts`:
  the filter words after the image,
  the empty filter refusal and the unknown option refusal.
- `native-gate-proof.unit.test.ts`:
  the `passed.json` record shape with the tested image ID.
- `native-test-base.unit.test.ts` and `native-sidecar-lock-check.unit.test.ts`:
  the pull and base build command arguments,
  the sidecar lock command arguments and refusal text.
- `native-gate-syscall-profile.unit.test.ts`:
  the derived profile arguments,
  the evidence files and the printed line.

## Named comparisons

- TypeScript `bin/test-native-container.ts` against the live wrapper layers
  over `cases.json`,
  with native inert stand-in children on `PATH` and a disposable minimal repository.
- Captured stdout lines,
  caught error name and message,
  exit status,
  external command arrays,
  generated Containerfile text,
  evidence file bytes and leftover context listing are compared exactly.
- The digest control hashes every captured TypeScript source and
  every committed fixture file listed in `index.json`.

## Limitations

- No real Podman,
  container,
  image pull,
  image build,
  network request,
  systemd unit or host change is used.
- The stand-in children replay the recorded command answers;
  they do not compile any crate or run any container.
- Timing is not compared beyond the fixed deadline and stop grace values
  and the deterministic refusal sentences.
- The capture does not freeze the complete live catalog of every imported
  parser or scanner,
  which belongs to the modules' own corpora.
- Live build selection and the complete container exercise remain with the owner.
