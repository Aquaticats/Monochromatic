// Summarizes the watcher's sample log as Tctl per package-power bucket, counting only settled samples.
// Usage: node summarize-samples.ts [days-back, default 1]
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { parseDaysBack, } from './days-back-argument.ts';
import {
  FALLBACK_UID,
  resolvePaths,
} from './paths.ts';
import {
  BUCKET_WATTS,
  cutoffFor,
  parseSampleRows,
  SETTLED_SAMPLES,
  summarizeBuckets,
} from './sample-stats.ts';

/**
 Directory of the daily sample files.
 */
const { sampleDir, } = resolvePaths({
  env: process.env,
  uid: process.getuid?.() ?? FALLBACK_UID,
},);

/**
 Look-back window in days, from the first argument.
 */
const daysBack = parseDaysBack(process.argv[2],);

/**
 Daily file names in date order.
 */
const names = (await readdir(sampleDir,)).filter(function isCsv(name,) {
  return name.endsWith('.csv',);
},)
  .toSorted();

/**
 Rows of every daily file inside the look-back window.
 */
const rows = (await Promise.all(names.map(async function readDay(name,) {
  return parseSampleRows({
    csv: await readFile(
      join(
        sampleDir,
        name,
      ),
      'utf8',
    ),
    cutoff: cutoffFor({
      now: Date.now(),
      daysBack,
    },),
  },);
},),)).flat();

/**
 Bucket summaries computed once for both output and the empty-state check.
 */
const summaries = summarizeBuckets(rows,);

console.log(`samples read: ${rows.length}; settled = ${SETTLED_SAMPLES} previous samples in the same ${BUCKET_WATTS} W bucket`,);
for (const summary of summaries) {
  console.log(
    `${summary.bucket}-${summary.bucket + BUCKET_WATTS} W: ${summary.count} settled samples, `
      + `Tctl median ${summary.median}, p90 ${summary.p90}, max ${summary.max}`,
  );
}
if (summaries.length === 0) {
  console.log('no settled samples yet; keep the watcher running through some sustained load',);
}
