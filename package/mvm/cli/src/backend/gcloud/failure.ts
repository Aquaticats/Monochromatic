/**
 Reading why a `gcloud` command failed, in the masked words mvm may repeat, and
 telling a zone capacity refusal, a quota refusal and a name conflict apart.

 The codes this module matches are the ones the installed `gcloud` 596.0.1
 source names at `/opt/google-cloud-cli/lib/googlecloudsdk/api_lib/compute/utils.py:415`
 in `ShouldUseYaml` and at `:425` in `IsQuotaExceededError`:
 `ZONE_RESOURCE_POOL_EXHAUSTED`, `ZONE_RESOURCE_POOL_EXHAUSTED_WITH_DETAILS` and
 `QUOTA_EXCEEDED`. A test's own error words rest on that source and on no claim
 about a real create attempt; the pd-balanced refusal quoted in the probe record
 is a real `gcloud` text error, and it is neither capacity nor quota.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { maskGcloudText, } from './masking.ts';
import type { GcloudAnswer, } from './runner.ts';

//region Failure words

/**
 What the command printed, masked and cut to one readable message.

 @param answer - what one run of the command answered

 @param project - project id to mask, or omitted

 @returns the masked words, or a sentence naming the status when it printed none

 @example
 ```ts
 const said = gcloudFailureText({ answer, project });
 ```
 */
export function gcloudFailureText({
  answer,
  project,
}: {
  readonly answer: GcloudAnswer;
  readonly project?: string;
},): string {
  /**
   Both streams masked so no provider address, identifier, project id or link
   travels in the message.
   */
  const said = maskGcloudText({
    ...(project === undefined ? {} : { project, }),
    text: `${answer.stderr}${answer.stdout}`.trim(),
  },);
  /**
   How the command was ended before it finished, or empty text when it ended by itself.
   */
  const ended = answer.timedOut
    ? ((answer.deadlineMs === undefined)
      ? 'the command was stopped at its deadline'
      : `the command was stopped at its deadline of ${String(answer.deadlineMs,)}ms`)
    : ((answer.signalName === undefined) ? '' : `the command was ended by ${answer.signalName}`);
  if (said !== '')
    return (ended === '') ? said : `${ended} before it finished; it wrote: ${said}`;
  if (ended !== '')
    return `${ended} and wrote nothing`;
  if (answer.apiUnanswered === true)
    return 'the request got no answer';
  if (answer.status === undefined)
    return 'the command ended by a signal and wrote nothing';
  return `the command exited ${String(answer.status,)} and wrote nothing`;
}

/**
 The lower-cased text of both streams, read only here and never quoted.

 @param answer - what one run of the command answered

 @returns the lower-cased words

 @example
 ```ts
 const text = failureWords({ answer });
 ```
 */
function failureWords(answer: GcloudAnswer,): string {
  return `${answer.stderr}${answer.stdout}`.toLowerCase();
}

//endregion Failure words

//region Classification

/**
 Whether a failed create refused the zone for lack of capacity.

 The codes `ZONE_RESOURCE_POOL_EXHAUSTED` and
 `ZONE_RESOURCE_POOL_EXHAUSTED_WITH_DETAILS` are the ones the installed
 `gcloud` client names in `ShouldUseYaml`
 (`/opt/google-cloud-cli/lib/googlecloudsdk/api_lib/compute/utils.py:415`).
 Either code makes the create try the standard provisioning model and then the
 next zone, or the next zone directly when the standard model was already
 asked for.

 @param answer - what the failed command answered

 @returns whether the zone refused the request for capacity

 @example
 ```ts
 isZoneCapacityRefusal({ status: 1, stderr: 'code: ZONE_RESOURCE_POOL_EXHAUSTED', stdout: '', timedOut: false }); // true
 ```
 */
export function isZoneCapacityRefusal(answer: GcloudAnswer,): boolean {
  /**
   Both streams lower-cased, read only here and never quoted.
   */
  const text = failureWords(answer,);
  return text.includes('zone_resource_pool_exhausted',);
}

