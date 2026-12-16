# Open issues outside the 2026-10-31 review, part 04 of 12, read against `origin/main` on 2026-12-15

This file is the part 04 of 12 read of 95 open issues that the whole-repository review of 2026-10-31 did not file,
read against `origin/main` at `0260386ef8` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.
It records,
for each issue,
whether it still holds,
its evidence,
what its stay costs,
whether one of the three later changes overtook it,
and whether another issue here overlaps it.
The run changed no repository file and posted nothing to GitHub.

## Counts

- Holds: 86.
- No longer holds:
  9 issues (597,
  602,
  614,
  662,
  672,
  698,
  699,
  700,
  707).
- Cannot tell: 0.
- Evidence:
  real run 12;
  reader's observation 80;
  plan 3.
- Loss:
  work 76;
  wrong result a user meets 7;
  time 3;
  nothing a user meets 9.
- Overtaken by one of the three later changes:
  0 ended;
  the Git wrapper crate split moved three example files of issue 667 without ending it,
  and the ZFS move and `chromapm` overtook none.
- Overlapping entries:
  7 entries name another issue in this list as sharing a claim
  (624 and 636;
  647,
  651 and 660;
  699 and 707).

## Entries

### 584: lint scope for `prefer-error-is-error`
- Holds:
  holds.
  The rule is still `warn` at `package/config/oxlint/src/rule/restriction.ts:91`,
  the ignore list still hides the trees named in `package/config/oxlint/src/config-base.ts`,
  and `package/config/tofu/mise.toml:113` still has `malformedRecordRejected = error instanceof Error`.
- Evidence:
  reader's observation.
  The issue's lint count and site inventory are a static audit.
- Loss:
  work.
  The scope decision and migration wait;
  nothing a user meets today.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issues 588 to 592 name other `config-oxlint` defects.

### 587: write a CSS linter to replace stylelint
- Holds:
  holds.
  `doc/decision/remove-stylelint.md` still points at this issue,
  `package/css/cli` is a CSS build tool,
  and no `lint:css` task or CSS linter package exists on `origin/main`.
- Evidence:
  plan.
  Stylelint's removal is recorded;
  the replacement is a proposal.
- Loss:
  work.
  CSS has no first-party lint gate;
  nothing a user meets today.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 588: warn-level migration rules still fail lint under `denyWarnings`
- Holds:
  holds.
  `package/config/oxlint/src/config-base.ts:31` sets `denyWarnings: true`,
  `no-class` is still `warn` at `restriction.ts:76`,
  and `doc/migration/no-class.md:4` still says warnings show without blocking CI.
- Evidence:
  reader's observation from the configuration and documents.
- Loss:
  work.
  The documentation misstates CI blocking;
  nothing a user meets at runtime.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 589: stylistic block-body-newline and comma-dangle registered but disabled
- Holds:
  holds.
  Neither rule appears in `package/config/oxlint/src/rule/style.ts`,
  and `package/config/dprint/index.json` still leaves TypeScript formatting unconfigured.
- Evidence:
  reader's observation from the lint configuration.
- Loss:
  work.
  Two implemented rules remain outside the shared policy;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 590: Astro override unreachable under global ignore
- Holds:
  holds.
  `package/config/oxlint/src/config-base.ts:98` still ignores `**/*.astro`,
  while `package/config/oxlint/src/overrides.ts:71` still defines and exports `astroOverride`.
- Evidence:
  reader's observation from the lint configuration.
- Loss:
  work.
  Dead configuration stays;
  a future Astro file would not be linted.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 591: JS and CJS ignores exclude the handwritten KWin script
- Holds:
  holds.
  `package/config/oxlint/src/config-base.ts:76` to `:77` still ignores `**/*.js` and `**/*.cjs`,
  while `package/kwin/key-helper/kwin-script/contents/code/main.js` is tracked source.
- Evidence:
  reader's observation from the ignore list and the tracked script.
- Loss:
  work.
  The KWin script stays outside lint;
  nothing a user meets today.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 584 names the wider ignore-list decision.

### 592: reconcile lint and format docs with current configuration
- Holds:
  holds for most items.
  `package/config/oxlint/README.md` still says `extends` merges only rules,
  says three sidecars,
  and lists four JS plugins;
  `package/config/dprint/README.md` still claims TypeScript formatting;
  `doc/migration/no-class.md:175` still calls `figma/kiwi` blind
  though `package/figma/kiwi/mise.toml:22` defines `lint:oxlint`.
  The `tsdown` item is fixed:
  `index.node.ts:5` now names `rolldown.node.config.ts`.
- Evidence:
  reader's observation from the documents and configuration.
- Loss:
  work.
  Stale docs mislead readers;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 597: openai-fast base-options test requires samplingParams identity
- Holds:
  no longer holds.
  `package/pi-plugin/openai-fast/src/priority-stream-simple.unit.test.ts`
  now compares `samplingParams` with `toEqual` at line 131 and uses `toBe` for the other keys.
- Evidence:
  real run met the failure originally;
  the present test text ends it.
- Loss:
  nothing a user meets;
  the failing test is fixed.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 602: locked Slint viewer rejects the music-player markup
- Holds:
  no longer holds.
  `package/music-player/desktop-app/Cargo.lock:5530` now locks Slint `1.19.1`,
  `package/music-player/desktop-app/mise.toml:337` says the viewer is the same 1.19 family,
  and `ui/app.slint` no longer contains `align-content`,
  `flex-grow`,
  `flex-shrink` or `flex-basis`.
