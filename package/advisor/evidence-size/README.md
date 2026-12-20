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
  reading the limit, sent size, or excess a provider's refusal states,
  including the Claude Code API refusal shape `Prompt is too long · the request is
  ~751246 tokens (limit 200000) ...`,
  where it reads the request size and the limit, not the conversation size later
  in the sentence;
  the recorded refusal is shape two in
  [`doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt`](../../../doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt),
  and every other provider shape it already read returns the same result.
- `shrinkAdvisorEvidence`, `EVIDENCE_CANNOT_BE_SHORTER`, `ShrinkAdvisorEvidenceOptions`,
  and `ShrunkAdvisorEvidence` from `src/evidence-shrink.ts`:
  shortening refused evidence by the refusal's own numbers or by removing one
  whole middle part of the serialized conversation.
- `fitWholeMessages` and `shrinkWholeMessages` from `src/whole-message-fit.ts`,
  with `WHOLE_MESSAGES_CANNOT_BE_SHORTER` and their option and result types
  from `src/whole-message-fit-result.ts`:
  fitting ordered items to a character room by keeping a prefix and suffix
  of whole items around one omission marker, and leaving out more whole
  items per refusal that names no size.

These names and their behavior moved here unchanged on 2026-12-20 from
`package/advisor/core`, except the whole-message fitting code, which is new
for the Claude Code advisor server and is not called by the Pi advisor.
The core imports them back through the `/ts` subpath and re-exports them.
The Pi adapter imports `truncateContext` through the `/ts` subpath directly.

## Fitting whole messages to a character room

`fitWholeMessages` takes an ordered list of items, each carrying `text`, and a
`maxChars` room; it knows nothing about where the items came from and uses no
session-file parser type. When every item text fits it returns the items
unchanged with `cut: false`. Otherwise it keeps a prefix and a suffix of whole
items around one `kind: 'omission'` marker where the middle was left out. The
marker's text names the number of items and characters left out, and the same
counts are fields on the marker and the result. An item larger than the room is
left out whole rather than split, whether it sits at the head, at the tail, or
in the middle. String content is never inspected, so quotes, newlines, and text
that looks like the marker itself stay ordinary item text.

**Proposal the owner has not decided:** the room is shared between the two ends
by giving each next whole item to whichever end currently holds fewer
characters. The kept prefix and suffix then hold roughly equal character
amounts from the start and the end, and an oversized item at one end does not
spend room the other end can use. A tie goes to the head.

When a refusal names sizes, the character room comes from the functions this
package already has: `sizeRefusalNumbers` reads the refusal, and
`shrinkAdvisorEvidence` turns its numbers and the host estimator into the
smaller `maxChars` budget passed to `fitWholeMessages`. When a refusal names no
size, `shrinkWholeMessages` takes the refused fit and returns one that leaves
out strictly more whole items and occupies fewer characters, expanding the
omitted middle by the larger bordering item (the head one on a tie). It returns
`WHOLE_MESSAGES_CANNOT_BE_SHORTER` once no whole-message cut can be shorter,
ending with the marker alone, or before that when the marker itself cannot fit;
the conversation then cannot be made shorter by whole messages.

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
- `src/whole-message-fit.unit.test.ts` checks fitting and shrinking whole
  messages, oversized items at each position, repeated steps to the sentinel,
  marker counts, and text holding quotes, newlines, and marker-like text.

The core's `src/size-handling.characterization.unit.test.ts` pins the same
behavior through the core's public exports before and after the split.

## Validation

```sh
pants --no-pantsd export-codegen //package/advisor/evidence-size:test.unit
pants --no-pantsd export-codegen //package/advisor/evidence-size:lint
```
