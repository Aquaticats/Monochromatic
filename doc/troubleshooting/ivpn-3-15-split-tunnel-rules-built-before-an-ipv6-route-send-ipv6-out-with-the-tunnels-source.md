# IVPN Desktop 3.15.15's inverse split tunnel builds its IPv6 rules without an interface when the IPv6 default route is late

On 2026-11-29 every IPv6 connection from one machine went nowhere for twelve hours,
one minute and forty seconds.
The client had built its IPv6 firewall rules at 05:19:38 (-05:00),
nine minutes and twenty-three seconds before NetworkManager added the IPv6 default route at 05:29:01.
With no interface to name,
the script wrote a masquerade rule against the interface `1`
and never wrote the two rules that block the split tunnel group.
Programs outside the group left with the tunnel's private IPv6 source address and nothing answered them.

The failure is one unquoted shell expansion in `daemon/References/Linux/etc/splittun.sh`,
plus the fact that nothing repairs the IPv6 rules once the route appears.

## Symptom

`ivpn status` reported the owner's chosen state:

<!-- quote: host-evidence -->
```text
VPN                     : INITIALISED
Split Tunnel            : Enabled (INVERSE MODE)
    Non-IVPN DNS        : Blocked
    No-VPN connectivity : Not allowed
Firewall                : Disabled
```

While that was the state,
and with the provider's IPv6 working,
every IPv6 connection out of the machine failed:

- `curl --ipv6 --max-time 8` printed status `000` at the bound,
  to three different hosts.
- `ping -6` to a public address saw 3 sent,
  0 received.
- The same failures happened inside a rootless podman container,
  so no application was at fault.
- `curl --ipv4` to the same host answered `200` in 0.10 s.

The decisive reading is the IPv6 masquerade rule,
printed by `ip6tables -t nat -S IVPN_ST_POSTROUTING` on the host before the session's repair:

<!-- quote: host-rule -->
```text
-N IVPN_ST_POSTROUTING
-A IVPN_ST_POSTROUTING -o 1 -m cgroup ! --cgroup 1230393422 -j MASQUERADE
```

`-o 1` names an interface that does not exist.
The word is not a constant of the script:
it is the value its `block` variable held at that moment,
which is why the same defect writes `-o 0` on a client the daemon considers connected.
So the test for this state is "the rule names an interface that does not exist",
never "the rule names `1`".
An output interface match that never matches means the rule never rewrites a source address,
so the second half of the symptom follows:
IPv6 packets left the wireless link carrying the tunnel's private IPv6 source address,
which no router on that link will route back.

The IPv6 filter chains showed the other half.
They held no `-m cgroup --cgroup 1230393422 -j DROP` rule,
while the IPv4 chains held two of them:

<!-- quote: host-evidence -->
```text
-A IVPN_ST_OUTPUT -o lo -j ACCEPT
-A IVPN_ST_OUTPUT -p udp -m udp --dport 53 -j RETURN
-A IVPN_ST_OUTPUT -p tcp -m tcp --dport 53 -j RETURN
-A IVPN_ST_OUTPUT -m cgroup ! --cgroup 1230393422 -j ACCEPT
-A IVPN_ST_INPUT -i lo -j ACCEPT
-A IVPN_ST_INPUT -m mark --mark 0xca6c -j ACCEPT
-A IVPN_ST_INPUT -m cgroup ! --cgroup 1230393422 -j ACCEPT
```

So the two things the owner had asked for,
"block the selected applications when the VPN is not connected",
held for IPv4 and did not hold for IPv6.

## Root cause

### The daemon starts the script without an interface

[`daemon/splittun/splittun_linux.go:394-408`][src-splittun-linux-enable] builds the argument list for the script's `start` command
and passes two words that may both be empty:

<!-- quote: splittun_linux.go L394-L408 -->
```go
	} else {
		inversedArg := ""
		inverseBlockArg := ""
		if isStInversed {
			inversedArg = "-inverse"
			// Block 'inversed' apps when VPN is not connected
			if !isVpnConnected && !isStInverseAllowWhenNoVpn {
				inverseBlockArg = "-inverse_block"
			} else if isVpnConnected && vpnNoIPv6 {
				// If VPN does not support IPv6 - block IPv6 connectivity for 'splitted' apps in inverse mode
				inverseBlockArg = "-inverse_block_ipv6"
			}

		}
		_, outErrText, _, _, err := shell.ExecAndGetOutput(log, 1024, "", stScriptPath, "start", inversedArg, inverseBlockArg)
```

`shell.ExecAndGetOutput` reaches `exec.Command(name, args...)` ([`daemon/shell/exec.go:218`][src-shell-exec]),
which keeps every string as one argument,
empty ones included,
so the script receives `start`,
an empty word,
and `-inverse`,
or `start`,
`-inverse`,
`-inverse_block`.

No interface is passed,
although the script accepts one:
`parseInputArgs` knows `-interface`,
`-gateway`,
`-interface6` and `-gateway6`
([`daemon/References/Linux/etc/splittun.sh:750-753`][src-splittun-parseargs]),
and skips empty words (`:743-747`):

<!-- quote: splittun.sh L740-L760 -->
```sh
function parseInputArgs()
{
    while [ $# -gt 0 ]; do
        # Check for empty parameter and shift if found
        if [ -z "$1" ]; then
            shift
            continue
        fi

        case "$1" in
            -interface) _def_interface_name="$2"; shift;;
            -gateway) _def_gateway="$2"; shift;;
            -interface6) _def_interface_nameIPv6="$2"; shift;;
            -gateway6) _def_gatewayIPv6="$2"; shift;;
            -inverse) _is_inversed=1; echo "'-inverse' flag defined!";;
            -inverse_block) _is_inversed_blocked=1; echo "'-inverse_block' flag defined!";;
            -inverse_block_ipv6) _is_inversed_blocked_ipv6=1; echo "'-inverse_block_ipv6' flag defined!";;
            *) echo "Unknown parameter: '$1'" 1>&2; exit 1;;
        esac
        shift
    done
```

### The script finds the default interface itself

So the script asks the routing table ([`daemon/References/Linux/etc/splittun.sh:152-166`][src-splittun-detect]):

<!-- quote: splittun.sh L152-L166 -->
```sh
function detectDefRouteVars() 
{
    if [ -z ${_def_gateway} ] || [ -z ${_def_interface_name} ]; then
        # Get both default gateway IP and interface name in one command
        read -r _def_gateway _def_interface_name <<< $(${_bin_ip} route | awk '/default/  {print $3, $5}')
        echo "[+] Detected default route     : gateway='${_def_gateway}' interface='${_def_interface_name}'"
    fi

    if [ -z ${_def_gatewayIPv6} ] || [ -z ${_def_interface_nameIPv6} ]; then
        if [ -f /proc/net/if_inet6 ]; then
            read -r _def_gatewayIPv6 _def_interface_nameIPv6 <<< $(${_bin_ip} -6 route | awk '/default/  {print $3, $5}')
            echo "[+] Detected default IPv6 route: gateway='${_def_gatewayIPv6}' interface='${_def_interface_nameIPv6}'"
        fi
    fi
}
```

At 05:19:38 there was no `default` line in `ip -6 route`,
so both words stay empty.
`init` notices and only warns ([`:318-327`][src-splittun-warn]):

<!-- quote: splittun.sh L318-L327 -->
```sh
    if [ -f /proc/net/if_inet6 ]; then 
        if [ -z ${_def_gatewayIPv6} ]; then
            echo "Warning: Default IPv6 gateway is not defined." 1>&2
        fi
        if [ -z ${_def_interface_nameIPv6} ]; then
            echo "Warning: Default IPv6 interface is not defined." 1>&2
        fi
    fi
```

### The empty word disappears, and the next parameter takes its place

`init` then calls the firewall builder once per family [`:379-388`][src-splittun-calls],
with no quoting:

<!-- quote: splittun.sh L379-L389 -->
```sh
    init_iptables  ${_bin_iptables} ${_def_interface_name} ${_is_inversed_blocked}
    if [ -f /proc/net/if_inet6 ]; then
        block=0
        if [ ! ${_is_inversed_blocked} -eq 0 ] || [ ! ${_is_inversed_blocked_ipv6} -eq 0 ]; then 
            block=1
        fi
        init_iptables  ${_bin_ip6tables} ${_def_interface_nameIPv6} ${block}
    fi
```

`${_def_interface_nameIPv6}` is empty,
and an unquoted empty expansion produces no word at all.
`init_iptables` [`:182-186`][src-splittun-init-iptables] therefore takes three arguments from two and three quarters:

<!-- quote: splittun.sh L182-L193 -->
```sh
function init_iptables() 
{    
    local bin_iptables=$1
    local def_inf_name=$2
    local inverse_block=$3

    # in Inverse mode - we are inversing firewall rules:
    # 'splitted' apps use only VPN connection, all the rest apps use default connection settings (bypassing VPN)
    local inverseOption=""
    if [ ${_is_inversed} -eq 1 ]; then
        inverseOption=" ! "
    fi
```

So `def_inf_name` is whatever `block` held,
and `inverse_block` is the empty string.
In the run that built these rules `block` was `1`,
because the daemon passed `-inverse_block`;
on a client the daemon considers connected it holds `0`,
and the coordinating session's read of the daemon's log at 2026-11-29T17:55:07 and 18:00:03
shows exactly that command line,
`start -inverse` with no block argument.
Both branches below then take the wrong side.
The masquerade rule is written only when an interface is known [`:211-213`][src-splittun-rules],
and with `def_inf_name` holding a number that test passes:

<!-- quote: splittun.sh L208-L232 -->
```sh
    if [ ! -z ${def_inf_name} ]; then
        ${bin_iptables} -w ${_iptables_locktime} -I ${POSTROUTING_nat} -m cgroup ${inverseOption} --cgroup ${_cgroup_classid} -o ${def_inf_name} -j MASQUERADE
    fi
    # Add mark on packets of classid ${_cgroup_classid}
    ${bin_iptables} -w ${_iptables_locktime} -I ${OUTPUT_mangle} -m cgroup ${inverseOption} --cgroup ${_cgroup_classid} -j MARK --set-mark ${_packets_fwmark_value}
    # Important! Process DNS request before setting mark rule (DNS request should not be marked)
    ${bin_iptables} -w ${_iptables_locktime} -I ${OUTPUT_mangle} -m cgroup ${inverseOption} --cgroup ${_cgroup_classid} -p tcp --dport 53 -j RETURN
    ${bin_iptables} -w ${_iptables_locktime} -I ${OUTPUT_mangle} -m cgroup ${inverseOption} --cgroup ${_cgroup_classid} -p udp --dport 53 -j RETURN

    # Allow packets from/to cgroup (bypass IVPN firewall)
    if [ ! -z ${def_inf_name} ]; then
        ${bin_iptables} -w ${_iptables_locktime} -I ${OUTPUT} -m cgroup ${inverseOption} --cgroup ${_cgroup_classid} -j ACCEPT
        ${bin_iptables} -w ${_iptables_locktime} -I ${INPUT}  -m cgroup ${inverseOption} --cgroup ${_cgroup_classid} -j ACCEPT   # this rule is not effective, so we use 'mark' (see the next rule)
        ${bin_iptables} -w ${_iptables_locktime} -I ${INPUT}  -m mark --mark ${_packets_fwmark_value} -j ACCEPT
    else
        # If local interface not defined - block all packets from/to cgroup
        # (for example: IPv6 interface may be empty when IPv6 not configured on the system)
        ${bin_iptables} -w ${_iptables_locktime} -I ${OUTPUT} -m cgroup ${inverseOption} --cgroup ${_cgroup_classid} -j DROP
        ${bin_iptables} -w ${_iptables_locktime} -I ${INPUT}  -m cgroup ${inverseOption} --cgroup ${_cgroup_classid} -j DROP   # this rule is not effective, so we use 'mark' (see the next rule)
        ${bin_iptables} -w ${_iptables_locktime} -I ${INPUT}  -m mark --mark ${_packets_fwmark_value} -j DROP
    fi
```

The `else` branch,
written for exactly this state ("IPv6 interface may be empty when IPv6 not configured"),
is never reached,
so the three rules it would have added are absent.

The two rules that block the split tunnel group hang on a test whose left side is now empty [`:241-243`][src-splittun-block]:

<!-- quote: splittun.sh L239-L245 -->
```sh
        # Allow or block communication for 'splitted' apps in inverse mode
        # E.g.: If we want to block 'splitted' apps when VPN not connected -  'inverse_block' must be '1'
        if [ ${inverse_block} -eq 1 ]; then
            ${bin_iptables} -w ${_iptables_locktime} -I ${OUTPUT} -m cgroup --cgroup ${_cgroup_classid} -j DROP
            ${bin_iptables} -w ${_iptables_locktime} -I ${INPUT}  -m cgroup --cgroup ${_cgroup_classid} -j DROP
        fi 
    fi 
```

`[ -eq 1 ]` is a syntax error,
so bash runs neither rule and the script carries on
(the same error the harness prints below as `line 241: [: -eq: unary operator expected`).

### The IPv6 policy rule is skipped for a second, related reason

The IPv6 fwmark rule is written only while `init` creates the routing table itself [`:393-403`][src-splittun-table]:

<!-- quote: splittun.sh L393-L404 -->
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

With no gateway,
the inner test fails,
no IPv6 rule is added (which the host's `ip -6 rule show` confirmed:
only the IPv4 mark rule was there),
and the outer gate closes forever after that first run,
because the table row now exists.

### `update-routes` rewrites routes and never the rules

The daemon calls the script again on every LAN change ([`daemon/splittun/splittun_linux.go:117-128`][src-splittun-linux-netlink]):

