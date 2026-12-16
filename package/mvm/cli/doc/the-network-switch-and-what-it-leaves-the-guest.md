# The network switch, and what it leaves the guest

Status:
unapproved and non-final.
A Pi round wrote this on 2026-11-30T10:20:20-05:00,
and the owner declares completion.
What is done:
`mvm create` and `mvm run` take `--network <mode>`,
the MCP server's `create_vm` and `run_in_vm` take `network`,
and `none` defines a libvirt domain with no `<interface>` element at all.
What is checked:
the domain-definition cases in `src/domain-xml.unit.test.ts`,
the bake-definition cases in `src/a-bake-takes-the-user-mode-device.unit.test.ts`,
the `update` refusal in `src/cli.unit.test.ts`,
the tool-list case in `package/mcp/mvm/src/index.unit.test.ts`,
four real guests on this host (section "What a guest answered"),
and the package's unit suites.
What is open:
the clone limit named under "A clone keeps today's network device",
and the measurement named under "The one fact still unmeasured".
The issue's two questions are not asked.
The record that keeps what stands in their place is
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
under "Eight saved questions that are not asked,
and what stands in their place".
That record makes the networked default a pick of the project with the owner's veto open;
this page says so under "The networked default is a pick of the project".
The Windows question rested on a premise this page no longer states;
this page says what a bake takes under "What a bake takes".
A second round rewrote those two sections on 2026-11-30,
and its commits are this page's own record of that.

## Why the switch exists

