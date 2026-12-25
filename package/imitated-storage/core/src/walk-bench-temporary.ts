// TEMPORARY: probing and timed walks over imitated storages, inside a throwaway guest, as root.
// node walk-bench-temporary.ts diagnose <test binary> [rounds]
import { execFileSync, spawn } from 'node:child_process';
import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { setTimeout as pause } from 'node:timers/promises';
import { mountStorage } from './storages.ts';

const [mode = 'diagnose', bin = '', roundsArg = '1'] = process.argv.slice(2);
const rounds = Number(roundsArg);
const LIBRARY = '/var/tmp/walk-library';
const SONG_BYTES = 64 * 1024 * 1024;

function tree(root: string, folders: number, files: number): void {
  rmSync(root, { recursive: true, force: true });
  for (let folder = 0; folder < folders; folder += 1) {
    const path = `${root}/artist${Math.floor(folder / 20)}/album${folder}`;
    mkdirSync(path, { recursive: true });
    for (let file = 0; file < files; file += 1)
      writeFileSync(`${path}/track${file}.flac`, '');
  }
}

function scattered(root: string, folders: number, files: number): void {
  rmSync(root, { recursive: true, force: true });
  for (let stage = 0; stage < 64; stage += 1)
    mkdirSync(`${root}-stage${stage}`, { recursive: true });
  let random = 1;
  for (let folder = 0; folder < folders; folder += 1)
    mkdirSync(`${root}/album${folder}`, { recursive: true });
  for (let file = 0; file < files; file += 1) {
    for (let folder = 0; folder < folders; folder += 1) {
      random = (random * 48_271) % 2_147_483_647;
      const staged = `${root}-stage${random % 64}/f${folder}-${file}`;
      writeFileSync(staged, '');
      renameSync(staged, `${root}/album${folder}/track${file}.flac`);
    }
  }
}

function folderList(root: string, folders: number, listPath: string): string[] {
  const paths: string[] = [];
  for (let folder = 0; folder < folders; folder += 1)
    paths.push(`${root}/artist${Math.floor(folder / 20)}/album${folder}`);
  writeFileSync(listPath, `${paths.join('\n')}\n`);
  return paths;
}

function runTest(test: string, extraArgs: string[], env: Record<string, string>): { out: string; err: string } {
  try {
    const stdout = execFileSync(bin, [`${test}`, '--exact', '--ignored', '--nocapture', ...extraArgs], {
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'pipe'],
      timeout: 600_000,
      env: { ...process.env, ...env },
    });
    return { out: stdout, err: '' };
  } catch (error) {
    const failed = error as { stdout?: string; stderr?: string; status?: number };
    console.log(`TEST FAILED status=${failed.status}`);
    console.log(failed.stdout ?? '');
    console.log(failed.stderr ?? '');
    throw error;
  }
}

function walk(root: string, arm: string, song?: string, showTrace = false): string {
  const { out, err } = runTest('walk_bench_temporary::one_walk', [], {
    MP_ARM: arm,
    MP_WALK_ROOT: root,
    ...(song ? { MP_SONG: song } : {}),
    ...(showTrace ? { MP_TRACE: '1' } : {}),
  });
  const line = out.split('\n').find((text) => text.includes('WALKED')) ?? 'WALKED missing';
  if (showTrace) {
    for (const traced of (out + '\n' + err).split('\n'))
      if (traced.includes('TRACE '))
        console.log(traced);
  }
  return line.slice(line.indexOf('WALKED'));
}

function probe(root: string, list: string, atOnce: number, showDetail = false): string {
  const { out } = runTest('imitated_share_probe_temporary::read_folders', [], {
    MP_PROBE_ROOT: root,
    MP_PROBE_LIST: list,
    MP_AT_ONCE: String(atOnce),
  });
  const lines = out.split('\n').filter((line) => line.startsWith('PROBE') || (showDetail && line.startsWith('DETAIL')));
  return lines.join('\n');
}

