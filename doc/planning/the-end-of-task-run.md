# The end of `task-run`

Status:
plan,
written 2026-12-18T10:53:27-05:00 by the Pi session on branch
`docs/the-plan-for-the-end-of-task-run`.
No package changed.
No other-vendor review has read this page.

## What this page finishes

The owner decided on 2026-12-16 that Pants owns the tasks
([the decision](../decision/pants-takes-over-the-tasks-and-agents-use-task-run-until-then.md)).
The owner wrote on 2026-12-18:
"task-run must be completely removed for Pants migration to be done."

The checked-out tree has the generator's output for 101 packages missing.
The command
`node package/monorepo-task/pants-build/src/generate.ts --check --all`
exits 1 and reports 101 missing `BUILD` files and one differing
`sandbox-deps.json`.
The other generated files are committed.
This page lists every package that still runs through the task CLI,
every place that starts or names it,
and the order that removes it.

## Pants facts used by every route

Pants 2.33.2 runs here with `pants.backend.experimental.adhoc` enabled and a
`workspace` environment in `pants.toml` pointing at `//:workspace`.
The checked reference pages and fields are:

- [`adhoc_tool`][adhoc-tool]:
  `runnable`,
  `args`,
  `environment`,
  `cache_scope`,
  `execution_dependencies`,
  `runnable_dependencies`,
  `extra_env_vars`,
  `output_files`,
  `output_directories`,
  `root_output_directory`,
  `workspace_invalidation_sources`,
  `tags`,
  `timeout` and `workdir`.
- [`system_binary`][system-binary]:
  `binary_name`,
  `extra_search_paths`,
  `fingerprint` and `fingerprint_args`,
  checked with `pants help system_binary`.
- [`experimental_workspace_environment`][workspace-env]:
  processes run inside the repository instead of the execution sandbox;
  Pants makes the target responsible for reproducibility and a changed
  checkout file can retrigger the target.
- [`docker_environment`][docker-env]:
  `image` and `platform`,
  with the environment selected by name in
  `[environments-preview.names]`.
- [`environments`][environments]:
  `environment=` selects a named environment or `__local_workspace__`.
- [`run` goal][run-goal]:
  `pants run [args]` runs a runnable target;
  `--run-args` and the words
  after `--` pass arguments to that target,
  checked with `pants help run`.
- [`advanced target selection`][advanced-selection]:
  `--changed-since`,
  `--changed-dependents`,
  `--spec-files`,
  `--tag` and `--filter-tag-regex`.

`pants.backend.shell` is not enabled,
so `shell_command` and
`run_shell_command` are not routes in this tree.
A host tool is wrapped as a `system_binary` target and a task body is an
`adhoc_tool` with a `runnable` target,
an `args` list and,
where the task
reads the checkout,
`environment="workspace"`.

## Packages still on `task-run`, grouped by why

The generator's check reports 101 packages without a committed `BUILD` file.
Each package appears once,
in the first reason group that kept it.
A package with more reasons names them in its bullet.
The two `monorepo-task` packages that are not the CLI itself are in the
Migration tooling itself group with the CLI they serve.
The reasons come from the committed generator README for the packages it
names,
and from the package's `mise.toml` and `task.ts` task definitions for
the packages it does not name.

### Starts a container

Route for this group:
keep the task as an `adhoc_tool` with `environment="workspace"` and
`cache_scope="session"`,
declare the container runtime and helper programs
as `system_binary` targets in `runnable_dependencies`,
name their binaries
in `binary_name`,
and copy `PATH`,
`HOME`,
`XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS` with `extra_env_vars` when the runtime reads them.
Declare checkout inputs with `execution_dependencies` and set `timeout` longer
than the measured task time.
A task that only needs a containerized toolchain,
with no host socket or
checkout write,
may instead set `environment` to a `docker_environment` whose
`image` and `platform` are pinned;
Podman tasks stay in the `workspace`
environment until a Docker-compatible socket is probed.
The route uses [`adhoc_tool`][adhoc-tool] fields `environment`,
`cache_scope`,
`runnable_dependencies`,
`runnable`,
`args`,
`extra_env_vars`,
`execution_dependencies` and `timeout`,
[`system_binary`][system-binary] fields `binary_name`,
`extra_search_paths`,
`fingerprint` and `fingerprint_args`,
and the [`experimental_workspace_environment`][workspace-env] and
[`docker_environment`][docker-env] pages.

- `package/config/opensnitch-ebpf-module-rebuild`:
  `control:container` runs the hook and program in a capped container against
  stand-in headers.
- `package/config/pnpr`:
  `build:image` and `start:image` start podman containers;
  `check:config` and `publish:dry-run` also read every workspace package manifest.
- `package/dependency-catalog/cli-tighten.matrix`:
  `test:matrix` starts podman containers and needs the network;
  `test:unit` reads a sibling `cli-tighten` file under the `/repo` container mount path.
- `package/env-local-json/core`:
  `test:container` runs the reader matrix in Ubuntu as root and non-root.
- `package/forbidden-strings/cli`:
  `lint:clippy:container`,
  `test:container`,
  `test:release:container`,
  the guard and mutation containers run in bounded snapshots;
  `verify:markdown` uses the installed CommonMark HTML pipeline and the release tasks use the
  network.
- `package/forbidden-strings/cli.fuzz`:
  `lint:clippy:container` and `smoke:embedding:container` start podman
  containers.
- `package/forbidden-strings/core`:
  `test:mutation:image`,
  `test:mutation:snapshot` and `test:mutation` build
  and use podman mutation containers;
  the release tasks use the network.
- `package/git-policy/cli.fuzz`:
  `build` and `smoke` build and run AddressSanitizer targets in mount-free
  bounded containers.
- `package/ide/app`:
  the image,
  build,
  test,
  clippy,
  inspect and stress tasks run in bounded
  containers;
  `install`,
  `run`,
  `test:native` and the compositor tasks also
  use the home folder,
  GPU,
  display or nested Wayland session.
- `package/jsonc-edit/core-ts`:
  `test:mutation` starts a podman container through the mutation-test CLI;
  the other compared tasks match.
- `package/linter/monochromatic-lint`:
  `test:container`,
  `lint:container`,
  `test:layout:container`,
  the mutation tasks and the processor snapshots use mount-free bounded
  containers;
  `test:host` needs `cargo-dylint`,
  the `rustc-dev` nightly and
  a warm cargo cache;
  the release tasks use the network.
- `package/linter/monochromatic-lint.fuzz`:
  `build` and `smoke` start podman containers.
- `package/music-player/desktop-app`:
  `image`,
  `image:windows-gnu`,
  `build:container`,
  `lint:clippy:container`,
  `test:container`,
  `test:alpine`,
  `verify:container`,
  `build:windows-gnu`,
  `test:windows-gnu`,
  `gen:icons` and `sign:windows` use podman;
  `test:e2e` starts the nested compositor,
  PipeWire and the app;
  `run`,
  `mcp`,
  notices,
  fixtures,
  screenshots and Slint lint call host tools or credentials.
- `package/mutation-test/cli`:
  `test:integration` runs the built CLI against the fixture package in real
  podman containers.
- `package/search-shadow/cli`:
  `test:container` installs the tools the host lacks in a bounded podman
  container and checks each shadow against the real tool;
  the release tasks
  use the network.
- `package/terminal/app`:
  the image,
  container build,
  container clippy and container test tasks use
  podman;
  `mcp`,
  `screenshot`,
  `lint:slint` and `run` use the host display,
  `slint-viewer`,
  home install and runtime libraries.
- `package/test-harness/core`:
  `test:browser` starts `podman run` with the Playwright image;
  other compared tasks match.
- `package/toml-edit/core`:
  `test:mutation` starts a podman container through the mutation-test CLI;
  `test:unit` also reads sibling `package/test-fixture/toml-edit/src`
  fixtures the sandbox does not hold.
- `package/upstream-fork/conf`:
  `test:container` and `test:mutation` start podman containers.
- `package/upstream-fork/deepmerge-ts.fuzz`:
  its fuzz,
  mutation,
  recall and surface tasks start podman containers.
- `package/upstream-fork/make-asynchronous`,
  `package/upstream-fork/matcher`,
  `package/upstream-fork/p-limit`,
  `package/upstream-fork/p-map`,
  `package/upstream-fork/p-memoize`,
  `package/upstream-fork/pify` and
  `package/upstream-fork/quick-lru`:
  each task set's `test:mutation` starts a podman container through the
  mutation-test CLI.
- `package/zfs/request-to-openzfs-kernel-device.fuzz`:
  `build` and `smoke` build and run the instrumented target in a 2 GiB,
  2 CPU bounded container.

### Starts or reaches a VM, rented machine or privileged host environment

