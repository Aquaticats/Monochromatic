/**
 Guards the mvm entry path the VM lifecycle suite runs: the suite starts real guests, so a path that names no file would
 fail only after a guest existed. This case checks the path the suite reads, which sends `node` to the mvm CLI source.
 */
import {
  existsSync,
  readFileSync,
} from 'node:fs';
import {
  basename,
  dirname,
  join,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  findRootCached,
  packageNamed,
} from '@monochromatic-dev/fs-path-core/ts';

import { mvmCliEntryPath, } from '../dist/final/node/index.mjs';

/** Absolute path to the vmsync package root, found from the manifest that names it. */
const PKG_ROOT = await findRootCached({
  cwd: import.meta.dirname,
  marker: packageNamed('@monochromatic-dev/vmsync-cli',),
},);

await describe({
  name: 'the mvm CLI entry the VM lifecycle suite runs',
  children: [
    it({
      name: 'names an existing cli.ts in the mvm CLI package',
      fn: async () => {
        /** The entry path the lifecycle suite passes to `node`. */
        const entryPath = mvmCliEntryPath({ packageRoot: PKG_ROOT, },);
        expect(existsSync(entryPath),).toBe(true,);
        expect(basename(entryPath,),).toBe('cli.ts',);
        /** The package manifest beside the entry names the mvm CLI package. */
        const manifestPath = join(dirname(dirname(entryPath,),), 'package.json',);
        const manifest = JSON.parse(readFileSync(manifestPath, 'utf8',),) as { name?: string };
        expect(manifest.name,).toBe('@monochromatic-dev/mvm-cli',);
      },
    },),
  ],
},);
