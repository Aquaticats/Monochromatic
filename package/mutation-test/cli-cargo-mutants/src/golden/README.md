# Golden scenario map

Each golden file pins one behavior of this package through the made-up adapters in `fixtures/` (see its `README.md`).
The adapters hold only made-up scopes,
images,
options and task text;
they are not copies of product packages.

## Kept scenarios and the behavior each shows

### Campaign adapter

- `campaign-default`:
  an unscoped one-pass campaign through `runCampaign` at default limits and timeouts,
  with the adapter's empty baseline-proof answer,
  command,
  Containerfile,
  Podman calls,
  evidence and manifest.
- `campaign-options`:
  valid `--file` scopes,
  test and build timeouts,
  `--examine`,
  container limits and the found
  feature tail in the campaign command,
  Containerfile,
  calls and manifest.
- `campaign-project-config`:
  `campaignCommand` leaves out `--no-config` when the adapter asks for the project config.
- `campaign-baseline-skip`:
  `baselineSkipArguments` turns a valid environment test path into the trailing skip pairs.
- `campaign-baseline-proof`:
  `runCampaign` skips the baseline and records the proof when the adapter's proof answer names
  one.
- `campaign-reject-baseline-skip`:
  `baselineSkipArguments` refuses an invalid environment test path.
- `campaign-fail-inspect-image`,
  `campaign-fail-short-image-id`,
  `campaign-fail-build`,
  `campaign-fail-short-campaign-id`,
  `campaign-fail-short-container-id`,
  `campaign-fail-wrong-command`,
  `campaign-fail-start`,
  `campaign-fail-orphan-removal`:
  each `runCampaign` failure path and its message,
  cleanup and kept evidence.
- `campaign-two-pass`:
  `runCampaign` and `runTwoPasses` run a filtered pass 1,
  score pass 2 with the whole suite only on
  survivors,
  seed and compose the report,
  and record both passes in the manifest.
- `campaign-two-pass-without-proof`:
  `runCampaign` refuses a two-pass campaign when the adapter answers no proof.
- `campaign-one-pass`:
  `parseTimeoutAndExamine` accepts `--passes 1` and runs one pass without proof.
- `campaign-reject-timeout`,
  `campaign-reject-examine`,
  `campaign-reject-file-outside`,
  `campaign-reject-file-space`,
  `campaign-reject-file-missing`,
  `campaign-reject-unknown-option`,
  `campaign-reject-memory`,
  `campaign-reject-cpus`,
  `campaign-reject-pids`,
  `campaign-reject-passes-value`:
  the parser refusal messages of
  `parseTimeoutAndExamine`,
  `examinePatternOf`,
  `parseFileScopes`,
  `parseContainerLimitOptions` and `passesOf`.

### Scope adapter

- `scope-campaign`:
  an adapter-supplied made-up scope with its own select options,
  test filter and timeout becomes the
  campaign command,
  calls and manifest.
- `scope-shard`,
  `scope-reject-shard`:
  `takeShard` puts a valid `--shard k/n` into the command and refuses `k >= n`.
- `scope-mutant-regex`,
  `scope-reject-mutant-regex`:
  `takeMutantRegex` puts a valid `--re` into the command and refuses
  an empty one.
- `scope-list`:
  `listMutants` runs `cargo mutants --list` with the repository-wide exclusions and a made-up scope's
  selection.
- `scope-coverage`:
  `checkScopeCoverage` lists the unscoped and each made-up scope,
  writes its evidence files,
  prints the summary and fails with the outside and unknown names.

### Image build adapter

- `image-build`:
  `parseContainerLimitOptions` with no process cap and `buildLimitArguments` turn made-up memory and CPU
  limits into the Podman build call.
- `image-reject-pids`:
  that parser refuses `--pids-limit` when the built container has no process cap.

### Task scenarios

- `task-inline-list`:
  a Pants `adhoc_tool` target that runs inline TypeScript runs and passes `exclusionArguments` to the
  made-up `cargo mutants --list` call.
