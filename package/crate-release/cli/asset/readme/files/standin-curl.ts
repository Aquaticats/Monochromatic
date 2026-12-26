#!/usr/bin/env node
/**
 Stand-in for curl in the README recordings: answers only the crates.io
 version request and the crates.io index request the scenarios make, and says
 so on standard error. crates.io holds no such version until the gh stand-in
 was asked about the publish run, and answers with an invented publish time
 from then on. The index offers that version and the one before it.

 @module
 */

import { access } from 'node:fs/promises';
import { join } from 'node:path';
import process from 'node:process';

/**
 Arguments after the executable and script path.
 */
const args: readonly string[] = process.argv
  .slice(2,);

/**
 Address the tool asks crates.io about the released version.
 */
const RELEASE_URL = 'https://crates.io/api/v1/crates/example-tool/0.2.1';

/**
 Address of the index file that lists every version of the invented crate.
 */
const INDEX_URL = 'https://index.crates.io/ex/am/example-tool';

/**
 The invented home folder, which holds the stand-ins.
 */
const { HOME: home = '', } = process.env;

/**
 File the gh stand-in writes once the publish run was read.
 */
const PUBLISHED_MARKER = join(
  home,
  'stand-in',
  'published',
);

/**
 Ask whether the publish run was read, which is when the invented crate is out.

 @returns true when the gh stand-in left its file
 */
async function wasPublished(): Promise<boolean> {
  try {
    await access(PUBLISHED_MARKER,);
    return true;
  }
  catch (error) {
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Whether the invented crate is out.
 */
const published = await wasPublished();

if (args.at(-1,) === RELEASE_URL) {
  process.stderr
    .write('curl (stand-in): sample answer for the crates.io version request\n',);
  process.stdout
    .write(published
      ? '{"version":{"num":"0.2.1","created_at":"2026-11-11T01:30:00+00:00"}}\n'
      : '{"errors":[{"detail":"crate `example-tool` does not have a version `0.2.1`"}]}\n',);
}
else if ((args.at(-1,) === INDEX_URL) && published) {
  process.stderr
    .write('curl (stand-in): sample answer for the crates.io index request\n',);
  process.stdout
    .write(`{"name":"example-tool","vers":"0.2.0","deps":[],"yanked":false}
{"name":"example-tool","vers":"0.2.1","deps":[],"yanked":false}
`,);
}
else {
  process.stderr
    .write(`curl (stand-in): unexpected request ${args.join(' ',)}\n`,);
  process.exitCode = 2;
}