- Evidence:
  real run met the rejection originally;
  the present lockfile and markup end it.
- Loss:
  nothing a user meets;
  the lint mismatch is gone.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 605: post upstream pi issue about usage limit failures
- Holds:
  holds.
  `doc/planning/pi-openai-accounts.md:16` still calls this the upstream reminder issue,
  and no repository record shows the draft posted to `earendil-works/pi`.
- Evidence:
  real run.
  Its 2026-10-05 correction quotes five real assistant records.
- Loss:
  wrong result a user meets.
  A spent ChatGPT account limit ends the run without a route layer failover,
  and a provider-owned retry loop remains the workaround.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 606: talk to Slint upstream about dark-theme selected text
- Holds:
  holds.
  `doc/troubleshooting/slint-fluent-dark-selection-foreground.md:520` still records the upstream issue as not filed,
  and its 2026-11-28 comment says Slint 1.19.1 still selects black accent foreground in dark mode.
- Evidence:
  real run.
  The pixel probe and contrast measurements are recorded in its document.
- Loss:
  work.
  Filing and the upstream correction wait;
  the local tree,
  tree and search views now use the custom ink per the 2026-11-28 correction.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 607: new managed files can be committed before enforcement
- Holds:
  holds.
  `file-enforcer` is now `package/file-enforcer/cli`,
  but it still runs through `prepare:pnpm:others:files`,
  watch mode and manual commands;
  neither it nor a Git wrapper policy enforces managed files in the commit path,
  and `doc/planning/cli-git-rust-open-decisions.md` records that check mode is deliberately not built.
- Evidence:
  real run.
  The issue records a later file-enforcer run rewriting two committed manifests;
  the rewrite happened and the lockfile had drifted.
- Loss:
  wrong result a user meets.
  A managed manifest can land unenforced and fail a locked build
  until another checkout regenerates it.
- Overtaken:
  none of the three.
  The Git wrapper crate split did not move the managed Cargo manifests or add a commit policy.
- Duplicate:
  none.

### 608: talk to Helix upstream about `helix-lsp` logging normal exits
- Holds:
  holds.
  `doc/troubleshooting/helix-lsp-transport-error-level-records.md:439` still records the upstream issue as not filed.
- Evidence:
  real run.
  The document records the log record,
  source lines and a verified prototype.
- Loss:
  work.
  The upstream report waits;
  the local relabeling workaround still names work in progress.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 609: talk to TypeScript upstream about `context canceled` on LSP exit
- Holds:
  holds.
  `doc/troubleshooting/typescript-7-lsp-exit-context-canceled.md:383` still records
  the upstream issue as not filed against `typescript@7.0.2`.
- Evidence:
  real run.
  The document measures status 1 and `context canceled` in three of three runs each.
- Loss:
  work.
  The upstream report waits and the IDE still needs its relabeling workaround.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 611: emit one music-player `support.js` instead of two copies
- Holds:
  holds.
  Both `package/music-player/design/support.js` and its `candidates/support.js` copy
  are tracked (`040488de2c`) and byte-identical at 69150 bytes each;
  all 97 pages still load `./support.js`.
- Evidence:
  reader's observation from file comparison and the duplicate report.
- Loss:
  work.
  The two copies can drift into a stale runtime;
  nothing a user meets while identical.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 613: extract one shared fuzz coverage harness
- Holds:
  holds.
  `package/logger/core.fuzz` and `package/toml-edit/core.fuzz` still carry the only
  two `fuzz-budget.ts` copies with `campaignBudgetMs`,
  no shared coverage package exists,
  and `coverage-report.ts`,
  `coverage-v8.ts` and `coverage-aggregate.ts` remain per sidecar.
- Evidence:
  reader's observation and plan from the duplicate report and the 2026-11-10 check.
- Loss:
  work.
  The three `swallow` policies and target-filter difference can give inconsistent gate behaviour;
  no user meets a wrong result today.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 646 covers internal duplication inside each sidecar.

### 614: transpiled `.js` files emitted beside `.ts` sources
- Holds:
  no longer holds as stated.
  `origin/main` has no `.js` file beside a same-base `.ts` source under `package/*/*/src`;
  the issue's 2026-11-10 comment records the same and only two orphan `.js` files without a `.ts` twin remain,
  plus two handwritten `.js` files under `package/ssg/aquati.cat/fastly-serve/src` with no same-base `.ts` twin.
  The emitting command is still unnamed.
- Evidence:
  reader's observation;
  the comment records real task runs that emitted nothing.
- Loss:
  nothing a user meets;
  the emitter hunt remains work.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 615: the vendored `_ds_bundle.js` is loaded by nothing
- Holds:
  holds.
  The untracked bundle still exists under `package/music-player/design/_ds/`,
  and no tracked file matches `_ds_bundle` or `ds-bundle`.
- Evidence:
  reader's observation from static search;
  the browser network probe is still unrun.
- Loss:
  work.
  Report noise and dead vendored code remain;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 616: recognise vendored, generated, archived and test-only trees in slopo
- Holds:
  holds.
  `slopo.conf.yaml` and `slopo.ignore.txt` still have no path or marker recognition for the four classes,
  and the decision remains open.
- Evidence:
  reader's observation and plan from the duplicate report.
- Loss:
  work.
  The 11 clusters keep needing hash dismissals;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 617: one shared ASCII character-class and text-scan module
- Holds:
  holds.
  `isAlphaNum`,
  `isAsciiLetter` and `isWordChar` still have many definitions across packages,
  and no shared ASCII text package exists;
  `agent-harness-shared/text-scan` is still one partial home.
