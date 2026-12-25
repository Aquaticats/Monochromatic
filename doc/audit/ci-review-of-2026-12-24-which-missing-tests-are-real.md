# Which packages really lack a kind of test

A record of 2026-12-24,
kept as the reviewing agent wrote it.
Written by a Pi run on the reviewer or writer pool,
asked for by the Claude Code session "CI setup coverage and rule enforcement".
What became of each finding stands in [the CI defect register](../handover/ci-defects-and-the-work-that-fixes-them.md).
Paths under `~/temp/agent` are gone.

Read-only review:
no worktree file was changed and no test suite was run.
Evidence is in `~/temp/agent/ci-confirm-missing-test-kinds-scratch/keep/` (`report.md`,
`rows.jsonl`,
`inventory.txt`,
`hits.txt`).

## Real gaps, ordered by what breaks for a user

1. **`package/windows-firewall/pop-up-app`** (missing `runs-the-command`;
   shared helper:
   `spawn-built-command`).
   The built `wfwc-popup` protocol in `src/main.rs` reads one JSON question from stdin,
   prints an answer or refusal,
   and exits 0,
   1,
   or 2;
   unit tests cover the parser,
   state machine and answer writer in-process,
   but nothing starts the binary.
   Smallest test:
   spawn the built binary with an invalid JSON line on stdin and expect exit 2,
   a refusal line on stderr and empty stdout;
   spawn it with a valid question on Linux and expect exit 1 and the Windows-only refusal on stderr.

2. **`package/search-fetch/mcp`** (missing `runs-the-command`;
   shared helper:
   `spawn-built-command`).
   The bin entry in `src/index.ts` (`isDirectlyExecuted`,
   manifest version read,
   config load,
   stdio `serve`) is never started;
   `src/index.unit.test.ts` only calls `createSearchFetchServer(...).handleMessage` on the imported built module.
   Smallest test:
   spawn `node dist/final/node/index.mjs` with a disposable HOME and cwd,
   write one `server/discover` JSON-RPC line to stdin,
   compare the stdout response's server name and manifest version,
   close stdin,
   and expect exit 0.

3. **`package/terminal/app`** (missing `runs-the-command`;
   shared helper:
   `gui-command-launch`).
   The built `monochromatic-terminal` startup path (`install_backend`,
   `AppWindow::new`,
   `PtySession::spawn_shell`,
   stderr filter) is never started as a process;
   `main_tests.rs` runs the Slint window in-process on a software platform and other tests exercise library modules.
   Smallest test:
   start the built binary in the repo's nested Wayland compositor with `SLINT_BACKEND=software` and a fixture `SHELL` that prints a marker,
   close the window,
   and compare exit 0 and absence of startup or callback errors on stderr.

4. **`package/file-manager/app`** (missing `runs-the-command`;
   shared helper:
   `gui-command-launch`).
   `main` delegates to `run()`,
   which owns GTK startup and the `FM_START_DIR`,
   `FM_AUTOSPAWN`,
   `FM_AUTOPREVIEW` and `FM_QUIT_MS` hooks;
   unit tests cover model,
   fs,
   layout and widgets,
   but nothing starts the built binary.
   Smallest test:
   start the built binary in the nested Wayland compositor with `GDK_BACKEND=wayland`,
   `FM_START_DIR` at a fixture tree and a short `FM_QUIT_MS`,
   and expect exit 0 with the startup and self-quit log lines on stderr.

5. **`package/cpu-temperature/cli`** (missing `runs-the-command`;
   shared helper:
   `spawn-built-command`).
   The process wrapper (`main`:
   `Cli::parse`,
   `run`,
   stderr line,
   `ExitCode`) is never started;
   tests call `Cli::try_parse_from` and `run` in-process.
   Smallest test:
   spawn the built `set-max-cpu-temp --runtime-dir <tmp> 80`,
   expect exit 0 and the fixture target file reading 80;
   spawn it with `0` or no target and expect nonzero exit with the usage or error on stderr.

6. **`package/browserslist/core-rust`** (missing `runs-the-command`;
   shared helper:
   `spawn-built-command`).
   The binary wrapper in `src/main.rs` that writes `run()` output to stdout or `error: ...` to stderr with exit 0 or 1 is never started;
   `src/cli_tests.rs` calls `cli::run` in-process.
   Smallest test:
   spawn the built `monochromatic-browserslist` with `frobnicate`,
   expect exit 1,
   empty stdout and stderr starting `error: command line:`;
   spawn `resolve` against a fixture lock and pre-seeded cache and expect exit 0 with the rendered JSON targets on stdout.

7. **`package/dependency-catalog/cli-cube`** (missing `runs-the-command`;
   shared helper:
   `spawn-built-command`).
   `src/cli.ts` reads the catalog,
   probes every entry,
   renders HTML,
   writes a timestamped report and prints `Saved to <abs>`;
   tests cover modules,
   and the terminal recording is not a test of the command.
   Smallest test:
   spawn the built `cli.mjs` with cwd in a temporary workspace holding a one-entry `pnpm-workspace.yaml` and a pre-seeded `XDG_CACHE_HOME` (the fixtures in `asset/readme/files/`),
   then compare exit 0,
   one `Saved to ...html` stdout line,
   and the written HTML file.

