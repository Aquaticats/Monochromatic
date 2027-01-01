// concurrent start checks for inspect-bundle.
import { join } from 'node:path';
import {
  readFile,
  writeFile
} from 'node:fs/promises';
import { isRuntimeCacheLastUsedMarker } from './runtime-cache-key.ts';
import {
  artifact,
  demand,
  isDirectory,
  filesBelow,
  VALUE_400
} from './inspect-bundle.setup.ts';
import { checks } from './inspect-bundle.checks.ts';
import {
  type SessionResult,
  unavailable
} from './inspect-bundle.sweep-and-settle.ts';
import { session } from './inspect-bundle.session.ts';
import {
  loneCopy,
  spansOf,
  cachedSql,
  sqlLibrary,
  partials
} from './inspect-bundle.lone-copy-and-files.ts';
import { unpackedPhrase } from './inspect-bundle.parser-cache-checks.ts';
// Two first starts at the same moment, sharing one empty cache, both highlight and leave one intact parser.
// Each runs its own identical copy, so the leftover sweep of one session cannot stop the other's application.
checks['concurrent-first-starts'] = async function valueCallback(): Promise<Record<string, unknown>> {
  /**
   The home value.
   */
  const home = join(
    artifact,
    'concurrent-home'
  );
  /**
   The cache value.
   */
  const cache = join(
    home,
    'cache'
  );
  /**
   The start function.
  
   @param name - The name argument.
  
   @returns The start result.
   */
  async function start(name: string): Promise<SessionResult> {
    return (await session({
      name,
      application: (await loneCopy(`${name  }-copy`)),
      cache,
      config: join(
        home,
        'config'
      )
    }));
  }
  /**
   The anonymous value.
   */
  const [left, right] = await Promise.all([
    start('concurrent-left'),
    start('concurrent-right')
  ]);
  /**
   The spans value.
   */
  const spans = [
    spansOf({
      output: left.output,
      what: 'the first concurrent start'
    }),
    spansOf({
      output: right.output,
      what: 'the second concurrent start'
    })
  ];
  demand({
    condition: (await readFile((await cachedSql(cache))))
      .equals((await sqlLibrary())),
    message: 'the shared cached parser is not intact'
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
    condition: left.ending === undefined,
    message: left.ending ?? 'the session did not end cleanly'
  });
  demand({
    condition: right.ending === undefined,
    message: right.ending ?? 'the session did not end cleanly'
  });
  /**
   The writers value.
   */
  const writers = [
    left,
    right
  ].filter(function filterRun(run) { return run.output
    .includes(unpackedPhrase); })
    .length;
  return {
    spans,
    sessionsThatWrote: writers,
    frame: left.frame
  };
};
// One changed byte inside the embedded sql.so: the copy keeps the source readable and names the damaged part and
// the remedy, and unpacks nothing for it.
checks['damaged-embedded-part-reported'] = async function valueCallback(): Promise<Record<string, unknown>> {
  /**
   The application value.
   */
  const application = (await loneCopy('damaged-embedded'));
  /**
   The bytes value.
   */
  const bytes = (await readFile(application));
  /**
   The library value.
   */
  const library = (await sqlLibrary());
  /**
   The at value.
   */
  const at = bytes.indexOf(library);
  demand({
    condition: at !== (-1),
    message: 'the executable does not embed sql.so; the inventory check names what is missing'
  });
  demand({
    condition: !bytes.includes(
      library,
      at + 1
    ),
    message: 'sql.so occurs twice in the executable, so the damaged copy would be ambiguous'
  });
  /**
   The middle value.
   */
  const middle = at + Math.floor(library.length / 2);
  bytes[middle] = (bytes[middle] ?? 0) ^ 0x01;
  (await writeFile(
    application,
    bytes
  ));
  /**
   The home value.
   */
  const home = join(
    artifact,
    'damaged-embedded-home'
  );
  /**
   The anonymous value.
   */
  const {
    output,
    frame,
    ending
  } = await session({
    name: 'damaged-embedded-session',
    application,
    cache: join(
      home,
      'cache'
    ),
    config: join(
      home,
      'config'
    )
  });
  /**
   The report value.
   */
  const report = output.split('\n')
    .find(function findLine(line) { return line.includes(unavailable); });
  if (report === undefined) throw new Error('the damaged copy reported nothing; it would load or silently skip a damaged parser');
  demand({
    condition: report.includes(`runtime/grammars/sql.so embedded in ${  application
       } is damaged`),
    message: `the report does not name the damaged part and the executable: ${  report}`
  });
  demand({
    condition: report.includes('Replace the executable'),
    message: `the report does not give the remedy: ${  report}`
  });
  /**
   The unpacked root value.
   */
  const unpackedRoot = join(
    home,
    'cache',
    'monochromatic-ide',
    'runtime'
  );
/**
   Every start renews its key folder's `last-used` marker; anything else below the runtime cache was unpacked.
   */
  const unpacked = (await isDirectory(unpackedRoot)) ? (await filesBelow(unpackedRoot))
    .filter(function filterFile(file) { return !isRuntimeCacheLastUsedMarker(file); }) : [];
  demand({
    condition: unpacked.length === 0,
    message: `files were unpacked although the embedded part is damaged: ${  unpacked.join(', ')}`
  });
  demand({
    condition: ending === undefined,
    message: ending ?? 'the session did not end cleanly'
  });
  return {
    report: report.slice(report.indexOf(unavailable))
      .slice(
      0,
      VALUE_400
      ),
    frame
  };
};
