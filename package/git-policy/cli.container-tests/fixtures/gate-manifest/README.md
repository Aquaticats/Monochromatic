# Gate manifest, evidence and path reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript helpers.
The Rust equivalent and its nextest tests replay every case in this corpus;
open:
removing the TypeScript modules and final bindings in the coordinating session.

## What this corpus is

These files freeze the behavior of the gate manifest writer,
manifest writer ordering,
run manifest,
evidence directory readers,
fixture root constants,
image tag helpers and gate path helpers.
They were captured at commit `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`;
every captured TypeScript file is byte-identical to commit
`4f99689a7756fec443314b6917628f6f9f565143`,
so the capture matches the sources of the earlier gate proof fixtures.
No expected value holds a clock reading,
scratch path,
process id or random identifier.

Each fixture records its `captureRevision`,
its `sources` and the inputs and expected outputs of its cases.

## Boundary

Frozen here:

- `package/git-policy/cli/bin/native-gate-manifest.ts`:
  the manifest record shape,
  omission of `evidenceDirectory`,
  two-space JSON with trailing newline,
  and the partial-file write followed by rename.
- `package/git-policy/cli/bin/native-gate-manifest-writer.ts`:
  serial ordering of concurrent writes,
  per-write manifest rebuilding,
  and a failed write not poisoning a later call.
- `package/git-policy/cli/bin/native-gate-run-manifest.ts`,
  `package/git-policy/cli/bin/native-gate-run-containers.ts` and
  `package/git-policy/cli/bin/native-gate-container-identity.ts`:
  run id,
  container names and labels,
  ID files,
  container records before and after recorded IDs,
  manifest writes on demand and when an ID is recorded,
  and refused writes keeping the recorded ID.
- `package/git-policy/cli/bin/native-gate-evidence-directory.ts`:
  evidence directory line extraction,
  appended log reads with offsets,
  clamping on a truncated log,
  missing paths,
  lossy UTF-8 decoding and container ID reading.
- `package/git-policy/cli/bin/native-gate-fixture-root.ts`:
  fixture root constants and mount arguments.
- `package/git-policy/cli/bin/native-gate-image-tag.ts`:
  image repository,
  tag environment variable,
  default tag,
  tag lookup including an empty value,
  and launcher image arguments parsed by the shared launcher option parser.
- `package/git-policy/cli/bin/native-gate-paths.ts` and
  `package/git-policy/cli/bin/native-gate-error.ts`:
  path constants,
  lexical path resolution,
  path kind checks including symlinks and refusals,
  checkout search,
  repository,
  log directory and worktree name selection,
  and log file paths.

Outside this corpus:

- anything that builds an image,
  starts a container,
  starts a unit,
  runs Git or moves a worktree
- the gate runner command and its evidence log polling loop
- permissions failures that depend on the account running the probe
- relative paths resolved against the process working directory,
  beyond the shared lexical resolution already covered by
  `fixtures/release-smoke-paths`
- the TypeScript tests that spawn guests or read the live package tree

## How a case is read

Every fixture is a JSON object with `about`,
`captureRevision`,
`sources`,
`normalizedFields` and `cases`.
Case names start with `accepted-` for a returned value or written file,
and `rejected-` for a refusal,
a missing value sentinel,
a nonexistent checkout or a clamped empty read.

A setup entry is one of:

- `mkdir`:
  create a directory below the disposable case directory.
- `writeFile`:
  write text or a byte list to a file.
- `appendFile`:
  append text or a byte list to a file.
- `truncateFile`:
  replace a file with shorter text or a byte list.
- `symlink`:
  create a symbolic link with the given target.

Expected values use `<root>` for the disposable case directory.
A missing evidence directory and a missing container ID are recorded as their
sentinel kinds rather than as text.
A write or read refusal records the Node error name and code.
A `NativeGateError` keeps its sentence up to the colon and replaces the
operating-system error text after the colon with `<runtime-error>`.

## Parsed versus accepted as evidence

