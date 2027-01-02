# Remote verification program reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before the Rust port for the remote verification program group of issue 6360.
Open:
owner review and a live rented gate run.

## Boundary and revision

The captured source revision is `879c2d54de180254dbb6ec76b9501a296f7b9bf3`.
The corpus freezes the production layer behavior the Rust gate program calls:

- `package/git-policy/cli/bin/native-rented-gate-program.ts`
- `package/git-policy/cli/bin/native-rented-gate-images.ts`
- `package/git-policy/cli/bin/native-test-base.ts`
- `package/git-policy/cli/bin/native-test-base-the-base-image.ts`
- `package/git-policy/cli/bin/native-gate-clippy-toolchain.ts`
- `package/git-policy/cli/bin/native-gate-syscall-profile.ts`
- `package/git-policy/cli/bin/native-gate-syscall-profile-the-profile-rules.ts`
- `package/git-policy/cli/bin/native-verification-process.ts`
- `package/git-policy/cli/bin/native-rented-gate-pid-namespace-controls.ts`
- `package/git-policy/cli/bin/native-rented-gate-pid-namespace-controls-the-control-words.ts`

`inputs/` holds the immutable fixture bytes the capture reads:
the gate base Containerfile and its two browserslist inputs,
a minimal lock naming the captured Rust toolchain,
the repository settings and placement placeholders,
two host seccomp profiles,
a narrowed mount rule,
a malformed profile text,
and a sample Rust crate whose manifest and library use `.fixture` names.

## Groups and cases

- `runCommand`:
  captured stdout and stderr with `capture: true`,
  a nonzero exit allowed as evidence,
  a nonzero exit refused with the `NativeVerificationError` sentence,
  streamed output to the process streams with `capture: false`,
  a deadline stop with its `CommandStoppedAtItsDeadlineError` sentence,
  and a missing program start refusal.
- `pidNamespaceControls`:
  the four controls all passing and one control failing,
  including every program word,
  working folder and printed line.
- `pullBase`:
  a successful resolver,
  pull and local image lookup,
  a failed registry pull keeping the local copy with the warning on standard error,
  a failed pull with no local copy,
  and an empty resolver answer.
- `ensureBase`:
  an existing derived tag inspected twice,
  a missing tag built and inspected,
  and a build whose later inspection finds no image.
- `buildTestImage`:
  a successful context write,
  cargo metadata and vendor calls,
  podman build and image inspection,
  a failed podman build,
  and a build that prints an empty image ID.
- `syscallProfile`:
  no seccomp filter,
  a host profile that already allows the calls,
  a derived profile written into the evidence folder,
  a malformed profile text,
  a mount rule narrowed by a capability,
  a filter with no profile path,
  and a podman report that is not JSON.
- `clippyToolchain`:
  a whole sysroot,
  one missing Clippy component,
  a missing lock,
  a nonzero rustup answer,
  and rustup absent from the search path.
- `programScratch`:
  the gate scratch root outside the account log folder,
  no quoted `node_modules` path in the program module,
  two distinct `run-` folders under one base,
  and a file where the base folder belongs.

## Inputs and normalization

Only these fields are normalized:

- disposable fixture paths under the shared fixture repository,
  the per-case folder and the run root are recorded as `<root>`;
- a stage line duration is recorded as `<seconds>`;
- a JSON parser detail in a seccomp profile or podman report refusal is recorded as `<json-error>`;
- concurrent cargo metadata calls are ordered by their `--manifest-path` argument;
- the disposable derived base build context path is recorded as `<base-context>`.

Two complete capture runs into separate output folders produced byte-identical `cases.json` files.
The TypeScript capture driver and fake programs stayed in scratch and are not committed.

## Terms covered by TypeScript behavior

- `native-rented-gate-program.unit.test.ts`:
  the exported scratch root under the machine root,
  no quoted `node_modules` path in the source,
  distinct run folders under one base,
  and a refused file base.
- `native-verification-process.unit.test.ts`:
  status and captured output,
  `allowFailure`,
  the deadline sentence,
  and a failed start.
- `native-test-base.unit.test.ts`:
  CachyOS pull success and local-copy fallback,
  and the refusal when no local copy exists.
- `native-gate-clippy-toolchain.unit.test.ts`:
  the locked toolchain and sysroot,
  missing Clippy components and their remedy,
  a missing lock,
  and rustup failures.
- `native-gate-syscall-profile.unit.test.ts`:
  the derived profile text,
  the already-allowing profile,
  and the profile and report refusals.
- `native-rented-gate-pid-namespace-controls.unit.test.ts`:
  the assembled control step,
  its program words and working folder,
  its passing and failing lines and count.
  Pure outcome parsing terms stay in the existing `remote_prepare_pid_terms_tests` corpus.

## Named comparisons

- The TypeScript modules above run at the captured revision against inert Node stand-ins on `PATH`.
- Captured result records,
  error names and messages,
  external program argument arrays,
  standard streams and printed lines compare exactly,
  with the stated wildcards for timing,
  parser detail,
  concurrent metadata order and disposable contexts.
- The Rust port compares its `SystemProgramOperations` methods with the same cases,
  using recorded runners or native inert stand-in programs.

## Limitations

- No real Podman,
  container,
  image pull,
  image build,
  network request,
  systemd unit,
  namespace change,
  cargo compile or rustup query is made.
- The capture does not run the TypeScript top-level `main` of `native-rented-gate-program.ts`,
  whose scratch root is the absolute machine path.
  Its component lifecycle is already replayed by `fixtures/remote-verdict` with injected operations.
- The host seccomp profile profiles are fixture bytes,
  not the host's live file.
- Timing is not compared beyond the fixed bound value and its deterministic sentence.

## The controls' own fixture folder

On 2026-12-24 the expected program words of the PID-namespace control cases were edited as text,
not recaptured:
each `CLI_GIT_TEST_ROOT` names the folder `pid-namespace-controls` below the rented btrfs root,
because the controls came to run while the suite's container,
which mounts that root,
is running.

On 2027-01-02 the expected program words of the PID-namespace control cases were edited over the parsed JSON,
not recaptured:
`CLI_GIT_OPENSSH_DIRECTORY` is gone.
