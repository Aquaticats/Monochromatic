//! Probe a Freya trial window's scrolling in a nested Wayland session.
//!
//! What:
//! starts a nested Wayland compositor,
//! launches the trial window (an invented library or a real folder),
//! repeats the harness's click and wheel/drag gestures,
//! and on a stall samples the window process's threads,
//! CPU time, stacks and profile.
//! Why:
//! with 100000 songs the audit record guesses at why the trial stopped answering the wheel and mouse;
//! this probe catches the window in that state and prints what the process is doing.

import { spawn, spawnSync, type ChildProcess } from 'node:child_process';
import {
  closeSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  openSync,
  readFileSync,
  readSync,
  readdirSync,
  writeFileSync,
  chmodSync,
} from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { createConnection, type Socket } from 'node:net';
import { inflateSync } from 'node:zlib';
import { setTimeout as wait } from 'node:timers/promises';

interface Options {
  bin: string;
  nested: string;
  library: string;
  folder: string;
  songs: number;
  gpu: 'auto' | 'software';
  runtime: string;
  stallSeconds: number;
}

function parseArgs(argv: string[]): Options {
  const map: Record<string, string> = {};
  for (let i = 0; i < argv.length; i += 2) {
    map[argv[i].replace(/^--/, '')] = argv[i + 1];
  }
  return {
    bin: map.bin ?? '',
    nested: map.nested ?? '',
    library: map.library ?? '',
    folder: map.folder ?? '',
    songs: Number(map.songs ?? '100000'),
    gpu: (map.gpu ?? 'software') as 'auto' | 'software',
    runtime: map.runtime ?? join(homedir(), 'agent-probe-runtime'),
    stallSeconds: Number(map.stallSeconds ?? '3'),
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
      const timer = setTimeout(() => {
        reject(new Error(`control request timed out: ${line}`));
      }, 5000);
      this.#waiter = (answer: string) => {
        clearTimeout(timer);
        resolve(answer);
      };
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
        const distances = [Math.abs(estimate - left), Math.abs(estimate - up), Math.abs(estimate - upLeft)];
        predicted = [left, up, upLeft][Math.min(...distances) === distances[0] ? 0 : Math.min(...distances) === distances[1] ? 1 : 2];
      }
      data[row * stride + index] = (value + predicted) & 255;
    }
  }
  return { width, height, data };
}

function darkPixelsInList(image: DecodedImage): number {
  const channels = image.data.length / (image.width * image.height);
  let count = 0;
  // The trial's folder pane is 200 px wide, so the list's titles start at about x 215.
  const x0 = 210;
  const x1 = Math.min(image.width, 980);
  const y0 = 70;
  const y1 = Math.min(image.height, 560);
  for (let y = y0; y < y1; y++) {
    for (let x = x0; x < x1; x++) {
      const at = (y * image.width + x) * channels;
      if (Math.max(image.data[at], image.data[at + 1], image.data[at + 2]) < 120) count++;
    }
  }
  return count;
}

function envOf(entries: Record<string, string | undefined>): NodeJS.ProcessEnv {
  const env: NodeJS.ProcessEnv = {};
  for (const [key, value] of Object.entries(entries)) {
    if (value !== undefined) env[key] = value;
  }
  return env;
}

function readText(path: string): string {
  try {
    return readFileSync(path, 'utf8');
  } catch {
    return '';
  }
}

function descendants(pid: number): number[] {
  const result: number[] = [];
  const stack = [pid];
  while (stack.length > 0) {
    const current = stack.pop()!;
    result.push(current);
    const children = readText(`/proc/${current}/task/${current}/children`).trim();
    if (children !== '') {
      for (const child of children.split(/\s+/).map(Number)) stack.push(child);
    }
  }
  return result;
}

interface ThreadState {
  tid: number;
  state: string;
  minflt: number;
  utime: number;
  stime: number;
  wchan: string;
}

