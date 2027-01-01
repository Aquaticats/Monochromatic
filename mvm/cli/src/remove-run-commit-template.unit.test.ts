/**
 The explicit command that removes a kept `run-commit` template on each backend,
 and the refusals and hints around it.

 Every provider is a stand-in: the local backend runs the fake `virsh` over a
 disposable home, the Google Cloud backend runs its `gcloud` stand-in, and the
 Beam backend runs its `beam` stand-in. No machine, disk or template is made at
 any provider.

 @module
 */

import {
  link,
  mkdir,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BEAM_FULL_NAME_MAX_CHARS,
  PROVIDER_RECORD_VERSION,
  readProcessNamespace,
  readProcessStartId,
} from '../dist/final/node/index.mjs';
import {
  createSandbox,
  fakeVirshEnv,
  runCli,
  type Sandbox,
} from './fixture.cli-harness.ts';
import {
  entriesUnder,
} from './fixture.cloud-cli-harness.ts';
import {
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
  standInMachine,
} from './backend/beam/fixture.beam-world.ts';
import {
  gcloudEnv,
  prepareGcloudWorld,
  readGcloudWorld,
} from './backend/gcloud/fixture.gcloud-world.ts';
import { qcow2Header, } from './fixture.qcow2-header.ts';
import { it, } from './fixture.test-limits.ts';

//region Helpers

/**
 Folder where the local backend keeps one qcow2 template per worktree.

 @param sandbox - sandbox whose home holds the folder

 @returns absolute folder path
 */
function localTemplatesDirectory(sandbox: Sandbox,): string {
  return join(
    sandbox.home,
    '.local',
    'share',
    'mvm',
    'run-commit',
  );
}

/**
 Writes one kept local run-commit template file.

 @param sandbox - sandbox whose home receives it

 @param name - template name

 @returns absolute path of the template file
 */
async function writeLocalTemplate({
  name,
  sandbox,
}: {
  readonly name: string;
  readonly sandbox: Sandbox;
},): Promise<string> {
  /**
   Folder holding local run-commit templates.
   */
  const directory = localTemplatesDirectory(sandbox,);
  await mkdir(
    directory,
    { recursive: true, },
  );
  /**
   Path of the template file.
   */
  const path = join(
    directory,
    `${name}.qcow2`,
  );
  await writeFile(
    path,
    'warm template\n',
  );
  return path;
}

/**
 Folder where the local backend keeps provider records.

 @param sandbox - sandbox whose home holds the folder

 @returns absolute folder path
 */
function providerRecordsDirectory(sandbox: Sandbox,): string {
  return join(
    sandbox.home,
    '.local',
    'share',
    'mvm',
    'provider-records',
  );
}

/**
 Writes one machine's run-owned provider record under a sandbox's home.

 @param sandbox - sandbox whose home receives it

 @param machineName - machine name without mvm's prefix

 @param owner - owner process number and start time the record names
 */
async function writeRunRecord({
  machineName,
  owner,
  sandbox,
}: {
  readonly machineName: string;
  readonly owner: {
    readonly pid: number;
    readonly processNamespace: string;
    readonly processStart: string;
  };
  readonly sandbox: Sandbox;
},): Promise<void> {
  /**
   Folder holding provider records.
   */
  const directory = providerRecordsDirectory(sandbox,);
  await mkdir(
    directory,
    { recursive: true, },
  );
  await writeFile(
    join(
      directory,
      `${machineName}.json`,
    ),
    JSON.stringify({
      attempt: `record-of-${machineName}`,
      createdAt: new Date()
        .toISOString(),
      name: machineName,
      owner: 'run',
      pid: owner.pid,
      ...((owner.processNamespace === '') ? {} : { processNamespace: owner.processNamespace, }),
      processStart: owner.processStart,
      provider: 'libvirt',
      state: 'creating',
      version: PROVIDER_RECORD_VERSION,
    },),
  );
}

/**
 Writes a run-commit lock link held by this test process for one template.

 @param sandbox - sandbox whose home receives the lock

 @param templateName - template name the lock guards
 */
