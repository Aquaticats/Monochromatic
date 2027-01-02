#!/usr/bin/env node
/**
 Records the baseline and startup profiles on a connected, unfolded Android device that already holds an indexed music
 library, maps the method trace through R8's `mapping.txt`, and writes the app's `baselineProfiles` files.

 The method names come from `am start-activity --start-profiler` and `am profile start`; `retrace --verbose` maps
 each recorded method back to the original class, method and descriptor R8 renamed, so the source profile names
 the code a start and the first fling of each list ran.

 @example
 ```bash
 pants --no-pantsd export-codegen //package/music-player/android-app:profile
 ```
 */

import { execFileSync, spawnSync, } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync, } from 'node:fs';
import { join, } from 'node:path';

/** Package root, from this script's bin folder. */
const PACKAGE_ROOT = join(import.meta.dirname, '..',);

/** Application id of the release app. */
const APP_ID = 'dev.monochromatic.musicplayer';

/** Trace output path inside the guest for a named recording. */
const guestTrace = (name: string,): string => `/data/local/tmp/musicplayer-profile-${name}.hrf`;

/** Host folder holding the baseline profile source files. */
const PROFILE_DIRECTORY = join(PACKAGE_ROOT, 'app/src/main/baselineProfiles',);

/** Path to the release mapping file Gradle writes. */
const MAPPING_FILE = join(PACKAGE_ROOT, 'app/build/outputs/mapping/release/mapping.txt',);

/** Path to the release APK for an ABI. */
const releaseApk = (abi: string,): string => join(PACKAGE_ROOT, `app/build/outputs/apk/release/app-${abi}-release.apk`,);

/** Host folder holding the pulled traces and retrace's probe file. */
const traceDirectory = (): string => {
  const directory = process.env.MUSICPLAYER_PROFILE_TRACE_DIR ?? join(PACKAGE_ROOT, 'app/build/profile-traces',);
  mkdirSync(directory, { recursive: true, },);
  return directory;
};

/** Primitive Java type names and their JVM descriptors. */
const PRIMITIVE_DESCRIPTORS: Readonly<Record<string, string>> = {
  void: 'V',
  boolean: 'Z',
  byte: 'B',
  char: 'C',
  short: 'S',
  int: 'I',
  long: 'J',
  float: 'F',
  double: 'D',
};

/**
 JVM descriptor of a Java type name from a mapping or retrace line.

 @param type - Java type name, such as `java.lang.String` or `int[]`
 @returns JVM descriptor

 @example
 ```ts
 descriptorOf('java.lang.String'); // 'Ljava/lang/String;'
 ```
 */
function descriptorOf(type: string,): string {
  const trimmed = type.trim();
  if (trimmed.endsWith('[]',)) return `[${descriptorOf(trimmed.slice(0, -2,),)}`;
  const primitive = PRIMITIVE_DESCRIPTORS[trimmed];
  if (primitive !== undefined) return primitive;
  return `L${trimmed.replaceAll('.', '/',)};`;
}

/** Resolves an executable under the provisioned Android SDK. */
function sdkExecutable(name: string,): string {
  const sdk = process.env.ANDROID_HOME ?? process.env.ANDROID_SDK_ROOT;
  if (sdk === undefined) {
    throw new Error('ANDROID_HOME is unset; run `pants --no-pantsd run //:chromapm.install` at the repository root.',);
  }
  if (name === 'adb') return join(sdk, 'platform-tools', 'adb',);
  const cmdlineTools = join(sdk, 'cmdline-tools',);
  const versions = readdirSync(cmdlineTools,).sort((left, right,) => left.localeCompare(right, undefined, { numeric: true, },),);
  const latest = versions.at(-1);
  if (latest === undefined) throw new Error(`No cmdline-tools under ${cmdlineTools}.`,);
  return join(cmdlineTools, latest, 'bin', name,);
}

