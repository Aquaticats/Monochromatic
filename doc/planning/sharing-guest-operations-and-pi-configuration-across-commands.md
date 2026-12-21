# Sharing guest operations and Pi configuration across commands

## Evidence at 2026-12-21T16:02:32-05:00

Codex checked the current implementations with independent Pi probes.
The [assignment](../decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md) reopened the issues.
The owner chose separate guest commands, shared operations and a lightweight configuration reader.
See the [decisions](../decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md) for the exact scope.

## Sharing mvm operations

[Issue 645][mvm] describes a missing check on the source of a Hetzner clone.
Hetzner already checks both names.
OVHcloud had the remaining omission.
The [installed command][checks] now rejects an invalid source before contacting the provider.
The eligibility rules of individual providers still differ.

Pi compared the base rules in [mvm](../../package/mvm/cli/src/config.ts)
and [vmsync](../../package/vmsync/cli/src/config.ts) on 19 inputs.
They gave the same answers and text,
including for a leading hyphen, an empty name, slashes and a NUL.
The commands have different purposes.
[The sync command](../../package/vmsync/cli/README.md) keeps incremental disk changes across boot sessions.
[The guest manager](../../package/mvm/cli/README.md) runs disposable and persistent machines.
They can continue to ship separately and import a single small name checker.
Combining the products would connect their release schedules without addressing a different observed problem.

The CLI and MCP already transfer the same bytes.
A pull through MCP includes the byte count in its reply.
Keep that contract and return the data for both renderers from one operation.
A libvirt clone reports a connection command.
The cloud messages give different combinations of address, location, user and source.
Unify the format and retain provider details and the correct connection command.
Share the result forwarding, size probe and cloud-init logout text where they agree.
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
Their reading logic is still separate.

Pi 1.10.0 resolves `--agent-dir` through `PI_CODING_AGENT_DIR`.
The host implementation in `dist/config.js` reads it at each call and expands a leading tilde.
[Thinking defaults](../../package/pi-plugin/thinking-default/src/global-settings.ts) use the host resolver.
With distinct synthetic home and agent directories,
advisor, model selection, guardrail, search, bash-poke and ask-user-question still chose the home-based directory.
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

[mvm]: https://github.com/Aquaticats/Monochromatic/issues/645
[pi]: https://github.com/Aquaticats/Monochromatic/issues/624
[checks]: ../../package/mvm/cli/doc/how-mvm-checks-guest-downloads.md