<!-- quote: splittun_linux.go L117-L128 -->
```go
				if isActive {
					if timerDelay != nil {
						timerDelay.Stop()
					}
					// We can receive many 'lan change' events in a short period of time
					// but we update routes not more often than once per 2 seconds.
					timerDelay = time.AfterFunc(time.Second*2, func() {
						err := shell.Exec(nil, stScriptPath, "update-routes")
						if err != nil {
							log.Error("failed to update routes for SplitTunneling functionality")
						}
					})
				}
```

and `update-routes` does precisely one thing ([`daemon/References/Linux/etc/splittun.sh:798-806`][src-splittun-dispatch],
`:447-461`):

<!-- quote: splittun.sh L798-L807 -->
```sh
elif [[ $1 = "update-routes" ]] ; then
    # Linux is erasing ST routing rules when disable/enable default network interface, so we need to restore them back
    shift 
    detectDefRouteVars

    updateRoutes $@  

elif [[ $1 = "info" ]] ; then
    shift 
```

<!-- quote: splittun.sh L447-L461 -->
```sh
function updateRoutes() 
{ 
    # simple check if ST enabled
    if [ ! -d ${_cgroup_folder} ]; then
        return
    fi

    # splittun table has a default gateway to the default interface
    if [ ! -z ${_def_gateway} ] && [ ! -z ${_def_interface_name} ]; then        
        ${_bin_ip} route replace default via ${_def_gateway} dev ${_def_interface_name} table ${_routing_table_name}  
    fi
    if [ -f /proc/net/if_inet6 ] && [ ! -z ${_def_gatewayIPv6} ] && [ ! -z ${_def_interface_nameIPv6} ]; then
        ${_bin_ip} -6 route replace default via ${_def_gatewayIPv6} dev ${_def_interface_nameIPv6} table ${_routing_table_name}
    fi
}
```

So when the IPv6 default route arrived at 05:29:01,
the script put it in `ivpn-exclude-tbl`
and rewrote no firewall rule.
The broken masquerade rule,
the missing block rules and the missing IPv6 policy rule stayed as built.

### Why the IPv6 packets left with the tunnel's source

`ip -6 rule show` on the host at 17:33,
and the two route lookups beside it:

<!-- quote: host-evidence -->
```text
0:      from all lookup local
32764:  from all lookup main suppress_prefixlength 0
32765:  not from all fwmark 0xca6c lookup 51820
32766:  from all lookup main
```

<!-- quote: host-evidence -->
```text
`ip -6 route get <public address>` (unmarked): `dev <tunnel link> table 51820 src fd00:<masked>`.
`ip -6 route get <public address> mark 0xca6c`: `via fe80:<masked> dev <wireless link> proto ra src 2607:<masked>`.
```

A program outside the group sends an IPv6 packet.
Its first lookup is unmarked,
so rule `32765` sends it into table `51820`,
whose default is `dev <tunnel link>`,
and the kernel fixes the packet's source address as a tunnel address there.
`IVPN_ST_OUTPUT` in the mangle table then sets mark `0xca6c` ([`splittun.sh:215`][src-splittun-rules]),
and a changed mark makes the kernel look the route up again.
This time rule `32765` does not match,
so rule `32766` reaches `main` and its default through `<wireless link>`.
The source address was already chosen,
and the only rule that could have rewritten it is the masquerade rule whose interface word names no interface
the kernel holds.
The packet leaves the wireless link with a tunnel address,
and the router drops it.

The owner's own unmarked-then-marked route readings reproduce that pair of lookups without any traffic.

### What the earlier reading of this round got right, and where it stopped short

The reading in the report that started this record
(the daemon passes no interface,
the empty word shifts the parameters,
`-o 1` is written,
the `[ ${inverse_block} -eq 1 ]` test loses its left side,
`update-routes` rewrites no rule) is confirmed line by line in section `Root cause`.

What it stopped short of,
and what the harness in section `The harness` measured:

- **Quoting alone changes which branch runs,
  and the branch it lands in is a different one.**
  With the words kept in place,
  `def_inf_name` is empty,
  so the `else` branch runs
  and in inverse mode it drops IPv6 for every program outside the group.
  That is the script's own documented behaviour for "no IPv6 interface",
  and it is not what a reader of "just quote the call" expects to get.
- **`update-routes` is a fresh process that is told no flags at all**
  (`shell.Exec(nil, stScriptPath, "update-routes")`,
  [`splittun_linux.go:124`][src-splittun-linux-netlink]).
  A rebuild driven from there knows neither `-inverse` nor `-inverse_block`,
  so a naive rebuild writes `-m cgroup --cgroup 1230393422 -j MASQUERADE`
  where `start` writes `-m cgroup ! --cgroup 1230393422 -j MASQUERADE`,
  and drops the two block rules the owner asked for.
  The harness printed exactly that difference before the flags were carried (see the prototype section).
- **"First sees" needs a test.**
  `update-routes` runs on every LAN change,
  debounced to one call per two seconds.
  Rebuilding the chains each time deletes and recreates them,
  and between the delete and the recreate any packet that leaves is unmasqueraded,
  which is the same leak in miniature.
- **The IPv6 policy rule needs the same repair**,
  for the reason given in section `The IPv6 policy rule is skipped for a second, related reason`.

### Two neighbouring defects this record does not fix

- `init_iptables` creates its chains with `-w ${LOCKWAITTIME}` ([`splittun.sh:200-205`][src-splittun-chain-create]),
  and `LOCKWAITTIME` is never assigned anywhere in the file (`grep -c 'LOCKWAITTIME='` prints `0`).
  `-w` takes an optional value,
  so the chain-creation call reaches xtables as `-w -N <chain>`,
  which the installed `iptables(8)` describes as waiting "indefinitely or for optional seconds" (man page,
  `-w, --wait [seconds]`).
  The client's chains do exist on the host,
  so this is a loss of the lock timeout and not a failure.
- Inside `init_iptables`,
  the Portmaster probe reads the IPv4 binary even during the IPv6 pass
  (`get_first_chain_rule ${_bin_iptables} INPUT filter`,
  [`splittun.sh:261-263`][src-splittun-portmaster]),
  so the IPv6 pass decides where to splice its jumps from the IPv4 chains.
  It has no effect on this failure and the prototype leaves it alone.

## Verification

Each fenced block that quotes a file carries an HTML comment naming that source,
and before this record was committed a script compared every quoted line against the file it names.
The source keys are the script's own,
the daemon's own,
the session's host readings,
the harness's two runs,
and the harness itself.

### Version and source boundary

The installed package reports,
as the session recorded it:

<!-- quote: host-evidence -->
```text
- `ivpn -v`: `version:3.15.15 (date:2026-11-26 commit:89f05c740114410b52d9c707161dd710929d33d2`.
- `pacman --query`: `ivpn 3.15.15-1`, `ivpn-ui 3.15.15-1`.
```

The session compared the installed `/opt/ivpn/etc/splittun.sh` with `daemon/References/Linux/etc/splittun.sh` at commit
`8e8bee5287a7b1c113e58b550c35b8d7b520c627` and found it byte for byte the same (`cmp`).

This round cloned `ivpn/desktop-app` in full and checked the file at the tag the release names:

- `git rev-list --no-walk v3.15.15` prints `f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54`
  (the tag object is `019cee43c41e3831c9ec3ee1859ab391b5a69c8d`,
  commit date `2026-09-01T15:04:03+03:00`).
- The file at that commit hashes to `3992704cf9a2accd0a3bf4a9f7e5a15717863cdfa5bcec7abdefa7b0009d0c01`,
  and so does the file at `8e8bee5287a7b1c113e58b550c35b8d7b520c627`,
  at the clone's `development` head (which was that same commit on 2026-11-29),
  at `QA/v3.15.15` (whose head is `f8b82c6`) and at `QA/v3.16.1`.
- So the file the host runs is the file at the tag,
  and the file the session compared is the same file.
- The unquoted call is still there on `development`:
  line 387 of the same file,
  unchanged.
  `git log f8b82c6..development -- daemon/References/Linux/etc/splittun.sh` prints nothing:
  the newest commit touching the file is `439e1b48` of `2026-04-21T15:04:02+03:00`.
- The commit the binary reports,
  `89f05c740114410b52d9c707161dd710929d33d2`,
  is not in the public history:
  `git log --all` over a full clone found no such object,
  so this record cites the tag.

Re-checked on 2026-12-19 against `ivpn/desktop-app` at `development` head
`e9f49b8e0b3f8e77c71f06214454b5d17af52808` (2026-12-14):

- The newest published release is `v3.16.1` (2026-10-08),
  and `v3.15.15` is the previous line.
  Tag `v3.17.1` (commit `6805e943bc335d7fbd99cffd633d96747d9cbeae`,
  2026-12-14)
  has no release object the API returns (`gh api repos/ivpn/desktop-app/releases/tags/v3.17.1` returns 404).
- The same sha256 `3992704cf9a2accd0a3bf4a9f7e5a15717863cdfa5bcec7abdefa7b0009d0c01`
  and git blob `ee7b36f7b6086eb1da54baf134c94565047c1800` are at `v3.16.1`,
  `v3.15.15`,
  tag `v3.17.1`,
  `development`,
  `QA/v3.15.15`,
  `QA/v3.16.1`,
  `QA/v3.17.0`,
  `QA/v3.17.1`,
  `temp/v3.16.2` and `master`.
  The `beta` branch holds a different older blob (sha256 `88c13d23c3ccbf802bdfd9304c00075f8085c70138055ada5739eda9aaabf0bc`,
  the same as `v3.13.1`).
- The newest commit touching `daemon/References/Linux/etc/splittun.sh` is still
  `439e1b4887` of 2026-04-21,
  and line 387 is unchanged on `development`.
  The editable source is that file on `development`,
  the same blob as the tag's.
- The two-arm reproduction ran on `v3.16.1`,
  `v3.15.15` and tag `v3.17.1` with the same output;
  see section `Readiness check, 2026-12-19`.
  No release package was installed or run;
  only the script file was tested.

### The harness

It needs no root,
no firewall and no network.
It runs the script's own `start` under `unshare --user --map-root-user --mount`,
binding throwaway folders over `/etc` and `/sys/fs/cgroup/net_cls`,
and puts stand-ins for `iptables`,
`ip6tables` and `ip` first on `PATH`.
The stand-ins record every call and change nothing.
Three cases:
`start` with no IPv6 default route,
`start` with one,
and `start` without one followed by two `update-routes` calls.

Save it as `harness.py` beside `splittun.sh` and run `python3 harness.py splittun.sh`.

<!-- quote: harness-source -->
```python
#!/usr/bin/env python3
"""Print the IPv6 firewall rules ivpn's splittun.sh writes, from a stand-in iptables.

    python3 harness.py <path to splittun.sh>

Three cases: `start` with no IPv6 default route, `start` with one, and `start` without
one followed by two `update-routes` calls. Nothing needs root, a firewall or a network:
the script's writes to /etc and /sys/fs/cgroup/net_cls land in a private mount
namespace over throwaway folders, and every question it asks about routes, rules and
firewall state is answered by a stand-in that records the call and changes nothing.

Exit status 0 means every check passed, 1 means at least one failed, 3 means this
machine has no /proc/net/if_inet6, so splittun.sh writes no IPv6 rules here at all.
"""
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile

STAND_IN = '''#!/usr/bin/env python3
# Stand-in for iptables, ip6tables and ip, written for this harness. It records every
# call and changes nothing. It is not iptables: the claim rests on the arguments the
# script passes, never on real firewall behaviour.
import json, os, sys

state_path = os.environ["STT_STATE"]
log_path = os.environ["STT_LOG"]
name = os.path.basename(sys.argv[0])
argv = sys.argv[1:]
with open(log_path, "a") as log:
    log.write(name + " " + " ".join(argv) + "\\n")
state = json.load(open(state_path)) if os.path.exists(state_path) else {}
OPS = ("-N", "-X", "-F", "-I", "-D", "-S", "-A", "-P")


def save():
    with open(state_path, "w") as handle:
        json.dump(state, handle)


if name in ("iptables", "ip6tables"):
    table = "filter"
    tokens = list(argv)
    # -w takes an optional seconds value and -t a table: options, never part of a rule.
    if "-w" in tokens:
        index = tokens.index("-w")
        del tokens[index:index + (2 if index + 1 < len(tokens) and tokens[index + 1].isdigit() else 1)]
    while "-t" in tokens:
        index = tokens.index("-t")
        table = tokens[index + 1]
        del tokens[index:index + 2]
    op = next((token for token in tokens if token in OPS), None)
    if op is None:
        sys.exit(0)
    rest = tokens[tokens.index(op) + 1:]
    chain = None
    position = None
    if rest and not rest[0].startswith("-"):
        chain = rest.pop(0)
    if op == "-I" and rest and rest[0].isdigit():
        position = int(rest.pop(0))
    spec = " ".join(rest)
    chains = state.setdefault("chains", {})
    key = name + "|" + table + "|" + str(chain)
    if op == "-N":
        chains.setdefault(key, [])
    elif op == "-X":
        chains.pop(key, None)
    elif op == "-F":
        chains[key] = []
    elif op == "-A":
        chains.setdefault(key, []).append(spec)
    elif op == "-I":
        rules = chains.setdefault(key, [])
        rules.insert(0 if position is None else position - 1, spec)
    elif op == "-D":
        rules = chains.get(key, [])
        if spec in rules:
            rules.remove(spec)
    elif op == "-S":
        rules = chains.get(key, [])
        if rules or chain is not None:
            print("-N " + str(chain))
        for rule in rules:
            print("-A " + str(chain) + " " + rule)
    save()
    sys.exit(0)

# ip: canned route listings and policy-rule listings, every other call recorded only.
query = " ".join(argv)
if query in ("route", "route show"):
    reply = os.environ.get("STT_V4_ROUTE", "")
elif query in ("-6 route", "-6 route show"):
    reply = os.environ.get("STT_V6_ROUTE", "")
elif query.startswith("-6 rule list") or query.startswith("-6 rule show"):
    reply = state.get("policy-rule", "")
else:
    reply = ""
for line in reply.splitlines():
    if line.strip():
        print(line.strip())
for word in ("add", "del"):
    if query.startswith("-6 rule " + word):
        state["policy-rule"] = ("32765:\\tfrom all fwmark 0xca6c lookup ivpn-exclude-tbl"
                                if word == "add" else "")
        save()
sys.exit(0)
'''

IPV4_ROUTE = "default via 192.0.2.1 dev example0 proto dhcp metric 600"
IPV6_ROUTE = "default via fe80::1 dev example0 proto ra metric 600 pref medium"
POLICY_RULE = "-6 rule add fwmark 0xca6c table ivpn-exclude-tbl"
CGROUP = "1230393422"
GROUP_DROP = "-m cgroup --cgroup " + CGROUP + " -j DROP"

# Each step carries the IPv6 default route the stand-in reports for that call.
# The daemon passes `-inverse_block` only while the VPN is not connected, and its log of
# 2026-11-29T17:55:07 and 18:00:03 shows `start -inverse` alone on a connected client, so the
# second case is the same failure with the block flag at its other value.
CASES = (
    ("no-ipv6-route", (("start", ("-inverse", "-inverse_block"), ""),)),
    ("no-ipv6-route-connected", (("start", ("-inverse",), ""),)),
    ("ipv6-route-present", (("start", ("-inverse", "-inverse_block"), IPV6_ROUTE),)),
    ("route-arrives-later", (("start", ("-inverse", "-inverse_block"), ""),
                             ("update-routes", (), IPV6_ROUTE),
                             ("update-routes", (), IPV6_ROUTE))),
)


def normalise(rule):
    """Print a rule the way xtables -S prints it: -o/-i first, classid in decimal."""
    tokens = rule.split()
    out = []
    device = []
    index = 0
    while index < len(tokens):
        if tokens[index] in ("-o", "-i") and index + 1 < len(tokens):
            device += tokens[index:index + 2]
            index += 2
            continue
        out.append(tokens[index])
        index += 1
    text = " ".join(device + out)
    return re.sub(r"--cgroup 0x([0-9a-fA-F]+)", lambda m: "--cgroup " + str(int(m.group(1), 16)), text)


def chains_of(state, binary, table):
    printed = {}
    for key in sorted(state.get("chains", {})):
        name, tab, chain = key.split("|", 2)
        if name != binary or tab != table:
            continue
        printed[chain] = [normalise(rule) for rule in state["chains"][key]]
    return printed


def run_case(script, root, name, steps):
    case = pathlib.Path(root) / name
    bin_dir = case / "bin"
    fake_etc = case / "etc"
    fake_net_cls = case / "sys-fs-cgroup-net_cls"
    for folder in (bin_dir, fake_etc / "iproute2", fake_etc / "opt" / "ivpn" / "mutable", fake_net_cls):
        folder.mkdir(parents=True, exist_ok=True)
    (fake_etc / "iproute2" / "rt_tables").write_text("")
    stand_in = case / "stand-in.py"
    stand_in.write_text(STAND_IN)
    stand_in.chmod(0o755)
    for binary in ("iptables", "ip6tables", "ip"):
        link = bin_dir / binary
        if link.is_symlink():
            link.unlink()
        link.symlink_to(stand_in)
    state_file = case / "state.json"
    log_file = case / "calls.log"

    print("== " + name)
    answered = []
    for step, arguments, ipv6_route in steps:
        seen = len(log_file.read_text().splitlines()) if log_file.exists() else 0
        command = (
            'mount --bind "' + str(fake_etc) + '" /etc'
            ' && mount --bind "' + str(fake_net_cls) + '" /sys/fs/cgroup/net_cls'
            ' && PATH="' + str(bin_dir) + ':$PATH"'
            ' STT_STATE="' + str(state_file) + '"'
            ' STT_LOG="' + str(log_file) + '"'
            ' STT_V4_ROUTE="' + IPV4_ROUTE + '"'
            ' STT_V6_ROUTE="' + ipv6_route + '"'
            ' bash "' + str(script) + '" ' + step + "".join(" " + a for a in arguments)
        )
        finished = subprocess.run(
            ["unshare", "--user", "--map-root-user", "--mount", "--propagation", "private",
             "--", "bash", "-c", command],
            capture_output=True, text=True, timeout=120, check=False, cwd=os.getcwd(),
        )
        calls = log_file.read_text().splitlines()[seen:] if log_file.exists() else []
        writes = [call for call in calls
                  if call.startswith(("iptables", "ip6tables")) and " -S " not in call]
        answered.append(calls)
        print("   `splittun.sh " + step + "".join(" " + a for a in arguments)
              + "` with `ip -6 route` answering " + repr(ipv6_route)
              + ": exit " + str(finished.returncode) + ", " + str(len(writes))
              + " iptables/ip6tables calls that change something")
        for call in calls:
            if call.startswith("ip ") and " rule " in call:
                print("   call: " + call)
        for line in finished.stderr.splitlines():
            if line.strip() and "Warning: Default IPv6" not in line:
                print("   stderr: " + line)

    state = json.loads(state_file.read_text()) if state_file.exists() else {}
    for family in ("iptables", "ip6tables"):
        for table in ("filter", "nat"):
            printed = chains_of(state, family, table)
            if not printed:
                continue
            print("-- " + name + ": " + family + " -t " + table)
            for chain, rules in printed.items():
                print("   -N " + chain)
                for rule in rules:
                    print("   -A " + chain + " " + rule)
    return state, answered


