# IVPN 3.17.1 inverse split tunnel sends IPv6 of the local network to the router because its script omits the IPv6 main-table suppression rule

Unapproved and non-final.
Written 2026-12-31 by this session from its own measurements;
the owner declares completion.
Decisions marked **Written by Claude** have no owner acceptance,
rejection or edit (none).
No real address,
host name,
network interface name,
account or place appears.

## Symptom

On 2026-12-30 at 23:42,
with IVPN in inverse split tunnel mode,
its firewall off,
and "Allow LAN" on,
no program outside the VPN reached another computer in the house over IPv6
([issue 7379][issue-7379]).
Of the connections to the `ssh` port of the two computers 6 of 6 timed out over IPv6,
and 6 of 6 pings got no answer;
from the other computer in the house the same addresses answered.
Over IPv4 the connections worked,
and `ssh -4` reached both computers ([issue 7378][issue-7378]).

The two rule lists measured on 2026-12-30,
and again on this workstation on 2026-12-31,
are identical to each other and to [issue 7379][issue-7379].
The IPv4 list has a `from all lookup main suppress_prefixlength 0` rule at preference 32757,
before the rule for mark `0xca6c` at 32758.
The IPv6 list has no such rule:

```text
# ip -4 rule show
0:	from all lookup local
32757:	from all lookup main suppress_prefixlength 0
32758:	from all fwmark 0xca6c lookup ivpn-exclude-tbl
32764:	not from all fwmark 0xca6c lookup 51820
32766:	from all lookup main
32767:	from all lookup default
# ip -6 rule show
0:	from all lookup local
32765:	from all fwmark 0xca6c lookup ivpn-exclude-tbl
32766:	from all lookup main
```

Table `ivpn-exclude-tbl` holds one default route per family and no route for a prefix of the house
(`ip -4 route show table ivpn-exclude-tbl` and `ip -6 route show table ivpn-exclude-tbl` printed one line each;
the IPv6 case at the time of [issue 7379][issue-7379] was the same).
A lookup for a house IPv6 address with mark `0xca6c` answered `via <router> table ivpn-exclude-tbl`,
while the same lookup without the mark answered directly;
for a house IPv4 address both answered directly ([issue 7379][issue-7379]).

## Root cause

### The IPv4 suppression rule is written by IVPN's own script

The IPv4 rule present on the host is the one IVPN's own script wrote last,
not WireGuard's original rule and not `wg-quicker`'s.
IVPN's `daemon/References/Linux/etc/splittun.sh` at tag `v3.17.1`
(commit `6805e943bc335d7fbd99cffd633d96747d9cbeae`)
has a block named "Compatibility with WireGuard rules" that deletes and re-adds the IPv4 rule
when it sees WireGuard's IPv4 rule ([`splittun.sh:414-441`][src-splittun-compat]):

<!-- quote: splittun.sh:414-441 -->
```sh
    # Compatibility with WireGuard rules 
    ##############################################
    # Check iw WG connected
    _ret=$(${_bin_ip} rule list not from all fwmark 0xca6c) # WG rule
    if [ ! -z "${_ret}" ]; then
        # Only for WireGuard connection:
        # Ensure rule 'rule add from all lookup main suppress_prefixlength 0' has higher priority
        #
        # This wireguard rule respects the manually configured routes in the main table. 
        # (routing decision is ignored for routes with a prefix length of 0 (it is 'default' route: 0.0.0.0/0))
        #
        # Info:
        #   wireguard adds such rules:
        #   	from all lookup main suppress_prefixlength 0
        #   	not from all fwmark 0xca6c lookup 51820

        ${_bin_ip} rule del from all lookup main suppress_prefixlength 0 > /dev/null 2>&1
        ${_bin_ip} rule add from all lookup main suppress_prefixlength 0

        if [ -f /proc/net/if_inet6 ]; then
            _ret=$(${_bin_ip} -6 rule list not from all fwmark 0xca6c) # WG rule
            if [ ! -z "${_ret}" ]; then
                ${_bin_ip} -6 rule del from all lookup main suppress_prefixlength 0 > /dev/null 2>&1
                ${_bin_ip} -6 rule add from all lookup main suppress_prefixlength 0
            fi
        fi
    fi
```

`ip rule add` without `pref` puts a new rule ahead of the existing custom rules,
and a later `start` deletes and re-adds the IPv4 rule,
so the deletion and re-add at lines 431 and 432 leave it above the script's own mark rule.
The daemon runs `start` for each configuration or connection-state application
([`splittun_linux.go:383-423`][src-linux-enable]).

Earlier in the same `init` function the script writes its own mark rules into `ivpn-exclude-tbl`
([`splittun.sh:393-406`][src-splittun-table]):

<!-- quote: splittun.sh:393-406 -->
```sh
    if ! ${_bin_grep} -E "^[0-9]+\s+${_routing_table_name}\s*$" /etc/iproute2/rt_tables &>/dev/null ; then
        # initialize new routing table
        mkdir -p /etc/iproute2
        echo "${_routing_table_weight}      ${_routing_table_name}" >> /etc/iproute2/rt_tables

        # Packets with mark will use splittun table
        ${_bin_ip} rule add fwmark ${_packets_fwmark_value} table ${_routing_table_name}

        if [ ! -z ${_def_gatewayIPv6} ]; then
            if [ -f /proc/net/if_inet6 ]; then
                # Packets with mark will use splittun table
                ${_bin_ip} -6 rule add fwmark ${_packets_fwmark_value} table ${_routing_table_name}
            fi
        fi
```

