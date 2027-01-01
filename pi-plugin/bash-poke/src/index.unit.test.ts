/**
 Tests for the built bash-poke extension entry point.

 @module
 */

import { mkdtemp, mkdir, rm, writeFile, } from 'node:fs/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import bashPoke, {
  constants,
  executableExists,
  executablesOnPath,
} from '../dist/final/node/index.mjs';

import {
  createFakeContext,
  createFakePi,
  type EventHandler,
} from './test-fixtures.ts';

//region Fixtures

/**
 Milliseconds between polls while waiting for a poke.
 */
const POLL_INTERVAL_MS = 20;

/**
 Milliseconds a poke is given to arrive before a case fails.
 */
const POKE_DEADLINE_MS = 5_000;

/**
 Disposable home directory that owns the `HOME` override for one case.
 */
type DisposableHome = {
  /**
   Absolute home path the extension reads settings below.
   */
  readonly path: string;

  /**
   Restores the previous `HOME` and removes the directory.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a disposable home and points `HOME` at it.
 
 The extension resolves settings through `homedir()`, which reads `HOME`, so a
 case that must control settings has to own that variable for its duration.
 
 @returns home restored and removed on disposal
 
 @example
 ```ts
 await using home = await createDisposableHome();
 ```
 */
async function createDisposableHome(): Promise<DisposableHome> {
  /**
   Absolute home directory unique to the current case.
   */
  const path = await mkdtemp(join(scratchRoot(), 'bash-poke-home-', ), );

  /**
   Value `HOME` held before this case replaced it.
   */
  const previous = process.env.HOME;
  process.env.HOME = path;
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      if (previous === undefined)
        delete process.env.HOME;
      else
        process.env.HOME = previous;
      await rm(path, { recursive: true, force: true, }, );
    },
  };
}

/**
 Writes a settings document into a disposable home.
 
 @param home - home directory holding the `.pi` tree
 
 @param text - raw settings document
 
 @example
 ```ts
 await writeSettingsFile({ home: '/tmp/home', text: '{}', },);
 ```
 */
async function writeSettingsFile(
  {
    home,
    text,
  }: {
    readonly home: string;
    readonly text: string;
  },
): Promise<void> {
  /**
   Directory the global Pi extension settings live in.
   */
  const dir = join(home, '.pi', 'agent', 'extensions', );
  await mkdir(dir, { recursive: true, }, );
  await writeFile(join(dir, 'pi-bash-poke.json', ), text, 'utf8', );
}

/**
 Finds one executable on this process's `PATH`.
 
 @param name - executable name to find
 
 @returns absolute path of the first executable match
 
 @throws when the executable is absent from `PATH`
 
 @example
 ```ts
 await shellPathNamed('fish');
 ```
 */
async function shellPathNamed(name: string, ): Promise<string> {
  /**
   Executable candidates on `PATH`, in path order.
   */
  const found = await executablesOnPath({
    name,
    pathValue: process.env.PATH ?? '',
    exists: executableExists,
  }, );
  /**
   First executable candidate, absent when none exists.
   */
  const [path] = found;
  if (path === undefined)
    throw new Error(`expected ${name} on PATH`);
  return path;
}

/**
 Retrieves the sole user_bash handler from a fake Pi API.
 
 @param handlers - registrations recorded by the fake API
 
 @returns the registered handler
 
 @throws when the handler is absent or duplicated
 
 @example
 ```ts
 onlyUserBashHandler(fake.handlers);
 ```
 */
function onlyUserBashHandler(
  handlers: ReadonlyMap<string, readonly EventHandler[]>,
): EventHandler {
  /**
   Registered user_bash handlers.
   */
  const registered = handlers.get('user_bash', );
  if ((registered === undefined) || (registered.length !== 1))
    throw new Error('expected one user_bash handler');
  /**
   Sole registered handler.
   */
  const [handler] = registered;
  if (handler === undefined)
    throw new Error('expected one user_bash handler');
  return handler;
}

//endregion Fixtures

await describe({
  name: bashPoke.name,
  concurrency: 1,
  children: [
    it({
      name: 'registers the renderer and both event handlers with default settings',
      fn: async () => {
        await using home = await createDisposableHome();

        /**
         Fake Pi API recording what the extension registered.
         */
        const fake = createFakePi();
        await bashPoke(fake.api, );
        expect(home.path.length > 0, ).toBe(true);
        expect(fake.renderers.has(constants.POKE_CUSTOM_TYPE, ), ).toBe(true);
        expect([...fake.handlers.keys(), ].toSorted(), )
          .toEqual(['session_start', 'user_bash', ]);
      },
    }, ),
    it({
      name: 'honors a settings file in the home it is given',
      fn: async () => {
        await using home = await createDisposableHome();
        await writeSettingsFile({ home: home.path, text: '{"pokeInstruction":"resume"}', }, );

        /**
         Fake Pi API recording what the extension registered.
         */
        const fake = createFakePi();
        await bashPoke(fake.api, );
        expect(fake.handlers.has('user_bash', ), ).toBe(true);
      },
    }, ),
    it({
      name: 'fails the load rather than registering with an unusable setting',
      fn: async () => {
        await using home = await createDisposableHome();
        await writeSettingsFile({ home: home.path, text: '{"notAKey":1}', }, );

        /**
         Fake Pi API that must never be reached when settings are invalid.
         */
        const fake = createFakePi();
        let caught: unknown;
        try {
          await bashPoke(fake.api, );
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(String(caught, ), ).toContain('unknown settings');
        expect(fake.handlers.size, ).toBe(0);
      },
    }, ),
    it({
      name: 'runs a visible command in the shellPath Pi settings name',
      fn: async () => {
        await using home = await createDisposableHome();
        /**
         Fish executable Pi's shellPath setting names.
         */
        const fishPath = await shellPathNamed('fish', );
        const fake = createFakePi({
          settings: { shellPath: fishPath, },
        }, );
        await bashPoke(fake.api, );
        /**
         Fake context binding the session created by this command.
         */
        const context = createFakeContext({ mode: 'tui', hasUI: true, }, );
        /**
         Result Pi records while the command runs.
         */
        const taken = await onlyUserBashHandler(fake.handlers, )({
          type: 'user_bash',
          command: String.raw`printf "shell=fish:%s\n" $FISH_VERSION`,
          excludeFromContext: false,
          cwd: home.path,
        }, context.ctx, ) as { result?: { output?: string; }; };
        expect(taken.result?.output, ).toBe(constants.PENDING_NOTE);
        /**
         Deadline for the poke to arrive.
         */
        const deadline = Date.now() + POKE_DEADLINE_MS;
        while ((fake.sentMessages.length === 0) && (Date.now() < deadline))
          // oxlint-disable-next-line no-await-in-loop -- polling waits for the spawned job to exit before the next check.
          await wait(POLL_INTERVAL_MS, );
        expect(fake.sentMessages, ).toHaveLength(1, );
        /**
         Poke message carrying the command output.
         */
        const [sent] = fake.sentMessages;
        if (sent === undefined)
          throw new Error('expected one poke');
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- matching the one fish version line in a bounded poke body; no input is parsed.
        expect(String(sent.message.content, ), ).toMatch(/shell=fish:\d+\.\d+/u, );
      },
    }, ),
  ],
}, );