Route for this group:
keep these targets in `environment="workspace"` with `cache_scope="session"`
so Pants never replays a VM,
container or network-namespace run from the
store.
Use `system_binary` targets for the VM,
container and network programs,
copy the needed tool and secret variable names with `extra_env_vars`,
declare repository inputs with `execution_dependencies`,
and raise `timeout`.
Mark billed or live targets with `tags=["manual"]` and select or exclude
them with `--tag` or `--filter-tag-regex`;
do not put a billed target in an
ordinary comparison.
The route uses [`adhoc_tool`][adhoc-tool] fields `environment`,
`cache_scope`,
`runnable`,
`runnable_dependencies`,
`extra_env_vars`,
`execution_dependencies`,
`tags` and `timeout`,
[`system_binary`][system-binary] fields `binary_name`,
`fingerprint` and `fingerprint_args`,
the [`experimental_workspace_environment`][workspace-env] page,
and [`advanced target selection`][advanced-selection] options `--tag` and
`--filter-tag-regex`.

- `package/firewall/ivpn-ipv6-rule-repair`:
  `control:real-ip6tables` runs inside a network namespace in a capped
  container;
  `check` reads the host's IPv6 routes and `check:installed` reads
  the installed unit and timer.
- `package/git-policy/cli`:
  the native container tasks,
  disposable user-manager containers,
  mutation systemd units,
  btrfs host controls,
  ZFS and btrfs guest end-to-end tasks,
  rented-machine tasks and release API tasks use privileged host,
  VM and network features;
  several tasks also forward arguments after `--`.
- `package/mvm/cli`:
  the two live billed provisioning tasks use root SOPS secrets,
  and `run` and `scan:branch` start host programs;
  the `run-commit` backend also writes
  a `task-run` launcher on a rented machine.
- `package/vm-builder/cli`:
  `run` and `image:build` build a container image,
  `import` puts a qcow2 disk
  into libvirt,
  and `push` sends the image to a registry and signs it.
- `package/vmsync/cli`:
  `test:e2e` creates VMs and requires KVM.
- `package/wg/cli-quicker`:
  `test:integration:bypass`,
  `block`,
  `route` and `lifecycle` use root
  network namespaces,
  user namespaces,
  the real `nft`,
  `ip`,
  `bash` and `sh`;
  `watcher-readiness` uses a container without a system manager.
- `package/wg/cli-quicker-exempt`:
  `test:functional` and `test:functional:protocols` run privileged
  disposable-cgroup persistence and protocol coverage.
- `package/zfs/request-to-openzfs-kernel-device`:
  `build:gate-image`,
  `test:guest-ownership` and `e2e` run the guest recipe
  with a disposable guest provider.

### Starts a browser, emulator, GUI or nested Wayland session

Route for this group:
run the task as an `adhoc_tool` in `environment="workspace"` with
`cache_scope="session"`;
the workspace environment has the display and
session sockets the sandbox lacks,
and its caching caveat applies.
Copy `WAYLAND_DISPLAY`,
`DISPLAY`,
`XDG_RUNTIME_DIR`,
`DBUS_SESSION_BUS_ADDRESS`,
`ANDROID_HOME` and `ANDROID_SERIAL` with
`extra_env_vars` only where the task reads them;
wrap `agent-browser`,
`adb`,
`emulator`,
`slint-viewer`,
`magick`,
`ffmpeg`,
`avifenc`,
`ffplay` and the
other host programs as `system_binary` targets with `fingerprint` and
`fingerprint_args`;
declare task scripts and fixtures with
`execution_dependencies`;
put the working directory in `workdir` and size
`timeout`.
A browser or emulator test that needs no host display socket may instead use
a `docker_environment` with a pinned `image` and `platform`.
The route uses [`adhoc_tool`][adhoc-tool] fields `environment`,
`cache_scope`,
`extra_env_vars`,
`runnable_dependencies`,
`execution_dependencies`,
`workdir` and `timeout`,
[`system_binary`][system-binary] fields `binary_name`,
`fingerprint` and `fingerprint_args`,
the [`experimental_workspace_environment`][workspace-env] page,
and the [`docker_environment`][docker-env] page for the container alternative.

- `package/browser-selector/desktop-app`:
  `test:wayland` drives the picker inside the nested Wayland compositor with
  a delayed color-scheme portal;
  `install` and `uninstall` write a per-user
  desktop entry under the home folder and call `gio` and
  `update-desktop-database`;
  `lint` calls `desktop-file-validate`.
- `package/electron-infra/app-counter`:
  `test:wayland` starts the nested Wayland compositor and Electron.
- `package/file-manager/app`:
  `run` builds and runs the GUI on native Wayland with `GDK_BACKEND=wayland`.
- `package/file-manager/variant-electron`:
  `test:wayland` starts the nested Wayland compositor and Electron.
- `package/file-manager/variant-gtk-sticky`:
  `test:wayland` drives the app inside the repository compositor and asserts
  sticky-layout state;
  `run` opens the GUI on native Wayland.
- `package/file-manager/variant-qt`:
  `run` builds and runs the GUI on native Wayland when the session is
  Wayland.
- `package/music-player/android-app`:
  Gradle and the JDK build the app with the Android SDK and NDK;
  `install`,
  `run:release`,
  `test:instrumented` and `test:instrumented:device` use a
  connected device or emulator through `adb`.
- `package/music-player/desktop-e2e`:
  `run` starts the nested Wayland compositor,
  PipeWire and the desktop app
  and calls host `magick`,
  `wl-paste` and `systemctl --user`.
- `package/music-player/design`:
  `test:offline-pages:render` renders every design page in the headless
  browser `agent-browser`;
  the other tasks validate captured images and
  metadata.
- `package/music-player/readme-gallery`:
  `library` calls host `ffmpeg`;
  `capture:android` starts the Android
  emulator and adb;
  `capture:desktop` starts the nested Wayland compositor
  and PipeWire;
  `avif` calls host `avifenc` and `ssimulacra2`;
  `gallery` runs the capture tasks.
- `package/nested-wayland-session/cli`:
  the compositor and private-bus inspect tasks use the nested Wayland
  session,
  screenshots,
  a Slint client and headless GPU paths;
  build,
  lint,
  test and package fall back to a podman container when host libraries are
  absent;
  `run` accepts socket,
  size,
  color-scheme and child arguments.
- `package/ssg/aquati.cat`:
  `test:sweep` and `test:sweep:control` start Caddy and `agent-browser`;
  `test:caddy-block` and `dev:serve` start Caddy;
  the publish tasks need
  cloud credentials;
  `audit:weight` forwards arguments after `--`.

### Uses another host tool or host state

Route for this group:
run the task as an `adhoc_tool` in `environment="workspace"` with
`cache_scope="session"`;
add a `system_binary` target for each host program,
with `fingerprint` and `fingerprint_args`,
and copy the variables it reads
(`HOME`,
`PATH`,
XDG folders,
session bus or toolchain paths) with
`extra_env_vars`.
Declare repository files and scripts with `execution_dependencies`;
use `workdir` for the task folder and `timeout` for long runs.
Install or state-changing targets carry `tags=["manual"]` so ordinary checks
do not write outside disposable fixtures.
The route uses [`adhoc_tool`][adhoc-tool] fields `environment`,
`cache_scope`,
`runnable`,
`args`,
`runnable_dependencies`,
`extra_env_vars`,
`execution_dependencies`,
`workdir`,
`tags` and `timeout`,
[`system_binary`][system-binary] fields `binary_name`,
`extra_search_paths`,
`fingerprint` and `fingerprint_args`,
and the [`experimental_workspace_environment`][workspace-env] page.

- `package/claude-cpu-cap/daemon`:
  `install` writes `~/.local/share/claude-cpu-cap/daemon` and runs its start
  check;
  `check:installed-unit` reads `~/.config/systemd/user/claude-cpu-watch.service`.
- `package/codex-plugin/bash-limit`:
  `test:host` verifies the installed Codex hook boundary with a local
  deterministic provider;
  `docs:render` and `docs:render:background` call
  `pandoc` over repository records.
- `package/done/app` and `package/done/variant-postcss`:
  `dev`,
  `dev:llama`,
  `dev:site` and `serve:site` start `llama-server` or the
  site server.
- `package/garage-file-sync/linux-client`:
  `install` writes and `check:installed` reads `~/.config`.
- `package/hardware-error/watch`:
  `check:installed-unit` reads
  `~/.config/systemd/user/hardware-error-watch.service` and runs
  `systemctl --user show`;
  `since-boot` reads the host's live tree.
- `package/kwin/key-helper`:
  `install` calls `kwriteconfig6` and writes `~/.config` and autostart;
  `run` and `run:dev` start the daemon.
- `package/linter/kotlin`:
  `gradlew` and the JDK build,
  test,
  lint and detekt the Kotlin sources;
  `publish:bundle`,
  `verify:publication` and `verify:central` sign with
  Maven Central credentials and resolve from the network.
- `package/mutation-test/cli-cargo-mutants`:
  `campaign:parallel` starts one capped systemd user unit per file and
  `campaign:gate-slot` uses the shared slot limiter;
  the campaign runs host
  `cargo-mutants` and forwards options after `--`.