The IPv4 rule is added unconditionally,
the IPv6 rule only when an IPv6 default gateway exists.
`updateRoutes` then puts a default route through the router into that table for each family
([`splittun.sh:448-462`][src-splittun-routes]):

<!-- quote: splittun.sh:455-461 -->
```sh
    # splittun table has a default gateway to the default interface
    if [ ! -z ${_def_gateway} ] && [ ! -z ${_def_interface_name} ]; then        
        ${_bin_ip} route replace default via ${_def_gateway} dev ${_def_interface_name} table ${_routing_table_name}  
    fi
    if [ -f /proc/net/if_inet6 ] && [ ! -z ${_def_gatewayIPv6} ] && [ ! -z ${_def_interface_nameIPv6} ]; then
        ${_bin_ip} -6 route replace default via ${_def_gatewayIPv6} dev ${_def_interface_nameIPv6} table ${_routing_table_name}
    fi
```

### The IPv6 suppression rule is gated on a WireGuard rule this tunnel does not have

The inner test at lines 434 to 439 adds the IPv6 suppression rule only when
`ip -6 rule list not from all fwmark 0xca6c` prints something.
That rule of WireGuard's is written by `wg-quick` from wireguard-tools `v1.0.20260223`,
which IVPN bundles and installs at `/opt/ivpn/wireguard-tools/wg-quick`
([`build-wireguard-tools.sh:13`][src-build-wg]).
On this workstation the installed `wg-quick` has the same SHA-256 as `src/wg-quick/linux.bash` at that tag's commit
(`sha256sum /opt/ivpn/wireguard-tools/wg-quick` compared with
`git show v1.0.20260223:src/wg-quick/linux.bash | sha256sum`).

`wg-quick` calls `add_default` only for an `AllowedIPs` prefix ending in `/0`,
and takes the address family from the prefix itself
([`linux.bash:168-180`][src-wgquick-route],
[`linux.bash:213-226`][src-wgquick-default]):

<!-- quote: linux.bash:173-179, 222-226 -->
```sh
	if [[ -n $TABLE && $TABLE != auto ]]; then
		cmd ip $proto route add "$1" dev "$INTERFACE" table "$TABLE"
	elif [[ $1 == */0 ]]; then
		add_default "$1"
	else
		[[ -n $(ip $proto route show dev "$INTERFACE" match "$1" 2>/dev/null) ]] || cmd ip $proto route add "$1" dev "$INTERFACE"
	fi
```

<!-- quote: linux.bash:222-226 -->
```sh
	local proto=-4 iptables=iptables pf=ip
	[[ $1 == *:* ]] && proto=-6 iptables=ip6tables pf=ip6
	cmd ip $proto rule add not fwmark $table table $table
	cmd ip $proto rule add table main suppress_prefixlength 0
	cmd ip $proto route add "$1" dev "$INTERFACE" table $table
```

A configuration with `AllowedIPs = 0.0.0.0/0` therefore gets the IPv4 pair and no IPv6 pair.
This host agrees:
its IPv6 rule list has no `not from all fwmark 0xca6c lookup 51820` rule,
and `ip -6 route show table 51820` printed nothing,
while `ip -4 route show table 51820` printed a default.
So `splittun.sh`'s IPv6 compatibility test sees nothing,
skips the IPv6 suppression rule,
and leaves its own IPv6 mark rule into `ivpn-exclude-tbl` in force.
Every IPv6 packet with mark `0xca6c` then matches that rule at 32765 and uses the table's only route,
the default through the router,
instead of the on-link route for the house in the main table.

For IPv4 the outer test found WireGuard's rule at 32764,
so the script had deleted and re-added the suppression rule,
placing it at 32757 above its mark rule at 32758.
`suppress_prefixlength 0` lets a main-table lookup ignore only routes of prefix length 0,
so the on-link house route still matches and the packet goes directly to the other computer.
IPv6 has no such rule,
so the packet goes to the router,
which does not forward it back onto the link.

The other candidate programs did not write the rule on this host:

- `wg-quick` wrote no IPv6 rule pair because the tunnel's `AllowedIPs` has no `::/0` prefix,
  as shown by the missing `not from all fwmark 0xca6c lookup 51820` rule in the IPv6 list.
- This repository's `wg-quicker` writes its suppression rule with an explicit preference,
  the `protocol 201` tag,
  and a paired `not fwmark` rule at the next preference
  (`package/wg/cli-quicker/src/tunnel-route.ts:129-170`,
  `package/wg/cli-quicker/src/tunnel-bypass-types.ts:65-71`).
  The host rule has no `proto 201`,
  and its neighbours are IVPN's mark rule at 32758 and WireGuard's rule at 32764,
  not a `wg-quicker` pair at adjacent preferences.
- IVPN's script deletes and re-adds the IPv4 rule on each `start`,
  so the rule on the host is the one that script wrote last.
  The network-namespace run in section "Verification" reproduces both host rule lists line for line
  from the script's own `ip` commands.

## Verification

### Version and source boundary

The workstation reported:

```text
$ ivpn -v
version:3.17.1 (date:2026-12-28 commit:c99d6a2016cbd1b18986ee3ca8b33aedd1745444) amd64
$ pacman --query ivpn ivpn-ui
ivpn 3.17.1-1
ivpn-ui 3.17.1-1
```

`gh release view v3.17.1 --repo ivpn/desktop-app` reports the tag published at `2026-12-22T08:32:32Z`,
and the tag peels to commit `6805e943bc335d7fbd99cffd633d96747d9cbeae`.
The commit the binary reports,
`c99d6a2016cbd1b18986ee3ca8b33aedd1745444`,
returns "No commit found for SHA" from GitHub,
so this page cites the tag.
The installed `/opt/ivpn/etc/splittun.sh` is readable by root only and could not be read here;
the file at tag `v3.17.1` has the same SHA-256 as the file at tag `v3.15.15`
(`git show v3.17.1:daemon/References/Linux/etc/splittun.sh | sha256sum` and the same for `v3.15.15`).
The installed `wg-quick` at `/opt/ivpn/wireguard-tools/wg-quick` matches
`src/wg-quick/linux.bash` at tag `v1.0.20260223` (commit `49ce333da02056ae7b22ee2aeb6afe8aaed79b19`) by SHA-256.

### Read-only probes

Run these on a machine showing the symptom:

```sh
ivpn -v
ip -4 rule show
ip -6 rule show
ip -4 route show table ivpn-exclude-tbl
ip -6 route show table ivpn-exclude-tbl
ip -4 route show table 51820
ip -6 route show table 51820
```

The decisive pair is in `ip -4 rule show` and `ip -6 rule show`:
only the IPv4 list has `from all lookup main suppress_prefixlength 0` ahead of the `0xca6c` rule.
The IPv6 list has no `not from all fwmark 0xca6c lookup 51820` rule,
and `ip -6 route show table 51820` prints nothing while `ip -4 route show table 51820` prints a default.

### Throwaway network-namespace reproduction

The harness builds three network namespaces (client,
router and target) on one bridge link using only documentation addresses (`192.0.2.0/24` and `2001:db8:1::/64`).
The router does not forward a packet back onto the link it arrived on.
It builds the rules and routes by the commands `splittun.sh` and `wg-quick` issue for an IPv4-only tunnel
(`start`,
`wg-quick` rules for `0.0.0.0/0`,
and three reconnects),
then connects from the client with `SO_MARK` set to `0xca6c`.
Before the socket tests,
`ip -4 rule show` and `ip -6 rule show` in the harness
were identical to the two lists in [issue 7379][issue-7379] (empty `diff` for both families).

Save this as `repro.sh` in a scratch directory and run it with
`unshare --user --map-root-user --mount --net --propagation private bash repro.sh` from that directory.

