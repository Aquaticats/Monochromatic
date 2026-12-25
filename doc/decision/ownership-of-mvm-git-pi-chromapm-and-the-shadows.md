# Ownership of mvm, Git, Pi, chromapm and the shadows

## Assignment and scope recorded at 2026-12-20T22:03:36-05:00

The owner told Codex,
"I'm assigning you responsibility for mvm and git and pi and chromapm and shadows.
Please pick up everything relevant."

Asked how the [pause on older issues][pause] applies within that scope,
the owner chose
"A.
Reopen relevant older issues,
prioritize active breakage,
and respect separate holds (recommended)."
This resumes work on outstanding issues in these areas.
The assignment does not change the status of unrelated projects or reopen completed GitHub tickets.

Asked about [Windows guests][guests],
the owner chose
"A.
Include mvm Windows guests and keep native Windows and Mac work on hold (recommended)."
This includes guest transfers in issue 7137 and guest agent verification in issue 1109.
(The hold on native Windows and Mac work ended on 2026-12-25:
see "Windows and Mac computers as hosts".)

Codex coordinates integration and runs direct checks.
Pi can work on independent investigations and implementations.
The [handover][queue] records current work and the evidence needed to finish it.

[pause]: owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md#no-old-issue-is-started-for-now
[guests]: owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md
[queue]: ../handover/cli-git-rust-implementation.md

## Starting the shared daemon at 2026-12-21T14:22:38-05:00

