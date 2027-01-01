# @monochromatic-dev/firewall-ivpn-ipv6-rule-repair

Keeps IVPN's split-tunnel IPv6 rules usable on this machine.

It is a program that the system's own timer runs once a minute,
as root.
It reads this machine's IPv6 default route,
the IPv6 firewall chains the VPN client writes and the IPv6 policy rule list,
rewrites one chain rule only when that rule names a network interface this machine does not have,
and keeps one IPv6 policy rule of its own in place so programs outside the VPN reach the networks of the house.

## What it does

The timer runs the installed `/etc/ivpn-ipv6-rule-repair/repair.mjs` as root once a minute;
the same built program can be run by hand as `sudo node /etc/ivpn-ipv6-rule-repair/repair.mjs`.
The recordings type `ivpn-ipv6-rule-repair` for that command,
the name the package's manifest declares for the same built program.
With `--check` the same command only prints what the pass would change and changes no rule.
The recordings run in a throwaway container with its own network namespace,
untouched by the host's rules.
Before the first prompt,
a setup writes an invented `wg0` interface,
the IPv6 default route through it and IVPN-shaped chains with the real `ip6tables` and `iptables`;
no stand-in answers for them.
The nat chain's rule names the missing interface `1`,
the IPv6 filter chains lack the group's drop rule,
and the IPv4 chains hold it.

Run one pass by hand;
it names the right interface in the nat chain and adds the group's drop rule to both IPv6 filter chains:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/firewall/ivpn-ipv6-rule-repair/asset/readme/repair-rule-and-blocks-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/repair-rule-and-blocks-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/repair-rule-and-blocks-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/repair-rule-and-blocks-in-zsh-still-light.svg">
<img src="asset/readme/repair-rule-and-blocks-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: ip6tables shows a nat rule naming the missing interface 1, ivpn-ipv6-rule-repair replaces it with wg0 and adds the group drop rule to IVPN_ST_OUTPUT, and the listings after the repair show both rules.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/firewall/ivpn-ipv6-rule-repair/asset/readme/repair-rule-and-blocks-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/repair-rule-and-blocks-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/repair-rule-and-blocks-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/repair-rule-and-blocks-in-bash-still-light.svg">
<img src="asset/readme/repair-rule-and-blocks-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: ip6tables shows a nat rule naming the missing interface 1, ivpn-ipv6-rule-repair replaces it with wg0 and adds the group drop rule to IVPN_ST_OUTPUT, and the listings after the repair show both rules.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/firewall/ivpn-ipv6-rule-repair/asset/readme/repair-rule-and-blocks-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/repair-rule-and-blocks-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/repair-rule-and-blocks-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/repair-rule-and-blocks-in-fish-still-light.svg">
<img src="asset/readme/repair-rule-and-blocks-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: ip6tables shows a nat rule naming the missing interface 1, ivpn-ipv6-rule-repair replaces it with wg0 and adds the group drop rule to IVPN_ST_OUTPUT, and the listings after the repair show both rules.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/firewall/ivpn-ipv6-rule-repair/asset/readme/repair-rule-and-blocks-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/repair-rule-and-blocks-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/repair-rule-and-blocks-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/repair-rule-and-blocks-in-pwsh-still-light.svg">
<img src="asset/readme/repair-rule-and-blocks-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: ip6tables shows a nat rule naming the missing interface 1, ivpn-ipv6-rule-repair replaces it with wg0 and adds the group drop rule to IVPN_ST_OUTPUT, and the listings after the repair show both rules.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