<!-- quote: repro.sh -->
```bash
#!/bin/bash
# Run inside: unshare --user --map-root-user --mount --net --propagation private bash repro.sh
# Throwaway topology: client, router and target namespaces in one link.
# Rules and routes are built by the ip commands IVPN 3.17.1's splittun.sh and the
# bundled wg-quick (wireguard-tools v1.0.20260223) issue, for an IPv4-only tunnel
# (AllowedIPs = 0.0.0.0/0).
set -euo pipefail

mount --make-rprivate /
mount -t tmpfs tmpfs /run
: > rt_tables
mount --bind "$PWD/rt_tables" /etc/iproute2/rt_tables
mkdir -p /run/netns
mount --bind /run/netns /run/netns
ip netns add router
ip netns add target
cleanup() {
  ip netns delete router 2>/dev/null || true
  ip netns delete target 2>/dev/null || true
}
trap cleanup EXIT

# One L2 segment on the router's bridge: client and target share a link with the router.
ip link add c0 type veth peer name lan-c
ip link set lan-c netns router
ip link add t0 type veth peer name lan-t
ip link set t0 netns target
ip link set lan-t netns router
ip -n router link add br0 type bridge
for dev in lan-c lan-t; do ip -n router link set "$dev" master br0; ip -n router link set "$dev" up; done
ip -n router link set lo up
ip -n router link set br0 up
ip link set c0 up
ip -n target link set lo up
ip -n target link set t0 up

ip addr add 192.0.2.2/24 dev c0
ip addr add 2001:db8:1::2/64 dev c0 nodad
ip -n router addr add 192.0.2.1/24 dev br0
ip -n router addr add 2001:db8:1::1/64 dev br0 nodad
ip -n target addr add 192.0.2.3/24 dev t0
ip -n target addr add 2001:db8:1::3/64 dev t0 nodad

# The router does not forward a packet back onto the link it arrived on.
nsenter --net=/run/netns/router sysctl -qw net.ipv4.ip_forward=0
nsenter --net=/run/netns/router sysctl -qw net.ipv6.conf.all.forwarding=0

ip route add default via 192.0.2.1 dev c0
ip -6 route add default via 2001:db8:1::1 dev c0

# IVPN splittun.sh start: table row, fwmark rules, updateRoutes, WireGuard compatibility block.
splittun_start() {
  if ! grep -Eq '^[0-9]+[[:space:]]+ivpn-exclude-tbl[[:space:]]*$' /etc/iproute2/rt_tables; then
    echo "17      ivpn-exclude-tbl" >> /etc/iproute2/rt_tables
    ip rule add fwmark 0xca6c table ivpn-exclude-tbl
    if [ -f /proc/net/if_inet6 ] && [ -n "${ipv6_gateway:-}" ]; then
      ip -6 rule add fwmark 0xca6c table ivpn-exclude-tbl
    fi
    ip route replace default via 192.0.2.1 dev c0 table ivpn-exclude-tbl
    ip -6 route replace default via 2001:db8:1::1 dev c0 table ivpn-exclude-tbl
  fi
  local ret
  ret=$(ip rule list not from all fwmark 0xca6c)
  if [ -n "$ret" ]; then
    ip rule del from all lookup main suppress_prefixlength 0 >/dev/null 2>&1 || true
    ip rule add from all lookup main suppress_prefixlength 0
    if [ -f /proc/net/if_inet6 ]; then
      ret=$(ip -6 rule list not from all fwmark 0xca6c)
      if [ -n "$ret" ]; then
        ip -6 rule del from all lookup main suppress_prefixlength 0 >/dev/null 2>&1 || true
        ip -6 rule add from all lookup main suppress_prefixlength 0
      fi
    fi
  fi
}

splittun_clean() {
  ip rule del fwmark 0xca6c table ivpn-exclude-tbl >/dev/null 2>&1 || true
  ip route flush table ivpn-exclude-tbl
  if [ -f /proc/net/if_inet6 ]; then
    ip -6 rule del fwmark 0xca6c table ivpn-exclude-tbl >/dev/null 2>&1 || true
    ip -6 route flush table ivpn-exclude-tbl >/dev/null 2>&1 || true
  fi
  sed '/ivpn-exclude-tbl[[:space:]]*$/d' /etc/iproute2/rt_tables > rt_tables.keep
  cat rt_tables.keep > /etc/iproute2/rt_tables
}

ipv6_gateway=fe80::1
ip link add wg0 type dummy
ip link set wg0 up
# 1. splittun start before the tunnel exists, 2. wg-quick up with AllowedIPs = 0.0.0.0/0,
# 3. three reconnects.
splittun_start
ip -4 rule add not fwmark 51820 table 51820
ip -4 rule add table main suppress_prefixlength 0
ip -4 route add default dev wg0 table 51820
for _ in 1 2 3; do splittun_clean; splittun_start; done

echo "=== ip -4 rule show"
ip -4 rule show
echo "=== ip -6 rule show"
ip -6 rule show
echo "=== ip -6 route get 2001:db8:1::3 mark 0xca6c (before)"
ip -6 route get 2001:db8:1::3 mark 0xca6c
echo "=== ip -6 route get 2001:db8:1::3 (unmarked)"
ip -6 route get 2001:db8:1::3

# Target server listening on both families.
nsenter --net=/run/netns/target python3 -c '
import socket, threading
def serve(fam, addr):
    s = socket.socket(fam, socket.SOCK_STREAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    s.bind((addr, 8080))
    s.listen()
    while True:
        c, _ = s.accept()
        c.sendall(b"ok\n")
        c.close()
threading.Thread(target=serve, args=(socket.AF_INET6, "2001:db8:1::3"), daemon=True).start()
serve(socket.AF_INET, "192.0.2.3")
' &
server=$!
trap 'kill "$server" 2>/dev/null || true; cleanup' EXIT
sleep 0.5

try() {
  echo "--- connect $1 $2"
  python3 -c '
import socket, sys
fam = socket.AF_INET6 if ":" in sys.argv[1] else socket.AF_INET
s = socket.socket(fam, socket.SOCK_STREAM)
s.settimeout(2)
if sys.argv[2] == "marked":
    s.setsockopt(socket.SOL_SOCKET, 36, 0xca6c)
try:
    s.connect((sys.argv[1], 8080))
    print("connected:", s.recv(8).decode().strip())
except OSError as e:
    print("failed:", type(e).__name__, e)
' "$1" "$2"
}
try 192.0.2.3 marked
try 2001:db8:1::3 marked
try 2001:db8:1::3 unmarked

echo "=== add ip -6 rule add from all lookup main suppress_prefixlength 0"
ip -6 rule add from all lookup main suppress_prefixlength 0
ip -6 rule show
echo "=== ip -6 route get 2001:db8:1::3 mark 0xca6c (after)"
ip -6 route get 2001:db8:1::3 mark 0xca6c
try 2001:db8:1::3 marked

echo "=== reconnect: splittun.sh clean and start rebuilds its fwmark rule above the hand rule"
splittun_clean
splittun_start
ip -6 rule show
ip -6 route get 2001:db8:1::3 mark 0xca6c
try 2001:db8:1::3 marked
ip -6 rule add from all lookup main suppress_prefixlength 0
echo "=== re-add the hand rule"
ip -6 rule show
try 2001:db8:1::3 marked

# Control for the script's IPv6 guard: put the IPv6 WireGuard rule in place and run
# splittun.sh's compatibility block again; it writes the IPv6 suppression rule itself.
echo "=== control: with WireGuard's IPv6 rule present, splittun.sh writes the IPv6 rule"
ip -6 rule del from all lookup main suppress_prefixlength 0
ip -6 rule add not fwmark 51820 table 51820
splittun_start
ip -6 rule show
try 2001:db8:1::3 marked
```

