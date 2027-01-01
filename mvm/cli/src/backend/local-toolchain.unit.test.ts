/**
 Controls for the local toolchain check: Linux, usable /dev/kvm and both tools.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  checkLocalToolchain,
  type LocalToolchainSources,
} from '../../dist/final/node/index.mjs';

await describe({
  name: checkLocalToolchain.name,
  children: [
    it({
      name: 'admits Linux with usable KVM and both tools found',
      fn: async () => {
        /**
         Toolchain sources with every piece present.
         */
        const sources: LocalToolchainSources = {
          executableExists: async function exists() {
            return true;
          },
          kvmUsable: async function usable() {
            return true;
          },
          platform: 'linux',
          tools: async function tools() {
            return {
              qemuImg: {
                argv: ['qemu-img',],
                origin: 'path',
              },
              virsh: {
                argv: ['virsh',],
                origin: 'path',
              },
            };
          },
        };
        /**
         What the check answered.
         */
        const check = await checkLocalToolchain(sources,);
        expect(check.usable,).toBe(true,);
        expect(check.reason,).toBe('',);
      },
    },),
    it({
      name: 'refuses a non-Linux platform, missing KVM and missing tools, naming each',
      fn: async () => {
        /**
         Toolchain sources missing every piece.
         */
        const sources: LocalToolchainSources = {
          executableExists: async function missing() {
            return false;
          },
          kvmUsable: async function missing() {
            return false;
          },
          platform: 'darwin',
          tools: async function tools() {
            return {
              qemuImg: {
                argv: ['qemu-img',],
                origin: 'path',
              },
              virsh: {
                argv: ['virsh',],
                origin: 'path',
              },
            };
          },
        };
        /**
         What the check answered.
         */
        const check = await checkLocalToolchain(sources,);
        expect(check.usable,).toBe(false,);
        expect(check.reason,).toContain('darwin',);
        expect(check.reason,).toContain('/dev/kvm',);
        expect(check.reason,).toContain('virsh',);
        expect(check.reason,).toContain('qemu-img',);
      },
    },),
  ],
},);
