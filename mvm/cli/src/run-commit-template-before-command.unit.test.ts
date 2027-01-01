/**
 Controls for a kept `run-commit` template holding only what setup made: the
 provider saves it after setup succeeded and before the caller's command starts,
 saves nothing from a failed setup, and saves nothing from a run whose
 connection to the machine was lost.

 Every case runs the built `mvm` against the Beam or Google Cloud stand-in, in a
 disposable home. No provider machine is made.

 @module
 */

import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  GCLOUD_STREAM_GIVE_UP_ENV,
  RUN_COMMIT_NO_RECORD_EXIT_STATUS,
  RUN_COMMIT_SETUP_MARKER,
} from '../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
} from './fixture.cli-harness.ts';
import { copyGitRepository, } from './fixture.git-repository.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
} from './backend/beam/fixture.beam-world.ts';
import {
  gcloudCalls,
  gcloudEnv,
  gcloudHostKeyEnv,
  prepareGcloudWorld,
  readGcloudWorld,
} from './backend/gcloud/fixture.gcloud-world.ts';
import { it, } from './fixture.test-limits.ts';

const GIT_DIRECTORY = '/usr/bin';

/**
 How long a stream without any record is tried again in these cases, so a lost connection is given up at once.
 */
const STREAM_GIVE_UP_MS = '900';

/**
 Makes one checkout whose commit is pushed to a bare remote, copied from the
 process's shared pushed repository.

 @param sandbox - sandbox holding the fixture
 */
async function gitFixture(sandbox: {
  readonly home: string;
},): Promise<{
  readonly commit: string;
  readonly work: string;
}> {
  return await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
}

/**
 Environment that reaches one stand-in and the host's Git.

 @param base - stand-in environment
 */
function cliEnvironment(base: Record<string, string>,): Record<string, string> {
  return {
    ...base,
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    PATH: `/usr/bin:${base.PATH ?? ''}`,
  };
}