/**
 Whether a failed create refused the machine type or the zone as one Google
 Cloud does not have.

 The sentences `Unknown zone` and `was not found` were captured on 2026-12-24
 from `gcloud compute machine-types describe` with an invented zone and type.
 What `instances create` prints for them was not captured, so a sentence saying
 a machine type `does not exist` counts too.

 @param answer - what the failed command answered

 @returns whether the type or zone is unknown to Google Cloud

 @example
 ```ts
 isUnknownPlaceOrTypeRefusal({ status: 1, stderr: "Invalid value for field 'zone': 'x'. Unknown zone.", stdout: '', timedOut: false }); // true
 ```
 */
export function isUnknownPlaceOrTypeRefusal(answer: GcloudAnswer,): boolean {
  /**
   Both streams lower-cased, read only here and never quoted.
   */
  const text = failureWords(answer,);
  if (text.includes('unknown zone',))
    return true;
  return (text.includes('machinetype',) || text.includes('machine type',))
    && (text.includes('was not found',) || text.includes('does not exist',));
}

/**
 Whether a failed create refused the request because the project's quota is
 full.

 The code `QUOTA_EXCEEDED` is the one `IsQuotaExceededError` names
 (`/opt/google-cloud-cli/lib/googlecloudsdk/api_lib/compute/utils.py:425`);
 `gcloud`'s text error for a full quota says `Quota '...' exceeded`, which the
 second test recognises too so the wait starts from either shape.

 @param answer - what the failed command answered

 @returns whether the project's quota refused the request

 @example
 ```ts
 isQuotaExceededRefusal({ status: 1, stderr: 'code: QUOTA_EXCEEDED', stdout: '', timedOut: false }); // true
 ```
 */
export function isQuotaExceededRefusal(answer: GcloudAnswer,): boolean {
  /**
   Both streams lower-cased, read only here and never quoted.
   */
  const text = failureWords(answer,);
  if (text.includes('quota_exceeded',))
    return true;
  return text.includes('quota',) && text.includes('exceeded',);
}

/**
 One family-and-region quota refusal, naming the quota metric Google Cloud
 quoted and the region or zone it refused when the answer named one.
 */
export type GcloudRegionQuotaRefusal = {
  /**
   Quota metric the refusal quoted, such as `C3_CPUS`.
   */
  readonly metric: string;
  /**
   Region the refusal named, or empty text when the answer named none.
   */
  readonly region: string;
  /**
   Present and true when the refusal named a limit of zero, which no wait can
   free; absent when the limit was above zero or could not be read.
   */
  readonly zeroLimit?: boolean;
};

/**
 Sentinel returned when a quota refusal names no family-and-region quota, such
 as the whole project's `CPUS_ALL_REGIONS` quota or an unquoted code.
 */
export const NO_OPTION_QUOTA_REFUSAL: unique symbol = Symbol('NO_OPTION_QUOTA_REFUSAL: the refusal names no family-and-region quota',);

/**
 Reads the quota metric a refusal quotes between `Quota '` and the next quote,
 keeping its original case.

 @param text - the command's combined words

 @returns the quoted metric, or empty text when none was quoted

 @example
 ```ts
 quotedQuotaMetricIn("Quota 'C3_CPUS' exceeded"); // 'C3_CPUS'
 ```
 */
export function quotedQuotaMetricIn(text: string,): string {
  /**
   Lower-cased text, used only to find the marker.
   */
  const lower = text.toLowerCase();
  /**
   Opening words Compute Engine wraps a quota metric in.
   */
  const marker = "quota '";
  /**
   Where the marker stands, or -1 when absent.
   */
  const start = lower.indexOf(marker,);
  if (start === (-1))
    return '';
  /**
   Where the closing quote stands after the marker.
   */
  const end = text.indexOf(
    "'",
    start + marker.length,
  );
  if (end === (-1))
    return '';
  return text.slice(
    start + marker.length,
    end,
  )
    .trim();
}

/**
 Reads the region or zone a quota refusal names, with a zone reduced to its
 region.

 @param text - the command's combined words

 @returns the region named, or empty text when none was named

 @example
 ```ts
 regionNamedInQuotaRefusal("Quota 'NVIDIA_T4_GPUS' exceeded. Limit: 1.0 in region us-central1."); // 'us-central1'
 ```
 */
