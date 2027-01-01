// Measures the desktop music player's start in the nested Wayland session.
// It records wall times to startup milestones, process and per-thread processor time,
// memory, screenshots of each main-surface commit, and optionally per-thread syscall counts.
// Fonts are reduced to eight files in a private user and mount namespace for the "few" arms.
import { spawn, spawnSync, type ChildProcess } from 'node:child_process';
import {
  chmodSync,
  closeSync,
  existsSync,
  mkdirSync,
  openSync,
  readdirSync,
  readFileSync,
  readSync,
  writeFileSync,
} from 'node:fs';
import { homedir } from 'node:os';
import { basename, dirname, join } from 'node:path';
import { createConnection, type Socket } from 'node:net';
import { inflateSync } from 'node:zlib';
import { setTimeout as wait } from 'node:timers/promises';

type FontCount = 'many' | 'few';
type Release = 'current' | 'alpha';
type Mode = 'timing' | 'trace';

interface Arm {
  name: string;
  bin: string;
  release: Release;
  fonts: FontCount;
}

interface Options {
  binCurrent: string;
  binAlpha: string;
  library: string;
  libraryLabel: string;
  nested: string;
  gpu: 'auto' | 'software';
  fewFonts: string;
  emptyFcCache: string;
  scratch: string;
  out: string;
  label: string;
  rounds: number;
  warmup: number;
  mode: Mode;
  arms: string;
  timeoutMs: number;
}

function parseArgs(argv: string[]): Options {
  const map: Record<string, string> = {};
  for (let i = 0; i < argv.length; i += 2) {
    map[argv[i].replace(/^--/, '')] = argv[i + 1];
  }
  return {
    binCurrent: map['bin-current'] ?? '',
    binAlpha: map['bin-alpha'] ?? '',
    library: map.library ?? '',
    libraryLabel: map['library-label'] ?? 'library',
    nested: map.nested ?? '',
    gpu: (map.gpu ?? 'auto') as 'auto' | 'software',
    fewFonts: map['few-fonts'] ?? '',
    emptyFcCache: map['empty-fc-cache'] ?? '',
    scratch: map.scratch ?? '',
    out: map.out ?? '',
    label: map.label ?? 'run',
    rounds: Number(map.rounds ?? '3'),
    warmup: Number(map.warmup ?? '1'),
    mode: (map.mode ?? 'timing') as Mode,
    arms: map.arms ?? '',
    timeoutMs: Number(map.timeout ?? '60000'),
  };
}

class Control {
  #socket: Socket;
  #buffer = '';
  #waiter: ((line: string) => void) | undefined;
  #error: Error | undefined;

  constructor(path: string) {
    this.#socket = createConnection(path);
    this.#socket.on('data', (chunk: Buffer) => {
      this.#buffer += chunk.toString();
      const newline = this.#buffer.indexOf('\n');
      if (newline >= 0) {
        const line = this.#buffer.slice(0, newline).trim();
        this.#buffer = this.#buffer.slice(newline + 1);
        const waiter = this.#waiter;
        this.#waiter = undefined;
        if (waiter) waiter(line);
      }
    });
    this.#socket.on('error', (error: Error) => {
      this.#error = error;
    });
  }

  request(line: string): Promise<string> {
    return new Promise((resolve, reject) => {
      if (this.#error) {
        reject(this.#error);
        return;
      }
      this.#waiter = resolve;
      this.#socket.write(line + '\n');
    });
  }

  close(): void {
    this.#socket.destroy();
  }
}

interface DecodedImage {
  width: number;
  height: number;
  data: Buffer;
}

function decodePng(path: string): DecodedImage {
  const bytes = readFileSync(path);
  let offset = 8;
  let width = 0;
  let height = 0;
  let channels = 0;
  const parts: Buffer[] = [];
  while (offset < bytes.length) {
    const length = bytes.readUInt32BE(offset);
    const type = bytes.subarray(offset + 4, offset + 8).toString('latin1');
    const body = bytes.subarray(offset + 8, offset + 8 + length);
    if (type === 'IHDR') {
      width = body.readUInt32BE(0);
      height = body.readUInt32BE(4);
      const color = body[9];
      channels = color === 6 ? 4 : color === 2 ? 3 : 0;
    } else if (type === 'IDAT') {
      parts.push(body);
    }
    offset += 12 + length;
  }
  const raw = inflateSync(Buffer.concat(parts));
  const stride = width * channels;
  const data = Buffer.alloc(stride * height);
  for (let row = 0; row < height; row++) {
    const filter = raw[row * (stride + 1)];
    for (let index = 0; index < stride; index++) {
      const value = raw[row * (stride + 1) + 1 + index];
      const left = index >= channels ? data[row * stride + index - channels] : 0;
      const up = row > 0 ? data[(row - 1) * stride + index] : 0;
      const upLeft = row > 0 && index >= channels ? data[(row - 1) * stride + index - channels] : 0;
      let predicted = 0;
      if (filter === 1) predicted = left;
      else if (filter === 2) predicted = up;
      else if (filter === 3) predicted = (left + up) >> 1;
      else if (filter === 4) {
        const estimate = left + up - upLeft;
        const distances = [
          Math.abs(estimate - left),
          Math.abs(estimate - up),
          Math.abs(estimate - upLeft),
        ];
        predicted = [left, up, upLeft][distances.indexOf(Math.min(...distances))];
      }
      data[row * stride + index] = (value + predicted) & 255;
    }
  }
  return { width, height, data };
}

