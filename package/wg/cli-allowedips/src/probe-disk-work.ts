/**
 Temporary probe: counts disk work of one start of the built wg-allowedips and of controls.
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readFile,
  realpath,
  rm,
  writeFile,
} from 'node:fs/promises';
import { tmpdir, } from 'node:os';
import {
  join,
  resolve,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import { countDiskWork, } from '@monochromatic-dev/test-harness-core/ts/count-disk-work-of-a-run.ts';

const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/index.published.mjs', import.meta.url,),);
const BUILD_FOLDER = fileURLToPath(new URL('../dist/final/node/', import.meta.url,),);

const root = await realpath(await mkdtemp(join(tmpdir(), 'wg-probe-',),),);
const home = join(root, 'home',);
await mkdir(home,);
const allowedPath = join(home, 'allowed.txt',);
const disallowedPath = join(home, 'disallowed.txt',);
await writeFile(allowedPath, '10.0.0.0/8\n2001:db8::/126\n',);
await writeFile(disallowedPath, '10.0.0.0/9\n127.0.0.0/8\n::1/128\n2001:db8::/127\n',);
const command = await realpath(COMMAND_PATH,);
const buildFolder = await realpath(BUILD_FOLDER,);
const env = {
  HOME: home,
  TMPDIR: home,
  PATH: '/usr/bin:/bin',
  MONOCHROMATIC_LOG_FILE: 'off',
};

console.log('platform', process.platform, 'node', process.version);
const straceVersion = spawnSync('strace', ['--version',], { encoding: 'utf8', },);
console.log('strace', straceVersion.stdout.split('\n',)[0],);

function printWork(label: string, run: Awaited<ReturnType<typeof countDiskWork>>,): void {
  console.log(`=== ${label}`);
  console.log('output', JSON.stringify(run.outputText,),);
  console.log('error', JSON.stringify(run.errorText,),);
  console.log('programs', JSON.stringify(run.programs,),);
  const paths = [...run.paths.entries(),].sort(([a,], [b,],) => a.localeCompare(b,),);
  for (const [path, work,] of paths) {
    console.log(`path ${path} ${JSON.stringify(work,)}`,);
  }
}

const ours = await countDiskWork({
  command: process.execPath,
  args: [command, '--allowed', allowedPath, '--disallowed', disallowedPath,],
  env,
  cwd: home,
  folders: [home, buildFolder,],
},);
printWork('ours', ours,);

const control = await countDiskWork({
  command: process.execPath,
  args: ['--input-type=module', '--eval', '',],
  env,
  cwd: home,
  folders: [home, buildFolder,],
},);
printWork('control empty node module', control,);

async function rawOpens(label: string, args: readonly string[],): Promise<void> {
  const tracePath = join(root, `${label}.trace`,);
  const started = spawnSync(
    'strace',
    [
      '--follow-forks',
      '--quiet=all',
      '--string-limit=0',
      '--trace=openat,open,openat2',
      `--output=${tracePath}`,
      process.execPath,
      ...args,
    ],
    { env, cwd: home, encoding: 'utf8', },
  );
  console.log(`=== raw opens ${label} status=${String(started.status,)} stderr=${JSON.stringify(started.stderr,)}`,);
  const text = await readFile(tracePath, 'utf8',);
  const counts = new Map<string, number>();
  let total = 0;
  for (const line of text.split('\n',)) {
    if (line === '')
      continue;
    const match = /open(?:at2?)?\(.*?"((?:[^"\\]|\\.)*)".*\)\s*=\s*(-?\d+)/u.exec(line,);
    if (match === null)
      continue;
    const fd = Number(match[2],);
    if (fd < 0)
      continue;
    let path = match[1].replaceAll('\\"', '"',).replaceAll('\\\\', '\\',);
    if (!path.startsWith('/',))
      path = resolve(home, path,);
    counts.set(path, (counts.get(path,) ?? 0) + 1,);
    total += 1;
  }
  console.log(`raw total successful opens=${String(total,)} distinct=${String(counts.size,)}`,);
  const sorted = [...counts.entries(),].sort(([a,], [b,],) => a.localeCompare(b,),);
  for (const [path, count,] of sorted) {
    console.log(`open ${String(count,)} ${path}`,);
  }
}

await rawOpens('ours', [command, '--allowed', allowedPath, '--disallowed', disallowedPath,],);
await rawOpens('control-empty', ['--input-type=module', '--eval', '',],);

await rm(root, { recursive: true, force: true, },);
