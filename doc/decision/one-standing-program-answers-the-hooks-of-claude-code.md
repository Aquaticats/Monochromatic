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
as it does today when a hook fails,
and the owner gets a notification.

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