- `package/pi-plugin/advisor`:
  `verify:host` starts a real Pi runtime.
- `package/pi-plugin/ask-user-question`:
  `verify:terminal` and `verify:terminal:run` start the default terminal.
- `package/pi-plugin/goal` and `package/pi-plugin/guardrail`:
  `verify:pi-runtime` starts the Pi runtime.
- `package/pi-plugin/model-retirement`:
  `verify:host` starts Pi and `read:installed-catalog` reads an installed
  catalog.
- `package/pi-plugin/neuralwatt`:
  `install:global` writes the global Pi installation and its default-limit
  tasks read the live listing;
  `generate:listing-recording` writes gitignored files in the dependency package.
- `package/pi-plugin/openai-fast`:
  `verify:live`,
  `verify:installed` and `install:global` use live provider
  answers,
  the installed copy and the global installation.
- `package/pi-plugin/qwen-token-plan-individual`:
  `verify:host` starts Pi and `install:global` writes the global install;
  the build also lacks generated listing facts in a fresh copy.
- `package/pi-plugin/rate-limit-fallback`:
  `verify:quota-deadline` starts a real Pi or the default terminal.
- `package/pi-shared/subagent-driver`:
  its tasks start and stop Pi runs in systemd user units,
  list process and
  unit state,
  handle worktrees,
  write briefs and read remote machine
  listings;
  several tasks pass path arguments after `--`.
- `package/plasma/systemtray-two-rows`:
  `install` and `uninstall` call `qdbus6` against plasmashell and write
  `~/.local/share/plasma/plasmoids`.
- `package/repository-link/check`:
  `install:outside-repository` copies built binaries to a data folder
  outside the repository;
  the tests spawn the built binaries.
- `package/rgffplay/cli`:
  `run` starts the player and `test:unit` spawns the built binary against
  host `rg` and a stand-in `ffplay`.
- `package/runtime-error/bun`:
  the `run:*` tasks start the Bun runtime and several crash or hang;
  the lint tasks match.
- `package/terminal-exec/cli`:
  `install` writes the built launcher into `~/.local/bin` or updates an
  existing copy;
  the tests use disposable terminal stand-ins.

### Live network, external service or non-deterministic output

Route for this group:
split a live fetch or generation target from its deterministic consumers.
Run the fetch as an `adhoc_tool` in `environment="workspace"` with
`cache_scope="session"`,
or in a sandbox that captures outputs with
`output_files`,
`output_directories` and `root_output_directory`;
consumers take the generated target through `execution_dependencies`.
Never cache a live or timestamped result with `cache_scope="success"`.
Name checkout files read by a workspace task in
`workspace_invalidation_sources`.
The route uses [`adhoc_tool`][adhoc-tool] fields `environment`,
`cache_scope`,
`output_files`,
`output_directories`,
`root_output_directory`,
`execution_dependencies` and `workspace_invalidation_sources`,
and the [`experimental_workspace_environment`][workspace-env] page's
reproducibility note.

- `package/agent-harness-shared/neuralwatt-listing`:
  `generate:listing-recording` reads the live listing into gitignored
  `src/generated`;
  two copies fetch at different instants,
  and transient `.writing` files in a workspace run make Pants raise
  `InvalidFieldException`.
- `package/agent-harness-shared/qwen-token-plan-individual-listing`:
  `build:generate` writes gitignored
  `src/generated/pi-owned-model-facts.ts`;
  fresh copies lack the facts for
  later lint and test tasks,
  the build and test tasks hit the timeout,
  and the shared Oxlint config output differs.
- `package/browserslist/core-rust`:
  `test:live` fetches registry and Mozilla data;
  `update` rewrites the root
  `browserslist-data.lock.json` and regenerates;
  `conformance:regenerate` uses podman and the network;
  `release` and `release:wait` use GitHub and
  crates.io.
- `package/cloudflare-worker/rand`:
  `deploy` and `deploy:dry-run` start Wrangler;
  `deploy` needs a Cloudflare
  login.
- `package/config/tofu`:
  `test:hosts-resolver:network` writes the gitignored
  `src/cache_resolved_hosts.json` from live DNS answers,
  which differ between
  the compared copies.
- `package/crate-release/cli`:
  `release`,
  `release:wait`,
  `release:run`,
  `release:push` and `release:wait:commit` call GitHub and crates.io APIs,
  push signed commits
  through the GraphQL API and wait for workflow runs.
- `package/dsh-plugin/neuralwatt`:
  `build:js:node` and `watch:build:js:node` depend on the live listing
  generation read,
  which differs between copies and writes into the
  dependency package.
- `package/dsh-plugin/qwen-token-plan-individual`:
  `build:js:node` fails in a fresh copy without generated listing facts,
  and `lint` differs in the shared Oxlint config files because `lint:types` fails
  before the sibling `lint:oxlint` writes the config under Pants.
- `package/typeface/aquaticat`:
  `build` and `build:font` run opentype.js and stamp `head.created` and
  `head.modified` from the current time,
  so the OTF and WOFF2 bytes differ;
  `buildAndLint:types` runs the font build too.

### Pants sandbox lacks declared inputs or rejects checkout writes

Route for this group:
give every file the task reads an `execution_dependencies` entry pointing at
a file or package source target,
or add the workspace dependency edge so the
sandbox carries it.
Tasks that need Git metadata or that write into the checkout run in
`environment="workspace"` with `cache_scope="session"` and name their inputs
in `workspace_invalidation_sources`.
A corpus writer either captures the corpus with `output_directories` and
`root_output_directory` in a session-scoped target,
or moves the corpus to a
scratch path outside the checkout.
The route uses [`adhoc_tool`][adhoc-tool] fields `execution_dependencies`,
`environment`,
`cache_scope`,
`output_directories`,
`output_files`,
`root_output_directory` and `workspace_invalidation_sources`,
and the [`experimental_workspace_environment`][workspace-env] page.

- `package/config/oxlint`:
  `test:unit` reads `package/kwin/key-helper/README.md`,
  which the package
  manifest does not declare and the sandbox does not hold.
- `package/forbidden-strings/core.fuzz`:
  `smoke` is a workspace Cargo fuzz script that writes new `corpus/` files
  into the checkout,
  so Pants retries `Filesystem changed during run` until
  the deadline.
- `package/fs-path/core`:
  `test:unit` walks up from `src` to a Git repository root;
  the sandbox omits
  `.git`,
  so Pants exits 1 with `RootNotFoundError` while the old runner
  exits 0.
- `package/jsonc-edit/core-rust.fuzz`:
  `smoke` writes `corpus/` into the checkout in the workspace environment;
  `run` also needs the `{{ target }}` build-time variable.
- `package/jsonc-edit/core-ts.conformance`:
  `test:shared-fixtures` reads
  `package/jsonc-edit/core-rust/fixtures/jsonc-conformance.json` outside its
  package without a declared workspace dependency,
  so the sandbox fails with
  `ENOENT`.
- `package/oxlint-plugin/prefer-readonly-parameter-type`:
  `test:semantic-bridge-host` reads files of the sibling
  `package/test-fixture/oxlint-no-restricted-syntax` package,
  which the package manifest does not declare.
- `package/pi-plugin/cost-dismissal`:
  `test:unit` reads
  `package/claude-code-plugin/source/src/handler/cost-dismissal/shadow-record.ts`
  and `shadow-log-trim.ts`,
  which `package.json` does not declare.
- `package/pnpm-override/stub-throwing`:
  `test:unit` reads `.pnpmfile.policies.json` and
  `doc/dependency-blocklist.md` at the repository root,
  which the package
  manifest does not declare.
- `package/toml-edit/core.conformance`:
  `test:conformance` builds the runtime package through
  `package/monorepo-task/cli/src/run.ts`,
  which its `package.json` does not
  declare;
  the sandbox stops with `MODULE_NOT_FOUND`.
- `package/toml-edit/core.fuzz`:
  property test files read shared fixtures outside the package,
  which the sandbox lacks,
  and fail with
  `fc.constantFrom expects at least one parameter`.
- `package/xml-edit/core-rust.fuzz`:
  `smoke` writes `corpus/` into the checkout in the workspace environment;
  `run` also needs the `{{ target }}` build-time variable.

### Task shape Pants cannot express yet

Route for this group:
replace shell text and forwarded arguments with a Pants target whose
`runnable` is a `system_binary` or other runnable target and whose fixed
arguments are in `args`;
set the working directory with `workdir` instead of
a shell `cd`,
and put repository-relative paths through `workdir` and
`execution_dependencies`.
Use Pants target selection (`--changed-since`,
`--changed-dependents` and `--spec-files`) for caller-selected path sets,
and use the `run` goal with
`--run-args` or words after `--` only where the target is runnable at run
time;
an `adhoc_tool` has a static `args` list,
so dynamic arguments become
a runnable `system_binary` invocation or separate targets.
A task body that calls `mise run` with forwarded arguments becomes a Pants
dependency when its arguments are fixed and a runnable invocation when they
are not.
The route uses [`adhoc_tool`][adhoc-tool] fields `runnable`,
`args`,
`workdir` and `execution_dependencies`,
[`advanced target selection`][advanced-selection]
options `--changed-since`,
`--changed-dependents`,
`--spec-files`,
`--tag` and `--filter-tag-regex`,
and the [`run` goal][run-goal] options
`--run-args` and pass-through words after `--`.

