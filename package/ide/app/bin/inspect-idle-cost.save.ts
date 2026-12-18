// results writer for inspect-idle-cost.
import { writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import {
  artifact,
  profile,
  seconds,
  runs,
  variants
} from './inspect-idle-cost.setup.ts';
import { results } from './inspect-idle-cost.sample-records.ts';

/**
 Write the collected idle-cost rows to the artifact directory.

 @example
 ```ts
 await save();
 ```

 @internal
 */
/**
 The save function.

 */
export async function save(): Promise<void> {
  (await writeFile(
    join(
      artifact,
      'results.json'
    ),
    JSON.stringify(
      {
        profile,
        seconds,
        runs,
        variants: variants.map(function mapItem(item) { return item.sweep; }),
        results
      },
      null,
      2
    )
  ));
}
