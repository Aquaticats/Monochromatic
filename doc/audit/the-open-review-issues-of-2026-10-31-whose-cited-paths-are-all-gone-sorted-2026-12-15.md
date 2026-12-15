# Open review issues of 2026-10-31 whose cited paths are all gone sorted 2026-12-15

This file sorts the 144 open issues of the 2026-10-31 repository review.
Their cited repository paths no longer exist at `origin/main` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.
Each entry gives the issue number and its class and the commit or path that decides it.

## Counts

112 issues are `gone with the code`.
17 issues are `moved`.
15 issues are `carried over`.
0 issues are `cannot tell`.

## Entries

### Issue 1826

Its class is `gone with the code`.
Commit `23344eba5e3d12345d09d4c6aba7260f65989d1d` deleted `.github/workflows/advisory-core.yml`.
The rewritten `.github/workflows/push-checks.yml` holds no rate or budget gate for the run listing.
Its past-run read in `package/monorepo-task/core-exec/src/ci-push-checks-records.ts` serves check records and records an unreadable answer in `note.failure`.
Nothing of the fail-open rate gate can hold in that replacement.

### Issue 1827

Its class is `carried over`.
Commit `23344eba5e3d12345d09d4c6aba7260f65989d1d` rewrote the check into `.github/workflows/push-checks.yml`.
The Save Rust trust cache step at lines 599 to 606 runs under an `if` that checks only `github.ref` and `check-rust-frozen-lockfile-runs`.
That condition has no `cache-hit != 'true'` guard unlike the sibling wrapper fuzz save.
I read that save step and found the exact-key hit risk still stands.

### Issue 1828

Its class is `gone with the code`.
Commit `23344eba5e3d12345d09d4c6aba7260f65989d1d` deleted `.github/workflows/advisory-core.yml`.
In `.github/workflows/push-checks.yml` the status job runs `package/monorepo-task/core-exec/src/ci-push-checks-status-logic.ts`.
`verdictOf` fails the run for any planned check whose own outcome is not `success` or whose record is unreadable even when the step carries `continue-on-error`.
The old unenforced drift and trust gates cannot hold in that replacement.

### Issue 1832

Its class is `gone with the code`.
Commit `23344eba5e3d12345d09d4c6aba7260f65989d1d` deleted `.github/workflows/env-local-json.yml`.
Its path triggers became the `reads` lists of `env-local-json-host` and `env-local-json-container` in `package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts` at lines 551 to 583.
Each list names `pnpm-lock.yaml` and `pnpm-workspace.yaml` once.
The duplicate trigger entries cannot hold in that replacement.

### Issue 1840

Its class is `gone with the code`.
Commit `5ebb947a9d78cd08aed79f151e9a86f3c1c52db8` deleted `.depot/workflows/weekly-native.yml`.
Commit `b5c19ef35231d50a40e6b722678e057499d8e8f5` deleted `.github/workflows/admission-gate.yml`.
No current workflow holds an unguarded `appendFileSync` of `GITHUB_STEP_SUMMARY`.
The finding was about those two deleted scripts and nothing of it holds.

### Issue 1841

Its class is `gone with the code`.
Commit `23344eba5e3d12345d09d4c6aba7260f65989d1d` deleted `.github/workflows/logger-fuzz.yml`.
The push-checks plan reads changed paths through `changedPathsOf` in `package/monorepo-task/core-exec/src/ci-push-checks-git.ts` at line 427.
That function carries `@throws SelectionError` when Git cannot compare the two commits and the plan then fails closed.
The masked `git diff || true` skip cannot hold in that replacement.

### Issue 1842

Its class is `carried over`.
Commit `23344eba5e3d12345d09d4c6aba7260f65989d1d` replaced the workflow install with `package/monorepo-task/core-exec/src/forbidden-strings-cli-install-logic.ts`.
That file still sets `PRE_TRANSFER_SIGNER` and `PRE_TRANSFER_REPOSITORY` to `Aquaticat/Monochromatic` values at lines 61 and 66.
`verifyProvenance` at lines 385 to 403 still passes the old repository and signer for version `0.5.0`.
The comments say the archive moved with its provenance but give no current name or move date.
I read the installer and found the hardcoded pre-transfer name still stands.

### Issue 1845

Its class is `carried over`.
Commit `23344eba5e3d12345d09d4c6aba7260f65989d1d` moved the semantic bridge trigger to `package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts`.
The `reads` list at lines 501 to 509 still includes `package/ownership-markers/foreign-borrowed/` and both `no-restricted-syntax` packages.
The task at line 512 is still only `//package/oxlint-plugin/prefer-readonly-parameter-type:test:semantic-bridge-host`.
I read that list and found the trigger still starts the matrix for packages the job never exercises.

### Issue 2037

Its class is `carried over`.
Commit `23344eba5e3d12345d09d4c6aba7260f65989d1d` rewrote the host job into `.github/workflows/push-checks.yml`.
The Install sops step at lines 797 to 800 still curls release `v3.13.3` directly.
`chromapm.lock.json` lines 373 to 389 still pins sops and its `v3.13.3` URLs.
I read that step and found the ad-hoc install still duplicates the lock without a comment justifying it.

### Issue 2203

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/generator/Containerfile`.
The replacement generator image `package/config/pnpr/Containerfile` has no GitHub token or git config step.
Nothing of the token-in-layer finding holds in the replacement.

### Issue 2204

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/README.md`.
The HTML package-manager comparison is gone and the current file-enforcer READMEs hold no table.
Nothing of the finding holds in the replacement.