function darkPixels(image: DecodedImage, x0: number, x1: number, y0: number, y1: number): number {
  const channels = image.data.length / (image.width * image.height);
  let count = 0;
  const right = Math.min(image.width, x1);
  const bottom = Math.min(image.height, y1);
  for (let y = y0; y < bottom; y++) {
    for (let x = x0; x < right; x++) {
      const at = (y * image.width + x) * channels;
      const r = image.data[at];
      const g = image.data[at + 1];
      const b = image.data[at + 2];
      if (Math.max(r, g, b) < 120) count++;
    }
  }
  return count;
}

function lineEpochMs(
  line: string,
  dateBase: Date,
  clockOffset?: { value?: number },
): number | undefined {
  const iso = /^(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2})\.(\d+)Z/.exec(line);
  if (iso) return Date.parse(iso[1] + 'Z') + Number('0.' + iso[2]) * 1000;
  const time = /^\[(\d{2}):(\d{2}):(\d{2})\.(\d+)\]/.exec(line);
  if (time) {
    const millis = Number(('0.' + time[4]) as string) * 1000;
    const result = Date.UTC(
      dateBase.getUTCFullYear(),
      dateBase.getUTCMonth(),
      dateBase.getUTCDate(),
      Number(time[1]),
      Number(time[2]),
      Number(time[3]),
    );
    return result + millis;
  }
  const old = /^\[(\d+\.\d+)\]/.exec(line);
  if (old) {
    const numeric = Number(old[1]);
    if (clockOffset) {
      if (clockOffset.value === undefined) clockOffset.value = Date.now() - numeric;
      return numeric + clockOffset.value;
    }
    return numeric;
  }
  return undefined;
}

interface CommitRecord {
  epochMs: number;
  callbackDoneMs?: number;
  darkTotal?: number;
  darkList?: number;
  darkLeft?: number;
  screenshotEpochMs?: number;
  screenshotAfterNextCommit?: boolean;
}

interface ThreadSnapshot {
  pid: number;
  tid: number;
  name: string;
  cpuMs: number;
}

interface CpuSnapshot {
  eventMs: number;
  sampledEpochMs: number;
  processCpuMs: number;
  threads: ThreadSnapshot[];
  memoryKb?: { rss: number; pss: number };
}

interface ThreadRecord {
  pid: number;
  tid: number;
  name: string;
  firstSeenMs: number;
  lastSeenMs: number;
  lastCpuMs: number;
  maxCpuMs: number;
}

interface ProcMemory {
  pid: number;
  role: string;
  rssKb: number;
  pssKb: number;
}

function childPids(pid: number): number[] {
  try {
    const text = readFileSync(`/proc/${pid}/task/${pid}/children`, 'utf8').trim();
    if (text === '') return [];
    return text.split(/\s+/).map(Number);
  } catch {
    return [];
  }
}

function descendants(pid: number): number[] {
  const result: number[] = [];
  const stack = [pid];
  while (stack.length > 0) {
    const current = stack.pop()!;
    result.push(current);
    for (const child of childPids(current)) stack.push(child);
  }
  return result;
}

function memoryOfPid(pid: number): { rssKb: number; pssKb: number } {
  let rssKb = 0;
  let pssKb = 0;
  try {
    const status = readFileSync(`/proc/${pid}/status`, 'utf8');
    const match = /^VmRSS:\s+(\d+)\s+kB$/m.exec(status);
    if (match) rssKb = Number(match[1]);
  } catch {}
  try {
    const rollup = readFileSync(`/proc/${pid}/smaps_rollup`, 'utf8');
    const match = /^Pss:\s+(\d+)\s+kB$/m.exec(rollup);
    if (match) pssKb = Number(match[1]);
  } catch {}
  return { rssKb, pssKb };
}

function sampleMemory(playerPid: number): { processes: ProcMemory[]; rssKb: number; pssKb: number } {
  const processes: ProcMemory[] = [];
  const pids = playerPid > 0 ? descendants(playerPid) : [];
  for (const pid of pids) {
    const mem = memoryOfPid(pid);
    processes.push({ pid, role: pid === playerPid ? 'window' : 'child', ...mem });
  }
  return {
    processes,
    rssKb: processes.reduce((sum, entry) => sum + entry.rssKb, 0),
    pssKb: processes.reduce((sum, entry) => sum + entry.pssKb, 0),
  };
}

function commOf(pid: number): string {
  try {
    return readFileSync(`/proc/${pid}/comm`, 'utf8').trim();
  } catch {
    return '';
  }
}

function processCpuMs(pid: number): number {
  try {
    const stat = readFileSync(`/proc/${pid}/stat`, 'utf8');
    const close = stat.lastIndexOf(')');
    const fields = stat.slice(close + 2).split(' ');
    const utime = Number(fields[11]);
    const stime = Number(fields[12]);
    const clk = 100;
    return ((utime + stime) * 1000) / clk;
  } catch {
    return 0;
  }
}

function threadCpuMs(tidPath: string): number {
  try {
    const text = readFileSync(join(tidPath, 'schedstat'), 'utf8');
    const first = Number(text.trim().split(/\s+/)[0]);
    if (Number.isFinite(first)) return first / 1_000_000;
  } catch {}
  try {
    const stat = readFileSync(join(tidPath, 'stat'), 'utf8');
    const close = stat.lastIndexOf(')');
    const fields = stat.slice(close + 2).split(' ');
    return ((Number(fields[11]) + Number(fields[12])) * 1000) / 100;
  } catch {
    return 0;
  }
}

function findPlayerPid(rootPid: number, wantedComm: string): number {
  for (const pid of descendants(rootPid)) {
    if (commOf(pid) === wantedComm) return pid;
  }
  return 0;
}

function browserEnv(extra: Record<string, string | undefined>): NodeJS.ProcessEnv {
  const env: NodeJS.ProcessEnv = {};
  for (const [key, value] of Object.entries(extra)) {
    if (value !== undefined) env[key] = value;
  }
  return env;
}

