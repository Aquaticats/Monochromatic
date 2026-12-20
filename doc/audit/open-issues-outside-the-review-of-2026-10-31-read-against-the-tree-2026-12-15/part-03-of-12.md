# Open issues outside the 2026-10-31 review, part 03 of 12, read against the tree of 2026-12-15

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

Note 2026-12-15T19:44:05-05:00:
`package/hall-monitor/daemon` is now `package-paused/hall-monitor/daemon`
(paused 2026-11-16).

This file is an unapproved and non-final reading of 95 open issues,
part 03 of 12 of the issues the whole-repository review of 2026-10-31 did not file,
for the coordinating session's cut-the-backlog work.
A Pi run on the project's writer wrote it,
and nobody has checked it.
Each issue was read with `gh issue view` on 2026-12-15 and checked against the tree at `origin/main` commit `0260386ef8`.

## Counts

- Holds: 80.
- No longer holds: 15.
- Cannot tell: 0.
- Overtaken in part by a later change:
  1 (issue 397,
  by the ZFS move and the Git wrapper crate split).
- Duplicates in this list:
  none;
  related issues are named where they bear on an entry.

## Entries

### Issue 320

It still holds.
`package/done/app/src/client/component/toggle-switch.ts` still renders a click-only `div` and `span` shadow tree,
with no tab stop,
role,
accessible name or checked state,
in both Done variants.
A reader's code audit at the cited commits met it,
not a recorded interaction run.
While it stays,
a keyboard or screen-reader user meets a switch they cannot operate or understand,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 321

It still holds.
`package/done/app/src/client/component/focus-dropdown.ts` still has click-only options and no keydown,
option roles or expanded state.
A reader's code audit met it,
not a recorded run.
A keyboard user can open the popover but cannot select a preset,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 322

It still holds.
`package/doodle-widget/app/src/page-toolbar.ts` still emits the colour input,
range input and format select without labels,
and the tool and page radio groups without group labels.
A reader's code audit met it,
not a recorded run.
A screen-reader user meets controls without enough context,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 323

It still holds.
`package/doodle-widget/app/src/client/main.ts` still sets `canvas.width` and `canvas.height` from `clientWidth` and `clientHeight` and never uses `devicePixelRatio`;
only the PDF export path uses it.
A reader's code audit met it,
not a recorded high-DPI run.
A user on a HiDPI display meets visibly soft strokes,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 324

It still holds.
`package/rss/app/src/asset.ts` still emits the head without a `<title>`.
A reader's code audit met it,
not a recorded browser run.
A user meets a tab,
history entry and bookmark with no page name,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 325

It still holds.
`package/rss/app/src/html-item.ts` still creates each description iframe with only `src`,
`class` and `sandbox`,
and no title.
A reader's code audit met it,
not a recorded screen-reader run.
A screen-reader user meets indistinguishable unnamed frames,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 326

It still holds.
`task-detail-render.ts` in both Done variants still renders enabled Attach file and Take photo buttons,
and no handler branch implements attach or photo.
A reader's code audit met it,
not a recorded click run.
A user meets an enabled button that does nothing,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 327

It still holds.
`package/done/app/SPEC.md` still promises an installable PWA,
and the tree has no manifest,
manifest link,
icons,
service-worker registration or offline policy;
`variant-postcss` has the same gap.
A reader's specification and tree comparison met it,
not a recorded install attempt.
A user meets a product that cannot be installed as promised,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 328

It still holds.
`package/syllable-break-demo/app/src/styles.ts` still uses `COLOR_FAINT` with lightness `0.6` for `.column p.note`,
about 3.95 to 1 on white.
The issue's contrast calculation met it,
a measurement rather than a browser run.
A low-vision user meets notes below WCAG AA contrast,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 329

It no longer holds.
`package/rss/app/src/client.ts` now logs through a tagged logger and has no `console.error` calls;
commit `f43c7c5568` (2026-11-09,
`refactor(rss-app): log through a tagged logger instead of raw console`) ended it.
The issue recorded a reader's code audit;
no run is needed now.
Nothing a user meets is lost while it stays because the defect is gone.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 330

It still holds.
Both Done variants still render the literal `Firstname` and a Contact link with `href="#"` in `side-drawer-helpers.ts` and `side-drawer-nav.ts`.
A reader's code audit met it,
not a recorded run.
A user meets placeholder identity and an inert action in the drawer,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 331

It still holds.
The tree has no `prefers-reduced-motion` rule in Done or Doodle,
while drawer,
new-task,
toggle and toast transitions remain.
A reader's search and code audit met it,
not a recorded media-query run.
A user who requests reduced motion still meets sliding,
scaling and fading,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 332

It still holds.
The Done search input and task title and description fields still rely on placeholders without a `label`,
`aria-label` or `aria-labelledby`.
A reader's code audit met it,
not a recorded screen-reader run.
A screen-reader user meets fields without durable names,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 333

It still holds.
`package/done/app/src/server/page/settings.ts` still sends a placeholder page data payload,
`settings.ts` keeps it unused,
`setting-group` still renders `connect?`,
and the drawer still links to Settings.
A reader's code audit met it,
not a recorded flow run.
A user meets a placeholder screen presented as production,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 334

