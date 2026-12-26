# Monochromatic

A TypeScript and Rust monorepo (148 workspace packages plus 18 standalone Rust crates) for developer tooling,
coding-agent infrastructure,
custom linters,
desktop applications,
web applications,
and infrastructure automation.

## Highlights

**Minimal MCP server**:
[`mcp-stdio`](package/mcp/stdio/) implements Model Context Protocol revision 2026-07-28 over stdio,
with three runtime dependencies:
one workspace module,
`valibot`,
and `@valibot/to-json-schema`.
The official `@modelcontextprotocol/sdk` pulled 5.8 MB and 17 dependencies at audit time (Express,
Hono,
jose,
OAuth,
rate limiting,
SSE);
this package implements only JSON-RPC 2.0,
`server/discover`,
`tools/list`,
and `tools/call`.

**Coding-agent infrastructure**:
[`claude-code-plugin`](package/claude-code-plugin/) packages Claude Code hooks and plugins
(guardrail,
statusline,
bash output filtering,
session spawning,
housekeeping),
and [`pi-plugin`](package/pi-plugin/) does the same for the Pi coding agent
(advisor,
guardrail,
model selection).
Harness-agnostic logic (session discovery,
usage projection,
shell-command analysis,
terminal titles) lives in [`agent-harness-shared`](package/agent-harness-shared/).

**Unified linter**:
[`linter/monochromatic-lint`](package/linter/monochromatic-lint/) is one Rust executable
that lints Rust,
Markdown,
and MDX,
including Rust fences in Markdown and the Markdown inside rustdoc.
It enforces the repo's per-file code-line budget (`rust/max-lines`),
rustdoc coverage (`rust/require-rustdoc`),
and the Markdown rules across the whole tree,
under the root `monochromatic-lint.config.jsonc`,
from `pants --no-pantsd export-codegen //:lint` and `//:format`.
A sibling Gradle-based Kotlin linter lives in [`linter/kotlin`](package/linter/kotlin/).

**Policy-aware git tooling**:
[`git-policy-cli`](package/git-policy/cli/) wraps git with policy guards
(rejecting bulk staging and pathspec-less commits,
guarding worktree removal) as a native Rust executable configured by data in the settings file,
`monochromatic-git-policy-cli.config.jsonc`.
[`forbidden-strings/cli`](package/forbidden-strings/cli/) is a gitignore-aware Rust scanner
for banned tokens and leaked credentials,
with a coverage-guided [`cargo-fuzz` harness](package/forbidden-strings/cli.fuzz/).

**Custom Oxlint plugins**:
[`oxlint-tsdoc`](package/oxlint-plugin/tsdoc/) enforces TSDoc correctness across 20+ rules with fixture-based tests,
replacing the slow eslint-plugin-jsdoc integration that previously required ESLint.
[`oxlint-no-restricted-syntax`](package/oxlint-plugin/no-restricted-syntax/)
encodes monorepo-specific AST rules (no arrow functions,
no switch statements,
destructured params for functions taking two or more arguments)
that Oxlint's lack of AST selectors demands as dedicated rule implementations,
alongside [`stylistic`](package/oxlint-plugin/stylistic/),
[`prefer-readonly-parameter-type`](package/oxlint-plugin/prefer-readonly-parameter-type/),
and [`test-import`](package/oxlint-plugin/test-import/) plugins.

**Wayland-native desktop applications**:
[`file-manager/app`](package/file-manager/app/) is a native file manager
presenting a Niri-like horizontal strip of columns on GTK4,
with native Wayland drag-and-drop.
[`terminal/app`](package/terminal/app/) is a Slint terminal backed by Ghostty's libghostty-vt core.
[`system-monitor/app`](package/system-monitor/app/) draws everything the computer reports as line graphs on one page,
the used space of ZFS pools included.
[`nested-wayland-session/cli`](package/nested-wayland-session/cli/) hosts one Wayland client
fullscreen on the GPU (dmabuf) path for GUI testing,
screenshotting the framebuffer and injecting synthetic input over a Unix-socket control API.

