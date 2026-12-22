# @monochromatic-dev/terminal-recording-recorder

Records committed TypeScript scenarios into asciinema `.cast` files inside a
throwaway Podman container,
scans each cast for private data and compares
replays with declared masks.

Status:
unapproved and non-final;
written by the Pi writer run `build-recorder-for-readme-recordings` on
2026-12-22,
checked only by that run's lint,
type check and tests;
no independent review and no owner approval yet.
Open:
the accepted design's pilot READMEs,
the SVG converter and the player page are other work.

## Build the recording image

The recorder runs inside an image built from this package's `Containerfile`:

```sh
# package/terminal-recording/recorder/README.md
pants --no-pantsd export-codegen //package/terminal-recording/recorder:image.build
```

The image starts from the CachyOS image
[`doc/decision/container-base-distro.md`](../../../doc/decision/container-base-distro.md)
names,
with the host CPU level passed through `CACHYOS_IMAGE`.
It carries the exact approved versions:

- Node.js 26.15.1 from the official release tarball,
  URL and SHA-256 read from `chromapm.lock.json` at image build time.
- asciinema 3.2.1 from the GitHub release asset,
  URL and SHA-256 read from `chromapm.lock.json`
  (`doc/audit/tech-asciinema-vet-2026-12-21.md`,
  "Result and conditions").
- `node-pty` 1.1.0 compiled from the published npm tarball on Linux x64,
  with the tarball integrity read from `pnpm-lock.yaml`
  (`doc/audit/tech-node-pty-vet-2026-12-21.md`,
  "Result and conditions").

The GPL asciinema binary exists only in this local image and is never
committed to the repository.

### Install behaviour on macOS and Windows

`node-pty` is a `dependencies` entry marked optional in `dependenciesMeta`,
and the repository's `.pnpmfile.mjs` `readPackage` hook restricts its
manifest to `os: [linux]` and `cpu: [x64]`,
matching the `node-pty` vet conditions.
macOS and Windows `pnpm install` runs skip the optional dependency,
so they never consume the unapproved prebuilt binaries.
The recorder itself also refuses any platform other than Linux x64.

## Write a scenario

