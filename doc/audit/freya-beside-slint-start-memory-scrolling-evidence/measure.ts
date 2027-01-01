import { spawn, spawnSync, type ChildProcess } from 'node:child_process';
import {
  closeSync,
  existsSync,
  linkSync,
  mkdirSync,
  openSync,
  readSync,
  readFileSync,
  writeFileSync,
  chmodSync,
} from 'node:fs';
import { homedir } from 'node:os';
import { basename, dirname, join } from 'node:path';
import { createConnection, type Socket } from 'node:net';
import { inflateSync } from 'node:zlib';
import { setTimeout as wait } from 'node:timers/promises';

type WindowKind = 'freya' | 'slint';

interface Options {
  window: WindowKind | '';
  library: string;
  songs: number;
  freyaBin: string;
  slintBin: string;
  engine: string;
  nested: string;
  gpu: 'auto' | 'software';
  scratch: string;
  out: string;
  label: string;
  rounds: number;
  warmup: number;
  single: boolean;
}

function parseArgs(argv: string[]): Options {
  const map: Record<string, string> = {};
  for (let i = 0; i < argv.length; i += 2) {
    map[argv[i].replace(/^--/, '')] = argv[i + 1];
  }
  return {
    window: (map.window ?? '') as WindowKind | '',
    library: map.library ?? '',
    songs: Number(map.songs ?? '1000'),
    freyaBin: map['freya-bin'] ?? '',
    slintBin: map['slint-bin'] ?? '',
    engine: map.engine ?? '',
    nested: map.nested ?? '',
    gpu: (map.gpu ?? 'auto') as 'auto' | 'software',
    scratch: map.scratch ?? '',
    out: map.out ?? '',
    label: map.label ?? 'run',
    rounds: Number(map.rounds ?? '3'),
    warmup: Number(map.warmup ?? '1'),
    single: map.single === '1',
  };
}

// One request at a time over the compositor's Unix control socket.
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