- `package/caught-value/core`:
  `test:unit` forwards test file paths to
  `package/test-harness/core:test:unit` after `--`,
  which the generator marks
  unsupported,
  and `buildAndTest` exits 1 under Pants and 0 under the old
  runner because its build dependency is missing.

### Test or tool fails before the runner matters

Route for this group:
fix the failing test,
fixture or missing tool first,
then compare the package
under Pants.
A missing host tool becomes a `system_binary` target with `binary_name` and
`extra_env_vars` when its path must be copied;
a missing environment variable
becomes an `extra_env_vars` entry;
no runner option exempts a test that fails
under both runners.
The route uses [`adhoc_tool`][adhoc-tool] fields `environment` and
`extra_env_vars`,
and [`system_binary`][system-binary] fields `binary_name`,
`extra_search_paths`,
`fingerprint` and `fingerprint_args`.

- `package/container-limit/core`:
  `test:unit` fails under both runners because
  `src/container-start-sites.unit.test.ts` expects 179 ledger entries with
  one duplicate and misses 11 tracked files naming podman or docker.
- `package/music-player/truepeak-core`:
  `bench:cache` differs in exit status only (old runner 100,
  Pants 1),
  with both arms panicking at `src/cache_tests.rs` because `CACHE_BENCH_DIR` is
  unset;
  its other tasks match.
- `package/search-fetch/core`:
  `test:unit` fails under both runners because the guest lacks `sops` and
  `age`.
- `package/test-harness/core-expect`:
  `test:unit` fails under both runners on the two-size timing harness's
  `base thread CPU time timing 0 ms` floor,
  and `buildAndTest` exits 1 under
  the old runner and 0 under Pants in fresh copies.

### Comparison timed out or costs too much

Route for this group:
run the comparison on the host instead of the sized comparison container and
raise the `adhoc_tool` `timeout` longer than the comparison deadline;
keep the target in `environment="workspace"` with `cache_scope="session"` so the
benchmark is timed afresh.
The route uses [`adhoc_tool`][adhoc-tool] fields `environment`,
`cache_scope` and `timeout`,
and the [`experimental_workspace_environment`][workspace-env]
page.

- `package/forbidden-strings/core.bench`:
  its comparison did not complete in the sized container;
  the `run` benchmark finished in the old runner arm and exceeded the 300 second
  comparison deadline in the Pants arm.

### Migration tooling itself

Route for this group:
`package/monorepo-task/core-exec` and `package/monorepo-task/pants-build`
are migrated after their own callers and workflows no longer use the old
runner.
Their generator and check tasks are plain Node entry points,
so `adhoc_tool` with `runnable` a `system_binary` for `node`,
`args`,
`workdir`,
`environment="workspace"` for writers and `cache_scope="session"` where they
write.
`package/monorepo-task/pants-build` drops its `compare:runners` task and
comparison module because one arm starts `task-run`;
the remaining unit
tests keep the generator and comparison logic covered without that arm.
`package/monorepo-task/cli` is deleted,
not migrated.
The route uses [`adhoc_tool`][adhoc-tool] fields `runnable`,
`args`,
`workdir`,
`environment`,
`cache_scope`,
`execution_dependencies` and `workspace_invalidation_sources`,
[`system_binary`][system-binary] fields `binary_name` and `fingerprint_args`,
and the [`experimental_workspace_environment`][workspace-env] page.

- `package/monorepo-task/cli`:
  the `task-run` program and its package,
  deleted by the last step.
- `package/monorepo-task/core-exec`:
  the CI push-check programs and their tests spawn or parse `task-run`
  lines,
  and the mirror test loads `task.ts`;
  they move after the workflows
  switch and before the CLI is deleted.
- `package/monorepo-task/pants-build`:
  the generator emits the Pants targets,
  but `compare:runners`,
  its tests,
  `mise.toml` and `README.md` name and start `task-run`;
  remove that arm
  after the last package comparison.

## Every place that starts or names `task-run`

Counted on 2026-12-18 with:
`rg --hidden --count-matches --fixed-strings 'task-run' .`
excluding `.git`,
`node_modules`,
`target`,
`dist`,
`.pants.d` and `.cache`.
Excluding this page,
the whole tree holds 194 files and 754 matches.
The inventory scope (`.github`,
`.agents/skills`,
`AGENTS.md`,
`CLAUDE.md`,
`doc/handover`,
`package`,
`mise.toml`,
`task.ts`,
`BUILD`,
`chromapm.plan.jsonc`,
`chromapm.lock.json` and `package-paused`) holds
128 files and 422 matches.
That inventory scope includes `doc/handover` and `package-paused`;
the final live-scope check is narrower and is defined in step 29.
Raw matches include the substring `task-run` inside `install-task-run.ts` and
`task-runner-guard.ts`;
the groups in this section separate those from places
that start or name the CLI.

### GitHub workflows and actions

Nine files and 39 matches.

- `.github/actions/task-cli-setup/action.yml` (5):
  exposes `task-run` on `PATH` with a bash shim and a `.cmd` shim.
- `.github/workflows/site-publish.yml` (11):
  starts `task-run` for build,
  manifest,
  caddy-block,
  sweep,
  aws,
  fastly and verify tasks;
  comments also name the CLI and its setup action.
- `.github/workflows/npm-publish.yml` (6):
  starts `task-run` for build,
  test:unit,
  pack,
  inspect:tarballs,
  smoke:tarballs and publish.
- `.github/workflows/ide-release.yml` (5):
  starts `task-run` for terminal and ide image:release,
  bundle,
  inspect tasks.
- `.github/workflows/push-checks.yml` (5):
  starts `task-run` for prepare:pnpm,
  container-limit test:unit,
  bash-poke test:tui and core-exec test:tsrs-filter.
- `.github/workflows/music-player-release.yml` (3):
  starts `task-run prepare:android` and names it in comments and an error.
- `.github/workflows/pnpr-publish.yml` (2):
  starts `task-run` for publish and publish:dry-run.
- `.github/workflows/npm-release.yml` (1):
  starts `task-run changeset:version`.
- `.github/workflows/kotlin-linter-publish.yml` (1):
  starts `task-run //package/linter/kotlin:verify:publication`.
- Other workflows use `.github/actions/task-cli-setup` for Node and pnpm even
  when they do not name `task-run`;
  the setup action stays for Node and
  pnpm,
  loses its shim and gains Pants.
  Those callers are
  `cargo-publish.yml`,
  `crate-release.yml` and the music-player actions.

### Rules and skills

- `AGENTS.md` (3) and its generated mirror `CLAUDE.md` (3):
  rule `CM3` names `task-run` for package tasks,
  `CM5` names `task-run //package/<path>:<task>`,
  and `CM6` names
  `task-run //package/<path>:lint:types`.
  The request named rules `CM3` and
  `CM5`;
  `CM6` also names the CLI and is updated in the same step.
- `.agents/skills/testing-practices/SKILL.md` (1):
  names `task-run //package/<path>:<task>` for a package's own task.
  Its generated mirrors `.claude/skills` and `.factory/skills` are ignored and
  regenerated by `file-enforcer write`.

### Agent briefs and handovers

Eight files under `doc/handover` and 40 matches.

- `doc/handover/slint-ide-0x.md` (13).
- `doc/handover/cli-git-rust-implementation.md` (8):
  includes the live section "The way to task-run and to Pants".
- `doc/handover/mise-free-ci-migration.md` (8).
- `doc/handover/catalog-specifier-policy.md` (5).
- `doc/handover/generic-category-elimination.md` (2).
- `doc/handover/task-slice-plan-revision.md` (2).
- `doc/handover/container-limits-everywhere.md` (1).
- `doc/handover/tmp-audit-1810.md` (1).

Some are dated records of past runs;
the live instruction in
`cli-git-rust-implementation.md` is updated and the rest is covered by the
open question about historical records.

### Package documents

Eighteen live package documents and 77 matches,
plus thirteen dated package
records and 36 matches.

Live documents:

- `package/monorepo-task/pants-build/README.md` (30).
- `package/monorepo-task/cli/README.md` (12),
  deleted with the package.
- `package/monorepo-task/core-exec/README.md` (6).
- `package/test-fixture/oxlint-no-restricted-syntax/README.md` (5).
- `package/fuzz/coverage-gate/README.md` (3).
- `package/config/pnpr/README.md` (2).
- `package/scratch/parent/README.md` (2).
- `package/test-fixture/oxlint-test-import/README.md` (2),
  and `package/test-fixture/oxlint-test-import/case/src-entry/README.md` (2),
  `case/asset-dist/README.md` (2),
  `case/buildless/README.md` (2),
  `case/electron/README.md` (2),
  `case/standard/README.md` (2).
