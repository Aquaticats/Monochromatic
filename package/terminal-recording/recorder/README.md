# @monochromatic-dev/terminal-recording-recorder

Records committed TypeScript scenarios into asciinema `.cast` files inside a throwaway Podman container,
scans each cast for private data and compares replays with declared masks.

Status:
unapproved and non-final;
written by the Pi writer runs `build-recorder-for-readme-recordings` and `build-weekly-recording-check` on 2026-12-22,
with no independent review and no owner approval yet.
Their lint,
type check and unit tests passed,
and the weekly-check run also replayed `package/watch-restart/cli` for real on this machine.
The container integration test passed only in the recorder run.
A follow-up Pi run on 2026-12-22 tightened issue ownership and removed `GITHUB_TOKEN` from child processes,
and its lint,
type check and unit tests passed.
A further Pi run on 2026-12-22 added concurrent replay,
`--concurrency`,
interruption cleanup and their tests;
its checks are recorded in the final report of that run.
A Pi run on 2026-12-27 added a `systemd` service manager and pre-recording commands
for the `secret-store/cli` recording;
its lint,
type check and unit tests passed,
and the recording replayed in its container.
Open:
the accepted design's pilot READMEs,
the SVG converter and the player page are other work,
and the weekly workflow has not run on GitHub yet.

## Build the recording image

The recorder runs inside an image built from this package's `Containerfile`:

```sh
# package/terminal-recording/recorder/README.md
pants --no-pantsd export-codegen //package/terminal-recording/recorder:image.build
```

The image starts from the CachyOS image
[`doc/decision/container-base-distro.md`](../../../doc/decision/container-base-distro.md) names,
with the host CPU level passed through `CACHYOS_IMAGE`.
Its tag is the SHA-256 digest of this checkout's `Containerfile` text and build arguments,
so each checkout builds and uses its own image and another checkout cannot replace it.
The recorder computes the same reference from its checkout's inputs;
when that image is missing,
its error names the `image.build` command that builds it.
It carries the exact approved versions:

- Node.js 26.15.1 from the official release tarball,
  URL and SHA-256 read from `chromapm.lock.json` at image build time.
- asciinema 3.2.1 from the GitHub release asset,
  URL and SHA-256 read from `chromapm.lock.json`
  (`doc/audit/tech-asciinema-vet-2026-12-21.md`,
  "Result and conditions").
- PowerShell 7.7.1 from the GitHub release archive,
  URL and SHA-256 read from `chromapm.lock.json`,
  installed under `/opt/powershell` with `pwsh` linked into `/usr/local/bin`.
- `node-pty` 1.1.0 compiled from the published npm tarball on Linux x64,
  with the tarball integrity read from `pnpm-lock.yaml`
  (`doc/audit/tech-node-pty-vet-2026-12-21.md`,
  "Result and conditions").
- The nightly Rust toolchain `tools.rust.version` in `chromapm.lock.json`,
  installed through the CachyOS `rustup` package with its minimal profile,
  and with its real `cargo`,
  `rustc` and `rustdoc` binaries linked into `/usr/local/bin` so no rustup proxy or `RUSTUP_HOME` is needed while
  recording.

It also installs `wireguard-tools`,
`sops`,
`age`,
`ripgrep`,
`mesa`,
`libglvnd`,
`libdrm`,
`wayland`,
`libxkbcommon`,
`wayland-protocols` and `openbsd-netcat` from the CachyOS repositories,
for recordings whose program needs `wg`,
decrypts a sops/age store,
creates its own age identity,
searches files with `rg`,
renders a headless Wayland session with Mesa's software rasterizer,
compiles a small Wayland client against xdg-shell,
or reaches a control socket with `nc`.

The GPL asciinema binary exists only in this local image and is never committed to the repository.

### Programs and the workstation's AppArmor profiles

The image installs `wireguard-tools` from the CachyOS repositories and copies `/usr/bin/wg`,
`/usr/bin/ip` and `/usr/bin/nft` to `/usr/local/bin`.
Those copies are there because AppArmor on a workstation matches those programs by path and reaches into containers:
its `ip` profile refused to open a batch file under `/home/recorder` with
`Cannot open file ... for reading: Permission denied`,
and its `wg` profile allows only `/etc/wireguard`,
so `wg addconf` could not read the temporary config under the home folder.
Its `nft` profile lets root read a ruleset in the home folder only while others may read it too,
and fish makes `~/.cache` private.
A copy under `/usr/local/bin` matches no profile,
and works on a workstation and on a GitHub runner alike.

The image also lets only `recorder` run the staged `wg-quicker` through sudo without a password,
which is the narrowest rule that lets `wg-quicker` relaunch its root-only lifecycle in the throwaway container.
`pam_systemd` is removed from `/etc/pam.d/sudo` there because with a terminal
it writes an OSC 3008 sequence carrying the kernel boot id,
which a container shares with its host.