It still holds.
`package/doodle-widget/app/src/client/export-pdf.ts` still restores `overlay.innerHTML` with a bare statement after the page loop rather than in a `finally`,
so a rejected render skips restoration.
A reader's code audit met it,
not a recorded injected-failure run.
A user whose export fails meets a different page background than the active state,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 335

It no longer holds.
`mise.toml` carries no `node_modules/.bin` entries;
`file-enforcer.config.jsonc` now declares a `mise-path-list` rule that writes the discovered directories to gitignored `.config/mise/conf.d/10-bin.local.toml`.
Real runs in the issue's comments reproduced the old drift,
and the new rule ends it by moving ambient state out of the tracked file.
Nothing a user meets is lost while it stays because the defect is gone.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 336

It no longer holds as filed.
The compiler-state half is fixed:
`package/config/typescript/tsconfig.options.json` sends `tsBuildInfoFile` to `.cache/typescript/tsconfig.tsbuildinfo`,
outside `dist/final`.
The test-file half was decided against in `doc/decision/npm-publishing.md`,
section `Test files ship; compiler state does not`.
The issue's own `npm pack` run was a real measurement.
Nothing a user meets is lost while it stays because both halves are settled.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 337

It no longer holds.
`package/intellij-plugin/islands-black/src/build.ts` stamps every member with `ARCHIVE_MODIFIED_AT`,
the checked-in JAR is rebuilt from the current three inputs,
and `build-reproducibility.unit.test.ts` checks bytes and timestamps;
commit `20c35f531b` (2026-11-09) made the archive reproducible.
Two real builds in the issue met the old defect;
the new test covers both stale contents and timestamps.
Nothing a user meets is lost while it stays because the defect is gone.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 338

It no longer holds.
Every package the issue named is now publishable:
`logger-core`,
`fs-path-core`,
`test-harness-core`,
`toml-edit-core` and `watch-restart-cli` have no `private: true`,
following the direction recorded in `doc/decision/npm-publishing.md` from commit `63681a4bae`.
The issue's manifest graph audit was a reader's observation,
not a failed publish run.
Nothing a user meets is lost while it stays because the edges are closed.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 339

It still holds.
The package names changed,
but the cycle remains between `config-rolldown`,
`test-harness-core`,
`numeric-format-core` and `or-throw-core`:
`config-rolldown` dev-depends on `test-harness-core`;
`test-harness-core` dev-depends on `config-rolldown` and runtime-depends on `numeric-format-core`;
`numeric-format-core` runtime-depends on `or-throw-core` and dev-depends on `config-rolldown` and `test-harness-core`;
`or-throw-core` dev-depends on both.
A real frozen install in the issue emitted the cyclic workspace warning.
While it stays,
installs warn and topological build tooling needs special handling,
work and time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 340

It still holds.
`pnpm-lock.yaml` shows `@earendil-works/pi-coding-agent@1.10.0` has no `marked` edge while `@earendil-works/pi-tui@1.10.0` still depends on `marked@18.0.11`;
`pnpm-workspace.yaml` still carries the `pi-coding-agent>marked` selector and the other no-op `pi-ai` and `pi-tui` selectors.
The issue's frozen-install graph check was a real measurement and the present lockfile repeats it.
While it stays,
the `marked` policy is not enforced and stale overrides misdescribe the graph,
work and time rather than anything a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 362

It no longer holds.
`pnpm-workspace.yaml` still lists `remark-mdx` and `remark-parse` but both are now direct dependencies of `package/translation-repair/document-structure/package.json`,
so they are not dead catalog entries;
`remark-rehype` has left the catalog.
The issue's `catalog-tighten` classification was a real tool run.
Nothing a user meets is lost while it stays because the dead entries are gone or live.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 368

It no longer holds as a feature gap.
`package/file-enforcer/core-rust/src/kind_mirror.rs` implements a `mirror` rule that owns a target directory,
lists drift in `check` and removes unrelated entries in `write`;
`file-enforcer.config.jsonc` applies it to `.agents/skills` into `.claude/skills` and `.factory/skills`.
The issue described a plan from the removed inline task,
not a run.
One remnant remains:
`doc/planning/choosing-technology-skill.md` still describes `verify:skill-mirrors`.
Nothing a user meets is lost while it stays because the feature landed.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 372

It still holds.
The repository still denies `clippy::implicit_return` fleetwide through the file-enforcer Cargo lint block while recent commits continue migrating crates to explicit returns,
for example `76fced71dd` and `68c1a55acc` on `git-policy-cli`.
Real Clippy and CI runs in the issue emitted the missing-return diagnostics.
While it stays,
contributors meet Clippy failures and migration work,
time spent on a coding-convention gate rather than a wrong result a user meets.
None of the three later changes touches it.
Issue 469 states the related documentation and enforcement policy,
but not the same request.

### Issue 391