- `manifest-writes.json`,
  `run-manifest.json`,
  `manifest-writer.json` and `run-containers.json`:
  manifest files are parsed as a JSON object by the existing gate proof reader
  and accepted as proof only together with a matching `passed.json`.
  The writer tests only freeze the written bytes and states;
  they do not accept a manifest as proof by themselves.
- `evidence-directory.json`:
  the evidence directory,
  appended log text and container ID are observed values of one live run.
  They are never accepted as campaign proof.
- `constants.json`,
  `fixture-root.json`,
  `image-tag.json` and `paths.json`:
  constants and computed path values,
  not evidence records.

The earlier fixtures in `fixtures/gate-verdicts/proof/manifest-record.json`
and `fixtures/gate-verdicts/proof/run-manifest-record.json`
remain the shared gate proof inputs.
The Rust tests read those fixtures beside this corpus and feed this writer's
manifest output through the existing gate proof reader.

## Fixtures

- `constants.json`:
  exported constants of all seven groups.
- `fixture-root.json`:
  `fixtureRootArguments`.
- `image-tag.json`:
  `gateImageTagOf`,
  `launcherImageArguments` and the parsed launcher repository and tag.
- `manifest-writes.json`:
  accepted manifest texts including escaped text,
  overwriting an old manifest and stale partial,
  and refused writes for a missing directory,
  a file as the evidence directory,
  a directory as the partial path,
  and an empty or nonempty directory as the manifest target.
- `manifest-writer.json`:
  serial event order,
  a failed write followed by a successful call,
  a concurrent failure leaving the later call running,
  and rebuilding the manifest for each write.
- `run-containers.json`:
  container identities,
  CID files and records before and after IDs are recorded,
  including a trailing slash and an empty evidence directory.
- `run-manifest.json`:
  manifests before and after container IDs,
  written text at each step,
  concurrent recordings,
  and refused writes preserving the recorded ID.
- `evidence-directory.json`:
  evidence line extraction,
  appended log reads,
  truncation clamping,
  missing logs,
  directory and file errors,
  lossy invalid UTF-8,
  split multibyte reads,
  container ID trimming and refusals.
- `paths.json`:
  path kind checks,
  missing path classification,
  checkout search,
  repository and log directory selection,
  worktree name selection,
  worktree and log path computation,
  and default log directory joins.

## Normalization

Each fixture was captured twice in separate disposable directories,
and the two trees were byte-identical with `diff -r`.

Only these normalizations were applied:

- The disposable case root in inputs and expected strings is written as
  `<root>`.
- Expected directory trees list paths relative to the case directory.
- A file with non-UTF-8 bytes is recorded as a number list.
- Refused file operations record only the Node error name and code;
  Node's runtime error wording is not recorded.
- `NativeGateError` messages from `pathKindOf` replace the operating-system
  error after the colon with `<runtime-error>`.
- The fixed nonexistent path `/no-such-checkout-gate-fixture/repo/package`
  is a fixture label for the no-checkout case and is not a host path.

No timing,
temporary path or machine-dependent metadata appears in any expected value.

## Limitations and gaps

- The generator is not committed because the task forbids committing
  TypeScript generators.
  The durable oracle is this corpus and the capture steps in `REPRODUCE.md`.
- Permission failures are not captured because success depends on the account
  running the probe.
  Refusals cover missing paths,
  files used as directories,
  directory targets,
  directory reads and symbolic-link loops.
- The manifest partial file is fixed at `manifest.json.partial`,
  as the TypeScript writer names it;
  interrupted publish is frozen through the directory-target refusal that
  leaves the complete partial file behind.
- The injected writer error text is fixed synthetic text from a stand-in
  write step,
  not a program's output.
- `isMissingPathError` non-object JavaScript cases have no typed Rust
  analogue;
  the captured cases cover the error codes only.
- `readContainerId` roles are the two declared roles `suite` and `clippy`;
  arbitrary role strings are outside the typed Rust boundary.
- Path inputs resolved against the process working directory are not captured;
  absolute and lexical normalization cases are frozen.
