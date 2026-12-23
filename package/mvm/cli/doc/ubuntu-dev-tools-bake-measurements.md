# What the Ubuntu dev tools images take to build and what they save

Measured on 2026-12-23 on the workstation this repository is developed on (30 processors,
61 GiB of memory),
while other guests,
builds and agents ran on it.
The numbers are as observed,
one run of each step unless a section says otherwise.
The recipe's digest was `83ff62a7a6a35ed1c254547d85202d01`.

## The Podman image

Run from 03:24:39-05:00 to 03:29:43-05:00.

- A create without an image was ready in 2.1 seconds on the plain image
  and started the build beside itself.
- The build took 260 seconds.
  The image has 2.87 GB.
- Two creates with the image were ready in 1.0 and 1.6 seconds.

Built a second time to see what its steps need,
with the lowest weight set:

- 305 seconds from start to end.
- The group Podman runs the build steps in reached 1,573 MiB of memory,
  used 282 seconds of processor time and held up to 119 processes.
  Its processor weight was 1 of 10,000.
- The unit that holds mvm and `podman build` reached 2,246 MiB,
  most of it file cache of the layers it writes.
  It has no memory limit.

The memory limit of a build step,
`DEV_TOOLS_BUILD_MEMORY` in `src/backend/podman/dev-tools-image.ts`,
rests on the first of these.

## The libvirt template

Run from 03:34:16-05:00 to 03:38:15-05:00,
with 2 processors and 2 GiB for each guest that was created.

- A create without a template was ready in 15.8 seconds on the plain template
  and started the bake beside itself.
- The bake took 204 seconds in a guest with 4 processors and 8 GiB.
  Shutting that guest down and writing the standalone file were the last 16 of them.
  The file has 5,145,493,504 bytes,
  against 2,266,365,952 of the plain template.
- Two creates with the template were ready in 11.3 and 10.9 seconds.
- The two guests had different machine identities and different SSH host keys.
- The bake's unit had the lowest processor and disk weight.
  The guest itself runs in `mvm-libvirt-session.service` with all other guests of this account,
  which the unit's weight does not reach.

## What both contained

`node`,
`pnpm`,
`cargo`,
`cargo nextest`,
`git`,
`git-lfs`,
`podman` and `monochromatic-lint` answered with the versions the lock names.
`pants` starts only below a folder with a `pants.toml`,
where it answered with its version in the Podman image.
