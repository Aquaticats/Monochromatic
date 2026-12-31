# Programs outside the VPN reach the home network over IPv6

Decided by the owner on 2026-12-31 at about 04:03 -05:00,
in the question tool,
for [issue 7379](https://github.com/Aquaticats/Monochromatic/issues/7379).
The page was **written by Claude**.

## The answer

> Yes,
> build and install (Recommended)

- `package/firewall/ivpn-ipv6-rule-repair` also keeps the one routing rule in place that IVPN writes for IPv4 and not for IPv6,
  so that the networks of the house are looked up in the main table first.
  It takes the rule away when the split tunnel is off.
- Traffic to the internet keeps its path.
- Installing it needed one touch of the owner's key,
  given on 2026-12-31 at 05:13.
  `ssh -6` reached each of the two computers of the house in 0 of 6 calls before it and in 6 of 6 calls after it.
  The same touch deleted the 19 old copies of the Git program that only root could remove.

This widens the answer of 2026-11-29,
which covered two firewall chains and no policy rule.
[The cause in IVPN's source](../troubleshooting/ivpn-3-17-inverse-split-tunnel-sends-ipv6-of-the-local-network-to-the-router.md).