Every guest `mvm` made on this host got outbound network access,
and there was no way to ask for one without it:
`commonDevices` in `src/domain-xml-builders.ts` always pushed an interface,
and `domainXml` was never told otherwise.
The owner asked for the opposite on 2026-11-18,
the same day they allowed `passt` through the application firewall
(`doc/troubleshooting/rootless-podman-traffic-reaches-opensnitch-as-pasta.md`,
"The firewall rule:
`passt` is allowed permanently"):

> Permanently allow passt/pasta .
> mvm is our too so its own builtin disabling net is possible and should be added as a gh issue feature request on our repo.

The policy behind it is the owner's,
of the same day:
"My policy is allow things that have builtin net permission controls."
A container has `--network none` per container,
and `mvm` had no equivalent;
so the firewall's rule for `mvm`'s guests could only ever allow `mvm` starts.

## The option's grammar

The words are `user` and `none`,
given as `--network <mode>`.
`user` is today's default:
QEMU user-mode networking (SLIRP),
which is what a create that names no mode still gets.
`none` leaves the interface out of the definition.

The words live in one place,
`src/network-mode.ts` (`NETWORK_MODES`,
`NetworkMode`,
`DEFAULT_NETWORK_MODE`),
and the option's value parser is built from that list
(`networkOption` in `src/index-parsers-cmds.ts`),
so the help,
the accepted words and the refusal cannot disagree:

```text
$ mvm create --network bridge dev-01
Error: `--network`: Expected one of "user" and "none", but got "bridge".
```

The forms this build accepts,
measured against the parser in this checkout:

- `create --network none dev-01` parses to `{"cmd":"create","name":"dev-01","network":"none"}`
- `create --network=none dev-01` parses to the same value
- `create --network none --network user dev-01` is refused:
  "`--network` cannot be used multiple times."
- `run --network none -- echo --network user` parses to
  `{"cmd":"run","command":"echo --network user","network":"none"}`,
  so the words after `--` still belong to the guest command
- `create dev-01` names no mode,
  and the definition then carries today's user-mode interface

## How the choice reaches the definition

`domainXml` and `commonDevices` take the mode as an explicit parameter,
whose default is `user`,
so no call site changes meaning
(`src/domain-xml.ts`,
`src/domain-xml-builders.ts`).

On `create`,
`src/create.ts` passes the mode it was given to `domainXml`,
which writes the definition `virsh define` reads.
On `run`,
`src/run.ts` hands it to `src/backend/ephemeral-run.ts`,
which passes it to the `create` of whichever backend made the machine;
that create is `src/create.ts` for libvirt.
`run` refuses `none` beside `--from`,
because a clone's definition takes the user-mode device (section below).

A machine the provider starts is not this tool's definition:
a Hetzner or OVHcloud instance has a network interface the provider gives it,
and nothing here can remove that.
So `hetznerCreate`,
`ovhCreate`,
`hetznerClone`,
`ovhClone`,
`hetznerRun` and `ovhRun` refuse `none` before anything is provisioned,
and before anything is billed
(`refuseNetworkNoneOnRentedMachine` in `src/network-mode.ts`):

```text
Error: --network none asks for a guest with no network device, and a machine on the ovh backend is an instance the provider starts with a network interface of its own that nothing here can remove, so the guest would reach the network while you asked it not to: drop --network none to accept the interface the provider gives, or use --backend libvirt, whose guest's domain is written here and can leave the device out
```

That refusal was not run against the real OVHcloud or Hetzner API,
because this round made no call to either.
It is the sentence the code builds,
quoted from the unit cases that hold it
(`src/backend/ovh/lifecycle.unit.test.ts` and its Hetzner twin).

## A clone keeps today's network device

`mvm create --from <source>` and `mvm run --from <source>` build their own definition:
`src/clone.ts` copies the source's disk,
then builds a new definition from it,
with the source's image record and today's user-mode interface.
So `none` beside `--from` is refused rather than dropped,
the way a size floor beside `--from` is refused
(`refuseNetworkNoneOnAClone` and `networkNoneOnACloneMessage` in `src/network-mode.ts`,
and used by `src/cli.ts` and `src/backend/ephemeral-run.ts`):

> a clone of base-01 is defined from that machine's disk and image with the user-mode network device every guest got before the switch existed,
> so `none` cannot be honoured beside it:
> drop the source machine to make a machine with no network device,
> or drop `none` and clone as the source is

What that leaves open:
a clone of a machine made with `none` is itself networked,
because a clone carries no network choice,
and a create never records one.
Giving the clone its source's mode means writing the mode into `meta.json`
when the machine is created,
the way the record already carries optional `memoryGiB`,
`vcpus` and `fileTransfer`;
reading it in `src/clone.ts`;
and passing it to `domainXml` there.
It was not done this round,
because the request was one switch on `create` and `run`.

## The controls, red and then green

The cases live in `src/domain-xml.unit.test.ts`,
under "the network device a create asks for".
Before the parameter existed,
`mise run //package/mvm/cli:test:unit -- src/domain-xml.unit.test.ts` answered:

```text
[error] [the network device] [gives a linux guest no network device when the create asks for none] [FAIL] (6.9ms) AssertionError: expected 1 to equal +0
[error] [the network device] [gives a windows guest no network device when the create asks for none] [FAIL] (20ms) AssertionError: expected 1 to equal +0
[error] [the network device] [keeps the agent channel, the serial console and the share when the create asks for no network device] [FAIL] (19ms) AssertionError: expected 1 to equal +0
[info] [the network device] [PASS] gives a linux guest the user-mode interface when the create asks for nothing, gives a windows guest the user-mode interface when the create asks for nothing, gives the guest the same interface when the create names the user mode itself
```

The three red cases count `<interface` occurrences in the device list,
and they expect none;
the passing case is the default's own control.
`mise run //package/mvm/cli:lint:types` refused the same cases with
`error TS2353: Object literal may only specify known properties`,
naming `network` as the property that is not in the parameter's type,
which is the parameter that did not exist yet.

After the change,
the same task answers:

```text
[info] [the network device] [PASS] gives a linux guest no network device when the create asks for none, gives a windows guest no network device when the create asks for none, gives a linux guest the user-mode interface when the create asks for nothing, gives a windows guest the user-mode interface when the create asks for nothing, gives the guest the same interface when the create names the user mode itself, keeps the agent channel, the serial console and the share when the create asks for no network device (10ms)
```

The device list of the two definitions,
read from the built `domainXml` in this checkout,
differ in one element and nothing else:

- without the switch:
  `<interface type="user"><model type="virtio" /></interface>`,
  between the seed disk and the agent channel
- with `--network none`:
  no `<interface>` element at all,
  and the agent channel,
  `<serial type="pty">`,
  `<console type="pty">`,
  the balloon with its `freePageReporting="on"`,
  and on a Windows guest `<video>` and `<input>`,
  all still there

## What a guest answered

Every guest here was made through `mvm` on the libvirt backend of this host,
and destroyed through `mvm` when its arm ended.
The command run inside each was the same:

```sh
ip route; getent hosts example.com; echo getent-exit=$?; \
  timeout 8 bash -c 'exec 3<>/dev/tcp/192.0.2.1/53'; echo tcp53-exit=$?
```

Every address outside the guest,
in that command and in the four captures below,
was rewritten for this record:
a documentation address stands where a public resolver stood,
and two stand where the two addresses a public name resolved to stood.
The guests' own user-mode addresses are as they came.

### The switch, on `create`

`mvm --backend libvirt create --image template-ubuntu --network none netnone-a-probe` made the guest;
its `domain.xml` holds `<interface` zero times.
The guest's own name is `netnone-a-probe`.
What the guest answered:

```text
route-lines=0
getent-exit=2
tcp53-exit=1
bash: connect: Network is unreachable
bash: line 1: /dev/tcp/192.0.2.1/53: Network is unreachable
```

`ip -brief address` in the same guest printed one line,
`lo`.

### The control, on `create`

`mvm --backend libvirt create --image template-ubuntu netnone-b-control` made the control guest,
whose own name is `netnone-b-control`;
the `domain.xml` of that guest holds one `<interface type="user">`.
What the guest answered,
in the same session:

```text
default via 10.0.2.2 dev ens3 proto dhcp src 10.0.2.15 metric 100
10.0.2.0/24 dev ens3 proto kernel scope link src 10.0.2.15 metric 100
10.0.2.2 dev ens3 proto dhcp scope link src 10.0.2.15 metric 100
10.0.2.3 dev ens3 proto dhcp scope link src 10.0.2.15 metric 100
---
tcp53-exit=0
slirp-tcp-exit=0
```

An earlier probe of the same guest printed two addresses,
and `getent hosts example.com` exited 0 there:

```text
2001:db8::1 example.com
2001:db8::2 example.com
getent-exit=0
```

### The switch, on `run`

`mvm --backend libvirt run --network none -- '<the command above>'` made a
short-lived guest whose name is `ephemeral-<eight hexadecimal digits>`,
ran the command in it,
and logged `destroying ephemeral VM ephemeral-<eight hexadecimal digits>`
and `VM ephemeral-<eight hexadecimal digits> destroyed`.
What the guest answered:

```text
lo               UNKNOWN        127.0.0.1/8 ::1/128
---
getent-exit=2
tcp-exit=1
bash: connect: Network is unreachable
```

### The control, on `run`

`mvm --backend libvirt run -- '<the command above>'` made a short-lived guest
whose name is `ephemeral-<eight hexadecimal digits>`,
and destroyed it when the command ended:

```text
lo               UNKNOWN        127.0.0.1/8 ::1/128
ens3             UP             10.0.2.15/24 metric 100 fec0::5054:ff:fe9c:558f/64 fe80::5054:ff:fe9c:558f/64
---
2001:db8::1 example.com
2001:db8::2 example.com
getent-exit=0
tcp-exit=0
```

### What these arms prove, and what they do not

They prove the switch's own distinction,
for a name that needs resolving and for an address outside the guest:
the control guest resolves `example.com`,
and it opens a TCP connection to `192.0.2.1:53`;
the guest made with the switch has no route at all,
and the same connection is answered `Network is unreachable`.
That holds on both paths the issue names,
`create` and the ephemeral `run`.

Two limits of the measurement:

- The first control probe of `netnone-b-control` timed out,
  on its connection to that documentation address,
  and the shell reported `tcp-exit=124`;
  `curl` to `https://example.com` in that guest exited 28;
  the same TCP probe later in the same guest exited 0.
  So the TCP half of the control answered differently between two runs of that guest,
  and a connection that times out here is not by itself evidence of a missing network device.
  The reproducible difference is the interface and the route.
- Nothing here says why that connection timed out once.
  This host's application firewall keeps its own rules for the `qemu-system-x86_64` process,
  and this round changed no firewall rule and read no firewall log.

The guest's own `ip` output is the direct evidence:
with the switch there is no `ens3` and no route,
and without it there is a `10.0.2.15/24` interface on SLIRP,
with a default route through `10.0.2.2`.

## The MCP server's argument

`create_vm` and `run_in_vm` take `network` as an optional argument,
and the words are the CLI's own (`NETWORK_MODES` from `@monochromatic-dev/mvm-cli/ts`),
so a caller reads one concept in both places.
A call that names no `network` leaves the argument off the handler's object,
which leaves every backend on the device it gave a guest before this argument existed.
The advertised schema,
read from `tools/list` of the built server in this checkout,
is:

```json
{
  "enum": ["user", "none"],
  "type": "string",
  "description": "Network the guest gets: user (the default) is QEMU user-mode networking (SLIRP) for outbound internet access, and none leaves the network device out of the definition, so nothing inside the guest can reach a network while the exec channel, the serial console and the file share keep working; none is refused on hetzner and ovh, whose machines are instances the provider starts with a network interface"
}
```

`run_in_vm`'s description adds that `none` is refused beside `from`,
whose clone is defined with the user-mode interface.
Both tools' own descriptions gained a sentence saying the same,
where a client reads the tool rather than its arguments.

## The networked default is a pick of the project

A `create` or a `run` that names no mode gets the SLIRP interface.
`DEFAULT_NETWORK_MODE` is `user` (`src/network-mode.ts:64`),
that constant is the parameter's own default (`src/domain-xml.ts:114`),
and the device list pushes the user-mode interface unless the mode is `none`
(`src/domain-xml-builders.ts:253 to 255`).
`--network user` names that default and changes nothing.

That is a pick of the project rather than a consequence of the code.
The record that saved the issue's questions keeps it with the owner's veto open,
in the bullet beginning "`mvm create` and `mvm run` keep the networked default"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Eight saved questions that are not asked,
and what stands in their place",
lines 4413 to 4418).
The reason it gives is the owner's ask:
they asked on 2026-11-18 for a built-in way to disable the network,
not for networking to be off,
and a flipped default would stop the guest recipes that download packages inside the guest.
Nothing about the default was built,
so the pick can still be struck.
What a veto would cost is what a change would touch:

- one constant,
  `DEFAULT_NETWORK_MODE` in `src/network-mode.ts`;
- the three definitions the bakes write,
  in `src/template-definition.ts`,
  which name no mode and so take that constant;
- a rule for a rented machine,
  which refuses `none`
  (`refuseNetworkNoneOnRentedMachine` in `src/network-mode.ts`,
  called by the OVHcloud and Hetzner lifecycles and exec paths),
  and for a clone,
  which is defined with the user-mode device whatever its source's mode
  (`src/clone.ts:221`);
- the "VM defaults" bullet in this package's `README.md`.

Two sentences above have a test behind them,
and `src/domain-xml.unit.test.ts` holds both under "the network device a create asks for".
The case "gives a linux guest the user-mode interface when the create asks for nothing",
and its Windows twin,
fail if the definition a create that names nothing builds stops carrying the user-mode device.
The case "builds a linux guest the same definition when the create names the user mode as when it names nothing",
and its Windows twin,
fail if `--network user` stops naming the default.
That the default is a pick of the project,
and what a change would touch,
are a fact of the record and a reading of the source,
and no test holds them:
the lines above are where each is read.

## What a bake takes

`--network` is `create`'s and `run`'s word alone.
It is defined once,
as `networkOption` (`src/index-parsers-cmds.ts:177 to 189`),
and the only two parsers that use it are `createCmd` (`:214`) and `runCmd` (`:353`).
The command that rebuilds the templates takes no option:
`updateCmd` (`src/index-parsers-maintenance.ts:54 to 63`).

