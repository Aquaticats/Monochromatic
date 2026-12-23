/**
 Tests for mvm's `cachyos-plain` image name: the Podman route turns it into
 the CachyOS image for the x86-64 level the host's glibc loader reports, and
 refuses it on a host that is not x86-64.

 Loader output and architecture are injected, so no case depends on the host
 running it. The name itself is checked through the package's built artifact.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  PLAIN_CACHYOS_IMAGE_NAME,
  podmanImageNamed,
} from '../dist/final/node/index.mjs';

/**
 Loader report of a CPU with v4, v3 and v2, copied from the unit test fixture
 of `package/cachyos-image/core` (captured from the Ryzen 9 7950X host).
 */
const LOADER_V4 = `Usage: /lib64/ld-linux-x86-64.so.2 [OPTION...] EXECUTABLE-FILE [ARGS-FOR-PROGRAM...]
This program interpreter self-identifies as: /lib64/ld-linux-x86-64.so.2

Subdirectories of glibc-hwcaps directories, in priority order:
  x86-64-v4 (supported, searched)
  x86-64-v3 (supported, searched)
  x86-64-v2 (supported, searched)
`;

/**
 Loader report of a CPU with v3 and v2 but not v4.
 */
const LOADER_V3 = `Subdirectories of glibc-hwcaps directories, in priority order:
  x86-64-v4
  x86-64-v3 (supported, searched)
  x86-64-v2 (supported, searched)
`;

/**
 Loader report of a CPU with v2 only.
 */
const LOADER_V2 = `Subdirectories of glibc-hwcaps directories, in priority order:
  x86-64-v4
  x86-64-v3
  x86-64-v2 (supported, searched)
`;

/**
 Loader report that names no supported level, as an old glibc prints.
 */
const LOADER_NO_LEVELS = `Usage: ld.so [OPTION]... EXECUTABLE-FILE [ARGS-FOR-PROGRAM...]
`;

//region The name

await describe({
  name: PLAIN_CACHYOS_IMAGE_NAME,
  children: [
    it({
      name: 'is the plain CachyOS registry word the virtual-machine registry also uses',
      fn: async () => {
        expect(PLAIN_CACHYOS_IMAGE_NAME,).toBe('cachyos-plain',);
      },
    },),
  ],
},);

//endregion The name

//region The level choice

await describe({
  name: podmanImageNamed.name,
  children: [
    it({
      name: 'turns cachyos-plain into the v4 CachyOS image on an x86-64 host that reports v4',
      fn: async () => {
        /**
         Chosen image reference.
         */
        const image = await podmanImageNamed({
          image: PLAIN_CACHYOS_IMAGE_NAME,
          arch: 'x64',
          readLoader: async () => LOADER_V4,
        },);
        expect(image,).toBe('docker.io/cachyos/cachyos-v4:latest',);
      },
    },),
    it({
      name: 'turns cachyos-plain into the v3 CachyOS image when the loader supports v3 and not v4',
      fn: async () => {
        /**
         Chosen image reference.
         */
        const image = await podmanImageNamed({
          image: PLAIN_CACHYOS_IMAGE_NAME,
          arch: 'x64',
          readLoader: async () => LOADER_V3,
        },);
        expect(image,).toBe('docker.io/cachyos/cachyos-v3:latest',);
      },
    },),
    it({
      name: 'turns cachyos-plain into the plain CachyOS image when the loader supports only v2',
      fn: async () => {
        /**
         Chosen image reference.
         */
        const image = await podmanImageNamed({
          image: PLAIN_CACHYOS_IMAGE_NAME,
          arch: 'x64',
          readLoader: async () => LOADER_V2,
        },);
        expect(image,).toBe('docker.io/cachyos/cachyos:latest',);
      },
    },),
    it({
      name: 'turns cachyos-plain into the plain CachyOS image when the loader printed no level lines',
      fn: async () => {
        /**
         Chosen image reference.
         */
        const image = await podmanImageNamed({
          image: PLAIN_CACHYOS_IMAGE_NAME,
          arch: 'x64',
          readLoader: async () => LOADER_NO_LEVELS,
        },);
        expect(image,).toBe('docker.io/cachyos/cachyos:latest',);
      },
    },),
    it({
      name: 'refuses cachyos-plain on a host that is not x86-64',
      fn: async () => {
        /**
         Caught failure.
         */
        let caught: unknown;
        try {
          await podmanImageNamed({
            image: PLAIN_CACHYOS_IMAGE_NAME,
            arch: 'arm64',
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('cachyos-plain',);
        expect((caught as Error).message,).toContain('x86-64',);
      },
    },),
    it({
      name: 'leaves an image reference Podman understands unchanged',
      fn: async () => {
        /**
         Image reference the caller gave.
         */
        const image = await podmanImageNamed({ image: 'docker.io/library/alpine:3', },);
        expect(image,).toBe('docker.io/library/alpine:3',);
      },
    },),
  ],
},);

//endregion The level choice
