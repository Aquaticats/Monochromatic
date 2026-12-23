#!/usr/bin/env node
/**
 Stand-in for curl in the README recordings: answers only the crates.io
 version request the scenarios make, with an invented publish time, and says
 so on standard error.

 @module
 */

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

if (args.at(-1,) === RELEASE_URL) {
  process.stderr
    .write('curl (stand-in): sample answer for the crates.io version request\n',);
  process.stdout
    .write('{"version":{"num":"0.2.1","created_at":"2026-11-11T01:30:00+00:00"}}\n',);
}
else {
  process.stderr
    .write(`curl (stand-in): unexpected request ${args.join(' ',)}\n`,);
  process.exitCode = 2;
}
