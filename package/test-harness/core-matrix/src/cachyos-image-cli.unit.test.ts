/**
 Tests for the `cachyos-image` command and bin that core-matrix publishes.
 The resolver itself is tested in `package/cachyos-image/core`; here the
 command line and the spawned bin are exercised through the built artifact.

 @module
 */

import { execFile, } from 'node:child_process';
import { fileURLToPath, } from 'node:url';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ALPINE_IMAGE,
  runCachyosImageCli,
} from '../dist/final/node/index.mjs';

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Promisified `execFile` for the built bin that runs as its own process.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Built `cachyos-image` bin, which the package `bin` mapping points at.
 */
const BIN_PATH = fileURLToPath(new URL('../dist/final/node/bin.mjs', import.meta.url,),);

/**
 Level prefixes a logger-core line can start with, each including its trailing
 space so the timestamp bracket follows the level token immediately.
 */
const LEVEL_TOKENS: readonly string[] = [
  '[trace] ',
  '[debug] ',
  '[info] ',
  '[warn] ',
  '[error] ',
  '[fatal] ',
];

/**
 Loader report of a CPU with v4, v3 and v2 (this repository's Ryzen 9 7950X host prints exactly these lines).
 */
const LOADER_V4 = `Usage: /lib64/ld-linux-x86-64.so.2 [OPTION]... EXECUTABLE-FILE [ARGS-FOR-PROGRAM...]
This program interpreter self-identifies as: /lib64/ld-linux-x86-64.so.2

Subdirectories of glibc-hwcaps directories, in priority order:
  x86-64-v4 (supported, searched)
  x86-64-v3 (supported, searched)
  x86-64-v2 (supported, searched)
`;

/**
 Loader report of a CPU with v3 and v2 but not v4.
 */
const LOADER_V3 = `Subdirectories of glibc-hwcaps directories, in priority order:
  x86-64-v4
  x86-64-v3 (supported, searched)
  x86-64-v2 (supported, searched)
`;

/**
 Logger that records messages, so tests can check the logged branch and reason.

 @param messages - Array that receives `[level] message` entries

 @returns a logger writing into `messages`
 */
function recordingLogger(messages: string[],) {
  /**
   Builds one level's logging function.

   @param level - Severity label

   @returns function appending to `messages`
   */
  function at(level: string,) {
    return function record(message: string,): void {
      messages.push(`[${level}] ${message}`,);
    };
  }

  return {
    debug: at('debug',),
    error: at('error',),
    fatal: at('fatal',),
    flush: function flush(): Promise<void> {
      return Promise.resolve();
    },
    info: at('info',),
    trace: at('trace',),
    warn: at('warn',),
  };
}

await describe({
  name: '',
  children: [
    //region runCachyosImageCli

    describe({
      name: runCachyosImageCli.name,
      children: [
        it({
          name: 'prints the bare image',
          fn: async () => {
            const result = await runCachyosImageCli({
              args: ['--image-name', 'terminal',],
              resolveOptions: {
                arch: 'x64',
                readLoader: async () => LOADER_V4,
                l: recordingLogger([],),
              },
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stdout,).toBe('docker.io/cachyos/cachyos-v4:latest\n',);
          },
        },),

        it({
          name: '--build-argument prints CACHYOS_IMAGE=<image>',
          fn: async () => {
            const result = await runCachyosImageCli({
              args: ['--image-name', 'terminal', '--build-argument',],
              resolveOptions: {
                arch: 'x64',
                readLoader: async () => LOADER_V3,
                l: recordingLogger([],),
              },
            },);
            expect(result.stdout,).toBe('CACHYOS_IMAGE=docker.io/cachyos/cachyos-v3:latest\n',);
          },
        },),

        it({
          name: '--alpine-variant prints Alpine on arm64',
          fn: async () => {
            const result = await runCachyosImageCli({
              args: ['--image-name', 'terminal', '--alpine-variant',],
              resolveOptions: {
                arch: 'arm64',
                l: recordingLogger([],),
              },
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stdout,).toBe(`${ALPINE_IMAGE}\n`,);
          },
        },),

        it({
          name: 'exits 1 and names the image on arm64 without --alpine-variant',
          fn: async () => {
            const result = await runCachyosImageCli({
              args: ['--image-name', 'terminal',],
              resolveOptions: {
                arch: 'arm64',
                l: recordingLogger([],),
              },
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stdout,).toBe('',);
            expect(result.stderr,).toContain('"terminal"',);
          },
        },),

        it({
          name: 'exits 2 with usage when --image-name is missing',
          fn: async () => {
            const result = await runCachyosImageCli({
              args: [],
              resolveOptions: {
                arch: 'x64',
                l: recordingLogger([],),
              },
            },);
            expect(result.exitCode,).toBe(2,);
            expect(result.stderr,).toContain('--image-name is required',);
          },
        },),

        it({
          name: 'exits 2 with usage on an unknown option',
          fn: async () => {
            const result = await runCachyosImageCli({
              args: ['--image-name', 'terminal', '--bogus',],
              resolveOptions: {
                arch: 'x64',
                l: recordingLogger([],),
              },
            },);
            expect(result.exitCode,).toBe(2,);
            expect(result.stderr,).toContain('usage: cachyos-image',);
          },
        },),
      ],
    },),

    //endregion runCachyosImageCli
    //region the cachyos-image bin

    describe({
      name: 'cachyos-image bin',
      children: [
        it({
          name: 'prints the image on stdout and logger-core lines on stderr without debug noise',
          fn: async () => {
            const result = await execFileAsync(
              process.execPath,
              [BIN_PATH, '--image-name', 'terminal', '--alpine-variant',],
              {
                encoding: 'utf8',
                env: {
                  ...process.env,
                  MONOCHROMATIC_VERBOSE: '',
                },
              },
            );

            expect(result.stdout.trim(),).not.toBe('',);
            expect(result.stdout,).not.toContain('[',);
            const stderrLines = result.stderr.split('\n',)
              .filter(Boolean,);
            expect(stderrLines.length,).toBeGreaterThan(0,);
            for (const line of stderrLines) {
              const levelToken = LEVEL_TOKENS.find(function matchesLevel(token: string,): boolean {
                return line.startsWith(token,);
              },);
              expect(levelToken,).toBeDefined();
              if (levelToken === undefined) continue;
              const afterLevel = line.slice(levelToken.length,);
              expect(afterLevel.startsWith('[',),).toBe(true,);
              const timestampEnd = afterLevel.indexOf('] ',);
              expect(timestampEnd,).toBeGreaterThan(0,);
              const timestamp = afterLevel.slice(
                1,
                timestampEnd,
              );
              const parsedTimestamp = Date.parse(timestamp,);
              expect(Number.isNaN(parsedTimestamp,),).toBe(false,);
              expect(timestamp.endsWith('Z',),).toBe(true,);
            }
            expect(result.stderr,).not.toContain('[debug]',);
          },
        },),
      ],
    },),

    //endregion the cachyos-image bin
  ],
},);