- `package/claude-code-plugin/guardrail/README.md` (1).
- `package/claude-cpu-cap/daemon/README.md` (1).
- `package/config/rolldown/README.md` (1).
- `package/file-enforcer/cli/README.md` (1).
- `package/mvm/cli/README.md` (1).

Dated package records:

- `package/linter/monochromatic-lint/doc/dylint-driver-proposal-evidence-2026-11-28/`
  holds eight files with 27 matches:
  `gate-read/review.md` (5),
  `gate-read-second-2026-11-28/probe-records-and-sources-quoted.txt` (11),
  `gate-read-second-2026-11-28/review.md` (2),
  `ci/ci-run-41274002049-static-step-excerpt.txt` (2),
  `scripts/quotations.tsv` (1),
  `gate-read-third-2026-11-28/review.md` (3),
  `gate-read-fourth-2026-11-28/probes/probe-11-first-screen-labels-against-evidence.txt`
  (2),
  and `linter/monochromatic-lint/doc/second-pass-reads-of-released-versions.md`
  (1);
  that last file is outside the evidence folder.
- `package/ssg/aquati.cat/DESIGN.site-update-of-2026-12.md` (4),
  `RESEARCH.merging-site-publish-jobs-without-sharing-credentials-2026-12-06.md`
  (2),
  `TODO.site-update-decisions-and-open-questions.md` (1) and
  `HANDOVER.first-publish-setup-and-publish.md` (1).
- `package/chromapm/cli/doc/second-pass-read-of-0.2.7-alpha.42-of-2026-12-07.md`
  (1).

### Root configuration and generated files

Three files and six matches.

- `BUILD` (2):
  contains `package/monorepo-task/cli/src/install-task-run.ts` in
  two inline root task bodies,
  inside the legacy-name list;
  regenerated from the root source.
- `chromapm.plan.jsonc` (3):
  names the installer in the node postinstall,
  a comment about the launcher and the Pants decision record path.
- `chromapm.lock.json` (1):
  records the installer in the node postinstall
  arguments;
  regenerated from the plan.

### `mise.toml` files

Three files and three matches.

- `mise.toml` (1):
  line 1775 names `package/monorepo-task/cli/src/install-task-run.ts`
  in the legacy-name carrier list.
- `package/monorepo-task/pants-build/mise.toml` (1):
  the `compare:runners` description names `task-run`.
- `package-paused/translation-repair/source-scan/mise.toml` (1):
  names `src/task-runner-guard-reach.unit.test.ts`,
  a substring of another program
  name and not the CLI.

### `task.ts` files

Six files and 11 matches name `task-run`;
the tree holds 201 `task.ts` files:
167 outside `package-paused` (the root `task.ts` included) and 34 under
`package-paused`.

- `package/ssg/aquati.cat/task.ts` (5).
- `package/git-policy/cli/task.ts` (2).
- `package/container-limit/core/task.ts` (1).
- `package/fuzz/coverage-gate/task.ts` (1).
- `package/monorepo-task/cli/task.ts` (1).
- `package/monorepo-task/pants-build/task.ts` (1).

### Scripts and source files

Fifty-one files and 179 matches.

- `package/monorepo-task/core-exec` (27 files,
  54 matches):
  CI push-check programs,
  workflow action helpers and their tests parse,
  spawn or stand in for `task-run`.
- `package/monorepo-task/pants-build` (2 files,
  43 matches):
  `src/compare.ts` (23) and `src/compare.unit.test.ts` (20) run the old
  runner arm.
- `package/monorepo-task/cli` (8 files,
  31 matches):
  `src/install-task-run.ts` (9),
  `src/task-run-launcher.ts` (7),
  `src/task-run-launcher.unit.test.ts` (8),
  `src/run.ts` (3),
  `src/mise-handover.unit.test.ts` (1),
  `src/task-execution.ts` (1),
  `package.json` (1) and `rolldown.node.config.ts` (1).
- `package/mvm/cli` (3 files,
  13 matches):
  `backend/beam/run-commit-toolchain.ts` (6),
  `backend/beam/run-commit-work-needs.ts` (4) and
  `run-commit.unit.test.ts` (3) write and parse the old launcher on rented
  machines.
- `package/ssg/aquati.cat` (2 files,
  11 matches):
  `publish/site-publish-sparse-checkout.unit.test.ts` (1) and
  `publish/site-publish-workflow-task-invocations.unit.test.ts` (10) assert
  workflow calls through the old runner.
- `package/terminal/app` (3 files,
  8 matches):
  `tasks_for_compiling_the_app.ts` (4),
  `tasks_for_running_in_the_container.ts` (3) and
  `tasks_for_running_the_terminal.ts` (1) call `task-run` and print
  `task-run` hints.
- `package/ide/app/task.data.ts` (1 file,
  7 matches):
  the lint task body
  starts `task-run` subtasks and an error names the task CLI.
- `package/music-player/desktop-app/src/task_definition_tests.rs` (1 file,
  5 matches):
  checks the task-run mirror `task.ts`.
- `package/linter/monochromatic-lint/fixtures/music-player-release.yml`
  (1 file,
  3 matches):
  a workflow fixture that mirrors the release workflow
  calls.
- `package/config/pnpr` (2 files,
  3 matches):
  `src/build-plan.ts` (1) and `src/publish-steps.ts` (2) log or describe
  `task-run` commands.
- `package/claude-cpu-cap/daemon/src/pantsd-idle-stop.ts` (1 file,
  1 match):
  names the Pants decision record whose filename includes `task-run`.

### Paused package and historical records

- `package-paused` has fifteen files and 25 matches,
  including the `source-scan/mise.toml` also counted in the `mise.toml` files group;
  all are the substring `task-runner-guard`,
  not the CLI.
- `doc/planning` (28 files,
  184 matches),
  `doc/audit` (18 files,
  71),
  `doc/decision` (3 files,
  33),
  `doc/research` (4 files,
  5),
  `doc/troubleshooting` (9 files, 32) and `doc/runbook` (4 files, 7) are
  historical and planning records,
  not live call sites.

## Order of steps

Every step ends with a commit of its explicit paths before the next step
starts.
The package steps use this check sequence before committing a package's
`BUILD`:

- Build the package when its tasks need a built tree:
  `task-run //package/<path>:build`.
- Compare under both runners:
  `task-run //package/monorepo-task/pants-build:compare:runners -- --package <path>`.
  The report must end
  `compare <path>: <count> compared, <unsupported> unsupported, 0 mismatched`.
  An unsupported line is accepted only for a watch task or a task with a
  recorded open decision.
  Live billed,
  cloud publish and state-changing tasks are not run in this
  comparison;
  the steps before that package's step route its commands and the
  open questions record how they are proved.
- Check the generated file:
  `node package/monorepo-task/pants-build/src/generate.ts --check --package <path>`
  exits 0 and prints
  `Pants BUILD files match the generator (<count> files)`.
- Commit the package `BUILD` file with explicit path.

1.  Make the generator express the `Task shape Pants cannot express yet`
    group's task shapes and cut over
    `package/caught-value/core`.
    Change `package/monorepo-task/pants-build` planning and rendering so a
    task body with forwarded arguments,
    shell syntax,
    a relative command or
    a `{{ target }}` placeholder emits a Pants target instead of an
    unsupported sentence;
    route `test:unit` through Pants target selection
    and add the missing build dependency for `buildAndTest`.
    Check:
    `task-run //package/monorepo-task/pants-build:build`,
    `task-run //package/monorepo-task/pants-build:test:unit`,
    `task-run //package/monorepo-task/pants-build:lint:types`,
    `task-run //package/monorepo-task/pants-build:lint:oxlint` all pass,
    the generator report no longer lists `mise run with forwarded arguments` or
    `shell syntax that cannot become an argv list` for this package,
    and the package check passes for `package/caught-value/core`.
    Commit the generator source,
    tests and `package/caught-value/core/BUILD`.
2.  Declare missing inputs and cut over
    `package/config/oxlint`,
    `package/oxlint-plugin/prefer-readonly-parameter-type`,
    `package/pnpm-override/stub-throwing` and
    `package/pi-plugin/cost-dismissal`.
    Add the sibling README,
    policy files,
    blocklist and `source` handler
    files to `execution_dependencies` or the owning workspace source
    targets,
    then run the package check for each package and commit the four
    `BUILD` files.
    Check:
    the package check prints `0 mismatched` for each package,
    and `generate.ts --check --package <path>` exits 0 for each.
3.  Fix conformance and fuzz fixture inputs and cut over
    `package/jsonc-edit/core-ts.conformance`,
    `package/toml-edit/core.conformance` and
    `package/toml-edit/core.fuzz`.
    Declare the shared fixture files as execution inputs;
    replace the `package/monorepo-task/cli/src/run.ts` call in
    `toml-edit/core.conformance` with a direct Node entry or Pants target
    dependency and declare it;
    run the check for each package and commit the
    three `BUILD` files.
    Check:
    each comparison prints `0 mismatched`,
    the conformance check
    reaches `toml-test` and exits as the old runner did,
    and the generator
    check exits 0 for each.
