```text
NAME: mvm-cli-the-hetzner-destroy-returns-only-when-the-server-is-gone
KIND: fix
ISSUES: 6663
TITLE: A Hetzner destroy waits on the action the API gave it, bounded and saying each status once, and `destroy --all` sends every delete and then waits for all.
 CPU: 400
MEMORY: 12G
QUOTE: doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md :: A standing yes for billed runs, 2026-11-28
QUOTE: doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md :: no Hetzner trial is authorised.
QUOTE: package/mvm/cli/src/backend/ovh/delete-wait.ts :: A delete OVHcloud accepts does not end the machine: the instance stays in the listing as `DELETING`, then as `DELETED`, and only then does the listing drop it, and a machine that is still listed is still billed.
QUOTE: package/mvm/cli/src/backend/ovh/destroy-and-list.ts :: Every delete is sent before any of them is waited on, so the machines delete
QUOTE: package/mvm/cli/src/backend/hetzner/api.ts :: Polls the generic action endpoint until the action succeeds.
QUOTE: AGENTS.md :: Shipped resource limits (unit caps, timeouts, size bounds) cite a workload measurement or owner decision beside the value; agent-command cgroup rules never size shipped code.
REPORT: whether the issue held and what showed it, the bound and the record its value rests on, each control red and then green, the printed lines before and after for one destroy and for destroy --all, the tasks run, and what you did not verify and why
```

BODY:

## What this is

`package/mvm/cli` builds `mvm`,
the tool this repository uses to make,
run commands in,
copy files to and destroy virtual machines.
Three backends:
libvirt on this host,
Hetzner Cloud,
and OVHcloud Public Cloud.
A destroy on a cloud backend asks the provider to delete the machine and then removes the folder this host kept under the machine's name.

On Hetzner,
the destroy returns as soon as the provider accepts the delete.
`hetznerDestroy` lives in `package/mvm/cli/src/backend/hetzner/destroy-and-list.ts` (it was in `lifecycle.ts` when the issue was written) and does this:

```text
    await deleteServer({ id: server.id, },);
    rl.info(`VM ${name} destroyed`,);
```

`deleteServer` (`package/mvm/cli/src/backend/hetzner/api-resources.ts`) sends the DELETE and discards the action the API answers with.
The same backend already has `waitForAction` (`package/mvm/cli/src/backend/hetzner/api.ts`),
which polls the action endpoint until it succeeds,
fails,
or its own bound passes.

Why that is a defect and not a nicety,
in the issue's own words:

> On OVHcloud the same shape was measured that day:
> the delete call was accepted,
> the machine stayed listed as `DELETING` for 12 to 20 seconds,
> and a listing read in that window still named it,
> so a run that checked "nothing of mine is left" failed.
> The OVHcloud backend now waits until the project's listing lets the machine go,
> bounded,
> and says each status once.

The OVHcloud backend's wait is the model:
`package/mvm/cli/src/backend/ovh/delete-wait.ts` holds `waitUntilDeleted`,
its own bound with the measurements the bound rests on beside it,
the sentence it throws at that bound,
and the rule that `destroy --all` sends every delete before waiting on any of them.

What the issue asks for,
in its own words:

> Asked for:
> the Hetzner destroy waits on the action it is given,
> bounded,
> with the bound's source beside it,
> and says so truthfully;
> `destroy --all` sends every delete and then waits for all;
> unit tests against the backend's stand-in,
> shown red first.
> Nothing here is measured against Hetzner:
> a billed run there needs the owner's word,
> which this issue does not have.

That last sentence is a bound on your work and it is the project's,
twice over:
the owner's answer of 2026-11-28 records "no Hetzner trial is authorised.",
and the standing yes for billed runs is for the OVHcloud backend.
So every arm of this round runs against the stand-in,
and no request reaches Hetzner.

## Your task

One thing:
the Hetzner destroy,
and `destroy --all` beside it,
return only when the machine is gone.

1. **Read what the provider answers,
   from the code and its schema,
   not from a call.**
   `deleteServer` discards the answer today;
   find the shape of a Hetzner delete answer in the backend's own types (`package/mvm/cli/src/backend/hetzner/types.ts`,
   which the issue's backend was written from) and in `waitForAction`'s own reading of the action endpoint.
   Say in your report what a delete answers and what the action then reports,
   with the lines you took it from,
   so the wait rests on the provider's shape and not on a guess.
2. **Make the destroy wait on the action it is given.**
   `deleteServer` hands back what the provider answered (the action,
   and the id the wait needs),
   and `hetznerDestroy` waits on it before it says the machine is gone.
   What it says while it waits,
   and what it says at the end,
   must be true of what it knows:
   a machine whose action succeeded is gone,
   and the OVHcloud line that says it is gone from the project's listing is a sentence about a listing Hetzner's backend does not read the same way.
