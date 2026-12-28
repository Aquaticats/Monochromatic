#!/usr/bin/env node
/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
// Check that cargo-nextest reads this package's .config/nextest.toml inside the build container.
// What: three observations in the container with the shared bound.
// First, the shipped file holds a default profile with a termination timeout and the `config-probe` profile.
// Second, `--profile config-probe` is accepted with the file and refused when an empty directory hides `.config`;
// the package is its own workspace root, so this is the lookup the real tasks make.
// Third, a disposable crate with a copy of the file and a test that sleeps for a minute is killed by the probe
// profile within seconds, which is what the default profile's timeout does to a hung test.
// Why: a nextest.toml in a directory the runner does not read changes nothing and fails silently.
import { spawnProcess } from './async-child-process.ts';
import {
  chmod,
  copyFile,
  mkdir,
  mkdtemp,
  readFile,
  realpath,
  rm,
  stat,
  writeFile
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  join,
  resolve,
} from 'node:path';
import { pathDependencyVolumeArguments } from '../../../container-limit/core/src/crate-path-dependency-mounts.ts';
import { containerBounds } from './container-bounds.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The mode of the private agent scratch root.
 */
const PRIVATE_AGENT_SCRATCH_MODE = 0o700;
/**
 The VALUE_64 value used by this script.
 */
const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
const BYTES_PER_KIBIBYTE = 1_024;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_45 value used by this script.
 */
const VALUE_45 = 45;

/**
 The container limits value.
 */
const containerLimits = containerBounds();
console.log(containerLimits.summary);
/**
 The private root value.
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
await mkdir(
  privateRoot,
  {
    recursive: true,
    mode: PRIVATE_AGENT_SCRATCH_MODE,
  },
);
await chmod(
  privateRoot,
  PRIVATE_AGENT_SCRATCH_MODE,
);
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
/**
 The config value.
 */
const config = (await readFile(
  '.config/nextest.toml',
  'utf8'
));
if (!/^\[profile\.default\]\nslow-timeout = \{ period = "[0-9]+s", terminate-after = [0-9]+ \}$/um.test(config)) {
  throw new Error('.config/nextest.toml has no default profile with a slow-timeout that terminates');
}
if (!/^\[profile\.config-probe\]\nslow-timeout = \{ period = "2s", terminate-after = 1 \}$/um.test(config)) {
  throw new Error('.config/nextest.toml has no config-probe profile with a two second timeout');
}

/**
 The scratch value.
 */
const scratch = (await mkdtemp(join(
  privateRoot,
  'ide-nextest-config-'
)));

/**
 Runs one command in the bounded build container and times it.

 @param volumeArguments - complete `--volume` arguments to mount

 @param command - program and arguments that run in the container's `/work` directory

 @returns the exit status, the combined output, and the seconds the run took
 */
async function run({
  volumeArguments,
  command
}: {
  readonly volumeArguments: readonly string[];
  readonly command: readonly string[];
}): Promise<{
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
  readonly status: number | null;
  readonly output: string;
  readonly seconds: number
}> {
  /**
   The started value.
   */
  const started = Date.now();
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
      ...volumeArguments,
      '--volume',
      'ide-cargo:/cargo',
      '--workdir',
      '/work',
      ...containerLimits.environmentArguments,
      '--env',
      'SLINT_EMIT_DEBUG_INFO=1',
      '--env',
      'HELIX_RUNTIME=/work/target/debug/runtime',
      'localhost/monochromatic/ide',
      ...command,
    ],
    options: {
      encoding: 'utf8',
      maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  }));
  if (result.error) throw result.error;
  return {
    status: result.status,
    output: (result.stdout ?? '') + (result.stderr ?? ''),
    seconds: (Date.now() - started) / MILLISECONDS_PER_SECOND
  };
}
{
  /**
   The  finally cleanup value.
   */
  await using _finallyCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {

      (await rm(
        scratch,
        {
          recursive: true,
          force: true
        }
      ));

    }
  };

  /**
   The package directory value.
   */
  const packageDirectory = (await realpath(process.cwd()));
