# pi-ai 1.6.0 moved the Codex system prompt out of top-level `instructions`, so a payload spy that expects it there fails

## Symptom

A test that inspects the request body handed to streaming's `onPayload` callback,
for a model whose `api` is `openai-codex-responses`,
fails in the shape:

```text
AssertionError: expected { …(11) } to have deep property 'instructions' ...
```

The body still carries `model`,
`store: false`,
`stream: true`,
`input`,
`text`,
`include`,
`prompt_cache_key`,
`tool_choice`,
`parallel_tool_calls`,
`service_tier`,
and `reasoning`,
and it no longer carries `instructions` or anything else the caller expected at the top level.

Read in `package/pi-plugin/openai-fast` on 2026-12-06:
`src/priority-stream-native.unit.test.ts` expected `instructions`,
and two `streamPriority` cases failed on it.

## Root cause

The payload shape changed between `@earendil-works/pi-ai` 1.5.2 and 1.6.0,
one release before the 1.7.0 move that issue 6719 blamed.

Installed 1.5.2,
`dist/api/openai-codex-responses.js:394`:

```js
    const instructions = initialSystemMessage ? getSystemMessageText(initialSystemMessage) : "";
```

and the body at `:399`:

```js
        instructions: instructions || "You are a helpful assistant.",
```

Installed 1.6.0,
`dist/api/openai-codex-responses.js:404-406`:

```js
    // The system prompt goes into a leading developer item, not top-level `instructions`, as in Codex.
    // From GPT-6.2 on, the backend appends `instructions` after `input`, so every new turn changed the
    // prompt before the system prompt and it was never served from the prompt cache (#12273).
```

The request body built at `:417-426` there has no `instructions` field at all,
and the system prompt travels inside `input`.

Installed 1.8.0 keeps that shape:
`dist/api/openai-codex-responses.js:398-402` documents the choice and calls `prepareResponsesPrompt`,
and `dist/api/openai-responses-shared.js:189` and `:213` build the item:

```js
    const instructionRole = model.reasoning && compat?.supportsDeveloperRole !== false ? "developer" : "system";
```

```js
                messages.push({ role: instructionRole, content: sanitizeSurrogates(text) });
```

A reasoning model therefore sees `{ role: "developer", content: "<system prompt>" }` at `input[0]`,
and a non-reasoning model sees `role: "system"` there.

The callback still runs before any transport:
`dist/api/openai-codex-responses.js:183` awaits `options.onPayload` before the websocket and SSE paths,
and the surrounding `catch` at `:351-355` turns a throwing callback into `stopReason: "error"`,
with the callback's message as `errorMessage`,
through `formatProviderError(normalizeProviderError(error))`,
which returns the message unchanged when no HTTP status or body is attached (`dist/utils/error-body.js:139-148`).

## Verification

Version under test:
`@earendil-works/pi-ai` 1.8.0 as `pnpm-lock.yaml` links it,
read from `package/pi-plugin/openai-fast/node_modules/@earendil-works/pi-ai`.

The probe took the plugin's own built entry point,
a synthetic Codex model with `reasoning: true`,
a transcript whose system prompt is `Stream fixture instructions.`,
and an `onPayload` that records the payload and then throws.
The recorded body's keys were:

```text
["model","store","stream","input","text","include","prompt_cache_key","tool_choice","parallel_tool_calls","service_tier","reasoning"]
```

and `input` was:

```json
[
  { "role": "developer", "content": "Stream fixture instructions." },
  { "role": "user", "content": [ { "type": "input_text", "text": "Stream fixture input." } ] }
]
```

The same run's result carried `errorMessage: "stop here"`,
the callback's own message,
and the transport spy was never called.

## Verified workarounds

Assert the item Pi builds instead of the field it removed,
and keep the plugin-owned fields in the object matcher:

```ts
expect(payload).toMatchObject({ model: model.id, service_tier: 'priority', stream: true, store: false, tool_choice: 'none' });
expect((payload as { readonly input?: unknown }).input).toStrictEqual([
  { role: 'developer', content: 'Stream fixture instructions.' },
  { role: 'user', content: [{ type: 'input_text', text: 'Stream fixture input.' }] },
]);
```

Tradeoffs:
the item's `role` follows `model.reasoning` and `model.compat.supportsDeveloperRole`,
so a fixture that changes either one sees `system` here,
and the assertion must then name that role.

## What does not work

- Keeping `instructions` in the matcher:
  no version from 1.6.0 on sends it for a Codex request,
  so the case fails on the real payload.
- Dropping the system-prompt assertion:
  the case then passes for a body whose `input` starts anywhere,
  which is the shape a regressed converter would produce.
- Asserting the whole `input` array of a larger transcript:
  `prepareResponsesPrompt` folds tool declarations and effort changes into `input` (`dist/api/openai-responses-shared.js:97-100`),
  so a fixture with tools gains items this case does not describe.

## Upstream filing decision

Nothing to file.
The change is a deliberate request-shape decision for the Codex backend,
whose reason the comment at `dist/api/openai-codex-responses.js:398-401` names,
so this repository consumes it rather than requesting it.
No upstream issue or comment was drafted,
and the six-constraint check is not reached.
