# Sonnet writes and DeepSeek reviews

Decided by the owner on 2026-12-23 at about 16:39 local time.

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

## How the session read it

The owner has not answered any of these separately:

- Every review moves to DeepSeek,
  the ones at a gate and the audits as well.
  With Sonnet as the writer,
  a review on Sonnet would come from the writer's own vendor.
- Reviews of a change start again.
  A reviewer was named,
  and what a writer can do shows in what a reviewer finds.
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
