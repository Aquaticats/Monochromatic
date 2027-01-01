# Fuzz plan input reference fixtures

Status:
unapproved and non-final reference capture for issue 6360.
The owner has not accepted the Rust port or these fixtures.
What was done,
checked and what stays open is stated in this file.

## Boundary

These fixtures are the durable oracle for the pure fuzz campaign planning inputs of `package/git-policy/cli.fuzz/bin`.
They cover:

- `fuzz-options.ts`:
  the registered target list and the accepted and rejected arguments of `parseOptions`.
- `fuzz-images.ts`:
  image tag selection from `GIT_POLICY_NATIVE_IMAGE_TAG`,
  maximum input bytes,
  build memory,
  and the container argument lists with and without disk-weight arguments.
- `fuzz-inputs.ts`:
  PATH executable discovery and the inputs `copyInputs` copies into a build context.
- `source-file-of-module.ts`:
  module file discovery under a crate's `src` folder and its refusals.

The corpus does not freeze a container start,
a fuzz run,
an image pull or build,
the compiler mount,
or a mutation campaign.
It also does not freeze the Rust API,
crate layout,
task bindings or production rollout.

## Captured revision

Captured from commit `f87292823fbc2cbcbb2b0bcd235f6ab8b445d324`.
The source files read by the capture and their SHA-256 digests are recorded in `source.json`:

- `package/git-policy/cli.fuzz/bin/fuzz-options.ts`
- `package/git-policy/cli.fuzz/bin/fuzz-images.ts`
- `package/git-policy/cli.fuzz/bin/fuzz-inputs.ts`
- `package/git-policy/cli.fuzz/bin/source-file-of-module.ts`
- `package/git-policy/cli/bin/container-limits.ts`
- `package/git-policy/cli/bin/native-verification-process.ts`
- `package/git-policy/cli/bin/command-deadline.ts`
- `package/git-policy/cli/bin/process-group-stop.ts`
- `package/git-policy/cli/bin/native-wrapper-snapshot.ts`
- `package/mutation-test/cli-cargo-mutants/src/container-limits.ts`

The capture ran with Node v26.15.1 and Git 2.56.1.
The capture probe is not committed.

## Determinism and normalization

Every fixture file was written twice into separate disposable run folders and compared with `diff -r`.
Both runs were byte-identical.
No timing,
duration,
host name,
user,
process id or random identifier appears in a fixture.

The only transformations applied to captured values are:

- `executable.json`:
  the disposable case root in `path`,
  `cwd`,
  `name` and an accepted absolute result is replaced by `<root>`.
- `source-file-of-module.json`:
  the disposable tree root in a read-failure message is replaced by `<root>`,
  and the Node error text after the final colon by `<scandir-error>`.
- `copy-inputs.json`:
  the disposable fixture root in a written copy-failure message is replaced by `<root>`,
  and an absolute symlink target inside the copied manifest is replaced by `<root>`.
- `wrapper-snapshot.json`:
  the repository package root in `from` is replaced by `<packageRoot>`,
  and the disposable context root in `to` by `<root>`.

All other case fields and expected values are exact captured TypeScript output,
except the build bound,
Cargo job count,
build CPU count,
codegen units and Clippy dependency check named below.
`images.json` records `13g` for `buildMemory` and `4` CPUs for the build container limits
instead of the captured `8g` and `2`,
and the build Containerfiles in `fuzz-command.json` record `CARGO_BUILD_JOBS=4` instead of `2`,
the `cargo fuzz build` invocation records `--codegen-units 16`,
and the Clippy invocation records `--no-deps`.
They follow `BUILD_MEMORY`,
`BUILD_JOBS`,
`BUILD_CPUS` and `BUILD_CODEGEN_UNITS` in `fuzz_options_images.rs`,
because the captured bounds let two large compilers exceed GitHub's 16 GiB runner,
and the captured one-job build used one of its four processors and checked every dependency with Clippy.
`images.json` records both the disk-weight-off argument lists and the argument lists with the disk-weight arguments this host observed:
`--blkio-weight=10` and `--cgroup-conf=io.weight=10`.
The observed weights are a host condition and not a portable guarantee:
a host without `io.weight` or with `CONTAINER_LIMIT_DISK_WEIGHT=off` omits them in the TypeScript implementation.

## Fixture files

- `source.json`:
  captured source paths,
  byte sizes and SHA-256 digests.
- `options.json`:
  the registered targets and 50 `parseOptions` cases,
  including accepted boundaries,
  JavaScript number spellings,
  repeated options,
  unknown targets,
  positional arguments and invalid options.
- `images.json`:
  image names for an unset tag,
  an empty tag,
  `development`,
  a custom tag and a tag containing a colon and a slash;
  the `maxInputBytes`,
  `buildMemory`,
  default build limits,
  limits and build limits without disk weight,
  and limits with observed disk weight.
- `executable.json`:
  PATH executable discovery with non-executable and directory candidates,
  symlinks,
  broken symlinks,
  relative and empty PATH entries,
  a name containing a subdirectory,
  an absolute name and the not-found refusal.
- `source-file-of-module.json`:
  top-level and nested modules,
  duplicate and absent names,
  a missing source folder,
  ignored non-Rust files,
  symlinks and module spellings ending in `.rs`.
- `wrapper-snapshot.json`:
  the wrapper crate list and each snapshot entry from `native-wrapper-snapshot.ts` at the captured revision.
- `copy-inputs.json`:
  the fuzz package input set and four `copyInputs` cases on disposable fixture trees.
  The accepted case records the copied manifest including file contents,
  modes and the verbatim relative symlink.
  The rejected cases record the wrapper-entry copy refusal and the missing fuzz input error.

## Limitations and gaps

- The captured `fuzz-inputs.ts` copies the real wrapper snapshot entries from `native-wrapper-snapshot.ts`.
  The copy cases use the captured entry list with fixture files under a temporary package tree.
  They never copy the real wrapper checkout or run a container.
- The TypeScript module-level cache in `source-file-of-module.ts` is not represented by a fixture:
  every captured case uses a fresh tree and root.
- The read-failure message normalization hides the Node system error text.
  The prefix naming the crate and root stays exact.
- `copyInputs` rejected input cases record a plain Node `Error` for a missing fuzz input.
  Wrapper-entry copy failures record a `NativeVerificationError`.
  Both are frozen as actual TypeScript behavior.
- The disk-weight arguments come from the host's cgroup support during the capture.
  A different host may produce an empty disk-weight list for the same TypeScript module.

## Reproduction steps

1. Make a disposable scratch folder under `$HOME/temp/agent` and set `HOME`,
   `XDG_RUNTIME_DIR` and `TMPDIR` inside it;
   unset `DBUS_SESSION_BUS_ADDRESS`.
2. From the repository root at the captured source revision,
   import the four TypeScript modules with Node and evaluate each fixed input listed in the JSON files.
3. For `fuzz-images.ts`,
   import fresh module instances with `GIT_POLICY_NATIVE_IMAGE_TAG` unset and set to each `environmentValue`,
   with `CONTAINER_LIMIT_DISK_WEIGHT=off` for the deterministic lists,
   then once without that switch for the observed disk-weight lists.
4. For `executable`,
   `sourceFileOfModule` and `copyInputs`,
   materialize the fixture tree under the disposable root,
   run each case through the TypeScript function and apply only the normalizations listed in this file.
5. Write each JSON file into a fresh output directory,
   repeat the whole capture into a second output directory and run `diff -r` over the two directories.
   The fixture generator itself stays in scratch and is not committed.
