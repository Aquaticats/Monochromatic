```text
NAME: mvm-cli-a-create-and-a-run-can-start-a-guest-with-no-network-device
KIND: feat
ISSUES: 6312
TITLE: `mvm create` and `mvm run` take a switch that leaves the guest with no network device, and the MCP server's `create_vm` and `run_in_vm` take it too, with today's default unchanged.
 CPU: 400
MEMORY: 16G
QUOTE: doc/troubleshooting/rootless-podman-traffic-reaches-opensnitch-as-pasta.md :: The same switch for this repository's VM tool is issue 6312 ("mvm: a built-in switch to start a VM with no network"):
QUOTE: package/mvm/cli/src/domain-xml-builders.ts :: SLIRP user-mode networking, QEMU guest agent channel, serial console, the reporting memory balloon, and Windows-specific VGA/tablet devices.
QUOTE: package/mvm/cli/README.md :: **Networking** uses QEMU user-mode networking (SLIRP) for outbound internet access
QUOTE: package/mcp/mvm/README.md :: **create_vm**:
QUOTE: AGENTS.md :: An owner's yes covers only what the option's text stated.
REPORT: the owner's words the switch rests on, the option's name and grammar with the reason for it, each control red and then green, what the guest answered with and without the switch, the MCP argument's shape, every README and help sentence changed, the tasks run, and what you did not verify
```

BODY:

## What this is

`package/mvm/cli` builds `mvm`,
the tool this repository uses to make,
run commands in,
copy files to and destroy virtual machines.
`package/mcp/mvm` is the MCP server that exposes those operations to agents as tools.

Every guest `mvm` makes on this host gets outbound network access,
and there is no way to ask for one without it.
`commonDevices` in `package/mvm/cli/src/domain-xml-builders.ts` always adds an `<interface type="user">` with a virtio model,
and `buildDomainXml` calls it with no argument that could leave it out.
The package's own README says so:
"**Networking** uses QEMU user-mode networking (SLIRP) for outbound internet access".

Why the owner wants the opposite available,
in the owner's own words as the issue quotes them:

> The owner,
> the same day:
> "mvm is our too so its own builtin disabling net is possible and should be added as a gh issue feature request on our repo."

The reason the owner wanted it is the firewall's:
the owner allows tools through OpenSnitch when they have their own network permission controls,
and rootless podman has one per container.
`mvm` is this repository's own tool and has none,
and `doc/troubleshooting/rootless-podman-traffic-reaches-opensnitch-as-pasta.md` names this issue as the remaining hole for it.

What the issue asks for,
in its own words:

> - An explicit switch,
> for example `--network none` beside the current default,
> named in `--help` and the README.
> - With it,
> the domain XML has no `<interface>` element;
> the guest agent channel,
> serial console and virtiofs share keep working,
> since none of them uses the guest's network.
> - A test that builds the domain XML with the switch and finds no `<interface>`,
> and one that builds it without the switch and finds the user-mode interface,
> so the default does not change.
> - A run-level check that a guest started with the switch cannot reach an outside address.

and,
in the same issue:

> ## Open for the design - Whether the default should stay networked (today's behaviour) or become off,
> with networking opted into.
> - Whether Windows templates,
> which may need the network during unattended setup,
> are built with networking and then run without it.

**The first of those two is answered by the issue's own "What it should do" list**,
which asks for the switch "beside the current default" and for a case that shows "the default does not change".
So this round keeps today's default and adds the switch:
nothing a person runs today changes behaviour,
and the second open question (Windows templates) cannot bite while the default is unchanged.
Both open questions go into your report as the owner's,
with what the code does now and what each answer would cost,
and nothing about the default is built.

## Your task

One thing:
a guest with no network device,
asked for explicitly,
on both the CLI and the MCP server.

1. **The switch's grammar,
   decided and defended.**
   `--network none` is the issue's own example;
   weigh it against `--no-network` and against a value that names a mode (`--network user` as today's,
   `--network none` as the new one) until each candidate's disqualifying problem shows,
   and take the one that fits the CLI's existing option grammar (`package/mvm/cli/src/index-parsers-cmds.ts` holds the parsers and the `--help` lines).
   Rule `OCG` of `AGENTS.md` holds:
   sketch the token encoding before asserting a form.
   A mode-valued option that accepts a word this build does not implement must refuse that word,
   naming the ones it takes.
2. **The XML builder takes the choice,
   and the choice reaches it.**
   `buildDomainXml` and `commonDevices` gain the switch as an explicit parameter with today's behaviour as the default value,
   so no call site changes meaning.
   Every other device stays:
   the guest agent channel,
   the serial console,
   the memory balloon,
   and the Windows VGA and tablet.
