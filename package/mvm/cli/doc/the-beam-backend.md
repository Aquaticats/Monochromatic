# The Beam backend

Beam's virtual machines need Debian or Ubuntu as their root,
so `mvm --backend beam create` refuses `--image cachyos` and `--image cachyos-plain`
before anything is rented.
For CachyOS at Beam,
make a container:
`mvm --backend beam-container create --image cachyos-plain <name>`.

`mvm --backend beam` drives the `beam` command,
never Beam's HTTP interface:
the command owns the account credential in Beam's own configuration file,
which mvm may not read,
and its JSON mode returns a guest command's exit code and both streams separately.
The command is chosen with `MVM_BEAM_COMMAND` in the same JSON-array form as `MVM_VIRSH_COMMAND`,
and defaults to `beam`.

Beam counts the `mvm-` prefix when it checks a machine name.
If Beam rejects a name and states its length limit,
`mvm` reports how many characters remain for the name you supply.
Use lowercase letters,
digits and hyphens,
with no leading or trailing hyphen.

A create asks for Beam's **spot** tier first,
then **shared**,
then **performance**.
A capacity refusal on spot or shared tries the next tier;
Beam's refusal of the machine's size on shared tries performance,
while a refusal for any other reason is reported with Beam's own masked words and asks for no dearer tier.
Beam's processor limit is the account's,
not a tier's:
it counts the account's running vCPUs across every tier,
sandbox and serverless app,
and paused or stopped machines do not count.
Beam's pricing page said so on 2026-12-16,
and a real try on 2026-12-17 confirmed it:
with 30 running spot vCPUs in the account,
a one-vCPU shared create answered `Error: concurrency_limit_reached: cpu quota exceeded`.
So that refusal is not a capacity refusal and mvm asks for no other tier:
it waits for room and retries the same request on the same tier every 20 seconds
until Beam accepts it or the caller's deadline passes.
`mvm create`,
`mvm run` and `mvm run-commit` take `--quota-wait-seconds <SECONDS>`
for that deadline;
the option has no default,
and a create that writes none waits until Beam accepts the request or the process receives `SIGINT` or `SIGTERM`,
while `--quota-wait-seconds 0` fails at once on the refusal.
When the wait starts it prints one line naming the account's 30 vCPUs and the vCPUs the request needs,
it prints another line at once when the reason or the place changes and otherwise one every three minutes,
and when Beam accepts the request it prints one line saying the machine is made.
Each waiting line comes from the same words every backend uses
(`src/backend/quota-wait-report.ts`):
the first line names the full quota and where it is full,
what this create asks for,
how long the wait has lasted and how many tries it made,
how many vCPUs each provider's running mvm machines hold and how many of them carry the caller's prefix
(or which provider is not known when its listing cannot be read),
and the ways out a person can type (`--backend auto`,
one other backend that is not the one already chosen,
neither of them when `auto` was chosen because it asks every place already,
fewer processors with `--vcpus` and the request's own number when it asks for more than one,
or a deadline with `--quota-wait-seconds`).
Lines after the first are short:
tries,
elapsed time,
who holds how many now,
the refusal words only when they changed,
and `ways out: see the first line`.
A wait ends on `SIGINT` or `SIGTERM` as a create does,
and a create still running at its deadline fails with the account's refusal,
how many running machines stand under the caller's prefix and under mvm's `mvm-` prefix,
and that the call works again when one of them ends.
No ceiling for shared is written in mvm:
Beam's own refusal is what tells a size refusal apart,
so a ceiling Beam raises or lowers needs no change here.
`MVM_BEAM_QUOTA_RETRY_MS` and `MVM_BEAM_DESTROY_POLL_MS` override the 20-second
quota retry interval and the one-second destroy listing poll interval when they hold positive whole numbers,
for a slow host or a test that supplies its own waits.
The line a create prints names the tier it got and what an hour costs at Beam's published per-vCPU
and per-GiB rates in the global region,
in USD,
excluding tax,
with the day Beam's price list was read.
Beam's command prints no VM tier prices,
so the rates come from Beam's own `https://www.beam.cloud/pricing.md` price list,
read at the choice or from a dated copy refreshed daily under
`~/.cache/mvm/price-lists/` (moved by `MVM_PRICE_LISTS_DIR`).
A stale dated copy stays usable and names its old date and refresh failure;
an unreadable list leaves a named fallback.
A machine is made at the vCPUs and memory asked for,
with the floors 4 vCPUs and 8 GiB when neither number is written,
and 2 GiB of memory for each named processor when only `--vcpus` is written,
while a caller's `--memory` always wins;
`--server-type` is refused because Beam has no named server types,
`--location` is refused because Beam places machines itself,
and `--network none` is refused because a Beam machine always has the provider's network interface.
`--image ubuntu`,
the default shorthand,
uses Beam's own pinned Ubuntu 24.04 image.
Every create carries `--ttl` (fifteen minutes unless
`MVM_BEAM_TTL_SECONDS` names another positive whole number of idle seconds),
`--idle-action pause` and `--auto-resume`,
so an idle machine pauses with its memory after the limit,
costs no compute while paused,
and wakes by itself for the next `mvm exec`,
`mvm push` and `mvm pull` (see
[What a paused Beam machine keeps and costs](what-a-paused-beam-machine-keeps-and-costs.md)
for the measurements and why the limit is not shorter).

