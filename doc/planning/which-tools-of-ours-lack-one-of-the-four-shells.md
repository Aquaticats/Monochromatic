# Which tools of ours lack one of the four shells

## Status

Unapproved and non-final.
Written by a Pi run on 2026-12-27 for [the owner's decision][owner-decision].

[owner-decision]: ../decision/every-tool-of-ours-works-in-fish-bash-zsh-and-pwsh-and-installs-its-own-hook.md
No other agent or vendor reviewed it.
No code was changed.
Decisions in this document:
**Written by Claude**.
Owner acceptance,
rejection and edits:
none yet.

## What was checked

The inventory comes from `git ls-files 'package/**/Cargo.toml' 'package/**/package.json'`
and the bins those manifests name.
`package-paused` and `package-deprecated` are out.
Five tools are known and being worked on:
`secret`,
`before-enter`,
`async-prompt`,
`chromapm` and `folder-variables`.
For them the findings name only what else they lack beyond that work.

The shells tried on this computer were fish 4.9.3,
bash 5.3.20,
zsh 5.9.2 and PowerShell 7.7.1.
Every probe used a disposable `HOME` and start files that did not exist.
The probes checked syntax,
dropped a shell's start file into each shell,
ran the built tools with a missing shell name,
ran the credential migration against a disposable store,
ran the shell-script classifier,
and read the start-file masking code against a disposable home.
Install commands,
network calls and destructive commands were not run;
for those the report cites the source and the syntax probe,
and says when a finding rests on source alone.
Windows and macOS were not run because the rules this brief carries put them out
of scope (`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`);
this run also chose not to rent a Windows guest through `mvm` to run F17 or the
Windows parts of F11 to F14;
those findings rest on source alone and say so.
Plain verdicts rest on a production-source search with `rg -l` over `.ts`,
`.rs`,
`.sh`,
`.bash`,
`.zsh`,
`.fish` and `.ps1` files,
excluding `node_modules`,
`target`,
`dist`,
`bundle`,
docs,
tests,
fixtures and
assets,
for shell invocation,
shell names,
`SHELL`,
start files,
history,
completion,
`/bin/sh`,
`/bin/bash` and `shell: true`.
The completion-specific search found only `secret`'s three completion texts and
a zsh test-environment line in `monorepo-task/core-exec`.

A plain program that starts no shell and reads no shell file gets one line in the list.
A README line was counted as a finding when it is an install,
use or configuration instruction a person or agent pastes,
or when it is the only example of a command.
Internal developer and test snippets with POSIX-only syntax are listed together in F25,
because they share one mend.
This is the run's own reading of the brief's "a README that shows one".

## The whole list

Each entry gives the package path,
the bins its manifests name,
and the verdict.
`F` numbers point to the findings section.

- `package/advisor/claude-code-mcp` (bins:
  advisor-mcp):
  see F24.
- `package/advisor/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/advisor/dsh-plugin`:
  DSH plugin;
  shell-neutral.
- `package/advisor/evidence-size`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/advisor/pi-plugin`:
  Pi extension;
  shell-neutral.
- `package/advisor/reviewer-prompt`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/agent-harness-shared/agent-spawn`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/agent-harness-shared/config-file`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/agent-harness-shared/current-time-context`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/agent-harness-shared/model-selection`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/agent-harness-shared/neuralwatt-listing`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/agent-harness-shared/qwen-token-plan-individual-listing`:
  library or config;
  no shell-facing code.
- `package/agent-harness-shared/session-discovery`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/agent-harness-shared/shell-command-analyzer`:
  see F10.
- `package/agent-harness-shared/terminal-title`:
  see F13.
- `package/agent-harness-shared/text-scan`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/agent-harness-shared/truncate`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/agent-harness-shared/usage-projection`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/android-exempt-unused/cli` (bins:
  android-exempt-unused):
  plain program;
  shell-neutral.
- `package/array-at/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/async-iter/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/async-prompt/cli` (bins:
  async-prompt):
  see F4.
- `package/async-time/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/audio-file-facts/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/backup-path/cli`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/before-enter/cli` (bins:
  before-enter):
  see F2.
- `package/browser-selector/desktop-app`:
  plain program;
  shell-neutral.
  bins:
  monochromatic-browser-selector,
  monochromatic-browser-selector-server,
    monochromatic-browser-selector-file-pages-holder,
  monochromatic-browser-selector-server-memory-probe
- `package/browser-selector/shared-by-client-and-server`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/browserslist/core-rust` (bins:
  monochromatic-browserslist):
  plain program;
  shell-neutral.
- `package/cachyos-image/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/cargo-shadow/cli` (bins:
  cargo-shadow):
  plain program;
  shell-neutral.
- `package/catalog-specifier/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/caught-value/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/chromapm/cli` (bins:
  chromapm):
  see F5.
- `package/claude-code-plugin/bash-output-filter` (bins:
  ccbof):
  see F12.
- `package/claude-code-plugin/claude-spawn` (bins:
  cccs):
  plain program;
  shell-neutral.
- `package/claude-code-plugin/correction-reminder` (bins:
  cccr):
  plain program;
  shell-neutral.
- `package/claude-code-plugin/guardrail` (bins:
  ccgr):
  see F11.
- `package/claude-code-plugin/hook-type`:
  see F13.
- `package/claude-code-plugin/prompt-time` (bins:
  ccpt):
  plain program;
  shell-neutral.
- `package/claude-code-plugin/session-start-housekeeping` (bins:
  ccssh):
  plain program;
  shell-neutral.
- `package/claude-code-plugin/session-transcript`:
  plain program;
  shell-neutral.
  bins:
  session-transcript-check-against-request-log
- `package/claude-code-plugin/source` (bins:
  spawn-claude):
  see F11,
  F12,
  F13 and F24.
- `package/claude-code-plugin/statusline` (bins:
  claude-code-statusline):
  plain program;
  shell-neutral.
- `package/claude-code-plugin/stop-reminder` (bins:
  ccsr):
  plain program;
  shell-neutral.
- `package/claude-code-plugin/terminal-title` (bins:
  cctt):
  see F13.
- `package/claude-cpu-cap/daemon`:
  see F24.
- `package/cloudflare-worker/rand`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/codex-plugin/bash-limit` (bins:
  codex-bash-limit):
  see F14 and F24.
- `package/common-folder/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/computer-load/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/config/cosign`:
  see F24.
- `package/config/dotfiles`:
  config files baked into the dev VM image under `~/.config`
  (`kdeglobals`,
  `odytty.conf`,
  `xdg-terminals.list`);
  no program.
- `package/config/dprint`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/config/flatpak-r2-worker`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/config/lfs-r2-worker`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/config/mount-860`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/config/opensnitch-ebpf-module-rebuild`:
  plain program;
  shell-neutral.
  bins:
  opensnitch-ebpf-module-rebuild
- `package/config/oxlint`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/config/pnpr`:
  see F24.
- `package/config/r2-bucket-worker-support`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/config/rolldown`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/config/sudo-request-notice`:
  see F19 and F24.
- `package/config/tofu`:
  see F24.
- `package/config/typescript`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/const/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/container-limit/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/cpu-temperature/cli` (bins:
  set-max-cpu-temp):
  plain program;
  shell-neutral.
- `package/crate-release/cli`:
  see F24.
  bins:
  crate-release,
  crate-release-push,
  crate-release-prepare,
  crate-release-merge,
  crate-release-dispatch,
    crate-release-await,
  crate-release-wait
- `package/css/cli` (bins:
  build-css):
  plain program;
  shell-neutral.
- `package/css/core-edit`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/css/core-edit.bench`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/css/core-edit.conformance`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/css/core-edit.fuzz`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/dash-layout/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/debounced-folder-watch/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/dependency-catalog/cli-cube` (bins:
  deps-cube):
  plain program;
  shell-neutral.
- `package/dependency-catalog/cli-tighten`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/dependency-catalog/cli-tighten.matrix`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/dependency-catalog/core-native`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/dependency-catalog/core-pnpm`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/dependency-catalog/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/dependent-version-bump-check/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/deps-update/cli`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/desktop-notification/c-library`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/desktop-notification/core`:
  see F24.
- `package/desktop-notification/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/disk-stored-names/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/disposable-test-folders/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/dom/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/done/app`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/doodle-widget/app`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/download-retry/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/drive-answer/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/drive-unmount-notice/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/dsh-plugin/neuralwatt`:
  DSH plugin;
  shell-neutral.
- `package/dsh-plugin/qwen-token-plan-individual`:
  DSH plugin;
  shell-neutral.
- `package/duplicate-prose/cli` (bins:
  duplicate-prose):
  see F24.
- `package/env-local-json/core` (bins:
  env-local-json):
  plain program;
  shell-neutral.
- `package/environment/launcher` (bins:
  launcher):
  see F6 and F24.
- `package/figma/kiwi`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/figma/to-penpot`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/file-enforcer/cli` (bins:
  file-enforcer):
  see F7 and F24.
- `package/file-enforcer/core-rust`:
  see F7.
- `package/file-read-ahead/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/find-many-included-strings/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/firewall/ivpn-ipv6-rule-repair` (bins:
  ivpn-ipv6-rule-repair):
  see F24.
- `package/fix-packages-after-copying-a-folder/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/folder-variables/cli` (bins:
  folder-variables):
  see F3.
- `package/forbidden-strings/cli`:
  see F24.
  bins:
  forbidden-strings-test-container,
  forbidden-strings-verify-evidence,
  forbidden-strings
- `package/forbidden-strings/cli.fuzz`:
  plain program;
  shell-neutral.
  bins:
  fuzz_literal_roundtrip,
  fuzz_scan_format,
  fuzz_ruleset_scan_invariants,
  fuzz_embedding,
  fuzz_cache_envelope,
    fuzz_rules_list
- `package/forbidden-strings/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/forbidden-strings/core.bench` (bins:
  forbidden-regex-bench):
  plain program;
  shell-neutral.
- `package/forbidden-strings/core.fuzz`:
  plain program;
  shell-neutral.
  bins:
  fuzz_compile,
  fuzz_from_bytes,
  fuzz_roundtrip,
  fuzz_differential,
  fuzz_line_matches,
  fuzz_is_match_matches
- `package/fs-id/c-library`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/fs-id/cli` (bins:
  fs-id):
  plain program;
  shell-neutral.
- `package/fs-id/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/fs-id/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/fs-path/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/function-arity/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/fuzz/coverage-gate`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/fy/cli` (bins:
  cli-fy):
  plain program;
  shell-neutral.
- `package/fy/cli-rust` (bins:
  rust-cli-fy):
  see F25.
- `package/fy/cli-rust/tests/runner-registry-prefetch`:
  fixture manifest;
  no shell-facing tool.
- `package/garage-file-sync/linux-client`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/git-clone-size/cli` (bins:
  git-clone-size):
  plain program;
  shell-neutral.
- `package/git-executable/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/git-policy/cli` (bins:
  monochromatic-git-policy-cli):
  see F23 and F25.
- `package/git-policy/cli.bench` (bins:
  fixture bins in src/bin):
  plain program;
  shell-neutral.
- `package/git-policy/cli.container-tests` (bins:
  fixture bins in src/bin):
  plain program;
  shell-neutral.
- `package/git-policy/cli.e2e` (bins:
  fixture bins in src/bin):
  plain program;
  shell-neutral.
- `package/git-policy/cli.fuzz`:
  plain program;
  shell-neutral.
  bins:
  global_arguments,
  config_loading,
  config_schema,
  wrapper_controls,
  dbus_reply,
  batch_reply,
  stage_listing,
    index_lock_records,
  rules_file,
  final_newline,
  owner_records,
  owner_claim_record,
  dependent_version,
    linter_output,
  event_path,
  linter_config,
  commit_shape_log,
  commit_shape_trace,
  policy_events,
  gate_record,
    controls_record
- `package/git-policy/cli.mutation` (bins:
  fixture bins in src/bin):
  plain program;
  shell-neutral.
- `package/gradle/switch-library-sites`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/gradle/write-library-checksums`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/hardware-error/watch`:
  see F24.
- `package/hidden-kwin-session/starting-a-program-in-a-test-rust`:
  library or config;
  no code.
- `package/hyperscript/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/i18n-compose/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/ide/app` (bins:
  monochromatic-ide):
  see F26.
- `package/imitated-storage/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/installing-a-user-unit/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/installing-a-user-unit/core-ts`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/intellij-plugin/islands-black`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/jsonc-edit/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/jsonc-edit/core-rust.bench` (bins:
  jsonc-edit-bench):
  plain program;
  shell-neutral.
- `package/jsonc-edit/core-rust.fuzz`:
  plain program;
  shell-neutral.
  bins:
  fuzz_parse_emit_roundtrip,
  fuzz_reject_and_recover,
  fuzz_depth_envelope,
  fuzz_edit_invariants
- `package/jsonc-edit/core-ts`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/jsonc-edit/core-ts.bench`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/jsonc-edit/core-ts.conformance`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/jsonc-edit/core-ts.fuzz`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/kv-store/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/kv-store/memoize`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/kwin/key-helper`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/linter/monochromatic-lint` (bins:
  monochromatic-lint):
  plain program;
  shell-neutral.
- `package/linter/monochromatic-lint-closure`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/linter/monochromatic-lint.fuzz`:
  plain program;
  shell-neutral.
  bins:
  merge_values,
  configuration,
  rust_style,
  rust_explicit_types,
  markdown,
  orchestration
- `package/llm/image-diff` (bins:
  image-diff):
  plain program;
  shell-neutral.
- `package/llm/llm-type`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/llm/token-count` (bins:
  token-count):
  plain program;
  shell-neutral.
- `package/logger/core`:
  see F25.
- `package/logger/core.fuzz`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/mcp/mvm` (bins:
  mvm-mcp):
  plain program;
  shell-neutral.
- `package/mcp/stdio`:
  MCP library;
  shell-neutral.
- `package/media-controls/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/monorepo-task/core-exec`:
  see F20 and F25.
  bins:
  task-command,
  task-append,
  task-depends,
  task-oxlint,
  task-pnpm,
  task-tsrs,
  task-playwright-image,
    task-chromapm,
  task-daily-update,
  task-daily-update-status,
  task-daily-update-timer-install,
    task-take-plugin-bundles
- `package/monorepo-task/pants-build` (bins:
  pants-build):
  plain program;
  shell-neutral.
- `package/mounted-volumes/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/music-player/android-app`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/music-player/android-app/rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/music-player/android-app/uniffi-bindgen` (bins:
  musicplayer-kotlin-bindgen):
  plain program;
  shell-neutral.
- `package/music-player/design`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/music-player/desktop-app` (bins:
  music-player):
  see F24.
- `package/music-player/desktop-e2e` (bins:
  music-player-desktop-e2e):
  plain program;
  shell-neutral.
- `package/music-player/paired-text`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/music-player/readme-gallery` (bins:
  music-player-readme-gallery):
  plain program;
  shell-neutral.
- `package/music-player/search-core`:
  see F25.
- `package/music-player/sound-output-recovery`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/music-player/truepeak-core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/music-player/truepeak-core.bench`:
  plain program;
  shell-neutral.
  bins:
  truepeak-core-bench,
  truepeak-core-collect
- `package/mutation-test/cli` (bins:
  mutation-test):
  plain program;
  shell-neutral.
- `package/mutation-test/cli-cargo-mutants` (bins:
  cargo-mutants-parallel,
  cargo-mutants-gate-slot):
  see F25.
- `package/mutation-test/cli-unused-export` (bins:
  unused-export):
  plain program;
  shell-neutral.
- `package/mutation-test/cli.fixture`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/mvm/cli` (bins:
  mvm):
  see F18 and F24.
- `package/mvm/guest-name`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/named-error/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/nearest-vectors/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/nested-wayland-session/cli`:
  see F25.
  bins:
  monochromatic-nested-wayland-session,
  monochromatic-nested-wayland-session-notification-recorder
- `package/nested-wayland-session/starting-a-program-in-a-test-rust`:
  library or config;
  no code.
- `package/null-record/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/numeric-format/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/observable/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/old-leftover-removal/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/open-code-review-issue/cli` (bins:
  open-code-review-issue):
  see F24.
- `package/opened-files/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/or-throw/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/ownership-marker/foreign-borrowed`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/oxlint-plugin/no-restricted-syntax`:
  oxlint plugin;
  shell-neutral.
- `package/oxlint-plugin/prefer-readonly-parameter-type`:
  oxlint plugin;
  shell-neutral.
- `package/oxlint-plugin/shared`:
  oxlint plugin library;
  shell-neutral.
- `package/oxlint-plugin/stylistic`:
  oxlint plugin;
  shell-neutral.
- `package/oxlint-plugin/test-import`:
  oxlint plugin;
  shell-neutral.
- `package/oxlint-plugin/test-support`:
  oxlint test support;
  shell-neutral.
- `package/oxlint-plugin/tsdoc`:
  oxlint plugin;
  shell-neutral.
- `package/page-weight/cli`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/parallel-work-within-a-budget/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/pattern-for-the-whole-text/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/pi-plugin/agent-settled-notification`:
  Pi extension;
  shell-neutral.
- `package/pi-plugin/ask-user-question`:
  Pi extension;
  shell-neutral.
- `package/pi-plugin/bash-poke`:
  see F15 and F24.
- `package/pi-plugin/current-time-context`:
  Pi extension;
  shell-neutral.
- `package/pi-plugin/goal`:
  Pi extension;
  shell-neutral.
- `package/pi-plugin/guardrail`:
  Pi extension;
  shell-neutral,
  its file guard uses the analyzer in F10.
- `package/pi-plugin/model-retirement`:
  Pi extension;
  shell-neutral.
- `package/pi-plugin/neuralwatt`:
  Pi extension;
  shell-neutral.
- `package/pi-plugin/openai-fast`:
  Pi extension;
  shell-neutral.
- `package/pi-plugin/openference`:
  Pi extension;
  shell-neutral.
- `package/pi-plugin/qwen-token-plan-individual`:
  Pi extension;
  shell-neutral.
- `package/pi-plugin/rate-limit-fallback`:
  Pi extension;
  shell-neutral.
- `package/pi-plugin/refresh-before-load`:
  Pi extension;
  shell-neutral.
- `package/pi-plugin/spawn` (bins:
  spawn-pi):
  see F24.
- `package/pi-plugin/statusline`:
  Pi extension;
  shell-neutral.
- `package/pi-plugin/terminal-title`:
  Pi extension;
  shell-neutral.
- `package/pi-plugin/thinking-default`:
  Pi extension;
  shell-neutral.
- `package/pi-shared/extension-verification`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/pi-shared/model-pool`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/pi-shared/model-review`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/pi-shared/subagent-driver`:
  see F9 and F24.
  bins:
  drive-pi-subagent,
  watch-overdue-pi-runs,
  check-in-on-pi-runs,
  start-pi-run-when-a-pool-has-room,
    start-pi-run-in-a-worktree,
  check-a-start-after-a-merge-to-the-drivers-source,
    retry-pi-run-start-until-a-pool-has-room,
  start-pi-runs-from-a-batch-list,
    rewrite-batch-lists-from-cpu-to-cpu-percent,
  save-the-final-message-of-a-review-that-wrote-no-review-file,
    list-processes-whose-command-line-holds-text,
  list-running-units-whose-worktree-is-gone,
    print-the-final-report-of-the-newest-run-of-each-agent,
  list-launchers-whose-unit-has-ended,
    remove-finished-worktrees,
  report-or-wait-for-the-context-a-claude-subagent-reads-with-an-answer,
    start-a-batch-in-its-own-unit,
  write-a-brief-for-a-review,
  start-reviews-of-finished-branches,
    write-a-fix-brief-for-each-review,
  start-held-batches-at-the-writers-pace,
    start-each-waiting-brief-the-moment-a-place-frees,
  start-batches-in-turn-and-say-which-rounds-did-not-start,
    say-whether-a-held-batch-may-start-this-pass,
  how-many-cut-rounds-to-resume-this-pass,
    name-held-batches-the-pool-refuses-past-one-pass,
  hold-a-batch-until-every-named-round-has-merged,
    wait-for-the-rounds-a-session-acts-on,
  resume-one-ended-round-with-a-note-from-the-session,
    write-a-prompt-and-its-batch-entry-from-a-frame,
  system-manager-guard-stand-in,
  system-manager-guard-of-a-run,
    print-the-whole-final-message-of-a-run,
  list-unmerged-branches-of-finished-rounds,
  send-a-note-to-each-run-named,
    list-the-notes-a-run-was-sent-and-whether-pi-took-each,
  resume-every-round-a-provider-error-ended,
    hold-the-write-and-sync-probe,
  resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes,
    wait-for-ended-silent-or-spinning-agents,
  send-back-an-ended-agent,
    land-a-finished-branch-onto-main-one-at-a-time,
  keep-the-list-of-github-runs,
  wait-for-a-github-run
- `package/pipe/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/plasma/systemtray-two-rows`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/pnpm-override/shim-katex`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/pnpm-override/shim-node-domexception`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/pnpm-override/shim-proper-lockfile`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/pnpm-override/shim-readable-stream`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/pnpm-override/shim-ungap-structured-clone`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/pnpm-override/stub-silent`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/pnpm-override/stub-throwing`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/pnpm-shadow/cli` (bins:
  pnpm-shadow):
  plain program;
  shell-neutral.
- `package/podman-shadow/cli` (bins:
  podman-shadow):
  plain program;
  shell-neutral.
- `package/repository-link/check`:
  plain program;
  shell-neutral.
  bins:
  repository-link-check,
  repository-link-run,
  repository-link-record,
  repository-link-launch
- `package/repository-move/cli`:
  plain program;
  shell-neutral.
  bins:
  repository-move-copy,
  repository-move-scan,
  repository-move-run
- `package/rewrite-template/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/rgffplay/cli` (bins:
  rgffplay):
  plain program;
  shell-neutral.
  Its README's bash function is an explanation of why the program exists,
  not a line to paste.
- `package/rss/app`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/scratch/parent`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/search-fetch/cli` (bins:
  search-fetch):
  plain program;
  shell-neutral.
- `package/search-fetch/core`:
  see F8.
- `package/search-fetch/dsh-plugin`:
  DSH plugin;
  shell-neutral.
- `package/search-fetch/mcp` (bins:
  search-fetch-mcp):
  see F24.
- `package/search-fetch/pi-plugin`:
  Pi extension;
  shell-neutral.
- `package/search-shadow/cli` (bins:
  search-shadow):
  plain program;
  shell-neutral.
- `package/secret-store/cli` (bins:
  secret):
  see F1.
- `package/shell-argument/core`:
  see F21.
- `package/show-in-file-manager/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/sound-engine/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/speed-comparison-in-turns/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/ssg/aquati.cat`:
  see F25.
- `package/ssg/aquati.cat/fastly-serve`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/starting-and-watching-programs/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/syllable-break-demo/app`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/system-monitor/app` (bins:
  monochromatic-system-monitor):
  plain program;
  shell-neutral.
- `package/system-monitor/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/terminal-exec/cli` (bins:
  terminal-exec,
  xdg-terminal-exec):
  see F22 and F24.
- `package/terminal-recording/player-page`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/terminal-recording/readme-images` (bins:
  readme-images):
  see F24.
- `package/terminal-recording/recorder` (bins:
  terminal-recorder):
  see F16 and F24.
- `package/terminal-recording/windows-desktop-video` (bins:
  windows-desktop-video):
  see F17 and F24.
- `package/test-container/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/test-fixture/css-imported`:
  fixture manifest;
  no shell-facing tool.
- `package/test-fixture/css-imported-no-exports`:
  fixture manifest;
  no shell-facing tool.
- `package/test-fixture/css-importing`:
  fixture manifest;
  no shell-facing tool.
- `package/test-fixture/css-importing-filepath`:
  fixture manifest;
  no shell-facing tool.
- `package/test-fixture/data-sequence`:
  fixture manifest;
  no shell-facing tool.
- `package/test-fixture/effect-subject-toml-edit`:
  fixture manifest;
  no shell-facing tool.
- `package/test-fixture/oxlint-no-restricted-syntax`:
  fixture manifest;
  no shell-facing tool.
- `package/test-fixture/oxlint-stylistic`:
  fixture manifest;
  no shell-facing tool.
- `package/test-fixture/oxlint-test-import`:
  fixture manifest;
  no shell-facing tool.
- `package/test-fixture/oxlint-test-import/case/asset-dist`:
  fixture manifest;
  no shell-facing tool.
- `package/test-fixture/oxlint-test-import/case/buildless`:
  fixture manifest;
  no shell-facing tool.
- `package/test-fixture/oxlint-test-import/case/electron`:
  fixture manifest;
  no shell-facing tool.
- `package/test-fixture/oxlint-test-import/case/src-entry` (bins:
  case-src-entry):
  plain program;
  shell-neutral.
- `package/test-fixture/oxlint-test-import/case/standard`:
  fixture manifest;
  no shell-facing tool.
- `package/test-fixture/oxlint-tsdoc`:
  fixture manifest;
  no shell-facing tool.
- `package/test-fixture/toml-edit`:
  fixture manifest;
  no shell-facing tool.
- `package/test-harness/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/test-harness/core-diagnostic`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/test-harness/core-expect`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/test-harness/core-matrix` (bins:
  cachyos-image):
  plain program;
  shell-neutral.
- `package/test-harness/core-sandbox`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/third-party-notices/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/throws/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/time-growth-with-input-size/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/toml-edit/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/toml-edit/core.conformance`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/toml-edit/core.fuzz`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/trash-and-put-back/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/type-guard/core`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/typeface/aquaticat`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/upstream-fork/conf`:
  upstream fork library;
  shell-neutral.
- `package/upstream-fork/conf.fuzz`:
  upstream fork library;
  shell-neutral.
- `package/upstream-fork/deepmerge-ts.fuzz`:
  see F25.
- `package/upstream-fork/make-asynchronous`:
  upstream fork library;
  shell-neutral.
- `package/upstream-fork/make-asynchronous.fuzz`:
  upstream fork library;
  shell-neutral.
- `package/upstream-fork/matcher`:
  upstream fork library;
  shell-neutral.
- `package/upstream-fork/matcher.fuzz`:
  upstream fork library;
  shell-neutral.
- `package/upstream-fork/p-limit`:
  upstream fork library;
  shell-neutral.
- `package/upstream-fork/p-limit.fuzz`:
  upstream fork library;
  shell-neutral.
- `package/upstream-fork/p-map`:
  upstream fork library;
  shell-neutral.
- `package/upstream-fork/p-map.fuzz`:
  upstream fork library;
  shell-neutral.
- `package/upstream-fork/p-memoize`:
  upstream fork library;
  shell-neutral.
- `package/upstream-fork/p-memoize.fuzz`:
  upstream fork library;
  shell-neutral.
- `package/upstream-fork/pify`:
  upstream fork library;
  shell-neutral.
- `package/upstream-fork/pify.fuzz`:
  upstream fork library;
  shell-neutral.
- `package/upstream-fork/quick-lru`:
  upstream fork library;
  shell-neutral.
- `package/upstream-fork/quick-lru.fuzz`:
  upstream fork library;
  shell-neutral.
- `package/waiting-in-tests/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/wc/app`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/wg/cli-allowedips` (bins:
  wg-allowedips):
  plain program;
  shell-neutral.
- `package/wg/cli-quicker` (bins:
  wg-quicker):
  see F21.
- `package/wg/cli-quicker-exempt` (bins:
  wg-quicker-exempt):
  see F24.
- `package/wg/core-allowedips`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/windows-firewall/command-app` (bins:
  wfwc,
  wfwc-empty-program):
  plain program;
  shell-neutral.
- `package/windows-firewall/pop-up-app` (bins:
  wfwc-popup,
  wfwc-popup-empty-window):
  plain program;
  shell-neutral.
- `package/windows-firewall/rule-core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/windows-firewall/service-app` (bins:
  wfwc-svc,
  wfwc-svc-empty-program):
  plain program;
  shell-neutral.
- `package/windows-firewall/service-messages-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/windows-firewall/windows-access-rust`:
  see F24.
- `package/xml-edit/core-rust`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/xml-edit/core-rust.fuzz`:
  plain program;
  shell-neutral.
  bins:
  fuzz_parse_roundtrip,
  fuzz_reject_and_recover,
  fuzz_edit_invariants
- `package/zfs/request-to-openzfs-kernel-device`:
  library,
  config or binless entry;
  no shell-facing code.
- `package/zfs/request-to-openzfs-kernel-device.fuzz` (bins:
  nvlist_codec):
  plain program;
  shell-neutral.
- `package/zip-writer/core`:
  library,
  config or binless entry;
  no shell-facing code.

## What happens with each finding

Weighed by Claude on 2026-12-27.
The owner decided that [a tool that lacks one of the four shells gets it](../decision/every-tool-of-ours-works-in-fish-bash-zsh-and-pwsh-and-installs-its-own-hook.md);
the order here is Claude's.

First,
because something private can get out:

- F9:
  the driver of the Pi runs hides the keys that stand in the start files of all four shells.
- F18:
  `mvm` finds and removes the history of all four.
  The session that looks after `mvm` does it.

Next,
because a person or an agent meets it:

- F1 to F5:
  the hooks and their installation are being built;
  what is left of these findings afterwards becomes a task of its own.
- F10 and F11:
  the guards of the agents know scripts of fish and PowerShell,
  and the tool for PowerShell that Claude Code has.
  F12 and F13 come with them.
- F15:
  a line typed with `!` in Pi runs in the shell of the person.
- F16:
  a recording can be made in each shell,
  and then F2 and F4 get theirs.
- F19,
  F21,
  F22 and F23:
  small ones,
  in what is printed for a person to type.
- F24 and F25:
  the lines in the READMEs work wherever they are pasted.
  Each package's own session does its lines.
- F26:
  the editor colors fish and PowerShell.
- F8 and F17.

Not done:

- F6 and F7.
  `environment/launcher` and the files `.cache/path.*` go away,
  and the hook of `chromapm` takes their place.
- F14.
  Codex offers its hook only events of its Bash tool.
  When that changes,
  the hook needs a look.
- F20.
  A command in a Pants task is written for one shell on purpose,
  and nobody types it.

## Findings

Each finding names the file and line,
what a person in the missing shell meets,
what was tried in a real shell where possible,
and the smallest mend.

### F1 `secret`, beyond the known PowerShell hook work

- Files:
  `package/secret-store/cli/src/doing_what_is_asked/settling_into_a_terminal.rs:136`
  and `:196`,
  `src/doing_what_is_asked/texts/for_bash.bash:75`,
  `src/doing_what_is_asked/texts/for_zsh.zsh:105`,
  `src/doing_what_is_asked/whether_another_secret_comes_first.rs:96` to `104`,
  and `README.md:173`,
  `195` to `212`,
  `365`.
- Meets:
  PowerShell gets no Tab completion;
  the completion hook text exists only for fish,
  bash and zsh;
  `secret doctor` gives a PowerShell user the POSIX line `PATH="...:$PATH"`
  and names `~/.bashrc`;
  the README prompt snippet exists only for fish and bash;
  `echo $CONTAINERS_CONF_OVERRIDE` prints nothing in PowerShell
  because PowerShell reads `$name` as its own variable,
  not the environment;
  the README says fish cannot send a rule program into the background with `&`.
- Tried:
  `secret init pwsh` exited 2 with possible values `fish, bash, zsh`;
  with `FOO=bar`,
  fish printed `bar` for `echo $FOO`
  while pwsh printed empty for `$FOO` and `bar` only for `$env:FOO`;
  completion registration appears only in the three text files named in Files.
- Mend:
  add a PowerShell completion block and test a real pwsh completion parse;
  make the `doctor` PATH hint choose `$env:PATH` and the shell's own start file;
  add zsh and pwsh prompt snippets and use `$env:CONTAINERS_CONF_OVERRIDE` for pwsh;
  give fish a way to run a rule program through `secret run` when backgrounded,
  or record the limitation as an owner decision.

### F2 `before-enter`, beyond the known PowerShell hook work

- Files:
  `package/before-enter/cli/src/reading_shell_text/shell_names.rs:33` to `66`,
  `src/reading_shell_text/commands_in_a_line.rs:140` to `142`,
  `README.md:5` to `6`,
  `30`,
  `150`,
  `153`.
- Meets:
  `before-enter init pwsh` and `before-enter explain --shell=pwsh` are refused;
  there is no PowerShell grammar,
  variable-assignment rule or quoting rule,
  so even with a PowerShell hook the typed line cannot be checked;
  recordings use the bash hook only.
- Tried:
  the built `before-enter init pwsh` and `before-enter explain --shell=pwsh`
  both exited 2 with possible values `bash, zsh, fish`.
- Mend:
  add PowerShell to `Shell`,
  its word and quote reader,
  its tree-sitter command grammar,
  and `check` and `explain` tests;
  record the hook in each of the four shells after F16.

### F3 `folder-variables`, beyond the known PowerShell hook work

- Files:
  `package/folder-variables/cli/src/shells/mod.rs:23` to `55` and `121` to `151`,
  `src/lib.rs:58`,
  `71`,
  `README.md:203` to `236`.
- Meets:
  `folder-variables hook pwsh` and `folder-variables apply --shell pwsh` are refused;
  no PowerShell line writer exists for `$env:NAME = '...'` or `Remove-Item Env:NAME`,
  so a PowerShell hook would have nothing to apply.
- Tried:
  the built `folder-variables hook pwsh` exited 1 with
  `there is no hook for shell "pwsh"; use bash, zsh or fish`;
  `folder-variables apply --shell pwsh --folder ...` exited 1 with
  `there is no shell code for "pwsh"; use bash, zsh or fish`.
- Mend:
  add `Shell::PowerShell`,
  its quoting,
  its export and unset lines,
  and tests that reject and accept the four names;
  the hook text itself is part of the known hook work.

### F4 `async-prompt`, beyond the known self-install work

- Files:
  `package/async-prompt/cli/README.md:50`,
  `src/printing_the_hook_for_a_shell/hook_text_for_each_shell.rs:107` to `113`.
- Meets:
  all four hook texts exist,
  but the README says the recordings use the bash hook in `~/.bashrc`;
  no fish,
  zsh or pwsh demonstration exists.
- Tried:
  `async-prompt init pwsh` exited 0 and printed the PowerShell hook.
- Mend:
  record the other three shells after the recorder supports them in F16;
  the missing self-install is already the known work.

### F5 `chromapm`, beyond the known PowerShell hook work

- Files:
  `package/chromapm/cli/README.md:271` to `290`,
  `333` to `349`,
  `src/toolchain/verb_grammar.rs:239`.
- Meets:
  the hook command and README know bash,
  fish and zsh only;
  the non-interactive agent-shell paragraph gives `BASH_ENV`,
  `~/.zshenv` and fish config instructions only,
  with no PowerShell instruction;
  this is part of the known missing PowerShell hook.
- Tried:
  the built `chromapm hook pwsh` exited 2 with possible values `bash, fish, zsh`.
- Mend:
  no separate code gap found beyond the known hook;
  add the PowerShell non-interactive paragraph with that hook.

### F6 `environment/launcher` prints assignments for bash and fish only

- Files:
  `package/environment/launcher/src/cli-arguments.ts:102` to `108`,
  `src/shell-output.ts:12`,
  `100` to `111`,
  `README.md:87` to `88`,
  `119` to `121`.
- Meets:
  `launcher shell --shell zsh` is refused although zsh reads the bash export form;
  `launcher shell --shell pwsh` is refused and no `$env:` form exists;
  the README shows an `export PATH=...` line and `eval`/`source` for bash and fish only.
- Tried:
  the committed bundle `bin.mjs shell --shell zsh`,
  `--shell pwsh` and `--shell powershell`
  each exited 2 with `unsupported shell ...; use bash or fish`;
  `--shell bash` and `--shell fish` printed assignments.
- Mend:
  accept `zsh` with POSIX assignments and `pwsh` with `$env:NAME =` lines,
  update usage text,
  and add zsh and pwsh lines and tests to the README.

### F7 `file-enforcer` `shell-path` writes only bash and fish files

- Files:
  `package/file-enforcer/core-rust/src/kind_shell_path.rs:81` to `86`,
  `179` to `204`,
  `src/config_types.rs:184` to `197`,
  `src/kind_shell_path_shell_files.rs:2` to `3`,
  `110` to `111`,
  `200`,
  `package/file-enforcer/cli/README.md:296` to `303`,
  `file-enforcer.config.jsonc:472` to `477`.
- Meets:
  the rule writes `.cache/path.bash` and `.cache/path.fish` only;
  zsh reads `path.bash` with an unset `BASH_SOURCE` and places the wrong root,
  fish rejects the bash `case` syntax,
  and pwsh has no generated file to load;
  zsh and pwsh users never get the checkout's tool folders or agent prepends on `PATH`.
- Tried:
  sourcing the generated `.cache/path.bash`:
  bash contained `.cache/chromapm-bin`,
  zsh exited 0 without it,
  fish reported `'case' builtin not inside of switch block` without it,
  and pwsh `source` failed as an unknown command and `. ` did not add it.
- Mend:
  add `zshOutput` using zsh's own sourced-file path and `pwshOutput` using
  `$PSScriptRoot`,
  update the schema,
  renderer and tests,
  update the README loading lines,
  and regenerate the `.cache/path.*` files.
  Split the zsh and pwsh fields into two tasks.

### F8 `search-fetch/core` credential migration cleans `~/.bashrc` only

- Files:
  `package/search-fetch/core/src/migrate.ts:160` to `225`,
  `src/migrate-bashrc.ts:17` to `77`,
  `src/migrate-files.ts:255`.
- Meets:
  migration reads,
  backs up,
  cleans and pins only `${HOME}/.bashrc`;
  old `EXA_API_KEY` and `LINKUP_API_KEY` exports in `.zshrc`,
  fish `config.fish` and the PowerShell profile stay,
  and those shells never get `ENV_LOCAL_JSON_PATH`;
  the final line still says `.bashrc cleaned`.
- Tried:
  the built `migrate.mjs` ran against a disposable home with all four start files
  and a synthetic encrypted store;
  it exited 0,
  removed the two exports and added `export ENV_LOCAL_JSON_PATH=...` to `.bashrc`,
  and left `.zshrc`,
  fish `config.fish` and the pwsh profile unchanged.
- Mend:
  clean and pin each shell's start file with its own syntax,
  locate the PowerShell profile through PowerShell 7 or the documented paths,
  include all files in the backup set,
  name each cleaned file in the message,
  and test each shell in a disposable home.

### F9 `pi-shared/subagent-driver` masks credentials from bash start files only

- Files:
  `package/pi-shared/subagent-driver/src/secret-values-in-the-files-of-this-machine.ts:64` to `71`,
  `427` to `490`,
  `src/shell-assignments-of-a-start-up-file.ts:28` to `33`,
  `src/secret-values-of-this-machine.ts:8`,
  `doc/rules-every-pi-brief-carries.md:302` to `304`.
- Meets:
  the driver reads `.bashrc`,
  `.bash_profile` and `.profile` only;
  tokens exported in `.zshrc`,
  `.zshenv`,
  fish `config.fish` or a PowerShell profile
  are not masked in tool results or transcripts;
  the reader understands `export` and `declare -x` only,
  not `set -gx` or `$env:NAME =`;
  the brief rule repeats the bash-only list.
- Tried:
  importing `readSecretValuesOfThisMachine` against a disposable home with
  `TOKEN_SECRET` in `.bashrc`,
  `.zshrc` and fish `config.fish`
  returned only `.bashrc TOKEN_SECRET=bash-value`
  and listed only `.bashrc` as a source.
- Mend:
  add zsh,
  fish and PowerShell start files,
  parse their assignment syntax,
  update the rule document and tests,
  and test with a disposable home per shell.

### F10 `agent-harness-shared/shell-command-analyzer` misses fish and PowerShell scripts

- Files:
  `package/agent-harness-shared/shell-command-analyzer/src/shell-script-file.ts:16` to `43`,
  `src/guard-file-read.ts:41`,
  `README.md:5`.
- Meets:
  a script is recognized as a shell script only for `.bash`,
  `.bats`,
  `.dash`,
  `.ksh`,
  `.sh`,
  `.zsh`
  and shebangs for ash,
  bash,
  dash,
  ksh,
  mksh,
  sh and zsh;
  `.fish`,
  `.ps1`,
  `#!/usr/bin/env fish` and `#!/usr/bin/env pwsh`
  are not recognized,
  so the literal-`rm` and here-document file guards skip them;
  the parser itself is `unbash`,
  Bash only.
- Tried:
  importing `isShellScriptFile` returned true for `a.sh` and `a.zsh`,
  and false for `a.fish`,
  `a.ps1`,
  `#!/usr/bin/env fish` and `#!/usr/bin/env pwsh`.
- Mend:
  add `.fish`,
  `.ps1` and the fish,
  pwsh and powershell shebang names,
  update the size measurement in `guard-file-read.ts`,
  and decide and test what the Bash parser does with a file it cannot read.

### F11 `claude-code-plugin/guardrail` checks Bash tool calls only

- Files:
  `package/claude-code-plugin/source/src/handler/guardrail.ts:245`,
  `295`,
  `package/claude-code-plugin/guardrail/.claude-plugin/plugin.json`,
  `package/claude-code-plugin/hook-type/src/tool-inputs-union.ts:54`.
- Meets:
  Claude Code has a PowerShell tool:
  `doc/decision/claude-code-bash-blocking-timeout.md:104` to `106` says the change
  applies to the Bash tool only and `PowerShell is unchanged`,
  and `doc/troubleshooting/claude-code-subagent-background-wait-context-dump.md:108`
  quotes the `Bash or PowerShell tool command` setting;
  the local hook type map has no PowerShell entry and its `Bash` input only;
  the plugin's PreToolUse hook has no tool matcher and receives every tool,
  but the handler checks only `tool_name === 'Bash'`;
  a PowerShell tool call reaches the final
  `if (event.tool_name !== 'Agent') return {}`
  and is allowed without any of the shell checks.
- Tried:
  source and doc inspection;
  no PowerShell tool was available on this host.
- Mend:
  add the PowerShell tool input shape to `hook-type`,
  then handle the tool with equivalent checks or refuse it explicitly
  until such a handler exists,
  and add a fixture with a PowerShell tool event.

### F12 `claude-code-plugin/bash-output-filter` leaves PowerShell unchanged

- Files:
  `package/claude-code-plugin/bash-output-filter/README.md:247`,
  `doc/decision/claude-code-bash-blocking-timeout.md:104` to `106`,
  `package/claude-code-plugin/source/src/handler/bash-output-filter/index.ts:116` to `118`,
  `183`,
  `package/claude-code-plugin/bash-output-filter/.claude-plugin/plugin.json`.
- Meets:
  PreToolUse is matched for `Bash` only,
  and the handler returns `{}` for any tool name other than `Bash`;
  the README and decision say `PowerShell is unchanged`;
  PowerShell tool calls get no output filtering and no foreground timeout.
- Tried:
  source and doc inspection;
  no PowerShell tool was available on this host.
- Mend:
  add a PowerShell PreToolUse matcher and handler branch with a pwsh-safe wrapper
  and timeout,
  or state the refusal explicitly in the hook output;
  add a PowerShell event fixture.

### F13 `claude-code-plugin/hook-type` and `terminal-title` map Bash only

- Files:
  `package/claude-code-plugin/hook-type/src/tool-inputs-union.ts:50` to `54`,
  `package/claude-code-plugin/source/src/handler/terminal-title/tool-titles.ts:22` to `28`,
  `package/agent-harness-shared/terminal-title/src/entries.ts:227`,
  `package/pi-plugin/terminal-title/src/tool-titles.ts:24`.
- Meets:
  the hook type map lists `Bash` and no PowerShell tool;
  the Claude Code type library has no input shape for the PowerShell tool that
  the decision and troubleshooting docs name;
  Claude Code titles a shell command only for `Bash`;
  a PowerShell tool call receives a generic or fallback title with no command summary;
  Pi maps only its `bash` tool.
- Tried:
  source and doc inspection;
  no PowerShell tool was available on this host.
- Mend:
  add a PowerShell input shape to `hook-type`,
  add its title entry for the command field once the host input shape is confirmed,
  and test it;
  Pi's tool map has only `bash`.

### F14 `codex-plugin/bash-limit` handles Bash events and POSIX shell source only

- Files:
  `package/codex-plugin/bash-limit/README.md:1` to `5`,
  `67`,
  `117` to `125`,
  `src/protocol.rs:40` to `47`,
  `82` to `87`,
  `src/lib.rs:21` to `38`.
- Meets:
  the hook refuses any event whose `tool_name` is not `Bash`;
  the rewrite prepends `command printf '%s' "$$" > '<path>' || exit 70`
  and quotes paths with POSIX single quoting;
  a PowerShell or fish shell command would either not be seen or receive invalid syntax.
- Tried:
  source inspection;
  the Codex app-server was not started;
  the Rust tests exercise Bash events only.
- Mend:
  name the Bash boundary in the diagnostic and refuse other tool names clearly,
  and if Codex supports another shell add its membership write and quoting per shell.

### F15 `pi-plugin/bash-poke` starts `/bin/bash`, `bash` or `sh` by name

- Files:
  `package/pi-plugin/bash-poke/src/shell-resolution.ts:191` to `265`,
  `README.md:105` to `108`.
- Meets:
  the extension takes over `!` commands and always chooses `/bin/bash`,
  then `bash` on `PATH`,
  then `sh`;
  it ignores `$SHELL` and the Pi setting,
  so fish,
  zsh and pwsh users' `!` lines run in a different shell.
- Tried:
  importing `resolveShell` with `SHELL=/usr/bin/fish` and a `PATH` holding the
  four shells returned `{"command":"/bin/bash","args":["-c"]}`.
- Mend:
  resolve the user's shell through the available Pi setting or `$SHELL`,
  use `-c` for fish and zsh and `-Command` for pwsh,
  and add resolution tests per shell;
  or document Bash-only in the extension.

### F16 `terminal-recording/recorder` records in bash only

- Files:
  `package/terminal-recording/recorder/src/environment-process.ts:339` to `341`,
  `README.md:516` to `525`,
  scenario `sampleFiles` written to `.bashrc` in many packages.
- Meets:
  every recording starts `/bin/bash --noprofile --rcfile /recording/input/recording-bashrc -i`;
  the startup file sets a bash `PS1`,
  clears `HISTFILE` and sources `.bashrc`;
  no scenario can choose fish,
  zsh or pwsh,
  so the known five READMEs record the bash hook only.
- Tried:
  source and README inspection;
  the recording container was not started;
  the bash-only startup is what the scenario `.bashrc` files target.
- Mend:
  add a scenario shell field and per-shell startup and prompt files,
  and record tests for each shell;
  split fish,
  zsh and pwsh into separate tasks.

### F17 `terminal-recording/windows-desktop-video` uses Windows PowerShell 5.1

- Files:
  `package/terminal-recording/windows-desktop-video/src/terminal-settings.ts:5` to `8`,
  `19` to `28`.
- Meets:
  the Windows Terminal default profile is the built-in Windows PowerShell profile
  and the command line runs `powershell.exe`,
  which is Windows PowerShell 5.1,
  not PowerShell 7;
  the owner's four shells mean PowerShell 7 or newer only.
- Tried:
  source inspection only;
  Windows was not run because the rules in the brief put it out of scope,
  and this run chose not to rent a Windows guest through `mvm`.
- Mend:
  use the `pwsh.exe` profile and command line,
  ensure the guest image carries PowerShell 7,
  and verify the video on Windows later.

### F18 `mvm` scans and deletes bash and zsh history but not fish or pwsh

- Files:
  `package/mvm/cli/src/image-private-material-scan.ts:238` to `245`,
  `src/dev-tools-recipe-guest-lines.ts:80`.
- Meets:
  the image scanner flags `.bash_history`,
  `.zsh_history` and `.python_history`,
  but misses fish's `~/.local/share/fish/fish_history`
  and PowerShell's `ConsoleHost_history.txt` under `PSReadLine`;
  the bake cleanup removes only `/root/.bash_history /home/*/.bash_history`,
  leaving zsh,
  fish and pwsh histories in the image too.
- Tried:
  running `privateMaterialFindingsIn` over a disposable root holding
  `.bash_history`,
  `.zsh_history`,
  fish `fish_history` and pwsh
  `ConsoleHost_history.txt`;
  it reported shell-history for `.bash_history` and `.zsh_history` only.
- Mend:
  add the fish and PowerShell history paths to both the scanner and cleanup,
  remove `.zsh_history` in cleanup,
  and add disposable image-root tests.

### F19 `config/sudo-request-notice` does not know pwsh and quotes for POSIX

- Files:
  `package/config/sudo-request-notice/src/read-sudo-request.ts:28` to `39`,
  `src/notice-text.ts:23` to `75`.
- Meets:
  the starter shell list has bash,
  dash,
  fish,
  zsh,
  sh and others but not
  `pwsh` or `powershell`;
  a sudo request started in pwsh stops at `pwsh`
  and names pwsh instead of the program behind it;
  `quoted` escapes a single quote with POSIX `'\''` only,
  which is not PowerShell quoting.
- Tried:
  `readSudoRequest` over a fake proc tree with sudo started by pwsh,
  itself started by claude,
  returned program `pwsh` and notice title
  `pwsh is asking for sudo`;
  `noticeText` rendered the word `it's` as `'it'\''s'` in POSIX quoting.
- Mend:
  add `pwsh` and `powershell` to the starters,
  pass the found shell's kind to the notice text or use a shell-neutral escape,
  and add fake-proc tests for a pwsh parent.

### F20 `monorepo-task/core-exec` runs shell commands through `/bin/sh` or `cmd.exe`

- Files:
  `package/monorepo-task/core-exec/src/command.ts:71` to `73`,
  `120` to `128`,
  `src/depends-resolve.ts:204`,
  `src/depends-staleness-aggregate.ts:115`,
  `README.md:370` to `372`,
  `node_modules/nano-spawn/source/spawn.js:58` to `68`,
  `node_modules/nano-spawn/source/windows.js:5` to `16`.
- Meets:
  `task-command --shell` and `task-depends` shell queries pass `shell: true`
  to nano-spawn,
  which uses `/bin/sh` on Unix and `cmd.exe` on Windows;
  fish and pwsh syntax fails,
  and the Windows fallback is an older shell,
  not PowerShell 7.
- Tried:
  `node src/command.ts --shell -- 'printf ... "$0"; echo ${HOME:-none}'`
  printed `zero=/bin/sh` and expanded the POSIX form;
  `/bin/sh` is a symlink to bash on this host.
- Mend:
  add an explicit shell choice to the command and dependency options,
  or read a configured shell,
  and invoke fish,
  zsh,
  bash or pwsh with its own `-c` or `-Command`;
  document the default POSIX `/bin/sh` and `cmd.exe` contract.

### F21 `shell-argument-core` quotes for POSIX only, and `wg/cli-quicker` prints it

- Files:
  `package/shell-argument/core/src/shell-quote.ts:14` to `38`,
  `README.md:29`,
  `package/wg/cli-quicker/src/shell-quote.ts:95` to `112`,
  `src/tunnel-teardown-manual.ts:299` to `378`.
- Meets:
  `shellQuote` produces a POSIX single-quoted word with `'\''`;
  PowerShell parses that form as a syntax error;
  `wg-quicker` uses the same spelling in the teardown commands it prints for a person.
- Tried:
  `printf '%s\n' 'it'\''s'` printed `it's` in bash,
  zsh and fish,
  and pwsh exited 1 with a parser error.
- Mend:
  add shell-aware quoting or a PowerShell form to `shell-argument-core`,
  use it for commands printed to a person,
  and add a prompt to choose the shell or say the printed commands are POSIX.

### F22 `terminal-exec` examples start `bash -l` by name

- Files:
  `package/terminal-exec/cli/README.md:45`,
  `227`,
  `src/index.ts:11` to `13`,
  `src/build-command.ts:120`,
  `src/cli.ts:41` to `42`.
- Meets:
  the launcher itself passes a command through and starts no shell,
  but its README,
  help examples and recording show `terminal-exec bash -l`,
  so a fish,
  zsh or pwsh user sees a bash shell started by name
  and no example of their own shell.
- Tried:
  source inspection;
  no terminal emulator window was opened.
- Mend:
  show `terminal-exec` alone for the terminal's own shell,
  or show a shell-neutral `$SHELL` form and a note per shell,
  and update the recording.

### F23 `git-policy` SSH-agent refusal names bash and fish commands only

- Files:
  `the_sentence_after_the_refusal.rs:197` to `198` under `package/git-policy/cli`,
  `src/uploading_large_files/deciding_when_a_push_uploads_and_reading_a_host_key_refusal/lfs_pre_push.rs:529`,
  `README.md:9717` to `9718`.
- Meets:
  the refusal tells the person to start an agent with
  `eval "$(ssh-agent)"` or `eval (ssh-agent -c)` in fish;
  a pwsh user gets no command that works in PowerShell
  and PowerShell says `eval` is not recognized.
- Tried:
  source inspection and the syntax probe;
  `eval` failed in pwsh with `The term 'eval' is not recognized`
  and worked in bash,
  zsh and fish.
- Mend:
  add a PowerShell form,
  such as `Start-Service ssh-agent` on Windows
  and a tested pwsh command on Unix,
  and update the message and README tests.

### F24 README instructions a person pastes that fail in a missing shell

Shared syntax probe results:

- A trailing `\` continues a line in bash,
  zsh and fish,
  and fails in pwsh.
- `${HOME}` and `${VAR:-default}` fail in fish with `Variables cannot be bracketed`,
  and in pwsh the default form yields empty text.
- `export NAME=value` runs in bash,
  zsh and fish and fails in pwsh with
  `The term 'export' is not recognized`.
- `NAME=value command` runs in bash,
  zsh and fish and fails in pwsh.
- `NAME=$(command)` runs in bash and zsh,
  fails in fish with
  `Unsupported use of '='`,
  and fails in pwsh.
- `for x in ...; do ...; done` runs in bash and zsh,
  fails in fish with `Missing end to balance this for loop`
  and in pwsh with `Missing opening '(' after keyword 'for'`.
- `set -o pipefail` runs in bash and zsh,
  fish says `fish does not have shell options`
  and pwsh raises a `Set-Variable` error.
- `$(command)` runs in all four shells,
  `&&` runs in all four shells,
  and single quotes preserve their content in all four.
- The single-quoted `adb shell 'for p in ...; do ...; done'` at
  `package/android-exempt-unused/cli/README.md:73` passed the same text in all four
  when tried with a stand-in `adb`.

User-facing lines:

- Backslash continuation only,
  failing in pwsh:
  `package/advisor/claude-code-mcp/README.md:78`,
  `package/claude-cpu-cap/daemon/README.md:779` to `782`,
  `package/config/sudo-request-notice/README.md:70` to `72`,
  `package/config/tofu/README.md:92` to `93` and `213` to `219`,
  `package/crate-release/cli/README.md:896` to `897`,
  `package/desktop-notification/core/README.md:66` to `67`,
  `package/firewall/ivpn-ipv6-rule-repair/README.md:261` to `269` and `390` to `392`,
  `package/hardware-error/watch/README.md:557` to `559`,
  `package/music-player/desktop-app/README.md:805`,
  `881`,
  `2003`,
  `2006` to `2007`,
  `2649` to `2650`,
  `2689` to `2690`,
  `package/mvm/cli/README.md:1457`,
  `6460`,
  `6698`,
  `package/open-code-review-issue/cli/README.md:127` to `181`,
  `package/search-fetch/mcp/README.md:106`,
  `package/terminal-recording/readme-images/README.md:50` to `53`,
  `package/terminal-recording/recorder/README.md:480` to `483`,
  `548` to `549`,
  `575` to `576`,
  `package/terminal-recording/windows-desktop-video/README.md:58` to `60`,
  `package/windows-firewall/windows-access-rust/README.md:149` to `155`,
  `package/wg/cli-quicker-exempt/README.md:133` to `134`.
- `export` or environment assignment,
  failing in pwsh,
  and in fish for standalone assignment and for `${VAR:-default}`:
  `package/claude-code-plugin/source/README.md:209`,
  `package/pi-plugin/spawn/README.md:106`,
  `package/config/cosign/README.md:18`,
  `24`,
  `package/config/pnpr/README.md:244` to `252`,
  `package/duplicate-prose/cli/README.md:109` to `113`,
  `package/environment/launcher/README.md:88` and `120` to `121`,
  `package/file-enforcer/cli/README.md:296` to `303`,
  `package/forbidden-strings/cli/README.md:180` to `192`,
  `329`,
  `852` to `854`,
  `package/music-player/desktop-app/README.md:847`,
  `884`,
  `896`,
  `package/mvm/cli/README.md:4282` to `4283`,
  `4292` to `4293`,
  `6443`,
  `6557`,
  `package/pi-plugin/bash-poke/README.md:248`,
  `package/pi-shared/subagent-driver/README.md:1594`,
  `1909` to `1913`,
  `4852` to `4866`,
  `5235` to `5252`,
  `6607` to `6611`,
  `6644`,
  `package/terminal-exec/cli/README.md:45`,
  `227`,
  `package/codex-plugin/bash-limit/README.md:72` to `103`.
- A loop in a shell snippet,
  failing in fish and pwsh:
  `package/pi-shared/subagent-driver/README.md:1594`.
- Labeled bash output with `set -o pipefail`,
  failing in fish and pwsh:
  `package/forbidden-strings/cli/README.md:851` to `854`.
- Smallest mend for each line:
  put the command on one line,
  or show the fish and pwsh forms beside the POSIX form,
  and use `$HOME` instead of `${HOME}` where only the home path is meant;
  verify each rewritten line in all four shells.

### F25 internal developer and test README snippets with POSIX-only syntax

These are not install or use instructions for a tool's user,
but they still fail when pasted into pwsh or fish.
They share F24's syntax results and mend.

- Backslash continuation,
  failing in pwsh:
  `package/fy/cli-rust/README.md:248`,
  `package/git-policy/cli/README.md:11722`,
  `package/logger/core/README.md:496` to `499`,
  `package/monorepo-task/core-exec/README.md:1678` to `1680`,
  `4524` to `4526`,
  `package/music-player/search-core/README.md:145` to `153`,
  `package/mutation-test/cli-cargo-mutants/README.md:90` to `92`,
  `313`,
  `package/nested-wayland-session/cli/README.md:433`,
  `945` to `946`,
  `1134` to `1135`,
  `1300` to `1302`,
  `package/ssg/aquati.cat/README.md:605` to `618`.
- Environment assignment before a command,
  failing in pwsh:
  `package/monorepo-task/core-exec/README.md:1680`,
  `package/upstream-fork/deepmerge-ts.fuzz/README.md:241`,
  `258` to `259`.
- Mend:
  put each command on one line,
  or add a pwsh and fish line where the assignment carries meaning.

Checked and found portable:
`package/android-exempt-unused/cli/README.md:73`,
`package/cloudflare-worker/rand/README.md:63`,
`package/config/mount-860/README.md:39`,
`package/test-harness/core-matrix/README.md:339`,
`package/rss/app/README.md:100` to `110` (a `.env` file,
not shell syntax),
and `package/cpu-temperature/cli/README.md:82` to `84` (a unit config file).

### F26 `ide/app` has no fish or PowerShell grammar

- Files:
  `package/ide/app/src/bin/ide-runtime.rs:42` to `65`,
  `package/ide/app/tests/syntax_inventory.rs:253` to `269`.
- Meets:
  the IDE runtime's pinned Helix grammar list contains `bash` and `batch`,
  but no fish or PowerShell grammar;
  a person editing `.fish` or `.ps1` gets no grammar for those shells,
  and the syntax inventory tests cover only a shell script read as bash.
- Tried:
  source inspection;
  the IDE window was not opened.
- Mend:
  add the fish and PowerShell grammar ids to `GRAMMARS`,
  update the language inventory test,
  and rebuild the runtime asset.

## Tasks

Each task is one sitting of at most an hour.
Task titles say the work;
the finding and files say what to change and how to check it.
Recording tasks depend on the recorder tasks T14 to T16.

- T1:
  Add zsh and pwsh output to environment/launcher.
  F6.
  Extend `ShellName`,
  `cli-arguments.ts` and `shell-output.ts`,
  update the README lines,
  and run the built bundle under zsh and pwsh with a test environment.
- T2:
  Add a zsh path file to file-enforcer shell-path.
  F7.
  Add `zshOutput`,
  the zsh sourced-file path,
  renderer,
  config decode and tests;
  update the README loading line and regenerate the local file.
- T3:
  Add a pwsh path file to file-enforcer shell-path.
  F7.
  Add `pwshOutput`,
  `$PSScriptRoot`,
  renderer,
  config decode and tests;
  update the README loading line and regenerate the local file.
- T4:
  Clean zsh and fish profiles in search-fetch migration.
  F8.
  Extend `migrate.ts` and `migrate-bashrc.ts` to the zsh and fish files
  with their own pin lines,
  include them in backups and tests,
  and update the final message.
- T5:
  Clean the pwsh profile in search-fetch migration.
  F8.
  Find the PowerShell profile,
  remove the old `$env:` keys,
  add the pwsh store pin,
  and test in a disposable home.
- T6:
  Mask zsh and fish start-file secrets in subagent-driver.
  F9.
  Add the zsh and fish files to `SHELL_START_FILE_NAMES`,
  teach the reader `export` and `set -gx`,
  update the rule document and tests.
- T7:
  Mask pwsh start-file secrets in subagent-driver.
  F9.
  Add PowerShell profile locations and `$env:NAME =` and `Set-Item Env:`,
  update the rule document and tests,
  and verify with the disposable-home probe.
- T8:
  Recognize fish and pwsh scripts in shell-command-analyzer.
  F10.
  Extend `SHELL_SCRIPT_EXTENSIONS` and `SHELL_SHEBANG_PROGRAM_NAMES`,
  update the measurement comment,
  and test the classifier and guards.
- T9:
  Guard PowerShell tool calls in the Claude Code guardrail.
  F11.
  Add a PowerShell branch or an explicit refusal in `guardrail.ts`,
  add its event fixture,
  and state the chosen behavior in the README.
- T10:
  Filter PowerShell output in bash-output-filter.
  F12.
  Add a PowerShell matcher and handler branch with pwsh-safe wrapper and timeout,
  or refuse it explicitly,
  and add the event fixture.
- T11:
  Add PowerShell tool shape and title entry.
  F13.
  Add the PowerShell input shape to `hook-type`,
  read the host's PowerShell tool input,
  add the terminal-title entry,
  and add tests.
- T12:
  Name or extend the shell boundary in codex-plugin/bash-limit.
  F14.
  Refuse non-Bash events with a clear diagnostic,
  or add fish and pwsh membership prefixes if Codex uses them,
  and test the event parser.
- T13:
  Resolve all four shells in pi-plugin/bash-poke.
  F15.
  Read the available shell setting or `$SHELL`,
  build the invocation per shell,
  add resolution tests,
  and update the README.
- T14:
  Add fish support to terminal-recording/recorder.
  F16.
  Add a scenario shell choice and fish startup and prompt files,
  with a test scenario in fish.
- T15:
  Add zsh support to terminal-recording/recorder.
  F16.
  Add the zsh startup and prompt path and a test scenario.
- T16:
  Add pwsh support to terminal-recording/recorder.
  F16.
  Add the pwsh startup and profile path and a test scenario.
- T17:
  Use PowerShell 7 in windows-desktop-video.
  F17.
  Change the profile,
  the `powershell.exe` command and the guest image need,
  and record the Windows verification as required.
- T18:
  Scan and remove fish and pwsh histories in mvm.
  F18.
  Add the history paths to the scanner,
  remove zsh,
  fish and pwsh histories in the guest cleanup,
  and add disposable-root tests.
- T19:
  Teach sudo-request-notice pwsh.
  F19.
  Add `pwsh` and `powershell` to the starter set,
  pass the shell to the quoting or use neutral quoting,
  and add fake-proc tests.
- T20:
  Let monorepo-task/core-exec select the shell.
  F20.
  Add a shell option or configured shell for `task-command --shell` and the
  dependency probes,
  invoke the four shells correctly,
  and update the README and tests.
- T21:
  Add shell-aware quoting for printed commands.
  F21.
  Add a shell kind or PowerShell form to `shell-argument-core`,
  use it in `wg-quicker` manual output,
  and test the quote probe in each shell.
- T22:
  Replace bash examples in terminal-exec documentation.
  F22.
  Update the README examples,
  help examples and recording to show the terminal's
  own shell or a per-shell line.
- T23:
  Add a PowerShell SSH-agent line to git-policy.
  F23.
  Update both refusal sentences and the README with a tested PowerShell form,
  and update the text tests.
- T24:
  Add pwsh completion and hints to secret.
  F1.
  Add a PowerShell completion block,
  make the PATH hint shell-specific,
  and add zsh and pwsh prompt snippets plus the `$env:` doc line.
- T25:
  Decide fish background handling for secret.
  F1.
  Either implement a fish wrapper that keeps `&` through `secret run`,
  or record the owner limit where users meet it;
  change no other tool while deciding.
- T26:
  Add PowerShell word and quote reading to before-enter.
  F2.
  Add PowerShell quoting and variable-assignment rules with tests.
- T27:
  Add PowerShell command grammar to before-enter.
  F2.
  Add the PowerShell tree-sitter grammar and extractor,
  accept `pwsh` in `check` and `explain`,
  and add tests.
- T28:
  Add a PowerShell line writer to folder-variables apply.
  F3.
  Add `Shell::PowerShell`,
  quoting,
  export and unset lines,
  accept it in `apply --shell` and `hook`,
  and test both commands.
- T29:
  Add the PowerShell paragraph to chromapm README.
  F5.
  Write the non-interactive agent-shell paragraph with the PowerShell hook
  when that hook lands.
- T30:
  Record secret demos in fish,
  zsh and pwsh.
  F1 and F16.
  Add one recording per shell after T14 to T16 and update the README media.
- T31:
  Record before-enter demos in fish,
  zsh and pwsh.
  F2 and F16.
  Add one recording per shell after T14 to T16 and update the README media.
- T32:
  Record async-prompt demos in fish,
  zsh and pwsh.
  F4 and F16.
  Add one recording per shell after T14 to T16 and update the README media.
- T33:
  Record chromapm demos in fish,
  zsh and pwsh.
  F5 and F16.
  Add one recording per shell after T14 to T16 and update the README media.
- T34:
  Record folder-variables demos in fish,
  zsh and pwsh.
  F3 and F16.
  Add one recording per shell after T14 to T16 and update the README media.
- T35:
  Make advisor and duplicate-prose README commands shell-neutral.
  F24 lines for `advisor/claude-code-mcp` and `duplicate-prose/cli`.
  Put the commands on one line or add fish and pwsh forms and syntax-check them.
- T36:
  Make forbidden-strings and mvm README commands shell-neutral.
  F24 lines for `forbidden-strings/cli` and `mvm/cli`.
  Replace variable assignments and continuations with single lines or shell forms,
  and replace the bash pipefail note with four-shell text.
- T37:
  Make cosign,
  pnpr and tofu README commands shell-neutral.
  F24 lines for `config/cosign`,
  `config/pnpr` and `config/tofu`.
  Put each command on one line and add env forms where needed.
- T38:
  Make sudo-notice,
  hardware-watch and firewall READMEs shell-neutral.
  F24 lines for `config/sudo-request-notice`,
  `hardware-error/watch`
  and `firewall/ivpn-ipv6-rule-repair`.
  Put each command on one line and replace `${HOME}` with `$HOME` where present.
- T39:
  Make tool README commands shell-neutral in four packages.
  F24 lines for `claude-code-plugin/source`,
  `pi-plugin/spawn`,
  `claude-cpu-cap/daemon` and `crate-release/cli`.
  Add fish and pwsh PATH and continuation forms.
- T40:
  Make four more tool READMEs shell-neutral.
  F24 lines for `desktop-notification/core`,
  `open-code-review-issue/cli`,
  `search-fetch/mcp` and `terminal-recording/readme-images`.
  Put commands on one line or add shell forms.
- T41:
  Make recording,
  firewall and wg README commands shell-neutral.
  F24 lines for `terminal-recording/recorder`,
  `terminal-recording/windows-desktop-video`,
  `windows-firewall/windows-access-rust` and `wg/cli-quicker-exempt`.
  Put commands on one line or add shell forms.
- T42:
  Make app and driver README commands shell-neutral.
  F24 lines for `music-player/desktop-app`,
  `pi-shared/subagent-driver`,
  `codex-plugin/bash-limit` and `pi-plugin/bash-poke`.
  Replace loops,
  exports and continuations and check the syntaxes.
- T43:
  Put internal README snippets on one line.
  F25 paths for `fy/cli-rust`,
  `git-policy/cli`,
  `logger/core`,
  `monorepo-task/core-exec`,
  `music-player/search-core`,
  `mutation-test/cli-cargo-mutants`,
  `nested-wayland-session/cli`,
  `ssg/aquati.cat` and `upstream-fork/deepmerge-ts.fuzz`.
  Keep each command's meaning and check it with `bash -n`,
  `zsh -n`,
  `fish --no-execute` and the PowerShell parser.
- T44:
  Add fish and PowerShell grammars to ide/app.
  F26.
  Add the grammar ids to `GRAMMARS`,
  extend the syntax inventory tests,
  and rebuild the runtime asset.

## Checks run

- The syntax probe ran in bash,
  zsh,
  fish and pwsh with a disposable `HOME`;
  its results are the syntax statements in F24 and F25.
- The tool probes ran the built `before-enter`,
  `folder-variables`,
  `chromapm`,
  `secret`,
  `async-prompt`,
  the launcher bundle,
  the search-fetch migration,
  the shell-script classifier,
  the start-file masking reader and `task-command --shell`.
  Their output files are `keep/shell-syntax-probe.txt`,
  `keep/tool-probe.txt`,
  `keep/tool-probe-more.txt` and `keep/extra-probes-2026-12-27T06-15.txt`.
- The extra probes in `keep/extra-probes-2026-12-27T06-15.txt` ran the
  `bash-poke` resolver with `SHELL=/usr/bin/fish`,
  the `mvm` scanner over a disposable image root,
  the sudo-notice reader over a fake proc tree with a pwsh parent,
  and a controlled pwsh dot-source.
- The first pwsh dot-source of `.cache/path.bash` in `keep/tool-probe-more.txt`
  made pwsh hand that `.bash` file to `/usr/bin/xdg-open`;
  on the host the `kde-open` helper aborted with a core dump.
  No window appeared or was used,
  and the controlled stand-in `xdg-open` in `extra-probes` confirmed the call.
- `pants --no-pantsd export-codegen //:check.files` ran and exited 1 on two
  generated files this run did not touch:
  `.agents/rules/agents-overflow-01.md` and `.agents/rules/agents-overflow-02.md`.
  The whole output is in `keep/check-files.txt`;
  both differ under the `agents-md-antigravity-overflow` rule,
  and this run touched neither.
- The temporary systemd scope started for that check was stopped;
  no probe shell,
  container or transient unit of this run remained after it.

## Open questions and limits

- F11 to F13 ask whether Claude Code's PowerShell tool should get full checks,
  filtering and titles,
  or an explicit refusal while the Bash tools are adapted.
- F2 asks whether `before-enter` should parse PowerShell typed lines with its
  own grammar,
  or accept fewer checks there;
  the owner's decision asks for all four shells.
- F20 asks whether `task-command --shell` should gain shell selection
  or keep the POSIX `/bin/sh` and `cmd.exe` contract and say so.
- F21 asks which shell printed `wg-quicker` teardown commands should target,
  or whether the tool should print both a POSIX and a PowerShell form.
- F1 fish background handling needs either a fish wrapper for rule programs
  or an owner limit recorded in the README.
- F17 and the Windows parts of F11 to F14 were not run because the rules in the
  brief put Windows out of scope,
  and this run chose not to rent a Windows guest through `mvm`;
  they rest on source reading and need a Windows check.
- The recordings for the five hooked tools will grow when each shell is added;
  the owner may choose which recordings stay in the READMEs.
- The probes and their measurements are in this run's keep folder beside the
  report at `keep/shell-syntax-probe.txt`,
  `keep/tool-probe.txt`,
  `keep/tool-probe-more.txt`,
  `keep/extra-probes-2026-12-27T06-15.txt` and `keep/check-files.txt`;
  they are not cited as evidence in place of the source lines and real-shell
  results stated here.
