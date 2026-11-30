# Pi's virtual writer ends a run with "There is no eligible writer-pool member" when every member able to take the request is inside a provider's retry window

Written 2026-11-30T08:57:04-05:00 by the session that met it;
unapproved and non-final.
The plugin is this repository's own (`package/pi-plugin/rate-limit-fallback`),
so nothing here is filed with anyone else.

## Symptom

A writer round ends with the end reason `model-error` in its `summary.json`,
and the error's text opens with `There is no eligible writer-pool member:` followed by one clause per member.
The first sighting,
on 2026-11-30 at 08:51:47 (-05:00),
at the round's 398th turn,
with each provider time replaced by how far off it was when the run ended:

```text
There is no eligible writer-pool member: qwen-token-plan-individual/deepseek-v4.1-flash-1017 is held until <18.1 days later>; synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017 was not asked: its window is 524288 tokens and this request is estimated at 537193 tokens; opencode-go/deepseek-v4.1-flash is held until <12 s later>; neuralwatt/deepseek-v4.1-flash-flex is held until <8 s later>.
```

Two members that could have answered were seconds from being asked again,
and the run ended all the same.

## Root cause

A member inside a retry window its provider reported is not asked,
and is not set aside to be asked last either.
`package/pi-plugin/rate-limit-fallback/src/member-admission.ts:147`:

```ts
// package/pi-plugin/rate-limit-fallback/src/member-admission.ts
  if (capacity.retryAt > now) {
    rl.debug(`${id}: ${label} has a provider-reported retry window`,);
    return {
      deferMember: false,
      stop: `${label} is held until ${new Date(capacity.retryAt,).toISOString()}`,
      tooLarge: false,
    };
  }
```

When every member is stopped that way,
or by its window being smaller than the request,
the request asked nobody,
so there is no refusal of its own to hand back,
and the dispatch throws.
`package/pi-plugin/rate-limit-fallback/src/dispatch-request.ts:200`:

```ts
// package/pi-plugin/rate-limit-fallback/src/dispatch-request.ts
  if (unavailable.admissionStops
    .length
    > 0)
    throw new PoolDispatchError(`There is no eligible ${id} member: ${unavailable.admissionStops
      .join('; ',)}.`,);
  throw new PoolDispatchError(`No ${id} member is registered in Pi. Check the member model catalogs.`,);
```

The plugin's README promises more for the case it had in mind
(`package/pi-plugin/rate-limit-fallback/README.md`,
section "Order and refusal policy"):
when every member refuses transiently the pool returns the last refusal,
and Pi's own retry may then apply to it.
That holds when this request met a refusal.
It does not hold when the windows were learned from earlier requests' refusals,
which is the state many rounds at once put a pool in.

Pi's retry does not repeat the error,
read from its source and run at 2026-11-30T09:09:23-05:00.
The classifier is `isRetryableAssistantError` in `@earendil-works/pi-ai` 1.7.0,
`dist/utils/retry.js:254`:

```js
// @earendil-works/pi-ai dist/utils/retry.js
export function isRetryableAssistantError(message) {
    if (message.stopReason !== "error" || !message.errorMessage)
        return false;
    const errorMessage = message.errorMessage;
    if (NON_RETRYABLE_PROVIDER_LIMIT_ERROR_PATTERN.test(errorMessage))
        return false;
    return RETRYABLE_PROVIDER_ERROR_PATTERN.test(errorMessage);
}
```

Given the error of the symptom as an assistant message that stopped on an error,
it answers `false`.
The same call answers `true` for the text `429 "Too many concurrent requests"`,
which is the control that shows the probe can answer yes,
and `false` for a plain sentence.
The pool's text holds none of the words the pattern of repeatable errors lists,
and no status standing alone.

Two more facts of that file bear on the fix.
The wait before each try is `retryDelayMs(policy, attempt)`,
the policy's base doubled each time and held at `DEFAULT_MAX_AGENT_RETRY_DELAY_MS`,
60,000 ms;
with the account's base of one second and eight tries that is 1,
2,
4,
8,
16,
32,
60 and 60 seconds,
183 seconds in all.
And the wait takes no time from the refusal:
a retry window a provider names is not read there.

## What made it likely that day

The Qwen plan's member,
the head of the writer's list,
was inside a provider-reported window about eighteen days long,
so the writer ran on three members.
Synthetic's member cannot take a request above its 524,288-token window.
That leaves two members for a large request,
and forty rounds were running.

## Verification

One command reads the state from a run's own record,
without printing any message of the conversation:

```sh
# from the main checkout; prints the end reason and the error's first words of every run that ended in the last two hours
python3 -c 'import glob, json, os, time; [print(json.load(open(s)).get("endReason"), "|", str(json.load(open(s)).get("modelError"))[:60]) for s in glob.glob(os.path.expanduser("~/temp/agent/pi-runs/*/summary.json")) if os.path.getmtime(s) > time.time() - 7200]'
```

At 08:53 it showed one run with this error and five with a member's server error.

## Workaround

Resume the round in its own worktree and session.
The session's script finds every round whose newest run ended this way and writes the batch that resumes it:
`~/temp/agent/briefs-script-of-2026-11-29/resume-every-round-whose-newest-run-ended-on-a-members-server-error.py`
(scratch,
so it expires;
the batch entry it writes is the original with `sessionOf` naming the ended run).
The cost is the pause and one more start.
The round named in the symptom was resumed at 08:55.

## What does not work

- Starting fewer rounds.
  The project's record is that the number of agents is never the explanation
  (`.claude/skills/pi-as-subagent/SKILL.md`:
  "A tool that slows down with dozens of agents running has a defect to fix").
- Waiting for Pi to ask again.
  The run had already ended.

## What is open

A round was started at 08:56 on the plugin itself:
a request that finds every member able to hold it inside a retry window is asked again,
by an answer Pi's retry repeats or by the pool waiting for the window that ends first,
with no number of the plugin's own bounding the wait.
Its branch is `fix/pi-plugin-rate-limit-fallback-a-request-that-finds-every-member-held-is-asked-again-and-does-not-end-the-run`.
