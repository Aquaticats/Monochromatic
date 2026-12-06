# `caddy run` in several worktrees shares one port, and a probe answers another tree

Recorded 2026-12-03T05:20:00-05:00 by the round for the site update's search fixes.

## Symptom

A browser or `curl` probe of `http://localhost:4321` in one worktree answers pages that
worktree's own build does not hold,
and answers differently from request to request.
Measured in this round:
with `package/ssg/aquati.cat/dist/en/about.html` 6,465 bytes on disk,
one request returned
`<!DOCTYPE html><p>the about page</p>` (37 bytes),
the next returned a 40-byte body for
`/en/`,
and `/about` returned nothing at all.

Nothing warns.
`caddy run` printed `serving initial configuration`,
`curl` answered 200,
and the page content was simply another tree's.

## Root cause

A second and third process bound to the same address start instead of failing with
`EADDRINUSE` because the socket is bound with `SO_REUSEPORT`,
and the kernel then spreads
incoming TCP connections across every socket in that reuseport group.
Which Caddy call
sets the option was not read in Caddy's source here;
the three bound sockets measured
below are what require it,
since `bind(2)` refuses a second socket on a busy
address unless each one set the option first.
`man 7 socket` (the installed page,
lines 463 to 471) says:

```text
SO_REUSEPORT (since Linux 3.9)
    Permits multiple AF_INET or AF_INET6 sockets to be bound to an
    identical socket address. ...
    For TCP sockets, this option allows accept(2) load distribution in
```


Measured,
while the round was probing:

```text
$ ss --listening --tcp --numeric --processes | grep 4321
LISTEN 0 4096 *:4321 *:* users:(("caddy",pid=25026,fd=7))
LISTEN 0 4096 *:4321 *:* users:(("caddy",pid=88561,fd=4))
LISTEN 0 4096 *:4321 *:* users:(("caddy",pid=111372,fd=4))
```

Three sockets on one port,
held by three processes from three worktrees:
this round's `caddy run --config Caddyfile` in the site package,
and two `caddy run --config
<test-scratch>/served.json` started by another worktree's `test:caddy-block` runs
(`/home/user/.cache/monochromatic-dev/test-scratch/caddy-site-block-*`).

`package/ssg/aquati.cat/Caddyfile` opens with `:4321`,
so every worktree's `dev:serve`,
every hand-rolled `caddy run --config Caddyfile`,
and any test that serves the package's
block asks for the same port.
The kernel then decides which tree a request reaches.

No Caddy defect is involved:
the port is ours to choose,
and it is the same on every
worktree.

## Verification

- Version:
  the toolchain's `caddy` at `~/Monochromatic/.cache/toolchain-bin/caddy`,
  which answered `caddy version` with `v2.11.9 h1:bhZtcRKQOq0fuLvEgCdPYvUxXyGn9kzjG4lh2332DTE=`
  on 2026-12-03.
- Harness that reproduces it:
  in one worktree,
  serve a directory of one distinctive file
  on port 4321,
  then,
  in a second worktree,
  serve a different directory on 4321 as well
  and ask for the file repeatedly.

```sh
# worktree A
cd -- <worktree-a>/package/ssg/aquati.cat && caddy run --config Caddyfile &
# worktree B: this succeeds instead of failing on the busy port
cd -- <worktree-b>/package/ssg/aquati.cat && caddy run --config Caddyfile &
for i in $(seq 1 6); do curl --silent http://localhost:4321/en/about | head --bytes 40; echo; done
```

- Fails:
  the six bodies are not all worktree A's,
  and `ss --listening --tcp --processes`
  lists two `caddy` processes on `*:4321`.
- Works cleanly:
  the same two commands with two distinct ports;
  each answers its own
  tree every time.

## Verified workarounds

1. Serve a probe from a Caddyfile of the run's own on a port no other session uses,
   with the root named absolutely:

   ```caddyfile
   # keep/Caddyfile-serve-this-runs-build-on-45123
   :45123 {
       root * /abs/path/to/this/worktree/package/ssg/aquati.cat/dist
       try_files {path} {path}.html {path}/index.html
       file_server
   }
   ```

   Tradeoff:
   the port has to be one nobody else picked;
   nothing enforces that,
   so a collision is possible again on one port.
   It does make the collision visible:
   the *first* process to bind answers every request whose nonce or content you did not
   expect,
   and a wrong tree shows up as wrong content rather than as a silent mixture.

2. A probe that must use the package's own `Caddyfile` first checks that it is the only
   listener:

   ```sh
   ss --listening --tcp --numeric --processes | grep --count ':4321'
   ```

   One line means the probe owns the port.
   Tradeoff:
   another session can start a server
   between the check and the request,
   so the check narrows the window instead of closing
   it;
   re-run the check when a body looks wrong instead of trusting the first answer.

## What does not work

- Reading `serving initial configuration` as proof the port is the run's own.
  Every process prints it,
  including the ones that share the port.
- `curl --include` as the discriminator:
  all three servers answer `200`,
  `Server: Caddy` and a plausible `Etag`.
- Killing whatever listens on the port:
  that is another session's server.
- `caddy stop` or an admin-API unload:
  the processes belong to other runs.

## Upstream filing decision

Nothing to file.
`SO_REUSEPORT` binding is the documented,
intended behavior of both the
kernel interface and the server,
and the fault is this repository's choice to give every
worktree the same port (`package/ssg/aquati.cat/Caddyfile:1`,
`:4321`).
The constraint "is it really upstream's fault" fails,
so the remaining five are not reached.
