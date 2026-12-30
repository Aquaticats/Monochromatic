import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { imageBuildLimitArguments, } from '@monochromatic-dev/container-limit-core/ts';
import { CACHYOS_IMAGE_BUILD_ARGUMENT_NAME, } from '@monochromatic-dev/test-harness-core-matrix/ts';

import {
  RUNTIME_IMAGE_BUILD_LIMITS,
  runtimeImageBuildArguments,
  runtimeImageBuildEnvironment,
} from '../../dist/final/node/index.mjs';

/**
 The shared image builder arguments of a fixture image build.

 @returns the arguments after the builder program

 @example
 ```ts
 const args = fixtureArguments();
 ```
 */
function fixtureArguments() {
  return runtimeImageBuildArguments({
    contextDirectory: '/context',
    baseImage: 'docker.io/cachyos/cachyos-v4:latest',
    reference: 'localhost/mutation-test-runtime:fixture',
  },);
}

await describe({
  name: runtimeImageBuildArguments.name,
  children: [
    it({
      name: 'passes the memory and the CPU bounds as bounding flags',
      fn: async () => {
        const args = fixtureArguments();
        const boundingFlags = args
          .filter((argument,) => argument.startsWith('--bounding-flag=',),)
          .map((argument,) => argument.slice('--bounding-flag='.length,),);
        expect(boundingFlags,).toEqual(
          imageBuildLimitArguments(RUNTIME_IMAGE_BUILD_LIMITS,),
        );
        expect(args,).toContain(`--bounding-flag=--memory=${RUNTIME_IMAGE_BUILD_LIMITS.memory}`,);
        expect(args.some((argument,) => argument.startsWith('--bounding-flag=--cpu-quota=',),),).toBe(true,);
      },
    },),
    it({
      name: 'carries no option `podman build` lacks',
      fn: async () => {
        const args = fixtureArguments();
        expect(args.some((argument,) => argument.startsWith('--bounding-flag=--blkio-weight',),),).toBe(false,);
        expect(args.some((argument,) => argument.startsWith('--bounding-flag=--pids-limit',),),).toBe(false,);
      },
    },),
    it({
      name: 'passes the base image only as the CACHYOS_IMAGE build argument and not as a local base image',
      fn: async () => {
        const args = fixtureArguments();
        const separator = args.indexOf('--',);
        expect(separator,).toBeGreaterThan(-1,);
        expect(args.slice(separator + 1,),).toEqual([
          '--build-arg',
          `${CACHYOS_IMAGE_BUILD_ARGUMENT_NAME}=docker.io/cachyos/cachyos-v4:latest`,
        ],);
        expect(args,).not.toContain('--base-image',);
      },
    },),
    it({
      name: 'uses the staged context and the recipe inside it with the image reference',
      fn: async () => {
        const args = fixtureArguments();
        expect(args[args.indexOf('--image',) + 1],).toBe('localhost/mutation-test-runtime:fixture',);
        expect(args[args.indexOf('--context',) + 1],).toBe('/context',);
        expect(args[args.indexOf('--containerfile',) + 1],).toBe('/context/package/mutation-test/cli/runtime/Containerfile',);
      },
    },),
  ],
},);

await describe({
  name: runtimeImageBuildEnvironment.name,
  children: [
    it({
      name: 'puts the build temporary directory on tmpfs so the build context overlay mounts on an overlay root',
      fn: async () => {
        const environment = runtimeImageBuildEnvironment({
          PATH: '/fixture/bin',
          TMPDIR: '/fixture/tmp',
        },);
        expect(environment.TMPDIR,).toBe('/dev/shm',);
        expect(environment.PATH,).toBe('/fixture/bin',);
      },
    },),
  ],
},);
