/**
 Tests for scenario system path validation, staging, and container mount arguments.
 */

import {
  mkdtempDisposable,
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  buildPodmanRunArguments,
  DEFAULT_CONTAINER_LIMITS,
  placeSystemDirectoryFiles,
  stageSystemPaths,
  stagedSystemPath,
  systemMountArguments,
  validateScenario,
  validateSystemPaths,
} from '../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: validateSystemPaths.name,
      children: [
        it({
          name: 'accepts file and writable directory entries under the allowed prefixes',
          fn: async () => {
            expect(
              validateSystemPaths([
                { path: '/etc/opensnitch-ebpf-module-rebuild.conf', content: 'a=1\n', },
                { path: '/usr/lib/modules/42.0.0-1-cachyos/build/Makefile', content: 'all:\n', },
                { path: '/usr/lib/opensnitchd/ebpf', directory: true, },
                { path: '/usr/lib/opensnitchd/ebpf/opensnitch.o', content: 'old\n', },
                { path: '/var/log', directory: true, },
                { path: '/run', directory: true, },
              ],),
            ).toEqual([
              { path: '/etc/opensnitch-ebpf-module-rebuild.conf', content: 'a=1\n', },
              { path: '/usr/lib/modules/42.0.0-1-cachyos/build/Makefile', content: 'all:\n', },
              { path: '/usr/lib/opensnitchd/ebpf', directory: true, },
              { path: '/usr/lib/opensnitchd/ebpf/opensnitch.o', content: 'old\n', },
              { path: '/var/log', directory: true, },
              { path: '/run', directory: true, },
            ],);
            expect(
              validateScenario({
                name: 'system',
                title: 'System paths',
                systemPaths: [
                  { path: '/etc/example.conf', content: 'a=1\n', },
                ],
                steps: [{ kind: 'waitForExit', },],
              },).systemPaths,
            ).toBeDefined();
          },
        },),
        it({
          name: 'refuses unsafe, outside, duplicate and malformed entries',
          fn: async () => {
            const cases: readonly (readonly [unknown, string])[] = [
              [
                [{ path: '/etc/../bin/sh', content: 'x', },],
                'not a safe absolute path',
              ],
              [
                [{ path: '/bin/sh', content: 'x', },],
                'outside the allowed system paths',
              ],
              [
                [{ path: '/etc/a//b', content: 'x', },],
                'not a safe absolute path',
              ],
              [
                [{ path: '/etc/a b', content: 'x', },],
                'not a safe absolute path',
              ],
              [
                [
                  { path: '/etc/example.conf', content: 'a', },
                  { path: '/etc/example.conf', content: 'b', },
                ],
                'duplicate system path',
              ],
              [
                [{ path: '/run', directory: true, content: 'x', },],
                'must not declare',
              ],
              [
                [{ path: '/run', directory: 'yes', },],
                'must be a boolean',
              ],
              [
                [{ path: '/etc/example.conf', },],
                '"content" must be a string',
              ],
              [
                [
                  { path: '/etc/example.conf', content: 'a', },
                  { path: '/etc/example.conf/inner', content: 'b', },
                ],
                'lies under file',
              ],
            ];
            for (const [value, expected,] of cases) {
              let caught: unknown;
              try {
                validateSystemPaths(value,);
              }
              catch (error) {
                caught = error;
              }
              expect((caught as Error).message,).toContain(expected,);
            }
          },
        },),
      ],
    },),
    describe({
      name: stageSystemPaths.name,
      children: [
        it({
          name: 'stages standalone files only and leaves directories to temporary filesystems',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'system-paths-stage-',),
            );
            await stageSystemPaths({
              inputDirectory: directory.path,
              entries: [
                { path: '/etc/example.conf', content: 'a=1\n', },
                { path: '/usr/lib/opensnitchd/ebpf', directory: true, },
                { path: '/usr/lib/opensnitchd/ebpf/opensnitch.o', content: 'old\n', },
              ],
            },);
            const filePath = stagedSystemPath({
              inputDirectory: directory.path,
              path: '/etc/example.conf',
            },);
            expect(await readFile(filePath, 'utf8',),).toBe('a=1\n',);
            expect((await stat(filePath,)).mode & 0o777,).toBe(0o644,);
            const directoryPath = stagedSystemPath({
              inputDirectory: directory.path,
              path: '/usr/lib/opensnitchd/ebpf',
            },);
            let caught: unknown;
            try {
              await stat(directoryPath,);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeDefined();
          },
        },),
      ],
    },),
    describe({
      name: systemMountArguments.name,
      children: [
        it({
          name: 'mounts directories read-write once and standalone files read-only',
          fn: async () => {
            const entries = [
              { path: '/etc/example.conf', content: 'a=1\n', },
              { path: '/usr/lib/opensnitchd/ebpf', directory: true, },
              { path: '/usr/lib/opensnitchd/ebpf/opensnitch.o', content: 'old\n', },
              { path: '/run', directory: true, },
            ] as const;
            expect(
              systemMountArguments({
                stagingDirectory: '/cache/staging',
                entries,
              },),
            ).toEqual([
              '--volume',
              '/cache/staging/input/system/etc/example.conf:/etc/example.conf:ro',
              '--tmpfs',
              '/usr/lib/opensnitchd/ebpf:rw,mode=1777',
              '--tmpfs',
              '/run:rw,mode=1777',
            ],);
            const args = buildPodmanRunArguments({
              image: 'localhost/monochromatic/terminal-recording:latest',
              imageReference:
                'localhost/monochromatic/terminal-recording:latest@sha256:0',
              stagingDirectory: '/cache/staging',
              castFileName: 'demo.cast',
              limits: DEFAULT_CONTAINER_LIMITS,
              systemPaths: entries,
            },);
            expect(args,).toContain('/run:rw,mode=1777',);
            expect(args,).toContain('--read-only',);
            expect(args,).toContain('--network=none',);
          },
        },),
      ],
    }),
    describe({
      name: placeSystemDirectoryFiles.name,
      children: [
        it({
          name: 'writes declared files beneath their directory entry',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'system-paths-place-',),
            );
            await placeSystemDirectoryFiles({
              entries: [
                { path: '/usr/lib/opensnitchd/ebpf', directory: true, },
                { path: '/usr/lib/opensnitchd/ebpf/opensnitch.o', content: 'old\n', },
                { path: '/etc/example.conf', content: 'a=1\n', },
              ],
              rootDirectory: directory.path,
            },);
            expect(
              await readFile(
                join(directory.path, 'usr/lib/opensnitchd/ebpf/opensnitch.o',),
                'utf8',
              ),
            ).toBe('old\n',);
            let caught: unknown;
            try {
              await stat(join(directory.path, 'etc/example.conf',),);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeDefined();
          },
        },),
      ],
    }),
  ],
},);
