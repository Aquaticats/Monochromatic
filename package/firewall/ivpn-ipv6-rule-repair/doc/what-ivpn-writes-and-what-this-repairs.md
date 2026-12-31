# What IVPN's split-tunnel script writes, and what this repair can know about it

Unapproved and non-final.
Written 2026-11-29 by the round that made this package;
the owner declares completion.

Every claim about IVPN's own behaviour here is read from `daemon/References/Linux/etc/splittun.sh` at tag `v3.15.15`,
cloned from `https://github.com/ivpn/desktop-app` into this round's scratch folder.
The tag peels to commit `f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54` (`git rev-parse HEAD` in that clone,
`git log -1 --format=%cI` reading `2026-09-01T15:04:03+03:00`),
and the daemon caller is `daemon/splittun/splittun_linux.go` at the same commit.

The chains this machine held on 2026-11-29 are quoted from the coordinating session's measurement of that day,
which the decision record cites (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"IPv6 on this machine:
a repair unit keeps the VPN client's IPv6 rules right,
and the two block rules are added").
No address,
hardware address,
network name,
account name or host name appears here;
the classid is IVPN's own constant and the interface name is the generic one its own help text prints.

## The six chains

`init` declares them all in one run,
from the names at `splittun.sh:36-41`:

- `splittun.sh:200`:
 `IVPN_ST_POSTROUTING` in the mangle table;
- `splittun.sh:201`:
 `IVPN_ST_OUTPUT` in the mangle table;
- `splittun.sh:202`:
 `IVPN_ST_PREROUTING` in the mangle table;
- `splittun.sh:203`:
 `IVPN_ST_POSTROUTING` in the nat table;
- `splittun.sh:204`:
 `IVPN_ST_OUTPUT` in the filter table;
- `splittun.sh:205`:
 `IVPN_ST_INPUT` in the filter table.

`init` then calls `init_iptables` twice,
once per family (`splittun.sh:381` for IPv4,
`splittun.sh:387` for IPv6),
and the second call's third argument is the number `block` (`splittun.sh:383-386`).

## The two variables that decide every rule

`init_iptables` takes `def_inf_name` and `inverse_block` (`splittun.sh:182-184`).
Everything that differs between a right build and a wrong one follows from those two:

- the interface the masquerade rule names,
 and whether that rule exists at all;
- which of two branches fills both filter chains:
  the one that lets the group's packets through while the client knows an interface,
 or the one that drops them while it does not;
- whether the two rules that block the VPN-only group are written,
 which depends on `inverse_block` and on the inverse-mode flag alone.

## The nat chain: one rule, naming the interface

In inverse mode with an interface,
`init_iptables` writes one rule into `IVPN_ST_POSTROUTING` of the nat table (`splittun.sh:211-213`):

```text
-m cgroup ! --cgroup <classid> -o <interface> -j MASQUERADE
```

With no interface the whole block is skipped (`splittun.sh:211`),
so the chain keeps no rule at all.

`<classid>` is `_cgroup_classid` (`splittun.sh:28`),
`0x4956504e`,
which `ip6tables -S` prints in decimal.
This repository's record of 2026-11-29 read it as `1230393422`.
The `!` is `inverseOption`,
which inverse mode sets (`splittun.sh:188-193`);
without inverse mode the word is absent and the rule matches the group instead of everything outside it.

## The filter chains: five shapes in inverse mode

`IVPN_ST_OUTPUT` and `IVPN_ST_INPUT` are filled with every rule inserted at the top (`splittun.sh:196-197` says so),
so the listing's order is the reverse of the script's order.
Reading the inserts back gives four shapes for each chain:
the drop rule present or absent,
and an interface known or not.

With an interface,
the output chain reads,
top first:

```text
-o lo -j ACCEPT                                              (splittun.sh:248)
-m cgroup --cgroup <classid> -j DROP                         (splittun.sh:242, only when inverse_block is 1)
-p udp -m udp --dport 53 -j RETURN                           (splittun.sh:237)
-p tcp -m tcp --dport 53 -j RETURN                           (splittun.sh:236)
-m cgroup ! --cgroup <classid> -j ACCEPT                     (splittun.sh:222)
```

and the input chain:

```text
-i lo -j ACCEPT                                              (splittun.sh:249)
-m cgroup --cgroup <classid> -j DROP                         (splittun.sh:243, only when inverse_block is 1)
-m mark --mark 0xca6c -j ACCEPT                              (splittun.sh:224)
-m cgroup ! --cgroup <classid> -j ACCEPT                     (splittun.sh:223)
```

With no interface,
the same inserts replace the two accepts with drops and move the mark rule's target with them (`splittun.sh:226-231`):

```text
-o lo -j ACCEPT / -i lo -j ACCEPT
-m cgroup --cgroup <classid> -j DROP                         (splittun.sh:242-243, when inverse_block is 1)
-p udp -m udp --dport 53 -j RETURN
-p tcp -m tcp --dport 53 -j RETURN
-m cgroup --cgroup <classid> -j DROP                         (splittun.sh:228, the interface-absent word)
-m mark --mark 0xca6c -j DROP                                (splittun.sh:230)
```

In that branch the two drop rules are the same text,
so a build with the block argument writes the rule twice in each chain.

The mark is `_packets_fwmark_value` (`splittun.sh:60`),
`0xca6c`,
and the DNS returns are the two port 53 rules that end inverse mode's insert group (`splittun.sh:234-238`).

## Which rules depend on the two block arguments

`init` computes one number for IPv6 (`splittun.sh:383-386`):

```sh
block=0
if [ ! ${_is_inversed_blocked} -eq 0 ] || [ ! ${_is_inversed_blocked_ipv6} -eq 0 ]; then
    block=1
fi
```

and passes IPv4 only `_is_inversed_blocked` (`splittun.sh:381`).
So:

- IPv4 gets the two drop rules exactly when `-inverse_block` was passed.
- IPv6 gets them when either `-inverse_block` or `-inverse_block_ipv6` was passed.
- An IPv4 chain holding the drop rule therefore proves the IPv6 rule was meant to be written,
  because that means `-inverse_block` was passed,
 which sets `block=1`.
- The reverse does not hold:
  `-inverse_block_ipv6` alone sets `block=1` and leaves IPv4 without the rule.
  So a missing IPv4 rule decides nothing,
 and this repair adds nothing on its strength.

The daemon passes those arguments from `enable` (`splittun_linux.go:383-410`):
`-inverse` always in inverse mode (`:398`),
`-inverse_block` while the VPN is not connected and the owner allows no connectivity without it (`:399-401`),
and `-inverse_block_ipv6` while the VPN is connected and the tunnel has no IPv6 address (`:402-404`).
It never passes `-interface6` or `-gateway6`:
the script finds the interfaces itself.

## Why a build without an IPv6 route names an interface that is not one

`detectDefRouteVars` reads the IPv6 default route with `ip -6 route | awk '/default/ {print $3, $5}'` (`splittun.sh:162`).
When no default route exists,
that yields two empty words.
The call that hands them to `init_iptables` quotes neither (`splittun.sh:387`):

```sh
init_iptables  ${_bin_ip6tables} ${_def_interface_nameIPv6} ${block}
```

An unquoted empty word vanishes,
so the third argument slides into the second parameter:
`def_inf_name` becomes the number `block` held,
and `inverse_block` becomes empty.
What bash does with that call is not a reading of the source;
it is one command:

```sh
$ bash -c 'f() { echo "arg2=[$2] arg3=[$3]"; }; iface=""; block=1; f ip6tables ${iface} ${block}; block=0; f ip6tables ${iface} ${block}'
arg2=[1] arg3=[]
arg2=[0] arg3=[]
```

So the same slip writes `-o 1` when the daemon passed `-inverse_block` (the VPN was not connected) and `-o 0` when it passed no block argument (the VPN was connected).
Both are on record on this machine:
the chain the session read at 2026-11-29T17:33 held `-o 1`,
and the coordinating session reports the client's daemon log for 17:55 and 18:00 showing
`splittun.sh start -inverse` with no block argument while the VPN was connected.
This round did not read that daemon log itself,
so the `0` of that second case is that session's reading and this script's own argument handling,
not a line this round saw.

Two further consequences follow from the same shift,
not from any second defect:

- `def_inf_name` is not empty,
  so `init_iptables` takes the interface-present branch (`splittun.sh:221-224`) and writes the two accepts,
 even though no interface was known.
- `inverse_block` is empty,
  so `[ ${inverse_block} -eq 1 ]` (`splittun.sh:241`) is an error rather than a test and the two drop rules are never written,
 even when the daemon asked for them.

That is exactly what this machine held:
a nat rule naming `1`,
both filter chains holding the accepts,
and no drop rule in either family's IPv6 chains,
while the IPv4 chains held theirs.

## The chains this machine held, and the repaired ones

Quoted from the coordinating session's measurement of 2026-11-29,
with only the chain's own words:

```text
the IPv6 nat chain before:
-A IVPN_ST_POSTROUTING -o 1 -m cgroup ! --cgroup 1230393422 -j MASQUERADE
after one hand repair at 17:30:41:
-A IVPN_ST_POSTROUTING -o wlan0 -m cgroup ! --cgroup 1230393422 -j MASQUERADE

the IPv6 output chain, as the client wrote it:
-A IVPN_ST_OUTPUT -o lo -j ACCEPT
-A IVPN_ST_OUTPUT -p udp -m udp --dport 53 -j RETURN
-A IVPN_ST_OUTPUT -p tcp -m tcp --dport 53 -j RETURN
-A IVPN_ST_OUTPUT -m cgroup ! --cgroup 1230393422 -j ACCEPT

the IPv4 output chain of the same build:
-A IVPN_ST_OUTPUT -o lo -j ACCEPT
-A IVPN_ST_OUTPUT -m cgroup --cgroup 1230393422 -j DROP
-A IVPN_ST_OUTPUT -p udp -m udp --dport 53 -j RETURN
-A IVPN_ST_OUTPUT -p tcp -m tcp --dport 53 -j RETURN
-A IVPN_ST_OUTPUT -m cgroup ! --cgroup 1230393422 -j ACCEPT
```

The IPv6 input chain read the same way:
`-i lo -j ACCEPT`,
`-m mark --mark 0xca6c -j ACCEPT`,
`-m cgroup ! --cgroup 1230393422 -j ACCEPT`,
with no drop rule.

After the client rebuilt its own rules at 17:39 with an IPv6 default route present,
its IPv6 chains read the same as its IPv4 ones,
line for line.
Since 18:00:03 that day the VPN is connected,
so the daemon passes no block argument at all and neither family's chains hold a drop rule:
a connected client writes none.

## What this repair can know from the machine alone, and what it cannot

It can know,
from the chains and the interface folders:

- the classid,
  read from the chains (`--cgroup <n>`),
 never assumed;
- the mark,
 checked against the script's `0xca6c`;
- whether the build had an interface,
  from whether the nat chain names one,
 cross-checked against which branch the filter chains are in;
- whether the build passed the block argument for IPv4,
  and therefore for IPv6,
 from the IPv4 chains;
- whether the interface a rule names exists,
 from `/sys/class/net`;
- which interface the machine's IPv6 default route uses now,
 from `ip -6 route show default`.

It cannot know:

- what the build intended when the nat chain names no interface at all:
  no interface word means no name to repair,
  and the client's own blocking branch is a legitimate thing for it to write,
 so the repair changes nothing there;
- whether `-inverse_block_ipv6` alone was passed,
 because IPv4 would then lack the rule this repair reads as proof;
- the client's intent for an interface that exists but is not the default route's:
 a name that is on the machine is left alone;
- which release of the script is installed beyond the shapes it writes:
  a chain that matches no shape this document names is refused,
 not guessed at;
- anything about routes or the cgroup:
  this program changes no route,
 and it never writes a file of IVPN's.

## The IPv6 policy rule this package keeps

On 2026-12-31 the owner answered issue 7379 with "Yes,
build and install":
the timer's pass keeps the one IPv6 routing rule in place that lets programs outside the VPN reach the networks of the house directly.
The cause and the reproduction are in
[`doc/troubleshooting/ivpn-3-17-inverse-split-tunnel-sends-ipv6-of-the-local-network-to-the-router.md`](../../../../doc/troubleshooting/ivpn-3-17-inverse-split-tunnel-sends-ipv6-of-the-local-network-to-the-router.md).

With IVPN's inverse split tunnel on and its IPv6 rule for marked packets (`from all fwmark 0xca6c lookup ivpn-exclude-tbl`) present,
this package keeps `from all lookup main suppress_prefixlength 0` in front of it.
The rule carries the protocol tag `202` (`protocol 202` when added,
printed as `proto 202` by `ip -6 rule show`),
which is how this package tells its rule apart from any other writer's.
`ip -6 rule add` with no preference puts the new rule before the listed rules,
so the rule stands in front of IVPN's mark rule.
When IVPN rebuilds its mark rule in front of it,
the next pass deletes the rule tagged `202` and adds it again in front.
A pass that finds everything right changes nothing and prints nothing above debug.
When IVPN's IPv6 mark rule is gone or the split tunnel is off,
the pass deletes only the rule tagged `202`.

It never deletes a suppression rule without that tag.
If IVPN one day writes its own main-table suppression rule with a different tag,
and that rule stands in front of IVPN's mark rule,
this package removes its own rule and leaves IVPN's in place;
if IVPN's rule stands behind this package's rule,
this package leaves both.
A policy rule list holding a line this package does not understand is left as it is,
with one journal line naming what it met;
IVPN's chains are repaired all the same.
