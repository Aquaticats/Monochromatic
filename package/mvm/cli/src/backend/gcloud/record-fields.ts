/**
 Reading the small fields one Google Cloud record carries: whether a value is a
 plain record, a resource reference's basename, a zone's region, a number that
 may arrive as text, and the record's labels.

 @module
 */

//region Sentinel

/**
 Sentinel returned when a record field holds no numeric value.
 */
export const NO_NUMBER: unique symbol = Symbol('returned for a record field whose value is not numeric');

//endregion Sentinel

//region Field readers

/**
 Whether `value` is a plain record.

 @param value - candidate value

 @returns whether `value` is an object and not an array

 @example
 ```ts
 isRecord({ name: 'x' }); // true
 isRecord([]); // false
 ```
 */
export function isRecord(value: unknown,): value is Record<string, unknown> {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  return !Array.isArray(value,);
}

/**
 Reads the basename of a Compute Engine resource reference: the text after the
 last slash, or the whole text when it carries no slash.

 @param reference - resource URL or bare name

 @returns the basename

 @example
 ```ts
 basenameOf('projects/p/zones/northamerica-northeast1-a'); // 'northamerica-northeast1-a'
 basenameOf('northamerica-northeast1-a'); // 'northamerica-northeast1-a'
 ```
 */
export function basenameOf(reference: string,): string {
  /**
   Where the last slash stands, or absent.
   */
  const slash = reference.lastIndexOf('/',);
  return (slash === (-1)) ? reference : reference.slice(slash + 1,);
}

/**
 Reads the zone name out of a record's zone field, which is a full URL on an
 instance and a bare name on a machine type.

 @param reference - zone URL or bare zone name

 @returns the zone name

 @example
 ```ts
 zoneNameOf('https://www.googleapis.com/compute/v1/projects/p/zones/us-central1-a');
 // 'us-central1-a'
 ```
 */
export function zoneNameOf(reference: string,): string {
  return basenameOf(reference,);
}

/**
 Derives a region name from a zone name by dropping its last hyphen segment.

 @param zone - zone name such as `northamerica-northeast1-a`

 @returns the region name

 @example
 ```ts
 regionOfZone('northamerica-northeast1-a'); // 'northamerica-northeast1'
 ```
 */
export function regionOfZone(zone: string,): string {
  /**
   Where the last hyphen stands, or absent.
   */
  const hyphen = zone.lastIndexOf('-',);
  return (hyphen === (-1)) ? zone : zone.slice(
    0,
    hyphen,
  );
}

/**
 Reads a JSON number that may arrive as a number or as a numeric string.

 @param value - field value as parsed

 @returns the number, or {@link NO_NUMBER} when the field is not numeric

 @example
 ```ts
 numberOf(8192); // 8192
 numberOf('8192'); // 8192
 numberOf('x'); // NO_NUMBER
 ```
 */
export function numberOf(value: unknown,): number | typeof NO_NUMBER {
  if ((typeof value) === 'number')
    return Number.isFinite(value,) ? value : NO_NUMBER;
  if ((typeof value) === 'string') {
    if (value.trim() === '')
      return NO_NUMBER;
    /**
     Parsed number of the string.
     */
    const parsed = Number(value,);
    return Number.isFinite(parsed,) ? parsed : NO_NUMBER;
  }
  return NO_NUMBER;
}

/**
 Reads the labels of a record, copying only text values into a plain object.

 @param raw - value of the record's `labels` field

 @returns the labels, or an empty object when none were printed

 @example
 ```ts
 labelsOf({ mvm: 'true' }); // { mvm: 'true' }
 ```
 */
export function labelsOf(raw: unknown,): Readonly<Record<string, string>> {
  if (!isRecord(raw,))
    return {};
  /**
   Labels collected so far.
   */
  const labels: Record<string, string> = {};
  for (const [key, value] of Object.entries(raw,)) {
    if ((typeof value) === 'string') {
      labels[key] = value;
    }
  }
  return labels;
}

/**
 Reads the disk names an instance record lists as attached.

 @param raw - value of the record's `disks` field

 @returns disk names, in record order

 @example
 ```ts
 attachedDiskNamesOf([{ source: '/projects/p/zones/z/disks/mvm-wt-a' }]); // ['mvm-wt-a']
 ```
 */
export function attachedDiskNamesOf(raw: unknown,): readonly string[] {
  if (!Array.isArray(raw,))
    return [];
  /**
   Disk names read so far.
   */
  const names: string[] = [];
  for (const entry of raw) {
    if (!isRecord(entry,))
      continue;
    /**
     Reference or device name the entry carries, empty when neither is text.
     */
    let reference = '';
    if ((typeof entry.source) === 'string')
      reference = entry.source;
    else if ((typeof entry.deviceName) === 'string')
      reference = entry.deviceName;
    if (reference !== '')
      names.push(basenameOf(reference,),);
  }
  return names;
}

//endregion Field readers