It still holds.
Neither `AGENTS.md` nor `doc/agent/` carries a model-class escalation policy or a `subagent-orchestration.md`;
the issue remains a decision request.
The 2026-07-17 comments are field observations from real sessions,
but the state is an unrecorded policy,
a plan.
While it stays,
an orchestrator rediscoveres the escalation and synchronous-command lessons,
time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 397

It still holds,
though two later changes overtook parts of it.
The review at `doc/audit/issue-397-checkout-relocation-review-2026-11-10.md` lists five owner decisions still open,
and no `checkout:copy`,
`checkout:audit` or `checkout:activate` task exists.
The measured Btrfs copy was a real run;
the ZFS move of 2026-12-13 ended the Btrfs filesystem and `/var/home` paths it measured,
and the split of the Git wrapper crate moved every source file,
including the `worktree_copying` owner the review names.
While it stays,
four copies and relocated checkouts can silently read from or mutate the source repository,
a wrong result a user meets,
plus work on the relocation design.
The ZFS move and the split changed its premises as noted;
no other issue in this list says the same.

### Issue 398

It still holds.
The three formats remain split between sidecar conformance packages (`package/css/core-edit.conformance` and `package/jsonc-edit/core-ts.conformance`) and an in-package conformance corpus (`package/toml-edit/core/src/conformance`),
with no idiom document in the tree.
The issue is a reader's observation and a design decision,
not a run.
While it stays,
parser packages follow three conventions and authors decide anew,
time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 401

It still holds.
The learning Rust pages still carry the compact canonical CSS,
dprint still owns them with no exclusion,
and `doc/planning/learning-rust-formatting-boundary.md` still records its status as a proposal,
not an accepted decision.
The Stylelint removal of 2026-10-04 mooted two later migration items but not the formatting conflict.
Real dprint and Stylelint runs in the issue met it.
While it stays,
contributors meet a formatting-versus-contract conflict on teaching pages,
time.
None of the three later changes touches it.
Issue 402 records a separate defect found while measuring this one;
it is not the same request.

### Issue 402

It still holds.
Four of the five learning Rust pages lack `<meta name="color-scheme" content="light dark">`;
only `reference/aquascope-decoder.html` has it.
A real Chromium measurement in the issue met it.
While it stays,
a dark-theme user meets near-black links on a dark background,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same;
issue 401 mentions it as a separate finding.

### Issue 403

