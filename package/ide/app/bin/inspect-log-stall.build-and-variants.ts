// build and variants for inspect-log-stall.
import {
  join,
  relative,
  sep
} from 'node:path';
import {
  copyFile,
  cp,
  mkdir,
  readFile,
  writeFile
} from 'node:fs/promises';
import { bringWhatTheBuildEmbeds } from './bring-what-the-build-embeds.ts';
import { spawnProcess } from './async-child-process.ts';
import {
  artifact,
  origin,
  cache,
  containerLimits,
  cargoHome,
  VALUE_64,
  BYTES_PER_KIBIBYTE
} from './inspect-log-stall.setup.ts';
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
  profile: 'debug'
});
console.log(`LOG_STALL_ARTIFACT=${
   artifact
   } load=${
   (await readFile(
    '/proc/loadavg',
    'utf8'
  ))
    .trim()}`);

/**
 region builds
 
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
      '--bin',
      'monochromatic-ide',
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
    `ide-${  label}`
  );
  (await copyFile(
    join(
      cache,
      'debug',
      'monochromatic-ide'
    ),
    binary
  ));
  return binary;
}
/**
 The replaceOne function.

 @returns The replaceOne result.
 */
function replaceOne({
  text,
  before,
  after
}: {
  readonly text: string;
  readonly before: string;
  readonly after: string
}): string {
  /**
   The start value.
   */
  const start = text.indexOf(before);
  if (start === (-1)) throw new Error(`Mutation source anchor is absent: ${  before}`);
  if (text.includes(
    before,
    start + before.length
  )) throw new Error(`Mutation source anchor is ambiguous: ${  before}`);
  return text.slice(
    0,
    start
  ) + after
    + text.slice(start + before.length);
}
/**
 The native path value.
 */
const nativePath = join(
  source,
  'src/native/start.rs'
);
/**
 The native value.
 */
const native = (await readFile(
  nativePath,
  'utf8'
));
/**
 One build of the IDE and what the session measured about it; the session fills the measured fields in.
 */
export type Variant = {
  readonly name: string;
  readonly binary: string;
  windowShown?: boolean;
  lastStartupError?: string;
  windowAfterMs?: number;
  exit?: {
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
    readonly code: number | null;
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
    readonly signal: NodeJS.Signals | null
  } | { killed: boolean };
  exitAfterQuitMs?: number;
  leftovers?: readonly string[];
  drainedBytes?: number;
  forcedByCompositor?: boolean;
  keysHandled?: number;
  measured?: {
    readonly from: string;
    readonly to: string
  };
  longestInputPauseMs?: number;
  probes?: [
    number,
    string
  ][];
  gapWarnings?: readonly string[];
  readonly keys?: number;
  readonly photographs?: number;
  readonly pictureChanges?: number;
  readonly longestStillMs?: number;
};
/**
 The read-only view of a variant used by checks and descriptions.
 */
export type ReadonlyVariant = {
  readonly name: string;
  readonly binary: string;
  readonly windowShown?: boolean;
  readonly keysHandled?: number;
  readonly longestInputPauseMs?: number;
  readonly pictureChanges?: number;
  readonly photographs?: number;
  readonly longestStillMs?: number;
  readonly leftovers?: readonly string[];
};
/**
 The variants value.
 */
export const variants: Variant[] = [{
  name: 'background-writer',
  binary: (await build('background-writer'))
}];
{
  /**
   The  finally cleanup value.
   */
  await using _finallyCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      (await writeFile(
        nativePath,
        native
      )); 
    }
  };

  (await writeFile(
    nativePath,
    replaceOne({
      text: native,
      before: 'logging::install(logging::filter(""), log_writer, None)?;',
      after: 'drop(log_writer);\n    logging::install(logging::filter(""), std::io::stdout, None)?;'
    })
  ));
  variants.push({
    name: 'synchronous-writer',
    binary: (await build('synchronous-writer'))
  });

}
// endregion
