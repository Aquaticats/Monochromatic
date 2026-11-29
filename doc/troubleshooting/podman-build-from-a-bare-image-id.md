# Podman accepts a bare image ID in `FROM` while the store holds it, and refuses it once the store does not

## Symptom

`podman build` starts from `FROM <64 hexadecimal digits>`,
works while that image is in the local store,
and then fails with a message about repository names after anything removes it
(a rebuild under the same tag plus a retention sweep,
for example):

```text
Error: invalid base image specification "62ba2f7ce22ba9bc501110d3452c7ae814fba367c46f7eea3629a79286353884": parsing image name "62ba2f7ce22ba9bc501110d3452c7ae814fba367c46f7eea3629a79286353884": invalid repository name (62ba2f7ce22ba9bc501110d3452c7ae814fba367c46f7eea3629a79286353884), cannot specify 64-byte hexadecimal strings
```

That captures `podman build --network=none --http-proxy=false --pull=never --file absent.Containerfile context`,
which exited 125,
on `podman version 6.2.1`.

## What actually happens

The same spelling builds when the store holds that ID.
The same command with `FROM 9e2a16b6266a10fe24162ebc1ca7b2d3a70f6ab582eda99cfa53ebd0d18789f5`,
which `localhost/git-policy-native-test-base:82f0ed484e7e-4439cb463fe0` named at the time,
exited 0 and printed:

```text
STEP 1/1: FROM 9e2a16b6266a10fe24162ebc1ca7b2d3a70f6ab582eda99cfa53ebd0d18789f5
COMMIT localhost/base-id-probe-present:scratch
--> 9e2a16b6266a
Successfully tagged localhost/base-id-probe-present:scratch
```

So the resolver tries the local store first,
and only a miss falls back to parsing the argument as a repository name,
where the reference grammar refuses a bare 64-hex string.
The message therefore reports a store miss,
not an illegal spelling,
which is the opposite of how it reads.

## Why it matters

An image pinned by a bare ID is a pin to a name no tag keeps:
it builds while that image is on the host,
and it stops once a later build replaces the image its old tag carried and a sweep removes the untagged one.
`doc/decision/container-base-distro.md` forbids that pin for a second reason as well,
so a base image carries no ID,
no version tag and no digest.
Both Rust fuzz sidecars were pinned this way and could not build at all
(issue 6694,
fixed in commits `b12487a0be` and `48fd326d17`).

## What to do

Name every base the way the container base decision says:
a `CACHYOS_IMAGE` build argument,
filled by the resolver in `package/test-harness/core-matrix`,
always on the `latest` tag.
Read this message as "no image of that ID is on this host",
and check that with `podman image inspect <id>` instead of assuming the spelling is the problem.
