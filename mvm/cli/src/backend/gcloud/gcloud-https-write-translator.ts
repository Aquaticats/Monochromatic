/**
 Turning gcloud compute disk writes and the other translated writes into
 Compute Engine REST write plans.

 Only the flags mvm's own argument builders emit are translated. Any other flag
 makes the write fall back to `gcloud` with one line naming why.

 @module
 */

import {
  LIST_SEPARATOR,
  parseFlags,
  parseLabels,
  sizeGbOf,
  type ParsedFlags,
} from './gcloud-https-write-flags.ts';
import {
  sourceImageOf,
  translateInstanceCreate
} from './gcloud-https-write-instance-plan.ts';
import type { GcloudHttpsWriteTranslation } from './gcloud-https-write-plan-types.ts';

//region Translation

/**
 Turns a disk create into its REST plan.

 @param project - configured project

 @param parsed - parsed flags

 @returns the translation

 @example
 ```ts
 translateDiskCreate({ name: 'mvm-a', parsed, project: 'blue-example-project' });
 ```
 */
function translateDiskCreate({
  parsed,
  project,
}: {
  readonly parsed: Extract<ParsedFlags, { readonly kind: 'parsed'; }>;
  readonly project: string;
},): GcloudHttpsWriteTranslation {
  /**
   Name of the disk to create.
   */
  const {name} = parsed;
  /**
   Zone the disk stands in.
   */
  const zone = parsed.values
    .get('zone',)
    ?? '';
  if (zone === '') {
    return {
      kind: 'fallback',
      reason: 'the disk create names no zone this HTTPS path can use',
    };
  }
  /**
   Source image the disk boots, or empty for an empty disk.
   */
  const sourceImage = sourceImageOf(parsed.values,);
  /**
   Size in gibibytes.
   */
  const sizeGb = sizeGbOf(parsed.values
    .get('size',)
    ?? '',);
  if (sizeGb === '') {
    return {
      kind: 'fallback',
      reason: 'the disk create carries no size this HTTPS path translates',
    };
  }
  /**
   Disk type asked for.
   */
  const type = parsed.values
    .get('type',)
    ?? '';
  if (type === '') {
    return {
      kind: 'fallback',
      reason: 'the disk create carries no disk type this HTTPS path translates',
    };
  }
  return {
    kind: 'write',
    label: 'compute.disks.create',
    write: {
      body: {
        ...((sourceImage === '') ? {} : { sourceImage, }),
        labels: parseLabels(parsed.values
          .get('labels',)
          ?? '',),
        name,
        sizeGb,
        type: `projects/${project}/zones/${zone}/diskTypes/${type}`,
      },
      kind: 'insert-disk',
      name,
      zone,
    },
  };
}

/**
 Translates one gcloud compute write argument vector.

 @param args - gcloud words after the executable

 @param project - configured project id

 @returns the translated write, or why it stays with gcloud

 @example
 ```ts
 translateGcloudHttpsWrite({ args: ['compute', 'disks', 'delete', 'mvm-a', '--zone=us-central1-a'], project: 'blue-example-project' });
 ```
 */
export function translateGcloudHttpsWrite({
  args,
  project,
}: {
  readonly args: readonly string[];
  readonly project: string;
},): GcloudHttpsWriteTranslation {
  /**
   Resource word.
   */
  const resource = args[1] ?? '';
  /**
   Verb word.
   */
  const verb = args[2] ?? '';
  /**
   Parsed flags, or why they stay with gcloud.
   */
  const parsed = parseFlags(args,);
  if (parsed.kind === 'fallback')
    return parsed;
  if ((resource === 'disks') && (verb === 'create'))
    return translateDiskCreate({
      parsed,
      project,
    },);
  if ((resource === 'instances') && (verb === 'create'))
    return translateInstanceCreate({
      parsed,
      project,
    },);
  /**
   Zone a delete or label update stands in.
   */
  const zone = parsed.values
    .get('zone',)
    ?? '';
  if (zone === '') {
    return {
      kind: 'fallback',
      reason: `the ${resource} ${verb} names no zone this HTTPS path can use`,
    };
  }
  if ((resource === 'disks') && (verb === 'delete')) {
    return {
      kind: 'write',
      label: 'compute.disks.delete',
      write: {
        kind: 'delete-disk',
        name: parsed.name,
        zone,
      },
    };
  }
  if ((resource === 'disks') && (verb === 'update')) {
    /**
     Labels the update asks to set.
     */
    const labels = parsed.values
      .get('update-labels',)
      ?? '';
    if (labels === '') {
      return {
        kind: 'fallback',
        reason: 'the disk update carries no --update-labels this HTTPS path translates',
      };
    }
    return {
      kind: 'write',
      label: 'compute.disks.update',
      write: {
        kind: 'update-disk-labels',
        labels: parseLabels(labels,),
        name: parsed.name,
        zone,
      },
    };
  }
  if ((resource === 'instances') && (verb === 'delete')) {
    /**
     Which disks go with the instance.
     */
    const deleteDisks = parsed.values
      .get('delete-disks',)
      ?? '';
    if ((deleteDisks !== '') && (deleteDisks !== 'all')) {
      return {
        kind: 'fallback',
        reason: `the instance delete asks --delete-disks=${deleteDisks}, which this HTTPS path does not translate`,
      };
    }
    return {
      kind: 'write',
      label: 'compute.instances.delete',
      write: {
        deleteDisks: deleteDisks === 'all',
        kind: 'delete-instance',
        name: parsed.name,
        zone,
      },
    };
  }
  return {
    kind: 'fallback',
    reason: 'the compute write is not one this HTTPS path translates',
  };
}

/**
 Whether an argument vector names a compute write this module may translate.

 @param args - gcloud words after the executable

 @returns whether it is a candidate write

 @example
 ```ts
 isGcloudHttpsWriteCandidate(['compute', 'disks', 'create', 'mvm-a']);
 ```
 */
