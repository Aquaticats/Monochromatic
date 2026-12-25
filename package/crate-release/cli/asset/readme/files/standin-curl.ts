#!/usr/bin/env node
/**
 Stand-in for curl in the README recordings: answers only the crates.io
 version request the scenarios make, and says so on standard error. crates.io
 holds no such version until the gh stand-in was asked about the publish run,
 and answers with an invented publish time from then on.

 @module
 */

import { existsSync } from 'node:fs';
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
 Whether the publish run was read, which is when the invented crate is out.
 */
const published = existsSync(join(
  process.env
    .HOME ?? '',
  'stand-in',
  'published',
),);

if (args.at(-1,) === RELEASE_URL) {
  process.stderr
    .write('curl (stand-in): sample answer for the crates.io version request\n',);
  process.stdout
    .write(published
      ? '{"version":{"num":"0.2.1","created_at":"2026-11-11T01:30:00+00:00"}}\n'
      : '{"errors":[{"detail":"crate `example-tool` does not have a version `0.2.1`"}]}\n',);
}
else {
  process.stderr
    .write(`curl (stand-in): unexpected request ${args.join(' ',)}\n`,);
  process.exitCode = 2;
}