4.  Fix the Git-root and corpus-writer packages and cut over
    `package/fs-path/core`,
    `package/forbidden-strings/core.fuzz`,
    `package/jsonc-edit/core-rust.fuzz` and
    `package/xml-edit/core-rust.fuzz`.
    Run `fs-path/core` in `environment="workspace"` with session scope so the
    Git root is present;
    give each corpus writer a declared output directory
    in a session-scoped sandbox target or move its corpus to a scratch path
    outside the checkout;
    replace `{{ target }}` with per-target arguments.
    Run the check for each package and commit the four `BUILD` files.
    Check:
    each comparison prints `0 mismatched`,
    no `Filesystem changed during run` retry remains,
    and the generator check
    exits 0 for each.
5.  Route host state and desktop-service packages and cut over
    `package/claude-cpu-cap/daemon`,
    `package/hardware-error/watch`,
    `package/garage-file-sync/linux-client`,
    `package/plasma/systemtray-two-rows`,
    `package/kwin/key-helper`,
    `package/terminal-exec/cli`,
    `package/repository-link/check` and
    `package/mutation-test/cli-cargo-mutants`.
    Use the host-tool route,
    mark install and state-writing targets
    `tags=["manual"]`,
    and prove the installed-state reads against
    disposable home folders in the comparison.
    Run the package check for each package and commit the eight `BUILD`
    files.
    Check:
    each comparison prints `0 mismatched` for the tasks it runs,
    the manual tags appear in the generated targets,
    and the generator check
    exits 0 for each.
6.  Route the Pi runtime and terminal plugins and cut over
    `package/pi-plugin/advisor`,
    `package/pi-plugin/ask-user-question`,
    `package/pi-plugin/goal`,
    `package/pi-plugin/guardrail`,
    `package/pi-plugin/model-retirement`,
    `package/pi-plugin/neuralwatt`,
    `package/pi-plugin/openai-fast`,
    `package/pi-plugin/qwen-token-plan-individual` and
    `package/pi-plugin/rate-limit-fallback`.
    Use the host-tool route with `system_binary` targets for the Pi runtime,
    terminal and provider tools,
    copy the needed environment names with
    `extra_env_vars`,
    and tag live or install targets `manual`.
    Run the package check for each package and commit the nine `BUILD`
    files.
    Check:
    each comparison prints `0 mismatched` for its deterministic
    tasks,
    the live and install targets are tagged manual,
    and the generator
    check exits 0 for each.
7.  Route the remaining host-tool packages and cut over
    `package/codex-plugin/bash-limit`,
    `package/linter/kotlin`,
    `package/rgffplay/cli` and
    `package/runtime-error/bun`.
    Wrap `pandoc`,
    `gradlew` through a `system_binary` shell or `node`,
    `rg`,
    `ffplay` and the Bun runtime as `system_binary` targets;
    declare project docs,
    Gradle files and bin entries as execution inputs;
    copy `JAVA_HOME` and `PATH` with `extra_env_vars`;
    tag publish and live
    targets manual.
    Run the package check for each package and commit the four `BUILD`
    files.
    Check:
    each comparison prints `0 mismatched` for the deterministic
    tasks,
    `docs:render` and `test:host` match,
    and the generator check exits
    0 for each.
8.  Route the development servers and the subagent driver and cut over
    `package/done/app`,
    `package/done/variant-postcss` and
    `package/pi-shared/subagent-driver`.
    Use the host-tool route with `system_binary` targets for the server,
    systemd user-unit and Pi programs;
    declare brief and worktree inputs;
    mark unit-starting and machine-listing targets manual or session-scoped;
    convert forwarded path arguments to `--changed-since` or runnable
    `pants run` invocations.
    Run the package check for each package and commit the three `BUILD`
    files.
    Check:
    each comparison prints `0 mismatched` for deterministic tasks,
    server startup is not replayed from the store,
    and the generator check
    exits 0 for each.
9.  Route the first browser,
    GUI and nested-Wayland batch and cut over
    `package/browser-selector/desktop-app`,
    `package/electron-infra/app-counter`,
    `package/file-manager/app`,
    `package/file-manager/variant-electron`,
    `package/file-manager/variant-gtk-sticky` and
    `package/file-manager/variant-qt`.
    Use the browser and GUI route:
    workspace environment,
    session scope,
    display and portal variables in `extra_env_vars`,
    `system_binary` targets for `desktop-file-validate`,
    `gio`,
    `update-desktop-database` and the
    Cargo/Electron tools,
    and disposable home folders for install checks.
    Run the package check for each package and commit the six `BUILD` files.
    Check:
    each comparison prints `0 mismatched`,
    `test:wayland` starts the
    repository compositor and matches,
    and the generator check exits 0 for
    each.
10. Route the second browser,
    emulator and media batch and cut over
    `package/music-player/android-app`,
    `package/music-player/design`,
    `package/music-player/desktop-e2e`,
    `package/music-player/readme-gallery`,
    `package/nested-wayland-session/cli` and
    `package/ssg/aquati.cat`.
    Use `system_binary` targets for `gradlew`,
    `adb`,
    `emulator`,
    `agent-browser`,
    `magick`,
    `ffmpeg`,
    `avifenc`,
    `ssimulacra2`,
    Caddy and Slint tools;
    copy `ANDROID_HOME`,
    `JAVA_HOME`,
    `WAYLAND_DISPLAY`,
    `XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS` only where read;
    route `ssg/aquati.cat`'s forwarded arguments through Pants target selection or
    `pants run`;
    tag cloud publish targets manual.
    Run the package check for each package and commit the six `BUILD` files.
    Check:
    each comparison prints `0 mismatched` for deterministic tasks,
    the cloud publish targets are manual,
    and the generator check exits 0 for
    each.
11. Route the scanner and linter container batch and cut over
    `package/forbidden-strings/cli`,
    `package/forbidden-strings/core`,
    `package/forbidden-strings/cli.fuzz`,
    `package/linter/monochromatic-lint`,
    `package/linter/monochromatic-lint.fuzz` and
    `package/jsonc-edit/core-ts`.
    Use the container route with `system_binary` for `podman` and the
    scanner/fuzzer tools,
    workspace session scope for tasks that read or
    write the checkout,
    and declare container input files;
    tag release targets manual.
    Run the package check for each package and commit the six `BUILD` files.
    Check:
    each comparison prints `0 mismatched` for deterministic tasks,
    container tasks write only inside their container or declared outputs,
    and the generator check exits 0 for each.
12. Route the remaining container configuration,
    test and tooling batch and
    cut over
    `package/toml-edit/core`,
    `package/test-harness/core`,
    `package/mutation-test/cli`,
    `package/config/opensnitch-ebpf-module-rebuild`,
    `package/config/pnpr`,
    `package/env-local-json/core` and
    `package/dependency-catalog/cli-tighten.matrix`.
    Use the container route;
    declare every workspace manifest or sibling
    file the config tasks read;
    prove `test:container` and matrix targets
    against disposable state.
    Run the package check for each package and commit the seven `BUILD`
    files.
    Check:
    each comparison prints `0 mismatched` for deterministic tasks and
    the generator check exits 0 for each.
13. Route the application container batch and cut over
    `package/ide/app`,
    `package/terminal/app`,
    `package/music-player/desktop-app` and
    `package/search-shadow/cli`.
    Use the container route for build,
    test,
    lint and inspect targets;
    use the GUI and host-tool route for `run`,
    `install`,
    `mcp`,
    `screenshot`,
    Slint lint and the nested compositor targets;
    mark release and credential
    targets manual;
    rewrite the package scripts' nested `task-run` calls
    only after the package comparison completes.
    Run the package check for each package and commit the four `BUILD`
    files.
    Check:
    each comparison prints `0 mismatched` for deterministic tasks,
    the release targets are manual,
    and the generator check exits 0 for each.
14. Route the first upstream-fork and ZFS container batch and cut over
    `package/upstream-fork/conf`,
    `package/upstream-fork/deepmerge-ts.fuzz` and
    `package/zfs/request-to-openzfs-kernel-device.fuzz`.
    Use the container route with a `system_binary` target for podman and the
    fuzzer or mutation tool;
    declare container inputs;
    tag container-only checks as needed.
    Run the package check for each package and commit the three `BUILD`
    files.
    Check:
    each comparison prints `0 mismatched` and the generator check
    exits 0 for each.
15. Route the upstream-fork mutation batch and cut over
    `package/upstream-fork/make-asynchronous`,
    `package/upstream-fork/matcher`,
    `package/upstream-fork/p-limit`,
    `package/upstream-fork/p-map`,
    `package/upstream-fork/p-memoize`,
    `package/upstream-fork/pify` and
    `package/upstream-fork/quick-lru`.
    Use the container route with a `system_binary` target for podman and the
    mutation-test CLI,
    declare package source inputs,
    and run `test:mutation` in a bounded container.
    Run the package check for each package and commit the seven `BUILD`
    files.
    Check:
    each comparison prints `0 mismatched` and the generator check
    exits 0 for each.
