# Sharing guest operations and Pi configuration across commands

## Evidence at 2026-12-21T16:02:32-05:00

Codex checked the current implementations with independent Pi probes.
The [assignment](../decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md) reopened the issues.
The owner chose separate guest commands,
shared operations and a lightweight configuration reader.
See the [decisions](../decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md) for the exact scope.

## Sharing mvm operations

[Issue 645][mvm] describes a missing check on the source of a Hetzner clone.
Hetzner already checks both names.
OVHcloud had the remaining omission.
The [installed command][checks] now rejects an invalid source before contacting the provider.
The eligibility rules of individual providers still differ.

Pi compared the base rules in [mvm](../../package/mvm/cli/src/config.ts)
and [vmsync](../../package-paused/vmsync/cli/src/config.ts) on 19 inputs.
They gave the same answers and text,
including for a leading hyphen,
an empty name,
slashes and a NUL.
The commands have different purposes.
[The sync command](../../package-paused/vmsync/cli/README.md) keeps incremental disk changes across boot sessions.
[The guest manager](../../package/mvm/cli/README.md) runs disposable and persistent machines.
They can continue to ship separately and import a single small name checker.
Combining the products would connect their release schedules without addressing a different observed problem.

The CLI and MCP already transfer the same bytes.
A pull through MCP includes the byte count in its reply.
Keep that contract and return the data for both renderers from one operation.
A libvirt clone reports a connection command.
The cloud messages give different combinations of address,
location,
user and source.
Unify the format and retain provider details and the correct connection command.
Share the result forwarding,
size probe and cloud-init logout text where they agree.
A common command framework would also centralize orchestration,
at the risk of obscuring provider differences such as which clone sizes can be requested.
Codex ranks sharing the operations first,
the common command framework second and merging the products last.

## Sharing Pi configuration

[Issue 624][pi] describes a private model comparator that disappeared with the old auto-mode implementation.
Pi reproduced a still-current discrepancy in the runtime goal verifier.
Malformed private events could count as evidence of completion.
The change at `e5a7402d225` requires valid payloads and checks the latest private event.
At `9a40e25d4b6` the guardrail and search readers stopped retaining invalid JSON text in a parser error.
The implementation record describes the shared reader that replaced those copies.

Pi 1.10.0 resolves `--agent-dir` through `PI_CODING_AGENT_DIR`.
The host implementation in `dist/config.js` reads it at each call and expands a leading tilde.
[Thinking defaults](../../package/pi-plugin/thinking-default/src/global-settings.ts) use the host resolver.
With distinct synthetic home and agent directories,
advisor,
model selection,
guardrail,
search,
bash-poke and ask-user-question still chose the home-based directory.
Project settings live under the selected project.
An explicit home in the library interface is also how consumers isolate fixtures.

Codex ranks sharing the optional JSON reader and path handling first.
A small package under `agent-harness-shared` can serve the Pi adapters and the standalone clients.
That category already holds model selection.
Keep project precedence and explicit home injection,
and honor Pi's agent directory in normal use.
Use an injected reader where needed and preserve path-qualified errors without exposing input.
This adds one workspace dependency at each consumer.
Using a Pi-only package fits the extensions but puts host-specific dependencies on the path of non-Pi callers.
Correcting each caller independently would leave duplicate path and error behavior to maintain.

## Implementation and verification at 2026-12-21T17:23:00-05:00

