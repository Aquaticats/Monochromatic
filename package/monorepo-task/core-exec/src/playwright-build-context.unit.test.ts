/**
 Checks the Playwright local build stages a folder holding only the Dockerfile and removes it
 after the build ends.
 */

import { existsSync, } from 'node:fs';
import {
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
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  ensurePlaywrightImage,
} from '../dist/final/node/testing.mjs';

/**
 Dockerfile bytes used by the fixtures.
 */
const DOCKERFILE = new TextEncoder().encode('FROM scratch\n',);

await describe({
  name: 'playwright local build context',
  children: [
    it({
      name: 'hands podman a staged folder holding only the Dockerfile and removes it after the build',
      fn: async () => {
        await using parent = await mkdtempDisposable(
          join(
            scratchRoot(),
            'playwright-build-context-parent-',
          ),
        );
        await writeFile(
          join(
            parent.path,
            'playwright.Dockerfile',
          ),
          DOCKERFILE,
        );
        /**
         Directory the fake podman was handed as its build context.
         */
        let seenContext = '';
        /**
         Entries the fake podman saw inside that context during the build call.
         */
        let seenEntries: readonly string[] = [];
        /**
         Dockerfile bytes the fake podman saw inside that context during the build call.
         */
        let seenDockerfile: Uint8Array = new Uint8Array();
        async function fakePodman(args: readonly string[],) {
          if (args[0] === 'build') {
            seenContext = args.at(-1,) ?? '';
            seenEntries = await readdir(seenContext,);
            seenDockerfile = await readFile(
              join(
                seenContext,
                'playwright.Dockerfile',
              ),
            );
          }
          if (args[0] === 'image')
            return { exitCode: 1, output: '', };
          if (args[0] === 'pull')
            return { exitCode: 1, output: 'Error: unauthorized', };
          return { exitCode: 0, output: '', };
        }
        /**
         Source of the local build.
         */
        const source = await ensurePlaywrightImage({
          dockerfile: DOCKERFILE,
          dockerfilePath: 'playwright.Dockerfile',
          buildContextDirectory: parent.path,
          podman: fakePodman,
          log() {},
        },);
        expect(source,).toBe('built',);
        expect(seenContext,).toBe(parent.path,);
        expect(seenEntries,).toEqual(['playwright.Dockerfile',],);
        expect(seenDockerfile,).toEqual(DOCKERFILE,);
      },
    },),
    it({
      name: 'makes its own disposable context under the ignored node_modules folder and removes it',
      fn: async () => {
        /**
         Directory the fake podman was handed as its build context.
         */
        let seenContext = '';
        /**
         Entries the fake podman saw inside that context during the build call.
         */
        let seenEntries: readonly string[] = [];
        async function fakePodman(args: readonly string[],) {
          if (args[0] === 'build') {
            seenContext = args.at(-1,) ?? '';
            seenEntries = await readdir(seenContext,);
          }
          if (args[0] === 'image')
            return { exitCode: 1, output: '', };
          if (args[0] === 'pull')
            return { exitCode: 1, output: 'Error: unauthorized', };
          return { exitCode: 0, output: '', };
        }
        /**
         Source of the local build.
         */
        const source = await ensurePlaywrightImage({
          dockerfile: DOCKERFILE,
          dockerfilePath: 'playwright.Dockerfile',
          podman: fakePodman,
          log() {},
        },);
        expect(source,).toBe('built',);
        expect(seenEntries,).toEqual(['playwright.Dockerfile',],);
        expect(seenContext,).toContain(join('node_modules', '.monochromatic', 'playwright-image', 'playwright-image-',),);
        expect(seenContext,).not.toBe(process.cwd(),);
        expect(existsSync(seenContext,),).toBe(false,);
      },
    },),
  ],
},);