16. Route the privileged network and guest batch and cut over
    `package/firewall/ivpn-ipv6-rule-repair`,
    `package/wg/cli-quicker`,
    `package/wg/cli-quicker-exempt` and
    `package/zfs/request-to-openzfs-kernel-device`.
    Use the VM and privileged route with `system_binary` targets for podman,
    `ip`,
    `nft`,
    `bash`,
    `ip6tables` and the guest tools;
    copy the needed
    environment names;
    tag guest and provider targets manual;
    read the installed unit files from a disposable home fixture.
    Run the package check for each package and commit the four `BUILD` files.
    Check:
    each comparison prints `0 mismatched` for non-provider tasks,
    the guest targets are manual,
    and the generator check exits 0 for each.
17. Route the rented-machine batch and cut over
    `package/mvm/cli`,
    `package/vm-builder/cli` and
    `package/vmsync/cli`.
    Use the VM route,
    tag billed and provider targets manual,
    and replace the `run-commit` backend's `task-run` launcher and argument parsing with
    a Pants invocation on the rented machine;
    update its unit tests.
    Run the package check for each package and commit the three `BUILD`
    files.
    Check:
    each comparison prints `0 mismatched` for non-billed tasks,
    the two billed tasks remain manual and unrun,
    `rg --fixed-strings task-run package/mvm/cli/src` prints nothing,
    and the generator check exits 0 for each.
18. Route `package/git-policy/cli` and `package/git-policy/cli.fuzz` and cut
    them over.
    Use the VM and privileged route with `system_binary` targets for podman,
    the Cargo,
    Git,
    systemd-user and guest tools;
    tag billed,
    release and guest targets manual;
    declare host-control inputs;
    route forwarded arguments through Pants selection or runnable `pants run`.
    Run the package check for both packages and commit their two `BUILD`
    files.
    Check:
    each comparison prints `0 mismatched` for non-billed,
    non-release tasks;
    the manual targets are tagged;
    and the generator check exits 0 for
    both.
19. Route the nondeterministic and live-generation batch and cut over
    `package/agent-harness-shared/neuralwatt-listing`,
    `package/agent-harness-shared/qwen-token-plan-individual-listing`,
    `package/dsh-plugin/neuralwatt`,
    `package/dsh-plugin/qwen-token-plan-individual`,
    `package/config/tofu` and
    `package/typeface/aquaticat`.
    Use the live-network route:
    split each fetch or generation target from
    its consumers,
    give generated outputs a declared output directory or a
    session-scoped workspace target,
    remove the transient `.writing` file
    from the workspace run,
    and make the font build deterministic or accept
    a normalized comparison through an open answer.
    Run the package check for each package and commit the six `BUILD` files.
    Check:
    each comparison prints `0 mismatched` for deterministic tasks and
    the generator check exits 0 for each.
20. Route the external release and service batch and cut over
    `package/browserslist/core-rust`,
    `package/cloudflare-worker/rand` and
    `package/crate-release/cli`.
    Use the live-network route;
    tag deploy,
    release and wait targets manual;
    declare registry lock files and source inputs;
    never run login or publish
    tasks in the comparison.
    Run the package check for each package and commit the three `BUILD`
    files.
    Check:
    each comparison prints `0 mismatched` for deterministic tasks,
    the live tasks are manual,
    and the generator check exits 0 for each.
21. Fix the failing tests,
    missing tools and comparison cost and cut over
    `package/container-limit/core`,
    `package/music-player/truepeak-core`,
    `package/search-fetch/core`,
    `package/test-harness/core-expect` and
    `package/forbidden-strings/core.bench`.
    Update the container ledger,
    set or fix `CACHE_BENCH_DIR`,
    provide `sops` and `age` through `system_binary` targets,
    fix the timing floor
    and `buildAndTest` order,
    and compare the benchmark on the host with a
    raised `timeout`.
    Run the package check for each package and commit the five `BUILD`
    files.
    Check:
    the previously failing tests pass under both runners,
    the benchmark comparison prints `0 mismatched` on the host,
    and the generator check exits 0 for each.
22. Add Pants to the CI setup action and remove the `task-run` shim.
    Edit `.github/actions/task-cli-setup/action.yml` so it resolves Pants
    from the `pants` row of `chromapm.lock.json` (or the existing pinned
    archive row),
    puts the Pants binary on `PATH`,
    and drops the task-cli
    bin directory and both shims;
    keep its Node,
    pnpm and dependency-install
    steps.
    Check:
    a shell using the action's Pants path prints `pants --version`
    2.33.2,
    `rg --fixed-strings task-run .github/actions/task-cli-setup/action.yml`
    prints nothing,
    and `pants --no-pantsd export-codegen //package/logger/core:lint.types`
    passes.
    Commit the action file.
23. Rewrite the push-check programs and `push-checks.yml` to Pants and cut
    over `package/monorepo-task/core-exec`.
    Replace every `task-run` spawn and stand-in in
    `package/monorepo-task/core-exec/src` with Pants target invocations or
    direct Node programs,
    update its tests and the workflow parser tests,
    and switch `.github/workflows/push-checks.yml` lines for `prepare:pnpm`,
    container-limit,
    bash-poke and tsrs-filter to Pants or direct programs.
    Run the package check for `package/monorepo-task/core-exec` and commit
    its `BUILD` file plus the changed scripts,
    tests and workflow.
    Check:
    `rg --fixed-strings task-run .github/workflows/push-checks.yml package/monorepo-task/core-exec/src`
    prints nothing,
    `task-run //package/monorepo-task/core-exec:test:unit`,
    `:lint:types`,
    `:lint:oxlint` and `:buildAndTest` pass,
    and the comparison prints `0 mismatched`.
24. Rewrite the npm,
    site and pnpr publish workflows and tests.
    Switch `.github/workflows/npm-publish.yml`,
    `.github/workflows/npm-release.yml`,
    `.github/workflows/pnpr-publish.yml` and
    `.github/workflows/site-publish.yml` from `task-run` to Pants target
    invocations or direct programs,
    using `pants run` with `--run-args` or
    words after `--` on a runnable target where a task needs runtime
    arguments;
    update `package/ssg/aquati.cat/publish/site-publish-workflow-task-invocations.unit.test.ts`,
    `site-publish-sparse-checkout.unit.test.ts`,
    the `package/config/pnpr` comments and README,
    and any package tests that
    parse these workflows.
    Check:
    `rg --fixed-strings task-run` over those workflow files and test
    files prints nothing,
    the workflow invocation tests pass,
    and `pants --no-pantsd list //package/ssg/aquati.cat:: //package/config/pnpr::`
    names every substituted target.
    Commit the changed workflows,
    tests and package files.
25. Rewrite the IDE,
    Kotlin and music-player release workflows and fixtures.
    Switch `.github/workflows/ide-release.yml`,
    `.github/workflows/kotlin-linter-publish.yml` and
    `.github/workflows/music-player-release.yml` to Pants targets or direct
    programs;
    update `package/linter/monochromatic-lint/fixtures/music-player-release.yml`
    and its tests;
    update any remaining package docs that quote those
    workflow lines.
    Check:
    `rg --fixed-strings task-run` over those workflows and fixtures
    prints nothing,
    their parser tests pass,
    and `pants --no-pantsd list` on
    the named package addresses includes every target.
    Commit the changed workflows,
    fixture,
    tests and docs.
26. Remove the comparison arm from `package/monorepo-task/pants-build` and
    cut the package over.
    Generate `package/monorepo-task/pants-build/BUILD`,
    compare its build,
    test,
    lint,
    write and check tasks while excluding `compare:runners`,
    commit the `BUILD`,
    then delete `src/compare.ts`,
    `src/compare.unit.test.ts`,
    the `compare:runners` entries in its
    `mise.toml` and `task.ts`,
    and the comparison sections of its README;
    update exports and tests.
    Check:
    the first comparison prints `0 mismatched`;
    after the removal
    `rg --fixed-strings task-run package/monorepo-task/pants-build` prints
    nothing,
    its Pants unit tests and lint tasks pass,
    and `node package/monorepo-task/pants-build/src/generate.ts --check --all`
    prints `Pants BUILD files match the generator`.
    Commit the generator package and its `BUILD`.
