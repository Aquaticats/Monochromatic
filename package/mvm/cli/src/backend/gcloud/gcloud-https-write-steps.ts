/**
 Sending one step of a Compute Engine HTTPS write: an insert whose record is
 read back, a delete whose attached disks go with it, or a label patch, each
 waited for by its operation's own name.

 @module
 */

import {
  operationErrorAnswer,
  readRecord,
  sendWrite,
  unusableAnswer,
} from './gcloud-https-write-requests.ts';
import { waitForOperation } from './gcloud-https-write-wait.ts';
import type { ReadContext, } from './gcloud-https-request-context.ts';
import type { GcloudAnswer, } from './runner.ts';
import type { GcloudHttpsComputeWrite, } from './gcloud-https-write-plan-types.ts';
import { isRecord, } from './record-fields.ts';

//region Steps

/**
 Sends one delete or label patch and waits for its operation, unless the answer
 is wanted as soon as Google accepted a delete request with an operation.

 @param answerWhenAccepted - whether a delete is answered when Google returned
 its operation, without waiting for the operation to finish

 @param context - request context

 @param label - gcloud operation label

 @param project - configured project

 @param write - step to send

 @param resourcePath - path of the written resource

 @returns the answer

 @example
 ```ts
 await sendDeleteOrPatch({ context, label, project, resourcePath, write });
 ```
 */
async function sendDeleteOrPatch({
  answerWhenAccepted,
  context,
  label,
  project,
  requestId,
  resourcePath,
  write,
}: {
  readonly answerWhenAccepted?: boolean;
  readonly context: ReadContext;
  readonly label: string;
  readonly project: string;
  readonly requestId?: string;
  readonly resourcePath: string;
  readonly write: GcloudHttpsComputeWrite;
},): Promise<GcloudAnswer> {
  if ((write.kind === 'delete-instance') && write.deleteDisks) {
    /**
     Instance record before its deletion.
     */
    const record = await readRecord({
      context,
      label,
      path: resourcePath,
    },);
    if ('answer' in record)
      return record.answer;
    /**
     Disk entries of the instance record.
     */
    const {disks} = record.value;
    /**
     Names of the disks the instance carries.
     */
    const attachedDisks = (Array.isArray(disks) ? disks : [])
      .flatMap(function diskName(entry,) {
        if ((!isRecord(entry,)) || ((typeof entry.source) !== 'string'))
          return [];
        /**
         Last path segment of the disk's source URL.
         */
        const name = entry.source
          .slice(entry.source
            .lastIndexOf('/',)
            + 1,);
        return (name === '') ? [] : [name,];
      },);
    /**
     Response of the instance delete.
     */
    const sent = await sendWrite({
      context,
      label,
      method: 'DELETE',
      path: resourcePath,
      ...((requestId === undefined) ? {} : { requestId, }),
    },);
    if ('answer' in sent)
      return sent.answer;
    /**
     Finished operation of the delete.
     */
    const finished = await waitForOperation({
      context,
      label,
      operation: sent.value,
      project,
      zone: write.zone,
    },);
    if ('answer' in finished)
      return finished.answer;
    for (const diskName of attachedDisks) {
      /**
       What the disk delete answered.
       */
      // oxlint-disable-next-line no-await-in-loop -- one attached disk's delete at a time, each waited by name
      const deleted = await sendDeleteOrPatch({
        context,
        label,
        project,
        resourcePath: `/projects/${encodeURIComponent(project,)}/zones/${encodeURIComponent(write.zone,)}/disks/${encodeURIComponent(diskName,)}`,
        write: {
          kind: 'delete-disk',
          name: diskName,
          zone: write.zone,
        },
      },);
      if (deleted.status === 0)
        continue;
      if (deleted.stderr
        .toLowerCase()
        .includes('notfound',))
        continue;
      return deleted;
    }
    return {
      status: 0,
      stderr: '',
      stdout: JSON.stringify(finished.operation,),
      timedOut: false,
    };
  }
  if (write.kind === 'update-disk-labels') {
    /**
     Disk whose labels are updated.
     */
    const current = await readRecord({
      context,
      label,
      path: resourcePath,
    },);
    if ('answer' in current)
      return current.answer;
    /**
     Labels the disk already carries.
     */
    const existing = isRecord(current.value
      .labels,) ? current.value
        .labels : {};
    /**
     Fingerprint the disk's current labels carry, for optimistic locking.
     */
    const labelFingerprint = ((typeof current.value
      .labelFingerprint) === 'string')
      ? current.value
        .labelFingerprint
      : '';
    /**
     Response of setting the labels.
     */
    const sent = await sendWrite({
      body: JSON.stringify({
        labelFingerprint,
        labels: {
          ...existing,
          ...write.labels,
        },
      },),
      context,
      label,
      method: 'POST',
      path: `${resourcePath}/setLabels`,
      ...((requestId === undefined) ? {} : { requestId, }),
    },);
    if ('answer' in sent)
      return sent.answer;
    /**
     Finished operation of the patch.
     */
    const finished = await waitForOperation({
      context,
      label,
      operation: sent.value,
      project,
      zone: write.zone,
    },);
    if ('answer' in finished)
      return finished.answer;
    return {
      status: 0,
      stderr: '',
      stdout: JSON.stringify(finished.operation,),
      timedOut: false,
    };
  }
  if ((write.kind !== 'delete-disk') && (write.kind !== 'delete-instance')) {
    return {
      status: 1,
      stderr: `ERROR: (gcloud.${label}) this step is not a delete or a label patch`,
      stdout: '',
      timedOut: false,
    };
  }
  /**
   Response of the delete.
   */
  const sent = await sendWrite({
    context,
    label,
    method: 'DELETE',
    path: resourcePath,
    ...((requestId === undefined) ? {} : { requestId, }),
  },);
  if ('answer' in sent)
    return sent.answer;
  if (answerWhenAccepted === true) {
    /**
     Operation record the delete answered.
     */
    const operation: unknown = sent.value;
    if ((!isRecord(operation,))
      || ((typeof operation.name) !== 'string')
      || (operation.name === '')) {
      return unusableAnswer({
        context,
        label,
        said: 'the Google Cloud delete answered no operation record',
      },);
    }
    /**
     Error object the operation carries, when it failed.
     */
    const error: unknown = operation.error;
    if (isRecord(error,)) {
      return operationErrorAnswer({
        context,
        error,
        label,
      },);
    }
    return {
      status: 0,
      stderr: '',
      stdout: JSON.stringify(operation,),
      timedOut: false,
    };
  }
  /**
   Finished operation of the delete.
   */
  const finished = await waitForOperation({
    context,
    label,
    operation: sent.value,
    project,
    zone: write.zone,
  },);
  if ('answer' in finished)
    return finished.answer;
  return {
    status: 0,
    stderr: '',
    stdout: JSON.stringify(finished.operation,),
    timedOut: false,
  };
}