8. **`package/android-exempt-unused/cli`** (missing `runs-the-command`;
   shared helper:
   `spawn-built-command`).
   The built entry's `runCli` startup,
   device discovery,
   and top-level error-to-exit mapping are never started;
   `changes.unit.test.ts` and `parse.unit.test.ts` only import built exports.
   Smallest test:
   spawn the built `index.mjs` with `PATH` holding a fake `adb` that prints only `List of devices attached`,
   and expect a nonzero exit,
   stdout containing the intro,
   and stderr naming `No authorized adb devices found`.

9. **`package/css/cli`** (missing `fuzz-or-growth`;
   shared helper:
   `unbounded-text-input`).
   `expandCssMixins` consumes arbitrary CSS and mixin text and recursively expands definition chains;
   no test feeds it a large or adversarial document,
   and the adversarial-corpus and nesting-depth tests in `package/css/core-edit/src/parse.unit.test.ts` cover the parser,
   not this package's mixin resolution.
   Smallest test:
   call `expandCssMixins` on generated CSS with N and 2N chained `@mixin`/`@apply` definitions (for example 10,000),
   assert bounded time growth and no stack overflow,
   and feed malformed CSS (unclosed comment or quote) expecting `CssParseError`.

10. **`package/linter/kotlin`** (missing `fuzz-or-growth`;
    shared helper:
    `unbounded-text-input`).
    `RequireKDoc` recurses through Kotlin declarations via `super.visitDeclaration`;
    `RequireKDocTest.kt` covers declaration kinds but no test feeds a very large or deeply nested Kotlin source through the rule.
    Smallest test:
    run detekt with the rule on a generated Kotlin file holding many nested and local declarations (for example 10,000) and assert the expected finding count,
    no `StackOverflowError` or OOM,
    and bounded time growth against a half-size input.

11. **`package/terminal-recording/readme-images`** (missing `runs-the-command`;
    shared helper:
    `spawn-built-command`).
    `src/cli.ts` `main` is called in-process by `src/build-images.unit.test.ts`,
    but the command users start,
    `bin/readme-images.ts` with its argv and `process.exitCode` wiring,
    is never started.
    Smallest test:
    spawn `node bin/readme-images.ts --help` and expect exit 0 with `USAGE` on stdout;
    spawn it with no arguments and expect exit 1 with `USAGE` on stderr.

12. **`package/terminal-recording/windows-desktop-video`** (missing `runs-the-command`;
    shared helper:
    `spawn-built-command`).
    `bin/windows-desktop-video.ts` command parsing,
    usage refusal and `record` flow are never started;
    `src/recording.unit.test.ts` only tests the recording modules in-process.
    Smallest test:
    spawn `node bin/windows-desktop-video.ts` with no arguments and expect exit 1 with the usage line on stderr;
    spawn `record <stale fixture scenario> --out <tmp.mp4>` and expect exit 1 with `outdated:` on stderr and no guest calls.

13. **`package/pnpm-override/shim-ungap-structured-clone`** (missing `unit`;
    standalone).
    The package's whole contract is `index.cjs`,
    which must export `globalThis.structuredClone` as the default callable;
    no test loads it.
    Smallest test:
    `require` `index.cjs`,
    assert the export is `globalThis.structuredClone` and that calling it on a nested object returns a deep-equal value that is a distinct reference.

14. **`package/music-player/desktop-e2e`** (missing `runs-the-command`;
    report only:
    gap is real).
    `src/cli.ts` `main` process entry is never started;
    `src/cli.unit.test.ts` only tests `parseCommandLine`.
    Smallest test:
    spawn `node src/cli.ts --unknown` and compare nonzero exit with stderr naming the unknown option.

15. **`package/music-player/readme-gallery`** (missing `runs-the-command`;
    report only:
    gap is real).
    `src/cli.ts` top-level `main` and `process.exitCode` wiring are never started or called by tests;
    unit tests cover helpers only.
    Smallest test:
    spawn `node src/cli.ts` with no arguments and expect exit 1 with stderr containing `the first word must be one of library, capture, capture-android, avif; it was nothing`.

Shared-helper groups:
`spawn-built-command` closes entries 1,
2,
5,
6,
7,
8,
11,
12,
14,
15;
`gui-command-launch` closes 3 and 4;
`unbounded-text-input` closes 9 and 10;
entry 13 is standalone.

## Covered elsewhere

- **`package/codex-plugin/bash-limit`** (missing `built-artifact`):
  `tests/support/mod.rs` `invoke_os` spawns `env!("CARGO_BIN_EXE_codex-bash-limit")`,
  used by `tests/budget.rs`,
  `tests/shell.rs` and `tests/validation.rs`;
  `nextest --release` runs the built release binary,
  not library code.