3. **`create` and `run` both take it.**
   `create` (`package/mvm/cli/src/create.ts`) makes a machine that stays;
   `run` makes an ephemeral one through `ephemeralRun` (`package/mvm/cli/src/backend/ephemeral-run.ts`) and destroys it after the command.
   A switch on one and not the other leaves the hole the owner wanted closed,
   because a command that should not reach the network is exactly what `run` is for.
   Say in your report how the choice reaches the domain XML in each path,
   and whether `clone` needs it (a clone boots its source's own definition,
   so say what a clone of a networked machine does with the switch,
   and why that is the right answer).
4. **The MCP server's two tools take it too**:
   `create_vm` (`package/mcp/mvm/src/tools-lifecycle-mutate.ts`) and `run_in_vm` (`package/mcp/mvm/src/tools-exec.ts`),
   as an optional argument with the same default.
   The argument's description is what an agent reads,
   so it says what the guest gets and what it loses,
   in the words the tool list already uses.
   `package/mcp/mvm/README.md` lists both tools and is where a person reads their arguments;
   it changes with them.
5. **Say it where a person looks**:
   `--help` for both commands,
   the README's "Architecture" bullet that says networking uses SLIRP,
   and the section a person reads before making a machine (the README's "Usage" and "VM defaults" sections are the neighbours).
   Each sentence says what the default is and what the switch takes away.

## What the work has to meet

- **The cases the issue names,
  red first.**
  Rule `GFP` of `AGENTS.md`:
  a control proves nothing until it is shown to fail.
  The two XML cases are the issue's own:
  with the switch,
  no `<interface>`;
  without it,
  the user-mode interface with its virtio model.
  Show both red against the code as it stands (the first cannot even be written until the parameter exists,
  which is the red:
  say what you ran and what it answered),
  then green.
  `package/mvm/cli/src/domain-xml.unit.test.ts` is where the XML cases live.
- **The run-level check the issue asks for**,
  and what it can and cannot prove on this machine.
  A guest started with the switch has no network device,
  so a command inside it that reaches an outside address must fail;
  the way to show it is a guest of your own through `mvm` on the libvirt backend,
  a command that resolves and reaches a name (for example `getent hosts example.com` or a `curl` with a short timeout),
  and the guest destroyed through `mvm` when the arm ends.
  Say what each arm printed,
  with the same command in a guest made without the switch as the positive control:
  without it,
  "it could not reach the network" is a null nobody has shown the guest able to refuse (rule `QPC` of `AGENTS.md`).
  If the guest cannot be made on this machine (the session daemon,
  the image cache,
  a missing host tool),
  say exactly what failed and leave the arm as a named open item;
  do not substitute a stand-in for it and call it measured.
- **The default unchanged,
  shown**:
  one case that builds a domain with no switch and finds the user-mode interface exactly as today,
  and one run of `mvm create --help` and `mvm run --help` whose output you quote.
- **What a person sees afterwards**:
  the new option in both helps,
  the README sentences,
  and the refusal when the option is given a word the build does not take.

Run once after your last change,
from your worktree's root,
in a scope of its own as your rules require:

```sh
# run in the worktree root
mise run //package/mvm/cli:lint
mise run //package/mvm/cli:test:unit -- src/domain-xml.unit.test.ts
mise run //package/mcp/mvm:lint
mise run //package/mcp/mvm:test:unit
```

The first two build `package/mvm/cli` and then run the type check,
the oxlint run and the domain-XML cases;
the last two do the same for the MCP server,
whose cases include the tool list.
Add the files you create to the `test:unit` arguments if they are not `src/domain-xml.unit.test.ts`.
Do not run the repository's whole test aggregate,
and do not run `test:ovh` or `test:hetzner`.

## How this package's code and tests are written

`.agents/skills/testing-practices/SKILL.md` holds how a test file in this repository is written;
read it before your first edit.
`package/mvm/cli/README.md` is the package's own account of the tool:
"Usage",
"VM defaults" and "Architecture" are the sections your sentences join,
and "Host tools" and "Prerequisites" say what a guest needs on this machine.
`package/mcp/mvm/README.md` is the server's account of its tools.

## What your report must say

- the owner's words the switch rests on,
  quoted,
  and the sentence of the issue that keeps the default;
- the option's name and grammar,
  the candidates,
  the ranking and each adjacent pair's reason,
  and the refusal for a word it does not take;
- each control,
  red and then green,
  with the output of each;
- the run-level check:
  both arms,
  what each command inside the guest printed,
  the guest's own name and that it was destroyed through `mvm`,
  or exactly what stopped the arm;
- how the choice reaches the domain XML on `create`,
  on `run`,
  and what a clone of a networked machine does;
- the MCP argument's name,
  description and default,
  and the tool-list output that shows it;
- every `--help` line,
  README sentence and doc sentence you changed,
  and the code line each matches;
- the two open questions from the issue,
  each with what the code does now and what each answer would cost,
  as questions for the owner;
- the tasks you ran and what they answered,
  and what you did not verify,
  and why.
