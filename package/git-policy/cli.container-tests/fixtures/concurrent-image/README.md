# Concurrent image host runner reference cases

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit.
Open:
the Rust port,
its test binding and the owner's review.

## Boundary and revision

`cases.json` freezes the host runner behavior of `package/git-policy/cli/bin/e2e-native-container.ts` at source commit
`9d78fe0a37abd263bfef4b5f7e7d4f8239f4a0fb`.

The captured source files are listed in `cases.json` under `sourceFiles`,
each with its byte count and SHA-256 digest.
They are the runner plus its direct TypeScript dependencies:
`native-container-scratch.ts`,
`container-limits.ts`,
`native-e2e-snapshot.ts`,
`native-wrapper-snapshot.ts`,
`native-verification-process.ts`,
`command-deadline.ts`,
`process-group-stop.ts`,
`native-scanner-snapshot.ts`,
`native-test-base.ts`,
`native-test-base-the-base-image.ts`,
the two Containerfiles,
and the imported workspace TypeScript files for container limits and the locked toolchain.

## Cases covered

The corpus holds 26 cases across five groups:

- `base`:
  the `base` action finding an existing derived base,
  building a missing derived base,
  CLI and `usage_memory` and `usage_cpus` limits with the last repeat winning,
  and continuing with a warning when a pull fails but a local copy exists.
- `image`:
  building both derived bases and the native image,
  reusing existing derived bases,
  carrying `GIT_POLICY_NATIVE_IMAGE_TAG` and container limits into the Containerfile,
  build bounds and image tag.
- `run`:
  the default consumer command with native wrapper environment and read-only volumes,
  forwarding `usage_seed`,
  `usage_scenario`,
  `usage_git`,
  image tag and limits,
  and ignoring empty limit environment values.
- `refusal`:
  pull failure without a local copy,
  empty resolver output,
  failed derived base build,
  finished build with no image,
  cargo vendor failure,
  cargo vendor output without the expected `/work/vendor` mapping,
  native image build failure,
  extra arguments,
  unknown subcommand,
  missing subcommand,
  `--pids-limit`,
  malformed or missing `--memory`,
  malformed `--cpus`,
  and an unknown option left as extra arguments.

`inputs/` holds the five files read by the runner whose bytes affect build tags,
build arguments or the Containerfile text:
the two Containerfiles,
`chromapm.lock.json`,
`browserslist-data.lock.json`,
and `native-test-base/browserslist-data-download.py`.
`workspace/` holds the synthetic snapshot crate files under `.fixture` names;
the replay test strips that suffix when materializing them into a disposable mirror
so their bytes stay unchanged.

Each case records its input arguments and environment,
the inert stand-in responses,
the process exit status,
normalized stdout and stderr,
the parsed error name and message when the action throws,
the exact argument arrays,
working directory,
`TMPDIR`,
disk-weight switch value and build context files of every recorded command,
and the scratch folder entries left after exit.

## Normalizations

- A disposable case root path is recorded as `<root>`.
- A generated derived base build context path is recorded as `<base-context>`.
- A generated end-to-end build context path is recorded as `<native-context>`.
- Elapsed seconds in a `built` or `found` line are recorded as `<seconds>`.
- Stack frame lines starting with an indented `at` are omitted from `stderr`.
- JSON object keys are sorted recursively.
- `CONTAINER_LIMIT_DISK_WEIGHT=off` is fixed so shared limit arguments are deterministic.

## Limitations and gaps

- No real Podman,
  container,
  image pull,
  real image build or real Cargo vendor ran.
- The `node`,
  `podman` and `cargo` programs are inert stand-ins that record their arguments,
  working directory,
  selected environment and build context contents.
- The stand-in `cargo vendor` does not create a `vendor` directory;
  the script itself writes `cargo-config/config.toml`,
  which the build context record captures.
- The snapshot source tree is a small synthetic repository-shaped mirror with minimal crate files.
  The two Containerfiles keep their captured bytes;
  the synthetic crate placeholders live under `workspace/`.
- Disk-weight arguments are not present in recorded `podman run` cases because the switch is off.
  The shared mutation engine tests cover the disk-weight argument builder and its switch.
- `stderr` keeps code excerpt lines and the error sentence,
  while stack frames are omitted.
  Only the error name and message are semantic oracle fields for a rejection.
- The capture helper is not committed.
  The corpus and this document are the durable oracle.

## Reproduction

See `REPRODUCE.md` for the capture conditions and the Rust replay command.