- Evidence:
  reader's observation from the duplicate report and current tree.
- Loss:
  work.
  The digit-string and whitespace policies still differ between callers;
  nothing a user meets today.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 618: one shared record and value type-guard family
- Holds:
  holds.
  100 files still define a `function isRecord`,
  no shared guard family exists,
  and the two wrong array-accepting copies were fixed in `6107fe8d3d`;
  the 2026-11-09 comment records tests shown failing without the fix and leaves consolidation open.
- Evidence:
  reader's observation from the audit;
  the later fix ran tests.
- Loss:
  work.
  The remaining copies and naming ambiguity wait;
  no user wrong result remains in the fixed copies.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 619: consolidate error-code guards, filesystem probes and path relations
- Holds:
  holds for consolidation.
  `package/fs-path/core` still lacks the shared error-code guard,
  path-relation,
  `syncDirectory` and file-comparison family;
  the wrong probes outside the wrapper were fixed in `6107fe8d3d`,
  and the cited `git-policy/cli` TypeScript files went with the Rust port.
- Evidence:
  reader's observation from the audit;
  the later fixes ran tests.
- Loss:
  work.
  About 50 copies of each predicate remain;
  no user wrong result named remains.
- Overtaken:
  none of the three.
  The Rust port removed the TypeScript files before the crate split.
- Duplicate:
  none.

### 620: shared disposables for temporary directories and process globals
- Holds:
  holds for the shared helpers.
  No shared temp-directory or process-global disposable package exists;
  both wrong argument-vector restores were fixed in `6107fe8d3d`.
- Evidence:
  reader's observation from the audit;
  the later fixes ran tests.
- Loss:
  work.
  The pattern stays hand-rolled across call sites;
  no user wrong result remains.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 622: share the file-manager GTK shell with the sticky prototype
- Holds:
  holds.
  Both `package/file-manager/app` and `package/file-manager/variant-gtk-sticky` exist;
  the sticky keys still handle `BackSpace` and call `focus_pane`,
  its pane calls `set_focusable(false)`,
  and the app still names `PanePlacement` where the prototype names `Placement`.
- Evidence:
  reader's observation from the duplicate report and source.
- Loss:
  wrong result a user meets.
  The two apps still differ in initial selection,
  focus traversal,
  `BackSpace`,
  the Windows rendering workaround and diagnostics.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 623: extract the duplicated music-player Rust core
- Holds:
  holds.
  The Android and desktop players still carry separate decode,
  Opus,
  error and truepeak glue modules;
  `package/music-player/truepeak-core` exists,
  but no shared decode core exists and the error wording copies remain in both trees.
- Evidence:
  reader's observation from the duplicate report and current source.
- Loss:
  work.
  The two error enums and the engine `Drop` can still diverge;
  nothing a user meets in a recorded run.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 638 covers intra-Android Kotlin duplication.

### 624: import pi host config, model-selection and message helpers
- Holds:
  holds for the remaining config,
  path,
  message and goal-entry duplicates.
  The legacy `auto-mode` source named in the issue was removed in `a3955898f1`,
  so its budget-model copies ended;
  `guardrail` and `package/search-fetch/core` still duplicate config reading,
  `getConfigPaths` and `getSettingsPaths` still duplicate path resolution,
  and `pi-runtime-verifier-completion.ts:49` still hardcodes `'goal:state'` instead of the production predicate.
- Evidence:
  reader's observation from the audit and current source.
- Loss:
  work.
  The weaker verifier predicate can accept state the production predicate rejects.
- Overtaken:
  none of the three.
  The package renames are not among them.
- Duplicate:
  636 names the same `guardrail` and `search-fetch` config-file duplicate as out of scope.

### 625: share spawn state and launch flow between Claude and pi plugins
- Holds:
  holds for the duplication.
  `claude-code-plugin/source/handler/claude-spawn` and
  `pi-plugin/spawn` still implement the state and launch flow separately;
  the two silent catches ended in `b6c309cce3`,
  and the current calls log the caught values.
- Evidence:
  reader's observation from the audit and current source.
- Loss:
  work.
  The two implementations still have to change together;
  no silent failure remains.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 636: one JSON HTTP transport for Linkup and Exa
- Holds:
  holds.
  `package/search-fetch/core/src/client-http.ts` and `exa-http.ts` still define their own `postJson`,
  `sendRequest`,
  `isAbortError`,
  `parseJsonResponse` and `formatHttpError` twins,
  and `deepseek-http.ts` adds another transport.
- Evidence:
  reader's observation from the duplicate report and current source.
- Loss:
  work.
  Transport fixes still land in two or three places;
  nothing a user meets today.
- Overtaken:
  none of the three.
- Duplicate:
  624 owns the config-file duplicate that 636 leaves out.

### 637: share Electron main-process lifecycle between the two apps
- Holds:
  holds.
  `package/electron-infra/app-counter/src/main.ts` and
  `package/file-manager/variant-electron/src/main.ts` still each define `configureLinuxWayland`,
  `installAppLifecycleHandlers` and their staging functions,
  and `package/electron-infra/core` has no shared lifecycle.
- Evidence:
  reader's observation from the duplicate report and current source.
- Loss:
  work.
  The darwin exception and Wayland switch list can drift between the apps.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Its 2026-10-20 comment describes different content from the issue body.