/** Runs adb and returns its captured stdout. */
function adb(args: readonly string[],): string {
  const adbPath = sdkExecutable('adb',);
  const serial = process.env.ANDROID_SERIAL;
  const prefix = serial === undefined ? [] : ['-s', serial,];
  const result = spawnSync(adbPath, [...prefix, ...args,], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024, },);
  if (result.status !== 0) {
    throw new Error(`adb ${args.join(' ',)} failed (${String(result.status,)}): ${result.stderr}`,);
  }
  return result.stdout;
}

/** Runs adb shell with one command line. */
function shell(command: string,): string {
  return adb(['shell', command,],);
}

/** Sleeps between guest commands. */
async function pause(milliseconds: number,): Promise<void> {
  await new Promise<void>((resolve,) => {
    setTimeout(resolve, milliseconds,);
  },);
}

/** Option that records with the app's data as it is, for a library behind a chosen folder. */
const KEEP_APP_DATA = '--keep-app-data';

/** Reads the screen's size as the device is turned now, which is what the coordinates of a swipe count in. */
function screenSize(): { width: number; height: number; } {
  const output = shell('dumpsys window displays',);
  const match = /\bcur=(\d+)x(\d+)/u.exec(output,);
  if (match === null) throw new Error('`dumpsys window displays` names no current screen size.',);
  return { width: Number(match[1]), height: Number(match[2]), };
}

/** Swipes the finger slowly enough that Compose sees the scroll. */
async function swipe(x: number, y1: number, y2: number,): Promise<void> {
  shell(`input touchscreen swipe ${String(x,)} ${String(y1,)} ${String(x,)} ${String(y2,)} 1000`,);
  await pause(400,);
}

/**
 Time between two looks of Android's recorder at what the app runs.
 At 500 microseconds the recorder stopped the app for good while Search built its rows,
 in every recording of it on a Samsung Galaxy Tab S4 on 2027-01-02;
 at this interval the same input was recorded whole.
 */
const SAMPLING_MICROSECONDS = 1000;

/** Starts a named profile recording on the running app. */
async function startRecording(name: string,): Promise<void> {
  shell(`am profile start --sampling ${String(SAMPLING_MICROSECONDS,)} ${APP_ID} ${guestTrace(name,)}`,);
  await pause(500,);
}

/**
 Longest wait for Android to finish writing one trace.
 The traces of a start and of two lists were written whole within three seconds
 on a Samsung Galaxy Tab S4 on 2027-01-02.
 A trace that is still empty after this wait belongs to a recorder that hangs,
 and the error says so.
 */
const TRACE_WRITTEN_DEADLINE_MILLISECONDS = 60_000;

/** Waits until Android has written a trace whole: the file holds something and has stopped growing. */
async function waitUntilWritten(name: string,): Promise<void> {
  const deadline = Date.now() + TRACE_WRITTEN_DEADLINE_MILLISECONDS;
  let sizeBefore = 0;
  while (Date.now() < deadline) {
    await pause(1000,);
    const size = Number(shell(`stat -c %s ${guestTrace(name,)}`,).trim(),);
    if (size > 0 && size === sizeBefore) return;
    sizeBefore = size;
  }
  throw new Error(`Android did not finish writing the ${name} trace; its last size was ${String(sizeBefore,)} bytes.`,);
}

/** Stops the running recording, waits for the file, and copies it back. */
async function stopRecording(name: string,): Promise<string> {
  shell(`am profile stop ${APP_ID}`,);
  await waitUntilWritten(name,);
  const hostPath = join(traceDirectory(), `${name}.hrf`,);
  const serial = process.env.ANDROID_SERIAL;
  const pullArgs = serial === undefined
    ? ['pull', guestTrace(name,), hostPath,]
    : ['-s', serial, 'pull', guestTrace(name,), hostPath,];
  const result = spawnSync(sdkExecutable('adb',), pullArgs, { encoding: 'utf8', },);
  if (result.status !== 0) throw new Error(`adb pull of the ${name} trace failed: ${result.stderr}`,);
  return readFileSync(hostPath, 'utf8',);
}