export function regionNamedInQuotaRefusal(text: string,): string {
  /**
   Lower-cased text, so markers match however the answer capitalizes them.
   */
  const lower = text.toLowerCase();
  /**
   Location markers a quota refusal can carry.
   */
  const markers: readonly string[] = [
    'in region ',
    'in zone ',
  ];
  for (const marker of markers) {
    /**
     Where the marker stands, or -1 when absent.
     */
    const at = lower.indexOf(marker,);
    if (at === (-1))
      continue;
    /**
     Cursor after the marker and any spaces before the location.
     */
    let cursor = at + marker.length;
    while ((cursor < lower.length) && ((lower.charAt(cursor,) === ' ') || (lower.charAt(cursor,) === '\t')))
      cursor += 1;
    /**
     Cursor at the end of the location token.
     */
    let end = cursor;
    while (end < lower.length) {
      /**
       Character at the end cursor.
       */
      const c = lower.charAt(end,);
      /**
       Whether this character belongs to a region or zone name.
       */
      const locationChar = ((c >= 'a') && (c <= 'z'))
        || ((c >= '0') && (c <= '9'))
        || (c === '-');
      if (locationChar)
        end += 1;
      else
        break;
    }
    /**
     Location token as printed.
     */
    const location = lower.slice(
      cursor,
      end,
    );
    if (location === '')
      continue;
    if (marker === 'in zone ')
      return location.slice(
        0,
        location.lastIndexOf('-',),
      );
    return location;
  }
  return '';
}

/**
 Whether a quota refusal names a limit of zero after `Limit:`.

 @param text - the command's combined words

 @returns whether the limit named is zero

 @example
 ```ts
 quotaRefusalNamesZeroLimit("Quota 'GPUS_PER_GPU_FAMILY' exceeded. Limit: 0.0 in region australia-southeast2"); // true
 ```
 */
function quotaRefusalNamesZeroLimit(text: string,): boolean {
  /**
   Lower-cased text, so the marker matches however the answer capitalizes it.
   */
  const lower = text.toLowerCase();
  /**
   Marker before the limit number.
   */
  const marker = 'limit:';
  /**
   Where the marker stands, or -1 when absent.
   */
  const at = lower.indexOf(marker,);
  if (at === (-1))
    return false;
  /**
   Text after the marker, without the spaces before the number.
   */
  const rest = text.slice(at + marker.length,)
    .trimStart();
  for (let end = 0; end < rest.length; end += 1) {
    /**
     Character at the end cursor.
     */
    const c = rest.charAt(end,);
    if (!(((c >= '0') && (c <= '9')) || (c === '.'))) {
      return (end > 0) && (Number(rest.slice(
        0,
        end,
      ),) === 0);
    }
  }
  return (rest !== '') && (Number(rest,) === 0);
}

/**
 Whether a quota refusal names the graphics-card quota, such as
 `NVIDIA_T4_GPUS`. A card quota belongs to the whole project in its region, so
 no other machine type or model is offered and the create waits instead.

 @param answer - what the failed command answered

 @returns whether the refusal is for graphics cards

 @example
 ```ts
 isGraphicsCardQuotaRefusal({ status: 1, stderr: "Quota 'NVIDIA_T4_GPUS' exceeded. Limit: 1.0 in region us-central1", stdout: '', timedOut: false }); // true
 ```
 */
export function isGraphicsCardQuotaRefusal(answer: GcloudAnswer,): boolean {
  /**
   Quota metric the refusal quoted, lower-cased.
   */
  const metric = quotedQuotaMetricIn(`${answer.stderr}${answer.stdout}`,)
    .toLowerCase();
  return metric.includes('gpu',) || metric.includes('accelerator',);
}

/**
 Reads the family-and-region quota a failed create refused, or answers
 {@link NO_OPTION_QUOTA_REFUSAL} for a project-wide quota such as
 `CPUS_ALL_REGIONS` or a failure that names no quota metric.

 A refusal for one family in one region leaves other families and regions with
 room, so the caller moves to its next priced option. A refusal for the whole
 project's processors, or one this code cannot attribute to a smaller quota,
 keeps the project quota wait. A refusal whose limit is zero is returned as a
 region quota carrying `zeroLimit`, even for graphics cards or the whole
 project, because no wait can free it.

 @param answer - what the failed command answered

 @returns the metric and region named, or {@link NO_OPTION_QUOTA_REFUSAL} for
 a project-wide quota

 @example
 ```ts
 optionQuotaRefusalOf({ status: 1, stderr: "Quota 'C3_CPUS' exceeded. Limit: 24.0 in region asia-south2", stdout: '', timedOut: false });
 // { metric: 'C3_CPUS', region: 'asia-south2' }
 ```
 */