### 638: intra-Android duplication in player controller, service and Compose UI
- Holds:
  holds.
  `PlayerController.kt` still has `togglePlay`,
  `setPlayWhenReady`,
  `playCurrent`,
  `openLibrary` and `reconcileLibrary`,
  and `PlaybackService.kt` still has `ensureLibraryLoaded`
  and `reloadFromRoot`;
  the Compose button and menu actions remain duplicated.
- Evidence:
  reader's observation from the duplicate report and current Kotlin source.
- Loss:
  wrong result a user meets.
  The queue-loading copies already handle a missing URI differently,
  and the play-or-reload decision is written twice.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 623 covers the shared Rust core separately.

### 639: move locale-independent render helpers out of per-locale trees
- Holds:
  holds.
  `renderOptionalObject`,
  `renderOptionalComplement` and `capitalizeBody` still exist
  in the Catalan and English locale trees and inline in Chinese;
  `render-helpers.ts` owns only a smaller shared layer,
  and the Catalan plural fallback still appends English `s`.
- Evidence:
  reader's observation from the duplicate report and current source.
- Loss:
  wrong result a user meets.
  A Catalan noun with no declared plural renders English morphology.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 640: three copied prefer-readonly analysis helpers have diverged
- Holds:
  holds.
  The plugin still repeats `propertyValue`,
  `classifyArrayValue`,
  `markCaptured`,
  `oxlintOffset`,
  `inspectActual`,
  `markerDeclaration`,
  `nearestPnpmLockfile` and the other helpers;
  some named divergences moved or were fixed,
  such as shorthand-property handling now in `effect-expression-provenance.ts:273`.
- Evidence:
  reader's observation from the audit and current source.
- Loss:
  work.
  Copies can still make the rule report differently;
  no wrong diagnostic is recorded from a real run.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 641 covers other duplicated plugin helpers.

### 641: move duplicated oxlint rule helpers into shared plugin modules
- Holds:
  holds.
  `unwrapExpression` still appears three times,
  static-member naming still has `getStaticMemberName`,
  `staticMemberName`,
  `getObjectPropertyName` and another copy,
  and `isUnshadowedGlobalIdentifier`,
  `isTsdocBlock`,
  the visitor factories and the `require-example` tail remain duplicated.
- Evidence:
  reader's observation from the duplicate report and current source.
- Loss:
  work.
  The extractors can disagree on computed members and literal keys.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 642: consolidate toml-edit comment scans, block matchers and trivia scanners
- Holds:
  holds.
  `build-comments.ts` and `comments.ts` still carry separate attached and trailing comment walks,
  the four block tests remain,
  and `jsonc-edit/core-ts` still has both `skipTrivia` and `captureTrailing`.
- Evidence:
  reader's observation from the duplicate report and current source.
- Loss:
  work.
  Comment output can round-trip differently between copies;
  no run met a wrong result.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 643: shared runtime paths, JSON parsing and Rust helpers in wg-quicker
- Holds:
  holds.
  The path builders,
  rule needles,
  four JSON parsers and Rust helpers remain duplicated;
  `tunnel-bypass-state-parse.ts:202` still throws `BypassStateError` without forwarding `cause`.
  The 2026-10-08 comment retracts the route-identity defect,
  so only the JSON cause defect and the duplication remain.
- Evidence:
  reader's observation from the issue correction and current source.
- Loss:
  work.
  A parse failure still loses its cause in the diagnostic.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Its 2026-10-20 comment describes different content from the issue body.

### 644: shared steps in vm-builder, watch-restart, file-enforcer, deps-cube and tofu
- Holds:
  holds for the remaining packages.
  `vm-builder` still duplicates `run`,
  `grantFlatpakAccess`,
  `undefineVmIfExists`,
  `importVm` and `copyToLibvirtImages`,
  `watch-restart` still duplicates `globFilterFn` and `regexFilterFn`,
  and the other shared steps remain.
  The old TypeScript `file-enforcer` files named by the issue are gone with the Rust rewrite.
- Evidence:
  reader's observation from the duplicate report and current source.
- Loss:
  wrong result a user meets.
  The two vm-builder copies can chown an imported image to different owners.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 645: shared name validation and backend helpers across mvm, vmsync and MCP
- Holds:
  holds.
  `isValidVmName` and `validateName` still exist in both `package/mvm/cli` and `package/vmsync/cli`,
  `mvm` still has both `destroyAll` and `hetznerDestroyAll`,
  and the transfer,
  size-probe and logout-string copies remain.
- Evidence:
  reader's observation from the duplicate report and current source.
- Loss:
  work.
  `hetznerClone` still validates only the destination and the ready messages differ.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 646: internal duplication inside the fuzz sidecars
- Holds:
  holds.
  `deepmerge-ts.fuzz` still has both `hasEnumerable` and `holds`,
  two `isPropertyKey` definitions and two `isEsbuild` definitions;
  `p-map.fuzz` still has the two workload runners;
  `logger/core.fuzz` still has two `writeAll`;
  and `describeSettlement` remains in two sidecars.
- Evidence:
  reader's observation from the duplicate report and current source.
- Loss:
  work.
  The two enumerability predicates and the fake-cache record formats can still diverge.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 613 covers the cross-sidecar harness separately.

### 647: share forbidden-regex bench helpers, codec mappings and bench harness
- Holds:
  holds at the present paths `package/forbidden-strings/core.bench` and `package/forbidden-strings/core`.
  `port.rs` and `dialectport/atomwrap.rs` still copy `matching_close`,
  `split_top_level`,
  `group_inner_start` and `process_seq`,
  and both public types still repeat the bincode mappings;
  `truepeak-core.bench` still has five `db` helpers.