/** Finds the bounds of an accessibility node with a content description. */
function nodeCenter(contentDescription: string,): { x: number; y: number; } {
  const xml = shell('uiautomator dump /data/local/tmp/musicplayer-ui.xml >/dev/null 2>&1; cat /data/local/tmp/musicplayer-ui.xml',);
  const pattern = new RegExp(`content-desc="${contentDescription}"[^>]*bounds="\\[(\\d+),(\\d+)\\]\\[(\\d+),(\\d+)\\]"`, 'u',);
  const match = pattern.exec(xml,);
  if (match === null) throw new Error(`No accessibility node with content description ${contentDescription}.`,);
  return {
    x: Math.round((Number(match[1],) + Number(match[3],)) / 2,),
    y: Math.round((Number(match[2],) + Number(match[4],)) / 2,),
  };
}

/** Records the traces for one start and one fling of the folder list, the song list and Search. */
async function recordTraces(): Promise<{ startup: string; folders: string; songs: string; search: string; }> {
  const abi = shell('getprop ro.product.cpu.abi',).trim();
  const apk = releaseApk(abi,);
  if (!existsSync(apk,)) throw new Error(`Missing release APK ${apk}; run the build:release task first.`,);
  adb(['install', '-r', apk,],);
  // An app that reads its library through a chosen folder loses that choice with its data.
  if (!process.argv.includes(KEEP_APP_DATA,)) shell(`pm clear ${APP_ID}`,);
  shell(`pm grant ${APP_ID} android.permission.READ_MEDIA_AUDIO`,);
  shell(`pm grant ${APP_ID} android.permission.POST_NOTIFICATIONS`,);
  shell(`am force-stop ${APP_ID}`,);
  const { width, height, } = screenSize();
  shell(`am start-activity --start-profiler ${guestTrace('startup',)} --sampling ${String(SAMPLING_MICROSECONDS,)} -n ${APP_ID}/.MainActivity`,);
  await pause(5000,);
  const startup = await stopRecording('startup',);
  await startRecording('folders',);
  for (let index = 0; index < 3; index += 1) await swipe(Math.round(width * 0.24,), Math.round(height * 0.54,), Math.round(height * 0.16,),);
  for (let index = 0; index < 2; index += 1) await swipe(Math.round(width * 0.24,), Math.round(height * 0.16,), Math.round(height * 0.54,),);
  const folders = await stopRecording('folders',);
  await startRecording('songs',);
  for (let index = 0; index < 3; index += 1) await swipe(Math.round(width * 0.75,), Math.round(height * 0.79,), Math.round(height * 0.23,),);
  for (let index = 0; index < 2; index += 1) await swipe(Math.round(width * 0.75,), Math.round(height * 0.23,), Math.round(height * 0.79,),);
  const songs = await stopRecording('songs',);
  await startRecording('search',);
  const searchButton = nodeCenter('Search music',);
  shell(`input tap ${String(searchButton.x,)} ${String(searchButton.y,)}`,);
  await pause(1000,);
  const field = nodeCenter('Search music',);
  shell(`input tap ${String(field.x,)} ${String(field.y,)}`,);
  await pause(1000,);
  shell('input text a',);
  await pause(3000,);
  for (let index = 0; index < 3; index += 1) await swipe(Math.round(width * 0.77,), Math.round(height * 0.60,), Math.round(height * 0.23,),);
  for (let index = 0; index < 2; index += 1) await swipe(Math.round(width * 0.77,), Math.round(height * 0.23,), Math.round(height * 0.60,),);
  const search = await stopRecording('search',);
  return { startup, folders, songs, search, };
}

