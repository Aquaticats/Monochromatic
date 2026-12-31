# Monochromatic

Apps,
command-line tools,
linters and coding-agent plugins,
kept in one repository and written mostly in Rust and TypeScript.

[Apps](#apps) · [Command-line tools](#command-line-tools)
· [Libraries, linters and agent plugins](#libraries-linters-and-agent-plugins) · [Set up a checkout](#initial-setup)
· [All releases](https://github.com/Aquaticats/Monochromatic/releases)

## Apps

### Music Player

Open your music folder and start listening.
[Music Player](package/music-player/) uses your folder names and filenames as the library,
so it needs no tags,
server or import step.
It runs on Windows,
macOS,
Linux and Android.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://monochromatic-lfs.aquaticat.workers.dev/65b7f142a27c095ad8be27484e06872c58d251481151b73dafe3828c8e489756/package/music-player/asset/readme/desktop-library-two-pane-dark.avif">
<img src="https://monochromatic-lfs.aquaticat.workers.dev/ae8cb01d62fc96393b2109f0dffa59729001031895a9da2dfd73cfd0f40123e7/package/music-player/asset/readme/desktop-library-two-pane-light.avif" width="560" align="top" alt="Music Player on the desktop: folders and the playback deck on the left, the tracks of the open folder on the right">
</picture>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://monochromatic-lfs.aquaticat.workers.dev/06a0bbe242025e1248b1bd7b03826abaa105d7ed2ae9caff3b6b43a79630862a/package/music-player/asset/readme/android-library-fold-cover-dark.avif">
<img src="https://monochromatic-lfs.aquaticat.workers.dev/5c5d2c6a87fb68308ff61142ec14b270a3829096d86709b99b25fce0d8095be3/package/music-player/asset/readme/android-library-fold-cover-light.avif" width="216" align="top" alt="Music Player on a phone, playing the same track">
</picture>

[Install it](package/music-player/README.md#install) · [See more screenshots](package/music-player/README.md#gallery)

### System Monitor

[System Monitor](package/system-monitor/app/) draws everything a Linux computer reports about itself
as line graphs on one page,
the used space of ZFS pools included.
Graphs can be moved,
resized,
merged,
copied and hidden.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://monochromatic-lfs.aquaticat.workers.dev/9a8af10e2f7565706e4dad4a6eec54ac2ea070500035d030edb8e1ad66f1c05c/package/system-monitor/app/asset/readme/arranged-dark.avif">
<img src="https://monochromatic-lfs.aquaticat.workers.dev/b3418e3fc04d053949f533b584c6f0af4f6901107c173d254a29e6c20dd48fa5/package/system-monitor/app/asset/readme/arranged-light.avif" width="784" alt="System Monitor with large graphs of the processor, memory, graphics card, a disk and Wi-Fi">
</picture>

[Install it](package/system-monitor/app/README.md#install)
· [Releases](https://github.com/Aquaticats/Monochromatic/releases?expanded=true&q=system-monitor-v)

### Browser Selector

[Browser Selector](package/browser-selector/desktop-app/) asks which browser or browser profile should open a link or a local web page,
and opens one window per request.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://monochromatic-lfs.aquaticat.workers.dev/451be1deeb2f53fb4f8f3bf62bb6780d436e27e26abf9462911b7aa680222085/package/browser-selector/desktop-app/asset/readme/picker-dark.avif">
<img src="https://monochromatic-lfs.aquaticat.workers.dev/6f5cbe78cf1ccea0a0140b9d5360876dc5e5707ef868e585b3ab3e3f1fbf1509/package/browser-selector/desktop-app/asset/readme/picker-light.avif" width="560" alt="The picker window showing a link and four browsers: Alder Browser, Birch Browser, Cedar Browser and Dune Browser">
</picture>

[Install it](package/browser-selector/desktop-app/README.md#install)
· [Releases](https://github.com/Aquaticats/Monochromatic/releases?expanded=true&q=browser-selector-v)

### Gold Inside Out

Fly through a valley,
wreck the factories and bring your squadron home.
[Gold Inside Out](package/game/gold-inside-out/) is a game built with Rust and Bevy.

![Kestrel, a red and white plane, over a river between towers and burning factories](https://monochromatic-lfs.aquaticat.workers.dev/a91b1c89db6c6f51b28cad27e8f6bb3506585896ae6ce359d181eb0b16448ac5/package/game/gold-inside-out/flight.png)

It has no download yet:
[play it from a checkout](package/game/gold-inside-out/README.md#play-on-linux).

### wfwc

[`wfwc`](package/windows-firewall/command-app/) answers the questions Windows Firewall leaves open:
what did it stop,
should that be allowed,
and what have I decided so far.
A small window asks when a new program is stopped.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="https://monochromatic-lfs.aquaticat.workers.dev/372c64d7ed855592ce8fdb5b1bc22a92751f1681e044c48836f812e87986054d/package/windows-firewall/pop-up-app/screenshot/pop-up-dark.png">
<img src="https://monochromatic-lfs.aquaticat.workers.dev/bae381da9a6bc5999ee498549719c288f615b23f6e9ba936aa1eb174be6cde4b/package/windows-firewall/pop-up-app/screenshot/pop-up-light.png" width="440" alt="The wfwc window: a program was stopped from reaching an address, with the choices Allow and Block">
</picture>

It has no download yet either;
its README shows [how to build it](package/windows-firewall/command-app/README.md) and has videos of it in use.

## Command-line tools

Each picture is the last frame of a terminal recording.
Select it to play the recording,
pause,
seek or copy the text.

A tool marked "unfinished" says in its own README:
EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.

### before-enter

Unfinished.
[`before-enter`](package/before-enter/cli/) checks a command line against your own rules when you press Enter,
in bash,
zsh,
fish or PowerShell 7.
A rule can warn,
rewrite the line,
or ask you before the line runs.

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/hold-a-line-and-choose-in-zsh.cast">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="package/before-enter/cli/asset/readme/hold-a-line-and-choose-in-zsh-still-dark.svg">
<img src="package/before-enter/cli/asset/readme/hold-a-line-and-choose-in-zsh-still-light.svg" width="784" alt="before-enter holds a typed find command that deletes files and offers to list the files instead">
</picture>
</a>

### git-policy-cli

Unfinished.
[`git-policy-cli`](package/git-policy/cli/) stands in for `git` and checks each command against policies the repository sets,
such as no bulk staging and no commit that does not name its files.

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/git-policy/cli/asset/readme/commit-named-files-in-zsh.cast">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="package/git-policy/cli/asset/readme/commit-named-files-in-zsh-still-dark.svg">
<img src="package/git-policy/cli/asset/readme/commit-named-files-in-zsh-still-light.svg" width="784" alt="A commit that names no files is refused, and the same commit naming notes.txt goes through">
</picture>
</a>

### secret

Unfinished.
[`secret`](package/secret-store/cli/) keeps each secret in its own encrypted file.
Programs get a stand-in that is worth nothing elsewhere,
and the real value goes only into requests to the sites your rules name.

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/secret-store/cli/asset/readme/store-a-secret-and-give-it-to-a-program-in-zsh.cast">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="package/secret-store/cli/asset/readme/store-a-secret-and-give-it-to-a-program-in-zsh-still-dark.svg">
<img src="package/secret-store/cli/asset/readme/store-a-secret-and-give-it-to-a-program-in-zsh-still-light.svg" width="784" alt="An invented secret is stored, the shell does not have its value, and the one program named in the rules does">
</picture>
</a>

### forbidden-strings

[`forbidden-strings`](package/forbidden-strings/cli/) scans a Git repository for banned words and leaked credentials,
in time that grows linearly with the input.

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/forbidden-strings/cli/asset/readme/scan-files-in-zsh.cast">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="package/forbidden-strings/cli/asset/readme/scan-files-in-zsh-still-dark.svg">
<img src="package/forbidden-strings/cli/asset/readme/scan-files-in-zsh-still-light.svg" width="784" alt="forbidden-strings names the rule each line of notes.txt breaks and passes a clean file">
</picture>
</a>

### Agent wall

[`aw`](package/agent-wall/cli/) is a shared inbox for the coding agents on one Linux account.
Claude Code,
Pi,
Codex and Antigravity CLI can connect to it.

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/agent-wall/cli/asset/readme/send-and-read-in-zsh.cast">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="package/agent-wall/cli/asset/readme/send-and-read-in-zsh-still-dark.svg">
<img src="package/agent-wall/cli/asset/readme/send-and-read-in-zsh-still-light.svg" width="640" alt="aw stores two posts and reads the newest first">
</picture>
</a>

### mvm

[`mvm`](package/mvm/cli/) makes a throwaway virtual machine,
on this computer,
on another one or at a cloud provider,
runs your command in it and destroys it.

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mvm/cli/asset/readme/create-exec-destroy-in-zsh.cast">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="package/mvm/cli/asset/readme/create-exec-destroy-in-zsh-still-dark.svg">
<img src="package/mvm/cli/asset/readme/create-exec-destroy-in-zsh-still-light.svg" width="784" alt="mvm lists a machine, runs a command in it and destroys it">
</picture>
</a>

### More tools with recordings

- [`nested-wayland-session`](package/nested-wayland-session/cli/) gives one GUI app a private screen for tests,
  takes screenshots and sends it input
  ([recording](https://aquaticats.github.io/Monochromatic/?recording=package/nested-wayland-session/cli/asset/readme/headless-screenshot-and-input-in-zsh.cast)).
  Unfinished.
- [`chromapm`](package/chromapm/cli/) installs the exact tool versions a project locks
  ([recording](https://aquaticats.github.io/Monochromatic/?recording=package/chromapm/cli/asset/readme/install-a-locked-tool-in-zsh.cast)).
  Unfinished.
- [`file-enforcer`](package/file-enforcer/cli/) writes and checks files derived from other files
  ([recording](https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/check-write-and-check-in-zsh.cast)).
  Unfinished.
- [`duplicate-prose`](package/duplicate-prose/cli/) finds Markdown that says the same thing twice,
  also in other words
  ([recording](https://aquaticats.github.io/Monochromatic/?recording=package/duplicate-prose/cli/asset/readme/find-repeats-in-zsh.cast)).
  Unfinished.
- [`build-css`](package/css/cli/) bundles `@import` across packages and expands `@mixin` and `@apply`
  ([recording](https://aquaticats.github.io/Monochromatic/?recording=package/css/cli/asset/readme/bundle-imports-and-mixins-in-zsh.cast)).
- [`wg-quicker`](package/wg/cli-quicker/) brings WireGuard interfaces up and down like `wg-quick`,
  without parsing large `AllowedIPs` values in Bash
  ([recording](https://aquaticats.github.io/Monochromatic/?recording=package/wg/cli-quicker/asset/readme/up-in-zsh.cast)).
- [`page-weight`](package/page-weight/cli/) reports what each page of a built static site transfers
  ([recording](https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/weigh-built-site-in-zsh.cast)).
- [`cli-fy`](package/fy/cli/) calls any ESM export from the command line
  ([recording](https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli/asset/readme/call-function-with-arguments-in-zsh.cast)).

## Libraries, linters and agent plugins

- [`mcp-stdio`](package/mcp/stdio/) is a small Model Context Protocol server framework for stdio.
  It has no HTTP transport,
  OAuth or session management.
- [`claude-code-plugin`](package/claude-code-plugin/) and [`pi-plugin`](package/pi-plugin/)
  hold plugins for Claude Code and the Pi coding agent:
  guardrails,
  status lines,
  child sessions and more.
  What both use lives in [`agent-harness-shared`](package/agent-harness-shared/).
- [`monochromatic-lint`](package/linter/monochromatic-lint/) lints Rust,
  Markdown and MDX,
  including Rust fences in Markdown and the Markdown inside rustdoc.
  Unfinished.
  [`linter/kotlin`](package/linter/kotlin/) asks for KDoc on every Kotlin declaration.
- Oxlint plugins check [TSDoc](package/oxlint-plugin/tsdoc/),
  [restricted syntax](package/oxlint-plugin/no-restricted-syntax/),
  [source layout](package/oxlint-plugin/stylistic/),
  [readonly parameters](package/oxlint-plugin/prefer-readonly-parameter-type/)
  and [test imports](package/oxlint-plugin/test-import/).
- [`config-tofu`](package/config/tofu/) builds Hetzner Cloud firewall rules from the address ranges of CDNs and other services,
  and merges ranges to keep the rule count low.
- [`typeface-aquaticat`](package/typeface/aquaticat/) builds a font from one SVG strip of letters:

  ![The letters of the Aquaticat typeface, black on white tiles](package/typeface/aquaticat/src/glyphs.svg)

## Initial setup

```mermaid
%% README.md: the order of the setup steps
flowchart TD
  rustup["rustup and cargo binstall"] --> install["chromapm install: Node, pnpm, Java, Pants"]
  install --> path["chromapm init and allow: tools on PATH"]
  path --> deps["//:prepare.pnpm: dependencies"]
  deps --> build["//:prepareAndBuild: every package"]
```

### Prerequisites

Install `curl`,
`jq` and `tar`.
Install [rustup](https://rustup.rs/) as well,
with the minimal profile and no default toolchain,
and put `~/.cargo/bin` on `PATH`.
On Linux the steps are these;
`rustup-init` is checked against the checksum that rust-lang publishes beside it,
and `target` is `aarch64-unknown-linux-gnu` on arm64:

```sh
# Run anywhere; installs rustup into ~/.cargo and ~/.rustup without touching shell profiles.
target=x86_64-unknown-linux-gnu
work="$(mktemp --directory)"
base="https://static.rust-lang.org/rustup/dist/${target}"
curl --fail --silent --show-error --location --output "${work}/rustup-init" "${base}/rustup-init"
curl --fail --silent --show-error --location --output "${work}/rustup-init.sha256" "${base}/rustup-init.sha256"
echo "$(cut --delimiter=' ' --fields=1 "${work}/rustup-init.sha256")  ${work}/rustup-init" | sha256sum --check
chmod +x "${work}/rustup-init"
"${work}/rustup-init" --yes --no-modify-path --profile minimal --default-toolchain none
rm --recursive --force "${work}"
```

The initial install needs rustup and `cargo binstall`.
The `rust` entry installs the locked nightly and selects it for `cargo` and `rustc`.
Pants runs the tasks from the committed `BUILD` files.
[chromapm](package/chromapm/cli/README.md) provisions the tools in `chromapm.lock.json`,
including Node,
pnpm,
Java and Pants.
Pants is installed whole from its locked release asset,
with its settings,
store bounds and removal steps in [the Pants runbook](doc/runbook/pants.md).
A GitHub login lets the installer use the authenticated API quota while resolving release assets.

### Clone and bootstrap

```sh
git clone https://github.com/Aquaticats/Monochromatic.git
cd Monochromatic
```

On a fresh Linux machine,
fetch the archive named by `chromapm.lock.json`.
Choose `linux-x64` or `linux-arm64` for glibc.
On musl,
choose `linux-x64-musl` or `linux-arm64-musl`.
On an Apple silicon Mac,
choose `macos-arm64`.
Run the following from the repository root with the matching platform selected.

```sh
(
  set -eu
  platform=linux-x64
  work="$(mktemp --directory)"
  trap 'rm -rf -- "$work"' EXIT
  url="$(jq -er --arg p "$platform" '.tools.chromapm.artifacts[$p].url' chromapm.lock.json)"
  sum="$(jq -er --arg p "$platform" '.tools.chromapm.artifacts[$p].sha256' chromapm.lock.json)"
  curl --fail --silent --show-error --location --output "$work/chromapm.tar.gz" "$url"
  if command -v sha256sum >/dev/null 2>&1; then
    printf '%s  %s\n' "$sum" "$work/chromapm.tar.gz" | sha256sum --check
  else
    printf '%s  %s\n' "$sum" "$work/chromapm.tar.gz" | shasum --algorithm 256 --check
  fi
  tar --extract --gzip --file "$work/chromapm.tar.gz" --strip-components=1 --directory "$work"
  "$work/chromapm" install --frozen-lockfile
)
```

The initial install provides Node,
`file-enforcer`,
Pants and the managed `chromapm` executable.
Its checkout link lives in `.cache/chromapm-bin`.

Let `chromapm` put the checkout's folders on `PATH` whenever you `cd` into it.
The first command writes one line into the start file of each of your shells
(fish,
bash,
zsh and PowerShell 7),
and links `~/.local/bin/chromapm` to the newest installed copy when no `chromapm` is on your `PATH`,
so a new terminal finds the program the line starts.
The second one says that this checkout may do it:

```sh
./.cache/chromapm-bin/chromapm init --every-shell
./.cache/chromapm-bin/chromapm allow
```

Then open a new terminal in the checkout.
Its tools are commands there,
and they are gone when you leave the folder.
When your `PATH` lacks `~/.local/bin`,
the answer says so and names the start-file lines that put it there in each shell.
[How the list of folders works](package/chromapm/cli/README.md#folders-a-checkout-adds-to-path).

In an existing checkout,
run the following command to install the locked versions.

```sh
pants --no-pantsd run //:chromapm.install -- --frozen-lockfile
```

The task selects the newest complete local installation at or above the locked version.
If it needs a download,
it verifies the archive against the lock before installing it.
`bootstrap` and `prepare.android` also run the install task.

Then install dependencies and build all packages in two steps,
because the build starts package tools from `node_modules/.bin`:

```sh
pants --no-pantsd export-codegen //:prepare.pnpm
pants --no-pantsd run //:prepareAndBuild
```

The build's Android and Kotlin tasks read `JAVA_HOME`,
`ANDROID_HOME` and `ANDROID_SDK_ROOT` from the settings of the account,
which name the links `<data home>/monochromatic-dev/toolchain/java/current` and
`<data home>/monochromatic-dev/toolchain/android-sdk/current` that `chromapm install` makes.
The Rust tasks use rustup's default toolchain.

### Tool inventory and drift

The project plan is `chromapm.plan.jsonc`.
Edit it to change an explicit pin or install route.
Use `chromapm update` to regenerate `chromapm.lock.json` and review its diff.
The global plan and lock have the same filenames under
`${XDG_CONFIG_HOME:-$HOME/.config}/monochromatic-dev/toolchain/`.

- `pants --no-pantsd run //:chromapm.list` compares installed tools with the project lock.
- `pants --no-pantsd run //:chromapm.outdated` previews upstream changes.
- `pants --no-pantsd run //:chromapm.update -- cargo:monochromatic-git-policy-cli` updates just the Git wrapper.
- `pants --no-pantsd run //:chromapm.lock.check` checks the plan and lock offline.
- `pants --no-pantsd run //:chromapm.install.global` installs tools for this account.
- `chromapm add --global cargo:fastmod` adds a global tool.
- `chromapm bin --json` prints the executable paths used by the IDE.
- [The Pants runbook](doc/runbook/pants.md) covers Pants's installed location,
  settings and removal;
  [its troubleshooting page](doc/troubleshooting/pants-does-not-start.md) covers a start that fails.

`chromapm.install`,
`chromapm.list`,
`chromapm.update` and `chromapm.outdated` each have a `.global` task.
Use `--global` or `-g` with the executable for the same scope.
[The command reference](package/chromapm/cli/README.md) describes the archive checks,
installation routes and cleanup previews.

## Essential commands

All builds and tasks use Pants over the committed `BUILD` files.
From the checkout root,
the checkout's folders are on `PATH`,
so the bare `pants` commands below find the locked programs.
A program started without a shell,
such as a systemd user unit,
needs the full path to the program it starts,
because systemd's fixed search path does not hold the checkout's tools.
Never invoke raw tools (`tsrs`,
`rolldown`,
`oxlint`,
`cargo`) or package manager scripts (`npm run`,
`pnpm exec`) directly.

```sh
# Build all packages
pants --no-pantsd export-codegen //:build

# Run all tests (unit + browser + e2e)
pants --no-pantsd run //:test

# Build then test (use this after editing source)
pants --no-pantsd run //:buildAndTest

# Build and test one package
pants --no-pantsd run //:buildAndTest -- package/async-time/core/src/wait.unit.test.ts

# Lint all files (oxlint, monochromatic-lint, detekt)
pants --no-pantsd export-codegen //:lint

# Format all files
pants --no-pantsd export-codegen //:format

# Full validation: format, build, test
pants --no-pantsd export-codegen //:validate

# Watch mode
pants --no-pantsd export-codegen //:watch.build
pants --no-pantsd run //:watch.test
```

Run a target in a specific package with its `BUILD` address:

```sh
pants --no-pantsd export-codegen //package/async-time/core:test.unit
pants --no-pantsd export-codegen //package/mvm/cli:build
```

## Project structure

- [`package/`](package/) holds the active and the quiet packages.
  Its first level names a subject,
  and each folder below a subject is one package:
  `package/mvm/cli` is the command line of `mvm`.
- [`package-paused/`](package-paused/) and [`package-deprecated/`](package-deprecated/) hold the other two states;
  [what each of the four means](doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md).
- [`doc/`](doc/) holds what concerns the whole repository:
  decisions,
  plans,
  runbooks and handovers.
  A package's own documents lie beside its code.

The `description` in a package's `package.json` or `Cargo.toml` says in one line what it does.
This prints them all:

```sh
# Run from the repository root
rg --sort path --max-count 1 --glob package.json --glob Cargo.toml '^\s*"?description"?\s*[:=]' package
```

## Technical stack

- Languages:
  Rust on the nightly toolchain,
  as [standalone crates without a root Cargo workspace](doc/decision/no-root-cargo-workspace.md);
  TypeScript 7,
  type-checked with `tsrs` and run by [Node.js](https://nodejs.org/);
  Kotlin for the Android app and the Kotlin linter
- Tasks:
  [Pants](doc/runbook/pants.md) over the committed `BUILD` files
- Tool versions:
  [chromapm](package/chromapm/cli/README.md)
- Packages:
  [pnpm](https://pnpm.io/) workspaces with catalog dependency management
- Bundler:
  [Rolldown](https://rolldown.rs/)
- Linters:
  Oxlint with this repository's plugins,
  `monochromatic-lint`,
  Clippy and detekt
- Formatter:
  dprint
- Testing:
  `@monochromatic-dev/test-harness-core` for TypeScript,
  nextest for Rust,
  Playwright in Podman for browser and e2e tests,
  `cargo-fuzz` for coverage-guided fuzzing
- Desktop UI:
  [Slint](https://slint.dev/)
- Game:
  [Bevy](https://bevy.org/)
- Infrastructure:
  OpenTofu,
  Hetzner Cloud,
  Caddy and Podman

## Platform support

Development happens on Linux (CachyOS).
On Windows,
use WSL2,
because `chromapm` has no Windows build.
It has one for Apple silicon Macs;
[no Intel Mac is supported](doc/decision/no-intel-mac.md).

## License

[LGPL-3.0-or-later](LICENSE) for code,
with root package metadata also declaring
[CC-BY-SA-4.0](LICENSES/CC-BY-SA-4.0.txt) for shareable documentation and content.
