# hooks-answered-by-one-service

A small local HTTP service that answers Claude Code's guardrail and Bash output filter hooks
with the exact bytes the command hook programs write today.

## What it does

It listens only on `127.0.0.1` with `--port <port>`,
or on the socket systemd passes as file descriptor 3 when `LISTEN_FDS` and `LISTEN_PID` are present.
It answers two addresses:

- `POST /guardrail` with the guardrail event as its JSON body.
- `POST /bash-output-filter` with the output filter event as its JSON body.

A successful answer has status 200 and the writer's exact bytes,
or an empty body where the writer writes nothing.
Every request that is not a `POST` with `content-type: application/json`,
a `Host` naming this computer and no `Origin` gets a 4xx answer,
so a web page on this computer cannot ask it.

Judgments run in worker threads.
A judgment that meets its entry's bound gets the same refusal or stopped message the command hook writes today,
and its worker is ended and replaced so other questions continue.

When the file the service was started from is replaced on disk,
it stops accepting questions,
finishes the ones open,
and exits with status 0 so systemd can start the new copy on the next question.

It logs on standard error and never logs what a command or a file holds.

## Session settings in the settings file

Claude Code can pass the two variables the Bash output filter reads with each HTTP hook call.
Put these exact lines in the handler of each of its three hooks under `bash-output-filter`:

```jsonc
// In ~/.claude/settings.json hooks entry for /bash-output-filter.
{
  "type": "http",
  "url": "http://127.0.0.1:41234/bash-output-filter",
  "headers": {
    "x-monochromatic-bash-blocking-timeout-enabled": "$MONOCHROMATIC_BASH_BLOCKING_TIMEOUT_ENABLED",
    "x-claude-code-disable-background-tasks": "$CLAUDE_CODE_DISABLE_BACKGROUND_TASKS"
  },
  "allowedEnvVars": [
    "MONOCHROMATIC_BASH_BLOCKING_TIMEOUT_ENABLED",
    "CLAUDE_CODE_DISABLE_BACKGROUND_TASKS"
  ]
}
```

An empty or missing header means the variable is not set,
and the service never falls back to its own environment variables for these two settings.

## Layout

- `src/service.ts`:
  the HTTP service,
  request refusals,
  worker pool wiring and replacement watch.
- `src/worker-pool.ts`:
  worker threads,
  bounds and replacement.
- `src/worker-thread.ts`:
  one worker's loop over hook entries,
  loading the worker-only built-in definitions.
- `src/worker-hook-definitions.ts`:
  the two built-in entries the workers run.
- `src/hook-types.ts`:
  the runtime-erased entry shape.
- `src/runner-replacement-watch.ts`:
  folder watch for the started file,
  with a before-answer comparison fallback.
- `src/index.ts`:
  package entry and direct-run CLI.

The handler,
parser,
writer,
deadline answer and heavy-work note stand once in `@monochromatic-dev/claude-code-plugin-source`;
the command hook bundles and this service both import them there.

## Run

```sh
# Run the built service on a local port.
node bundle/node/index.mjs --port 41234
```

Then ask it:

```sh
# Ask the guardrail endpoint one harmless Bash event.
curl --silent --show-error --header 'content-type: application/json' \
  --data '{"hook_event_name":"PreToolUse","session_id":"s","transcript_path":"/tmp/t.jsonl","cwd":"/tmp","permission_mode":"default","tool_name":"Bash","tool_input":{"command":"ls -la"},"tool_use_id":"toolu_1"}' \
  http://127.0.0.1:41234/guardrail
```
