/**
 Controls for leaving out a provider whose machines cannot meet a need, before
 anything is rented.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createGcloudRunCommitPort,
  keepingNoNewTemplate,
  providersWithoutTheNeed,
  refuseANeedTheProviderLacks,
} from '../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
} from '../fixture.cli-harness.ts';
import { it, } from '../fixture.test-limits.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
} from './beam/fixture.beam-world.ts';

/**
 Runs one template save and one removal through a port that keeps no new
 template, and answers what reached the provider.

 @param templatePresent - whether the template stood before the run

 @returns the saves that reached the provider and whether the removal said the state was saved

 @example
 ```ts
 const { saves, savedAtTheEnd } = await throughThePort({ templatePresent: false });
 ```
 */
async function throughThePort({ templatePresent, }: { readonly templatePresent: boolean; },): Promise<{
  readonly saves: number;
  readonly savedAtTheEnd: boolean;
}> {
  /**
   What reached the provider.
   */
  const seen = {
    savedAtTheEnd: false,
    saves: 0,
  };
  const port = keepingNoNewTemplate({
    ...createGcloudRunCommitPort(),
    createTemplate: async function save(): Promise<void> {
      seen.saves += 1;
    },
    destroyMachine: async function end({ templateSaved, },): Promise<void> {
      seen.savedAtTheEnd = templateSaved;
    },
  },);
  await port.createTemplate({
    machineName: 'wt-1',
    templateName: 'wt',
    templatePresent,
  },);
  await port.destroyMachine({
    name: 'wt-1',
    templatePresent,
    templateSaved: true,
  },);
  return seen;
}

await describe({
  name: 'needs a provider cannot meet',
  children: [
    it({
      name: 'leaves out Beam and Hetzner for KVM and nobody for a kernel of its own',
      fn: async () => {
        expect([...providersWithoutTheNeed({
          needs: ['own-kernel', 'kvm',],
          providers: ['gcloud', 'beam', 'ovh', 'hetzner',],
        },).keys(),],).toEqual(['beam', 'hetzner',],);
        expect(providersWithoutTheNeed({ needs: ['own-kernel',], providers: ['beam', 'hetzner',], },).size,).toBe(0,);
      },
    },),
    it({
      name: 'leaves out a provider whose system lacks the desktop packages and names both systems',
      fn: async () => {
        expect([...providersWithoutTheNeed({
          needs: ['desktop',],
          providers: ['beam', 'beam-container', 'gcloud', 'libvirt', 'aws',],
        },).keys(),],).toEqual(['beam', 'beam-container',],);
        let caught: unknown;
        try {
          refuseANeedTheProviderLacks({ needs: ['desktop',], provider: 'beam', },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        const { message, } = caught as Error;
        expect(message,).toContain('Ubuntu 24.04',);
        expect(message,).toContain('Ubuntu 26.04',);
        expect(message,).toContain('--backend gcloud',);
        expect(message,).toContain('--backend libvirt',);
        expect(message,).toContain('--backend auto',);
      },
    },),
    it({
      name: 'leaves out only a provider whose known image is older than the need, and asks podman for the image of this run',
      fn: async () => {
        expect(providersWithoutTheNeed({
          needs: ['desktop',],
          providers: ['hetzner', 'ovh', 'gcloud-run',],
        },).size,).toBe(0,);
        expect(providersWithoutTheNeed({
          needs: ['pinned-tools',],
          providers: ['beam', 'beam-container',],
        },).has('beam',),).toBe(false,);
        expect(providersWithoutTheNeed({
          needs: ['qml',],
          providers: ['beam-container',],
        },).has('beam-container',),).toBe(true,);
        expect(providersWithoutTheNeed({
          image: 'docker.io/library/ubuntu:22.04',
          needs: ['qml',],
          providers: ['podman',],
        },).get('podman',) ?? '',).toContain('Ubuntu 22.04',);
        expect(providersWithoutTheNeed({
          image: 'docker.io/library/ubuntu:26.04',
          needs: ['qml',],
          providers: ['podman',],
        },).size,).toBe(0,);
        expect(providersWithoutTheNeed({
          image: 'a-custom-template',
          needs: ['desktop',],
          providers: ['libvirt',],
        },).size,).toBe(0,);
      },
    },),
    ...[{ provider: 'beam', system: 'Ubuntu 24.04', }, { provider: 'beam-container', system: 'Ubuntu 22.04', },].map(function refusedDesktopBackend({
      provider,
      system,
    },) {
      return it({
        name: `refuses a named ${provider} run-commit that needs the desktop before asking any provider`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          const state = await prepareBeamWorld({
            machines: {},
            sandbox,
            scenario: {},
          },);
          await writeFile(join(sandbox.home, 'chromapm.lock.json',), '{}\n',);
          const ran = await runCli({
            args: ['--backend', provider, 'run-commit', '--needs', 'desktop', '--', 'true',],
            backendWords: [],
            cwd: sandbox.home,
            env: beamEnv({ state, },),
            sandbox,
          },);
          expect(ran.exitCode,).not.toBe(0,);
          expect(ran.stderr,).toContain('nothing was rented',);
          expect(ran.stderr,).toContain(system,);
          expect(ran.stderr,).toContain('Ubuntu 26.04',);
          expect(await beamCalls({ state, },),).toEqual([],);
        },
      },);
    },),
    ...[
      ['create', '--needs-vm', 'kvm', 'dev-01',],
      ['run', '--needs-vm', 'kvm', '--', 'true',],
      ['run-commit', '--needs-vm', 'kvm', '--', 'true',],
    ].map(function refusedCommand(args,) {
      return it({
        name: `refuses a Beam machine for a ${args[0] ?? ''} that needs KVM and asks Beam nothing`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          const state = await prepareBeamWorld({
            machines: {},
            sandbox,
            scenario: {},
          },);
          const ran = await runCli({
            args: ['--backend', 'beam', ...args,],
            backendWords: [],
            env: beamEnv({ state, },),
            sandbox,
          },);
          expect(ran.exitCode,).not.toBe(0,);
          expect(ran.stderr,).toContain('no /dev/kvm',);
          expect(await beamCalls({ state, },),).toEqual([],);
        },
      },);
    },),
    ...[
      ['create', '--needs-vm', 'kvm', 'dev-01',],
      ['run', '--needs-vm', 'kvm', '--', 'true',],
    ].map(function refusedAtHetzner(args,) {
      return it({
        name: `refuses a Hetzner server for a ${args[0] ?? ''} that needs KVM before it reads a token`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          const ran = await runCli({
            args: ['--backend', 'hetzner', ...args,],
            backendWords: [],
            // Empty, so that a job let through ends here and never at Hetzner.
            env: { HCLOUD_TOKEN: '', },
            sandbox,
          },);
          expect(ran.exitCode,).not.toBe(0,);
          expect(ran.stderr,).toContain('nothing was rented',);
          expect(ran.stderr,).toContain('no /dev/kvm',);
          expect(ran.stderr,).not.toContain('HCLOUD_TOKEN',);
        },
      },);
    },),
    it({
      name: 'keeps no new template of a job a container could have run, and still renews one that stood',
      fn: async () => {
        expect(await throughThePort({ templatePresent: false, },),).toEqual({ savedAtTheEnd: false, saves: 0, },);
        expect(await throughThePort({ templatePresent: true, },),).toEqual({ savedAtTheEnd: true, saves: 1, },);
      },
    },),
  ],
},);
