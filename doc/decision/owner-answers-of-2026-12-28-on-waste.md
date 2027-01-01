# The owner's answers of 2026-12-28 on waste

**Written by Claude**,
from the owner's messages while the plan against waste was being written.
The quoted words are the owner's.
The plan itself is not accepted yet.
It is the page [`doc/planning/waste-plan-2026-12-28.html`](../planning/waste-plan-2026-12-28.html).

## The plan is public and written in plain English

> And this .html shouldn't be local,
> right?

> It's fine to reveal to everyone I have absurd amount of waste going on and didn't do enough against it.

So the page is committed like any other document of this repository.

On an entry titled "Large files no commit on main names":

> please write English better.

> And remember there are no length limits
> (use longer expressions if shorter just won't express an idea well)

So every entry is written in whole sentences that make sense without knowing the rest of the page,
as long as they have to be.

## What counts as waste

> Waste:
> all kinds of waste.
> Your time,
> my money,
> my compute,
> others' money,
> others' time,
> others' compute,
> and so on.

> And this is about reducing waste,
> not reducing spending.
> There is a difference.

So a cost alone never makes something waste.

## No hard budgets

> Do not build in hard budgets.

Claude had proposed limits that stop the work when they are used up.
That proposal is withdrawn.

## Main agents keep a huge context

> Huge context is often beneficial - for main agents.
> This way agents forget things less often therefore spend time digging themselves into rabbit holes
> with nothing or evil rabbits less often.

Claude had proposed to hand a session over to a fresh one at a set size.
That proposal is withdrawn for main agents.

## Code Mode is mandatory

Claude had put the waiting of main agents down to Code Mode
and wanted to run the same tasks with and without it as proof.
The owner:

> Code Mode is mandatory.
> It does save tokens,
> because models can do multiple actions at a time
> and not have to manually wait for each batch of parallel tool calls.

So no measure against waste turns the mode off,
and no comparison with and without it is run.
Waiting is looked at inside the mode:
what was waited for,
and whether the agent had other work to do meanwhile.

Claude's reason did not hold either.
Nearly all waiting had been counted in the tool `Poll`,
which only the sessions in Code Mode had,
so the count could not show that the mode causes waiting.

## Some data loss is expected

> Some routine data loss has to be expected for reducing waste.

It is not a reason to ask the owner.

## Useful work and waste

> So useful work is not waste.
> And not doing useful work when we can do it is waste.
> And these useful work often cuts future waste.

The owner said this about a first version of the plan that advised leaving agent slots empty
and letting our own tools come to rest.
Both proposals are withdrawn.

> Useful work that count have been done by using less resources
> (overall,
> counting my time at 10USD/h) means there is waste too.

> Count your time at 5USD/h

So every resource goes into one sum in US dollars,
with an hour of the owner at 10 and an hour of an agent at 5,
and whatever useful work took beyond the leanest way to the same result is waste.

## No repair before its cause is proven and the fix is agreed

Claude had asked whether it may start the repairs of the plan that depend on no choice.
The owner:

> Repairing w/o having root causing and us having agreed on the proper permanent fix is just begging for poison.

So no repair of this plan starts from its title.
Each one first gets its cause,
with proof,
and a proposal for the permanent fix that the owner agrees to.

## The failing backup: its cause and the agreed fix

The cause is proven in a throwaway repository.
Kopia ends with an error when it may not read a file,
and the secret store keeps two key files in `~/.config/secret/master-keys` that only root may read.
From 2026-12-26T03:01 on every backup was complete except for those files and still counted as failed.
The unit had no alert,
so nobody was told.

Asked which permanent fix for the key files,
the owner chose the second and the third option ("2+3"):
the secret store writes an ignore file beside its keys,
and Kopia leaves the folder out on the owner's computer.
Moving the keys out of the home folder,
which Claude had recommended,
is not taken.

Asked about the missing alert,
the owner chose "Alert,
and slower retries".
The slower retries existed already since 2026-11-10,
which Claude had overlooked in the question.

## How the numbers have to be made

On a chart that showed ten kinds of waste as shares,
each with a goal of a tenth:

> This is pretty and perfect.
> Perfectly meaningless.

> And that chart wants to make every item -90%?
> That's only promised in the worst corpos' corpo charts.

So waste is shown in US dollars on one scale,
with its spread,
and a line gets an expected saving only when its cause is proven and the fix is agreed.
The 90% is for the whole.

## Records that are no longer true

> We still have a lot of things in active storage on gh - active as in records that are no longer true or got irrelevant
> but still aren't fixed.

> Price gh active storage like today's most premium datacenter nvme SSD prices.
> I know the true cost to gh is lower,
> but I'm also counting cost on my/agents' attention and so on here,
> so it evens.

> Historical (already removed on main latest commit) doesn't count.

## How each thing is priced

> lfs - we use cf R2 for lfs,
> count as if cf has no free allowance at cf's published prices.

> "But nvme ssd is one time buy!",
> you say.
> No,
> all disks break eventually.

So everything counts at its provider's published price,
as if there were no free allowance,
and a drive counts by the day over its life.

> Agent token pricing - published prices x0.005 for Claude/GPT,
> x0.05 for DeepSeek.

## Publishing that failed: its cause and the agreed fix

Of 70 failed runs,
46 failed because `package/mvm/cli` names `fast-xml-parser` as `catalog:` and `pnpm-workspace.yaml` has no such entry;
20 held the package back because its own tests were failing;
4 could not reach the registry.
The first is proven by adding and removing the entry.

Asked which permanent fix,
the owner chose "Add it,
and check the list":
the entry is added,
and the check refuses a reference to a package that is not on the list.

> "Agents' standing time,
> not tokens,
> is now the real cost" - if you think that's it,
> you've not done the math.
> Also,
> for agents' time - only main (non-sub) agents count.

So no line is called large before the whole bill is added up.

> Agents blocked on me - don't count,
> I'd be probably doing human things like eating or sleeping or something.

## No work starts by itself because there is room

Asked whether wishes may be started when there is room,
the owner said:

> there is no good way to do this.
> First,
> my plans have limits.
> Second,
> everything needs to be agreed upon.
> Third,
> context switching for me is costly.
> Fourth,
> this cannot be enforced because if enforced one master agent must be persistent
> and agents are bad at dealing with many topics at once.

So free slots are not free room.
Nothing starts from the list of issues by itself,
a session keeps to one topic,
and the questions of a topic come together with no other topic in between.

## No detector for agents that get stuck

Asked what happens when an agent goes in circles:

> first,
> most agents today don't do this (going around in circles,
> if you meant get stuck on one thing,
> then you didn't write well);
> second,
> neuralwatt has this builtin,
> and we're likely going to migrate to them fully soon (in a month) for deepseek;
> third,
> it's extremely expensive for us to build such a detector.

So nothing is proposed for building before three things are known:
how often the problem happens,
what building costs,
and whether somebody already has it.

## Agents need the owner's choices

Asked which questions should reach the owner:

> no.
> Wrong question again,
> What often happens is agents really cannot push forward without a choice of mine,
> and even if they can,
> they can't push forward effectively;
> if forced,
> they frequently go into the wrong rabbit holes.

So the aim is not fewer questions.
A choice that an agent cannot make well goes to the owner early,
before the agent digs.

## Everything that costs money ends by itself

> set up auto expiry of everything costing money everywhere.

The owner gave this as one of far more than a hundred things to do against waste.
How it is done is not agreed yet.

On a list that wanted a renewal date for each subscription and model provider:

> this whole section is nonsense.

So an end is for what agents and programs leave behind,
and not for what the owner chose and uses.

> There is another reason why that section is nonsense - it's the only reason why we can count some things at less than api prices.

The subscriptions are why tokens count at a small part of their published price,
so letting one lapse would make waste and not save it.

## Judgement at the right moment, not a list that refuses

Asked which fix keeps things off `main` that do not belong there,
with a rule and a check for file names as the first proposal:

> No,
> all proposals are not good.
> This is inherently a task needing judgement.
> And you've forgot how raw output (specifically the ones that are meaningless) is far from the whole problem.
> And didn't you read our AGENTS.md's philosophy and how agents are good and only good at following JIT instructions?

So the measures against waste are short notes at the moment of the act that ask for judgement,
and not more rules in `AGENTS.md`.

A permanent fix is meant broadly:

> Sometimes it's just a scheduled task or something that cleans up after the fact.

## Nothing twice, in the entire repository

> Duplicate code/prose is also waste.

> that applies to also the entire repo.

> And we have tools to detect duplicates and near duplicates - we are just not using them well.

On that day neither `slopo` nor `duplicate-prose` was called by a workflow,
a hook,
the Git wrapper or a skill.

> This computer is almost always go.
> Go with that assumption.

So what ends leftovers at the providers may be a task on the owner's computer.
It does not have to be set at each provider.

## A branch that is not proven in use is deleted

> Simply delete every branch that we can't prove is in use right now.
> This will result in some data loss but this is acceptable because it's our fault.

As proof of use counted a process at work in its worktree,
an author,
a check or a landing under way,
and an open pull request.
Waiting for later did not count.

On 2026-12-28 this deleted 4,633 branch names,
here and at GitHub,
with the idle worktrees that held some of them.
711 of them had commits that are not on `main`,
and that work is given up.
No copy of it was bundled.

**Written by Claude**,
on 2027-01-01:
four days later GitHub held 657 branches again,
610 of them wholly on `main`.
373 of those had no worktree here and no commit younger than a day,
and they were deleted;
nothing was lost with them.
So that no new ones pile up,
`land-a-branch-on-main.ts` now deletes the branch it landed at GitHub,
as long as GitHub still stands on the commit that landed.

## Checks and waits that a session adds on its own

A session had run all checks at GitHub for its branch before each landing,
although `main` runs them again right after
([decision](a-change-goes-to-main-without-a-whole-github-run-first.md)).
Asked whether a rule about landing should hold for every session:

> LND as you proposed is way too specific.

Asked whether the general rule `HLD` may be extended,
so that an extra check counts as a precaution
and has to name a recorded failure that nothing else catches
(the first option):

> 1,
> and also still refine the .html to include this waste;
> 1 will not be enough so we'll discuss it further later.

What else is needed is not decided.

## A check starts only for the shared files its job uses

On 2026-12-31 the owner was shown that about twenty checks started again and again for files they never use,
and chose in the question tool:

> 1. Only what the job uses (Recommended)

The option said that a program follows each job,
which scripts it runs and which other scripts those load,
that only these count,
plus the root settings files,
and that the nightly run still starts all of these checks.
It named a saving of about 200 machine minutes a day.
The finished rule,
replayed over the runs of 2026-12-30,
saves 129 of 648,
because many of these checks also read other packages through their dependencies.
How it works stands in the README of
[`core-exec`](../../package/monorepo-task/core-exec/README.md),
under "A change under `package/monorepo-task/`".

## Every job starts from a stored copy of the repository

On 2026-12-31 the owner was shown that 955 jobs of one day downloaded the whole repository,
about 45 seconds each,
and chose in the question tool:

> 2. Everything

That option had described the risk too small and the saving too large,
so the owner was asked again the same day,
only about the jobs that make or publish a release:
GitHub unpacks a stored entry without checking it,
so whoever changes it controls the job and its right to publish,
and these jobs save only about 13 of 550 machine minutes a day.
The owner then chose:

> 1. All but these jobs (Recommended)

A test keeps both sides:
every other job starts from the copy,
and these jobs download everything fresh.
How it works stands in [CI caching policy](ci-caching.md),
under "The stored copy of the repository".

## The sample that tries the test programs leaves out slow packages

A changed program of the package tests at GitHub is tried on a sample,
one package for each kind of machine setup.
Two kinds of setup exist in one package each,
`package/mvm/cli` and `package/pi-shared/subagent-driver`,
and those are the two slowest:
all their test files ran to try one setup,
about 16 machine minutes each time.
On 2026-12-31 the owner was shown this in the question tool with two other answers
(run only the test files that need the setup;
leave it as it is)
and chose:

> 1. Leave them out (Recommended)

The option named what this gives up:
a mistake that breaks only such a setup shows at the next change to that package,
or in the daily run,
and not at once.
Both packages had changed on each of the 15 days before.
The limit is five minutes.
How the sample is chosen stands in the [README of core-exec](../../package/monorepo-task/core-exec/README.md).

## No job that only compiles the linter for release

A job of `push-checks.yml` compiled our linter the way a release does,
six to seven minutes each time,
and gave no other answer than that it can be compiled.
It ran in 45 of the last 100 failed runs,
which covered 35 hours,
took 303 machine minutes and was never red.
On 2026-12-31 the owner was shown this in the question tool with two other answers
(start it only when the linter's Rust code or its compiler changed;
leave it as it is)
and chose:

> 1. Remove the job (Recommended)

The option named what this gives up:
a mistake that only the release way of compiling shows,
for example in linking,
comes up when a version is published,
and not before.
The linter's tests and Clippy compile the same source,
the linter has no code that exists only in a release build,
and `cargo-publish.yml` compiles it for every system before it publishes.

## Rust tests are not compiled for release

Over forty packages compiled their tests with `--release`.
It had come over package by package in the move to Pants in December,
and no reason was recorded anywhere.
On 2026-12-31 the tests of `package/cargo-shadow/cli` were the first to lose it.
Told that the same pattern stood in about fifty packages,
the owner said:

> And this one needs a more permanent fix.

So every package changed at once,
and the check `package-test-kinds` refuses `--release` in a task that runs or packs Rust tests.
A task that measures speed keeps it,
and so does a task named with its reason in `unit_test_exempt_packages.json`.
A test that is too slow without optimisation gets a longer time limit
or `opt-level = 1` for its crate's tests.
The rule and its measurements stand in the
[README of core-exec](../../package/monorepo-task/core-exec/README.md),
under "Rust tests compiled for release".

## Small easy wins count

On 2026-12-31 the owner was told that one repair saves only about 6 seconds in each job,
and answered:

> No small easy win is too small to get.

## Nothing is measured when the answer changes nothing

> Why would you waste time and compute for a long measure for stuff we're going to get rid of anyway?

## No metric for size

A note at landing was to ask whether the size of a change is in proportion to the one sentence it was for:

> that's a terrible metric.

Whether something was built with more than its result needed is judged and not counted.
