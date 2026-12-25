# Test tasks that no workflow runs

A record of 2026-12-24,
kept as the investigating agent wrote it,
with home paths shortened and headings one level lower.
Written by a Pi run on the writer pool,
asked for by the Claude Code session "CI setup coverage and rule enforcement".
It read the task files and the workflows and started no test,
so it says what no workflow names,
not what passes.
What is done about it stands in
[the CI defect register](../handover/ci-defects-and-the-work-that-fixes-them.md).
Scratch files it names expire.

## The report

Read-only investigation of `~/Monochromatic` on `main` at commit `db1c209f438` (`2026-12-24T22:21:31-05:00`).
No test,
build,
Pants command,
or workflow was started.
Supporting files are under `~/temp/agent/ci-investigate-tests-that-run-nowhere-scratch/keep/`.

### 1. Counting method and controls

#### Inventory

- Tracked files:
  `git ls-files | wc -l` returned `55054`.
- Files whose basename is `BUILD`:
  `git ls-files '*BUILD' | grep -E '(^|/)BUILD$' | wc -l` returned `312`.
  This includes the root `BUILD` and 311 under `package/`.
  One further fixture,
  `package/mutation-test/cli-cargo-mutants/src/golden/fixtures/made-up-tasks.BUILD`,
  matched `*BUILD` but not basename `BUILD`.
- Parsed target blocks:
  `5078` blocks from those `312` files (`build-files-current.txt`,
  `targets.json`).
  Kinds:
  `4834 adhoc_tool`,
  `235 run_shell_command`,
  `4 shell_command`,
  `5 files`.
  `3894` blocks carried a `# task //...` comment.
- Test-ish candidates:
  `784` blocks with a target name matching `test*`,
  `fuzz*`,
  `conformance*`,
  `check*`,
  `bench*`,
  `verify*`,
  `smoke*`,
  `mutation*`,
  `inspect*`,
  `audit*`,
  `buildAndTest*`,
  or the root test,
  watch,
  validate,
  check,
  and page-weight targets (`candidates4.json`).

#### Coverage rule used

A candidate counts as run by a workflow when its address,
normalized from Pants `:`/`.` target spelling to `//<folder>:<name>`,
is reached from any of:

- task references in `.github/workflows/*.yml` and `.github/actions/*/action.yml`;
- the push-checks catalogue `ci-push-checks-catalogue.data.ts`,
  `ci-push-checks-drift-check-logic.ts`,
  and `ci-push-checks-android-app-tasks.ts`;
- the dynamic `package-tests` rule:
  every `package/<category>/<name>` folder with a non-Cargo `test.unit` (`ci-push-checks-package-tests-targets.ts`,
  `UNIT_TEST_TARGET = 'test.unit'`;
  `isPackageFolder` requires exactly three path parts in `ci-push-checks-per-package-record-state.ts`);
- the Rust tests check now on `main`:
  every Cargo folder with a `test` target,
  or a Cargo-only `test.unit`,
  minus `CRATE_TEST_EXEMPTIONS` and crates another catalogue check already runs (`ci-push-checks-rust-tests-targets.ts`,
  `ci-push-checks-rust-tests-other-checks.ts`,
  `ci-push-checks-rust-tests-exemptions.data.ts`);
- the `npm-publish.yml` dynamic run for its two choices,
  `fs-path/core` and `logger/core` (`npm-publish.yml:8-15`,
  `npm-package-test-runs.ts:229-252`);
- eight direct workflow invocations listed in `coverage4.mjs` (`async-prompt-speed.yml`,
  `site-publish.yml`,
  and the music-player action files);
- execution dependency closure from every reached address.

The model is static.
It does not prove that a selected workflow step runs its task;
it proves the task address is named or dynamically selected.
The repository already records one execution trap:
`pants export-codegen` on a `run_shell_command` target prints `No codegen files/targets matched` and exits 0 (`doc/handover/ci-defects-and-the-work-that-fixes-them.md:382-386`;
`ci-push-checks-package-tests-task.ts:30`).

#### Resulting counts

`coverage4.mjs` produced `460` candidate addresses reached by no workflow or workflow-driven program:

- `test`:
  182,
  of which 10 are empty-body wrappers depending on other test targets;
- `root`:
  5 (`//:watch:test:unit`,
  `//:watch:test`,
  `//:watch:buildAndTest`,
  `//:validate`,
  `//:page:weight`);
- `check`:
  15;
- `conformance`:
  1;
- `bench`:
  6;
- `fuzz`:
  24;
- `smoke`:
  8;
- `mutation`:
  33;
- `verify`:
  45;
- `buildAndTest`:
  93;
- `inspect`:
  47;
- `audit`: 1.

`core233` (the non-wrapper tests,
checks,
fuzz,
bench,
conformance,
root targets) is `233`;
the remaining `227` are wrappers,
inspections,
measurements,
and mutation/smoke/verify tasks listed below or in `keep/uncovered-all-460.txt`.

Separate status:

- Rust tests job:
  landed on `main` at merge `afe60043e3a` (`2026-12-24T21:46:33-05:00`,
  ancestor check exit 0).
  It covers `59` crate test targets in this model (`rustCovered` 63 includes four already covered elsewhere);
  `29` Cargo folders remain left out.
- Browser tests job:
  branch `feat/monorepo-task-core-exec-push-checks-run-the-browser-tests` is not on `main` (`git merge-base --is-ancestor 1fb4cb9bc8c HEAD` exit 1;
  job commit `9268a8213e8` also exit 1).
  Its worktree is at `f635a4c3ef2`,
  whose last commit deliberately breaks one `wc/app` browser test for failure-path testing.
  On `main`,
  only `npm-publish.yml` reaches `//:test:browser`,
  and only for its two package choices.

#### Controls

- Known covered task:
  `//package/container-limit/core:test.unit` is in `FAST_SUBSET_TASKS` with `alwaysRun: true` (`package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts:238-252`),
  and the workflow step runs `pants --no-pantsd export-codegen //package/container-limit/core:test.unit` (`.github/workflows/push-checks.yml:620-623`).
  The model marks it covered and it is absent from the 460.
- Known uncovered task:
  `//package/forbidden-strings/cli:test.scripts` (`package/forbidden-strings/cli/BUILD:39-45`,
  `timeout=900`) is absent from all workflows and catalogue task strings (`rg -n "forbidden-strings/cli:test.scripts|test:scripts" .github package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts` returned no match).
  The model marks it uncovered,
  and it heads section 2.

### 2. Every test task in no workflow

Conventions for the lists:

- Unless a full path is written,
  `BUILD:line` is the target's `BUILD` file in its package folder.
- "hosted" means a GitHub `ubuntu-latest` runner with the toolchains,
  packages,
  Podman,
  and network access the task declares. "No" means an undeclared host resource:
  an attached device,
  a parent Wayland session,
  a GPU render node,
  credentials,
  or a person.
- `duration none` means no measured duration was found in the `BUILD` file,
  package README,
  or `ci-push-checks-*-times.data.*`.
  Paths from `ci-push-checks-rust-tests-times.data.ts` are measured milliseconds from run `51689012866` (`2026-12-24`).

#### 2.1 Root targets (`BUILD`, repository root)

Shared:
all need the checkout and the Pants/Node toolchain.
`//:test`,
`//:test:packages`,
`//:test:e2e`,
and the browser variants are root `run_shell_command` targets,
so `pants export-codegen` would be a no-op if a workflow named them.

- `//:test` (`BUILD:993`,
  root `run_shell_command`):
  with no arguments delegates to `//:_test_step_3` (`BUILD:979`),
  which reaches `:test:packages`;
  with arguments runs `root-unit-test-discovery.ts`.
  Needs all package test targets,
  including Wayland,
  credential,
  device,
  and manual tasks.
  Hosted:
  no,
  because the closure includes every package `test`;
  duration none.
- `//:test:packages` (`BUILD:1002`,
  timeout 900,
  `FANOUT_TASK=test`):
  fan-out over every package `:test` target (`BUILD:1002` dependency list).
  Needs every package test environment.
  Hosted:
  no;
  duration none.
- `//:test:unit` (`BUILD:1018`,
  timeout 900):
  fan-out over every package `test.unit` target.
  The same suites run per changed package under `package-tests`;
  this root address runs nowhere.
  Hosted:
  yes,
  but duplicate;
  duration none.
- `//:test:e2e` (`BUILD:1043`,
  `manual`,
  root `run_shell_command`):
  root end-to-end runner using bounded Podman containers and the pnpm store mount (`BUILD:1043` script).
  Needs Podman,
  network image pull,
  and browser/e2e images.
  Hosted:
  conditional on Podman/network;
  duration none.
- `//:test:browser:chromium` (`BUILD:1053`),
  `//:test:browser:firefox` (`BUILD:1062`),
  `//:test:browser:webkit` (`BUILD:1071`):
  browser runner per engine,
  bounded Podman image.
  Need Podman,
  network,
  browser container.
  Hosted:
  conditional on Podman/network;
  duration none.
  `//:test:browser` itself is reached only by `npm-publish.yml` for `fs-path/core` and `logger/core`.
- `//:watch:test:unit` (`BUILD:1080`,
  root `run_shell_command`,
  accepts `--all` and `--archived`):
  local file watcher that matches `**/*.unit.test.ts`.
  Needs a developer session,
  not CI.
  Hosted:
  no;
  duration none.
- `//:watch:test` (`BUILD:1103`,
  accepts `--all` and `--archived`):
  local watcher for test targets.
  Hosted:
  no;
  duration none.
- `//:watch:buildAndTest` (`BUILD:1177`,
  timeout 86400):
  24-hour local build-and-test watcher.
  Hosted:
  no;
  duration none.
- `//:buildAndTest` (`BUILD:1140`):
  root `run_shell_command` depending on `:_buildAndTest_step_0` and `:_buildAndTest_step_1`,
  which build and then run `//:test`.
  Not a test itself;
  closure includes all tests.
  Hosted:
  no;
  duration none.
- `//:validate` (`BUILD:1633`,
  timeout 900):
  depends on `:_validate_step_2` (`BUILD:1617`),
  which depends on `:_validate_step_1`,
  `:_validate_step_0`,
  `:build`,
  and `:test`.
  Not a test itself;
  hosted:
  no;
  duration none.
- `//:check:files` (`BUILD:1958`,
  timeout 900):
  runs `//:file-enforcer check --outputs committed` (`BUILD:1958-1966`).
  Needs file-enforcer and the checkout.
  Hosted:
  yes,
  fits `quick`;
  duration none.
- `//:page:weight` (`BUILD:2106`,
  timeout 900):
  runs `package/page-weight/cli/src/index.ts` (measurement,
  not a test).
  Hosted:
  yes;
  duration none.

#### 2.2 Package test tasks

#### `package/agent-harness-shared`, `package/config`, and small root/duplicate cases

- `//package/config/tofu:test` (`BUILD:199`):
  wrapper around `_test_step_4` (`BUILD:184`) to `_test_step_3` (`BUILD:169`) to `_test_step_2` (`BUILD:154`) to `_test_step_1` (`BUILD:139`) to `_test_step_0`.
  Runs cached resolver,
  ASN-cache,
  and external-cache checks with fixture fetch overrides.
  Needs Node only;
  hosted yes;
  duration none.
- `//package/config/tofu:test:storagebox-resolver` (`BUILD:233`,
  timeout 900):
  fixture resolver check;
  Node only;
  hosted yes;
  duration none.
- `//package/config/tofu:test:storagebox-resolver:network` (`BUILD:250`):
  live hostname resolution with a forwarded `usage_host` argument and real network.
  Needs network and an explicit host;
  hosted conditional;
  duration none.
- `//package/config/tofu:test:hosts-resolver` (`BUILD:259`,
  timeout 900):
  fixture hostname resolver check;
  Node only;
  hosted yes;
  duration none.
- `//package/config/tofu:test:hosts-resolver:network` (`BUILD:276`):
  live resolver check with `usage_host` and network;
  hosted conditional;
  duration none.
- `//package/config/tofu:test:asn-cache` (`BUILD:285`,
  timeout 900):
  ASN cache atomicity and malformed-record check with mocked `fetch`;
  Node only;
  hosted yes;
  duration none.
- `//package/config/tofu:test:external-caches` (`BUILD:302`,
  timeout 900):
  external cache reader check with tracked cache fixtures;
  Node only;
  hosted yes;
  duration none.
- `//package/config/rolldown:test` (`BUILD:219`):
  empty-body alias to `:test.unit`,
  `:build_outputs` and sandbox dependencies;
  the suite is `test.unit`,
  already covered by `package-tests`;
  hosted yes;
  duration none.