function capture(root: string, arm: string, label: string): void {
  const lines: string[] = [];
  const cap = spawn('tcpdump', ['-i', 'lo', '-n', '-tt', '-s', '0', '-l', 'tcp port 445'], {
    stdio: ['ignore', 'pipe', 'ignore'],
  });
  cap.stdout.on('data', (chunk) => {
    for (const line of String(chunk).split('\n'))
      if (line.trim() !== '')
        lines.push(line);
  });
  return (async () => {
    await pause(1000);
    const walked = walk(root, arm);
    await pause(500);
    cap.kill('SIGTERM');
    await pause(500);
    console.log(`CAPTURE ${label} arm=${arm} ${walked} packets=${lines.length}`);
    let first = 0;
    let lastClient = 0;
    let count = 0;
    for (const line of lines) {
      const match = line.match(/^(\d+\.\d+) IP (\S+) > (\S+):.* length (\d+)/);
      if (!match)
        continue;
      const stamp = Number(match[1]);
      if (label.endsWith('request-only')) {
        const outgoing = match[3]!.endsWith('.445');
        if (!outgoing || Number(match[4]) === 0)
          continue;
        if (first === 0) first = stamp;
        const at = Math.round((stamp - first) * 1000);
        console.log(`CAP ${label} t=${at}ms gap=${lastClient === 0 ? '-' : Math.round((stamp - lastClient) * 1000)}ms len=${match[4]}`);
        lastClient = stamp;
        count += 1;
        if (count >= 60)
          break;
        continue;
      }
      if (first === 0) first = stamp;
      const outgoing = match[3]!.endsWith('.445');
      const at = Math.round((stamp - first) * 1000);
      console.log(`CAP ${label} t=${at}ms ${outgoing ? 'C>S' : 'S>C'} len=${match[4]}`);
      count += 1;
      if (count >= 160)
        break;
    }
  })();
}

function straceProbe(root: string, list: string, atOnce: number): void {
  const stracePath = `/var/tmp/strace-probe-${atOnce}.log`;
  execFileSync('strace', [
    '-f', '-tt', '-T', '-e', 'trace=openat,getdents64,newfstatat,statx,close',
    '-o', stracePath,
    bin, 'imitated_share_probe_temporary::read_folders', '--exact', '--ignored', '--nocapture',
  ], {
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'pipe'],
    timeout: 600_000,
    env: { ...process.env, MP_PROBE_ROOT: root, MP_PROBE_LIST: list, MP_AT_ONCE: String(atOnce) },
  });
  console.log(`STRACE at_once=${atOnce} lines:`);
  for (const line of readFileSync(stracePath, 'utf8').split('\n').slice(0, 120))
    if (line.trim() !== '')
      console.log(`STRACE ${line}`);
}

