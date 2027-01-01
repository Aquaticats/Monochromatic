/**
 Which providers cannot choose a disk size, with the one sentence each refusal
 and the virtual provider's pass-over use.
 
 @module
 */

import type { BackendKind, } from './types.ts';

//region What providers cannot choose

/**
 The one sentence for each provider whose machines or containers cannot have a
 disk size chosen for them.
 */
const CANNOT_CHOOSE_DISK: ReadonlyMap<BackendKind, string> = new Map([
  [
    'beam',
    'Beam cannot choose a disk size, so --disk-gib cannot be honoured there',
  ],
  [
    'beam-container',
    'Beam container sandboxes cannot choose a disk size, so --disk-gib cannot be honoured there',
  ],
  [
    'gcloud-run',
    'Google Cloud Run jobs have no disk size to choose, so --disk-gib cannot be honoured there',
  ],
  [
    'hetzner',
    'Hetzner cannot choose a disk size apart from its server types, so --disk-gib cannot be honoured there',
  ],
  [
    'ovh',
    'OVHcloud cannot choose a disk size apart from its flavors, so --disk-gib cannot be honoured there',
  ],
  [
    'podman',
    'Podman containers share this workstation\'s disk and cannot choose a disk size, so --disk-gib cannot be honoured there',
  ],
],);

/**
 Refuses a disk size asked of one provider that cannot choose one.

 @param diskGiB - disk size asked, or omitted when none was asked

 @param provider - provider the call names

 @throws Error in one sentence naming the provider when it cannot choose a disk size

 @example
 ```ts
 refuseDiskSizeOnProvider({ diskGiB: 100, provider: 'beam' });
 ```
 */
export function refuseDiskSizeOnProvider({
  diskGiB,
  provider,
}: {
  readonly diskGiB?: number;
  readonly provider: BackendKind;
},): void {
  if (diskGiB === undefined)
    return;
  /**
   Sentence naming why this provider cannot choose a disk size, or undefined.
   */
  const reason = CANNOT_CHOOSE_DISK.get(provider,);
  if (reason !== undefined)
    throw new Error(reason,);
}

/**
 Those providers of a chain that cannot choose a disk size, each with its one
 sentence, so the virtual provider passes each over before asking it anything.

 @param diskGiB - disk size asked, or omitted when none was asked

 @param providers - providers the job may go to

 @returns a sentence for each provider to leave out

 @example
 ```ts
 providersWithoutDiskSize({ diskGiB: 100, providers: ['gcloud', 'beam'] }).has('beam'); // true
 ```
 */
export function providersWithoutDiskSize<const TProvider extends BackendKind,>({
  diskGiB,
  providers,
}: {
  readonly diskGiB?: number;
  readonly providers: readonly TProvider[];
},): ReadonlyMap<TProvider, string> {
  /**
   Sentences collected by provider.
   */
  const lacking = new Map<TProvider, string>();
  if (diskGiB === undefined)
    return lacking;
  for (const provider of providers) {
    /**
     Sentence naming why this provider cannot choose a disk size, or undefined.
     */
    const reason = CANNOT_CHOOSE_DISK.get(provider,);
    if (reason !== undefined)
      lacking.set(
        provider,
        reason,
      );
  }
  return lacking;
}

//endregion What providers cannot choose