function threadStates(pid: number): ThreadState[] {
  const states: ThreadState[] = [];
  let tids: string[] = [];
  try {
    tids = readdirSync(`/proc/${pid}/task`);
  } catch {
    return states;
  }
  for (const tid of tids.sort((a, b) => Number(a) - Number(b))) {
    const stat = readText(`/proc/${pid}/task/${tid}/stat`);
    const close = stat.lastIndexOf(')');
    if (close < 0) continue;
    const rest = stat.slice(close + 2).trim().split(/\s+/);
    const wchan = readText(`/proc/${pid}/task/${tid}/wchan`).trim();
    states.push({
      tid: Number(tid),
      state: rest[0],
      minflt: Number(rest[7]),
      utime: Number(rest[11]),
      stime: Number(rest[12]),
      wchan: wchan === '' && rest[0] === 'Z' ? 'zombie' : wchan,
    });
  }
  return states;
}

function totalCpu(states: ThreadState[]): number {
  return states.reduce((sum, thread) => sum + thread.utime + thread.stime, 0);
}

function summarizeThreads(states: ThreadState[]): string {
  return states
    .filter((s) => s.state === 'R' || s.utime + s.stime > 0)
    .map((s) => `tid=${s.tid}:${s.state}:cpu=${s.utime + s.stime}:minflt=${s.minflt}:wchan=${s.wchan || '-'}`)
    .join(' ');
}

async function sampleCpu(pid: number, ms: number, label: string): Promise<void> {
  const first = threadStates(pid);
  const firstTicks = totalCpu(first);
  const firstTime = Date.now();
  await wait(ms);
  const second = threadStates(pid);
  const secondTicks = totalCpu(second);
  const elapsed = (Date.now() - firstTime) / 1000;
  const cpuPercent = ((secondTicks - firstTicks) / 100 / elapsed) * 100;
  const status = readText(`/proc/${pid}/status`);
  const rss = /^VmRSS:\s+(.+)$/m.exec(status)?.[1] ?? '?';
  const threads = /^Threads:\s+(.+)$/m.exec(status)?.[1] ?? '?';
  console.log(
    `CPU ${label}: ticks=${secondTicks - firstTicks} in ${elapsed.toFixed(2)}s = ${cpuPercent.toFixed(1)}% Threads=${threads} VmRSS=${rss} threads=[${summarizeThreads(second)}]`,
  );
}

function runTool(program: string, args: string[], timeout = 30000): string {
  const result = spawnSync(program, args, { encoding: 'utf8', timeout, maxBuffer: 64 * 1024 * 1024 });
  const output = `${result.stdout ?? ''}${result.stderr ?? ''}`;
  return `$ ${program} ${args.join(' ')} status=${result.status} signal=${result.signal} error=${result.error?.message ?? ''}\n${output}`;
}

interface FrameLog {
  mainSurface: number | undefined;
  commits: number[]; // epoch milliseconds of each commit on the main surface
}

function lineEpochMs(line: string, dateBase: Date, clockOffset: { value?: number }): number | undefined {
  const iso = /^(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d+)Z/.exec(line);
  if (iso) return Date.parse(iso[1] + 'Z');
  const time = /^\[(\d{2}):(\d{2}):(\d{2})\.(\d+)\]/.exec(line);
  if (time) {
    const millis = Number(('0.' + time[4]) as string) * 1000;
    return (
      Date.UTC(
        dateBase.getUTCFullYear(),
        dateBase.getUTCMonth(),
        dateBase.getUTCDate(),
        Number(time[1]),
        Number(time[2]),
        Number(time[3]),
      ) + millis
    );
  }
  const old = /^\[\s*(\d+\.\d+)\]/.exec(line);
  if (old) {
    const numeric = Number(old[1]);
    if (clockOffset.value === undefined) clockOffset.value = Date.now() - numeric;
    return numeric + clockOffset.value;
  }
  return undefined;
}

