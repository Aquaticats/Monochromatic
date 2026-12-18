// setup for inspect-idle-cost.
import { containerBounds } from './container-bounds.ts';
import {
  join,
  relative,
  sep
} from 'node:path';
import { homedir } from 'node:os';
import {
  copyFile,
  cp,
  mkdir,
  mkdtemp,
  readFile,
  realpath,
  stat,
  statfs,
  writeFile
} from 'node:fs/promises';
import { demandCurrentCompositor } from './nested-compositor.ts';
import { pathExists } from './async-file-system.ts';
import { bringWhatTheBuildEmbeds } from './bring-what-the-build-embeds.ts';
import {
  NO_SAFETY_SWEEP,
  safetySweepDeclaration
} from './refresh-policy-sweep.ts';
import { spawnProcess } from './async-child-process.ts';
/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_200 value used by this script.
 */
export const VALUE_200 = 200;
/**
 The VALUE_3 value used by this script.
 */
export const VALUE_3 = 3;
/**
 The VALUE_64 value used by this script.
 */
const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
const BYTES_PER_KIBIBYTE = 1_024;
/**
 The VALUE_8 value used by this script.
 */
export const VALUE_8 = 8;
/**
 The VALUE_40 value used by this script.
 */
export const VALUE_40 = 40;
/**
 The VALUE_11 value used by this script.
 */
export const VALUE_11 = 11;
/**
 The VALUE_12 value used by this script.
 */
export const VALUE_12 = 12;
/**
 The VALUE_23 value used by this script.
 */
export const VALUE_23 = 23;
/**
 The VALUE_6 value used by this script.
 */
export const VALUE_6 = 6;
/**
 The VALUE_9 value used by this script.
 */
export const VALUE_9 = 9;
/**
 The VALUE_500 value used by this script.
 */
export const VALUE_500 = 500;
/**
 The VALUE_120_000 value used by this script.
 */
export const VALUE_120_000 = 120_000;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
export const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_5_000 value used by this script.
 */
export const VALUE_5_000 = 5_000;
/**
 The VALUE_5 value used by this script.
 */
export const VALUE_5 = 5;

/**
 The bound of every container this script starts: the shared computed share of the host, or the caller's IDE_CONTAINER_* values.
 */
const containerLimits = containerBounds();

/**
 The private root value.
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
if (((process.env
  .usage_cache
  === undefined) || (process.env
    .usage_cache
    === ''))) throw new Error('Provide the disposable Cargo target-cache directory');
/**
 The cache value.
 */
export const cache: string = (await realpath(process.env
  .usage_cache));
if ((!cache.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(cache))
  .isDirectory())) throw new Error(`Target cache must be a disposable directory below ${  privateRoot}`);
/**
 The cargo home value.
 */
const cargoHomeOption = process.env
  .usage_cargo;
/**
 The cargo home value.
 */
const cargoHome = ((cargoHomeOption !== undefined) && (cargoHomeOption !== ''))
  ? (await realpath(cargoHomeOption))
  : 'ide-cargo';
if ((cargoHome !== 'ide-cargo') && ((!cargoHome.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(cargoHome))
  .isDirectory()))) throw new Error(`Cargo home copy must be a disposable directory below ${  privateRoot}`);
/**
 The profile value.
 */
export const profile: string = process.env
  .usage_profile
  ?? 'debug';
if ((profile !== 'debug') && (profile !== 'release')) throw new Error('profile must be debug or release');
/**
 The positive function.

 @returns The positive result.
 */
function positive({
  name,
  fallback
}: {
  readonly name: string;
  readonly fallback: string
}): number {
  /**
   The value value.
   */
  const value = Number(process.env[`usage_${  name}`] ?? fallback);
  if ((!Number.isInteger(value)) || (value < 1)) throw new Error(`${name  } must be a positive integer`);
  return value;
}
/**
 The compare value.
 */
const compare = positive({
  name: 'compare',
  fallback: '10'
});
/**
 The seconds value.
 */
export const seconds: number = positive({
  name: 'seconds',
  fallback: '60'
});
/**
 The runs value.
 */
export const runs: number = positive({
  name: 'runs',
  fallback: '3'
});
/**
 The folder counts value.
 */
export const folderCounts: number[] = (process.env
  .usage_folders
  ?? '1,12,100').split(',')
  .map(Number);
if (folderCounts.some(function someCount(count) {
  return (!Number.isInteger(count)) || (count < 1)
    || (count > VALUE_200);
})) throw new Error('folders must be whole numbers from 1 to 200');

/**
 The IDE writes its log from a writer thread, but a log on a busy disk still delays the records this
 measurement times. The live log therefore goes to memory-backed storage and is copied to the artifact after.
 */
const TMPFS_MAGIC = 0x01_02_19_94;
/**
 The live root value.
 */