interface Suite {
  options: Options;
  runtimeRoot: string;
  control: Control;
  pwRuntime: string;
  coreName: string;
  pwEnv: NodeJS.ProcessEnv;
  compositor: ChildProcess;
  pipewire: ChildProcess;
  wireplumber: ChildProcess;
  sessionWayland: string;
  sessionBus: string;
  namespaceScript: string;
  turnCounter: number;
}

function sh(program: string, args: string[], env: NodeJS.ProcessEnv): string {
  const result = spawnSync(program, args, { env, encoding: 'utf8', timeout: 5000 });
  return `${result.stdout ?? ''}${result.stderr ?? ''}`;
}

async function startSuite(options: Options): Promise<Suite> {
  const uid = process.getuid();
  const runUser = `/run/user/${uid}`;
  const pwRuntime = existsSync(runUser) ? runUser : '';
  const runtimeBase = join(homedir(), 'temp', 'agent');
  mkdirSync(runtimeBase, { recursive: true });
  const runtimeRoot = join(runtimeBase, `fontstart-${process.pid}-${Date.now() % 100000}`);
  mkdirSync(runtimeRoot, { recursive: true, mode: 0o700 });
  const pwRuntimeDir = pwRuntime === '' ? runtimeRoot : pwRuntime;
  const base: NodeJS.ProcessEnv = browserEnv({
    PATH: '/usr/bin:/bin',
    HOME: runtimeRoot,
    XDG_RUNTIME_DIR: runtimeRoot,
    XDG_CONFIG_HOME: join(runtimeRoot, 'config'),
    XDG_STATE_HOME: join(runtimeRoot, 'state'),
    LANG: 'C.UTF-8',
    NO_COLOR: '1',
    DBUS_SESSION_BUS_ADDRESS: 'unix:path=/nonexistent',
    DBUS_SYSTEM_BUS_ADDRESS: 'unix:path=/nonexistent',
  });
  for (const folder of ['config', 'state', 'cache', 'shaders']) {
    mkdirSync(join(runtimeRoot, folder), { recursive: true });
  }
  mkdirSync(options.emptyFcCache, { recursive: true });

  let coreName = '';
  let pipewire: ChildProcess | undefined;
  for (let attempt = 0; attempt < 20; attempt++) {
    const candidate = `pipewire-${10000 + ((process.pid + attempt * 7919) % 40000)}`;
    const pwLog = openSync(join(runtimeRoot, `pipewire-${attempt}.log`), 'w');
    const serverRoot = join(runtimeRoot, `pw-${attempt}`);
    mkdirSync(serverRoot, { recursive: true });
    const env = browserEnv({
      ...base,
      HOME: serverRoot,
      XDG_RUNTIME_DIR: pwRuntimeDir,
      XDG_CONFIG_HOME: join(serverRoot, 'config'),
      XDG_STATE_HOME: join(serverRoot, 'state'),
      PIPEWIRE_CORE: candidate,
      PIPEWIRE_RUNTIME_DIR: pwRuntimeDir,
    });
    const child = spawn('pipewire', [], { env, stdio: ['ignore', 'ignore', pwLog] });
    let ready = false;
    for (let i = 0; i < 100; i++) {
      if (existsSync(join(pwRuntimeDir, candidate))) {
        ready = true;
        break;
      }
      if (child.exitCode !== null) break;
      await wait(10);
    }
    if (ready) {
      coreName = candidate;
      pipewire = child;
      break;
    }
    child.kill('SIGTERM');
    await wait(50);
  }
  if (!pipewire || coreName === '') throw new Error('pipewire did not start any candidate socket');

  const pwEnv: NodeJS.ProcessEnv = browserEnv({
    ...base,
    XDG_RUNTIME_DIR: pwRuntimeDir,
    PIPEWIRE_RUNTIME_DIR: pwRuntimeDir,
    PIPEWIRE_REMOTE: coreName,
  });
  const serverRoot = join(runtimeRoot, 'pw-wp');
  mkdirSync(serverRoot, { recursive: true });
  const wpEnv = browserEnv({
    ...pwEnv,
    HOME: serverRoot,
    XDG_CONFIG_HOME: join(serverRoot, 'config'),
    XDG_STATE_HOME: join(serverRoot, 'state'),
  });
  const wpLog = openSync(join(runtimeRoot, 'wireplumber.log'), 'w');
  const wireplumber = spawn('wireplumber', ['--profile', 'policy'], {
    env: wpEnv,
    stdio: ['ignore', 'ignore', wpLog],
  });
  await wait(500);

  const script = join(runtimeRoot, 'session.sh');
  writeFileSync(
    script,
    '#!/bin/sh\nprintf "%s\\n%s\\n" "$WAYLAND_DISPLAY" "$DBUS_SESSION_BUS_ADDRESS" > "$SESSION_FILE"\nexec sleep 100000\n',
  );
  chmodSync(script, 0o755);
  const sessionFile = join(runtimeRoot, 'session.txt');
  const controlPath = join(runtimeRoot, 'control');
  const compLog = openSync(join(runtimeRoot, 'compositor.log'), 'w');
  const compositor = spawn(
    options.nested,
    [
      '--headless',
      '--gpu',
      options.gpu,
      '--color-scheme',
      'light',
      '--socket',
      controlPath,
      '--size',
      '1000x720',
      '--',
      script,
    ],
    {
      env: browserEnv({ ...base, SESSION_FILE: sessionFile }),
      stdio: ['ignore', 'ignore', compLog],
    },
  );
  for (let i = 0; i < 1000 && !existsSync(sessionFile); i++) {
    if (compositor.exitCode !== null) break;
    await wait(10);
  }
  if (!existsSync(sessionFile)) {
    throw new Error(`compositor did not write the session file: ${readFileSync(join(runtimeRoot, 'compositor.log'), 'utf8').slice(-1000)}`);
  }
  const sessionLines = readFileSync(sessionFile, 'utf8').trim().split('\n');
  const sessionWayland = sessionLines[0];
  const sessionBus = sessionLines[1];
  const control = new Control(controlPath);
  for (let i = 0; i < 500; i++) {
    try {
      if ((await control.request('ping')) === 'ok') break;
    } catch {}
    await wait(10);
  }
  const namespaceScript = join(runtimeRoot, 'enter-font-namespace.sh');
  writeFileSync(
    namespaceScript,
    '#!/bin/sh\nset -eu\nmount --bind "$1" /usr/share/fonts\nmount --bind "$2" /var/cache/fontconfig\nshift 2\nexec "$@"\n',
  );
  chmodSync(namespaceScript, 0o755);
  return {
    options,
    runtimeRoot,
    control,
    pwRuntime: pwRuntimeDir,
    coreName,
    pwEnv,
    compositor,
    pipewire,
    wireplumber,
    sessionWayland,
    sessionBus,
    namespaceScript,
    turnCounter: 0,
  };
}

