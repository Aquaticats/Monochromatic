#!/usr/bin/env node
/**
 Runs the same steps with fcitx in each text field of a program hosted by the nested Wayland session and writes
 the answers and screenshots. The program is the Slint music player, the GTK 4 entry control, or a later trial
 program with its own layout named on the command line.

 The steps are: compose nihao, grow it, Backspace, choose with Space, choose with a digit, choose with Enter,
 give the composition up with Escape and then leave the page, click elsewhere, change the song, resize, press
 the player's own single keys while composing, and read what Search shows while composing.

 @example
 ```sh
 node doc/audit/music-player-typing-chinese-with-fcitx-in-the-slint-window-2026-12-31.ts \
   --kind player --program <path to music-player> --library <folder of invented songs> \
   --compositor <path to monochromatic-nested-wayland-session> --method fcitx-pinyin --scale 1 \
   --scratch <folder for homes and logs> --output <folder for pictures and results.json>
 ```

 @packageDocumentation
 */

import { spawn, type ChildProcess } from 'node:child_process';
import { appendFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { connect } from 'node:net';
import { userInfo } from 'node:os';
import { isAbsolute, join, relative, resolve } from 'node:path';

/**
 What the script drives.
 */
type Kind = 'player' | 'gtk' | 'freya';

/**
 One text field and the clicks and keys that open it.
 */
interface FieldSpec {
  name: string;
  open: (session: Session) => Promise<void>;
  clear: boolean;
  clickElsewhere: [number, number] | null;
  songChange: boolean;
  searchWhileComposing: boolean;
}

/**
 One nested Wayland session and its control socket.
 */
interface Session {
  compositor: ChildProcess;
  socket: string;
  log: string;
  runtime: string;
  env: Record<string, string>;
  scale: number;
  method: string;
  kind: Kind;
  screenshotDir: string;
  ask: (request: string) => Promise<string>;
}

/**
 Parsed answer of the `ime` control command.
 */
interface ImeAnswer {
  ready: string;
  enabled: string;
  preedit: string;
  committed: string;
  lastCommitted: string;
  caret: string;
  candidate: string;
}

/**
 One step's evidence.
 */
interface StepResult {
  ime?: ImeAnswer;
  before?: ImeAnswer;
  after?: ImeAnswer;
  state?: Record<string, unknown>;
  beforeState?: Record<string, unknown>;
  afterState?: Record<string, unknown>;
  text?: string;
  afterText?: string;
  screenshot?: string;
  note?: string;
  error?: string;
}

/**
 The size of the logical screen, the same at every scale so clicks land on the same controls.
 */
const SIZE_WIDTH = 1100;
const SIZE_HEIGHT = 700;

/**
 Milliseconds one wait polls a condition.
 */
const POLL_MILLISECONDS = 40;

/**
 Milliseconds one wait may take before it fails.
 */
const WAIT_BOUND_MILLISECONDS = 15000;

/**
 The arguments of the run.
 */
const argumentsByName = parseArguments(process.argv.slice(2));
const kind = (argumentsByName['kind'] ?? 'player') as Kind;
const program = argumentsByName['program'];
const compositor = argumentsByName['compositor'];
const scratch = resolve(argumentsByName['scratch'] ?? join(userInfo().homedir, 'temp', 'agent', 'ime-audit-scratch'));
const output = resolve(argumentsByName['output'] ?? join(scratch, 'output'));
const library = argumentsByName['library'];
const method = argumentsByName['method'] ?? 'fcitx-pinyin';
const scaleText = argumentsByName['scale'] ?? '1';
const scale = Number(scaleText);
const colorScheme = argumentsByName['color-scheme'] ?? 'light';
const onlyField = argumentsByName['field'];
const programArguments = argumentsByName['program-arg'] ? [argumentsByName['program-arg']] : [];

if (program === undefined || compositor === undefined)
  throw new Error('usage: <this file> --program <program> --compositor <nested-wayland-session> [--kind player|gtk|freya] [--library <folder>] [--method <name>] [--scale <number>] [--field <name>] [--color-scheme light|dark] [--program-arg <argument>] --scratch <folder> --output <folder>');
if (kind === 'player' && library === undefined)
  throw new Error('a player run needs --library <folder of invented songs>');
if (!Number.isFinite(scale))
  throw new Error(`scale ${scaleText} is not a number`);
if (colorScheme !== 'light' && colorScheme !== 'dark')
  throw new Error(`color scheme ${colorScheme} is neither light nor dark`);
const schemeSuffix = colorScheme === 'light' ? '' : `-${colorScheme}`;

mkdirSync(output, { recursive: true });
mkdirSync(scratch, { recursive: true });
const logDir = join(output, 'logs');
mkdirSync(logDir, { recursive: true });
const screenshotDir = join(output, 'pictures');
mkdirSync(screenshotDir, { recursive: true });

const uid = userInfo().uid;
let runtimeSequence = 0;

/**
 Reads `--name value` arguments into one record.
 */
function parseArguments(words: string[]): Record<string, string> {
  const result: Record<string, string> = {};
  for (let index = 0; index < words.length; index += 1) {
    const word = words[index]!;
    if (!word.startsWith('--'))
      throw new Error(`unexpected argument ${word}`);
    const name = word.slice(2);
    const value = words[index + 1];
    if (value === undefined)
      throw new Error(`--${name} needs a value`);
    result[name] = value;
    index += 1;
  }
  return result;
}

/**
 Writes a path relative to the current folder, keeping a program name as given.
 */
function writtenPath(path: string): string {
  return isAbsolute(path) ? relative(process.cwd(), path) : path;
}

/**
 Waits a number of milliseconds.
 */
function sleep(milliseconds: number): Promise<void> {
  return new Promise((resolveSleep) => setTimeout(resolveSleep, milliseconds));
}

/**
 Sends one line on the session's control socket and reads its one answer line.
 */
function askOnSocket(socketPath: string, request: string): Promise<string> {
  return new Promise((resolveAnswer, rejectAnswer) => {
    const client = connect(socketPath);
    let answer = '';
    client.setTimeout(30000);
    client.on('connect', () => client.write(`${request}\n`));
    client.on('data', (chunk) => {
      answer += chunk.toString('utf8');
      const newline = answer.indexOf('\n');
      if (newline >= 0) {
        client.end();
        resolveAnswer(answer.slice(0, newline));
      }
    });
    client.on('timeout', () => {
      client.destroy();
      rejectAnswer(new Error(`control request timed out: ${request}`));
    });
    client.on('error', rejectAnswer);
  });
}

/**
 Runs one request through a session and fails when it is refused.
 */
async function ask(session: Session, request: string): Promise<string> {
  const answer = await session.ask(request);
  if (!answer.startsWith('ok'))
    throw new Error(`control request ${JSON.stringify(request)} answered ${answer}`);
  return answer;
}

/**
 Waits for a condition, polling the control socket and the log.
 */
async function waitFor<T>(label: string, probe: () => Promise<T | undefined>, bound = WAIT_BOUND_MILLISECONDS): Promise<T> {
  const deadline = Date.now() + bound;
  let lastError: unknown;
  while (Date.now() < deadline) {
    try {
      const value = await probe();
      if (value !== undefined)
        return value;
    }
    catch (error) {
      lastError = error;
    }
    await sleep(POLL_MILLISECONDS);
  }
  throw new Error(`timed out waiting for ${label}${lastError === undefined ? '' : `: ${String(lastError)}`}`);
}

/**
 Percent-decodes one `ime` field.
 */
function decodePercent(text: string): string {
  try {
    return decodeURIComponent(text);
  }
  catch {
    return text;
  }
}

/**
 Reads the `name=value` fields of an `ime` answer.
 */
function parseIme(answer: string): ImeAnswer {
  const fields: Record<string, string> = {};
  for (const token of answer.replace(/^ok /, '').split(/\s+/)) {
    const equals = token.indexOf('=');
    if (equals < 0)
      continue;
    const name = token.slice(0, equals);
    const value = token.slice(equals + 1);
    fields[name] = value;
  }
  return {
    ready: fields['ready'] ?? '',
    enabled: fields['enabled'] ?? '',
    preedit: decodePercent(fields['preedit'] ?? ''),
    committed: decodePercent(fields['committed'] ?? ''),
    lastCommitted: decodePercent(fields['last-committed'] ?? ''),
    caret: fields['caret'] ?? 'none',
    candidate: fields['candidate'] ?? 'none',
  };
}

/**
 Reads the session's input method state.
 */
async function ime(session: Session): Promise<ImeAnswer> {
  return parseIme(await session.ask('ime'));
}

/**
 Reads the last player `ui_state` record, or the last GTK `TEXT` line.
 */
function readPlayerState(logPath: string): Record<string, unknown> | undefined {
  if (!existsSync(logPath))
    return undefined;
  const lines = readFileSync(logPath, 'utf8').split('\n');
  for (let index = lines.length - 1; index >= 0; index -= 1) {
    const line = lines[index]!;
    const marker = line.indexOf('ui_state {');
    if (marker < 0)
      continue;
    try {
      return JSON.parse(line.slice(marker + 'ui_state '.length)) as Record<string, unknown>;
    }
    catch {
      continue;
    }
  }
  return undefined;
}

/**
 Reads the last `TEXT` line the GTK fixture printed.
 */
function readGtkText(logPath: string): string | undefined {
  if (!existsSync(logPath))
    return undefined;
  const lines = readFileSync(logPath, 'utf8').split('\n');
  let last: string | undefined;
  for (const line of lines) {
    if (line.startsWith('TEXT '))
      last = line.slice('TEXT '.length);
  }
  return last;
}

/**
 Reads what the hosted program last reported about its own state.
 */
function readState(session: Session): Record<string, unknown> {
  if (session.kind === 'gtk')
    return { text: readGtkText(session.log) ?? '' };
  return readPlayerState(session.log) ?? {};
}

/**
 Waits until the hosted program reports a state matching `test`.
 */
async function waitForState(session: Session, label: string, test: (state: Record<string, unknown>) => boolean, bound = WAIT_BOUND_MILLISECONDS): Promise<Record<string, unknown>> {
  return waitFor(label, async () => {
    const state = readState(session);
    return test(state) ? state : undefined;
  }, bound);
}

/**
 Waits until the `ime` answer matches `test`.
 */
async function waitForIme(session: Session, label: string, test: (answer: ImeAnswer) => boolean, bound = WAIT_BOUND_MILLISECONDS): Promise<ImeAnswer> {
  return waitFor(label, async () => {
    const answer = await ime(session);
    return test(answer) ? answer : undefined;
  }, bound);
}

/**
 Writes one screenshot and answers its name.
 */
async function takePicture(session: Session, name: string, step: string): Promise<string | undefined> {
  const always = step === 'compose' || step === 'space';
  const firstRun = scaleText === '1' && method === 'fcitx-pinyin';
  const searchProbe = step === 'search-while-composing' && firstRun;
  if (!always && !firstRun && !searchProbe)
    return undefined;
  const path = join(session.screenshotDir, `${name}.png`);
  await sleep(80);
  await ask(session, `screenshot ${path}`);
  return writtenPath(path);
}

/**
 Gives a composition up so the next step starts with no unfinished text.
 */
async function endComposition(session: Session): Promise<void> {
  for (let attempt = 0; attempt < 4; attempt += 1) {
    const answer = await ime(session);
    if (answer.preedit === '')
      return;
    const focus = session.kind === 'player' ? readState(session)['focus'] : undefined;
    if (focus !== undefined && focus !== '' && focus !== 'search-field' && focus !== 'template-field' && focus !== 'text-size-0-field' && !String(focus).endsWith('-field'))
      return;
    await key(session, 'escape');
    await sleep(150);
  }
}

/**
 Starts one nested session with its own HOME, XDG folders and short runtime directory.
 */
async function startSession(): Promise<Session> {
  runtimeSequence += 1;
  const runtime = `/run/user/${uid}/nws-ime-${process.pid}-${runtimeSequence}`;
  if (existsSync(runtime))
    rmSync(runtime, { recursive: true, force: true });
  mkdirSync(runtime, { mode: 0o700 });
  const sessionScratch = join(scratch, `session-${process.pid}-${runtimeSequence}`);
  const home = join(sessionScratch, 'home');
  const config = join(sessionScratch, 'config');
  const data = join(sessionScratch, 'data');
  const cache = join(sessionScratch, 'cache');
  for (const folder of [home, config, data, cache])
    mkdirSync(folder, { recursive: true });
  if (kind === 'player') {
    const appConfig = join(config, 'musicplayer');
    mkdirSync(appConfig, { recursive: true });
    writeFileSync(join(appConfig, 'session.json'), JSON.stringify({
      track_rows_template: 'one',
      playing_template: 'line one\nline two\nline three',
      auto_play_on_select: true,
      invert_theme: false,
      app_volume_percent: 100,
    }));
  }
  const socket = join(runtime, 'c');
  const log = join(logDir, `${method}-scale-${scaleText}${onlyField === undefined ? '' : `-${onlyField}`}${schemeSuffix}.log`);
  writeFileSync(log, `# ${writtenPath(program!)} ${kind} method=${method} scale=${scaleText} color-scheme=${colorScheme}\n`);
  const environment: Record<string, string> = {
    PATH: process.env['PATH'] ?? '/usr/bin:/bin',
    HOME: home,
    XDG_CONFIG_HOME: config,
    XDG_DATA_HOME: data,
    XDG_CACHE_HOME: cache,
    XDG_RUNTIME_DIR: runtime,
    LC_ALL: 'C.UTF-8',
    LANG: 'C.UTF-8',
  };
  if (kind === 'player')
    environment['MUSIC_PLAYER_COLOR_SCHEME'] = colorScheme;
  if (kind === 'gtk') {
    environment['GSK_RENDERER'] = 'cairo';
    environment['GDK_DEBUG'] = 'gl-disable';
    environment['GTK_A11Y'] = 'none';
  }
  const args = [
    '--headless', '--gpu', 'software',
    '--size', `${SIZE_WIDTH}x${SIZE_HEIGHT}`,
    '--scale', scaleText,
    '--input-method', method,
    '--socket', socket,
    '--',
    program!,
    ...(kind === 'player' ? [library!] : []),
    ...programArguments,
  ];
  const logStream = { toString: () => log };
  void logStream;
  const child = spawn(compositor!, args, {
    env: environment,
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  const append = (chunk: Buffer) => appendFileSync(log, chunk);
  child.stdout?.on('data', append);
  child.stderr?.on('data', append);
  const session: Session = {
    compositor: child,
    socket,
    log,
    runtime,
    env: environment,
    scale,
    method,
    kind,
    screenshotDir,
    ask: (request) => askOnSocket(socket, request),
  };
  await waitFor('the control socket', async () => existsSync(socket) ? true : undefined, 30000);
  await waitFor('the hosted window', async () => {
    const answer = await session.ask('windows');
    return answer.startsWith('ok 1') ? true : undefined;
  }, 60000);
  await waitFor('fcitx ready', async () => {
    const answer = await ime(session);
    return answer.ready === 'yes' ? true : undefined;
  }, 30000);
  return session;
}

/**
 Asks the hosted program to close and waits for the compositor to end.
 */
async function stopSession(session: Session): Promise<void> {
  try {
    await session.ask('quit');
  }
  catch {
    session.compositor.kill('SIGTERM');
  }
  await new Promise<void>((resolveEnd) => {
    const timer = setTimeout(() => {
      session.compositor.kill('SIGKILL');
      resolveEnd();
    }, 5000);
    session.compositor.on('exit', () => {
      clearTimeout(timer);
      resolveEnd();
    });
  });
}

/**
 Sends one control key chord.
 */
async function key(session: Session, chord: string): Promise<void> {
  await ask(session, `key ${chord}`);
}

/**
 Types text through the nested seat.
 */
async function type(session: Session, text: string): Promise<void> {
  await ask(session, `type ${text}`);
}

/**
 Clicks a logical point.
 */
async function click(session: Session, x: number, y: number): Promise<void> {
  await ask(session, `click ${x} ${y}`);
}

/**
 The text fields of the Slint player at the 1100 by 700 logical screen.
 */
function playerFields(): FieldSpec[] {
  return [
    {
      name: 'search',
      open: async (session) => {
        await click(session, 995, 28);
        await waitForState(session, 'the Search page', (state) => state['route'] === 'Search');
        await waitForIme(session, 'the Search field enabled', (answer) => answer.enabled === 'yes');
      },
      clear: true,
      clickElsewhere: [100, 200],
      songChange: true,
      searchWhileComposing: true,
    },
    {
      name: 'template-one-line',
      open: async (session) => {
        await click(session, 1063, 28);
        await waitForState(session, 'the Settings page', (state) => state['route'] === 'Settings');
        await sleep(300);
        await click(session, 700, 300);
        await waitForIme(session, 'the template field enabled', (answer) => answer.enabled === 'yes');
        await waitForState(session, 'the template field focus', (state) => state['focus'] === 'template-field');
      },
      clear: true,
      clickElsewhere: [150, 210],
      songChange: false,
      searchWhileComposing: false,
    },
    {
      name: 'template-several-lines',
      open: async (session) => {
        await click(session, 1063, 28);
        await waitForState(session, 'the Settings page', (state) => state['route'] === 'Settings');
        await sleep(300);
        await click(session, 150, 210);
        await waitForState(session, 'the Playing track row', (state) => state['settings_selected'] === 1);
        await sleep(400);
        await click(session, 700, 335);
        await waitForIme(session, 'the multi-line template field enabled', (answer) => answer.enabled === 'yes');
        await waitForState(session, 'the template field focus', (state) => state['focus'] === 'template-field');
      },
      clear: false,
      clickElsewhere: [150, 140],
      songChange: false,
      searchWhileComposing: false,
    },
    {
      name: 'number-stepper',
      open: async (session) => {
        await click(session, 1063, 28);
        await waitForState(session, 'the Settings page', (state) => state['route'] === 'Settings');
        await sleep(300);
        await click(session, 150, 644);
        await waitForState(session, 'the Text size page', (state) => state['route'] === 'TextSize');
        await sleep(300);
        await click(session, 995, 116);
        await waitForIme(session, 'the number field enabled', (answer) => answer.enabled === 'yes');
        await waitForState(session, 'the number field focus', (state) => state['focus'] === 'text-size-0-field');
      },
      clear: false,
      clickElsewhere: [150, 140],
      songChange: false,
      searchWhileComposing: false,
    },
  ];
}

/**
 The one field of the GTK 4 entry fixture.
 */
function gtkFields(): FieldSpec[] {
  return [
    {
      name: 'gtk-entry',
      open: async (session) => {
        await waitForIme(session, 'the GTK entry enabled', (answer) => answer.enabled === 'yes');
      },
      clear: true,
      clickElsewhere: [900, 600],
      songChange: false,
      searchWhileComposing: false,
    },
  ];
}

/**
 The Search field of the Freya trial window: `f` moves the keyboard into it.
 */
function freyaFields(): FieldSpec[] {
  return [
    {
      name: 'search',
      open: async (session) => {
        await key(session, 'f');
        await waitForIme(session, 'the Freya Search field enabled', (answer) => answer.enabled === 'yes');
      },
      clear: true,
      clickElsewhere: [100, 200],
      songChange: false,
      searchWhileComposing: true,
    },
  ];
}

/**
 Returns to the player page, closing pages and cancelling compositions with Escape.
 */
async function returnToPlayer(session: Session, field: FieldSpec): Promise<void> {
  let closeAttempts = 0;
  while (closeAttempts < 8) {
    const current = readState(session);
    if (current['route'] === 'Player')
      return;
    if (field.name === 'search' && current['route'] === 'Search') {
      await click(session, 582, 36);
      await sleep(250);
      continue;
    }
    await key(session, 'escape');
    await sleep(150);
    closeAttempts += 1;
  }
  if (field.name === 'search') {
    await click(session, 582, 36);
    await sleep(250);
  }
}

/**
 Opens one field with no composition and no old text, as far as the field allows.
 */
async function prepareField(session: Session, field: FieldSpec): Promise<void> {
  if (kind === 'gtk') {
    await field.open(session);
    await key(session, 'ctrl+a');
    await key(session, 'backspace');
    await sleep(100);
    return;
  }
  const state = readState(session);
  let openNow = false;
  if (field.name === 'search')
    openNow = state['route'] === 'Search' && state['focus'] === 'search-field';
  else if (field.name === 'template-one-line')
    openNow = state['route'] === 'Settings' && state['focus'] === 'template-field' && state['settings_selected'] === 0;
  else if (field.name === 'template-several-lines')
    openNow = state['route'] === 'Settings' && state['focus'] === 'template-field' && state['settings_selected'] === 1;
  else if (field.name === 'number-stepper')
    openNow = state['route'] === 'TextSize' && state['focus'] === 'text-size-0-field' && state['zone'] === 'text-field';
  if (!openNow) {
    await returnToPlayer(session, field);
    await field.open(session);
  }
  if (field.clear) {
    await key(session, 'ctrl+a');
    await key(session, 'backspace');
    await sleep(100);
  }
}

/**
 Records one failed step without stopping the remaining steps of that field.
 */
async function guarded(steps: Record<string, StepResult>, name: string, body: () => Promise<StepResult>): Promise<void> {
  try {
    steps[name] = await body();
  }
  catch (error) {
    steps[name] = { error: String(error) };
  }
}

/**
 Runs every step for one field of a running session.
 */
async function runField(session: Session, field: FieldSpec): Promise<Record<string, StepResult>> {
  const steps: Record<string, StepResult> = {};
  const prefix = `${field.name}-${session.method}-scale-${scaleText}${schemeSuffix}`;
  const composeNihao = async () => {
    await prepareField(session, field);
    await type(session, 'nihao');
    await waitForIme(session, 'preedit nihao', (answer) => answer.preedit.replace(/ /g, '').includes('nihao'));
  };
  await guarded(steps, 'compose', async () => {
    await composeNihao();
    const answer = await ime(session);
    const result = {
      ime: answer,
      state: readState(session),
      screenshot: await takePicture(session, `${prefix}-compose`, 'compose'),
    };
    await endComposition(session);
    return result;
  });
  await guarded(steps, 'grow', async () => {
    await prepareField(session, field);
    await type(session, 'ni');
    await waitForIme(session, 'preedit ni', (answer) => answer.preedit.replace(/ /g, '').includes('ni'));
    const before = await ime(session);
    await type(session, 'hao');
    await waitForIme(session, 'preedit ni hao', (answer) => answer.preedit.replace(/ /g, '').includes('hao'));
    const after = await ime(session);
    const result = {
      before,
      after,
      state: readState(session),
      screenshot: await takePicture(session, `${prefix}-grow`, 'grow'),
    };
    await endComposition(session);
    return result;
  });
  await guarded(steps, 'backspace', async () => {
    await composeNihao();
    const before = await ime(session);
    await key(session, 'backspace');
    const after = await waitForIme(session, 'a shorter preedit', (answer) => answer.preedit.length > 0 && answer.preedit.length < before.preedit.length);
    const result = {
      before,
      after,
      state: readState(session),
      screenshot: await takePicture(session, `${prefix}-backspace`, 'backspace'),
    };
    await endComposition(session);
    return result;
  });
  await guarded(steps, 'space-chooses', async () => {
    await composeNihao();
    await prepareField(session, field);
    const beforeState = readState(session);
    const before = await ime(session);
    await key(session, 'space');
    const after = await waitForIme(session, 'a commit from Space', (answer) => answer.preedit === '' && answer.committed.length > before.committed.length);
    if (kind === 'player' && field.searchWhileComposing)
      await sleep(800);
    return {
      before,
      ime: after,
      beforeState,
      afterState: readState(session),
      text: kind === 'gtk' ? readGtkText(session.log) : undefined,
      screenshot: await takePicture(session, `${prefix}-space`, 'space'),
    };
  });
  await guarded(steps, 'digit-chooses', async () => {
    await composeNihao();
    await prepareField(session, field);
    const beforeState = readState(session);
    const before = await ime(session);
    await key(session, '2');
    const after = await waitForIme(session, 'a commit from digit 2', (answer) => answer.preedit === '' && answer.committed.length > before.committed.length);
    if (kind === 'player' && field.searchWhileComposing)
      await sleep(800);
    return {
      before,
      ime: after,
      beforeState,
      afterState: readState(session),
      text: kind === 'gtk' ? readGtkText(session.log) : undefined,
      screenshot: await takePicture(session, `${prefix}-digit`, 'digit'),
    };
  });
  await guarded(steps, 'enter-chooses', async () => {
    await composeNihao();
    await prepareField(session, field);
    const beforeState = readState(session);
    const before = await ime(session);
    await key(session, 'return');
    const after = await waitForIme(session, 'a commit from Enter', (answer) => answer.preedit === '' && answer.committed.length > before.committed.length);
    if (kind === 'player' && field.searchWhileComposing)
      await sleep(800);
    return {
      before,
      ime: after,
      beforeState,
      afterState: readState(session),
      text: kind === 'gtk' ? readGtkText(session.log) : undefined,
      screenshot: await takePicture(session, `${prefix}-enter`, 'enter'),
    };
  });
  await guarded(steps, 'escape', async () => {
    await composeNihao();
    const before = await ime(session);
    await key(session, 'escape');
    await sleep(300);
    const afterFirst = await ime(session);
    const stateAfterFirst = readState(session);
    const screenshot = await takePicture(session, `${prefix}-escape-first`, 'escape');
    await key(session, 'escape');
    await sleep(200);
    const afterSecond = await ime(session);
    const stateAfterSecond = readState(session);
    return {
      before,
      ime: afterFirst,
      after: afterSecond,
      state: stateAfterFirst,
      afterState: stateAfterSecond,
      screenshot,
    };
  });
  await guarded(steps, 'click-elsewhere', async () => {
    await composeNihao();
    const before = await ime(session);
    const clickPoint = field.clickElsewhere;
    if (clickPoint === null)
      return { before, note: 'this program has no other control to click' };
    await click(session, clickPoint[0], clickPoint[1]);
    await sleep(250);
    const after = await ime(session);
    return {
      before,
      ime: after,
      state: readState(session),
      screenshot: await takePicture(session, `${prefix}-click-elsewhere`, 'click-elsewhere'),
    };
  });
  await guarded(steps, 'song-change', async () => {
    if (!field.songChange)
      return { note: 'no song control is visible beside this field' };
    await returnToPlayer(session, field);
    await click(session, 100, 239);
    await sleep(250);
    await click(session, 650, 80);
    await sleep(300);
    await composeNihao();
    const beforeState = readState(session);
    const before = await ime(session);
    await click(session, 329, 602);
    await sleep(300);
    const after = await ime(session);
    const result = {
      before,
      ime: after,
      beforeState,
      afterState: readState(session),
      screenshot: await takePicture(session, `${prefix}-song-change`, 'song-change'),
    };
    await endComposition(session);
    return result;
  });
  await guarded(steps, 'resize', async () => {
    await composeNihao();
    await prepareField(session, field);
    const before = await ime(session);
    await ask(session, 'resize 900 600');
    await sleep(250);
    const after = await ime(session);
    const screenshot = await takePicture(session, `${prefix}-resize`, 'resize');
    await ask(session, 'resize 1100 700');
    await sleep(150);
    await endComposition(session);
    return {
      before,
      ime: after,
      state: readState(session),
      screenshot,
    };
  });
  await guarded(steps, 'single-keys', async () => {
    await composeNihao();
    await prepareField(session, field);
    await type(session, 'ni');
    await waitForIme(session, 'preedit ni', (answer) => answer.preedit.replace(/ /g, '').includes('ni'));
    const beforeState = readState(session);
    const before = await ime(session);
    await key(session, 'm');
    await waitForIme(session, 'the m in preedit', (answer) => answer.preedit.includes('m'));
    const afterM = await ime(session);
    await key(session, 'arrowleft');
    await sleep(100);
    await key(session, 'arrowdown');
    await sleep(100);
    const afterArrows = await ime(session);
    const result = {
      before,
      ime: afterArrows,
      after: afterM,
      beforeState,
      afterState: readState(session),
      screenshot: await takePicture(session, `${prefix}-single-keys`, 'single-keys'),
    };
    await endComposition(session);
    return result;
  });
  await guarded(steps, 'search-while-composing', async () => {
    if (!field.searchWhileComposing)
      return { note: 'only Search shows results beside this field' };
    await composeNihao();
    const result = {
      ime: await ime(session),
      state: readState(session),
      screenshot: await takePicture(session, `${prefix}-search-while-composing`, 'search-while-composing'),
    };
    await endComposition(session);
    return result;
  });
  return steps;
}

const allFields = kind === 'gtk' ? gtkFields() : kind === 'freya' ? freyaFields() : playerFields();
const fields = onlyField === undefined ? allFields : allFields.filter((field) => field.name === onlyField);
if (fields.length === 0)
  throw new Error(`no field named ${onlyField}`);

const session = await startSession();
const results: Record<string, unknown> = {
  program: writtenPath(program!),
  kind,
  method,
  scale: scaleText,
  fields: {},
};
try {
  for (const field of fields) {
    console.log(`field ${field.name}`);
    results['fields'][field.name] = await runField(session, field);
    writeFileSync(join(output, `results-${kind}-${method}-scale-${scaleText}${schemeSuffix}.json`), JSON.stringify(results, null, 2));
  }
}
finally {
  await stopSession(session);
  writeFileSync(join(output, `results-${kind}-${method}-scale-${scaleText}${schemeSuffix}.json`), JSON.stringify(results, null, 2));
}
