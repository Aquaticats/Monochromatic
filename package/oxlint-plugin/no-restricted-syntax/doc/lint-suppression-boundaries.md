# Suppression boundaries for no-restricted-syntax rules

This page is the `LN3` record for suppressions of the repository's `no-restricted-syntax/*` rules.
Each suppressed site keeps its own scoped `oxlint-disable` comment with the concrete reason and linted value.
This page records the shared half:
the rule source,
the active configuration,
why configuration or an allow-list cannot express the exception,
and the clusters of linted values that remain suppressed.

Rules exported by `package/oxlint-plugin/no-restricted-syntax/src/index.ts` and configured by
`package/config/oxlint/src/rule/restriction.ts` are covered for active packages under `package/`.
Suppressions under `package-paused/` and `package-deprecated/` are inherited with those paused trees
and are not changed here.
The packages there that carry such directives are `package-paused/desktop-daemon/editord`,
`package-paused/dev-script/inference-canary`,
`package-paused/dev-script/inference-canary-viewer`,
`package-paused/module/es`,
`package-paused/pi-plugin/morph-compact`,
`package-paused/translation-repair/consistency`,
`package-paused/translation-repair/house-rule`,
`package-paused/translation-repair/markup`,
`package-paused/translation-repair/page-check`,
`package-paused/translation-repair/run`,
`package-paused/translation-repair/source-scan`,
`package-paused/translation-repair/translate-stage`,
`package-paused/translation-repair/typography`,
`package-paused/webapp-content/messages-demo`,
`package-paused/webapp-edu/paper2vn`,
`package-paused/webapp-forge/seed`,
`package-paused/webapp-forge/server`,
and `package-deprecated/mcp/nvim`.

## Why configuration cannot express these exceptions

`package/config/oxlint/src/rule/restriction.ts` enables each rule below at `error` or `warn` severity
for the whole repository.
Except for `no-class`,
the rule modules declare no `schema` and no `defaultOptions`,
so the rules expose no per-value allow-list or option that could permit one justified value.
`no-class` accepts a `suffixes` list,
which can only widen one naming convention for every class in the repository,
not exempt one declaration.
`package/config/oxlint/src/overrides.ts` selects files by path glob,
so it can disable a rule for a whole file or tree but cannot exempt one linted value inside a file.
Disabling a rule globally would also loosen it for every remaining site,
which `LN7` forbids without prior approval.
`oxlint` reports unused disable directives through `reportUnusedDisableDirectives`,
so a suppression that stops matching its rule fails the package lint instead of lingering silently.

Every active directive named here still targets a rule exported by the plugin and enabled in the shared configuration.
Directive-shaped strings inside `package/test-fixture/oxlint-no-restricted-syntax/src/invalid/no-disable-*.ts`
and inside `package/oxlint-plugin/no-restricted-syntax/src/oxlint-no-restricted-syntax.unit.test.ts`,
`package/oxlint-plugin/no-restricted-syntax/src/rule/no-function-root-let.ts`,
`package/oxlint-plugin/no-restricted-syntax/src/rule/no-regex.ts`,
`package/oxlint-plugin/no-restricted-syntax/src/rule/no-module-root-let.ts`,
and `package/oxlint-plugin/no-restricted-syntax/src/rule/prefer-describe-function-ref-name.ts` are test fixtures,
rule diagnostics,
or documentation text,
not suppressions of live code.

## no-regex

- Rule source:
  `package/oxlint-plugin/no-restricted-syntax/src/rule/no-regex.ts`.
  `package/config/oxlint/src/rule/restriction.ts` enables it at `error`.