Codex integrated the changes and checked the command outputs.
Pi implemented the transfer and ready line changes and checked the provider stand-ins.
The [owner's answers](../decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md)
settle scope and cite no acceptance of these builds.

### Guest operations

At `daff6af18b8` the [guest name checker](../../package/mvm/guest-name/README.md)
became a workspace dependency of both commands.
The sync command still checks the resolved path.
The OVHcloud clone validates both inputs at `04418c083a0`.
The shared push and pull operations at `a6bd4906f6c` return the backend path and the bytes needed by MCP.
At `463809f78ac` the ready message names the backend.
The changes at `8db3d6cd2d3` and `835b8b5e69f` share guest file measurement,
output forwarding and the logout text.
The run command retains its own cleanup verdict.

Codex checked the `mvm-cli` and `mcp-mvm` unit targets,
including both shared transfer operations and failures from the provider.
Type checks and lint passed after marking the forwarded result read only.
The private registry served `mvm-guest-name` at `0.0.0`,
`vmsync-cli` at `0.0.85` and `mcp-mvm` at `0.1.179`.
Installed `mvm-cli` at `0.0.176` created a Windows guest from the verified template.
Guest hashes distinguished the same filename on `C:` and `Z:`.
Both pulls and the binary log archive matched the host inputs byte for byte.
The guest command that wrote distinct streams and exited with `45` returned both streams separately and the same code.

The serial console offered by that build connected without returning a prompt or answering `hostname`.
The guest reported `sacsvr` stopped and no `ems` entry on the current boot loader.
The command through the guest agent returned the machine name.
The active name still belonged to the template and the registry held the requested next name.
At `31d5e3e4a2f` the ready message test failed on the serial hint.
At `d3e76711d0c` it passed using PowerShell.
[Registry run 50912845387](https://github.com/Aquaticats/Monochromatic/actions/runs/50912845387)
published `0.0.177`.
Codex installed that package without checkout source,
created a new Windows guest and ran its printed `Get-Date` command successfully.
The branch scanner returned `0`,
`1` and `2` for a clean input,
a finding and a refusal.
After destruction the guest folders,
libvirt domains and QEMU processes were absent.
These checks rented no cloud machine.

### Pi readers

At `daff6af18b8` the [reader](../../package/agent-harness-shared/config-file/README.md)
replaced the path and optional JSON logic in the six clients.
The synthetic home and agent directory probe went from 13 discrepancies to none.
Codex checked project precedence and explicit homes and verified that a malformed input stayed out of the error.
Pi checked the goal verifier and invalid JSON diagnostics.
At `e8c57a0ddb8` the generated private registry configuration admitted both new packages.
The first publish saw HTTP 502 while reading the search plugin.
The [retry](https://github.com/Aquaticats/Monochromatic/actions/runs/50906354660) succeeded.
Codex checked the published `agent-harness-shared-config-file` at `0.0.0`.

## Pi messages and verification at 2026-12-21T19:16:30-05:00

Pi wrote the [text reader](../../package/agent-harness-shared/text-scan/README.md)
and changed the spawn reader in `73ff9c1b5f3`.
Codex checked the implementation and merged it in `1b3c2a1067f`.
At `1b3c5cb01cd` the same text predicate serves the spawn package's public guard.
Advisor keeps empty user lines like spawn.
Bash-poke skips empty lines when it renders a result.
The four packages passed their built unit suites,
type checks and lint.
The cases include malformed blocks,
images,
empty blocks,
the newest assistant message and mixed user content.
The Bash-poke and spawn extension checks passed.
The file-enforcer check reported zero drift.
In `f237ac5ea79` the goal verifier began using the same entry predicate as replay.
It checks the newest tagged record,
including a malformed last one that must hide an older success.
The built suite,
extension discovery,
Pi runtime checks and lint passed.
The verifier saw malformed payloads ignored during replay and a malformed latest completion rejected.
The retired auto-mode code has no current model ordering,
notification or context copy to migrate.
This records the checks for [issue 624][pi] and cites no acceptance of the implementation.

## The Pi detector's event key at 2026-12-21T17:45:52-05:00

The [decision to leave both writers off](../decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md#the-cost-dismissal-hook-and-the-pi-extension-stay-off)
is independent of [issue 3584](https://github.com/Aquaticats/Monochromatic/issues/3584).
Codex used the built writer on a disposable log.
An identical block at the same sentence,
pattern and event across two sessions left only the first session's row.
Changing the event from `turn_end` to `tool_call` added a row in the second session.
The Claude Code writer shares this log and also omits session identity.
The [owner's choice](../decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md) now settles the key.

Codex ranks including a session identifier in the Pi writer first for measuring recurrence.
It keeps one hit for each session and event and can fill the bounded log sooner.
Keeping the shared key records fewer rows and loses repetitions in other sessions.
The decision about the key would not turn on either writer.
The owner chose per-session and per-event counting in Pi on 2026-12-21.
Both writers remain off.

## Per-session log verification at 2026-12-21T19:27:08-05:00

Codex committed the failing cases in `6c0003a8b59`.
The sequence lost one of three rows.
Concurrent independent writers lost one of two.
After `3aab1b4eaf2` both cases passed.
The separate built writer replay kept `turn_end` in each session and `tool_call` in the second.
It ignored a duplicate after restart and retained working trim and append retry tests.
The package passed types,
lint,
built unit tests and extension registration checks.
The default factory still registers nothing.
No ordinary recording was performed under the hold.
The [owner's choice](../decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md) concerns the count.
There is no approval to start collecting.

[mvm]: https://github.com/Aquaticats/Monochromatic/issues/645
[pi]: https://github.com/Aquaticats/Monochromatic/issues/624
[checks]: ../../package/mvm/cli/doc/how-mvm-checks-guest-downloads.md
