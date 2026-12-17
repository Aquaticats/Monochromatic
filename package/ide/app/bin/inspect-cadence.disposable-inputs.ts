/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// disposable inputs for inspect-cadence.
import {
  join,
  resolve,
  sep
} from 'node:path';
import { homedir } from 'node:os';
import {
  mkdir,
  mkdtemp,
  realpath,
  stat,
  writeFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import { demandCurrentCompositor } from './nested-compositor.ts';
import {
  profile,
  PRIVATE_GROUP_OTHER_BITS
} from './inspect-cadence.arguments.ts';
/**
 region disposable inputs
 As inspect:native: language servers run confined and cannot write into the project, and a directory below the
 agent scratch root is required so that a session never points real servers at a real project.
 */
const disposableRoot = join(
  homedir(),
  'temp',
  'agent'
);
(await mkdir(
  disposableRoot,
  { recursive: true }
));
if ((process.env
  .usage_project
  === undefined) || (process.env
    .usage_project
    === '')
  || (process.env
    .usage_file
    === undefined)
  || (process.env
    .usage_file
    === '')) throw new Error('Name the project directory and the file in it');
/**
 The project value.
 */
export const project: string = (await realpath(process.env
  .usage_project));
if (!project.startsWith((await realpath(disposableRoot)) + sep)) throw new Error(`The project must be a disposable directory below ${  disposableRoot}`);
/**
 The source file value.
 */
export const sourceFile: string = (await realpath(resolve(
  project,
  process.env
    .usage_file
)));
if (!sourceFile.startsWith(project + sep)) throw new Error('The file must be inside the project');
/**
 The binary value.
 */
export const binary: string = resolve(
  'target',
  profile,
  'monochromatic-ide'
);
if (!(await pathExists(binary))) throw new Error(`Missing ${  binary
   }; the inspect:cadence task builds it`);
await demandCurrentCompositor();
/**
 The private root value.
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
(await mkdir(
  privateRoot,
  {
    recursive: true,
    mode: 0o700
  }
));
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
/**
 The artifact value.
 */
export const artifact: string = (await mkdtemp(join(
  privateRoot,
  'ide-cadence-'
)));
for (const name of [
  'config',
  'cache',
  'data'
]) (await mkdir(join(
  artifact,
  name
)));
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
/**
 The socket value.
 */
export const socket: string = join(
  artifact,
  'nws.sock'
);
/**
 The frames directory value.
 */
export const framesDirectory: string = join(
  artifact,
  'frames'
);
// endregion
