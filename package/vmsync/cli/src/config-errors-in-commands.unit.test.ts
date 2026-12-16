/**
 A hand-edited config naming its own fault, and one bad config not stopping `vmsync list`.

 `status` must name the config file and the offending field instead of throwing a
 TypeError from deep in a command, and `list` must still print the readable VMs
 when another VM's config is malformed JSON or has the wrong shape.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import spawn, { type SubprocessError, } from 'nano-spawn';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/** Built bin path, beside the library barrel the unit suites import. */
const BIN_PATH = fileURLToPath(
  new URL('../dist/final/node/cli.mjs', import.meta.url,),
);

/** A complete config with no fault, used beside malformed configs. */
const VALID_CONFIG = JSON.stringify({
  name: 'good',
  importedFrom: '/fixture/source.qcow2',
  importedAt: '2026-01-01T00:00:00.000Z',
  diskSizeBytes: 1_048_576,
  boot: {
    memory: '4G',
    cpus: 4,
  },
  state: {
    synced: true,
    checksums: {
      qcow2: 'sha256:base',
      vhdx: 'sha256:vhdx',
    },
  },
},);

/** A config missing every required nested object, as a hand edit can leave it. */
const SHAPELESS_CONFIG = '{"name": "broken"}';

/** Text that is not JSONC at all. */
const MALFORMED_CONFIG = '{ bad json';

/**
 Writes a VM directory and its vmsync.jsonc content into a fixture home.

 @param options - fixture home, VM name, and exact config file text

 @returns path of the written config file
 */
async function writeVmConfig({
  home,
  name,
  text,
}: {
  readonly home: string;
  readonly name: string;
  readonly text: string;
}): Promise<string> {
  const dir = join(home, '.local', 'share', 'vmsync', name,);
  await mkdir(dir, { recursive: true, },);
  const configPath = join(dir, 'vmsync.jsonc',);
  await writeFile(configPath, text,);
  return configPath;
}

/**
 Runs the built vmsync bin against a fixture home.

 @param options - CLI arguments and fixture home

 @returns exit code and both captured streams
 */
async function runVmsync({
  args,
  home,
}: {
  readonly args: readonly string[];
  readonly home: string;
}): Promise<{
  readonly exitCode: number;
  readonly stderr: string;
  readonly stdout: string;
}> {
  try {
    const result = await spawn(process.execPath, [BIN_PATH, ...args,], {
      cwd: home,
      env: {
        HOME: home,
        PATH: process.env.PATH ?? '',
      },
    },);
    return {
      exitCode: 0,
      stderr: result.stderr,
      stdout: result.stdout,
    };
  }
  catch (error: unknown) {
    const spawnError = error as SubprocessError;
    return {
      exitCode: spawnError.exitCode ?? 1,
      stderr: spawnError.stderr,
      stdout: spawnError.stdout,
    };
  }
}

await describe({
  name: '',
  children: [
    //region readConfig: malformed configs name the file and field

    it({
      name: 'status names the config file and missing field instead of a TypeError',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'vmsync-config-shape-',),);
        const home = fixture.path;
        const configPath = await writeVmConfig({
          home,
          name: 'broken',
          text: SHAPELESS_CONFIG,
        },);

        const result = await runVmsync({
          args: ['status', 'broken',],
          home,
        },);

        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain(configPath,);
        expect(result.stderr,).toContain('boot',);
        expect(result.stderr,).not.toContain('TypeError:',);
      },
    },),

    it({
      name: 'status names the config file when its text is not valid JSONC',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'vmsync-config-syntax-',),);
        const home = fixture.path;
        const configPath = await writeVmConfig({
          home,
          name: 'broken',
          text: MALFORMED_CONFIG,
        },);

        const result = await runVmsync({
          args: ['status', 'broken',],
          home,
        },);

        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain(configPath,);
      },
    },),

    //endregion readConfig

    //region printVmList: one bad config does not stop the listing

    it({
      name: 'list prints the readable VMs and warns about malformed JSON and wrong shapes',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'vmsync-list-bad-config-',),);
        const home = fixture.path;
        await Promise.all([
          writeVmConfig({
            home,
            name: 'good',
            text: VALID_CONFIG,
          },),
          writeVmConfig({
            home,
            name: 'bad-json',
            text: MALFORMED_CONFIG,
          },),
          writeVmConfig({
            home,
            name: 'bad-shape',
            text: SHAPELESS_CONFIG,
          },),
        ],);

        const result = await runVmsync({
          args: ['list',],
          home,
        },);

        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('good',);
        expect(result.stdout,).toContain('synced',);
        expect(result.stderr,).toContain('bad-json',);
        expect(result.stderr,).toContain('bad-shape',);
      },
    },),

    it({
      name: 'list still prints every readable VM when all configs are valid',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'vmsync-list-good-config-',),);
        const home = fixture.path;
        await Promise.all([
          writeVmConfig({
            home,
            name: 'first',
            text: VALID_CONFIG.replace('"good"', '"first"',),
          },),
          writeVmConfig({
            home,
            name: 'second',
            text: VALID_CONFIG.replace('"good"', '"second"',),
          },),
        ],);

        const result = await runVmsync({
          args: ['list',],
          home,
        },);

        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('first',);
        expect(result.stdout,).toContain('second',);
        expect(result.stderr,).toBe('',);
      },
    },),

    //endregion printVmList
  ],
},);
