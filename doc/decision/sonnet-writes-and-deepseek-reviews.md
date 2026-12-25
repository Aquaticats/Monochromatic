# Sonnet writes and DeepSeek reviews

Decided by the owner on 2026-12-23 at about 16:39 local time.
The owner swapped the two back on 2026-12-25
([DeepSeek writes and Sonnet reviews](deepseek-writes-and-sonnet-reviews.md)).
What this page records about short reviews and about what a long review is still holds.

## The owner's words

> I'm swapping writers/reviewers.
> Sonnet -> writer.
> DeepSeek -> reviewer.
>
> Coordinate well with other session(s).
> This applies to any next launch.
> This is partly to test the capabilities of Sonnet 5.6.

## What it replaced

- Writers ran on Pi's virtual writer,
  and on Sonnet only when Pi's pools refused them,
  because "Sonnet draws way more quota".
- A review of a change ran on the Qwen plan's `qwen4-max`.
- Reviews at a gate and long-horizon audits ran on Sonnet.
- Short reviews were paused because capacity was limited.

## What the owner answered about the reviews

Asked on 2026-12-23 at about 17:00 local time who does the reviews at a gate from now on,
and whether reviews of a single change are right to start again,
the owner typed:

> Eliminate short reviews forever.
> Yes big ones -> deepseek is expected.

- **Short reviews are gone for good.**
  A review of a single change is started by nobody,
  whoever wrote the change.
  The owner gave the reason right after:
  "I had failed to secure more capacity to burn on short reviews,
  and can't expect to have it in the foreeseeable future."
  The session had started them again that afternoon,
  because a reviewer had been named;
  both that were running were stopped.
- **DeepSeek does the reviews at a gate.**
  The session had also written "and the audits",
  which the owner's words of 2026-12-24 do not cover.
  With Sonnet as the writer,
  a review on Sonnet would come from the writer's own vendor.

## What the owner said on 2026-12-24

Claude had started 61 DeepSeek reviewers on the clusters of a duplicate-code report,
each with a list of up to 50 clusters,
and had called one filled list one result.
The owner stopped it:

> Didn't you break the rule of one subagent one thing?

> And I also said Sonnet is writer and DS is reviewer for now.

> And the existing one agent many things work has to be discarded.

> Use your own Claude Code native sonnet subagents as writers.

> And "long reviews" have a specific meaning -
> to judge a chunk of changes that interlock together by a lot of writers altogether.

- The rule for one agent and one task now asks what is lost when half of the work goes to another agent
  (`A1T` in the skill;
  [why](../philosophy/agents.md)).
- A long review has the owner's meaning,
  so an audit of code that already stands is not one.
- The work was thrown away.
  It had cost 22.61 USD at the prices Pi records.
- Claude proposed a rule to ask the owner before starting paid agents.
  The owner answered:
  "No,
  what?
  That's not the issue here.
  Money well spent is money well spent."
  There is no such rule.

## How the session read the rest

The owner has not answered these separately:

- Work that neither changes files nor reviews,
  such as investigation,
  stays on Pi's virtual writer.
- A run that was going at the time ends on its own model.

## Where it is written

- The rule:
  `.agents/skills/pi-as-subagent/SKILL.md`,
  "Who writes and who reviews".
- The reviewer that the driver starts:
  `package/pi-shared/subagent-driver/src/run-settings-of-one-run.ts`.
- What the test of Sonnet 5.6 shows:
  [How Sonnet 5.6 does as a writer](../agent/how-sonnet-5-6-does-as-a-writer.md).