It still holds in the redesigned player.
The issue's named `controlRow` and `trackPager` are gone;
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerContent.kt` now draws a `Column` whose scrolling `trackListPane` uses a `LazyColumn` while `transportDeck` stays fixed beneath it.
The issue's reproduction and recording are a real device run.
While it stays,
a narrow-portrait user meets a fixed control deck taking browsing space,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 409

It still holds.
`package/pi-plugin/advisor/README.md` says preference ranking is not configurable here,
and the advisor source has a serial candidate order but no session health,
consecutive-failure count,
latency record or class-specific cooldown (`operation-candidates.ts` and `advisor-selection.ts` only rank candidates).
The long-session provider failure behind it was a real observation.
While it stays,
defaults pick by configured order without learning from failures,
causing avoidable waits and fallbacks,
time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 410

It still holds in part.
`maxContextCharsForAdvisorModel` now derives a budget from the selected model and `evidence-size-retry.ts` shrinks at the first refusal,
the order amended on 2026-12-01,
but no exact tokenizer adapter exists in `package/agent-harness-shared/advisor/src` and the remaining criteria for calibrated token estimates and reported tokenizer source are unmet.
The Qwen payload measurement was a real run.
While it stays,
Advisor may still misestimate large contexts and omit evidence it could have kept,
a wrong result a user meets when a review is shortened.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 411

It no longer holds.
`package/agent-harness-shared/advisor/src/operation-progress.ts` renders bounded progress from the attempt ledger with model,
ordinal,
state,
context size,
reasoning,
recovery and start reason,
elapsed time and remaining deadline;
`package/pi-plugin/advisor/src/rendering.ts` and `verify-host-progress.ts` render it and verify it against a real host run.
Commit `b5f5360dc3` and its neighbours landed the work.
The original waits were a real observation.
Nothing a user meets is lost while it stays because the progress rendering exists.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 412

It no longer holds.
`provider-transient-retry.ts` implements one bounded provider-native retry for classified transient transport,
408,
409,
429 and 5xx failures with the operation deadline;
`advisor-completion.ts` and `no-text-recovery.unit.test.ts` implement the single lower-reasoning retry for a no-text answer;
`evidence-size-retry.ts` shrinks at the first size refusal as amended on 2026-12-01.
The Spark,
Luna and Qwen failures were real runs.
Commit `b5f5360dc3` (2026-11-30) landed the recovery set.
Nothing a user meets is lost while it stays because the recoveries are present.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 423

It still holds.
`package/config/oxlint/src/rule/restriction.ts` still sets `no-readonly-parameter-mutations`,
`no-opaque-parameter-effects` and `no-invalid-parameter-effect-contracts` to `off`.
The issue's comments record real measurement runs of the extracted rules.
While it stays,
the stronger effect rules enforce nothing and semantic regressions pass lint,
nothing a user meets directly,
with migration time deferred.
None of the three later changes touches it.
Issue 427 records the analyzer defects blocking it and issue 453 the session remainder;
they are related but not the same request.

### Issue 425

It still holds.
`AGENTS.md` keeps `ASK` and `QGR` without the clarification or #424 example the issue asks for,
and the request remains a decision about where a gap belongs.
The issue comes from a real grilling session.
While it stays,
contributors meet ambiguous guidance about asking implementation-detail questions,
time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 426

It no longer holds.
`package/translation-repair/artifact-pool/src/corpus-run/artifact-generation.ts` and `artifact-eligible.ts` now read each artifact's recorded pipeline digest and tip,
group the pool by generation,
ask Git ancestry per commit and refuse a mixed pool by default;
`slice-cache/src/corpus-run/pass-generation-guard.ts` uses the census.
The issue's pass13 pool of 21 entries across three tips was a real measurement.
Nothing a user meets is lost while it stays because readers now filter and refuse.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 427

It still holds.
Observer-return retention is still recorded as opacity on the receiver in `effect-element-application.ts` (`rows.map(row => row)`),
`flat` still lacks collection-specific guidance,
and the handover `doc/handover/prefer-readonly-parameter-types-issue-review.md` still directs the next implementation step to separate retention from unresolved-call opacity.
The issue's three-finding reproduction and cold and warm sweep were real runs.
While it stays,
authors meet misleading unnamed-call opacity diagnostics and work around them,
time.
None of the three later changes touches it.
Issue 453 tracks the remaining checklist and issue 423 the severity rollout;
they are related,
not duplicates.

### Issue 432

It still holds.
`package/translation-repair/artifact/src/displacement-class.ts` still computes a document or corpus-reference baseline with `documentBaseline`,
not leave-one-pair-out;
the relative `HIGH_FACTOR` gate,
exclusive classes and raw-length sizes remain as filed.
The issue's second review and measurements were real.
While it stays,
the classifier can miss relocations and report exclusive classes or markup as translation,
a wrong result a user meets in any decision based on its counts.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 441

It still holds.
`package/oxlint-plugin/prefer-readonly-parameter-type/src/prefer-readonly-parameter-types/typescript-sync-adapter.ts` still computes `deletedFiles` only from the immediately previous active source,
and retains every source overlay.
The comment's reproduction was a real probe.
While it stays,
a longer-lived host or editor integration can keep resolving a deleted file with stale text,
a wrong result a user meets in that host.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 444

It no longer holds for the reported provider hang.
`openai-codex/gpt-5.6-sol` answered later reviews,
including the independent review recorded in `doc/handover/pi-advisor-answer-substitution.md`,
created 2026-08-25,
a week after the reported hang.
The three timeouts and the smoke test were real runs.
The remaining request for a dispatch line and a default deadline in `pi --print` was not checked here because no installed Pi source or node_modules is present in the read-only checkout;
if that half is still wanted,
it is a separate upstream request.
Nothing a user meets is lost while it stays because the provider recovered.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 445

It still holds in the main.
The music-player extraction has not happened and the plan is still present,
`prepare` still auto-runs the Android and Playwright toolchains,
and the owner decisions on validation profiles,
lifecycle categories and README inventory remain open.
A scoped pull-request and push gate did land as `.github/workflows/push-checks.yml` with selection of changed checks,
which narrows one recommendation without settling the rest.
The issue is a scale audit,
a reader's measurement,
updated by a real re-measurement in the comment.
While it stays,
contributors meet an undifferentiated workflow and heavy preparation,
work and time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 446

It still holds.
The rationale for having no root Cargo workspace still lives in `.out-of-scope/cargo-workspace.md`;
`doc/decision/rust-dependency-catalog.md` acknowledges every crate is its own workspace root and complements that file rather than promoting its profile and Podman rationale into `doc/decision/`,
and no check rejects a root `Cargo.toml`.
The issue is a documentation plan,
not a run.
While it stays,
agents and contributors read the rationale in an out-of-scope note and stale paths remain in links,
time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 447

It no longer holds.
`package/cli/markdown-lint` and the other linter packages were deleted on 2026-10-06 in commit `5bc05682ec` (`chore(*): delete the five linter packages monochromatic-lint replaces`),
and the tree no longer has `satteri`,
so the bundled napi loader defect has no subject.
The issue's import failure was a real run.
Nothing a user meets is lost while it stays because the affected packages are gone.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 448

It still holds.
No `doc/agent/worktree-artifacts.md`,
`AGENTS.md` pointer or package documentation states the fresh-worktree ignored-artifact reuse rule;
the issue remains a placement decision.
The incident was a real user-reported worktree run.
While it stays,
agents rebuild a compatible ignored executable instead of copying it,
time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 449

It still holds.
No CI-scoped agent document,
troubleshooting section or configuration carries the CI trigger-frequency guidance,
and `FQV` is still absent from `AGENTS.md`;
the decision remains open.
The issue is a design record,
a plan.
While it stays,
trigger-frequency mistakes recur during workflow work,
time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 451

It still holds.
`doc/handover/prefer-readonly-parameter-types-issue-review.md` still says issue 451 tracks where its maintenance pointer belongs;
no `doc/handover/README.md`,
package README pointer or issue-tracker pointer exists.
The issue is a placement decision.
While it stays,
agents changing the rule or its issues miss the living handover,
time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 452

It still holds.
The no-budget behavior landed in `3ef6fed29`,
but no package README,
`DECISIONS.md` or TSDoc carries the canonical no-character-budget and no-path-count-budget contract,
and `AGENTS.md` is unchanged.
The issue is a placement decision,
the behavior having been verified in a real test run.
While it stays,
a later implementation can reintroduce a path budget,
a wrong result a user could meet in diagnostics,
plus time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 453

It still holds.
Its checklist remains open:
observer-return retention is conflated with opacity under issue 427,
the three extracted rules are still off under issue 423,
`flat` guidance and the workspace fingerprint remain undone,
issue 441 still owns the semantic filesystem track,
and issues 451 and 452 await placement decisions.
The issue records a real session's landed commits and deliberate remainder.
While it stays,
the deferred ergonomic and rollout work stays deferred,
time.
None of the three later changes touches it.
Issue 455 mentions it as an existing canonical work item;
it is a remainder tracker,
not a duplicate.

### Issue 455

It still holds.
The policy umbrella remains open:
the extracted rules are still off,
`no-arrow-function`,
`no-variable-function-expression`,
callback-reference and Promise-chain bans are still configured,
`no-switch` still bans the construct `switch-exhaustiveness-check` would check,
and the exception-first and sentinel-first error model is still only scattered across policy.
The issue includes a real full lint run's 5,298 diagnostics.
While it stays,
contributors pay syntax migration cost while semantic guarantees remain incomplete,
time.
None of the three later changes touches it.
It is the parent umbrella of issues 458,
459,
461,
462,
463,
464,
465,
466,
467 and 468,
not a duplicate of any one of them.

### Issue 458

It still holds.
No published inventory or seven-category taxonomy of functional-programming-adjacent Oxlint rules and overrides exists;
the searches over `doc/` and `package/config/oxlint` find only this issue's own text and the depot audit copies.
The issue is an audit task,
a plan.
While it stays,
the policy classification that issues 459,
464 and 465 depend on remains undone,
time.
None of the three later changes touches it.
No other issue in this list says the same;
issue 455 names it as a child.

### Issue 459

It still holds.
No repository decision defines owned functional semantics,
the boundary profiles or the local-mutation escape rule the issue asks for;
no `doc/decision` file carries those terms.
The issue is a policy decision,
a plan.
While it stays,
the ownership and effect boundary is implicit across prose and rules,
time and ambiguity for contributors.
None of the three later changes touches it.
No other issue in this list says the same;
issue 455 names it as a child.

### Issue 461

It still holds.
`no-switch` remains enabled and no canonical checked exhaustive-union mechanism is recorded;
the issue's decision is open.
The issue is a policy decision,
a plan.
While it stays,
a new union member can lack a handler without a check failing,
a wrong result a user meets through missed states.
None of the three later changes touches it.
No other issue in this list says the same;
issue 455 names it as a child.

### Issue 462

It still holds.
The differential measurement of `eslint/no-param-reassign` against the semantic mutation rule has not been run and no decision is recorded;
the measurement depends on the rules still being off under issue 423.
The issue is a plan and an audit method.
While it stays,
the owner of parameter-mutation diagnostics is unresolved,
work and time.
None of the three later changes touches it.
No other issue in this list says the same;
issue 455 names it as a child.

### Issue 463

It still holds.
The `.then()`,
`.catch()` and `.finally()` restrictions remain configured,
and no evidence-based ruling on each separated from `AGENTS.md` rule `PP1` is recorded.
The issue is a decision task,
a plan.
While it stays,
the repository keeps a syntax restriction justified by readability rather than a measured defect,
time.
None of the three later changes touches it.
No other issue in this list says the same;
issue 455 names it as a child.

### Issue 464

It still holds.
No measurement of the seven mutable-identity escape cases and four accepted controls,
and no decision on where escape enforcement would live,
is recorded.
The issue is a design and measurement plan.
While it stays,
locally created mutable identity can escape an ownership-known boundary without a diagnostic,
a wrong result a user meets through later mutation.
None of the three later changes touches it.
No other issue in this list says the same;
issue 455 names it as a child.

### Issue 465

It still holds.
`package/config/oxlint/src/overrides.ts` still relaxes broad file scopes,
and no guarantee-specific rationale or accept/reject fixture pair per override boundary is recorded.
The issue is an audit plan.
While it stays,
tests and declarations can hide semantic violations,
a wrong result a user could meet from code that passed lint,
plus time.
None of the three later changes touches it.
No other issue in this list says the same;
issue 455 names it as a child.

### Issue 466

It still holds.
No repository decision assigns error and absence representations by boundary;
`AGENTS.md` rule `PP4` remains a blanket throw policy and generic `Option`,
`Maybe` and `Result` wrappers remain rejected.
The issue is a policy decision,
a plan.
While it stays,
expected recoverable outcomes and async cancellation keep one throw channel,
time and design ambiguity.
None of the three later changes touches it.
No other issue in this list says the same;
issue 455 names it as a child.

### Issue 467

It still holds.
`no-arrow-function`,
`no-variable-function-expression` and `no-array-callback-reference` remain configured without a recorded ruling on each,
and no positive controls for claimed stack or arity defects are recorded.
The issue is an audit plan.
While it stays,
contributors rewrite safe syntax without a measured defect behind the ban,
time.
None of the three later changes touches it.
No other issue in this list says the same;
issue 455 names it as a child.

### Issue 468

It still holds.
No document defines the semantic lint fingerprint protocol and category ratchets the issue asks for;
the issue is a plan that reuses issue 423's fingerprint concepts.
While it stays,
semantic severity changes lack one reproducible baseline and ratchet protocol,
work and time.
None of the three later changes touches it.
No other issue in this list says the same;
issue 455 names it as a child.

### Issue 469

It still holds.
Root `clippy.toml` bans `Result::unwrap` and the file-enforcer Cargo lint block enforces `implicit_return` and `disallowed_methods` in every crate,
but no canonical agent-facing guidance states the explicit-return and unwrap policy;
the only material is a troubleshooting note.
The issue is a documentation and enforcement plan,
based on observing the existing configuration.
While it stays,
a new crate or contributor relies on enforcement surprises,
time.
None of the three later changes touches it.
Issue 372 covers the migration to explicit returns,
not the policy documentation;
not a duplicate.

### Issue 470

It still holds.
`doc/planning/pi-resource-limited-execution.md` exists,
but `package/pi-plugin/resource-limit` is absent and no Pi session or command cgroup limits are implemented.
The issue is a confirmed design,
a plan.
While it stays,
Pi sessions and commands run without the planned cgroup and descriptor caps,
a risk to the host rather than a wrong result a user meets today.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 479

It no longer holds.
All three open robustness items shipped,
the verification campaign landed in `package/logger/core.fuzz` and `doc/decision/logger-fuzzing.md`,
and `package/logger/core/bulletproofing.plan.md` says nothing remains on this track apart from mutation testing,
which it names as the deferred follow-up recorded in issue 497.
The issue's comments report real runs for each item and campaign.
Nothing a user meets is lost while it stays because the track is complete.
None of the three later changes touches it.
Issue 497 carries the deferred mutation-testing follow-up;
not the same request.

### Issue 487

It still holds.
`AGENTS.md` has no rule requiring a check of `.out-of-scope/` and `doc/decision/` before proposing a direction;
the 2026-09-06 grilling incident is a real session finding.
While it stays,
an agent can re-propose a rejected direction such as TypeScript project references,
time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 490

It still holds.
No workflow runs `attw` against the packed tarball;
`.github/workflows/npm-release.yml` packs and publishes without that gate,
and the tree has no `@arethetypeswrong/cli` reference.
The issue is a plan from a hand verification,
not a failed publish run.
While it stays,
a wrong `types` condition or missing file can reach a consumer,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 491

It still holds.
`AGENTS.md` has no rule about LFS Worker URLs in Markdown,
and the decision whether to add one is open.
The issue is a decision request from the #476 design;
no failure run is recorded.
While it stays,
authoring guidance and the post-push check have no prompt in agent instructions,
time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 494

It still holds.
The child rejection fixture `package/test-harness/core/src/rejection-fixture-scenario.ts` still imports `../dist/final/neutral/index.mjs` directly rather than the public package export,
and `rejection-lifecycle.unit.test.ts` exercises the child scenarios.
The issue's isolated child comparisons were real runs.
While it stays,
a stale Node artifact can miss the diagnostic and a consumer meets a silent failure,
a wrong result a user meets,
plus verification work.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 497

It still holds.
`package/mutation-test/cli` now exists as a container-native mutation tester,
but neither `package/logger/core.fuzz` nor `package/toml-edit/core.fuzz` runs mutation testing,
and the toml-edit handover still calls it the intended follow-up.
The issue is a plan with open tool,
scope and baseline questions.
While it stays,
oracle strength rests on hand guard-failure proofs,
work and time rather than a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 503

It still holds.
`package/fs-path/core/src/node.ts` still exports `ensureDir`,
`ensureFile`,
`ensurePath`,
`emptyDir`,
`emptyFile`,
`emptyPath` and `removeEmptyFilesInDir`,
and the owner decision on deleting or redesigning them is open.
The issue's survey was a reader's measurement over the tree.
While it stays,
the published package carries an unused family and its duplicated heuristics,
work and time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 504

It still holds.
`package/test-harness/core-diagnostic/src/format-error.ts` still dynamically imports `findRootCached` with `MISE_MONOREPO` from `@monochromatic-dev/fs-path-core/ts`,
and its comment still accepts the module-test and fs-path cycle.
The issue's architecture review was a reader's observation.
While it stays,
module-test keeps an fs-path dependency and inlines it,
work and time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 505

It still holds.
The root entry `package/fs-path/core/src/index.ts` still exports `dirname`,
`join`,
`resolve`,
`normalize`,
`isAbsolute` and `sep`,
and `DECISIONS.md` still records the normalize decision the issue asks to revisit.
The issue is a review proposal awaiting the owner's veto,
not a run.
While it stays,
speculative public path operations stay part of the API surface,
work and time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 508

It still holds.
`AGENTS.md` still has no rule that design acceptance authorizes only recording decisions and continuing design;
the closest rules (`VRB`,
`DRR`,
`AUT`,
`YSC`) do not state that boundary.
The issue's incident was a real session in which production Android code was changed and reverted.
While it stays,
an accepted mockup can be read as authority for implementation,
time and reverted work.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 519

It still holds.
`package/test-harness/core-expect/src/expect.ts` still returns the caught rejection value from an async `getRejection`,
which sends a Promise object or revoked proxy through Promise resolution before a matcher compares it.
The issue's consumer probe was a real run on the built package.
While it stays,
a user meets a different rejection value or a TypeError from identity matchers,
a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 546

It still holds.
The prepared xot issue is still a draft in `doc/troubleshooting/xml-attribute-whitespace-serialization.md`,
with no recorded filing URL,
and the task awaits the owner's reproduction and filing.
The underlying defect and prototype were verified in the preparation work;
the issue itself is an owner action plan.
While it stays,
upstream xot keeps changing attribute values on round trips,
time and a bug left upstream rather than a wrong result a user of this repository meets today.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 547

It still holds.
The prepared xml-rs comment is still a draft in the same document,
with no posted URL recorded,
and the task awaits the owner rereading the thread and posting.
The issue is an owner action plan built from a verified prototype.
While it stays,
upstream keeps writing raw tabs that readers normalize to spaces,
time and a bug left upstream.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 548

It still holds.
The prepared json-five issue is still a draft in `doc/troubleshooting/json-five-unterminated-block-comment.md`,
with no filed URL recorded.
The prototype was verified in preparation;
the task is an owner action plan.
While it stays,
upstream keeps dropping the closing slash and panicking on multibyte `//` comments,
time and a bug left upstream.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 549

