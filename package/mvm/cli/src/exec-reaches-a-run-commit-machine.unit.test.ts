/**
 Controls for a machine a `run-commit` made: its printed name is the name the
 commands take, its provider metadata says which user and checkout the command
 ran as, and `exec` starts in that user and checkout or says which user and who
 owns the checkout.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  commandInRunCommitMachineOf,
  NO_RUN_COMMIT_COMMAND_CONTEXT,
  runCommitCommandContextOf,
  runCommitCommandUserOf,
  runCommitMachineLabels,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

/**
 The checkout a run-commit command works in.
 */
const CHECKOUT = '/root/mvm-run-commit/repository';

await describe({
  name: 'exec in a run-commit machine',
  children: [
    it({
      name: 'reads the user and checkout from the machine metadata and leaves a create machine alone',
      fn: async () => {
        expect(runCommitCommandContextOf({
          metadata: {},
        },),).toBe(NO_RUN_COMMIT_COMMAND_CONTEXT,);
        expect(runCommitCommandContextOf({
          metadata: { mvm: 'true', },
        },),).toBe(NO_RUN_COMMIT_COMMAND_CONTEXT,);
        expect(runCommitCommandContextOf({
          record: {},
        },),).toBe(NO_RUN_COMMIT_COMMAND_CONTEXT,);
        expect(runCommitCommandContextOf({
          metadata: { 'mvm-command-user': 'root', },
        },),).toEqual({
          directory: CHECKOUT,
          user: 'root',
        },);
        expect(runCommitCommandContextOf({
          metadata: { 'mvm-command-user': 'ubuntu', },
        },),).toEqual({
          directory: CHECKOUT,
          user: 'ubuntu',
        },);
      },
    },),
    it({
      name: 'names root by default and the normal account with --as-normal-user',
      fn: async () => {
        expect(runCommitCommandUserOf({ asNormalUser: false, },),).toBe('root',);
        expect(runCommitCommandUserOf({ asNormalUser: true, },),).toBe('ubuntu',);
      },
    },),
    it({
      name: 'marks a Google Cloud run-commit machine with its user and keeps a create machine bare',
      fn: async () => {
        const labels = runCommitMachineLabels({
          commandUser: 'ubuntu',
          hostMark: '0123456789abcdef',
          name: 'wt-e1a2b3c4',
          runName: 'wt-0123456789ab',
        },);
        expect(labels,).toContain('mvm-command-user=ubuntu',);
        expect(runCommitMachineLabels({
          hostMark: '0123456789abcdef',
          name: 'wt-e1a2b3c4',
          runName: 'wt-0123456789ab',
        },),).not.toContain('mvm-command-user',);
      },
    },),
    it({
      name: 'leaves a create machine command unchanged',
      fn: async () => {
        expect(commandInRunCommitMachineOf({
          command: 'uname -a',
        },),).toBe('uname -a',);
      },
    },),
    it({
      name: 'starts in the checkout as root or the normal account and names user and owner when it cannot',
      fn: async () => {
        const asRoot = commandInRunCommitMachineOf({
          command: 'id; pwd',
          context: {
            directory: CHECKOUT,
            user: 'root',
          },
        },);
        expect(asRoot,).toContain(CHECKOUT,);
        expect(asRoot,).toContain('sudo --non-interactive',);
        expect(asRoot,).toContain('the checkout is owned by',);
        const asUbuntu = commandInRunCommitMachineOf({
          command: 'id; pwd',
          context: {
            directory: CHECKOUT,
            user: 'ubuntu',
          },
        },);
        expect(asUbuntu,).toContain('runuser --user ubuntu',);
        expect(asUbuntu,).toContain(CHECKOUT,);
      },
    },),
  ],
},);
