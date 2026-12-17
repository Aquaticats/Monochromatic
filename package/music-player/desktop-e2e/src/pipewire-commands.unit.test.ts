/**
 Tests for the PipeWire commands: the routing proof fails closed when `pw-dump` cannot be read, and unloading the
 private sink reports a failed `pactl unload-module` instead of claiming success.
 
 @module
 */

import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CheckFailureError,
  SafetyStopError,
} from './errors.ts';
import {
  createNullSink,
  currentRouting,
  type NullSink,
  type PwObject,
} from './pipewire.ts';

/**
 Writes a stand-in program into the fake bin folder.
 
 @param directory - folder the stand-in goes in
 
 @param name - program name the command looks up on `PATH`
 
 @param source - Node source of the stand-in
 
 @example
 ```ts
 await writeStandIn({ directory, name: 'pw-dump', source: 'console.log("[]");', },);
 ```
 */
async function writeStandIn(
  {
    directory,
    name,
    source,
  }: {
    readonly directory: string;
    readonly name: string;
    readonly source: string;
  },
): Promise<void> {
  /**
   Path of the stand-in.
   */
  const path = join(
    directory,
    name,
  );
  await writeFile(
    path,
    `#!/usr/bin/env node\n${source}\n`,
  );
  await chmod(path, 0o700,);
}

/**
 Saves the process `PATH` and restores it when the scope ends.
 
 @returns the saved path and a handle that restores it
 
 @example
 ```ts
 await using savedPath = savePath();
 ```
 */
function savePath(): {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
} {
  /**
   The path the process had before the test replaced it.
   */
  const path = process.env.PATH ?? '';
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      process.env.PATH = path;
    },
  };
}

/**
 The private sink the routing proof names.
 */
const SINK: NullSink = {
  moduleId: '1',
  name: 'sink',
  nodeId: 108,
  async [Symbol.asyncDispose](): Promise<void> {
    /* the proof does not unload the sink */
  },
};

/**
 The graph of an app stream linked to the private sink.
 */