/**
   No test is named like this, so a run that finds the profile selects nothing and passes.
   */
  const selectNothing = [
    'cargo',
    'nextest',
    'run',
    '--no-default-features',
    '--lib',
    '--profile',
    'config-probe',
    '--no-tests=pass',
    '--filter-expr',
    'test(no_such_test_name_exists)'
  ];
  /**
   The with file value.
   */
  const withFile = (await run({
    volumeArguments: [
      '--volume',
      `${packageDirectory  }:/work`,
      ...pathDependencyVolumeArguments({
        crateFolder: packageDirectory,
        containerCrateFolder: '/work',
        repositoryRoot: resolve(
          packageDirectory,
          '../../..',
        ),
      }),
    ],
    command: selectNothing
  }));
  console.log(JSON.stringify({
    case: 'package with the file',
    status: withFile.status
  }));
  if (withFile.status !== 0) throw new Error(`nextest refused the config-probe profile although the file is present:\n${  withFile.output}`);
  /**
   The hidden value.
   */
  const hidden = join(
    scratch,
    'empty-config'
  );
  (await mkdir(hidden));
  /**
   The without file value.
   */
  const withoutFile = (await run({
    volumeArguments: [
      '--volume',
      `${packageDirectory  }:/work`,
      ...pathDependencyVolumeArguments({
        crateFolder: packageDirectory,
        containerCrateFolder: '/work',
        repositoryRoot: resolve(
          packageDirectory,
          '../../..',
        ),
      }),
      '--volume',
      `${hidden  }:/work/.config:ro`
    ],
    command: selectNothing
  }));
  console.log(JSON.stringify({
    case: 'package with .config hidden',
    status: withoutFile.status
  }));
  if ((withoutFile.status === 0) || (!withoutFile.output
    .includes('config-probe'))) {
    throw new Error(`nextest accepted the config-probe profile without the file, so the file is not what supplies it:\n${  withoutFile.output}`);
  }
/**
   A disposable crate, its own workspace root like the package, with the shipped file and a test that would run a minute.
   */
  const crate = join(
    scratch,
    'crate'
  );
  (await mkdir(
    join(
      crate,
      'src'
    ),
    { recursive: true }
  ));
  (await mkdir(join(
    crate,
    '.config'
  )));
  (await writeFile(
    join(
      crate,
      'Cargo.toml'
    ),
    '[package]\nname = "hang"\nversion = "0.0.0"\nedition = "2024"\n\n[workspace]\n'
  ));
  (await writeFile(
    join(
      crate,
      'src',
      'lib.rs'
    ),
    '#[test]\nfn hangs() {\n    std::thread::sleep(std::time::Duration::from_secs(60));\n}\n'
  ));
  (await copyFile(
    '.config/nextest.toml',
    join(
      crate,
      '.config',
      'nextest.toml'
    )
  ));
  /**
   The killed value.
   */
  const killed = (await run({
    volumeArguments: [
      '--volume',
      `${crate  }:/work`,
    ],
    command: [
      'cargo',
      'nextest',
      'run',
      '--offline',
      '--profile',
      'config-probe',
      '--color',
      'never'
    ]
  }));
  console.log(JSON.stringify({
    case: 'hung test under the probe profile',
    status: killed.status,
    seconds: killed.seconds
  }));
  if ((killed.status === 0) || (!killed.output
    .includes('TIMEOUT'))
    || (killed.seconds > VALUE_45)) {
    throw new Error(`The hung test was not terminated by the probe profile within seconds:\n${  killed.output}`);
  }
  console.log('nextest reads .config/nextest.toml of the package and terminates a hung test');

}
/* oxlint-enable no-restricted-syntax/no-regex */