- `//package/config/typescript:test` (`BUILD:70`):
  empty-body alias to `:test.unit`;
  covered via its `test.unit`;
  hosted yes;
  duration none.
- `//package/const/core:test` (`BUILD:219`):
  empty-body alias to `:test.unit`;
  covered via its `test.unit`;
  hosted yes;
  duration none.
- `//package/llm/llm-type:test` (`BUILD:219`):
  empty-body alias to `:test.unit`;
  covered via its `test.unit`;
  hosted yes;
  duration none.
- `//package/numeric-format/core:test` (`BUILD:219`):
  empty-body alias to `:test.unit`;
  covered via its `test.unit`;
  hosted yes;
  duration none.
- `//package/intellij-plugin/islands-black:test` (`BUILD:217`):
  empty-body alias whose `_test_step_1` (`BUILD:203`) runs `root-unit-test-discovery`;
  suite covered via `test.unit`;
  hosted yes;
  duration none.
- `//package/monorepo-task/core-exec:test` (`BUILD:304`):
  empty-body alias whose `_test_step_1` (`BUILD:289`) runs `root-unit-test-discovery`;
  suite covered via `test.unit`;
  hosted yes;
  duration none.
- `//package/monorepo-task/core-exec:test:ci-scan` (`BUILD:425`,
  timeout 900):
  scan rules and push-scope unit tests under `forbidden-strings-cli-scan-*`;
  needs built forbidden-strings CLI and Node/workspace env (`BUILD:425` env).
  Hosted yes;
  duration none.
- `//package/monorepo-task/core-exec:test:tsrs-failure` (`BUILD:441`,
  timeout 900):
  verifies `tsrs-filter` failure behavior through disposable compiler processes (`README.md:479`);
  needs sandbox setup and workspace outputs.
  Hosted yes;
  duration none.
- `//package/monorepo-task/pants-build:check:builds` (`BUILD:188`):
  runs `node src/generate.ts --check` and compares regenerated builds.
  Needs Node and checkout;
  hosted yes;
  duration none.
- `//package/config/pnpr:check:docs` (`BUILD:274`,
  timeout 900):
  Pandoc check of `README.md` with `--fail-if-warnings`;
  needs `//:pandoc`;
  hosted yes;
  duration none.
- `//package/config/lfs-r2-worker:check:markdown-urls` (`BUILD:432`,
  timeout 900):
  checks Markdown URLs against fixture responses;
  needs `//:rg` and Node;
  hosted yes (no live network in the listing);
  duration none.
- `//package/config/lfs-r2-worker:check:no-credential-in-git-config` (`BUILD:450`,
  timeout 900):
  inspects Git config for credentials;
  needs git and XDG/DBus env;
  hosted yes;
  duration none.
- `//package/claude-code-plugin/bash-output-filter:check:bundle` (`BUILD:68`,
  timeout 900):
  compares committed bundle against build output;
  Node and built bundle;
  hosted yes;
  duration none.
- `//package/pi-plugin/agent-settled-notification:check:bundle-imports` (`BUILD:54`,
  timeout 900):
  checks imports lodged in bundle;
  Node with sandbox setup;
  hosted yes;
  duration none.
- `//package/pi-plugin/neuralwatt:check:pi-default-limits` (`BUILD:267`,
  timeout 900):
  checks generated Pi default-limits file exists;
  Node;
  hosted yes;
  duration none.
- `//package/agent-harness-shared/neuralwatt-listing:check:listing-recording` (`BUILD:299`,
  timeout 900):
  checks generated listing recording exists;
  Node;
  hosted yes;
  duration none.
- `//package/agent-harness-shared/qwen-token-plan-individual-listing:check:generated` (`BUILD:67`,
  timeout 900):
  runs `generate-pi-owned-facts.ts --check` through sandbox setup;
  hosted yes;
  duration none.
- `//package/claude-cpu-cap/daemon:check:installed-unit` (`BUILD:250`,
  timeout 900):
  inspects installed user unit files;
  needs user XDG/DBus environment;
  hosted conditional (no user service);
  duration none.
- `//package/firewall/ivpn-ipv6-rule-repair:check` (`BUILD:249`,
  `manual`,
  timeout 900):
  runs `repair.ts --check` with real `ip`,
  `iptables`,
  `ip6tables`;
  needs network admin/root;
  hosted no;
  duration none.
- `//package/firewall/ivpn-ipv6-rule-repair:check:installed` (`BUILD:286`,
  `manual`,
  timeout 900):
  inspects installed unit and service;
  needs `systemctl`;
  hosted no;
  duration none.
- `//package/garage-file-sync/linux-client:check:installed` (`BUILD:106`,
  timeout 900):
  `install.ts --check` against installed user units;
  needs user XDG/systemd;
  hosted conditional;
  duration none.
- `//package/hardware-error/watch:check:installed-unit` (`BUILD:105`,
  timeout 900):
  inspects installed unit with `//:systemctl`;
  needs systemd;
  hosted conditional;
  duration none.

#### Browser, Wayland, and GUI tests

- `//package/browser-selector/desktop-app:test:wayland` (`BUILD:152`,
  timeout 900,
  env includes `WAYLAND_DISPLAY`,
  `DBUS_SESSION_BUS_ADDRESS`,
  `XDG_RUNTIME_DIR`):
  runs ignored `wayland_boundary` test;
  starts a private `dbus-daemon`,
  delays portal color-scheme answer,
  and launches the browser selector under `nested-wayland-session/cli` with `--headless` (`package/browser-selector/desktop-app/tests/wayland_boundary.rs:1-8,400-430`).
  Needs nested compositor release binary,
  Mesa EGL software or render node,
  dbus-daemon,
  GTK/GLib,
  and built app;
  hosted conditional after installing those,
  no parent `WAYLAND_DISPLAY` needed;
  duration none.
- `//package/electron-infra/app-counter:test` (`BUILD:462`):
  empty-body alias to `:_test_step_2` (`BUILD:448`),
  which depends on `:_test_step_1` (unit discovery) and `:test:wayland` (`BUILD:402`).
  `test.unit` is covered;
  the `test.wayland` closure needs nested compositor plus built Electron app and Mesa;
  hosted conditional;
  duration none.
- `//package/electron-infra/app-counter:test:wayland` (`BUILD:402`,
  timeout 900):
  `dist/tools/wayland-boundary-test.mjs`,
  launches app with `DISPLAY` unset,
  `XDG_SESSION_TYPE=wayland`,
  and nested compositor (`BUILD:402` env and deps).
  Needs Electron runtime libraries,
  Mesa,
  nested compositor;
  hosted conditional;
  duration none.
- `//package/file-manager/app:test:wayland` (`BUILD:109`,
  timeout 900):
  release nextest for `the_built_file_manager_opens_on_the_start_folder_and_quits` and `the_built_file_manager_ends_when_its_window_is_closed`,
  using the headless compositor test module.
  Needs GTK4 dev files,
  wayland-server/xkbcommon/libdrm,
  Mesa EGL software,
  dbus-daemon,
  and built file manager (`BUILD:109` env `XDG_RUNTIME_DIR`);
  hosted conditional after apt/Mesa;
  duration none.
- `//package/file-manager/variant-electron:test` (`BUILD:526`):
  empty-body alias to `:_test_step_2` (`BUILD:513`),
  which depends on unit discovery and `:test:wayland` (`BUILD:466`).
  Unit suite covered;
  Wayland part needs Electron app and nested compositor;
  hosted conditional;
  duration none.
- `//package/file-manager/variant-electron:test:wayland` (`BUILD:466`,
  timeout 900):
  Electron Wayland boundary script with display/session env (`BUILD:466`).
  Needs Electron runtime,
  Mesa,
  nested compositor;
  hosted conditional;
  duration none.
- `//package/file-manager/variant-gtk-sticky:test:wayland` (`BUILD:152`,
  timeout 900):
  ignored `sticky_layout_boundary`;
  starts the nested compositor itself with `--headless` (`tests/wayland_boundary.rs`).
  Needs the built app,
  the nested compositor and Mesa's software EGL;
  hosted conditional;
  duration none.
  Corrected on 2026-12-25:
  the record said "hosted no" for needing a parent Wayland session,
  from an assertion of `WAYLAND_DISPLAY` and an ignore note the test still had on 2026-12-24.
  The Rust tests check of `push-checks.yml` runs it on a hosted runner.
- `//package/nested-wayland-session/starting-a-program-in-a-test-rust:test:wayland` (`BUILD:234`,
  timeout 900,
  env `XDG_RUNTIME_DIR`):
  runs ignored `what_fails_in_the_headless_compositor` nextest tests;
  each program gets its own `HOME` and `XDG_RUNTIME_DIR` with `WAYLAND_DISPLAY` removed.
  Needs nested compositor and Mesa;
  hosted conditional;
  duration none.
- `//package/terminal/app:test:wayland` (`BUILD:409`,
  timeout 900,
  env `LIBCLANG_PATH`,
  `SLINT_ENABLE_EXPERIMENTAL_FEATURES=`,
  `XDG_RUNTIME_DIR`):
  ignored release tests for the built terminal starting its shell in a window and ending on close.
  Host path requires cargo,
  zig,
  pkg-config fontconfig/freetype2,
  Mesa EGL software,
  dbus-daemon;
  no container fallback (`BUILD:409` script).
  Hosted conditional after apt;
  duration none.
- `//package/terminal/app:test:bin` (`BUILD:24`,
  timeout 900):
  Node `--test` for `ghostty-offline-inputs.test.ts`,
  `clang-resource-directory.test.ts`,
  and `container-clippy-targets.test.ts`;
  needs Node and repo fixtures;
  hosted yes;
  duration none.
- `//package/test-harness/core:test:browser` (`BUILD:323`,
  `manual`):
  browser test harness path;
  needs Playwright/browser container;
  hosted conditional;
  duration none.

#### Container, remote-service, and host-process tests

- `//package/forbidden-strings/cli:test:scripts` (`BUILD:41`,
  timeout 900):
  Node `--test` over eight `bin/*.test.ts` files;
  needs Node;
  hosted yes;
  duration none.
- `//package/forbidden-strings/cli:test:release:container` (`BUILD:154`,
  `manual`,
  timeout 900):
  release-mode container snapshot test via `bin/test-container.ts`;
  needs Podman,
  base image build/network;
  hosted conditional;
  duration none.
- `//package/forbidden-strings/cli:test:guards:observe:container` (`BUILD:202`,
  timeout 900):
  observes exact guard failure causes on immutable guard images via `bin/observe-guards-container.ts`;
  needs Podman and image;
  hosted conditional;
  duration none.
- `//package/forbidden-strings/cli:test:guards:container` (`BUILD:249`,
  timeout 900):
  proves panic guards with executable controls in disposable source snapshots via `bin/guard-container.ts`;
  needs Podman,
  base image,
  network for image build;
  hosted conditional;
  duration none.
- `//package/forbidden-strings/cli:test:mutation:startup:container` (`BUILD:296`,
  timeout 900,
  `XDG_CACHE_HOME`):
  scoped mutation campaign via `bin/mutate-container.ts`;
  needs Podman and base image;
  hosted conditional,
  expensive;
  duration none.
- `//package/forbidden-strings/cli:test:mutation:pathname:container` (`BUILD:343`,
  timeout 900,
  `XDG_CACHE_HOME`):
  pathname mutation scope via same script;
  needs Podman;
  hosted conditional;
  duration none.
- `//package/forbidden-strings/cli:test:mutation:container` (`BUILD:390`,
  timeout 900,
  `XDG_CACHE_HOME`):
  full embedding mutation campaign;
  needs Podman;
  hosted conditional,
  expensive;
  duration none.
- `//package/forbidden-strings/cli:test:container` (`BUILD:437`,
  timeout 900):
  container snapshot tests and Clippy via `bin/test-container.ts`;
  needs Podman,
  CachyOS base image pull;
  hosted conditional;
  duration none.
- `//package/forbidden-strings/core:test:debug` (`BUILD:125`,
  timeout 900):
  debug-profile `nextest run`,
  duplicate of covered release `:test`;
  needs Cargo/nextest;
  hosted yes;
  duration none.
- `//package/forbidden-strings/core:bench` (`BUILD:142`,
  timeout 900):
  runs release Cargo bench manifest `../core.bench/Cargo.toml`;
  needs Cargo;
  hosted yes;
  duration none.
- `//package/forbidden-strings/core:test:mutation:image` (`BUILD:159`,
  timeout 900,
  rdep `//:podman`):
  builds mutation snapshot image;
  needs Podman/network;
  hosted conditional;
  duration none.
- `//package/forbidden-strings/core:test:mutation:snapshot` (`BUILD:177`,
  timeout 900):
  `bin/build-test-image.ts` builds test image;
  needs Podman/network;
  hosted conditional;
  duration none.