- Evidence:
  reader's observation from the duplicate report and current source.
- Loss:
  work.
  The copies can drift in cursor and codec behaviour.
- Overtaken:
  none of the three.
- Duplicate:
  660 item 8 tracks the single-line and batched `for_each_candidate` twin that 647 hands to it,
  now consolidated.

### 648: shared webapp helpers in done, doodle-widget and rss
- Holds:
  holds.
  `done/app` still repeats the completion handlers,
  both `toSearchTask` definitions
  and both `jsonResponse` functions;
  `doodle-widget` still has both `serializeInput` and `toRaw`;
  `rss` still defines `isHttpDomainUrl` twice.
- Evidence:
  reader's observation from the duplicate report and current source.
- Loss:
  wrong result a user meets.
  Completion reloads in list views and goes home in the detail view,
  and create can silently drop fields the edit form sends.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 649: share ssg question components, page shell, tokens and CSS base styles
- Holds:
  holds.
  `question-checkbox.ts` and `question-radio.ts` still duplicate `deriveQuestionId` and `renderOption`;
  `langPage` and `tagPage` remain separate;
  `lightTokenDecls` and `darkTokenDecls` remain parallel maps;
  the two webapp `renderPage` functions remain.
- Evidence:
  reader's observation from the duplicate report and current source.
- Loss:
  work.
  The token maps have no parity check and the lang page heading may use the site description label.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 650: shared text, escape and number formatting helpers
- Holds:
  holds for the remaining helpers.
  `escapeMarkdownInline`,
  `escapeHtml`,
  `escapeAttr`,
  `formatDuration`,
  `clamp`,
  `sumValues` and `formatPosition` remain duplicated.
  Item 3 ended
  because `stripGitLine` is gone with the Rust wrapper;
  the apostrophe defect was retracted in the 2026-10-08 comment;
  the `KB` and `MB` units are now documented as deliberate at
  `package/agent-harness-shared/truncate/src/truncate.ts:171` to match Pi's formatter.
- Evidence:
  reader's observation from the audit and current source.
- Loss:
  work.
  Some formatting branches still differ;
  no run met a wrong result.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 651: shared subprocess, worker, PATH-lookup and shutdown helpers
- Holds:
  holds for the remaining items.
  `package/terminal-exec/cli/src/which.ts` now owns the shared `which` (`71fa32c7d4`),
  and the `mvm` signal handler logs its caught value;
  the two worker `flushOnExit` copies,
  the two git probes,
  the child-capture pair and the four MCP result builders remain.
- Evidence:
  reader's observation from the 2026-11-10 check and current source.
- Loss:
  work.
  The ssg `runCapture` has no timeout and the worker pair can drift.
- Overtaken:
  none of the three.
- Duplicate:
  660 item 3 repeats the child-process capture claim (cluster C352).

### 652: shared domain helpers for LFS oids, JSONL, worktrees and cache directories
- Holds:
  holds for the remaining items.
  The fuzz readback fix landed in `3e59e95f2d` and the two `git worktree list` parsers are gone with the Rust wrapper,
  but the Rust and TypeScript LFS validators,
  the JSONL parsers,
  the XDG cache copies,
  `repositoryEndpoint`,
  `actionable` and the spy-matcher skeleton remain.
- Evidence:
  reader's observation from the 2026-11-10 check and current source.
- Loss:
  work.
  The JSONL readers still fail differently and the LFS rule crosses a language boundary without one owner.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 653: share logger sink batching, conf watcher close and morph-compact IPC
- Holds:
  holds for the logger sinks and the morph-compact transport.
  The four logger sinks still repeat `write`,
  `handOffBatch` and `evictOldest`,
  and `morph-compact` now sits under `package-paused/pi-plugin/morph-compact` with its two transports still duplicated.
  The conf-watcher part was already satisfied,
  as the 2026-10-08 correction says.
- Evidence:
  reader's observation from the correction and current source.
- Loss:
  work.
  The sink copies can drift and the paused transport is lower priority;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 654: share Slint backend install, Wayland helpers and IDE internals
- Holds:
  holds.
  `package/music-player/desktop-app/src/main.rs` and
  `package/terminal/app/src/main.rs` still duplicate backend installation,
  `event_time` still exists in `dnd.rs` and `input.rs`,
  fractional-scale application is still in two files,
  and `rgba`,
  the executable probe,
  the shebang lookup and `RequestKind` labels remain duplicated in `package/ide/app`.
- Evidence:
  reader's observation from the duplicate report and current source.
- Loss:
  work.
  The backend copies can drift on the MCP escape hatch,
  app id or software renderer.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 637 leaves the Slint backend to this issue.

### 660: eight duplications where consolidate-or-dismiss is a judgement call
- Holds:
  holds for items 1 to 7.
  Item 8 was decided consolidate and is implemented:
  `gate.rs:360` now owns `for_each_candidate`,
  called by `regex/batch.rs:699` and `ruleset_matching.rs:192`.
  Numeric guards,
  inline assertions,
  child capture,
  terminal-title formatters,
  oxlint token accessors,
  comma-dangle checks and fork test scaffolding still exist.
- Evidence:
  reader's observation from the duplicate report and recorded decisions.
- Loss:
  work.
  Items 1 to 7 still wait for owner decisions;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  647 shares item 8 (now consolidated),
  and 651 repeats child-process capture in item 3.

### 661: file-manager-qt warns that GNU ld.bfd linking will likely fail
- Holds:
  holds.
  `package/file-manager/variant-qt/Cargo.lock` still carries `qt-build-utils` 0.9.1,
  and no package doc or troubleshooting record explains the benign warning.