### Install behaviour on macOS and Windows

`node-pty` is a `dependencies` entry marked optional in `dependenciesMeta`,
and the repository's `.pnpmfile.mjs` `readPackage` hook restricts its manifest to `os: [linux]` and `cpu: [x64]`,
matching the `node-pty` vet conditions.
macOS and Windows `pnpm install` runs skip the optional dependency,
so they never consume the unapproved prebuilt binaries.
The recorder itself also refuses any platform other than Linux x64.

## Write a scenario

A scenario is a committed `.ts` file whose default export holds `name`,
`title`,
optional `shell` for a scenario about one shell only
(`bash`,
`fish`,
`zsh` or `pwsh`),
optional `columns` and `rows` (default 100 by 30),
optional pacing settings,
sample files,
optional container requirements,
optional `unorderedLines`,
optional `knownDefectLines`,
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
      kind: 'waitForPrompt',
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
  waits until the terminal emitted `text` from the current search point,
  then pauses for reading;
  `timeoutMs` defaults to 30000 and a failure names the step.
  Colors in the output do not matter.
- `waitForPrompt`:
  waits for the shell's next prompt in the same way.
- `type`:
  sends `text` one character at a time,
  pauses before Enter,
  and,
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
- `writeFile`:
  changes a sample file from outside the recorded terminal while a program runs and prints a caption line;
  `path` must stay inside the invented home folder,
  `content` holds the new text,
  and optional `caption` defaults to `write <path>`.
- `waitForExit`:
  waits for the recorded program's exit event and checks `code` (default 0).

`waitFor` never uses a fixed delay to know when output is ready:
each wait resolves when the expected output arrives,
fails at once when the program exits before it,
or fails at its deadline naming the scenario step.

A viewing pace runs on top of those waits to make a recording readable:

- `type` sends one character at a time with a default interval of `DEFAULT_TYPE_CHARACTER_INTERVAL_MS` (40 ms),
  which is about 25 characters a second,
  so a viewer can follow a command as it is typed.
- Before Enter it pauses `DEFAULT_TYPE_ENTER_PAUSE_MS` (240 ms),
  about six character intervals,
  so the finished command is readable before the shell runs it.
- `waitFor` pauses `DEFAULT_READING_PAUSE_MS` (1000 ms) after expected output appears,
  so a short answer can be read before the next step.
- A longer `DEFAULT_END_PAUSE_MS` (2000 ms) runs before the last input step
  or the exit wait,
  so the final screen lingers before the recording ends.

A scenario sets `characterIntervalMs`,
`enterPauseMs`,
`readingPauseMs` and `endPauseMs` as defaults for its steps.
A `type` step can override `characterIntervalMs` and `enterPauseMs`,
a `waitFor` step can override `readingPauseMs`,
and a `waitForExit` step can override `endPauseMs`.
All are non-negative integers in milliseconds,
and unit tests inject the clock instead of waiting.

### Lines that may come in any order

A scenario may declare `unorderedLines`:
the exact session line texts that may appear in any order in a replay,
spelled after the comparison masks are applied.
This is right only when separate writers print independent whole lines to the same terminal
and their relative order has no meaning to the viewer,
such as a parent process and its privileged child each reporting a logger fallback while a start notice prints.
It is not right for lines from one sequential writer,
for partial lines sharing one line,
for lines whose order matters to the reader,
or for hiding a timing or synchronization defect that changes what is shown.

```ts
// package/demo/asset/readme/demo.scenario.ts
const scenario: Scenario = {
  name: 'demo',
  title: 'Concurrent writers',
  unorderedLines: [
    'first concurrent warning',
    "second warning opened '<log-file>'",
  ],
  steps: [{ kind: 'waitForExit' }],
};
```

The comparison checks that every declared line occurs the same number of times on both sides,
allowing those lines in any order within each gap between all other lines.
Undeclared lines keep their order,
so a missing,
new,
repeated a different number of times,
changed or otherwise moved line is still reported.
A declared line matches after the declared comparison masks are applied,
and terminal control sequences at the start of a line and a trailing carriage return are ignored,
because they can attach to whichever concurrent writer printed first.
An empty array declares no unordered lines,
and a malformed,
empty,
repeated or multi-line entry is refused when the scenario loads.

### Lines that belong to a known defect

A scenario may declare `knownDefectLines` for a session line that belongs to an open known defect
and whose presence varies between runs.
This is right only when the line comes from a defect with an open issue
and its absence in a replay loses no other information,
such as a non-root process failing to append a log file only when it writes after its privileged child.
It is not right for normal output,
for a line whose absence loses information the viewer needs,
or for hiding a defect that changes other lines.
The issue number is required,
and the declaration is removed once that issue is closed,
so the line returns to normal comparison.

```ts
// package/demo/asset/readme/demo.scenario.ts
const scenario: Scenario = {
  name: 'demo',
  title: 'Known defect',
  knownDefectLines: [
    {
      issue: 7184,
      text: "logger internal error: failed '<log-file>'",
      maxOccurrences: 1,
    },
  ],
  steps: [{ kind: 'waitForExit' }],
};
```