def main():
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    script = str(pathlib.Path(sys.argv[1]))
    if not os.path.exists("/proc/net/if_inet6"):
        print("SKIP: no /proc/net/if_inet6 here, so splittun.sh writes no IPv6 rules on this machine")
        return 3
    root = tempfile.mkdtemp(prefix="splittun-harness-")
    print("scratch: " + root)
    states = {}
    calls = {}
    for name, steps in CASES:
        states[name], calls[name] = run_case(script, root, name, steps)

    failures = 0

    def check(condition, wording):
        nonlocal failures
        if not condition:
            failures += 1
        print(("PASS " if condition else "FAIL ") + wording)

    def nat(case):
        return chains_of(states[case], "ip6tables", "nat").get("IVPN_ST_POSTROUTING", [])

    def filter_chains(case):
        return chains_of(states[case], "ip6tables", "filter")

    def policy_rule_adds(case, step):
        return [call for call in calls[case][step] if POLICY_RULE in call]

    print()
    print("== the interface word each IPv6 masquerade rule names")
    for case in ("no-ipv6-route", "no-ipv6-route-connected", "ipv6-route-present"):
        rules = [rule for rule in nat(case) if "MASQUERADE" in rule]
        print("   " + case + ": " + (", ".join('`-o ' + rule.split(" -o ")[1].split()[0] + '`' if " -o " in rule else rule
                                                 for rule in rules) or "no masquerade rule"))
    print()
    print("== checks")
    check(not any("MASQUERADE" in rule for rule in nat("no-ipv6-route")),
          "no IPv6 default route at `start`: no IPv6 masquerade rule is written")
    check(any(GROUP_DROP == rule.strip() for rule in filter_chains("no-ipv6-route").get("IVPN_ST_OUTPUT", [])),
          "no IPv6 default route at `start`: IVPN_ST_OUTPUT drops the split tunnel group")
    check(not any("MASQUERADE" in rule for rule in nat("no-ipv6-route-connected")),
          "no IPv6 default route at `start` without the block flag: no IPv6 masquerade rule is written")
    check(any("MASQUERADE" in rule and "-o example0 " in rule for rule in nat("ipv6-route-present")),
          "IPv6 default route present at `start`: the masquerade rule names example0")
    check(any(GROUP_DROP == rule.strip() for rule in filter_chains("ipv6-route-present").get("IVPN_ST_OUTPUT", [])),
          "IPv6 default route present at `start`: IVPN_ST_OUTPUT drops the split tunnel group")
    check(len(policy_rule_adds("ipv6-route-present", 0)) == 1,
          "IPv6 default route present at `start`: the IPv6 policy rule is added once")
    last_firewall_calls = [call for call in calls["route-arrives-later"][-1]
                           if call.startswith(("iptables", "ip6tables"))]
    check(last_firewall_calls == [call for call in last_firewall_calls if " -S " in call],
          "route arriving after `start`: a second `update-routes` changes no firewall rule")
    check(len(policy_rule_adds("route-arrives-later", 0)) == 0,
          "route arriving after `start`: `start` adds no IPv6 policy rule while there is no route")
    check(len(policy_rule_adds("route-arrives-later", 1)) == 1,
          "route arriving after `start`: the first `update-routes` adds the IPv6 policy rule once")
    check(len(policy_rule_adds("route-arrives-later", 2)) == 0,
          "route arriving after `start`: a second `update-routes` adds no IPv6 policy rule")
    check(filter_chains("route-arrives-later") == filter_chains("ipv6-route-present")
          and chains_of(states["route-arrives-later"], "ip6tables", "nat")
          == chains_of(states["ipv6-route-present"], "ip6tables", "nat"),
          "route arriving after `start`: `update-routes` leaves the IPv6 rules `start` writes with a route present")
    print()
    print("failures: " + str(failures))
    return 0 if failures == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
