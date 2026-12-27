# @monochromatic-dev/pi-plugin-auto-mode

> **Paused** since 2026-12-26.
> It is out of the workspace and gets no work until the owner brings it back.
> [What paused means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#paused).

## Pi dependency trust

PJR:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

## Rebuild status

Implementation is stopped while the [ground-up plan](doc/planning/ground-up-rebuild.md) is reviewed.
The [working understanding](doc/planning/rebuild-understanding.md) records accepted meanings,
verified behavior,
rejected assumptions,
and unresolved design boundaries.
The [complete question inventory](doc/planning/rebuild-question-inventory.md) lists current choices and dependencies.
Every tool invocation is judged individually,
including calls emitted in parallel.
`codemode` is one invocation:
its body is assessed as a whole without separate inner approvals or review budgets.
The replacement will be a TypeScript plugin using Pi's public API.
Maintaining or copying Pi internals,
duplicating existing Pi functionality,
and private APIs are prohibited.
Unsupported review behavior must use the least-degrading public fallback,
aiming to preserve the end-user experience entirely and explaining any material remaining limitation.
The user did not approve the old copied/transformed Pi architecture and has removed `bin`,
`native`,
and `dist`.
Native build tasks and the mixed-language TypeScript configuration are retired.
Normal plugin output may recreate `dist`;
it must not contain a rebuilt or transformed Pi distribution.
The remaining native descriptions and source links in this README are historical.
Their source is preserved in Git history:
`ff55ced353` (2026-10-19,
refactor(pi-plugin-auto-mode):
retire unapproved native Pi build) removed it,
so `git show ff55ced353^:package/pi-plugin/auto-mode/native` is the durable copy.
A working copy also sits at `~/temp/agent/pi-auto-mode-before-rebuild-20261019/package/pi-plugin/auto-mode/`
on the machine that made the move;
nothing backs that scratch directory up,
and a reboot or a scratch cleanup discards it.
No replacement plugin is currently available.

## Historical implementation

> Scratch-path note:
> `/tmp/agent` paths in this document are historical.
> Use `~/temp/agent` for current work.

Automatic review of model-initiated Pi tool calls.
The installed native host evaluates the proposed operation against applicable instructions and authorization.
Luna estimates instruction meanings;
code resolves the decision and preserves the original operation through confirmation and execution.

The [architecture and size record](doc/architecture.md) documents the shared prepared-group implementation,
each major responsibility,
verified behavior,
and remaining lint debt.
The last reviewed cleanup measures about 22.9 MB including active output and a verified rollback,
excluding shared dependency symlink targets.
Later verification builds add retained artifacts;
this historical checkpoint is not a current deployment-closure measurement.

## Historical native behavior

The old installed `pi` command used the host described in `native/README.md`
(removed 2026-10-19;
retained in the pre-rebuild worktree named in Rebuild status).
It uses `openai/gpt-6-luna-decisions` through the Gateway Decisions endpoint,
with the adopted `0.60` selected-option probability cutoff and a unique leading meaning.
This threshold is an operating rule,
not a measured accuracy guarantee.

Complete assessments are split into provider requests of at most 200 questions,
with up to three parallel calls per bundle and three sequential bundles per judgment.
Every call shares original cancellation and preparation-inclusive timing.
Fifteen seconds is an advisory performance target;
elapsed time never expires review evidence.
No average USD 0.001 per judgment cost limit applies.
Question identities and complete shared context survive partitioning;
partial answer sets cannot authorize execution.

Assessment concerns execution permission and required consent.
Tool-use,
formatting,
naming,
and workflow conventions remain agent guidance.
Review inputs contain the proposed operation,
readable project policy excerpts,
and the larger of the latest five visible messages or the span from the latest user message.
Pi's hidden prompts,
tool metadata,
and skill catalog remain outside model review.
Assistant thinking and provider signatures are excluded from conversation and proposed-operation inputs.
Bash is parsed locally into command,
argument,
quoting,
control-flow,
redirect,
and expansion structure.
The same projection covers process start commands.
Complete shell source stays local for execution and human confirmation.
Literal arguments and quoted here-document bodies remain data,
including text resembling shell syntax.
Incomplete or unsupported parsed structure routes the original operation to human confirmation.
The historical `native/review-input-verification.md`
(removed 2026-10-19;
retained in the same pre-rebuild worktree) documents request-capture coverage and complete-session replay requirements.
Complete copies of the root policy in visible messages are replaced by a reference to selected excerpts.
Older conversation receipts stay local for provenance.
Each clause question includes the complete proposed operation beside the selected clause.

Initialization and reload consult the persistent rule-relevance cache and send only changed or missing tagged rules,
individually with heading context,
to Luna.
Tagged root rules scoring below `0.60`,
including uncertain rules,
are excluded from operation review.
Complete `AGENTS.md` documents are never sent as policy context.
The original file and source spans remain local for freshness checks.
Relevance estimates grant no execution permission.
Startup classification failure preserves ordinary chat and routes tool calls to scoped confirmation;
without a UI,
execution remains withheld.

Established permission allows the operation automatically.
An established governing prohibition blocks it.
An explicit fresh-confirmation requirement or uncertain clause assessment first reaches a whole-operation
decision-model review using selected policy excerpts,
visible conversation,
and prepared operations.
The same Luna model and `0.60` selected-probability cutoff apply.
Only unresolved or failed automatic paths open the original operation's dialog when a UI is available.
The dialog offers `Allow` and `Stop`.
`Allow` authorizes only that prepared group;
`Stop`,
dismissal,
and a legacy denial response abort the current run.
An unavailable approval channel leaves an uncertain operation blocked.

Manual confirmation cannot override an established prohibition at the strongest known applicable priority.
An unresolved prerequisite estimate is reconsidered by the decision model before manual review.
Last-resort Allow authorizes the original prepared group while retaining the original prerequisite diagnostics;
it does not assert that an external approval was obtained.
Original source,
operation,
authorization,
and cancellation checks remain active.
Recoverable clause-assessment failures try the decision model
within the original cancellation lifetime and transport allowance.
Missing observation evidence,
exhausted automatic review,
and unresolved final decisions fall back to manual approval of the complete prepared operation.
This fallback retains native operation identity,
tool and argument checks,
and cancellation.
It does not create automatic evidence or replace an established policy decision after its dependencies change.
Without a usable approval interface,
execution remains withheld.
The local tagged logs correlate complete assessment inputs and replies with per-clause admission,
source references,
errors,
fallback choices,
and the final verdict.
`test:native:decision-fallback` exercises these paths and verifies reconstructable diagnostic records.
Provider request metadata supplies context and is not independently subject to tool-call approval.

Provider switching,
retries,
navigation,
reload,
and ordinary chat remain owned by Pi.
Prompt and request capture failures are retained for tool review without rejecting the native chat request.
Each tool decision captures the current native branch;
navigation invalidates that decision without retiring later prompts.

Native Shift+Tab bypass executes supported native programs without semantic profile admission.
The fixed virtual-input guard,
original execution ownership,
cancellation,
status,
and audit entries remain active.
With bypass disabled,
automatic review covers direct Bash calls and the inspected program profiles in the native README.

## Why no extension is verified

An unexpected registration is allowed here,
and no `verify:extension` task refuses one,
because Pi loads no extension from this package:
`package.json` names no `pi.extensions` and `src/index.ts` exports nothing while the rebuild is stopped,
so there is no factory whose registrations a fake host could compare.
The task lands with the replacement implementation the rebuild status describes.

## Architecture and maintenance

The package has no installed execution path while the rebuild is stopped.
The superseded extension pipeline and its package extension registration were removed on 2026-10-17.
[Architecture](doc/architecture.md) maps every major retained responsibility to its package-local justification,
callers,
invariants,
alternatives,
and verification tasks.
The [retirement record](doc/retired-extension.md) explains removed behavior and retained native controls.
The [historical extension and migration snapshot](doc/historical-extension-and-migration.md)
preserves the previous README and its durable implementation history.

`src/index.ts` is the package entry and the `./ts` export target.
While the rebuild is stopped it is a documented placeholder that exports nothing,
so the build and the `./ts` subpath stay resolvable;
the replacement implementation supplies the real exports from that entry.

Use package tasks through `pants --no-pantsd export-codegen //package/pi-plugin/auto-mode:<task>`.
The `build` task builds the placeholder entry.
The `lint:types` and `lint:oxlint` tasks cover the package;
no native verification task exists.
The `test:unit` task is declared so every route reaches the package and records the gap loudly:
the placeholder entry exports nothing to test,
so the package stands in the repository-root `unit_test_exempt_packages.json` exemption list with that reason.
Its `test:unit` run passes without executing a file and prints the reason;
a `*.unit.test.ts` file added to the package would make the entry be refused until it is removed.
