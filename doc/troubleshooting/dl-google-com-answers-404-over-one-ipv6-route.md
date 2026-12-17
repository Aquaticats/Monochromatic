# `dl.google.com` answers 404 over one IPv6 route while IPv4 from the same machine answers 206

Note 2026-12-16T23:25:58-05:00:
`package/mpm-shadow/cli/doc/an-android-install-measured-for-convergence-a-second-installs-price-and-the-package-records-order-2026-12-01.md` is now `package/chromapm/cli/doc/an-android-install-measured-for-convergence-a-second-installs-price-and-the-package-records-order-2026-12-01.md`,
moved 2026-12-14 in `a0f1e99ce6`.

## Symptom

An `mpm-shadow install android-sdk` on a rented OVHcloud machine stopped at the row's archive:

```text
toolchain install: android-sdk failed: download failed: https://dl.google.com/android/repository/commandlinetools-linux-16111833_latest.zip: HTTP 404
```

The archive is real and is the one the lock names.
From the same machine,
in the same minute,
over IPv4:

```text
$ curl -4 -sS -o /dev/null -w '%{http_code}\n' --range 0-100 https://dl.google.com/android/repository/platform-tools-latest-linux.zip
206
```

Over IPv6,
and with no address family named (which took IPv6):

```text
$ curl -6 -sS -o /dev/null -w '%{http_code}\n' --range 0-100 https://dl.google.com/android/repository/platform-tools-latest-linux.zip
404
$ curl -sS -o /dev/null -w '%{http_code}\n' --range 0-100 https://dl.google.com/android/repository/platform-tools-latest-linux.zip
404
```

Every path under `/android/repository/` answered 404 that way,
including the repository index `repository2-1.xml`,
`repository2-3.xml`,
and `/dl/android/maven2/...`.
The body is 1,449 bytes and is Google's own not-found page:

```text
$ curl -sS -D - -o /dev/null --range 0-10 https://dl.google.com/android/repository/platform-tools-latest-linux.zip
HTTP/2 404 
content-length: 1449
content-type: text/html; charset=utf-8
server: downloads
```

Another host answered 200 over the same machine's network in the same minute,
in the same loop that read the 404s,
which is this loop's own output:

```text
$ for u in https://dl.google.com/android/repository/ https://dl.google.com/android/repository/repository2-1.xml https://dl.google.com/go/go1.25.0.linux-amd64.tar.gz https://www.google.com/ https://redirector.gvt1.com/edgedl/android/repository/repository2-3.xml; do printf '%s -> ' "$u"; curl -sS -I -o /dev/null -w '%{http_code}\n' "$u" || echo failed; done
https://dl.google.com/android/repository/ -> 404
https://dl.google.com/android/repository/repository2-1.xml -> 404
https://dl.google.com/go/go1.25.0.linux-amd64.tar.gz -> 404
https://www.google.com/ -> 200
https://redirector.gvt1.com/edgedl/android/repository/repository2-3.xml -> 302
```

so the machine was on the network and only this host's repository paths failed.
The `go` path answering 404 is not read as evidence either way:
that release may not exist at that name,
and it was in the loop as a second path on the same host.

## Root cause

Not established,
and this record claims none.

What was measured:

- the same URL answers 206 over IPv4 and 404 over IPv6 from one machine,
  minutes apart;
- the 404 is `dl.google.com`'s own page,
  served by its `downloads` server,
  not a proxy's or a resolver's;
- the redirector `redirector.gvt1.com/edgedl/android/repository/repository2-3.xml` answered 302 and,
  followed over IPv4,
  200 with the real index.

So the failure follows the address family of the connection to `dl.google.com`,
and not the path,
the account,
a mirror,
or a credential.
Whether Google serves that 404 deliberately to some networks,
or an edge in front of this provider's IPv6 range answers it wrongly,
cannot be told from outside.
One reading of a second machine or a second provider over IPv6 would tell those apart and was not taken.

What was ruled out:

- the artifact's absence:
  the same path answers 206 and the lock's SHA-256 was accepted by the downloader over IPv4;
- a DNS failure:
  the name resolved and the connection answered,
  with HTTP;
- a proxy or a firewall in the image:
  the machine has neither,
  and the two address families were tried from the same shell in one minute.

## Verification

- The `mpm-shadow` built from `main` at `1e3fed9866` (`0.2.7-alpha.32`),
  on an Ubuntu image on the OVHcloud backend,
  over IPv6 and then over IPv4.
  Its own HTTP client took the IPv6 route and reported the 404 as a failed download.
- `curl` in the same shell,
  with `-4`,
  `-6`,
  and with neither,
  against four paths under `/android/repository/` and one under `/dl/android/maven2/`.
- The same paths from a workstation with no such route problem answered 206/200,
  which is the control that the URLs themselves are alive.

Not taken:
a second rented machine,
a second provider,
or a second region,
which would separate a Google-side rule from an edge fault.

## Verified workarounds

Turn IPv6 off for the length of the work,
which is what the round did:

```sh
# on the throwaway machine only; this host is not a run's to change
sudo sysctl -w net.ipv6.conf.all.disable_ipv6=1
sudo sysctl -w net.ipv6.conf.default.disable_ipv6=1
```

with `curl` then answering 206 for the same paths and the install completing.
Tradeoffs:
every download of that machine moves to IPv4,
which is a different route and a different set of peers;
a machine that needs IPv6 for something else loses it;
and nothing records the choice for the next round,
so a later run on the same backend meets the same 404.

The alternative,
leaving IPv6 on and giving only this host a preference for IPv4
(`/etc/gai.conf` precedence,
or an `-4` in every client),
was not run:
the tools that download here open their own connections
(`mpm-shadow`'s client,
`cargo`,
package managers),
and a per-client flag reaches none of them.

## What does not work

- Retrying the same URL:
  the answer is the same 404 each time,
  over that route.
- Reading the 404 as a missing artifact and changing the lock's URL:
  the URL is right,
  and the lock's SHA-256 matches the bytes IPv4 delivers.
- Blaming the mirror:
  `dl.google.com` is the only host involved,
  and other hosts answered.

## Upstream filing decision

Nothing is filed,
and nothing is drafted to file.

- Whether it is Google's to fix is not shown:
  the 404 comes from their edge,
  and whether their rule or the provider's IPv6 range causes it is exactly what was not measured.
- Whether they support this use case cannot be answered either,
  for the same reason.
- A report without the second reading (another machine,
  another provider,
  over IPv6) would be a report of one network's symptom,
  which the 6-constraint check does not let through.

What would make it fileable:
the same 404 over IPv6 from a second network,
and the answer to whether the provider's range is served a rule.

## Where this was met

The round that measured the Android route's convergence
(`package/mpm-shadow/cli/doc/an-android-install-measured-for-convergence-a-second-installs-price-and-the-package-records-order-2026-12-01.md`)
met it on 2026-12-01,
and turned IPv6 off on its own throwaway machine to finish.