// Counts dark text pixels in the track list pane of both light-scheme windows (x=510..980, y=70..560).
function darkPixelsInList(image: DecodedImage): number {
  const channels = image.data.length / (image.width * image.height);
  let count = 0;
  const x0 = 510;
  const x1 = Math.min(image.width, 980);
  const y0 = 70;
  const y1 = Math.min(image.height, 560);
  for (let y = y0; y < y1; y++) {
    for (let x = x0; x < x1; x++) {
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
  const iso = /^(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d+)Z/.exec(line);
  if (iso) return Date.parse(iso[1] + 'Z');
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
  const old = /^\[\s*(\d+\.\d+)\]/.exec(line);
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

interface FrameEvent {
  epochMs: number;
  callbackDoneMs?: number;
}

interface LogAnalysis {
  mainSurface: number | undefined;
  commits: FrameEvent[];
  dmabufBuffers: number;
  shmBuffers: number;
  lines: string[];
}

function analyzeLog(text: string, dateBase: Date): LogAnalysis {
  const lines = text.split('\n');
  let mainSurface: number | undefined;
  const commits: FrameEvent[] = [];
  let pendingBuffer = false;
  let lastCallbackDone: number | undefined;
  const mainCallbacks = new Set<string>();
  const callbackTimes = new Map<string, number>();
  let dmabufBuffers = 0;
  let shmBuffers = 0;
  for (const line of lines) {
    const epoch = lineEpochMs(line, dateBase);
    const xdg = /get_xdg_surface\(new id xdg_surface[#@]\d+, wl_surface[#@](\d+)\)/.exec(line);
    if (xdg) mainSurface = Number(xdg[1]);
    const request = /-> wl_surface[#@](\d+)\.frame\(new id wl_callback[#@](\d+)\)/.exec(line);
    if (request && mainSurface !== undefined && Number(request[1]) === mainSurface) {
      mainCallbacks.add(request[2]);
    }
    const done = /wl_callback[#@](\d+)\.done\((\d+)\)/.exec(line);
    if (done && epoch !== undefined) {
      const id = done[1];
      if (mainCallbacks.has(id)) {
        lastCallbackDone = epoch;
        callbackTimes.set(id, epoch);
      }
    }
    if (line.includes('zwp_linux_buffer_params_v1') && /(create_immed|create)\(/.test(line)) {
      dmabufBuffers++;
    }
    if (line.includes('wl_shm_pool') && line.includes('.create_buffer(')) {
      shmBuffers++;
    }
    if (mainSurface !== undefined) {
      const surface = `wl_surface[#@]${mainSurface}`;
      if (new RegExp(`${surface}\\.attach\\(wl_buffer`).test(line)) {
        pendingBuffer = true;
      } else if (new RegExp(`${surface}\\.attach\\(nil`).test(line)) {
        pendingBuffer = false;
      } else if (new RegExp(`${surface}\\.commit\\(\\)`).test(line) && pendingBuffer && epoch !== undefined) {
        const recentDone = lastCallbackDone !== undefined && epoch - lastCallbackDone <= 100 ? lastCallbackDone : undefined;
        commits.push({ epochMs: epoch, callbackDoneMs: recentDone });
        pendingBuffer = false;
      }
    }
  }
  return { mainSurface, commits, dmabufBuffers, shmBuffers, lines };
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

function sampleMemory(playerPid: number, engineName: string): { processes: ProcMemory[]; rssKb: number; pssKb: number } {
  const processes: ProcMemory[] = [];
  for (const pid of descendants(playerPid)) {
    const mem = memoryOfPid(pid);
    const role = pid === playerPid ? 'window' : engineName;
    processes.push({ pid, role, ...mem });
  }
  return {
    processes,
    rssKb: processes.reduce((sum, entry) => sum + entry.rssKb, 0),
    pssKb: processes.reduce((sum, entry) => sum + entry.pssKb, 0),
  };
}

function makeToneWav(seconds: number): Buffer {
  const rate = 8000;
  const samples = Math.round(rate * seconds);
  const dataBytes = samples * 2;
  const bytes = Buffer.alloc(44 + dataBytes);
  bytes.write('RIFF', 0);
  bytes.writeUInt32LE(36 + dataBytes, 4);
  bytes.write('WAVEfmt ', 8);
  bytes.writeUInt32LE(16, 16);
  bytes.writeUInt16LE(1, 20);
  bytes.writeUInt16LE(1, 22);
  bytes.writeUInt32LE(rate, 24);
  bytes.writeUInt32LE(rate * 2, 28);
  bytes.writeUInt16LE(2, 32);
  bytes.writeUInt16LE(16, 34);
  bytes.write('data', 36);
  bytes.writeUInt32LE(dataBytes, 40);
  for (let n = 0; n < samples; n++) {
    const sample = Math.round(Math.sin((2 * Math.PI * 440 * n) / rate) * 4000);
    bytes.writeInt16LE(sample, 44 + n * 2);
  }
  return bytes;
}

const SHORT_TITLES = [
  'Slow Tide',
  'Paper Kite',
  'Lanterns at Dusk',
  'Harbour Lights',
  'Tin Roof Rain',
  'Orchard Morning',
  'Ferry Crossing',
  'Kite Over the Fields',
];
const LONG_TITLES = [
  'The Long Road Home from the Harbour at Night, Passing Every Lantern and Every Quiet Pier (Remastered Edition)',
  'A Paper Kite Above the Orchard Where the Ferry Leaves and the Lanterns Are Still Lit at Dusk (Anniversary Edition)',
];
const FOLDER = 'Moss and Ember';

function ensureLibrary(root: string, songs: number): void {
  const folder = join(root, FOLDER);
  const marker = join(root, `.made-${songs}`);
  if (existsSync(marker)) return;
  mkdirSync(folder, { recursive: true });
  const baseDir = `${root}-tone-files`;
  mkdirSync(baseDir, { recursive: true });
  const baseLong = join(baseDir, 'tone-long.wav');
  writeFileSync(baseLong, makeToneWav(60));
  const baseShorts: string[] = [];
  for (let copy = 0; copy < 12; copy++) {
    const path = join(baseDir, `tone-short-${copy}.wav`);
    writeFileSync(path, makeToneWav(0.05));
    baseShorts.push(path);
  }
  const titles = [...SHORT_TITLES, ...LONG_TITLES];
  for (let index = 0; index < songs; index++) {
    const title = titles[index % titles.length];
    const name = `${title} ${String(index + 1).padStart(6, '0')}.wav`;
    // File 000010 is the first row in walk order (A Paper Kite...) and plays a long tone.
    const source = index === 9 ? baseLong : baseShorts[Math.floor(index / 10000) % baseShorts.length];
    linkSync(source, join(folder, name));
  }
  writeFileSync(marker, `made ${songs}\n`);
}

function browserEnv(extra: Record<string, string | undefined>): NodeJS.ProcessEnv {
  const env: NodeJS.ProcessEnv = {};
  for (const [key, value] of Object.entries(extra)) {
    if (value !== undefined) env[key] = value;
  }
  return env;
}

interface TurnResult {
  envLabel: string;
  window: WindowKind;
  songs: number;
  round: number;
  arm: number;
  counted: boolean;
  startMs: number;
  memoryAfterStart: { processes: ProcMemory[]; rssKb: number; pssKb: number };
  memoryAfterScroll: { processes: ProcMemory[]; rssKb: number; pssKb: number };
  playbackLinked: boolean;
  gestures: GestureResult[];
  dmabufBuffers: number;
  shmBuffers: number;
  engineAppearedMs?: number;
  error?: string;
}

interface GestureResult {
  position: string;
  gesture: 'wheel' | 'drag-to-end';
  startEpochMs: number;
  endEpochMs: number;
  frames: { epochMs: number; intervalMs?: number; callbackToCommitMs?: number }[];
  changedPixels: number;
}

interface Suite {
  options: Options;
  runtimeRoot: string;
  control: Control;
  nano: string;
  pwRuntime: string;
  coreName: string;
  pwEnv: NodeJS.ProcessEnv;
  compositor: ChildProcess;
  pipewire: ChildProcess;
  wireplumber: ChildProcess;
  sessionWayland: string;
  sessionBus: string;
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
  const runtimeRoot = join(runtimeBase, `fp-r-${process.pid}-${Date.now() % 100000}`);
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
  mkdirSync(join(runtimeRoot, 'config'), { recursive: true });
  mkdirSync(join(runtimeRoot, 'state'), { recursive: true });
  mkdirSync(join(runtimeRoot, 'cache'), { recursive: true });
  mkdirSync(join(runtimeRoot, 'shaders'), { recursive: true });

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
  const serverRoot = join(runtimeRoot, `pw-wp`);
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
  const sinkName = `measure_sink_${process.pid}`;
  const sinkReply = sh(
    'pw-cli',
    [
      'create-node',
      'adapter',
      `{ factory.name=support.null-audio-sink node.name=${sinkName} media.class=Audio/Sink object.linger=true audio.position=[FL FR] }`,
    ],
    pwEnv,
  );
  if (!sinkReply.includes('error')) {
    for (let i = 0; i < 200; i++) {
      const dump = sh('pw-dump', [], pwEnv);
      const meta = sh('pw-metadata', ['-n', 'default'], pwEnv);
      if (dump.includes(sinkName) && meta.includes(sinkName)) break;
      await wait(25);
    }
  }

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
  return {
    options,
    runtimeRoot,
    control,
    nano: sinkName,
    pwRuntime: pwRuntimeDir,
    coreName,
    pwEnv,
    compositor,
    pipewire,
    wireplumber,
    sessionWayland,
    sessionBus,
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
    try { process.kill(p, 'SIGTERM'); } catch {}
  }
}

async function runTurn(suite: Suite, window: WindowKind, songs: number, round: number, arm: number, counted: boolean): Promise<TurnResult> {
  const options = suite.options;
  const turn = suite.turnCounter++;
  const dateBase = new Date();
  const turnRoot = join(suite.runtimeRoot, `turn-${turn}`);
  const home = join(turnRoot, 'home');
  mkdirSync(join(home, '.config', 'musicplayer'), { recursive: true });
  mkdirSync(join(home, '.state'), { recursive: true });
  mkdirSync(join(home, '.local', 'share'), { recursive: true });
  writeFileSync(join(home, '.config', 'musicplayer', 'session.json'), '{"auto_play_on_select":true}');
  const logPath = join(options.scratch, 'logs', `${options.label}-${songs}-r${round}-a${arm}-${window}-${turn}.log`);
  mkdirSync(dirname(logPath), { recursive: true });
  const logFd = openSync(logPath, 'w');
  const envEntries: Record<string, string | undefined> = {
    PATH: '/usr/bin:/bin',
    HOME: home,
    XDG_CONFIG_HOME: join(home, '.config'),
    XDG_STATE_HOME: join(home, '.state'),
    XDG_DATA_HOME: join(home, '.local', 'share'),
    XDG_CACHE_HOME: join(suite.runtimeRoot, 'cache'),
    XDG_RUNTIME_DIR: suite.runtimeRoot,
    WAYLAND_DISPLAY: suite.sessionWayland,
    DBUS_SESSION_BUS_ADDRESS: suite.sessionBus,
    PIPEWIRE_RUNTIME_DIR: suite.pwRuntime,
    PIPEWIRE_REMOTE: suite.coreName,
    MUSIC_PLAYER_COLOR_SCHEME: 'light',
    NO_COLOR: '1',
    LANG: 'C.UTF-8',
    WAYLAND_DEBUG: 'client',
    MESA_SHADER_CACHE_DIR: join(suite.runtimeRoot, 'shaders'),
    DRI_PRIME: undefined,
    LIBGL_ALWAYS_SOFTWARE: options.gpu === 'software' ? '1' : undefined,
  };
  if (window === 'freya') envEntries.MUSIC_PLAYER_TRIAL_ENGINE = options.engine;
  const args = window === 'freya' ? ['--folder', options.library] : [options.library];
  const bin = window === 'freya' ? options.freyaBin : options.slintBin;
  const spawnEpoch = Date.now();
  const child = spawn(bin, args, {
    env: browserEnv(envEntries),
    stdio: ['ignore', 'ignore', logFd],
  });
  const childPid = child.pid!;
  const tail = logTail(logPath);
  let accumulated = '';
  let mainSurface: number | undefined;
  let pendingBuffer = false;
  let songsAtMs: number | undefined;
  let firstCommitMs: number | undefined;
  let lastCommitMs: number | undefined;
  const commits: { epochMs: number; callbackDoneMs?: number }[] = [];
  let lastCallbackDone: number | undefined;
  const mainCallbacks = new Set<string>();
  const clockOffset: { value?: number } = {};
  let sawWindow = false;
  const shotPath = join(suite.runtimeRoot, `shot-${turn}.png`);
  let engineAppearedMs: number | undefined;
  let songsFound = false;

  const processNewText = () => {
    accumulated += tail.read();
    const lines = accumulated.split('\n');
    accumulated = lines.pop() ?? '';
    for (const line of lines) {
      const epoch = lineEpochMs(line, dateBase, clockOffset);
      const xdg = /get_xdg_surface\(new id xdg_surface[#@]\d+, wl_surface[#@](\d+)\)/.exec(line);
      if (xdg) mainSurface = Number(xdg[1]);
      if (mainSurface !== undefined) {
        const request = /-> wl_surface[#@](\d+)\.frame\(new id wl_callback[#@](\d+)\)/.exec(line);
        if (request && Number(request[1]) === mainSurface) mainCallbacks.add(request[2]);
        const done = /wl_callback[#@](\d+)\.done\((\d+)\)/.exec(line);
        if (done && mainCallbacks.has(done[1]) && epoch !== undefined) lastCallbackDone = epoch;
        const surface = `wl_surface[#@]${mainSurface}`;
        if (new RegExp(`${surface}\\.attach\\(wl_buffer`).test(line)) pendingBuffer = true;
        else if (new RegExp(`${surface}\\.attach\\(nil`).test(line)) pendingBuffer = false;
        else if (new RegExp(`${surface}\\.commit\\(\\)`).test(line) && pendingBuffer && epoch !== undefined) {
          commits.push({ epochMs: epoch, callbackDoneMs: lastCallbackDone });
          pendingBuffer = false;
        }
      }
    }
  };

  const deadline = Date.now() + 120000;
  while (Date.now() < deadline && !songsFound) {
    processNewText();
    if (engineAppearedMs === undefined) {
      const pids = descendants(childPid);
      if (pids.length > 1) engineAppearedMs = Date.now() - spawnEpoch;
    }
    if (commits.length > 0) {
      const last = commits[commits.length - 1];
      if (firstCommitMs === undefined) firstCommitMs = last.epochMs - spawnEpoch;
      if (last.epochMs !== lastCommitMs) {
        lastCommitMs = last.epochMs;
        // Check what the last commit drew, once per commit.
        try {
          const reply = await suite.control.request(`screenshot ${shotPath}`);
          if (reply === 'ok' && existsSync(shotPath)) {
            const image = decodePng(shotPath);
            if (darkPixelsInList(image) > 5000) {
              songsAtMs = last.epochMs - spawnEpoch;
              songsFound = true;
              break;
            }
          }
        } catch {}
      }
    }
    if (child.exitCode !== null) break;
    await wait(2);
  }
  let error: string | undefined;
  if (!songsFound) {
    error = `no songs picture within deadline (exit=${child.exitCode})`;
  }
  // Wait for the window to settle, click the first row, and wait for the sound stream link.
  let playbackLinked = false;
  if (songsFound) {
    await wait(songs >= 100000 ? 4000 : 350);
    await suite.control.request('click 700 80');
    for (let i = 0; i < 100; i++) {
      const links = sh('pw-link', ['--links'], suite.pwEnv);
      if (links.includes('music-player') && links.includes(`${suite.nano}:playback_`)) {
        playbackLinked = true;
        break;
      }
      await wait(50);
    }
    await wait(250);
  }
  const memoryAfterStart = sampleMemory(childPid, 'engine');
  if (songsFound) {
    // Pause the playing row so playhead updates do not add frames during scrolling.
    await suite.control.request('click 700 80');
    await wait(350);
  }
  const gestures: GestureResult[] = [];
  const recordGesture = async (
    position: string,
    gesture: 'wheel' | 'drag-to-end',
    startEpoch: number,
    endEpoch: number,
    collectMs: number,
    settleMs: number,
    verifyShot: () => Promise<number>,
  ) => {
    processNewText();
    await wait(settleMs);
    processNewText();
    const frames: { epochMs: number; intervalMs?: number; callbackToCommitMs?: number }[] = [];
    const inside = commits.filter((c) => c.epochMs >= startEpoch - 15 && c.epochMs <= endEpoch + collectMs);
    let previous: number | undefined;
    for (const commit of inside) {
      const intervalMs = previous === undefined ? undefined : commit.epochMs - previous;
      const callbackToCommitMs =
        commit.callbackDoneMs !== undefined && commit.epochMs - commit.callbackDoneMs <= 100
          ? commit.epochMs - commit.callbackDoneMs
          : undefined;
      frames.push({ epochMs: commit.epochMs, intervalMs, callbackToCommitMs });
      previous = commit.epochMs;
    }
    const changedPixels = await verifyShot();
    gestures.push({ position, gesture, startEpochMs: startEpoch, endEpochMs: endEpoch, frames, changedPixels });
  };
  const screenshotData = async (path: string): Promise<Buffer | undefined> => {
    const reply = await suite.control.request(`screenshot ${path}`);
    if (reply !== 'ok') return undefined;
    const image = decodePng(path);
    const channels = image.data.length / (image.width * image.height);
    if (channels === 4) {
      const rgb = Buffer.alloc(image.width * image.height * 3);
      for (let i = 0, j = 0; i < image.data.length; i += 4, j += 3) {
        rgb[j] = image.data[i];
        rgb[j + 1] = image.data[i + 1];
        rgb[j + 2] = image.data[i + 2];
      }
      return rgb;
    }
    return image.data;
  };
  const diffPixels = (a: Buffer | undefined, b: Buffer | undefined): number => {
    if (!a || !b || a.length !== b.length) return -1;
    let changed = 0;
    for (let i = 0; i < a.length; i += 3) {
      if (a[i] !== b[i] || a[i + 1] !== b[i + 1] || a[i + 2] !== b[i + 2]) changed++;
    }
    return changed;
  };
  const geometry =
    window === 'slint'
      ? { x: 994, top: 80, middle: 388, bottom: 691, endY: 718 }
      : { x: 994, top: 84, middle: 332, bottom: 576, endY: 606 };
  const wheelStep = async (direction: number, position: string) => {
    const before = await screenshotData(join(suite.runtimeRoot, `before-${turn}-${position}-wheel.png`));
    const startEpoch = Date.now();
    for (let n = 0; n < 30; n++) {
      await suite.control.request(`wheel 700 300 0 ${direction}`);
      await wait(16);
    }
    const endEpoch = Date.now();
    await recordGesture(position, 'wheel', startEpoch, endEpoch, 250, 450, async () => {
      const after = await screenshotData(join(suite.runtimeRoot, `after-${turn}-${position}-wheel.png`));
      return diffPixels(before, after);
    });
  };
  const dragThumb = async (fromY: number, toY: number, recorded: string | undefined) => {
    const before = recorded ? await screenshotData(join(suite.runtimeRoot, `before-${turn}-${recorded}-drag.png`)) : undefined;
    // A tiny wheel event wakes Freya's auto-hidden scrollbar before the drag.
    await suite.control.request('wheel 700 300 0 0.01');
    await wait(20);
    const startEpoch = Date.now();
    const steps = recorded ? 30 : 12;
    await suite.control.request(`drag ${geometry.x} ${fromY} ${geometry.x} ${toY} left steps=${steps} step-ms=16`);
    const endEpoch = Date.now();
    if (recorded) {
      await recordGesture(recorded, 'drag-to-end', startEpoch, endEpoch, 150, 350, async () => {
        const after = await screenshotData(join(suite.runtimeRoot, `after-${turn}-${recorded}-drag.png`));
        return diffPixels(before, after);
      });
    } else {
      await wait(500);
    }
  };
  if (songsFound) {
    await wheelStep(1, 'start');
    await dragThumb(geometry.top, geometry.endY, 'start');
    // Move to the middle by dragging the thumb from the bottom to the middle.
    await dragThumb(geometry.bottom, geometry.middle, undefined);
    await wheelStep(1, 'middle');
    await dragThumb(geometry.middle, geometry.endY, 'middle');
    // The list is at the end now; wheel up, then drag to the end.
    await wheelStep(-1, 'end');
    await dragThumb(geometry.bottom, geometry.endY, 'end');
  }
  const memoryAfterScroll = sampleMemory(childPid, 'engine');
  processNewText();
  const logText = readFileSync(logPath, 'utf8');
  const analysis = analyzeLog(logText, dateBase);

  // Finish the turn: ask the compositor to close, then make sure our process tree is gone.
  try {
    await suite.control.request('close 0');
  } catch {}
  for (let i = 0; i < 200; i++) {
    if (child.exitCode !== null) break;
    await wait(20);
  }
  if (child.exitCode === null) killOwnedTree(childPid);
  for (let i = 0; i < 200; i++) {
    const pids = descendants(childPid);
    if (pids.length === 0 || pids.every((p) => p === childPid)) break;
    await wait(20);
  }
  await waitForCompositorEmpty(suite);
  closeSync(logFd);
  return {
    envLabel: options.label,
    window,
    songs,
    round,
    arm,
    counted,
    startMs: songsAtMs ?? -1,
    memoryAfterStart,
    memoryAfterScroll,
    playbackLinked,
    gestures,
    dmabufBuffers: analysis.dmabufBuffers,
    shmBuffers: analysis.shmBuffers,
    engineAppearedMs,
    error,
  };
}

async function main(): Promise<void> {
  const options = parseArgs(process.argv.slice(2));
  if (!options.library || !options.freyaBin || !options.slintBin || !options.nested || !options.scratch || !options.out) {
    console.error('usage: measure.ts --library DIR --songs N --freya-bin PATH --slint-bin PATH --engine PATH --nested PATH --gpu auto|software --scratch DIR --out FILE --label NAME --rounds N --warmup N');
    process.exit(2);
  }
  ensureLibrary(options.library, options.songs);
  const suite = await startSuite(options);
  console.log('GPU', await suite.control.request('gpu'));
  const outLines: string[] = [];
  const arms: WindowKind[] = options.single
    ? [options.window || 'slint']
    : options.window
      ? [options.window, options.window, options.window, options.window]
      : ['freya', 'slint', 'freya', 'slint'];
  const rounds = options.warmup + options.rounds;
  for (let round = 0; round < rounds; round++) {
    const order = arms.length === 4 ? (round % 2 === 0 ? [0, 1, 2, 3] : [3, 2, 1, 0]) : [0];
    for (const arm of order) {
      const window = arms[arm];
      const counted = round >= options.warmup;
      const result = await runTurn(suite, window, options.songs, round, arm, counted);
      const line = JSON.stringify(result);
      outLines.push(line);
      writeFileSync(options.out, outLines.join('\n') + '\n');
      console.log(
        `turn round=${round} arm=${arm} ${window} counted=${counted} start=${result.startMs.toFixed(1)} rss=${(result.memoryAfterStart.rssKb / 1024).toFixed(1)}MB pss=${(result.memoryAfterStart.pssKb / 1024).toFixed(1)}MB linked=${result.playbackLinked} gestures=${result.gestures.map((g) => `${g.position}-${g.gesture}:${g.frames.length}f/${g.changedPixels}px`).join(',')} ${result.error ?? ''}`,
      );
      if (result.error) {
        console.error(`turn ${round}/${arm}/${window} error: ${result.error}`);
      }
    }
  }
  try { await suite.control.request('quit'); } catch {}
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
