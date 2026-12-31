# AppArmor profiles of `nft` 1.1.7 and `ip` 7.4.0: `Permission denied` on a rules file that root may read

Recorded from probes on this computer on 2026-12-31T15:36:06-05:00.
**Written by Claude**;
the owner has not reviewed it.

## Symptom

A program that runs as root writes a file and gives its path to `nft --file` or `ip -batch`.
Both stop,
although root may read the file:

```console
# this computer, in a separate user and network namespace
$ nft --file /var/tmp/nft-rules-probe-2026-12-31/rules.nft
internal:0:0-0: Error: Could not open file "/var/tmp/nft-rules-probe-2026-12-31/rules.nft": Permission denied
$ ip -4 -batch /var/tmp/nft-rules-probe-2026-12-31/routes.batch
Cannot open file "/var/tmp/nft-rules-probe-2026-12-31/routes.batch" for reading: Permission denied
```

`wg-quicker up` met this while its README was recorded in fish:
fish makes `~/.cache` private,
and `wg-quicker` kept its rules file there.

## Root cause

The profiles come from the `apparmor.d` collection.
The one for `nft` names the only files it may read as rules:

```apparmor
# /etc/apparmor.d/nft, installed on this computer on 2026-12-31
/etc/nftables.conf r,
/etc/nftables/{,**} r,
```

The one for `ip` has no rule for a batch file at all.
Neither profile grants `dac_read_search`,
which root needs for a file in a private folder of another account.

Neither program needs a file,
but standard input from Node is no way out for every `nft`.
Release 1.0.9 checks what `/dev/stdin` is before it reads,
and takes a regular file,
a named pipe or a terminal.
Node gives a child a socket,
which that release refuses.
Ubuntu 24.04 ships that release.
The check came with [commit `149b1c95`](https://git.netfilter.org/nftables/commit/?id=149b1c95)
and left standard input alone again from 1.1.0,
with [commit `477fd821`](https://git.netfilter.org/nftables/commit/?id=477fd821).
Rules given as an argument never pass that check.

`ip` opens a file only when the name is not `-`
([`lib/utils.c` lines 1815 to 1822](https://github.com/iproute2/iproute2/blob/dd6815bf8b7754c2199c7fd40186f7daa7ebbd2c/lib/utils.c#L1815-L1822)):

```c
// iproute2 lib/utils.c:1815-1816
if (name && strcmp(name, "-") != 0) {
	if (freopen(name, "r", stdin) == NULL) {
```

Comments in `wg-quicker` said that both need a seekable file as `/dev/stdin`,
which the standard input of a child of Node is not.
That was right for `nft` 1.0.9 and holds for `wg`,
which opens the path
([its own record](ubuntu-wg-apparmor-profile-denies-a-pipe.md)),
but `ip` never needed it.
The first version of this change gave `nft` the rules on standard input
after a test with 1.1.7 only,
and a rented Ubuntu 24.04 machine showed the refusal.

## Verification

Versions:
`nftables` 1.1.7 and `iproute2` 7.4.0,
started by Node in `unshare --user --map-root-user --net`,
so the firewall of the computer stays as it is.

Works:

- `nft '<rules>'` with the rules as one argument.
  A second run replaces the table,
  and an error still shows the line.
- `nft --file -` with the rules on standard input,
  with 1.1.7.
- `ip -4 -batch -` with the routes on standard input.

Fails:

- `nft --file <path>` for a path that the profile does not name.
- `ip -4 -batch <path>` for the same folder.
- `nft --file -` with 1.0.9 and `stdio: 'pipe'` of Node:
  `Error: Not a regular file: "/dev/stdin"`.

## Verified workarounds

- Give `nft` the rules as one argument,
  and `ip -batch` the routes on standard input.
  `wg-quicker` does this,
  and `rules-reach-nft-and-ip-without-a-file.unit.test.ts` keeps it so.
  Tradeoff:
  no file is left to look at after a failure,
  every account can read the rules in the process list while `nft` runs,
  and Linux limits the length of one argument.
  The rules hold addresses and no key,
  and the same test starts `nft` with the longest ones `wg-quicker` makes.
- Widen `/etc/apparmor.d/local/nft`,
  as [the tuning record](cachyos-apparmor-enforcement-workload-tuning.md) describes for this computer.
  Tradeoff:
  it helps one computer only,
  and lets `nft` read every home folder.

## What does not work

- A world-readable file in `/var/tmp`:
  the path is what the profile refuses,
  not the owner or the mode.
- Standard input from Node for `nft`,
  while Ubuntu 24.04 is in use.

## Upstream filing decision

Nothing to file:
the profiles restrict files on purpose,
and handing over a file from a home folder was our choice.
