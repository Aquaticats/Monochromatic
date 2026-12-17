/**
 Unit tests for the package manifest's published runtime requirements.
 
 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Runtime floor the publish decision requires for built artifacts and the
 TypeScript-source bin (`doc/decision/npm-publishing.md`,
 "Runtime floor: `engines.node >=24`").
 */
const NODE_RUNTIME_FLOOR = '>=24';

/**
 The package manifest beside this source folder.
 */
const manifestPath = join(
  import.meta.dirname,
  '..',
  'package.json',
);

/**
 The parsed package manifest.
 */
const manifest: {
  readonly bin?: Readonly<Record<string, string>>;
  readonly engines?: Readonly<Record<string, string>>;
  readonly private?: boolean;
} = JSON.parse(await readFile(
  manifestPath,
  'utf8',
),) as {
  readonly bin?: Readonly<Record<string, string>>;
  readonly engines?: Readonly<Record<string, string>>;
  readonly private?: boolean;
};

await describe({
  name: 'package manifest',
  children: [
    it({
      name: 'declares the Node runtime floor for the published TypeScript bin',
      fn: async () => {
        expect(manifest.private,).toBe(false,);
        expect(manifest.bin?.['watch-restart']?.endsWith('.ts',),).toBe(true,);
        expect(manifest.engines?.node,).toBe(NODE_RUNTIME_FLOOR,);
      },
    },),
  ],
},);
