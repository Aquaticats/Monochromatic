# A model provider's content filter ends a Pi writer round with `data_inspection_failed`

## Symptom

On 2026-12-21 the Pi run `validate-windows-job-object-win-custody-1`,
a writer round on `--provider=rate-limit-fallback --model=writer`,
ended after 105 turns with `endReason` `model-error` after one attempt.
Its `summary.json` held this `modelError` (the response id cut):

```text
# ~/temp/agent/pi-runs/validate-windows-job-object-win-custody-1/summary.json, field modelError
400 data: {"error":{"code":"data_inspection_failed","param":null,"message":"Input text data may contain inappropriate content.","type":"data_inspection_failed"},"id":"chatcmpl-..."}
```

The round was validating a Windows job-object library in a local Windows guest:
building it,
then starting,
ending and killing process trees through it.
Its evidence file was written but not yet committed when the round ended.

## Root cause

A provider's input inspection refused the request text.
What in the transcript it objected to is not known,
and neither is which member of the virtual writer answered:
the run's `feed.jsonl` names only `"model":"writer"`,
and the error text names no member.

The router returns such a refusal unchanged and ends the request by design.
`package/pi-plugin/rate-limit-fallback/README.md`,
section "Order and refusal policy":

```text
# package/pi-plugin/rate-limit-fallback/README.md
A policy stop follows the same exposure rule,
and only the OpenAI provider can move a request on.
A member registered as provider `openai` whose refusal opens
with `This content was flagged for possible cybersecurity risk`,
and which shows no text,
thinking,
or tool output before it,
moves the request to the next member with the same transcript.
Any other member's content stop ends the request there,
and so does a refusal that merely quotes the sentence or carries it inside a 429 body.
```

and,
for a status that is the request's own fault:

```text
# package/pi-plugin/rate-limit-fallback/README.md
A status a provider documents as the request's own fault is still not one of these:
a 400,
a 401,
a 403,
```

The project's decision of 2026-11-19 covered OpenAI's filter alone (the same section).
The subagent driver retries only transient errors,
so the run ended on this first refusal
(`.claude/skills/pi-as-subagent/SKILL.md`,
"Start a run",
step 6).

## Verification

- `~/temp/agent/pi-runs/validate-windows-job-object-win-custody-1/summary.json`:
  `endReason` `model-error`,
  `modelErrorAttempts` 1,
  `turns` 105.
- The same session,
  resumed in a new run folder as `validate-windows-job-object-win-custody-2` on the same virtual writer,
  ended `idle` after 34 turns
  and committed the evidence as `d718ba879fb`
  ("docs(audit):
  validate win-custody 0.1.7 in Windows guest").
- Not tested:
  whether the same request sent again to the same member is refused again.

## Verified workarounds

Resume the round from its session file in a new run folder
(`.claude/skills/pi-as-subagent/SKILL.md`,
"Start a run",
step 7),
with a note saying the refusal was the provider's answer about the request and not a finding about the work.
Tradeoffs:
the resumed request may reach the same member and be refused again,
and the note adds text the filter also reads.

## What does not work

- Waiting for the driver's own retry:
  it retries only transient errors.
- Expecting the router to ask the next member:
  it does so for no content stop but OpenAI's.

## Open

- The refusal does not name the member that sent it,
  so the run records cannot show whether one member refuses these transcripts again and again.
  Recording it would need the router to name the member in an error it returns unchanged.
- Whether the router should move on after this refusal,
  as it does after OpenAI's filter,
  is a behavior choice the owner has not made.

## Upstream filing decision

No exemption in `.out-of-scope/` names provider content filters (checked 2026-12-21).
Nothing is filed:

1.  Upstream's fault:
    not shown.
    A content filter answered about text this project sent,
    and which provider sent the answer is not recorded.
2.  Can upstream fix it:
    not assessed,
    for the same reason.
3.  Supported use:
    not assessed.
4.  Welcome to contributions:
    not assessed.
5.  Likely to fix:
    not assessed.
6.  Prototyped fix:
    none;
    the filter is not code this project can read.
