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
Windows was not run because this brief puts it out of scope;
Windows findings rest on source alone and say so.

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
  Claude Code type library;
  shell-neutral.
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
  library,
  config or binless entry;
  no shell-facing code.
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
  plain program;
  shell-neutral.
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
