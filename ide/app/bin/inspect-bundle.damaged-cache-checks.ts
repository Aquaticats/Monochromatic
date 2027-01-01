// damaged cache checks for inspect-bundle.
import { join } from 'node:path';
import {
  mkdir,
  readFile,
  writeFile
} from 'node:fs/promises';
import {
  artifact,
  demand,
  VALUE_300
} from './inspect-bundle.setup.ts';
import { checks } from './inspect-bundle.checks.ts';
import { session } from './inspect-bundle.session.ts';
import {
  loneCopy,
  spansOf,
  cachedSql,
  sqlLibrary,
  partials
} from './inspect-bundle.lone-copy-and-files.ts';
import { rewrittenPhrase } from './inspect-bundle.parser-cache-checks.ts';
// A cached parser with one changed byte is detected, written again from the embedded copy, and highlighting works.
checks['damaged-cache-rebuilt'] = async function valueCallback(): Promise<Record<string, unknown>> {
  /**
   The application value.
   */
  const application = (await loneCopy('damaged-cache'));
  /**
   The home value.
   */
  const home = join(
    artifact,
    'damaged-cache-home'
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
    name: 'damaged-cache-first',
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
   The damaged value.
   */
  const damaged = (await readFile((await cachedSql(cache))));
  /**
   The middle value.
   */
  const middle = Math.floor(damaged.length / 2);
  damaged[middle] = (damaged[middle] ?? 0) ^ 0x01;
  (await writeFile(
    (await cachedSql(cache)),
    damaged
  ));
  /**
   The second value.
   */
  const second = await session({
    name: 'damaged-cache-second',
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
    what: 'the start after the damage'
  });
  demand({
    condition: second.output
      .includes(rewrittenPhrase),
    message: 'the damaged cached parser was not reported and written again'
  });
  demand({
    condition: (await readFile((await cachedSql(cache))))
      .equals((await sqlLibrary())),
    message: 'the cached parser was not restored'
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
    condition: second.ending === undefined,
    message: second.ending ?? 'the session did not end cleanly'
  });
  return {
    spans,
    report: (second.output
      .split('\n')
      .find(function findLine(line) { return line.includes(rewrittenPhrase); })
      ?? '').slice(
      0,
      VALUE_300
      ),
    frame: second.frame
  };
};
// An empty highlights.scm below $XDG_CONFIG_HOME/helix/runtime, which Helix's own lookup prefers, changes nothing.
checks['shadowing-query-ignored'] = async function valueCallback(): Promise<Record<string, unknown>> {
  /**
   The application value.
   */
  const application = (await loneCopy('shadowing'));
  /**
   The home value.
   */
  const home = join(
    artifact,
    'shadowing-home'
  );
  /**
   The plain run value.
   */
  const plainRun = await session({
    name: 'shadowing-without',
    application,
    cache: join(
      home,
      'cache'
    ),
    config: join(
      home,
      'config-empty'
    )
  });
  /**
   The without value.
   */
  const without = spansOf({
    output: plainRun.output,
    what: 'the start without a user query'
  });
  /**
   The queries value.
   */
  const queries = join(
    home,
    'config-shadowing',
    'helix',
    'runtime',
    'queries',
    'sql'
  );
  (await mkdir(
    queries,
    { recursive: true }
  ));
  (await writeFile(
    join(
      queries,
      'highlights.scm'
    ),
    ''
  ));
  /**
   The shadowed value.
   */
  const shadowed = await session({
    name: 'shadowing-with',
    application,
    cache: join(
      home,
      'cache'
    ),
    config: join(
      home,
      'config-shadowing'
    )
  });
  /**
   The with query value.
   */
  const withQuery = spansOf({
    output: shadowed.output,
    what: 'the start with an empty user query'
  });
  demand({
    condition: withQuery === without,
    message: `the user query changed the highlighting: ${  without
       } spans without it, ${
       withQuery
       } with it`
  });
  demand({
    condition: plainRun.ending === undefined,
    message: plainRun.ending ?? 'the session did not end cleanly'
  });
  demand({
    condition: shadowed.ending === undefined,
    message: shadowed.ending ?? 'the session did not end cleanly'
  });
  return {
    spansWithout: without,
    spansWithShadowingQuery: withQuery,
    frame: shadowed.frame
  };
};
