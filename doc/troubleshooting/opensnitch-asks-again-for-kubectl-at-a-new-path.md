# OpenSnitch asked again for kubectl at a new path

At 2026-12-14T02:04:29+00:00,
the OVHcloud API said the cluster was ready while `kubectl` timed out waiting for response headers.
The local OpenSnitch log recorded seven denials for the process between 2026-12-14T01:00:52+00:00 and 2026-12-14T02:03:57+00:00.
An unanswered prompt can do this.
Check `/var/log/opensnitchd.log` for the actual path before asking someone to change the cluster.

## What changed on the workstation

The two Kubernetes clients shared a device number and inode.
The existing OpenSnitch allow rule matched the first path only.
The second was a hard link in another private work folder.

- The rule from 2026-12-13T23:44:46+00:00 covered `~/temp/agent/git-startup-20261213T2343Z/bin/kubectl`.
- The new rule covers `~/temp/agent/zfs-add-timing-20261214T0100Z/bin/kubectl`.
- The client SHA-256 was `8f92535a14b567adbda5b48f8192105ad42f53027d9b5f9edb869451809917e6`.

At 2026-12-14T02:08:22+00:00 OpenSnitch reloaded the permanent allowance in `/etc/opensnitchd/rules/allow-always-simple-home-user-temp-agent-zfs-add-timing-20261214t0100z-bin-kubectl.json`.
The match is case sensitive and has no precedence over a deny.
It grants network access to programs running at this exact path.
The checksum records what ran at the time.
OpenSnitch does not require that checksum when it matches this rule.

The same invocation then returned Kubernetes `v1.36.6`.
The checks at 2026-12-14T02:08:41+00:00 counted zero worker nodes and zero persistent volume claims.
No cluster change was needed.

## Both rules are gone

Both work folders were deleted after the measurements,
so neither rule matched anything any more.
On 2026-12-31 the owner asked for stray OpenSnitch rules to be removed,
and both went with the rest.
The installed file for `zfs-add-timing-20261214T0100Z` still matched its saved copy just before that.
See [which rules count as stray](opensnitch-1-8-auto-reject-blocks-toolchain-updates.md#stray-rules-removed-at-2026-12-31t131330-0500).

The saved copy and the command log stay in
`~/.local/state/monochromatic-dev/git-client-0.6.1-alpha.101-20261214T0201Z/`.
A `kubectl` in a new work folder asks again.
