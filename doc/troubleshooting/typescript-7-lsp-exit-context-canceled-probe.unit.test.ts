import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  copyFile,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '../../package/test-harness/core/dist/final/neutral/index.mjs';

/**
 Probe script launched from the copied fixture layout.
 */
const PROBE = fileURLToPath(new URL(
  './typescript-7-lsp-exit-context-canceled-probe.mjs',
  import.meta.url,
),);

/**
 TypeScript version the copied probe expects in its package store.
 */
const TYPESCRIPT_VERSION = '7.0.2';

await describe({
  name: 'typescript-7-lsp-exit-context-canceled-probe',
  children: [
    it({
      name: 'names a header block without Content-Length instead of throwing TypeError',
      timeout: 30_000,
      fn: async () => {
        /**
         Scratch parent holding the disposable fixture.
         */
        const scratchParent = join(
          homedir(),
          'temp',
          'agent',
        );
        await mkdir(
          scratchParent,
          {
            recursive: true,
            mode: 0o700,
          },
        );
        /**
         Disposable directory with the copied script and stand-in store.
         */
        const fixture = await mkdtemp(join(
          scratchParent,
          'typescript-7-lsp-malformed-frame-',
        ),);
        await using cleanup = {
          async [Symbol.asyncDispose](): Promise<void> {
            await rm(
              fixture,
              {
                recursive: true,
                force: true,
              },
            );
          },
        };
        /**
         Copied script folder matching the repository layout.
         */
        const scriptDir = join(
          fixture,
          'doc',
          'troubleshooting',
        );
        await mkdir(
          scriptDir,
          { recursive: true, },
        );
        /**
         Copied probe script run from the fixture.
         */
        const script = join(
          scriptDir,
          'typescript-7-lsp-exit-context-canceled-probe.mjs',
        );
        await copyFile(
          PROBE,
          script,
        );
        /**
         Stand-in package store the probe copies its TypeScript packages from.
         */
        const store = join(
          fixture,
          'node_modules',
          '.pnpm',
        );
        await mkdir(
          join(
            store,
            `typescript@${TYPESCRIPT_VERSION}`,
            'node_modules',
            'typescript',
          ),
          { recursive: true, },
        );
        await mkdir(
          join(
            store,
            `@typescript+typescript-linux-x64@${TYPESCRIPT_VERSION}`,
            'node_modules',
            '@typescript',
            'typescript-linux-x64',
          ),
          { recursive: true, },
        );
        /**
         Disposable home the probe puts its scratch folder under.
         */
        const home = join(
          fixture,
          'home',
        );
        await mkdir(
          home,
          { recursive: true, },
        );
        /**
         Stand-in server that writes one header block without Content-Length.
         */
        const standInServer = join(
          fixture,
          'stand-in-lsp-server',
        );
        await writeFile(
          standInServer,
          `#!${process.execPath}
// Stand-in server: writes one LSP header block without Content-Length, then waits.
process.stdout.write('X-Server-Noise: value\\r\\n\\r\\n');
process.stdin.resume();
`,
          { mode: 0o700, },
        );
        /**
         Spawned probe process.
         */
        const child = spawn(
          process.execPath,
          [script,],
          {
            env: {
              ...process.env,
              HOME: home,
              TSGO_BINARY: standInServer,
            },
            stdio: ['ignore', 'pipe', 'pipe',],
          },
        );
        /**
         Captured standard error and close event.
         */
        const [, stderr,] = await Promise.all([
          text(child.stdout,),
          text(child.stderr,),
          once(
            child,
            'close',
          ),
        ],);
        expect(stderr,).toContain('MalformedFrameError: Malformed LSP frame',);
        expect(stderr,).toContain('Content-Length',);
        expect(stderr,).toContain('X-Server-Noise: value',);
        expect(stderr,).not.toContain('TypeError',);
      },
    },),
  ],
},);