- Evidence:
  real run.
  Every clippy run printed the warning and the test target linked and ran.
- Loss:
  time.
  Every build repeats an alarming warning on a working configuration;
  linking succeeds.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 662: music-player desktop-app `main.rs` has four code lines of headroom
- Holds:
  no longer holds.
  Present `package/music-player/desktop-app/src/main.rs` has 259 non-blank
  non-comment lines against the 300 line limit,
  leaving 41 lines of headroom,
  after later splits including `4a2cdbaf34` and `25836f1909`.
- Evidence:
  real run met the original lint failure;
  the present text ends the thin margin.
- Loss:
  nothing a user meets;
  the headroom is now ample.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 664: quick-lru fuzz records evictions it never checks and repeats one expiry filter
- Holds:
  holds.
  `coverage-driver.ts:312` still ends with `void evicted` and the three `recordEviction` copies remain;
  `quick-lru-iteration.ts` still writes the expiry filter at lines 129,
  174 and 209.
  The 2026-10-09 decision chose option 1 for both clusters,
  but no source change landed.
- Evidence:
  reader's observation and recorded plan from the review.
- Loss:
  work.
  Eviction observations are discarded and the policy is still copied;
  no user meets a wrong result.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 665: index of eight owner proposals for spreading duplication
- Holds:
  holds.
  All eight proposals 666 to 673 remain open,
  though 672 has narrowed to one site;
  `doc/planning/propagating-pattern-owners.md` remains the design record.
- Evidence:
  reader's observation and index from the duplication review.
- Loss:
  work.
  The owner decisions and follow-up consolidations wait;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none;
  it indexes 666 to 673.

### 666: derive error names in one base class instead of hand-written assignments
- Holds:
  holds.
  No `NamedError` or `new.target.name` base class exists,
  and `this.name = '...'` still appears 481 times across the package tree.
- Evidence:
  reader's observation and measurement from the 2026-10-09 audit.
- Loss:
  work.
  The redundant assignments and future mismatch risk remain;
  names currently match.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 667 covers Rust error macros,
  not this TypeScript base class.

### 667: one Rust macro for message-forwarding Display impls and constructors
- Holds:
  holds.
  `write_str(self.message.as_str())` still appears in 11 Rust files across
  `package/git-policy/cli` and `package/linter/monochromatic-lint`,
  and no `error-support` macro crate exists.
- Evidence:
  reader's observation from the audit and current source.
- Loss:
  work.
  The copies remain and a future change must touch every file.
- Overtaken:
  partly by the Git wrapper crate split,
  which moved three of the 11 example files to new folders;
  the issue still holds.
- Duplicate:
  none.

### 668: one helper deciding `io::ErrorKind`, 11 of 15 sites in wg-quicker-exempt
- Holds:
  holds in substance.
  The tree now has six inline `io::Error::new(io::ErrorKind::` sites,
  three of them in `package/wg/cli-quicker-exempt` at `bpf_syscalls.rs:116`,
  `pin_root.rs:24` and `watch_support.rs:40`,
  and no shared helper exists.
- Evidence:
  reader's observation from the audit and current source.
- Loss:
  work.
  The mapping is still chosen inline at each site;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 669: a shadow-element factory for the 22 `attachShadow` constructors
- Holds:
  holds.
  22 `attachShadow(` sites remain across `package/done/app` and `package/done/variant-postcss`,
  no factory exists,
  and the issue still waits on #69 because `done/variant-postcss` exists.
- Evidence:
  reader's observation from the audit and current tree.
- Loss:
  work.
  The constructors remain duplicated and the issue waits on #69;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 670: one `nullRecord()` helper for the null-prototype sites
- Holds:
  holds.
  24 `Object.create(null` sites remain and no `nullRecord` helper or lint rule exists.
- Evidence:
  reader's observation from the audit and current tree.
- Loss:
  work.
  The prototype-pollution reason is still unstated at each site;
  nothing a user meets today.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 671: a `compareBy` combinator for hand-written comparator sites
- Holds:
  holds.
  83 `.localeCompare(` sites remain and no shared `compareBy` combinator exists.
- Evidence:
  reader's observation from the audit and current tree.
- Loss:
  work.
  Ordering rules stay per call site and a migration can change ordering.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 672: one module-id query stripper, or a recorded decision against it
- Holds:
  no longer holds as a two-site pair.
  `package/git-policy/cli/src/trust/typescript-source-capture.ts`
  was deleted with the TypeScript Git wrapper in `642b6d72cb`;
  only `stripAttrQuery` remains at `package/rolldown-plugin/import-attributes/src/patterns.ts:89`,
  so no shared helper or recorded choice is needed for the pair.
- Evidence:
  reader's observation from the audit and history.
- Loss:
  nothing a user meets;
  the duplication ended.
- Overtaken:
  none of the three.
  The TypeScript wrapper deletion predates the crate split.
- Duplicate:
  none.

### 673: one dispatch macro for the eight identical batch wrappers
- Holds:
  holds.
  `package/forbidden-strings/core/src/regex/batch.rs` still writes `batch_inter_w`,
  `batch_tight_w`,
  `batch_sheng`,
  `batch_sheng2` and their siblings by hand,
  with no macro.
- Evidence:
  reader's observation from the audit and current source.
- Loss:
  work.
  Each wrapper repeats the same three steps;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 675: add a Certificate Transparency watch for aquati.cat
