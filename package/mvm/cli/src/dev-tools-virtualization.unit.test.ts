/**
 Controls for the virtualization tools in baked images: images whose machines
 can have `/dev/kvm` hold them, the others do not, and the shared recipe with its
 marker stays the same in all of them.

 @module
 */

import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES,
  DEV_TOOLS_SYSTEMS,
  DEV_TOOLS_VIRTUALIZATION_PACKAGES,
  devToolsRecipeOf,
  withVirtualizationTools,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

/**
 Checkout the recipe is read from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

await describe({
  name: withVirtualizationTools.name,
  children: DEV_TOOLS_SYSTEMS.map(function onSystem(system,) {
    /**
     Packages the image of this system gets.
     */
    const packages = (system === 'cachyos')
      ? DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES
      : DEV_TOOLS_VIRTUALIZATION_PACKAGES;
    return it({
      name: `adds the tools in front of the ${system} recipe, keeps its marker and names the image anew`,
      fn: async () => {
        const shared = await devToolsRecipeOf({
          root: REPO_ROOT,
          system,
        },);
        const withTools = withVirtualizationTools({
          recipe: shared,
          system,
        },);
        expect(shared.script,).not.toContain(packages.join(' ',),);
        expect(withTools.script,).toContain(packages.join(' ',),);
        expect(withTools.script
          .endsWith(shared.script,),).toBe(true,);
        expect(withTools.script,).toContain(shared.digest,);
        expect(withTools.digest,).not.toBe(shared.digest,);
        expect(withTools.digest,).toHaveLength(shared.digest
          .length,);
        expect(withVirtualizationTools({
          recipe: shared,
          system,
        },).digest,).toBe(withTools.digest,);
      },
    },);
  },),
},);