- `//package/forbidden-strings/core:test:mutation` (`BUILD:239`,
  timeout 900):
  container mutation campaign;
  needs Podman/image;
  hosted conditional,
  expensive;
  duration none.
- `//package/git-policy/cli:test:download-control` (`BUILD:801`,
  timeout 900):
  builds base image download-control program via `cargo run` in `cli.container-tests` and runs both cases in a `--network=none` container (`README.md:12760-12769`);
  needs Podman,
  base image build/network,
  Cargo;
  hosted conditional;
  duration none.
- `//package/git-policy/cli:test:git-image` (`BUILD:848`):
  `build_test_image` builds gate test image;
  needs Podman/network,
  Cargo;
  hosted conditional;
  duration none.
- `//package/git-policy/cli:test:service-manager` (`BUILD:76`):
  `service_manager_proof`;
  starts a disposable container with systemd init,
  private session bus and user manager (`README.md:11281-11300`);
  needs Podman with `--systemd=always`,
  image/release args,
  Cargo;
  hosted conditional;
  duration none.
- `//package/git-policy/cli:test:service-manager:install` (`BUILD:117`,
  `manual`):
  install proof in same disposable systemd container;
  needs Podman,
  image,
  wrapper args;
  hosted conditional;
  duration none.
- `//package/git-policy/cli:test:e2e:concurrent:image` (`BUILD:1040`,
  `manual`,
  timeout 900,
  long MVM/OVH env list):
  builds concurrent native image and runs suite;
  needs Podman,
  image,
  build args,
  MVM/OVH stand-in or credential variables;
  hosted no as listed without those envs;
  duration none.
- `//package/git-policy/cli:test:e2e:concurrent:native:image` (`BUILD:1061`,
  `manual`,
  timeout 3600):
  native image build for concurrent e2e;
  same needs;
  hosted conditional;
  duration none.
- `//package/git-policy/cli:test:e2e:concurrent:native` (`BUILD:1084`,
  `manual`):
  runs `run_commit_suite` from `cli.e2e`;
  needs built image and container runtime;
  hosted conditional;
  duration none.
- `//package/git-policy/cli.bench:test:selected` (`BUILD:154`):
  `run_shell_command` nextest selection helper;
  needs forwarded args and Cargo/nextest;
  hosted yes when given a selection;
  duration none.
- `//package/git-policy/cli.container-tests:test:release-bins` (`BUILD:177`):
  nextest `test the_release_lists_name_the_same_executables`;
  needs Cargo/nextest;
  hosted yes;
  duration none.
- `//package/git-policy/cli.container-tests:test:selected` (`BUILD:191`):
  nextest selection helper;
  needs args and Cargo;
  hosted yes;
  duration none.
- `//package/git-policy/cli.e2e:test:selected` (`BUILD:177`):
  nextest selection helper;
  needs args and Cargo;
  hosted yes;
  duration none.
- `//package/git-policy/cli.mutation:test:selected` (`BUILD:177`):
  nextest selection helper;
  needs args and Cargo;
  hosted yes;
  duration none.
- `//package/search-shadow/cli:test:container` (`BUILD:313`,
  timeout 900,
  rdep `//:podman`,
  `//:rg`):
  container test script;
  needs Podman,
  rg,
  DBus/XDG env;
  hosted conditional;
  duration none.
- `//package/dependency-catalog/cli-tighten.matrix:test:matrix` (`BUILD:88`,
  timeout 900,
  rdep `//:podman`):
  runs `matrix.unit.matrix.test.ts`;
  needs Podman and Node;
  hosted conditional;
  duration none.
- `//package/terminal-recording/recorder:test:container` (`BUILD:126`,
  timeout 1800):
  `tests/record-in-container.test.ts`;
  needs Podman/recording container and XDG cache;
  hosted conditional;
  duration none.
- `//package/terminal/app:test:container` (`BUILD:517`,
  timeout 900,
  rdep `//:podman`):
  release nextest in bounded container;
  needs Podman,
  base image/network;
  hosted conditional;
  duration none.
- `//package/music-player/desktop-app:test:release` (`BUILD:155`,
  timeout 3600,
  rdep `//:podman`):
  release nextest scale tests (`refresh_scale_tests`,
  `scale_tests`,
  `search_scale_tests`,
  slow scan typing) in bounded container or host cargo;
  needs Podman/12 GiB/4 CPU or host cargo+libpipewire/fontconfig/freetype2,
  network image build;
  hosted yes on `heavy-linux` (90-minute job) after packages/image;
  duration none.
- `//package/music-player/desktop-app:test:container` (`BUILD:375`,
  timeout 900,
  rdep `//:podman`):
  full release nextest in bounded 12 GiB/4 CPU container;
  needs Podman,
  image build/network;
  hosted yes on `heavy-linux`;
  duration none.
- `//package/music-player/desktop-app:test:e2e` (`BUILD:303`,
  `manual`,
  timeout 900):
  runs `package/music-player/desktop-e2e/src/cli.ts`;
  headless nested Wayland suite needs GPU render node,
  PipeWire `pw-dump`/`pactl`,
  systemd user (`systemd-run`/`systemctl`),
  `magick`,
  `tesseract`,
  `wl-paste`,
  compositor 0.6.0+ (`desktop-e2e/README.md:35-75`);
  `--visible` needs `WAYLAND_DISPLAY`;
  hosted no as written;
  duration none.
- `//package/nested-wayland-session/cli:test:all` (`BUILD:132`,
  timeout 900,
  rdep `//:podman`):
  host nextest with container fallback;
  needs cargo + pkg-config wayland-server/xkbcommon/libdrm or Podman,
  plus XDG/DBus env;
  hosted conditional;
  duration none.
- `//package/nested-wayland-session/cli:test:cli:container` (`BUILD:292`,
  timeout 900):
  CLI container tests;
  needs Podman,
  base image/network,
  XDG/DBus;
  hosted conditional;
  duration none.
- `//package/nested-wayland-session/cli:test:container` (`BUILD:363`,
  timeout 900):
  full container tests;
  needs Podman,
  base image/network;
  hosted conditional;
  duration none.
- `//package/music-player/android-app:test:heading` (`BUILD:199`,
  timeout 900):
  Gradle `:app:testDebugUnitTest` for deck heading/layout/row classes;
  needs JDK,
  Android SDK/NDK,
  Gradle/network (`BUILD:199` env).
  Hosted yes in existing `music-player-android-app` job,
  but it is already exercised by covered `test.unit.app`;
  duration none.
- `//package/music-player/android-app:test:file-details` (`BUILD:216`,
  timeout 900):
  Gradle subset for details/messages/popup classes;
  same toolchain and same coverage caveat;
  duration none.
- `//package/music-player/android-app:test:instrumented` (`BUILD:250`,
  `manual`,
  timeout 900,
  rdep `//:ffmpeg`):
  full instrumented suite on a connected device via `bin/instrumented-runner.ts full`;
  needs attached Android device or emulator plus SDK/NDK;
  hosted no,
  and workflow comments say no job has a device or emulator (`core-exec/README.md:3166`);
  duration none.
- `//package/music-player/android-app:test:instrumented:device` (`BUILD:269`,
  `manual`):
  same device runner;
  needs attached device;
  hosted no;
  duration none.
- `//package/bsds/request-to-openzfs-kernel-device` is covered below in the Rust list;
  its `test:debug` (`BUILD:594`,
  timeout 900) duplicates covered `:test`;
  hosted yes;
  duration none.
- `//package/codex-plugin/bash-limit:test:host` (`BUILD:137`,
  timeout 900,
  rdep `//:codex`,
  env DBus/XDG):
  nextest ignored native host test;
  needs `codex` binary,
  DBus/XDG runtime;
  hosted no as written (codex and host DBus);
  duration none.
- `//package/llm/image-diff:test:live` (`BUILD:267`,
  `manual`,
  timeout 900):
  paid live Voyage/Gemini embedding API test (`README.md:105-109`);
  needs API credentials and network;
  hosted conditional with secrets;
  duration none.
- `//package/mvm/cli:test:hetzner` (`BUILD:322`,
  `manual`,
  timeout 900),
  `test:ovh` (`BUILD:340`),
  `test:gcloud` (`BUILD:358`):
  expensive provisioning tests;
  need provider credentials or stand-in env;
  handover records that they pass when credentials are missing (`handover:364-366`),
  so running them without credentials tests nothing.
  Hosted conditional with secrets;
  duration none.
- `//package/browserslist/core-rust:test:live` (`BUILD:301`,
  `manual`,
  timeout 900):
  ignored live test against `registry.npmjs.org` and `product-details.mozilla.org` (`tests/live.rs:1-38`);
  needs network;
  hosted yes if network is allowed,
  but manual;
  duration none.
- `//package/vmsync/cli:test:e2e` (`BUILD:329`,
  `manual`,
  timeout 900,
  rdeps flatpak/qemu-img/systemd-run/virsh):
  runs `src/lifecycle.expensive.unit.test.ts`;
  needs real VM tooling and systemd;
  hosted no;
  duration none.
- `//package/zfs/request-to-openzfs-kernel-device:test:tooling` (`BUILD:557`,
  `manual`,
  timeout 900,
  rdep `//:podman`,
  env `MVM_BACKEND`):
  Podman/MVM tooling test;
  needs Podman,
  backend env;
  hosted conditional;
  duration none.
- `//package/zfs/request-to-openzfs-kernel-device:test:guest-ownership` (`BUILD:576`,
  `manual`,
  timeout 900):
  `e2e/guest-ownership-after-create.check.ts`;
  needs guest/VM backend;
  hosted no;
  duration none.

#### `package/ide/app` (19 targets)

Shared for the container targets:
bounded Podman container `localhost/monochromatic/ide`,
built from locked toolchain and with read-only root `clippy.toml`/`rustfmt.toml` mounts (`package/ide/app/BUILD` scripts;
`bin/container-bounds.ts`,
`bin/run-bounded.ts`).
They need Podman,
network image build,
cargo locked inputs;
hosted conditional on `heavy-linux`.
The README records `test:native` had 214 tests and took 440.6 s before optimization,
119.6 s and 166.4 s after (`package/ide/app/README.md:5415-5445`).
The README also says other `inspect:bundle` checks and test tasks need a Wayland session or GPU and are not run by CI (`package/ide/app/README.md:6670-6675`).

- `//package/ide/app:test:wrap` (`BUILD:255`,
  timeout 900):
  container nextest for `wrap`,
  `wrap_rows`,
  `row_map`,
  `wrap_keys`,
  `vertical_motion`;
  hosted conditional;
  duration none.
- `//package/ide/app:test:minimap` (`BUILD:272`,
  timeout 900):
  container nextest for `minimap`,
  `minimap_scene`;
  hosted conditional;
  duration none.
- `//package/ide/app:test:native` (`BUILD:289`):
  runs native application tests (`--bin monochromatic-ide`,
  GPU option noted in section summary);
  README duration above;
  hosted conditional with GPU/llvmpipe;
  duration recorded 119.6 s and 166.4 s.
- `//package/ide/app:test:native:stress` (`BUILD:298`):
  `node bin/stress-native.ts` with filter/count/copies/retries/threads/deadline defaults (count 20,
  copies 4,
  threads 2,
  deadline 60 minutes);
  needs built runtime/notices and Podman;
  hosted conditional but long;
  duration none.
- `//package/ide/app:test:fonts` (`BUILD:307`,
  timeout 900):
  container nextest for `font_features`,
  `inter_features`,
  `variable_fonts`;
  hosted conditional;
  duration none.
- `//package/ide/app:test:search` (`BUILD:324`,
  timeout 900):
  container nextest for `search_protocol`,
  `search_worker`,
  `search_scope`,
  `search_input`;
  hosted conditional;
  duration none.
- `//package/ide/app:test:reader-lifecycle` (`BUILD:341`,
  timeout 900):
  container nextest lib tests;
  hosted conditional;
  duration none.
- `//package/ide/app:test:open` (`BUILD:358`,
  timeout 900):
  container nextest `file_open`;
  hosted conditional;
  duration none.
- `//package/ide/app:test:cli` (`BUILD:375`,
  timeout 900):
  container nextest `cli_args`,
  `cli_process`;
  hosted conditional;
  duration none.
- `//package/ide/app:test:nextest-config` (`BUILD:392`,
  timeout 900):
  `bin/check-nextest-config.ts`;
  Node only;
  hosted yes;
  duration none.
- `//package/ide/app:test:bin` (`BUILD:409`,
  timeout 900):
  spawns every `bin/*.test.ts`;
  Node only;
  hosted yes;
  duration none.
- `//package/ide/app:test:design` (`BUILD:426`,
  timeout 900):
  Node `--test design/capture-shared.test.ts`;
  hosted yes;
  duration none.