Each entry carries a positive integer `issue`,
a single-line `text` spelled after the comparison masks are applied,
and a positive integer `maxOccurrences`,
the most times the line may appear in the recording or its replay.
The comparison allows the line from zero up to `maxOccurrences` times on both sides,
and still reports any extra occurrence,
any changed line,
any missing or new undeclared line,
and any occurrence moved between separate gaps when the other lines do not explain it.
When the replay has fewer occurrences than the recorded cast,
the recording still matches and the replay output names the absent line and its issue.
A line declared in both `unorderedLines` and `knownDefectLines` is refused when the scenario loads,
as are a missing or malformed issue,
empty or multi-line text,
a non-positive count and repeated lines.

### Lines known defective in every scenario

The recorder keeps a list in `src/every-scenario-known-defect-lines.ts`
of session lines that belong to an open known defect for every scenario,
each carrying its issue number and its line text after the comparison masks.
The list holds the logger fallback notice of issue 7174:

```text
# package/terminal-recording/recorder/src/every-scenario-known-defect-lines.ts
logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"
```

An entry is removed from the list once its issue is closed,
so the line returns to normal comparison.

The comparison ignores the presence and position of a listed line:
it may appear before or after other output,
and it may be absent from a replay.
When the committed cast has no such line,
one occurrence in a replay still matches;
otherwise a replay may have at most as many occurrences as the committed cast.
The terminal's bracketed-paste sequence may sit at the start of the notice line
or at the start of the line after it when the notice moves,
so leading terminal control sequences do not decide a line difference.
An extra occurrence,
a changed program line beside a moved notice,
or any other changed,
missing,
new or reordered line is still reported.
When a replay has fewer occurrences than the committed cast,
the recording still matches and the replay output names the absent line and its issue.
A scenario declaration for the same line takes precedence over the list.

### Container rights, packages and kernel modules

A scenario that needs more than the default container asks for each right,
package or kernel module by name in an optional `container` field:

```ts
// package/demo/asset/readme/demo.scenario.ts
const scenario: Scenario = {
  name: 'demo',
  title: 'Demo with network rights',
  container: {
    capabilities: ['NET_ADMIN'],
    sysctls: ['net.ipv4.conf.all.src_valid_mark=1'],
    packages: ['wireguard-tools'],
    kernelModules: ['wireguard'],
    writableFolders: ['/usr/lib/modules'],
  },
  steps: [{ kind: 'waitForExit' }],
};
```

The recorder refuses a name it does not know.
The known capabilities are `NET_ADMIN`,
the known sysctls are `net.ipv4.conf.all.src_valid_mark=1`,
the known packages are `wireguard-tools`,
`sops`,
`age`,
`ripgrep`,
`mesa`,
`wayland`,
`libxkbcommon`,
`wayland-protocols`,
`openbsd-netcat` and `rust-nightly`,
and the known kernel module is `wireguard`.
Capabilities become `--cap-add` flags and sysctls become `--sysctl` arguments;
requested packages name what the image built from `Containerfile` carries;
kernel modules are checked in the container's own kernel.
Each `writableFolders` entry is an absolute path without `..` and outside the recorder's own folders;
it becomes an empty writable `--tmpfs` mount with mode 1777,
which the scenario's `.bashrc` can fill with sample files before the first prompt.
The container still runs with `--network=none`,
no `--privileged`,
and its default limits,
and a scenario that asks for nothing keeps its arguments unchanged.
Its root is read-only unless the scenario names a service manager.

### A service manager and commands before recording

A scenario whose program needs a running service manager names it in
`container.serviceManager` and lists commands to run before recording in `container.beforeRecording`:

```ts
// package/demo/asset/readme/demo.scenario.ts
const scenario: Scenario = {
  name: 'demo',
  title: 'Demo with a service manager',
  container: {
    serviceManager: 'systemd',
    beforeRecording: [
      {
        program: '/usr/bin/sudo',
        arguments: ['--non-interactive', '/recording/input/bin/demo', 'install'],
      },
      { program: '/usr/bin/touch', arguments: ['/home/recorder/note'], asRoot: true },
    ],
  },
  steps: [{ kind: 'waitForExit' }],
};
```

The known service manager is `systemd`.
It starts `/sbin/init` as the container's first process with `--systemd=always`,
a private cgroup namespace,
the `SYS_ADMIN` capability inside the rootless user namespace,
a writable root filesystem and `/run` as a writable `--tmpfs`.
Before `/sbin/init` starts,
an invented machine id from the container's random device is written to `/etc/machine-id`,
so `systemd-creds` does not see the text `uninitialized`.
The container keeps `--network=none` and its default limits.