async function diagnose(): Promise<void> {
  rmSync(LIBRARY, { recursive: true, force: true });
  tree(`${LIBRARY}/small`, 100, 5);
  tree(`${LIBRARY}/medium`, 12, 5);
  tree(`${LIBRARY}/hard`, 400, 5);
  writeFileSync(`${LIBRARY}/song.bin`, Buffer.alloc(SONG_BYTES, 1));
  const programs = { node: process.execPath, rclone: 'rclone' };
  const list16 = '/var/tmp/probe-16.txt';
  const list4 = '/var/tmp/probe-4.txt';
  const list2 = '/var/tmp/probe-2.txt';
  const shareArms = (process.env.MP_SHARE_ARMS ?? 'fixed1,fixed2,fixed3,fixed4,fixed8').split(',');

  const share = await mountStorage({ storage: { family: 'network', protocol: 'smb', roundTripMs: 90 }, library: LIBRARY, programs });
  folderList(`${share.library}/small`, 16, list16);
  folderList(`${share.library}/medium`, 4, list4);
  folderList(`${share.library}/medium`, 2, list2);
  console.log('MOUNT normal share');
  for (const atOnce of [1, 2, 3, 4, 8])
    console.log(`PROBE normal at_once=${atOnce} ${probe(`${share.library}/small`, list16, atOnce)}`);
  for (const atOnce of [1, 2])
    straceProbe(`${share.library}/medium`, list2, atOnce);
  for (let round = 0; round < rounds; round += 1) {
    for (const arm of shareArms) {
      const walked = walk(`${share.library}/small`, arm);
      console.log(`WALKED share-normal tree=small arm=${arm} round=${round} ${walked}`);
    }
  }
  await capture(`${share.library}/medium`, 'fixed1', 'normal-fixed1');
  await capture(`${share.library}/medium`, 'fixed2', 'normal-fixed2');
  await capture(`${share.library}/medium`, 'fixed8', 'normal-fixed8');
  await capture(`${share.library}/medium`, 'fixed2', 'normal-fixed2-request-only');
  await capture(`${share.library}/medium`, 'fixed8', 'normal-fixed8-request-only');
  console.log('TRACE mended share');
  console.log(walk(`${share.library}/medium`, 'mended', undefined, true));
  await share.unmount();

  process.env.MP_CIFS_OPTIONS = 'tcpnodelay';
  const fast = await mountStorage({ storage: { family: 'network', protocol: 'smb', roundTripMs: 90 }, library: LIBRARY, programs });
  console.log('MOUNT tcpnodelay share');
  for (const atOnce of [1, 2, 8])
    console.log(`PROBE tcpnodelay at_once=${atOnce} ${probe(`${fast.library}/small`, list16, atOnce)}`);
  for (const arm of ['fixed1', 'fixed2', 'fixed8']) {
    for (let round = 0; round < rounds; round += 1) {
      const walked = walk(`${fast.library}/medium`, arm);
      console.log(`WALKED share-tcpnodelay tree=medium arm=${arm} round=${round} ${walked}`);
    }
  }
  await capture(`${fast.library}/medium`, 'fixed2', 'tcpnodelay-fixed2');
  await fast.unmount();
  delete process.env.MP_CIFS_OPTIONS;

  if (process.env.MP_HARD === '1') {
    const block = { family: 'block' as const, model: 'queued-hard-disk' };
    const exfat = await mountStorage({
      storage: { ...block, mkfs: ['mkfs.exfat', '-c', '4M'] },
      library: LIBRARY,
      programs,
    });
    for (const arm of ['fixed1', 'fixed2', 'fixed4', 'fixed8']) {
      const walked = walk(`${exfat.library}/hard`, arm);
      console.log(`WALKED disk-exfat tree=hard arm=${arm} song=no round=0 ${walked}`);
    }
    console.log('TRACE mended hard disk');
    console.log(walk(`${exfat.library}/hard`, 'mended', undefined, true));
    await exfat.unmount();
  }
  console.log('BENCH DONE');
}

