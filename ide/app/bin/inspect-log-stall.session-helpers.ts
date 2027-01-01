/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// session helpers for inspect-log-stall.
import { nextSocketData } from './socket-data.ts';
import { join } from 'node:path';
import {
  mkdir,
  readFile,
  writeFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import { spawnProcess } from './async-child-process.ts';
import { createConnection } from 'node:net';
import { once } from 'node:events';
import { createHash } from 'node:crypto';
import {
  artifact,
  origin,
  cache,
  VALUE_10_000
} from './inspect-log-stall.setup.ts';
import type { Variant } from './inspect-log-stall.build-and-variants.ts';
/**
 region session
 */
export const project: string = join(
  artifact,
  'project'
);
(await mkdir(project));
/**
 The file value.
 */
export const file: string = join(
  project,
  'view.txt'
);
(await writeFile(
  file,
  `${Array.from(
    { length: 400 },
    function _Callback(
    _,
    index
  ) { return `line ${  index
     } of a file whose caret moves while the log is not read`; }
  )
    .join('\n')
     }\n`
));
/**
 The font config value.
 */
export const fontConfig: string = join(
  artifact,
  'fonts.conf'
);
(await writeFile(
  fontConfig,
  '<fontconfig><dir>/usr/share/fonts</dir><cachedir prefix="xdg">fontconfig</cachedir></fontconfig>'
));
for (const name of [
  'config',
  'cache',
  'data'
]) (await mkdir(join(
  artifact,
  name
)));
/**
 Sentinel returned when neither known runtime directory exists.
 A unique symbol; callers narrow with `=== NO_RUNTIME`.
 */
export const NO_RUNTIME: unique symbol = Symbol('ide-app.inspect-log-stall.no-runtime');
/**
 The runtime candidates.
 */
const runtimeCandidates: (string | typeof NO_RUNTIME)[] = await Promise.all([
  join(
    origin,
    'target/debug/runtime'
  ),
  join(
    cache,
    'debug/runtime'
  )
].map(async function existingPath(path) {
  return (await pathExists(path)) ? path : NO_RUNTIME;
}));
/**
 The runtime value.
 */
export const runtime: string | typeof NO_RUNTIME = runtimeCandidates.find(function firstPresent(path) {
  return path !== NO_RUNTIME;
}) ?? NO_RUNTIME;
/**
 The private font cache is built once before the first session; otherwise the first window waits for it
 (38 s once at a load average of 90) and the two variants would start under different conditions.
 */
const fontWarmup = (await spawnProcess({
  program: 'fc-list',
  args: [],
  options: {
    env: {
      ...process.env,
      FONTCONFIG_FILE: fontConfig,
      XDG_CACHE_HOME: join(
        artifact,
        'cache'
      )
    },
    stdio: [
      'ignore',
      'ignore',
      'pipe'
    ],
    encoding: 'utf8'
  }
}));
if (fontWarmup.status !== 0) throw new Error(`fc-list failed while building the private font cache: ${  fontWarmup.stderr}`);
/**
 One control command with a bound: the compositor answers whatever the hosted IDE does, so an answer that does not
 come in 10 s is a failure of the compositor, not a stall of the IDE.
 
 @returns The control result.

 @internal
 */
export async function control({
  socketPath,
  line
}: {
  readonly socketPath: string;
  readonly line: string
}): Promise<string> {
  /**
   The socket value.
   */
  const socket = createConnection(socketPath);
  /**
   The bound value.
   */
  const bound = { signal: AbortSignal.timeout(VALUE_10_000) };
  {
    /**
     The  finally cleanup value.
     */
    using _finallyCleanup = {
      [Symbol.dispose](): void {

        socket.destroy();
  
      }
    };

    await once(
      socket,
      'connect',
      bound
    );
    socket.write(`${line  }\n`);
    /**
     The anonymous value.
     */
    const response = await nextSocketData({
      socket,
      bound
    });
    return String(response)
      .trim();
  
  }
}
/**
 The picture the compositor shows now, as a hash of the PNG it composited. Every call writes the same file.
 
 @returns The pictureHash result.

 @internal
 */
export async function pictureHash({
  socketPath,
  path
}: {
  readonly socketPath: string;
  readonly path: string
}): Promise<string> {
  /**
   The response value.
   */
  const response = await control({
    socketPath,
    line: `screenshot ${  path}`
  });
  if (!response.startsWith('ok')) throw new Error(`screenshot was refused: ${  response}`);
  return createHash('sha256')
    .update((await readFile(path)))
    .digest('hex');
}

/**
 Sentinel returned when fewer than two edges exist, so there is no gap.
 A unique symbol; callers narrow with `=== NO_GAP`.
 */
export const NO_GAP: unique symbol = Symbol('fewer than two edges, so no gap');
/**
 The longest distance between two neighbouring edges, or NO_GAP when there are fewer than two.
 
 @param edges - The edges argument.
 
 @returns The longestGap result.
 
 @internal
 */
export function longestGap(edges: readonly number[]): number | typeof NO_GAP {
  return edges.length > 1 ? Math.max(...edges.slice(1)
    .map(function mapAt(
      at,
      index
    ) { return at - (edges[index] ?? at); })) : NO_GAP;
}

/**
 Record the session measurements on the variant.
 
 @param variant - The variant being finished.
 
 @param keys - The key counts.
 
 @param probes - The probe timings.
 
 @param changes - The file changes.
 
 @param measuredFrom - The first measured point.
 
 @param measuredTo - The last measured point.
 
 @returns The same variant, now carrying the measurements.

 @internal
 */
export function finishSession({
  variant,
  keys,
  probes,
  changes,
  measuredFrom,
  measuredTo
}: {
  readonly variant: Variant;
  readonly keys: number;
  readonly probes: readonly (readonly [
    number,
    string
  ])[];
  readonly changes: readonly number[];
  readonly measuredFrom?: number;
  readonly measuredTo?: number;
}): Variant {
  /**
   The edges of the picture-stillness intervals.
   */
  const stillEdges = (measuredFrom === undefined) || (measuredTo === undefined) ? [] : [
    0,
    ...changes,
    measuredTo - measuredFrom
  ];
  /**
   The longest still gap.
   */
  const stillGap = longestGap(stillEdges);
  Object.assign(
    variant,
    {
      keys,
      photographs: probes.length,
      pictureChanges: changes.length,
      ...(stillGap === NO_GAP ? {} : { longestStillMs: stillGap }),
    }
  );
  return variant;
}