const LINKED_GRAPH: readonly PwObject[] = [
  {
    id: 108,
    type: 'PipeWire:Interface:Node',
    info: { props: { 'node.name': 'sink', 'media.class': 'Audio/Sink', }, },
  },
  {
    id: 40,
    type: 'PipeWire:Interface:Client',
    info: { props: { 'application.process.id': 4_242, }, },
  },
  {
    id: 60,
    type: 'PipeWire:Interface:Node',
    info: { props: { 'client.id': 40, 'media.class': 'Stream/Output/Audio', }, },
  },
  {
    id: 500,
    type: 'PipeWire:Interface:Link',
    info: { 'output-node-id': 60, 'input-node-id': 108, },
  },
];

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: currentRouting.name,
      concurrency: 1,
      children: [
        it({
          name: 'accepts a readable graph whose app stream links to the private sink',
          fn: async ({ expect, }) => {
            await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'e2e-pipewire-routing-',),);
            /**
             Folder holding the stand-in `pw-dump`.
             */
            const binDir = join(
              scratchDirectory.path,
              'bin',
            );
            await mkdir(binDir, { recursive: true, },);
            await writeStandIn({
              directory: binDir,
              name: 'pw-dump',
              source: `console.log(${JSON.stringify(JSON.stringify(LINKED_GRAPH,),)});`,
            },);
            await using savedPath = savePath();
            process.env.PATH = `${binDir}:${savedPath.path}`;
            /**
             The routing the proof reports.
             */
            const routing = await currentRouting({
              appPid: '4242',
              sink: SINK,
            },);
            expect(routing.linked,).toBe(1,);
            expect(routing.detail,).toContain('all to node 108',);
          },
        },),
        it({
          name: 'stops the run with a safety stop when pw-dump exits non-zero',
          fn: async ({ expect, }) => {
            await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'e2e-pipewire-routing-',),);
            /**
             Folder holding the stand-in `pw-dump`.
             */
            const binDir = join(
              scratchDirectory.path,
              'bin',
            );
            await mkdir(binDir, { recursive: true, },);
            await writeStandIn({
              directory: binDir,
              name: 'pw-dump',
              source: String.raw`process.stderr.write("pw-dump could not connect\n"); process.exit(1);`,
            },);
            await using savedPath = savePath();
            process.env.PATH = `${binDir}:${savedPath.path}`;
            let caught: unknown;
            try {
              await currentRouting({
                appPid: '4242',
                sink: SINK,
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(SafetyStopError,);
          },
        },),
        it({
          name: 'stops the run with a safety stop when pw-dump prints malformed JSON',
          fn: async ({ expect, }) => {
            await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'e2e-pipewire-routing-',),);
            /**
             Folder holding the stand-in `pw-dump`.
             */
            const binDir = join(
              scratchDirectory.path,
              'bin',
            );
            await mkdir(binDir, { recursive: true, },);
            await writeStandIn({
              directory: binDir,
              name: 'pw-dump',
              source: 'console.log("{not json");',
            },);
            await using savedPath = savePath();
            process.env.PATH = `${binDir}:${savedPath.path}`;
            let caught: unknown;
            try {
              await currentRouting({
                appPid: '4242',
                sink: SINK,
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(SafetyStopError,);
          },
        },),
        it({
          name: 'stops the run with a safety stop when pw-dump prints nothing or an empty graph',
          fn: async ({ expect, }) => {
            await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'e2e-pipewire-routing-',),);
            /**
             Folder holding the stand-in `pw-dump`.
             */
            const binDir = join(
              scratchDirectory.path,
              'bin',
            );
            await mkdir(binDir, { recursive: true, },);
            await writeStandIn({
              directory: binDir,
              name: 'pw-dump',
              source: 'process.exit(0);',
            },);
            await using savedPath = savePath();
            process.env.PATH = `${binDir}:${savedPath.path}`;
            let empty: unknown;
            try {
              await currentRouting({
                appPid: '4242',
                sink: SINK,
              },);
            }
            catch (error: unknown) {
              empty = error;
            }
            expect(empty,).toBeInstanceOf(SafetyStopError,);

            await writeStandIn({
              directory: binDir,
              name: 'pw-dump',
              source: 'console.log("[]");',
            },);
            let emptyList: unknown;
            try {
              await currentRouting({
                appPid: '4242',
                sink: SINK,
              },);
            }
            catch (error: unknown) {
              emptyList = error;
            }
            expect(emptyList,).toBeInstanceOf(SafetyStopError,);
          },
        },),
      ],
    },),

    describe({
      name: 'the private null sink unload',
      concurrency: 1,
      children: [
        it({
          name: 'reports a failed pactl unload-module instead of logging success',
          fn: async ({ expect, }) => {
            await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'e2e-pipewire-unload-',),);
            /**
             Folder holding the stand-in `pactl` and `pw-dump`.
             */
            const binDir = join(
              scratchDirectory.path,
              'bin',
            );
            await mkdir(binDir, { recursive: true, },);
            /**
             File the stand-in `pactl` appends its arguments to.
             */
            const commandLog = join(
              scratchDirectory.path,
              'commands.log',
            );
            await writeFile(commandLog, '',);
            await writeStandIn({
              directory: binDir,
              name: 'pactl',
              source: `require('node:fs').appendFileSync(${JSON.stringify(commandLog,)}, 'pactl ' + process.argv.slice(2).join(' ') + '\\n');\nconst args = process.argv.slice(2);\nif (args[0] === 'load-module') { console.log('77'); process.exit(0); }\nif (args[0] === 'unload-module') { process.stderr.write('unload refused\\n'); process.exit(1); }`,
            },);
            await writeStandIn({
              directory: binDir,
              name: 'pw-dump',
              source: 'console.log(JSON.stringify([{ id: 3, type: "PipeWire:Interface:Node", info: { props: { "node.name": "music_player_e2e_unload", "media.class": "Audio/Sink" } } }]));',
            },);
            await using savedPath = savePath();
            process.env.PATH = `${binDir}:${savedPath.path}`;
            /**
             The private null sink, whose disposal unloads its module.
             */
            const sink = await createNullSink({ name: 'music_player_e2e_unload', },);
            let caught: unknown;
            try {
              await sink[Symbol.asyncDispose]();
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(CheckFailureError,);
            expect((caught as Error).message,).toContain('could not unload module 77',);
            expect((caught as Error).message,).toContain('unload refused',);
            expect(await readFile(commandLog, 'utf8',),).toContain('pactl unload-module 77',);
          },
          timeout: 30_000,
        },),
        it({
          name: 'unloads the module and resolves when pactl unload-module succeeds',
          fn: async ({ expect, }) => {
            await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'e2e-pipewire-unload-',),);
            /**
             Folder holding the stand-in `pactl` and `pw-dump`.
             */
            const binDir = join(
              scratchDirectory.path,
              'bin',
            );
            await mkdir(binDir, { recursive: true, },);
            /**
             File the stand-in `pactl` appends its arguments to.
             */
            const commandLog = join(
              scratchDirectory.path,
              'commands.log',
            );
            await writeFile(commandLog, '',);
            await writeStandIn({
              directory: binDir,
              name: 'pactl',
              source: `require('node:fs').appendFileSync(${JSON.stringify(commandLog,)}, 'pactl ' + process.argv.slice(2).join(' ') + '\\n');\nconst args = process.argv.slice(2);\nif (args[0] === 'load-module') { console.log('78'); process.exit(0); }\nif (args[0] === 'unload-module') process.exit(0);`,
            },);
            await writeStandIn({
              directory: binDir,
              name: 'pw-dump',
              source: 'console.log(JSON.stringify([{ id: 4, type: "PipeWire:Interface:Node", info: { props: { "node.name": "music_player_e2e_unload_ok", "media.class": "Audio/Sink" } } }]));',
            },);
            await using savedPath = savePath();
            process.env.PATH = `${binDir}:${savedPath.path}`;
            /**
             The private null sink, whose disposal unloads its module.
             */
            const sink = await createNullSink({ name: 'music_player_e2e_unload_ok', },);
            await sink[Symbol.asyncDispose]();
            expect(await readFile(commandLog, 'utf8',),).toContain('pactl unload-module 78',);
          },
          timeout: 30_000,
        },),
      ],
    },),
  ],
},);
