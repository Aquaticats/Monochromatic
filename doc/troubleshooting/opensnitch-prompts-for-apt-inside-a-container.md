# OpenSnitch 1.9.0 prompts on the desktop when apt runs inside a Debian or Ubuntu container

Status:
written 2026-12-18T18:56:01-05:00 by the coordinating session,
after the owner showed the prompt and asked what was going on;
no review by another vendor has read it.

## Symptom

An OpenSnitch window on the owner's desktop:
"http is connecting to deb.debian.org on TCP port 80",
program `/usr/lib/apt/methods/http`,
"Executed from" `/`,
a source address on a container bridge network,
no user ID,
and the default action counting down on the **Drop** button.
Each new connection of the same kind asks again until a rule answers it.

## Root cause

`apt-get` inside a rootless Podman container whose image is Debian or Ubuntu
downloads through apt's method programs under `/usr/lib/apt/methods/`.
OpenSnitch judges the connection by that program's path as the container sees it.
This host runs CachyOS and has no `/usr/lib/apt`,
so no rule written for host programs matched,
and the daemon asked the person at the desktop.

On 2026-12-18 the connection came from an agent rehearsing the setup of a Beam guest
in a `docker.io/library/node:26-slim` container on this machine,
where it ran `apt-get install ffmpeg rsync conmon netavark …`.
Tracked container files run `apt-get` too:
`package/terminal/app/Containerfile.release` and `package/ide/app/Containerfile.release`
(`FROM docker.io/library/ubuntu:24.04`),
and `package/upstream-fork/deepmerge-ts.fuzz/container/mutation.Containerfile`
(`FROM docker.io/library/node:26-slim`),
so building any of them here prompts the same way.

## Verification

The mirrors come from the images themselves,
read with networking off:

```sh
# ~/Monochromatic
podman run --rm --network=none --entrypoint=sh docker.io/library/node:26-slim -c 'cat /etc/apt/sources.list.d/*.sources'
podman run --rm --network=none --entrypoint=sh docker.io/library/ubuntu:24.04 -c 'cat /etc/apt/sources.list.d/*.sources'
```

`node:26-slim` names `deb.debian.org`
(and `snapshot.debian.org` only in a comment);
`ubuntu:24.04` names `archive.ubuntu.com` and `security.ubuntu.com`.

After the rule was installed,
`/var/log/opensnitchd.log` logged
`Ruleset changed due to allow-apt-inside-a-container-to-debian-and-ubuntu-mirrors.json, reloading`
with no pattern error,
and this run finished in about a second with no prompt:

```sh
# ~/Monochromatic
podman run --rm --cpus=1 --memory=512m docker.io/library/node:26-slim sh -c 'apt-get --option Acquire::Retries=0 update'
```

It printed `Fetched 10.2 MB in 1s` and exited 0.
Without a matching rule the connection waits for the prompt and is dropped when it times out.

## Verified workaround

The allow rule `allow-apt-inside-a-container-to-debian-and-ubuntu-mirrors`,
saved as [the container apt rule](opensnitch-apt-inside-a-container-rule.json)
and installed root-owned with mode `0600` in `/etc/opensnitchd/rules` on 2026-12-18 at 18:56,
lets through a connection only when both hold:
the program path matches `^/usr/lib/apt/methods/https?$`
and the destination host matches `deb.debian.org`,
`archive.ubuntu.com` or `security.ubuntu.com`.
It follows `allow-cargo-inside-a-container`
(recorded in `doc/troubleshooting/opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md`),
with the destinations narrowed as well.

What it gives up:
any program that places itself at that path inside any container may reach those three mirrors,
and the rule does not check which image or which agent started the container.
An image that names another mirror still prompts,
which is the intended way to learn about it.
It is not a precedence rule,
so a deny the owner writes for the same path still wins.
To take it back,
delete its file from `/etc/opensnitchd/rules`;
the daemon unloads a rule when its file is removed.

## What does not work

- A deny rule for the path:
  it would end the prompts but fail the release images of `terminal/app` and `ide/app`
  and the mutation image of `upstream-fork/deepmerge-ts.fuzz`,
  which the project builds on this machine.
- A rule on the program alone,
  as the cargo rule is:
  it would let apt in any container reach any host.

## Upstream filing decision

Nothing to file:
OpenSnitch asks about a program no rule covers,
which is what it is for.
The defects are ours:
no rule covered container package managers,
and an agent rehearsed a Beam guest's setup on this machine in a Debian image,
which the project's container base decision (`doc/decision/container-base-distro.md`) does not allow for its own containers;
that agent was told to rehearse guest steps on Beam.
