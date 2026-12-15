# Owner answers of 2026-12-15 on the stop hook: waits on a peer session and admitted-gap phrases

Recorded 2026-12-15T08:55:00-05:00 by the Claude Code session (Fable 5.2) that asked.
The hook is `package/claude-code-plugin/stop-reminder`,
whose handler lives in `package/claude-code-plugin/source/src/handler/stop-reminder`.

## What happened

At 2026-12-15T08:46:28-05:00 the hook blocked a stop of that session with this reminder:

```text
Your final message says you are waiting for background work, but no background task is running, so nothing will resume this turn.
```

The session was waiting for a report from a peer session,
which the owner had arranged and which arrived at 08:50:25 as a cross-session message.
The hook reads only the session's own `background_tasks`,
and a peer session is not among them.

Earlier in the same turn the hook raised "i have not rerun" and then "i did not run" as uncertain language,
for one disclosed gap worded twice:
the session had read a writer's test log instead of running the suite again.

The owner then wrote:
"Fix the stop hook too."

## Which behaviour to fix

Asked at 2026-12-15T08:49:49-05:00 which of the two to fix,
the owner chose both options:
"The wait on another session (Recommended)" and "The admitted-gap phrases".

## What lets a wait on another session through

The owner chose the option labelled "Proof in the transcript (Recommended)",
whose text was:

```text
The hook releases the wait only when this turn's transcript holds host evidence of a live peer: a ListAgents result listing a busy peer session, or a message received from one. Without it the hook still blocks, and its reminder says to list the peer sessions. No extra model question. Gives up: the agent must have listed peers, and the hook depends on the shape of that tool result.
```

## How admitted-gap phrases are treated

Asked at 2026-12-15T08:52:51-05:00,
with the options offered as a set to combine,
the owner chose all of them.
Their texts were:

```text
Once per turn for the family (Recommended): After one admitted-gap phrase has been raised in a turn, another admitted-gap phrase in the same turn is not raised again. Mechanism: the reminder for these phrases carries one shared opening sentence, and the already-raised check matches that sentence. Stores nothing new. Gives up: a second, unrelated skipped check later in the same turn goes unflagged.
```

```text
A clearer reminder (Recommended): For these phrases the reminder stops saying "uncertain language" and says what it wants: the reply says a check was skipped; run it now, or say in the reply that it was skipped on purpose and why. Changes wording only, no decision. Gives up nothing.
```

```text
Exempt a line that cites its reason: An admitted-gap phrase is not raised when its own line also carries a citation the detector already recognises for dismissals (a file path with an extension, or a :line number). Example that would pass: "I did not rerun the suites; pi-as-subagent/SKILL.md says to read the writer's results." Gives up: a path on the line does not prove the gap is justified, so some real gaps pass unraised.
```