export function optionQuotaRefusalOf(answer: GcloudAnswer,): GcloudRegionQuotaRefusal | typeof NO_OPTION_QUOTA_REFUSAL {
  if (!isQuotaExceededRefusal(answer,))
    return NO_OPTION_QUOTA_REFUSAL;
  /**
   Both streams as printed, read only for the quoted metric and its location.
   */
  const text = `${answer.stderr}${answer.stdout}`;
  /**
   Quota metric the refusal quoted.
   */
  const metric = quotedQuotaMetricIn(text,);
  if (metric === '')
    return NO_OPTION_QUOTA_REFUSAL;
  /**
   Lower-cased metric, checked for the project-wide quota name.
   */
  const lowerMetric = metric.toLowerCase();
  /**
   Whether the refusal named a limit of zero, which no wait can free.
   */
  const zeroLimit = quotaRefusalNamesZeroLimit(text,);
  if ((!zeroLimit) && lowerMetric.includes('all_regions',))
    return NO_OPTION_QUOTA_REFUSAL;
  if ((!zeroLimit) && (lowerMetric.includes('gpu',) || lowerMetric.includes('accelerator',)))
    return NO_OPTION_QUOTA_REFUSAL;
  return {
    metric,
    region: regionNamedInQuotaRefusal(text,),
    ...(zeroLimit ? { zeroLimit: true, } : {}),
  };
}

/**
 Whether a failed create refused because an instance of that name already stands
 in the zone, which means the machine is another caller's and must not be
 removed.

 Compute Engine's error carries the code `alreadyExists` or the words `already
 exists` beside the resource path.

 @param answer - what the failed command answered

 @returns whether the refusal was a name already taken

 @example
 ```ts
 isNameTakenRefusal({ status: 1, stderr: 'The resource ... already exists', stdout: '', timedOut: false }); // true
 ```
 */
export function isNameTakenRefusal(answer: GcloudAnswer,): boolean {
  /**
   Both streams lower-cased, read only here and never quoted.
   */
  const text = failureWords(answer,);
  return text.includes('alreadyexists',) || text.includes('already exists',);
}

//endregion Classification

//region Tagged create failures

/**
 What kind of failure one Google Cloud create ended with, so the virtual
 provider does not parse a thrown message.
 */
export type GcloudCreateFailureKind =
  | 'capacity'
    | 'malformed-config'
    | 'name-taken'
    | 'outage'
    | 'quota';

/**
 A Google Cloud create failure carrying the kind of refusal it was.
 */
export class GcloudCreateFailureError extends Error {
  /**
   Kind of refusal this error carries.
   */
  readonly kind: GcloudCreateFailureKind;

  /**
   @param kind - kind of refusal
   
   @param message - message a person reads
   
   @param cause - underlying error, when there was one
   */
  constructor({
    cause,
    kind,
    message,
  }: {
    readonly cause?: unknown;
    readonly kind: GcloudCreateFailureKind;
    readonly message: string;
  },) {
    super(
      message,
      cause === undefined ? undefined : { cause, },
    );
    this.name = 'GcloudCreateFailureError';
    this.kind = kind;
  }
}

/**
 Reads the kind of a failure a Google Cloud provider create threw.

 @param error - caught value

 @returns the failure kind

 @example
 ```ts
 kindOfGcloudCreateFailure(error);
 ```
 */
export function kindOfGcloudCreateFailure(error: unknown,): GcloudCreateFailureKind {
  if (error instanceof GcloudCreateFailureError)
    return error.kind;
  if (Error.isError(error,) && (error.name === 'ToolCommandConfigError'))
    return 'malformed-config';
  /**
   Fallback words for a plain error thrown before an answer exists.
   */
  const text = caughtValueText(error,)
    .toLowerCase();
  if (text.includes('quota',) && text.includes('exceeded',))
    return 'quota';
  if (text.includes('no google cloud zone could take a machine',))
    return 'capacity';
  if (text.includes('already exists',) || text.includes('alreadyexists',))
    return 'name-taken';
  return 'outage';
}

//endregion Tagged create failures
