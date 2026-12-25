# DeepSeek writes and Sonnet reviews

Decided by the owner on 2026-12-25 at about 03:40 local time.
It ends the swap of 2026-12-23
([Sonnet writes and DeepSeek reviews](sonnet-writes-and-deepseek-reviews.md)).

## The owner's words

> Swap back now and notify everyone else.
> Applies from the next writer/reviewer launch.

## What holds from the next launch

- **A writer** runs on Pi's virtual writer.
  It runs on Claude Sonnet only when Pi's pools refuse it,
  as it did before 2026-12-23,
  because "Sonnet draws way more quota".
- **A reviewer** runs on Claude Sonnet.
- A run that was going at the time ends on the model it started with.

## What the owner knew at the time

The owner gave no reason.
A session comparing the two writers had reported this,
measured on runs that made commits,
DeepSeek's from 2026-12-09 to the swap and Sonnet's after it:

- Later `fix` commits from other branches changed 13.7 of every 1,000 lines Sonnet added within twelve hours,
  and 14.6 of DeepSeek's.
  The ranges overlap,
  so this shows no difference.
  Both figures were wrong:
  part of Sonnet's commits had been missed.
  The right ones,
  and the comparison that was still running,
  are in [Sonnet 5.6 against DeepSeek V4.1 Flash as writers](../research/sonnet-5-6-against-deepseek-v4-1-flash-as-writers-2026-12-25.md).
- A run given one prompt took 47 minutes on Sonnet and 30 on DeepSeek at the median,
  on tasks that were not matched.
- The weekly limit had stopped 31 Sonnet agents,
  in two waves.
- A blind comparison of matched tasks was running and had no result.

## How the session read the rest

The owner has not answered these separately:

- Short reviews stay gone.
  The owner ended them "forever" on 2026-12-23,
  for lack of capacity,
  and not as part of the swap.
- Judging code that already stands,
  investigation,
  routing and brief-writing stay on Pi's virtual writer.
- Changes Sonnet wrote between the two swaps reach their long review on Sonnet.
  For those the review is a second pass by the same vendor and is labelled so.

## A model that is neither of the two

The owner on 2026-12-25 at about 04:00 local time,
after a session had judged both writers' work with GLM 5.3:

> GLM doesn't have the best inference quality.

> For the future,
> when you need a model that's neither ds nor sonnet,
> try ember in pi.

Ember is Muse Ember 1.1,
which Pi reaches through Vercel AI Gateway.

## Where it is written

- The rule:
  `.agents/skills/pi-as-subagent/SKILL.md`,
  "Who writes and who reviews".
- The seven other Claude Code sessions open on this computer were sent the change at 03:42 local time.