3. **Bound the wait,
   and write the bound's source beside it.**
   The OVHcloud bound is 300 000 ms,
   and its comment says what it rests on (three measured deletes,
   11.7 s to 19.8 s,
   and the wait a create already gives).
   A Hetzner bound has no such measurement on record,
   and this round may not make one:
   so say in your report what the bound rests on,
   and choose it so a machine that is not gone within it is reported as not gone,
   with the command that answers it,
   rather than waited on forever.
   Rule `LQM` of `AGENTS.md` is the shape:
   the value carries what it rests on.
4. **`destroy --all` sends every delete,
   then waits for all of them.**
   The OVHcloud sweep does exactly that,
   and its own comment says why:
   the machines delete in parallel and the wait reads once per interval instead of once per machine.
   A sweep that waits inside the loop takes one bound per machine.
5. **Say each status once**,
   as the OVHcloud wait does,
   so a person watching a destroy sees the machine's states rather than a repeated line.
6. **Keep the folder's removal where it is.**
   `hetznerDestroy` removes the folder this host kept under the machine's name after the provider's machine is gone,
   and refuses a name that is neither at the provider nor on disk.
   A wait placed after that removal would leave the folder behind when the wait throws,
   so the order matters:
   say in your report what the order is now and why.

## What the work has to meet

- **Controls against the backend's stand-in,
  red first.**
  The package has one for both cloud APIs,
  `package/mvm/cli/src/fixture.cloud-api-stand-in.ts`,
  which answers a DELETE by removing the entry from its listing and writes one `METHOD path` line per request to a `calls` file,
  and two unit files use it today (`cli-moves-images-once.unit.test.ts` and `destroy-leaves-no-folder.unit.test.ts`).
  Rule `GFP` of `AGENTS.md` holds:
  a control proves nothing until it is shown to fail.
  Show,
  red against the code as it stands,
  that a destroy whose delete was accepted but whose action has not finished does not report the machine gone;
  then green.
  For each control,
  say what it shows:
  a delete whose action succeeds after two polls is reported gone only after those polls;
  an action that fails is reported as a failure naming the action and its error;
  an action that never finishes ends at the bound with the sentence that names the machine and what to do;
  a sweep of two machines sends both deletes before its first read of either action.
- **The stand-in answers what the provider answers,
  and says so.**
  The stand-in's own header says every body is written by hand from the shape the backends read and that no claim about the provider rests on it.
  If you extend it to answer an action endpoint,
  keep that header's statement true,
  and name the schema or type you wrote the shape from beside the code that writes it.
- **What a person sees afterwards.**
  For a machine that goes:
  the lines of a destroy,
  in order,
  and what each says.
  For a machine that does not go within the bound:
  the sentence,
  whole,
  with the machine's name and the command that answers it.
  For `destroy --all` over two machines:
  the lines,
  in order,
  showing both deletes went before the first wait.

Run once after your last change,
from your worktree's root,
in a scope of its own as your rules require:

```sh
# run in the worktree root
mise run //package/mvm/cli:lint
mise run //package/mvm/cli:test:unit -- src/destroy-leaves-no-folder.unit.test.ts src/cli-moves-images-once.unit.test.ts
```

The first runs the type check and the oxlint run after the build both read;
the second builds the package and then runs the two files that use the cloud stand-in,
plus whatever file you add or extend.
Do not run `mise run //package/mvm/cli:test:hetzner`:
it provisions a billed server,
and no billed Hetzner run is authorised.

## How this package's code and tests are written

`.agents/skills/testing-practices/SKILL.md` holds how a test file in this repository is written;
read it before your first edit.
`package/mvm/cli/README.md` describes the tool,
and its "Hetzner Cloud backend" section is where a person reads what a destroy does;
if the sentences there say the machine is gone at a moment it is not,
they change with the code,
and your report lists each sentence you corrected with the line it now matches.

## What your report must say

- whether the issue held on `main` and what showed it,
  with the lines;
- what a Hetzner delete answers and what the action reports,
  with the source you read it from;
- the bound you chose,
  what it rests on,
  and what a machine still standing at it is told;
- each control,
  red and then green,
  with the output of each and what it shows;
- the printed lines of one destroy and of a two-machine `destroy --all`,
  in order,
  before and after;
- the order of the wait and the folder's removal,
  and why;
- every README or doc sentence you corrected,
  with the code line it now matches;
- the tasks you ran and what they answered,
  and what you did not verify,
  and why (including that nothing was measured against Hetzner,
  and that no request left this machine).
