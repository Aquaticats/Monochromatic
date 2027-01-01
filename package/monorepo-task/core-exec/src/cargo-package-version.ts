/**
 Reads the value of the first `version = "..."` line of the `[package]` table of one Cargo manifest text.

 Shared by the Music Player's release detect step and by the detect step of a single-package release, so it names
 no player file and imports nothing.

 @module
 */

/**
 Reads the value of the first `version = "..."` line of the `[package]` table of one manifest text.

 @param manifest - The whole manifest text

 @returns The version text, or the empty string when the manifest has no such line

 @example
 ```ts
 const version = packageVersion('[package]\nversion = "0.1.15"\n',); // '0.1.15'
 ```
 */
export function packageVersion(manifest: string,): string {
  /**
   The manifest's own lines.
   */
  const lines = manifest.split('\n',);
  /**
   Where the `[package]` table starts, or -1 when the manifest has none.
   */
  const packageLine = lines.indexOf('[package]',);
  if (packageLine === (-1))
    return '';
  /**
   Where the table after `[package]` starts, or -1 when `[package]` is the last table.
   */
  const nextTable = lines.findIndex(function startsTable(
    line: string,
    index: number,
  ): boolean {
    return (index > packageLine) && line.startsWith('[',);
  },);
  /**
   Where the table after `[package]` ends.
   */
  const end = nextTable === (-1) ? lines.length : nextTable;
  /**
   The first line of the table that declares `version = `.
   */
  const versionLine = lines.slice(
    packageLine + 1,
    end,
  )
    .find(function declaresVersion(line: string,): boolean {
      return line.startsWith('version = ',);
    },);
  if (versionLine === undefined)
    return '';
  /**
   The fields of the version line split on double quotes, whose second field is the version text.
   */
  const fields = versionLine.split('"',);
  return fields[1] ?? '';
}
