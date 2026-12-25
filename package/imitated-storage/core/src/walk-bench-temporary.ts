// TEMPORARY: walks timed over imitated storages, inside a throwaway guest, as root.
// node walk-bench-temporary.ts <test binary> <rounds>
import { execFileSync, } from 'node:child_process';
import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync, } from 'node:fs';
import { setTimeout as pause, } from 'node:timers/promises';
import { BLOCK_COUNTS_FILE, } from './mount-block.ts';
import { mountStorage, } from './storages.ts';

const [bin = '', rounds = '10',] = process.argv.slice(2,);
const ARMS = ['fixed1', 'fixed8', 'fixed32', 'mended',];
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
        const out = execFileSync(bin, ['walk_bench_temporary::one_walk', '--exact', '--ignored', '--nocapture',], {
          encoding: 'utf8',
          stdio: ['ignore', 'pipe', 'ignore',],
          timeout: 600_000,
          env: { ...process.env, MP_ARM: arm, MP_WALK_ROOT: root, ...(playing ? { MP_SONG: song, } : {}), },
        },);
        await pause(250,);
        const after = counts();
        const line = out.split('\n',).find(function walked(text,): boolean {
          return text.includes('WALKED',);
        },) ?? 'WALKED missing';
        console.log(`${line.slice(line.indexOf('WALKED',),)} storage=${storageName} tree=${root.split('/',).at(-1,)} arm=${arm} song=${playing ? 'yes' : 'no'} round=${round} reads=${after.reads - before.reads} busy=${Math.round(after.busyMs - before.busyMs,)}`,);
      }
    }
  }
}

async function main(): Promise<void> {
  const programs = { node: process.execPath, rclone: 'rclone', };
  const block = { family: 'block' as const, model: 'queued-hard-disk', };
  rmSync(LIBRARY, { recursive: true, force: true, },);
  tree(`${LIBRARY}/small`, 400, 5,);
  tree(`${LIBRARY}/large`, 8, 1000,);
  writeFileSync(`${LIBRARY}/song.bin`, Buffer.alloc(SONG_BYTES, 1,),);

  const exfat = await mountStorage({ storage: { ...block, mkfs: ['mkfs.exfat', '-c', '4M',], }, library: LIBRARY, programs, },);
  console.log(`scheduler ${readFileSync('/sys/block/nbd0/queue/scheduler', 'utf8',).trim()} requests ${readFileSync('/sys/block/nbd0/queue/nr_requests', 'utf8',).trim()}`,);
  for (const name of ['small', 'large',])
    await run('disk-exfat', `${exfat.library}/${name}`, `${exfat.library}/song.bin`,);
  await exfat.unmount();

  rmSync(`${LIBRARY}/small`, { recursive: true, },);
  rmSync(`${LIBRARY}/large`, { recursive: true, },);
  const ext4 = await mountStorage({ storage: { ...block, mkfs: ['mkfs.ext4', '-q', '-F',], }, library: LIBRARY, programs, },);
  scattered(`${ext4.library}/scattered`, 40, 40,);
  await run('disk-ext4', `${ext4.library}/scattered`, `${ext4.library}/song.bin`,);
  await ext4.unmount();

  rmSync(LIBRARY, { recursive: true, },);
  tree(`${LIBRARY}/small`, 100, 5,);
  tree(`${LIBRARY}/large`, 8, 500,);
  const share = await mountStorage({ storage: { family: 'network', protocol: 'smb', roundTripMs: 90, }, library: LIBRARY, programs, },);
  for (const name of ['small', 'large',])
    await run('smb-distant', `${share.library}/${name}`, undefined,);
  await share.unmount();
  console.log('BENCH DONE',);
}

await main();