/** Changes every `Lold;` type in an obfuscated descriptor back to its original class name. */
function originalDescriptor(descriptor: string, obfuscatedToOriginal: ReadonlyMap<string, string>,): string {
  return descriptor.replace(/L([^;]+);/gu, (_all, cls: string,) => {
    const dotted = cls.replaceAll('/', '.',);
    const original = obfuscatedToOriginal.get(dotted,) ?? dotted;
    return `L${original.replaceAll('.', '/',)};`;
  },);
}

/** Converts an original descriptor to the obfuscated class names R8's dex uses. */
function obfuscatedDescriptor(descriptor: string, originalToObfuscated: ReadonlyMap<string, string>,): string {
  return descriptor.replace(/L([^;]+);/gu, (_all, cls: string,) => {
    const dotted = cls.replaceAll('/', '.',);
    const obfuscated = originalToObfuscated.get(dotted,) ?? dotted;
    return `L${obfuscated.replaceAll('.', '/',)};`;
  },);
}

/** Mapping tables for mapping a trace through R8's mapping file. */
type MappingIndex = {
  readonly obfuscatedToOriginal: ReadonlyMap<string, string>;
  readonly originalClassNames: ReadonlySet<string>;
  readonly starts: ReadonlyMap<string, number>;
  readonly anyStarts: ReadonlyMap<string, number>;
};

/**
 Reads the mapping and indexes a minified line number for every obfuscated method and signature.

 @param mapping - text of `mapping.txt`
 @returns class maps and minified line starts

 @example
 ```ts
 const index = indexMapping(mappingText);
 ```
 */
function indexMapping(mapping: string,): MappingIndex {
  const obfuscatedToOriginal = new Map<string, string>();
  const originalToObfuscated = new Map<string, string>();
  const originalClassNames = new Set<string>();
  const lines = mapping.split('\n',);
  let currentOriginal = '';
  let currentObfuscated = '';
  for (const line of lines) {
    if (line === '' || line.startsWith('#',) || line.startsWith(' ',)) continue;
    const match = /^(\S+) -> (\S+):$/u.exec(line,);
    if (match === null) continue;
    currentOriginal = match[1]!;
    currentObfuscated = match[2]!;
    obfuscatedToOriginal.set(currentObfuscated, currentOriginal,);
    originalToObfuscated.set(currentOriginal, currentObfuscated,);
    originalClassNames.add(currentOriginal,);
  }
  const starts = new Map<string, number>();
  const anyStarts = new Map<string, number>();
  let pending: { base: string; minStart: number; converted: string; original: string; residual: string | null; } | null = null;
  const flush = (): void => {
    if (pending === null) return;
    if (!anyStarts.has(pending.base,)) anyStarts.set(pending.base, pending.minStart,);
    for (const key of [
      pending.residual === null ? null : `${pending.base}|${pending.residual}`,
      `${pending.base}|${pending.converted}`,
      `${pending.base}|${pending.original}`,
    ]) {
      if (key !== null && !starts.has(key,)) starts.set(key, pending.minStart,);
    }
    pending = null;
  };
  currentOriginal = '';
  currentObfuscated = '';
  for (const raw of lines) {
    if (raw === '') continue;
    const trimmed = raw.trim();
    if (trimmed.startsWith('#',)) {
      if (pending !== null) {
        const match = /"id":"com\.android\.tools\.r8\.residualsignature","signature":"([^"]+)"/u.exec(trimmed,);
        if (match !== null) pending.residual = match[1]!;
      }
      continue;
    }
    if (!raw.startsWith(' ',)) {
      flush();
      const match = /^(\S+) -> (\S+):$/u.exec(raw,);
      if (match !== null) {
        currentOriginal = match[1]!;
        currentObfuscated = match[2]!;
      }
      continue;
    }
    const arrow = trimmed.lastIndexOf(' -> ',);
    if (arrow < 0) continue;
    const leftFull = trimmed.slice(0, arrow,);
    const obfuscatedName = trimmed.slice(arrow + 4,);
    const range = /^(\d+):(\d+):/u.exec(leftFull,);
    if (range === null) continue;
    const minStart = Number(range[1],);
    const left = leftFull.slice(range[0].length,);
    const paren = left.indexOf('(',);
    if (paren < 0) continue;
    const close = left.indexOf(')', paren,);
    if (close < 0) continue;
    const before = left.slice(0, paren,);
    const space = before.indexOf(' ',);
    if (space < 0) continue;
    const returnType = before.slice(0, space,);
    const token = before.slice(space + 1,);
    const argsRaw = left.slice(paren + 1, close,);
    const args = argsRaw === '' ? [] : argsRaw.split(',',);
    const types = [returnType, ...args,];
    const fullyQualified = types.every((type,) => {
      const base = type.endsWith('[]',) ? type.slice(0, -2,) : type;
      return base in PRIMITIVE_DESCRIPTORS || base.includes('.',);
    });
    const original = fullyQualified ? `(${args.map(descriptorOf,).join('')})${descriptorOf(returnType,)}` : '';
    const converted = original === '' ? '' : obfuscatedDescriptor(original, originalToObfuscated,);
    const lastDot = token.lastIndexOf('.',);
    if (lastDot >= 0) originalClassNames.add(token.slice(0, lastDot,),);
    const same = pending !== null && pending.base === `${currentObfuscated}|${obfuscatedName}`
      && pending.minStart === minStart && pending.original === original;
    if (same) continue;
    flush();
    pending = { base: `${currentObfuscated}|${obfuscatedName}`, minStart, converted, original, residual: null, };
  }
  flush();
  return { obfuscatedToOriginal, originalClassNames, starts, anyStarts, };
}