function logTail(path: string): { read: () => string } {
  let offset = 0;
  return {
    read: () => {
      let text = '';
      try {
        const fd = openSync(path, 'r');
        const size = readFileSync(path).length;
        if (size > offset) {
          const buffer = Buffer.alloc(size - offset);
          readSync(fd, buffer, 0, buffer.length, offset);
          offset = size;
          text = buffer.toString('utf8');
        }
        closeSync(fd);
      } catch {}
      return text;
    },
  };
}

async function waitForCompositorEmpty(suite: Suite): Promise<void> {
  for (let i = 0; i < 300; i++) {
    const reply = await suite.control.request('windows');
    if (reply === 'ok 0') return;
    await wait(20);
  }
}

function killOwnedTree(pid: number): void {
  for (const p of descendants(pid).reverse()) {
    try {
      process.kill(p, 'SIGTERM');
    } catch {}
  }
}

interface TraceCounts {
  opens: number;
  stats: number;
  reads: number;
  bytes: number;
  fontOpens: number;
  fontConfigOpens: number;
  fontStats: number;
  fontReads: number;
  fontBytes: number;
}

interface TraceThread extends TraceCounts {
  tid: number;
  pid: number;
  name: string;
  inPlayerProcess: boolean;
  firstMs?: number;
  lastMs?: number;
  beforePicture: TraceCounts;
  pictureToNames: TraceCounts;
  beforeRows: TraceCounts;
  rowMeasure: TraceCounts;
  afterRows: TraceCounts;
}

function emptyCounts(): TraceCounts {
  return {
    opens: 0,
    stats: 0,
    reads: 0,
    bytes: 0,
    fontOpens: 0,
    fontConfigOpens: 0,
    fontStats: 0,
    fontReads: 0,
    fontBytes: 0,
  };
}