Observed output,
from the harness run on 2026-12-31:

<!-- quote: netns run -->
```text
=== ip -4 rule show
0:	from all lookup local
32757:	from all lookup main suppress_prefixlength 0
32758:	from all fwmark 0xca6c lookup ivpn-exclude-tbl
32764:	not from all fwmark 0xca6c lookup 51820
32766:	from all lookup main
32767:	from all lookup default
=== ip -6 rule show
0:	from all lookup local
32765:	from all fwmark 0xca6c lookup ivpn-exclude-tbl
32766:	from all lookup main
=== ip -6 route get 2001:db8:1::3 mark 0xca6c (before)
2001:db8:1::3 from :: via 2001:db8:1::1 dev c0 table ivpn-exclude-tbl src 2001:db8:1::2 metric 1024 pref medium
=== ip -6 route get 2001:db8:1::3 (unmarked)
2001:db8:1::3 from :: dev c0 proto kernel src 2001:db8:1::2 metric 256 pref medium
--- connect 192.0.2.3 marked
connected: ok
--- connect 2001:db8:1::3 marked
failed: TimeoutError timed out
--- connect 2001:db8:1::3 unmarked
connected: ok
=== add ip -6 rule add from all lookup main suppress_prefixlength 0
0:	from all lookup local
32764:	from all lookup main suppress_prefixlength 0
32765:	from all fwmark 0xca6c lookup ivpn-exclude-tbl
32766:	from all lookup main
=== ip -6 route get 2001:db8:1::3 mark 0xca6c (after)
2001:db8:1::3 from :: dev c0 proto kernel src 2001:db8:1::2 metric 256 pref medium
--- connect 2001:db8:1::3 marked
connected: ok
=== reconnect: splittun.sh clean and start rebuilds its fwmark rule above the hand rule
0:	from all lookup local
32763:	from all fwmark 0xca6c lookup ivpn-exclude-tbl
32764:	from all lookup main suppress_prefixlength 0
32766:	from all lookup main
2001:db8:1::3 from :: via 2001:db8:1::1 dev c0 table ivpn-exclude-tbl src 2001:db8:1::2 metric 1024 pref medium
--- connect 2001:db8:1::3 marked
failed: TimeoutError timed out
=== re-add the hand rule
0:	from all lookup local
32762:	from all lookup main suppress_prefixlength 0
32763:	from all fwmark 0xca6c lookup ivpn-exclude-tbl
32764:	from all lookup main suppress_prefixlength 0
32766:	from all lookup main
--- connect 2001:db8:1::3 marked
connected: ok
=== control: with WireGuard's IPv6 rule present, splittun.sh writes the IPv6 rule
0:	from all lookup local
32761:	from all lookup main suppress_prefixlength 0
32762:	not from all fwmark 0xca6c lookup 51820
32763:	from all fwmark 0xca6c lookup ivpn-exclude-tbl
32766:	from all lookup main
--- connect 2001:db8:1::3 marked
connected: ok
```

### Patterns that work cleanly

- A marked IPv4 TCP connection to `192.0.2.3` answered `connected: ok` with the rule lists as IVPN writes them.
- An unmarked IPv6 connection to `2001:db8:1::3` answered `connected: ok`,
  and its lookup was direct.
- A marked IPv6 connection answered `connected: ok` when `ip -6 rule add from all lookup main suppress_prefixlength 0`
  sat at 32764 above the mark rule at 32765.
- With WireGuard's IPv6 rule present,
  the script's own compatibility block added the IPv6 suppression rule at 32761 above it,
  and a marked IPv6 connection answered `connected: ok`.

### Patterns that fail

- A marked IPv6 connection to `2001:db8:1::3` timed out while the IPv6 list had only
  the `0xca6c` mark rule at 32765 and no suppression rule;
  its lookup was `via 2001:db8:1::1 dev c0 table ivpn-exclude-tbl`.
- After `splittun.sh`'s clean and start ran with the hand rule still at 32764,
  the re-created mark rule took 32763 above it,
  the lookup went back to the table's default route,
  and the marked IPv6 connection timed out again.

What this reproduction models and what it does not:
the router namespace drops packets it would have to forward back onto the same link.
That stands for a router that does not hairpin a packet back to its own link;
the real house symptom in [issue 7379][issue-7379] is the same timeout.
No host route,
rule,
firewall chain,
IVPN setting or real address was changed.

### The prototype patch and its run

The minimal change is in the same file at tag `v3.17.1`,
tested in a fresh disposable clone in private scratch.
The harness (`harness-ipv6-suppress.py`) runs `splittun.sh start -inverse` under a private mount namespace
with stand-ins for `ip`,
`iptables` and `ip6tables`;
the stand-in `ip` reports an IPv6 default route and WireGuard's IPv4 rule,
and a second case also reports WireGuard's IPv6 rule.
It checks that the IPv4 suppression rule and the IPv6 mark rule are both added in both cases,
and that the IPv6 suppression rule is added in both cases.
Against the unchanged script it ended:

<!-- quote: prototype harness before -->
```text
FAIL ipv4-only-wg: splittun.sh adds the IPv6 main-table suppression rule
failures: 1
```

With the patch applied,
`bash -n` printed nothing and the same harness ended:

<!-- quote: prototype harness after -->
```text
PASS both-wg-families: splittun.sh adds the IPv6 main-table suppression rule
PASS ipv4-only-wg: splittun.sh adds the IPv6 main-table suppression rule
failures: 0
```

Patch:

<!-- quote: prototype diff -->
```diff
--- a/daemon/References/Linux/etc/splittun.sh
+++ b/daemon/References/Linux/etc/splittun.sh
@@ -432,11 +432,8 @@ function init()
         ${_bin_ip} rule add from all lookup main suppress_prefixlength 0
 
         if [ -f /proc/net/if_inet6 ]; then
-            _ret=$(${_bin_ip} -6 rule list not from all fwmark 0xca6c) # WG rule
-            if [ ! -z "${_ret}" ]; then
-                ${_bin_ip} -6 rule del from all lookup main suppress_prefixlength 0 > /dev/null 2>&1
-                ${_bin_ip} -6 rule add from all lookup main suppress_prefixlength 0
-            fi
+            ${_bin_ip} -6 rule del from all lookup main suppress_prefixlength 0 > /dev/null 2>&1
+            ${_bin_ip} -6 rule add from all lookup main suppress_prefixlength 0
         fi
     fi
 
```

## Verified workarounds

### Let a timer keep the missing rule in place

