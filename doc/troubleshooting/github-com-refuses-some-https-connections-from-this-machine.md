# github.com refuses some HTTPS connections from this machine: Git 2.56.1 and curl get "Could not connect to server" while api.github.com answers

Written at 2026-12-18T15:16:20-05:00 by the Pi round on branch
`docs/github-refuses-connections-through-the-vpn-tunnel-record`.
Unapproved and non-final;
written from the coordinating session's measurements of 2026-12-18
and the commit service's user journal;
no second reader.
Every address,
VPN server name and host or interface name is left out.

## Symptom

On 2026-12-18,
from 14:49:34 local time,
the commit service's pushes to GitHub began failing with:

```text
# doc/troubleshooting/github-com-refuses-some-https-connections-from-this-machine.md
fatal: unable to access 'https://github.com/...': Failed to connect to github.com:443 after N ms: Could not connect to server
```

The journal records N from 30 to 45,
also `Recv failure: Connection reset by peer`,
and once `Unexpected TLS EOF`.

`GIT_TRACE_CURL` showed curl's own failure at the connect step:

```text
# doc/troubleshooting/github-com-refuses-some-https-connections-from-this-machine.md
connect to <address> port 443 ... failed: Connection refused
```

curl failed too:
1 of 6 tries of `https://github.com/<repo>.git/info/refs` failed.
In ten tries one second apart at 15:05,
`github.com` refused 4,
while `api.github.com` and `codeload.github.com` refused none.
GitHub's status page said all systems were operational throughout.

The first-try `outcome=done` push lines stop at 14:55:19
and resume at 15:05:52.
Retried pushes did land during that span,
as section "Verification" records.

## Root cause

The refusal is on the path from this machine to `github.com` on port 443,
not in Git's URL handling and not in OpenSnitch.
Which end of that path refuses or resets the connection is not known:

- GitHub's `github.com` front end may be refusing or resetting the connection;
- or the network between this machine and GitHub may be doing so.

Nothing read here separates those two,
and GitHub's service is closed source.
Why `api.github.com` and `codeload.github.com` answered in the same probes is also not known.

### Git and curl

Git 2.56.1,
shadowed by `monochromatic-git-policy-cli` `0.6.1-alpha.114`,
uses curl to open the connection.
`GIT_TRACE_CURL` recorded curl's `connect to <address> port 443 ... failed: Connection refused`,
and the commit service's journal recorded

```text
# doc/troubleshooting/github-com-refuses-some-https-connections-from-this-machine.md
fatal: unable to access 'https://github.com/...': Failed to connect to github.com:443 after 30 ms: Could not connect to server
```

Git does not retry this itself.
The installed Git 2.56.1 `man git-config` says of `http.maxRetries`:

```text
# man git-config (git 2.56.1), http.maxRetries
Maximum number of times to retry after receiving HTTP 429 (Too Many Requests) responses. Set to 0 (the default) to disable retries.
```

So the retry of a refused or reset connection has to come from the caller,
not from Git's `http.maxRetries`.

### OpenSnitch judged these connections allow

