# Troubleshooting Guide

This page links troubleshooting documents by category;
it does not list every document in this folder,
so search this folder for an issue that is not linked here.

## Categories

### [TypeScript & Configuration](typescript.md)

Issues related to TypeScript configuration,
dprint,
and other development tools:

- TypeScript path warnings with dprint
- [Learning Rust canonical HTML conflicts with dprint and Stylelint](dprint.md#bug-4-learning-rust-html-conflicts-with-repository-formatting-policy)
- Type predicate assignment errors with complex conditional types
- [`tsrs` 7.1.0-rc.5 Rust panics end compiler checks with exit status 5](tsrs-rust-panic-exits-as-not-implemented.md)

### [Testing](testing.md)

Problems with test execution and test suite organization:

- Duplicate describe blocks causing missing or misattributed test output
- Test suite organization best practices
- [Sinon drops an injected undefined exception](sinon-undefined-exception-sentinel.md)
- [chai 6.3.0 `truncateThreshold` cuts failing compare values](chai-failure-value-truncation.md),
   and any finite replacement threshold is non-monotonic
- [nextest counts a test that reports it did not run as passed, and shows nothing it printed](nextest-hides-a-passing-tests-output.md)

### [LFS R2 Worker](lfs-r2-worker-error-1102.md)

- Cloudflare Error 1102 on git-lfs batches:
  one R2 `head` per object exhausts the 10 ms CPU limit

### [Editor Setup](editors.md)

Editor installation and configuration issues:

- VS Code development container setup
- Helix editor installation on Debian/Ubuntu
- Editor-specific configuration problems

### [Dependencies & Package Management](dependencies.md)

Package management and dependency resolution problems:

- pnpm workspace configuration issues
- Dependency resolution conflicts
- [PNPM offline verifier metadata mirrors](pnpm-offline-verifier-metadata-mirrors.md)
- [A `catalog:` specifier inside a `file:` dependency cannot be installed](pnpm-file-dependency-catalog-spec.md)
- [A store link for a `link:` override can dangle, and `pnpm install` will not repair it](pnpm-store-link-dangling-override.md)
- [The container matrix cannot start a scenario on a store-linked checkout](catalog-tighten-matrix-cannot-start.md):
   symlinked `node_modules` point outside the read-only repo mount,
   and the shadowed pnpm's extra version line is not a spec corepack accepts
- [Pi update allowScripts warnings](pi-update-allow-scripts.md)
- [Rootless Podman 6.2.1 reports `invalid internal status` when it cannot join or create its pause process](rootless-podman-invalid-internal-status-when-pause-process-status-is-read.md),
  and `podman system migrate` replaces the pause process
- [A limit one rootless Podman container writes in `/proc/sys/user` holds for every other container too](rootless-podman-containers-share-the-limits-in-proc-sys-user.md):
  since a trial wrote `0`,
  no program in any container could watch a file
- [Buildah context mounts can keep a ZFS worktree busy](buildah-context-overlay-keeps-a-zfs-worktree-busy.md).

### [Performance Optimization](performance.md)

Performance-related issues and optimizations:

- Build preparation optimization strategies
- WSL performance improvements
- File system vs binary execution trade-offs

### [Configuration Format Issues](toml.md)

Problems with configuration file formats and why TOML can be problematic:

- TOML table repetition and silent overwrites
- Configuration debugging nightmares
- Better alternatives to TOML (JSON,
   YAML,
   JSON5)
- Real-world examples of TOML-caused production incidents

### [Figma and browser automation](figma-browser-automation.md)

The WebGL wall:
why AI agents cannot meaningfully automate Figma through browser tools:

- Canvas content is invisible to DOM inspection and browser automation
- Figma MCP covers node structure but not comments,
   prototypes,
   or annotations
- No automated solution exists for prototype review or comment extraction
- Workarounds require human-in-the-loop screenshotting

### [pi-safeguard](pi-safeguard.md)

Security guardrail false positives and judge model selection:

- `pathSignals` flags every file as a system path when home is under `/var/home/` (Fedora,
   NixOS)
- pi-budget-model fails to find a judge model when the active model is the latest major version

### [Pi auto-mode repeated Git path probes](pi-auto-mode-repeated-git-path-probes.md)

Why guarded reads emit missing-Git debug records for expected workspace bin paths:

- auto-mode probes every `PATH` directory concurrently before selecting real Git
- linked-worktree allowlist discovery repeats resolution for each guarded read
- broad workspace-bin `PATH` inheritance is expected and needed,
   not the defect

### [A merged Pi plugin change is not what a run loads](a-merged-change-to-a-pi-plugin-is-not-loaded-because-pi-loads-a-built-file-nothing-rebuilds.md)

Why a fix that merged into `main` did not change what a run did:

- Pi loads the built file each plugin's `pi.extensions` names,
   and a merge rebuilds nothing
- a plugin inlines sibling packages,
   so five built files were stale with no newer file of their own
- the start now rebuilds them against the main checkout's commit,
   and the hand command is named

### [Pi 0.87 extension API breakage](pi-0-87-extension-api-breakage.md)

Why auto-mode failed every guarded call and reviewers lost their prompt after the Pi 0.87 update:

- hand-copied transcript projection threw on the new `system` message role
- direct provider dispatch skipped `normalizeContext()`,
   sending no system prompt and no tools
- silent `lint:types` hid the accompanying type errors

### [`lint:types` silent pass](task-tsc-shared-chunk-silent-pass.md)

Why every package type check exited 0 without running `tsc`:

- `testing.ts` imported the `tsc-filter.ts` command-line entry
- rolldown moved its `import.meta.main` guard into a shared chunk where it is false

### [Pi goal stale global blocker](pi-goal-stale-global-blocker.md)

Retired `@narumitw/pi-goal` behavior and migration:

- paused or interrupted goals block unrelated built-in and custom tools
- cached package files are not active configuration
- migrate globally to repository-owned `@monochromatic-dev/pi-plugin-goal`

### [OpenAI OAuth requests hit Cloudflare 520](openai-api-oauth-cloudflare-520.md)

Why pi's OpenAI models fail while `status.openai.com` reads fully operational:

- valid ChatGPT OAuth tokens get Cloudflare `520` origin errors on `api.openai.com`
- unauthenticated and invalid-credential requests to the same host still return clean `401` JSON
- the same model ids answer through the `llmgateway-devpass` provider and through `codex exec`

### [C-Like Comment Syntax](c-like-comments.md)

Issues with C-style comment syntax that affect multiple programming languages:

- Block comment nesting limitations and why `/* */` comments cannot be nested
- Commenting out code that contains existing block comments
- IDE comment features and best practices
- Language-specific comment syntax differences

### [Aquascope connectors in Firefox](aquascope-firefox-connectors.md)

Aquascope interpreter connector lines can disappear in Firefox:

- Chromium paints generated LeaderLine SVG connectors while an observed Firefox view omits them
- Pointer dots and targets still describe the same embedded interpreter state
- Exact Firefox rendering mechanism remains unconfirmed

### [iOS Safari touch events](ios-safari-touch.md)

iOS Safari claims `touch-action: none` support but does not reliably honor it:

- `pointercancel` fires despite `touch-action: none` on the target element
- Long-press triggers system context menu instead of application gesture
- Three-part workaround:
   `touchstart`/`touchmove` preventDefault,
   `pointerdown` preventDefault,
   `-webkit-touch-callout: none`
- Twelve years of WebKit bug 133112 and counting

### [Bundling](bundling.md)

Client-side bundling issues where Node.
js code leaks into browser bundles:

- `node:` protocol dynamic imports cause CORS errors in browser consoles
- Environment guards for dual-target modules

### [Barrel `export *` drops an ambiguous name](barrel-star-export-drops-ambiguous-names.md)

A symbol exported by two barrels vanishes from the package at runtime:

- `oxlint` and the bundler pass,
  and the built file contains both function bodies
- `tsc` DOES catch it,
  as TS2308,
  for values as well as types;
   an earlier claim to the contrary is corrected in the document with a reduction
- The only symptom otherwise is `does not provide an export named` at an import three steps away
- How to ask the built package what it actually exports

### [A finished process that will not exit](finished-process-does-not-exit.md)

A run wrote its results,
printed its completion line,
and held the process for three more minutes:

- `Promise.race` does nothing to the loser,
  and `wait` is a bare `setTimeout` with no handle,
   so a won race leaves a live timer holding the event loop
- The first diagnosis blamed leaked sockets and was wrong;
   the source said otherwise in a minute
- Why the leak test had to spawn a child process rather than count timers in-process

### [NUL bytes land invisibly in source](nul-bytes-land-invisibly-in-source.md)

A control character written where a space was intended,
committed,
and found only when an `Edit` would not apply:

- `rg` and `grep --perl-regexp` both report nothing on a file full of them
- `tr --delete --complement`,
  `od --format=c` and `cat --show-all` do find them
- Why a working NUL separator is still a defect,
   and the shared escaped constant that fixes it

### [V8 first-call compile at the stack edge](v8-first-call-compile-at-the-stack-edge.md)

A handler that turns a stack exhaustion into its own error let the engine's `RangeError` escape instead:

- V8 compiles a function on its first call,
  and a compile with too little stack raises the stack-exhaustion `RangeError`
- The failure depended on load and test order,
  and a smaller `--stack-size` did not reproduce it
- The module-load warm-up that fixed it,
  and what it still cannot cover

### [dprint-plugin-exec](dprint-exec.md)

Why the exec plugin silently does nothing and why certain tools are incompatible:

- Plugin name resolution selects only one plugin per extension;
   chaining requires `associations`
- Include-only associations exclude extension matches for unlisted extensions
- Exec reads stdout as formatted content;
   in-place file modifiers (oxlint --fix) are incompatible
- `cacheKeyFilesHash: null` in resolved config is expected (hash is moved to global `cacheKey`)

### [mise detached-worktree trust](mise-detached-worktree-trust.md)

A detached worktree fails `mise run` before task execution when its copied config requires trust and its new canonical
path is not trusted:

- trust is bound to canonical config paths,
  not equal Git content;
- command-scoped `MISE_TRUSTED_CONFIG_PATHS` trusts one inventoried disposable root without persistent trust-state
  mutation,
  but descendants can inherit the variable;
- dependency availability remains a separate prerequisite after trust succeeds.

### [mise inline task arguments](mise-inline-task-arguments-land-in-the-script.md)

mise appends the words after `--` to an inline `node -e` task's script when it bypasses its own usage parser,
so they land in the TypeScript instead of reaching the task:

- the marker comment that ends every parser body,
   and the recovery of the words from node's own eval source exactly as mise wrote them;
- a line feed,
   carriage return,
   U+2028 or U+2029 anywhere in a forwarded word,
   the last one included,
   is refused by name,
   because it would end that comment early;
- text after the marker that is not mise's paste is refused as the body's own code,
   and six parser bodies act before their first read;
- every inline node-eval body ends at the marker,
  and a task whose `usage` spec names its arguments prints
  the task help for the words that bypassed the parser (the follow-up round on issue 6328);
- a task that declares no `usage` and reads no words refuses forwarded words before its body runs,
  naming the task and the words and failing,
  while a word whose line break leaves unparsable code fails in node before that check can name it.

### [mise watch](mise-watch.md)

mise watch flag forwarding bugs and dev-mode restart suppression:

- `mise watch` silently drops `--no-meta` and `-J` (filter-prog) flags
- Unnecessary restarts on metadata-only or same-content file writes
- Server restart generates fresh auth token,
   breaking client reconnection

### [DSH 0.3.0-rc.4 web plugin activation](dsh-0-3-0-rc-4-web-plugins.md)

Check skipped bundles,
the Advisor session store import and missing `zod` dependencies in the installed host.

### [dsh fixture-profile plugin verification](dsh-fixture-profile-plugin-verification.md)

Disposable dsh fixture profiles for plugin verification
and the surfaces they miss out of the box:

- Headless-template sessions mount no `cordis_inspect_*` tools
   until host and preset rows are inserted
- Fixture profiles resolve no live route credentials;
   `MISSING_CREDENTIAL` sanctions exporting keys in the launching environment
- Removing `apiKeyEnv` from a patch-declared provider fails with `PI_AI_ERROR: Provider is not configured`

### [`cordis_inspect_query` input coerced to string](dsh-cordis-inspect-query-input-coerced-to-string.md)

dsh 0.2.1-alpha.4 inspect marshaling defect:

- Every filtered or paged `cordis_inspect_query` call fails with
   `Host Cordis inspect ... rejected input: "input" must be an object`
- Input-less discovery still works,
   so unfiltered `Tool.listTools` remains usable

### The guard a run's stand-ins execute

A run's stand-ins are links first on its `PATH`,
and what those links point at decides which code answers a call:

- [A merge changed the guard of the twenty-four rounds already running](a-merge-changed-the-guard-of-the-rounds-it-was-starting.md),
   which refused 1,918 calls in thirteen minutes,
   so each run is now armed with a copy of the guard in its own folder and records the commit it was copied from
- [Node cannot pass on a call's bytes or its standard descriptors](node-cannot-pass-on-a-calls-bytes-or-descriptors.md),
   so a Node program that stands in front of a tool truncates pipes at one buffer and turns bytes that are not UTF-8 into `U+FFFD`,
   and a shell is the program that becomes the tool

### Desktop terminal selection

- [Contour starts the old shell after a profile edit](contour-daemon-profile-reload.md)
  explains how to reload a separate profile without ending active sessions.
- [GLib opens Konsole for `Terminal=true` despite the Plasma default](glib-terminal-true-ignores-kde-default.md)
  traces the tray's search path,
  the Bazzite to CachyOS migration and a safe test of the selected terminal.
- [The Konsole guide](konsole-launches-with-odytty-as-default.md) lists the programs that pick Konsole themselves,
  the per-application changes and how Konsole was removed.

### KDE desktop scale

- [Steam opens tiny after a test started its own KWin](a-test-kwin-writes-its-scale-into-the-desktops-settings-and-steam-opens-small.md):
  the test KWin saved its scale into the desktop's `kwinrc`,
  how to put it back,
  and how to start a test KWin that leaves the desktop alone.

### KDE System Monitor

- [Closing its window changes `overview.page`, and can save it without its charts](kde-system-monitor-saves-its-overview-page-when-nothing-was-edited.md):
  how to tell a saved copy from an edited page,
  what to delete when its charts stay empty,
  and what that means for restoring one.
- [System Monitor crashes with its applications table shown](kde-system-monitor-crashes-while-its-applications-table-is-shown.md)
  traces two uses of freed memory in libksysguard,
  the pages that stay clear of them and a patch.
- [Saved System Monitor presets are greyed out as unsupported](kde-system-monitor-widget-presets-are-called-unsupported-and-lose-their-chart-options.md),
  and widgets made from a preset start with default chart options
- [Blank pages and missing sensors](plasma-systemmonitor-blank-pages.md)
  after a missing temporary directory and an inactive sensor service.

### [Bash and CLI](bash.md)

Bash shell and CLI tool quirks that cause confusing behavior:

- `2>&1 > file` splits stderr and stdout instead of merging them,
   producing interleaved output that misrepresents execution order
- [`bash -c` ignores `BASH_ENV` when its input is a socket and no shell is around it](bash-c-ignores-bash-env-when-its-input-is-a-socket-and-no-shell-is-around-it.md)
- [Clack note formatter snapshots need newer nested `styleText()` behavior](clack-note-nested-styletext-node-floor.md)
- [GitHub CLI implicit repository lookup invokes a PATH-shadowed Git wrapper](gh-implicit-repository-git-wrapper.md)
- [`gh run watch` spends one annotation read per job each refresh, and `gh api rate_limit` shows another count](gh-run-watch-asks-for-every-job-and-rate-limit-shows-another-count.md)
- [GitHub CLI JSON readbacks rewrite literal control escapes](github-cli-json-control-escapes.md)
- [A `pgrep --full` wait loop matches its own shell and never exits](pgrep-wait-loop-matches-itself.md),
   so the step it was gating silently never runs
- [GitHub REST Issue creation should be serial and paced](github-issue-creation-concurrency.md)
- [GitHub REST omits its Issue title length limit](github-issue-title-length.md)
- [nano-spawn timeout is not a hard child-process deadline](nano-spawn-timeout-is-not-a-hard-deadline.md)
- [OpenCodeReview does not create regular GitHub Issues from findings](open-code-review-github-issue-routing.md)

### [CLI bin entries](cli-bin.md)

Problems with CLI tools installed via `node_modules/.bin/`:

- Missing shebang causes Unix to fall back to `/bin/sh`,
   triggering ImageMagick `import` hangs
- Cross-platform shebang and `.cmd` wrapper interaction

### [VSCode-Specific](vscode.md)

VSCode-specific troubleshooting (already exists):

- Multiple workspace instances in WSL
- Remote development setup
- VSCode extension issues

### [virt-manager SPICE auto resize](virt-manager-spice-agent-xwayland-resize-race.md)

Guest resize failures in a labwc session using xwayland-satellite:

- `spice-vdagent.service` races xwayland-satellite and exits against stale `DISPLAY=:0`
- A user-unit dependency and explicit `DISPLAY=:12` restore the SPICE channel
- Cold-reboot and multiple-window-size verification

### [QEMU virtio-gpu host-memory capsets](qemu-11-virtio-gpu-hostmem-capsets.md)

GPU and display capability adoption for the labwc migration VM:

- A `qemu:override` adds a 2 GiB host-memory window,
  Venus,
  and AMD native context
- libvirt's default `spawn=deny` seccomp policy blocks the Venus render server
- A session-driver workaround enables reboot-verified OpenGL 4.6,
  Venus Vulkan,
  native RADV,
  and the existing SPICE resize path

### Comment-preserving structured edits in Rust

Quirks found while choosing TOML,
JSONC,
and XML editing crates for the monorepo manager
(`doc/planning/monorepo-manager-from-scratch-design.md`,
"Managed file editing"):

- [`toml_edit` 0.25.15 drops or moves comments](toml-edit-comment-loss.md) on index assignment,
  removal,
  and `Table::insert`
- [taplo 0.14.0 rejects TOML 1.1 inline-table trailing commas](taplo-toml-1-1-inline-table-trailing-comma.md)
- [`json-five` 0.3.1 drops block comments' closing slash](json-five-unterminated-block-comment.md)
  and panics on multibyte line-comment ends
- [`jsonc-parser` 0.33.2 parses loose syntax by default](jsonc-parser-json5-defaults.md)
  and ignores `allow_comments: false` in the CST parser
- [Biome JSON crates 0.5.7 need exact dependency pins](biome-json-crates-exact-pins.md) after breaking patch releases
- [XML serializers write literal tabs and newlines into attribute values](xml-attribute-whitespace-serialization.md),
  which reparse as spaces
- [`hcl-edit` drops comments inside binary operations](hcl-edit-binary-operator-decor.md)
- [`hcl-edit` rewrites `<<-` heredoc introducers and body indentation](hcl-edit-heredoc-dedent.md)
- [`hcl-rs` evaluation diverges from the HCL reference](hcl-rs-eval-arithmetic-and-iteration-order.md) on arithmetic,
  object iteration order,
  and `% 0`

### Hash selection and cross-machine probes

Found while choosing meow's cache key hash and measuring it on a second machine:

- [`gxhash` needs the `aes` target feature](gxhash-aes-target-feature.md) and has no software fallback (historical:
  no repository code uses `gxhash` any more)
- [Rust hash crates hide backends behind features and cfg](rust-hash-crate-build-and-test-quirks.md),
  and some test suites pass while testing nothing
- [`rustup` proxies auto-install into the default home](rustup-proxy-auto-install-default-home.md)
  when a chained remote step drops `RUSTUP_HOME`
- [`png2icns` 0.8.1 writes icon pictures that macOS 27 does not show](png2icns-writes-pictures-macos-27-does-not-show.md);
- [macOS `pmset -g thermlog` never returns](macos-pmset-thermlog-never-returns.md);
  `pmset -g therm` is the one-shot form
- [`rustix` configures `fs::fadvise` out on Apple targets](rustix-apple-fadvise-gate.md)

### Symphonia

- [`syom` writes an M4A length that hides the SL descriptor](syom-m4a-decoder-length-hides-the-sl-descriptor.md)
- [Symphonia 0.6.1 plays the AAC lead-in and tail padding of an MP4 or M4A file](symphonia-aac-in-mp4-plays-lead-in-and-tail-padding.md)
- [Symphonia 0.6.1 lands a backward Matroska seek without a usable cue far after the place](symphonia-matroska-backward-seek-without-cue-lands-far-after-the-place.md)
- [Symphonia 0.6.1 lands an ADPCM WAV or AIFF seek after the end of the file](symphonia-adpcm-seek-lands-after-the-end-of-a-wav-or-aiff.md)
- [Symphonia 0.6.1 reads a Matroska or WebM Info title and never hands it on](symphonia-matroska-info-title-is-not-handed-on.md)
- [Symphonia 0.6.1 ends an unknown-size Matroska Segment with an unexpected-Eof error](symphonia-matroska-unknown-size-segment-ends-with-unexpected-eof.md)
- [Symphonia 0.6.1 gives blocks the wrong times after a jump to a cue inside a Matroska cluster](symphonia-matroska-times-are-wrong-after-a-jump-to-a-cue-inside-a-cluster.md)
- [Symphonia 0.6.1 cannot read an MP4 again once it reached the end](symphonia-mp4-cannot-read-again-after-its-end.md)
- [Symphonia 0.6.1 cannot seek in a Matroska file once it reached the end](symphonia-matroska-cannot-seek-after-its-end.md)
- [Symphonia 0.6.1 lands a Matroska cue seek at a wrong place](symphonia-matroska-cue-seek-lands-at-zero-timestamp.md)
- [Symphonia 0.6.1 ignores Matroska ContentEncodings and refuses or misreads valid files](symphonia-ignores-matroska-content-encodings.md)
- [Symphonia refuses WebM and Matroska files missing MuxingApp, WritingApp, or EditionUID](symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid.md)
- [Symphonia FLAC refuses 768 kHz and decodes 32-bit wrongly](symphonia-flac-refuses-768khz-and-decodes-32-bit-wrongly.md)
- [Symphonia 0.6.0 rejects MP4 HE-AAC/SBR during true-peak measurement with `aac too complex`](symphonia-he-aac-sbr.md)

### Rust nightlies and the daily update's checks

- [A Rust nightly extends a Clippy lint to a match that rebuilds `Option::map`](clippy-manual-map-on-a-match.md),
  a fix-forward break that is never a reason to pin the nightly back
- [Cargo prints hundreds of loop warnings before its first compiler line](cargo-loop-warnings-before-the-first-error.md),
  behind which the daily update's report used to lose the check's first error
- [A `pinned` catalog row that refuses a raised floor makes the daily update land nothing](daily-update-pinned-catalog-row-blocks-a-floor.md),
  the safe half of issue 6398:
  the floor never lands without the locks that satisfy it
- [Cargo rebuilds a build folder a 24-hour cleanup has aged, except for a build running during the sweep](cargo-and-a-build-folder-a-cleanup-by-age-has-partly-emptied.md),
  which measures each of the five ways such a folder is emptied
- [A Rust crate whose compile task is named `lint:types` gets the ten-minute TypeScript bound](daily-update-times-out-a-rust-check-named-lint-types.md),
  and a timed-out check's record drops the first error it saw (issue 6692)
- [jiff 1.0 renamed `Zoned` to `ZonedDateTime`](jiff-1-0-renamed-zoned-and-an-offline-cargo-cache-lacked-the-new-lock-so-the-daily-update-left-the-wrapper-uncompilable.md),
  so a lock bump alone stopped the wrapper compiling,
  behind an offline cache's `failed to download` line that named the wrong cause
- [Dylint 6.4.0's `dylint-link` fails linking build scripts when a non-proxy `cargo` is first on `PATH`](dylint-link-fails-linking-build-scripts-when-cargo-is-not-a-rustup-proxy.md),
  with the `proc-macro2` build-script error and the rustup-proxy-first workaround

## Quick Links

For common issues:

- Slow builds?
  → [Build performance](performance.build.md)
- Test failures not showing?
  → [Duplicate describe blocks](testing.md#bug-1-duplicate-describe-names-at-the-same-scope-produce-ambiguous-error-chains)
- A failing comparison prints `[ …(N) ]` instead of the values?
  → [chai `truncateThreshold` cut](chai-failure-value-truncation.md)
- TypeScript path warnings?
  → [dprint configuration](typescript.md#typescript-path-warnings-with-dprint)
- Learning Rust HTML fails dprint and Stylelint?
  → [Canonical HTML source-policy conflict](dprint.md#bug-4-learning-rust-html-conflicts-with-repository-formatting-policy)
- `Cannot find name` for DOM types in a non-browser package?
  → [All packages must extend config-typescript/dom](typescript.md#all-packages-must-extend-config-typescriptdom)
- Type errors from `node_modules` JSR packages?
  → [JSR `.ts` files and `skipLibCheck`](typescript.md#jsr-packages-ship-ts-source-files-that-skiplibcheck-cannot-skip)
- Configuration not working as expected?
  → [TOML issues and alternatives](toml.md)
- Figma automation not working?
  → [The WebGL wall](figma-browser-automation.md)
- CORS errors for `node:` imports in browser?
  → [node: protocol in bundles](bundling.md#tsdown-client-bundles-preserve-node-dynamic-imports-inside-try-catch-leaking-cors-errors-to-the-browser-console)
- CLI hangs with ImageMagick errors?
  → [Missing shebang](cli-bin.md#node_modulesbin-cli-tools-without-shebang-hang-on-unix-with-imagemagick-import-errors)
- pi-safeguard blocks every file?
  → [pathSignals false positive on /var/home](pi-safeguard.md#bug-1-pathsignals-flags-every-file-under-varhome-as-a-system-path)
- Unrelated Pi tools blocked after `/goal` interruption?
  → [Retired goal package blocker](pi-goal-stale-global-blocker.md)
- Aquascope pointer lines missing in Firefox?
  → [Aquascope connector discrepancy](aquascope-firefox-connectors.md)
- Touch gestures broken on iPhone?
  → [iOS Safari touch-action betrayal](ios-safari-touch.md)
- dprint exec plugin not running?
  → [Plugin silently does nothing](dprint-exec.md#bug-1-exec-plugin-silently-does-nothing-because-extension-fallback-returns-the-first-registered-plugin-only)
- Dev server restarts on every save?
  → [mise watch flag dropping + content-hash filter](mise-watch.md)
- Output order looks wrong with `2>&1 > file`?
  → [Redirect ordering splits streams](bash.md#bash-redirection-ordering-21--file-splits-streams-instead-of-merging-them)
- rg missing files with spaces in paths?
  → [Content-vs-filename search confusion](rg.md#ripgrep---glob---l-confusion-file-name-filtering-and-content-matching-are-independent-passes)
- GitHub issue commands fail in the repository's Git wrapper?
  → [Pass explicit repository context](gh-implicit-repository-git-wrapper.md)
- Need to route OpenCodeReview findings into GitHub Issues?
  → [Add a fail-closed adapter](open-code-review-github-issue-routing.md)
- `pi update` reintroduces `@google/genai`,
   `koffi`,
   or `protobufjs`?
  → [Pi update allowScripts warnings](pi-update-allow-scripts.md)
- virt-manager console does not resize a labwc guest?
  → [Order spice-vdagent after xwayland-satellite](virt-manager-spice-agent-xwayland-resize-race.md)
- labwc VM uses virgl but has no hardware Vulkan?
  → [Add virtio-gpu host-memory capsets](qemu-11-virtio-gpu-hostmem-capsets.md)
- Slint nested Wayland client still inherits host dark or light preference?
  → [Serve a private XDG Settings portal](slint-nested-color-scheme-portal.md)
- A click on accessibility bounds misses after a scale change?
  → [Read the bounds before the scale changes](slint-accessibility-bounds-keep-the-old-scale-factor.md)
- Mise inline TypeScript task reports an already-declared imported binding?
  → [Keep interpolated imports in one scope owner](mise-inline-task-import-collision.md)
- Mise inline Node task receives no declared usage arguments?
  → [Parse mise's `usage_args` value](mise-usage-args-inline-node.md)
- Mise task dies in TypeScript on its `-- --help` or `-- foo` arguments?
  → [Read the words mise appends to the inline script](mise-inline-task-arguments-land-in-the-script.md)
- Nested Wayland quit makes hosted winit client report broken pipes?
  → [Close the client before stopping the compositor](nested-wayland-client-shutdown-order.md)
- Escape does not reach applications inside Ghostty?
  → [Distinguish keybind consumption from PTY encoding](ghostty-escape-keybind-consumption.md)
- Escape fails across Firefox and Ghostty after agent input automation?
  → [Reset interrupted ydotool virtual-key state](ydotool-interrupted-key-release.md)
- Caller `AbortSignal` getters leak error metadata into an operation?
  → [Own live signal observations](node-abort-signal-owned-observation.md)
- Android `uiautomator dump` cannot get idle state while an app loads?
  → [Wait for stable rendered content](android-uiautomator-dump-idle-state.md)

- Definition-order indexes vanish in persisted preparation inputs?
  → [Use explicit JSON data for root definition indexes](translation-repair-root-order-serialization.md)

- A rendered check shows prose and code swapped inside one long paragraph?
  → [Keep every code span on one source line](marked-list-html-line-ends-item.md)
- Compose throws "Reading a state that was created after the snapshot was taken"
  for a `derivedStateOf` made while a snapshot starts?
  → [A derivedStateOf made while a snapshot starts](compose-reading-a-state-created-after-the-snapshot-was-taken.md)

## Removed evidence archives

Records here cite evidence archives that left the tree on 2026-11-13,
after the owner ordered that no archive stays tracked.
What a document cites of one is kept as plain text beside it,
and `doc/audit/removed-archives-and-where-history-holds-each.md` lists every removed archive with its bytes,
SHA-256,
the commit that last changed it and the command that prints it from history.

## Contributing

When adding new troubleshooting content:

1.  Choose the most appropriate category file
2.  Follow the existing format with clear problem/solution structure
3.  Include reproduction steps and root cause analysis when possible
4.  Update this index file if adding new categories