[**Music Player**](package/music-player/) plays music from your existing folders on desktop and Android.
[Downloads](package/music-player/README.md#install) and a [screenshot gallery](package/music-player/README.md#gallery)
are in the package README.
Both apps use [`truepeak-core`](package/music-player/truepeak-core/) to lower peaks above `-1 dBTP`
and [`paired-text`](package/music-player/paired-text/) to fit long folder and track names on the playback deck.
The desktop app also uses [`search-core`](package/music-player/search-core/) for its library search;
Android does not depend on it yet.

**Security-audited dependency selection**:
[`AUDIT.md`](doc/audit/README.md) documents source-code audits with dates and verdicts
for every non-trivial dependency.
Framework selection rejected Elysia after discovering an RCE vulnerability chain
through `new Function()` code generation
([GHSA-8vch-m3f4-q8jf](https://github.com/advisories/GHSA-8vch-m3f4-q8jf))
and measuring a 45x performance regression (3,853 vs 175,951 req/s) when AOT compilation was disabled.
See [`PHILOSOPHY.tool-choices.md`](doc/philosophy/tool-choices.md) for the full analysis of h3 vs Elysia vs Hono.

**Monorepo-aware CSS build tool**:
[`build-tool-css`](package/css/cli/) resolves `@import` through `package.json` exports mappings and `node_modules`,
processes custom `@mixin`/`@apply` syntax,
and generates CSS strings for Shadow DOM injection,
all without native binaries.

**OpenTofu firewall automation**:
[`config-tofu`](package/config/tofu/) dynamically aggregates CIDR ranges from 7 CDN sources (Cloudflare,
CloudFront,
Fastly,
GitHub,
YouTube,
Ubuntu ASN,
Coolify),
summarizes them to minimize Hetzner firewall rule count,
and caches ASN lookups for 30 days with graceful fallback to expired cache on fetch failure.

**Custom typeface from SVG geometry**:
[`typeface-aquaticat`](package/typeface/aquaticat/) parses a master glyph strip SVG,
expands stroked outlines into filled contours using polygon offset math,
assembles an OpenType font via opentype.js,
and converts to WOFF2 through fonttools.

**Inference canary (paused)**:
[`inference-canary`](package-paused/dev-script/inference-canary/) runs five
code-generation probes against LLM models in parallel,
each executing inside a locked-down Podman container (no network,
read-only filesystem,
256 MB memory,
15 s timeout) and scored across correctness,
lint quality (oxlint),
and type safety (tsc),
with statistical threshold detection (mean - 2*stddev) flagging model degradation.

## Initial setup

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
Java,
Bun and Pants.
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
choose `macos-arm64`;
the `0.3.0-alpha.7` lock has Linux rows only,
and the `macos-arm64` row arrives with the next `chromapm` release that carries its archive.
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
Put that folder on `PATH` for the checkout's tools.
In an existing checkout,
run the following command to install the locked versions.

```sh
pants --no-pantsd run //:chromapm.install -- --frozen-lockfile
```

The task selects the newest complete local installation at or above the locked version.
If it needs a download,
it verifies the archive against the lock before installing it.
`bootstrap` and `prepare:android` also run the install task.

Then install dependencies and build all packages in two steps,
because the build starts package tools from `node_modules/.bin`,
and load the checkout's environment variables before Pants runs the build:

```sh
pants --no-pantsd export-codegen //:prepare.pnpm
export PATH="$PWD/node_modules/.bin:$PWD/.cache/chromapm-bin:$PATH"
# bash; in fish run: ./node_modules/.bin/launcher shell --shell fish | source
eval "$(./node_modules/.bin/launcher shell --shell bash)"
pants --no-pantsd run //:prepareAndBuild
```

The build's Android,
Kotlin and Rust tasks read `ANDROID_HOME`,
`JAVA_HOME` and `RUSTUP_TOOLCHAIN` from that environment.

That install writes the environment launcher's pnpm shim at `node_modules/.bin/launcher`.
From the checkout root,
run one program with the checkout's computed `PATH` and variables through it:

```sh
./node_modules/.bin/launcher exec -- node --version
```

A shell that puts `node_modules/.bin` on `PATH` may run `launcher exec -- <program>`.
A systemd user unit names the checkout in `WorkingDirectory` and starts the launcher with `node` by name,
which systemd resolves in its fixed search path:

```ini
[Service]
WorkingDirectory=/path/to/Monochromatic
ExecStart=node /path/to/Monochromatic/package/environment/launcher/bundle/node/bin.mjs exec -- pants --version
```

[The launcher README](package/environment/launcher/README.md) explains each form.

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

`install`,
`list`,
`update` and `outdated` each have a `:global` task.
Use `--global` or `-g` with the executable for the same scope.
[The command reference](package/chromapm/cli/README.md) describes the archive checks,
installation routes and cleanup previews.

## Essential commands

All builds and tasks use Pants over the committed `BUILD` files.
From the checkout root,
run one program with the checkout's computed `PATH` and variables through the environment launcher:
`./node_modules/.bin/launcher exec -- <program>`.
Load them into the current shell before the bare `pants` commands below with
`eval "$(./node_modules/.bin/launcher shell --shell bash)"`
(or `./node_modules/.bin/launcher shell --shell fish | source` in fish).
A systemd user unit sets `WorkingDirectory` to the checkout and starts its own Node on the launcher bundle,
as shown in the [launcher README](package/environment/launcher/README.md).
Never invoke raw tools (`tsrs`,
`tsdown`,
`bun test`,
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

# Lint all files (oxlint, dprint, markdown, rust, detekt)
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
pants --no-pantsd export-codegen //package/done/app:build
```

## Project structure

```text
package/
  agent-harness-shared/     Shared agent-harness plugin logic (session discovery,
                              usage projection, shell-command analysis)
  build-tool/               Build tooling (CSS processor)
  claude-code-plugin/       Claude Code plugins and hooks (guardrail, statusline,
                              bash-output-filter, claude-spawn)
  cli/                      CLI tools (mvm, vmsync, terminal-exec, fy, rgffplay,
                              markdown-lint, mutation-test, unused-export,
                              WireGuard helpers, forbidden-strings scanner,
                              nested Wayland compositor)
  config/                   Shared configurations (cosign, dotfiles, dprint, oxlint,
                              rolldown, tofu, typescript, lfs-r2-worker)
  desktop-app/              Desktop applications (GTK4/Qt/Electron file managers,
                              Slint terminal, Electron infrastructure)
  dev-script/               Developer utilities (file-enforcer, catalog-tighten,
                              deps-cube, page-weight, vm-builder, watch-restart)
  figma/                    Figma and Penpot tooling (kiwi parser, to-penpot converter)
  fuzz/                     Coverage-guided fuzzing harnesses (forbidden-strings)
  git-policy/               Policy-aware git wrapper (native Rust executable) and its fuzz sidecar
  intellij-plugin/          IntelliJ plugins (islands-black theme)
  kwin/                     KWin scripting (key-helper script and service)
  learning/                 Learning exercises (rust)
  linter/                   Custom linters (unified Rust/Markdown linter, Kotlin linter)
  mcp/                      Model Context Protocol servers (stdio framework, mvm)
  module/                   Core TypeScript libraries (logger, test harness, observable,
                              memoize, css/jsonc/toml editing, image diff, kv-store)
  music-player/             Folder-based player (Slint desktop and Kotlin Android,
                              shared Rust libraries for peak measurement, heading layout and desktop Search)
  ownership-marker/         Ownership boundary markers (foreign-borrowed)
  oxlint-plugin/            Custom Oxlint plugins (tsdoc, no-restricted-syntax,
                              stylistic, prefer-readonly-parameter-type, test-import)
  pi-plugin/                Pi coding-agent plugins (advisor, guardrail, statusline,
                              spawn)
  pi-shared/                Shared Pi plugin logic (model selection, model review)
  rolldown-plugin/          Rolldown/tsdown plugins (import-attributes)
  runtime-error/            Runtime error reproductions (bun)
  rust-module/              Rust libraries (forbidden-regex, jsonc-edit)
  search-fetch/             Web search and page fetch (core, mcp, pi-plugin, dsh-plugin)
  shim/                     API-compatible dependency shims
  ssg/                      Static site generator for aquati.cat
  stub/                     Dependency blocklist stubs
  test-fixture/             Test fixtures for CSS imports, oxlint rules, and toml-edit
  typeface/                 Custom fonts (aquaticat geometric typeface)
  webapp-productivity/      Productivity apps (done, doodle widget, rss, wc)
package-paused/             Paused packages (inference-canary, monochromatic stylesheet,
                              webapp-forge, webapp-search, webapp-edu, hall-monitor,
                              editord)
package-deprecated/         Deprecated packages retained for reference
```

## Technical stack

- **Task runner**:
  [Pants](doc/runbook/pants.md) over the committed `BUILD` files,
  with Node inline scripts for cross-platform task logic,
  and the environment launcher (`package/environment/launcher`) for the checkout's `PATH` and variables
- **Toolchain manager** [chromapm](package/chromapm/cli/README.md) manages the project plan,
  locked tool versions,
  per-worktree links and account-wide installations.
- **Runtime**:
  [Node.js](https://nodejs.org/) for TypeScript task and CLI execution.
  Bun stays installed only for explicit Bun islands,
  such as the runtime-error fixtures.
- **Package manager**:
  [pnpm](https://pnpm.io/) workspaces with catalog dependency management and isolated node_modules
- **Bundler**:
  [tsdown](https://tsdown.dev/) (Rolldown-based)
- **Languages**:
  TypeScript 7 with `tsrs` for type checking;
  Rust on the nightly toolchain as standalone crates without a root Cargo workspace
  (see [`doc/decision/no-root-cargo-workspace.md`](doc/decision/no-root-cargo-workspace.md));
  Kotlin on Gradle for the Android app,
  IntelliJ plugin,
  and Kotlin linter
- **Linters**:
  Oxlint (with custom JS plugins for TSDoc and restricted syntax),
  the in-repo pluggable Rust linter plus Clippy,
  detekt,
  Harper (prose)
- **Formatter**:
  dprint (orchestrates all formatters including oxlint auto-fix)
- **Testing**:
  `@monochromatic-dev/test-harness-core` unit files executed through Pants targets,
  Playwright in Podman for browser and e2e tests,
  `cargo-fuzz` for coverage-guided fuzzing
- **HTTP framework**:
  [h3](https://h3.dev/) for server applications
- **Desktop UI**:
  GTK4,
  Slint,
  and Electron
- **Infrastructure**:
  OpenTofu,
  Hetzner Cloud,
  Caddy,
  Podman

## Platform support

Development targets Linux (Fedora).
Use WSL2 on Windows:
some tools (e.g. Zellij) have no native Windows support.
Apple silicon Macs use `chromapm` once the lock carries a `macos-arm64` row;
no Intel Mac is supported (`doc/decision/no-intel-mac.md`).

## License

[LGPL-3.0-or-later](LICENSE) for code,
with root package metadata also declaring
[CC-BY-SA-4.0](LICENSES/CC-BY-SA-4.0.txt) for shareable documentation and content.
