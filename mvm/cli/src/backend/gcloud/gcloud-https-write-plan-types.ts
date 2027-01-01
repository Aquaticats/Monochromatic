/**
 The Compute Engine write plans the HTTPS path sends, what they translate and
 which argument vectors it considers.

 @module
 */

//region Constants

/**
 gcloud words after `compute` that name a write this module can translate.
 */
const WRITE_VERBS: ReadonlyMap<string, readonly string[]> = new Map([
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

/**
 Flags carrying a value this module reads.
 */

//region Plans

/**
 One Compute Engine write this module sends over HTTPS.
 */
export type GcloudHttpsComputeWrite =
  | {
    readonly kind: 'insert-disk';
    readonly zone: string;
    readonly name: string;
    readonly body: Readonly<Record<string, unknown>>
  }
    | {
      readonly kind: 'insert-instance';
      readonly zone: string;
      readonly name: string;
      readonly body: Readonly<Record<string, unknown>>
    }
    | {
      readonly kind: 'delete-disk';
      readonly zone: string;
      readonly name: string
    }
    | {
      readonly kind: 'delete-instance';
      readonly zone: string;
      readonly name: string;
      readonly deleteDisks: boolean
    }
    | {
      readonly kind: 'update-disk-labels';
      readonly zone: string;
      readonly name: string;
      readonly labels: Readonly<Record<string, string>>
    };

/**
 A translated write, or why the write stays with `gcloud`.
 */
export type GcloudHttpsWriteTranslation =
  | {
    readonly kind: 'write';
    readonly label: string;
    readonly write: GcloudHttpsComputeWrite
  }
    | {
      readonly kind: 'fallback';
      readonly reason: string
    };

/**
 Whether an argument vector names a compute write this module may translate.

 @param args - gcloud words after the executable

 @returns whether it is a candidate write

 @example
 ```ts
 isGcloudHttpsWriteCandidate(['compute', 'disks', 'create', 'mvm-a']);
 ```
 */
export function isGcloudHttpsWriteCandidate(args: readonly string[],): boolean {
  if (args[0] !== 'compute')
    return false;
  /**
   Verbs allowed for this resource.
   */
  const verbs = WRITE_VERBS.get(args[1] ?? '',);
  return (verbs !== undefined) && verbs.includes(args[2] ?? '',);
}

//endregion Translation
