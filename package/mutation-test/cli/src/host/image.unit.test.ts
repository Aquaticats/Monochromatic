import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { imageBuildLimitArguments, } from '@monochromatic-dev/container-limit-core/ts';
import { CACHYOS_IMAGE_BUILD_ARGUMENT_NAME, } from '@monochromatic-dev/test-harness-core-matrix/ts';

import {
  RUNTIME_IMAGE_BUILD_LIMITS,
  runtimeImageBuildInputs,
} from '../../dist/final/node/index.mjs';

/**
 The inputs of a fixture image build.

 @returns the inputs the shared image builder receives

 @example
 ```ts
 const inputs = fixtureInputs();
 ```
 */
function fixtureInputs() {
  return runtimeImageBuildInputs({
    contextDirectory: '/context',
    baseImage: 'docker.io/cachyos/cachyos-v4:latest',
    reference: 'localhost/mutation-test-runtime:fixture',
  },);
}

await describe({
  name: runtimeImageBuildInputs.name,
  children: [
    it({
      name: 'passes the memory and the CPU bounds as bounding flags',
      fn: async () => {
        const inputs = fixtureInputs();
        expect(inputs.boundingFlags,).toEqual(
          imageBuildLimitArguments(RUNTIME_IMAGE_BUILD_LIMITS,),
        );
        expect(inputs.boundingFlags,).toContain(`--memory=${RUNTIME_IMAGE_BUILD_LIMITS.memory}`,);
        expect(inputs.boundingFlags.some((argument,) => argument.startsWith('--cpu-quota=',),),).toBe(true,);
      },
    },),
    it({
      name: 'carries no option `podman build` lacks',
      fn: async () => {
        const inputs = fixtureInputs();
        expect(inputs.boundingFlags.some((argument,) => argument.startsWith('--blkio-weight',),),).toBe(false,);
        expect(inputs.boundingFlags.some((argument,) => argument.startsWith('--pids-limit',),),).toBe(false,);
      },
    },),
    it({
      name: 'passes the base image only as the CACHYOS_IMAGE build argument',
      fn: async () => {
        const inputs = fixtureInputs();
        expect(inputs.buildArguments,).toEqual([
          '--build-arg',
          `${CACHYOS_IMAGE_BUILD_ARGUMENT_NAME}=docker.io/cachyos/cachyos-v4:latest`,
        ],);
        expect(inputs.baseImages,).toEqual([],);
      },
    },),
    it({
      name: 'uses the staged context and the recipe inside it with the image reference',
      fn: async () => {
        const inputs = fixtureInputs();
        expect(inputs.image,).toBe('localhost/mutation-test-runtime:fixture',);
        expect(inputs.contextDirectory,).toBe('/context',);
        expect(inputs.containerfile,).toBe('/context/package/mutation-test/cli/runtime/Containerfile',);
      },
    },),
  ],
},);
