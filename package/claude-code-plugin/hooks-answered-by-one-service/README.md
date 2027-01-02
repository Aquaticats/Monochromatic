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
Four workers are kept,
and when a question has waited 250 ms with no worker free the pool starts one more,
up to eight workers at most;
a worker beyond the four ends when it is idle and nothing waits.
A question is answered at the latest 8 s after it arrived,
waiting in the queue included:
two seconds below the 10 s timeout the printed Claude Code settings give one hook question,
so the answer reaches Claude Code before it stops waiting and runs the command unchecked.
An entry whose own bound is shorter keeps it.
The answer is the entry's own deadline answer,
whose text names the bound that was met,
and a worker still busy at that moment is ended and replaced.
The log names an extra worker start at most once a minute,
with how many questions waited and never what they hold.

The service sets `UV_THREADPOOL_SIZE=9` so that every one of the eight workers can have a file read waiting and one more
thread still reads.
The systemd unit sets it in `Environment=`,
before Node opens any file;
the committed bundle also sets it at startup when the variable is not already set,
so a program started by hand gets the same nine threads.
A launcher that already opened files through libuv before importing the bundle,
or one that sets its own `UV_THREADPOOL_SIZE`,
keeps the thread count that path gave it.

When the file the service was started from is replaced on disk,
it stops accepting questions,
finishes the ones open,
and exits with status 0 so systemd can start the new copy on the next question.

It logs on standard error and never logs what a command or a file holds.

## The user service

One command installs the service,
its socket and its failure alert for the account,
on Linux with a systemd user manager,
from the main checkout:

```sh
# Install the three units below ~/.config/systemd/user and start the socket.
node package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/install-the-hooks-service.mjs --install
```

The install program:

- writes only below the account's `~/.config/systemd/user`,
  and replaces a unit file only when its text differs;
