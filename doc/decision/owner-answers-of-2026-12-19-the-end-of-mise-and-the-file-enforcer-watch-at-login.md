# Owner answers of 2026-12-19: the end of Mise, and file-enforcer's watch at login

The owner answered eight questions on 2026-12-19,
in two sittings of the question tool that ended at about 09:22 and 09:25 (-05:00),
while step 29 of [`the end of task-run`](../planning/the-end-of-task-run.md) ran.
The questions are the open questions of [`the end of Mise`](../planning/the-end-of-mise.md),
section "Open questions",
plus one on the old-issue hold and one on file-enforcer's watch.
Each answer covers only what its option's text said;
the text is quoted below.
Two more of that section's questions were settled by answers the owner had already given,
and are recorded as adopted.

## Which program injects the repository environment

The owner chose "New launcher package (Recommended)".
The option's text:
"New package/environment/launcher reads chromapm's declaration,
file-enforcer's bin list and a repo declaration;
offers `exec` plus optional fish and bash hooks.
Pros:
one owner for the environment,
plain data with no trust list,
same command for shells,
agents,
IDE and units;
chromapm stays declare-only.
Cons:
a new package to write and a hook per shell."

## Whether entering the checkout changes the environment

The owner chose "Explicit command only (Recommended)".
The option's text:
"cd changes nothing;
tools run through the launcher or named shell functions.
Pros:
no hidden state,
identical in every shell,
no stale variables.
Cons:
a plain tool name won't pick the checkout's toolchain unless run through the launcher."
So the launcher's optional shell hooks are not built.

## How secrets reach children and output

The owner chose "env-local-json exec (Recommended)".
The option's text:
"Programs that can read the store keep doing so;
external tools that need variables run through `env-local-json exec --keys <names>`,
which redacts values from output.
Pros:
decryption,
identity and redaction in one package;
values never enter the parent shell.
Cons:
streaming redaction needs tests;
every caller names its keys."

## Where the age identity lives

The owner chose "Move to monochromatic-dev",
against the recommendation to keep the file where it is.
The option's text:
"Move it under ~/.config/monochromatic-dev/ with a fallback read of the old path and a migration step.
Pros:
removes the Mise name.
Cons:
updates the reader,
driver,
tests and docs;
a failed move makes the store unreadable,
so the old copy must stay for rollback."
The coordinating session judged the choice sound:
with the fallback read and the old copy kept,
the risk to the encrypted store is small.
The question also said the plan drops the `MISE_*` environment fallbacks in `env-local-json` and the agent driver once Mise is gone;
the owner did not ask to keep them.

## What replaces `mise.toml` as the task source

The owner chose "BUILD files are the tasks (Recommended)".
The option's text:
"The committed Pants BUILD files become the task definitions;
the generator retires after one final rewrite (only a small sandbox-deps.json writer stays if Pants still needs it).
Pros:
one source,
Pants-native edits,
no Mise-named compiler.
Cons:
editing a task means editing Starlark,
and the generator's convenience checks go."

## What happens to the owner's Mac

The owner chose "Keep Mise on Mac for now (Recommended)".
The option's text:
"Remove Mise from the Linux workstation first;
the Mac keeps Mise until chromapm records macOS tool rows.
Pros:
no Mac breakage,
no Mac parity work blocking Linux.
Cons:
the Mac still runs Mise until then."

Asked later the same day how the Mac comes off Mise once chromapm records macOS arm64 rows and is released,
the owner chose "You do it over ssh (Recommended)".
The option's text:
"I run the steps on m1 right after chromapm's release,
keeping copies of the shell startup file and Mise's folders so it can be undone.
Pros:
no wait for you;
each tool is checked as it's installed.
Cons:
changes your Mac's shell setup without you watching;
a tool with no macOS arm64 build would be missing until I find it a source."
The steps the question named:
over `ssh m1`,
install the released chromapm,
install the locked tools into the Mac's checkout,
check that node,
pnpm and pants start from `.cache/chromapm-bin`,
then remove the line that activates Mise from the Mac's shell startup file and uninstall Mise and its folders,
keeping a copy of everything removed.

A read-only probe of the Mac afterwards found no checkout of this repository there,
and the owner wrote:
"Mac probably doesn't have a checkout of this repo."
and then "Feel free to make mac have the checkout."
The same probe found that the Mac's Mise is installed from Homebrew,
is activated by the first line of the Mac's zsh startup file,
and answers only `node` and `claude-code`,
both at "latest",
from its global configuration;
the other tools it holds have no configuration that asks for them.

Asked what replaces Mise as the Mac's source of Claude Code,
the owner chose "Homebrew claude-code (stable)",
against the recommendation of Claude Code's own installer.
The option's text:
"`brew install --cask claude-code`.
Pros:
skips releases with major regressions.
Cons:
about a week behind the latest you use today,
and no automatic updates."
So the Mac's `claude` comes from that cask and moves only with `brew upgrade claude-code`.

## When the held old issues may start

The owner chose "Wait for the Mac too",
against the recommendation to start them once the repository and the Linux workstation are clear.
The option's text:
"The old issues wait until Mise is also gone from the Mac.
Pros:
matches \"completely\" in the widest sense.
Cons:
they wait on chromapm's macOS support,
which has no date."
So the owner's hold of 2026-12-18,
"Sorry,
changed my mind - the old issues must not be started before mise is completely removed.",
is read in its widest sense:
the held old review issues start only when Mise is gone from the repository,
this workstation and the Mac.

## Who removes the Mise package from this workstation

Mise on this workstation is the pacman package `mise` (2026.12.12-1.1,
explicitly installed,
required by nothing),
and removing it needs `sudo pacman --remove mise`,
outside the sudo uses the owner had authorized.
Asked at about 15:27 on 2026-12-19,
the owner chose "You remove it (Recommended)".
The option's text:
"I run `sudo --non-interactive pacman --remove mise` once the units and shell no longer use it,
then check that `command -v mise` prints nothing.
Pros:
no wait for you;
undone with `pacman --sync mise`.
Cons:
one sudo use beyond your standing list."
The same question named the rest of step 13 as account work done and reported:
the two Mise lines leave `~/.bashrc`,
the daily-update unit and the portfolio preview unit stop running `mise run`
(the preview keeps the same `python3` server on port 4173),
and Mise's folders are copied aside before they are deleted.

## file-enforcer's watch at login

The owner chose "Start watch at login (Recommended)".
The option's text:
"A systemd user service starts `file-enforcer watch` over the main checkout at login;
the session-start hook and the push checks' file check stay as backstops.
Pros:
generated files follow sources within seconds all day.
Cons:
one more always-running process;
a future watch defect would write generated files with no command run."
The evidence the question gave is the second overnight trial,
recorded in `package/file-enforcer/core-rust/README.md`,
section "Running watch all day".
This answers the owner's words of 2026-12-16,
"we'll enable it and run it as a service at login once we are more confident in it",
recorded in `doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md`.

## Other open work goes before the held issues

At about 16:16 on 2026-12-19,
with Mise gone from this workstation and the Mac and only the clean-checkout check left of the gate,
the owner wrote:
"I'm still seeing you have lots of tasks and initiatives and whatever that aren't relevant to the held issues?
Why don't you handle them first?
I'm doing this because splitting your attention is bad for everyone."
So before the held issues start,
the coordinating session finishes,
hands to its own record,
or puts to the owner every open task and initiative outside them,
and starts no new initiative of its own meanwhile.

## Six answers on the open work outside the hold