/** One method record from an ART method trace table. */
type TraceMethod = { readonly obfuscatedClass: string; readonly name: string; readonly descriptor: string; };

/** Reads the unique method records of the trace's `*methods` table, keeping those in R8's mapping. */
function traceMethods(trace: string, obfuscatedToOriginal: ReadonlyMap<string, string>,): TraceMethod[] {
  const start = trace.indexOf('*methods\n',);
  if (start < 0) throw new Error('The trace holds no *methods table.',);
  const methods: TraceMethod[] = [];
  const seen = new Set<string>();
  for (const line of trace.slice(start + '*methods\n'.length,).split('\n',)) {
    if (!line.startsWith('0x',)) continue;
    const parts = line.split('\t',);
    if (parts.length < 4) continue;
    const obfuscatedClass = parts[1]!;
    const name = parts[2]!;
    const descriptor = parts[3]!;
    if (!obfuscatedToOriginal.has(obfuscatedClass,)) continue;
    const key = `${obfuscatedClass}|${name}|${descriptor}`;
    if (seen.has(key,)) continue;
    seen.add(key,);
    methods.push({ obfuscatedClass, name, descriptor, },);
  }
  return methods;
}

/**
 Maps one recorded method trace to source-profile rules.

 @param trace - ART method trace text
 @param mapping - R8 `mapping.txt` text
 @param retracePath - absolute path of the SDK's `retrace` program
 @returns sorted profile rules with `HSP` flags

 @example
 ```ts
 traceToProfileRules(traceText, mappingText, retracePath);
 ```
 */