- verifies the three files with `systemd-analyze --user verify`;
- stops any copy of the socket or service the manager holds and waits until the manager lists neither,
  then enables and starts the socket without a reload of the manager
  (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`);
- prints the lines for `~/.claude/settings.json` at the end,
  and changes no settings of Claude Code itself.

`--home <path>` names another account's home,
`--repository <path>` another main checkout,
and `--unit-directory <path>` another unit folder,
which is how the tests use a throwaway home.

`--check` says whether what is installed is what the checkout would install
and whether the service answers a question:

```sh
# Check the three files, the socket's state and one guardrail question.
node package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/install-the-hooks-service.mjs --check
```

It compares each unit file with the rendered text,
checks that the service bundle and the notification program exist,
asks the manager whether the socket is enabled and active,
and posts one harmless guardrail question to `http://127.0.0.1:27411/guardrail`.
It exits 0 only when all of that holds;
otherwise it names each part that does not stand and the step that mends it.

`--uninstall` stops the service and the socket,
disables the socket,
removes the three unit files and reports what the manager still holds:

```sh
# Stop and remove the three units and their enablement.
node package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/install-the-hooks-service.mjs --uninstall
```

### The three units

- `systemd/claude-code-hooks.socket` listens on `127.0.0.1:27411`
  and is wanted by `sockets.target`.
  The port is below the range Linux gives out by itself:
  on 2027-01-02T00:35:17-05:00 `/proc/sys/net/ipv4/ip_local_port_range` held 32768 60999,
  `/etc/services` had no entry for 27411,
  no configuration of this repository named it,
  and `ss --listening --tcp --numeric` listed nothing on it.
- `systemd/claude-code-hooks.service` runs the committed
  `bundle/node/index.mjs` of the main checkout with the `node` the install found on `PATH`.
  It has no `[Install]` section:
  only the socket starts it,
  on the first question after login.
  It has `StartLimitIntervalSec=0`,
  so a service replaced or killed a few times in a row is not left failed and unchecked until a reload.
  It sets `Environment=UV_THREADPOOL_SIZE=9` for the eight workers' file reads and one more thread,
  and `LimitNOFILE=65536`,
  well above the file descriptors the service can hold open,
  because a service with no free file closes each client without a word and then the command runs unchecked as well.
  Its limits are sized from a measurement of the real bundle on 2027-01-02 in a throwaway home on a port of its own
  with `UV_THREADPOOL_SIZE=9`:
  with all eight workers busy its `VmHWM` was 203868 kB (about 199.1 MiB) and it held 23 threads,
  and after a start and 1000 guardrail questions its `VmHWM` was 159584 kB (about 155.8 MiB) and it held 19 threads,
  so `MemoryMax=640M` is a little over three times the larger peak,
  `MemorySwapMax=640M` keeps a runaway service from paging the machine out,
  and `TasksMax=128` is over five times the most measured threads.
- `systemd/claude-code-hooks-alert@.service` is the `OnFailure=` handler of both units.
  It shows at most one notification an hour for each of them.
  Each failure starts it once and posts a desktop notification through
  `package/desktop-notification/core` (the same package the Garage sync and hardware error units use,
  whose library `pants --no-pantsd export-codegen //package/desktop-notification/core:build` builds).
  The notification says that commands of Claude Code are not checked and their output is not shortened
  until the hooks service runs again,
  and gives the command that shows why.

## When a notification appears

A notification means one of the two units failed to start or stopped with an error.
Read what it said with the journal command the notification names:

```sh
# What the service or the socket said.
journalctl --user --unit claude-code-hooks.service --lines 50
journalctl --user --unit claude-code-hooks.socket --lines 50
systemctl --user status claude-code-hooks.service claude-code-hooks.socket
```

The next question of Claude Code starts the service again;
`--check` verifies the whole installation.

## Session settings in the settings file

Claude Code can pass the two variables the Bash output filter reads with each HTTP hook call.
Put these exact lines in the handler of each of its three hooks under `bash-output-filter`:

```jsonc
// In ~/.claude/settings.json hooks entry for /bash-output-filter.
{
  "type": "http",
  "url": "http://127.0.0.1:27411/bash-output-filter",
  "timeout": 10,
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

The guardrail hooks reach the same service at `http://127.0.0.1:27411/guardrail`.
The `--install` command prints the lines above with the address it installed.

An empty or missing header means the variable is not set,
and the service never falls back to its own environment variables for these two settings.

## Layout

- `src/service.ts`:
  the HTTP service,
  request refusals,
  worker pool wiring and replacement watch.
- `src/worker-pool.ts`:
  worker threads,
  arrival bounds,
  extra workers for waiting questions and replacement.
- `src/worker-pool-lifecycle.ts`:
  arrival bounds,
  queue timer and slot endings.
- `src/worker-pool-slot.ts`:
  creating one worker slot and sending it a task.
- `src/worker-pool-types.ts`:
  worker counts,
  the queue wait,
  the file thread count and its environment default.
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
- `src/service-units.ts`:
  the unit names,
  port,
  limits and rendered text.
- `src/installing-the-hooks-service.ts`:
  the install,
  removal and check steps.
- `src/install-the-hooks-service-command.ts` and `src/install-the-hooks-service.ts`:
  the command a person runs.
- `src/asking-the-service.ts`:
  the harmless question `--check` asks.
- `systemd/`:
  the socket,
  service and alert templates.
- `src/index.ts`:
  package entry and direct-run CLI.

The handler,
parser,
writer,
deadline answer and heavy-work note stand once in `@monochromatic-dev/claude-code-plugin-source`;
the command hook bundles and this service both import them there.
The unit installation steps and template helpers stand in `@monochromatic-dev/installing-a-user-unit-core-ts`,
shared with the Pi rebuild units.

## Run

```sh
# Run the built service on a local port.
node bundle/node/index.mjs --port 27411
```

Then ask it:

```sh
# Ask the guardrail endpoint one harmless Bash event.
curl --silent --show-error --header 'content-type: application/json' \
  --data '{"hook_event_name":"PreToolUse","session_id":"s","transcript_path":"/tmp/t.jsonl","cwd":"/tmp","permission_mode":"default","tool_name":"Bash","tool_input":{"command":"ls -la"},"tool_use_id":"toolu_1"}' \
  http://127.0.0.1:27411/guardrail
```

## Tests

The unit tests run with a stand-in for `systemctl` that records its commands and a throwaway home,
so they reach neither the account's user manager nor its `~/.config`:

```text
pants --no-pantsd export-codegen //package/claude-code-plugin/hooks-answered-by-one-service:test.unit
```

One real run happens in a disposable container with a system manager and a user manager:
it installs the units,
asks a question,
replaces the bundle and sees a new process answer,
kills that process and sees another one answer,
then uninstalls and finds no unit file or link left:

```text
pants --no-pantsd export-codegen //package/claude-code-plugin/hooks-answered-by-one-service:test.container
```

## Status

Written by Claude.
Unapproved and non-final;
the owner has not reviewed it.
