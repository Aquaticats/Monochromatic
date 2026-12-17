# Codex CLI 0.178.0 queues Enter during a recovered turn

## Symptom

The terminal shows `Queued follow-up inputs` while tools continue to run.
The user confirmed pressing Enter and reported that recalling and resubmitting a draft put it back in the queue.
A steer can briefly show `Messages to be submitted after next tool call` before it appears in the transcript.
Check the transcript before resending anything.

The [scheduled server replacement](codex-scheduled-update-interrupts-an-active-turn.md) interrupted this conversation.
In the saved history a follow-up arrived inside the recovered turn at `2026-12-17T00:21:59Z`.
That turn finished at `2026-12-17T00:42:42Z`.
The first queued request then appeared in the next turn.
The user confirmed delivery of all messages.
The terminal's internal state at the time of the original keypresses was not recorded.

## Prevention and the installed warning

For work that needs continuous steering,
start `codex --no-daemon`.
This runs the server inside the terminal client.
Keep the terminal open for that work.
Use the shared server when you need work to continue after disconnecting.

The owner kept automatic updates and asked “make my shell warn whenever I start codex w/o --no-daemon”.
The warning is a rule of `before-enter` (`package/before-enter/cli/README.md`)
in `~/.config/monochromatic-dev/before-enter/codex.jsonc`,
which bash,
zsh and fish ask when Enter is pressed.
It took the place of hand-written `codex` functions in `~/.bashrc` and `~/.config/fish/conf.d/`
on 2026-12-17.

```text
  before-enter: rule "codex-shared-server": A restart of the shared server can leave follow-ups queued. With --no-daemon it cannot, but the session ends with this terminal.
> 1  codex --no-daemon   codex-shared-server
  0  codex   as you typed it
```

The rule looks for a standalone `--no-daemon` before a bare `--`.
When there is none,
it asks and offers the line with the option beside the one that was typed.
It asks only about lines that start a session on this machine:
`codex`,
`codex resume` and `codex fork`,
but not `codex exec`,
`codex --remote` or `codex --version`.
Scripts,
an explicit path and `command codex` pass by it.

## Recover unsent text

Leave the original terminal open.
If the current turn can finish,
let it finish.
The oldest draft started the next turn in the test.
When the new turn is running,
use Shift+Left to retrieve the newest remaining draft and Enter to steer it.
The recovered test conversation received both messages once,
in order.

If stopping the turn is acceptable,
the following also worked in the stuck test terminal.

1.  Save a copy of any irreplaceable text.
    With an empty composer,
    press Left to open the agent command center.
2.  Select the affected task and verify it shows `Working`.
    Press `x` to interrupt that task.
    An interrupted operation may be incomplete.
3.  Press Enter to open the task.
    The test restored both queued drafts together in the composer in their original order.
    Review the text and the transcript before pressing Enter to send it.
    A subsequent Enter steered the new turn.

## Root cause in the controlled reproduction

Codex reproduced a client and server disagreement.
The live incident had the same visible symptoms.
The experiment deliberately supplied a late idle notification.
The live evidence does not establish that this notification arrived in the affected terminal.

The [composer bindings in `codex-rs/tui/src/keymap.rs:2109`][keys] already assign Enter to submit.

```rust
// codex-rs/tui/src/keymap.rs:2109
submit: default_bindings![plain(KeyCode::Enter)],
queue: default_bindings![plain(KeyCode::Tab)],
```

After recovery,
a late idle status can retire the local view of a running turn restored from history.
See [`codex-rs/tui/src/chatwidget/protocol.rs:124`][idle]
and [`codex-rs/tui/src/app/thread_event_buffer.rs:54`][cache].

```rust
// codex-rs/tui/src/chatwidget/protocol.rs:124
if notification.status == codex_app_server_protocol::ThreadStatus::Idle
    && self.turn_lifecycle.agent_turn_running
    && self.turn_lifecycle.running_from_history
```

```rust
// codex-rs/tui/src/app/thread_event_buffer.rs:61
self.clear_active_turn_id();
```

The next Enter sent `turn/start`.
The terminal marked the start pending.
The server accepted that request as a steer of its existing turn.
The reply carried that turn's ID and no new `turn/started` event followed.
See [`codex-rs/tui/src/chatwidget/input_submission.rs:613`][pending]
and [`codex-rs/app-server/src/request_processors/turn_processor.rs:849`][admit].

```rust
// codex-rs/tui/src/chatwidget/input_submission.rs:613
self.input_queue.user_turn_pending_start = true;
```

```rust
// codex-rs/app-server/src/request_processors/turn_processor.rs:849
TurnInputSubmission::Steered {
    turn_id,
    root_turn_id,
} => (turn_id, root_turn_id, false),
```

The [start receipt in `codex-rs/tui/src/chatwidget/input_receipts.rs:45`][receipt] leaves that pending flag set.
The [Enter handler in `codex-rs/tui/src/chatwidget/input_flow.rs:153`][submit] then queues subsequent drafts locally.
The trace showed no further submission request on Enter or on recall and retry.

```rust
// codex-rs/tui/src/chatwidget/input_receipts.rs:45
UserMessageAdmission::StartResponse(turn_id) => {
    self.record_safety_buffering_turn(turn_id, turn)
}
```

```rust
// codex-rs/tui/src/chatwidget/input_flow.rs:153
&& (!self.input_queue.user_turn_pending_start
    || self.turn_lifecycle.agent_turn_running);
```

## Verification at 2026-12-17T00:55:05Z