- Holds:
  holds.
  No Certificate Transparency watch or workflow exists,
  and `doc/handover/acm-caa-renewal-blocked.md` still tracks the watch as this issue.
- Evidence:
  plan with a measured CAA inventory;
  no watch has been built.
- Loss:
  work.
  Four design decisions wait and an unexpected certificate stays invisible until something breaks;
  nothing a user meets today.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 676: evaluate Workers Cache for public object delivery
- Holds:
  holds.
  `package/config/lfs-r2-worker/wrangler.toml` still has no `cache` configuration,
  and the issue itself says no deployment,
  account change or performance experiment was run.
- Evidence:
  plan from documentation and source inspection.
- Loss:
  time.
  The evaluation waits for maintainer capacity and account access;
  nothing a user meets today.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 677: prevent expanding verification queues and invented authorization barriers
- Holds:
  holds.
  `AGENTS.md:178` still carries the unchanged `PXQ` queue rule,
  and the proposed replacement remains unadopted at the user's request.
- Evidence:
  real run.
  The issue quotes the observed agent session,
  status report and user corrections.
- Loss:
  time.
  Users still receive status reports on an expanding queue instead of the finished deliverable.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 678: look at two Turso bugs and file them upstream
- Holds:
  holds.
  The reports remain unfiled in the repository record,
  and the issue is still open.
- Evidence:
  real run.
  The compile failure and wrong `ORDER BY LIMIT` rows were observed in the Search evaluation;
  the plain `LIMIT` form matched correct top rows in 8 of 15,
  4 of 15 and 0 of 15 queries at the three sizes.
- Loss:
  work.
  The upstream reports and the remaining minimal SQL reduction wait.
- Overtaken:
  none of the three.
- Duplicate:
  none.

### 679: the no-regex gate cannot see 202 unnecessary sites and one site is red
- Holds:
  holds for the gate gap.
  `package/config/oxlint/src/config-base.ts:76` to `:77` still ignores `**/*.js` and `**/*.cjs`,
  and `package/ide/app`,
  `package/music-player/design`,
  `package/linter/monochromatic-lint`,
  `package/forbidden-strings/cli` and `package/music-player/truepeak-core.bench` still have no `lint:oxlint` task.
  The one red site ended:
  `package/git-policy/cli/bin/build-git-test-image.ts` no longer carries that regex and the
  package has a `lint:oxlint` task.
- Evidence:
  real run.
  The task-list and lint measurements show the gaps and the former red site.
- Loss:
  work.
  New unnecessary regex sites can still land unseen;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 680: index of the 278 unnecessary-regex site issues
- Holds:
  holds.
  `doc/audit/regex-necessity.md` still records 298 unnecessary sites and this issue is still the index;
  most site issues remain open,
  and four sites from this part (698,
  699,
  700,
  707) were retired with their package.
- Evidence:
  reader's observation from the committed audit harness and measurements.
- Loss:
  work.
  The remaining site cleanups and coverage decisions wait;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none;
  it indexes 681,
  698 to 711,
  727,
  731 and 733 to 745.

### 681: drop the unnecessary regex in `inspect-annotation-guards`
- Holds:
  holds.
  The file moved to `package/ide/app/bin/inspect-annotation-guards.ts`,
  where `/1 (?:test|passed)/` still appears at line 857.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 698: unnecessary regex in `run-constrained-config.ts`
- Holds:
  no longer holds.
  `package/test-fixture/file-enforcer-perf` was retired in `60ff5e26d5`.
- Evidence:
  reader's observation from the audit;
  the file is gone.
- Loss:
  nothing a user meets;
  the work ended.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 699: unnecessary regex in `bench-in-container.ts` line 32
- Holds:
  no longer holds.
  `package/test-fixture/file-enforcer-perf` was retired in `60ff5e26d5`.
- Evidence:
  reader's observation from the audit;
  the file is gone.
- Loss:
  nothing a user meets;
  the work ended.
- Overtaken:
  none of the three.
- Duplicate:
  707 names the same `SYSBENCH_EVENTS_PATTERN` regex in the sibling `validate-benchmarks.ts`,
  also gone;
  680 is the audit index.

### 700: unnecessary regex in `bench-in-container.ts` line 35
- Holds:
  no longer holds.
  `package/test-fixture/file-enforcer-perf` was retired in `60ff5e26d5`.
- Evidence:
  reader's observation from the audit;
  the file is gone.
- Loss:
  nothing a user meets;
  the work ended.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 701: unnecessary regex in `subset-fonts.ts` line 123
- Holds:
  holds.
  The same `ICON_CALL_REGEX` now sits at line 126 of `package/ssg/aquati.cat/src/build/subset-fonts.ts`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 702: unnecessary regex in `subset-fonts.ts` line 128
- Holds:
  holds.
  The same `BLOCK_COMMENT_REGEX` now sits at line 131 of `package/ssg/aquati.cat/src/build/subset-fonts.ts`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 703: unnecessary regex in `subset-fonts.ts` line 133
- Holds:
  holds.
  The same `LINE_COMMENT_REGEX` now sits at line 136 of `package/ssg/aquati.cat/src/build/subset-fonts.ts`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 704: unnecessary regex in `postprocess.ts` line 78
- Holds:
  holds.
  `STALE_HASH_PATTERN` is still at `package/ssg/aquati.cat/src/build/postprocess.ts:78`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 705: unnecessary regex in `postprocess.ts` line 84
- Holds:
  holds.
  `STALE_HASH_ZST_PATTERN` is still at `package/ssg/aquati.cat/src/build/postprocess.ts:84`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 706: unnecessary regex in `git-dates.ts` line 203
