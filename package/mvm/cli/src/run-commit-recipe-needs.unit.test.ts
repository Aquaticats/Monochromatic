/**
 Unit tests for the qml, windows-target and java need words as the run-commit
 preparation applies them.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';

import {
  readToolchainPins,
  runCommitNeedsOf,
  runCommitPreparationScriptOf,
} from '../dist/final/node/index.mjs';

/**
 Workspace root holding the lock the recipe is generated from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

await describe({
  name: 'the needs of a run-commit machine',
  children: [
    it({
      name: 'accepts the qml and windows-target need words and prepares them in the run-commit script',
      fn: async () => {
        const needs = await runCommitNeedsOf({
          addedNeeds: ['qml', 'windows-target',],
          root: REPO_ROOT,
          words: ['true',],
        },);
        expect(needs.needsQmlRuntime,).toBe(true,);
        expect(needs.needsWindowsTarget,).toBe(true,);
        expect(needs.needsToolchain,).toBe(true,);
        const { androidDigest, pins, } = await readToolchainPins({ root: REPO_ROOT, },);
        const lines = await runCommitPreparationScriptOf({
          androidDigest,
          needsQmlRuntime: true,
          needsWindowsTarget: true,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },);
        const script = lines.join('\n',);
        expect(script,).toContain('qml-qt6',);
        expect(script,).toContain('gcc-mingw-w64-x86-64',);
        expect(script,).toContain('rustup target add x86_64-pc-windows-gnu',);
      },
    },),
    it({
      name: 'accepts the desktop need word and prepares the desktop packages in the run-commit script',
      fn: async () => {
        const needs = await runCommitNeedsOf({
          addedNeeds: ['desktop',],
          root: REPO_ROOT,
          words: ['true',],
        },);
        expect(needs.needsDesktop,).toBe(true,);
        expect(needs.needsToolchain,).toBe(true,);
        const { androidDigest, pins, } = await readToolchainPins({ root: REPO_ROOT, },);
        const script = (await runCommitPreparationScriptOf({
          androidDigest,
          needsDesktop: true,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },)).join('\n',);
        expect(script,).toContain('at-spi2-core',);
        expect(script,).toContain('zenity',);
      },
    },),
    it({
      name: 'installs only the JDK when the java need asks for it',
      fn: async () => {
        const needs = await runCommitNeedsOf({
          addedNeeds: ['java',],
          root: REPO_ROOT,
          words: ['true',],
        },);
        expect(needs.needsJava,).toBe(true,);
        expect(needs.needsAndroidSdk,).toBe(false,);
        expect(needs.needsToolchain,).toBe(true,);
        const { androidDigest, javaDigest, pins, } = await readToolchainPins({ root: REPO_ROOT, },);
        const script = (await runCommitPreparationScriptOf({
          androidDigest,
          javaDigest,
          needsJava: true,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },)).join('\n',);
        expect(script,).toContain('prepared-java',);
        expect(script,).toContain('installing Java ',);
        expect(script,).not.toContain('sdk install',);
      },
    },),
    it({
      name: 'installs the repository\'s pinned tools in the recipe when --needs pinned-tools asks for them',
      fn: async () => {
        const { androidDigest, pins, } = await readToolchainPins({ root: REPO_ROOT, },);
        const without = (await runCommitPreparationScriptOf({
          androidDigest,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },)).join('\n',);
        const withNeed = (await runCommitPreparationScriptOf({
          androidDigest,
          needsPinnedTools: true,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },)).join('\n',);
        expect(withNeed,).toContain('chromapm.ts install --frozen-lockfile',);
        expect(without,).not.toContain('chromapm.ts install --frozen-lockfile',);
      },
    },),
  ],
},);