```

What the stand-in does not do:
it is not xtables.
It keeps one list of rules per chain and answers `-S` from it,
and it prints a rule the way `xtables -S` prints it (`-o` and `-i` first,
the cgroup classid in decimal) with a small formatter,
not the way xtables would compute it.
The positive control for that formatter is the host's own reading,
below.

### What the harness printed before the prototype

Against the file at the tag,
with the tag's script unchanged
(every quote in this and the next two subsections is from the run this record quotes).
The two no-route cases differ in one argument,
which is the argument the daemon adds only while it believes the VPN is not connected:

<!-- quote: harness-before -->
```text
== no-ipv6-route
   `splittun.sh start -inverse -inverse_block` with `ip -6 route` answering '': exit 0, 88 iptables/ip6tables calls that change something
   stderr: upstream/splittun.sh: line 241: [: -eq: unary operator expected
```

<!-- quote: harness-before -->
```text
   `splittun.sh start -inverse` with `ip -6 route` answering '': exit 0, 86 iptables/ip6tables calls that change something
   stderr: upstream/splittun.sh: line 241: [: -eq: unary operator expected
```

The interface word each of the three cases writes,
which is where the wrong value comes from:

<!-- quote: harness-before -->
```text
== the interface word each IPv6 masquerade rule names
   no-ipv6-route: -o 1 -m cgroup ! --cgroup 1230393422 -j MASQUERADE
   no-ipv6-route-connected: -o 0 -m cgroup ! --cgroup 1230393422 -j MASQUERADE
   ipv6-route-present: -o example0 -m cgroup ! --cgroup 1230393422 -j MASQUERADE
```

The IPv6 nat chain of each no-route case,
which is the host's 17:33 reading with the block value the daemon passed:

<!-- quote: harness-before -->
```text
-- no-ipv6-route: ip6tables -t nat
   -N IVPN_ST_POSTROUTING
   -A IVPN_ST_POSTROUTING -o 1 -m cgroup ! --cgroup 1230393422 -j MASQUERADE
```

<!-- quote: harness-before -->
```text
-- no-ipv6-route-connected: ip6tables -t nat
   -N IVPN_ST_POSTROUTING
   -A IVPN_ST_POSTROUTING -o 0 -m cgroup ! --cgroup 1230393422 -j MASQUERADE
```

Its filter chains,
which are the host's 17:33 reading line for line:

<!-- quote: harness-before -->
```text
-- no-ipv6-route: ip6tables -t filter
   -N IVPN_ST_INPUT
   -A IVPN_ST_INPUT -i lo -j ACCEPT
   -A IVPN_ST_INPUT -m mark --mark 0xca6c -j ACCEPT
   -A IVPN_ST_INPUT -m cgroup ! --cgroup 1230393422 -j ACCEPT
   -N IVPN_ST_OUTPUT
   -A IVPN_ST_OUTPUT -o lo -j ACCEPT
   -A IVPN_ST_OUTPUT -p udp --dport 53 -j RETURN
   -A IVPN_ST_OUTPUT -p tcp --dport 53 -j RETURN
   -A IVPN_ST_OUTPUT -m cgroup ! --cgroup 1230393422 -j ACCEPT
```

With a default route in the stand-in's answer,
the same script writes the interface and the block rules:

<!-- quote: harness-before -->
```text
-- ipv6-route-present: ip6tables -t nat
   -N IVPN_ST_POSTROUTING
   -A IVPN_ST_POSTROUTING -o example0 -m cgroup ! --cgroup 1230393422 -j MASQUERADE
```

<!-- quote: harness-before -->
```text
-- ipv6-route-present: ip6tables -t filter
   -N IVPN_ST_INPUT
   -A IVPN_ST_INPUT -i lo -j ACCEPT
   -A IVPN_ST_INPUT -m cgroup --cgroup 1230393422 -j DROP
   -A IVPN_ST_INPUT -m mark --mark 0xca6c -j ACCEPT
   -A IVPN_ST_INPUT -m cgroup ! --cgroup 1230393422 -j ACCEPT
   -N IVPN_ST_OUTPUT
   -A IVPN_ST_OUTPUT -o lo -j ACCEPT
   -A IVPN_ST_OUTPUT -m cgroup --cgroup 1230393422 -j DROP
   -A IVPN_ST_OUTPUT -p udp --dport 53 -j RETURN
   -A IVPN_ST_OUTPUT -p tcp --dport 53 -j RETURN
   -A IVPN_ST_OUTPUT -m cgroup ! --cgroup 1230393422 -j ACCEPT
```

And the checks,
of which five failed:

<!-- quote: harness-before -->
```text
== checks
FAIL no IPv6 default route at `start`: no IPv6 masquerade rule is written
FAIL no IPv6 default route at `start`: IVPN_ST_OUTPUT drops the split tunnel group
FAIL no IPv6 default route at `start` without the block flag: no IPv6 masquerade rule is written
PASS IPv6 default route present at `start`: the masquerade rule names example0
PASS IPv6 default route present at `start`: IVPN_ST_OUTPUT drops the split tunnel group
PASS IPv6 default route present at `start`: the IPv6 policy rule is added once
PASS route arriving after `start`: a second `update-routes` changes no firewall rule
PASS route arriving after `start`: `start` adds no IPv6 policy rule while there is no route
FAIL route arriving after `start`: the first `update-routes` adds the IPv6 policy rule once
PASS route arriving after `start`: a second `update-routes` adds no IPv6 policy rule
FAIL route arriving after `start`: `update-routes` leaves the IPv6 rules `start` writes with a route present

failures: 5
```

### The harness against the host's own two readings

Case `no-ipv6-route` equals the IPv6 filter chains the session recorded at 17:33,
and case `ipv6-route-present` equals the reading at 17:40:05,
one second and one reconnect after the client rebuilt its rules with an IPv6 default route present.
The comparison normalises one difference:
xtables re-prints an implicit `-m udp` or `-m tcp` beside `-p udp` and `-p tcp`,
and the stand-in prints the words the script passed.

<!-- quote: harness-versus-host -->
```text
no-ipv6-route equals host 17:33: True
ipv6-route-present equals host 17:40:05: True
```

That equality is the positive control for the stand-in:
it shows the harness can represent a working IPv6 rule set as well as a broken one,
so its broken reading means something.

### The prototype of the fix

The patch is beside this record as
`ivpn-3-15-split-tunnel-rules-built-before-an-ipv6-route-send-ipv6-out-with-the-tunnels-source.patch`,
taken with `git diff` in a fresh clone of the tag (`--depth 1 --branch v3.15.15`,
origin verified,
push URL disabled) before anything was applied.
It is four hunks in one file,
all in `daemon/References/Linux/etc/splittun.sh`:

- `init` quotes every word of both calls,
  and takes the block flag from a new `inverseBlockFlag()`.
  An empty interface now arrives as an empty word,
  so `init_iptables` reads the interface as empty,
  skips the masquerade rule and writes the `else` branch its comment was written for.
- `backup` records `_is_inversed`,
  `_is_inversed_blocked` and `_is_inversed_blocked_ipv6` in the backup folder that already carries `def_interface`,
  and `restoreInverseFlags` reads them.
  The script already keeps `_def_interface_name` there for the same reason.
- `updateIPv6Rules` runs at the end of `update-routes`.
  When an IPv6 interface is known and the IPv6 nat chain's first rule does not name it,
  it adds the missing IPv6 policy rule
  and rebuilds the IPv6 chains with `clear_iptables` and `init_iptables`,
  under the inverse flags it has just restored.
  When the nat chain already names the interface it writes no rule at all,
  so the second,
  third and hundredth `update-routes` call change nothing.
- `update-routes` calls it after `updateRoutes $@`.

Verified by the same harness,
red before and green after (the run's own output):

<!-- quote: harness-after -->
```text
== route-arrives-later
   `splittun.sh start -inverse -inverse_block` with `ip -6 route` answering '': exit 0, 89 iptables/ip6tables calls that change something
   `splittun.sh update-routes` with `ip -6 route` answering 'default via fe80::1 dev example0 proto ra metric 600 pref medium': exit 0, 45 iptables/ip6tables calls that change something
   call: ip -6 rule list fwmark 0xca6c table ivpn-exclude-tbl
   call: ip -6 rule add fwmark 0xca6c table ivpn-exclude-tbl
   `splittun.sh update-routes` with `ip -6 route` answering 'default via fe80::1 dev example0 proto ra metric 600 pref medium': exit 0, 0 iptables/ip6tables calls that change something
   call: ip -6 rule list fwmark 0xca6c table ivpn-exclude-tbl
```

The first `update-routes` repairs the policy rule and rebuilds the chains;
the second only reads.
Against the unchanged script both `update-routes` calls write nothing at all.

The same run's checks:

<!-- quote: harness-after -->
```text
== the interface word each IPv6 masquerade rule names
   no-ipv6-route: no masquerade rule
   no-ipv6-route-connected: no masquerade rule
   ipv6-route-present: -o example0 -m cgroup ! --cgroup 1230393422 -j MASQUERADE
```

<!-- quote: harness-after -->
```text
== checks
PASS no IPv6 default route at `start`: no IPv6 masquerade rule is written
PASS no IPv6 default route at `start`: IVPN_ST_OUTPUT drops the split tunnel group
PASS no IPv6 default route at `start` without the block flag: no IPv6 masquerade rule is written
PASS IPv6 default route present at `start`: the masquerade rule names example0
PASS IPv6 default route present at `start`: IVPN_ST_OUTPUT drops the split tunnel group
PASS IPv6 default route present at `start`: the IPv6 policy rule is added once
PASS route arriving after `start`: a second `update-routes` changes no firewall rule
PASS route arriving after `start`: `start` adds no IPv6 policy rule while there is no route
PASS route arriving after `start`: the first `update-routes` adds the IPv6 policy rule once
PASS route arriving after `start`: a second `update-routes` adds no IPv6 policy rule
PASS route arriving after `start`: `update-routes` leaves the IPv6 rules `start` writes with a route present

failures: 0
```

Re-checked on 2026-12-19 against the `v3.16.1` file (same blob):
the patch passes
`patch --dry-run -p1` and applies cleanly,
and the same harness failed 5 checks before
and passed all 11 after.

The intermediate state that fixed one thing and not the other is worth keeping:
with the quoting and the rebuild in place but the flags not carried,
the `update-routes` path wrote `-A IVPN_ST_POSTROUTING -o example0 -m cgroup --cgroup 1230393422 -j MASQUERADE`,
without the ` ! ` the inverse mode needs,
and the harness failed that case.

What the prototype was not run against:
real `ip6tables`.
No root and no host firewall change is available to this round,
so the two things that rest on the stand-in are
`get_first_chain_rule`'s match against real `-S` output (the host's recorded line has the same shape)
and the chain delete and recreate order (which the script already does on `stop` and `start`).
A machine where this is tested for real should show `-o <link>` in the IPv6 nat chain
about two seconds after the route arrives,
which is the daemon's own debounce,
and exactly one rebuild.

### The two-arm reproduction an upstream reader can run

This is the smallest form that shows the cause from the script alone,
with a printer in place of `ip6tables`.
It is the reproduction in the issue draft in section `Draft issue, do not file as-is`,
run exactly as written against the file at the tag:

<!-- quote: small-reproduction-sh -->
```sh
mkdir --parents st-bin
printf '%s\n' '#!/bin/sh' 'printf "%s\n" "$*"' > st-bin/iptables
chmod 755 st-bin/iptables
cp st-bin/iptables st-bin/ip6tables
for interface6 in "" "example0"; do
  echo "=== what \`ip -6 route\` reported at startup: '${interface6:-no IPv6 default route}'"
  PATH="$PWD/st-bin:$PATH" interface6="$interface6" bash -c '
    set -- status
    . ./splittun.sh
    _is_inversed=1
    _is_inversed_blocked=1
    _def_interface_name=example0
    _def_interface_nameIPv6="${interface6}"
    init_iptables ip6tables ${_def_interface_nameIPv6} 1
  ' 2>&1 | grep --extended-regexp 'POSTROUTING -t nat .*MASQUERADE|cgroup --cgroup 0x4956504e -j DROP|unary operator'
done
```

Its output:

<!-- quote: small-reproduction -->
```text
=== what `ip -6 route` reported at startup: 'no IPv6 default route'
-w 2 -I IVPN_ST_POSTROUTING -t nat -m cgroup ! --cgroup 0x4956504e -o 1 -j MASQUERADE
./splittun.sh: line 241: [: -eq: unary operator expected
=== what `ip -6 route` reported at startup: 'example0'
-w 2 -I IVPN_ST_POSTROUTING -t nat -m cgroup ! --cgroup 0x4956504e -o example0 -j MASQUERADE
-w 2 -I IVPN_ST_OUTPUT -m cgroup --cgroup 0x4956504e -j DROP
-w 2 -I IVPN_ST_INPUT -m cgroup --cgroup 0x4956504e -j DROP
```

The two runs differ in one variable and in the three lines that matter:
the interface word,
the two DROP rules,
and the shell's complaint about the missing left side.

### The reproduction repository, 2026-12-19

The owner answered "Create it (Recommended)" on 2026-12-19,
and the repository was created private that day:
[`ivpn-split-tunnel-ipv6-rules-before-route-reproduction`][repro-repo].
The owner's answer makes it public only after two CI runs fail on the asserting step
and the coordinating session reads every file,
commit and author line.
Both runs failed there;
the coordinating session read the four files,
the commit and its author and committer lines,
which hold only the reproduction and the account's noreply address,
committed a README status line saying so (`7cb8f71`),
and made the repository public at 2026-12-19T17:15:32-05:00.

The repository holds one commit,
`6d6dc6239fcf5d8d0386bf38bdc1d883da0fdb52`,
authored and committed as
`Aquaticat <66041952+Aquaticat@users.noreply.github.com>`,
and four files:
`README.md`,
`.github/workflows/reproduce.yml`,
`run-two-arm-reproduction.sh`,
and `assert-expected-ipv6-rules.sh`.
This run read every file,
the commit message and the author and committer lines from
the repository;
they hold only this reproduction.

The workflow downloads `daemon/References/Linux/etc/splittun.sh` at
`f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54` (tag `v3.15.15`),
checks its SHA-256 against
`3992704cf9a2accd0a3bf4a9f7e5a15717863cdfa5bcec7abdefa7b0009d0c01`,
and runs the two-arm snippet above inside an `ubuntu:24.04` container with no network.
Its asserting step checks the rules both arms print and fails when the no-route arm
writes the masquerade rule naming a missing interface or omits the drop rules.

Two runs were made on 2026-12-19,
and both failed on the asserting step with every setup step green:
[run 50545727338][run-1] (event `push`)
and [run 50545775785][run-2] (event `workflow_dispatch`).
In both runs `Set up job`,
`Check out this repository`,
`Fetch the tested IVPN script and check its SHA-256`,
and `Run the two-arm reproduction in a container` concluded `success`;
`Assert the expected IPv6 rules` concluded `failure`;
`Post Check out this repository` and `Complete job` concluded `success`.

The log lines of both runs held the same output:

<!-- quote: reproduction-run -->
```text
splittun.sh matches the SHA-256 of v3.15.15 at f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54
=== what `ip -6 route` reported at startup: 'no IPv6 default route'
-w 2 -I IVPN_ST_POSTROUTING -t nat -m cgroup ! --cgroup 0x4956504e -o 1 -j MASQUERADE
./splittun.sh: line 241: [: -eq: unary operator expected
=== what `ip -6 route` reported at startup: 'example0'
-w 2 -I IVPN_ST_POSTROUTING -t nat -m cgroup ! --cgroup 0x4956504e -o example0 -j MASQUERADE
-w 2 -I IVPN_ST_OUTPUT -m cgroup --cgroup 0x4956504e -j DROP
-w 2 -I IVPN_ST_INPUT -m cgroup --cgroup 0x4956504e -j DROP
```

The asserting step printed the same checks in both runs:

<!-- quote: reproduction-run-assertion -->
```text
FAIL no IPv6 default route at startup: no IPv6 masquerade rule is written
FAIL no IPv6 default route at startup: IVPN_ST_OUTPUT drops the split tunnel group
FAIL no IPv6 default route at startup: IVPN_ST_INPUT drops the split tunnel group
FAIL no IPv6 default route at startup: the block test prints no unary-operator error
PASS IPv6 default route present at startup: the masquerade rule names example0
PASS IPv6 default route present at startup: IVPN_ST_OUTPUT drops the split tunnel group
PASS IPv6 default route present at startup: IVPN_ST_INPUT drops the split tunnel group
PASS IPv6 default route present at startup: the block test prints no unary-operator error
failures: 4
the fault is here: with no IPv6 default route, the script writes a masquerade rule naming a missing interface and omits the drop rules
```

## Verified workarounds

### Repair the IPv6 masquerade rule

The session ran one command at 17:30:41 (-05:00):

```sh
sudo ip6tables -w 5 -t nat -R IVPN_ST_POSTROUTING 1 -o <wireless link> -m cgroup ! --cgroup 1230393422 -j MASQUERADE
```

After it,
IPv6 worked from the host and from a container.

- What it restores:
  source rewriting for IPv6 egress of every program outside the split tunnel group,
  which is the whole visible failure.
- What it leaves missing:
  the two `-m cgroup --cgroup 1230393422 -j DROP` rules for IPv6,
  so applications in the split tunnel group still reach IPv6 while the VPN is not connected,
  and the IPv6 policy rule for mark `0xca6c`.
  The session's own record says the IPv6 chains still lacked the block rules after the command.
- How long it lasts:
  until the client rebuilds its rules,
  which happens on the next `start`
  (a reconnect,
  a split tunnel configuration change,
  a client restart).
  On this machine that was about nine minutes later,
  when the owner's client work re-created the tunnel.

Trade-off:
it is a hand edit of a chain the client owns,
and the client's next `start` puts the broken rule back if the IPv6 route is gone again at that moment.
Anything like it must check the rule it is about to change in the same command,
because a reading taken a minute earlier may already be stale.
The session learned that the expensive way:
at 17:39:16 it inserted the two missing IPv6 block rules one second after the client had already written them itself,
which doubled them,
and the removal at 17:39:45 then took the client's own rule.
From 17:39:45 to 17:40:04 the IPv6 chains had no block rule at all,
by the session's hand.

### Make the client write its own rules again

This is the supported path,
read from the source and not run by this round.
It needs the IPv6 default route to exist when the client rebuilds,
which it did on the host from 05:29:01.

Any path that reaches `splittun.ApplyConfig` with the split tunnel enabled calls `enable`,
which runs the script's `start` with the interface question asked afresh
([`daemon/service/service.go:1216-1283`][src-service-apply] says it must be called after "VPN connection state changed",
"SplitTunnel configuration changed" and "DNS configuration changed";
[`daemon/splittun/splittun_linux.go:383-408`][src-splittun-linux-enable] turns that into `start`).
The CLI's own route is `ivpn splittun -off` and then `-on`,
which sends a new split tunnel configuration ([`cli/commands/splittun.go:296-312`][src-cli-splittun]).
The host's own journal shows the effect without any CLI call:
the tunnel link was removed and re-created at 17:39:12 to 17:39:15 and again at 17:39:38,
and one second after the first rebuild the IPv6 chains held the block rules and the nat chain read `-o <wireless link>`,
and after the second rebuild `ip -6 rule show` held `fwmark 0xca6c lookup ivpn-exclude-tbl`.

- What it restores:
  all four things at once (interface,
  block rules,
  policy rule,
  masquerade),
  because `start` builds the whole rule set from scratch.
- Trade-off:
  it tears the split tunnel down and up,
  which ends the group's connections and briefly removes the mark and masquerade rules for everyone.
  On a client whose inverse mode is on,
  the daemon also re-applies the DNS rule,
  so name lookups can drop for a moment.
- It does not help if the IPv6 route is still missing:
  `start` would build the same broken rules again.

### Tell this state from a provider's IPv6 outage

Two read-only lines separate the two,
and both are in the session's reading:

<!-- quote: host-evidence -->
```text
- The router answered `ping -6` on its link-local address (2 of 2), and
  `curl --ipv6 --interface <wireless link>` answered `200` in 0.045 s while the unbound `curl --ipv6` timed out.
  So the provider's IPv6 worked and the fault was on this machine.
```

A query bound to the link that carries the IPv6 default route answers,
and the same query without the binding fails.
If the bound query also fails,
the machine's path to the router is broken or the provider is,
and none of this record applies.

Trade-off:
the bound query proves only the link and the provider.
It does not prove that the client's rules are at fault,
which needs the IPv6 masquerade rule read with root and checked for an interface word that names no interface
the kernel holds.
It also cannot be run without knowing which link carries the IPv6 default route
(`ip -6 route show default`),
and on a machine whose IPv6 default is the tunnel,
the two queries would both leave through the tunnel and agree for the wrong reason.

## What does not work

- **Waiting for `update-routes`.**
  It is called on every LAN change,
  including the one that adds the IPv6 default route,
  but it rewrites routes and never a firewall rule ([`splittun.sh:447-461`][src-splittun-updateroutes]).
  The broken chains stay broken for the whole session,
  which is what happened here for twelve hours.
- **Adding only the two IPv6 block rules.**
  They restore the owner's block on the group's traffic while the VPN is not connected,
  and leave every program outside the group still unable to use IPv6,
  because the masquerade rule is the one that makes their packets answerable.
- **Editing the chains from a reading taken earlier.**
  The client rewrites all three chains on every `start`,
  so an insert or a delete computed from a minute-old `-S` reading can double a rule
  or remove the client's own.
  The session did both at 17:39:16 and 17:39:45.
- **Quoting the call without touching `update-routes`.**
  The host then blocks IPv6 outside the group
  for everyone,
  including after the route arrives,
  because nothing rebuilds the chains.
  It trades a leak for an outage.
- **Restarting the client while the route is missing.**
  `start` asks the same question of the same routing table and writes the same broken rules.
  The state is a function of the routes at `start` time.
- **Reading an unmarked `ip -6 route get` as where packets leave.**
  It answers for a packet with no mark
  and no fixed source;
  the two lookups and the mark in the mangle chain decide the real path.
  The earlier record on this client says the same and it was true again here.

## What is not established

One question an earlier version of this record left open is settled elsewhere.
Why `ivpn status` read `INITIALISED` with 0 bytes received on the tunnel link:
the application firewall OpenSnitch dropped the tunnel's handshake packets to the client's local proxy,
and the record whose subject is OpenSnitch dropping a WireGuard tunnel's handshake to a local proxy
when it can name no program for it holds that diagnosis.
It also explains the argument list in section `The daemon starts the script without an interface`,
because a client that believes the VPN is not connected is the one whose daemon passes `-inverse_block`,
which is the value that made the interface word `1` in this run.

- **Why NetworkManager's router solicitations failed all day.**
  Its journal repeats
  `solicit: failure sending router solicitation: Address family not supported by proto` every five to nine minutes,
  and the same boot's DHCPv6 transaction only started at 05:29:01.
  That is why the route was nine minutes late,
  which is why the timing of this failure exists at all.
  No cause was looked for:
  this round runs nothing against the host's network.

- **Whether the daemon logged its `update-routes` calls for the 05:29:01 route.**
  No client log was read.
  The listener's registration and the debounce are in the source,
  and what it does when it fires is in the script;
  that the call happened on this machine at that minute is inference from the code,
  not a reading of a log.

## Upstream filing artifact

### Upstream filing decision

Policy:
file nothing unless all six constraints hold,
and treat anything less as a publicity incident.
The walk,
one constraint at a time:

1. **Is it really upstream's fault?**
   Yes,
   and it is behaviour rather than wording.
   One unquoted expansion turns two arguments into three and shifts both values,
   and nothing in the script or the daemon repairs the rules when the route appears later.
   Both are in files this repository does not own,
   shipped by upstream's package.
2. **Can upstream fix it?**
   Yes.
   The prototype is four hunks in one shell file,
   using helpers the file already has (`get_first_chain_rule`,
   `clear_iptables`,
   the backup folder).
   No daemon change is needed.
3. **Are they supporting this use case?**
   Yes.
   Inverse mode on Linux has been documented since 3.13.1
   (issue [#272][issue-272]),
   and the file carries IPv6-specific inverse handling (`-inverse_block_ipv6`,
   the `else` branch "IPv6 interface may be empty when IPv6 not configured on the system").
4. **Would the repo welcome our contribution?**
   For an issue,
   yes.
   [`.github/CONTRIBUTING.md`][src-contributing] asks for the "Bug report" template and reproducible steps,
   and [`.github/ISSUE_TEMPLATE/1-bug-report.md`][src-bug-template] has fields for environment,
   steps,
   observed and expected results.
   No AI-assistance policy and no trust or blocklist system were found (searched 2026-11-29 and 2026-12-19,
   below).
   For a patch,
   the same file asks contributors to "ask first before embarking on any significant pull request",
   and [`/CLA.md`][src-cla] states that by contributing a contributor agrees to its terms,
   so this record first proposed an issue only,
   with the patch inside it.
   On 2026-12-19 the owner answered "File,
   account name only",
   whose option text directs an issue and a pull request with the prototype fix under the account name;
   both are prepared in section `Filing prepared, 2026-12-19T18:05:00-05:00`.
5. **Will they likely fix it?**
   No signal against it,
   and two signals that the path is slow:
   issue [#447][issue-447] (the same awk line,
   a different wrong answer) has been open since 2025-08-01 and assigned to the maintainer
   `stenya` since 2025-08-03 (its timeline,
   read on 2026-12-19),
   and pull request [#621][pr-621] (a one-line fix to that same line) has been open and unreviewed since 2026-08-31.
   A new issue [#718][issue-718] of 2026-12-19 reports a different inverse-split-tunnel routing defect in the same script.
   No maintainer has declined anything comparable,
   so the constraint holds while the work-in-progress above means a filing must not duplicate them.
6. **Have we prototyped a minimal fix?**
   Yes:
   the patch beside this record,
   red before and green after against the same harness,
   with both host readings reproduced by the unchanged script,
   and re-checked on 2026-12-19 on the `v3.16.1` file with 5 failures before and 0 after.

All six hold,
so the draft in section `Draft issue, do not file as-is` is drafted to be fileable.
Filing anything upstream is the owner's decision:
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` says
"Filing anything upstream stays the owner's decision."
What still stands between this record and a filing is in "Readiness check",
and each open item needs the owner rather than a further round.

### The duplicate search, 2026-11-29

Run with `gh`,
against `ivpn/desktop-app`,
open and closed issues and pull requests.
Each line is the command and what it returned.

- `gh search issues --state open 'split tunnel ipv6'` and `--state closed`:
  nothing.
- `gh search issues --state open 'inverse split tunneling'` and `--state closed`:
  five closed hits
  (#4,
  #444,
  #366,
  #272,
  #128),
  none about IPv6 rules.
- `gh search issues --state open 'ip6tables'`:
  [#447][issue-447] "Split Tunnel ip6tables error | Arch Linux"
  (2025-08-01) and [#344][issue-344] "firewall.sh processing IPv6 chains when IPv6 is disabled" (2024-01-03).
  `--state closed`:
  #406,
  #223,
  #93,
  none of them this.
- `gh search issues --state open 'IPv6'`:
  eight hits (#344,
  #681,
  #312,
  #649,
  #281,
  #237,
  #267,
  #447);
  `--state closed`:
  31 hits,
  the nearest being #93 "(Linux) Enabling UFW causes an IPv6 leak" (2021)
  and #313 "Linux IPv6 support / RFC 3484 compatibility".
- `gh search issues --state open 'masquerade'` and `--state closed`:
  nothing.
- `gh search issues --state open 'exclude'`:
  #624,
  #555,
  #281,
  #506;
  `--state closed`:
  15 hits,
  none about the IPv6 rules of inverse mode.
- `gh search prs --state open 'split tunnel'`:
  #621,
  whose title names issue #447 and says it fixes the parsing of the default IPv6 route,
  a one-line change to `print $3, $5` becoming `print $5, $7` on the same `awk` line this record traces.
  `--state closed 'splittun'` and `'split tunnel'`:
  #438,
  #385,
  #317,
  #316,
  none of them this.

The nearest report,
[#447][issue-447],
is a different wrong answer from the same line of code:
there `ip -6 route` printed a shape whose fifth field was a link-local address,
so `ip6tables` refused the interface name.
It does not cover a route list with no `default` line,
which is this failure,
and its reporter's workaround rewrites the `awk` program,
which would still hand `init_iptables` an empty interface on a machine with no IPv6 route.
So this is not a duplicate,
and its fix (pull request [#621][pr-621]) does not overlap the change this record drafts.

No `.out-of-scope/` entry covers IVPN or VPN clients:
the directory holds eleven files,
none mentioning `ivpn`,
`vpn` or `split tunnel` (`rg --ignore-case 'ivpn|vpn|split.?tunnel' .out-of-scope/` found nothing).

### Looking for work in progress, 2026-11-29

- `gh search prs --state open 'split tunnel'` and `--state closed 'splittun'`:
  pull request #621 above,
  open since 2026-08-31 and untouched since (`updatedAt` equals `createdAt`),
  with `reviewDecision: REVIEW_REQUIRED` and no comments.
- `gh api repos/ivpn/desktop-app/commits --method GET -f path=daemon/References/Linux/etc/splittun.sh`:
  the newest commit on that file is `439e1b48` of 2026-04-21,
  and no branch contains a newer one
  (`git log --all -- daemon/References/Linux/etc/splittun.sh`).
  No maintainer is working in this file now.
- Branches:
  the 30 branches `gh api repos/ivpn/desktop-app/branches` returned for the first page are `QA/*` release branches,
  `beta`,
  `development` and dependency or feature branches;
  `git log --all` over the full clone found no commit adding quoting or a route-time rebuild to the script.
- Forks:
  `gh api repos/ivpn/desktop-app` reports 68 forks.
  The eight most recently pushed were listed,
  and the branches of five of them
  (`peytondmurray`,
  `SebTardif`,
  `kibibyt3`,
  `0x455241`,
  `chukfinley/tailfin`) were filtered for `split|ipv6|tunnel|route|fix`:
  they hold copies of upstream branches,
  and `0x455241` (the author of pull request #621) has no branch of his own there,
  having pushed from `development`.
- Comments claiming the work:
  pull request #621 has none,
  and #447 has one comment from its reporter describing his own workaround.
  No assignee on #447 in the 2026-11-29 check;
  its timeline shows it was assigned to `stenya` on 2025-08-03,
  seen on 2026-12-19.

So:
nothing in flight for the empty-interface case,
and one open one-line fix for the neighbouring case.

### Trust and blocklist systems in the target repository, 2026-11-29

Searched at commit `f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54`:

- `git grep --ignore-case 'vouch'` prints nothing.
- The 65 `blocklist` hits are all the DNS AntiTracker block lists in `cli/commands/dns.go`
  and the protocol types,
  none of them a list of people.
- No `VOUCHED` file,
  no `trust` workflow,
  no triage or auto-close bot on issues.
  The one automated workflow on issues is [`.github/workflows/stale.yml`][src-stale]:
  `actions/stale` marks an issue stale after 365 days without activity and closes it 7 days later,
  exempting milestones and assignees,
  and `never-stale`-labelled issues.
- [`CODE_OF_CONDUCT.md`][src-code-of-conduct] is the ordinary contributor covenant text,
  not a denouncement list.

### The duplicate search, 2026-12-19

Run with `gh` against `ivpn/desktop-app` at `development` head
`e9f49b8e0b3f8e77c71f06214454b5d17af52808`,
open and closed issues and pull requests.
Each line gives the query and what it returned.

- `gh search issues` `'split tunnel ipv6'`:
  open 0,
  closed 0.
- `'inverse split tunneling'`:
  open 2 (#716,
  [#718][issue-718]),
  closed 6 (#717,
  #4,
  #444,
  #366,
  #272,
  #128).
- `'ip6tables'`:
  open 2 (#447,
  #344),
  closed 3 (#406,
  #223,
  #93).
- `'IPv6'`:
  open 8 (#344,
  #312,
  #681,
  #649,
  #281,
  #237,
  #267,
  #447),
  closed 30.
- `'masquerade'`:
  open 0,
  closed 0.
- `'exclude'`:
  open 5 (#718,
  #624,
  #555,
  #281,
  #506),
  closed 15.
- `'splittun'`:
  open 6 (#281,
  #204,
  #344,
  #447,
  #624,
  #1),
  closed 13.
- `'init_iptables'`:
  open 0,
  closed 0.
- `'update-routes'`:
  open 0,
  closed 1 (#444).
- `'inverse_block'`:
  open 0,
  closed 0.
- `'_def_interface_nameIPv6'`:
  open 1 (#447),
  closed 0.
- `'unary operator expected'`:
  open 0,
  closed 0.
- `'splittun.sh'`:
  open 3 (#281,
  #447,
  #1),
  closed 6.
- `gh search prs` `'split tunnel'`:
  open 1 (#621),
  closed 4 (#438,
  #385,
  #317,
  #316).
- `'splittun'`:
  open 0,
  closed 0.
- `'ip6tables'`:
  open 1 (#621),
  closed 0.
- `'ipv6'`:
  open 1 (#621),
  closed 2 (#692,
  #666).
- `'inverse split tunnel'`:
  open 0,
  closed 0.
- `'update-routes'`:
  open 0,
  closed 0.

The new hits since 2026-11-29 are [#718][issue-718] (read in full:
Linux inverse split tunnel routes LAN replies via the gateway because `ivpn-exclude-tbl` has no LAN route,
a different defect in the same script) and #716 and #717 (Windows inverse split tunnel loopback,
not Linux IPv6 rules).
No duplicate for the empty-interface IPv6 rule build was found;
[#447][issue-447] remains the near-miss and its fix ([#621][pr-621]) does not overlap this draft.
No `.out-of-scope/` entry covers IVPN or VPN clients:
`.out-of-scope/` holds eleven files,
none mentioning `ivpn`,
`vpn` or `split tunnel`
(`rg --ignore-case 'ivpn|vpn|split.?tunnel' .out-of-scope/` found nothing on 2026-12-19).

### Looking for work in progress, 2026-12-19

- Open pull requests:
  `gh search prs --state open 'split tunnel'`,
  `'ip6tables'` and `'ipv6'` all return
  [#621][pr-621] only.
  It is open from 0x455241's fork branch `development` to upstream `development`,
  has no comments,
  `reviewDecision` `REVIEW_REQUIRED`,
  `mergeStateStatus` `BLOCKED`,
  and `updatedAt` equal to `createdAt` `2026-08-31T15:59:53Z`.
  Its one-line file diff changes `awk '/default/ {print $3, $5}'` to `{print $5, $7}`
  in `detectDefRouteVars`;
  it does not change the call that takes an empty interface.
- Recent commits:
  `gh api repos/ivpn/desktop-app/commits?path=daemon/References/Linux/etc/splittun.sh`
  still puts `439e1b4887` of 2026-04-21 at the head;
  the 71 branches `gh api repos/ivpn/desktop-app/branches?per_page=100` returned hold five
  different `splittun.sh` blobs:
  32 branches the current `ee7b36f`,
  22 an older `134870a`,
  15 an older `80e5992`,
  one an old 2023 blob and
  `fix/wip/437-Linux-splittun-cgroup-v2-support` one that adds `${_iptables_cgroupOpt}` to rules;
  none adds quoting or a route-time rebuild.
- Forks:
  `gh api repos/ivpn/desktop-app` reports 70 forks.
  The ten most recently pushed forks were
  `taradeved`,
  `HyperspaceFT`,
  `peytondmurray`,
  `SebTardif`,
  `kibibyt3`,
  `toufiqh180-bot`,
  `TIPS-IS`,
  `0x455241`,
  `chukfinley/tailfin` and `dzmitry-lahoda-forks`;
  their branch names filtered for `split|ipv6|tunnel|route|fix` hold copies of upstream branches,
  and `0x455241` has no branch of its own (PR #621 comes from its `development` branch).
- Comments and assignees:
  PR #621 has no comments;
  issue [#447][issue-447] has one comment from its reporter (2025-08-02,
  the `awk` workaround)
  and is assigned to the maintainer `stenya` since 2025-08-03 (timeline read on 2026-12-19);
  new issue [#718][issue-718] has no comments and no assignee.
  No comment claims a fix for the empty-interface case.

So:
nothing in flight for the empty-interface case,
one open one-line fix for the neighbouring case,
and its issue assigned to a maintainer since 2025-08-03.

### Trust and blocklist systems in the target repository, 2026-12-19

Searched at `development` commit `e9f49b8e0b3f8e77c71f06214454b5d17af52808`:

- `gh search code --repo ivpn/desktop-app vouch --limit 100` and `VOUCHED`:
  no lines,
  exit 0.
- `gh search code --repo ivpn/desktop-app blocklist --limit 100`:
  26 lines,
  all AntiTracker and DNS block lists in `cli/commands/dns.go`,
  `daemon/service/preferences/preferences.go`,
  `daemon/service/service_dns.go`,
  the protocol types,
  the UI settings and the dnscrypt template;
  none names a person.
- The recursive tree of 1,216 paths holds no `VOUCH`,
  trust-list or blocklist filename
  (`rg -i 'vouch|trust.?list|blocklist|deny.?list|allow.?list|blacklist'` over the path list found nothing).
- `.github/workflows` holds `ci.yml`,
  `codeql-analysis.yml`,
  `gosec.yml` and `stale.yml`.
  Only `stale.yml` acts on issues:
  it marks an issue stale after 365 days without activity and
  closes it 6 days later,
  weekly,
  exempting milestones,
  assignees and `never-stale` issues;
  PR staleness is set to 36,500 days.
  No triage bot,
  auto-labeller,
  auto-close on a new issue or trust-list workflow;
  `dependabot.yml` updates GitHub Actions daily.
- [`CODE_OF_CONDUCT.md`][src-code-of-conduct] is the ordinary contributor covenant text;
  `.github/CONTRIBUTING.md`,
  `CLA.md`,
  `.github/PULL_REQUEST_TEMPLATE.md`,
  `.github/SECURITY.md`,
  the two issue templates and `readme.md` hold no AI-assistance policy and no vouch or blocklist text
  (`rg` over them,
  2026-12-19).

A filer should check the live repository again on the day of posting.

### Risk to the poster

Filing puts the owner's GitHub account in front of strangers.
Re-checked on 2026-12-19 at `development` commit `e9f49b8e0b3f8e77c71f06214454b5d17af52808`:
nothing found in this repository suggests a trust list or a blocklist that would close an issue
from an unvouched user,
and the workflow on issues only ages them out after a year.
The risk that remains is the ordinary one:
a report a maintainer judges low-effort is the case such systems exist for,
and this repository's own maintainers are slow in this file (open items from 2025 and 2026-08,
with #447 assigned to a maintainer since 2025-08-03).
The reproduction keeps that risk low and does not remove it,
and so does the patch.
Any recommendation to file is made next to this risk,
and filing is the poster's decision:
the owner's record says
"Filing anything upstream stays the owner's decision."
A filer should check the live repository again on the day of posting.

### Duplicate, work-in-progress and trust searches on the day of filing, 2026-12-19

Re-run on 2026-12-19 from 17:57 to 17:58 (-05:00)
against `ivpn/desktop-app` at `development` head
`e9f49b8e0b3f8e77c71f06214454b5d17af52808`
(blob `ee7b36f7b6086eb1da54baf134c94565047c1800` for `splittun.sh`),
with `gh` for issues,
pull requests and code.
The first PR search batch hit the GitHub search API rate limit;
after the reset,
the whole PR batch ran and returned the same results as below.

- Issue queries and hits:
  `'split tunnel ipv6'` none;
  `'inverse split tunneling'` open #716 and #718,
  closed #717,
  #4,
  #444,
  #366,
  #272 and #128;
  `'ip6tables'` open #447 and #344,
  closed #406,
  #223 and #93;
  `'IPv6'` the same open and closed neighbourhood as the section "The duplicate search,
  2026-12-19";
  `'masquerade'` none;
  `'exclude'` open #718,
  #624,
  #555,
  #281 and #506,
  closed fifteen;
  `'splittun'` open #281,
  #204,
  #344,
  #447,
  #624 and #1,
  closed thirteen;
  `'init_iptables'`,
  `'update-routes'`,
  `'inverse_block'`,
  `'unary operator expected'`,
  `'default route ipv6'` and `'empty interface'` none beyond the old hits;
  `'_def_interface_nameIPv6'` open #447;
  `'splittun.sh'` open #281,
  #447 and #1,
  closed #437,
  #309,
  #287,
  #291,
  #205 and #223.
- PR queries and hits:
  `'split tunnel'` open #621,
  closed #438,
  #385,
  #317 and #316;
  `'ip6tables'` and `'ipv6'` open #621 (closed #692 and #666 for `'ipv6'`);
  `'splittun'`,
  `'inverse split tunnel'` and `'update-routes'` none.
- No duplicate for the empty-interface IPv6 rule build:
  #447 remains the near-miss,
  and its one-line fix in #621 does not overlap this patch.
- Work in progress:
  the newest commit touching `splittun.sh` is still `439e1b4887` of 2026-04-21;
  the branch list holds the same `fix/wip/437-Linux-splittun-cgroup-v2-support` and no quoting or route-time rebuild;
  #621 still has no comments,
  `REVIEW_REQUIRED`,
  dated 2026-08-31;
  #447 still has the reporter's `awk` workaround comment and is assigned to `stenya`;
  #718 has no comments or assignee.
  The fork count is 71 and includes this round's `Aquaticat/desktop-app` fork.
- Trust and blocklist systems:
  `gh search code` for `vouch` and `VOUCHED` returns no paths;
  `blocklist` returns 14 paths,
  all AntiTracker and DNS configuration;
  the recursive tree has no vouch,
  trust-list or deny-list path;
  `.github/workflows` holds `ci.yml`,
  `codeql-analysis.yml`,
  `gosec.yml` and `stale.yml`,
  and only `stale.yml` acts on issues (stale after 365 days,
  closed 6 days later,
  exempting milestones,
  assignees and `never-stale`);
  the contributing,
  template,
  security,
  CLA and readme files hold no AI-assistance ban and no trust or blocklist text.
- `.out-of-scope/` in this repository still has no entry matching `ivpn`,
  `vpn` or `split tunnel`.
- A filer should still check the live repository again on the day of posting.

### Filing prepared, 2026-12-19T18:05:00-05:00

The owner's answer of 2026-12-19 in
`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
section "The IVPN and OpenSnitch reports are filed",
is "File,
account name only".
Its option text asks for the issue and a pull request with the prototype fix from the `Aquaticat` account,
the OS field reading `CachyOS Linux, rolling`,
no real name in the text,
and disclosure of AI assistance and what was checked.

- Fork:
  [`Aquaticat/desktop-app`](https://github.com/Aquaticat/desktop-app).
- Branch:
  `bugfix/splittun-ipv6-rules-when-route-is-late`,
  based on `development` at `e9f49b8e0b3f8e77c71f06214454b5d17af52808`.
- Commit:
  `8fc5cf196ed67ae5f322b654831eab5dfc13252f`,
  authored and committed as
  `Aquaticat <66041952+Aquaticat@users.noreply.github.com>`.
  It changes only `daemon/References/Linux/etc/splittun.sh` with the patch beside this record.
- Pushed to the fork branch only.
  Nothing was opened,
  posted or commented on the upstream tracker.
- Final issue body:
  [`ivpn-3-15-split-tunnel-rules-built-before-an-ipv6-route-send-ipv6-out-with-the-tunnels-source.filing-issue.md`](ivpn-3-15-split-tunnel-rules-built-before-an-ipv6-route-send-ipv6-out-with-the-tunnels-source.filing-issue.md).
- Final pull request body:
  [`ivpn-3-15-split-tunnel-rules-built-before-an-ipv6-route-send-ipv6-out-with-the-tunnels-source.filing-pull-request.md`](ivpn-3-15-split-tunnel-rules-built-before-an-ipv6-route-send-ipv6-out-with-the-tunnels-source.filing-pull-request.md).
  The PR body names the issue opened together with it rather than a number,
  because the issue is not opened yet;
  the filer can add `Refs #<number>` once it is.
- Verification in a throwaway folder today:
  the patch applied cleanly with `git apply --check` to `development`;
  `bash -n daemon/References/Linux/etc/splittun.sh` exited 0;
  the harness failed 5 of 11 checks against the unchanged file
  and passed all 11 against the patched file;
  the two-arm reproduction printed the same output before and after,
  because the snippet calls `init_iptables` directly rather than `init`.
  The full upstream Linux package build was not run:
  its build dependencies (`iwlib.h`,
  `fpm`,
  `rpm`) are not installed here,
  and the change is confined to the shell script.
  `shellcheck` was not a gate:
  the file already reported 710 lines of findings before and 801 after.
- All 18 selection and evidence links in the two final bodies were opened in `agent-browser`
  on 2026-12-19,
  and each page held the quoted text or the named reproduction run.
- Both final bodies pass `pants --no-pantsd run //:lint.monochromatic-lint`.
  For that linter,
  the four bug-template headings ending in a colon had the colon removed;
  their order and wording otherwise stay as the template asks.

### Intake, CLA, SECURITY and disclosure checks, 2026-12-19

- Read at `development` head `e9f49b8e0b3f8e77c71f06214454b5d17af52808`:
  `.github/ISSUE_TEMPLATE/1-bug-report.md`,
  `.github/ISSUE_TEMPLATE/2-feature-request.md`,
  `.github/PULL_REQUEST_TEMPLATE.md`,
  `.github/CONTRIBUTING.md`,
  `CLA.md`,
  `.github/SECURITY.md`,
  `readme.md` and `AUTHORS`.
- The issue body follows the Bug report template in its order:
  environment,
  steps,
  observed results,
  expected results,
  relevant code,
  then reproduction and suggested fix.
  There is no issue-template config file,
  so blank issues are not disabled.
- The PR body follows `.github/PULL_REQUEST_TEMPLATE.md` in its order
  and adds the AI-assistance disclosure footer.
  There is no changeset configuration in the repository.
  The branch name follows `CONTRIBUTING.md`'s `<type>/<short-summary>` for a change without an issue number.
  `CONTRIBUTING.md` asks contributors to ask first before a significant pull request;
  the owner directed this one-file bugfix to be filed together with the issue.
- `CLA.md` is the contributor license agreement and does not route a report elsewhere;
  it records that contributions are under GPLv3 and become part of the public record.
- `.github/SECURITY.md` routes a security vulnerability to `security@ivpn.net` or private vulnerability reporting,
  not to an issue.
  This report is a functional split-tunnel firewall-rule defect,
  not a vulnerability disclosure,
  so it stays a bug report;
  if a maintainer reads it as a security matter,
  that address is the route.
- Both bodies disclose AI assistance,
  name what the preparing agent checked and what the coordinating session and owner checked,
  and name what was not checked.
  They hold no real name,
  no local path,
  no address,
  no host name and no real interface name;
  `example0` is the reproduction stand-in and `<link>` is a placeholder.

### Readiness check, 2026-11-29

1. **Reproduce on the latest release and every other maintained line.**
   Not run as a matrix.
   Read instead:
   the script is the same blob on `v3.15.15`,
   `development`,
   `QA/v3.15.15` and `QA/v3.16.1`,
   so the defect is present on every maintained line this repository publishes;
   the harness proves the defect against that one blob.
   No other release was installed and run.
2. **Read prior art in the code the bug touches.**
   Run:
   [#447][issue-447] and its pull request [#621][pr-621] (read in full),
   [#93][issue-93],
   [#313][issue-313],
   [#344][issue-344] and the inverse-mode feature issue [#272][issue-272].
   No maintainer states a reason for the current behaviour anywhere in them.
3. **Fit the target's intake.**
   Run:
   [`.github/ISSUE_TEMPLATE/1-bug-report.md`][src-bug-template] and [`.github/CONTRIBUTING.md`][src-contributing] read;
   the draft in section `Draft issue, do not file as-is` fills every section of the bug template in its order.
   Fields only the owner can answer:
   their OS name and version,
   and whether they want their name on it.
   `.github/CONTRIBUTING.md` asks contributors to ask before a significant pull request,
   so no pull request is drafted,
   and `/CLA.md` would apply to one.
4. **What automation does to a new filing.**
   Run:
   [`.github/workflows/stale.yml`][src-stale] marks it stale after a year.
   No triage bot,
   no auto-labeller,
   no auto-close on a new issue.
5. **Re-run the duplicate,
   work-in-progress and trust searches on the day,
   and confirm the code still exists on the default branch.**
   The three searches in sections `The duplicate search, 2026-11-29`,
   `Looking for work in progress, 2026-11-29` and
   `Trust and blocklist systems in the target repository, 2026-11-29`
   were run on 2026-11-29 and the cited code is at `f8b82c6`,
   which is also the `development` head of that day.
   This item says to do it again on the day of posting;
   that is the filer's step.
6. **Run the draft's reproduction exactly as written.**
   Run,
   on 2026-11-29,
   with the output in section `The two-arm reproduction an upstream reader can run`:
   the two-arm snippet,
   taken from the draft,
   against the file at the tag.
7. **Make the reproduction runnable by others.**
   Not run.
   This is a repository with a CI workflow in the poster's account,
   and creating one is an action on the owner's account,
   outside this round's instruction that nothing is filed,
   commented or posted.
   What would close it:
   the owner's permission to create a private repository named for the symptom,
   two red runs on the asserting step,
   the file and commit reading the item requires,
   then making it public.
   The two-arm snippet in section `The two-arm reproduction an upstream reader can run`
   is what that repository's workflow would run.
8. **State the verdict.**
   The evidence that would gate a filing is present:
   six constraints,
   both searches with dates,
   a red-before-green-after prototype,
   and the unchanged script reproducing the host's own two readings.
   Item 7 is not run,
   and only the owner can run it.
   So:
   **not ready to file as-is**,
   with item 7 named as the blocker,
   and no recommendation to file made here.
   The draft is kept,
   as the skill requires,
   so that the owner or a later round can finish it.

### Readiness check, 2026-12-19

Checked on 2026-12-19 against `ivpn/desktop-app` `development` head
`e9f49b8e0b3f8e77c71f06214454b5d17af52808` (2026-12-14) and the released file at
`v3.16.1`,
`v3.15.15` and tag `v3.17.1`.
Each item is dated 2026-12-19.

1. **Reproduce on the latest release and every other maintained major line.**
   Run:
   `gh api repos/ivpn/desktop-app/releases?per_page=30` lists `v3.16.1` (2026-10-08)
   as the newest published release and `v3.15.15` as the previous line;
   tag `v3.17.1` (commit `6805e943bc335d7fbd99cffd633d96747d9cbeae`,
   2026-12-14)
   has no release object the API returns (`gh api repos/ivpn/desktop-app/releases/tags/v3.17.1` returns 404).
   The two-arm reproduction was run exactly as written against the file at `v3.16.1`,
   `v3.15.15` and tag `v3.17.1`;
   all three printed the same output as section
   `Draft issue, do not file as-is`.
   The files are the same sha256 `3992704cf9a2accd0a3bf4a9f7e5a15717863cdfa5bcec7abdefa7b0009d0c01`
   as `development`,
   `QA/v3.15.15`,
   `QA/v3.16.1`,
   `QA/v3.17.0`,
   `QA/v3.17.1`,
   `temp/v3.16.2` and `master`;
   `beta` holds a different older blob (sha256
   `88c13d23c3ccbf802bdfd9304c00075f8085c70138055ada5739eda9aaabf0bc`,
   the same as `v3.13.1`).
   Lines tested:
   the latest 3.16 line (`v3.16.1`),
   the previous 3.15 line (`v3.15.15`)
   and the unpublished tag `v3.17.1`.
   Lines not tested:
   3.14 and earlier releases,
   `beta`,
   and any installed package
   (no release package was installed or run;
   only the script file was tested).
   The editable source is `daemon/References/Linux/etc/splittun.sh` on `development`,
   the same blob;
   the newest commit touching it is still `439e1b4887` of 2026-04-21.
2. **Read prior art in the code the bug touches.**
   Run:
   the queries and hits in section `The duplicate search, 2026-12-19`.
   Read in full:
   [#447][issue-447] and its pull request [#621][pr-621],
   [#93][issue-93],
   [#313][issue-313],
   [#344][issue-344],
   [#272][issue-272],
   and the new [#718][issue-718] of 2026-12-19
   (a different inverse-split-tunnel routing defect in the same script).
   No maintainer states a reason for the current behavior in any of them;
   issue [#447][issue-447] is assigned to the maintainer `stenya` since 2025-08-03
   (its timeline),
   which the 2026-11-29 check missed,
   and pull request [#621][pr-621]'s one-line change to the `awk` call does not overlap this draft.
3. **Fit the target's intake.**
   Run:
   at `development` head `e9f49b8e`,
   [`.github/ISSUE_TEMPLATE/1-bug-report.md`][src-bug-template],
   `.github/ISSUE_TEMPLATE/2-feature-request.md`,
   [`.github/CONTRIBUTING.md`][src-contributing],
   [`/CLA.md`][src-cla],
   `.github/PULL_REQUEST_TEMPLATE.md`,
   `.github/SECURITY.md` and `readme.md` were read.
   Only the two Markdown templates exist and there is no `ISSUE_TEMPLATE/config.yml`,
   so blank issues are not disabled;
   the draft uses the Bug report template in its order:
   environment,
   steps,
   observed results,
   expected results,
   relevant code.
   Fields only the poster can answer:
   the OS name and version on the reporter's machine,
   and whether the owner's name goes on the report.
   Required by the template and `CONTRIBUTING.md`:
   fill the required information and
   describe the steps to reproduce.
   `CONTRIBUTING.md` asks contributors to "ask first before embarking on any significant pull request",
   so no pull request is drafted;
   `/CLA.md` states that by contributing a contributor agrees to its terms.
   `SECURITY.md` asks security reports to use email or private vulnerability reporting,
   not an issue;
   this is not a security report.
   The draft's Observed Results paragraph had a copy of the reproduction output pasted inside
   one sentence;
   it was restored to "The IPv6 filter chains `IVPN_ST_OUTPUT` and `IVPN_ST_INPUT` hold no ...".
4. **What automation does to a new filing.**
   Run:
   `.github/workflows` at `development` head `e9f49b8e` holds `ci.yml`,
   `codeql-analysis.yml`,
   `gosec.yml` and `stale.yml`;
   `ci.yml`,
   `codeql-analysis.yml` and `gosec.yml` trigger on pull requests and schedules,
   not issues.
   `stale.yml` marks issues stale after 365 days without activity and closes them 6 days later,
   exempting milestones,
   assignees and `never-stale` issues,
   and disables PR staleness (36,500 days).
   No triage bot,
   auto-labeller,
   auto-close on a new issue or trust-list workflow;
   `dependabot.yml` updates GitHub Actions daily.
   New issues are asked nothing.
5. **Re-run the duplicate search,
   the work-in-progress check and the trust-system search on the day,
   with the queries written down,
   and confirm the cited code still exists on the default branch.**
   Run on 2026-12-19 at `development` head `e9f49b8e`:
   sections `The duplicate search, 2026-12-19`,
   `Looking for work in progress, 2026-12-19` and
   `Trust and blocklist systems in the target repository, 2026-12-19`.
   Cited code on the default branch:
   `daemon/References/Linux/etc/splittun.sh` is the same blob at `development` as at the tag,
   so line 387 and every quoted line are identical;
   `daemon/splittun/splittun_linux.go` still passes the two possibly empty words
   (`inverseBlockArg` at lines 397-404 and `shell.ExecAndGetOutput` at line 408);
   `daemon/shell/exec.go:218` and `daemon/service/service.go:1208-1283` still hold the cited code;
   `cli/commands/splittun.go` still holds the `-on`/`-off` branch,
   now at lines 316-329 after macOS changes since the tag;
   `CONTRIBUTING.md`,
   the Bug report template,
   `stale.yml`,
   `CLA.md`,
   `CODE_OF_CONDUCT.md` and `SECURITY.md` still exist at `development`.
   No `.out-of-scope/` entry covers IVPN or VPN clients (checked 2026-12-19).
6. **Run the draft's reproduction exactly as written,
   with its own file layout and commands.**
   Run on 2026-12-19:
   a fresh directory held `splittun.sh` from each tested line and the
   draft's snippet saved as `repro.sh`,
   then `bash repro.sh` ran exactly as written.
   Exit status 0 and output on `v3.16.1`,
   `v3.15.15` and tag `v3.17.1`:

   <!-- quote: reproduction-2026-12-19 -->
   ```text
   === what `ip -6 route` reported at startup: 'no IPv6 default route'
   -w 2 -I IVPN_ST_POSTROUTING -t nat -m cgroup ! --cgroup 0x4956504e -o 1 -j MASQUERADE
   ./splittun.sh: line 241: [: -eq: unary operator expected
   === what `ip -6 route` reported at startup: 'example0'
   -w 2 -I IVPN_ST_POSTROUTING -t nat -m cgroup ! --cgroup 0x4956504e -o example0 -j MASQUERADE
   -w 2 -I IVPN_ST_OUTPUT -m cgroup --cgroup 0x4956504e -j DROP
   -w 2 -I IVPN_ST_INPUT -m cgroup --cgroup 0x4956504e -j DROP
   ```

   The prototype patch beside this record applies cleanly with `patch --dry-run -p1` to
   the `v3.16.1` file (index blob `ee7b36f`),
   and the harness fails 5 checks before and passes all 11 after on the same blob.
7. **Make the reproduction runnable by others.**
   Run,
   2026-12-19:
   the private repository
   [`ivpn-split-tunnel-ipv6-rules-before-route-reproduction`][repro-repo]
   was created in the poster's account with one commit,
   `6d6dc6239fcf5d8d0386bf38bdc1d883da0fdb52`,
   authored and committed as
   `Aquaticat <66041952+Aquaticat@users.noreply.github.com>`.
   Its workflow pins `splittun.sh` to
   `f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54` (tag `v3.15.15`),
   checks the SHA-256
   `3992704cf9a2accd0a3bf4a9f7e5a15717863cdfa5bcec7abdefa7b0009d0c01`,
   and runs the two-arm snippet in an `ubuntu:24.04` container with no network.
   Two runs,
   [50545727338][run-1] (`push`) and [50545775785][run-2] (`workflow_dispatch`),
   failed on `Assert the expected IPv6 rules`
   with every setup step green;
   their step conclusions and log lines are in section
   `The reproduction repository, 2026-12-19`.
   This run read every file,
   the commit message and the author and committer lines,
   and they hold only the reproduction.
   The coordinating session read the same and made the repository public at 2026-12-19T17:15:32-05:00,
   after a README commit (`7cb8f71`) that replaced its "private while checked" status line.
8. **State the verdict with its evidence.**
   All six constraints still hold;
   the reproduction ran on the latest release `v3.16.1`,
   the previous line `v3.15.15` and
   tag `v3.17.1`;
   the prototype applies cleanly and the harness is red (5 failures) before and green after;
   the duplicate,
   work-in-progress and trust searches were re-run on 2026-12-19;
   and the cited code is still on `development`.
   Item 7 is run through creation,
   two red runs and the file,
   commit and author reading,
   but the repository remains private and the coordinating session's reading and public
   switch are still open;
   fields only the poster can answer are the reporter's OS name and version and whether
   their name goes on the report.
   **Verdict:
   not ready to file as-is**,
   with the private state of the reproduction repository and the poster-only fields as
   blockers;
   no recommendation to file is made here.
   Filing would put the owner's GitHub account in front of strangers,
   with the ordinary risk and no trust list or blocklist found at `e9f49b8e` on 2026-12-19
   (see section `Risk to the poster`),
   and filing is the owner's decision;
   nothing was posted,
   commented or filed.

### Filed, 2026-12-19T18:11:10-05:00

The coordinating session read both final bodies and the fork commit (one file,
the account's noreply address as author and committer,
based on `development`)
and opened them from the `Aquaticat` account:

- Issue [ivpn/desktop-app#719](https://github.com/ivpn/desktop-app/issues/719),
  titled "Split tunnel (Linux,
  inverse):
  IPv6 rules are built without an interface when the IPv6 default route arrives after startup".
- Pull request [ivpn/desktop-app#720](https://github.com/ivpn/desktop-app/pull/720),
  opened as a draft with "Issue number:
  Fixes #719" in place of the sentence naming the issue,
  and marked ready for review at 18:17 after five minutes in which only Copilot answered,
  saying it could not review for lack of quota.

Each body was posted with one line per paragraph and list item,
joined from the files beside this record,
whose first heading became the title.
A maintainer's reply is the owner's to answer.

### Draft issue, do not file as-is

The final issue body for filing is
[`ivpn-3-15-split-tunnel-rules-built-before-an-ipv6-route-send-ipv6-out-with-the-tunnels-source.filing-issue.md`](ivpn-3-15-split-tunnel-rules-built-before-an-ipv6-route-send-ipv6-out-with-the-tunnels-source.filing-issue.md),
and the final pull request body is
[`ivpn-3-15-split-tunnel-rules-built-before-an-ipv6-route-send-ipv6-out-with-the-tunnels-source.filing-pull-request.md`](ivpn-3-15-split-tunnel-rules-built-before-an-ipv6-route-send-ipv6-out-with-the-tunnels-source.filing-pull-request.md).
This earlier draft is kept as the 2026-12-19 readiness snapshot;
its placeholders are resolved in the final files.
Nothing in this record was posted,
commented or filed.

~~~md
# Split tunnel (Linux, inverse): IPv6 rules are built without an interface when the IPv6 default route arrives after startup

## Describe your environment

* Device: a laptop on Wi-Fi, NetworkManager, Arch-based distribution
* OS name and version: ____ (the reporter's, to fill)
* IVPN app version: 3.15.15 (daemon and UI, from the distribution's package)

Split tunnel enabled in inverse mode, `No-VPN connectivity : Not allowed`, firewall off.

## Describe the problem

### Steps to reproduce:

1. Boot or reconnect the machine while IPv6 has no default route yet. Here NetworkManager's router solicitations failed with `Address family not supported by proto` and DHCPv6 only set the default route nine minutes after the IVPN client had started.
2. Let the IVPN client start with split tunnel already enabled in inverse mode, then let the IPv6 default route appear.
3. Run any IPv6 connection from a program outside the split tunnel group.

### Observed Results:

Every IPv6 connection fails, from applications and from containers, while IPv4 is fine. The IPv6 masquerade rule names an interface that does not exist, and the word there is the value of the script's `block` variable rather than a constant: this run wrote `-o 1` because the VPN was not connected, and a connected client writes `-o 0`.

```text
-A IVPN_ST_POSTROUTING -o 1 -m cgroup ! --cgroup 1230393422 -j MASQUERADE
```

The IPv6 filter chains `IVPN_ST_OUTPUT` and `IVPN_ST_INPUT` hold no `-m cgroup --cgroup 1230393422 -j DROP` rule, while their IPv4 twins hold one each. `ip -6 rule show` also lacks the `fwmark 0xca6c lookup ivpn-exclude-tbl` rule its IPv4 twin has.

### Expected Results:

With an IPv6 default route present the rules should be the ones `start` writes on a machine that had IPv6 at startup: `-o <link>` in the masquerade rule, the two block rules, and the IPv6 policy rule. With no IPv6 route at startup, IPv6 for programs outside the group should be dropped rather than sent out with the tunnel's source address.

### Relevant Code:

`daemon/References/Linux/etc/splittun.sh` at `f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54` (the file is byte for byte the same on releases `v3.15.15` and `v3.16.1`, tag `v3.17.1`, `development`, `QA/v3.15.15`, `QA/v3.16.1`, `QA/v3.17.0` and `QA/v3.17.1`), line 387:

```sh
        init_iptables  ${_bin_ip6tables} ${_def_interface_nameIPv6} ${block}
```

With `${_def_interface_nameIPv6}` empty, that call passes two words where the function reads three, so `def_inf_name` becomes the value of `block` and `inverse_block` becomes empty:

```sh
    init_iptables  ${_bin_iptables} ${_def_interface_name} ${_is_inversed_blocked}
    if [ -f /proc/net/if_inet6 ]; then
        block=0
        if [ ! ${_is_inversed_blocked} -eq 0 ] || [ ! ${_is_inversed_blocked_ipv6} -eq 0 ]; then 
            block=1
        fi
        init_iptables  ${_bin_ip6tables} ${_def_interface_nameIPv6} ${block}
    fi
```

The masquerade rule is then written with that number where the interface should be, the `else` branch that blocks the group's traffic is skipped, and `[ ${inverse_block} -eq 1 ]` at line 241 fails with `[: -eq: unary operator expected`.

Nothing repairs this later: `start` is the only place the IPv6 rules are written, and `update-routes` runs on every network change but only replaces routes (`splittun.sh`, `updateRoutes`, and `daemon/splittun/splittun_linux.go` where it calls `update-routes`). The IPv6 mark rule is additionally inside the block that creates the routing table, so it is not added once the table row exists.

## Reproduction

No root, no network and no iptables needed. Save `splittun.sh` from this commit beside this snippet, then run `bash repro.sh`. The `iptables` and `ip6tables` on `PATH` are printers that show the arguments the script passes; nothing is changed.

```sh
mkdir --parents st-bin
printf '%s\n' '#!/bin/sh' 'printf "%s\n" "$*"' > st-bin/iptables
chmod 755 st-bin/iptables
cp st-bin/iptables st-bin/ip6tables
for interface6 in "" "example0"; do
  echo "=== what \`ip -6 route\` reported at startup: '${interface6:-no IPv6 default route}'"
  PATH="$PWD/st-bin:$PATH" interface6="$interface6" bash -c '
    set -- status
    . ./splittun.sh
    _is_inversed=1
    _is_inversed_blocked=1
    _def_interface_name=example0
    _def_interface_nameIPv6="${interface6}"
    init_iptables ip6tables ${_def_interface_nameIPv6} 1
  ' 2>&1 | grep --extended-regexp 'POSTROUTING -t nat .*MASQUERADE|cgroup --cgroup 0x4956504e -j DROP|unary operator'
done
```

Output on the `v3.15.15` and `v3.16.1` file:

```text
=== what `ip -6 route` reported at startup: 'no IPv6 default route'
-w 2 -I IVPN_ST_POSTROUTING -t nat -m cgroup ! --cgroup 0x4956504e -o 1 -j MASQUERADE
./splittun.sh: line 241: [: -eq: unary operator expected
=== what `ip -6 route` reported at startup: 'example0'
-w 2 -I IVPN_ST_POSTROUTING -t nat -m cgroup ! --cgroup 0x4956504e -o example0 -j MASQUERADE
-w 2 -I IVPN_ST_OUTPUT -m cgroup --cgroup 0x4956504e -j DROP
-w 2 -I IVPN_ST_INPUT -m cgroup --cgroup 0x4956504e -j DROP
```

## Suggested fix

Four changes in `daemon/References/Linux/etc/splittun.sh`, all in the same file:

1. Line 387 (and line 381 for symmetry): quote every word, so an empty interface arrives as an empty word. With the words kept in place the `else` branch at lines 225-230 does what its comment says.
2. The IPv6 block flag is computed in one place (`inverseBlockFlag`) instead of inline, because a second caller needs it.
3. `backup` writes `_is_inversed`, `_is_inversed_blocked` and `_is_inversed_blocked_ipv6` into the backup folder that already holds `def_interface`, and a restore function reads them, because `update-routes` is a separate process and is passed no flags.
4. A new `updateIPv6Rules`, called at the end of the `update-routes` branch, adds the IPv6 mark rule when the table exists and it is missing, and rebuilds the IPv6 chains when the nat chain's first rule does not name the current IPv6 interface. When it does name it, the function writes nothing, so repeated `update-routes` calls are free and no leak window opens.

A patch with exactly that, verified against the reproduction in section `Reproduction` (red before, green after, and the IPv6 chains it writes for a route at startup match what the shipped script writes on a machine that had IPv6 from the start), is available and can be attached or opened as a pull request if you want one.
~~~

## State of this record

Written by an agent on 2026-11-29;
re-checked on 2026-12-19.
Unapproved and non-final:
the owner declares completion.

What was done and checked:

- the source trace in section `Root cause`,
  every claim against the file at `f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54`;
- a harness that needs no root and no network,
  whose unchanged-script output equals the two IPv6 chain readings the session took on the host;
- a prototype patch,
  red before and green after,
  saved beside this record;
- the duplicate,
  work-in-progress and trust-system searches,
  with their queries and dates,
  on 2026-11-29 and again on 2026-12-19;
- every link opened in `agent-browser`,
  each in a browser session of its own,
  with the rows the fragment names found on the page and their text read back
  (the existing citations on 2026-11-29,
  and the new [#718][issue-718] link on 2026-12-19);
- a two-arm reproduction,
  run as written on `v3.15.15`,
  `v3.16.1` and tag `v3.17.1`,
  that an upstream reader can use without any of this repository;
- on 2026-12-19 the prototype patch applied to the `v3.16.1` file and the harness failed
  5 checks before and passed all 11 after;
- on 2026-12-19 the interface names in the host evidence and prose were masked as
  `<wireless link>` and `<tunnel link>`,
  and the draft's Observed Results sentence was restored;
- on 2026-12-19 the private reproduction repository
  [`ivpn-split-tunnel-ipv6-rules-before-route-reproduction`][repro-repo]
  was created and pushed,
  two CI runs failed on its asserting step,
  and its files,
  commit and author line were read;
- on 2026-12-19 the owner answered "File,
  account name only";
  the fork branch `bugfix/splittun-ipv6-rules-when-route-is-late`,
  commit `8fc5cf196ed67ae5f322b654831eab5dfc13252f`,
  and the two final filing bodies were prepared,
  and the duplicate,
  work-in-progress and trust searches were re-run on the day.

What is open:

- the cause of the late IPv6 route;
- a run against real `ip6tables`,
  on a machine where that is allowed;
- the coordinating session opens the prepared issue and pull request;
  nothing was opened,
  posted or commented on the upstream tracker here;
- the issue number is not known until the issue is opened,
  so the PR body names the issue opened with it instead of a number;
- the two open questions of `package/firewall/ivpn-ipv6-rule-repair`
  in `doc/handover/questions-for-the-owner.md`,
  waiting off the priority path.

[repro-repo]: https://github.com/Aquaticat/ivpn-split-tunnel-ipv6-rules-before-route-reproduction
[run-1]: https://github.com/Aquaticat/ivpn-split-tunnel-ipv6-rules-before-route-reproduction/actions/runs/50545727338
[run-2]: https://github.com/Aquaticat/ivpn-split-tunnel-ipv6-rules-before-route-reproduction/actions/runs/50545775785
[issue-272]: https://github.com/ivpn/desktop-app/issues/272
[issue-447]: https://github.com/ivpn/desktop-app/issues/447
[issue-93]: https://github.com/ivpn/desktop-app/issues/93
[issue-313]: https://github.com/ivpn/desktop-app/issues/313
[issue-344]: https://github.com/ivpn/desktop-app/issues/344
[issue-718]: https://github.com/ivpn/desktop-app/issues/718
[pr-621]: https://github.com/ivpn/desktop-app/pull/621


[src-splittun-linux-enable]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/splittun/splittun_linux.go#L394-L408
[src-splittun-linux-netlink]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/splittun/splittun_linux.go#L117-L128
[src-shell-exec]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/shell/exec.go#L218
[src-splittun-detect]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L152-L166
[src-splittun-init-iptables]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L182-L193
[src-splittun-chain-create]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L200-L205
[src-splittun-rules]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L208-L232
[src-splittun-block]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L239-L245
[src-splittun-portmaster]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L261-L263
[src-splittun-warn]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L318-L327
[src-splittun-calls]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L379-L388
[src-splittun-table]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L393-L403
[src-splittun-updateroutes]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L447-L461
[src-splittun-parseargs]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L740-L760
[src-splittun-dispatch]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L798-L806
[src-service-apply]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/service/service.go#L1216-L1283
[src-cli-splittun]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/cli/commands/splittun.go#L296-L312
[src-contributing]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/.github/CONTRIBUTING.md
[src-bug-template]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/.github/ISSUE_TEMPLATE/1-bug-report.md
[src-stale]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/.github/workflows/stale.yml
[src-cla]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/CLA.md
[src-code-of-conduct]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/CODE_OF_CONDUCT.md