Codex performed the source trace and tests on Linux with `codex-cli 0.178.0` and release `rust-v0.178.0`.
The owner confirmed message delivery.
This record cites no owner review of the shell changes.

### Shell checks

Run in a fresh interactive shell.
Both commands print the same version.
At that time only `codex --version` printed the reminder.
The rule that took its place says nothing for either.

```sh
# Interactive Bash or Fish
codex --version
codex --no-daemon --version
```

In disposable homes,
Bash,
Bash with the OdyTTY startup file and Fish each passed 12 argument cases.
An argument recorder received empty,
quoted,
multiline and option-like arguments unchanged and returned status `37`.
`codex --yolo` warned.
`codex --yolo --no-daemon` stayed quiet.
A prompt mentioning the flag and the literal argument after `--` still warned.
Noninteractive invocations stayed quiet.

### Turn checks

Codex exercised the installed terminal client in pseudoterminals with disposable homes,
a local Responses endpoint and synthetic text.
The endpoint received the test prompts locally.

- In Fish and OdyTTY's Bash profile,
  the warning appeared once before the shared launch and never with `--no-daemon`.
  Enter reached the running turn in each case.
- Replacing a separate server from `0.177.4` to `0.178.0` during a `--no-daemon` turn left that turn active.
  The follow-up reached the same turn.
- For the shared case,
  keep the response stream open,
  replace the disposable managed server on the same Unix socket
  and confirm `daemon_recovery` in the saved conversation.
  With normal event delivery both subsequent Enters sent `turn/steer` with the recovered turn's ID.
- For the failure case,
  after history replay deliver a `thread/status/changed` notification with
  `status.type` set to `idle` for the test thread while its server turn is still active.
  The elapsed timer disappeared.
  The first Enter reached that turn through `turn/start`.
  The next Enter produced the queue preview.
  The pending draft was absent from both input history and the conversation until the turn ended.

## What does not work

Rebinding Enter to submit does not address the state check.
Shift+Left followed by Enter put the draft back into the queue while the client was stuck.
Reopening the current row in the agent command center also left the queue stuck.
Escape offered prompt editing and Ctrl+C disconnected the test client.
A fresh client steering a healthy turn does not demonstrate recovery of another client's local drafts.

## Upstream filing decision

No external message was sent.
`.out-of-scope/codex-harness.md` permits the investigation.
A search for `"Queued follow-up inputs"` found [the existing report and recovery controls][report].
Searches for `user_turn_pending_start` and `suppress_queue_autosend` found related queue work.
The search for `"steer" "recovery" "idle"` returned no corresponding pull request.

- The installed client reproduced the state mismatch under a controlled late event.
  Its occurrence in production remains unconfirmed.
- Upstream could reconcile the start receipt against the server's active turn.
- [The issue response][expected] confirms Enter should steer a running turn.
- [The contribution policy][policy] welcomes issue reports and excludes external code submissions.
- The report was closed because the reported sequence could not be reproduced.
  The response asks for the version and input sequence.
- The shell warning and isolated launch were tested locally.
  The warning is advisory.
  The isolated launch avoids the shared server restart.
  No upstream patch was installed or proposed for submission.

### Local comment draft

Do not file as-is.
A live trace of the notification sequence is missing.
Posting is the account holder's decision and a speculative report can harm their reputation.

~~~md
I reproduced the queue symptom in CLI 0.178.0 on Linux with a controlled event sequence.
After managed recovery from 0.177.4 to 0.178.0, both Enter submissions normally sent `turn/steer`.
In a separate run I supplied a late `thread/status/changed` idle notification after replay
while keeping the recovered server turn open.
The first Enter sent `turn/start`, which returned the existing turn ID.
The follow-up reached the model fixture without another `turn/started`.
The next Enter and a Shift+Left retry produced the local queue with no new request.
Letting the active turn finish released the oldest draft.
I have not established that a delayed idle notification occurs naturally in the affected sessions.
~~~

[keys]: https://github.com/openai/codex/blob/1009efd55b938f3e7c7e04d2ca19e4e54b2d389d/codex-rs/tui/src/keymap.rs#L2108-L2111
[idle]: https://github.com/openai/codex/blob/1009efd55b938f3e7c7e04d2ca19e4e54b2d389d/codex-rs/tui/src/chatwidget/protocol.rs#L121-L138
[cache]: https://github.com/openai/codex/blob/1009efd55b938f3e7c7e04d2ca19e4e54b2d389d/codex-rs/tui/src/app/thread_event_buffer.rs#L52-L62
[pending]: https://github.com/openai/codex/blob/1009efd55b938f3e7c7e04d2ca19e4e54b2d389d/codex-rs/tui/src/chatwidget/input_submission.rs#L605-L615
[admit]: https://github.com/openai/codex/blob/1009efd55b938f3e7c7e04d2ca19e4e54b2d389d/codex-rs/app-server/src/request_processors/turn_processor.rs#L841-L860
[receipt]: https://github.com/openai/codex/blob/1009efd55b938f3e7c7e04d2ca19e4e54b2d389d/codex-rs/tui/src/chatwidget/input_receipts.rs#L43-L48
[submit]: https://github.com/openai/codex/blob/1009efd55b938f3e7c7e04d2ca19e4e54b2d389d/codex-rs/tui/src/chatwidget/input_flow.rs#L147-L172
[policy]: https://github.com/openai/codex/blob/1009efd55b938f3e7c7e04d2ca19e4e54b2d389d/docs/contributing.md?plain=1#L3-L5
[report]: https://github.com/openai/codex/issues/38977#issuecomment-7670050444
[expected]: https://github.com/openai/codex/issues/38977#issuecomment-7059099137
