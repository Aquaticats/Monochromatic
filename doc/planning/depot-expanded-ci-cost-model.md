# Expanded Depot CI cost and critical-path model

> Depot is not adopted (status of 2026-11-01).
> The owner said on 2026-11-01:
> "Delete .depot as a whole and update relevant docs.
> We've decided to not adopt depot after all."
> This plan is withdrawn and none of it is in force;
> it stays as the record of the Depot evaluation.

The permanent allocation must retain heavy use of GitHub-hosted runners themselves.
GitHub orchestration of Depot-managed workers does not count as GitHub-hosted execution.
The model must compare workload assignments within that accepted hybrid,
rather than optimize toward replacing GitHub's own compute with Depot.

## Purpose and current boundary

Produce the combined provider allocation and cost evidence for the expanded evaluation,
using the approved USD 200 monthly ceiling and Developer baseline.
This note owns normalization work;
it is not an invoice or a declaration that every research lane has been aggregated.
The six-section report must distinguish measured trial intervals from future workload scenarios.

## Independent work items

- Normalize the native CI and GitHub runner included-minute units from current primary wording.
  The platform researcher owns [allowance reconciliation](depot-included-allowance-reconciliation.md).
- Retain separate named build,
  native CI and GitHub Actions entitlements;
  do not assume transferable credits or undocumented mixed-OS debits.
- Aggregate solely owned allocations from source-bound lane receipts.
  Use one row per provider job/attempt,
  with run/workflow/job/source identities,
  requested resource shape,
  started/finished timestamps,
  list-rate arithmetic,
  reservation,
  and source-receipt path.
  Deduplicate a job appearing in more than one report.
- Preserve nominal compute proxies separately from free standard public-repository GitHub compute,
  included allowances,
  actual provider charges and unobserved billable VM lifetime.
- Price combined build cache,
  Depot Cache and Registry storage together using the documented unit and averaging period.
  Logical snapshot size,
  compressed manifest bytes and charged storage remain distinct quantities.
- Count passing Tests results using the applicable included allowance and result rate;
  retain failed/errored/skipped billing treatment from the primary source.
- Construct the proposed task graph from actual owners and prerequisites.
  Shared producer work appears once;
  parallel branches contribute through their critical path,
  not the sum of their elapsed durations.
- After owner and producer reconciliation,
  assemble a coherent immutable experimental graph for the selected expanded CI workload.
  Repeated unchanged inputs and actual final-report completion times are required for any whole-graph speed claim.
  Do not substitute sums of independent research job intervals for that measurement.
- Keep current-source functional profiles distinct from unchanged-input timing cohorts.
  Preserve run-to-run spread before assigning a speed ratio.
- Calculate waiting value using the retained CAD input and dated FX observation.
  Overlapping unfinished intervals count once.
- Produce explicit monthly scenarios with event counts and scope assumptions.
  Historical Scorecard-heavy event volume cannot stand in for the expanded task graph.

## Measured dependency paths

The repeated four-CPU graph has one shared Node build producer,
parallel Node consumer branches,
an independent Rust branch and browser consumers.
The source-bound longest path is shared builds followed by `modules-b` in both GitHub-hosted and
both Depot GitHub samples.
In both corrected-native samples it is shared builds followed by `modules-a`.
The measured node intervals along those paths are 1071.808 and 1072.071 seconds on public GitHub,
356.930 and 369.999 seconds on Depot GitHub,
and 353.253 and 350.930 seconds on corrected native Depot.
The parent elapsed graphs include a separately retained 1.152 to 2.636 seconds of control/dependency gaps.
Rust is not on the longest dependency path in any of these profiles
(exact path arithmetic and original graph sources (removed file `depot-expanded-graph-critical-path-2026-10-18.evidence.json`)).

Those elapsed paths contain source failures and different amounts of budget-limited work.
They identify the measured wait within each profile,
not a complete-CI performance ratio.
Rust caching can shorten its own command without producing the same reduction in the parent graph;
the concurrent CPU allocation also prevents treating sibling improvements as independent additive savings.
The completed shared-build and Rust phase comparisons retain their separate repeated measurements in the
[evaluation report](depot-expanded-ci-evaluation.md).

## Conditional waiting value

The retained waiting input is CAD 8.975/hour.
The dated Bank of Canada observation for 2026-10-16 is CAD 1.4154/USD,
re-fetched from the primary Valet endpoint for this calculation.
That gives USD 6.340963685/hour.
The repeated completed shared-build means differ by 136.9215 seconds for Depot GitHub
and 147.910 seconds for corrected native Depot.
If the human waits throughout that phase,
the respective conditional values are USD 0.24117 and USD 0.26053 per phase
(original dated FX and exact phase inputs (removed file `depot-expanded-graph-conditional-waiting-value-2026-10-18.evidence.json`)).

Actual blocked time is unmeasured;
multiply those values by the fraction of the phase spent waiting.
Unattended overnight execution does not establish human waiting cost.
The calculation counts one shared-build interval and adds no overlapping Rust branch.
Different generated cases,
failed source gates and public GitHub budget stops prevent an equal-completion whole-CI waiting-benefit or ROI claim.

## Lane coordination

Each researcher retains its existing per-campaign admission and measured/reserved ledger.
Before a new profile,
the owning researcher checks that ledger and records finite resources and cleanup margins.
The [frozen allocation baseline](depot-owned-allocation-ledger.md)
and [deduplicated follow-on ledger](depot-owned-allocation-follow-on.md) retain separate source snapshots.
The terminal host,
material,
GNU and debug controls now join the
49-row final snapshot (removed file `depot-owned-allocation-final-2026-10-18.evidence.json`).
All 53 source bodies and 49 timestamp-pointer joins pass exact-integer verification.
Its known provider-window proxy is USD 1.685366666667 before allowances,
with USD 0.015897333333 of separate BuildKit request-window proxy.
The frozen 223-row baseline remains separate and unchanged.
Known nominal intervals,
run-envelope fallbacks and BuildKit request-window proxies retain their different boundaries;
their sum is not a provider invoice.

The parent currently owns runtime/process/VM/PR/service evidence and the final combined model.
The coverage researcher owns browser/E2E,
finite mutation/conformance,
desktop prerequisites,
packed-install consumers and semantic coverage reconciliation.
The Rust researcher owns remaining benchmark,
corpus provenance and privileged-WG controls.
The platform researcher owns public product/source reconciliation,
pricing-unit clarification and actual repository ARM evidence.

## Publication controls

Every allocation row needs a retained source and a stable deduplication key.
Every scenario must state whether included-allowance arithmetic is documented or conditional.
A conservative reservation is not relabeled as an observed charge.
The native-CI-only comparison in the historical hybrid model does not establish all-product dominance.
The finished model feeds the expanded evaluation;
it does not silently replace historical trial inputs or authorize a subscription change.
