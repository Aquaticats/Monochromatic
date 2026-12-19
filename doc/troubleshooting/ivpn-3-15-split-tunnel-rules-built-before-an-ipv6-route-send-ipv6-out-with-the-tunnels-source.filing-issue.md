# Bug report

## Describe your environment

* Device:
  laptop on Wi-Fi with NetworkManager
* OS name and version:
  CachyOS Linux,
  rolling
* IVPN app version:
  3.15.15 (daemon and UI,
  from the distribution's package)

Split tunnel is enabled in inverse mode,
`No-VPN connectivity : Not allowed`,
and the IVPN firewall is off.

## Describe the problem

### Steps to reproduce

1.  Boot or reconnect the machine while IPv6 has no default route yet.
    Here NetworkManager's router solicitations failed with `Address family not supported by proto`,
    and DHCPv6 only set the default route nine minutes after the IVPN client had started.
2.  Let the IVPN client start with split tunnel already enabled in inverse mode,
    then let the IPv6 default route appear.
3.  Run any IPv6 connection from a program outside the split tunnel group.

### Observed Results

Every IPv6 connection fails,
from applications and from containers,
while IPv4 is fine.
The IPv6 masquerade rule names an interface that does not exist,
and the word there is the value of the script's `block` variable rather than a constant:
the affected client wrote `-o 1` because the VPN was not connected,
and a connected client writes `-o 0`.

```text
-A IVPN_ST_POSTROUTING -o 1 -m cgroup ! --cgroup 1230393422 -j MASQUERADE
```

The IPv6 filter chains,
`IVPN_ST_OUTPUT` and `IVPN_ST_INPUT`,
hold no `-m cgroup --cgroup 1230393422 -j DROP` rule,
while their IPv4 twins hold one each.
`ip -6 rule show` also lacks the `fwmark 0xca6c lookup ivpn-exclude-tbl` rule,
which its IPv4 twin has.

### Expected Results

With an IPv6 default route present,
the rules should be the ones `start` writes on a machine that had IPv6 at startup:
`-o <link>` in the masquerade rule,
the two block rules,
and the IPv6 policy rule.
With no IPv6 route at startup,
IPv6 for programs outside the group should be dropped,
rather than sent out with the tunnel's source address.

### Relevant Code

The daemon passes no interface to `splittun.sh`,
and `shell.ExecAndGetOutput` reaches `exec.Command` with every argument kept as one word
([`daemon/splittun/splittun_linux.go:394-408`][src-linux-enable]).

`daemon/References/Linux/etc/splittun.sh` at `f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54`
(the same blob on releases `v3.15.15` and `v3.16.1`,
tag `v3.17.1`,
`development`,
`QA/v3.15.15`,
`QA/v3.16.1`,
`QA/v3.17.0` and `QA/v3.17.1`),
line 387 ([`splittun.sh:381-388`][src-splittun-call]):

```sh
        init_iptables  ${_bin_ip6tables} ${_def_interface_nameIPv6} ${block}
```

The script finds the default interface itself
([`splittun.sh:152-166`][src-splittun-detect]):
with no `default` line in `ip -6 route`,
`_def_interface_nameIPv6` stays empty.
With that variable empty,
the call above passes two words where `init_iptables` reads three
([`splittun.sh:182-193`][src-splittun-init-iptables]),
so `def_inf_name` becomes the value of `block`
and `inverse_block` becomes empty.

The masquerade rule is then written with that number where the interface should be,
and the `else` branch that blocks the group's traffic is skipped
([`splittun.sh:208-232`][src-splittun-rules]):

```sh
    if [ ! -z ${def_inf_name} ]; then
        ${bin_iptables} -w ${_iptables_locktime} -I ${POSTROUTING_nat} -m cgroup ${inverseOption} --cgroup ${_cgroup_classid} -o ${def_inf_name} -j MASQUERADE
    fi
```

The two block rules hang on a test whose left side is now empty
([`splittun.sh:239-245`][src-splittun-block]),
and the shell prints `[: -eq: unary operator expected` at line 241:

```sh
        if [ ${inverse_block} -eq 1 ]; then
            ${bin_iptables} -w ${_iptables_locktime} -I ${OUTPUT} -m cgroup --cgroup ${_cgroup_classid} -j DROP
            ${bin_iptables} -w ${_iptables_locktime} -I ${INPUT}  -m cgroup --cgroup ${_cgroup_classid} -j DROP
        fi
```

The IPv6 fwmark rule is written only while `init` creates the routing table
([`splittun.sh:393-404`][src-splittun-table]),
so it is also skipped when the gateway is missing,
and the table row now exists for later runs.

Nothing repairs this later.
The daemon calls `update-routes` on network changes
([`splittun_linux.go:117-128`][src-linux-netlink]),
but `updateRoutes` only replaces routes
([`splittun.sh:447-461`][src-splittun-updateroutes]),
and never rewrites a firewall rule.
Its process is also passed no flags,
so a direct rebuild from there would lack the saved inverse settings.

## Reproduction

No root,
no network and no iptables needed.
Save `splittun.sh` from this commit beside this snippet,
then run `bash repro.sh`.
The `iptables` and `ip6tables` on `PATH` are printers that show the arguments the script passes;
nothing is changed.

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

A minimal repository with a pinned script checksum and a CI workflow is at
[`Aquaticat/ivpn-split-tunnel-ipv6-rules-before-route-reproduction`][repro-repo].
Both runs fail on the asserting step with every setup step green:
[run 50545727338][run-1] and [run 50545775785][run-2].

## Suggested fix

Four changes in `daemon/References/Linux/etc/splittun.sh`,
all in the same file:

1.  Line 387 (and line 381 for symmetry):
    quote every word,
    so an empty interface arrives as an empty word.
    With the words kept in place,
    the `else` branch at lines 225-230 does what its comment says.
2.  The IPv6 block flag is computed in one place (`inverseBlockFlag`) instead of inline,
    because a second caller needs it.
3.  `backup` writes three inverse flags into the backup folder that already holds `def_interface`,
    namely `_is_inversed`,
    `_is_inversed_blocked` and `_is_inversed_blocked_ipv6`,
    and a restore function reads them,
    because `update-routes` is a separate process and is passed no flags.
4.  A new `updateIPv6Rules`,
    called at the end of the `update-routes` branch,
    adds the IPv6 mark rule when the table exists and it is missing,
    and rebuilds the IPv6 chains when the nat chain's first rule does not name the current IPv6 interface.
    When it does name it,
    the function writes nothing,
    so repeated `update-routes` calls are free and no leak window opens.

A pull request with that prototype fix is opened together with this issue,
from [`Aquaticat/desktop-app`][fork-branch],
commit [`8fc5cf1`][fork-commit].

## AI assistance disclosure

This issue and the accompanying pull request were prepared by an AI coding agent (Pi)
operating the GitHub account `Aquaticat`,
under that account owner's direction
and with the owner's approval to file under the account name only.
No real name is included.

Checked by the preparing agent:
the source trace against the commit above,
the harness (5 failures against the unchanged script and 0 failures against the patched script),
`bash -n` on the patched script,
and the two-arm reproduction above.
Checked by the coordinating session for the account owner:
the public reproduction repository's files,
commit and author/committer lines were read before it was made public,
and the owner approved filing,
the account name and the OS field.
The reproduction repository's two CI runs failed on the asserting step.

Not checked:
real `ip6tables`
(the harness uses stand-ins for `iptables`,
`ip6tables` and `ip`,
and no host firewall or VPN was changed),
and the full upstream Linux package build
(its build dependencies were not installed here).

[src-linux-enable]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/splittun/splittun_linux.go#L394-L408
[src-linux-netlink]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/splittun/splittun_linux.go#L117-L128
[src-splittun-call]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L381-L388
[src-splittun-detect]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L152-L166
[src-splittun-init-iptables]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L182-L193
[src-splittun-rules]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L208-L232
[src-splittun-block]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L239-L245
[src-splittun-table]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L393-L404
[src-splittun-updateroutes]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L447-L461
[repro-repo]: https://github.com/Aquaticat/ivpn-split-tunnel-ipv6-rules-before-route-reproduction
[run-1]: https://github.com/Aquaticat/ivpn-split-tunnel-ipv6-rules-before-route-reproduction/actions/runs/50545727338
[run-2]: https://github.com/Aquaticat/ivpn-split-tunnel-ipv6-rules-before-route-reproduction/actions/runs/50545775785
[fork-branch]: https://github.com/Aquaticat/desktop-app/tree/bugfix/splittun-ipv6-rules-when-route-is-late
[fork-commit]: https://github.com/Aquaticat/desktop-app/commit/8fc5cf196ed67ae5f322b654831eab5dfc13252f
