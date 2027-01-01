/**
 Which `gcloud` commands mvm answers itself over HTTPS, told by their first
 words alone, so that no HTTPS module is loaded for any other command.

 @module
 */

//region Verbs by resource

/**
 Resource verbs the HTTPS read path in the backend folder answers.
 */
const HTTPS_READ_VERBS: ReadonlyMap<string, readonly string[]> = new Map([
  [
    'disks',
    [
      'describe',
      'get',
      'list',
    ]
  ],
  [
    'images',
    [
      'describe-from-family',
      'list',
    ]
  ],
  [
    'instances',
    [
      'describe',
      'get',
      'list',
    ]
  ],
  [
    'machine-types',
    [
      'list',
    ]
  ],
  [
    'operations',
    [
      'list',
    ]
  ],
  [
    'regions',
    ['describe',]
  ],
  [
    'routers',
    [
      'list',
    ]
  ],
  [
    'zones',
    [
      'list',
    ]
  ],
],);

/**
 Resource verbs the HTTPS write path in the backend folder answers.
 */
const HTTPS_WRITE_VERBS: ReadonlyMap<string, readonly string[]> = new Map([
  [
    'disks',
    [
      'create',
      'delete',
      'update',
    ]
  ],
  [
    'instances',
    [
      'create',
      'delete',
    ]
  ],
],);

//endregion Verbs by resource

//region Questions about one command

/**
 Whether an argument list asks a read whose HTTPS modules may be loaded now,
 without loading the backend folder for any other command.

 @param args - gcloud words after the executable

 @returns whether the read is one the HTTPS path handles

 @example
 ```ts
 asksGcloudHttpsRead(['compute', 'zones', 'list']); // true
 ```
 */
export function asksGcloudHttpsRead(args: readonly string[],): boolean {
  if (args[0] !== 'compute')
    return false;
  /**
   Verbs allowed for this resource.
   */
  const verbs = HTTPS_READ_VERBS.get(args[1] ?? '',);
  return (verbs !== undefined) && verbs.includes(args[2] ?? '',);
}

/**
 Whether an argument list asks a write whose HTTPS modules may be loaded now,
 without loading the backend folder for any other command.

 @param args - gcloud words after the executable

 @returns whether the write is one the HTTPS path translates

 @example
 ```ts
 asksGcloudHttpsWrite(['compute', 'disks', 'delete', 'mvm-dev', '--zone=us-central1-a']); // true
 ```
 */
export function asksGcloudHttpsWrite(args: readonly string[],): boolean {
  if (args[0] !== 'compute')
    return false;
  /**
   Verbs allowed for this resource.
   */
  const verbs = HTTPS_WRITE_VERBS.get(args[1] ?? '',);
  return (verbs !== undefined) && verbs.includes(args[2] ?? '',);
}

//endregion Questions about one command
