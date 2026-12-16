# GitHub's own hosts stop answering for nine minutes while other sites answer

Written at 2026-12-02T02:24:43-05:00.
Unapproved and non-final:
written by the coordinating session from its own measurements,
with no second reader.

## Symptom

On 2026-12-02,
from about 02:13 to 02:21:59 local time,
every connection from this workstation to GitHub's own network timed out.
`gh` printed `Post "https://api.github.com/graphql": dial tcp <address>:443: i/o timeout` after 30 seconds,
three times in a row.
`git ls-remote --symref origin HEAD` over HTTPS did not return.
A plain TCP connect got no answer in 8 seconds on `github.com` ports 443 and 22,
on `api.github.com`,
on `codeload.github.com` and on `ssh.github.com`.
`curl` over IPv4 gave up at its 10-second connect bound.
Over IPv6 it ended at once with exit 6,
because `github.com` resolves to no IPv6 address.

In the same minutes other hosts answered:
`raw.githubusercontent.com` took a connection in 0.05 seconds,
and `example.com`,
`crates.io` and `registry.npmjs.org` answered in about 20 milliseconds over IPv4 and over IPv6.
GitHub's status page,
which another company hosts at `www.githubstatus.com`,
said "All Systems Operational" with no unresolved incident.

GitHub had answered until 02:12:43,
when a merge was pushed.
It answered again from 02:21:59:
three `gh api rate_limit` asks took 0.3 to 0.4 seconds each,
and a fetch took 0.4 seconds.

## Root cause

Not determined.
This page's first reading was wrong,
and it is kept here so that nobody derives it again
(corrected at 2026-12-02T03:35:58-05:00).
It said the packets were lost beyond the far end of the VPN's tunnel,
because `ip route get` named a link of kind `wireguard` for GitHub's address.
That lookup is for a packet with no mark.
The VPN client runs in its inverse split-tunnel mode,
which routes this shell's traffic by a mark and a table of its own:
a download measured at 2026-12-02T03:21:42-05:00 moved 17,325,612 bytes over the physical link and none over the tunnel link.
The tunnel itself had been down since 01:38:02 that night
([the VPN record](ivpn-3-15-waits-for-a-handshake-when-its-v2ray-server-answers-nothing.md)).
So the connections to GitHub went out directly,
through the home router and the provider.

What was measured still rules out this machine:

- connection tracking held 115 entries of 262,144;
- `nft list ruleset` holds no rule that names an address in GitHub's ranges;
- `/var/log/opensnitchd.log` held 146 lines,
  82 of them `Added new rule` and none of those a deny,
  and its newest line was about four hours old.

Where the packets were lost on the direct path was not measured.
A `tracepath` to GitHub's address was started,
and it was ended with its command before the session read a line of it.
The owner rebooted the home router later that night and said so at 2026-12-02T03:17:31-05:00,
and the rounds' model requests failed from about 03:00 to 03:18:18.
Whether the nine minutes at 02:13 were the same fault is not known.

## Verification

The checks that tell this state from a firewall rule or a full machine.
None prints an address.

```sh
# doc/troubleshooting/github-hosts-do-not-answer-for-nine-minutes-while-other-sites-do.md
for target in github.com/443 github.com/22 api.github.com/443 raw.githubusercontent.com/443 example.com/443; do
  timeout 8 bash -c "exec 3<>/dev/tcp/${target%/*}/${target#*/}" 2>/dev/null
  echo "${target}: exit $?"
done
cat /proc/sys/net/netfilter/nf_conntrack_count /proc/sys/net/netfilter/nf_conntrack_max
curl --silent --max-time 20 https://www.githubstatus.com/api/v2/status.json
```

The control is in the list:
`raw.githubusercontent.com` and `example.com` must connect,
or the fault is nearer than GitHub.

## What it did to this repository's tools

- The release dispatch `mise run //package/cargo-shadow/cli:release` sat at `git ls-remote --symref origin HEAD`
  for more than a minute,
  and the session ended it by hand before it dispatched anything.
- The starter of held batches sat in one Git call for about three minutes and then went on by itself:
  it logged a start at 02:18:15 and the round at 02:21:09.
- `gh issue edit` and `gh issue close` failed after 30 seconds each and were run again afterwards.
- Nothing was lost:
  commits stayed in the checkout and were pushed when GitHub answered.

## Verified workarounds

Waiting,
with one bounded wait on the condition:

```sh
# doc/troubleshooting/github-hosts-do-not-answer-for-nine-minutes-while-other-sites-do.md
timeout 3600 bash -c 'until timeout 8 bash -c "exec 3<>/dev/tcp/github.com/443" 2>/dev/null; do sleep 20; done'
```

It ended after about nine minutes.
What it gives up:
nothing is pushed,
fetched or merged until it ends.

## What does not work

- Retrying `gh` or `git fetch` in a loop:
  each try waits out its own timeout and tells nothing new.
- Reading GitHub's status page as proof that GitHub answers from here:
  it said all systems were operational throughout.
- Asking over IPv6:
  `github.com` has no IPv6 address.
- Reading `ip route get` to learn which link a program's traffic takes:
  under the VPN client's inverse split-tunnel mode the lookup without a mark names the tunnel,
  while the traffic leaves by the physical link.
  The byte counters of both links during one download tell it.

## Upstream filing decision

Nothing is filed.
The first constraint of the filing check asks whether the fault is upstream's,
and it does not hold:
the place the packets were lost was not found,
so no tool or service is shown to be at fault.
If it happens again,
the first thing to measure is where the path stops,
with a trace that has a bound of its own and whose output is read as it comes.
