/**
 Controls for the local `libvirt` port of the provider-neutral `run-commit`
 core: per-worktree qcow2 templates under `~/.local/share/mvm/run-commit/`, a
 first run from the base template, later runs backed by the hidden template
 link, atomic template replacement, result pull over both file routes, the
 guest command stream, and the cleanup the destroy and leftovers output names.

 No libvirt domain, qemu-img process or guest is started here: the four local
 operations and qemu-img are stand-ins over disposable folders.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  access,
  mkdtempDisposable,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import type {
  Backend,
  CreatedMachine,
  ExecResult,
  LibvirtRunCommitOperations,
} from '../../../dist/final/node/index.mjs';
import { assertMvmFoldersInsideHome, } from '../../fixture.mvm-folders-inside-home.ts';

//region Disposable home

/**
 Home directory for this test process; the package is loaded after it is set,
 so every folder it computed lives inside this directory.
 */
const home = await mkdtempDisposable(join(
  scratchRoot(),
  'mvm-libvirt-run-commit-home-',
),);
process.env.HOME = home.path;
process.env.XDG_CACHE_HOME = join(home.path, 'cache',);

const mvm = await import('../../../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home: home.path,
  mvmFolders: mvm,
},);
const {
  createContext,
  createLibvirtRunCommitPort,
  createProviderRecordStore,
  linkRunCommitTemplate,
  listLocalRunCommitTemplates,
  localRunCommitBackingLinkPath,
  localRunCommitTemplateLines,
  localRunCommitTemplatePath,
  PROVIDER_RECORD_VERSION,
  removeLocalRunCommitBackingLinks,
  removeLocalRunCommitTemplate,
  streamLocalRunCommitCommand,
} = mvm;

//endregion Disposable home

//region Stand-ins

/**
 What one stand-in local backend recorded.
 */
type StandInCalls = {
  readonly create: Parameters<Backend['create']>[0][];
  readonly destroy: Parameters<Backend['destroy']>[0][];
  readonly exec: Parameters<Backend['exec']>[0][];
  readonly pull: Parameters<Backend['pullFile']>[0][];
};

/**
 Builds the four local operations as stand-ins over an in-memory record.

 @param overrides - per-operation answers a case needs

 @returns the operations and the calls each recorded

 @example
 ```ts
 const { calls, operations } = standInOperations();
 ```
 */
function standInOperations(overrides: {
  readonly create?: (args: Parameters<Backend['create']>[0],) => Promise<CreatedMachine>;
  readonly destroy?: (args: Parameters<Backend['destroy']>[0],) => Promise<void>;
  readonly exec?: (args: Parameters<Backend['exec']>[0],) => Promise<ExecResult>;
  readonly pull?: (args: Parameters<Backend['pullFile']>[0],) => Promise<Buffer>;
} = {},): {
  readonly calls: StandInCalls;
  readonly operations: LibvirtRunCommitOperations;
} {
  /**
   Recorded calls of each operation.
   */
  const calls: StandInCalls = {
    create: [],
    destroy: [],
    exec: [],
    pull: [],
  };
  return {
    calls,
    operations: {
      async create(args,) {
        calls.create.push(args,);
        if (overrides.create !== undefined)
          return await overrides.create(args,);
        return {
          provider: 'libvirt',
          providerName: args.name,
          sizeLine: 'local size',
        };
      },
      async destroy(args,) {
        calls.destroy.push(args,);
        if (overrides.destroy !== undefined)
          await overrides.destroy(args,);
      },
      async exec(args,) {
        calls.exec.push(args,);
        if (overrides.exec !== undefined)
          return await overrides.exec(args,);
        return {
          exitCode: 0,
          stderr: '',
          stdout: '',
        };
      },
      async pullFile(args,) {
        calls.pull.push(args,);
        if (overrides.pull !== undefined)
          return await overrides.pull(args,);
        return Buffer.from('',);
      },
    },
  };
}

/**
 Writes one file with the given text.

 @param path - file path

 @param text - content to write

 @returns nothing
 */
