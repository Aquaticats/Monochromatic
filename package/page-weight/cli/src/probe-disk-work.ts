/**
 Temporary probe for counting disk work on a rented machine; removed before the final test.
 */

import { countDiskWork, } from '@monochromatic-dev/test-harness-core/ts/count-disk-work-of-a-run.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdir,
  realpath,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
} from 'node:path';
import { homedir, } from 'node:os';
import { fileURLToPath, } from 'node:url';

const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/index.mjs', import.meta.url,),);
const BUILD_FOLDER = fileURLToPath(new URL('../dist/final/node/', import.meta.url,),);
const PACKAGE_FOLDER = fileURLToPath(new URL('../', import.meta.url,),);
const REPOSITORY = fileURLToPath(new URL('../../../../', import.meta.url,),);

const SITE_FILES: Readonly<Record<string, string>> = {
  'index.html': '<!doctype html><link rel="stylesheet" href="/styles.css"><img src="/shared.svg" alt="">',
  'about.html': '<!doctype html><link rel="stylesheet" href="/styles.css"><img src="/shared.svg" alt="">',
  'styles.css': 'body { background: url("/shared.svg"); }',
  'shared.svg': '<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8"/></svg>',
};

function print(title: string, counted: Awaited<ReturnType<typeof countDiskWork>>,): void {
  console.log(`===== ${title} =====`);
  for (const path of [...counted.paths.keys(),].toSorted()) {
    const work = counted.paths.get(path,);
    const present = Object.entries(work ?? {})
      .filter(function happened([, value,]) {
        return value > 0;
      },)
      .map(function named([kind, value,]) {
        return `${kind} ${String(value,)}`;
      },)
      .join(', ',);
    console.log(`${path}: ${present}`,);
  }
  console.log(`programs started: ${counted.programs.join(', ',) || 'none'}`,);
  console.log(`stderr: ${JSON.stringify(counted.errorText,)}`,);
}

await using scratch = await usingTempDirectory({ prefix: 'probe-disk-work-page-weight-', },);
const scratchRootReal = await realpath(scratch.path,);
const home = join(
  scratchRootReal,
  'home',
);
const site = join(
  scratchRootReal,
  'site',
);
await mkdir(
  home,
  { recursive: true, },
);
for (const [relativePath, body,] of Object.entries(SITE_FILES,)) {
  const absolute = join(
    site,
    relativePath,
  );
  // oxlint-disable-next-line no-await-in-loop -- fixture setup
  await mkdir(
    dirname(absolute,),
    { recursive: true, },
  );
  // oxlint-disable-next-line no-await-in-loop -- fixture setup
  await writeFile(
    absolute,
    body,
  );
}
const command = await realpath(COMMAND_PATH,);
const env = {
  HOME: home,
  TMPDIR: home,
  PATH: '/usr/bin:/bin',
};
const narrowFolders = [
  scratchRootReal,
  BUILD_FOLDER,
];
const empty = await countDiskWork({
  command: process.execPath,
  args: ['-e', '',],
  env,
  cwd: home,
  folders: narrowFolders,
},);
print('empty node narrow', empty,);

const first = await countDiskWork({
  command: process.execPath,
  args: [command, site,],
  env,
  cwd: home,
  folders: narrowFolders,
},);
print('page-weight narrow run 1', first,);

const second = await countDiskWork({
  command: process.execPath,
  args: [command, site,],
  env,
  cwd: home,
  folders: narrowFolders,
},);
print('page-weight narrow run 2', second,);

const wide = await countDiskWork({
  command: process.execPath,
  args: [command, site,],
  env,
  cwd: home,
  folders: [
    homedir(),
    BUILD_FOLDER,
  ],
},);
print('page-weight wide', wide,);

console.log('===== wide classification =====');
const categories: Record<string, string[]> = {
  ours: [],
  fixture: [],
  node_modules: [],
  repository_other: [],
  home_other: [],
};
for (const path of [...wide.paths.keys(),].toSorted()) {
  const work = wide.paths.get(path,);
  if ((work?.opens ?? 0) === 0)
    continue;
  if (path.startsWith(`${site}/`,))
    categories.fixture.push(path,);
  else if (path.startsWith(PACKAGE_FOLDER,))
    categories.ours.push(path,);
  else if (path.includes('/node_modules/',) || path.includes('/.pnpm/',) || path.includes('/store/',))
    categories.node_modules.push(path,);
  else if (path.startsWith(REPOSITORY,))
    categories.repository_other.push(path,);
  else categories.home_other.push(path,);
}
for (const [category, paths,] of Object.entries(categories,)) {
  console.log(`${category}: ${String(paths.length,)} opened`);
  for (const path of paths)
    console.log(`  ${path}`,);
}
console.log(`repository: ${REPOSITORY}`,);
console.log(`package: ${PACKAGE_FOLDER}`,);
console.log(`site: ${site}`,);
console.log(`home env: ${home}`,);
console.log(`scratch relative to homedir: ${relative(homedir(), scratchRootReal,)}`,);