- `//package/ide/app:test:ignored` (`BUILD:443`,
  timeout 900):
  container nextest `change_watch`,
  `an_ignore_rule_file`;
  hosted conditional;
  duration none.
- `//package/ide/app:test:tree` (`BUILD:460`,
  timeout 900):
  container nextest for `file_tree`,
  `file_tree_validation`,
  `file_tree_requests`,
  `directory_worker`;
  hosted conditional;
  duration none.
- `//package/ide/app:test:find` (`BUILD:557`,
  timeout 900):
  container nextest for `find*` and `source_frame`;
  hosted conditional;
  duration none.
- `//package/ide/app:test:annotations` (`BUILD:574`,
  timeout 900):
  container nextest annotation/row tests;
  hosted conditional;
  duration none.
- `//package/ide/app:test:annotations-native` (`BUILD:591`,
  timeout 900,
  GPU flag in script):
  container nextest annotation filter with `gpu: true`;
  needs GPU device or Mesa;
  hosted conditional;
  duration none.
- `//package/ide/app:test:syntax` (`BUILD:1163`):
  syntax tests in bounded container;
  hosted conditional;
  duration none.
- `//package/ide/app:test:language` (`BUILD:1172`):
  language tests in bounded container;
  hosted conditional;
  duration none.

#### `package/linter/monochromatic-lint` (12 targets)

Shared:
host nextest tests need cargo and workspace crates;
container targets use `bin/test-container.ts` and a replaceable CachyOS/base image built with Podman,
with `--network=none` at run time (`package/linter/monochromatic-lint/README.md:3572-3595`).
Hosted conditional on Podman/network;
durations none recorded.

- `//package/linter/monochromatic-lint:test:syntax-only` (`BUILD:372`,
  timeout 900):
  host nextest `--no-default-features --test syntax_only_engine`;
  hosted yes;
  duration none.
- `//package/linter/monochromatic-lint:test:layout` (`BUILD:389`,
  timeout 900):
  host nextest layout tests;
  hosted yes;
  duration none.
- `//package/linter/monochromatic-lint:test:layout:container` (`BUILD:406`,
  timeout 900):
  layout tests in bounded container;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:test:host` (`BUILD:423`,
  timeout 900):
  host nextest ignored `closure_binary`;
  hosted yes;
  duration none.
- `//package/linter/monochromatic-lint:test:container` (`BUILD:972`,
  timeout 900):
  full tests and Clippy in bounded container;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:test:rust-style` (`BUILD:989`,
  timeout 900):
  container nextest filter `rust_tests_in_sidecars`;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:test:markdown` (`BUILD:1006`,
  timeout 900):
  container Markdown tests;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:test:property` (`BUILD:1023`,
  timeout 900):
  host nextest ignored `real_tree` property test;
  hosted yes;
  duration none.
- `//package/linter/monochromatic-lint:test:inferred-constants` (`BUILD:1040`,
  timeout 900):
  container filter `rust_inferred_constants`;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:test:processors` (`BUILD:1057`,
  timeout 900,
  rdep `//:podman`):
  builds processor snapshot from tested base image,
  runs nextest and a consumer binary under `--network=none`;
  needs base image `localhost/monochromatic-lint-test` or `localhost/monochromatic-lint-processors` and Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:test:processors:anchor-control` (`BUILD:1091`,
  timeout 900,
  rdep `//:podman`):
  runs `processors_consumer` as artifact control inside that snapshot;
  needs same image;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:test:processors:slice` (`BUILD:1265`,
  timeout 900):
  container filter `processors`;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint.fuzz:test:planted` (`BUILD:105`,
  timeout 900):
  planted-fuzz control using `//:cargo-shadow` and `target/verification`;
  needs cargo-shadow and fuzz tooling;
  hosted conditional;
  duration none.

#### `package/music-player/design` (20 targets)

Shared:
`sandbox-setup.ts` tasks need Node and sandbox dependencies (`sandbox_deps_manifest`,
`sandbox_setup`,
`sandbox_root_inputs`,
`sandbox_tools`);
ImageMagick tasks add `//:magick`;
render task adds `//:agent-browser`.
All Node,
hosted yes after tools installed;
durations none.
`test:unit` of this package is covered by `package-tests`.

- `//package/music-player/design:test:text-scan` (`BUILD:53`,
  timeout 900):
  text-scan assertions;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/music-player/design:test:command-question` (`BUILD:67`):
  command-question page check;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/music-player/design:test:evidence-text-scan` (`BUILD:81`):
  evidence text-scan check;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/music-player/design:test:evidence-html-scan` (`BUILD:95`):
  evidence HTML-scan check;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/music-player/design:test:candidate-catalog` (`BUILD:109`):
  candidate catalog check;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/music-player/design:test:prose:dashes` (`BUILD:123`):
  prose dash check;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/music-player/design:test:prose:emphasis` (`BUILD:137`):
  prose emphasis check;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/music-player/design:test:search:filename-comparison` (`BUILD:255`):
  filename comparison check;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/music-player/design:test:keyboard-map` (`BUILD:269`):
  keyboard-map check;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/music-player/design:test:feedback:overlay` (`BUILD:388`,
  timeout 900,
  rdep `//:magick`):
  feedback overlay screenshot test;
  needs ImageMagick;
  hosted yes;
  duration none.
- `//package/music-player/design:test:track-menu` (`BUILD:436`,
  rdep `//:magick`):
  track-menu screenshot test;
  needs ImageMagick;
  hosted yes;
  duration none.
- `//package/music-player/design:test:scan-indicator` (`BUILD:489`,
  rdep `//:magick`):
  scan-indicator screenshot test;
  needs ImageMagick;
  hosted yes;
  duration none.
- `//package/music-player/design:test:settings-pane` (`BUILD:537`,
  rdep `//:magick`):
  settings-pane screenshot test;
  needs ImageMagick;
  hosted yes;
  duration none.
- `//package/music-player/design:test:first-run:access` (`BUILD:580`):
  wrapper around `_test.first-run.access_step_1` (`BUILD:568`),
  which runs `first-run-access-test.mjs` under sandbox;
  hosted yes;
  duration none.
- `//package/music-player/design:test:template-reference` (`BUILD:620`):
  wrapper around `template-reference-test.mjs` and `template-editor-scenes-test.mjs` (`BUILD:595-611`);
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/music-player/design:test:template-editor` (`BUILD:734`):
  wrapper around `template-editor-test.mjs` and `template-editor-markup-scans-test.mjs` (`BUILD:709-725`);
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/music-player/design:test:crease:floor` (`BUILD:933`):
  crease-floor question test;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/music-player/design:test:cover-picker:revisit` (`BUILD:1090`):
  cover-picker revisit test;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/music-player/design:test:offline-pages` (`BUILD:1104`):
  offline design pages test;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/music-player/design:test:offline-pages:render` (`BUILD:1119`,
  timeout 900,
  rdep `//:agent-browser`):
  renders offline pages with `offline-design-pages-render-test.ts`;
  needs `agent-browser` and Chromium;
  hosted conditional after tool/browser install;
  duration none.

#### Remaining `test.*` targets

- `//package/browserslist/core-rust:test:debug` (`BUILD:284`,
  timeout 900):
  debug nextest,
  duplicate of covered release `:test`;
  hosted yes;
  duration none.
- `//package/cargo-shadow/cli:test:filter` (`BUILD:123`):
  `run_shell_command` release nextest selection helper;
  needs forwarded args and Cargo;
  hosted yes;
  duration none.
- `//package/cargo-shadow/cli:test` (`BUILD:132`,
  timeout 1800,
  env `CARGO_SHADOW_TESTS_OWN_RUNTIME=1`):
  release suite through `bin/test-suite.ts`;
  BUILD comment records 655 s on 2026-12-19 (`BUILD:147`);
  same suite runs in push via `test:push-check` (`BUILD:151`,
  catalogue `cargo-shadow-suite`),
  and `CRATE_TEST_EXEMPTIONS` records that reason (`ci-push-checks-rust-tests-exemptions.data.ts:23-27`);
  hosted yes.
- `//package/cargo-shadow/cli:test:prepare-archive` (`BUILD:241`,
  timeout 900):
  creates `target/verification` directory for archive sequence;
  Node;
  hosted yes;
  duration none.
- `//package/cargo-shadow/cli:test:archive` (`BUILD:258`,
  timeout 900):
  `nextest archive` release offline locked;
  needs Cargo/nextest;
  hosted yes;
  duration none.
- `//package/cargo-shadow/cli:test:replay` (`BUILD:275`,
  timeout 900):
  replays archive;
  needs Cargo/nextest and archive;
  hosted yes;
  duration none.
- `//package/cargo-shadow/cli:test:debug` (`BUILD:292`,
  timeout 900):
  debug nextest duplicate;
  hosted yes;
  duration none.
- `//package/catalog-specifier/core-rust:test:debug` (`BUILD:254`,
  timeout 900):
  debug nextest duplicate;
  hosted yes;
  duration none.
- `//package/chromapm/cli:test:debug` (`BUILD:271`,
  timeout 900):
  debug nextest with `--features test-seams`;
  hosted yes;
  duration none.
- `//package/chromapm/cli:test:filter` (`BUILD:361`):
  `run_shell_command` release nextest selection helper;
  needs Cargo and args;
  hosted yes;
  duration none.
- `//package/dependency-catalog/core-native:test:debug` (`BUILD:254`,
  timeout 900):
  debug duplicate;
  hosted yes;
  duration none.
- `//package/dependent-version-bump-check/core-rust:test:debug` (`BUILD:250`,
  timeout 900):
  debug duplicate;
  hosted yes;
  duration none.
- `//package/file-read-ahead/core-rust:test:debug` (`BUILD:201`,
  timeout 900):
  debug duplicate;
  hosted yes;
  duration none.
- `//package/jsonc-edit/core-rust:test:debug` (`BUILD:263`,
  timeout 900):
  debug nextest with `--all-features`;
  hosted yes;
  duration none.
- `//package/jsonc-edit/core-rust:test:shared-fixtures` (`BUILD:280`,
  timeout 900):
  checks committed shared fixture hashes;
  Node;
  hosted yes;
  duration none.
- `//package/jsonc-edit/core-ts.conformance:test:conformance` (`BUILD:87`,
  timeout 900):
  conformance suite over JSONC corpus through sandbox setup;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/jsonc-edit/core-ts.conformance:test:shared-fixtures` (`BUILD:101`,
  timeout 900):
  fixture hash check;
  Node;
  hosted yes;
  duration none.
- `//package/jsonc-edit/core-ts:test:mutation` (`BUILD:317`,
  `manual`):
  mutation campaign driver;
  needs mutation tooling/build outputs;
  hosted conditional;
  duration none.
- `//package/music-player/search-core:test:debug` (`BUILD:125`,
  timeout 900):
  debug duplicate of covered `:test`;
  hosted yes;
  duration none.
- `//package/music-player/sound-output-recovery:test:debug` (`BUILD:125`,
  timeout 900):
  debug duplicate;
  hosted yes;
  duration none.
- `//package/music-player/truepeak-core:test:debug` (`BUILD:142`,
  timeout 900):
  debug duplicate;
  hosted yes;
  duration none.
- `//package/mutation-test/cli:test:integration` (`BUILD:284`,
  timeout 900,
  rdeps `//:mutation-test`,
  `//:podman`,
  `//:rsync`):
  runs `integration-check.ts`;
  needs Podman,
  rsync,
  built CLI;
  hosted conditional;
  duration none.
- `//package/open-code-review-issue/cli:test:integration` (`BUILD:252`,
  timeout 900):
  sandbox Node integration test;
  hosted yes;
  duration none.
- `//package/oxlint-plugin/prefer-readonly-parameter-type:test:external-channel-workers` (`BUILD:264`,
  timeout 900):
  sandbox Node worker test;
  hosted yes;
  duration none.
- `//package/pnpm-shadow/cli:test:filter` (`BUILD:99`):
  `run_shell_command` release nextest selection helper;
  needs Cargo and args;
  hosted yes;
  duration none.
- `//package/toml-edit/core:test:mutation` (`BUILD:317`,
  `manual`):
  mutation campaign;
  needs mutation tooling;
  hosted conditional;
  duration none.
- `//package/toml-edit/core.fuzz:test:scope` (`BUILD:87`,
  timeout 900):
  fuzz test scope check through sandbox;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/upstream-fork/conf:test:container` (`BUILD:330`):
  container test script;
  needs Podman and built fork;
  hosted conditional;
  duration none.
- `//package/upstream-fork/conf:test:mutation` (`BUILD:339`,
  `manual`):
  mutation campaign;
  hosted conditional;
  duration none.