async function writeLiveTemplateLock({
  sandbox,
  templateName,
}: {
  readonly sandbox: Sandbox;
  readonly templateName: string;
},): Promise<void> {
  /**
   Folder holding run-commit lock links.
   */
  const directory = join(
    sandbox.home,
    '.local',
    'share',
    'mvm',
    'run-commit-locks',
  );
  await mkdir(
    directory,
    { recursive: true, },
  );
  /**
   Start time of this test process.
   */
  const startId = await readProcessStartId(process.pid,);
  /**
   Process namespace of this test process.
   */
  const namespaceId = await readProcessNamespace();
  /**
   Owner text the lock link points at.
   */
  const ownerText = `mvm-run-commit-lock pid=${String(process.pid,)} start=${startId} token=fixtureholder${
    (namespaceId === '') ? '' : `@ns=${namespaceId}`
  }`;
  await symlink(
    ownerText,
    join(
      directory,
      `${templateName}.lock`,
    ),
  );
}

/**
 The zone every Google Cloud stand-in case searches.

 @returns one zone record
 */
function standInZones(): readonly {
  readonly name: string;
  readonly region: string;
}[] {
  return [{
    name: 'northamerica-northeast1-a',
    region: 'northamerica-northeast1',
  },];
}

//endregion Helpers

