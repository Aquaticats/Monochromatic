/**
 The build id of a site publish: the stamp step of `.github/workflows/site-publish.yml` makes it and the release step
 checks it, both from here, so the two cannot drift apart.

 A build id is the UTC creation time with dots between its fields, then the commit's first twelve hex digits:
 `systemd-sysupdate` orders versions with `strverscmp_improved`, so the date fields order by date and the suffix only
 breaks a tie inside one second. The release webhook's hooks file and polkit rule spell the same pattern, and
 `package/ssg/aquati.cat/publish/server-files-build-id-pattern.unit.test.ts` compares the three.

 Imports nothing, so a step that runs before dependencies are installed can import it.

 @module
 */

/**
 Hex digits of a full commit hash.
 */
export const FULL_COMMIT_DIGITS = 40;

/**
 How many of the commit's leading hex digits a build id ends with.
 */
export const BUILD_COMMIT_DIGITS = 12;

/**
 Digits of the month, day, hour, minute and second fields of a build id, leading zero included.
 */
const TIME_FIELD_DIGITS = 2;

/* oxlint-disable no-restricted-syntax/no-regex -- the webhook's hooks file and polkit rule spell this same anchored pattern, which a test compares; fixed repetitions over one value, no backtracking. */
/**
 The shape of a build id.
 */
export const BUILD_PATTERN: RegExp = /^[0-9]{4}[.][0-9]{2}[.][0-9]{2}[.][0-9]{6}-[0-9a-f]{12}$/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/**
 Writes one field of the build id with its leading zero.

 @param value - Field as the clock gives it

 @returns The field as two digits
 */
function timeField(value: number,): string {
  /**
   The field as the clock writes it.
   */
  const digits = String(value,);
  return digits.padStart(
    TIME_FIELD_DIGITS,
    '0',
  );
}

/**
 Makes the build id of a commit built at one instant.

 @param commit - Full hash of the commit that is built

 @param at - Instant every field of the id is read from

 @returns The build id

 @example
 ```ts
 const build = siteBuildId({ commit: '0123456789abcdef0123456789abcdef01234567', at: new Date(), },);
 ```
 */
export function siteBuildId(
  {
    commit,
    at,
  }: {
    readonly commit: string;
    readonly at: Date;
  },
): string {
  /**
   Year, month and day in UTC.
   */
  const date = [
    String(at.getUTCFullYear(),),
    timeField(at.getUTCMonth() + 1,),
    timeField(at.getUTCDate(),),
  ].join('.',);
  /**
   Hour, minute and second in UTC.
   */
  const time = [
    timeField(at.getUTCHours(),),
    timeField(at.getUTCMinutes(),),
    timeField(at.getUTCSeconds(),),
  ].join('',);
  return `${date}.${time}-${
    commit.slice(
      0,
      BUILD_COMMIT_DIGITS,
    )
  }`;
}
