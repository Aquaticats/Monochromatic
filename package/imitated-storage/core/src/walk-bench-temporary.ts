// TEMPORARY: walks timed over imitated storages, inside a throwaway guest, as root.
// node walk-bench-temporary.ts <test binary> <rounds>
import { execFileSync, spawnSync, } from 'node:child_process';
import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync, } from 'node:fs';
import { setTimeout as pause, } from 'node:timers/promises';
import { BLOCK_COUNTS_FILE, } from './mount-block.ts';
import { mountStorage, } from './storages.ts';

const [bin = '', rounds = '10',] = process.argv.slice(2,);
const ARMS = ['old', 'mended',];
const LIBRARY = '/var/tmp/walk-library';
const SONG_BYTES = 64 * 1024 * 1024;

function tree(root: string, folders: number, files: number,): void {
  for (let folder = 0; folder < folders; folder += 1) {
    const path = `${root}/artist${Math.floor(folder / 20,)}/album${folder}`;
    mkdirSync(path, { recursive: true, },);
    for (let file = 0; file < files; file += 1)
      writeFileSync(`${path}/track${file}.flac`, '',);
  }
}

// The files of one folder are made far apart: each in one of 64 folders at the top, then moved where it belongs.
function scattered(root: string, folders: number, files: number,): void {
  for (let stage = 0; stage < 64; stage += 1)
    mkdirSync(`${root}-stage${stage}`, { recursive: true, },);
  let random = 1;
  for (let folder = 0; folder < folders; folder += 1)
    mkdirSync(`${root}/album${folder}`, { recursive: true, },);
  for (let file = 0; file < files; file += 1) {
    for (let folder = 0; folder < folders; folder += 1) {
      random = (random * 48_271) % 2_147_483_647;
      const staged = `${root}-stage${random % 64}/f${folder}-${file}`;
      writeFileSync(staged, '',);
      renameSync(staged, `${root}/album${folder}/track${file}.flac`,);
    }
  }
}

function counts(): { reads: number; busyMs: number; } {
  try {
    return JSON.parse(readFileSync(BLOCK_COUNTS_FILE, 'utf8',),);
  }
  catch {
    return { reads: 0, busyMs: 0, };
  }
}

async function run(storageName: string, root: string, song: string | undefined,): Promise<void> {
  for (let round = 0; round < Number(rounds,); round += 1) {
    for (let step = 0; step < ARMS.length; step += 1) {
      const arm = ARMS[(round + step) % ARMS.length]!;
      for (const playing of song ? [false, true,] : [false,]) {
        execFileSync('sync',);
        writeFileSync('/proc/sys/vm/drop_caches', '3',);
        await pause(300,);
        const before = counts();
        const out = spawnSync(bin, ['walk_bench_temporary::one_walk', '--exact', '--ignored', '--nocapture',], {
          encoding: 'utf8',
          stdio: ['ignore', 'pipe', 'pipe',],
          timeout: 600_000,
          env: { ...process.env, MP_ARM: arm, MP_WALK_ROOT: root, ...(playing ? { MP_SONG: song, } : {}), },
        },);
        if (round === 0)
          console.log(out.stderr.split('\n',).filter(function trace(text,): boolean { return text.startsWith('TRACE',); },).slice(0, 80,).join('\n',),);
        await pause(250,);
        const after = counts();
        const line = out.stdout.split('\n',).find(function walked(text,): boolean {
          return text.includes('WALKED',);
        },) ?? 'WALKED missing';
        console.log(`${line.slice(line.indexOf('WALKED',),)} storage=${storageName} tree=${root.split('/',).at(-1,)} arm=${arm} song=${playing ? 'yes' : 'no'} round=${round} reads=${after.reads - before.reads} busy=${Math.round(after.busyMs - before.busyMs,)}`,);
      }
    }
  }
}

async function main(): Promise<void> {
  const programs = { node: process.execPath, rclone: 'rclone', };
  rmSync(LIBRARY, { recursive: true, force: true, },);
  tree(`${LIBRARY}/small`, 100, 5,);
  const share = await mountStorage({ storage: { family: 'network', protocol: 'smb', roundTripMs: 90, }, library: LIBRARY, programs, },);
  await run('smb-distant', `${share.library}/small`, undefined,);
  await share.unmount();
  console.log('BENCH DONE',);
}

await main();