function classifyTrace(
  traceDir: string,
  prefix: string,
  threadNames: Map<number, { name: string; pid: number; inPlayerProcess: boolean }>,
  library: string,
  spawnAbsMs: number,
  firstPictureAbsMs: number | undefined,
  firstNamesAbsMs: number | undefined,
  rowStartAbsMs: number | undefined,
  rowLayoutAbsMs: number | undefined,
): TraceThread[] {
  const files = existsSync(traceDir)
    ? readdirSync(traceDir).filter((name) => name.startsWith(prefix + '.') || name === prefix)
    : [];
  const byTid = new Map<number, TraceThread>();
  for (const file of files) {
    const suffix = file === prefix ? '' : file.slice(prefix.length + 1);
    const tid = Number(suffix.replace(/\.\d+$/, '') || '0');
    const info = threadNames.get(tid);
    let name = info?.name ?? '';
    const thread: TraceThread = {
      tid,
      pid: info?.pid ?? 0,
      name,
      inPlayerProcess: info?.inPlayerProcess ?? false,
      ...emptyCounts(),
      beforePicture: emptyCounts(),
      pictureToNames: emptyCounts(),
      beforeRows: emptyCounts(),
      rowMeasure: emptyCounts(),
      afterRows: emptyCounts(),
    };
    const path = join(traceDir, file);
    const text = readFileSync(path, 'utf8');
    for (const line of text.split('\n')) {
      const match = /^(\d+\.\d+)\s+(.*)$/.exec(line);
      if (!match) continue;
      const tsMs = Number(match[1]) * 1000;
      const body = match[2];
      if (body.startsWith('execve(') || body.startsWith('execveat(')) {
        const ex = /"([^"]*)"/.exec(body);
        if (ex) {
          name = basename(ex[1]);
          thread.name = name;
          const previous = threadNames.get(tid);
          threadNames.set(tid, {
            name,
            pid: previous?.pid ?? tid,
            inPlayerProcess: previous?.inPlayerProcess ?? false,
          });
        }
        continue;
      }
      if (body.startsWith('prctl(')) {
        const pr = /PR_SET_NAME,\s*"([^"]*)"/.exec(body);
        if (pr) {
          name = pr[1];
          thread.name = name;
          const previous = threadNames.get(tid);
          threadNames.set(tid, {
            name,
            pid: previous?.pid ?? 0,
            inPlayerProcess: previous?.inPlayerProcess ?? false,
          });
        }
        continue;
      }
      if (tsMs < spawnAbsMs) continue;
      const call = body.match(/^([a-zA-Z0-9_]+)\(/)?.[1] ?? '';
      if (!call) continue;
      const isOpen = call === 'openat' || call === 'openat2' || call === 'open';
      const isStat = call === 'newfstatat' || call === 'statx' || call === 'stat' || call === 'lstat' || call === 'fstat' || call === 'fstatat64' || call === 'stat64';
      const isRead = call === 'read' || call === 'pread64' || call === 'readv' || call === 'preadv';
      if (!isOpen && !isStat && !isRead) continue;
      let outcome = 0;
      if (isRead) {
        const ret = / = (-?\d+)/.exec(body);
        if (!ret || Number(ret[1]) <= 0) continue;
        outcome = Number(ret[1]);
      }
      let opened = '';
      if (isRead) {
        const fdPath = /^[a-zA-Z0-9_]+\(\d+<([^>]*)>/.exec(body);
        opened = fdPath ? fdPath[1] : '';
      } else {
        const pathMatch = /"([^"]*)"/.exec(body);
        opened = pathMatch ? pathMatch[1] : '';
      }
      const isFontFile = opened.startsWith('/usr/share/fonts/') || opened.startsWith('/usr/local/share/fonts/') || opened.includes('/.local/share/fonts/');
      const isFontConfig =
        opened.startsWith('/etc/fonts/') ||
        opened.startsWith('/usr/share/fontconfig/') ||
        opened.startsWith('/var/cache/fontconfig/') ||
        opened.includes('/fontconfig/') ||
        opened.includes('/.fontconfig/');
      const isFont = isFontFile || isFontConfig;
      const windows: TraceCounts[] = [];
      if (tsMs >= spawnAbsMs) windows.push(thread);
      if (firstPictureAbsMs === undefined || tsMs <= firstPictureAbsMs) windows.push(thread.beforePicture);
      if (firstPictureAbsMs !== undefined && firstNamesAbsMs !== undefined && tsMs > firstPictureAbsMs && tsMs <= firstNamesAbsMs) windows.push(thread.pictureToNames);
      if (rowStartAbsMs !== undefined && rowLayoutAbsMs !== undefined && tsMs >= rowStartAbsMs && tsMs <= rowLayoutAbsMs) windows.push(thread.rowMeasure);
      if (rowStartAbsMs !== undefined && tsMs < rowStartAbsMs) windows.push(thread.beforeRows);
      if (rowLayoutAbsMs !== undefined && firstPictureAbsMs !== undefined && tsMs > rowLayoutAbsMs && tsMs <= firstPictureAbsMs) windows.push(thread.afterRows);
      for (const target of windows) {
        if (isOpen) {
          target.opens++;
          if (isFontFile) target.fontOpens++;
          if (isFontConfig) target.fontConfigOpens++;
        } else if (isStat) {
          target.stats++;
          if (isFont) target.fontStats++;
        } else if (isRead) {
          target.reads++;
          target.bytes += outcome;
          if (isFont) {
            target.fontReads++;
            target.fontBytes += outcome;
          }
        }
      }
      if (thread.firstMs === undefined || tsMs - spawnAbsMs < thread.firstMs) thread.firstMs = tsMs - spawnAbsMs;
      if (thread.lastMs === undefined || tsMs - spawnAbsMs > thread.lastMs) thread.lastMs = tsMs - spawnAbsMs;
    }
    byTid.set(tid, thread);
  }
  return [...byTid.values()];
}

interface TurnResult {
  envLabel: string;
  arm: string;
  release: Release;
  fonts: FontCount;
  libraryLabel: string;
  gpu: string;
  round: number;
  counted: boolean;
  mode: Mode;
  error?: string;
  events: Record<string, number | undefined>;
  markers: { name: string; ms: number }[];
  commits: CommitRecord[];
  processStartMs: number;
  playerPid: number;
  memoryAfterNames: { processes: ProcMemory[]; rssKb: number; pssKb: number };
  snapshots: Record<string, CpuSnapshot>;
  threads: ThreadRecord[];
  trace?: TraceThread[];
  traceDir?: string;
}