At about 16:52 on 2026-12-19 the owner answered six questions in the question tool,
each quoted here with the option chosen.

- **`AGENTS.md` gains rule `SYO`:**
  "Add SYO as written (Recommended)".
  The rule text is "Stop or remove only processes,
  units and containers you started,
  known by a name or ID you recorded at start;
  never one because `ps` or `podman ps` lists it."
  It answers an agent stopping another session's container test gate at test 8446 of 9199.
- **`AGENTS.md` gains rule `KDT`:**
  "Add KDT as written (Recommended)".
  The rule text is "Never set `GIT_AUTHOR_DATE`,
  `GIT_COMMITTER_DATE` or `--date`;
  a label naming a commit's time names one already made,
  never the commit that writes the label."
  It answers fifteen commits whose dates an agent set to match their labels.
- **Rule `MD1` becomes one clause per line:**
  "One clause per line (Recommended)".
  The rule,
  the line-break fixer and the swept tree now agree.
- **The mended OpenSnitch kernel program is installed on this workstation:**
  "Install the mended patch (Recommended)".
  The session builds and installs it as root,
  keeps the package it replaces so it can be put back,
  and records the install in
  `doc/troubleshooting/opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md`.
- **The IVPN split-tunnel reproduction repository is created in the owner's account:**
  "Create it (Recommended)".
  It starts private and is made public only after two CI runs fail on the asserting step
  and the session has read every file,
  commit and author line.
  Filing the report stays a separate decision of the owner's.
- **The committed `/home/` paths are cleaned before the held issues start:**
  "Now,
  before the held issues".
  The session had ranked "After the held issues" first,
  because the names leak nothing about the owner;
  the owner's pick fixes the rule breach first,
  and the session builds it.

## How the package commands reach an interactive shell

At 17:05 on 2026-12-19 the owner found `pi` missing in fish in `~/Monochromatic`
("Did you break this?").
Removing Mise had removed the `mise activate` lines that put the package bin folders on `PATH`,
and nothing took their place in an interactive shell.
The session first wrote a fish function for `pi`;
the owner wrote "No I do not want bash or fish fn.",
"It's fine for pi to only work in ~/Monochromatic"
and "The file-enforcer path sync was part of our solution to this problem.",
and,
asked in the question tool how plain `pi` should reach the shell,
answered "Put something at the end of ~/.bashrc and ~/.fishrc to do this.
My fn objection was to pi as an fn specifically."
So the end of `~/.bashrc`,
and of `~/.config/fish/config.fish` just above its `before-enter` lines that must stay last,
reads the folders file-enforcer lists in `.cache/package-bin-dirs.json` with `jq`
and appends each under `~/Monochromatic` to `PATH`,
behind every other copy,
as the machine-wide toolchain's fish line does.
Measured at 17:13:
`pi --version` printed 1.10.0 from a new fish and a new bash,
in the checkout and outside it,
`git` stayed the account's own copy,
and a nested bash added no folder twice.

The first version of those lines matched the folder names with a regular expression
(fish's `string match --regex`,
and `sed` in bash).
The owner then wrote "I'm banning regex in fish and bash.",
so both read the list with `jq --raw-output '.[]'` instead.
Asked whether `AGENTS.md` gains a rule for the ban,
the owner answered "No rule,
just these two files".

Pi's start then warned that `file-enforcer` and `pants` were not on `PATH`
(the owner:
"Did you break this too?"):
Mise had also put the launcher's fixed folders,
`.cache/chromapm-bin` among them,
on `PATH`.
The lines now append the folders `package/environment/launcher/repository-declaration.json` declares,
then the package folders,
and from a clean environment both shells found `pi`,
`pants` and `file-enforcer` while `git` stayed the account's own copy.
The owner then wrote "Eliminate jq too.
Make file-enforcer write files that bash and fish then load."
So file-enforcer gained the `shell-path` rule,
which writes one bash file and one fish file holding no regular expression,
and the two shell files only `source` them.
At 2026-12-19T18:01:36-05:00,
with file-enforcer's command line 0.1.4-alpha.9 and core 0.1.3-alpha.9 released,
locked and installed,
and the login watch restarted on the new binary,
the rule went into `file-enforcer.config.jsonc` (`4336f14b977`) and wrote `.cache/path.bash` and `.cache/path.fish`;
`bash -n` and `fish --no-execute` passed on them,
and they name no `jq`,
`sed`,
`grep` or `awk`.
The `jq` blocks in `~/.bashrc` and the fish configuration were replaced by a `source` of those files,
with the earlier text kept in `~/.local/share/monochromatic-dev/mise-removal-2026-12-19/` as
`bashrc.before-path-file` and `config.fish.before-path-file`.
From a clean environment with only the system `PATH`,
bash and fish both found `pi`,
`pants` and `file-enforcer`,
`node` resolved to the distribution's `/usr/bin/node`,
`pi --version` exited 0,
and `bash --norc` found no `pi`.
The desktop notification the owner asked for ("Send a desktop notification whenever pi is fixed.")
was sent at 18:08:29.

## Node comes from the distribution on a distribution that is not immutable

At about 17:17 on 2026-12-19,
told that an interactive shell now finds `/usr/bin/node` before the checkout's locked copy,
the owner wrote:
"Picking up system node rather than locked node is good behavior:
We're supposed to prefer system pms on non-immutable distros
and we aren't even supposed to install locked latest node at all
and we are supposed to remove it too."
Measured then:
`/usr/bin/node` was v26.15.1 from Arch's `nodejs` 26.15.1-2,
the same version as the lock's `node` row,
yet `.cache/chromapm-bin/node` linked to chromapm's own copy under `~/.local/share/monochromatic-dev/toolchain/node/`,
which held four versions (26.13.1 to 26.15.1,
449 MiB).
The row lists `node`,
`npm` and `npx`,
and Arch ships `npm` and `npx` in a separate `npm` package,
so the rule of `doc/decision/chromapm-adoption.md` (section "Selection on 2026-12-14")
that every primary executable belong to the one matching package ruled the system package out.
So chromapm takes `node` from the distribution on a Linux that is not immutable,
installs no locked `node` there,
and removes the copies it installed.
Told that `npm` and `npx` were what ruled the system package out,
the owner added:
"We don't need npm and npx at all.
Like,
just think about it."
The repository installs with `pnpm`,
so the `node` row lists `node` alone.
On a system without `node`,
the owner wrote:
"No system node:
The install does that if sudo is given,
falling back to a desktop dialog (this is inaccurate language but you know what I mean) managed by the desktop env,
falling back to printing the commands to copypaste."
So chromapm installs the distribution's package itself:
through `sudo` when it works without a password,
else through the desktop environment's authorization prompt,
else by printing the commands to copy.
Inside an agent run,
or with no desktop session,
the prompt is skipped,
because the repository keeps password dialogs off the owner's desktop.
The owner added:
"If the install is launched with sudo,
even if sudo isn't configured to be passwordless,
it should still be able to just install the system packages."
So an install that runs as root because it was launched with `sudo` installs the package directly,
before any of the three routes,
and does everything else as the user who ran `sudo`,
so no link,
cache or toolchain file ends up owned by root.

## The IVPN and OpenSnitch reports are filed

At about 17:52 on 2026-12-19,
with both records' readiness checks complete
(the IVPN reproduction repository public with two runs red on its asserting step;
the OpenSnitch public reproduction's two runs with the mended patch,
stock misjudging 10 of 10 tries and the patch 0 of 10) and both records making no recommendation to file,
the owner answered in the question tool,
each question stating the risk to the poster:

- IVPN:
  "File,
  account name only".
  The option's text:
  the issue and a pull request with the prototype fix from the Aquaticat account,
  the OS field reading CachyOS Linux rolling,
  no real name in the text,
  disclosing AI assistance and what was checked.
- OpenSnitch:
  "File issue and pull request".
  The option's text:
  the issue and a pull request with the mended patch from the account,
  disclosing AI assistance,
  the measurements,
  and that the form for kernels before 6.16 was never run.

An agent prepares each filing in a fork under the account and posts nothing;
the coordinating session reads every text and opens the issue and the pull request.

## Google Cloud joins mvm behind the local machine and Beam

At about 17:35 the owner asked:
"And check if gcloud can substitute Beam."
Two runs of one brief studied it,
and the page `doc/planning/google-cloud-in-place-of-beam.md` holds the answer:
Compute Engine can do most of Beam's work after an `mvm` backend near the Beam or OVHcloud backend's size is built,
and the project's global `CPUS_ALL_REGIONS` of 32 is about Beam's 30-vCPU plan.
Asked in the question tool at about 18:14,
the owner answered "Full backend,
Beam overflows to gcloud.";
the option's text was a fifth `mvm` backend for Compute Engine
(spot first,
standard on refusal,
IAP or Cloud NAT,
quota waiting,
`run-commit`),
starting with one probe machine in the project to measure startup,
disk weight and price.
Asked when a machine asked of Beam goes to Google Cloud,
the owner answered "Capacity and outage (Recommended)":
when Beam refuses for capacity or the account's vCPU limit,
and when Beam's API fails or times out;
`mvm` records which provider each machine went to,
names it in its answer,
and waits or refuses when Google's quota is also full.
Minutes later the owner wrote:
"mvm should have a virtual provider that's local -> Beam -> gcloud."
So the overflow is a virtual provider that callers name,
trying this machine first,
then Beam,
then Google Cloud.
Leaving the local machine follows the standing rule `LXO` in `AGENTS.md`:
local resources first,
external ones once 60% or more of any one resource is in use or the work cannot run locally.
(Since 2026-12-25 the line is 50%,
and the rule names the busy disk among the resources:
"Change the 60% rule to 50% and make it explicitly spell out disk (as in `busy`) too."
The same night it also came to send out work that would push a resource here over 75%.)

### The design's questions, answered at about 18:40

The design page `doc/planning/mvm-google-cloud-backend-and-the-local-beam-google-provider.md` put five questions.
Question 5,
whether local `run-commit` is built,
is settled by the owner's own order "local -> Beam -> gcloud",
so it is built and was not asked.
Asked in the question tool:

- Network:
  "IAP and Cloud NAT (Recommended)":
  no external address,
  SSH and file transfer through an IAP tunnel,
  outbound traffic through Cloud NAT;
  the option named the IAP firewall rule,
  the IAP tunnel role and the Cloud Router and Cloud NAT it needs.
- Identity:
  "Your gcloud login (Recommended)";
  the machines themselves get no Google credential.
- Region:
  "global,
  everywhere,
  auto fallback."
  in place of the three offered:
  no default region;
  `mvm` tries regions and zones itself and moves on when one refuses.
- `run-commit` templates:
  "A kept disk (Recommended)".
  A persistent disk lives in one zone,
  so a `run-commit` run for a worktree tries its kept disk's zone first
  and,
  when that zone refuses,
  falls back to another zone and prepares there from the start.
  An earlier wording of this record,
  committed at 18:42,
  made the kept template a global snapshot per worktree;
  that was the coordinating session's idea,
  not the owner's answer,
  and whether to keep a snapshot as well is open.

## Vercel AI Gateway and Vercel Token Pass are two providers in Pi

At about 18:04 the owner wrote:
"Split vercel into 2 different vercel in pi:
AI Gateway and Token Pass.
This is so I can use token pass for token pass models and general AI gateway key for others."
A plugin adds the provider `vercel-token-pass` beside Pi's built-in `vercel-ai-gateway`,
with its own key and Token Pass's featured models.
Asked whether those models also stay listed under AI Gateway,
the owner answered "Under both",
against the recommendation to list them only under Token Pass;
a general key reaches them through Token Pass first and falls back to paid credits.
At about 18:17 the owner added:
"Trial ember 1.1 in vercel AI gateway in Pi too.
Should have fewer rate limits."
so the muse-ember-1.1 trial runs on `vercel-ai-gateway/meta/muse-ember-1.1` as well as on Vertex.

## What a run costs, and Neuralwatt's free daily energy first

At about 18:20 the owner asked whether Ember is cheaper and faster than DeepSeek
"(with DeepSeek's subsidization of our DeepSeek providers)",
then corrected a report that gave the DeepSeek writer's run a cost of zero:
"You're supposed to calculate DeepSeek's cost by doing the math and not stop at 0."
and gave the plans:
Qwen Token Plan Pro at USD 124 a quarter,
Synthetic Bigger at USD 300 a month,
OpenCode Go Plus at USD 40 a month,
and Neuralwatt Max quarterly
(USD 550 a quarter by Neuralwatt's pricing changelog),
adding "Be careful with Neuralwatt:
I have a lot of Overage on that".
Asked to add a rule that prices a flat-rate plan's usage,
the owner answered "Don't add".
The owner then wrote "Of course per run.":
model trials compare what each run costs.
A run on a plan costs the plan's share of list price times the run's tokens at list price,
the share being the plan's fee and overage over the list value it served in the same period;
over 2026-11-19 to 2026-12-19 that share was about 11% for the Qwen plan,
14% for OpenCode Go,
46% for Synthetic and at least 86% for Neuralwatt,
valued at Qwen Cloud's pay-as-you-go DeepSeek V4.1 Flash prices.

Asked whether the writer should use Neuralwatt's free daily energy
(825 Wh a day on DeepSeek-V4.1-Flash and GLM-5.3-Flash,
not `-speed`,
until 2027-03-31,
of which 13 Wh was used on 2026-12-19) before the paid members,
the owner answered "Free energy first (Recommended)":
the writer's router asks Neuralwatt first while the day's free energy lasts,
read from Neuralwatt's quota API,
then falls back to its order;
whether the flex member counts as DeepSeek-V4.1-Flash for the promotion is checked first.

## The virtual model spends the allowance that expires first

At about 18:40 the owner asked "My synthetic has no burn recently.
Why?".
The writer and reviewer ask their members in a fixed order,
Qwen's token plan,
Synthetic,
OpenCode Go,
Neuralwatt flex,
and move on only when one refuses.
The Pi session files showed Qwen answering ten writer calls from 2026-12-07 to 2026-12-17 while Synthetic carried the work,
then answering every call from 11:00 on 2026-12-18 with no refusal,
so Synthetic had one call on 2026-12-19.
Synthetic's `GET /v2/quotas` answered at 18:41 with `planWeeklyLimit.percentRemaining` 99.98 and `nextRegenPercent` 2,
and its pricing page says its credits "regenerate over the week",
so each regeneration tick while the balance is full is lost,
about USD 10 a day of the USD 300 plan.

Asked how the virtual model should order its members,
the owner answered "Spend what expires first (Recommended)",
whose option read:
"The router reads each plan's quota API (Neuralwatt's daily free energy,
Synthetic's regenerating credits,
Qwen's monthly credits,
OpenCode Go's usage) and asks first the member whose unused allowance is lost soonest,
then the rest in today's order."
The owner added:
"Make the virtual model prefer Synthetic while its quota is sitting at full,
because it uses continuous refill model."
and "And if only changing the virtual model isn't enough,
then we have bigger problems.":
the change is made in the virtual model alone,
and a need to change anything else is reported as a problem of its own.
This takes in the Neuralwatt free-energy answer recorded under "What a run costs,
and Neuralwatt's free daily energy first",
and the agent building that answer carries both.

Asked whether Synthetic's Infinite mode (`infinite:small:vision`,
DeepSeek V4.1 Flash 1214,
never counted against the plan's limits,
"much slower") should become the writer's member before Neuralwatt's paid energy,
the owner answered "Don't add".

