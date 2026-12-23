# `@monochromatic-dev/cachyos-image-core`

The repository's one choice of CachyOS container base image for the x86-64
level a host processor runs,
and the Alpine fallback for hosts that are not
x86-64.

[The container base distro decision](../../../doc/decision/container-base-distro.md)
requires a container this repository builds to start from the newest CachyOS
image the building host's CPU can run,
always on the `latest` tag:
`docker.io/cachyos/cachyos-v4:latest`,
else `docker.io/cachyos/cachyos-v3:latest`,
else `docker.io/cachyos/cachyos:latest`.
CachyOS publishes no v2 image.
A host that is not x86-64 starts from Alpine instead,
when the caller says its image has an Alpine variant;
every other caller is refused with `NoAlpineVariantError`.

The CPU level comes from glibc's dynamic loader,
the method the CachyOS installer uses:
`/lib64/ld-linux-x86-64.so.2 --help` (or `/lib/ld-linux-x86-64.so.2`)
and a match on a level line ending in `(supported, searched)`.

## Exports

Import the TypeScript source with the `/ts` subpath.

- `CACHYOS_IMAGE_BY_LEVEL`:
  the unpinned image reference for each level,
  `v4`,
  `v3` and `plain`.
- `detectCachyosLevel(loaderOutput)`:
  the highest level a loader report supports and why it was chosen.
- `readLoaderOutput()`:
  runs the glibc loader and answers its report.
- `resolveBaseImage(options)`:
  the chosen image,
  its family and the reason,
  or `NoAlpineVariantError` on a host that is not x86-64 without an Alpine
  variant.
- `cachyosBuildArguments(options)`:
  `--build-arg CACHYOS_IMAGE=<image>` for a Containerfile that declares the
  argument.
- `ALPINE_IMAGE`,
  `CACHYOS_IMAGE_BUILD_ARGUMENT_NAME`,
  `LoaderUnavailableError` and `NoAlpineVariantError`.

## Consumers

- `package/mvm/cli`:
  `mvm --backend podman create --image cachyos-plain` resolves the image
  through `resolveBaseImage`.
- `package/test-harness/core-matrix`:
  the matrix's `container:cachyos` cells and its `cachyos-image` command.
- `package/test-container/core` and `package/mutation-test/cli`:
  image builds hand the resolved image to their Containerfile.