- Holds:
  holds.
  The same `github.com` slug regex now sits at `package/ssg/aquati.cat/src/lib/git-dates.ts:340`.
- Evidence:
  reader's observation from the audit;
  issue 680 also measured the pattern returning no match for dotted repository names.
- Loss:
  work.
  The regex and the measured dotted-name slug failure remain.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 707: unnecessary regex in `validate-benchmarks.ts` line 19
- Holds:
  no longer holds.
  `package/test-fixture/file-enforcer-perf` was retired in `60ff5e26d5`.
- Evidence:
  reader's observation from the audit;
  the file is gone.
- Loss:
  nothing a user meets;
  the work ended.
- Overtaken:
  none of the three.
- Duplicate:
  699 names the same `SYSBENCH_EVENTS_PATTERN` regex in `bench-in-container.ts`,
  also gone;
  680 is the audit index.

### 708: unnecessary regex in the TypeScript LSP exit probe
- Holds:
  holds.
  `/Content-Length: (\d+)/` is still at `doc/troubleshooting/typescript-7-lsp-exit-context-canceled-probe.mjs:179`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 709: unnecessary regex in `parse-svg.ts` line 150
- Holds:
  holds.
  The same element regex now sits at `package/typeface/aquaticat/src/parse-svg.ts:135`.
- Evidence:
  reader's observation from the audit;
  issue 680 measured a quadratic adversarial case,
  not an observed Figma truncation.
- Loss:
  work.
  The regex remains;
  nothing a user meets in an observed input.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 710: unnecessary regex in `parse-svg.ts` line 183
- Holds:
  holds.
  The same translate regex now sits at `package/typeface/aquaticat/src/parse-svg.ts:166`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 711: unnecessary regex in `parse-svg.ts` line 315
- Holds:
  holds.
  The same path token regex now sits at `package/typeface/aquaticat/src/parse-svg.ts:298`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 727: unnecessary regex in `tags-sweep.mjs` line 33
- Holds:
  holds.
  `value.trim().split(/\s+/)` is still at `package/music-player/truepeak-core.bench/analysis/tags-sweep.mjs:57`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 731: unnecessary regex in `template-editor-scenes-test.mjs` line 70
- Holds:
  holds.
  The same role-prefix regex now sits at `package/music-player/design/template-editor-scenes-test.mjs:335`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 733: unnecessary regex in `settings-pane.mjs` line 68
- Holds:
  holds.
  The same screenshot-path regex now sits at `package/music-player/design/settings-pane.mjs:154`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 734: unnecessary regex in `settings-pane.mjs` line 438
- Holds:
  holds.
  `/<form\b/gi` is still at `package/music-player/design/settings-pane.mjs:1250`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 735: unnecessary regex in `settings-pane.mjs` line 439, `<script`
- Holds:
  holds.
  `/<script\b/gi` is still at `package/music-player/design/settings-pane.mjs:1253`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none;
  issue 736 names the other regex on the same line.
  Issue 680 is the audit index.

### 736: unnecessary regex in `settings-pane.mjs` line 439, `src`
- Holds:
  holds.
  `/<script\b[^>]*\bsrc\b/i` is still at `package/music-player/design/settings-pane.mjs:1253`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none;
  issue 735 names the other regex on the same line.
  Issue 680 is the audit index.

### 737: unnecessary regex in `settings-pane.mjs` line 441
- Holds:
  holds.
  `/__SETTINGS_PANE_[A-Z_]+__/` is still at `package/music-player/design/settings-pane.mjs:1261`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 738: unnecessary regex in `settings-pane.mjs` line 443
- Holds:
  holds.
  The external-reference regex is still at `package/music-player/design/settings-pane.mjs:1267`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 739: unnecessary regex in `settings-pane.mjs` line 444
- Holds:
  holds.
  `/<input\b/i` is still at `package/music-player/design/settings-pane.mjs:1272`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 740: unnecessary regex in `settings-pane.mjs` line 445
- Holds:
  holds.
  The required-control regex is still at `package/music-player/design/settings-pane.mjs:1275`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 741: unnecessary regex in `settings-pane.mjs` line 447, `<textarea`
- Holds:
  holds.
  `/<textarea\b/gi` is still at `package/music-player/design/settings-pane.mjs:1281`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none;
  issue 742 names the other regex on the same line.
  Issue 680 is the audit index.

### 742: unnecessary regex in `settings-pane.mjs` line 447, `<select`
- Holds:
  holds.
  `/<select\b/gi` is still at `package/music-player/design/settings-pane.mjs:1281`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none;
  issue 741 names the other regex on the same line.
  Issue 680 is the audit index.

### 743: unnecessary regex in `settings-pane-test.mjs` line 271
- Holds:
  holds.
  `/<script\b/gi` is still at `package/music-player/design/settings-pane-test.mjs:1286`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 744: unnecessary regex in `settings-pane-test.mjs` line 280
- Holds:
  holds.
  The `need({ rule:` regex now sits at `package/music-player/design/settings-pane-test.mjs:1301`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.

### 745: unnecessary regex in `search-page-question.mjs` line 81
- Holds:
  holds.
  The node-tag regex now sits at `package/music-player/design/search-page-question.mjs:233`.
- Evidence:
  reader's observation from the audit;
  no real run meets a failure.
- Loss:
  work.
  The regex remains;
  nothing a user meets.
- Overtaken:
  none of the three.
- Duplicate:
  none.
  Issue 680 is the audit index.