Known issue:
a pass that changes rules writes its `repaired:` sentence twice,
once at debug before the commands run and once at info after them,
rather than the one journal line the text below describes
([issue 7232](https://github.com/Aquaticats/Monochromatic/issues/7232)).

Ask first what the pass would change,
and it changes nothing:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/firewall/ivpn-ipv6-rule-repair/asset/readme/check-what-it-would-do-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-what-it-would-do-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-what-it-would-do-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-what-it-would-do-in-zsh-still-light.svg">
<img src="asset/readme/check-what-it-would-do-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: ip6tables shows the broken nat rule naming interface 1, ivpn-ipv6-rule-repair --check reports the repair it would make, and the nat rule still names 1 afterwards.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/firewall/ivpn-ipv6-rule-repair/asset/readme/check-what-it-would-do-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-what-it-would-do-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-what-it-would-do-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-what-it-would-do-in-bash-still-light.svg">
<img src="asset/readme/check-what-it-would-do-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: ip6tables shows the broken nat rule naming interface 1, ivpn-ipv6-rule-repair --check reports the repair it would make, and the nat rule still names 1 afterwards.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/firewall/ivpn-ipv6-rule-repair/asset/readme/check-what-it-would-do-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-what-it-would-do-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-what-it-would-do-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-what-it-would-do-in-fish-still-light.svg">
<img src="asset/readme/check-what-it-would-do-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: ip6tables shows the broken nat rule naming interface 1, ivpn-ipv6-rule-repair --check reports the repair it would make, and the nat rule still names 1 afterwards.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/firewall/ivpn-ipv6-rule-repair/asset/readme/check-what-it-would-do-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-what-it-would-do-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-what-it-would-do-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-what-it-would-do-in-pwsh-still-light.svg">
<img src="asset/readme/check-what-it-would-do-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: ip6tables shows the broken nat rule naming interface 1, ivpn-ipv6-rule-repair --check reports the repair it would make, and the nat rule still names 1 afterwards.">
</picture>
</a>

</details>

Known issue:
the sentences after `would ` are in the past tense,
so the line reads `would repaired: ... added ...` when the pass ran nothing
([issue 7231](https://github.com/Aquaticats/Monochromatic/issues/7231)).

## What it repairs, in plain words

IVPN's split tunnelling puts the programs the owner chose into a group,
and writes firewall rules for every program outside that group,
so their traffic leaves through the ordinary network connection instead of the VPN.
Some of those rules need the name of the network interface the machine's IPv6 traffic leaves by.

IVPN builds those rules when it starts or when it reconnects.
If that moment comes before the machine has an IPv6 default route,
the client has no interface name to write,
and its own script slips:
a number lands where the interface name belongs,
so the rule reads `-o 1` or `-o 0` instead of `-o wlan0`.
A rule naming an interface that does not exist matches nothing,
so the packets it was meant to rewrite the source address of go out with an address that belongs to the VPN's own tunnel instead of to the physical link.
The network then drops them,
and every program on this machine that is not in the VPN's group loses IPv6 while IPv4 keeps working.

The same slip also leaves out the two rules that drop the VPN group's own packets while the VPN is disconnected,
because the argument that would have set them is the number that slipped into the interface's place.

So the symptom the repair addresses is one of these:

- IPv6 works nowhere on this machine except inside programs started with `ivpn splittun -execute`;
- IPv4 works everywhere,
 at the same moment;
- `ivpn status` says inverse split tunnel mode is on;
- `ip6tables -t nat -S IVPN_ST_POSTROUTING` names an interface that is not in `ip link` output.

## What it does about it

Once a minute it:

1.  reads the interface of this machine's IPv6 default route;
2.  reads the six chains IVPN's split-tunnel script declares,
 from the tables the script uses;
3.  decides whether those chains are what that script writes,
  by comparing every rule of the three it may touch against the shapes the script leaves (see `doc/what-ivpn-writes-and-what-this-repairs.md`,
 which quotes the script by path and line);
4.  when the nat chain's one masquerade rule names an interface that `/sys/class/net` does not hold,
 replaces that rule in place with the same rule naming the interface the default route uses;
5.  when the IPv4 chains of the same build also hold the group's drop rule and the IPv6 ones lack it,
  adds that same rule to both IPv6 chains,
 in the position the script writes it;
6.  reads the IPv6 policy rule list,
 and while IVPN's rule for marked packets is present and the split tunnel is on,
 keeps `from all lookup main suppress_prefixlength 0` with protocol tag `202` in front of it;
 when IVPN's mark rule is gone or the split tunnel is off,
 takes back the rule tagged `202` and no other;
7.  writes one line to the journal,
 and nothing else.

## What it never touches

- Any file of IVPN's.
  It reads no file of the client's at all:
 it reads the kernel's rule tables.
- Any route and the split tunnel's cgroup.
 It changes no route and no traffic to the internet.
- Any policy rule except the one IPv6 main-table suppression rule it tags with protocol `202`.
 It reads the IPv6 policy rule list and leaves every other rule alone,
 including a main-table suppression rule another writer made:
it removes its own rule instead.
- A policy rule list it does not recognise.
 A rule list holding a line outside the kernel's local,
 main and default rules,
 IVPN's mark rule,
 WireGuard's IPv6 rule and a main-table suppression rule is left as it is,
 and its journal line names the rule it met.
 IVPN's chains are repaired all the same.
- Any IPv4 rule.
 It reads the IPv4 chains only as the client's own statement of what the same build meant.
- A chain it does not recognise.
  A rule set that matches no shape this package documents is refused,
 and its journal line names the chain and the rule it met.
- Any IPv4-only change of behaviour,
  and any command that makes IVPN reconnect or rebuild its rules.
  The owner's answer of 2026-11-29 covers exactly the two IPv6 chains above;
  see `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "IPv6 on this machine:
  a repair unit keeps the VPN client's IPv6 rules right,
 and the two block rules are added".

## The lines it writes, and what to do with each

Every line starts with `[ivpn-ipv6-rule-repair]`,
then the level.

### `info: repaired: …`

What it means:
a pass changed something.
The sentence names the interface the nat chain now masquerades with,
and the interface it named before;
when it applied,
that it added the group's drop rule to the two IPv6 chains;
and,
for the policy rule,
whether it added or moved the main-table suppression rule tagged `202`,
or removed it because IVPN's mark rule is off or gone.

What to do:
nothing.
The repaired rules are what the client's own script writes for this machine,
and IVPN's next rebuild of its rules replaces them with its own.

### `warn: refused: …`

What it means:
the repair found IVPN's chains,
but at least one of them holds a rule the script does not write,
so it did nothing.
The sentence names the chain or the policy rule,
the rule it met and,
for a chain,
the rule the script writes there (with the line of `splittun.sh` that writes it).

What to do:
read the chain the line names (`ip6tables -S <chain>`,
or `ip6tables -t nat -S IVPN_ST_POSTROUTING`),
or the rule list (`ip -6 rule show`).
If another firewall or a hand edit put that rule there,
remove it or leave the repair refused;
if the rule looks like a newer IVPN's way of writing the chain,
this package needs that shape added before it will act.
Nothing is ever edited on this path.

### `warn: … The client rebuilt its chains through all 3 rounds of this pass …`

What it means:
the repair kept finding the chains changed under it,
which is what a reconnect looks like from here.
It stopped rather than chase the client,
and changed nothing on its last round.

What to do:
nothing.
The next minute's pass reads the chains again;
this line repeating for many minutes is worth looking at the client's own log for.

### `debug: nothing to do: …`

What it means:
one of the reasons a pass changes nothing:
the client's split tunnel is not on;
the chains name an interface of this machine;
the machine has no IPv6 default route,
so no interface is the right one to name;
the client wrote the chains for a machine with no IPv6 route,
which is its own blocking branch;
the policy rule already stands right;
or another main-table suppression rule already stands in front of IVPN's mark rule.

What to do:
nothing.
These lines appear only in the journal,
at debug,
and are there to answer "why did it not act?"
long after the fact.

### `error: …`

What it means:
the pass could not read the machine at all,
for example because `ip6tables` refused it.
The message holds the command,
its status and what it printed.

What to do:
run the command the line names,
as root,
and read the answer.
The unit records a failed start for this,
so `systemctl status ivpn-ipv6-rule-repair.service` shows it too.

## How a change stays safe while the client rewrites the chains

The client rewrites these chains whenever it reconnects,
so a repair that acted on a reading taken a moment earlier could remove a rule the client had just written,
or add a second copy of one.
Two things keep that from happening:

- The interface is repaired with `ip6tables -t nat -R IVPN_ST_POSTROUTING 1 <the rule, naming the right interface>`,
  which replaces the chain's only rule in place.
  A replace can neither add a rule nor remove one,
  so a client rebuild between the read and the write leaves either the client's own rule or the repaired one,
 and never two of one and never none.
- The group's drop rule is only added after a fresh read of the chain it goes into,
  made as the command is about to run.
  If the chain holds it by then,
  the command is skipped.
  If a rebuild still lands between that read and the write,
  the next round sees the chain holding two copies and removes one,
 and the line the pass logs says so.

Every round reads the chains again before it decides anything,
so no round acts on an earlier round's reading,
and a command the kernel refuses ends the round instead of being forced.
`control/repair-against-real-ip6tables.integration.test.ts` stages exactly those rebuilds against the real `ip6tables` and asserts the chains end with one rule,
never two and never none.

## Install

The install is three steps,
and none of them reloads or re-executes the service manager.

The program under `/etc` is one built file,
not the package's source:
the build bundles the modules into `dist/final/node/repair.mjs`,
and that file is what the unit runs.
Build it first:

```bash
pants --no-pantsd export-codegen //package/firewall/ivpn-ipv6-rule-repair:build
```

```bash
# 1. Copy the two unit files and the program into place.
sudo install -Dm644 -o root -g root package/firewall/ivpn-ipv6-rule-repair/systemd/ivpn-ipv6-rule-repair.service /etc/systemd/system/ivpn-ipv6-rule-repair.service
sudo install -Dm644 -o root -g root package/firewall/ivpn-ipv6-rule-repair/systemd/ivpn-ipv6-rule-repair.timer /etc/systemd/system/ivpn-ipv6-rule-repair.timer
sudo install -Dm644 -o root -g root package/firewall/ivpn-ipv6-rule-repair/dist/final/node/repair.mjs /etc/ivpn-ipv6-rule-repair/repair.mjs

# 2. Enable the timer without reloading the manager.
sudo systemctl enable --no-reload ivpn-ipv6-rule-repair.timer

# 3. Start it. `start` loads the unit files from disk as they now stand.
sudo systemctl start ivpn-ipv6-rule-repair.timer
```

Three steps,
and no reload of the service manager anywhere in them:

- `install` copies the files;
 a hand-placed unit file is the administrator's to load.
- `systemctl enable --no-reload` makes the link under `timers.target.wants`,
  so the timer starts by itself at the next boot.
  `--no-reload` is `systemctl --help`'s "Don't reload daemon after en-/dis-abling unit files":
  plain `enable` reloads the manager instead,
 which `systemctl(1)` describes for `enable` as "the system manager configuration is reloaded (in a way equivalent to `daemon-reload`)".
- `systemctl start` loads the unit from the files on disk as they now stand.

To confirm what is installed:

```bash
systemctl show ivpn-ipv6-rule-repair.timer --property=FragmentPath,Unit,NextElapseUSecRealtime
systemctl show ivpn-ipv6-rule-repair.service --property=FragmentPath,ExecStart
```

`FragmentPath` names the installed file,
`NextElapseUSecRealtime` the minute the timer next fires,
and `ExecStart` the program the service runs.
`pants --no-pantsd export-codegen //package/firewall/ivpn-ipv6-rule-repair:check.installed` compares all three installed files with the repository's and fails,
naming both paths,
when they differ or when an installed unit is a link.

After editing a file in this package,
copy it again with the same `install` line and run `systemctl restart ivpn-ipv6-rule-repair.timer`:
`restart` loads the timer's file as it now stands,
and it is not a reload of the manager either.

### What this machine must have

- Linux with `ip6tables` and `iptables` whose `-S`,
  `-R`,
 `-I` and `-D` behave as xtables' own manual describes (they are `/usr/bin/xtables-nft-multi` on this machine).
- `ip` from iproute2,
 at `/usr/sbin/ip`.
- A Node at `/usr/bin/node` that can run a `.mjs` file:
  the machine's packaged `nodejs` (26.13.1 on this machine) is that.
  The unit names that path,
  not a toolchain inside an account's home,
 because root runs it and should not depend on that account's tree.
- `/sys/class/net` readable,
 which it is for root on any Linux.
- Root:
  reading the rule tables and writing them both need `CAP_NET_ADMIN`,
 and the unit is a system unit.

It needs nothing of IVPN's except the chains the client writes while its split tunnel is on.

## How to see what it would do

```bash
# Reads the machine and prints what one pass would do, without changing a rule. Needs root to read the tables.
sudo node /etc/ivpn-ipv6-rule-repair/repair.mjs --check
```

In the repository,
before installing,
the same answer comes from `src/bin/repair.ts`:

```bash
pants --no-pantsd export-codegen //package/firewall/ivpn-ipv6-rule-repair:check
```

## How to remove it

```bash
# Stop and disable the timer, then remove the files.
sudo systemctl disable --now ivpn-ipv6-rule-repair.timer
sudo rm /etc/systemd/system/ivpn-ipv6-rule-repair.timer
sudo rm /etc/systemd/system/ivpn-ipv6-rule-repair.service
sudo rm --recursive /etc/ivpn-ipv6-rule-repair
```

`disable --now` stops the timer and removes its `timers.target.wants` link in one command and does not reload the manager;
the next boot simply no longer starts it.

Remove it when the client writes these chains right on a machine with no IPv6 route yet,
which is the defect this package stands in front of:
after IVPN's own script quotes the interface word it passes to `init_iptables` (`splittun.sh:387` at tag `v3.15.15`),
nothing here has anything to repair.
Until then,
a machine that keeps its IPv6 is the better trade,
and this package is one more thing to remove afterwards.

Removing it leaves the client's chains exactly as the client last wrote them,
but the policy rule tagged `202` would stay until removed by hand:
run `sudo ip -6 rule del pref <n> from all lookup main suppress_prefixlength 0 protocol 202`
for the preference `ip -6 rule show` prints for it,
before removing the files.
Nothing else of this package stays behind,
and it kept no state.

## The tests, and the control that proves the rule texts

```bash
pants --no-pantsd export-codegen //package/firewall/ivpn-ipv6-rule-repair:build
pants --no-pantsd export-codegen //package/firewall/ivpn-ipv6-rule-repair:test.unit
pants --no-pantsd export-codegen //package/firewall/ivpn-ipv6-rule-repair:lint.types
pants --no-pantsd export-codegen //package/firewall/ivpn-ipv6-rule-repair:lint.oxlint
```

The unit tests run the repair's own code against a stand-in firewall (`src/test-fixtures.ts`) that answers the way the kernel's programs answer,
and they stage a client rebuild between two of the repair's steps.
They touch nothing on this machine:
no rule,
no interface,
no file.

The rule texts are proved against the kernel by a control that runs the repair inside a container with no part of this machine's network (`--network=none`) and a network namespace of its own,
where the real `ip6tables` takes each text or refuses it:

```bash
# Wrap it in a capped scope of its own, as every command of a run is; the container carries its own limits.
systemd-run --user --scope --slice=agent-work.slice --property=MemoryMax=2G --property=CPUQuota=200% --property=TasksMax=256 --property=IOWeight=1 --property=RuntimeMaxSec=600 --expand-environment=no -- pants --no-pantsd export-codegen //package/firewall/ivpn-ipv6-rule-repair:control.real-ip6tables
```

It prints one line per control:
a pass that only reports leaves the wrong interface in place;
a pass that repairs names the interface the default route uses;
a rule naming `0` is repaired as well as one naming `1`;
chains naming an interface of the machine are left alone;
with no IPv6 default route nothing is changed;
a chain holding a rule IVPN never writes is refused by name;
a client rebuild between the read and the replace leaves one rule and not two;
one between the guard read and the insert leaves one drop rule per chain;
a second pass changes nothing;
the built program the unit runs repairs the chains by itself;
a marked IPv6 connection to an invented house address times out before the pass and answers after it;
a marked lookup for an invented address outside the house still uses IVPN's table;
IVPN rebuilding its mark rule in front makes the connection time out until the next pass;
and switching the split tunnel off takes the rule back while leaving another writer's rule.

## Layout

- `src/limit.ts`:
  every constant,
  duration and limit,
 each with what chose it.
- `src/found.ts`:
  the words,
  the chains and the "a value,
 or nothing" answer everything else is built on.
- `src/ivpn-rules.ts`:
  the rules IVPN's script writes,
 each citing the line that writes it.
- `src/rule-compare.ts`:
  reading a chain's classid,
  its first disagreement with a shape,
 and its rules with a doubled one left out.
- `src/chain-shapes.ts`:
  the whole chains the script leaves behind,
 and which one a chain is.
- `src/machine.ts`:
  reading the tables,
 the interfaces,
 the default route and the IPv6 policy rule list.
- `src/policy-rules.ts`:
  what the IPv6 policy rule list says about IVPN's mark rule and this package's suppression rule,
 or the sentence that leaves those rules alone.
- `src/policy-rule-step.ts`:
  the add,
  move or delete of this package's policy rule.
- `src/assess.ts`:
  what IVPN's chains say,
 or the refusal that ends a pass.
- `src/step.ts`:
  the one step a round takes,
 and the commands it names,
 including the policy rule's add,
 move and delete.
- `src/pass.ts`:
  the rounds,
  the guards,
 the journal lines and the exit status.
- `src/bin/repair.ts`:
 the entry point the unit runs.
- `control/`:
  the control against the real `ip6tables`,
 which only runs inside the container the task builds.
- `src/test-fixtures.ts`,
  `src/client-build-fixture.ts`:
 the stand-in firewall and the chains one build writes.
- `systemd/`:
 the root unit and its timer.
- `doc/what-ivpn-writes-and-what-this-repairs.md`:
 the reading of IVPN's script this package rests on.

## The unit's limits, and what sized each

- `MemoryMax=96M`:
  one pass measured 35 MiB resident and ten threads on this machine,
 with no rule listing in hand at the time.
- `TimeoutStartSec=40`:
  the program stops itself at 30 seconds,
 and this bound ends a pass whose own deadline could not fire.
- `TasksMax=32`:
 the measured ten threads plus one `ip6tables` child at a time.
- `LOCK_WAIT_SECONDS=5`:
  each rule command waits up to five seconds for the xtables lock that the client's own script also takes,
 and waits two itself.
- The timer's minute is the owner's decision of 2026-11-29,
  not this package's;
 `AccuracySec=1s` keeps it a minute rather than "about a minute".

## Status

Unapproved and non-final;
the owner declares completion.
This round installed nothing,
started none of the units this package installs,
ran no command as root,
and ran no `ip6tables`,
`iptables`,
`nft` or `ivpn` command against this machine:
every rule it wrote was written inside a container's own network namespace.