OpenSnitch's debug log,
from 15:04:06 to 15:04:13 local time (20:04:06 to 20:04:13 in the log's UTC clock),
holds three `git-remote-http` connections to `github.com:443`,
each judged `allow` under the rule `allow-git-https-transport`:

```text
# doc/troubleshooting/github-com-refuses-some-https-connections-from-this-machine.md
[2026-12-18 20:04:09]  DBG  ✔ /usr/lib/git-core/git-remote-http -> 51884:<v4> => github.com (<v4>):443, mark: ca6c (allow-git-https-transport)
[2026-12-18 20:04:10]  DBG  ✔ /usr/lib/git-core/git-remote-http -> 35188:<v4> => github.com (<v4>):443, mark: ca6c (allow-git-https-transport)
[2026-12-18 20:04:10]  DBG  ✔ /usr/lib/git-core/git-remote-http -> 35190:<v4> => github.com (<v4>):443, mark: ca6c (allow-git-https-transport)
```

Two of those three calls still failed with `Failed to connect to github.com:443 ... Could not connect to server`.
The daemon's restart at 15:04:19 changed nothing:
the next two tries were refused.
So OpenSnitch is not what refuses these connections.

The reject rule `reject-git` on `/usr/bin/git` still exists,
and the owner kept it on 2026-11-30 while installing an allow rule that sorts before it
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The reject rule on Git,
a round on OpenSnitch,
and restarts of its daemon").
The debug log shows these connections matched `allow-git-https-transport`,
not `reject-git`.

### The path does not go through the VPN tunnel

The VPN client runs in inverse split-tunnel mode.
Only the programs in its group (one browser) use the tunnel.
Every other program's packets carry `fwmark 0xca6c`,
and the policy rule for that mark sends them out the physical link.
All three captured Git connections carried `mark: ca6c`,
and `ip route get <github address> mark 0xca6c` answered the physical link.

The earlier reading,
that all traffic to GitHub leaves through the VPN tunnel,
was wrong:
it came from `ip route get` without the mark,
which names the tunnel instead of the physical link.
Git,
curl and the commit service reach `github.com` directly,
outside the tunnel.
The refusals therefore come on the direct path,
between this machine and GitHub's `github.com` front end.
The tunnel and its split tunnel are not to be changed for this fault.

### The commit service's connection rate around 14:49

The user journal of the commit service
(`journalctl --user --identifier=monochromatic-git-policy-cli-service`,
14:44 to 14:56) holds these counts per minute.
`push tries` counts first tries and retries logged as `pushed branch=`,
`push will be tried again` with `next_try` at least 3,
and `landed on try`;
`ls-remote` counts landing lines that carry a `git ls-remote` query;
`fetch lines` counts `git fetch` entries.

- 14:44:
  2 push tries,
  2 done,
  0 refused,
  1 ls-remote,
  0 fetch lines.
- 14:45:
  none.
- 14:46:
  3 push tries,
  3 done,
  0 refused,
  2 ls-remote,
  0 fetch lines.
- 14:47:
  1 push try,
  1 done,
  0 refused,
  0 ls-remote,
  0 fetch lines.
- 14:48:
  2 push tries,
  2 done,
  0 refused,
  1 ls-remote,
  0 fetch lines.
- 14:49:
  6 push tries,
  4 first-try done,
  1 retry done,
  1 refused,
  1 ls-remote,
  0 fetch lines.
- 14:50:
  3 push tries,
  3 done,
  0 refused,
  1 ls-remote,
  0 fetch lines.
- 14:51:
  9 push tries,
  9 done,
  0 refused,
  2 ls-remote,
  0 fetch lines.
- 14:52:
  2 push tries,
  2 done,
  0 refused,
  0 ls-remote,
  0 fetch lines.
- 14:53:
  5 push tries,
  5 done,
  0 refused,
  3 ls-remote,
  0 fetch lines.
- 14:54:
  4 push tries,
  4 done,
  0 refused,
  3 ls-remote,
  0 fetch lines.
- 14:55:
  2 push tries,
  2 done,
  0 refused,
  2 ls-remote,
  0 fetch lines.
- 14:56:
  6 push tries,
  1 done,
  5 refused,
  2 ls-remote,
  0 fetch lines.

On 2026-12-18 the journal holds no `git fetch` entry between 00:00 and 15:15 except one at 14:21:41.
The rate around 14:49 is therefore small and does not peak there:
the busiest minute in the span is 14:51 with 9 push tries and no refusal,
while 14:49 has 6 tries and one refusal,
and the first refused push is at 14:49:34,
right after four pushes that ended `done` in that minute.
The commit service's pushed connection count alone does not show a burst that explains the refusals.
Whether a rate seen at GitHub,
from this machine's other programs or its NAT source,
plays a part is still not known,
and these journal counts cover only the commit service.

## Verification

Versions under test:
Git 2.56.1,
shadowed by `monochromatic-git-policy-cli` `0.6.1-alpha.114`;
curl 8.24.0;
the installed OpenSnitch package `opensnitch-git` `1.8.0.r224.a1353848-1`.

The observation is the recorded session of 2026-12-18,
not a new network probe:
this writing round sent no new connections to GitHub.

The failing catalog,
as recorded:

- Commit service pushes to `https://github.com/<owner>/<repo>/`
  ending `Failed to connect to github.com:443 after N ms: Could not connect to server`,
  with N from 30 to 45,
  also `Recv failure: Connection reset by peer`,
  and once `Unexpected TLS EOF`.
- Git `ls-remote --heads origin main` calls at 15:04,
  two of three still failed after OpenSnitch allowed all three connections.
- curl requests to `https://github.com/<repo>.git/info/refs`,
  1 of 6 failed,
  and 4 of 10 one-second probes to `github.com` failed at 15:05.
- `GIT_TRACE_CURL` recorded `connect to <address> port 443 ... failed: Connection refused`.

The working catalog,
as recorded:

- `api.github.com` and `codeload.github.com` refused none of 10 probes at 15:05.
- Other pushes in the same minutes ended `outcome=done`,
  for example `main` at 14:49:33 and again at 14:49:43,
  while the push at 14:49:34 was refused,
  and that refused push landed on try 2 at 14:49:49.
- Retried commit service pushes landed during the failure span,
  at 14:57:08,
  14:59:19,
  14:59:24,
  14:59:30,
  15:00:51 and 15:03:46,
  while the next first-try `outcome=done` push was at 15:05:52.
- GitHub's status page reported all systems operational.

A future reader can repeat the checks without printing addresses:

```sh
# doc/troubleshooting/github-com-refuses-some-https-connections-from-this-machine.md
git --version
curl --version
git --trace-curl --no-optional-locks ls-remote --heads https://github.com/<owner>/<repo>.git main
curl --silent --show-error --max-time 10 --output /dev/null \
  --write-out '%{http_code}\n' 'https://github.com/<owner>/<repo>.git/info/refs?service=git-upload-pack'
```

## Verified workarounds

Two ways were recorded to get a push through:

- Let the commit service's retry plan try again.
  It already retries a push whose connection failed as an unclassified network failure:
  in the recorded window pushes landed on try 2 at 14:49:49 and on try 6 at 15:03:46.
  The tradeoff is that the condition can last many minutes,
  the retries keep adding connections to `github.com`,
  and the commit stays unpublished until one lands.
- Push again by hand later,
  after the same check.
  The tradeoff is the same:
  a try can fail again,
  and no change here makes the next try succeed.

The diagnostic workaround is to read the OpenSnitch debug verdict when available:
an `allow` verdict with a refused connection rules out the daemon's reject rule
for that connection,
which the 2026-12-18 capture showed.

The wrapper is getting a fix,
being built by another agent and not part of this round:
the wrapper will retry a refused or reset connection permanently,
rather than leaving it to Git,
which retries only HTTP 429.
That change is named here as coming;
this record does not claim it is tested or installed.

## What does not work

- Restarting the OpenSnitch daemon.
  It was restarted at 15:04:19 and the next two tries were refused.
- Treating `Failed to connect ... Could not connect to server` as proof of a `reject-git` verdict.
  OpenSnitch's debug log,
  for 15:04:06 to 15:04:13,
  allowed all three connections under `allow-git-https-transport`,
  and two still failed.
- Waiting for Git's own retry.
  `http.maxRetries` retries HTTP 429 only,
  not a refused or reset connection.
- Reading `ip route get` without the packet's mark to learn which link a program uses.
  Under inverse split-tunnel mode that lookup names the tunnel,
  while the marked traffic leaves by the physical link.
- Changing the VPN or its split tunnel.
  These connections already leave outside the tunnel,
  and the record says not to change it for this fault.
- Reading GitHub's status page as proof that `github.com` answers from this machine.
  It said all systems were operational throughout.
- Reading `api.github.com` or `codeload.github.com` answering as proof that `github.com` must answer the same way.
  They answered all 10 probes while `github.com` refused 4.

## How the next episode is read

Who sends the refusals,
GitHub's `github.com` front end or something on the route,
was not recorded for 2026-12-18,
and the episode was over by 15:14,
when 15 interleaved tries over each path all connected.
The owner chose "Watcher plus headers (Recommended)",
so [the watcher](github-com-refuses-some-https-connections-from-this-machine-watch/watch.py) follows the user journal,
and on the first refused or reset connection the commit service logs it does two things for four minutes:

- It captures,
  as root through a packet socket,
  the TCP flags and TTL of packets to and from GitHub's published address ranges,
  never their contents,
  on the physical link and in the tunnel.
- It probes `github.com` over the direct path and over the VPN's path
  (`ivpn splittun -appadd`),
  with `api.github.com` as a control.

Its summary counts the refusals,
meaning resets that answer a SYN before any SYN-ACK,
and compares each one's TTL with the TTLs the same GitHub address answers SYNs with on the same interface:

- A matching TTL means the reset came from as far away as GitHub's host.
- Another TTL means something nearer on the route sent it.
- Refusals over both paths mean GitHub refuses broadly.
- Refusals over the direct path only mean the refusal follows this machine's address or its route.

Resets of connections that were already open are counted apart,
since GitHub also sends them when it closes a finished connection.
[The controls](github-com-refuses-some-https-connections-from-this-machine-watch/controls.py) show the capture sees a reset
(a closed port on the loopback address) and GitHub's SYN-ACKs on both interfaces.
On 2026-12-18 at 15:24 they did,
with SYN-ACK TTLs of 46,
47 and 50 on the physical link and 247 in the tunnel,
so GitHub's hosts answer from different distances and each refusal is compared per address.
Run either script with `GITHUB_REFUSAL_WATCH_KEEP` naming a scratch folder,
where the summaries go.

## Upstream filing decision

Nothing is filed,
and nothing is recommended for filing.

`.out-of-scope/` was checked on 2026-12-18 and holds no entry for `github.com`,
Git or OpenSnitch.

Walking the six constraints of the filing check:

1. Is it really upstream's fault?
   Not shown.
   Whether GitHub's `github.com` front end or the network between here and GitHub refuses the connection is not known,
   so no service is shown to be at fault.
2. Can upstream fix it?
   Unknown while the refusing end is unknown.
3. Are they supporting this use case?
   HTTPS Git traffic to `github.com` is an ordinary supported use,
   but that does not identify the refusal.
4. Would the repo welcome our contribution?
   Not checked,
   because no filing is proposed.
5. Will they likely fix it?
   Unknown;
   no GitHub source or issue search supports a prediction.
6. Have we prototyped a minimal fix compatible with their architecture?
   No.
   GitHub's service is closed source,
   and there is no reproduction that makes GitHub itself refuse on demand.

Filing remains the owner's decision,
and carries the poster risk the troubleshooting skill describes.
No draft is kept.