- `//package/upstream-fork/make-asynchronous:test:mutation` (`BUILD:283`,
  `manual`):
  mutation campaign;
  hosted conditional;
  duration none.
- `//package/upstream-fork/matcher:test:mutation` (`BUILD:283`,
  `manual`):
  mutation campaign;
  hosted conditional;
  duration none.
- `//package/upstream-fork/p-limit:test:mutation` (`BUILD:283`,
  `manual`):
  mutation campaign;
  hosted conditional;
  duration none.
- `//package/upstream-fork/p-map:test:mutation` (`BUILD:283`,
  `manual`):
  mutation campaign;
  hosted conditional;
  duration none.
- `//package/upstream-fork/p-memoize:test:mutation` (`BUILD:283`,
  `manual`):
  mutation campaign;
  hosted conditional;
  duration none.
- `//package/upstream-fork/pify:test:mutation` (`BUILD:283`,
  `manual`):
  mutation campaign;
  hosted conditional;
  duration none.
- `//package/upstream-fork/quick-lru:test:mutation` (`BUILD:283`,
  `manual`):
  mutation campaign;
  hosted conditional;
  duration none.
- `//package/wg/cli-quicker:test:integration:bypass` (`BUILD:333`,
  `manual`,
  timeout 900,
  rdeps `//:bash`,
  `//:ip`,
  `//:sudo`):
  `tunnel-bypass.integration.test.ts`;
  needs sudo,
  real bash/ip;
  hosted no as written;
  duration none.
- `//package/wg/cli-quicker:test:integration:block` (`BUILD:383`,
  timeout 900,
  rdeps `//:bash`,
  `//:ip`):
  `tunnel-traffic-block.integration.test.ts`;
  uses disposable user/network namespace (`unshare --map-root-user`);
  hosted conditional if unprivileged namespaces allowed;
  duration none.
- `//package/wg/cli-quicker:test:integration:route` (`BUILD:434`,
  `manual`,
  timeout 900,
  rdeps `//:bash`,
  `//:ip`,
  `//:sudo`):
  `tunnel-route.integration.test.ts`;
  needs sudo;
  hosted no;
  duration none.
- `//package/wg/cli-quicker:test:integration:lifecycle` (`BUILD:484`,
  timeout 900,
  rdeps `//:bash`,
  `//:ip`):
  `tunnel-lifecycle.integration.test.ts`;
  namespaces;
  hosted conditional;
  duration none.
- `//package/wg/cli-quicker:test:integration:watcher-readiness` (`BUILD:533`,
  timeout 900,
  rdeps `//:bash`,
  `//:ip`):
  `tunnel-lifecycle-watcher-readiness.integration.test.ts`;
  namespaces;
  hosted conditional;
  duration none.
- `//package/wg/cli-quicker:test:integration:shell-quote` (`BUILD:582`,
  timeout 900,
  rdep `//:bash`):
  `shell-quote.integration.test.ts`;
  needs real bash/sh;
  hosted yes;
  duration none.
- `//package/wg/cli-quicker:test:integration:teardown-manual` (`BUILD:631`,
  timeout 900,
  rdep `//:bash`):
  `tunnel-teardown-manual.integration.test.ts`;
  needs bash/ip;
  hosted yes;
  duration none.
- `//package/wg/cli-quicker:test:integration:link-delete` (`BUILD:680`,
  timeout 900,
  rdep `//:ip`):
  `tunnel-teardown.integration.test.ts` using real ip;
  hosted conditional;
  duration none.
- `//package/wg/cli-quicker-exempt:test:functional:protocols` (`BUILD:92`,
  `manual`,
  timeout 900,
  rdeps bash/busctl/ip/setpriv/sh/sudo/systemctl/systemd-run):
  builds package with Cargo and runs privileged protocol tests;
  needs user systemd manager,
  sudo,
  real network tools;
  hosted no as written;
  duration none.
- `//package/wg/cli-quicker-exempt:test:functional` (`BUILD:111`,
  `manual`,
  timeout 900,
  same rdeps):
  full privileged functional tests;
  same needs;
  hosted no;
  duration none.
- `//package/xml-edit/core-rust:test:debug` (`BUILD:254`,
  timeout 900):
  debug duplicate;
  hosted yes;
  duration none.
- `//package/zfs/request-to-openzfs-kernel-device:test:debug` (`BUILD:594`,
  timeout 900):
  debug duplicate of covered `:test`;
  hosted yes;
  duration none.

#### 2.3 `check` targets (15)

Already listed individually above under packages and root:
`//:check:files`,
`neuralwatt-listing:check:listing-recording`,
`qwen-token-plan-individual-listing:check:generated`,
`bash-output-filter:check:bundle`,
`claude-cpu-cap/daemon:check:installed-unit`,
`lfs-r2-worker:check:markdown-urls`,
`lfs-r2-worker:check:no-credential-in-git-config`,
`pnpr:check:docs`,
`ivpn-ipv6-rule-repair:check`,
`ivpn-ipv6-rule-repair:check:installed`,
`garage-file-sync/linux-client:check:installed`,
`hardware-error/watch:check:installed-unit`,
`pants-build:check:builds`,
`agent-settled-notification:check:bundle-imports`,
`pi-plugin/neuralwatt:check:pi-default-limits`.
`~/temp/agent/.../keep/uncovered-cat-check.txt` carries all 15 with their `BUILD` lines and tags.

#### 2.4 Conformance, bench, fuzz, and smoke

#### Conformance (1)

- `//package/browserslist/core-rust:conformance:regenerate` (`BUILD:366`,
  timeout 900):
  regenerates conformance fixtures with `bin/regenerate-conformance.ts`;
  not an assertion test,
  Node;
  hosted yes;
  duration none.

#### Bench (6)

Shared:
all require Cargo or Node builds and are measurement runs,
not gates;
hosted yes on `heavy-linux` (or nightly schedule);
durations none recorded.

- `//package/css/core-edit.bench:bench` (`BUILD:70`,
  timeout 900):
  Node parse benchmark through sandbox;
  hosted yes.
- `//package/css/core-edit.bench:bench:pipeline` (`BUILD:84`,
  timeout 900):
  Node mixin-pipeline benchmark;
  hosted yes.
- `//package/forbidden-strings/core:bench` (`BUILD:142`,
  timeout 900):
  Cargo release bench via `../core.bench/Cargo.toml`;
  needs Cargo;
  hosted yes.
- `//package/jsonc-edit/core-rust.bench:bench` (`BUILD:24`,
  timeout 900):
  Cargo release bench;
  needs Cargo;
  hosted yes.
- `//package/jsonc-edit/core-ts.bench:bench` (`BUILD:87`,
  timeout 900):
  Node parse benchmark through sandbox;
  hosted yes.
- `//package/music-player/truepeak-core:bench:cache` (`BUILD:125`,
  timeout 900):
  nextest ignored `bench_cold_write` cache benchmark;
  needs Cargo/nextest;
  hosted yes.

#### Fuzz (24)

Shared:
the TypeScript fuzz targets run sandbox Node property tests over `*.property.unit.test.ts`;
the common default is `usage_runs=5000` (`package/css/core-edit.fuzz/BUILD:87` script;
`package/jsonc-edit/core-ts.fuzz/BUILD:87`;
`package/upstream-fork/conf.fuzz/BUILD:94`;
`package/upstream-fork/make-asynchronous.fuzz/BUILD:87`;
`package/upstream-fork/matcher.fuzz/BUILD:87`;
`package/upstream-fork/p-limit.fuzz/BUILD:87`;
`package/upstream-fork/p-map.fuzz/BUILD:87`;
`package/upstream-fork/p-memoize.fuzz/BUILD:87`;
`package/upstream-fork/pify.fuzz/BUILD:87`;
`package/upstream-fork/quick-lru.fuzz/BUILD:87`).
They need Node and sandbox setup;
no Podman except the deepmerge declared-types control.
Hosted yes on `heavy-linux` (long,
no timeout);
durations none.

- `//package/css/core-edit.fuzz:fuzz` (`BUILD:87`):
  CSS property fuzz run;
  Node/sandbox;
  hosted yes.
- `//package/css/core-edit.fuzz:fuzz:coverage` (`BUILD:95`):
  coverage run of same fuzz files;
  Node/sandbox;
  hosted yes.
- `//package/jsonc-edit/core-ts.fuzz:fuzz` (`BUILD:87`):
  JSONC property fuzz;
  Node/sandbox;
  hosted yes.
- `//package/jsonc-edit/core-ts.fuzz:fuzz:coverage` (`BUILD:95`):
  coverage run;
  Node/sandbox;
  hosted yes.
- `//package/upstream-fork/conf.fuzz:fuzz` (`BUILD:94`):
  conf property fuzz;
  Node/sandbox;
  hosted yes.
- `//package/upstream-fork/conf.fuzz:fuzz:coverage` (`BUILD:102`):
  coverage run;
  hosted yes.
- `//package/upstream-fork/deepmerge-ts.fuzz:fuzz` (`BUILD:88`):
  deepmerge property fuzz;
  Node;
  hosted yes.
- `//package/upstream-fork/deepmerge-ts.fuzz:fuzz:coverage` (`BUILD:96`):
  coverage run;
  Node/sandbox;
  hosted yes.
- `//package/upstream-fork/deepmerge-ts.fuzz:fuzz:declared-types` (`BUILD:130`):
  declared-types fuzz run;
  Node;
  hosted yes.
- `//package/upstream-fork/deepmerge-ts.fuzz:fuzz:declared-types:control` (`BUILD:156`,
  timeout 900,
  rdep `//:podman`):
  declared-types artifact control;
  needs Podman;
  hosted conditional.
- `//package/upstream-fork/make-asynchronous.fuzz:fuzz` (`BUILD:87`):
  property fuzz;
  Node/sandbox;
  hosted yes.
- `//package/upstream-fork/make-asynchronous.fuzz:fuzz:coverage` (`BUILD:95`):
  coverage run;
  hosted yes.
- `//package/upstream-fork/matcher.fuzz:fuzz` (`BUILD:87`):
  property fuzz;
  hosted yes.
- `//package/upstream-fork/matcher.fuzz:fuzz:coverage` (`BUILD:95`):
  coverage run;
  hosted yes.
- `//package/upstream-fork/p-limit.fuzz:fuzz` (`BUILD:87`):
  property fuzz;
  hosted yes.
- `//package/upstream-fork/p-limit.fuzz:fuzz:coverage` (`BUILD:95`):
  coverage run;
  hosted yes.
- `//package/upstream-fork/p-map.fuzz:fuzz` (`BUILD:87`):
  property fuzz;
  hosted yes.
- `//package/upstream-fork/p-map.fuzz:fuzz:coverage` (`BUILD:95`):
  coverage run;
  hosted yes.
- `//package/upstream-fork/p-memoize.fuzz:fuzz` (`BUILD:87`):
  property fuzz;
  hosted yes.
- `//package/upstream-fork/p-memoize.fuzz:fuzz:coverage` (`BUILD:95`):
  coverage run;
  hosted yes.
- `//package/upstream-fork/pify.fuzz:fuzz` (`BUILD:87`):
  property fuzz;
  hosted yes.
- `//package/upstream-fork/pify.fuzz:fuzz:coverage` (`BUILD:95`):
  coverage run;
  hosted yes.
- `//package/upstream-fork/quick-lru.fuzz:fuzz` (`BUILD:87`):
  property fuzz;
  hosted yes.
- `//package/upstream-fork/quick-lru.fuzz:fuzz:coverage` (`BUILD:95`):
  coverage run;
  hosted yes.

#### Smoke (8)

Shared:
smoke tasks build and execute fuzz targets or fuzz containers;
hosted conditional on Cargo fuzz or Podman;
durations none recorded.

- `//package/forbidden-strings/cli.fuzz:smoke` (`BUILD:185`,
  timeout 900):
  `cargo fuzz list` then runs smoke targets;
  needs cargo-fuzz,
  Cargo,
  network maybe locked;
  hosted conditional with cargo-fuzz;
  duration none.
- `//package/forbidden-strings/cli.fuzz:smoke:embedding:container` (`BUILD:84`,
  timeout 900):
  containerized embedding smoke via steps;
  needs Podman/image;
  hosted conditional;
  duration none.
- `//package/forbidden-strings/core.fuzz:smoke` (`BUILD:108`,
  timeout 900,
  DBus/XDG env):
  fuzz target smoke;
  needs cargo-fuzz and host DBus/XDG;
  hosted conditional;
  duration none.
- `//package/git-policy/cli.fuzz:smoke` (`BUILD:331`):
  `cargo run ... run_fuzz_container`;
  needs Podman and built container binary;
  hosted conditional;
  duration none.