A bake is entered from the image's own spec.
`ensureTemplate(spec)` takes that spec and nothing else (`src/template.ts:56`),
and it dispatches on the spec's OS family (`:86 to 89`).
`mvm update` calls it with the spec alone (`src/update.ts:140`).
A create of an unbaked image calls it before it builds the definition that carries the mode
(`src/create.ts:203`,
with that definition at `:275 to 284`).
The MCP server reaches the same function,
and its template tool accepts `backend` alone:
`update_templates` in `package/mcp/mvm/src/tools-lifecycle.ts`.

So a bake always takes the user-mode device.
Each of the three definitions a bake writes builds itself from the bake's own arguments,
and none of them takes a network mode (`src/template-definition.ts`).
Each bake calls its own builder:
`linuxTemplateDefinition` from `src/template-linux.ts:147`,
`windowsInstallTemplateDefinition` from `src/template-windows.ts:167`,
and `windowsVirtioVerifyTemplateDefinition` from `src/template-windows-virtio.ts:57`.
`--network none` therefore changes only the guest a `create` or a `run` defines.
A Windows template is baked with the user-mode device,
and a guest made from it may then be defined without one.

What holds those sentences is `src/a-bake-takes-the-user-mode-device.unit.test.ts`:
it reads each of the three definitions from the built entry,
and it fails if one stops carrying exactly one `<interface type="user">` element;
it carries the control that the same counter reads none when a definition is built with `none`;
it fails if any of the three builders takes a `network` argument;
and it fails if `update` starts declaring a parameter,
required or optional,
since a parameter is what a mode would have to arrive as.
`src/cli.unit.test.ts` fails if `mvm update --network none` stops being refused as an unexpected option.
That `ensureTemplate` takes the image's spec alone,
and that a create of an unbaked image calls the bake with the spec before it builds the definition that carries the mode,
are readings of the lines above,
and no test holds them.