27. Update rules,
    skills,
    live docs and the root configuration.
    Change `AGENTS.md` rules `CM3`,
    `CM5` and `CM6` to name Pants commands,
    and remove `task.ts` from `CM3`'s wording;
    regenerate `CLAUDE.md` and the
    skill mirrors with `file-enforcer write`,
    update `.agents/skills/testing-practices/SKILL.md`,
    the live package
    documents named in Package documents,
    the live section of
    `doc/handover/cli-git-rust-implementation.md`,
    the `mvm` backend
    comments,
    and the `package/config/pnpr` comments and log line that name
    `task-run`.
    Before the root changes,
    the landing command in `package/pi-shared/subagent-driver` must run its package checks through Pants:
    `src/checks-of-a-landing.ts` starts `task-run` for every check that names a package task,
    so removing `task-run` first would make every landing fail.
    In the root,
    remove the `install-task-run.ts` entry from `mise.toml`,
    remove the node postinstall block and launcher comment from
    `chromapm.plan.jsonc`,
    regenerate `chromapm.lock.json` with
    `mise run chromapm:install -- --lockfile-only --offline` (or its Pants
    target),
    and regenerate the root `BUILD` with the generator.
    Check:
    `rg --fixed-strings task-run` over `AGENTS.md`,
    `CLAUDE.md`,
    `.agents/skills/testing-practices/SKILL.md`,
    the live package documents,
    `package/config/pnpr` and `package/mvm/cli/src` prints nothing;
    `rg --fixed-strings 'install-task-run' mise.toml BUILD chromapm.plan.jsonc chromapm.lock.json`
    prints nothing (the Pants decision-record path in `chromapm.plan.jsonc`
    stays and names a historical record);
    `mise run chromapm:lock:check`
    exits 0;
    `mise run lint:agents-rules` exits 0;
    `pandoc --from=commonmark --to=html --output=/dev/null` exits 0 on each
    changed Markdown file;
    and `file-enforcer check` exits 0.
    Commit the changed files with explicit paths.
28. Delete every `task.ts` and the tests and configurations that read them.
    Delete the root `task.ts` and every package `task.ts` (201 files total,
    including the 34 under `package-paused`),
    and delete the dead task-run
    mirror helpers `package/ide/app/task.data.ts` and
    `package/terminal/app/tasks_for_*.ts`.
    Update every test and configuration that reads `task.ts`,
    found with:
    `rg -l --pcre2 '(?<![A-Za-z0-9_-])task\.ts(?![A-Za-z0-9_-])' . -g '!**/doc/**' -g '!package-paused/**'`.
    The known readers include
    `package/monorepo-task/core-exec/src/package-task-file-mirror.unit.test.ts`,
    `package/monorepo-task/core-exec/src/root-task-shared-shapes.unit.test.ts`,
    `package/monorepo-task/core-exec/src/package-build-and-lint-types-declarations.unit.test.ts`,
    `package/config/pnpr/src/build-plan.unit.test.ts`,
    `package/music-player/desktop-app/src/task_definition_tests.rs`,
    `package/music-player/desktop-app/src/test_modules.rs`,
    `package/linter/monochromatic-lint/src/task_file_tests.rs`,
    `package/linter/monochromatic-lint/bin/test-container.ts`,
    `package/terminal/app/bin/container-clippy-targets.test.ts`,
    `package/ide/app/bin/run-bounded.test.ts`,
    `package/ide/app/bin/task-scratch-root.test.ts`,
    `package/container-limit/core/src/container-start-sites.unit.test.ts`,
    `package/linter/kotlin/build.gradle.kts` and its Kotlin tests,
    the tsconfig file lists that include `task.ts`,
    the live package READMEs that name `task.ts`,
    the task bodies in `package/linter/monochromatic-lint/mise.toml` and
    `package/music-player/desktop-app/mise.toml` that read `task.ts`,
    and `package/forbidden-strings/cli/mise.toml` descriptions.
    Regenerate every `BUILD` file with
    `node package/monorepo-task/pants-build/src/generate.ts --all --write`,
    so no source,
    build-output or invalidation list names `task.ts`.
    Check:
    `rg --files -g 'task.ts' .` prints nothing;
    the rg command in this
    step lists only historical records and files owned by
    `package/monorepo-task/cli`;
    the affected package unit and lint tasks pass
    under Pants;
    `node package/monorepo-task/pants-build/src/generate.ts --all --check`
    prints `Pants BUILD files match the generator`;
    and `git status --short`
    is clean after the commit.
    Commit the deletion and updated tests with explicit paths.
29. Delete `package/monorepo-task/cli`,
    remove its remaining references and
    regenerate the lock and generated files.
    Delete `package/monorepo-task/cli`;
    remove `@monochromatic-dev/monorepo-task-cli` from
    `package/config/pnpr/config.yaml` and every workspace dependency;
    remove the `../../monorepo-task/cli/src/types.ts` entries from the four
    `tsconfig.json` files;
    delete the ignored `.cache/chromapm-bin/task-run`
    launcher files in the main checkout and its worktrees;
    update `package/monorepo-task/core-exec/src/music-player-release-selection.unit.test.ts`
    and any other test that reads a file under `package/monorepo-task/cli`.
    Regenerate `pnpm-lock.yaml` with the pinned pnpm
    (`--lockfile-only --offline`),
    regenerate `sandbox-deps.json` with
    `node package/monorepo-task/pants-build/src/generate.ts --write --sandbox-deps-only`,
    and regenerate every `BUILD` file with
    `node package/monorepo-task/pants-build/src/generate.ts --all --write`;
    inspect the lock diff and commit the generated files.
    Check:
    `rg --files -g 'task.ts' .` prints nothing;
    `rg --hidden --pcre2 '(?<![A-Za-z0-9_-])task-run(?![A-Za-z0-9_-])'`
    over the live scope prints nothing (the live scope is `.github`,
    `.agents/skills`,
    `AGENTS.md`,
    `CLAUDE.md`,
    `package` excluding `package/**/doc/**` and dated `DESIGN`/`RESEARCH`/`TODO`/`HANDOVER`
    records,
    `mise.toml`,
    `BUILD`,
    `chromapm.plan.jsonc` and `chromapm.lock.json`);
    `pants --no-pantsd export-codegen //package/monorepo-task/pants-build:check.builds`
    prints `Pants BUILD files match the generator`;
    `pants --no-pantsd export-codegen //package/monorepo-task/core-exec:test.unit` and
    `//package/monorepo-task/pants-build:test.unit` pass;
    `command -v task-run` prints nothing in a fresh shell;
    and `git status --short` is clean after the commit.
    Commit the deletion and regenerated files with explicit paths.

## Open questions

- Historical records and the paused package.
  `doc/decision`,
  `doc/audit`,
  `doc/planning`,
  `doc/research`,
  `doc/troubleshooting`,
  `doc/runbook`,
  dated handovers and dated package
  records still contain the string `task-run`,
  and `package-paused` names
  `task-runner-guard`.
  The plan leaves historical records and the paused package unchanged and
  checks the live scope defined in step 29 with a word-boundary match.
  An owner answer on whether history and the paused guard name stay decides
  whether those files are edited or renamed.
- Live billed,
  cloud and provider tasks.
  The plan compares only deterministic tasks and tags billed,
  release and provider targets manual.
  An owner decision authorizing one live run per backend,
  or a probe that
  compares the target's argv and environment without creating a resource,
  settles that those commands still match the old runner.
- Nondeterministic outputs.
  Live listings,
  the DNS cache,
  generated token-plan facts and font
  timestamps differ between two copies.
  A task owner's decision to pin them with a fixture and a fixed timestamp
  (for example a fixed date for the font build) or the owner's acceptance of
  a normalized comparison settles the cutover of those packages.
- Watch tasks.
  Pants ends a watch task at its `adhoc_tool` `timeout`;
  the existing waves
  already carry that notice.
  An owner decision on whether people keep `mise run` for watch tasks until
  Mise removal,
  or run them through a runnable `pants run` target with a
  long timeout,
  settles the long-lived case.
- Docker environments with Podman.
  The container route keeps Podman tasks in the workspace environment;
  a probe of a Docker-compatible Podman socket would decide whether any task
  should move to a `docker_environment` with `image` and `platform`.
- The future of `compare:runners`.
  The plan removes the comparison arm because it starts `task-run`.
  An owner choice to replace it with stored golden snapshots or to keep the
  behavior in unit tests settles whether anything replaces it after the last
  package cutover.
- Issue 1658,
  the build guard on unit tests that read built output.
  The owner answered "Hold until Pants (Recommended)" on 2026-11-10,
  and the guard in `package/monorepo-task/core-exec` reports the packages outside its
  list.
  Pants dependency edges that make build-before-test structural,
  plus a check that fails when a unit test reads built output without a declared
  build dependency,
  settle the guard and let the owner close the issue.

[adhoc-tool]: https://www.pantsbuild.org/2.33/reference/targets/adhoc_tool
[system-binary]: https://www.pantsbuild.org/2.33/reference/targets/system_binary
[workspace-env]: https://www.pantsbuild.org/2.33/reference/targets/experimental_workspace_environment
[docker-env]: https://www.pantsbuild.org/2.33/reference/targets/docker_environment
[environments]: https://www.pantsbuild.org/2.33/docs/using-pants/environments
[advanced-selection]: https://www.pantsbuild.org/2.33/docs/using-pants/advanced-target-selection
[run-goal]: https://www.pantsbuild.org/2.33/reference/goals/run