A create,
a run,
and every virtual-provider Beam offer boot the newest fresh saved dev-tools Beam template when one stands,
passing `--template` instead of `--image`;
a template is fresh while under 24 hours old
(see [What a baked dev-tools template on Beam is and what it costs](what-a-baked-dev-tools-template-on-beam-is.md)).
When none is usable,
the create boots Beam's plain Ubuntu image,
prints one line saying why,
and starts a detached `systemd-run --user` unit baking a fresh template beside itself,
which does not die with the command and holds the create up for at most 300 ms,
the time it waits to hear whether the unit started.
When the unit was refused,
such as in a container without a user service manager,
the create says so instead.
`--image ubuntu-plain` boots the plain image and starts no bake;
a named other image and an explicit `run-commit` template keep what they ask
for.
A create never fails because of a stored template:
an unreadable listing or a refused template falls back to the plain image with a line naming the reason.
A create and `mvm --backend beam update` remove expired dev-tools templates they meet;
`mvm --backend beam leftovers` names fresh and expired dev-tools templates and
worktree run-commit templates with their ages and removes nothing,
marking an expired one as the next create's or update's removal;
`mvm --backend beam remove-image <name>` removes one dev-tools template and refuses a run-commit template;
run-commit templates expire 24 hours after they were made,
the next `run-commit` removes up to fifty expired ones this program made and no machine uses,
and `remove-template` removes one sooner.