await describe({
  name: 'run-commit saves the template after setup and before the command',
  concurrency: 1,
  children: [
    it({
      name: 'on Beam saves the template once, after the command, so its snapshot never stands in the command\'s way',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture(sandbox,);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {},
        },);
        const result = await runCli({
          args: ['run-commit', '--', 'echo hi',],
          backendWords: ['--backend', 'beam',],
          env: cliEnvironment(beamEnv({ state, },),),
          sandbox: { ...sandbox, },
          cwd: fixture.work,
        },);
        expect(result.exitCode,).toBe(0,);
        const calls = (await beamCalls({ state, },)).map(function lineOf(call,) {
          return call.join(' ',);
        },);
        const setupAt = calls.findIndex(function isSetup(call,) {
          return call.includes('vm exec') && call.includes(RUN_COMMIT_SETUP_MARKER,);
        },);
        const templateAt = calls.findIndex(function isTemplate(call,) {
          return call.includes('vm template create',);
        },);
        const commandAt = calls.findIndex(function isCommand(call,) {
          return call.includes('vm exec') && call.includes('echo hi',) && (!call.includes(RUN_COMMIT_SETUP_MARKER,));
        },);
        expect(setupAt,).toBeGreaterThanOrEqual(0,);
        expect(commandAt,).toBeGreaterThan(setupAt,);
        expect(templateAt,).toBeGreaterThan(commandAt,);
        expect(calls.filter(function isTemplate(call,) {
          return call.includes('vm template create',);
        },),).toHaveLength(1,);
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.templates ?? {},),).toHaveLength(1,);
      },
    },),
    it({
      name: 'on Beam saves no template when its setup phase fails',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture(sandbox,);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            execContainsReplies: [{
              contains: RUN_COMMIT_SETUP_MARKER,
              exit_code: 125,
              stderr: 'apt failed\n',
              stdout: '',
            },],
          },
        },);
        const result = await runCli({
          args: ['run-commit', '--', 'echo hi',],
          backendWords: ['--backend', 'beam',],
          env: cliEnvironment(beamEnv({ state, },),),
          sandbox: { ...sandbox, },
          cwd: fixture.work,
        },);
        expect(result.exitCode,).toBe(125,);
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.templates ?? {},),).toEqual([],);
        const calls = await beamCalls({ state, },);
        expect(calls.some(function isTemplate(call,) {
          return call.includes('vm') && call.includes('template',) && call.includes('create',);
        },),).toBe(false,);
      },
    },),
    it({
      name: 'on Beam saves no template when the connection is lost during the command',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture(sandbox,);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            execContainsReplies: [{
              contains: 'echo lost',
              exit_code: 255,
              stderr: 'connection closed\n',
              stdout: '',
            },],
          },
        },);
        const result = await runCli({
          args: ['run-commit', '--', 'echo lost',],
          backendWords: ['--backend', 'beam',],
          env: cliEnvironment(beamEnv({ state, },),),
          sandbox: { ...sandbox, },
          cwd: fixture.work,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('connection to the machine was lost',);
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.templates ?? {},),).toEqual([],);
      },
    },),
    it({
      name: 'on Google Cloud labels the disk as template after setup and before the command, with no snapshot',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture(sandbox,);
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
            ],
            zones: [{ name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },],
          },
        },);
        const result = await runCli({
          args: ['run-commit', '--', 'echo hi',],
          backendWords: ['--backend', 'gcloud',],
          env: cliEnvironment({
            ...gcloudEnv({ state, },),
            ...await gcloudHostKeyEnv({ sandbox, },),
          },),
          sandbox: { ...sandbox, },
          cwd: fixture.work,
        },);
        expect(result.exitCode,).toBe(0,);
        const calls = (await gcloudCalls({ state, },)).map(function lineOf(call,) {
          return call.join(' ',);
        },);
        const setupAt = calls.findIndex(function isSetup(call,) {
          return call.includes('compute ssh') && call.includes(RUN_COMMIT_SETUP_MARKER,);
        },);
        const labelAt = calls.findIndex(function isLabel(call,) {
          return call.includes('compute disks update') && call.includes('--update-labels=mvm-template=');
        },);
        const commandAt = calls.findIndex(function isCommand(call,) {
          return call.includes('compute ssh') && call.includes('echo hi',) && (!call.includes(RUN_COMMIT_SETUP_MARKER,));
        },);
        expect(setupAt,).toBeGreaterThanOrEqual(0,);
        expect(labelAt,).toBeGreaterThan(setupAt,);
        expect(commandAt,).toBeGreaterThan(labelAt,);
        expect(calls.some(function isSnapshot(call,) {
          return call.includes('compute snapshots create',);
        },),).toBe(false,);
        expect(calls.some(function isPublish(call,) {
          return call.includes('compute disks create') && call.includes('--source-snapshot=',);
        },),).toBe(false,);
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.snapshots ?? [],).toEqual([],);
        expect(world.disks ?? [],).toHaveLength(1,);
        expect(world.disks?.[0]?.labels?.['mvm-template'],).toBeTruthy();
      },
    },),
    it({
      name: 'on Google Cloud saves no template when its setup phase fails',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture(sandbox,);
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
            ],
            sshContainsReplies: [{
              contains: RUN_COMMIT_SETUP_MARKER,
              exit_code: 125,
              stderr: 'apt failed\n',
              stdout: '',
            },],
            zones: [{ name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },],
          },
        },);
        const result = await runCli({
          args: ['run-commit', '--', 'echo hi',],
          backendWords: ['--backend', 'gcloud',],
          env: cliEnvironment({
            ...gcloudEnv({ state, },),
            ...await gcloudHostKeyEnv({ sandbox, },),
          },),
          sandbox: { ...sandbox, },
          cwd: fixture.work,
        },);
        expect(result.exitCode,).toBe(125,);
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.disks ?? [],).toEqual([],);
        expect(world.snapshots ?? [],).toEqual([],);
      },
    },),
    it({
      name: 'on Google Cloud saves no template when the connection is lost during the command',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture(sandbox,);
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
            ],
            sshContainsReplies: [{
              contains: 'echo lost',
              exit_code: 255,
              stderr: 'Connection closed\n',
              stdout: '',
            },],
            zones: [{ name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },],
          },
        },);
        const result = await runCli({
          args: ['run-commit', '--', 'echo lost',],
          backendWords: ['--backend', 'gcloud',],
          env: cliEnvironment({
            ...gcloudEnv({ state, },),
            ...await gcloudHostKeyEnv({ sandbox, },),
            [GCLOUD_STREAM_GIVE_UP_ENV]: STREAM_GIVE_UP_MS,
          },),
          sandbox: { ...sandbox, },
          cwd: fixture.work,
        },);
        expect(result.exitCode,).toBe(RUN_COMMIT_NO_RECORD_EXIT_STATUS,);
        expect(result.stderr,).toContain('connection to the machine was lost',);
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.disks ?? [],).toEqual([],);
        expect(world.snapshots ?? [],).toEqual([],);
      },
    },),
    it({
      name: 'on Google Cloud throws an existing template disk away when a later run loses its connection',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture(sandbox,);
        const templateName = 'wt-existing';
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            disks: [{
              labels: { 'mvm-template': templateName, mvm: 'true', },
              name: `mvm-${templateName}`,
              zone: 'northamerica-northeast1-a',
            },],
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
            ],
            sshContainsReplies: [{
              contains: 'echo lost',
              exit_code: 255,
              stderr: 'Connection closed\n',
              stdout: '',
            },],
            zones: [{ name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },],
          },
        },);
        const ran = await runCli({
          args: ['run-commit', '--name', templateName, '--', 'echo lost',],
          backendWords: ['--backend', 'gcloud',],
          env: cliEnvironment({
            ...gcloudEnv({ state, },),
            ...await gcloudHostKeyEnv({ sandbox, },),
            [GCLOUD_STREAM_GIVE_UP_ENV]: STREAM_GIVE_UP_MS,
          },),
          sandbox: { ...sandbox, },
          cwd: fixture.work,
        },);
        expect(ran.exitCode,).toBe(RUN_COMMIT_NO_RECORD_EXIT_STATUS,);
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.snapshots ?? [],).toEqual([],);
        expect(world.disks ?? [],).toEqual([],);
      },
    },),
    it({
      name: 'on Google Cloud passes over a template disk its zone is still deleting and uses the ready one',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture(sandbox,);
        const templateName = 'wt-race';
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            disks: [
              {
                labels: { 'mvm-template': templateName, mvm: 'true', },
                name: `mvm-${templateName}`,
                status: 'DELETING',
                zone: 'northamerica-northeast1-a',
              },
              {
                labels: { 'mvm-template': templateName, mvm: 'true', },
                name: `mvm-${templateName}`,
                status: 'READY',
                zone: 'northamerica-northeast1-b',
              },
            ],
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
              { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-b', },
            ],
            zones: [
              { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
              { name: 'northamerica-northeast1-b', region: 'northamerica-northeast1', status: 'UP', },
            ],
          },
        },);
        const result = await runCli({
          args: ['run-commit', '--name', templateName, '--', 'true',],
          backendWords: ['--backend', 'gcloud',],
          env: cliEnvironment({
            ...gcloudEnv({ state, },),
            ...await gcloudHostKeyEnv({ sandbox, },),
          },),
          sandbox: { ...sandbox, },
          cwd: fixture.work,
        },);
        expect(result.exitCode,).toBe(0,);
        const creates = await gcloudCalls({ state, },);
        const instanceCreate = creates.find(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(instanceCreate?.join(' ',),).toContain('--zone=northamerica-northeast1-b',);
      },
    },),
    it({
      name: 'on Google Cloud replaces a listed template whose disk is gone in one line and makes a new one',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture(sandbox,);
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            diskListsBeforeGone: 1,
            disks: [{
              labels: { 'mvm-template': 'wt-gone', mvm: 'true', },
              name: 'mvm-wt-gone',
              zone: 'northamerica-northeast1-a',
            },],
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
            ],
            zones: [{ name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },],
          },
        },);
        const result = await runCli({
          args: ['run-commit', '--name', 'wt-gone', '--', 'true',],
          backendWords: ['--backend', 'gcloud',],
          env: cliEnvironment({
            ...gcloudEnv({ state, },),
            ...await gcloudHostKeyEnv({ sandbox, },),
          },),
          sandbox: { ...sandbox, },
          cwd: fixture.work,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('was listed but its disk is gone; making a new template disk',);
        expect(result.stderr,).not.toContain('was listed but its disk is no longer found in',);
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.disks ?? [],).toHaveLength(1,);
      },
    },),
  ],
},);
