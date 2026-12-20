# Meta's muse-ember-1.1 as a writer: the trial of 2026-12-19

The owner asked on 2026-12-19 to "Trial vertex/muse-ember-1.1",
then "Trial ember 1.1 in vercel AI gateway in Pi too.
Should have fewer rate limits.",
then whether Ember is cheaper and faster than DeepSeek,
"Of course per run."
This page records what the trial ran,
what each run cost and took,
how good each run's work was,
and what the owner decided from it.
The coordinating session ran the trial and wrote this page;
a Claude Sonnet subagent read the code of one task's three results without being told which model wrote which.

## What ran

Two real briefs each went to three runs in Pi:
the DeepSeek writer (Pi's virtual writer,
`--provider=rate-limit-fallback --model=writer`),
Ember through Vertex (`vertex/muse-ember-1.1`),
and Ember through Vercel AI Gateway (`vercel-ai-gateway/meta/muse-ember-1.1`).

- **The Google Cloud study**:
  a research brief whose result became `doc/planning/google-cloud-in-place-of-beam.md`.
  The DeepSeek writer and Ember through Vercel each ran it a second time,
  to measure how much two runs of one model differ on the same brief.
- **The clone-destruction fix**:
  a Git wrapper task,
  `clone-destruction-plans-of-2026-12-17-prove-their-clone`,
  to find why two clone-destruction plans of 2026-12-17 could not prove their clones and fix it in the wrapper.

Every DeepSeek run was served by Qwen's token plan;
no other member answered.

## How cost was counted

A run on a flat plan costs the plan's share of list price times the run's tokens at list price.
The list price is Qwen Cloud's pay-as-you-go DeepSeek V4.1 Flash price,
off-peak from 22:00 to 08:00 UTC+8 and peak otherwise.
The share is the plan's fee and overage over the list value it served from 2026-11-19 to 2026-12-19:
about 11% for Qwen's token plan,
14% for OpenCode Go,
46% for Synthetic,
and at least 86% for Neuralwatt
(December's energy only;
the decision record of 2026-12-19,
section "What a run costs,
and Neuralwatt's free daily energy first",
has the inputs).
An Ember run costs what Pi reported per message.

Three Ember runs called Pi's advisor tool once each,
and the DeepSeek runs never did.
The advisor answers on a model it picks itself,
so its cost is counted apart:
Neuralwatt's `mimo-v2.6-pro` at USD 0.05 list for each Vertex run,
and `openai/gpt-6-astra` at USD 0.99 list for the Vercel run of the clone-destruction fix,
where the advisor fell back from the configured MiMo to the highest-cost candidate.

The script that computed the figures is `ember-vs-deepseek-per-run-costs.py` in the coordinating session's state folder.

## Results per run

### The Google Cloud study

- DeepSeek writer:
  USD 0.048,
  32 minutes,
  107 turns,
  74.3M tokens;
  repeated:
  USD 0.038,
  33 minutes,
  114 turns,
  38.2M tokens.
- Ember through Vercel:
  USD 0.061,
  5 minutes,
  52 turns,
  13.6M tokens;
  repeated:
  USD 0.025,
  20 minutes,
  55 turns,
  5.1M tokens.
- Ember through Vertex:
  USD 0.117,
  17 minutes,
  163 turns,
  32.8M tokens,
  with 72 rate-limit errors.

The DeepSeek writer's page was the more thorough:
it found the Montreal `n4-highcpu-4` spot machine at 0.0296 USD an hour,
below Beam's 0.0360,
and Google's documented disk weight;
both Ember runs of the first pair missed that machine and left disk weight unprobed.

### The clone-destruction fix

- DeepSeek writer:
  USD 0.078,
  78 minutes,
  229 turns,
  127.3M tokens.
- Ember through Vercel:
  USD 0.095,
  20 minutes,
  142 turns,
  26.4M tokens.
- Ember through Vertex:
  USD 0.181,
  56 minutes,
  330 turns,
  57.2M tokens.

The Sonnet read ranked the DeepSeek writer's result first,
Vertex Ember's second and Vercel Ember's third.
The DeepSeek writer alone found the blocker:
the clones carry live hourly snapshots taken after the plans were written,
so a destruction by the plans' recorded names would be refused;
it measured that from the host,
fixed it in the wrapper and showed both guards red.
Vertex Ember measured that a confined process cannot read the pool and silenced the message there,
but destroyed nothing,
and its README claimed a destruction the evidence contradicts.
Vercel Ember blamed a re-read of a sibling dataset it never observed,
and skipped the package's lint and build targets.
Only the DeepSeek writer's branch landed;
the read's three gaps in it went to a follow-up round.

## What it shows

- **Cost**:
  per run,
  Ember through Vercel and the DeepSeek writer on Qwen's plan overlap
  (USD 0.025 to 0.095 against 0.038 to 0.078);
  Ember through Vertex cost 2.3 to 2.7 times the DeepSeek writer.
  Per token Ember is 4 to 6 times dearer than DeepSeek on Qwen's plan,
  about equal to DeepSeek on Synthetic and cheaper than DeepSeek at list price;
  it evens out per run because it used far fewer tokens.
- **Time**:
  Ember through Vercel finished 1.6 to 6 times sooner.
  Its two runs of one brief took 5 and 20 minutes,
  where the DeepSeek writer's took 32 and 33,
  so Ember's time varies far more from run to run.
- **Quality**:
  on the one code task,
  the DeepSeek writer's work was the only one fit to land;
  on the research brief its page was the more complete.
  Two tasks are too few to call quality settled.
- **Route**:
  Vercel met no rate limit;
  Vertex met 72 in one run and cost about twice as much.

## What the owner decided

From these results the owner put Ember last in the virtual model's pool,
"so we never run out of concurrency",
behind every plan member,
and the writer otherwise stays DeepSeek.
The decision record of 2026-12-19 holds the owner's words,
sections "Ember takes the overflow,
and the starter keeps no agent count" and
"The advisor's reviewer list,
and Pi rebuilds its plugins before loading them".