## The one fact still unmeasured

One fact about this switch is not measured:
whether a Windows guest made with `--network none` from a baked template comes up,
answers the guest agent
(`waitForGuestAgent` at `src/create.ts:300`,
whose default wait is `DEFAULT_AGENT_TIMEOUT_MS` at `src/virsh-wait.ts:39`),
and takes its hostname (`src/create.ts:302 to 309`).

It is a measurement and not a choice.
The code writes such a definition today,
and a guest that did not come up would be a defect to mend or a limit to record,
not a question for the owner.
Nothing measured it,
because it needs a Windows template and a Windows guest,
and no Windows template stands in this account's images folder.
That state is recorded in `doc/handover/questions-for-the-owner.md:253`,
and this section's round read the folder again while writing it.
The project's standing word is "Ignore Win and mac until I say so."
(`doc/handover/cli-git-logging.md:29`,
kept as a standing rule at `doc/planning/toolchain-always-latest.md:66 to 71`).
So the measurement waits on that pause,
in those words.
The entry that holds the pause also holds the owner's question of whether the Windows template is built again
(`doc/handover/questions-for-the-owner.md:259 to 263`).

The record that saved the question says this page was to be corrected
(at line 4433 of the same section).
The round that wrote this section did that.
The record's own note still reads as it was written,
because a decision record is not this package's to edit.

## What this round did not run

- No Hetzner or OVHcloud call,
  with or without keys:
  the rented-machine refusal is the code's own sentence,
  not a capture.
- No Windows guest and no Windows template,
  so whether a Windows guest made with `--network none` comes up and answers the guest agent is unmeasured
  (section "The one fact still unmeasured").
- No clone:
  "A clone keeps today's network device" rests on the code path
  (`src/clone.ts` calls `domainXml` with no mode),
  not on a run.
- No `mvm shell` against a guest with no network device.
  The serial console is in the definition,
  and the guest agent answered every `exec` above,
  but the console itself was not opened.
