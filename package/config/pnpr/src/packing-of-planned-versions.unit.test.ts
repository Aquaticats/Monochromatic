/**
 Unit tests for building and packing the planned versions: each in order, a failing one recorded and the others still
 packed. The build and the pack are stand-ins.

 @module
 */

import {
  mkdtemp,
  readFile,
  rm,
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
  packPlannedVersions,
  tarballNameOf,
} from '../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: packPlannedVersions.name,
      children: [
        it({
          name: 'builds and packs each folder in order, records one that fails, and packs the rest',
          fn: async () => {
            const folder = await mkdtemp(join(
              scratchRoot(),
              'pnpr-pack-',
            ),);
            const steps: string[] = [];
            const entries = [
              'a',
              'b',
              'c',
            ].map(function toEntry(id,) {
              return {
                name: `@monochromatic-dev/${id}`,
                directory: `package/example/${id}`,
                manifest: {},
              };
            },);
            const results = await packPlannedVersions({
              folders: [
                'package/example/a',
                'package/example/b',
                'package/example/gone',
                'package/example/c',
              ],
              entries,
              outputDirectory: folder,
              steps: {
                build: async function build({ entry, },) {
                  steps.push(`build ${entry.name}`,);
                  if (entry.directory
                    .endsWith('/b',))
                    throw new Error('stand-in build failure',);
                },
                pack: async function pack({ entry, },) {
                  steps.push(`pack ${entry.name}`,);
                  const packed = join(
                    folder,
                    `packed-${steps.length}`,
                  );
                  await writeFile(
                    packed,
                    entry.name,
                  );
                  return packed;
                },
              },
            },);
            expect(steps,).toEqual([
              'build @monochromatic-dev/a',
              'pack @monochromatic-dev/a',
              'build @monochromatic-dev/b',
              'build @monochromatic-dev/c',
              'pack @monochromatic-dev/c',
            ],);
            expect(results.map(function toTarball(result,) {
              return result.tarball;
            },),).toEqual([
              'example--a.tgz',
              '',
              '',
              'example--c.tgz',
            ],);
            expect(results[1]?.reason,).toContain('stand-in build failure',);
            expect(results[2]?.reason,).toContain('holds no workspace package',);
            expect(await readFile(
              join(
                folder,
                'example--a.tgz',
              ),
              'utf8',
            ),).toBe('@monochromatic-dev/a',);
            await rm(
              folder,
              { recursive: true, },
            );
          },
        },),
      ],
    },),
    describe({
      name: tarballNameOf.name,
      children: [
        it({
          name: 'keeps folders of one name in two categories apart',
          fn: async () => {
            expect([
              tarballNameOf('package/a/core',),
              tarballNameOf('package/b/core',),
            ],).toEqual([
              'a--core.tgz',
              'b--core.tgz',
            ],);
          },
        },),
      ],
    },),
  ],
},);