- `//package/jsonc-edit/core-rust.fuzz:smoke` (`BUILD:75`,
  timeout 900,
  DBus/XDG env):
  fuzz smoke run;
  needs cargo-fuzz/DBus;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint.fuzz:smoke` (`BUILD:330`,
  timeout 900):
  wrapper around `bin/container.ts` steps (`BUILD:300-315`);
  needs Podman/image;
  hosted conditional;
  duration none.
- `//package/xml-edit/core-rust.fuzz:smoke` (`BUILD:75`,
  timeout 900,
  DBus/XDG env):
  fuzz smoke run;
  needs cargo-fuzz/DBus;
  hosted conditional;
  duration none.
- `//package/zfs/request-to-openzfs-kernel-device.fuzz:smoke` (`BUILD:170`,
  timeout 900,
  rdep `//:podman`):
  runs `bin/container.ts`;
  needs Podman/image;
  hosted conditional;
  duration none.

#### 2.5 Mutation (33)

Shared for linter and deepmerge mutation:
Podman container and image build;
linter mutation needs `monochromatic-lint/test.Containerfile` base image and snapshot (`package/linter/monochromatic-lint/bin/mutate-container.ts`;
README section `3572` onward);
deepmerge uses `container/mutation.Containerfile` and Stryker image tag (`BUILD:174`).
Hosted conditional on Podman/network,
expensive,
durations none.

- `//package/git-policy/cli:native:mutation` (`BUILD:172`,
  timeout 900,
  env 29):
  native mutation campaign;
  needs Cargo and mutation tooling;
  hosted conditional;
  duration none.
- `//package/git-policy/cli:native:mutation:list` (`BUILD:301`,
  timeout 900):
  `mutants --list --no-config`;
  needs mutants tool;
  hosted conditional;
  duration none.
- `//package/git-policy/cli:native:mutation:parallel` (`BUILD:228`):
  runs `launch_git_workers --task ...`;
  needs Cargo and worker infrastructure;
  hosted conditional;
  duration none.
- `//package/git-policy/cli:native:mutation:planted` (`BUILD:267`,
  timeout 900):
  planted mutation control;
  needs Cargo/mutants;
  hosted conditional;
  duration none.
- `//package/git-policy/cli:native:mutation:reconcile` (`BUILD:284`,
  timeout 900):
  `reconcile_planted_controls`;
  needs Cargo;
  hosted conditional;
  duration none.
- `//package/git-policy/cli:native:mutation:scoped` (`BUILD:219`):
  `run_git_container_campaign`;
  needs Podman/Cargo and args;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation` (`BUILD:525`,
  timeout 900):
  full mutation driver;
  needs Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:core` (`BUILD:674`):
  scoped core mutation;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:coverage` (`BUILD:789`):
  mutation coverage report;
  needs prior mutation outputs/Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:executable` (`BUILD:657`):
  scoped executable mutation;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:inferred-constants` (`BUILD:640`):
  scoped inferred-constants mutation;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:layout` (`BUILD:691`):
  scoped layout mutation;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:list:core` (`BUILD:823`):
  list core mutants;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:list:executable` (`BUILD:806`):
  list executable mutants;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:list:inferred-constants` (`BUILD:925`):
  list inferred-constants mutants;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:list:layout` (`BUILD:840`):
  list layout mutants;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:list:markdown` (`BUILD:908`):
  list Markdown mutants;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:list:processors` (`BUILD:1221`):
  list processor mutants with exclusion args;
  needs Podman and built processor snapshot;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:list:semantic` (`BUILD:891`):
  list semantic mutants;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:list:syntax-only` (`BUILD:874`):
  list syntax-only mutants;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:list:workflow-shell` (`BUILD:857`):
  list workflow-shell mutants;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:markdown` (`BUILD:589`):
  Markdown mutation campaign;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:markdown:parent` (`BUILD:606`):
  Markdown parent mutation scope;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:processors` (`BUILD:1157`):
  processor mutation campaign;
  needs Podman and processor snapshot;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:processors:files` (`BUILD:623`):
  processor file-scope mutation;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:rust-style` (`BUILD:572`):
  Rust style mutation;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:semantic` (`BUILD:742`):
  semantic mutation;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:syntax-only` (`BUILD:725`):
  syntax-only mutation;
  Podman;
  hosted conditional;
  duration none.
- `//package/linter/monochromatic-lint:mutation:workflow-shell` (`BUILD:708`):
  workflow-shell mutation;
  Podman;
  hosted conditional;
  duration none.
- `//package/upstream-fork/deepmerge-ts.fuzz:mutation` (`BUILD:192`):
  Stryker mutation run;
  needs Podman/image;
  hosted conditional;
  duration none.
- `//package/upstream-fork/deepmerge-ts.fuzz:mutation:differential` (`BUILD:210`):
  differential mutation check;
  needs image;
  hosted conditional;
  duration none.
- `//package/upstream-fork/deepmerge-ts.fuzz:mutation:image` (`BUILD:174`,
  timeout 900,
  rdep `//:podman`):
  builds `localhost/deepmerge-ts-mutation:stryker-10.0.0`;
  needs Podman/network;
  hosted conditional;
  duration none.
- `//package/upstream-fork/deepmerge-ts.fuzz:mutation:sweep` (`BUILD:201`):
  mutation sweep;
  needs image;
  hosted conditional;
  duration none.

#### 2.6 Verify (45)

Shared:
most `verify:extension` tasks run `src/verify-extension.ts` through `sandbox-setup.ts`,
needing Node and built extension outputs;
hosted yes on `heavy-linux`.
Shared `verify:host` tasks are empty-body wrappers that depend on generated host verification steps;
hosted yes when their prerequisites (`//:odytty`,
`//:pi`,
`//:claude`,
etc.) are installed.

- `//package/advisor/pi-plugin:verify:extension` (`BUILD:236`,
  timeout 900):
  verifies built advisor extension;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/advisor/pi-plugin:verify:host` (`BUILD:280`,
  timeout 900,
  env 1):
  host verification wrapper;
  needs built extension/runtime;
  hosted yes;
  duration none.
- `//package/advisor/pi-plugin:verify:source-lint` (`BUILD:297`,
  timeout 900):
  source lint verification;
  Node;
  hosted yes;
  duration none.
- `//package/claude-code-plugin/source:verify:guardrail-hook-deadline` (`BUILD:106`,
  timeout 900):
  deadline verification script;
  Node;
  hosted yes;
  duration none.
- `//package/claude-code-plugin/source:verify:guardrail-watcher` (`BUILD:122`,
  timeout 900):
  watcher verification;
  Node;
  hosted yes;
  duration none.
- `//package/claude-code-plugin/source:verify:hook-deadline` (`BUILD:88`,
  timeout 900,
  rdep `//:claude`):
  checks hook deadline with Claude runtime;
  needs `//:claude`;
  hosted conditional;
  duration none.
- `//package/forbidden-strings/cli:verify:evidence` (`BUILD:7`,
  timeout 900):
  `bin/verify-evidence.ts`;
  Node;
  hosted yes;
  duration none.
- `//package/forbidden-strings/cli:verify:markdown` (`BUILD:24`,
  timeout 900):
  renders docs (`bin/render-docs.ts`);
  Node;
  hosted yes;
  duration none.
- `//package/linter/kotlin:verify:central` (`BUILD:110`,
  `manual`,
  timeout 900,
  env 8):
  verifies central publication layout;
  needs Gradle/JDK and network;
  hosted conditional;
  duration none.
- `//package/linter/kotlin:verify:publication:consumer` (`BUILD:92`,
  `manual`,
  timeout 900):
  consumer publication check;
  needs JDK/Gradle/network;
  hosted conditional;
  duration none.
- `//package/music-player/design:verify:cover-picker:revisit` (`BUILD:1075`,
  timeout 900):
  runs build/validate steps for cover-picker;
  Node;
  hosted yes;
  duration none.
- `//package/music-player/design:verify:first-run:access` (`BUILD:342`,
  timeout 900):
  build/validate for first-run access pages;
  Node;
  hosted yes;
  duration none.
- `//package/music-player/design:verify:search:filename-comparison` (`BUILD:240`,
  timeout 900):
  build/validate for search comparison pages;
  Node;
  hosted yes;
  duration none.
- `//package/music-player/design:verify:template-editor` (`BUILD:693`,
  timeout 900):
  build/validate template editor;
  Node;
  hosted yes;
  duration none.
- `//package/music-player/desktop-app:verify:container` (`BUILD:411`,
  timeout 900,
  rdep `//:podman`,
  env 3):
  container verification;
  needs Podman/image;
  hosted conditional;
  duration none.
- `//package/music-player/desktop-app:verify:signing` (`BUILD:566`,
  timeout 900):
  self-signed signing pipeline check (`console.log('self-signed signing pipeline OK...')`);
  needs signing tools;
  hosted yes;
  duration none.
- `//package/nested-wayland-session/cli:verify:container` (`BUILD:429`,
  timeout 900):
  container verification wrapper;
  needs Podman/image;
  hosted conditional;
  duration none.
- `//package/pi-plugin/agent-settled-notification:verify:extension` (`BUILD:280`,
  timeout 900):
  extension verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/agent-settled-notification:verify:pi-runtime` (`BUILD:294`,
  timeout 900):
  Pi runtime verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/ask-user-question:verify:extension` (`BUILD:236`,
  timeout 900):
  extension verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/ask-user-question:verify:terminal` (`BUILD:281`,
  timeout 900,
  rdep `//:odytty`):
  terminal wrapper;
  needs `//:odytty`;
  hosted conditional;
  duration none.
- `//package/pi-plugin/ask-user-question:verify:terminal:run` (`BUILD:299`,
  timeout 900,
  rdep `//:odytty`):
  terminal request/answer run;
  needs `//:odytty` and dist;
  hosted conditional;
  duration none.
- `//package/pi-plugin/bash-poke:verify:extension` (`BUILD:250`,
  timeout 900):
  extension verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/cost-dismissal:verify:extension` (`BUILD:236`,
  timeout 900):
  extension verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/current-time-context:verify:extension` (`BUILD:236`,
  timeout 900):
  extension verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/goal:verify:extension` (`BUILD:252`,
  timeout 900):
  extension verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/goal:verify:pi-runtime` (`BUILD:266`,
  timeout 900):
  Pi runtime verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/guardrail:verify:extension` (`BUILD:236`,
  timeout 900):
  extension verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/guardrail:verify:pi-runtime` (`BUILD:250`,
  timeout 900):
  Pi runtime verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/model-retirement:verify:extension` (`BUILD:236`,
  timeout 900):
  extension verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/model-retirement:verify:host` (`BUILD:297`,
  timeout 900,
  env 1):
  host verify wrapper;
  hosted yes;
  duration none.
- `//package/pi-plugin/neuralwatt:verify:extension` (`BUILD:236`,
  timeout 900):
  extension verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/openai-fast:verify:extension` (`BUILD:201`,
  timeout 900):
  extension verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/openai-fast:verify:installed` (`BUILD:248`,
  `manual`,
  timeout 900,
  env 12):
  installed Pi plugin verification;
  needs installed Pi;
  hosted conditional;
  duration none.
- `//package/pi-plugin/openai-fast:verify:live` (`BUILD:266`,
  `manual`,
  timeout 900,
  env 11):
  live provider verification;
  needs provider credentials/network;
  hosted no without secrets;
  duration none.
- `//package/pi-plugin/qwen-token-plan-individual:verify:extension` (`BUILD:264`,
  timeout 900):
  extension verify;
  Node;
  hosted yes;
  duration none.
- `//package/pi-plugin/qwen-token-plan-individual:verify:host` (`BUILD:326`,
  timeout 900,
  env 1):
  host verify wrapper;
  hosted yes;
  duration none.
- `//package/pi-plugin/rate-limit-fallback:verify:extension` (`BUILD:252`,
  timeout 900):
  extension verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/rate-limit-fallback:verify:quota-deadline` (`BUILD:267`,
  timeout 900,
  rdep `//:pi`):
  live quota deadline check with Pi;
  needs `//:pi` and network/provider;
  hosted no without provider/secret;
  duration none.
- `//package/pi-plugin/spawn:verify:extension` (`BUILD:236`,
  timeout 900):
  extension verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/statusline:verify:extension` (`BUILD:236`,
  timeout 900):
  extension verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/terminal-title:verify:extension` (`BUILD:236`,
  timeout 900):
  extension verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/thinking-default:verify:extension` (`BUILD:236`,
  timeout 900):
  extension verify;
  Node/sandbox;
  hosted yes;
  duration none.
- `//package/pi-plugin/vercel-token-pass:verify:extension` (`BUILD:264`,
  timeout 900):
  extension verify;
  Node;
  hosted yes;
  duration none.