It still holds.
The prepared jsonc-parser issue is still a draft in `doc/troubleshooting/jsonc-parser-json5-defaults.md`,
with no filed URL recorded.
The prototype was verified in preparation;
the task is an owner action plan.
While it stays,
upstream keeps ignoring `allow_comments: false` in the CST parser,
time and a bug left upstream.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 550

It still holds.
The prepared hcl-edit comment-loss issue is still a draft in `doc/troubleshooting/hcl-edit-binary-operator-decor.md`,
with no filed URL recorded.
The prototype was verified in preparation;
the task is an owner action plan.
While it stays,
upstream keeps losing comments and newlines around binary operators,
time and a bug left upstream.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 551

It still holds.
The prepared hcl-edit indented-heredoc issue is still a draft in `doc/troubleshooting/hcl-edit-heredoc-dedent.md`,
with no filed URL recorded.
The prototype was verified in preparation;
the task is an owner action plan.
While it stays,
upstream keeps changing the value of indented heredocs with mid-line interpolation,
time and a bug left upstream.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 552

It still holds.
The prepared hcl-rs evaluator issue is still a draft in `doc/troubleshooting/hcl-rs-eval-arithmetic-and-iteration-order.md`,
with no filed URL recorded.
The prototype was verified in preparation;
the task is an owner action plan.
While it stays,
upstream keeps panicking on `% 0`,
wrapping on overflow and iterating objects in insertion order,
time and a bug left upstream.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 554

