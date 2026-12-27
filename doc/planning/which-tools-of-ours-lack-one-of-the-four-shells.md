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
The owner decided that [a tool that lacks one of the four shells gets it](../decision/every-tool-of-ours-works-in-fish-bash-zsh-and-pwsh-and-installs-its-own-hook.md).
A finding that is mended has left this page;
its commit is the last one that names it here (`git log -S'### F1 ' -- <this page>` for F1).

Still open:

- F16:
  the recorder makes recordings in bash,
  fish and zsh,
  and PowerShell is being built.
  Then F2 and F4 get a recording for each shell.
- F17:
  the program that films Windows Terminal starts the Windows PowerShell 5.1 that Windows brings.
- F18 and F23:
  the session that looks after `mvm` and the Git wrapper does them.
- F24 and F25:
  what is left are lines of packages that other sessions look after.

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
- One part of F1.
  fish has no way to send a function into the background with `&`,
  so a program with a rule cannot be started that way there.
  The README of `secret` says so.

## Findings

Each finding names the file and line,
what a person in the missing shell meets,
what was tried in a real shell where possible,
and the smallest mend.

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
  `package/mvm/cli/README.md:1457`,
  `6460`,
  `6698`,
  `package/open-code-review-issue/cli/README.md:127` to `181`.
- `export` or environment assignment,
  failing in pwsh,
  and in fish for standalone assignment and for `${VAR:-default}`:
  `package/environment/launcher/README.md:88` and `120` to `121`,
  `package/file-enforcer/cli/README.md:296` to `303`,
  `package/mvm/cli/README.md:4282` to `4283`,
  `4292` to `4293`,
  `6443`,
  `6557`,
  `package/pi-plugin/bash-poke/README.md:248`.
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
  `package/git-policy/cli/README.md:11722`.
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