A scenario is a committed `.ts` file whose default export holds `name`,
`title`,
optional `columns` and `rows` (default 100 by 30),
and `steps`.
The last step must be `waitForExit`,
so writing stops before the program exits and the exit event is awaited
(the `node-pty` vet condition for upstream issue #987).

```ts
// package/demo/asset/readme/demo.scenario.ts
import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

const scenario: Scenario = {
  name: 'demo',
  title: 'Demo recording',
  columns: 100,
  rows: 30,
  steps: [
    {
      kind: 'waitFor',
      text: 'recorder@recording:~$ ',
      label: 'invented shell prompt',
    },
    {
      kind: 'type',
      text: 'demo --help',
    },
    {
      kind: 'waitFor',
      text: 'Demo help text',
    },
    {
      kind: 'type',
      text: 'exit',
    },
    {
      kind: 'waitForExit',
      code: 0,
    },
  ],
};

export default scenario;
```

Steps:

- `waitFor`:
  waits until the terminal emitted `text` from the current
  search point;
  `timeoutMs` defaults to 30000 and a failure names the step.
- `type`:
  writes `text` and,
  unless `enter` is false,
  presses Enter.
- `key`:
  presses a named key (`Enter`,
  `Tab`,
  `Backspace`,
  `Escape`,
  `Up`,
  `Down`,
  `Left`,
  `Right`,
  `Control-C`,
  `Control-D`),
  optionally `repeat` times.
- `waitForExit`:
  waits for the recorded program's exit event and checks
  `code` (default 0).

Typing never uses a fixed delay:
each wait resolves when the expected output arrives,
fails at once when the program exits before it,
or fails at its deadline naming the scenario step.

## Record a scenario

Build the CLI package first,
then call the recorder with its built entry and the name the scenario types:

```sh
# package/terminal-recording/recorder/README.md
pants --no-pantsd export-codegen //package/terminal-recording/recorder:build
node package/terminal-recording/recorder/dist/final/node/cli.mjs record \
  package/terminal-recording/recorder/tests/fixtures/sample.scenario.ts \
  --cli package/terminal-recording/recorder/dist/final/node/cli.mjs \
  --name terminal-recorder \
  --out /path/to/package/asset/readme/sample.cast
```

The output path must end in `asset/readme/<name>.cast`;
any other path is refused.
The host command stages the scenario,
the built recorder bundle and the built
CLI in a temporary folder under the recording cache,
starts the image with `--network=none`,
a read-only root,
a read-only input mount and a writable output mount,
and runs the recorder's own Node process inside the container.

Inside the container:

- the user is `recorder`,
  the host name is `recording`,
  the home folder is `/home/recorder`,
  and the prompt is `recorder@recording:~$ `.
- the shell is `/bin/bash --noprofile --rcfile /recording/input/recording-bashrc -i`.
- `node-pty` types the scenario into asciinema,
  which records the shell without `--headless`.
- asciinema captures only `RECORDING_IMAGE`,
  `SHELL`,
  `TERM` and `USER`.
- no folder or variable of the host is mounted or passed into the recording.

The cast header's `env.RECORDING_IMAGE` records the image name and its
digest-qualified id,
for example `localhost/monochromatic/terminal-recording:latest@sha256:...`.

Before writing the final `.cast`,
the recorder scans it for private data.
A finding fails the recording and leaves the destination untouched.

## Scan a cast

```sh
# package/terminal-recording/recorder/README.md
node package/terminal-recording/recorder/dist/final/node/cli.mjs scan \
  package/demo/asset/readme/demo.cast
```

The scan refuses:

- named host values:
  the host home folder,
  host name,
  `/etc/machine-id`,
  the boot id and the host working folder;
- any home-folder path under `/home/` or `/Users/` other than `/home/recorder`;
- credential-shaped strings:
  private key blocks,
  GitHub tokens,
  `sk-` secret keys,
  AWS access keys and Slack tokens.

Findings name the cast,
line number and kind,
and never repeat the matched private value.

## Compare two casts

```sh
# package/terminal-recording/recorder/README.md
node package/terminal-recording/recorder/dist/final/node/cli.mjs compare \
  package/demo/asset/readme/a.cast \
  package/demo/asset/readme/b.cast
```

A match prints `match:` and exits 0;
a difference prints `changed:` with the first differing header or session
line and exits 1.
The comparison reads the whole session's output text and the header fields,
normalizes the wall-clock header `timestamp` to a fixed marker,
and applies these declared masks to both sides:

- `clock`:
  ISO 8601 date-times and times of day with seconds.
- `duration`:
  numbers followed by a time unit from nanoseconds to hours.
- `version`:
  three-part dotted versions with an optional `v` prefix and
  suffix.
- `process`:
  `pid`,
  `PID` or `process` followed by a number.

A declared change outside those masks is reported.
The unit tests cover each mask,
the header timestamp,
a changed title and a changed exit status.

## Recording environment seam

`createPodmanRecordingEnvironment()` implements the `RecordingEnvironment`
interface:

- `recordScenario` receives the validated scenario,
  the built CLI and command name,
  the cast file name,
  a staging folder,
  the recorder bundle path,
  and optional image and container bounds.
- it returns the staged cast path and the digest-qualified image reference.

Later work for stand-in services,
sample hardware and virtual machines implements the same interface;
none of those is built here.

## Checks

```sh
# package/terminal-recording/recorder/README.md
pants --no-pantsd export-codegen //package/terminal-recording/recorder:buildAndLint.types
pants --no-pantsd export-codegen //package/terminal-recording/recorder:lint
pants --no-pantsd export-codegen //package/terminal-recording/recorder:test.unit
pants --no-pantsd export-codegen //package/terminal-recording/recorder:test.container
```

The unit tests cover scenario validation,
the pseudo-terminal driver with a prompt that never appears and an early exit,
the private-data scan with planted values,
the cast path rule,
the environment argument boundary,
the comparison masks and the header timestamp.
`test.container` records the committed sample fixture twice in the container,
matches the replays,
reports a planted change,
and checks the missing-prompt,
early-exit and private-data failure paths with the real `node-pty` and
asciinema.

## Conditions and limits

- Linux x64 only:
  the host command and the in-container spawner refuse other platforms,
  as the `node-pty` vet excludes them.
- The asciinema vet's headless condition:
  typed scenarios never pass `--headless`;
  `node-pty` supplies the controlling pseudo-terminal.
- The cast header keeps asciinema's wall-clock `timestamp`;
  comparison masks it and reviewers see it before commit.
- The image build and recordings need Podman and network during image build
  only;
  the container itself runs with `--network=none`.
- The sample recording's cast events totalled about 0.11 seconds in the
  final run;
  the 30 second step deadline leaves room for a slow CI host.