It still holds for its last item.
The README exec-form examples and the unexported `data/packages.ts` import were fixed or worked around in `f4821ffb9` and later edits,
but `package/oxlint-plugin/prefer-readonly-parameter-type/src/workspace-source-effect.unit.test.ts` still locates functions with `SOURCE.indexOf('function ${functionName}')`.
The issue came from a reader's observation while designing meow.
While it stays,
a rename in the fixture subject can silently weaken the test,
time and a false green.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 555

It still holds in two of its three parts.
Root `mise run test` now runs `test:packages` after the root suites,
closing the skipped-packages part,
but all three named watch tasks still use `mise watch ... -- node src/index.ts` (`package/kwin/key-helper/mise.toml`,
`package/hall-monitor/daemon/mise.toml`,
`package/rss/app/mise.toml`),
and `mise.toml` still cites `doc/handover/lint-fix-2026-06.md` for a glob observation that file does not contain.
The issue was a reader's study and re-verification,
not a run.
While it stays,
watch tasks may misbehave and a comment points at nonexistent evidence,
time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 557

It still holds.
The prepared pnpm issue and patch are still in `doc/troubleshooting/pnpm-update-no-save-strict-release-age.md` and its `.patch` file,
with no filed URL recorded;
the task awaits the owner's duplicate search and posting.
The patch was verified in a real test run in preparation.
While it stays,
upstream's error keeps omitting the immature picks,
time and a diagnostic left unfixed upstream.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 558