- `task-after-report`:
  a plain Pants `adhoc_tool` target runs the made-up campaign adapter and `runCampaign` calls its `afterReport`
  hook with the evidence directory.

## Old scenarios that went and why

The old suite asked the same package behavior once per product or once per input variant.
These groups went:

- Default,
  scoped/timeout,
  examine,
  build-timeout and container-limits duplicates across git-policy,
  linter and forbidden-strings went into `campaign-default` and `campaign-options`.
- `git-policy-baseline-proof-gate-not-passed`,
  `git-policy-baseline-proof-lower-pids-limit` and
  `git-policy-baseline-proof-other-image` tested the native gate-proof reader in the product package,
  not this one;
  the package's proof and no-proof answers are kept in `campaign-baseline-proof` and `campaign-default`.
- `git-policy-reject-passes-gate-limits-lower`,
  `git-policy-reject-passes-glob`,
  `git-policy-reject-passes-without-file`
  and `git-policy-reject-passes-unknown-module` tested native adapter checks around pass 1;
  the package's two-pass
  behavior is kept in `campaign-two-pass` and `campaign-two-pass-without-proof`.
- `git-policy-reject-passes-without-gate-proof` is `campaign-two-pass-without-proof`;
  the old
  `git-policy-reject-build-timeout-large` and `-zero` tested the same timeout parser as `campaign-reject-timeout`;
  the old memory,
  CPU and process zero/unit/fraction variants folded into the three kept limit refusals.
- `git-policy-reject-file-missing-glob`,
  `-outside-src` and `-space` are `campaign-reject-file-missing`,
  `-outside` and `-space`;
  `git-policy-reject-examine-semicolon`,
  `-unknown-option`,
  `-baseline-skip` and `-passes-value` are the matching kept refusal scenarios.
- The old `git-policy-one-pass-by-passes-1` and `git-policy-two-pass` are `campaign-one-pass` and
  `campaign-two-pass`;
  the old failure scenarios are the kept `campaign-fail-*` ones,
  including the two image-ID
  failures that were green before.
- All linter scope campaign scenarios (`rust-style`,
  `markdown`,
  `markdown-parent`,
  `processors`,
  `inferred-constants`,
  `executable`,
  `core`,
  `layout`,
  `workflow-shell`,
  `syntax-only` and `semantic`,
  plus
  `linter-default`,
  `linter-container-limits` and `linter-reject-memory`) differed only in the product's scope table
  and limits;
  `scope-campaign` keeps the package's scope-to-command behavior.
- `linter-reject-two-scopes`,
  `linter-reject-unknown-scope`,
  `linter-reject-coverage-extra`,
  `linter-reject-re-on-reselecting-scope` and `scanner-reject-two-scopes` and `scanner-reject-unknown-scope` pinned
  product adapter validation,
  not this package;
  the kept parser and scope-tool refusals replace them.
- `linter-list-core` and `linter-list-unscoped` went into `scope-list` and `scope-coverage`;
  `linter-shard`,
  `linter-examine`,
  `linter-reject-shard` and `linter-reject-empty-re` are the `scope-*` shard and regex scenarios.
- `linter-inline-processors-campaign` and `linter-list-processors-task` are `task-after-report` and
  `task-inline-list` with made-up task text.
- `core-campaign-*` scenarios repeated the campaign behaviors above;
  their `useProjectConfig` difference is kept in
  `campaign-project-config`.
- `core-image-default` and `core-image-container-limits` are covered by `image-build` and the default build call in
  `campaign-default`;
  `core-image-reject-pids-limit` is `image-reject-pids`;
  `core-image-reject-unknown-option` was an adapter check,
  not a package parser message.
- `linter-default`,
  `linter-coverage` and `linter-semantic` covered the package already pinned by `scope-campaign`,
  `scope-coverage` and `scope-list`,
  with product scope data removed.