function traceToProfileRules(trace: string, mappingPath: string, retracePath: string,): string[] {
  const mapping = readFileSync(mappingPath, 'utf8',);
  const index = indexMapping(mapping,);
  const probeLines: string[] = [];
  for (const method of traceMethods(trace, index.obfuscatedToOriginal,)) {
    const key = `${method.obfuscatedClass}|${method.name}|${method.descriptor}`;
    const start = index.starts.get(key,)
      ?? index.starts.get(`${method.obfuscatedClass}|${method.name}|${originalDescriptor(method.descriptor, index.obfuscatedToOriginal,)}`,)
      ?? index.anyStarts.get(`${method.obfuscatedClass}|${method.name}`,);
    if (start === undefined) continue;
    probeLines.push(`\tat ${method.obfuscatedClass}.${method.name}(Unknown Source:${String(start,)})`,);
  }
  const probePath = join(traceDirectory(), 'probe.txt',);
  writeFileSync(probePath, `${probeLines.join('\n',)}\n`,);
  const output = execFileSync(retracePath, ['--verbose', mappingPath, probePath,], {
    encoding: 'utf8',
    maxBuffer: 64 * 1024 * 1024,
  },);
  const rules = new Set<string>();
  for (const line of output.split('\n',)) {
    if (!line.startsWith('\tat ',) || line.includes('(Unknown Source:',)) continue;
    const body = line.slice('\tat '.length,);
    const open = body.indexOf('(',);
    const close = body.indexOf(')', open,);
    if (open < 0 || close < 0 || !body.slice(close + 1,).startsWith('(',)) continue;
    const before = body.slice(0, open,);
    const lastSpace = before.lastIndexOf(' ',);
    if (lastSpace < 0) continue;
    const left = before.slice(0, lastSpace,);
    const methodName = before.slice(lastSpace + 1,);
    let matchedClass = '';
    for (const candidate of index.originalClassNames) {
      if (candidate.length > matchedClass.length && left.startsWith(`${candidate}.`,)) matchedClass = candidate;
    }
    if (matchedClass === '') continue;
    const returnType = left.slice(matchedClass.length + 1,);
    const argsRaw = body.slice(open + 1, close,);
    const args = argsRaw === '' ? [] : argsRaw.split(',',);
    const descriptor = `(${args.map(descriptorOf,).join('')})${descriptorOf(returnType,)}`;
    rules.add(`HSPL${matchedClass.replaceAll('.', '/',)};->${methodName}${descriptor}`,);
  }
  return [...rules].sort();
}

/** Reads a profile file's existing rules, or none when it is missing. */
function existingRules(path: string,): string[] {
  if (!existsSync(path,)) return [];
  return readFileSync(path, 'utf8',).split('\n',).filter((line,) => line !== '',);
}

/** Writes one sorted profile file, keeping every rule the file already held. */
function writeProfile(path: string, existing: readonly string[], added: readonly string[],): number {
  const merged = new Set([...existing, ...added,],);
  const sorted = [...merged].sort();
  writeFileSync(path, `${sorted.join('\n',)}\n`,);
  return sorted.length;
}

/**
 Records both profiles and writes `baseline-prof.txt` and `startup-prof.txt`.

 @returns the number of rules written for each file
 */
export async function recordBaselineProfile(): Promise<{ baseline: number; startup: number; }> {
  const traces = await recordTraces();
  const retracePath = sdkExecutable('retrace',);
  const startupAdded = traceToProfileRules(traces.startup, MAPPING_FILE, retracePath,);
  const baselineAdded = [
    ...startupAdded,
    ...traceToProfileRules(traces.folders, MAPPING_FILE, retracePath,),
    ...traceToProfileRules(traces.songs, MAPPING_FILE, retracePath,),
    ...traceToProfileRules(traces.search, MAPPING_FILE, retracePath,),
  ];
  const baselinePath = join(PROFILE_DIRECTORY, 'baseline-prof.txt',);
  const startupPath = join(PROFILE_DIRECTORY, 'startup-prof.txt',);
  const baseline = writeProfile(baselinePath, existingRules(baselinePath,), baselineAdded,);
  const startup = writeProfile(startupPath, existingRules(startupPath,), startupAdded,);
  return { baseline, startup, };
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const counts = await recordBaselineProfile();
  console.log(`wrote ${String(counts.baseline,)} baseline rules and ${String(counts.startup,)} startup rules`,);
}
