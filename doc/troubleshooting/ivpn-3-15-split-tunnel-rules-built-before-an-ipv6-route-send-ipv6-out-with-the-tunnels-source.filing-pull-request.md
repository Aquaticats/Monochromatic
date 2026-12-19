# Fix Linux inverse split-tunnel IPv6 rules when the default route arrives late

## PR type
What kind of change does this PR introduce?

<!-- Please check the one that applies to this PR using "x". -->

- [x] Bugfix
- [ ] Feature
- [ ] Code style update
- [ ] Refactoring (no functional changes,
      no api changes)
- [ ] Build related changes
- [ ] Documentation content changes
- [ ] Other... Please describe:

## PR checklist

Please check if your PR fulfills the following requirements:

- [x] I have read the CONTRIBUTING.md doc
- [x] The Git workflow follows our guidelines:
      CONTRIBUTING.md#git
- [ ] I have added necessary documentation (if appropriate)

## What is the current behavior?

Issue number:
the issue opened together by the same account with this pull request
(not closed on merge).

On Linux in inverse split-tunnel mode,
if the IPv6 default route is absent when `start` runs,
`init` passes an empty `_def_interface_nameIPv6` unquoted to `init_iptables`
([`splittun.sh:381-388`][upstream-call]).
The next argument shifts into the interface parameter,
so the IPv6 masquerade rule names the value of `block` (`-o 1` or `-o 0`),
the `else` branch that drops the split-tunnel group is skipped,
and `[ ${inverse_block} -eq 1 ]` fails
([`splittun.sh:208-232`][upstream-rules],
[`splittun.sh:239-245`][upstream-block]).
The IPv6 policy rule is also only added while the routing table is first created
([`splittun.sh:393-404`][upstream-table]),
and `update-routes` only replaces routes and never repairs the chains
([`splittun.sh:447-461`][upstream-updateroutes]).

## What is the new behavior?

All changes are in `daemon/References/Linux/etc/splittun.sh` on branch
`bugfix/splittun-ipv6-rules-when-route-is-late` of [`Aquaticat/desktop-app`][fork-branch],
commit [`8fc5cf1`][fork-commit]:

- Both `init_iptables` calls quote every argument,
  so an empty interface arrives as an empty word
  and the existing no-interface branch runs when IPv6 has no default route
  ([`splittun.sh:381-386`][fork-call]).
- The IPv6 block flag comes from `inverseBlockFlag`,
  shared by `start` and the repair path.
- `backup` saves `_is_inversed`,
  `_is_inversed_blocked` and `_is_inversed_blocked_ipv6`,
  and `restoreInverseFlags` reads them
  ([`splittun.sh:584-588`][fork-backup]),
  because `update-routes` is a separate process that receives no flags.
- `updateIPv6Rules` adds the missing IPv6 policy rule when the routing table already exists
  and rebuilds the IPv6 chains once when the nat chain's first rule does not name the current IPv6 interface
  ([`splittun.sh:462-512`][fork-repair]).
  It is called at the end of the `update-routes` branch
  ([`splittun.sh:855-859`][fork-dispatch]).
  When the rule already names the interface it writes nothing,
  so repeated `update-routes` calls do nothing.

## Does this PR introduce a breaking change?

- [ ] Yes
- [x] No

## Other information

The branch is based on `development` at `e9f49b8e0b3f8e77c71f06214454b5d17af52808`
and changes one file.

Verification in a throwaway folder and a throwaway mount namespace:

- `bash -n daemon/References/Linux/etc/splittun.sh` passes.
- A harness with stand-ins for `iptables`,
  `ip6tables` and `ip`
  (no root,
  no network,
  no host firewall or VPN change),
  fails 5 of 11 checks against the unchanged script
  and passes all 11 against the patched script.
  It covers `start` with and without an IPv6 default route,
  with and without `-inverse_block`,
  and a route that arrives later followed by two `update-routes` calls.
- The two-arm reproduction in the issue reproduces the quoted output on the unpatched file;
  it calls `init_iptables` directly,
  so it documents the call-site cause rather than the full-script fix.
- The full upstream Linux package build was not run here because its build dependencies were not installed;
  the change is confined to the shell script.

I read `CONTRIBUTING.md`;
it asks contributors to ask first before a significant pull request.
This one-file bugfix is submitted together with the bug report at the account owner's direction,
with the disclosure below.

## AI assistance disclosure

This pull request and the accompanying issue were prepared by an AI coding agent (Pi)
operating the GitHub account `Aquaticat`,
under that account owner's direction
and with the owner's approval to file under the account name only.
No real name is included.

Checked by the preparing agent:
the source trace,
the harness runs (5 failures before,
0 after),
`bash -n`,
and the two-arm reproduction.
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
and the full upstream Linux package build.

[upstream-call]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L381-L388
[upstream-rules]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L208-L232
[upstream-block]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L239-L245
[upstream-table]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L393-L404
[upstream-updateroutes]: https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/References/Linux/etc/splittun.sh#L447-L461
[fork-branch]: https://github.com/Aquaticat/desktop-app/tree/bugfix/splittun-ipv6-rules-when-route-is-late
[fork-commit]: https://github.com/Aquaticat/desktop-app/commit/8fc5cf196ed67ae5f322b654831eab5dfc13252f
[fork-call]: https://github.com/Aquaticat/desktop-app/blob/8fc5cf196ed67ae5f322b654831eab5dfc13252f/daemon/References/Linux/etc/splittun.sh#L381-L386
[fork-backup]: https://github.com/Aquaticat/desktop-app/blob/8fc5cf196ed67ae5f322b654831eab5dfc13252f/daemon/References/Linux/etc/splittun.sh#L584-L588
[fork-repair]: https://github.com/Aquaticat/desktop-app/blob/8fc5cf196ed67ae5f322b654831eab5dfc13252f/daemon/References/Linux/etc/splittun.sh#L462-L512
[fork-dispatch]: https://github.com/Aquaticat/desktop-app/blob/8fc5cf196ed67ae5f322b654831eab5dfc13252f/daemon/References/Linux/etc/splittun.sh#L855-L859
