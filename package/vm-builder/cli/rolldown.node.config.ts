import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node-side rolldown build for `dev-script-vm-builder`.
 
 The package has no `src/index.ts`; its declared `bin` is
 `src/build-and-import.ts`, so the entry is overridden to that file. It
 emits `dist/final/node/build-and-import.mjs` (shebang preserved). Uses
 `node:child_process`/`node:fs` and shells out to sudo/podman/virsh, so
 the bundle is node-only. The auxiliary `import.ts`/`sign-and-push.ts`
 dev scripts are not bins and stay source-run via their mise tasks.

 `src/exec.ts` is a second entry only so that `dist/final/node/exec.mjs`
 exists for the unit tests, which import built output; the bin bundle
 runs sudo/podman at import time and cannot be imported by a test.
 `src/container-arguments.ts` is a third entry for the same reason: the unit test reads the rootful containers'
 arguments from `dist/final/node/container-arguments.mjs`.
 `src/domain-removal.ts` is a fourth entry for the same reason: the unit test records the `virsh` calls
 the domain removal makes from `dist/final/node/domain-removal.mjs`.
 `src/domain-xml.ts` is a fifth entry for the same reason: the unit test reads the rendered document from
 `dist/final/node/domain-xml.mjs`.
 `src/dev-vm.ts` is a sixth entry for the same reason: the unit test reads the VM's identity and its disk paths from
 `dist/final/node/dev-vm.mjs`.
 `src/libvirt-import.ts` is a seventh entry for the same reason: the unit test records the commands the import steps run
 from `dist/final/node/libvirt-import.mjs`.
 `src/image-signing.ts` is an eighth entry for the same reason: the unit test records the commands the push and cosign
 steps run from `dist/final/node/image-signing.mjs`.
 `src/cache-directory.ts` is a ninth entry for the same reason: the unit test reads the resolved cache folder from
 `dist/final/node/cache-directory.mjs`, with a fixture environment and a fixture home.
 `src/build-staging.ts` is a tenth entry for the same reason: the unit test creates a staging directory and promotes a
 fixture image from `dist/final/node/build-staging.mjs`.
 `src/output-ownership.ts` is an eleventh entry for the same reason: the unit test records the ownership change from
 `dist/final/node/output-ownership.mjs`.
 `src/built-image.ts` is a twelfth entry for the same reason: the unit test reads the refusal `:import` gives when no
 image stands in the cache folder from `dist/final/node/built-image.mjs`.
 `src/dev-vm-image.ts` is a thirteenth entry for the same reason: the unit test reads the staged dotfile context and
 its build arguments from `dist/final/node/dev-vm-image.mjs`.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: [
    './src/build-and-import.ts',
    './src/exec.ts',
    './src/container-arguments.ts',
    './src/domain-removal.ts',
    './src/domain-xml.ts',
    './src/dev-vm.ts',
    './src/libvirt-import.ts',
    './src/image-signing.ts',
    './src/cache-directory.ts',
    './src/build-staging.ts',
    './src/output-ownership.ts',
    './src/built-image.ts',
    './src/dev-vm-image.ts',
  ],
},);

export default config;