- Linted values:
  regex literals,
  `RegExp(...)` and `new RegExp(...)` calls,
  and inline regex arguments to `match`,
  `matchAll`,
  `replace`,
  `replaceAll`,
  `search`,
  and `split`.
  The suppressed clusters are:
  - Build-time package and import-specifier matching with anchored literal patterns in
    `package/config/rolldown/src/package-externals.ts`,
    `package-deprecated/file-manager/variant-electron/rolldown.main.config.ts`,
    `package-deprecated/file-manager/variant-electron/rolldown.preload.config.ts`,
    `package-deprecated/file-manager/variant-electron/rolldown.tools.config.ts`,
    `package/kwin/key-helper/rolldown.node.config.ts`,
    `package/plasma/systemtray-two-rows/rolldown.node.config.ts`,
    and `package/wc/app/rolldown.node.config.ts`.
  - One-pass scanners of bounded source text or command output in
    `package/hardware-error/watch/src/classify-patterns.ts`,
    `package/music-player/readme-gallery/src/android/driver.ts`,
    `package/pi-plugin/agent-settled-notification/src/bundle-imports.ts`,
    `package/pi-shared/subagent-driver/src/secret-value-masking.ts`,
    `package/typeface/aquaticat/src/svg-strip-reader.ts`,
    and `package/wg/cli-quicker/src/tunnel-suppression-warning.ts`.
  - Patterns a string API cannot express,
    including user-supplied patterns,
    upstream parity patterns,
    and rules whose own pattern is the input:
    `package/dependency-catalog/cli-cube/src/script/filter.ts`,
    `package/upstream-fork/pify/src/pify-options.ts`,
    `package-paused/watch-restart/cli/src/cli-helpers.ts`,
    `package/wg/cli-quicker/src/opensnitch-rule-operator-compile.ts`,
    `package/pi-shared/subagent-driver/src/shell-assignments-of-a-start-up-file.ts`,
    and `package/advisor/evidence-size/src/size-refusal-numbers.ts`.
  - Fixed template file name tails and digest suffixes in
    `package/mvm/cli/src/dev-tools-recipe.unit.test.ts`,
    `package/mvm/cli/src/dev-tools-template-create.unit.test.ts`,
    and `package/mvm/cli/src/dev-tools-ubuntu-template.unit.test.ts`:
    anchored patterns over one short path with bounded digits and no nested quantifier.
  - Values that are test fixtures or regex-typed inputs:
    `package/or-throw/core/src/regexp-or-throw.unit.test.ts`,
    `package/test-harness/core-expect/src/expect-matchers-core.ts`,
    `package/upstream-fork/deepmerge-ts.fuzz/src/declared-type-sample.ts`,
    and `package/upstream-fork/pify/src/key-filter.unit.test.ts`.
- Why configuration cannot express it:
  `no-regex` declares no options and reports every regex site by design.
  A file or repository override cannot distinguish a justified fixed grammar from an unreviewed pattern,
  and the rule's diagnostic asks each site to state why regex,
  the input bounds,
  and backtracking safety.
  The classification of unnecessary regex sites is recorded in the
  [regex necessity audit](../../../../doc/audit/regex-necessity.md).

## no-nullish-union

- Rule source:
  `package/oxlint-plugin/no-restricted-syntax/src/rule/no-nullish-union.ts`.
  `package/config/oxlint/src/rule/restriction.ts` enables it at `error`.
- Linted values:
  `T | null` and `T | undefined` unions.
  The suppressed clusters mirror external values or APIs whose contract distinguishes explicit `null` or `undefined`
  from an omitted property:
  pi and Pi AI shapes in `package/advisor/core/src/ports.ts`,
  `package/agent-harness-shared/model-selection/src/types.ts`,
  `package/agent-harness-shared/truncate/src/truncate.ts`,
  `package/pi-plugin/thinking-default/src/model-policy.ts`,
  `package/advisor/pi-plugin/src/tool.ts`,
  `package/pi-plugin/ask-user-question/src/tool.ts`,
  and `package/pi-plugin/bash-poke/src/register.ts`;
  dsh and qwen listing shapes in `package/agent-harness-shared/neuralwatt-listing/lint-boundaries.md`,
  `package/agent-harness-shared/qwen-token-plan-individual-listing/lint-boundaries.md`,
  and `package/dsh-plugin/qwen-token-plan-individual/lint-boundaries.md`;
  Cloudflare Worker bindings,
  D1 rows,
  and request headers in `package/config/lfs-r2-worker/src/authorize.ts`,
  `package/config/lfs-r2-worker/src/clients.ts`,
  `package/config/lfs-r2-worker/src/client-tokens.ts`,
  `package/config/lfs-r2-worker/src/memory-object-store.ts`,
  and `package/config/lfs-r2-worker/src/store.ts`;
  DOM,
  Pagefind,
  and SQL boundaries in `package/dom/core/src/prompt.ts`,
  `package/ssg/aquati.cat/src/client/search.ts`,
  `package/ssg/aquati.cat/src/client/search-execution.ts`,
  `package/done/app/src/lib/db/tasks-helpers.ts`,
  and `package-paused/done/variant-postcss/src/lib/db/task-sql.ts`;
  and external APIs in `package/dependency-catalog/cli-cube/src/script/controller.ts`,
  `package/dependency-catalog/cli-tighten/src/version-pnp.ts`,
  and `package/figma/to-penpot/src/types.ts`.
- Why configuration cannot express it:
  the rule declares no options.
  Its own message already lists the supported alternatives:
  optional properties,
  presence guards,
  `nonNullishOrThrow`,
  domain-specific unique-symbol sentinels,
  and a scoped disable for external mirrors.
  A file override would hide real nullish escapes in the same file.

## no-optional-escape

- Rule source:
  `package/oxlint-plugin/no-restricted-syntax/src/rule/no-optional-escape.ts`.
  `package/config/oxlint/src/rule/restriction.ts` enables it at `error`.
