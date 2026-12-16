# Confirmation and explicit bypass

Note 2026-12-15T21:20:30-05:00:
this document describes the native implementation retired on 2026-10-19 (`build-lifecycle.md`);
the package has no `native/` directory,
`src/index.ts` is an export-free placeholder,
and `mise.toml` defines no `test:native:*` task.
The historical source paths live in the pre-rebuild worktree named in the README.

## Purpose and callers

`native/contract/integration/native-batch/prepared-group.mjs` retains the exact group for every confirmation.
The policy compiler returns its outcome and currentness checks;
uncertainty and assessment failure reach the same group-owned selector.
`native/contract/integration/action-policy/approval.mjs` captures the current native presentation capabilities.
One operation-scoped capture is shared by automatic review and its manual fallback.
An actual native fixture previously observed two bootstrap calls for one prepared group:
the decision gate and the fallback independently queried the presentation source.
The retained call trace identifies both callers,
and the unchanged unformatted baseline reproduces the same failed single-capture assertion.
The gate now creates one operation review with a shared lazy capture.
Its bootstrap source receives no request,
judgment or policy facts.
Absent and failed captures retain their original result or thrown identity;
fallback cannot silently substitute another view.
Scope disposal releases its stored host and failure and rejects later reads.
The next operation obtains a fresh capture,
including after native context reload.

`test:native:approval-capture` exercises the built scope's host identity,
absence,
falsy thrown values,
fresh operation and closure branches.
`test:native:source-freshness-work` exercises the actual host routing and single-capture assertion.
Its repaired private build passes with 4,627 governing-file opens,
within the existing asserted work bound.
The five built cases also fail under independently rebuilt mutations removing memoization,
losing falsy capture failures,
allowing closed reads,
capturing eagerly or freezing the borrowed host.
Restoring the original implementation and rebuilding passes the complete scope suite.
Native host freshness,
isolation and session actions pass at that checkpoint.

The ordinary approval matrix checks an observable original-tool error reply after Stop,
rather than requiring an exception from the superseded confirmation flow.
Denied,
stopped and cancelled native-context traces each retain the original `program` identifier,
exact Stop text and zero executions.
The cancelled assertion is updated from its separate trace.
The rebuilt complete manual matrix passes,
followed by decision context,
approved dependencies and review retirement.
`native/contract/lifecycle/incumbent-tui-group/approval-presentation.mjs`
verifies the actual selection and recorded verdict.
`src/ask-user.ts` owns the displayed Allow and Stop choice,
headless withholding,
session audit entry,
and approval notification.

This module is necessary because missing automatic evidence does not create permission.
The human must see the original complete operation when deciding whether to allow that operation.
The notification is auxiliary;
its failure does not establish the cause of the automatic-review failure.

## Invariants

Allow applies to the retained exact group after its currentness checks.
Stop,
dismissal,
and absent UI withhold execution.
Historical verdict records remain visible audit data rather than current authorization.
Automatic approval and confirmation of an automatic Ask share the same original-source retention handoff.
The collector then permits append-only,
authenticated event receipts from execution while retaining its governing-source,
tool-input,
runner and cancellation checks.
Confirmation after automatic source capture fails has no captured source set to retain;
its original operation and exact approval checks remain separate.
Established denials cannot reach another generic Allow prompt.
An established review that becomes stale remains withheld.
Source checks used inside an existing compiler operation call its original dependency check directly,
preserving the operation's reentrancy guard.
`src/types.ts` preserves those stored verdict shapes without retaining the obsolete flagger's model and signal types.

The human summary retains original command text so it is reviewable even after parser failure.
It excludes model thinking and signatures.
The provider projection remains separate and contains parsed shell structure.

`src/native-bypass.ts` retains the existing explicit session bypass.
`src/bypass.ts` owns its audit format and visible control state.
The fixed caller-scoped virtual-input guard remains active during bypass.
Removing the obsolete extension entry does not remove native bypass or its fixed guard.

## Alternatives and verification

### Interpreting a low operation score

The 2026-10-19 scoped-commit incident receives scores `approve: 0.56`,
`deny: 0.38`,
`unknown: 0.06`.
The previous unconditional `0.6` floor caused the escalation.
The user replaced it with an uncertainty-dependent rule:
when `unknown < 0.2`,
take the uniquely highest-scored supported action;
when `unknown >= 0.2`,
that action must also score `>= 0.6`.
Ties and unresolved winning labels ask for human review.
The recorded scoped commit therefore qualifies for approval.
Built boundary tests and the original native consumer verify this rule before readiness claims.
Root's subsequent claim that excluding `APG` proves a concrete authorization gap was incorrect.
That rule describes auto-push behavior and does not grant permission;
the captured context includes `PX3`,
which addresses local work and current-repository GitHub mutations.
Policy-text omission alone does not establish a missing authorization or justify changing admission policy.

### Existing fallback alternatives

Reusing old approval by action description would bind permission to an ambiguous description.
Automatically allowing after a transport failure would authorize without evidence.
Blocking confirmation because parsing failed would prevent the human from reviewing the original operation.
The retained interface keeps original data,
scoped confirmation,
and native execution identity together.

`test:confirmation`,
`test:native:approval-context`,
`test:native:decision-fallback`,
and `test:native:bypass` exercise the UI outcome,
fresh context,
fallback routes,
and fixed protection during bypass.

The fallback fixture registers an original asynchronous `tool_execution_update` observer
and emits tracked progress from each proposed tool.
Its automatic and confirmed approvals must both execute every member.
The committed pre-repair `unknown` run executes one member and fails with `1 !== 2`,
while the automatic approval control executes both.
The `allow-stale` and `allow-abort` modes change governing policy or cancel inside the selector
before returning Allow;
neither may execute a member.
This distinguishes ordinary execution receipts from lost approval eligibility.

## Configured-host progress verification

The 2026-10-18 `native-release-EWv4wy` consumer loads the configured extensions,
skills and MCP catalogs,
plus a disposable asynchronous progress observer.
A private project-policy overlay requires fresh confirmation for the complete group.
The primary stream supplies a controlled pair of original Bash calls;
the real Luna service evaluates the actual review requests.
One RPC Allow executes both commands,
and their original updates both reach the observer.

The paired controls change the governing policy before returning Allow,
or abort at the confirmation dialog.
Both controls withhold both members and produce no execution updates for them.
Each case reaches one selector,
receives four successful provider responses,
and closes with exit zero.
Every captured request passes complete-group and original-ID checks,
selected-source checks,
and excluded structured thinking/signature/raw-command checks.
The payload audit detects omitted members and substituted IDs,
and its exclusion detector has positive controls.

Fixtures remain under `${HOME}/temp/agent/pi-configured-progress-*`;
helper scripts and audit receipts remain under `${HOME}/temp/agent/pi-mimo-preparation-failure-20261018`.
The fixture uses Bash for both members;
it does not replace the full original process/Bash replay or final post-lint verification.
Raw stderr remains retained separately from the tool-result assertions.

Task names use `mise run //package/pi-plugin/auto-mode:<task>`.