- **`package/electron-infra/app-counter`** (missing `browser`):
  `src/wayland-boundary-test.ts` (the `:test.wayland` task) hosts the built Electron app in the nested Wayland compositor,
  sends Tab and Space through compositor input,
  and asserts the rendered state file moves from count 0 to 1.
  It is Electron rather than `agent-browser` and does not assert absence of console errors,
  but the page and its interactive control are exercised.
- **`package/linter/monochromatic-lint-closure`** (missing `fuzz-or-growth`):
  `tests/ui/adversarial.rs`,
  run through `src/ui_tests.rs` (`ui`),
  feeds adversarial Rust shapes (shadowed names,
  nested closures,
  macro-expanded calls,
  `move` without captures,
  `let _ = n`,
  function-pointer callees) and compares compiler output;
  `tests/ui/known_gaps.rs` covers the named gap wrappers.
- **`package/music-player/design`** (missing `unit`;
  report only:
  gap is not real):
  23 `*-test.mjs` and `*-test.ts` files exist and are wired into BUILD `test.*` targets (for example `test.candidate-catalog`,
  `test.offline-pages`,
  `test.offline-pages.render`);
  the script missed their `-test.mjs` names.
- **`package/mutation-test/cli-unused-export`** (missing `runs-the-command`):
  `src/find-unused.unit.test.ts` "cli entry" starts the built `dist/final/node/cli.mjs --json` and compares stdout;
  success exit is implicit through `execFile` rejection.
  The `--check` exit 1 path is not separately asserted.
- **`package/repository-link/check`** (missing `runs-the-command`):
  `src/bins.unit.test.ts` spawns the built `dist/final/node/` `check.mjs`,
  `run.mjs`,
  `record.mjs` and `launch.mjs` and compares exit status,
  stdout and stderr.
- **`package/repository-move/cli`** (missing `runs-the-command`):
  `src/guided-runner.unit.test.ts` spawns the built `dist/final/node/run-repository-move.mjs` for status and dry runs,
  and `src/move-fixture-run.ts` spawns the built `move-repository.mjs` and compares status,
  stdout and stderr.
- **`package/wg/cli-allowedips`** (missing `runs-the-command`):
  `src/cli.unit.test.ts` and `src/cli-input.unit.test.ts` use `src/test-fixtures.ts` `runCli` to spawn the built `dist/final/node/index.mjs` and compare exit code,
  stdout and stderr.

## Nothing to test (written exemptions)

- **`package/config/cosign`** (missing `unit`):
  Configuration data only;
  the package holds a committed cosign public key,
  README and manifest,
  with no code.
- **`package/config/dotfiles`** (missing `unit`):
  Configuration data only;
  the package holds OdyTTY and KDE terminal preference files copied into the VM image,
  with no code.
- **`package/config/dprint`** (missing `unit`):
  Configuration data only;
  the package holds shared dprint JSON presets and manifests,
  with no code.
- **`package/done/variant-postcss`** (missing `fuzz-or-growth`):
  It has no text-reading code of its own;
  `src/client/css.ts` delegates every `@apply` expansion to `@monochromatic-dev/css-cli`'s `expandCssMixins`,
  whose tests live in `package/css/cli`.
  The script guessed reads-text from `postcss` in the name.
- **`package/learning/rust`** (missing `unit`,
  `browser`):
  A learning exercise;
  the package is static lesson and reference HTML pages plus Markdown notes with no code,
  build tasks or shipped behaviour,
  and its README says routine edits need no browser verification.
- **`package/pi-plugin/auto-mode`** (missing `unit`,
  `built-artifact`):
  A placeholder;
  `src/index.ts` exports nothing while the ground-up rebuild is paused,
  `unit_test_exempt_packages.json` already exempts it for that reason,
  and the README says no replacement plugin or `dist` exists.
- **`package/pi-plugin/refresh-before-load`** (missing `built-artifact`):
  No built artifact exists;
  Pi loads `./src/index.ts` directly through `package.json` `pi.extensions`,
  and the unit tests import that same source,
  so a built-copy test would prove nothing about what Pi runs.
- **`package/search-fetch/dsh-plugin`** (missing `unit`):
  Bundle manifest data only;
  it holds `package.json`,
  `cordis.patch.yml`,
  locale JSON and an icon SVG,
  with no executable code,
  and simply points DSH at the search-fetch MCP server.

## Packages not reached and out-of-list notes

- Not reached among the listed packages:
  none.
- Left out as instructed:
  the 11 `package/claude-code-plugin/*` packages (`bash-output-filter`,
  `claude-spawn`,
  `correction-reminder`,
  `cost-dismissal`,
  `guardrail`,
  `hook-type`,
  `prompt-time`,
  `research-agent`,
  `session-start-housekeeping`,
  `terminal-title`,
  `verbose-tool-output`).
- Out-of-list packages named in the brief:
  `package/mvm/cli` and `package/cargo-shadow/cli` have no listed kind missing (only `speed`,
  which is outside this brief),
  and `package/git-policy/*` has none.