Each `beforeRecording` command runs through `podman exec` before the recorder starts,
in declaration order.
`program` is an absolute path inside the container and `arguments` are passed unchanged without a shell.
A command runs as the invented user unless `asRoot` is `true`.
A nonzero exit stops the recording and names the command and its output.
`beforeRecording` needs `serviceManager: "systemd"`.
The recorder itself then runs through `podman exec` as the invented user
while the container stays detached.

Before recording starts,
the container checks each requested facility:
`NET_ADMIN` in `/proc/self/status`,
each sysctl value in `/proc/sys`,
`wg --version` for `wireguard-tools`,
`sops --version` for `sops`,
`age --version` for `age`,
`rg --version` for `ripgrep`,
the EGL and GLES libraries and Mesa's vendor file for `mesa`,
`wayland-scanner --version` for `wayland`,
the library and US keymap data for `libxkbcommon`,
the xdg-shell protocol XML for `wayland-protocols`,
`nc -h` for `openbsd-netcat`,
`cargo --version` for `rust-nightly`,
which must name a nightly version,
and for each kernel module,
that `ip link add dev wgqprobe0 type <module>` succeeds and is removed again.
When one is absent,
the container writes `missing-container-requirement.json` into the output folder,
exits nonzero,
and the host throws `MissingContainerRequirementError` naming the kind and value.
A replay reports that as its `missing-requirement` result,
not as a changed recording.

### Sample files and outside changes

A scenario may declare `sampleFiles`:

```ts
// package/demo/asset/readme/demo.scenario.ts
const sampleFiles = [
  {
    path: 'src/server.js',
    content: "console.log('server running');\n",
  },
  {
    path: 'notes/note.txt',
    from: 'files/note.txt',
  },
  {
    path: 'target/verification/test-old-1/log.txt',
    content: 'old record\n',
    modifiedAt: '2026-01-01T00:00:00Z',
  },
];
```

Each entry has `path` inside the invented home folder `/home/recorder`
and either `content` text or `from`,
a text file beside the scenario module.
The container places the files in the invented home before recording starts,
writable by the recorded user.
A path that is absolute or contains `..` is refused,
and two entries may not declare the same path.
An optional `modifiedAt` is an ISO 8601 date time set as the modification time of the file and its parent folder,
so a scenario can place an old file before the first prompt.

A `writeFile` step changes one of those files while the program runs:

```ts
// package/demo/asset/readme/demo.scenario.ts
const step = {
  kind: 'writeFile',
  path: 'src/server.js',
  content: "console.log('server restarted');\n",
  caption: 'edit src/server.js',
};
```

The recorder writes the file from outside the terminal and prints
`[outside the terminal] edit src/server.js` in the recorded terminal before the change,
so a viewer sees why a watcher restarts.
This was chosen over a second shell because the recording keeps one shell and one foreground program,
and the caption explains the invisible filesystem change.

## Record a scenario

Build the CLI package,
`async-prompt` and `bash-command-colors` first,
then call the recorder with the built entry,
the name the scenario types,
and the shell for a scenario that names none:

```sh
# package/terminal-recording/recorder/README.md
pants --no-pantsd export-codegen //package/terminal-recording/recorder:build //package/terminal-recording/bash-command-colors:build //package/async-prompt/cli:build
node package/terminal-recording/recorder/dist/final/node/cli.mjs record package/terminal-recording/recorder/tests/fixtures/sample.scenario.ts --shell zsh --cli package/terminal-recording/recorder/dist/final/node/cli.mjs --name terminal-recorder --out /path/to/package/asset/readme/sample-in-zsh.cast
```

