# Measurements of the reviewer on recorded long sessions, 2026-12-20T16:22:06-05:00

Step nine of `doc/planning/claude-code-mcp-advisor.md`,
"Order of work".
The owner chose seven runs (Q41 in `doc/handover/claude-code-mcp-advisor-grilling.md`):
three recorded conversations of about 140,000,
500,000 and 750,000 tokens read by Fable at effort `xhigh`,
the middle one twice more for the spread between runs and once at effort `high`,
and the short one once by Opus.

Each run was one call of `runReviewer` from `package/advisor/claude-code-mcp`,
on the serialized text of a recorded session of this repository,
with no question,
in the repository's folder,
as user unit `claude-advisor-step-nine-deadline-measurement`.
The conversations were the newest of three session files:
files of 1,621,913,563 and 3,027,872,612 bytes,
and the interview's own.
The reviews stay in the session's scratch and are not in the repository.

## What each run took

- Run 1,
  the middle conversation,
  437 messages and 1,664,457 characters,
  Fable at `xhigh`:
  answered in 199.6 s;
  731,500 input tokens,
  18,508 output tokens of which 16,966 were thinking;
  12.44 USD at list price.
- Run 2,
  the short conversation,
  250 messages and 550,287 characters,
  Fable at `xhigh`:
  answered in 176.5 s;
  256,814 input tokens,
  16,771 output tokens of which 14,940 were thinking;
  4.78 USD.
- Run 3,
  the middle conversation,
  Fable at `high`:
  answered in 108.5 s;
  728,406 input tokens,
  8,991 output tokens of which 7,975 were thinking;
  12.01 USD.
- Run 4,
  the long conversation,
  1,178 messages and 2,506,552 characters,
  Fable at `xhigh`:
  refused for size first
  (the refusal named about 1,151,528 tokens against a limit of 1,000,000),
  cut to 1,960,691 characters by leaving out 266 messages,
  then answered;
  332.4 s in all;
  898,097 input tokens,
  29,592 output tokens of which 28,097 were thinking;
  15.55 USD.
- Runs 5 and 7,
  the middle conversation again,
  Fable at `xhigh`:
  refused within three seconds because the plan's Fable limit was reached.
- Run 6,
  the short conversation,
  Opus at `xhigh`:
  answered in 115.5 s;
  256,814 input tokens,
  12,232 output tokens of which 9,551 were thinking;
  2.30 USD.

The earlier long-conversation run of the interview record,
Fable at `xhigh` on 348,000 input tokens,
took 322.2 s.

## What the runs show

- A review's time follows how long the reviewer thinks,
  not how much it reads:
  the Fable reads at `xhigh` took 176.5 s,
  199.6 s,
  322.2 s and 332.4 s for 257,000,
  732,000,
  348,000 and 898,000 input tokens,
  and almost all of each was the time to the first visible token.
- The deadline is twice the longest measured call,
  664.8 s;
  `ADVISOR_CALL_DEADLINE_MS` in `package/advisor/claude-code-mcp/src/index.ts` carries it
  with the reason beside it.
- On the one conversation read at both efforts,
  `high` took about half the time and half the thinking of `xhigh`.
  Both reviews named the same two leading problems;
  the `xhigh` review named three more specific ones
  (read by this session,
  same vendor as the reviewer:
  a second pass,
  not an independent judgment).
  The repeats that would measure the spread between runs were refused by the plan limit,
  so the comparison decides nothing,
  and the effort stays `xhigh`.
- A size refusal from Fable came in the shape that names sizes,
  and one cut to the room it named was enough.
- Opus read the short conversation in 115.5 s against Fable's 176.5 s,
  with fewer thinking tokens,
  at under half the list price.

## The plan-limit refusal

This is the refusal "Unknowns and their probes" of the planning document listed as owed.
A one-line `claude --print --model fable` run with the reviewer's flags,
right after runs 5 and 7,
printed these fields and exited with status 1:

```json
// doc/handover/claude-code-mcp-advisor-grilling-evidence/measurements-of-the-reviewer-on-recorded-long-sessions.md
{
  "is_error": true,
  "subtype": "success",
  "terminal_reason": "api_error",
  "api_error": "usage_limit_reached",
  "api_error_status": 429,
  "api_error_type": "rate_limit_error",
  "total_cost_usd": 0,
  "result": "You've hit your Fable limit · resets <time withheld>. Switch to another model, or manage usage credits at https://claude.ai/settings/usage?from=cc_cli_limit_message, to continue."
}
```

The result text names a reset time;
it is withheld here,
because reset times the harness gives are not reliable.
The reviewer run reads this refusal as a failure of that model,
so the server asks the next model of the list,
Opus by default,
and names the reason in the answer's last line.

## Not measured

- The spread between repeated reads of one conversation.
- Opus on the longer conversations.
- A review with a question.