It still holds.
No evaluation of Laya or measurement of auto-mode judge volume,
spend,
retries and latency is recorded,
and the auto-mode package remains at `package/pi-plugin/auto-mode`.
The issue is an evaluation plan.
While it stays,
the possible judge cost and latency saving is not measured,
time and decision cost.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 562

It still holds.
The files the issue names,
including many `package/music-player/design/**/*.dc.html` pages and `package/config/pnpr/compose.yaml`,
remain,
and the root `dprint.json` has no exclusions for them;
the 2026-10-08 comment re-measured the failure in a real lint run.
No record shows the root dprint task passing over these families.
While it stays,
lint:dprint fails and blocks unrelated formatting verification,
time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 566

It still holds.
No configured checker validates `AGENTS.md` rule tags,
uniqueness across `AGENTS.md`,
skills and package docs,
or the RLM word and character limits;
`package/linter/monochromatic-lint` has no such rule and the file-enforcer rules handle generated outputs and Cargo keys only.
The issue cites a real audit that found `VRB` and `CPN` over the limit.
While it stays,
rule drift can land unnoticed,
time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 567

It still holds.
The prepared oxc comment is still a draft in `doc/troubleshooting/oxlint-spread-autofix.md`,
with no posted URL;
the 2026-11-10 comment reproduced the spread rewrites on the pinned oxlint 1.92.0 in a real run.
The task is an owner action plan because the upstream policy requires a human to verify and post.
While it stays,
the upstream fix is delayed,
time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 568