### Issue 2205

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/README.md`.
The current package is Rust and holds no bun test instruction.
Nothing of the finding holds in the replacement.

### Issue 2206

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/README.md`.
The Source files section and its counts and `mod.ts` entry are gone.
Nothing of the finding holds in the replacement.

### Issue 2207

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/TODO.md`.
No `Bun` reference remains in `package/file-enforcer/core-rust/src` or `package/file-enforcer/cli/src`.
Nothing of the finding holds in the replacement.

### Issue 2208

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/package.json`.
No current `file-enforcer` package manifest holds an `Aquaticat` repository URL.
`file-enforcer.config.jsonc` now owns repository and homepage through `json-keys` rules.
Nothing of the finding holds in the replacement.

### Issue 2209

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/cargo/manage-cargo-manifests.ts` and `package/file-enforcer/core/src/cargo/catalog/manage-rust-catalog.ts`.
The rewrite has one `rust-catalog` rule in `file-enforcer.config.jsonc` lines 288 to 293 and one `sync` library in `package/dependency-catalog/core-native/src/sync.rs`.
No duplicated excluded-fragment list remains.

### Issue 2210

Its class is `carried over`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/cargo/catalog/adopt-selected.ts`.
The logic was rewritten in `package/dependency-catalog/core-native/src/adopt_selected.rs`.
Its `compatible` function at lines 32 to 54 still compares a Registry pair only by version through `satisfies`.
It calls `same_entry` only for other entry kinds so the `package` rename target is still ignored for registry literals.
I read the rewrite and found the registry compatibility check still misses the manifest rename.

