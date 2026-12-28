# The owner's answers of 2026-12-28 on waste

**Written by Claude**,
from the owner's messages while the plan against waste was being written.
The quoted words are the owner's.
The plan itself is not accepted yet.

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