- `//package/terminal/app:verify:container` (`BUILD:535`,
  timeout 900,
  rdep `//:podman`,
  env 2):
  container verification;
  needs Podman/image;
  hosted conditional;
  duration none.

#### 2.7 Wrappers and non-test tasks excluded from the per-test lists

- `buildAndTest` (93):
  every entry is a build-then-`:test` wrapper.
  None is invoked by a workflow.
  The root `//:buildAndTest` (`BUILD:1140`) wraps `//:test`;
  package entries follow the same pattern,
  for example `//package/advisor/claude-code-mcp:buildAndTest` (`BUILD:266`).
  Their underlying `test.unit` suites are covered per changed package when the package has one.
  Full list with `BUILD` lines:
  `keep/uncovered-cat-buildAndTest.txt`.
- `inspect` (47):
  measurement and diagnostic tasks such as `//package/ide/app:inspect:bundle` (`BUILD:196`) and `//package/nested-wayland-session/cli:inspect:*` (`BUILD:168-599`);
  several need `slint-viewer`,
  DBus,
  or a session.
  They are not test gates.
  Full list:
  `keep/uncovered-cat-inspect.txt`.
- `audit` (1):
  `//package/ssg/aquati.cat:audit:weight` (`BUILD:463`,
  timeout 900):
  runs `package/page-weight/cli/src/index.ts` over built site;
  measurement,
  not a test.

#### 2.8 Rust crate tests check (landed on main) and browser tests job (in work)

The Rust tests check is in `.github/workflows/push-checks.yml:906-968` (job `rust-tests`,
condition at line 910) and in `ci-push-checks-catalogue.data.ts:573-590` (id `rust-tests`,
reads `package/`,
`.cargo/config.toml`,
`chromapm.lock.json`,
`pants.toml`).
It selects changed crates only;
it does not test every crate on every push.
Its 59 newly reached crate tests are:

`//package/async-prompt/cli:test` 230287 ms;
`//package/before-enter/cli:test` 156402 ms;
`//package/browser-selector/desktop-app:test` 97442 ms;
`//package/browserslist/core-rust:test` 56338 ms;
`//package/catalog-specifier/core-rust:test` 6609 ms;
`//package/chromapm/cli:test` 245873 ms;
`//package/codex-plugin/bash-limit:test` 28201 ms;
`//package/cpu-temperature/cli:test` 11289 ms;
`//package/debounced-folder-watch/core-rust:test` 18700 ms;
`//package/dependency-catalog/core-native:test` 7186 ms;
`//package/dependent-version-bump-check/core-rust:test` 4642 ms;
`//package/desktop-notification/core-rust:test` 21748 ms;
`//package/disposable-test-folders/core-rust:test` 8840 ms;
`//package/drive-answer/core-rust:test` 5792 ms;
`//package/drive-unmount-notice/core-rust:test` 21530 ms;
`//package/file-enforcer/cli:test` 54688 ms;
`//package/file-enforcer/core-rust:test` 55279 ms;
`//package/file-manager/app:test` 90451 ms;
`//package/file-manager/variant-gtk-sticky:test` 153548 ms;
`//package/file-manager/variant-qt:test` 220598 ms;
`//package/file-read-ahead/core-rust:test` 9519 ms;
`//package/fix-packages-after-copying-a-folder/core-rust:test` 12970 ms;
`//package/forbidden-strings/cli.fuzz:test` 199723 ms;
`//package/forbidden-strings/core:test` 19970 ms;
`//package/forbidden-strings/core.bench:test` 219908 ms;
`//package/forbidden-strings/core.fuzz:test` 39097 ms;
`//package/fs-id/c-library:test` 5524 ms;
`//package/fs-id/cli:test` 14887 ms;
`//package/fs-id/core-rust:test` 6135 ms;
`//package/git-policy/cli.bench:test` 344688 ms;
`//package/git-policy/cli.fuzz:test` 242459 ms;
`//package/ide/app:test` 16546 ms;
`//package/installing-a-user-unit/core-rust:test` 301?;
`//package/jsonc-edit/core-rust:test` 10521 ms;
`//package/jsonc-edit/core-rust.fuzz:test` 14837 ms;
`//package/linter/monochromatic-lint-closure:test` 91002 ms;
`//package/linter/monochromatic-lint.fuzz:test` 83692 ms;
`//package/media-controls/core-rust:test` 301?;
`//package/mounted-volumes/core-rust:test` 3137 ms;
`//package/music-player/paired-text:test` 5249 ms;
`//package/music-player/search-core:test` 53470 ms;
`//package/music-player/sound-output-recovery:test` 2434 ms;
`//package/music-player/truepeak-core:test` 49870 ms;
`//package/music-player/truepeak-core.bench:test` 11198 ms;
`//package/nested-wayland-session/cli:test` 104357 ms;
`//package/nested-wayland-session/starting-a-program-in-a-test-rust:test` 301?;
`//package/old-leftover-removal/core-rust:test` 3312 ms;
`//package/parallel-work-within-a-budget/core-rust:test` 9922 ms;
`//package/pnpm-shadow/cli:test` 82697 ms;
`//package/podman/lean:test` 16385 ms;
`//package/search-shadow/cli:test` 64985 ms;
`//package/starting-and-watching-programs/core-rust:test` 44323 ms;
`//package/terminal/app:test` 803267 ms;
`//package/trash-and-put-back/core-rust:test` 13313 ms;
`//package/wg/cli-quicker-exempt:test.unit` 301?;
`//package/xml-edit/core-rust:test` 2633 ms;
`//package/xml-edit/core-rust.fuzz:test` 16589 ms;
`//package/zfs/request-to-openzfs-kernel-device:test` 14316 ms;
`//package/time-growth-with-input-size/core-rust:test` 301?.

The `301?` entries are crates without a measured entry in `CRATE_TEST_MILLISECONDS`;
they take `DEFAULT_CRATE_TEST_MILLISECONDS = 30_000` (`ci-push-checks-rust-tests-times.data.ts:14-15`).
Runner needs beyond Ubuntu packages are in `CRATE_TEST_RUNNER_NEEDS`:
fish/zsh for `async-prompt/cli`,
`before-enter/cli`,
`file-enforcer/cli`,
`file-enforcer/core-rust`;
DBus and nested-wayland build for `file-enforcer/cli`;
QML packages for `file-manager/variant-qt`;
dylint tools for `linter-closure`;
DBus/Orca/bubblewrap/user namespaces/Mesa for `nested-wayland-session/cli`;
Zig for `terminal/app`;
bubblewrap/user namespaces for `wg/cli-quicker-exempt`;
cargo-shadow and container-tests for `zfs/request-to-openzfs-kernel-device` (`ci-push-checks-rust-tests-runner-needs.data.ts`).
The 29 Cargo folders left out by this check are listed in `keep/coverage4-summary.json` `rustLeft` and are:
12 doc measuring programs and 1 `fy/cli-rust/tests/runner-registry-prefetch` with no test target;
`package/git-policy/cli`,
`package/jsonc-edit/core-rust.bench`,
`package/music-player/android-app/rust`,
`package/music-player/android-app/uniffi-bindgen`,
`package/mutation-test/cli-cargo-mutants`,
`package/zfs/request-to-openzfs-kernel-device.fuzz` with no test target;
four explicit exemptions (`cargo-shadow/cli:test` and three Windows firewall crates);
and five crates whose tests another push check runs (`forbidden-strings/cli`,
`fy/cli-rust`,
`git-policy/cli.container-tests`,
`git-policy/cli.e2e`,
`git-policy/cli.mutation`,
`linter/monochromatic-lint`).
The exemptions and `coveredBy` reasons are in `ci-push-checks-rust-tests-exemptions.data.ts:18-37`.

Browser tests job,
in work:
branch worktree `.claude/worktrees/ci-pages-are-tested-in-browsers-on-every-change` at `f635a4c3ef2`;
commit `9268a8213e8` adds the `browser-tests` job and `ci-push-checks-browser-tests-*.ts` files,
but neither is on `main`.
`git merge-base --is-ancestor 9268a8213e8 HEAD` exited 1.
`f635a4c3ef2` is intentionally broken (`package/wc/app/src/page.browser.test.ts` five lines).
Until it lands,
no push job runs browser files;
`npm-publish.yml:8-15` runs `//:test.browser` only for `fs-path/core` and `logger/core`.

### 3. Every test file no task runs

Repository module `package/monorepo-task/core-exec/src/package-test-kinds-reach.ts` reports `8223` test files under package folders and `0` unrun (`repo-test-coverage.mjs` over current tracked files;
`test-files-run.json`).
That `0` means every file has a task,
watcher,
or README owner according to the repository's own reach rules,
not that a workflow runs it.
Of the `8223`:

- `2398` TypeScript unit test files map to `//:watch.test.unit`;
  every one sits in a folder that also has a `test` or `test.unit` target (computed with `targets.json`),
  and `root-unit-test-discovery.ts` runs unit files in changed packages under `package-tests`.
  The watcher itself is not CI (`BUILD:1080`).
- Eight `.expensive.unit.test.ts` files map to the watcher with the `--all` option;
  each is also named by a real task or README:
  `llm/image-diff/src/client.expensive.unit.test.ts` (`llm/image-diff:test.live`),
  `monorepo-task/core-exec/src/tsrs-filter.expensive.unit.test.ts` (`core-exec:test.tsrs-failure`),
  three `mvm/cli` provision tests (`test.hetzner`,
  `test.ovh`,
  `test.gcloud`),
  `pi-plugin/bash-poke/src/tui.expensive.unit.test.ts` (`test.tui`),
  `vmsync/cli/src/lifecycle.expensive.unit.test.ts` (`test.e2e`),
  and `monorepo-task/core-exec/src/daily-update-whole-path.expensive.unit.test.ts` (README documents it and it runs with `--all`,
  `core-exec/README.md:1040`,
  `doc/planning/toolchain-always-latest.md:1443`).
- Active `.browser.test.ts`:
  `16` files (the 17th is under `package-paused/`).
  Only `6` of those active files are reached by a workflow today,
  through `npm-publish.yml` for `fs-path/core` (1 file),
  `logger/core` (4 files),
  and `logger/core.fuzz` (1 file).
  The other `10` active files are only runnable through the generic root `//:test.browser` or package `test.browser` task with an explicit file argument,
  and no workflow passes them on `main`:
  `package/done/app/src/user-flows.browser.test.ts`,
  `package/done/variant-postcss/src/page.browser.test.ts`,
  `package/doodle-widget/app/src/page.browser.test.ts`,
  `package/rss/app/src/reader.browser.test.ts`,
  `package/syllable-break-demo/app/src/page.browser.test.ts`,
  `package/terminal-recording/player-page/src/page.browser.test.ts`,
  `package/terminal-recording/readme-images/src/readme-picture.browser.test.ts`,
  `package/test-harness/core/src/sinon.browser.test.ts`,
  `package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts`,
  `package/wc/app/src/page.browser.test.ts`.
- Active `.e2e.test.ts`:
  `5` files,
  all under `package/dom/core/src`:
  `prompt.e2e.test.ts`,
  `redirectingTo.e2e.test.ts`,
  `replicateElement.e2e.test.ts`,
  `set/cssFromParam.e2e.test.ts`,
  `test-setup.e2e.test.ts`.
  No workflow runs `//:test:e2e`,
  which is `manual` (`BUILD:1043`).
- Outside `package/`:
  `1908` files were classified as tests by the repository's `testLanguageByName`,
  which only considers paths under `package/` (`package-test-kinds-test-files.ts:66-81`).
  Breakdown:
  - `package-paused/`:
    `1899` test files among `5686` tracked files,
    `0` `BUILD` files.
  - `package-deprecated/`:
    `4` test files among `42` tracked files,
    `0` `BUILD` files.
  - `doc/`:
    `5` files:
    - `doc/audit/regex-necessity/pattern-analysis.unit.test.ts` has `describe`/`it` (`lines 13-16`) and no `BUILD`,
      workflow,
      or task names it.
    - `doc/troubleshooting/typescript-7-lsp-exit-context-canceled-probe.unit.test.ts` has `describe`/`it` (`lines 34-37`) and no `BUILD`,
      workflow,
      or task names it.
    - `doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20-evidence/measuring-program/rust/harness/src/scale_library_tests.rs`,
      `doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20-evidence/measuring-program/rust/harness/src/scale_library_tests.rs`,
      and `doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs-evidence/measuring-program/rust/src/scale_library_tests.rs` are helper modules with no `#[test]` and no `#[cfg(test)]`;
      they generate synthetic libraries for measuring programs (`main.rs:23-24`,
      `main.rs:20-21`,
      `main.rs:18-19`).
      They are name-only test classifications,
      not tests.