### Issue 2211

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/glob-expand.ts` and `package/file-enforcer/core/src/io/glob-split.ts`.
The rewrite `package/file-enforcer/core-rust/src/view_glob.rs` `expand_glob` at lines 66 to 120 returns repo-relative paths for literal and glob patterns alike.
The absolute-path literal defect cannot hold in the rewrite.

### Issue 2833

Its class is `gone with the code`.
Commit `18b77c22bfcdf685aa61394b803ae5bc2216cd2a` deleted `package/pi-plugin/model-retirement/src/retirement-table.characterization.unit.test.ts` and its fixture.
The replacement tests read the installed catalog in `installed-catalog.unit.test.ts` and `host-verification-targets.unit.test.ts`.
The failing characterization suite no longer exists so nothing of the finding holds.

### Issue 2878

Its class is `moved`.
Commit `e08f67f9c4ad0996c7e11046b284a85039645f55` renamed the doc to `doc/planning/previous-tool-manager-toolchain-migration.md`.
Lines 125 to 128 still say `mise.lock` records today and carries Linux targets only.
`mise.lock` is absent at `origin/main`.
The finding still holds at the new path.

### Issue 2879

Its class is `moved`.
Commit `e08f67f9c4ad0996c7e11046b284a85039645f55` renamed the doc to `doc/planning/previous-tool-manager-toolchain-migration.md`.
Lines 277 to 291 keep the paragraph claiming a second `_.file` loads `.cache/toolchain.env.json`.
A Superseded note at line 284 says the env file and its `_.file` reader were never wired and the TypeScript writer was deleted.
The paragraph stands at the new path and its stale mechanism claim is now qualified in place.

### Issue 2880

Its class is `moved`.
Commit `e08f67f9c4ad0996c7e11046b284a85039645f55` renamed the doc to `doc/planning/previous-tool-manager-toolchain-migration.md`.
Lines 324 to 330 still say Repoint every `mise.lock` reader and list four files.
The two missed readers named in the issue no longer mention `mise.lock` and `mise.lock` is absent.
The historical claim stands at the new path but no live reader remains to repoint.

### Issue 2881

Its class is `moved`.
Commit `e08f67f9c4ad0996c7e11046b284a85039645f55` renamed the doc to `doc/planning/previous-tool-manager-toolchain-migration.md`.
Lines 70 to 75 still call `.cache/toolchain-bin` the first `_.path` entry.
The committed `.config/mise/conf.d/20-env.toml` lists `.cache/search-shadow-bin` and `.cache/pnpm-shadow-bin` and `.cache/cargo-shadow-bin` before it.
The finding still holds at the new path.

### Issue 2882

Its class is `moved`.
Commit `e08f67f9c4ad0996c7e11046b284a85039645f55` renamed the doc to `doc/planning/previous-tool-manager-toolchain-migration.md`.
Line 110 still fixes the floating count at 53.
Commit `f6f0e0ef8b9bcfb32033427b3ee7a03aec0cbcdf` deleted `toolchain.lock.json` and the current lock is `chromapm.lock.json`.
The text stands at the new path but the 55-entry file it counted is gone so the mismatch no longer holds.

### Issue 2883

Its class is `moved`.
Commit `e08f67f9c4ad0996c7e11046b284a85039645f55` renamed the doc to `doc/planning/previous-tool-manager-toolchain-migration.md`.
Lines 159 to 160 still say `mpm restore` runs with `--manager` selectors.
Lines 410 to 412 still say it is invoked with global manager selectors and not a `--manager` flag.
The contradiction still holds at the new path.

### Issue 2884

Its class is `moved`.
Commit `e08f67f9c4ad0996c7e11046b284a85039645f55` renamed the doc to `doc/planning/previous-tool-manager-toolchain-migration.md`.
Lines 266 to 271 still say the pins are values currently in `prepare:android`.
`mise.toml` lines 1767 to 1770 now make `prepare:android` an alias of `chromapm:install`.
The pins stand in `chromapm.plan.jsonc` lines 780 to 786 with `platforms/android-37.2`.
The stale location claim still holds at the new path.

### Issue 2886

Its class is `moved`.
Commit `e08f67f9c4ad0996c7e11046b284a85039645f55` renamed the doc to `doc/planning/previous-tool-manager-toolchain-migration.md`.
Line 335 still cites `package/config/dotfiles/mise/config.toml`.
That path is still absent.
The finding still holds at the new path.

### Issue 2887

Its class is `moved`.
Commit `e08f67f9c4ad0996c7e11046b284a85039645f55` renamed the doc to `doc/planning/chromapm-account-history.md`.
Line 136 still lists the `npm:typeslayer` pinned request shape in the Global plan section.
Lines 431 to 436 still record that the pin was dropped at the maintainer's decision.
The contradiction still holds at the new path.

### Issue 3347

Its class is `moved`.
Commit `077679fa0039eacb96036a1226747f1eb6559148` moved the porter to `package/forbidden-strings/cli/bin/port-betterleaks.ts`.
Its parser stands in `package/forbidden-strings/cli/bin/port-betterleaks-parse.ts`.
In `port-betterleaks.ts` lines 195 to 199 push the relaxation note once under one `if` and apply the transform separately.
The duplicated note push no longer holds at the new path.

### Issue 3348

Its class is `moved`.
Commit `077679fa0039eacb96036a1226747f1eb6559148` moved the porter and its `parseRules` now lives in `package/forbidden-strings/cli/bin/port-betterleaks-parse.ts`.
Lines 226 to 235 still end a sub-table skip at any line that starts with `[`.
The skip has no span-aware triple-quoted handling.
The finding still holds at the new path.

### Issue 3476

Its class is `gone with the code`.
Commit `23344eba5e3d12345d09d4c6aba7260f65989d1d` deleted `.github/workflows/env-local-json.yml`.
Its jobs moved to `.github/workflows/push-checks.yml` and `package/test-harness/core-matrix/src/runtime.ts`.
That runtime now installs the locked Node release from `chromapm.lock.json` and runs `$HOME/node/bin/node` with no mise call.
The `mise` `ENOENT` root cause cannot hold in that replacement.

### Issue 3501

Its class is `gone with the code`.
Commit `23344eba5e3d12345d09d4c6aba7260f65989d1d` deleted `.github/workflows/advisory-core.yml`.
The rewritten `.github/workflows/push-checks.yml` reports every planned check outcome to `verdictOf` in `package/monorepo-task/core-exec/src/ci-push-checks-status-logic.ts`.
`rust-frozen-lockfile` is in the plan catalogue and a failed or unreported outcome fails the run.
The old unenforced `rust_trust` step cannot hold in that replacement.

### Issue 3615

Its class is `carried over`.
Commit `23344eba5e3d12345d09d4c6aba7260f65989d1d` moved the trigger path to `package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts`.
The `reads` list at line 503 still spells `package/ownership-markers/foreign-borrowed/` with a plural `markers`.
The package folder is `package/ownership-marker/foreign-borrowed`.
I read that list and found the nonexistent path still stands in the trigger.

### Issue 3951

Its class is `gone with the code`.
Commit `23344eba5e3d12345d09d4c6aba7260f65989d1d` deleted `.github/workflows/env-local-json.yml`.
Its path filters became the `reads` lists in `package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts` at lines 551 to 583.
Each list names `pnpm-lock.yaml` and `pnpm-workspace.yaml` once.
The duplicated path filters cannot hold in that replacement.

### Issue 4159

Its class is `moved`.
Commit `e08f67f9c4ad0996c7e11046b284a85039645f55` renamed the doc to `doc/troubleshooting/previous-tool-manager-toolchain-migration.md`.
Lines 28 to 33 still open Workarounds observed with Four workarounds were observed.
The section now holds more entries including dated ones.
The checksum entry at lines 114 to 132 still names no emitting tool and keeps the shape failure.
The finding still holds at the new path.

### Issue 4303

Its class is `moved`.
Commit `cf47b6de2d68a76c590df80cd51e8ae3fd634868` renamed `luna-key.ts` to `package/claude-code-plugin/source/src/handler/stop-reminder/gateway-key.ts`.
The file at lines 44 to 113 still documents `@throws GatewayKeyMissingError` and uses `once` with a catch that logs and rethrows.
The issue was retracted and no finding remains at the new path.

### Issue 4304

Its class is `moved`.
Commit `cf47b6de2d68a76c590df80cd51e8ae3fd634868` renamed `luna-situation.ts` to `package/claude-code-plugin/source/src/handler/stop-reminder/situation-judge.ts`.
The module doc at lines 1 to 22 no longer states a five-situation count.
The six labels now stand in `package/claude-code-plugin/source/src/handler/stop-reminder/situation-questions.ts` lines 46 to 53.
The finding no longer holds at the new path.

### Issue 4305

Its class is `moved`.
Commit `cf47b6de2d68a76c590df80cd51e8ae3fd634868` renamed `luna-handler.unit.test.ts` to `package/claude-code-plugin/source/src/handler/stop-reminder/judged-stop.unit.test.ts`.
Its `records` helper at lines 262 to 274 rethrows every error whose code is not `ENOENT`.
The finding no longer holds at the new path.

### Issue 4330

Its class is `gone with the code`.
Commit `c3602e69f14d54a07f324aa5c6e1cdd104d729c7` deleted `package/dependency-catalog/cli-rust-update`.
The replacement in `package/cargo-shadow/cli/src/checks.rs` builds `group_by_name` with `Vec` pushes.
`package/cargo-shadow/cli/src/set_aside/older_release_choice.rs` lines 369 to 379 uses `push` and `extend`.
No per-element accumulator rebuild exists in the rewrite so nothing of the finding holds.

### Issue 4331

Its class is `carried over`.
Commit `c3602e69f14d54a07f324aa5c6e1cdd104d729c7` removed `version-order.ts` and the rewrite is `package/cargo-shadow/cli/src/version_order.rs`.
It delegates comparison to `package/dependency-catalog/core-native/src/version.rs` `compare_identifier` at lines 160 to 178.
That function parses numeric identifiers as `i64` and maps overflow with `unwrap_or(i64::MAX)` at lines 166 to 170.
The 2^53 example now compares correctly but two identifiers greater than `i64::MAX` both compare Equal.
I read the rewrite and found the saturation-to-equal behaviour may still hold at a higher bound.

### Issue 4586

Its class is `moved`.
Commit `a0d60dc29a1027a9bf2ccc2e64a8f9383b308f0b` moved `native/effective_target.rs`.
The file now stands at `package/git-policy/cli/src/running_the_real_git_program/the_git_repository_and_worktree_one_command_works_on/effective_target.rs`.
The file at lines 99 to 265 has `UvCacheDirectoryPlatform::MacOs` and resolves `HOME/Library/Caches/uv` when it exists before the XDG path.
The finding no longer holds at the new path.

### Issue 5404

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/staleness-concurrency-regression.unit.test.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
Nothing of the test or its worker leak holds in the rewrite.

### Issue 5462

Its class is `gone with the code`.
Commit `23344eba5e3d12345d09d4c6aba7260f65989d1d` deleted `.github/workflows/advisory-core.yml`.
The rewritten `.github/workflows/push-checks.yml` sends every check outcome to `verdictOf` in `package/monorepo-task/core-exec/src/ci-push-checks-status-logic.ts`.
That function fails the run for every planned drift or trust check whose outcome is not `success`.
The excluded-step enforce condition cannot hold in that replacement.

### Issue 5534

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/README.md` and `package/file-enforcer/core/src/data/packages.generated.ts`.
The stale counts and the generated Repology data are gone.
Nothing of the finding holds in the replacement.

### Issue 5540

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/data/packages.overrides.ts` and `package/file-enforcer/core/src/package/merge.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the OS package installer and its Repology pipeline among outputs that stop existing.
Nothing of the silent override drop holds in the rewrite.

### Issue 5541

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/staleness-manifest-lock-recovery.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
The blind removal race cannot hold without the staleness lock.

### Issue 5542

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/staleness-manifest-lock-owner.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
The pid reuse wedge cannot hold without the staleness lock.

### Issue 5543

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/staleness-manifest.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
The unreachable beforeExit flush cannot hold without the staleness manifest.

### Issue 5544

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted the four cited staleness files.
They are `package/file-enforcer/core/src/io/staleness-hash.ts` and `package/file-enforcer/core/src/io/staleness-manifest-parse.ts` and `package/file-enforcer/core/src/io/staleness-manifest-persist.ts` and `package/file-enforcer/core/src/io/staleness-manifest-error.ts`.
Those TypeScript `@mutates` contracts are gone with the files.
Nothing of the finding holds in the Rust rewrite.

### Issue 5545

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/staleness-manifest-lock-owner-publish.ts` and `package/file-enforcer/core/src/io/staleness-manifest-lock-owner.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
The duplicated owner path helper is gone with the lock.

### Issue 5546

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/staleness-destination-match.ts` and its two hardening tests.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
The raw EISDIR and ENOTDIR diagnostic finding is gone with the staleness code.

### Issue 5547

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/staleness-aggregate.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
The Latest stamp comments are gone with the staleness code.

### Issue 5548

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/staleness-destinations.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
The empty-string hash fallback is gone with the staleness code.

### Issue 5549

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/cli.ts`.
The rewrite `package/file-enforcer/cli/src/args.rs` parses with clap and rejects unknown flags.
`package/file-enforcer/cli/README.md` says Unknown flags are rejected and `package/file-enforcer/cli/tests/binary/cli_contract.rs` tests a usage error.
The unknown-flag write path cannot hold in the rewrite.

### Issue 5550

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/context.ts`.
No `Bun` reference remains in the current file-enforcer packages.
Nothing of the finding holds in the replacement.

### Issue 5551

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/fuzz-budget-fixture.ts`.
No `FILE_ENFORCER_FUZZ_BUDGET` reference remains in `package/file-enforcer`.
Nothing of the finding holds in the replacement.

### Issue 5552

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/integration.unit.test.ts` and `package/file-enforcer/core/src/io/cache.unit.test.ts`.
The TypeScript tracker and those tests are gone.
Nothing of the finding holds in the replacement.

### Issue 5553

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/cat.unit.test.ts`.
The test and its mixed literal and glob case are gone.
Nothing of the finding holds in the replacement.

### Issue 5554

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/glob.unit.test.ts`.
The rewrite `view_glob.rs` takes no dot option and returns repo-relative paths for literals and globs by construction.
The named test gap and relative-pattern defect cannot hold in the rewrite.

### Issue 5555

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/glob.property.unit.test.ts`.
No `repeatedArbitrary` helper remains in the rewrite.
Nothing of the finding holds in the replacement.

### Issue 5556

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted the four cited io and cli test files.
They are `package/file-enforcer/core/src/io/cache.unit.test.ts` and `package/file-enforcer/core/src/io/cat.unit.test.ts` and `package/file-enforcer/core/src/io/read-existing-hardening.unit.test.ts` and `package/file-enforcer/core/src/cli-regression.unit.test.ts`.
The cited TypeScript tests are gone and the Rust tests use their own scratch harness.
Nothing of the finding holds in the replacement.

### Issue 5557

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/staleness-manifest-persist.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
The readonly parameter finding is gone with the staleness code.

### Issue 5558

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/write.ts` and the eager staleness recording it used.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
The eager double-record finding is gone with the staleness code.

### Issue 5559

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/write-staleness.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
The process-global read snapshot finding is gone with the staleness code.

### Issue 5560

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/staleness.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
The post-write baseline race is gone with the staleness code.

### Issue 5561

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/jetbrains/lsp4ij-entries.ts`.
The rewrite `package/file-enforcer/cli/src/harper_xml_edit.rs` lines 234 to 251 calls `ensure_option` with `overwrite=false` for `experimentalContent` and `initializationOptionsContent`.
Existing user values are preserved and only missing options seed `{}` so the reset defect cannot hold.

### Issue 5562

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/jetbrains/options-dir.ts`.
The rewrite `package/file-enforcer/cli/src/jetbrains_discovery.rs` `version_parts` at lines 139 to 160 has no dead empty-parts guard.
Nothing of the finding holds in the rewrite.

### Issue 5563

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/manager-defs.ts` with the OS package installer.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the OS package installer and its Repology pipeline among outputs that stop existing.
Nothing of the finding holds in the rewrite.

### Issue 5564

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/ensure-package.ts` and `package/file-enforcer/core/src/package/p.ts` and `package/file-enforcer/core/src/package/manager.ts`.
The OS package installer is listed as gone in `doc/decision/file-enforcer-rust-rewrite.md`.
Nothing of the default check flag duplication holds in the rewrite.

### Issue 5565

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/ensure-package.ts`.
The OS package installer is listed as gone in `doc/decision/file-enforcer-rust-rewrite.md`.
Nothing of the error class finding holds in the rewrite.

### Issue 5566

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/manager.ts`.
The OS package installer is listed as gone in `doc/decision/file-enforcer-rust-rewrite.md`.
Nothing of the unknown-manager policy finding holds in the rewrite.

### Issue 5567

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/mise.generate-index.ts`.
No podman inspect or volume setup remains in `package/file-enforcer`.
Nothing of the finding holds in the replacement.

### Issue 5568

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/mise.generate-index.ts`.
The pipeline step comments are gone with the file.
Nothing of the finding holds in the replacement.

### Issue 5569

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/mise/manage-mise-manifests.ts`.
The current `file-enforcer.config.jsonc` lines 373 to 381 holds only a `mise-bin-list` `mise-path-list` rule.
`package/file-enforcer/core-rust/README.md` says watch watches every path the run read including listed directories.
Nothing of the discovery glob gap holds in the rewrite.

### Issue 5570

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/p.ts`.
The OS package installer is listed as gone in `doc/decision/file-enforcer-rust-rewrite.md`.
Nothing of the inline union finding holds in the rewrite.

### Issue 5571

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/staleness.unit.test.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
The unguarded eager staleness path is gone with the staleness code.

### Issue 5572

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/write-toml.unit.test.ts`.
The TypeScript tracker and that test are gone.
Nothing of the finding holds in the replacement.

### Issue 5574

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted the jetbrains and io TypeScript test files that held those helpers.
The rewrite Rust tests carry their own helpers.
Nothing of the duplicated helper finding holds in the replacement.

### Issue 5575

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/manager.ts`.
The OS package installer is listed as gone in `doc/decision/file-enforcer-rust-rewrite.md`.
Nothing of the `canProvide` coverage finding holds in the rewrite.

### Issue 5576

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/merge.unit.test.ts`.
The overrides and merge code are gone with the OS package installer.
Nothing of the unmatched override finding holds in the rewrite.

### Issue 5577

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/ensure-package.unit.test.ts`.
The OS package installer is listed as gone in `doc/decision/file-enforcer-rust-rewrite.md`.
Nothing of the assertion gap finding holds in the rewrite.

### Issue 5578

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/ensure-package.unit.test.ts`.
The OS package installer is listed as gone in `doc/decision/file-enforcer-rust-rewrite.md`.
Nothing of the false comment finding holds in the rewrite.

### Issue 5579

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/ensure-package.unit.test.ts`.
The OS package installer is listed as gone in `doc/decision/file-enforcer-rust-rewrite.md`.
Nothing of the concurrent registry mutation finding holds in the rewrite.

### Issue 5580

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted the TypeScript test files that used those promise matchers.
The TypeScript OS package installer tests are gone.
Nothing of the finding holds in the replacement.

### Issue 5581

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/ensure-package.unit.matrix.test.ts`.
The OS package installer is listed as gone in `doc/decision/file-enforcer-rust-rewrite.md`.
Nothing of the dnf matrix finding holds in the rewrite.

### Issue 5582

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/manager.unit.test.ts`.
The OS package installer is listed as gone in `doc/decision/file-enforcer-rust-rewrite.md`.
Nothing of the cache test finding holds in the rewrite.

### Issue 5583

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/p.unit.test.ts`.
The OS package installer is listed as gone in `doc/decision/file-enforcer-rust-rewrite.md`.
Nothing of the frozen set test finding holds in the rewrite.

### Issue 5584

Its class is `carried over`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/jetbrains/lsp4ij-entries.unit.test.ts`.
The rewrite tests are in `package/file-enforcer/cli/src/harper_xml_tests.rs`.
I read `harper_xml_tests.rs` lines 165 to 190 and it still seeds `experimentalContent` and `initializationOptionsContent` to `{}` and never feeds a non-empty value through `upsert_language_entry`.
The rewrite code in `harper_xml_edit.rs` lines 234 to 251 now preserves existing values through `ensure_option` with `overwrite=false`.
The reset defect is fixed but the non-empty preservation test gap and the unexplained `{}` seed still stand.

### Issue 5585

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/package/manager.unit.test.ts`.
The OS package installer is listed as gone in `doc/decision/file-enforcer-rust-rewrite.md`.
Nothing of the checkFlag test finding holds in the rewrite.

### Issue 5586

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/jetbrains/options-dir.unit.test.ts`.
The rewrite `package/file-enforcer/cli/src/jetbrains_discovery_tests.rs` lines 121 to 150 tests the tie-break and the absent options directory.
The test gap no longer holds in the rewrite.

### Issue 5587

Its class is `carried over`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/write-atomic.unit.test.ts`.
The atomic writer was rewritten in `package/file-enforcer/core-rust/src/publish.rs`.
The rewrite `publish.rs` lines 184 to 210 writes a staging file and renames it and its rename failure branch at lines 207 to 210 returns `io-failure`.
`package/file-enforcer/core-rust/src/run_tests.rs` line 233 tests staging cleanup and modes but no test injects a rename failure.
I read the rewrite and found the rename-failure branch still lacks a test and a seam.

### Issue 5588

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/jetbrains/lsp4ij-entries.unit.test.ts`.
The rewrite XML emitter `package/xml-edit/core-rust/src/render.rs` lines 229 to 257 validates every element and attribute name and escapes values.
`package/xml-edit/core-rust/src/boundary_tests.rs` lines 37 to 150 covers quotes and angle brackets and newlines and entities.
The limited adversarial coverage finding no longer holds in the rewrite.

### Issue 5589

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/jetbrains/lsp4ij.unit.test.ts`.
The rewrite `package/file-enforcer/cli/src/harper_xml_tests.rs` lines 151 to 163 and 235 tests a conforming entry and a restored entry unchanged.
`package/file-enforcer/cli/src/kind_jetbrains_harper_tests.rs` lines 254 to 258 tests a second write writing no file.
The idempotency gap no longer holds in the rewrite.

### Issue 5590

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/staleness.unit.test.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
The region marker finding is gone with the staleness code.

### Issue 5591

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/io/staleness.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
The missing fault-injection seam finding is gone with the staleness code.

### Issue 5594

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/pipeline/exec.ts` and `package/file-enforcer/core/src/platform/evaluate-predicate.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the `exec` export among outputs that stop existing and no platform predicate module remains.
Nothing of the concurrent predicate finding holds in the rewrite.

### Issue 5595

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/pipeline/exec.ts`.
`PlatformMatchError` and the platform exec path are gone from the rewrite.
Nothing of the finding holds in the replacement.

### Issue 5596

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/pipeline/exec.ts` and `package/file-enforcer/core/src/platform/evaluate-predicate.ts`.
The `exec` export is listed as gone in `doc/decision/file-enforcer-rust-rewrite.md`.
Nothing of the empty command array finding holds in the rewrite.

### Issue 5597

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/pipeline/xml-coding.ts`.
The rewrite XML emitter `package/xml-edit/core-rust/src/render.rs` lines 229 to 257 validates every element and attribute name with `is_xml_name` and escapes values.
The unescaped-name path cannot hold in the rewrite.

### Issue 5598

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/pipeline/xml.property.unit.test.ts` and `package/file-enforcer/core/src/pipeline/xml.unit.test.ts`.
The `requireEntry` helper is absent from the rewrite tests.
Nothing of the finding holds in the replacement.

### Issue 5599

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/pipeline/xml.unit.test.ts` and `xml-coding.ts`.
The rewrite `package/xml-edit/core-rust/src/boundary_tests.rs` covers quotes and angle brackets and newlines and entities and the emitter validates names.
The missing name attribute case cannot hold in the rewrite.

### Issue 5600

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/pipeline/xml.ts`.
The rewrite `package/xml-edit/core-rust/src/edit_content.rs` `append_child` at lines 164 to 170 expands a self-closing parent instead of throwing.
The undocumented throw branch cannot hold in the rewrite.

### Issue 5601

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/pipeline/xml.unit.test.ts`.
The `requireEntry` helper is absent from the rewrite tests.
Nothing of the finding holds in the replacement.

### Issue 5602

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/staleness-concurrency-regression.unit.test.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` lists the staleness cache and its lock among outputs that stop existing.
The test name finding is gone with the staleness test.

### Issue 5603

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/container-runner.ts`.
No `[container-readability]` tag or `linkedWorkspaceDirs` helper remains in `package/file-enforcer`.
Nothing of the finding holds in the replacement.

### Issue 5604

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/exec.ts`.
The rewrite `package/chromapm/cli/src/toolchain/http.rs` lines 90 to 170 bounds connect and GET and download idle and total waits.
`package/chromapm/cli/src/toolchain/install_support/the_download_a_lock_checks.rs` passes the byte bound.
The unbounded download cannot hold in the rewrite.

### Issue 5605

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/exec.ts`.
The rewrite `package/chromapm/cli/src/toolchain/hash.rs` lines 86 to 160 hashes files in 64KiB chunks and `install_support/the_download_a_lock_checks.rs` hashes while streaming.
The whole-archive memory read cannot hold in the rewrite.

### Issue 5606

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/exec.ts`.
The rewrite `package/chromapm/cli/src/toolchain/install_support/the_atomic_symlink.rs` `atomic_symlink` uses a symlink on Unix and documents its hard link on platforms without symlinks.
No name promises a copy fallback so the finding cannot hold.

### Issue 5607

Its class is `carried over`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/container-runner.ts` and `exec.ts`.
The rewrite is `package/chromapm/cli/src/toolchain/runner.rs`.
I read `runner/waiting_for_a_program.rs` lines 397 to 400 and `read_to_the_end` grows a `Vec` with no byte cap.
I read `runner/the_bounds_on_a_wait.rs` and deadlines cover only the two read-only `rustup` questions.
The old container-runner capture cap is not carried over and unbounded capture still stands.

### Issue 5608

Its class is `carried over`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/exposure.env.ts` and the rewrite is `package/chromapm/cli/src/toolchain/tool_env.rs`.
I read `resolve_value` at lines 244 to 305 and it still treats any env value containing `/` as relative to the toolchain root and joins it.
The doc now states that rule explicitly at lines 244 to 247 and refuses unsafe segments.
A literal value containing a slash is still rewritten so the heuristic finding still stands.

### Issue 5609

Its class is `carried over`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/exposure.ts`.
The rewrite is `package/chromapm/cli/src/toolchain/exposure/the_postinstall_steps.rs`.
I read `make_postinstall_links` lines 135 to 139 and `run_postinstall_commands` lines 316 to 320 and both still `continue` when `find_bin_of_in` returns `None`.
A configured link or run step with a missing source bin still lands in neither report list.

### Issue 5610

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/generate.ts`.
The rewrite `package/chromapm/cli/src/toolchain/publish.rs` lines 202 to 265 writes the lock through `write_atomically` and line 367 writes the plan through `write_atomically_keeping_mode`.
The non-atomic committed artifact write cannot hold in the rewrite.

### Issue 5611

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/layout.ts`.
The rewrite `package/chromapm/cli/src/toolchain/layout/platform_ids.rs` `platform_id` at lines 38 to 52 maps `x86_64` to `x64` and `aarch64` to `arm64`.
The no-op arch ternary cannot hold in the rewrite.

### Issue 5612

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/mpm-manifest.ts`.
The decision `doc/decision/file-enforcer-rust-rewrite.md` says `mpm.packages.toml` and `mpm.managers.toml` stop being generated and no `all_platforms` remains in chromapm.
Nothing of the finding holds in the rewrite.

### Issue 5613

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/plan.artifacts.data.ts`.
`chromapm.lock.json` now maps `linux-arm64-musl` to `ripgrep-16.0.0-aarch64-unknown-linux-musl.tar.gz` and `linux-x64` to `ripgrep-16.0.0-x86_64-unknown-linux-gnu.tar.gz`.
The scrambled artifact rows cannot hold in the rewrite.

### Issue 5614

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/plan.artifacts.data.ts` and `plan.tools.data.ts`.
The rewrite has one plan in `chromapm.plan.jsonc` and one lock in `chromapm.lock.json` with no duplicate bin artifact rows.
Nothing of the duplicate data finding holds in the rewrite.

### Issue 5615

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/plan.load.guards.options.ts`.
The rewrite `package/chromapm/cli/src/toolchain/model_decode/a_request_and_its_postinstall.rs` lines 62 to 68 rejects an entry holding both `link` and `run`.
The silent drop cannot hold in the rewrite.

### Issue 5616

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/plan.tools.data.ts`.
No `mise.no-env.toml` reference remains in `package/chromapm/cli/src` or `chromapm.plan.jsonc`.
Nothing of the stale provenance header finding holds in the rewrite.

### Issue 5617

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/update.apply.ts`.
The rewrite `package/chromapm/cli/src/toolchain/publish.rs` line 367 writes the plan through `write_atomically_keeping_mode`.
The non-atomic plan rewrite cannot hold in the rewrite.

### Issue 5618

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/providers.rust-android.ts`.
No `mpm restore` path remains in `package/chromapm/cli/src` and `install_rust_android.rs` uses rustup directly.
Nothing of the discarded diagnostics finding holds in the rewrite.

### Issue 5619

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/providers.environment.ts`.
The rewrite `package/chromapm/cli/src/toolchain/runner/the_environment_a_program_gets.rs` `toolchain_path_env` doc and code at lines 46 to 88 both copy the given `env` map.
The doc and behaviour now agree so the finding cannot hold.

### Issue 5620

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/status.parse.ts`.
The rewrite `package/chromapm/cli/src/toolchain/parse_output.rs` `parse_uv_tool_list` at lines 200 to 219 splits fields with `split_whitespace` so a CR is dropped.
The trailing CR version token cannot hold in the rewrite.

### Issue 5621

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/lock.ts` and `types.ts`.
No `mise.no-env.toml` reference remains in `package/chromapm/cli/src`.
Nothing of the stale provenance finding holds in the rewrite.

### Issue 5622

Its class is `carried over`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/sync.ts` and the rewrite is `package/chromapm/cli/src/toolchain/sync.rs`.
I read `package/chromapm/cli/src/toolchain/commands/the_install_verb.rs` line 220 and the exit code still follows `!sync_report.failed.is_empty()` only.
`package/chromapm/cli/src/toolchain/sync_report_text.rs` lines 131 to 136 still prints `missing_bins` without failing the run.
The rewrite now documents the deliberate non-fatal case in `sync/the_bins_that_did_not_resolve.rs` lines 1 to 25 and counts failed installs as failed.
An unresolved bin of a tool that installed still exits 0 so the finding still stands in part.

### Issue 5623

Its class is `carried over`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/version.ts` and the rewrite is `package/chromapm/cli/src/toolchain/parse_output.rs`.
I read `version_matches` at lines 88 to 97 and it keeps both dash-suffix directions including `normalized_locked.starts_with(normalized_observed + "-")`.
The doc at lines 78 to 80 now says one is the other followed by a dash suffix.
A shorter observed version still satisfies a longer lock so the reverse-prefix behaviour stands.

### Issue 5624

Its class is `carried over`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/plan.load.guards.ts`.
The rewrite is `package/chromapm/cli/src/toolchain/model_decode/a_declaration.rs`.
I read the `os` decode at lines 110 to 125 and it accepts an empty `families` list for `os: []`.
`package/chromapm/cli/src/toolchain/layout/platform_ids.rs` `applies_to_family` then returns false for every host.
The empty os list still silently disables the tool so the finding stands.

### Issue 5625

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/status.observe.ts`.
The rewrite `package/chromapm/cli/src/toolchain/observe/what_a_program_prints.rs` `observe_rustup_toolchain` asks `rustup which --toolchain <channel>` and checks the compiler release.
The prefix match defect cannot hold in the rewrite.

### Issue 5626

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/watch/notify.ts`.
No `osascript` code remains in the repository.
Nothing of the AppleScript escaping finding holds in the replacement.

### Issue 5627

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/watch/watch-dir-helpers.ts` and `watch-lifecycle.ts`.
The Rust rewrite carries no TypeScript `@mutates` contract.
Nothing of the finding holds in the replacement.

### Issue 5628

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/paths.ts`.
The rewrite `package/chromapm/cli/src/toolchain/layout/install_directories.rs` `install_dir_name` at lines 48 to 70 is one character loop with no two-pass comment.
Nothing of the pass-count finding holds in the rewrite.

### Issue 5629

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/update.apply.ts`.
The Rust rewrite derives no plan path from a URL pathname.
Nothing of the percent-encoding finding holds in the rewrite.

### Issue 5631

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/sync.ts`.
The rewrite `package/chromapm/cli/src/toolchain/sync/what_the_sync_did.rs` `replacement_warning` at lines 485 to 503 has no contradictory example.
`package/chromapm/cli/src/toolchain/sync_tests.rs` lines 109 to 120 tests real observed and locked pairs.
Nothing of the example finding holds in the rewrite.

### Issue 5632

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted the three cited test files.
They are `package/file-enforcer/core/src/io/overwrite-each-hardening.unit.test.ts` and `package/file-enforcer/core/src/watch/notify.unit.test.ts` and `package/file-enforcer/core/src/toolchain/update.resolvers.aws.unit.test.ts`.
All three TypeScript test files are gone.
Nothing of the legacy matcher finding holds in the replacement.

### Issue 5633

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/watch/watch-filter.unit.test.ts`.
The TypeScript module tracker and its tests are gone.
Nothing of the shared-state finding holds in the replacement.

### Issue 5634

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/tracker.unit.test.ts`.
The TypeScript module tracker and its test are gone.
Nothing of the shared-state finding holds in the replacement.

### Issue 5635

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/bin-paths.unit.test.ts`.
The TypeScript scratch-root test is gone and the Rust tests use their own scratch harness.
Nothing of the finding holds in the replacement.

### Issue 5636

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/plan.load.unit.test.ts`.
The TypeScript scratch-root test is gone and the Rust tests use their own scratch harness.
Nothing of the finding holds in the replacement.

### Issue 5637

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/sync-status.unit.test.ts`.
The TypeScript scratch-root test is gone and the Rust tests use their own scratch harness.
Nothing of the finding holds in the replacement.

### Issue 5638

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/sync.kept-newer.unit.test.ts`.
The TypeScript scratch-root test is gone and the Rust tests use their own scratch harness.
Nothing of the finding holds in the replacement.

### Issue 5639

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/providers.unit.test.ts`.
The TypeScript scratch-root test is gone and the Rust tests use their own scratch harness.
Nothing of the finding holds in the replacement.

### Issue 5640

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/providers.unit.test.ts`.
The rewrite `package/chromapm/cli/src/toolchain/http_tests.rs` uses `FakeHttp` and tests a refused connection only and holds no loopback server dispose.
Nothing of the keep-alive dispose finding holds in the replacement.

### Issue 5641

Its class is `gone with the code`.
Commit `e7b51304593627a5fb481511970730ba281c3244` deleted `package/file-enforcer/core/src/toolchain/update.unit.test.ts`.
The duplicated doc comment was a line in that deleted test.
Nothing of the finding holds in the replacement.

### Issue 6007

Its class is `moved`.
Commit `f18b7c2464e253f407c9b46f32c820fb877fb4b7` moved `native/landing_location.rs`.
The file now stands at `package/git-policy/cli/src/running_the_real_git_program/the_repository_locations_and_worktree_command_plans_of_one_command/landing_location.rs`.
`path_of_answer` at lines 110 to 139 builds paths through `os_from_path_bytes` and keeps `from_utf8_lossy` only for error text at line 134.
The finding no longer holds at the new path.

### Issue 6187

Its class is `gone with the code`.
Commit `dfcba4ae0a3147af710fa6755e4c5428897b382f` deleted `package/forbidden-strings/cli/tests/ci_scan_scope.rs`.
Its cases moved to `package/monorepo-task/core-exec/src/forbidden-strings-cli-scan-push-scope.unit.test.ts`.
No current Rust or Node test suite now hardcodes `/usr/bin/git` for that suite and the Node tests use a stand-in `git` on `PATH`.
The finding cannot hold in the replacement.
