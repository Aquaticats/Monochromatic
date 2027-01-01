// parser cache checks for inspect-bundle.
import { spawnProcess } from './async-child-process.ts';
import { namesApplicationVersion } from './application-version-line.ts';
import {
  join,
  sep
} from 'node:path';
import {
  readFile,
  stat
} from 'node:fs/promises';
import {
  demand,
  artifact,
  isFile
} from './inspect-bundle.setup.ts';
import { checks } from './inspect-bundle.checks.ts';
import { session } from './inspect-bundle.session.ts';
import {
  loneCopy,
  spansOf,
  cachedSql,
  sqlLibrary,
  partials,
  keyFolder,
  elapsed
} from './inspect-bundle.lone-copy-and-files.ts';
/**
 The unpacked phrase value.
 */
export const unpackedPhrase = 'language parser unpacked into the private cache';
/**
 The reused phrase value.
 */
const reusedPhrase = 'cached language parser matches the embedded one';
/**
 The rewritten phrase value.
 */
export const rewrittenPhrase = 'cached language parser differs from the embedded one; writing it again';

// A lone copy reports its version with no environment at all, then highlights from what it carries, unpacking only
// the parser it needs into an empty private cache.
checks['lone-copy-highlights'] = async function valueCallback(): Promise<Record<string, unknown>> {
  /**
   The application value.
   */
  const application = (await loneCopy('lone'));
  /**
   The version value.
   */
  const version = (await spawnProcess({
    program: application,
    args: ['--version'],
    options: {
      cwd: '/',
      env: {},
      encoding: 'utf8'
    }
  }));
  demand({
    condition: (version.status === 0) && namesApplicationVersion(version.stdout),
    message: `the copy did not report its version: ${  JSON.stringify([
      version.status,
      version.stdout,
      version.stderr
    ])}`
  });
  /**
   The cache value.
   */
  const cache = join(
    artifact,
    'lone-home',
    'cache'
  );
  /**
   The anonymous value.
   */
  const {
    output,
    frame,
    settledAfter,
    ending
  } = await session({
    name: 'lone-session',
    application,
    cache,
    config: join(
      artifact,
      'lone-home',
      'config'
    )
  });
  /**
   The spans value.
   */
  const spans = spansOf({
    output,
    what: 'the lone copy'
  });
  demand({
    condition: (await isFile((await cachedSql(cache))))
      && (await readFile((await cachedSql(cache))))
        .equals((await sqlLibrary())),
    message: 'the unpacked sql.so differs from the runtime it was built from'
  });
  demand({
    condition: (await partials(cache))
      .length
      === 0,
    message: `partial files remain in the cache: ${
       (await partials(cache))
        .join(', ')}`
  });
  demand({
    condition: output.includes(unpackedPhrase),
    message: 'the first start did not report unpacking the parser'
  });
  demand({
    condition: ending === undefined,
    message: ending ?? 'the session did not end cleanly'
  });
  return {
    version: version.stdout
      .trim(),
    spans,
    key: (await keyFolder(cache))
      .split(sep)
      .at(-1),
    unpackedUs: elapsed({
      output,
      phrase: unpackedPhrase
    }),
    settledAfterMs: settledAfter,
    frame
  };
};
// A second start with the same cache compares the cached parser and reuses it without writing.
checks['later-start-reuses-cache'] = async function valueCallback(): Promise<Record<string, unknown>> {
  /**
   The application value.
   */
  const application = (await loneCopy('later'));
  /**
   The home value.
   */
  const home = join(
    artifact,
    'later-home'
  );
  /**
   The cache value.
   */
  const cache = join(
    home,
    'cache'
  );
  /**
   The first value.
   */
  const first = await session({
    name: 'later-first',
    application,
    cache,
    config: join(
      home,
      'config'
    )
  });
  spansOf({
    output: first.output,
    what: 'the first start'
  });
  /**
   The before value.
   */
  const before = (await stat((await cachedSql(cache))));
  /**
   The second value.
   */
  const second = await session({
    name: 'later-second',
    application,
    cache,
    config: join(
      home,
      'config'
    )
  });
  /**
   The spans value.
   */
  const spans = spansOf({
    output: second.output,
    what: 'the later start'
  });
  demand({
    condition: second.output
      .includes(reusedPhrase),
    message: 'the later start did not report reusing the cached parser'
  });
  demand({
    condition: !second.output
      .includes(unpackedPhrase),
    message: 'the later start unpacked the parser again'
  });
  /**
   The after value.
   */
  const after = (await stat((await cachedSql(cache))));
  demand({
    condition: (after.mtimeMs === before.mtimeMs) && (after.ino === before.ino),
    message: 'the later start rewrote the cached parser'
  });
  demand({
    condition: first.ending === undefined,
    message: first.ending ?? 'the session did not end cleanly'
  });
  demand({
    condition: second.ending === undefined,
    message: second.ending ?? 'the session did not end cleanly'
  });
  return {
    spans,
    firstUnpackedUs: elapsed({
      output: first.output,
      phrase: unpackedPhrase
    }),
    laterReusedUs: elapsed({
      output: second.output,
      phrase: reusedPhrase
    }),
    firstSettledAfterMs: first.settledAfter,
    laterSettledAfterMs: second.settledAfter,
    frame: second.frame
  };
};