Paused/deprecated trees contain no `BUILD` files (`git ls-files 'package-paused/**/BUILD' 'package-deprecated/**/BUILD' | wc -l` returned `0`).
The root watcher's `--archived` flag (`BUILD:1080` script) can include archived test files during local development,
but no workflow starts it.

### 4. Workflow-named tasks that no longer exist

None found among the task addresses named by repository workflows and actions.

- `workflow-task-refs.txt` holds `51` addresses extracted from `.github/workflows/*.yml` and `.github/actions/*/action.yml`.
  Canonicalizing `.` to `:` and matching against `targets.json` gave `missing 0`.
  The sole non-task match is `//127.0.0.1:17677`,
  a URL host and port,
  not a Pants target.
- `package/monorepo-task/core-exec` task strings that look like addresses are templates or test fixtures,
  for example `//a:b`,
  `//folder:name`,
  and `//package/a/b:...` in `ci-push-checks-*.unit.test.ts`;
  they are not workflow invocations.
- The handover does record a closure unit test naming three package folders that are gone (`doc/handover/ci-defects-and-the-work-that-fixes-them.md:405-409`,
  `ci-push-checks-closure-rust.unit.test.ts:383-385,430`).
  That is a test fixture issue,
  not a workflow task reference.
- Six deleted/renamed workflows remain active on GitHub according to the handover (`doc/handover/ci-defects-and-the-work-that-fixes-them.md:397-403`),
  but they are not files in this repository and were not probed through GitHub API in this read-only session.

### 5. Bring-up order

Ordered by what can start on a hosted `ubuntu-latest` runner and by the existing job that already has the needed setup.

1. **Pure Node and checkout checks in `quick` or `heavy-linux`:**
   - `//package/forbidden-strings/cli:test.scripts` (`BUILD:41`),
     `//package/monorepo-task/core-exec:test:ci-scan` (`BUILD:425`),
     `//package/monorepo-task/core-exec:test:tsrs-failure` (`BUILD:441`),
     `//package/monorepo-task/pants-build:check:builds` (`BUILD:188`),
     `//:check:files` (`BUILD:1958`),
     and the bundle/generated checks (`bash-output-filter:check:bundle`,
     `agent-settled-notification:check:bundle-imports`,
     `neuralwatt-listing:check:listing-recording`,
     `qwen-token-plan-individual-listing:check:generated`,
     `pi-plugin/neuralwatt:check:pi-default-limits`).
   - `//package/config/tofu:test` and its cached resolver tasks (`BUILD:199,233,259,285,302`),
     with the two `:network` variants kept separate because they need `usage_host` and live network (`BUILD:250,276`).
   - `//package/music-player/design` custom Node tests (`BUILD:53-1119`),
     excluding `test:offline-pages:render` until `agent-browser`/Chromium is installed.
   - `//package/open-code-review-issue/cli:test:integration` (`BUILD:252`),
     `//package/oxlint-plugin/prefer-readonly-parameter-type:test:external-channel-workers` (`BUILD:264`),
     `//package/ide/app:test:nextest-config`,
     `:test:bin`,
     `:test:design` (`BUILD:392,409,426`),
     and `//package/cargo-shadow/cli:test:filter` only as a helper.
   - `//package/music-player/android-app:test:heading` and `:test:file-details` already run inside the Android job's broader `test.unit.app`;
     no extra job is needed for those subsets.
     `music-player-android-app` is the existing job for Android tooling (`.github/workflows/push-checks.yml:1489-1502`).

2. **Node verification and check tasks in `heavy-linux`:**
   - All `verify:extension` tasks (`pi-plugin/*:verify:extension`,
     `advisor/pi-plugin:verify:extension`,
     `agent-settled-notification:verify:extension`,
     and the sandbox/Node `verify:*` targets listed in section 2.6) need Node and sandbox outputs,
     not Podman.
   - `forbidden-strings/cli:verify:evidence`,
     `:verify:markdown`;
     `music-player/design:verify:*`;
     `music-player/desktop-app:verify:signing`.
   - Check tasks that need user/systemd state (`claude-cpu-cap/daemon:check:installed-unit`,
     `garage-file-sync/linux-client:check:installed`,
     `hardware-error/watch:check:installed-unit`) should stay out of hosted automated bring-up until a disposable user manager is provided.

3. **Linux Podman and container tests in `heavy-linux` (90-minute timeout):**
   - `forbidden-strings/cli` seven container tests (`BUILD:154,202,249,296,343,390,437`),
     then its guarded mutation scopes if cost is acceptable.
   - `linter/monochromatic-lint` container targets (`BUILD:406,972,989,1006,1040,1057,1091,1265`) and host targets `test:syntax-only`,
     `test:layout`,
     `test:host`,
     `test:property` (`BUILD:372,389,423,1023`);
     `linter/monochromatic-lint.fuzz:test:planted` (`BUILD:105`) after cargo-shadow is available.
   - `ide/app` three Node suites plus the sixteen Podman suites (`BUILD:255-460,557-591,1163,1172`);
     `test:native` is measured at about 120 to 166 seconds after optimization,
     and `test:native:stress` is long;
     `test:annotations-native` needs GPU or Mesa.
   - `music-player/desktop-app:test:container` and `:test:release` (`BUILD:375,155`),
     with the 12 GiB/4 CPU container bound and release scale timeout 3600 s.
   - `nested-wayland-session/cli:test:*` (`BUILD:132,292,363`),
     `nested-wayland-session/starting-a-program-in-a-test-rust:test:wayland` (`BUILD:234`),
     `terminal/app:test:container` and `:test:wayland` (`BUILD:517,409`),
     `file-manager/app:test:wayland` (`BUILD:109`),
     `browser-selector/desktop-app:test:wayland` (`BUILD:152`),
     and `electron-infra/app-counter:test:wayland` / `variant-electron:test:wayland` (`BUILD:402,466`) after installing GTK/Electron,
     Wayland,
     Mesa llvmpipe,
     DBus,
     and nested compositor dependencies.
   - `terminal-recording/recorder:test:container` (`BUILD:126`),
     `search-shadow/cli:test:container` (`BUILD:313`),
     `dependency-catalog/cli-tighten.matrix:test:matrix` (`BUILD:88`),
     `mutation-test/cli:test:integration` (`BUILD:284`),
     `git-policy/cli:test:download-control` and `:test:git-image` (`BUILD:801,848`),
     and `forbidden-strings/core` mutation image/snapshot/run (`BUILD:159,177,239`) once Podman and CachyOS image pulls are enabled.
     Set `CONTAINER_LIMIT_DISK_WEIGHT=off` on hosted runners as the workflow already does (`push-checks.yml:1284-1289`;
     `ide-release.yml:150-153`).
   - `git-policy/cli:test:service-manager` (`BUILD:76`) and its install proof (`BUILD:117`) after proving `--systemd=always` containers work on the hosted runner;
     keep `build:concurrent:*` manual until its MVM/OVH environment is replaced with stand-ins that need no credentials.

4. **Browser job already in work:**
   - The branch `feat/monorepo-task-core-exec-push-checks-run-the-browser-tests` adds `browser-tests` and its files;
     it is the intended existing job for `//:test:browser`,
     the three browser variants,
     `package/test-harness/core:test:browser`,
     and the 16 active browser files.
     It is not on `main` and its worktree has a deliberately broken `wc/app` test commit,
     so it should land only after that commit is reverted and the job passes.
     `npm-publish.yml` remains the only workflow that runs any browser files today.

5. **Expensive fuzz,
   bench,
   mutation,
   and smoke runs in `heavy-linux` or the nightly schedule:**
   - 24 TypeScript fuzz runs (`css`,
     `jsonc`,
     `conf`,
     `deepmerge`,
     `make-asynchronous`,
     `matcher`,
     `p-limit`,
     `p-map`,
     `p-memoize`,
     `pify`,
     `quick-lru`),
     6 bench runs,
     33 mutation tasks,
     and 8 smoke tasks.
     They are hosted-conditional but should be selected on schedule or dispatch,
     not every push;
     the catalogue's job-selection model can run them in `heavy-linux` when selected,
     with Podman and Cargo fuzz installed where needed.

6. **Device,
   credential,
   and parent-session tasks stay manual or need a new environment:**
   - Android `test:instrumented` and `test:instrumented:device` (`BUILD:250,269`):
     no job has an Android device or emulator (`.github/workflows/push-checks.yml:1493-1497`;
     `package/monorepo-task/core-exec/README.md:3166`;
     `package/music-player/android-app/README.md:604`).
     The existing `music-player-android-app` job can build the APK but cannot run these without a device/emulator.
   - `file-manager/variant-gtk-sticky:test:wayland` (`BUILD:152`) needs a parent Wayland session (`tests/wayland_boundary.rs:140-150`);
     `music-player/desktop-app:test:e2e` (`BUILD:303`) needs GPU render node,
     PipeWire,
     user systemd,
     ImageMagick/Tesseract/wl-paste (`desktop-e2e/README.md:35-75`);
     `zfs/request-to-openzfs-kernel-device:test:guest-ownership` (`BUILD:576`) needs a guest/VM backend.
   - Credential/network tasks:
     `browserslist/core-rust:test:live` (`BUILD:301`,
     network),
     `llm/image-diff:test:live` (`BUILD:267`,
     paid Voyage/Gemini keys),
     `mvm/cli:test:hetzner`,
     `:test:ovh`,
     `:test:gcloud` (`BUILD:322,340,358`,
     credentials;
     without them they pass without testing,
     `handover:364-366`),
     `pi-plugin/openai-fast:verify:live` (`BUILD:266`),
     `pi-plugin/rate-limit-fallback:verify:quota-deadline` (`BUILD:267`),
     `wg/cli-quicker` `bypass`/`route` and `wg/cli-quicker-exempt:test:functional*` (`BUILD:333,434,92,111`,
     sudo/systemd),
     and `firewall/ivpn-ipv6-rule-repair:check*` (`BUILD:249,286`,
     root/iptables/systemd).

### 6. What was not checked

- No test,
  build,
  Pants command,
  workflow,
  or network request was run.
  Coverage is from static `BUILD` parsing,
  workflow/catalogue/program text,
  and dependency closure;
  it is not a trace of a GitHub run.
- The workflow scanner reads explicit task addresses after `pants` and `TASKS:` lines,
  catalogue task fields,
  drift logic,
  Android task constants,
  and the dynamic `package-tests`,
  `rust-tests`,
  `windows-firewall-tests`,
  and `npm-publish` rules.
  It does not execute workflow programs,
  inspect generated runtime task strings beyond those files,
  or verify that a selected step actually runs its named target.
- Runtime behavior,
  pass/fail status,
  and actual duration were not measured.
  Durations are reported only where a tracking data file or README already recorded them;
  most tasks have none.
- `testLanguageByName` only sees `package/` paths,
  so the 1,908 outside-package files were counted with its rules and inspected separately;
  files under `package-paused/` and `package-deprecated/` were not executed or analyzed for whether they still pass.
- Tasks in `inspect` (47),
  `audit` (1),
  and `buildAndTest` (93) were classified as wrappers or measurements,
  not per-test assertions.
  Their full addresses and `BUILD` lines are preserved in `keep/uncovered-all-460.txt` and `keep/uncovered-cat-*.txt`.
- The report does not re-audit whether a covered test actually asserts something;
  the existing review records separately that some tasks pass without testing (for example Android `test.unit` runs its TypeScript tests only,
  `package/monorepo-task/core-exec/README.md:3156`,
  `handover:359-362`;
  and `mvm` credential tests pass with missing credentials,
  `handover:364-366`).
- Hosted-runner feasibility is inferred from declared dependencies,
  scripts,
  and README statements.
  Podman/network behavior,
  GitHub runner image contents for Electron/GTK/Mesa,
  and service-manager `--systemd=always` support were not probed on a runner.
- GitHub-side state (six stale workflows reported in `handover:397-403`) was not queried through the GitHub API;
  only repository workflow/action files were checked for dead task references.

Supporting artifacts are in `~/temp/agent/ci-investigate-tests-that-run-nowhere-scratch/keep/`:
`uncovered-all-460.txt`,
`uncovered-cat-test.txt`,
`uncovered-cat-check.txt`,
`uncovered-cat-fuzz.txt`,
`uncovered-cat-bench.txt`,
`uncovered-cat-mutation.txt`,
`uncovered-cat-smoke.txt`,
`uncovered-cat-verify.txt`,
`uncovered-cat-buildAndTest.txt`,
`uncovered-cat-inspect.txt`,
`coverage4-summary.json`,
`candidates4.json`,
`all-details.json`,
`test-files-run.json`,
`outside-test-files-current.json`,
and `counts.txt`.
