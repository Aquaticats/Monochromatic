# GitHub's own hosts stop answering through the VPN's WireGuard link for nine minutes while other sites answer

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
What was measured rules out this machine:

- the route to GitHub's address leaves by a link of kind `wireguard`,
  the same link the route to `example.com` leaves by,
  and `example.com` answered;
- connection tracking held 115 entries of 262,144;
- `nft list ruleset` holds no rule that names an address in GitHub's ranges;
- `/var/log/opensnitchd.log` held 146 lines,
  82 of them `Added new rule` and none of those a deny,
  and its newest line was about four hours old.

So the packets were lost beyond the tunnel's far end:
between the VPN's exit and GitHub's network,
or at GitHub's edge for that exit address.
Which of the two was not measured.
A `tracepath` to GitHub's address was started,
and it was ended with its command before the session read a line of it,
so where the path stops is not known.

## Verification

The checks that tell this state from a firewall rule or a full machine.
None prints an address.

```sh
# doc/troubleshooting/github-hosts-do-not-answer-through-the-vpn-link-while-other-sites-do.md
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
# doc/troubleshooting/github-hosts-do-not-answer-through-the-vpn-link-while-other-sites-do.md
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

## Upstream filing decision

Nothing is filed.
The first constraint of the filing check asks whether the fault is upstream's,
and it does not hold:
the place the packets were lost was not found,
so no tool or service is shown to be at fault.
If it happens again,
the first thing to measure is where the path stops,
with a trace that has a bound of its own and whose output is read as it comes.
