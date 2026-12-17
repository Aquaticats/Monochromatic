/**
 Filling missing git dates from a post file's modification time.

 @module
 */

import { stat, } from 'node:fs/promises';

import { ABSENT, } from './git-dates-command.ts';
import { authorOffsetMinutes, } from './git-dates-time.ts';
import type { PostDates, } from './git-dates-types.ts';
import type { Logger, } from './types.ts';

/**
 Builds mtime-backed dates for fields git history could not supply.
 
 @param filePath - post file whose modification time is read

 @param publishedIso - published date from git or GitHub, or {@link ABSENT}

 @param updatedIso - updated date from git, or {@link ABSENT}

 @param l - logger for the incomplete-history diagnostic

 @returns resolved dates, using mtime for whichever fields are absent

 @example
 ```ts
 const dates = await datesWithMtimeFallback({ filePath: 'post.mdx', publishedIso: ABSENT, updatedIso: ABSENT, l });
 ```
 */
export async function datesWithMtimeFallback(
  {
    filePath,
    publishedIso,
    updatedIso,
    l,
  }: {
    readonly filePath: string;
    readonly publishedIso: string | typeof ABSENT;
    readonly updatedIso: string | typeof ABSENT;
    readonly l: Logger;
  },
): Promise<PostDates> {
  /**
   File statistics read for the mtime fallback.
   */
  const stats = await stat(filePath,);
  /**
   Date-typed mtime used to fill in whichever field is missing from git history.
   */
  const mtime = new Date(stats.mtimeMs,);
  /**
   Names of fields filled in from mtime, surfaced in the diagnostic log line.
   */
  const missing: string[] = [];
  if (publishedIso === ABSENT)
    missing.push('published',);
  if (updatedIso === ABSENT)
    missing.push('updated',);
  l.info(
    `git history incomplete for ${filePath} (missing ${
      missing.join(', ',)
    }); falling back to file mtime for missing fields`,
  );
  /**
   Zone the build machine reports for the mtime fallback, in minutes east of UTC.
   
   An mtime carries no zone of its own, so the machine that reads it supplies
   one; only files with no git history at all reach this branch.
   */
  const mtimeOffsetMinutes = -mtime.getTimezoneOffset();

  return {
    published: publishedIso !== ABSENT ? new Date(publishedIso,) : mtime,
    publishedOffsetMinutes: publishedIso !== ABSENT
      ? authorOffsetMinutes(publishedIso,)
      : mtimeOffsetMinutes,
    updated: updatedIso !== ABSENT ? new Date(updatedIso,) : mtime,
    updatedOffsetMinutes: updatedIso !== ABSENT
      ? authorOffsetMinutes(updatedIso,)
      : mtimeOffsetMinutes,
  };
}