It still holds.
The prepared oxc prefer-spread issue is still a draft in the same document,
with no filed URL;
the 2026-11-10 comment reproduced both rewrites on oxlint 1.92.0 in a real run.
The task is an owner action plan.
While it stays,
upstream keeps turning typed-array and string copies into spreads,
time and a bug left upstream.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 569

It still holds.
The prepared oxc JS-plugin globals issue is still a draft in `doc/troubleshooting/oxlint-js-plugin-global-reference-env.md`,
with no filed URL;
the 2026-11-10 comment reproduced the `Array` and `Object` false negatives on oxlint 1.92.0 in a real run.
The task is an owner action plan.
While it stays,
upstream plugin authors keep getting wrong global answers,
time and a bug left upstream.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 570

It still holds.
`package/config/oxlint/rolldown.node.config.ts` still bundles `@monochromatic-dev/**` through `nodeExternal` with no failure on an unresolved always-bundle specifier,
and no wrapper guidance covers `ERR_MODULE_NOT_FOUND` from a stale plugin bundle.
The issue was observed in a real run on the `translation-repair-rebased` branch.
While it stays,
a build before install can leave every lint run unable to load the config while reporting no findings,
a wrong result a developer relies on as a clean lint.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 572

It still holds.
`AGENTS.md` has no `RSK`,
`VRD`,
`OMI` or `CKC` rule and `PXQ` still carries its earlier wording without the proposed tightening;
the issue remains a decision request with real session and Depot trial evidence.
While it stays,
plans omit verification depth and agents present obvious work as extra scope,
time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 574

It no longer holds as a feature gap.
The Git wrapper ships the optional `name-description` policy with finding code `non-descriptive-name`:
`package/git-policy/cli/README.md` documents its thresholds and `policy_name_description.rs` and its tests implement it.
This repository's `monochromatic-git-policy-cli.config.jsonc` does not list the policy yet,
so the check is available but not enabled here.
The issue was a real branch-naming incident followed by an owner decision.
Nothing a user meets is lost while it stays because the policy exists;
enabling it in the repository config is the remaining step.
The split of the Git wrapper crate moved the policy's source files but did not overtake it.
No other issue in this list says the same.

### Issue 575

It still holds for its two open items.
`invokesMutatingGitThroughRealGitPath` is implemented in `shell-command-analyzer` and wired into the Claude Code and Pi guardrails,
but no explicit logged escape hatch exists and nothing in the guardrails checks `HOME`,
`GIT_CONFIG_GLOBAL`,
`GIT_CONFIG_NOSYSTEM`,
`GIT_AUTHOR_*` or `GIT_COMMITTER_*` overrides.
The two incidents were real runs that bypassed policy and landed an unsigned misattributed commit.
While it stays,
a deliberate or accidental bypass can skip commit policies again,
a wrong result a user meets in repository history,
plus time.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 578

It still holds.
`package/config/oxlint/src/rule/restriction.ts` still sets `eslint/no-unused-vars` to `off` with the work-in-progress rationale,
and `package/config/typescript/tsconfig.options.json` still sets `noUnusedLocals` to `false`.
The issue's parser census in `translation-repair` was a real measurement that found 41 unreferenced import bindings.
While it stays,
dead imports accumulate silently,
work and time rather than a wrong result a user meets.
None of the three later changes touches it.
No other issue in this list says the same.

### Issue 579

It no longer holds.
`AGENTS.md` rule `1CB` was retired on 2026-11-23 in commit `70312d05ad` (`docs(AGENTS.md): retire 1CB, the limit of three chained steps per shell call, on the owner's word that agents cannot follow it`),
so the rule this guardrail was to enforce no longer exists and the guardrail still has no such Bash check.
The 22,058-call scan in the issue was a real measurement.
Nothing a user meets is lost while it stays because the rule is gone.
None of the three later changes touches it.
No other issue in this list says the same.