- Linted values:
  fake-optional type encodings other than nullish unions:
  `Partial<T>`,
  added-optionality mapped types,
  tuple-as-Maybe forms,
  `| void`,
  `| never`,
  `| unknown`,
  `| any`,
  and `| {}`,
  and falsy literal union members.
  Suppressed sites are external-boundary mirrors and genuine domains in
  `package/hyperscript/core/src/css/properties.ts`,
  `package/hyperscript/core/src/dom/index.ts`,
  `package/claude-code-plugin/hook-type/src/tool-inputs-union.ts`,
  `package/upstream-fork/conf/src/types.ts`,
  `package/upstream-fork/p-map/src/p-map-keyed.ts`,
  `package/upstream-fork/p-memoize/src/cache-storage.ts`,
  `package/upstream-fork/p-memoize/src/p-memoize.ts`,
  `package/upstream-fork/pify/src/type-helpers.ts`,
  `package/upstream-fork/make-asynchronous.fuzz/src/workload-arbitrary.ts`,
  `package/upstream-fork/pify.fuzz/src/pify-arbitrary.ts`,
  `package/or-throw/core/src/falsy.ts`,
  and `package/agent-harness-shared/neuralwatt-listing/src/listing.ts`.
- Why configuration cannot express it:
  the rule declares no options,
  and the same file can mix a valid external mirror with an ordinary fake-optional escape.
  The lifted constraints,
  such as `0` as a genuine arity value rather than an absence sentinel,
  are stated at the site.

## no-sync

- Rule source:
  `package/oxlint-plugin/no-restricted-syntax/src/rule/no-sync.ts`.
  `package/config/oxlint/src/rule/restriction.ts` enables it at `error`.
- Linted values:
  Node synchronous APIs whose work must finish before an enclosing contract returns,
  or before a synchronous host hook yields.
  Suppressed clusters are:
  Oxlint JS plugin visitors and semantic bridges that have no asynchronous hook,
  in `package/oxlint-plugin/no-restricted-syntax/src/rule/prefer-describe-function-ref-name.ts`,
  `package/oxlint-plugin/prefer-readonly-parameter-type/src/prefer-readonly-parameter-types/`
  modules `effect-project-fingerprint.ts`,
  `package-source-map-resolution.ts`,
  `readonly-type-origin-location.ts`,
  `semantic-bridge-cache.ts`,
  `type-fest-reachability.ts`,
  and `typescript-sync-adapter.ts`,
  `package/oxlint-plugin/test-import/src/build-task.ts`,
  and `package/oxlint-plugin/test-import/src/owning-package.ts`;
  synchronous contracts in `package/upstream-fork/conf/src/encryption.ts`,
  `package/upstream-fork/conf/src/file-io.ts`,
  `package/upstream-fork/conf/src/test-support.ts`,
  `package/upstream-fork/conf.fuzz/src/coverage-driver-items.ts`,
  `package/upstream-fork/conf.fuzz/src/coverage-driver-scenarios.ts`,
  `package/upstream-fork/conf.fuzz/src/store-adapter-runner.ts`,
  and `package/container-limit/core/src/disk-weight-files.ts`;
  process-exit or descriptor ordering in
  `package/pi-shared/subagent-driver/src/reading-the-secret-values-handed-to-pi.ts`,
  `package/pi-shared/subagent-driver/src/stand-in-pi-masking-fixture.ts`,
  `package/pi-shared/subagent-driver/src/system-manager-guard-of-a-run.ts`,
  and `package/test-harness/core/src/scratch-root.ts`,
  `package/test-harness/core/src/execution-node.ts`;
  and the synchronous compression loop benchmarked in `package/ssg/aquati.cat/src/build/compress-lib.ts`.
- Why configuration cannot express it:
  the rule declares no options.
  Synchronous work in an async path is a defect,
  while the same call inside one of these synchronous contracts is required;
  a file or repository override cannot separate call-site purposes.

## no-function-root-let

- Rule source:
  `package/oxlint-plugin/no-restricted-syntax/src/rule/no-function-root-let.ts`.
  `package/config/oxlint/src/rule/restriction.ts` enables it at `error`.
- Linted values:
  function-root `let` bindings that carry mutable state across loop iterations,
  or across callbacks in one runtime object.
  Suppressed sites are parser cursors and accumulators in `package/mcp/stdio/src/line-reader.ts`,
  `package/pi-shared/model-review/src/json.ts`,
  `package/pi-shared/model-review/src/stream-collection.ts`,
  `package/ssg/aquati.cat/src/lib/frontmatter.ts`,
  and `package/typeface/aquaticat/src/build-font-paths.ts`;
  multi-branch fix or output state machines in `package/monorepo-task/core-exec/src/oxlint-augment.ts`,
  `package/monorepo-task/core-exec/src/oxlint-fix-loop.ts`,
  and `package/monorepo-task/core-exec/src/tsrs-output-filter.ts`;
  runtime latches shared by Pi callbacks in
  `package/pi-plugin/agent-settled-notification/src/settled-notification-registration.ts`,
  `package/pi-plugin/goal/src/background-process-monitor.ts`,
  `package/pi-plugin/goal/src/completion-registration.ts`,
  and `package/pi-plugin/goal/src/lifecycle.ts`;
  and a keystroke debounce timer in `package-paused/done/variant-postcss/src/client/component/search-bar.ts`.
