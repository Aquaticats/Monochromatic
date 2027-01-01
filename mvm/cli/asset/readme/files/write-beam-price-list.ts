#!/usr/bin/env node
/**
 Writes the dated Beam price-list copy the README recordings read, with
 today's date and moment; rates are those of
 `fixture.price-lists.ts` and shape that of `dated-price-copy.ts`.

 @module
 */
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
/**
 Moment this copy is written.
 */
const now = new Date();
/**
 Calendar day of this copy, in UTC, as `YYYY-MM-DD`.
 */
const readOn = now
  .toISOString()
  .slice(
  0,
  'YYYY-MM-DD'.length,
  );

await mkdir(
  `${homedir()}/.cache/mvm/price-lists`,
  { recursive: true, },
);
await writeFile(
  `${homedir()}/.cache/mvm/price-lists/beam.json`,
  [
    '{',
    `  "version": 1, "source": "https://www.beam.cloud/pricing.md", "readOn": ${JSON.stringify(readOn,)},`,
    `  "savedAt": ${JSON.stringify(now.toISOString(),)},`,
    '  "entries": {',
    '    "spot": { "cpuPerHour": 0.0063, "memoryGiBHour": 0.00135 },',
    '    "shared": { "cpuPerHour": 0.011, "memoryGiBHour": 0.0055 },',
    '    "performance": { "cpuPerHour": 0.05, "memoryGiBHour": 0.01 }',
    '  }',
    '}',
    '',
  ]
    .join('\n',),
);