To record every scenario of a package again,
in every shell,
after its program is built from its [`recordings.json`](#replay-recordings-and-report-their-changes):

```sh
# package/terminal-recording/recorder/README.md
node package/terminal-recording/recorder/dist/final/node/cli.mjs remake package/watch-restart/cli
```

`remake` takes one or more package folders,
`--shell <name>` for one shell only,
and `--concurrency <count>`.
A recording that fails is named and leaves its old cast as it was,
and the others go on.
The pictures and the README then follow from [`readme-images --package`](../readme-images/README.md#use).

A program that selects a mode by the name it was started under adds each
other name with a repeated `--alias <command>` option,
for example `--alias cargo`.
The output path must end in `asset/readme/<name>.cast`;
any other path is refused.
The host command stages the scenario,
its sample file text,
the built recorder bundle,
and the built CLI in a temporary folder under the recording cache,
starts the image with `--network=none`,
a read-only root,
a read-only input mount and a writable output mount,
and runs the recorder's own Node process inside the container.
The built CLI's sibling `.mjs` chunks are copied beside the staged command,
its bare imports are scanned,
and the installed packages they reach,
with their runtime dependencies,
are dereferenced into a `node_modules` folder beside the staged command,
so a CLI such as `watch-restart` finds `chokidar` without any host folder being mounted or shown.
An optional dependency of a staged package is staged when it is installed
and skipped when it is absent,
so platform bindings for other operating systems do not stop staging.

Inside the container:

- the user is `recorder`,
  the host name is `recording`,
  the home folder is `/home/recorder`,
  and every shell shows [`async-prompt`](../../async-prompt/cli/README.md).
- the shell is one of those the scenario is recorded in,
  see [Shells of a recording](#shells-of-a-recording).
- `node-pty` types the scenario into asciinema,
  which records the shell without `--headless`.
- asciinema captures only `RECORDING_IMAGE`,
  `SHELL`,
  `TERM` and `USER`.
- no folder or variable of the host is mounted or passed into the recording.
- sample files are written into the invented home folder before asciinema starts,
  and `writeFile` captions are written to the recorded shell's terminal device,
  not as input to the foreground program.

The cast header's `env.RECORDING_IMAGE` records the image name,
its content-derived tag and its digest-qualified id,
for example `localhost/monochromatic/terminal-recording:<tag>@sha256:...`.
The cast header's `env.SHELL` and `command` name the chosen shell and its command.

The recording pseudo-terminal has no terminal emulator behind it.
When a program asks the terminal for its cursor position with `ESC [ 6 n`,
the recorder tracks the cursor from the recorded output and writes the
`ESC [ row ; column R` answer back as terminal input,
so an editor such as PowerShell's PSReadLine does not wait forever.
The query and its answer stay out of the cast's session input,
and the tracker follows the common cursor movement,
erase and title sequences a shell emits.

### Shells of a recording

A scenario is recorded once in each of bash,
fish,
zsh and pwsh,
and the cast of `<name>.scenario.ts` in zsh is `<name>-in-zsh.cast`.
A scenario about one shell only names it in `shell`,
and its cast is `<name>.cast`.

- `{ kind: 'waitForPrompt' }` waits for the next prompt,
  whichever shell is recorded.
  The prompt has two rows,
  and the recorder adds a row to `rows` for each of these steps.
- A `type` step whose command reads differently in some shell names it in `inShell`:

  ```ts
  // package/demo/asset/readme/demo.scenario.ts
  {
    kind: 'type',
    text: 'echo $?',
    inShell: {
      fish: 'echo $status',
      pwsh: 'echo $LASTEXITCODE',
    },
  }
  ```

- A `waitFor` step takes `inShell` too,
  such as `{ fish: '\n' }` after a line that ends with a backslash:
  the other shells show `> ` there and fish only starts a new row.
- The scenario's `~/.bashrc` prepares it.
  bash runs that file once before the recorded shell starts,
  so what it exports reaches every shell,
  while its aliases and functions stay in bash:
  put a command file on `PATH` in place of a function.
- A `~/.bashrc` that enters a namespace starts the recorded shell again there with `eval "exec $RECORDING_START"`.
- `bat` shows a file in color.

Every shell is one entry in `src/recorded-shell.ts`:
its name in `RECORDED_SHELL_NAMES`,
its executable inside the recording image
(also set as `SHELL` in the container and captured in the cast header),
the complete asciinema `--command` string,
the text its prompt ends with,
and its start files,
each with a relative path under `/recording/input` and its text.
`src/shell-start-files.ts` holds those texts.
A start file loads `async-prompt`,
sets the colors of typed commands,
keeps shell history out of the throwaway home,
and sources the scenario's own start file in the invented home
(`~/.bashrc` for bash,
`~/.config/fish/config.fish` for fish,
`~/.zshrc` for zsh,
`~/.config/powershell/Microsoft.PowerShell_profile.ps1` for pwsh).
The recording image's `Containerfile` installs the shell.

bash prints what is typed in one color.
The recorder colors it in the finished cast,
with the parts that [`bash-command-colors`](../bash-command-colors/README.md) finds in each command.

`bash` records `/bin/bash --noprofile --rcfile /recording/input/recording-bashrc -i`.
The other shells start through `/bin/bash /recording/input/recording-setup.bash`,
which runs the scenario's `~/.bashrc` and then the command named here.
`fish` records `/usr/bin/fish --no-config --private --interactive --features=no-query-term,no-mark-prompt --init-command 'source /recording/input/recording-fish'`.
`--no-config` makes the staged start file the only configuration fish reads,
`--private` stores no history,
and `--features=no-query-term,no-mark-prompt` stops fish waiting for terminal
answers the recording pseudo-terminal never sends and keeps OSC 133 prompt markers out of the cast.
The fish start file also turns autosuggestions off,
so the recording shows no dim ghost text from the image's filesystem.

`zsh` records `ZDOTDIR=/recording/input/recording-zsh /usr/bin/zsh --no-globalrcs --interactive`.
`ZDOTDIR` makes the staged start file `recording-zsh/.zshrc` the start file zsh reads,
so the new-user questions of `zsh-newuser-install` never ask;
`--no-globalrcs` keeps the image's `/etc/zsh` start files out.
The zsh start file turns `PROMPT_SP` off,
so zsh's end-of-line mark does not clear the row at every prompt,
and loads `zsh-syntax-highlighting` after the module `zsh/zle`
([why in that order](../../../doc/troubleshooting/zsh-syntax-highlighting-colors-nothing-when-loaded-from-a-start-file.md)).

`pwsh` records `XDG_CONFIG_HOME=/recording/input/recording-pwsh /usr/local/bin/pwsh -NoLogo -Interactive`.
`XDG_CONFIG_HOME` makes the staged profile `recording-pwsh/powershell/Microsoft.PowerShell_profile.ps1`
the only profile PowerShell reads,
so no profile from the image or a person is loaded;
the staged profile restores the invented home config folder and sources the
scenario's own `~/.config/powershell/Microsoft.PowerShell_profile.ps1`
when one was placed there.
`-NoLogo` keeps PowerShell's banner out of the cast,
and `-Interactive` reads typed lines.
The pwsh profile sets the invented prompt,
creates the invented `XDG_RUNTIME_DIR` when it is missing,
turns PSReadLine's history suggestions and history saving off with
`-PredictionSource None` and `-HistorySaveStyle SaveNothing`,
and keeps PSReadLine's default colors,
so typed text looks as a person sees it.
The recorder answers PowerShell's terminal cursor position query,
so PSReadLine's `ESC [ 6 n` at each prompt does not wait.

Before writing the final `.cast`,
the recorder scans it for private data.
A finding fails the recording and leaves the destination untouched.

## Scan a cast

```sh
# package/terminal-recording/recorder/README.md
node package/terminal-recording/recorder/dist/final/node/cli.mjs scan package/demo/asset/readme/demo.cast
```

The scan refuses:

- named host values:
  the host home folder,
  host name,
  `/etc/machine-id`,
  the boot id,
  the boot id without hyphens and the host working folder;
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
node package/terminal-recording/recorder/dist/final/node/cli.mjs compare package/demo/asset/readme/a.cast package/demo/asset/readme/b.cast
```

A match prints `match:` and exits 0;
a difference prints `changed:` with the first differing header or session line and exits 1.
The comparison reads the text the session shows and the header fields,
normalizes the wall-clock header `timestamp` to a fixed marker,
and normalizes the image tag and digest in `env.RECORDING_IMAGE` to fixed markers,
so a recording made with an older tag or a rebuilt image on a fresh machine does not count as a
change while a changed image name still does.
It then applies these declared masks to both sides:

- `clock`:
  ISO 8601 calendar dates and date-times,
  including hyphen-separated times such as `2026-12-22T15-08-57Z`,
  and times of day with seconds.
- `log-file`:
  generated logger file paths with their day folder,
  timestamp and UUID.
- `duration`:
  numbers followed by a time unit from nanoseconds to hours.
- `version`:
  three-part dotted versions with an optional `v` prefix and suffix.
- `process`:
  `pid`,
  `PID` or `process` followed by a number.
- `fs-id`:
  a filesystem identity,
  a mechanism name from `monochromatic-fs-id` and the value after its underscore replaced by `<fs-id>`,
  keeping the mechanism name and one of the blanks behind the value.
- `spawn-id`:
  a generated spawn identifier after a `spawnId` field,
  a `SPAWN_ID` setting such as `CLAUDE_SPAWN_ID=` or the spawns folder path,
  replaced by `<spawn-id>` while the label stays.
- `staged-command-position`:
  line and column numbers in `<file>:<line>` or `<file>:<line>:<column>`,
  only after the path of a staged command file,
  keeping the file path,
  the source excerpt and its caret line unmasked.

A declared change outside those masks is reported.

`compare` and `replay` compare what the terminal shows,
as `asciinema convert` writes it to text,
and not the raw output:
`async-prompt` draws its late parts when they arrive,
which is at another moment in every run.
A row that starts exactly where the row before it ended is moved to the first column first,
because while `sudo` holds the terminal a line end does not do that itself.
The run time that the prompt shows after two seconds is left out too,
because on a slower computer more commands reach it.
So both need the recording image,
except for two casts whose raw output is already equal.
`replay` passes the manifest's staged command file paths to this mask,
so a moved position in the rebuilt command still matches,
while a changed message,
file name or number elsewhere is reported.
`compare` takes two casts and has no manifest,
so it applies only the masks shared by every package and the every-scenario known-defect list
and compares the remaining session lines in order;
`replay` also passes the manifest's staged command file paths
and the scenario's `unorderedLines` and `knownDefectLines` declarations to the comparison.
The unit tests cover each mask,
the staged command positions and the caret line they leave unmasked,
the declared line orders,
known-defect line presence,
and still-reporting cases,
the header timestamp,
the rebuilt image tag and digest,
a changed image name,
a changed terminal size,
a changed title and a changed exit status.

## Replay recordings and report their changes

Each package with recordings declares its command's build and name in `asset/readme/recordings.json`,
beside its scenarios and casts:

```json
{
  "command": "watch-restart",
  "entry": "dist/final/node/cli.mjs",
  "build": [
    {
      "program": "pants",
      "arguments": [
        "--no-pantsd",
        "export-codegen",
        "//package/watch-restart/cli:build"
      ]
    }
  ]
}
```

`command` is the single plain command name staged for the recorded shell,
optional `aliases` names the same built program is staged under as well,
`entry` is the built program path relative to the package folder,
and `build` lists commands that run in the repository root before replay.
An optional `aliases` array holds plain command names without duplicates or the command itself,
and cannot be combined with `installInHome`.
The replay check finds every `package/**/asset/readme/*.scenario.ts` file,
so adding a package needs no list elsewhere.

A package whose README tells a person to run it through `node` and declares no
`bin` in its manifest sets `"installInHome": true`.
That stages the built entry under the invented home instead of the input bin folder.
The recorder places the built entry at `node_modules/<package name>/<entry>` in the invented home
and copies its runtime dependencies to the home's `node_modules`.
When the manifest also sets `"stagePackageSource": true`,
it copies the package's `src` folder beside the build and stages the workspace dependencies its manifest declares,
for a package that runs its shipped source at run time.
A scenario then types the README's built-output command,
such as `node node_modules/@scope/package/dist/final/node/index.mjs`.
The matching `record` options are `--install-in-home` and,
with it,
`--stage-package-source`.

Replay one package or every package:

```sh
# package/terminal-recording/recorder/README.md
node package/terminal-recording/recorder/dist/final/node/cli.mjs replay
node package/terminal-recording/recorder/dist/final/node/cli.mjs replay package/watch-restart/cli
```

`replay` needs the built `async-prompt` and `bash-command-colors`,
as `record` does.
It builds each selected package's program once from current source,
replays each scenario in each of its shells in the throwaway recording environment,
scans the replay cast,
and compares it with the committed `.cast` using the declared masks,
the every-scenario known-defect lines
and the scenario's optional `unorderedLines` and `knownDefectLines` declarations.
It never writes the committed cast.
A recording that does not match is replayed once more before it is reported,
because programs in a terminal race with each other,
while what really changed differs again.
Each scenario produces one result:

Packages are prepared one after another because a build uses every processor.
A package's scenario replays start as soon as that package's build ends,
while the next package's manifest is read and built,
and all scenario replays share one concurrency limit.
The limit defaults to twice `os.availableParallelism()` from Node.js,
the number of processors Node reports this process may run on,
because a replay mostly waits at reading speed.
The limit changes how long a check takes,
never what it checks.
`--concurrency <count>` sets a positive whole number of its own.
Results always appear in package and scenario order,
whatever finished first;
one failed or outdated recording never stops another;
and `--update-issue` runs once after every replay ended.

Two replays running at the same time share nothing on the host or in Podman:

- Folder and files:
each replay creates its own staging folder with `mkdtemp` under the recording cache base,
and stages its scenario,
recorder bundle,
command,
inputs and output inside that folder alone.
- Container name:
`buildPodmanRunArguments` passes `--name` derived from the staging folder's
unique base name by `recordingContainerName`,
so every replay has a distinct container name.
- Port:
no `--publish`,
`-p`,
`--publish-all` or `-P` option is passed,
and the container runs with `--network=none`,
so no replay claims a host port.

An interrupted `replay` that receives `SIGINT` or `SIGTERM` stops every running build and replay,
removes each recording container it started with `podman rm --force --ignore --time 0`,
removes every staging folder,
and exits with 128 plus the signal number (130 for `SIGINT`).
An interrupted run does not write a report or update the GitHub issue.

- `match`:
the masked replay equals the committed cast;
a match appends a note naming any declared known-defect line absent from the replay,
with its issue number and counts,
without calling the recording outdated.
- `outdated`:
the replay differs and the result names the first differing region and line.
- `missing-requirement`:
the recording container lacked a capability,
sysctl,
package or kernel module its scenario asks for;
the result names which one and its diagnostic,
and this is never reported as a changed recording.
- `unreplayable`:
loading,
building,
replaying or comparing failed;
this is never reported as unchanged and does not stop later scenarios.

`replay` exits 0 when every recording matches and 1 when any is outdated,
missing a requirement or unreplayable.
`--concurrency <count>` limits how many scenario replays run at once;
omitting it uses the default from Node's reported processors described above.
`--report <file>` writes the results as JSON.
`--update-issue` opens one GitHub issue,
updates the open issue owned by the check,
and closes it with the matching report when nothing is outdated;
with this flag the command exits 0 after updating the issue and 1 when the check or API call fails,
so a refused GitHub request fails the command and the workflow job.
It uses `GITHUB_TOKEN` and `GITHUB_REPOSITORY`,
with optional `GITHUB_API_URL`.

The command checks the token account with `GET /user` before any issue write.
It accepts only the workflow bot `github-actions[bot]` of type `Bot`.
A personal token is refused with a message explaining that it would create an issue this check cannot own,
and no issue is opened,
updated or closed.
GitHub App installation tokens such as the Actions workflow token cannot call `GET /user`;
that refusal is accepted only when `GITHUB_ACTIONS` is `true`.
An issue is owned only when its author is `github-actions[bot]` of type `Bot`,
its title is the check's title,
and the marker is the first line of its body.
A stranger's issue and a bot issue quoting the marker further down are never written.
The token is used only for issue reporting;
build commands,
Podman and recording child processes receive an environment without `GITHUB_TOKEN`.

The issue body names each outdated package,
recording and first differing line,
lists recordings whose container lacks a requirement as their own section naming what is missing,
and lists recordings that could not be replayed as another section.
Recording text goes in fenced blocks as data,
with a fence longer than any backtick run it holds,
`@` defanged so no mention notifies a person,
and text cut to 500 characters per block.

The workflow `.github/workflows/readme-recordings-check.yml` runs weekly on Mondays and by hand.
It checks out the repository,
installs the pinned tools,
builds the recorder and recording image,
and runs `replay --update-issue` with only `contents: read` and `issues: write`.

## Recording environment seam

`createPodmanRecordingEnvironment()` implements the `RecordingEnvironment` interface:

- `recordScenario` receives the validated scenario,
  the built CLI and command name,
  the cast file name,
  a staging folder,
  the recorder bundle path,
  and optional image and container bounds.
- the scenario's checked container requirements become `--cap-add` and `--sysctl` arguments,
  while the network stays off and container checks verify requested packages and kernel modules.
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
including refused unknown container rights,
refused unknown service managers and malformed pre-recording commands,
the systemd container and podman exec arguments,
packages and kernel modules,
the container requirement probe and missing-requirement report,
including the `sops --version`,
`age --version`,
`rg --version`,
`mesa` and `openbsd-netcat` package probes,
the declared unordered session lines,
the known-defect lines and every order and presence the `wg-quicker` writers produce for `up` and `down`,
and what both declarations still report,
the viewing pace with an injected clock,
the pseudo-terminal driver with a prompt that never appears and an early exit,
sample files from text and beside the scenario,
an outside file change with its caption,
staging a built CLI's node_modules dependencies,
the private-data scan with planted values,
the cast path rule,
the environment argument boundary,
the comparison masks and the header timestamp,
the rebuilt image tag and digest,
manifest validation,
a matching replay,
a changed first line,
a missing-requirement replay result,
a failed replay and build failures that leave later recordings checked,
the concurrent replay limit,
the fixed result order when replays finish in another order,
a failure staying with its own recording,
removing staging folders when the replay is aborted,
each replay's distinct container name and mounts and the absent published port,
replay concurrency option parsing,
hostile text in the issue body,
personal token refusal,
stranger issue protection,
the child process environment without `GITHUB_TOKEN`,
a refused request failing the command,
and opening,
updating and closing the issue against a stand-in for the GitHub API.
`test.container` records the committed sample fixture twice in the container,
matches the replays,
places sample files and records an outside change with its caption,
records fish,
zsh and pwsh scenarios with their start files,
prompts,
sample files and outside changes,
grants a scenario the capability,
sysctl,
packages and kernel module it names,
including compiling and running a small Cargo crate with the nightly Rust toolchain,
reports a planted change,
checks the missing-prompt,
early-exit and private-data failure paths with the real `node-pty` and asciinema,
and checks that an interrupted `replay` removes its container and staging folder.

## Conditions and limits

- Linux x64 only:
  the host command and the in-container spawner refuse other platforms,
  as the `node-pty` vet excludes them.
- The asciinema vet's headless condition:
  typed scenarios never pass `--headless`;
  `node-pty` supplies the controlling pseudo-terminal.
- The cast header keeps asciinema's wall-clock `timestamp`;
  comparison masks it and reviewers see it before commit.
- The image build and recordings need Podman and network during image build only;
  the container itself runs with `--network=none`.
- The sample recording's cast events totalled about 5.6 seconds in the final run with the viewing pace;
  the 30 second step deadline leaves room for a slow CI host.
- Several replays at once share the host's processors,
  and each container is bounded to the default container limits
  (`DEFAULT_CONTAINER_LIMITS`:
  1 GiB,
  2 CPUs and 256 processes).
  The only waits with a deadline are `waitFor` and `waitForExit`,
  each 30 seconds by default from `DEFAULT_STEP_TIMEOUT_MS`;
  typing and reading pauses have no deadline.
  A slower host or several replays at once can make a step miss its deadline,
  which produces an `unreplayable` result naming the step,
  never an `outdated` result,
  because comparison runs only after a replay cast is complete.
- The manifest declares build commands and command naming only;
  a package that needs other container rights,
  packages or kernel modules extends the recording environment and manifest together.
