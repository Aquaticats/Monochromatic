/**
 The Hyper-V dev-tools base pieces that need no host: its recipe-bearing file
 name, its one-day freshness, its command line and seed, and its host scripts.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  bakeMachineCreateScript,
  bakeMachineStateScript,
  bakeMachineWatchScript,
  bakeStatusScript,
  baseBakeUserData,
  baseFileNameAt,
  baseLengthScript,
  isStaleBase,
  parseBakeWatchAnswer,
} from '../../../dist/final/node/index.mjs';

//region Fixtures

/**
 Recipe digest the cases use, made-up hexadecimal characters.
 */
const DIGEST = '0123456789abcdef0123456789abcdef';

/**
 Moment the cases name a base for.
 */
const MADE_AT = new Date('2026-01-02T03:04:05.000Z',);

//endregion Fixtures

await describe({
  name: 'Hyper-V dev-tools base',
  children: [
    it({
      name: 'names a dev-tools base with its recipe digest and keeps a plain name without one',
      fn: async () => {
        expect(baseFileNameAt({ madeAt: MADE_AT }),)
          .toBe('ubuntu-24.04-amd64-20260102T030405Z.vhdx',);
        expect(baseFileNameAt({ digest: DIGEST, madeAt: MADE_AT }),)
          .toBe('ubuntu-24.04-amd64-20260102T030405Z-0123456789ab.vhdx',);
      },
    },),
    it({
      name: 'renews a base one day or more old',
      fn: async () => {
        /**
         Record of a base made at the fixed moment.
         */
        const record = {
          fileName: 'ubuntu-24.04-amd64.vhdx',
          madeAt: MADE_AT.toISOString(),
          sha256: 'abc',
          size: 12,
        };
        expect(isStaleBase({
          now: MADE_AT.getTime() + (25 * 3_600_000),
          record,
        },),).toBe(true,);
        expect(isStaleBase({
          now: MADE_AT.getTime() + (23 * 3_600_000),
          record,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'writes the shared recipe through the seed, clears traces and powers off',
      fn: async () => {
        /**
         Cloud-init user-data one bake writes.
         */
        const userData = baseBakeUserData({
          compiledFiles: [
            {
              bytes: new Uint8Array([1,]),
              guestName: 'git.tar.gz',
              isoName: 'mvm_git_tar_gz',
            },
          ],
          hostname: 'mvm-hv-bake',
          recipe: {
            digest: DIGEST,
            script: '#!/bin/sh\necho recipe-line',
          },
        },);
        expect(userData,).toContain('#cloud-config',);
        expect(userData,).toContain('/root/mvm-dev-tools-recipe.sh',);
        expect(userData,).toContain('echo recipe-line',);
        expect(userData,).toContain('/root/mvm-machine-traces-removal.sh',);
        expect(userData,).toContain('mvm_git_tar_gz',);
        expect(userData,).toContain('poweroff',);
        expect(userData,).toContain('/root/mvm-bake-run.sh',);
        expect(userData,).toContain('MVM_BAKE_RESULT FAILED',);
        expect(userData,).toContain('MVM_BAKE_RESULT OK',);
        expect(userData,).toContain('/boot/efi/mvm-bake-status',);
      },
    },),
    it({
      name: 'makes the bake machine directly on a copied 50 GB disk',
      fn: async () => {
        /**
         Create script one bake runs.
         */
        const script = bakeMachineCreateScript({
          basePath: String.raw`C:\ProgramData\mvm\base\new.vhdx`,
          folder: String.raw`C:\ProgramData\mvm\hyper-v-bake-1`,
          machineName: 'mvm-hv-bake-1',
          seedPath: String.raw`C:\ProgramData\mvm\hyper-v-bake-1\seed.iso`,
          sourceBase: String.raw`C:\ProgramData\mvm\base\old.vhdx`,
        },);
        expect(script,).toContain('-SizeBytes 50GB',);
        expect(script,).toContain('Copy-Item -LiteralPath',);
        expect(script,).toContain('-VHDPath',);
        expect(script,).not.toContain('-Differencing',);
      },
    },),
    it({
      name: 'reads a bake machine state, its base length and prints the digest name',
      fn: async () => {
        expect(bakeMachineStateScript({ machineId: 'id', },),).toContain('OFF',);
        expect(baseLengthScript({ file: String.raw`C:\b\a.vhdx`, },),).toContain('Length',);
      },
    },),
    it({
      name: 'watches the serial console for the guest bake result and parses its log lines',
      fn: async () => {
        const script = bakeMachineWatchScript({
          machineId: 'id',
          pipeName: 'mvm-bake-id',
          timeoutMs: 60_000,
        },);
        expect(script,).toContain('NamedPipeServerStream',);
        expect(script,).toContain('Set-VMComPort',);
        expect(script,).toContain('Start-VM',);
        expect(parseBakeWatchAnswer('LOG last line\nRESULT FAILED\n'),).toEqual({
          lines: ['last line',],
          result: 'FAILED',
        },);
        const status = bakeStatusScript({ accessFolder: String.raw`C:\m\result`, file: String.raw`C:\m\base.vhdx`, },);
        expect(status,).toContain('Mount-VHD',);
        expect(status,).toContain('Add-PartitionAccessPath',);
        expect(parseBakeWatchAnswer('RESULT TIMEOUT\n'),).toEqual({
          lines: [],
          result: 'TIMEOUT',
        },);
      },
    },),
  ],
},);