## Ember takes the overflow, and the starter keeps no agent count

At about 18:55,
after the per-run comparison showed Ember dearer than DeepSeek on the Qwen and OpenCode Go plans,
about equal on Synthetic and cheaper than DeepSeek bought outright or on Neuralwatt past its allowance,
the owner wrote "Ember for overflow.".
The coordinating session first read it as Ember taking requests once the plans' allowances were spent,
before Neuralwatt's paid overage,
and sent that to the agent building the expiry order.
The owner corrected it at about 18:58:
"\"Once the plan allowances are spent,
a request goes to Ember instead of Neuralwatt's paid overage.
\" - that's not it.
I'm only talking about parallelizm limits from the providers."
The session then read it as Ember answering only concurrency refusals,
and the owner corrected that too at about 19:00:
"Still wrong.
I meant put Ember as the last member in the pool so we never run out of concurrency."
So Ember is the last member of the virtual model's member list,
which the writer and the reviewer share,
asked after every other member has refused for any reason,
with the other members in the expiry order;
both earlier readings were withdrawn from that agent's task through its `inbox/`.
The route is Vercel AI Gateway (`vercel-ai-gateway`,
`meta/muse-ember-1.1`),
chosen because it was cheaper and faster than Vertex in both trial pairs and met no rate limit where Vertex met 72;
a veto of that route is the owner's.
Until the change lands,
overflow writers stay where the Pi skill sends them.

The owner also wrote "And level of \"24\" is arbritrary and probably shouldn't be there.":
the waiting-brief starter's `level.txt` count goes,
and every queued brief starts as soon as it is queued.
Where the work then runs follows `AGENTS.md` rule `LXO`,
local first and elsewhere once a local resource passes 60%,
so no other number takes the count's place.
Agent `starter-keeps-no-agent-count` makes that change.

## The advisor's reviewer list, and Pi rebuilds its plugins before loading them

Asked whether Pi's advisor supports an ordered fallback in its config,
the session found it does not:
`~/.pi/agent/extensions/pi-advisor.json` takes one `defaultReviewerModel`,
and fallback after it follows a ranking that tries the highest expected cost first,
which is how a trial run's advisor call fell from `neuralwatt/mimo-v2.6-pro` to `openai/gpt-6-astra` at USD 0.99.
Offered an ordered list,
the owner answered in place of the options:
"If defaultReviewerModel is an array,
we use only that array,
in order;
else as it is now."
Agent `advisor-default-reviewer-model-may-be-an-ordered-list` builds it,
and the owner asked to be notified when it is done.

The owner asked why every Pi start showed "Reloaded keybindings,
extensions,
skills,
prompts,
themes,
and context files" and interrupted them.
18 of the 19 Pi plugins load from a build,
175 commits touched Pi plugin sources on 2026-12-19,
and `refresh-before-load` rebuilt a changed plugin after the start and then reloaded Pi,
whose reload prints that line.
Offered loading from source (recommended),
rebuilding before load,
rebuilding for the next start only,
or no change,
the owner chose "Rebuild before load":
changed plugins are rebuilt before Pi loads extensions,
holding the start only when something changed,
and Pi is never reloaded.
Agent `refresh-before-load-rebuilds-before-pi-loads` builds it,
first checking from Pi's source that a rebuild in the plugin's factory reaches the later plugins' imports.

## No link for a tool chromapm takes from the distribution

chromapm `0.3.0-alpha.9` was released and installed at about 19:10,
and with the plan's `node` row naming the system package `nodejs` the install linked `.cache/chromapm-bin/node` to `/usr/bin/node`,
removed the `npm` and `npx` links,
and kept its own Node copy while 44 running processes still used it (commit `1ca1f84fe89`).
The owner asked ".cache/chromapm-bin/node we don't need this at all right?".
A fresh shell that loads `.cache/path.bash` finds `/usr/bin/node` before that link,
so only callers naming the link's path use it.
Offered removing the link for node only or for every tool chromapm takes from the distribution,
the owner answered "Every distribution tool (Recommended)":
chromapm makes no link for such a tool,
removes the ones that exist,
and every caller naming such a link's path calls the tool by name;
links stay only for tools chromapm installs itself.
Agent `chromapm-links-no-tool-it-takes-from-the-distribution` makes the change.

