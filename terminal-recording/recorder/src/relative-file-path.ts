/**
 Normalization of scenario-declared relative file paths.

 Sample files and outside-the-terminal edits must stay inside the invented
 home folder, and a scenario's source file must stay beside the scenario.
 */

/**
 Sentinel returned when a declared path is empty, absolute or contains a
 parent-folder segment that could leave the allowed folder.
 */
export const UNSAFE_PATH: unique symbol = Symbol('path leaves the allowed folder');

/**
 Normalizes a relative file path, rejecting absolute paths and any `..`
 segment that could leave the allowed folder.

 @param path - path text declared by a scenario

 @returns a clean relative path with `/` separators, or {@link UNSAFE_PATH} when unsafe

 @example
 ```ts
 const safe = normalizedHomeFilePath('src/server.js');
 const refused = normalizedHomeFilePath('../outside.txt');
 ```
 */
export function normalizedHomeFilePath(path: string,): string | typeof UNSAFE_PATH {
  if ((path.length === 0) || path.includes('\0',))
    return UNSAFE_PATH;
  if (path.startsWith('/',))
    return UNSAFE_PATH;
  /**
   Path segments after dropping empty and current-folder segments.
   */
  const segments: string[] = [];
  for (const segment of path.split('/',)) {
    if ((segment === '') || (segment === '.'))
      continue;
    if (segment === '..')
      return UNSAFE_PATH;
    segments.push(segment,);
  }
  if (segments.length === 0)
    return UNSAFE_PATH;
  return segments.join('/',);
}