`mvm --backend beam destroy <name>` removes the machine by the name mvm gave it and
returns only after two reads an interval apart find it gone from Beam's listing;
a destroy that cannot confirm it gone says so,
leaves the machine's host folder alone and names the commands to check and end it.
A destroy given the name of a kept run-commit template says it is a template and
names `mvm --backend beam remove-template <name>` instead;
that command removes a Beam template no machine still uses,
says what it removed,
and exits nonzero when it removed nothing.
`--by id` is refused as on Hetzner:
Beam machines are ended by name here.
Files move through `mvm push` and `mvm pull` over `beam vm exec`:
a large push sends compressed gzip ranges in parallel calls and joins them in the guest,
and a pull reads gzip-compressed base64 chunks
(see [the Beam file transfer measurements][beam-file-transfer-measurements]);
`mvm exec` returns the guest command's own exit code and both streams,
and a command whose output is larger than Beam passes on
(the client's 16-mebibyte gRPC message ceiling) is reported in one sentence naming the command,
saying to write its output to a file in the guest and bring it back with `mvm pull`
or `--pull` of `mvm run-commit`,
quoting what arrived by its beginning and end with the count left out.
On `run-commit`,
where the guest command script writes its exit status to `/root/.mvm/command-status` when the command ends,
a streamed response over that ceiling is followed by one short exec that reads that file:
the run still ends with the command's own exit status and still brings back its `--pull` files.
Without that file the refusal says in words that the exit status was lost and to write the command's output to a guest file brought back with `--pull`.
When a `beam vm exec` phase shows neither output nor its guest start mark within 20 seconds,
a bound about four times the slowest of five measured real starts,
mvm asks the machine with a short bounded call whether the mark exists.
An absent mark sends the phase once more and prints one line on standard error saying it is sent again;
the guest makes the start claim in one exclusive create,
so two arrived sendings run the command once and the other ends quietly.
A phase whose mark exists is left alone however long it prints nothing,
output of a first sending that arrives late still reaches the caller,
and the sending that holds the claim supplies the exit status.
After a resend a sending's end counts only when the claim file names that sending,
or when every sending has ended,
so a failed second connection never stops the sending that is running the command.
If the last sending still has no mark mvm refuses with the reason,
while a question that reaches its own 15-second bound without an answer proves neither a start nor its absence:
mvm says once for the whole phase on standard error that the machine did not answer the question whether the command started and goes on waiting for it;
the start question and the question of which ended sending holds the claim are asked again after each wait,
the latter while another sending still runs.
A command whose output stays below the ceiling takes the same path with no extra exec;
when Beam's own client ends with `! Unable to cancel process …` and
`✗ sandbox process manager address unavailable` on standard error,
`run-commit`,
`exec` and `run` ask Beam once with `beam vm list` whether the machine still runs.
A machine the listing no longer names,
or names in any state other than `running` or `starting`,
ends the run with status 121 and the gone sentence,
with Beam's reason when its record carries one,
and saves no template and pulls no result;
a machine still listed as `running` or `starting` ends with status 123
and says the connection broke off while its machine still runs,
and saves no template either.
A command that prints those words itself keeps its own status 1,
because the client's lines are read only after the guest script's end marker,
which mvm removes before forwarding.
[What the client's process manager lines stand for][beam-client-gone] records the source,
Beam's spot-machine documentation and one real run.

`mvm --backend beam shell` is refused because it would need SSH,
which the `--no-ssh` create disables (`beam vm new` without `--no-ssh` runs `ssh-keygen` below `~/.beam/ssh`,
which this workstation's AppArmor profile refuses).

A create that fails,
is refused,
is interrupted,
ends at its quota-wait deadline or its create deadline,
answers with output mvm cannot read,
or answers with a machine in state `error` removes the machine of the requested name when Beam's listing holds one:
it reads the listing,
runs `beam vm rm`,
and waits for two reads that find the machine gone,
the same removal a destroy uses.
That removal also runs before a capacity or shared-size refusal moves the create to the next tier.
A refusal saying the name already exists removes nothing,
because the machine under that name belongs to another caller.
When the removal itself fails,
the error says so and names `mvm --backend beam list` and `mvm --backend beam destroy <name>`.
A maker killed outright by `SIGKILL` cannot run that removal,
so the TTL still pauses or stops its idle machine.
[What run-commit removes when its create fails or its run ends](what-run-commit-removes-when-its-create-fails-or-its-run-ends.md)
records each route,
the controls and the Beam documentation read for the limit.
A machine whose state is `error` does not count against Beam's account processor limit:
Beam's pricing page read on 2026-12-18 says "Concurrent vCPUs is the total CPU running at once across VMs,
sandboxes,
and serverless apps,
not a count of containers.
A default VM uses 4 vCPUs,
so the Developer plan can run 7 of them at once.
Paused and stopped VMs don't count.",
and Beam's Lifecycle page names `error` among the states without mentioning it in any limit sentence;
Beam publishes no sentence about the `error` state and its CLI help states no limit at all.
So an error-state machine is not running and by that definition does not count,
and mvm removes the error-state machines its creates made anyway.
`mvm --backend beam destroy` removes a paused machine whole,
and `mvm --backend beam list` reports its `paused` state.
The backend reads only a machine's name,
state,
vCPUs,
memory and tier from Beam's JSON,
and masks addresses,
identifiers,
UUIDs,
links and long identifiers in any provider words it repeats,
so no key,
address,
provider identifier or account name reaches mvm's output.

[beam-client-gone]: ../../../../doc/troubleshooting/beam-process-manager-gone-during-a-run-commit.md
[beam-file-transfer-measurements]: what-makes-moving-files-to-and-from-a-beam-machine-faster.md
