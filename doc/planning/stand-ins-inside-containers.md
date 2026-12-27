# Stand-ins that count inside containers

## Status

Not decided and not started.
On 2026-12-26 the owner chose "Only the fix for now,
but I suspect there are better ways",
and asked for the designs of other models.
What was fixed is in
[the decision about the first version](../decision/secret-store-first-version.md),
section "Containers started from a terminal with stand-ins".
With it containers connect by themselves,
and a stand-in is worth nothing in them.

## The best way found so far

**A helper opens the address of the service inside of each container's own network.**
Podman can start a program of ours whenever it makes a container,
which it calls a hook.
That program goes into the network of the new container,
listens on `127.0.0.1` at the usual port there,
and leads each connection to the service outside.
It ends when the container ends.

DeepSeek designed and tried it,
with small stand-ins for the service.
Claude had written the same idea down before,
without a trial.

- It worked on the usual network,
  on one made with `podman network create`,
  with `--network=none`,
  in `podman build` and with `podman-compose`.
- Another service on `127.0.0.1` of this computer stayed out of reach.
  With `--network=host` it is in reach,
  as it is without any of this.
- The certificate of the service was added to the list of the image and did not replace it,
  so an image keeps authorities of its own.

What stands in its way:

- Podman takes the hook for a build only from `--hooks-dir` on its line,
  not from its settings.
  So `podman` would have to be a small program of ours that adds it,
  or builds stay as they are now.
- In a build the changed list of certificates stayed in the finished image.
- The helper is not held by the limits of the container.
- DeepSeek wants a second door for the service,
  a Unix socket for connections to websites.
  Whether the port that is already there is enough was not tried.
- Networks were made with `--disable-dns` in the trials.

## Other ways that were tried

- Leading the port through with `pasta_options`:
  simple,
  but not for networks of their own and not for `--network=none`.
- A helper as the first program of the container (`--init-path`):
  it cannot write the certificates when the image runs as somebody other than its administrator,
  and a build has no such program.
- A second container that shares its network:
  containers of one project would lose their separate addresses.
- Mapping all of `127.0.0.1` into the container:
  refused,
  because every service on this computer would be in reach.

## The wider question

Muse Ember looked at every program that a terminal with stand-ins could mislead,
because it has another network or other files than the terminal.
It ranks what was built as the right base
and would do the same for each other program that starts containers.
Its other wish,
an address that never changes,
is true already:
the installation chooses the port once.

## The reports

They are word for word in [the folder beside this page](stand-ins-inside-containers-evidence/README.md).