- Why configuration cannot express it:
  the rule declares no options and uses an AST helper shape to exempt ordinary helpers.
  These sites are not a helper ending in one returned binding,
  and a file override would allow unrelated root `let` declarations.

## no-class

- Rule source:
  `package/oxlint-plugin/no-restricted-syntax/src/rule/no-class.ts`.
  `package/config/oxlint/src/rule/restriction.ts` enables it at `warn`.
  The rule accepts a `suffixes` option whose defaults are `Error` and `Element`.
- Linted values:
  classes whose identifiers do not end in an allowed suffix:
  a Sinon prototype-stub isolation fixture in `package/test-harness/core/src/sinon.unit.test.ts`,
  ambient opentype.js declarations in `package/typeface/aquaticat/src/env.d.ts`,
  per-instance process,
  watcher,
  and cache objects in `package-paused/watch-restart/cli/src/child.ts`,
  `package-paused/watch-restart/cli/src/watcher.ts`,
  `package-paused/watch-restart/cli/src/hash-cache.ts`,
  `package-paused/watch-restart/cli/src/child.unit.test.ts`,
  and `package-paused/watch-restart/cli/src/start.unit.test.ts`,
  and the exported `ZipWriter` constructor contract used by another package in `package/zip-writer/core/src/index.ts`.
- Why configuration cannot express it:
  adding a suffix such as `Child` or `Writer` to the shared option
  would permit every class ending in that word everywhere.
  The exception is per declaration and depends on prototype identity,
  ambient library shapes,
  or an existing public constructor contract.

## prefer-describe-function-ref-name

- Rule source:
  `package/oxlint-plugin/no-restricted-syntax/src/rule/prefer-describe-function-ref-name.ts`.
  `package/config/oxlint/src/rule/restriction.ts` enables it at `warn`,
  with an override scoped to unit tests.
- Linted values:
  suite names matching the local function binding exactly in the harness's own self-tests,
  where using the function's `.name` would be circular:
  `package/test-harness/core/src/describe.unit.test.ts`,
  `package/test-harness/core/src/it.unit.test.ts`,
  and `package/test-harness/core-expect/src/expect.unit.test.ts`.
- Why configuration cannot express it:
  the rule declares no options and cannot distinguish a negative test of `describe` or `it` itself
  from an ordinary test that should use `fn.name`.

## no-system-tmpdir

- Rule source:
  `package/oxlint-plugin/no-restricted-syntax/src/rule/no-system-tmpdir.ts`.
  `package/config/oxlint/src/rule/restriction.ts` enables it at `error`.
- Linted values:
  the system temporary folder's name read as another program's own output-folder contract
  rather than as scratch this repository writes:
  `package/pi-shared/subagent-driver/src/pi-output-file-of-a-tool-result.ts` and
  `package/pi-shared/subagent-driver/src/what-a-stand-in-pi-answers-about-its-temporary-folder.ts`.
- Why configuration cannot express it:
  the rule declares no options.
  The path is part of Pi's contract and the package writes none of its own scratch there.

## prefer-caught-value-text

- Rule source:
  `package/oxlint-plugin/no-restricted-syntax/src/rule/prefer-caught-value-text.ts`.
  `package/config/oxlint/src/rule/restriction.ts` enables it at `error`.
- Linted values:
  one local caught-value formatter in
  `package/agent-harness-shared/neuralwatt-listing/src/listing-recording-failure.ts`.
  That package declares zero runtime dependencies,
  so it cannot import the shared formatter the rule otherwise requires.
- Why configuration cannot express it:
  the rule declares no options,
  and a package-wide override would also hide duplicate formatters elsewhere in the package.

## no-low-information-symbol-description

- Rule source:
  `package/oxlint-plugin/no-restricted-syntax/src/rule/no-low-information-symbol-description/index.ts`.
  `package/config/oxlint/src/rule/restriction.ts` enables it at `warn`.
- Linted values:
  one `Symbol.for` key mirrored from deck.gl for resolved async props in
  `package/dependency-catalog/cli-cube/src/deck-layers.unit.test.ts`.
  The description is the external library's key,
  not this repository's debug label.
- Why configuration cannot express it:
  the rule declares no options and classifies descriptions by structure;
  a file override would hide every Symbol description in that test file.