`package/firewall/ivpn-ipv6-rule-repair` runs once a minute as root
and keeps the suppression rule in front of IVPN's IPv6 mark rule while the split tunnel is on.
Installed on this workstation on 2026-12-31 at 05:13:
`ssh -6` reached each of the two computers in 0 of 6 calls before the installation
and in 6 of 6 calls after it,
most of them in 0.2 to 0.3 s.
Tradeoff:
after IVPN writes its rules anew,
up to a minute passes until the next pass puts the rule in front again.
[What the package writes and removes](../../package/firewall/ivpn-ipv6-rule-repair/doc/what-ivpn-writes-and-what-this-repairs.md#the-ipv6-policy-rule-this-package-keeps).

### Use IPv4 with `ssh -4`

`ssh -4 <host>` reached both computers over IPv4 on 2026-12-30 and 2026-12-31
([issue 7378][issue-7378],
[issue 7379][issue-7379]).
Tradeoff:
it works only for a program that can choose IPv4 for its connection,
and a name whose IPv6 addresses are tried first still costs the per-address timeouts in a sequential client.

### Add the IPv6 suppression rule by hand after connecting

```sh
sudo ip -6 rule add from all lookup main suppress_prefixlength 0
```

This is the rule whose absence the netns run showed;
with it at 32764 above the mark rule at 32765,
the marked IPv6 connection answered `connected: ok`.
The timer's rule on the workstation is the same rule with a tag of its own,
and programs outside the VPN reached the house over IPv6 with it.

Tradeoffs:

- A later `splittun.sh` `start` removes and re-creates its mark rule ahead of a hand rule,
  so the hand rule must be added again after a reconnect or `start`;
  the netns run showed the marked IPv6 connection failing again when that happened.
- It is lost on reboot and needs root.
- It changes the lookup for every marked IPv6 packet;
  only routes of prefix length 0 are suppressed,
  so specific routes in the main table still win,
  as they do for IVPN's IPv4 rule.

### Use a program that tries all addresses of a name at once

`mvm` asks all addresses of a name at once since 2026-12-31
and reached both computers in 12 of 12 calls in 0.7 to 1.6 s that day,
while the program before it reached them in 3 of 12 and spent its bound on dead IPv6 addresses
([issue 7378][issue-7378]).
Tradeoff:
it sends each connection to an address that answers instead of waiting on dead IPv6 addresses,
and it does not restore IPv6 connectivity itself;
it only avoids the dead addresses.

## What does not work

- Expecting `wg-quick` to add the IPv6 rule with this tunnel's configuration.
  It adds a family's pair only for an `AllowedIPs` prefix of that family ending in `/0`,
  and this tunnel has only `0.0.0.0/0`
  ([`linux.bash:213-226`][src-wgquick-default]).
  The IPv6 list's missing `not from all fwmark 0xca6c lookup 51820` rule and the empty IPv6 table 51820
  show it did not run for IPv6.
- Adding the hand rule once and expecting it to survive IVPN's next start.
  Measured in the netns run:
  the new mark rule took 32763 above the hand rule at 32764,
  and marked IPv6 timed out again.
- Blaming the WireGuard interface or the LAN computers.
  IPv4 worked,
  unmarked IPv6 worked,
  and the marked IPv6 lookup alone changed to `via <router> table ivpn-exclude-tbl`.

## Upstream filing decision

No `.out-of-scope/` file names IVPN or split tunnel.
The duplicate search on 2026-12-31 ran these queries with
`gh search issues --repo ivpn/desktop-app <query> --state open` and `--state closed`,
and `gh search prs --repo ivpn/desktop-app <query>`:

- `fwmark 0xca6c` found open issues #718 and #719 and no closed issue.
- `suppress_prefixlength` found nothing open or closed.
- `inverse split tunnel ipv6` found nothing open or closed.
- `split tunnel lan` found nothing open or closed.
- `exclude tbl` found open issues #718 and #719.
- `splittun` among pull requests found open PR #720,
  which is about the late IPv6 default route from [issue 719][issue-719] and does not edit this block.
- `gh api repos/ivpn/desktop-app/contents/daemon/References/Linux/etc/splittun.sh?ref=development`
  returned the same blob as tag `v3.17.1`,
  and commits touching the file since 2026-12-14 returned none.
- Branch names matching `splittun`,
  `inverse` or `ipv6` were `feature/macos_splittunnel`,
  `fix/s178-Windows-SplitTunnel-initialisation-fix`,
  `fix/s179-OpenVPN-resume-isssue-with-InverseST`,
  and `fix/wip/437-Linux-splittun-cgroup-v2-support`;
  none names this fix.

[Issue 718][ivpn-718] is the matching open issue:
"Linux:
inverse split tunnel routes LAN replies via the gateway (ivpn-exclude-tbl has no LAN route),
breaking inbound LAN connections",
opened 2026-12-19 by Ansimorph,
with no comments on 2026-12-31.
It reports the IPv4 inbound case where the table has no LAN route.
Our IPv6 outbound case,
its cause in the extra IPv6 guard,
the netns reproduction and the one-hunk patch are additive to that thread,
so the draft is a comment on [issue 718][ivpn-718],
not a new issue.

Trust and blocklist check on 2026-12-31:
`.github/` and the repository root were searched for `vouch`,
`blocklist` and `trust`.
IVPN's stale workflow ([`.github/workflows/stale.yml`][ivpn-stale]) matched `stale`;
it marks issues stale after 365 days without activity and closes them 6 days later,
and disables pull request staleness with 36500 days.
No trust or blocklist system was found;
check the live repository again on the day of posting.

The six-constraint check:

1.  Is it really upstream's fault?
    Yes.
    `splittun.sh` writes its own IPv6 mark rule into `ivpn-exclude-tbl`
    when an IPv6 gateway exists (lines 393-406),
    puts only a default route in that table (lines 448-462),
    and gates the IPv6 alternative to the main table on a WireGuard IPv6 rule (lines 434-439)
    that an IPv4-only `AllowedIPs` configuration never creates.
    Its IPv4 twin gets the suppression rule,
    so LAN IPv4 works.
2.  Can upstream fix it?
    Yes,
    with the one-hunk patch in section "The prototype patch and its run".
3.  Are they supporting this use case?
    Yes.
    The CLI help says inverse mode sends "all other traffic ... using the default connection"
    ([`cli/commands/splittun.go:230-236`][src-inverse-help]),
    and the client has a LAN permission setting ([`cli/commands/firewall.go:54`][ivpn-firewall]).
4.  Would the repo welcome our contribution?
    IVPN's [`.github/CONTRIBUTING.md`][ivpn-contributing] asks for a bug report with the template and says to ask first before a significant pull request;
    it holds no AI-assistance ban.
    The bug template asks for environment,
    OS and version,
    steps,
    observed and expected results and code.
    The pull request template asks for the type,
    the checklist,
    current and new behavior,
    breaking change and other information.
    PR #720 from the same account is open with an AI-assistance disclosure,
    and no maintainer rejection was found.
5.  Will they likely fix it?
    No signal either way:
    [issue 718][ivpn-718] has no comments and no linked fix on 2026-12-31.
    Absence of signal is not a fail.
6.  Have we prototyped a minimal fix compatible with their architecture?
    Yes,
    the one-hunk patch in section "The prototype patch and its run",
    which removes only the inner IPv6 WireGuard test,
    verified red before and green after in the stand-in harness.
    It was not run against real `ip6tables` or a real IVPN installation here.

Risk to the poster:
posting exposes the poster's GitHub account to strangers,
and this report was prepared with AI assistance,
which the draft discloses.
No trust or blocklist system was found in the repository on 2026-12-31,
but the poster should check the live repository before posting.
Filing is the poster's decision.

The readiness check on 2026-12-31:
the affected line was tested on tag `v3.17.1`,
its `splittun.sh` file is the same blob as tag `v3.15.15`,
and no other release line was tested.
The netns harness ran as written in this page.
The duplicate,
work-in-progress and trust searches were run on 2026-12-31,
and the default branch was checked to still hold the block.
Not run:
a clean-runner reproduction repository with two failing CI runs;
none was created,
so this draft is kept as a draft and not marked fileable as-is.

### Draft comment for issue 718, not sent

~~~markdown
Related IPv6 case: with inverse split tunnel on and a WireGuard configuration whose
`AllowedIPs` is `0.0.0.0/0` only, `ip -6 rule show` has
`from all fwmark 0xca6c lookup ivpn-exclude-tbl` but no `from all lookup main suppress_prefixlength 0`.
`ip -6 route get <LAN IPv6> mark 0xca6c` answers via the router,
and IPv6 connections to the LAN time out while IPv4 works.

Why: in `daemon/References/Linux/etc/splittun.sh` at tag `v3.17.1`
([`splittun.sh:414-441`](https://github.com/ivpn/desktop-app/blob/6805e943bc335d7fbd99cffd633d96747d9cbeae/daemon/References/Linux/etc/splittun.sh#L414-L441)),
the "Compatibility with WireGuard rules" block deletes and re-adds the IPv4 suppression rule
when WireGuard's IPv4 rule `not from all fwmark 0xca6c` is present,
but wraps the IPv6 twin in another check for WireGuard's IPv6 rule `not from all fwmark 0xca6c`.
`wg-quick` writes that IPv6 pair only when `AllowedIPs` has a `::/0` prefix
([`linux.bash:213-226`](https://github.com/WireGuard/wireguard-tools/blob/49ce333da02056ae7b22ee2aeb6afe8aaed79b19/src/wg-quick/linux.bash#L213-L226)).
For an IPv4-only `AllowedIPs`, `splittun.sh` still adds its own IPv6 mark rule into `ivpn-exclude-tbl`
([`splittun.sh:393-406`](https://github.com/ivpn/desktop-app/blob/6805e943bc335d7fbd99cffd633d96747d9cbeae/daemon/References/Linux/etc/splittun.sh#L393-L406))
and a default route in that table (only the default, no LAN route)
([`splittun.sh:448-462`](https://github.com/ivpn/desktop-app/blob/6805e943bc335d7fbd99cffd633d96747d9cbeae/daemon/References/Linux/etc/splittun.sh#L448-L462)),
so all marked IPv6 packets go to the router.

Reproduced in a throwaway network namespace:
three namespaces on one link with invented addresses,
the rule lists identical to the workstation's
(`32757: from all lookup main suppress_prefixlength 0` in IPv4, none in IPv6),
a marked IPv6 TCP connection timed out,
and adding `ip -6 rule add from all lookup main suppress_prefixlength 0` made it connect.
A later `splittun.sh` start re-created its mark rule above the hand rule,
so the fix belongs in the script.

Minimal patch on tag `v3.17.1`:

```diff
--- a/daemon/References/Linux/etc/splittun.sh
+++ b/daemon/References/Linux/etc/splittun.sh
@@ -432,11 +432,8 @@ function init()
         ${_bin_ip} rule add from all lookup main suppress_prefixlength 0
 
         if [ -f /proc/net/if_inet6 ]; then
-            _ret=$(${_bin_ip} -6 rule list not from all fwmark 0xca6c) # WG rule
-            if [ ! -z "${_ret}" ]; then
-                ${_bin_ip} -6 rule del from all lookup main suppress_prefixlength 0 > /dev/null 2>&1
-                ${_bin_ip} -6 rule add from all lookup main suppress_prefixlength 0
-            fi
+            ${_bin_ip} -6 rule del from all lookup main suppress_prefixlength 0 > /dev/null 2>&1
+            ${_bin_ip} -6 rule add from all lookup main suppress_prefixlength 0
         fi
     fi
 
```

Verified with a stand-in harness:
before the patch the IPv4-only case fails
"ipv4-only-wg: splittun.sh adds the IPv6 main-table suppression rule",
after it both cases pass and `bash -n` is quiet.
Not verified against real `ip6tables` or a real IVPN installation.
~~~

[src-splittun-compat]: https://github.com/ivpn/desktop-app/blob/6805e943bc335d7fbd99cffd633d96747d9cbeae/daemon/References/Linux/etc/splittun.sh#L414-L441
[src-splittun-table]: https://github.com/ivpn/desktop-app/blob/6805e943bc335d7fbd99cffd633d96747d9cbeae/daemon/References/Linux/etc/splittun.sh#L393-L406
[src-splittun-routes]: https://github.com/ivpn/desktop-app/blob/6805e943bc335d7fbd99cffd633d96747d9cbeae/daemon/References/Linux/etc/splittun.sh#L448-L462
[src-linux-enable]: https://github.com/ivpn/desktop-app/blob/6805e943bc335d7fbd99cffd633d96747d9cbeae/daemon/splittun/splittun_linux.go#L383-L423
[src-wgquick-route]: https://github.com/WireGuard/wireguard-tools/blob/49ce333da02056ae7b22ee2aeb6afe8aaed79b19/src/wg-quick/linux.bash#L168-L180
[src-wgquick-default]: https://github.com/WireGuard/wireguard-tools/blob/49ce333da02056ae7b22ee2aeb6afe8aaed79b19/src/wg-quick/linux.bash#L213-L226
[src-build-wg]: https://github.com/ivpn/desktop-app/blob/6805e943bc335d7fbd99cffd633d96747d9cbeae/daemon/References/Linux/scripts/build-wireguard-tools.sh#L13
[src-inverse-help]: https://github.com/ivpn/desktop-app/blob/6805e943bc335d7fbd99cffd633d96747d9cbeae/cli/commands/splittun.go#L230-L236
[ivpn-stale]: https://github.com/ivpn/desktop-app/blob/6805e943bc335d7fbd99cffd633d96747d9cbeae/.github/workflows/stale.yml#L1-L45
[ivpn-firewall]: https://github.com/ivpn/desktop-app/blob/6805e943bc335d7fbd99cffd633d96747d9cbeae/cli/commands/firewall.go#L54-L54
[ivpn-contributing]: https://github.com/ivpn/desktop-app/blob/6805e943bc335d7fbd99cffd633d96747d9cbeae/.github/CONTRIBUTING.md#L1-L45
[issue-7379]: https://github.com/Aquaticats/Monochromatic/issues/7379
[issue-7378]: https://github.com/Aquaticats/Monochromatic/issues/7378
[issue-719]: https://github.com/ivpn/desktop-app/issues/719
[ivpn-718]: https://github.com/ivpn/desktop-app/issues/718