async function writeText({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): Promise<void> {
  await writeFile(
    path,
    text,
  );
}

//endregion Stand-ins

await describe({
  name: 'the local libvirt run-commit port',
  concurrency: 1,
  children: [
    //region Templates

    describe({
      name: 'local run-commit templates',
      children: [
        it({
          name: 'names the template file under the templates folder and refuses a name that escapes it',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-templates-',
            ),);
            expect(
              localRunCommitTemplatePath({
                dir: directory.path,
                templateName: 'wt-0123456789ab',
              },),
            ).toBe(join(
              directory.path,
              'wt-0123456789ab.qcow2',
            ),);
            let caught: unknown;
            try {
              localRunCommitTemplatePath({
                dir: directory.path,
                templateName: '../evil',
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('invalid VM name',);
          },
        },),
        it({
          name: 'lists only visible qcow2 templates, ignoring part files, backing links and other files',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-templates-',
            ),);
            await writeFile(
              join(
                directory.path,
                'wt-b.qcow2',
              ),
              'b',
            );
            await writeFile(
              join(
                directory.path,
                'wt-a.qcow2',
              ),
              'a',
            );
            await writeFile(
              join(
                directory.path,
                '.wt-a.qcow2.part-123',
              ),
              'part',
            );
            await writeFile(
              join(
                directory.path,
                '.wt-a.wt-e1.backing.qcow2',
              ),
              'backing',
            );
            await writeFile(
              join(
                directory.path,
                'notes.txt',
              ),
              'notes',
            );
            expect(await listLocalRunCommitTemplates({ dir: directory.path, },),).toEqual([
              'wt-a',
              'wt-b',
            ],);
            /**
             Lines leftovers and destroy --all print for the kept templates.
             */
            const lines = await localRunCommitTemplateLines({ dir: directory.path, },);
            expect(lines,).toHaveLength(2,);
            expect(lines[0],).toContain('run-commit template wt-a',);
            expect(lines[0],).toContain('a warm cache, not a machine',);
            expect(lines[0],).not.toContain('remove the file',);
          },
        },),
        it({
          name: 'removes a template and its part files, and removes one machine backing link separately',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-templates-',
            ),);
            await writeFile(
              join(
                directory.path,
                'wt-a.qcow2',
              ),
              'a',
            );
            await writeFile(
              join(
                directory.path,
                '.wt-a.qcow2.part-123',
              ),
              'part',
            );
            await writeFile(
              join(
                directory.path,
                '.wt-a.wt-e1.backing.qcow2',
              ),
              'backing',
            );
            await writeFile(
              join(
                directory.path,
                '.wt-a.wt-e2.backing.qcow2',
              ),
              'backing',
            );
            await removeLocalRunCommitTemplate({
              dir: directory.path,
              templateName: 'wt-a',
            },);
            expect(await readdir(directory.path,),).toEqual([
              '.wt-a.wt-e1.backing.qcow2',
              '.wt-a.wt-e2.backing.qcow2',
            ],);
            await removeLocalRunCommitBackingLinks({
              dir: directory.path,
              machineName: 'wt-e1',
            },);
            expect(await readdir(directory.path,),).toEqual([ '.wt-a.wt-e2.backing.qcow2', ],);
          },
        },),
        it({
          name: 'links a template into a hidden backing path and refuses a missing template',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-templates-',
            ),);
            /**
             Path of the worktree template.
             */
            const templatePath = join(
              directory.path,
              'wt-a.qcow2',
            );
            await writeText({
              path: templatePath,
              text: 'base',
            },);
            /**
             Hidden link path one machine names.
             */
            const linkPath = localRunCommitBackingLinkPath({
              dir: directory.path,
              machineName: 'wt-e1a2b3c4',
              templateName: 'wt-a',
            },);
            await linkRunCommitTemplate({
              backingLinkPath: linkPath,
              templatePath,
            },);
            expect(await readFile(linkPath, 'utf8',),).toBe('base',);
            let caught: unknown;
            try {
              await linkRunCommitTemplate({
                backingLinkPath: join(
                  directory.path,
                  '.missing.backing.qcow2',
                ),
                templatePath: join(
                  directory.path,
                  'missing.qcow2',
                ),
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeDefined();
          },
        },),
      ],
    },),

    //endregion Templates

    //region Machine create and template save

    describe({
      name: 'creating and saving a local run-commit machine',
      children: [
        it({
          name: 'first run boots the ubuntu base without a backing template',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-port-',
            ),);
            /**
             Recording stand-in operations.
             */
            const { calls, operations } = standInOperations();
            /**
             Port over the disposable templates folder.
             */
            const port = createLibvirtRunCommitPort({
              diskPathOf: (name) => join(
                directory.path,
                `${name}.qcow2`,
              ),
              operations,
              templatesDirectory: directory.path,
            },);
            /**
             What the create answered.
             */
            const created = await port.createMachine({
              name: 'wt-e1a2b3c4',
              templateName: 'wt-0123456789ab',
              templatePresent: false,
            },);
            expect(created.provider,).toBe('libvirt',);
            expect(calls.create,).toHaveLength(1,);
            expect(calls.create[0]?.image,).toBe('ubuntu',);
            expect('backingTemplatePath' in (calls.create[0] ?? {}),).toBe(false,);
          },
        },),
        it({
          name: 'a later run boots through a hidden backing link to the worktree template',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-port-',
            ),);
            /**
             Path of the worktree template.
             */
            const templatePath = join(
              directory.path,
              'wt-0123456789ab.qcow2',
            );
            await writeText({
              path: templatePath,
              text: 'base',
            },);
            /**
             Recording stand-in operations.
             */
            const { calls, operations } = standInOperations();
            /**
             Port over the disposable templates folder.
             */
            const port = createLibvirtRunCommitPort({
              diskPathOf: (name) => join(
                directory.path,
                `${name}.qcow2`,
              ),
              operations,
              templatesDirectory: directory.path,
            },);
            await port.createMachine({
              name: 'wt-e1a2b3c4',
              templateName: 'wt-0123456789ab',
              templatePresent: true,
            },);
            /**
             Hidden backing path the create was handed.
             */
            const backing = calls.create[0]?.backingTemplatePath ?? '';
            expect(backing,).toBe(
              localRunCommitBackingLinkPath({
                dir: directory.path,
                machineName: 'wt-e1a2b3c4',
                templateName: 'wt-0123456789ab',
              },),
            );
            expect(await readFile(backing, 'utf8',),).toBe('base',);
          },
        },),
        it({
          name: 'the next run of a template removes the backing link a run killed between link and definition left',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-port-',
            ),);
            /**
             Path of the worktree template the killed run was making a machine from.
             */
            const templatePath = join(
              directory.path,
              'wt-0123456789ab.qcow2',
            );
            await writeText({
              path: templatePath,
              text: 'base',
            },);
            /**
             Backing link the killed run left before defining its machine.
             */
            const staleLinkPath = localRunCommitBackingLinkPath({
              dir: directory.path,
              machineName: 'wt-deadbeef',
              templateName: 'wt-0123456789ab',
            },);
            await linkRunCommitTemplate({
              backingLinkPath: staleLinkPath,
              templatePath,
            },);
            /**
             Child process that already ended, standing for the killed run's owner.
             */
            const ended = spawnSync(
              process.execPath,
              [ '--eval', '', ],
            );
            if (ended.pid === undefined)
              throw new Error('the stand-in for an ended process reported no process number',);
            /**
             Records written under the disposable home.
             */
            const records = createProviderRecordStore({
              dir: join(
                home.path,
                '.local',
                'share',
                'mvm',
                'provider-records',
              ),
            },);
            await records.writeCreating({
              attempt: 'killed-between-link-and-definition',
              createdAt: new Date()
                .toISOString(),
              name: 'wt-deadbeef',
              owner: 'run',
              pid: ended.pid,
              processStart: '',
              provider: 'libvirt',
              state: 'creating',
              version: PROVIDER_RECORD_VERSION,
            },);
            /**
             Recording stand-in operations of the next run.
             */
            const { operations, } = standInOperations();
            /**
             Port of the next run of this template.
             */
            const port = createLibvirtRunCommitPort({
              diskPathOf: (name) => join(
                directory.path,
                `${name}.qcow2`,
              ),
              operations,
              templatesDirectory: directory.path,
            },);
            await port.createMachine({
              name: 'wt-e1a2b3c4',
              templateName: 'wt-0123456789ab',
              templatePresent: true,
            },);
            expect(await readdir(directory.path,),)
              .not.toContain('.wt-0123456789ab.wt-deadbeef.backing.qcow2',);
            expect(await readdir(directory.path,),)
              .toContain('.wt-0123456789ab.wt-e1a2b3c4.backing.qcow2',);
          },
        },),
        it({
          name: 'refuses a listed template whose qcow2 file is gone, making no machine',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-port-',
            ),);
            /**
             Recording stand-in operations.
             */
            const { calls, operations } = standInOperations();
            /**
             Port over the disposable templates folder.
             */
            const port = createLibvirtRunCommitPort({
              diskPathOf: (name) => join(
                directory.path,
                `${name}.qcow2`,
              ),
              operations,
              templatesDirectory: directory.path,
            },);
            let caught: unknown;
            try {
              await port.createMachine({
                name: 'wt-e1a2b3c4',
                templateName: 'wt-0123456789ab',
                templatePresent: true,
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('wt-0123456789ab.qcow2',);
            expect(calls.create,).toHaveLength(0,);
          },
        },),
        it({
          name: 'removes the hidden backing link when the create fails',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-port-',
            ),);
            await writeText({
              path: join(
                directory.path,
                'wt-0123456789ab.qcow2',
              ),
              text: 'base',
            },);
            /**
             Recording stand-in operations whose create refuses.
             */
            const { operations } = standInOperations({
              create: () => Promise.reject(new Error('no space left on device',),),
            },);
            /**
             Port over the disposable templates folder.
             */
            const port = createLibvirtRunCommitPort({
              diskPathOf: (name) => join(
                directory.path,
                `${name}.qcow2`,
              ),
              operations,
              templatesDirectory: directory.path,
            },);
            let caught: unknown;
            try {
              await port.createMachine({
                name: 'wt-e1a2b3c4',
                templateName: 'wt-0123456789ab',
                templatePresent: true,
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('no space left',);
            expect(await readdir(directory.path,),).toEqual([ 'wt-0123456789ab.qcow2', ],);
          },
        },),
        it({
          name: 'saves the machine disk as the template by an atomic rename after stopping the guest',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-port-',
            ),);
            /**
             Path of the worktree template the save replaces.
             */
            const templatePath = join(
              directory.path,
              'wt-0123456789ab.qcow2',
            );
            await writeText({
              path: templatePath,
              text: 'old-template',
            },);
            /**
             Path of the machine's own disk.
             */
            const diskPath = join(
              directory.path,
              'wt-e1a2b3c4.disk.qcow2',
            );
            await writeText({
              path: diskPath,
              text: 'machine-disk',
            },);
            /**
             Recording stand-in operations.
             */
            const { calls, operations } = standInOperations();
            /**
             Names of the machines the port stopped gracefully.
             */
            const stopped: string[] = [];
            /**
             qemu-img arguments the conversion asked for.
             */
            const qemuArgs: (readonly string[])[] = [];
            /**
             Port over the disposable templates folder.
             */
            const port = createLibvirtRunCommitPort({
              diskPathOf: () => diskPath,
              operations,
              qemuImg: async function convert(args,) {
                qemuArgs.push(args,);
                /**
                 Output path qemu-img writes.
                 */
                const destination = args.at(-1,);
                if (destination === undefined)
                  throw new Error('qemu-img convert got no output path',);
                await writeText({
                  path: destination,
                  text: 'new-template',
                },);
                return '';
              },
              stopMachine: async function stop({ name, },) {
                stopped.push(name,);
              },
              templatesDirectory: directory.path,
            },);
            await port.createMachine({
              name: 'wt-e1a2b3c4',
              templateName: 'wt-0123456789ab',
              templatePresent: true,
            },);
            await port.createTemplate({
              machineName: 'wt-e1a2b3c4',
              templateName: 'wt-0123456789ab',
              templatePresent: true,
            },);
            expect(stopped,).toEqual([ 'wt-e1a2b3c4', ],);
            expect(qemuArgs[0]?.slice(
              0,
              3,
            ),).toEqual([
              'convert',
              '-O',
              'qcow2',
            ],);
            expect(qemuArgs[0]?.[3],).toBe(diskPath,);
            expect(await readFile(templatePath, 'utf8',),).toBe('new-template',);
            expect(port.templateIsReplacedAtomically,).toBe(true,);
            await port.destroyMachine({
              name: 'wt-e1a2b3c4',
              templatePresent: true,
              templateSaved: true,
            },);
            expect(calls.destroy,).toEqual([ { word: 'wt-e1a2b3c4', }, ],);
            expect(await readdir(directory.path,),).toEqual([
              'wt-0123456789ab.qcow2',
              'wt-e1a2b3c4.disk.qcow2',
            ],);
          },
        },),
        it({
          name: 'a failed conversion leaves the old template whole and removes its part file',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-port-',
            ),);
            /**
             Path of the worktree template the failed save leaves whole.
             */
            const templatePath = join(
              directory.path,
              'wt-0123456789ab.qcow2',
            );
            await writeText({
              path: templatePath,
              text: 'old-template',
            },);
            /**
             Path of the machine's own disk.
             */
            const diskPath = join(
              directory.path,
              'wt-e1a2b3c4.disk.qcow2',
            );
            await writeText({
              path: diskPath,
              text: 'machine-disk',
            },);
            /**
             Recording stand-in operations.
             */
            const { operations } = standInOperations();
            /**
             Port whose conversion writes a partial file and then fails.
             */
            const port = createLibvirtRunCommitPort({
              diskPathOf: () => diskPath,
              operations,
              qemuImg: async function halfConvert(args,) {
                /**
                 Output path qemu-img wrote part of.
                 */
                const destination = args.at(-1,);
                if (destination === undefined)
                  throw new Error('qemu-img convert got no output path',);
                await writeText({
                  path: destination,
                  text: 'partial',
                },);
                throw new Error('the disk could not be converted',);
              },
              stopMachine: () => Promise.resolve(),
              templatesDirectory: directory.path,
            },);
            await port.createMachine({
              name: 'wt-e1a2b3c4',
              templateName: 'wt-0123456789ab',
              templatePresent: true,
            },);
            let caught: unknown;
            try {
              await port.createTemplate({
                machineName: 'wt-e1a2b3c4',
                templateName: 'wt-0123456789ab',
                templatePresent: true,
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('could not be converted',);
            expect(await readFile(templatePath, 'utf8',),).toBe('old-template',);
            /**
             Entries beside the template, with no hidden part file left.
             */
            const entries = await readdir(directory.path,);
            expect(entries.some(function isPart(entry,) {
              return entry.startsWith('.wt-0123456789ab.qcow2.part-',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses saving a template for a machine the port never created',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-port-',
            ),);
            /**
             Port with no created machine.
             */
            const port = createLibvirtRunCommitPort({
              operations: standInOperations().operations,
              templatesDirectory: directory.path,
            },);
            let caught: unknown;
            try {
              await port.createTemplate({
                machineName: 'wt-e1a2b3c4',
                templateName: 'wt-0123456789ab',
                templatePresent: true,
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('no local run-commit machine named wt-e1a2b3c4',);
          },
        },),
      ],
    },),

    //endregion Machine create and template save

    //region Port operations

    describe({
      name: 'local port operations',
      children: [
        it({
          name: 'names the provider, validates names and is recoverable on a capacity failure but not a request refusal',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-port-',
            ),);
            /**
             Port over the disposable templates folder.
             */
            const port = createLibvirtRunCommitPort({
              operations: standInOperations().operations,
              templatesDirectory: directory.path,
            },);
            expect(port.kind,).toBe('libvirt',);
            expect(port.fullNameOf('wt-e1a2b3c4',),).toBe('wt-e1a2b3c4',);
            port.validateName('wt-e1a2b3c4',);
            let caught: unknown;
            try {
              port.validateName('../evil',);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            /**
             A local capacity refusal.
             */
            const capacityError = new Error('no space left on device',);
            /**
             A request refusal.
             */
            const requestError = new Error('invalid VM name',);
            expect(port.isRecoverableCreateFailure(capacityError,),).toBe(true,);
            expect(port.isRecoverableCreateFailure(requestError,),).toBe(false,);
            expect(port.mayStillStandSentence('wt-e1a2b3c4',),).toContain('mvm --backend libvirt destroy wt-e1a2b3c4',);
            expect(await port.listTemplates(),).toEqual([],);
          },
        },),
        it({
          name: 'streams the guest command output and returns its exit code',
          fn: async ctx => {
            /**
             Standard output capture.
             */
            const stdout = ctx.sinon.stub(process.stdout, 'write',);
            stdout.returns(true,);
            /**
             Standard error capture.
             */
            const stderr = ctx.sinon.stub(process.stderr, 'write',);
            stderr.returns(true,);
            /**
             Recording stand-in whose exec answers output and status 7.
             */
            const { calls, operations } = standInOperations({
              exec: () => Promise.resolve({
                exitCode: 7,
                stderr: 'err-text',
                stdout: 'out-text',
              },),
            },);
            /**
             Exit status of the streamed command.
             */
            const exitCode = await streamLocalRunCommitCommand({
              execute: operations.exec,
              name: 'wt-e1a2b3c4',
              words: [
                'sh',
                '-c',
                'exit 7',
              ],
            },);
            expect(exitCode,).toBe(7,);
            expect(calls.exec,).toHaveLength(1,);
            expect(stdout.args.flat().join(''),).toContain('out-text',);
            expect(stderr.args.flat().join(''),).toContain('err-text',);
          },
        },),
        it({
          name: 'answers 130 when the run is already aborted, without running the command',
          fn: async () => {
            /**
             Recording stand-in operations.
             */
            const { calls, operations } = standInOperations();
            /**
             Exit status of the aborted run.
             */
            const exitCode = await streamLocalRunCommitCommand({
              execute: operations.exec,
              name: 'wt-e1a2b3c4',
              signal: AbortSignal.abort(),
              words: [ 'true', ],
            },);
            expect(exitCode,).toBe(130,);
            expect(calls.exec,).toHaveLength(0,);
          },
        },),
        it({
          name: 'answers 130 when a signal interrupts a running command',
          fn: async () => {
            /**
             Abort controller of this run.
             */
            const controller = new AbortController();
            /**
             Recording stand-in whose exec never answers before the abort.
             */
            const { operations } = standInOperations({
              exec: () => new Promise<ExecResult>(() => {
                // A long guest command that only the abort interrupts; the promise never settles.
              },),
            },);
            /**
             Pending streamed command.
             */
            const pending = streamLocalRunCommitCommand({
              execute: operations.exec,
              name: 'wt-e1a2b3c4',
              signal: controller.signal,
              words: [ 'sleep', '3600', ],
            },);
            controller.abort();
            expect(await pending,).toBe(130,);
          },
        },),
        it({
          name: 'throws the exec failure when the command could not be run',
          fn: async () => {
            /**
             Recording stand-in whose exec throws.
             */
            const { operations } = standInOperations({
              exec: () => Promise.reject(new Error('guest agent did not answer',),),
            },);
            let caught: unknown;
            try {
              await streamLocalRunCommitCommand({
                execute: operations.exec,
                name: 'wt-e1a2b3c4',
                words: [ 'true', ],
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('guest agent did not answer',);
          },
        },),
        it({
          name: 'pulls a result straight through the guest agent on a guest without a shared directory',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-port-',
            ),);
            /**
             Recording stand-in operations returning the result bytes.
             */
            const { calls, operations } = standInOperations({
              pull: () => Promise.resolve(Buffer.from('report',),),
            },);
            /**
             Port whose machine recorded the guest-agent route.
             */
            const port = createLibvirtRunCommitPort({
              fileTransferRouteFor: () => Promise.resolve('guest-agent',),
              operations,
              templatesDirectory: directory.path,
            },);
            /**
             Pulled bytes.
             */
            const bytes = await port.pullFile({
              guestPath: '/root/mvm-run-commit/repository/report.txt',
              name: 'wt-e1a2b3c4',
            },);
            expect(bytes.toString('utf8',),).toBe('report',);
            expect(calls.exec,).toHaveLength(0,);
            expect(calls.pull,).toEqual([
              {
                guestPath: '/root/mvm-run-commit/repository/report.txt',
                name: 'wt-e1a2b3c4',
              },
            ],);
          },
        },),
        it({
          name: 'copies a result into the guest shared mount before pulling on a virtiofs guest',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-port-',
            ),);
            /**
             Recording stand-in operations.
             */
            const { calls, operations } = standInOperations({
              pull: () => Promise.resolve(Buffer.from('report',),),
            },);
            /**
             Port whose machine recorded the virtiofs route.
             */
            const port = createLibvirtRunCommitPort({
              fileTransferRouteFor: () => Promise.resolve('virtiofs',),
              operations,
              templatesDirectory: directory.path,
            },);
            /**
             Pulled bytes.
             */
            const bytes = await port.pullFile({
              guestPath: '/root/mvm-run-commit/repository/report.txt',
              name: 'wt-e1a2b3c4',
            },);
            expect(bytes.toString('utf8',),).toBe('report',);
            expect(calls.exec,).toEqual([
              {
                name: 'wt-e1a2b3c4',
                words: [
                  'cp',
                  '--',
                  '/root/mvm-run-commit/repository/report.txt',
                  '/mnt/shared/report.txt',
                ],
              },
            ],);
            expect(calls.pull,).toEqual([
              {
                guestPath: '/mnt/shared/report.txt',
                name: 'wt-e1a2b3c4',
              },
            ],);
          },
        },),
        it({
          name: 'refuses a result the guest could not copy into its shared mount',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-port-',
            ),);
            /**
             Recording stand-in whose guest cp fails.
             */
            const { calls, operations } = standInOperations({
              exec: () => Promise.resolve({
                exitCode: 1,
                stderr: 'cp: cannot stat',
                stdout: '',
              },),
            },);
            /**
             Port whose machine recorded the virtiofs route.
             */
            const port = createLibvirtRunCommitPort({
              fileTransferRouteFor: () => Promise.resolve('virtiofs',),
              operations,
              templatesDirectory: directory.path,
            },);
            let caught: unknown;
            try {
              await port.pullFile({
                guestPath: '/root/mvm-run-commit/repository/report.txt',
                name: 'wt-e1a2b3c4',
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('the guest cp exited 1: cp: cannot stat',);
            expect(calls.pull,).toHaveLength(0,);
          },
        },),
        it({
          name: 'lists and removes templates the destroy and leftovers paths report',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-templates-',
            ),);
            await writeText({
              path: join(
                directory.path,
                'wt-a.qcow2',
              ),
              text: 'a',
            },);
            /**
             Port over the disposable templates folder.
             */
            const port = createLibvirtRunCommitPort({
              operations: standInOperations().operations,
              templatesDirectory: directory.path,
            },);
            expect(await port.listTemplates(),).toEqual([ 'wt-a', ],);
            await port.removeTemplate({ templateName: 'wt-a', },);
            expect(await port.listTemplates(),).toEqual([],);
          },
        },),
        it({
          name: 'keeps the hidden backing link when destroy fails and removes it once destroy answers',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'mvm-libvirt-port-',
            ),);
            await writeText({
              path: join(
                directory.path,
                'wt-0123456789ab.qcow2',
              ),
              text: 'base',
            },);
            /**
             Recording stand-in whose destroy refuses first.
             */
            const { operations } = standInOperations({
              destroy: () => Promise.reject(new Error('libvirt still defines the domain',),),
            },);
            /**
             Port over the disposable templates folder.
             */
            const port = createLibvirtRunCommitPort({
              diskPathOf: (name) => join(
                directory.path,
                `${name}.qcow2`,
              ),
              operations,
              templatesDirectory: directory.path,
            },);
            await port.createMachine({
              name: 'wt-e1a2b3c4',
              templateName: 'wt-0123456789ab',
              templatePresent: true,
            },);
            let caught: unknown;
            try {
              await port.destroyMachine({
                name: 'wt-e1a2b3c4',
                templatePresent: true,
                templateSaved: true,
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            /**
             Hidden link still keeping the running machine's base whole.
             */
            const linkPath = localRunCommitBackingLinkPath({
              dir: directory.path,
              machineName: 'wt-e1a2b3c4',
              templateName: 'wt-0123456789ab',
            },);
            expect(await readFile(linkPath, 'utf8',),).toBe('base',);
            /**
             Recording stand-in whose destroy confirms the machine gone.
             */
            const { operations: succeeding } = standInOperations();
            /**
             Port over the same folder whose destroy succeeds.
             */
            const retry = createLibvirtRunCommitPort({
              operations: succeeding,
              templatesDirectory: directory.path,
            },);
            await retry.destroyMachine({
              name: 'wt-e1a2b3c4',
              templatePresent: true,
              templateSaved: true,
            },);
            let accessError: unknown;
            try {
              await access(linkPath,);
            }
            catch (error: unknown) {
              accessError = error;
            }
            expect(accessError,).toBeInstanceOf(Error,);
            expect((accessError as { code?: string; }).code,).toBe('ENOENT',);
          },
        },),
        it({
          name: 'builds the default virtual provider ports with a libvirt port',
          fn: async () => {
            /**
             Default context over this package's own providers and ports.
             */
            const context = createContext({},);
            expect(context.runCommitPorts.get('libvirt',)?.kind,).toBe('libvirt',);
            expect(context.runCommitPorts.get('podman',)?.kind,).toBe('podman',);
          },
        },),
      ],
    },),

    //endregion Port operations
  ],
},);