const requestedLiveRoot = process.env
  .XDG_RUNTIME_DIR;
if (((requestedLiveRoot === undefined) || (requestedLiveRoot === '')) || (((await stat(requestedLiveRoot)).mode & PRIVATE_GROUP_OTHER_BITS) !== 0)
  || ((await statfs(requestedLiveRoot)).type !== TMPFS_MAGIC)) throw new Error('XDG_RUNTIME_DIR must name a private memory-backed directory for the live session logs');
/**
 The validated memory-backed runtime directory.
 */
export const liveRoot: string = requestedLiveRoot;

/**
 The origin value.
 */
export const origin: string = process.cwd();
await demandCurrentCompositor();
/**
 The artifact value.
 */
export const artifact: string = (await mkdtemp(join(
  privateRoot,
  'ide-idle-cost-'
)));
// build.rs embeds target/crate-licenses.json, which the notices task writes; the disposable target directory needs its copy.
if (!(await pathExists(join(
  cache,
  'crate-licenses.json'
)))) (await copyFile(
  join(
    origin,
    'target/crate-licenses.json'
  ),
  join(
    cache,
    'crate-licenses.json'
  )
));
/**
 The source value.
 */
const source = join(
  artifact,
  'package'
);
(await cp(
  origin,
  source,
  {
    recursive: true,
    filter: function filterPath(path) { return ![
      'target',
      '.git',
      'node_modules'
    ].includes(relative(
      origin,
      path
    )
      .split(sep)[0]
      ?? ''); }
  }
));
(await mkdir(
  join(
    source,
    'target'
  ),
  { recursive: true }
));
await bringWhatTheBuildEmbeds({
  origin,
  cache,
  profile
});
console.log(`IDLE_COST_ARTIFACT=${  artifact
   } profile=${
   profile}`);

/**
 Build the shipped interval first, then the comparison interval from the same copy.
 */
const policyPath = join(
  source,
  'src/refresh_policy.rs'
);
/**
 The policy value.
 */
const policy = (await readFile(
  policyPath,
  'utf8'
));
/**
 The shipped value.
 */
const shipped = safetySweepDeclaration(policy);
if (shipped === NO_SAFETY_SWEEP) throw new Error(`Cannot find the SAFETY_SWEEP constant in ${  policyPath}`);
if (seconds < (VALUE_3
  * Math.max(
    shipped.seconds,
    compare
  ))) throw new Error('seconds must cover at least three safety sweeps of the slower build');
/**
 The build function.

 @param label - The label argument.

 @returns The build result.
 */
async function build(label: string): Promise< string > {
  /**
   The result value.
   */
  const result = (await spawnProcess({
    program: 'podman',
    args: [
      'run',
      '--rm',
      '--network=none',
      ...containerLimits.limitArguments,
      '--security-opt',
      'label=disable',
      '--volume',
      `${source  }:/work`,
      '--volume',
      `${cache  }:/work/target`,
      '--volume',
      `${cargoHome  }:/cargo`,
      '--workdir',
      '/work',
      ...containerLimits.environmentArguments,
      '--env',
      'SLINT_EMIT_DEBUG_INFO=1',
      'localhost/monochromatic/ide',
      'cargo',
      'build',
      '--offline',
      ...(profile === 'release' ? ['--release'] : []),
    ],
    options: {
      encoding: 'utf8',
      maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  }));
  (await writeFile(
    join(
      artifact,
      `build-${  label
       }.log`
    ),
    (result.stdout ?? '') + (result.stderr ?? '')
  ));
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`Build ${  label
     } failed; inspect ${
     artifact}`);
  /**
   The binary value.
   */
  const binary = join(
    artifact,
    `ide-sweep-${  label}`
  );
  (await copyFile(
    join(
      cache,
      profile,
      'monochromatic-ide'
    ),
    binary
  ));
  return binary;
}
/**
 One build of the IDE with the sweep interval it was compiled with.
 */
export type Variant = {
  readonly sweep: number;
  readonly binary: string
};
/**
 The shipped text value.
 */
const shippedText = String(shipped.seconds);
/**
 The shipped variant value.
 */
const shippedVariant: Variant = {
  sweep: shipped.seconds,
  binary: (await build(`${shippedText  }s`))
};
/**
 The variants value.
 */
export const variants: Variant[] = [shippedVariant];
if (compare !== shippedVariant.sweep) {
  (await writeFile(
    policyPath,
    policy.replace(
      shipped.text,
      `pub const SAFETY_SWEEP: Duration = Duration::from_secs(${  compare
       });`
    )
  ));
  variants.push({
    sweep: compare,
    binary: (await build(`${compare  }s`))
  });
  (await writeFile(
    policyPath,
    policy
  ));
}