async function bench(): Promise<void> {
  const programs = { node: process.execPath, rclone: 'rclone' };
  const LOCAL = '/var/tmp/local-tree';
  rmSync(LOCAL, { recursive: true, force: true });
  tree(`${LOCAL}/small`, 400, 5);
  scattered(`${LOCAL}/scattered`, 40, 40);
  rmSync(LIBRARY, { recursive: true, force: true });
  tree(`${LIBRARY}/small`, 400, 5);
  tree(`${LIBRARY}/large`, 8, 1000);
  writeFileSync(`${LIBRARY}/song.bin`, Buffer.alloc(SONG_BYTES, 1));

  const armOrder = (process.env.MP_BENCH_ARMS ?? 'before,new').split(',');
  async function runTree(label: string, root: string, song: string | undefined, rounds: number): Promise<void> {
    for (const playing of song ? [false, true] : [false]) {
      for (let round = 0; round < rounds; round += 1) {
        for (let step = 0; step < armOrder.length; step += 1) {
          const arm = armOrder[(round + step) % armOrder.length]!;
          execFileSync('sync');
          writeFileSync('/proc/sys/vm/drop_caches', '3');
          await pause(250);
          const walked = walk(root, arm, playing ? song : undefined);
          console.log(`WALKED ${label} tree=${root.split('/').at(-1)} arm=${arm} song=${playing ? 'yes' : 'no'} round=${round} ${walked}`);
        }
      }
    }
  }

  await runTree('local', `${LOCAL}/small`, undefined, rounds);
  await runTree('local', `${LOCAL}/scattered`, undefined, rounds);

  const oldCifs = process.env.MP_CIFS_OPTIONS;
  delete process.env.MP_CIFS_OPTIONS;
  rmSync(LIBRARY, { recursive: true, force: true });
  tree(`${LIBRARY}/small`, 100, 5);
  tree(`${LIBRARY}/large`, 8, 500);
  const share = await mountStorage({ storage: { family: 'network', protocol: 'smb', roundTripMs: 90 }, library: LIBRARY, programs });
  await runTree('share', `${share.library}/small`, undefined, rounds);
  await runTree('share', `${share.library}/large`, undefined, rounds);
  await share.unmount();
  if (oldCifs !== undefined) process.env.MP_CIFS_OPTIONS = oldCifs;

  rmSync(LIBRARY, { recursive: true, force: true });
  tree(`${LIBRARY}/small`, 400, 5);
  tree(`${LIBRARY}/large`, 8, 1000);
  writeFileSync(`${LIBRARY}/song.bin`, Buffer.alloc(SONG_BYTES, 1));
  const block = { family: 'block' as const, model: 'queued-hard-disk' };
  const exfat = await mountStorage({
    storage: { ...block, mkfs: ['mkfs.exfat', '-c', '4M'] },
    library: LIBRARY,
    programs,
  });
  await runTree('disk-exfat', `${exfat.library}/small`, `${exfat.library}/song.bin`, rounds);
  await runTree('disk-exfat', `${exfat.library}/large`, `${exfat.library}/song.bin`, rounds);
  await exfat.unmount();
  console.log('BENCH DONE');
}

async function cause(): Promise<void> {
  rmSync(LIBRARY, { recursive: true, force: true });
  tree(`${LIBRARY}/small`, 16, 5);
  tree(`${LIBRARY}/capture`, 4, 5);
  const programs = { node: process.execPath, rclone: 'rclone' };
  const list16 = '/var/tmp/probe-16.txt';
  folderList(`${LIBRARY}/small`, 16, list16);

  async function once(label: string, cifsOptions: string | undefined): Promise<void> {
    if (cifsOptions === undefined)
      delete process.env.MP_CIFS_OPTIONS;
    else
      process.env.MP_CIFS_OPTIONS = cifsOptions;
    const share = await mountStorage({ storage: { family: 'network', protocol: 'smb', roundTripMs: 90 }, library: LIBRARY, programs });
    folderList(`${share.library}/small`, 16, list16);
    console.log(`MOUNT ${label}`);
    for (const atOnce of [1, 2, 3, 4, 8])
      console.log(`PROBE ${label} at_once=${atOnce} ${probe(`${share.library}/small`, list16, atOnce)}`);
    await capture(`${share.library}/capture`, 'fixed2', `${label}-fixed2`);
    await capture(`${share.library}/capture`, 'fixed2', `${label}-fixed2-request-only`);
    await share.unmount();
  }

  await once('normal', undefined);
  await once('tcpnodelay', 'tcpnodelay');
  delete process.env.MP_CIFS_OPTIONS;
  console.log('CAUSE DONE');
}

async function main(): Promise<void> {
  if (mode === 'diagnose')
    await diagnose();
  else if (mode === 'bench')
    await bench();
  else if (mode === 'cause')
    await cause();
  else
    throw new Error(`unknown mode ${mode}`);
}

await main();
