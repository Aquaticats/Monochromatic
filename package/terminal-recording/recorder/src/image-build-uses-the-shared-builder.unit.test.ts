/**
 Tests that the recorder image build task uses the shared image builder with its existing bounds.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readFile,
} from 'node:fs/promises';

/**
 Text of the package's Pants task file, which declares the image build and every container test task.
 */
const buildFile = await readFile(new URL('../BUILD', import.meta.url,), 'utf8',);

/**
 File name of the shared image builder that mounts the pacman mirror retry wrapper and skips an unchanged image.
 */
const SHARED_IMAGE_BUILDER = 'container-image-build-if-inputs-changed.ts';

/**
 Call a task script uses when it runs `podman build` itself, bypassing the shared builder's pacman wrapper.
 */
const DIRECT_PODMAN_BUILD = "execFileSync('podman', ['build'";

/**
 Prefix the shared image builder receives for each memory and processor bound.
 */
const IMAGE_BUILD_BOUNDING_FLAG = '--bounding-flag=';

await describe({
  name: 'recorder image build task',
  children: [
    it({
      name: 'builds through the shared image builder instead of calling podman build directly',
      fn: async () => {
        expect(buildFile,).not.toContain(DIRECT_PODMAN_BUILD,);
        expect(buildFile,).toContain(SHARED_IMAGE_BUILDER,);
      },
    },),
    it({
      name: 'passes the build bounds to the shared image builder',
      fn: async () => {
        expect(buildFile,).toContain(IMAGE_BUILD_BOUNDING_FLAG,);
      },
    },),
  ],
},);