async function runTurn(
  suite: Suite,
  arm: Arm,
  round: number,
  counted: boolean,
): Promise<TurnResult> {
  const options = suite.options;
  const turn = suite.turnCounter++;
  const dateBase = new Date();
  const turnRoot = join(suite.runtimeRoot, `turn-${turn}`);
  const home = join(turnRoot, 'home');
  mkdirSync(join(home, '.config', 'musicplayer'), { recursive: true });
  mkdirSync(join(home, '.state'), { recursive: true });
  mkdirSync(join(home, '.local', 'share'), { recursive: true });
  writeFileSync(join(home, '.config', 'musicplayer', 'session.json'), '{"auto_play_on_select":true}');
  const logsDir = join(options.scratch, 'logs');
  mkdirSync(logsDir, { recursive: true });
  const logPath = join(
    logsDir,
    `${options.label}-${options.libraryLabel}-${options.gpu}-r${round}-${arm.name}-${turn}.log`,
  );
  const logFd = openSync(logPath, 'w');
  const envEntries: Record<string, string | undefined> = {
    PATH: '/usr/bin:/bin',
    HOME: home,
    XDG_CONFIG_HOME: join(home, '.config'),
    XDG_STATE_HOME: join(home, '.state'),
    XDG_DATA_HOME: join(home, '.local', 'share'),
    XDG_CACHE_HOME: join(turnRoot, 'cache'),
    XDG_RUNTIME_DIR: suite.runtimeRoot,
    WAYLAND_DISPLAY: suite.sessionWayland,
    DBUS_SESSION_BUS_ADDRESS: suite.sessionBus,
    PIPEWIRE_RUNTIME_DIR: suite.pwRuntime,
    PIPEWIRE_REMOTE: suite.coreName,
    MUSIC_PLAYER_COLOR_SCHEME: 'light',
    NO_COLOR: '1',
    LANG: 'C.UTF-8',
    WAYLAND_DEBUG: 'client',
    RUST_LOG: 'info,music_player::ui_lists::track_layout=debug',
    MESA_SHADER_CACHE_DIR: join(suite.runtimeRoot, 'shaders'),
    LIBGL_ALWAYS_SOFTWARE: options.gpu === 'software' ? '1' : undefined,
  };
  mkdirSync(join(turnRoot, 'cache'), { recursive: true });
  const args = [options.library];
  let spawnCommand = arm.bin;
  let spawnArgs = args;
  let traceDir: string | undefined;
  let tracePrefix: string | undefined;
  if (options.mode === 'trace') {
    const traceRoot = join(options.scratch, 'traces');
    mkdirSync(traceRoot, { recursive: true });
    traceDir = join(traceRoot, `${options.label}-${options.libraryLabel}-${options.gpu}-${arm.name}-${turn}`);
    mkdirSync(traceDir, { recursive: true });
    tracePrefix = 'player';
    spawnCommand = 'strace';
    spawnArgs = [
      '-f',
      '-ff',
      '-ttt',
      '-y',
      '-o',
      join(traceDir, tracePrefix),
      '-e',
      'trace=openat,openat2,open,newfstatat,statx,stat,lstat,fstat,read,pread64,readv,preadv,prctl,execve,execveat',
      '--',
      arm.bin,
      ...args,
    ];
  }
  if (arm.fonts === 'few') {
    const inner = [spawnCommand, ...spawnArgs];
    spawnCommand = 'unshare';
    spawnArgs = [
      '--user',
      '--map-root-user',
      '--mount',
      '--propagation',
      'private',
      '--',
      '/bin/sh',
      suite.namespaceScript,
      options.fewFonts,
      options.emptyFcCache,
      ...inner,
    ];
  }
  const spawnEpoch = Date.now();
  const child = spawn(spawnCommand, spawnArgs, {
    env: browserEnv(envEntries),
    stdio: ['ignore', 'ignore', logFd],
  });
  const childPid = child.pid!;
  const wantedComm = basename(arm.bin).slice(0, 15);
  const tail = logTail(logPath);
  let accumulated = '';
  let mainSurface: number | undefined;
  let pendingBuffer = false;
  const commits: CommitRecord[] = [];
  const pendingCommitShots: CommitRecord[] = [];
  const mainCallbacks = new Set<string>();
  let lastCallbackDone: number | undefined;
  const clockOffset: { value?: number } = {};
  const events: Record<string, number | undefined> = {};
  const markers: { name: string; ms: number }[] = [];
  let rowStartEpoch: number | undefined;
  let rowLayoutEpoch: number | undefined;
  const addMarker = (name: string, epoch: number): void => {
    markers.push({ name, ms: epoch - spawnEpoch });
  };
  let playerPid = 0;
  const threads = new Map<number, ThreadRecord>();
  const snapshots: Record<string, CpuSnapshot> = {};
  let playerFoundEpochMs = 0;
  let songsFound = false;
  let firstPictureCommit: CommitRecord | undefined;
  let firstTextCommit: CommitRecord | undefined;
  let firstNamesCommit: CommitRecord | undefined;
  let memoryAfterNames = { processes: [], rssKb: 0, pssKb: 0 };
  let scheduledQuit = false;

  const updateThreads = (): void => {
    const now = Date.now();
    for (const pid of descendants(childPid)) {
      let tids: string[] = [];
      try {
        tids = readdirSync(`/proc/${pid}/task`);
      } catch {
        continue;
      }
      for (const tidText of tids) {
        const tid = Number(tidText);
        if (!Number.isFinite(tid)) continue;
        const tidPath = `/proc/${pid}/task/${tidText}`;
        const name = commOf(tid);
        const cpuMs = threadCpuMs(tidPath);
        const existing = threads.get(tid);
        if (existing) {
          existing.name = name || existing.name;
          existing.lastSeenMs = now - spawnEpoch;
          existing.lastCpuMs = cpuMs;
          if (cpuMs > existing.maxCpuMs) existing.maxCpuMs = cpuMs;
        } else {
          threads.set(tid, {
            pid,
            tid,
            name,
            firstSeenMs: now - spawnEpoch,
            lastSeenMs: now - spawnEpoch,
            lastCpuMs: cpuMs,
            maxCpuMs: cpuMs,
          });
        }
      }
    }
  };

  const snapshot = (name: string, eventEpoch: number): void => {
    if (snapshots[name]) return;
    if (playerPid <= 0) {
      snapshotWithoutPlayer(name, eventEpoch);
      return;
    }
    const list: ThreadSnapshot[] = [];
    for (const pid of descendants(childPid)) {
      try {
        for (const tidText of readdirSync(`/proc/${pid}/task`)) {
          const tidPath = `/proc/${pid}/task/${tidText}`;
          list.push({
            pid,
            tid: Number(tidText),
            name: commOf(Number(tidText)),
            cpuMs: threadCpuMs(tidPath),
          });
        }
      } catch {}
    }
    const mem = memoryOfPid(playerPid);
    snapshots[name] = {
      eventMs: eventEpoch - spawnEpoch,
      sampledEpochMs: Date.now() - spawnEpoch,
      processCpuMs: processCpuMs(playerPid),
      threads: list,
      memoryKb: { rss: mem.rssKb, pss: mem.pssKb },
    };
  };

  const snapshotWithoutPlayer = (name: string, eventEpoch: number): void => {
    if (snapshots[name]) return;
    snapshots[name] = {
      eventMs: eventEpoch - spawnEpoch,
      sampledEpochMs: Date.now() - spawnEpoch,
      processCpuMs: 0,
      threads: [],
    };
  };

  const processNewText = () => {
    accumulated += tail.read();
    const lines = accumulated.split('\n');
    accumulated = lines.pop() ?? '';
    for (const line of lines) {
      const epoch = lineEpochMs(line, dateBase, clockOffset);
      if (epoch === undefined) continue;
      if (events.registryMs === undefined && line.includes('wl_display#') && line.includes('.get_registry(')) {
        events.registryMs = epoch - spawnEpoch;
        addMarker('registry', epoch);
      }
      if (events.createSurfaceMs === undefined && line.includes('-> wl_compositor#') && line.includes('.create_surface(')) {
        events.createSurfaceMs = epoch - spawnEpoch;
        addMarker('createSurface', epoch);
      }
      if (line.includes('the rows of a walk are listed')) {
        if (events.rowsListedMs === undefined) events.rowsListedMs = epoch - spawnEpoch;
        rowStartEpoch = rowStartEpoch ?? epoch;
        addMarker('rowsListed', epoch);
      }
      if (line.includes('queue applied; the library rows are projected next')) {
        if (events.queueAppliedMs === undefined) events.queueAppliedMs = epoch - spawnEpoch;
        rowStartEpoch = rowStartEpoch ?? epoch;
        addMarker('queueApplied', epoch);
      }
      if (line.includes('the track layout was published')) {
        if (events.layoutPublishedMs === undefined) events.layoutPublishedMs = epoch - spawnEpoch;
        addMarker('layoutPublished', epoch);
        const rowsMatch = /rows=(\d+)/.exec(line);
        if (rowsMatch && Number(rowsMatch[1]) > 0 && rowStartEpoch !== undefined && rowLayoutEpoch === undefined) {
          rowLayoutEpoch = epoch;
          events.rowLayoutMs = epoch - spawnEpoch;
          addMarker('rowLayout', epoch);
        }
      }
      if (line.includes('ui_state ') && line.includes('"reason":"layout"')) {
        if (events.uiStateLayoutMs === undefined) events.uiStateLayoutMs = epoch - spawnEpoch;
        addMarker('uiStateLayout', epoch);
      }
      const xdg = /get_xdg_surface\(new id xdg_surface[#@]\d+, wl_surface[#@](\d+)\)/.exec(line);
      if (xdg) {
        mainSurface = Number(xdg[1]);
        if (events.mainSurfaceMs === undefined) {
          events.mainSurfaceMs = epoch - spawnEpoch;
          addMarker('mainSurface', epoch);
        }
      }
      if (mainSurface !== undefined) {
        const request = /-> wl_surface[#@](\d+)\.frame\(new id wl_callback[#@](\d+)\)/.exec(line);
        if (request && Number(request[1]) === mainSurface) mainCallbacks.add(request[2]);
        const done = /wl_callback[#@](\d+)\.done\((\d+)\)/.exec(line);
        if (done && mainCallbacks.has(done[1]) && epoch !== undefined) lastCallbackDone = epoch;
        const surface = `wl_surface[#@]${mainSurface}`;
        if (new RegExp(`${surface}\\.attach\\(wl_buffer`).test(line)) pendingBuffer = true;
        else if (new RegExp(`${surface}\\.attach\\(nil`).test(line)) pendingBuffer = false;
        else if (new RegExp(`${surface}\\.commit\\(\\)`).test(line) && pendingBuffer && epoch !== undefined) {
          const commit: CommitRecord = {
            epochMs: epoch,
            callbackDoneMs: lastCallbackDone,
          };
          commits.push(commit);
          pendingCommitShots.push(commit);
          if (!firstPictureCommit) {
            firstPictureCommit = commit;
            events.firstPictureMs = epoch - spawnEpoch;
            addMarker('firstPicture', epoch);
            snapshot('firstPicture', epoch);
          }
          pendingBuffer = false;
        }
      }
    }
  };

  const screenshotCommit = async (commit: CommitRecord): Promise<void> => {
    if (songsFound) return;
    const shotPath = join(suite.runtimeRoot, `shot-${turn}-${commit.epochMs}.png`);
    try {
      const reply = await suite.control.request(`screenshot ${shotPath}`);
      if (reply !== 'ok' || !existsSync(shotPath)) return;
      const image = decodePng(shotPath);
      commit.screenshotEpochMs = Date.now() - spawnEpoch;
      commit.darkTotal = darkPixels(image, 0, image.width, 0, image.height);
      commit.darkList = darkPixels(image, 510, 980, 70, 560);
      commit.darkLeft = darkPixels(image, 0, 500, 0, 720);
      if (!firstTextCommit && (commit.darkTotal ?? 0) > 200) {
        firstTextCommit = commit;
        events.firstTextMs = commit.epochMs - spawnEpoch;
        addMarker('firstText', commit.epochMs);
        snapshot('firstText', commit.epochMs);
      }
      if (!firstNamesCommit && (commit.darkList ?? 0) > 1200) {
        firstNamesCommit = commit;
        songsFound = true;
        events.firstNamesMs = commit.epochMs - spawnEpoch;
        addMarker('firstNames', commit.epochMs);
        snapshot('firstNames', commit.epochMs);
      }
    } catch {}
  };

  const deadline = Date.now() + options.timeoutMs;
  let lastPoll = 0;
  while (Date.now() < deadline && !songsFound) {
    processNewText();
    if (playerPid <= 0) {
      playerPid = findPlayerPid(childPid, wantedComm);
      if (playerPid <= 0 && commOf(childPid) === wantedComm) playerPid = childPid;
      if (playerPid > 0 && playerFoundEpochMs === 0) {
        playerFoundEpochMs = Date.now();
        events.playerFoundMs = playerFoundEpochMs - spawnEpoch;
      }
    }
    const now = Date.now();
    if (now - lastPoll >= 2) {
      lastPoll = now;
      updateThreads();
    }
    while (pendingCommitShots.length > 0) {
      const commit = pendingCommitShots.shift()!;
      await screenshotCommit(commit);
    }
    if (child.exitCode !== null && commits.length === 0) break;
    await wait(1);
  }
  processNewText();
  while (pendingCommitShots.length > 0) {
    const commit = pendingCommitShots.shift()!;
    await screenshotCommit(commit);
  }
  updateThreads();
  let error: string | undefined;
  if (!songsFound) {
    error = `no song picture within ${options.timeoutMs} ms (exit=${child.exitCode})`;
  }
  if (songsFound) {
    await wait(300);
    updateThreads();
  }
  if (playerPid > 0) {
    memoryAfterNames = sampleMemory(playerPid);
    const finalCpu = processCpuMs(playerPid);
    snapshots['final'] = {
      eventMs: Date.now() - spawnEpoch,
      sampledEpochMs: Date.now() - spawnEpoch,
      processCpuMs: finalCpu,
      threads: [...threads.values()].map((t) => ({ tid: t.tid, name: t.name, cpuMs: t.lastCpuMs })),
      memoryKb: { rss: memoryAfterNames.rssKb, pss: memoryAfterNames.pssKb },
    };
  }
  try {
    await suite.control.request('close 0');
  } catch {}
  for (let i = 0; i < 200; i++) {
    if (child.exitCode !== null) break;
    await wait(20);
  }
  if (child.exitCode === null) killOwnedTree(childPid);
  await waitForCompositorEmpty(suite);
  closeSync(logFd);

  let trace: TraceThread[] | undefined;
  if (options.mode === 'trace' && traceDir && tracePrefix) {
    const threadNames = new Map<number, { name: string; pid: number; inPlayerProcess: boolean }>();
    for (const t of threads.values()) {
      threadNames.set(t.tid, {
        name: t.name,
        pid: t.pid,
        inPlayerProcess: playerPid > 0 && t.pid === playerPid,
      });
    }
    trace = classifyTrace(
      traceDir,
      tracePrefix,
      threadNames,
      options.library,
      spawnEpoch,
      firstPictureCommit?.epochMs,
      firstNamesCommit?.epochMs,
      rowStartEpoch,
      rowLayoutEpoch,
    );
  }
  return {
    envLabel: options.label,
    arm: arm.name,
    release: arm.release,
    fonts: arm.fonts,
    libraryLabel: options.libraryLabel,
    gpu: options.gpu,
    round,
    counted,
    mode: options.mode,
    error,
    events,
    markers,
    commits,
    processStartMs: events.registryMs ?? -1,
    playerPid,
    memoryAfterNames,
    snapshots,
    threads: [...threads.values()].sort((a, b) => a.tid - b.tid),
    trace,
    traceDir,
  };
}

async function main(): Promise<void> {
  const options = parseArgs(process.argv.slice(2));
  if (
    !options.binCurrent ||
    !options.library ||
    !options.nested ||
    !options.scratch ||
    !options.out ||
    !options.fewFonts ||
    !options.emptyFcCache
  ) {
    console.error(
      'usage: measure.ts --bin-current PATH --bin-alpha PATH --library DIR --library-label NAME --nested PATH --gpu auto|software --few-fonts DIR --empty-fc-cache DIR --scratch DIR --out FILE --label NAME --rounds N --warmup N --mode timing|trace --arms current-many,current-few,...',
    );
    process.exit(2);
  }
  const available: Arm[] = [];
  const pushArms = (prefix: string, release: Release, bin: string) => {
    if (!bin) return;
    available.push({ name: `${prefix}-many`, bin, release, fonts: 'many' });
    available.push({ name: `${prefix}-few`, bin, release, fonts: 'few' });
  };
  pushArms('current', 'current', options.binCurrent);
  pushArms('alpha', 'alpha', options.binAlpha);
  const orderNames = options.arms === '' ? available.map((a) => a.name) : options.arms.split(',');
  const arms: Arm[] = [];
  for (const name of orderNames) {
    const found = available.find((a) => a.name === name);
    if (!found) throw new Error(`unknown arm ${name}`);
    arms.push(found);
  }
  const suite = await startSuite(options);
  console.log('GPU', await suite.control.request('gpu'));
  const outLines: string[] = [];
  const rounds = options.warmup + options.rounds;
  for (let round = 0; round < rounds; round++) {
    const indices = arms.map((_, index) => index);
    const order = round % 2 === 0 ? indices : indices.reverse();
    for (const index of order) {
      const arm = arms[index];
      const counted = round >= options.warmup;
      const result = await runTurn(suite, arm, round, counted);
      outLines.push(JSON.stringify(result));
      writeFileSync(options.out, outLines.join('\n') + '\n');
      console.log(
        `turn round=${round} arm=${arm.name} counted=${counted} firstPicture=${(result.events.firstPictureMs ?? -1).toFixed(1)} firstNames=${(result.events.firstNamesMs ?? -1).toFixed(1)} rss=${(result.memoryAfterNames.rssKb / 1024).toFixed(1)}MB pss=${(result.memoryAfterNames.pssKb / 1024).toFixed(1)}MB ${result.error ?? ''}`,
      );
      if (result.error) console.error(`turn ${round}/${arm.name} error: ${result.error}`);
    }
  }
  try {
    await suite.control.request('quit');
  } catch {}
  await wait(200);
  suite.control.close();
  suite.compositor.kill('SIGTERM');
  suite.wireplumber.kill('SIGTERM');
  suite.pipewire.kill('SIGTERM');
  await wait(300);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
