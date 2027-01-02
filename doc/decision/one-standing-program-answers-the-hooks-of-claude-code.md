# One standing program answers the hooks of Claude Code

Decided by the owner on 2027-01-02.
Of four ways offered,
"One program stays and answers",
"Start the same programs a little faster",
"Leave it as it is" and "Write both again in Rust",
the owner chose the first.

## What it does

Claude Code calls two programs of ours around the steps of an agent:
the guard (`package/claude-code-plugin/guardrail`) before every call of a tool,
and the output filter (`package/claude-code-plugin/bash-output-filter`) before and after every shell command.
Both start anew each time.

Instead,
one small service of the user keeps running and answers.
Claude Code asks it over a local address
([HTTP hooks](https://code.claude.com/docs/en/hooks#http-hook-fields)).
The rules stay the same code,
which Pi uses as well.

If the service does not answer,
a call goes ahead unchecked,
as it does when a hook program fails.
When the service itself fails,
the owner gets a notification,
at most one an hour;
a question that only takes too long raises none.

## In use

Both hooks go through the service on the owner's computer since 2027-01-02T01:54-05:00.
How to install it,
take it away and look at it:
[README](../../package/claude-code-plugin/hooks-answered-by-one-service/README.md).

- On 22 questions asked both ways the answers were the same byte for byte.
  The middle time of an answer was 80.7 milliseconds before and 2.1 after.
- The service held 56 MB after its first minutes.
  After 1,000 questions to the guard it had held 120 MB at most.
- The hook that runs once at the start of a session is still a program of its own.

## The first morning

On 2027-01-02 between 05:54 and 06:01 (America/Toronto) several calls in two sessions were refused,
because their hook did not finish.
The log of the service names four judgments that took longer than 45 seconds,
all between 05:56 and 05:58.

- A search of this work went through the whole package store,
  read 82 GB in 14 minutes and kept the disk busy.
  All programs together waited for the disk 69 percent of a minute.
- A judgment reads the new end of a transcript and a small state file.
  As a program of its own it took 80 milliseconds,
  but in those minutes each read waited.
- The service had two workers.
  Claude had chosen that number from a measurement with a busy processor,
  not with a busy disk.
  Two slow judgments held every other question in the queue.

The Git session then measured what a session does without an answer,
with Claude Code 2.1.358 and the settings in use:

- After 10 seconds an ordinary session says that the hook did not check the action,
  and runs the command.
- When the service has no free file,
  the same happens after 9 milliseconds.
- The two sessions of that morning refused the call instead.
  So nobody can rely on a refusal.

The 10 seconds are the `timeout` Claude had written into the settings.
Before,
the guard was a program without a limit on the caller's side,
and after 45 seconds it refused by itself.
So the service had made the guard weaker.
Whether a command ran unchecked in another session in those minutes was not looked up.

The repair keeps the decision and the settings.
It is in use since 2027-01-02T08:10-05:00:

- Every question is answered at the latest 8 seconds after it arrived,
  the time in the queue included,
  with a refusal if there is no judgment yet.
- Four workers stay,
  and up to eight answer when a question waits.
- The guards open no named pipe any more,
  which would have held a thread for files forever.
- No judgment uses a synchronous file call.
  A worker that waits in one cannot be ended:
  of 24 such workers none ended,
  of 24 that waited in asynchronous calls 21 did.
  A test keeps it so.

A check by the Git session puts the service into six bad states
(`package/test-harness/a-server-always-takes-connections-rust`).
With all work stuck a new question is taken after 2 milliseconds;
before the repair it was 44 seconds.
One state stays bad:
without a single free file Node closes a client itself.
The unit allows 65,536 files and the service held 48,
so nothing is built for it.

## What was measured before

- Starting the guard takes 54 to 77 milliseconds and starting the filter 37 to 44,
  the lower values on a calmer computer.
  Node alone takes 27.
- Asking a running stand-in without our rules takes 0.8 milliseconds.
  It used 53 MB of memory.
- With the compiled form kept on disk the guard takes 46 and the filter 34 milliseconds.
- In three days the main agents made 32,803 calls themselves and 80,174 from scripts.
  The starts cost them between 30 and 170 minutes,
  depending on how many calls ran side by side.

## Why not in Rust

It would start in a few milliseconds and need no service.
But Pi uses the same guard in TypeScript,
so its 12,575 lines would exist twice and could drift apart.