The change landed and chromapm `0.3.0-alpha.10` was installed at 20:07:35;
the install removed the checkout's `node`,
`npm` and `npx` links.
Installed user units still named a link for a distribution tool,
which no reader of the repository callers had found:
`toolchain-daily-update.service` and `pi-plugins-refresh.service` named `.cache/chromapm-bin/node`,
and `claude-cpu-watch.service` and `kopia-snapshot-all.service` named the global exposure links of `node` and `kopia`.
The refresh unit failed with status 203 at 20:08:55.
At 20:12:05 and 20:15:22 the coordinating session changed each installed unit's `ExecStart` to the distribution's program,
as handover section "Unit files changed by hand on 2026-12-19 from 20:12:05" in
[what to check after the owner's next reboot](../handover/what-to-check-after-the-owners-next-reboot.md) records.

The session then briefed an agent to make chromapm keep a link that an installed unit still names.
Told of it,
the owner quoted it before 20:39:53,
"makes chromapm keep a link that an installed systemd unit still names",
and wrote "that sounds backwards."
It is:
keeping such a link keeps the dependence on it that this decision removes,
and the fault lies with the caller that names a link's path.
The agent was stopped at 20:39:53.
The callers are the units,
now changed,
and the two installers that write units
(`package/monorepo-task/core-exec/src/daily-update-timer-install-logic.ts` and
`package/pi-shared/subagent-driver/src/the-pi-plugins-rebuild-unit.ts`),
which write the `node` the installing `PATH` finds:
that `PATH` holds `.cache/chromapm-bin`,
which no longer holds `node`,
and not the global exposure folder,
so they write `/usr/bin/node`.

The owner then wrote:
"Add an agent md rule to look forward always.
Not the correct phrasing.
You rephrase and keep it as generic as possible."
`AGENTS.md` rule `FWD` says it:
when a change breaks something that relied on what it replaced,
move that thing onto the change
(its reason is in `doc/philosophy/agents.md`).

## The reboot comes before the held issues

Between 20:08:35 and 20:10:01 the owner wrote:
"Reboot before starting all the held issues.
You may just reboot on your own because I have nothing else of value running."
So once the open work outside the held issues is handled,
the coordinating session commits and pushes,
reboots this workstation itself with `sudo --non-interactive systemctl reboot`,
and starts the held issues after the boot,
from [what to check after the owner's next reboot](../handover/what-to-check-after-the-owners-next-reboot.md).
The reboot is also the next login that the unit files changed without a manager reload wait for.
The reboot happened at 2026-12-19T20:51:57-05:00,
which ended the hold;
issue 7038 started first at 21:36.

## AWS joins the lineup when local, Beam and Google Cloud are all full

Between 20:56:48 and 20:58:01 the owner wrote:
"Whenever local,
beam,
google are all filled,
tell me and add aws to the lineup."
So when the virtual provider of
[mvm's Google Cloud backend plan](../planning/mvm-google-cloud-backend-and-the-local-beam-google-provider.md)
finds no room on this machine,
at Beam or at Google Cloud for a create,
it tells the owner,
and that refusal is when an AWS backend is built and added after Google Cloud.
The plan's round 4,
which builds the virtual provider,
carries the telling as part of what it must do.
How AWS works in mvm (credentials,
regions,
machine kinds) is not decided;
it is designed and put to the owner when that refusal first comes.

That refusal came on 2026-12-24 at about 23:20-05:00,
for a machine of eight processors:
this workstation's processor was at 99 per cent (line:
60),
Google Cloud refused for its limit of 32 processors,
all 32 of them in use,
and Beam's machines held 28 of the account's 30.
Nobody was told by `mvm`,
because only a `create` sends the notification and this was a `run-commit`
(being mended with [issue 7297](https://github.com/Aquaticats/Monochromatic/issues/7297)).
The owner asked at 23:35 whether the bar is met.
The design was put to the owner on 2026-12-25 and answered the same night
([design and answers](../planning/mvm-aws-backend-what-it-needs-and-what-the-owner-decides.md)):
sign-in through IAM Identity Center,
the limit "Take what AWS reports,
no matter how high/low.",
`mvm` makes and keeps the free standing things,
and a standing yes for paid runs with the bounds of the one for Google Cloud.

## Btrfs and ZFS run on Beam

Asked how Beam was doing,
the coordinating session listed missing btrfs support among Beam's limits,
reading the title of `doc/troubleshooting/beam-kernel-without-btrfs-modules.md`,
though the wrapper's btrfs tests already run on Beam on modules built for its kernel
(`doc/planning/any-work-of-this-repository-runs-on-beam.md`,
section "What cannot run there today").
The owner then wrote,
before 21:35:31:
"Didn't I say to make it support btrfs and zfs anyway?",
which the earlier "Everything should be able to run on Beam."
already said.
ZFS was the part not done:
issue 7038 records a workaround verified by hand on one Beam machine and not yet in the real-ZFS guest recipe.
Issue 7038 was started at once,
as the first of the held issues.

## The cheapest available machine is always chosen

The owner wrote,
after being told that Google Cloud's Montreal spot `n4-highcpu-4` costs 0.02964 USD an hour against Beam spot's 0.0360:
"Always choose the cheapest available machine.
This means we'd have to write more region code,
but it's fine."
So the virtual provider of
[mvm's Google Cloud backend plan](../planning/mvm-google-cloud-backend-and-the-local-beam-google-provider.md)
orders the machines it may make by price across every provider and region,
in place of the fixed order local,
then Beam,
then Google Cloud:
a fitting machine of the lowest hourly price that answers is made,
and a capacity refusal moves to the next price up.
This workstation stays first while its resources are under the line of `AGENTS.md` rule `LXO`,
as it costs nothing by the hour;
when every machine refuses,
the owner is told and AWS joins the lineup,
as section "AWS joins the lineup when local,
Beam and Google Cloud are all full" says.
Prices are read from each provider's own price list,
at the choice or from a dated copy that is refreshed,
never typed into the code.

## The coordinating session decides when an alpha skips its gate

The owner wrote,
before 21:51:07,
while `0.6.1-alpha.120` was being prepared:
"This session:
Use your judgement on whenever to skip the gate for alphas for overall faster movement."
This loosens the earlier "Gate after release" for alpha releases of this session:
the coordinating session runs the gate when an alpha carries changes its landing checks did not cover,
and skips it when the landing's checks covered the change and waiting would hold back other work.
`0.6.1-alpha.120` is the first alpha released without a gate:
its one change,
the staging-claim fix,
passed the package's unit tests when it landed,
and the release frees the worktrees made before the reboot.

## Read-only sudo needs no question this session

Asked whether to keep journald's evidence and then rotate the journal
(journald had stored no system entry since the reboot),
the owner chose "Evidence,
then rotate (Recommended)",
and wrote,
before 21:56:22:
"I'm giving standing authorization for sudo commands that are read-only this session.
You still have to ask me when you want to run sudo something that could burn and crash."
So the coordinating session runs read-only `sudo` commands
(reading the kernel ring,
a process's open files,
logs and journal files) without asking,
and still asks before any `sudo` command that changes state.

## No program named import on this workstation

A shebangless script run as shell turns its first line `import ... from 'node:fs'` into ImageMagick's screen capture,
which left a 258,700,052-byte capture named `node:fs` in an agent's worktree on 2026-12-17
(`doc/troubleshooting/shebangless-bin-shell-fallback.md`).
Asked which fixes to build,
the owner chose only "Remove the import name (Recommended)",
over shadowing `import` on `PATH` and guarding agents' commands against shebangless files.
So `/etc/pacman.conf` holds `NoExtract   = usr/bin/import` and the link is deleted;
`magick import` still takes screenshots.

The owner then asked whether `before-enter` was built wrong because it does not help here.
It was built as designed:
it reads a line a person types at an interactive prompt,
while agents run commands without a line editor,
and the capture comes from the file a typed line runs,
which the typed text does not show.

## Unit tests read the build, and a test task builds nothing

Before 22:29:20 the owner wrote,
of issue 1658's premise that unit tests reading their package's build must run after it:
"that issue is invalid under our model.
Did you not realize that?"
The model is the testing skill's:
unit tests import the built `dist`,
`//:buildAndTest` builds and then tests,
and `//:test` runs when `dist` is already fresh.
Issues 1658 and 6637 were closed as not planned.
Asked about the guard in `package/monorepo-task/core-exec` that makes 23 packages' test tasks build first,
the owner chose "Remove guard and build steps (Recommended)".
Asked about a rule against acting on a premise the project's model contradicts,
the owner answered "Reword it to be more generic.
This doesn't just apply to 'briefing' and 'issue'.",
which became rule `IPM` in `AGENTS.md`,
and wrote:
"Do better from now on,
just generally.
Don't waste my money or anyone's compute."

## Work that can run in a container never runs in a virtual machine

Asked whether mvm's cheapest-first lineup should also offer containers for work that fits,
the owner answered,
before 22:37:31:
"Oh my god I said this many many times.
Don't waste anyone's money or compute.
Container support was obviously necessary.
For all hosts who provide containers.
And work that can run containers shouldn't run in VMs!"
So every host that offers containers gets a container route in mvm,
this workstation's Podman included,
and a job runs in a container unless it needs what only a virtual machine gives;
the cheapest-first order then chooses within the kind the job needs
([the plan](../planning/mvm-google-cloud-backend-and-the-local-beam-google-provider.md),
round 4b).

## Cutting waste is automatic

Before 22:38:29 the owner wrote:
"Make the don't waste anyone's money or compute rule stronger.
Reducing waste should be automatic."
So rule `BG1` in `AGENTS.md` now says to cut waste unasked.
A second rule,
`BG4`,
listed a cheapest-first order;
the owner wrote "BG4 is redundant and obviously so.",
since `BG1` and `BG3` already say it,
and it was removed the same evening.

## Blocking on the owner beats a wrong path

After two runs that went down wrong paths the same evening
(issue 1658's agent and remote work kept on virtual machines),
the owner wrote,
before 22:46:11:
"Update the rule about asking me to say it's almost always better to block on me rather than going down a wrong rabbit hole."
So rule `ASK` in `AGENTS.md` now says to block on the answer to a choice no measurement or record settles,
because waiting almost always beats a rabbit hole.
The first wording said "a wrong path";
the owner corrected it,
before 22:47:43:
"There is a reason I used 'rabbit hole' instead of path:
You're supposed to make the wording imply only long paths are included."

## Each word the owner chooses may carry meaning

After the session rewrote the owner's "rabbit hole" as "a wrong path" in rule `ASK`,
losing that only long paths were meant,
the owner wrote,
before 22:49:00:
"Add an AGENTS.md rule to assume every word choice of mine could be meaningful - but that's not a ban on paraphrasing."
That became rule `OWC` in `AGENTS.md`.
(Renamed `OWV` on 2026-12-19,
after the owner wrote "Hey,
OWC is Other World Computing.":
a code must not read first as a company.)

## A standing yes for billed Google Cloud runs

Asked whether the sessions and the agent rounds they start may make billed Google Cloud machines and jobs,
the owner chose,
answered at 2026-12-20T07:59:40-05:00,
"Standing yes,
bounded (Recommended)",
whose text was:
"the provider can use Google Cloud whenever it is cheapest,
with no question each time.
Bounds copied from your OVHcloud yes:
only names starting mvm- in the one project,
each deleted by the run that made it,
at most six alive at once,
and leftovers listed and deleted at each round's end.
Regions follow your earlier 'global,
everywhere,
auto fallback.'"
The question also told the owner that round 4b had already made one small billed Cloud Run job under the session's own brief,
before this answer.
So the live `mvm --backend gcloud run-commit` that round 6's done-when names may run,
and so may every later Google Cloud run inside those bounds.

## A daily update finishes within a minute

Recorded at 2026-12-20T09:16:35-05:00.
Told on 2026-12-20 that a run of the daily update takes over an hour,
the owner wrote "Why so slow?",
and then:
"What work is the daily update doing such that is would run for AN HOUR?
I'm expecting each to finish within a minute?"

Asked which "each" is meant,
beside the measured facts
(a run type-checks or lints all 274 packages twice,
the complete runs of 2026-12-17 and 2026-12-18 took 1 h 34 min and 1 h 15 min,
and of the single checks 206 took under 10 s,
49 took 10 to 60 s and 16 took over a minute under a CPU cap of two threads),
the owner chose "Each whole run (Recommended)".
That option's text was:
"One daily update,
start to end,
finishes in about a minute.
Checking every package twice cannot do that,
so the run would check only what the update moved and take "already failing" from results recorded earlier;
that is a redesign I would write up for your yes before building.
Gives up:
a full re-check of untouched packages on every run."

What this settles:
the requirement is the whole run,
start to end,
in about a minute;
and the redesign is written up under `doc/planning/` and waits for the owner's yes before anything of it is built.
What it leaves open:
how "what the update moved" is found and where "already failing" is recorded were named by label alone,
so each is explained in that write-up and needs its own yes.
The measurements are in issue 7117.

The first cause measured was the unit's CPU cap of two threads.
Its fix renders the cap from the machine's threads less four,
and installing it reloads the user's service manager,
so the owner was asked on 2026-12-20 and chose "Install now (Recommended)";
it was installed at 2026-12-20T09:41:34-05:00.

The two options not chosen were "Both" (the run in about a minute and no single check over a minute)
and "Each single check" (each check within a minute while the run may take longer).

## The rest of the tsrs move starts, stable release first

Recorded at 2026-12-20T09:24:16-05:00.
On 2026-12-20 the owner asked "How are we doing on tsrs?".
The answer given was measured that morning:
every package type check runs on `tsrs` `7.1.0-rc.5` since 2026-12-17
(213 `BUILD` files call it and none calls `tsc`),
type-aware lint still runs on `oxlint-tsgolint`,
two Oxlint plugin packages (142 files) still use the `typescript` API,
stable `7.1.0` was released on 2026-12-18,
and that day's daily update left the release candidate in place.

Asked whether the rest of issue 6965 starts now,
given the word of 2026-12-19 to start no new initiative,
the owner chose "Stable first,
then move (Recommended)".
That option's text was:
"Agents first find why the daily update kept rc.5 and move the repository to tsrs 7.1.0,
re-running the type-check comparison;
then,
in the plan's order,
move the two plugin packages to the tsrs API,
switch type-aware lint from oxlint-tsgolint to tsrs-lint (with crash detection for Rust panics),
and last the watch task,
IDE path and mutation-test container.
Each step lands on its own with its checks.
Changes permanently:
the lint backend and the plugins' compiler dependency.
Gives up:
nothing measured so far;
five upstream bugs the plan lists stay open risks."

So the order is settled and each step is its own landing.
The plan pages are `doc/planning/type-checks-and-type-aware-lint-on-tsrs.md`
and `doc/planning/type-aware-lint-backends-and-tsrs-api-on-this-repository.md`.
The two options not chosen were "Move now on rc.5" and "Hold".

## What we ship is hardened against misuse deterministically, before and after

Recorded at 2026-12-20T10:02:01-05:00.
On 2026-12-20,
told that eight Pi starts of another session had died of a launch option read in another unit than its caller meant
(`--cpu=2`,
two processors to the caller and two percent to the launcher),
the owner wrote:
"We need to make our stuff better against potential misuse.
Both before and after."

The coordinating session answered with two rules in `AGENTS.md` and a third on a Pants goal.
The owner rejected that:
"No do not add the misuse rules to agents .md .
I said about our stuff better against misuse deterministically."
The three rules were taken out the same hour,
and their codes are retired in the local list of forbidden strings.

What holds:
the hardening is made in what we ship itself,
by a program and not by an instruction to an agent.
Before a misuse,
that is a refusal in the code,
a name that carries its unit,
or a test or lint that fails;
after one,
it is what the program reports,
how it exits and what it leaves behind.
A rule for agents is no answer to a misuse.

One correction stayed in `AGENTS.md`:
its rule on installing tools named `pants --no-pantsd export-codegen //:chromapm.install`,
under which Pants matches nothing for that target and exits 0;
it names `pants --no-pantsd run //:chromapm.install` now.

## As few concurrency locks as possible

Recorded at 2026-12-20T10:10:07-05:00.
On 2026-12-20 the owner wrote:
"Add use as few concurrency locks as possible to AGENTS.md".

The repository already had a rule on locks,
`NLK` ("lock-free first",
and an unavoidable lock covers the smallest unit with its reason beside it).
The owner's words were put at its head and no second rule was added,
so one rule says it:
"Use as few concurrency locks as possible:
lock-free first ...".
The reason is in `doc/philosophy/agents.md`.

Not decided by these words:
which existing locks go.
The daily update's run lock,
under which the Git wrapper parks merges (issues 7054 and 7116),
is the first to weigh against the rule.

## A worktree add goes through while another command holds the index lock

Recorded at 2026-12-20T10:32:21-05:00.
Issue 7120 reports a `git worktree add` in the main checkout that the Git wrapper ended with a failure,
"the main checkout cannot be the source of a clone:
index.lock exists",
while another session's commit was landing there;
the same command made the worktree three seconds later.
On 2026-12-20 the owner wrote:
"Resolve #7120 - the git wrapper should handle this smoothly and not reject."

What holds:
an add that meets another command's `index.lock` in its source ends with the worktree made,
and its caller neither repeats the command nor reads a refusal.
The repository's rule on locks bounds how:
the add takes no lock of its own for it,
and a way that needs no wait comes before one that waits.

Not decided by these words:
what a removal does when it meets a held `index.lock`,
which the package's README lists among the states a removal still refuses.

## Merges land while the daily update runs

Recorded at 2026-12-20T10:45:11-05:00.
While the daily update runs,
the Git wrapper parks every merge to `main` on a side ref and promises to land it afterwards.
On 2026-12-20 the update ran 43 minutes,
another commit moved `main` meanwhile,
and one parked merge could not land by itself,
because commits here are signed and the wrapper does not sign a merge it makes again (issue 7116).
Asked through the question tool what should happen to merges during the daily update,
the owner chose "A:
Land during update (Recommended)".
The option's text:
"How:
the wrapper stops parking merges while the update runs.
Instead the update reads the dependency catalog again just before it writes it and never writes over an entry a merge added,
which is the loss the parking was built to prevent (issue 7054 named this way;
it is not built or measured).
Pros:
no parked merges,
no lock,
nothing to sign.
Cons:
needs an agent to first prove that guard,
and I come back to you if it cannot be made sound;
a check that fails because a merge landed mid-run could be blamed on the update.
Ranks first because it removes the cause."
The three options not chosen were "B:
Keep parking,
wrapper signs",
"C:
Keep parking,
tell its session" and "D:
Drop it once main moved".

The answer covers merges during the daily update.
A merge saved for another cause,
such as another program's live `index.lock`,
is not decided by it.

## A daily update in which a step failed ends with a failing status

Recorded at 2026-12-20T10:45:11-05:00.
A failed step of the daily update left the run a success,
and only the journal and one desktop notification said otherwise (issue 7118).
Asked whether such a run should also end with a failing status,
the owner chose "A:
Failing status too (Recommended)".
The option's text:
"How:
the run still does its other steps and lands what it can,
then exits 1,
so `systemctl --user status toolchain-daily-update` shows failed;
one issue is opened or updated for the step.
Pros:
nothing reads a failed step as success.
Cons:
a night that landed everything else is shown as failed.
Ranks first because the status tells the truth."
The option not chosen was "B:
Issue only,
status success".

## `mvm --memory` keeps its name

Recorded at 2026-12-20T10:45:11-05:00.
`mvm --memory 8` means 8 GiB and its name does not say so;
no real run has gone wrong on it.
Asked whether the option should carry its unit,
as the launcher's `--cpu` does since the owner's answer of the same day
(`doc/decision/owner-answer-of-2026-12-20-the-pi-launchers-cpu-option-carries-its-unit.md`),
the owner chose "D:
Keep --memory".
The option's text:
"How:
nothing changes;
the help text goes on saying GiB.
Pros:
no work,
no broken call.
Cons:
the name still omits its unit.
Ranks last."
The recommendation had been to rename it to `--memory-gib`;
the owner gave no reason and none was asked,
because the choice builds nothing.
The three options not chosen were "A:
Rename to --memory-gib (Recommended)",
"B:
Unit in the value" and "C:
Add new name,
keep old".

## Adopted without asking, open to the owner's veto: the landing tool's status

Recorded at 2026-12-20T10:45:11-05:00.
`land-a-finished-branch-onto-main-one-at-a-time --line` printed `DID NOT LAND` and exited 0
(`doc/planning/misuse-shapes-across-what-we-ship-and-what-to-harden.md`,
finding six).
The coordinating session adopted that page's first option without asking:
the command exits non-zero when a specification did not land,
was red or had checks that did not run,
and refuses `--line` with no specification.
Its ground is the owner's word on misuse of the same day,
under which how a program exits after a failure is part of what is hardened.
Only agent sessions call the command.

## No old issue is started for now

Recorded at 2026-12-20T11:00:23-05:00.
The owner asked "Can we parallelize better?".
Measured that morning:
every round on the work the owner had opened that day was running;
the day's 48 finished agent runs had met no rate-limit refusal;
two samples showed 6 and 17 of 30 processor threads busy;
and 246 open issues carried the label `ready-for-agent`,
none of them being worked,
92 of them outside the music player,
the deferred new packages,
Windows and the Mac.
Asked through the question tool which of them to start,
the owner chose "D:
None for now".
The option's text:
"How:
I keep to the work you opened today and start no old issue.
Pros:
no spend on old issues,
my attention stays on #7120 and the rest.
Cons:
the capacity that is free stays unused.
Ranks last for the question you asked,
first for cost."
The options not chosen were "A:
The 18 ready bugs (Recommended)",
"B:
Bugs and documentation (31)" and "C:
All 92 ready issues".

So the instruction of 2026-12-19 stands as it was:
open work is finished or handed off,
and an old issue starts only when the owner names it.

## The wrapper may use the network once when a new worktree's offline relink lacks metadata

Recorded at 2026-12-20T11:00:23-05:00.
Issue 7122 records twelve failed relinks of new worktrees in 26 minutes of 2026-12-20,
because pnpm's local cache lacked metadata for three packages the lock names.
Asked whether the Git wrapper may use the network itself in that case,
the owner chose "A:
Yes,
fetch once (Recommended)".
The option's text:
"How:
only after the offline install failed for missing metadata,
the wrapper runs the same install once with the network (`pnpm install --frozen-lockfile`,
so the lock and pnpm's release-age and supply-chain checks still decide what is accepted),
then goes on.
It says in one line that it did.
Pros:
every new worktree gets its links.
Cons:
the wrapper makes a network call to the npm registry on its own,
which it never did before;
the firewall may ask once.
Ranks first."
The option not chosen was "B:
No,
stay offline and say so".

The answer covers that one case:
a relink whose offline install failed for missing metadata.
It allows no other network use by the wrapper.

## The daily update checks only what it moved, and the design is to be built

Recorded at 2026-12-20T11:09:28-05:00.
The proposal `doc/planning/a-daily-update-that-finishes-within-a-minute.md`,
corrected by its gate read,
found that choosing which checks run cannot bring a whole daily update to a minute:
the update's own steps took 2 min 25 s on 2026-12-20 with no check at all,
and the Rust compiler moved on each of the last seven update days.
Three answers of the owner through the question tool,
between about 11:05 and 11:10,
settle the design.

Asked what the minute should count,
the owner wrote,
in place of the options offered:
"2min 25s is fine."
The options offered and not chosen were "A:
One run,
decide on tonight's numbers (Recommended)",
"B:
Split,
both parts count" and "C:
Only the update step counts".

Asked whether a move of the Rust compiler alone makes the update check every Rust package again,
the owner chose "B:
Nightly only moved crates,
weekly all".
The option's text:
"How:
on a normal night only crates whose own dependencies moved are checked (4 to 35 crates on past nights,
by the proposal's replay of the Git history);
once a week every Rust check runs.
Pros:
short nights,
and a compiler-only break is found within a week.
Cons:
such a break can sit for up to seven days.
Ranks second."
The options not chosen were "A:
Yes,
every Rust check (Recommended)" and "C:
Only moved crates,
always".

The session then put its reading and the resulting design to the owner in one question,
whose text said:
"I read the first as:
the update's own steps need no speed-up.
That settles the design,
and I would now have it built as follows.
One run,
as you chose this morning:
(1) no check pass before the update (that pass took 32 minutes this morning);
"already failing" is taken from a list of failed packages kept on this machine from earlier runs;
(2) the update's three steps as they are,
about 2 min 25 s;
(3) checks only for what the update moved,
plus the packages that depend on those;
a Rust compiler move alone selects nothing,
and once a week every Rust check runs;
(4) a check that fails because the tooling itself failed counts as unknown,
never as a break.
The whole run is then about 3 minutes plus the checks of what moved,
which no run has measured yet."
The owner chose "A:
Yes,
build it that way (Recommended)".
The option's text:
"How:
an agent builds the four points above in the daily update,
each with a test,
and nothing else changes;
the first night after it lands I bring you the run's real length.
Pros:
the 32-minute pass before the update is gone at once;
one run,
one result.
Cons:
the total is about 3 minutes plus checks,
longer on a night many packages move and on the weekly night.
Ranks first."
The options not chosen were "B:
No,
the whole run in 2 min 25 s" and "C:
Wait for tonight's run first".

The yes covers those four points.
Not decided by it:
what a move of the TypeScript compiler or of a linter selects,
which the proposal's own rule leaves as every check that runs the moved tool;
and where the machine-wide tool update runs,
which stays in the run with the owner's "2min 25s is fine.".

## mvm makes the router and Cloud NAT a region lacks, and keeps them

Recorded at 2026-12-20T11:38:46-05:00.
Issue 7128 records real runs of 2026-12-20 in which `mvm --backend gcloud run-commit`,
left to pick its region,
made a machine where the project has no Cloud NAT:
the guest could not reach the network,
and the run failed after more than two minutes.
The owner asked:
"Is NAT something we can just configure?"

The session answered through the question tool that it is plain configuration,
a Cloud Router and a NAT on it,
made per region,
and gave what it had measured and read that hour:
one router and NAT stand,
in one region,
set to hand out addresses automatically for all subnets;
Google lists 43 regions for the project;
the project's quota is 10 routers;
by Google's price list a router is free and a NAT is billed per machine using it (0.0014 USD an hour each),
per gibibyte through it (0.045 USD) and per address it holds (0.005 USD an hour);
and the NAT that stands held no address while no machine ran.

The owner chose "A:
mvm makes it and keeps it (Recommended)".
The option's text:
"How:
the first time mvm picks a region with no router and NAT,
it makes both there (named `mvm-...`,
same settings as the one that stands) and leaves them;
later runs find them.
It checks before it makes a machine,
so no run fails inside the guest after two minutes.
When the quota of 10 routers is full it takes the cheapest region that already has one and says so;
you can ask Google for a higher quota.
Leaves standing:
one free router and one idle NAT per region used.
Gives up:
your bound that each thing is deleted by the run that made it,
for these two kinds only.
How long making them takes is not measured yet;
it is paid once per region.
Ranks first."
The options not chosen were "B:
Set up once in chosen regions",
"C:
Make and remove with each run" and "D:
Only regions that have one".

So the standing yes for billed runs keeps its bounds for machines,
disks and everything else,
and routers and NATs whose names start `mvm-` may stay standing.

## A clean night of the daily update stays silent

Recorded at 2026-12-20T12:18:36-05:00.
The round that built the daily update's selected checks (issue 7117) first made the update send a notification on every night,
titled "Daily update report" on a night with nothing to look at.
Its source was one sentence of the coordinating session's brief,
"The run's report and its notification say what was selected and why,
what was skipped,
what is unknown,
and when the last full Rust pass ran",
which no word of the owner backs.
The option the owner accepted reads "an agent builds the four points above in the daily update,
each with a test,
and nothing else changes",
and before that change a clean night sent no notification.
So the session had it taken out before the branch landed:
what was selected,
skipped and unknown,
and when the last full Rust pass ran,
go to the journal and the run's report on every run,
and into the notification only when one fires for the reasons it fired before.
The session first adopted that without asking,
then put it to the owner through the question tool
(asked at about 12:35 on 2026-12-20,
the answer read at 2026-12-20T16:03:28-05:00):
"Should the daily update notify you on a night when nothing needs a look?"
The owner chose "A:
Clean nights stay silent (Recommended)".
The option's text:
"How:
as it is on main now.
A notification comes only when something needs a look (a failed step,
a newly failing check,
an unknown result,
a held tool),
and it then also carries the selection report.
Every night's report is in the journal of the unit toolchain-daily-update.service.
Pros:
a notification still means something.
Cons:
to see a clean night's selection you open the journal.
Ranks first."
The option not chosen was "B:
Notify every night".

The same round's design makes the first run after the landing one full pass over every check,
because the list of failed packages does not exist yet and that pass writes it.
The option the owner accepted says the session brings the real length of "the first night after it lands";
that night is the full pass,
so the session brings the length of that run and of the run after it,
which is the first normal one.

## A closing word in a commit message gets a warning, and the commit goes through

Recorded at 2026-12-20T16:03:28-05:00.
On 2026-12-20 a commit of the coordinating session quoted an instruction in its message,
the quotation began with a closing word before an issue's number,
and GitHub closed that issue when the commit reached `main` (issue 7124).
`doc/agent/issue-tracker.md` says "Use `Refs #N` in commits and pull requests.
Avoid closing keywords and links that would close the issue on merge.",
and nothing enforced it.
A round built a refusal in the Git wrapper and measured it over thirty days of history:
146 of the 8,283 first-parent commits on `main` would have been refused,
142 of them for one keyword.
The change reached `main` at 12:38:59 and was in no release.

The session put it to the owner through the question tool with those figures and the refusal's sentence
(asked at about 12:35,
the answer read at 2026-12-20T16:03:28-05:00):
"Should the Git wrapper refuse a commit message that would close an issue on GitHub?"
The owner chose "B:
Warn only",
against the session's recommendation.
The option's text:
"How:
the same check,
but the commit goes through and the sentence is printed as a warning.
Pros:
nobody is stopped.
Cons:
issues keep closing by commit message,
including by accident,
and a warning in an agent's output is rarely acted on.
Ranks second."
The options not chosen were "A:
Refuse,
as built (Recommended)" and "C:
Take it out,
allow closing words".

So the wrapper warns and never refuses for this:
the check is the one that was built,
the commit or merge is made,
and the writer sees the sentence as a warning.
The owner gave no reason;
the session reads the choice as keeping issues closing by commit message,
which the thirty days show as the habit,
while telling the writer each time.
The refusal that is on `main` is changed to the warning before any release carries it.

## Two held issues fixed by mistake stay fixed

On 2026-12-19 the coordinating session read the plan's line "the hold covers every old review issue" as leaving other issues free,
and started issues 7022 (aquati.cat dated a post by a commit that only changed a code block's line endings)
and 7030 (three chromapm tests counted the whole machine's processes),
both filed on 2026-12-17,
before the owner's "Hold all old issues (Recommended)" of 2026-12-18T22:51:20-05:00.
Both fixes had landed when the misreading was found.
Asked whether to keep or revert them,
the owner chose "Keep both (Recommended)".
The option's text:
"Leave both fixes on main;
the hold correction stays in the plan.
Pros:
no extra landings,
the two defects stay fixed,
and #7030's fix took a second round to get right,
which reverting would waste.
Cons:
two held issues were worked on before Mise was gone."
The hold itself is unchanged:
every issue filed before that answer waits for the gate in `doc/planning/the-end-of-mise.md`.

## Adopted from earlier answers, not asked again

- "Paused packages,
  historical records and fixtures":
  option 1,
  "Keep their wording as history and check only the live scope",
  is the owner's answer of 2026-12-18 "Keep history as written (Recommended)".
- "What proves a task after `mise.toml` is gone":
  option 1,
  "Reuse the owner's 2026-12-18 probe and masked-field rules for any moved task …
  plus direct Pants runs of representative packages",
  is the owner's answer of 2026-12-18 "Probe,
  create nothing (Recommended)".

The owner may veto either adoption.
