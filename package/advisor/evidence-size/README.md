# @monochromatic-dev/advisor-evidence-size

Fitting serialized Advisor evidence to a reviewer's size limit.

The package holds the code `package/advisor/core` and `package/advisor/pi-plugin`
use to keep a review request inside a reviewer's limit:

- `CONTEXT_TRUNCATION_MARKER` from `src/constants.ts`:
  the marker inserted where the middle of serialized context was omitted.
- `truncateContext` from `src/context-truncation.ts`:
  deterministic head-and-tail truncation around that marker.
- `sizeRefusalNumbers` and its `AdvisorSizeRefusalNumbers` and `AdvisorStatedSize`
  types from `src/size-refusal-numbers.ts`:
  reading the limit, sent size, or excess a provider's refusal states.
- `shrinkAdvisorEvidence`, `EVIDENCE_CANNOT_BE_SHORTER`, `ShrinkAdvisorEvidenceOptions`,
  and `ShrunkAdvisorEvidence` from `src/evidence-shrink.ts`:
  shortening refused evidence by the refusal's own numbers or by removing one
  whole middle part of the serialized conversation.

These names and their behavior moved here unchanged on 2026-12-20 from
`package/advisor/core`.
The core imports them back through the `/ts` subpath and re-exports them.
The Pi adapter imports `truncateContext` through the `/ts` subpath directly.

The package imports only `maximumTextCharactersForTokens` from
`@monochromatic-dev/agent-harness-shared-model-selection/ts`,
which imports no Pi module.
The package declares no `@earendil-works` dependency,
so no import path from it reaches a Pi type.

## Tests

- `src/size-refusal-numbers.unit.test.ts` checks every documented refusal shape
  and the refusals that state no size.
- `src/evidence-shrink.unit.test.ts` checks shortening by stated numbers,
  whole-part removal, and the sentinel.
- `src/truncate-context.unit.test.ts` checks head-and-tail truncation and the
  empty-text fallback when the budget cannot hold the marker.

The core's `src/size-handling.characterization.unit.test.ts` pins the same
behavior through the core's public exports before and after the split.

## Validation

```sh
pants --no-pantsd export-codegen //package/advisor/evidence-size:test.unit
pants --no-pantsd export-codegen //package/advisor/evidence-size:lint
```
