# @monochromatic-dev/pi-shared-model-review

Shared structured model-review transport and availability fallback orchestration for Pi plugins.

The package is infrastructure rather than an extension.
It registers no commands,
tools,
renderers,
or lifecycle hooks.
Callers own model selection,
auth resolution,
prompts,
verdict schemas,
and interpretation of valid verdicts.

## Pi dependency trust

PZF:
 Minimize Pi dependencies,
 including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

## Structured attempt

`runStructuredReviewAttempt()` performs one complete reviewer attempt:

- force a caller-named structured-output tool
- collect and validate its arguments
- retry without tools when the model omits the forced tool
- retry direct JSON once more only when the first JSON response is empty
- extract a balanced JSON object from explanatory text
- enforce one timeout across the complete attempt

The caller supplies a `StructuredReviewContract<TVerdict>`,
which carries the tool and its strict parser,
and the direct-JSON retry prompt builder.
Unexpected tools,
malformed JSON,
contract failures,
timeouts,
and auth or provider failures reject the attempt.

A provider that refuses,
throttles,
or aborts a request ends its stream with an `error` event.
Collection turns that event into `StructuredReviewProviderError`,
carrying the provider's `errorMessage` and reported stop reason,
so the caller records one failed candidate and falls back,
instead of retrying a request for text the provider never sent.
A genuinely omitted tool call still reports no tool call with the text the reviewer wrote.

## Availability fallback

`runReviewWithFallback()` runs the initially selected candidate first.
Only an attempt failure activates fallback selection.
The function resolves up to two distinct candidates before either fallback request starts,
runs them concurrently,
and returns the first valid verdict.
A valid denial is a successful verdict and can win the race.
Fallback is availability recovery,
not consensus voting.

`ReviewUnavailableError` reports every attempted candidate
and normalized failure diagnostic
when no candidate returns a valid verdict.

## A provider's refusal for the size of a request

`readProviderSizeRefusal()` reads one terminal provider failure.
It says whether that failure is a refusal for the size of the request,
and which counts the refusal named.
Recognition delegates to pi's own `isContextOverflow`
(`@earendil-works/pi-ai` `dist/utils/overflow.js`),
so this package and pi's own compaction agree on every wording pi learns.
It adds the one wording four runs on this machine met that list misses,
`400 "Context limit exceeded"`
(`package/pi-plugin/rate-limit-fallback/doc/captures.md`,
"Synthetic's size refusal,
quoted form").
That wording is the same one the rate-limit-fallback plugin's `SIZE_REFUSAL_WORDINGS` holds.
No package of this workspace may depend on a Pi plugin,
because loading one registers its provider beside the caller's own transport.
So the wording is duplicated by name at its entry rather than copied silently.

The counts are read whatever the recognition decides,
because which count is a ceiling is the caller's rule.
Only the caller knows how large the request it sent was.
What a caller does with them is the caller's policy.
The goal plugin's policy is to shorten the evidence,
and to ask again.

## Provider dispatch

`dispatchProviderStream()` sends one isolated request through the lazy Pi AI
provider module that the dispatch table records for the selected model's `api`,
and `PROVIDER_STREAMS_BY_API` is that table.
Each key names the API its module implements,
so the table is the only per-provider statement in the package.
An unregistered API fails with a message listing every registered one.

Tests drive the table with fake provider modules,
which keeps the Bedrock and Google entries covered without adding their optional SDKs as dependencies.

## Consumer boundary

Auto-mode uses this package for its structured guard verdict transport.
The repository-owned goal extension uses it for independent completion review.
Neither consumer imports the other plugin's entry point or user-facing policy.
The size-refusal reading is here,
because this package already owns the provider failure a caller meets.
A plugin cannot be a dependency of another plugin.