// Incremental parser of the Wayland debug log.
class WaylandLog {
  #path: string;
  #offset = 0;
  #partial = '';
  #clock: { value?: number } = {};
  #dateBase = new Date();
  #mainSurface: number | undefined;
  #pendingBuffer = false;
  commits: { epochMs: number; callbackDoneMs?: number; callbackEpochMs?: number }[] = [];
  #mainCallbacks = new Set<string>();
  #callbackTimes = new Map<string, number>();
  #lastCallbackDone: number | undefined;

  constructor(path: string) {
    this.#path = path;
  }

  pump(): void {
    let size = 0;
    try {
      size = readFileSync(this.#path).length;
    } catch {
      return;
    }
    if (size <= this.#offset) return;
    const fd = openSync(this.#path, 'r');
    const buffer = Buffer.alloc(size - this.#offset);
    readSync(fd, buffer, 0, buffer.length, this.#offset);
    closeSync(fd);
    this.#offset = size;
    this.#partial += buffer.toString('utf8');
    const lines = this.#partial.split('\n');
    this.#partial = lines.pop() ?? '';
    for (const line of lines) this.#line(line);
  }

  #line(line: string): void {
    const epoch = lineEpochMs(line, this.#dateBase, this.#clock);
    const xdg = /get_xdg_surface\(new id xdg_surface[#@]\d+, wl_surface[#@](\d+)\)/.exec(line);
    if (xdg) this.#mainSurface = Number(xdg[1]);
    const main = this.#mainSurface;
    if (main === undefined) return;
    const request = /-> wl_surface[#@](\d+)\.frame\(new id wl_callback[#@](\d+)\)/.exec(line);
    if (request && Number(request[1]) === main) this.#mainCallbacks.add(request[2]);
    const done = /wl_callback[#@](\d+)\.done\((\d+)\)/.exec(line);
    if (done && this.#mainCallbacks.has(done[1]) && epoch !== undefined) {
      this.#lastCallbackDone = epoch;
      this.#callbackTimes.set(done[1], epoch);
    }
    const surface = `wl_surface[#@]${main}`;
    if (new RegExp(`${surface}\\.attach\\(wl_buffer`).test(line)) this.#pendingBuffer = true;
    else if (new RegExp(`${surface}\\.attach\\(nil`).test(line)) this.#pendingBuffer = false;
    else if (new RegExp(`${surface}\\.commit\\(\\)`).test(line) && this.#pendingBuffer && epoch !== undefined) {
      const recentDone = this.#lastCallbackDone !== undefined && epoch - this.#lastCallbackDone <= 100 ? this.#lastCallbackDone : undefined;
      this.commits.push({ epochMs: epoch, callbackDoneMs: recentDone });
      this.#pendingBuffer = false;
    }
  }

  commitCount(): number {
    this.pump();
    return this.commits.length;
  }
}

async function main(): Promise<void> {
  const options = parseArgs(process.argv.slice(2));
  if (!options.bin || !options.nested || (options.library === '' && options.folder === '')) {
    console.error('usage: probe-scroll-stall.ts --bin PATH --nested PATH (--library DIR | --folder DIR) [--songs N] [--gpu auto|software] [--runtime DIR]');
    process.exit(2);
  }
  // A fresh folder under the base keeps stale files of an earlier probe run on the same machine from being read.
  mkdirSync(options.runtime, { recursive: true, mode: 0o700 });
  const runtimeRoot = mkdtempSync(join(options.runtime, 'run-'));
  console.log(`RUNTIME ${runtimeRoot}`);
  mkdirSync(join(runtimeRoot, 'home', '.config', 'musicplayer'), { recursive: true });
  writeFileSync(join(runtimeRoot, 'home', '.config', 'musicplayer', 'session.json'), '{"auto_play_on_select":true}');

  const baseEnv = envOf({
    PATH: '/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin',
    HOME: runtimeRoot,
    XDG_RUNTIME_DIR: runtimeRoot,
    XDG_CONFIG_HOME: join(runtimeRoot, 'home', '.config'),
    XDG_STATE_HOME: join(runtimeRoot, 'home', '.state'),
    LANG: 'C.UTF-8',
    NO_COLOR: '1',
    DBUS_SESSION_BUS_ADDRESS: 'unix:path=/nonexistent',
    DBUS_SYSTEM_BUS_ADDRESS: 'unix:path=/nonexistent',
  });

  const scriptPath = join(runtimeRoot, 'session.sh');
  writeFileSync(
    scriptPath,
    '#!/bin/sh\nprintf "%s\\n%s\\n" "$WAYLAND_DISPLAY" "$DBUS_SESSION_BUS_ADDRESS" > "$SESSION_FILE"\nexec sleep 100000\n',
  );
  chmodSync(scriptPath, 0o755);
  const sessionFile = join(runtimeRoot, 'session.txt');
  const controlPath = join(runtimeRoot, 'control');
  const compositorLogPath = join(runtimeRoot, 'compositor.log');
  const compositorLog = openSync(compositorLogPath, 'w');
  const compositor: ChildProcess = spawn(
    options.nested,
    ['--headless', '--gpu', options.gpu, '--color-scheme', 'light', '--socket', controlPath, '--size', '1000x720', '--', scriptPath],
    { env: envOf({ ...baseEnv, SESSION_FILE: sessionFile }), stdio: ['ignore', 'ignore', compositorLog] },
  );
  // Software EGL initialization on a rented machine took 19 s, so the compositor gets two minutes.
  const deadline = Date.now() + 120000;
  while (Date.now() < deadline && !existsSync(sessionFile)) {
    if (compositor.exitCode !== null) break;
    await wait(10);
  }
  if (!existsSync(sessionFile)) {
    console.error(`compositor did not start: ${readText(compositorLogPath).slice(-2000)}`);
    compositor.kill('SIGTERM');
    process.exit(1);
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
  console.log(`GPU ${await control.request('gpu')}`);

  const windowLogPath = join(runtimeRoot, 'window.log');
  const windowLog = openSync(windowLogPath, 'w');
  const args = options.folder !== '' ? ['--folder', options.folder] : ['--library', options.library];
  const windowEnv = envOf({
    PATH: baseEnv.PATH,
    HOME: join(runtimeRoot, 'home'),
    XDG_CONFIG_HOME: join(runtimeRoot, 'home', '.config'),
    XDG_STATE_HOME: join(runtimeRoot, 'home', '.state'),
    XDG_DATA_HOME: join(runtimeRoot, 'home', '.local', 'share'),
    XDG_CACHE_HOME: join(runtimeRoot, 'cache'),
    XDG_RUNTIME_DIR: runtimeRoot,
    WAYLAND_DISPLAY: sessionWayland,
    DBUS_SESSION_BUS_ADDRESS: sessionBus,
    MUSIC_PLAYER_COLOR_SCHEME: 'light',
    NO_COLOR: '1',
    LANG: 'C.UTF-8',
    WAYLAND_DEBUG: 'client',
    MESA_SHADER_CACHE_DIR: join(runtimeRoot, 'shaders'),
    LIBGL_ALWAYS_SOFTWARE: options.gpu === 'software' ? '1' : undefined,
  });
  mkdirSync(join(runtimeRoot, 'cache'), { recursive: true });
  mkdirSync(join(runtimeRoot, 'shaders'), { recursive: true });
  const spawnEpoch = Date.now();
  const child: ChildProcess = spawn(options.bin, args, { env: windowEnv, stdio: ['ignore', 'ignore', windowLog] });
  const pid = child.pid!;
  console.log(`START pid=${pid} args=${args.join(' ')} time=${new Date(spawnEpoch).toISOString()}`);

  const wayland = new WaylandLog(windowLogPath);
  let songsAtMs: number | undefined;
  let shotIndex = 0;
  let lastSeenCommits = 0;
  const readyDeadline = Date.now() + 90000;
  while (Date.now() < readyDeadline) {
    wayland.pump();
    if (wayland.commits.length > lastSeenCommits) {
      lastSeenCommits = wayland.commits.length;
      const shotPath = join(runtimeRoot, `shot-${shotIndex++}.png`);
      try {
        const reply = await control.request(`screenshot ${shotPath}`);
        if (reply === 'ok' && existsSync(shotPath)) {
          const image = decodePng(shotPath);
          if (darkPixelsInList(image) > 2000) {
            songsAtMs = wayland.commits[wayland.commits.length - 1].epochMs - spawnEpoch;
            console.log(`READY songs=${songsAtMs.toFixed(1)}ms commits=${wayland.commits.length}`);
            break;
          }
        }
      } catch {}
    }
    if (child.exitCode !== null) break;
    await wait(5);
  }
  if (songsAtMs === undefined) {
    console.log(`NOT-READY exit=${child.exitCode} commits=${wayland.commits.length}`);
    console.log(runTool('tail', ['-n', '60', windowLogPath]));
  } else {
    const settleMs = options.songs >= 100000 || options.folder !== '' ? 4000 : 350;
    await wait(settleMs);
    wayland.pump();
    console.log(`SETTLE ${settleMs}ms commitsSoFar=${wayland.commits.length}`);
    await sampleCpu(pid, 500, 'after-settle');

    const click = async (label: string) => {
      const before = wayland.commitCount();
      const cpuBefore = totalCpu(threadStates(pid));
      await control.request('click 700 80');
      await wait(500);
      const after = wayland.commitCount();
      const cpuAfter = totalCpu(threadStates(pid));
      console.log(`CLICK ${label} commits=${after - before} cpuTicks=${cpuAfter - cpuBefore} exit=${child.exitCode}`);
    };
    await click('play');
    await wait(250);
    await click('pause');

    const geometry = { x: 994, top: 84, middle: 332, bottom: 576, endY: 606 };
    const wheel = async (direction: number, label: string) => {
      const beforeCount = wayland.commitCount();
      const cpuBefore = totalCpu(threadStates(pid));
      const started = Date.now();
      for (let n = 0; n < 30; n++) {
        await control.request(`wheel 700 300 0 ${direction}`);
        await wait(16);
      }
      const endEpoch = Date.now();
      await wait(450);
      const afterCount = wayland.commitCount();
      const cpuAfter = totalCpu(threadStates(pid));
      const inside = wayland.commits.slice(beforeCount).filter((c) => c.epochMs >= started - 15 && c.epochMs <= endEpoch + 250);
      const intervals: number[] = [];
      for (let i = 1; i < inside.length; i++) intervals.push(inside[i].epochMs - inside[i - 1].epochMs);
      const cb: number[] = [];
      for (const c of inside) {
        if (c.callbackDoneMs !== undefined && c.epochMs - c.callbackDoneMs <= 100) cb.push(c.epochMs - c.callbackDoneMs);
      }
      const median = (values: number[]): string => {
        if (values.length === 0) return '-';
        const sorted = [...values].sort((a, b) => a - b);
        return sorted[Math.floor(sorted.length / 2)].toFixed(2);
      };
      const p95 = (values: number[]): string => {
        if (values.length === 0) return '-';
        const sorted = [...values].sort((a, b) => a - b);
        return sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * 0.95))].toFixed(2);
      };
      console.log(
        `GESTURE wheel-${label} dir=${direction} commits=${inside.length} intervalMedian=${median(intervals)}ms intervalP95=${p95(intervals)}ms callbackMedian=${median(cb)}ms callbackP95=${p95(cb)}ms elapsed=${endEpoch - started}ms cpuTicks=${cpuAfter - cpuBefore}`,
      );
    };
    const drag = async (fromY: number, toY: number, label: string, steps = 20) => {
      const beforeCount = wayland.commitCount();
      const cpuBefore = totalCpu(threadStates(pid));
      await control.request('wheel 700 300 0 0.01');
      await wait(20);
      const started = Date.now();
      await control.request(`drag ${geometry.x} ${fromY} ${geometry.x} ${toY} left steps=${steps} step-ms=16`);
      const endEpoch = Date.now();
      await wait(450);
      const afterCount = wayland.commitCount();
      const cpuAfter = totalCpu(threadStates(pid));
      const inside = wayland.commits.slice(beforeCount).filter((c) => c.epochMs >= started - 15 && c.epochMs <= endEpoch + 250);
      console.log(
        `GESTURE drag-${label} ${fromY}->${toY} commits=${inside.length} elapsed=${endEpoch - started}ms cpuTicks=${cpuAfter - cpuBefore} exit=${child.exitCode}`,
      );
    };

    await wheel(1, 'start');
    await drag(geometry.top, geometry.endY, 'end');
    await wheel(-1, 'end');
    await wheel(1, 'end-again');
    // Loop through middle steps a few times when the window still answers.
    await drag(geometry.bottom, geometry.middle, 'middle');
    await wheel(1, 'middle');
    await drag(geometry.middle, geometry.endY, 'end-from-middle');
    await wheel(-1, 'end-up');

    // Check whether the process still answers wheel at the current position.
    const beforeFinal = wayland.commitCount();
    const cpuBeforeFinal = totalCpu(threadStates(pid));
    for (let n = 0; n < 30; n++) {
      await control.request(`wheel 700 300 0 -1`);
      await wait(16);
    }
    await wait(800);
    const afterFinal = wayland.commitCount();
    const cpuAfterFinal = totalCpu(threadStates(pid));
    console.log(`STALL-CHECK commits=${afterFinal - beforeFinal} cpuTicks=${cpuAfterFinal - cpuBeforeFinal} exit=${child.exitCode} totalCommits=${afterFinal}`);
    if (afterFinal === beforeFinal && child.exitCode === null) {
      console.log('UNRESPONSIVE: sampling threads, stacks and profile');
      await sampleCpu(pid, options.stallSeconds * 1000, 'stalled');
      const states = threadStates(pid);
      console.log(`THREADS ${summarizeThreads(states)}`);
      console.log(runTool('gdb', ['--batch', '-p', String(pid), '-ex', 'set pagination off', '-ex', 'info threads', '-ex', 'thread apply all bt'], 60000));
      const perfFile = join(runtimeRoot, 'perf.data');
      console.log(runTool('perf', ['record', '-F', '99', '-g', '-p', String(pid), '-o', perfFile, '--', 'sleep', String(options.stallSeconds)], 20000));
      if (existsSync(perfFile)) {
        console.log(runTool('perf', ['report', '--stdio', '--no-children', '--percent-limit', '0.2', '-i', perfFile], 30000));
      }
      console.log(runTool('gdb', ['--batch', '-p', String(pid), '-ex', 'set pagination off', '-ex', 'thread apply all bt 30'], 60000));
      // Check whether it ever comes back.
      await sampleCpu(pid, options.stallSeconds * 1000, 'stalled-later');
      console.log(`AFTER-WAIT commits=${wayland.commitCount() - afterFinal} exit=${child.exitCode}`);
      const beforeWake = wayland.commitCount();
      await control.request('click 700 80');
      await wait(600);
      console.log(`CLICK-WHILE-STALLED commits=${wayland.commitCount() - beforeWake}`);
    }
  }

  // Cleanup.
  try {
    await control.request('close 0');
  } catch {}
  await wait(300);
  for (const p of descendants(pid).reverse()) {
    try {
      process.kill(p, 'SIGTERM');
    } catch {}
  }
  try {
    await control.request('quit');
  } catch {}
  await wait(200);
  control.close();
  compositor.kill('SIGTERM');
  closeSync(windowLog);
  closeSync(compositorLog);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
