/**
 Unit test for the cargo-shadow PATH and shared-state settings the run-commit
 preparation carries.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';

import {
  cargoShadowReadyLinesOf,
  DEV_TOOLS_CARGO_SHADOW_BIN_DIR,
  readToolchainPins,
  runCommitPreparationScriptOf,
} from '../dist/final/node/index.mjs';

/**
 Workspace root holding the lock the recipe is generated from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

await describe({
  name: 'the cargo-shadow path of a run-commit machine',
  children: [
    it({
      name: 'puts the shadow folder before the toolchain on the run-commit PATH and turns off host shared state',
      fn: async () => {
        const { pins, } = await readToolchainPins({ root: REPO_ROOT, },);
        const script = (await runCommitPreparationScriptOf({
          needsAndroidSdk: false,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },)).join('\n',);
        expect(script,).toContain(`export PATH=${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}:`,);
        expect(script,).toContain('unset CARGO_SHADOW_PRIVATE_CARGO_STATE',);
        expect(script,).toContain('export CARGO_BUILD_BUILD_DIR=target',);
        expect(script,).toContain('mvm run-commit: cargo on PATH is not cargo-shadow',);
        expect(script,).toContain('MVM_DEV_TOOLS_PREPARATION=1 sh ',);
        expect(cargoShadowReadyLinesOf().join('\n',),).toContain('command -v cargo',);
        expect(script,).toContain('cargo-shadow from main could not be built');
      },
    },),
  ],
},);