For [issue 7156](https://github.com/Aquaticats/Monochromatic/issues/7156)
the owner chose
"A.
Allow only mvm’s exact standard daemon command,
arguments and memory ceiling.
Keep the guard for every other job.
This adds a shared-service exception to maintain.
(Recommended)"

Codex recorded the [cold start options](../planning/mvm-starting-a-shared-libvirt-daemon-under-the-pi-guard.md).
The exception is for the standard `virtqemud` invocation with the limit `mvm` calculates for the host.
A unit name alone does not qualify.
The driver's slice and user manager checks still apply.

## Stopping verified test services recorded at 2026-12-20T23:27:24-05:00

For the merged prompt worktrees in issue 7135 the owner chose
"A.
Stop only verified orphaned test services after checking identity,
inactivity and pending work,
then retry normal removal (recommended)."

This covered services started by other sessions in disposable test repositories.
Active tests,
system services,
unmerged work and the copied draft in issue 7134 stayed outside the permission.
Codex [verified the holders and retried normal removal][holders].

[holders]: ../../package/git-policy/cli/doc/why-git-test-services-held-merged-zfs-worktrees-2026-12-20.md

## One private registry command recorded at 2026-12-21T11:45:37-05:00

For issue 6660 the owner first chose
"A.
Ship both built commands in the private registry package and test them without source files.
This adds two release entry points to maintain.
(Recommended)"

Asked about the scan,
the owner then chose
"A.
Replace `mvm-scan-a-branch` with `mvm scan-a-branch` everywhere.
This leaves one command to install.
Outside scripts using the old name would need updating.
(Recommended)"

Ship both operations through the single `mvm` executable in the private registry.
Checkout commands continue to use the TypeScript source.
The scan keeps its flags and statuses.
There is no standalone alias.

## Delivery checked at 2026-12-21T12:05:10-05:00

Codex implemented the [registry and checkout split][commands] and updated the Pi brief and its tests.
The initial tests failed against the old command.
The full `mvm` unit suite passed with the new command.
After the parser cleanup in `185da13501d`,
Codex rechecked the affected command,
scan,
checkout and repository launcher tests,
TypeScript and Oxlint.
The publisher suite and the Pi driver startup and brief checks passed.
Running the build and checks together once mixed different generated files in a Pants input.
The separate invocations completed.

Codex installed `@monochromatic-dev/mvm-cli@0.0.158` from the [private release][release] outside the checkout.
The install had no `src` folder.
Both help commands and the status controls passed.
The installed program scanned the changes in `06f775dd16f`,
`8498e8472ab`,
`2461c52f050`,
`5020ddde9b0`,
`302ad584599` and `185da13501d` without findings.
The listing was empty so those scans did not verify live provider labels.
After `53c7e5be360` clarified the exit statuses and inherited-file checks,
Codex repeated the fresh install with [the 0.0.159 release][guide].
That install also contained no package source and passed the clean,
finding and refusal controls.
Codex removed the obsolete generated shim after matching its target to the retired script
and closed [issue 6660][use].
The command choice stands as quoted.
This check cites no owner sign-off on the implementation.

[commands]: ../../package/mvm/cli/doc/what-the-mvm-command-runs.md
[release]: https://github.com/Aquaticats/Monochromatic/actions/runs/50852900349
[use]: https://github.com/Aquaticats/Monochromatic/issues/6660#issuecomment-7920107832
[guide]: https://github.com/Aquaticats/Monochromatic/actions/runs/50855110643

## Checking mvm guest downloads at 2026-12-21T15:00:33-05:00

Codex recorded the decisions on [image and installer verification][verify-guests].
The owner answered each question on [issue 194](https://github.com/Aquaticats/Monochromatic/issues/194).

For old cache entries the answer was
"A.
Verify old downloads before use.
If the original digest is unavailable,
fetch and verify a replacement when online.
Offline use can be blocked for an old file.
(Recommended)"

For the Windows Server and VirtIO ISOs the answer was
"A.
Compare both cached ISOs to fresh HTTPS downloads and pin matching copies in the repository.
This costs about 6.9 GB of downloads and requires review when a file changes.
(Recommended)"

For the moving ReactOS build the answer was
"A.
Keep following nightlies.
Identify the first download as unverified,
then record its digest for later corruption checks.
(Recommended)"

Preserve the existing file when a replacement fails verification.
A digest computed from a new nightly does not authenticate that first download.
The existing checks on the guest agent and serial drivers still apply.

[verify-guests]: ../planning/mvm-verifying-images-and-guest-installers.md

## Guest commands and Pi configuration at 2026-12-21T16:03:54-05:00

Codex asked about [the sharing options][share-plan].
The [guest commands issue][guest-commands-issue] concerns `mvm`,
`vmsync` and the mvm MCP server.

The owner chose
"A.
Keep separate commands and packages,
with one shared name checker.
This keeps the releases independent and adds a small shared dependency.
(Recommended)"

For the backend boundary the owner chose
"A.
Share validation,
transfer operations,
result handling and ready messages.
Keep provider-specific steps and the existing MCP byte counts.
This leaves some repeated command structure.
(Recommended)"

For the [Pi readers][readers] the owner chose
"A.
Share a lightweight configuration package under `agent-harness-shared`.
Preserve explicit home overrides and project precedence.
Each reader gains a workspace dependency.
(Recommended)"

Resolve the normal Pi directory at use time.
Keep errors useful without retaining the parser input.
The probes and existing behavior are in [the comparison][share-plan].
Codex checked the built consumers and recorded the results in [the implementation record][share-plan].
This decision records the scope and cites no acceptance of the implementation.

[guest-commands-issue]: https://github.com/Aquaticats/Monochromatic/issues/645
[readers]: https://github.com/Aquaticats/Monochromatic/issues/624
[share-plan]: ../planning/sharing-guest-operations-and-pi-configuration-across-commands.md

## Workspace Pi and repeated hits at 2026-12-21T19:16:30-05:00

Asked whether to add another launcher link for [issue 470](https://github.com/Aquaticats/Monochromatic/issues/470),
the owner answered,
"It's fine for pi to only exist in ~/Monochromatic
and pnpm is supposed to install it to the workspace
and chromapm is supposed to make pnpm links on path.
The issue might be wrong?"

Codex checked command lookup with Fish and the generated shell configuration.
The issue's assumption that the Pi agent bin directory leads the shell path is wrong.
Keep the Pi command in the workspace.
Use the existing checkout lookup and leave both proposed home links alone.
The [shell path record][shell-path] explains how the path is built after Mise.
This answer does not request a transfer of path generation from file-enforcer to chromapm.
The [execution plan][pi-entry] records the distinction between lookup and limits.
There is no acceptance of the implementation here.

For [issue 3584](https://github.com/Aquaticats/Monochromatic/issues/3584)
the owner chose
"A.
Count once per session and event in Pi.
More repetitions are visible and old rows may be trimmed sooner.
(Recommended)"

Pi includes the session in the identity of a hit along with its event,
block,
sentence and pattern.
Keep the existing size limit and the [decision to leave both writers off][writers-off].
The choice covers Pi.
It does not change what the Claude Code writer counts.

[shell-path]: owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md
[pi-entry]: ../planning/pi-resource-limited-execution.md
[writers-off]: owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md#the-cost-dismissal-hook-and-the-pi-extension-stay-off

## Spawn ownership, command setup and depth at 2026-12-21T19:28:06-05:00

The [comparison](../planning/the-pi-and-claude-spawn-commands.md)
separates current problems in [issue 625](https://github.com/Aquaticats/Monochromatic/issues/625)
from findings already resolved.
The owner accepted each of these changes.

"A.
Share launch,
state updates and result formatting in `agent-harness-shared/agent-spawn`.
Both hosts gain one dependency.
(Recommended)"

Keep pending results and the host-specific transcript fields,
messages and missing-parent behavior.
Pi can launch an unlinked child.
Claude Code requires a parent.
Only a confirmed launch may advertise an ID.
Do not lose a claimed result or deliver the same child twice.

"A.
Use the workspace commands.
Warn when one is missing and stop creating home links.
Standalone users must put the command on PATH.
(Recommended)"

Both choices preserved existing files and links.
The choice applies to `spawn-pi` and `spawn-claude`.
Keep pnpm's workspace commands.
The owner revised this in [Superseded spawn links](#superseded-spawn-links-at-2026-12-21t193146-0500).

"A.
Use the same configurable limit for Pi,
with separate Pi and Claude generation counters.
This allows deeper chains by default.
(Recommended)"

Use the [Claude contract](../../package/claude-code-plugin/claude-spawn/README.md#nesting)
with the existing default of three generations and `MONOCHROMATIC_SPAWN_MAX_DEPTH`.
Keep the counters separate.
The depth limit applies to chains and leaves the number of siblings unrestricted.

Codex recorded the choices.
This entry cites no acceptance of the implementation.

## Superseded spawn links at 2026-12-21T19:31:46-05:00

The owner clarified,
"Eliminate home links that are wrong,
even if existing."

This replaces the instruction to leave both existing links untouched.
Codex checked the named links and pnpm's `cmd-shim-target` in the workspace.
`~/.local/bin/spawn-pi` pointed at `package/pi-plugin/spawn/dist/final/node/cli.mjs`.
`~/.local/bin/spawn-claude` pointed at `package/claude-code-plugin/source/src/cli/spawn-claude.ts`.
Both took priority over the workspace commands.
Neither link was broken.
Each was redundant under the workspace decision.

In a disposable home with the local bin directory excluded,
both Fish and Bash selected the root pnpm commands and both help calls passed.
Codex rechecked that the symlinks still pointed to exactly those files,
removed only those links,
and repeated the shell and help checks.
The `pi` links were absent.
`~/.local/bin/git` still points to chromapm's machine-wide Git policy launcher.
It reported `0.6.1-alpha.128` and shadowed `/usr/bin/git`.
It serves a distinct purpose and remains in place.
Neither spawn session hook should create or replace a home link.
No acceptance of the implementation is cited.

## Incomplete machine listings at 2026-12-22T03:12:59-05:00

Pi reproduced [issue 7179][listing] with inert providers.
A malformed entry could hide readable machines,
a region error could discard other regions and a failed provider could discard the virtual chain.
The [fault isolation rule][isolation] applies to the provider as well as the caller.
The correction keeps the existing failure status and allows a display to use verified rows.
Callers that make decisions about names,
creation,
deletion or stale records still need complete evidence.

Codex reproduced the chain refusal and the lost CLI and MCP rows.
Pi implemented the Google Cloud,
Beam,
Cloud Run,
OVHcloud and Hetzner changes in their respective backends.
Codex implemented the shared error,
the virtual provider changes and both displays.
The integrated CLI and MCP checks ran against `b5f2748c0e6`.
The two builds and both type checks passed.
The selected command,
provider,
chain and MCP handler suites passed.
Both Oxlint reports had zero warnings and zero errors.

The [private registry run][registry190] published the code.
Codex installed `@monochromatic-dev/mvm-cli@0.0.190` and `@monochromatic-dev/mcp-mvm@0.1.192` in a new home.
Neither installed package had a `src` directory.
The two commands and the scan help ran from their built entries.
A stand-in Google Cloud program reported two readable machines.
The command filtered by prefix displayed only the requested name and a count of one other machine.
Adding a nameless record preserved that output and changed the exit from 0 to 1.
The filtered output omitted the other name with and without `--verbose`.
The unfiltered MCP call retained both names and marked its result as an error.
The stand-in recorded 24 requests without a create or delete.
No cloud account or live guest participated.
There is no separate owner acceptance of this implementation.

[isolation]: ../../AGENTS.md#architecture-decisions
[listing]: https://github.com/Aquaticats/Monochromatic/issues/7179
[registry190]: https://github.com/Aquaticats/Monochromatic/actions/runs/51005356340

## Windows and Mac computers as hosts, 2026-12-25

At about 02:32 the owner wrote:
"And make mvm support sshing to my win and sshing to my mac and using them as hosts.
I'm lifting win/mac host hold.
win:
prefer windows sandbox and winapps.
You may install winapps yourself.",
and a moment later:
"mac:
prefer apple virtualization."

So the hold on native Windows and Mac work is over,
and `mvm` gets a backend for each of the two computers,
reached over SSH:
Windows Sandbox first on Windows,
Apple's virtualization on the Mac.
What "winapps" names is being looked up,
because more than one tool has that name.
