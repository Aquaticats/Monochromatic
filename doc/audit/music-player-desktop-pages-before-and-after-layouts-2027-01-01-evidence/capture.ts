/**
 Photographs every page, pane, menu and message of the desktop music player
 in the headless nested compositor, with a private session bus, a stand-in
 settings portal that serves the system text scale and color scheme, and a
 private PipeWire null sink.
 */
import { spawn, spawnSync, type ChildProcess } from 'node:child_process';
import {
  chmodSync,
  closeSync,
  existsSync,
  fstatSync,
  mkdirSync,
  openSync,
  readdirSync,
  readFileSync,
  readSync,
  rmSync,
  statSync,
  symlinkSync,
  writeFileSync,
} from 'node:fs';
import { connect } from 'node:net';
import { basename, dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

function parseArgs(argv: string[]): Record<string, string> {
  const out: Record<string, string> = {};
  for (let i = 0; i < argv.length; i += 2) {
    const key = argv[i];
    if (key === undefined || !key.startsWith('--')) throw new Error(`bad argument ${key}`);
    const value = argv[i + 1];
    if (value === undefined) throw new Error(`missing value for ${key}`);
    out[key.slice(2)] = value;
  }
  return out;
}

const args = parseArgs(process.argv.slice(2));
const program = args.program;
const label = args.label ?? 'program';
const compositor = args.compositor;
const outRoot = args.out;
const workRoot = args.work;
const fixtures = args.fixtures;
if (!program || !compositor || !outRoot || !workRoot || !fixtures) {
  throw new Error('usage: capture.ts --program <binary> --label <main|feat> --compositor <nws> --out <dir> --work <dir> --fixtures <dir> [--widths 443,850,1100] [--scales 1,2] [--schemes light,dark] [--kinds normal,empty,archive,first]');
}
const widths = (args.widths ?? '443,850,1100').split(',').map(Number);
const scales = (args.scales ?? '1,2').split(',').map(Number);
const schemes = (args.schemes ?? 'light,dark').split(',');
const kinds = new Set((args.kinds ?? 'normal,empty,archive,first').split(','));
const onlyStates = args.states ? new Set(args.states.split(',')) : undefined;

const portaldir = join(workRoot, 'portal');
// The compositor, D-Bus and Wayland sockets must fit the platform's socket path limit, so the
// runtime folder sits under TMPDIR instead of the long work folder; its paths stay short.
const runtimeBase = process.env.TMPDIR ?? '/tmp';
const runtime = join(runtimeBase, `mp-pages-${label}-${process.pid}`);
const scriptDir = dirname(fileURLToPath(import.meta.url));
// Make the invented libraries when the fixtures folder has none, so one command starts a comparison.
if (!existsSync(join(fixtures, 'normal'))) {
  const made = spawnSync('node', [join(scriptDir, 'make-invented-libraries.ts'), fixtures], { stdio: 'inherit' });
  if (made.status !== 0) throw new Error(`could not make the invented libraries in ${fixtures}`);
}
mkdirSync(outRoot, { recursive: true });
mkdirSync(portaldir, { recursive: true });
for (const name of ['portal.py', 'dbus.conf']) {
  const copied = spawnSync('cp', [join(scriptDir, name), join(portaldir, name)], { encoding: 'utf8' });
  if (copied.status !== 0) throw new Error(`could not copy ${name}: ${copied.stderr}`);
}
rmSync(runtime, { recursive: true, force: true });
mkdirSync(join(runtime, 'pulse'), { recursive: true });
// The host PipeWire default sink is auto_null, silent, and the profile allows the
// hosted client's runtime folder to reach it through these two links.
const userRuntime = `/run/user/${process.getuid?.() ?? 1000}`;
for (const [link, target] of [
  ['pipewire-0', `${userRuntime}/pipewire-0`],
  ['pulse/native', `${userRuntime}/pulse/native`],
] as const) {
  if (existsSync(target)) {
    try { symlinkSync(target, join(runtime, link)); } catch { /* already linked */ }
  }
}

const normalLibrary = join(fixtures, 'normal');
const emptyLibrary = join(fixtures, 'Empty Shelves');
const archiveLibrary = join(fixtures, 'archive', 'A Quiet Archive');

const sleep = (ms: number): Promise<void> => new Promise((resolve) => { setTimeout(resolve, ms); });

function makeWritable(path: string): void {
  if (!existsSync(path)) return;
  const info = statSync(path);
  if (!info.isDirectory()) {
    chmodSync(path, 0o644);
    return;
  }
  chmodSync(path, 0o755);
  for (const name of readdirSync(path)) makeWritable(join(path, name));
}

function waitForFile(path: string, timeoutMs = 15000, what = path): Promise<void> {
  return new Promise((resolve, reject) => {
    const start = Date.now();
    const timer = setInterval(() => {
      if (existsSync(path)) {
        clearInterval(timer);
        resolve();
      } else if (Date.now() - start > timeoutMs) {
        clearInterval(timer);
        reject(new Error(`waited for ${what} at ${path}`));
      }
    }, 25);
  });
}

function waitFor(predicate: () => boolean, timeoutMs: number, what: string): Promise<void> {
  return new Promise((resolve, reject) => {
    const start = Date.now();
    const timer = setInterval(() => {
      if (predicate()) {
        clearInterval(timer);
        resolve();
      } else if (Date.now() - start > timeoutMs) {
        clearInterval(timer);
        reject(new Error(`waited for ${what}`));
      }
    }, 25);
  });
}


const children: ChildProcess[] = [];
let soundProcesses: ChildProcess[] = [];
let dbusProcess: ChildProcess | undefined;
let portalProcess: ChildProcess | undefined;

function spawnLogged(
  command: string,
  commandArgs: string[],
  env: Record<string, string>,
  logPath: string,
): ChildProcess {
  const logFd = openSync(logPath, 'a');
  const child = spawn(command, commandArgs, {
    env,
    stdio: ['ignore', logFd, logFd],
  });
  closeSync(logFd);
  child.on('error', () => {});
  children.push(child);
  return child;
}


async function startBusAndPortal(scale: number, scheme: string): Promise<void> {
  const busPath = join(runtime, 'bus');
  try { rmSync(busPath, { force: true }); } catch { /* none */ }
  const busAddress = `unix:path=${busPath}`;
  const busEnv = { ...process.env as Record<string, string>, XDG_RUNTIME_DIR: runtime, DBUS_SESSION_BUS_ADDRESS: busAddress };
  const busLog = openSync(join(workRoot, 'dbus.log'), 'a');
  dbusProcess = spawn('dbus-daemon', [
    `--config-file=${join(portaldir, 'dbus.conf')}`,
    `--address=${busAddress}`,
    '--nofork',
    '--print-address=1',
  ], { env: busEnv, stdio: ['ignore', busLog, busLog] });
  closeSync(busLog);
  dbusProcess.on('error', () => {});
  children.push(dbusProcess);
  await waitForFile(busPath, 10000, 'private session bus socket');

  const portalEnv = { ...busEnv };
  const portalLogPath = join(workRoot, `portal-${scale}-${scheme}.log`);
  const portalLog = openSync(portalLogPath, 'w');
  portalProcess = spawn('python3', [join(portaldir, 'portal.py'), String(scale), scheme], {
    env: portalEnv,
    stdio: ['ignore', portalLog, portalLog],
  });
  closeSync(portalLog);
  portalProcess.on('error', () => {});
  children.push(portalProcess);
  let portalReady = false;
  const portalStart = Date.now();
  while (Date.now() - portalStart < 10000) {
    if (existsSync(portalLogPath) && readFileSync(portalLogPath, 'utf8').includes('ready')) {
      portalReady = true;
      break;
    }
    if (portalProcess.exitCode !== null) break;
    await sleep(40);
  }
  if (!portalReady) {
    const text = existsSync(portalLogPath) ? readFileSync(portalLogPath, 'utf8') : '';
    throw new Error(`stand-in portal did not become ready (log: ${text})`);
  }
  const probe = spawnSync('gdbus', [
    'call', '--session',
    '--dest', 'org.freedesktop.portal.Desktop',
    '--object-path', '/org/freedesktop/portal/desktop',
    '--method', 'org.freedesktop.portal.Settings.ReadOne',
    'org.freedesktop.appearance', 'color-scheme',
  ], { encoding: 'utf8', env: portalEnv });
  if (probe.status !== 0) throw new Error(`stand-in portal did not answer: ${probe.stderr}`);
}

async function stopBusAndPortal(): Promise<void> {
  for (const child of [portalProcess, dbusProcess]) {
    if (child?.pid !== undefined) {
      try { process.kill(child.pid, 'SIGTERM'); } catch { /* gone */ }
    }
  }
  await sleep(150);
  for (const child of [portalProcess, dbusProcess]) {
    if (child?.pid !== undefined) {
      try { process.kill(child.pid, 'SIGKILL'); } catch { /* gone */ }
    }
  }
  portalProcess = undefined;
  dbusProcess = undefined;
}

function sendCommand(socket: string, line: string, timeoutMs = 8000): Promise<string> {
  return new Promise((resolve, reject) => {
    const client = connect(socket);
    client.setEncoding('utf8');
    let reply = '';
    const timer = setTimeout(() => {
      client.destroy();
      reject(new Error(`control request timed out: ${line}`));
    }, timeoutMs);
    client.on('connect', () => { client.write(`${line}\n`); });
    client.on('data', (chunk) => {
      reply += String(chunk);
      if (reply.includes('\n')) {
        clearTimeout(timer);
        client.end();
        resolve(reply.trim());
      }
    });
    client.on('error', (error) => {
      clearTimeout(timer);
      reject(error);
    });
  });
}

class Session {
  label: string;
  logPath: string;
  socket: string;
  shotsDir: string;
  logOffset = 0;
  logText = '';
  nws: ChildProcess;
  home: string;
  xdg: string;
  width: number;
  height: number;

  constructor(label: string, width: number, height: number, nws: ChildProcess, socket: string, logPath: string) {
    this.label = label;
    this.width = width;
    this.height = height;
    this.nws = nws;
    this.socket = socket;
    this.logPath = logPath;
    this.shotsDir = join(workRoot, 'shots', label);
    this.home = join(workRoot, 'sessions', label, 'home');
    this.xdg = join(workRoot, 'sessions', label, 'xdg');
    mkdirSync(this.shotsDir, { recursive: true });
  }

  pollLog(): void {
    if (!existsSync(this.logPath)) return;
    const fd = openSync(this.logPath, 'r');
    try {
      const size = fstatSync(fd).size;
      if (size > this.logOffset) {
        const buffer = Buffer.alloc(size - this.logOffset);
        readSync(fd, buffer, 0, buffer.length, this.logOffset);
        this.logText += buffer.toString('utf8');
        this.logOffset = size;
      }
    } finally {
      closeSync(fd);
    }
  }

  lastState(): Record<string, unknown> | undefined {
    this.pollLog();
    const marker = this.logText.lastIndexOf('ui_state {');
    if (marker < 0) return undefined;
    const start = marker + 'ui_state '.length;
    const endOfLine = this.logText.indexOf('\n', start);
    const line = endOfLine < 0 ? this.logText.slice(start) : this.logText.slice(start, endOfLine);
    const lastBrace = line.lastIndexOf('}');
    if (lastBrace < 0) return undefined;
    try {
      return JSON.parse(line.slice(0, lastBrace + 1)) as Record<string, unknown>;
    } catch {
      return undefined;
    }
  }

  waitState(predicate: (state: Record<string, unknown>) => boolean, what: string, timeoutMs = 30000): Promise<Record<string, unknown>> {
    return new Promise((resolve, reject) => {
      const start = Date.now();
      const timer = setInterval(() => {
        const state = this.lastState();
        if (state !== undefined && predicate(state)) {
          clearInterval(timer);
          resolve(state);
        } else if (Date.now() - start > timeoutMs) {
          clearInterval(timer);
          reject(new Error(`[${this.label}] waited for ${what}; last state ${JSON.stringify(state)}; log tail ${this.logText.slice(-1200)}`));
        }
      }, 30);
    });
  }

  waitLogCount(text: string, atLeast: number, what: string, timeoutMs = 20000): Promise<void> {
    return new Promise((resolve, reject) => {
      const start = Date.now();
      const timer = setInterval(() => {
        this.pollLog();
        const count = this.logText.split(text).length - 1;
        if (count >= atLeast) {
          clearInterval(timer);
          resolve();
        } else if (Date.now() - start > timeoutMs) {
          clearInterval(timer);
          reject(new Error(`[${this.label}] waited for ${what} (${text} x${atLeast}); log tail ${this.logText.slice(-1200)}`));
        }
      }, 40);
    });
  }

  countLog(text: string): number {
    this.pollLog();
    return this.logText.split(text).length - 1;
  }

  async ok(line: string, timeoutMs = 8000): Promise<void> {
    const answer = await sendCommand(this.socket, line, timeoutMs);
    if (!answer.startsWith('ok')) throw new Error(`[${this.label}] compositor answered "${answer}" to "${line}"`);
  }

  async tap(key: string): Promise<void> { await this.ok(`key ${key} tap`); await sleep(70); }
  async chord(mods: string[], key: string): Promise<void> {
    for (const mod of mods) await this.ok(`key ${mod} press`);
    await this.tap(key);
    for (const mod of mods.toReversed()) await this.ok(`key ${mod} release`);
    // The compositor answers a key command before the app handles the event.
    await sleep(220);
  }
  async type(text: string): Promise<void> { await this.ok(`type ${text}`); await sleep(90); }
  async click(x: number, y: number): Promise<void> { await this.ok(`click ${Math.round(x)} ${Math.round(y)} left`); }
  async resize(width: number, height: number): Promise<void> {
    await this.ok(`resize ${width} ${height}`);
    this.width = width;
    this.height = height;
    await sleep(450);
  }

  async waitWindow(): Promise<void> {
    const start = Date.now();
    while (Date.now() - start < 15000) {
      const answer = await sendCommand(this.socket, 'windows');
      if (answer !== 'ok 0') return;
      await sleep(50);
    }
    throw new Error(`[${this.label}] compositor listed no window`);
  }

  async shot(name: string): Promise<string> {
    await this.waitWindow();
    // Key hint badges show while a modifier is held; wait until none shows before a picture.
    const quietStart = Date.now();
    while (Date.now() - quietStart < 3000) {
      const state = this.lastState();
      const badges = Array.isArray(state?.badges) ? state.badges : [];
      if (badges.length === 0) break;
      await sleep(50);
    }
    await this.ok('move 2 2');
    await sleep(350);
    const file = join(outRoot, `${name}-${this.width}-${currentScale}-${currentScheme}.png`);
    await this.ok(`screenshot ${file}`, 15000);
    return file;
  }

  async quickShot(name: string, settleMs = 120): Promise<string> {
    await this.waitWindow();
    await sleep(settleMs);
    const file = join(outRoot, `${name}-${this.width}-${currentScale}-${currentScheme}.png`);
    await this.ok(`screenshot ${file}`, 15000);
    return file;
  }

  async quit(): Promise<void> {
    try { await sendCommand(this.socket, 'quit', 2000); } catch { /* gone */ }
    await new Promise<void>((resolve) => {
      const start = Date.now();
      const timer = setInterval(() => {
        if (this.nws.exitCode !== null || Date.now() - start > 4000) {
          clearInterval(timer);
          resolve();
        }
      }, 50);
    });
    if (this.nws.exitCode === null && this.nws.pid !== undefined) {
      try { process.kill(this.nws.pid, 'SIGTERM'); } catch { /* gone */ }
      await sleep(400);
      try { process.kill(this.nws.pid, 'SIGKILL'); } catch { /* gone */ }
    }
  }
}

let currentScale = 1;
let currentScheme = 'light';

async function startSession(
  name: string,
  width: number,
  height: number,
  librarySource: string | undefined,
  freshConfig: boolean,
  extraArgs: string[] = [],
): Promise<Session> {
  const sessionDir = join(workRoot, 'sessions', name);
  if (existsSync(sessionDir)) makeWritable(sessionDir);
  rmSync(sessionDir, { recursive: true, force: true });
  const home = join(sessionDir, 'home');
  const xdg = join(sessionDir, 'xdg');
  mkdirSync(home, { recursive: true });
  for (const sub of ['config', 'data', 'cache', 'state']) mkdirSync(join(xdg, sub), { recursive: true });
  let library = librarySource;
  if (librarySource !== undefined) {
    // Every session gets its own copy of the invented library, so a Delete never touches another picture.
    const copy = join(sessionDir, 'library', basename(librarySource));
    mkdirSync(join(sessionDir, 'library'), { recursive: true });
    // Hard links keep every song's inode, so its size, modified and created times match in every picture.
    const copied = spawnSync('cp', ['-al', librarySource, copy], { encoding: 'utf8' });
    if (copied.status !== 0) throw new Error(`could not copy the invented library: ${copied.stderr}`);
    if (librarySource.includes('archive')) {
      const readOnly = spawnSync('chmod', ['-R', 'a-w', copy], { encoding: 'utf8' });
      if (readOnly.status !== 0) throw new Error(`could not make the archive copy read-only: ${readOnly.stderr}`);
    }
    if (args['mount-mnt'] === 'yes') {
      // Inside a private mount namespace this gives the app a short library path without the run's home folder.
      const mounted = spawnSync('mount', ['--bind', copy, '/mnt'], { encoding: 'utf8' });
      if (mounted.status !== 0) throw new Error(`could not bind the library at /mnt: ${mounted.stderr}`);
      library = '/mnt';
    } else {
      library = copy;
    }
  }
  if (!freshConfig) {
    const configDir = join(xdg, 'config', 'musicplayer');
    mkdirSync(configDir, { recursive: true });
    // The app volume is 0 so a playing song sends only zeros to the sound output (D194); the position still goes on.
    writeFileSync(join(configDir, 'session.json'), '{"auto_play_on_select":false,"app_volume_percent":0}');
  }
  const socket = join(runtime, 'ctl.sock');
  try { rmSync(socket, { force: true }); } catch { /* none */ }
  const logPath = join(workRoot, 'logs', `${name}.log`);
  mkdirSync(join(workRoot, 'logs'), { recursive: true });
  writeFileSync(logPath, '');
  const busAddress = `unix:path=${join(runtime, 'bus')}`;
  const env: Record<string, string> = {
    ...process.env as Record<string, string>,
    XDG_RUNTIME_DIR: runtime,
    HOME: home,
    XDG_CONFIG_HOME: join(xdg, 'config'),
    XDG_DATA_HOME: join(xdg, 'data'),
    XDG_CACHE_HOME: join(xdg, 'cache'),
    XDG_STATE_HOME: join(xdg, 'state'),
    DBUS_SESSION_BUS_ADDRESS: busAddress,
    RUST_LOG: 'info',
  };
  delete env.WAYLAND_DISPLAY;
  delete env.WAYLAND_SOCKET;
  delete env.DISPLAY;
  delete env.XAUTHORITY;
  delete env.MUSIC_PLAYER_ACCENT;
  delete env.MUSIC_PLAYER_COLOR_SCHEME;
  delete env.PIPEWIRE_REMOTE;
  delete env.PIPEWIRE_RUNTIME_DIR;
  delete env.PIPEWIRE_NODE;
  delete env.PULSE_SERVER;
  delete env.DBUS_STARTER_ADDRESS;
  delete env.DBUS_STARTER_BUS_TYPE;
  const command = [
    `--headless`, `--gpu`, `software`,
    `--socket`, socket,
    `--size`, `${width}x${height}`,
    '--',
    program,
    ...(library === undefined ? [] : [library]),
    ...extraArgs,
  ];
  const logFd = openSync(logPath, 'w');
  const nws = spawn(compositor, command, {
    env,
    stdio: ['ignore', logFd, logFd],
  });
  closeSync(logFd);
  nws.on('error', () => {});
  children.push(nws);
  const session = new Session(name, width, height, nws, socket, logPath);
  await waitForFile(socket, 20000, `control socket of ${name}`);
  await session.waitWindow();
  await session.waitState(() => true, 'first ui_state line', 20000);
  return session;
}

async function closeSession(session: Session): Promise<void> {
  await session.quit();
}

async function focusFolderList(session: Session): Promise<void> {
  const state = session.lastState();
  if (state?.focus !== 'folder-list') {
    await session.chord(['alt'], '1');
  }
  await session.waitState((s) => s.focus === 'folder-list', 'folder list focus', 5000);
}

async function selectFolder(session: Session, name: string, letter: string): Promise<void> {
  await focusFolderList(session);
  await session.tap(letter);
  await session.waitState((s) => s.ring_folder === name, `folder ring on ${name}`, 5000);
  await session.tap('enter');
  await session.waitState((s) => s.folder === name, `folder ${name} shown`, 8000);
  await sleep(150);
}

async function focusTrackList(session: Session): Promise<void> {
  const state = session.lastState();
  if (!(state?.zone === 'track-list')) {
    await session.chord(['alt'], '2');
  }
  await session.waitState((s) => s.zone === 'track-list', 'track list focus', 5000);
}

async function openSettingsList(session: Session): Promise<void> {
  const state = session.lastState();
  if (state?.route !== 'Settings' || state?.zone !== 'settings-list') {
    // Leave any page or field until the player page, then reopen Settings.
    for (let i = 0; i < 5; i += 1) {
      const current = session.lastState();
      if (current?.route === 'Player') break;
      await session.tap('escape');
      await sleep(180);
    }
    await session.chord(['ctrl', 'alt'], 's');
    await session.waitState((s) => s.route === 'Settings', 'Settings', 6000);
  }
  await session.waitState((s) => s.zone === 'settings-list' && typeof s.settings_row === 'string' && s.settings_row !== '', 'Settings list focus', 6000);
}

async function moveToSettingsRow(session: Session, row: string): Promise<void> {
  await session.tap('end');
  await sleep(300);
  let state = session.lastState() ?? {};
  for (let i = 0; i < 20; i += 1) {
    if (state.settings_row === row) return;
    const from = String(state.settings_row ?? '');
    await session.tap('up');
    await sleep(120);
    const next = session.lastState() ?? {};
    state = next;
    if (state.settings_row === row) return;
    if (String(state.settings_row ?? '') === from && i > 2) break;
  }
  throw new Error(`[${session.label}] no Settings row ${row}; last ${JSON.stringify(state)}`);
}

async function leaveToPlayer(session: Session): Promise<void> {
  for (let i = 0; i < 6; i += 1) {
    const state = session.lastState();
    if (state?.route === 'Player') return;
    await session.tap('escape');
    await sleep(200);
  }
}

async function captureIfWanted(session: Session, stateName: string): Promise<void> {
  if (onlyStates !== undefined && !onlyStates.has(stateName)) return;
  await session.shot(stateName);
}

function seedAutoPlayOff(xdg: string): void {
  const configDir = join(xdg, 'config', 'musicplayer');
  mkdirSync(configDir, { recursive: true });
  // The app volume is 0 so a playing song sends only zeros to the sound output (D194); the position still goes on.
  writeFileSync(join(configDir, 'session.json'), '{"auto_play_on_select":false,"app_volume_percent":0}');
}

async function runNormal(
  width: number,
  scale: number,
  scheme: string,
): Promise<void> {
  const name = `${label}-normal-${width}-s${scale}-${scheme}`;
  const session = await startSession(name, width, 900, normalLibrary, false);
  try {
    await session.waitState((s) => s.route === 'Player' && s.folder === 'Aster Vale' && s.first_run_title === '', 'Aster Vale player page');
    await session.waitLogCount('warming sweep finished', 1, 'warming sweep finished', 30000);

    // The plain list page at first start of the folder.
    await captureIfWanted(session, 'folder-list-closed');

    // Folder picker overlay on the folded layout.
    if (width < 600) {
      await session.chord(['ctrl'], 'o');
      await session.waitState((s) => s.picker_open === true, 'folder picker open', 5000);
      await captureIfWanted(session, 'folder-list-open');
      await session.tap('escape');
      await session.waitState((s) => s.picker_open === false, 'folder picker closed', 5000);
    } else {
      // Wide windows always show the folder list; the open picture is the same page.
      await captureIfWanted(session, 'folder-list-open');
    }

    // Search with results, none and one.
    await session.chord(['ctrl'], 'f');
    await session.waitState((s) => s.route === 'Search', 'Search page');
    await session.type('Lantern');
    await session.waitState((s) => s.search_query === 'Lantern', 'query Lantern');
    await sleep(500);
    await captureIfWanted(session, 'search-results');
    await session.chord(['ctrl'], 'a');
    await session.tap('backspace');
    await session.type('Xylophone');
    await session.waitState((s) => s.search_query === 'Xylophone', 'query Xylophone');
    await sleep(500);
    await captureIfWanted(session, 'search-none');
    await session.chord(['ctrl'], 'a');
    await session.tap('backspace');
    await session.type('Compass');
    await session.waitState((s) => s.search_query === 'Compass', 'query Compass');
    await sleep(500);
    await captureIfWanted(session, 'search-one');
    await session.tap('escape');
    await session.waitState((s) => s.route === 'Player', 'player after Search');

    // Song menu.
    await focusTrackList(session);
    await session.tap('home');
    await session.waitState((s) => s.ring_track !== null, 'track ring', 4000);
    await session.tap('menu');
    await session.waitState((s) => s.menu_open === true && typeof s.menu_ring === 'number', 'track menu', 5000);
    await sleep(200);
    await captureIfWanted(session, 'song-menu');
    await session.tap('escape');
    await session.waitState((s) => s.menu_open === false, 'menu closed');

    // File details of a song with many facts.
    await selectFolder(session, 'Many Facts', 'm');
    await focusTrackList(session);
    await session.tap('home');
    await sleep(150);
    await session.tap('menu');
    // The popup takes no synthetic key events in the headless compositor, so choose File details by pointer.
    // Its row is the card's third row: measured at 51 percent of the card height at 100 percent text
    // and at 37 percent at 200 percent, where the first rows wrap onto more lines.
    const manyMenu = await session.waitState((s) => s.menu_open === true && typeof s.menu_ring === 'number', 'menu for Many Facts');
    await sleep(400);
    const shownBefore = session.countLog('file details shown');
    const manyX = Number(manyMenu.menu_x) + Number(manyMenu.menu_width) * 0.4;
    const manyY = Number(manyMenu.menu_y) + Number(manyMenu.menu_height) * (currentScale >= 1.5 ? 0.37 : 0.51);
    await session.click(manyX, manyY);
    await session.waitLogCount('file details shown', shownBefore + 1, 'Many Facts file details');
    await sleep(500);
    await captureIfWanted(session, 'file-details-many');
    await session.tap('escape');
    await sleep(350);

    // File details of a song that cannot be read.
    await selectFolder(session, 'Broken Shelf', 'b');
    await focusTrackList(session);
    await session.tap('home');
    await sleep(150);
    await session.tap('menu');
    const brokenMenu = await session.waitState((s) => s.menu_open === true && typeof s.menu_ring === 'number', 'menu for Broken Shelf');
    await sleep(400);
    const shownBeforeBroken = session.countLog('file details shown');
    const brokenY = Number(brokenMenu.menu_y) + Number(brokenMenu.menu_height) * (currentScale >= 1.5 ? 0.37 : 0.51);
    await session.click(Number(brokenMenu.menu_x) + Number(brokenMenu.menu_width) * 0.4, brokenY);
    await session.waitLogCount('file details shown', shownBeforeBroken + 1, 'Broken Shelf file details');
    await sleep(500);
    await captureIfWanted(session, 'file-details-unreadable');
    await session.tap('escape');
    await sleep(350);

    // Song list with names of two lines.
    await selectFolder(session, 'Long Letters', 'l');
    await captureIfWanted(session, 'song-list-two-line');

    // Song list with a playing song.
    await selectFolder(session, 'Aster Vale', 'a');
    await focusTrackList(session);
    await session.tap('space');
    await session.waitState((s) => s.playing === true && s.current_index !== null, 'playing song', 8000);
    await captureIfWantedPlaying(session);
    await session.tap('space');
    await session.waitState((s) => s.playing === false, 'paused again', 5000);

    // A message with Undo.
    await focusTrackList(session);
    await session.tap('end');
    await session.waitState((s) => s.ring_track !== null, 'ring on last track', 4000);
    await session.tap('delete');
    await session.waitLogCount('feedback message shown in the window', 1, 'undo feedback', 8000);
    await sleep(350);
    if (onlyStates === undefined || onlyStates.has('message-undo')) {
      await session.shot('message-undo');
    }
    await session.chord(['ctrl'], 'z');
    await sleep(700);

    // Settings pages, photographed whole at 2000 px tall.
    await session.resize(width, 2000);
    await openSettingsList(session);
    await sleep(250);
    await captureIfWanted(session, 'settings-list');

    await openSettingsList(session);
    await moveToSettingsRow(session, 'text-size');
    await session.tap('enter');
    await session.waitState((s) => s.route === 'TextSize', 'Text size page', 6000);
    await sleep(300);
    await captureIfWanted(session, 'settings-text-size');
    await leaveToPlayer(session);

    await openSettingsList(session);
    await moveToSettingsRow(session, 'memory');
    await session.tap('enter');
    await session.waitState((s) => s.route === 'Memory', 'Memory page', 6000);
    await sleep(300);
    await captureIfWanted(session, 'settings-memory');
    await leaveToPlayer(session);

    await openSettingsList(session);
    await moveToSettingsRow(session, 'permissions');
    await session.tap('enter');
    await session.waitState((s) => s.route === 'Permissions', 'Permissions page', 6000);
    await sleep(300);
    await captureIfWanted(session, 'settings-permissions');
    await leaveToPlayer(session);

    await openSettingsList(session);
    await moveToSettingsRow(session, 'licenses');
    await session.tap('enter');
    await session.waitState((s) => s.route === 'Licenses', 'Licenses page', 6000);
    await sleep(300);
    await captureIfWanted(session, 'settings-licenses');
    await leaveToPlayer(session);

    // Template editor without a mistake, then with one.
    await openSettingsList(session);
    if (width < 600) {
      await session.tap('enter');
      await session.waitState((s) => s.route === 'TemplateEditor', 'narrow template editor page', 6000);
      await sleep(300);
    } else {
      await sleep(300);
    }
    await captureIfWanted(session, 'template-editor-ok');

    // Put the keyboard in the template field.
    let atField = false;
    let focusState = session.lastState() ?? {};
    for (let i = 0; i < 20; i += 1) {
      await session.tap('tab');
      await sleep(130);
      focusState = session.lastState() ?? {};
      if (focusState.zone === 'text-field' || focusState.focus === 'template-field') {
        atField = true;
        break;
      }
    }
    if (!atField) throw new Error(`[${session.label}] Tab never reached the template field; last ${JSON.stringify(focusState)}`);
    await session.chord(['ctrl'], 'a');
    await session.type('$tf(');
    await sleep(500);
    await captureIfWanted(session, 'template-editor-mistake');
    // Put the default back so the draft is not kept for later pages.
    await session.chord(['ctrl', 'shift'], 'backspace');
    await sleep(300);
    await leaveToPlayer(session);

    // The round button and its card in a short window.
    await session.resize(width, 300);
    await session.waitState((s) => s.route === 'Player', 'player page in the short window', 5000);
    await sleep(500);
    await captureIfWanted(session, 'short-button');
    const pageSplit = width / 2;
    const buttonX = (width < 600 ? width : pageSplit) - 44;
    const buttonY = 300 - 44;
    await session.click(buttonX, buttonY);
    await sleep(650);
    await captureIfWanted(session, 'short-card');
  } finally {
    await closeSession(session);
  }
}

async function captureIfWantedPlaying(session: Session): Promise<void> {
  if (onlyStates !== undefined && !onlyStates.has('song-list-playing')) return;
  // The screenshot is taken at once, before the position clock moves the playhead by a whole pixel.
  const file = join(outRoot, `song-list-playing-${session.width}-${currentScale}-${currentScheme}.png`);
  await session.ok('move 2 2');
  await sleep(60);
  await session.ok(`screenshot ${file}`, 15000);
}

async function runEmpty(width: number, scale: number, scheme: string): Promise<void> {
  const name = `${label}-empty-${width}-s${scale}-${scheme}`;
  const session = await startSession(name, width, 900, emptyLibrary, false);
  try {
    await session.waitState((s) => typeof s.first_run_title === 'string' && s.first_run_title.includes('No audio found in'), 'empty song list first-run pane', 15000);
    await sleep(300);
    await captureIfWanted(session, 'song-list-empty');
  } finally {
    await closeSession(session);
  }
}

async function runFirst(width: number, scale: number, scheme: string): Promise<void> {
  const name = `${label}-first-${width}-s${scale}-${scheme}`;
  const session = await startSession(name, width, 900, undefined, true);
  try {
    // A start with no folder keeps the keyboard on the surface and answers its own first-run line
    // through the badges path, so wait through the presses that settle any startup state.
    await session.tap('tab');
    await sleep(120);
    await session.waitState((s) => s.route === 'Player' && s.first_run_title === 'No folder is open', 'first start without a folder', 40000);
    await sleep(300);
    await captureIfWanted(session, 'first-run-no-folder');
  } finally {
    await closeSession(session);
  }
}

async function runArchive(width: number, scale: number, scheme: string): Promise<void> {
  const name = `${label}-archive-${width}-s${scale}-${scheme}`;
  const session = await startSession(name, width, 900, archiveLibrary, false);
  try {
    await session.waitState((s) => s.route === 'Player' && s.folder === 'Glass Rooms', 'read-only library page', 15000);
    await session.waitLogCount('music-folder facts flush failed', 1, 'failed folder facts flush', 20000);
    // An error message from a move to trash in the read-only folder.
    await focusTrackList(session);
    await session.tap('end');
    await session.waitState((s) => s.ring_track !== null, 'ring in read-only folder', 4000);
    const failedBefore = session.countLog('a file action failed');
    await session.tap('delete');
    await session.waitLogCount('a file action failed', failedBefore + 1, 'file action failure', 8000);
    await sleep(250);
    if (onlyStates === undefined || onlyStates.has('message-error')) {
      const file = join(outRoot, `message-error-${session.width}-${currentScale}-${currentScheme}.png`);
      await session.ok('move 2 2');
      await sleep(60);
      await session.ok(`screenshot ${file}`, 15000);
    }

    // The Settings line about the folder that cannot be written.
    await session.resize(width, 2000);
    await session.chord(['ctrl', 'alt'], 's');
    await session.waitState((s) => s.route === 'Settings' && typeof s.folder_write_line === 'string' && s.folder_write_line !== '', 'folder write line in Settings', 8000);
    await sleep(300);
    await captureIfWanted(session, 'folder-write-line');
  } finally {
    await closeSession(session);
  }
}

async function probeMenu(): Promise<void> {
  currentScale = 1;
  currentScheme = 'light';
  await startBusAndPortal(1, 'light');
  try {
    const session = await startSession('probe-menu', 850, 900, normalLibrary, false);
    try {
      await session.waitState((s) => s.route === 'Player' && s.folder === 'Aster Vale' && s.first_run_title === '', 'player page', 15000);
      await session.waitLogCount('warming sweep finished', 1, 'warming sweep', 30000);
      await focusTrackList(session);
      await session.tap('home');
      await session.waitState((s) => s.ring_track !== null, 'ring', 4000);
      await session.tap('menu');
      await session.waitState((s) => s.menu_open === true && typeof s.menu_ring === 'number', 'menu open', 5000);
      await sleep(700);
      console.log('open', JSON.stringify(session.lastState()));
      await session.tap('down');
      await sleep(400);
      console.log('after down', JSON.stringify(session.lastState()));
      await session.tap('up');
      await sleep(400);
      console.log('after up', JSON.stringify(session.lastState()));
      await session.tap('d');
      await sleep(700);
      console.log('after d', JSON.stringify(session.lastState()));
      console.log('log tail', session.logText.slice(-3000));
    } finally {
      await closeSession(session);
    }
  } finally {
    await stopBusAndPortal();
  }
}

async function main(): Promise<void> {
  if (args['probe'] === 'menu') {
    await probeMenu();
    return;
  }
  try {
    for (const scale of scales) {
      for (const scheme of schemes) {
        currentScale = scale;
        currentScheme = scheme;
        await startBusAndPortal(scale, scheme);
        try {
          for (const width of widths) {
            if (kinds.has('normal')) {
              await runNormal(width, scale, scheme);
            }
            if (kinds.has('empty')) {
              await runEmpty(width, scale, scheme);
            }
            if (kinds.has('archive')) {
              await runArchive(width, scale, scheme);
            }
            if (kinds.has('first')) {
              await runFirst(width, scale, scheme);
            }
          }
        } finally {
          await stopBusAndPortal();
        }
      }
    }
  } finally {
    for (const child of children) {
      if (child.pid !== undefined && child.exitCode === null) {
        try { process.kill(child.pid, 'SIGKILL'); } catch { /* gone */ }
      }
    }
  }
}

main().then(() => {
  console.log('capture done');
  process.exit(0);
}, (error: unknown) => {
  console.error(error);
  process.exit(1);
});