await describe({
  name: 'removing a kept run-commit template',
  concurrency: 1,
  children: [
    //region The libvirt backend

    describe({
      name: 'on the libvirt backend',
      children: [
        it({
          name: 'removes the kept template and says what it removed',
          fn: async () => {
            await using sandbox = await createSandbox({ domains: [], },);
            /**
             Path of the template the command must remove.
             */
            const templatePath = await writeLocalTemplate({
              name: 'wt-keep',
              sandbox,
            },);
            const removed = await runCli({
              args: ['remove-template', 'wt-keep',],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(removed.exitCode,).toBe(0,);
            expect(removed.stdout,).toContain('removed',);
            expect(removed.stdout,).toContain('wt-keep',);
            expect(removed.stdout,).toContain(templatePath,);
            expect(await entriesUnder({ path: localTemplatesDirectory(sandbox,), },),).toEqual([],);
          },
        },),
        it({
          name: 'exits nonzero when it removed nothing',
          fn: async () => {
            await using sandbox = await createSandbox({ domains: [], },);
            const missing = await runCli({
              args: ['remove-template', 'wt-missing',],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(missing.exitCode,).toBe(1,);
            expect(missing.stderr,).toContain('no kept run-commit template named wt-missing',);
            expect(missing.stderr,).toContain('nothing was removed',);
          },
        },),
        it({
          name: 'refuses a name that is a machine instead, and names the command that ends it',
          fn: async () => {
            await using sandbox = await createSandbox({
              domains: [{
                name: 'mvm-dev',
                state: 'running',
              },],
            },);
            const refused = await runCli({
              args: ['remove-template', 'dev',],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(refused.exitCode,).toBe(1,);
            expect(refused.stderr,).toContain('not a kept run-commit template',);
            expect(refused.stderr,).toContain('machine');
            expect(refused.stderr,).toContain('mvm --backend libvirt destroy dev',);
          },
        },),
        it({
          name: 'refuses a template a machine still uses and leaves it whole',
          fn: async () => {
            await using sandbox = await createSandbox({ domains: [], },);
            /**
             Path of the kept template.
             */
            const templatePath = await writeLocalTemplate({
              name: 'wt-busy',
              sandbox,
            },);
            /**
             Hidden backing link one run-commit machine records.
             */
            const linkPath = join(
              localTemplatesDirectory(sandbox,),
              '.wt-busy.wt-e1a2b3c4.backing.qcow2',
            );
            await link(
              templatePath,
              linkPath,
            );
            /**
             Folder of the machine whose disk is an overlay on the template.
             */
            const machineFolder = join(
              sandbox.vms,
              'wt-e1a2b3c4',
            );
            await mkdir(
              machineFolder,
              { recursive: true, },
            );
            await writeFile(
              join(
                machineFolder,
                'disk.qcow2',
              ),
              qcow2Header(linkPath,),
            );
            const refused = await runCli({
              args: ['remove-template', 'wt-busy',],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(refused.exitCode,).toBe(1,);
            expect(refused.stderr,).toContain('still used by');
            expect(refused.stderr,).toContain('wt-e1a2b3c4',);
            expect(refused.stderr,).toContain('nothing was removed',);
            expect(await entriesUnder({ path: localTemplatesDirectory(sandbox,), },),)
              .toContain('wt-busy.qcow2',);
          },
        },),
        it({
          name: 'removes the stale backing link of a machine that does not exist and the template with it',
          fn: async () => {
            await using sandbox = await createSandbox({ domains: [], },);
            /**
             Path of the kept template from the issue's case.
             */
            const templatePath = await writeLocalTemplate({
              name: 'wt-stale',
              sandbox,
            },);
            /**
             Hidden backing link a cut-off run left between link and definition.
             */
            const linkPath = join(
              localTemplatesDirectory(sandbox,),
              '.wt-stale.wt-e1a2b3c4.backing.qcow2',
            );
            await link(
              templatePath,
              linkPath,
            );
            const removed = await runCli({
              args: ['remove-template', 'wt-stale',],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(removed.exitCode === 0 ? '' : removed.stderr,).toBe('',);
            expect(removed.exitCode,).toBe(0,);
            expect(removed.stdout,).toContain('removed',);
            expect(removed.stdout,).toContain('wt-stale',);
            expect(await entriesUnder({ path: localTemplatesDirectory(sandbox,), },),).toEqual([],);
          },
        },),
        it({
          name: 'keeps the template and its link while a live run is still making the machine',
          fn: async () => {
            await using sandbox = await createSandbox({ domains: [], },);
            await writeLocalTemplate({
              name: 'wt-making',
              sandbox,
            },);
            await link(
              join(
                localTemplatesDirectory(sandbox,),
                'wt-making.qcow2',
              ),
              join(
                localTemplatesDirectory(sandbox,),
                '.wt-making.wt-e1a2b3c4.backing.qcow2',
              ),
            );
            await writeRunRecord({
              machineName: 'wt-e1a2b3c4',
              owner: {
                pid: process.pid,
                processNamespace: await readProcessNamespace(),
                processStart: await readProcessStartId(process.pid,),
              },
              sandbox,
            },);
            const refused = await runCli({
              args: ['remove-template', 'wt-making',],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(refused.exitCode,).toBe(1,);
            expect(refused.stderr,).toContain('still used by a live run-commit making machine(s) wt-e1a2b3c4',);
            expect(refused.stderr,).toContain('mvm --backend libvirt remove-template wt-making',);
            expect(refused.stderr,).not.toContain('destroy wt-e1a2b3c4',);
            expect(refused.stderr,).toContain('nothing was removed',);
            expect(await entriesUnder({ path: localTemplatesDirectory(sandbox,), },),).toContain('wt-making.qcow2',);
            expect(await entriesUnder({ path: localTemplatesDirectory(sandbox,), },),)
              .toContain('.wt-making.wt-e1a2b3c4.backing.qcow2',);
          },
        },),
        it({
          name: 'keeps a template whose lock a live run holds and names the command that works after it',
          fn: async () => {
            await using sandbox = await createSandbox({ domains: [], },);
            await writeLocalTemplate({
              name: 'wt-locked',
              sandbox,
            },);
            await writeLiveTemplateLock({
              sandbox,
              templateName: 'wt-locked',
            },);
            const refused = await runCli({
              args: ['remove-template', 'wt-locked',],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(refused.exitCode,).toBe(1,);
            expect(refused.stderr,).toContain('still used by a live run-commit holding its lock',);
            expect(refused.stderr,).toContain('mvm --backend libvirt remove-template wt-locked',);
            expect(refused.stderr,).toContain('nothing was removed',);
            expect(await entriesUnder({ path: localTemplatesDirectory(sandbox,), },),)
              .toEqual(['wt-locked.qcow2',],);
          },
        },),
        it({
          name: 'refuses a template whose linked machine libvirt defines and names the destroy command that works',
          fn: async () => {
            await using sandbox = await createSandbox({
              domains: [{
                name: 'mvm-wt-e1a2b3c4',
                state: 'running',
              },],
            },);
            await writeLocalTemplate({
              name: 'wt-defined',
              sandbox,
            },);
            await link(
              join(
                localTemplatesDirectory(sandbox,),
                'wt-defined.qcow2',
              ),
              join(
                localTemplatesDirectory(sandbox,),
                '.wt-defined.wt-e1a2b3c4.backing.qcow2',
              ),
            );
            const refused = await runCli({
              args: ['remove-template', 'wt-defined',],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(refused.exitCode,).toBe(1,);
            expect(refused.stderr,).toContain('still used by machine(s) wt-e1a2b3c4',);
            expect(refused.stderr,).toContain('mvm --backend libvirt destroy wt-e1a2b3c4',);
            expect(refused.stderr,).not.toContain('destroy <name>',);
            expect(refused.stderr,).toContain('nothing was removed',);
            expect(await entriesUnder({ path: localTemplatesDirectory(sandbox,), },),).toContain('wt-defined.qcow2',);
            expect(await entriesUnder({ path: localTemplatesDirectory(sandbox,), },),)
              .toContain('.wt-defined.wt-e1a2b3c4.backing.qcow2',);
          },
        },),
        it({
          name: 'leftovers names only the template remove-template removes, not the one a machine uses',
          fn: async () => {
            await using sandbox = await createSandbox({
              domains: [{
                name: 'mvm-wt-e1a2b3c4',
                state: 'running',
              },],
            },);
            await writeLocalTemplate({
              name: 'wt-used',
              sandbox,
            },);
            await writeLocalTemplate({
              name: 'wt-free',
              sandbox,
            },);
            await link(
              join(
                localTemplatesDirectory(sandbox,),
                'wt-used.qcow2',
              ),
              join(
                localTemplatesDirectory(sandbox,),
                '.wt-used.wt-e1a2b3c4.backing.qcow2',
              ),
            );
            const listed = await runCli({
              args: ['leftovers',],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(listed.exitCode,).toBe(0,);
            expect(listed.stdout,).toContain('mvm --backend libvirt remove-template wt-free',);
            expect(listed.stdout,).not.toContain('mvm --backend libvirt remove-template wt-used',);
            const used = await runCli({
              args: ['remove-template', 'wt-used',],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(used.exitCode,).toBe(1,);
            expect(used.stderr,).toContain('mvm --backend libvirt destroy wt-e1a2b3c4',);
            const free = await runCli({
              args: ['remove-template', 'wt-free',],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(free.exitCode,).toBe(0,);
            expect(await entriesUnder({ path: localTemplatesDirectory(sandbox,), },),).toEqual([
              '.wt-used.wt-e1a2b3c4.backing.qcow2',
              'wt-used.qcow2',
            ],);
          },
        },),
        it({
          name: 'destroy given a template name says it is a template and names remove-template',
          fn: async () => {
            await using sandbox = await createSandbox({ domains: [], },);
            await writeLocalTemplate({
              name: 'wt-keep',
              sandbox,
            },);
            const refused = await runCli({
              args: ['destroy', 'wt-keep',],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(refused.exitCode,).toBe(1,);
            expect(refused.stderr,).toContain('run-commit template');
            expect(refused.stderr,).toContain('mvm --backend libvirt remove-template wt-keep',);
            expect(await entriesUnder({ path: localTemplatesDirectory(sandbox,), },),)
              .toEqual(['wt-keep.qcow2',],);
          },
        },),
        it({
          name: 'leftovers gives every kind its own removing command',
          fn: async () => {
            await using sandbox = await createSandbox({ domains: [], },);
            await writeLocalTemplate({
              name: 'wt-keep',
              sandbox,
            },);
            await mkdir(
              join(
                sandbox.vms,
                'left-over',
              ),
              { recursive: true, },
            );
            const listed = await runCli({
              args: ['leftovers',],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(listed.exitCode,).toBe(0,);
            expect(listed.stdout,).toContain('mvm --backend libvirt remove-template wt-keep',);
            expect(listed.stdout,).toContain('mvm --backend libvirt destroy left-over',);
            expect(listed.stdout,).not.toContain('`mvm destroy <name>` ends the remains',);
          },
        },),
        it({
          name: 'destroy ends a machine a person named when a kept template carries the same name, and leaves the template',
          fn: async () => {
            await using sandbox = await createSandbox({
              domains: [{
                name: 'mvm-memory-rented-e0123',
                state: 'running',
              },],
            },);
            /**
             Template name shared with the machine.
             */
            const templateName = 'memory-rented-e0123';
            await writeLocalTemplate({
              name: templateName,
              sandbox,
            },);
            const destroyed = await runCli({
              args: ['destroy', templateName,],
              env: fakeVirshEnv(sandbox,),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(destroyed.stdout,).toContain(`VM ${templateName} destroyed`,);
            expect(await entriesUnder({ path: localTemplatesDirectory(sandbox,), },),)
              .toEqual([`${templateName}.qcow2`,],);
          },
        },),
      ],
    },),

    //endregion The libvirt backend

    //region The Google Cloud backend

    describe({
      name: 'on the gcloud backend',
      children: [
        it({
          name: 'removes the kept template disk and says what it removed',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Template name carried by the disk label.
             */
            const templateName = 'wt-keep';
            /**
             State directory of the stand-in world.
             */
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [{
                  labels: {
                    mvm: 'true',
                    'mvm-template': templateName,
                  },
                  name: `mvm-${templateName}`,
                  zone: 'northamerica-northeast1-a',
                },],
                instances: [],
                zones: standInZones(),
              },
            },);
            const removed = await runCli({
              args: ['remove-template', templateName,],
              backendWords: ['--backend', 'gcloud',],
              env: gcloudEnv({ state, },),
              sandbox,
            },);
            expect(removed.exitCode,).toBe(0,);
            expect(removed.stdout,).toContain('removed',);
            expect(removed.stdout,).toContain(`mvm-${templateName}`,);
            const world = await readGcloudWorld({ state, },);
            expect(world.disks ?? [],).toEqual([],);
          },
        },),
        it({
          name: 'exits nonzero when it removed nothing',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory of the stand-in world with no template.
             */
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [],
                instances: [],
                zones: standInZones(),
              },
            },);
            const missing = await runCli({
              args: ['remove-template', 'wt-missing',],
              backendWords: ['--backend', 'gcloud',],
              env: gcloudEnv({ state, },),
              sandbox,
            },);
            expect(missing.exitCode,).toBe(1,);
            expect(missing.stderr,).toContain('no kept run-commit template named wt-missing',);
            expect(missing.stderr,).toContain('nothing was removed',);
          },
        },),
        it({
          name: 'refuses an unlabelled disk and a machine, naming what each is instead',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory holding an unlabelled disk and a machine.
             */
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [{
                  labels: { mvm: 'true', },
                  name: 'mvm-plain',
                  zone: 'northamerica-northeast1-a',
                },],
                instances: [{
                  machineType: 'n4-highcpu-4',
                  name: 'mvm-dev',
                  zone: 'northamerica-northeast1-a',
                },],
                zones: standInZones(),
              },
            },);
            const plain = await runCli({
              args: ['remove-template', 'plain',],
              backendWords: ['--backend', 'gcloud',],
              env: gcloudEnv({ state, },),
              sandbox,
            },);
            expect(plain.exitCode,).toBe(1,);
            expect(plain.stderr,).toContain('no kept run-commit template named plain',);
            expect(plain.stderr,).toContain('mvm-plain');
            expect(plain.stderr,).toContain('not');
            const machine = await runCli({
              args: ['remove-template', 'dev',],
              backendWords: ['--backend', 'gcloud',],
              env: gcloudEnv({ state, },),
              sandbox,
            },);
            expect(machine.exitCode,).toBe(1,);
            expect(machine.stderr,).toContain('machine named mvm-dev');
            expect(machine.stderr,).toContain('mvm --backend gcloud destroy dev',);
          },
        },),
        it({
          name: 'refuses a template a machine still uses and leaves it',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Template name carried by the kept disk.
             */
            const templateName = 'wt-busy';
            /**
             Full disk name the machine has attached.
             */
            const diskName = `mvm-${templateName}`;
            /**
             State directory with the attached template disk.
             */
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [{
                  labels: {
                    mvm: 'true',
                    'mvm-template': templateName,
                  },
                  name: diskName,
                  zone: 'northamerica-northeast1-a',
                },],
                instances: [{
                  disks: [diskName,],
                  machineType: 'n4-highcpu-4',
                  name: 'mvm-wt-e1a2b3c4',
                  zone: 'northamerica-northeast1-a',
                },],
                zones: standInZones(),
              },
            },);
            const refused = await runCli({
              args: ['remove-template', templateName,],
              backendWords: ['--backend', 'gcloud',],
              env: gcloudEnv({ state, },),
              sandbox,
            },);
            expect(refused.exitCode,).toBe(1,);
            expect(refused.stderr,).toContain('still used by');
            expect(refused.stderr,).toContain('mvm-wt-e1a2b3c4',);
            expect(refused.stderr,).toContain('nothing was removed',);
            const world = await readGcloudWorld({ state, },);
            expect(world.disks ?? [],).toHaveLength(1,);
          },
        },),
        it({
          name: 'destroy given a template name or its disk name says it is a template and names remove-template',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Template name carried by the kept disk.
             */
            const templateName = 'wt-keep';
            /**
             State directory with one kept template disk.
             */
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [{
                  labels: {
                    mvm: 'true',
                    'mvm-template': templateName,
                  },
                  name: `mvm-${templateName}`,
                  zone: 'northamerica-northeast1-a',
                },],
                instances: [],
                zones: standInZones(),
              },
            },);
            for (const word of [templateName, `mvm-${templateName}`,]) {
              // oxlint-disable-next-line no-await-in-loop -- two refusals of one world, each named
              const refused = await runCli({
                args: ['destroy', word,],
                backendWords: ['--backend', 'gcloud',],
                env: gcloudEnv({ state, },),
                sandbox,
              },);
              expect(refused.exitCode,).toBe(1,);
              expect(refused.stderr,).toContain('run-commit template');
              expect(refused.stderr,).toContain(`mvm --backend gcloud remove-template ${templateName}`,);
            }
            const world = await readGcloudWorld({ state, },);
            expect(world.disks ?? [],).toHaveLength(1,);
          },
        },),
        it({
          name: 'leftovers gives every kind its own removing command',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Template name carried by the kept disk.
             */
            const templateName = 'wt-keep';
            /**
             State directory holding one kept template disk.
             */
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [{
                  labels: {
                    mvm: 'true',
                    'mvm-template': templateName,
                  },
                  name: `mvm-${templateName}`,
                  zone: 'northamerica-northeast1-a',
                },],
                instances: [],
                zones: standInZones(),
              },
            },);
            await mkdir(
              join(
                sandbox.vms,
                'left-over',
              ),
              { recursive: true, },
            );
            const listed = await runCli({
              args: ['leftovers',],
              backendWords: ['--backend', 'gcloud',],
              env: gcloudEnv({ state, },),
              sandbox,
            },);
            expect(listed.exitCode,).toBe(0,);
            expect(listed.stdout,).toContain(`mvm --backend gcloud remove-template ${templateName}`,);
            expect(listed.stdout,).toContain('mvm --backend gcloud destroy left-over',);
            expect(listed.stdout,).not.toContain('`mvm destroy <name>` ends the remains',);
          },
        },),
        it({
          name: 'destroy ends a machine a person named when a kept template disk carries the same name, and leaves the template disk',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Name shared by the machine and the kept template.
             */
            const name = 'memory-rented-e0123';
            /**
             Full name Google Cloud lists both under.
             */
            const fullName = `mvm-${name}`;
            /**
             State directory holding one machine and one kept template disk of the same name.
             */
            const state = await prepareGcloudWorld({
              sandbox,
              world: {
                disks: [{
                  labels: {
                    mvm: 'true',
                    'mvm-template': name,
                  },
                  name: fullName,
                  zone: 'northamerica-northeast1-a',
                },],
                instances: [{
                  machineType: 'n4-highcpu-4',
                  name: fullName,
                  status: 'RUNNING',
                  zone: 'northamerica-northeast1-b',
                },],
                zones: [{
                  name: 'northamerica-northeast1-a',
                  region: 'northamerica-northeast1',
                }, {
                  name: 'northamerica-northeast1-b',
                  region: 'northamerica-northeast1',
                },],
              },
            },);
            const destroyed = await runCli({
              args: ['destroy', name,],
              backendWords: ['--backend', 'gcloud',],
              env: gcloudEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(destroyed.stdout,).toContain(`VM ${name} destroyed`,);
            const world = await readGcloudWorld({ state, },);
            expect(world.instances ?? [],).toEqual([],);
            expect(world.disks ?? [],).toHaveLength(1,);
            expect(world.disks?.[0]?.name,).toBe(fullName,);
          },
        },),
      ],
    },),

    //endregion The Google Cloud backend

    //region The Beam backend

    describe({
      name: 'on the beam backend',
      children: [
        it({
          name: 'removes the kept Beam template and says what it removed',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory holding one Beam template.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: { templates: { 'wt-keep': true, }, },
            },);
            const removed = await runCli({
              args: ['remove-template', 'wt-keep',],
              backendWords: ['--backend', 'beam',],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(removed.exitCode,).toBe(0,);
            expect(removed.stdout,).toContain('removed',);
            expect(removed.stdout,).toContain('wt-keep',);
            const world = await readBeamWorld({ state, },);
            expect(world.templates ?? {},).toEqual({},);
          },
        },),
        it({
          name: 'removes a kept Beam template whose name is as long as Beam allows for templates',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Longest template name Beam takes; mvm's machine prefix does not count against it.
             */
            const longest = 'wt-'.padEnd(
              BEAM_FULL_NAME_MAX_CHARS,
              'a',
            );
            /**
             State directory holding that one template.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: { templates: { [longest]: true, }, },
            },);
            const removed = await runCli({
              args: ['remove-template', longest,],
              backendWords: ['--backend', 'beam',],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(removed.stderr,).not.toContain('name limit',);
            expect(removed.exitCode,).toBe(0,);
            const world = await readBeamWorld({ state, },);
            expect(world.templates ?? {},).toEqual({},);
          },
        },),
        it({
          name: 'exits nonzero when it removed nothing',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory holding no templates.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: { templates: {}, },
            },);
            const missing = await runCli({
              args: ['remove-template', 'wt-missing',],
              backendWords: ['--backend', 'beam',],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(missing.exitCode,).toBe(1,);
            expect(missing.stderr,).toContain('no kept run-commit template named wt-missing',);
            expect(missing.stderr,).toContain('nothing was removed',);
          },
        },),
        it({
          name: 'refuses a machine name as not a template and names the command that ends it',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory holding one machine and no template.
             */
            const state = await prepareBeamWorld({
              machines: {
                'mvm-dev': standInMachine({
                  memoryGiB: 4,
                  name: 'mvm-dev',
                  tier: 'spot',
                  vcpus: 2,
                },),
              },
              sandbox,
            },);
            const refused = await runCli({
              args: ['remove-template', 'dev',],
              backendWords: ['--backend', 'beam',],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(refused.exitCode,).toBe(1,);
            expect(refused.stderr,).toContain('no kept run-commit template named dev',);
            expect(refused.stderr,).toContain('machine named mvm-dev');
            expect(refused.stderr,).toContain('mvm --backend beam destroy dev',);
          },
        },),
        it({
          name: 'refuses a template a machine still uses and leaves it',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Template name the machine booted from.
             */
            const templateName = 'wt-busy';
            /**
             State directory holding the template and its machine.
             */
            const state = await prepareBeamWorld({
              machines: {
                'mvm-wt-e1a2b3c4': {
                  ...standInMachine({
                    memoryGiB: 4,
                    name: 'mvm-wt-e1a2b3c4',
                    tier: 'spot',
                    vcpus: 2,
                  },),
                  template: templateName,
                },
              },
              sandbox,
              scenario: { templates: { [templateName]: true, }, },
            },);
            const refused = await runCli({
              args: ['remove-template', templateName,],
              backendWords: ['--backend', 'beam',],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(refused.exitCode,).toBe(1,);
            expect(refused.stderr,).toContain('still used by');
            expect(refused.stderr,).toContain('mvm-wt-e1a2b3c4',);
            expect(refused.stderr,).toContain('nothing was removed',);
            const world = await readBeamWorld({ state, },);
            expect(world.templates ?? {},).toEqual({ [templateName]: true, },);
          },
        },),
        it({
          name: 'destroy given a template name says it is a template and names remove-template',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory holding one template.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: { templates: { 'wt-keep': true, }, },
            },);
            const refused = await runCli({
              args: ['destroy', 'wt-keep',],
              backendWords: ['--backend', 'beam',],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(refused.exitCode,).toBe(1,);
            expect(refused.stderr,).toContain('run-commit template');
            expect(refused.stderr,).toContain('mvm --backend beam remove-template wt-keep',);
            const world = await readBeamWorld({ state, },);
            expect(world.templates ?? {},).toEqual({ 'wt-keep': true, },);
          },
        },),
        it({
          name: 'leftovers lists kept templates and folders with their own removing commands',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory holding one template.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: { templates: { 'wt-keep': true, }, },
            },);
            await mkdir(
              join(
                sandbox.vms,
                'left-over',
              ),
              { recursive: true, },
            );
            const listed = await runCli({
              args: ['leftovers',],
              backendWords: ['--backend', 'beam',],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(listed.exitCode,).toBe(0,);
            expect(listed.stdout,).toContain('run-commit template wt-keep');
            expect(listed.stdout,).toContain('mvm --backend beam remove-template wt-keep',);
            expect(listed.stdout,).toContain('mvm --backend beam destroy left-over',);
            expect(listed.stdout,).not.toContain('`mvm destroy <name>` ends the remains',);
          },
        },),
        it({
          name: 'destroy ends a machine a person named when a kept template carries the same name, and leaves the template',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Name shared by the machine and the kept template.
             */
            const name = 'memory-rented-e0123';
            /**
             State directory holding one machine and one kept template of the same name.
             */
            const state = await prepareBeamWorld({
              machines: {
                [`mvm-${name}`]: standInMachine({
                  memoryGiB: 4,
                  name: `mvm-${name}`,
                  tier: 'spot',
                  vcpus: 2,
                },),
              },
              sandbox,
              scenario: { templates: { [name]: true, }, },
            },);
            const destroyed = await runCli({
              args: ['destroy', name,],
              backendWords: ['--backend', 'beam',],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(destroyed.exitCode,).toBe(0,);
            expect(destroyed.stdout,).toContain(`VM ${name} destroyed`,);
            const world = await readBeamWorld({ state, },);
            expect(world.machines ?? {},).toEqual({},);
            expect(world.templates ?? {},).toEqual({ [name]: true, },);
          },
        },),
      ],
    },),

    //endregion The Beam backend
  ],
},);