/**
 Sends one step of a write plan and waits for its operation, returning the
 answer gcloud would have given.

 @param answerWhenAccepted - whether a delete is answered when Google returned
 its operation, without waiting for the operation to finish

 @param context - request context

 @param label - gcloud operation label

 @param project - configured project

 @param write - step to send

 @returns the answer

 @example
 ```ts
 await sendStep({ context, label, project, write });
 ```
 */
export async function sendStep({
  answerWhenAccepted,
  context,
  label,
  project,
  requestId,
  write,
}: {
  readonly answerWhenAccepted?: boolean;
  readonly context: ReadContext;
  readonly label: string;
  readonly project: string;
  readonly requestId?: string;
  readonly write: GcloudHttpsComputeWrite;
},): Promise<GcloudAnswer> {
  /**
   Zone of the write.
   */
  const {zone} = write;
  /**
   Path of the written resource or its collection.
   */
  const collectionPath = `/projects/${encodeURIComponent(project,)}/zones/${encodeURIComponent(zone,)}/${(write.kind
    .includes('disk') ? 'disks' : 'instances')}`;
  /**
   Path of one resource in that collection.
   */
  const resourcePath = `${collectionPath}/${encodeURIComponent(write.name,)}`;
  if ((write.kind !== 'insert-disk') && (write.kind !== 'insert-instance')) {
    return await sendDeleteOrPatch({
      ...((answerWhenAccepted === true) ? { answerWhenAccepted: true, } : {}),
      context,
      label,
      project,
      ...((requestId === undefined) ? {} : { requestId, }),
      resourcePath,
      write,
    },);
  }
  /**
   Response of the insert.
   */
  const sent = await sendWrite({
    body: JSON.stringify(write.body,),
    context,
    label,
    method: 'POST',
    path: collectionPath,
    ...((requestId === undefined) ? {} : { requestId, }),
  },);
  if ('answer' in sent)
    return sent.answer;
  /**
   Finished operation of the insert.
   */
  const finished = await waitForOperation({
    context,
    label,
    operation: sent.value,
    project,
    zone,
  },);
  if ('answer' in finished)
    return finished.answer;
  if (write.kind === 'insert-disk') {
    return {
      status: 0,
      stderr: '',
      stdout: JSON.stringify(finished.operation,),
      timedOut: false,
    };
  }
  /**
   Instance record Google Cloud now holds, which gcloud's create prints.
   */
  const record = await readRecord({
    context,
    label,
    path: resourcePath,
  },);
  if ('answer' in record)
    return record.answer;
  return {
    status: 0,
    stderr: '',
    stdout: JSON.stringify(record.value,),
    timedOut: false,
  };
}
