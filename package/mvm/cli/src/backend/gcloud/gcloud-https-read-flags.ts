/**
 Checking the gcloud read arguments the HTTPS path understands: any narrowing or
 changing flag it does not know, and any --filter that is not one of the two
 forms mvm writes, makes the read fall back to gcloud.

 Also checks the local test API address, which may name only 127.0.0.1 or
 localhost with an explicit port.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

//region Constants

/**
 Prefix of the label filter mvm writes for stored images.
 */
const LABEL_FILTER_PREFIX = 'labels.';

/**
 Prefix and suffix of the machine type name filter mvm writes.
 */
const NAME_FILTER_PREFIX = 'name=(';

/**
 Separator between two label filter clauses.
 */
const LABEL_FILTER_OR = ' OR ';

/**
 Prefix of the machine-target filter mvm writes for gone-machine operations.
 */
const TARGET_LINK_FILTER_PREFIX = 'targetLink:instances/';

/**
 Largest TCP port number an address may name.
 */
const MAX_PORT_NUMBER = 65_535;

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Filters

/**
 Ownership of a parse result: a parsed form, or that the filter is not one of
 the forms mvm writes.
 */
type ParsedFilter<Value,> =
  | {
    readonly kind: 'ok';
    readonly value: Value
  }
    | {
      readonly kind: 'not-understood'
    };

/**
 Whether a character can appear in a label key gcloud allows.

 @param c - candidate character

 @returns whether the key may carry it
 */
function isLabelKeyChar(c: string,): boolean {
  return ((c >= 'a') && (c <= 'z'))
    || ((c >= 'A') && (c <= 'Z'))
    || ((c >= '0') && (c <= '9'))
    || (c === '_')
    || (c === '-');
}

/**
 Parses a `labels.<key>=<value>` clauses joined by ` OR ` filter, or says it is
 not one of the forms mvm writes.

 @param filter - filter word value

 @returns the label pairs, or that the filter is not understood

 @example
 ```ts
 parseLabelFilter('labels.mvm=true'); // { kind: 'ok', value: [['mvm', 'true']] }
 ```
 */
export function parseLabelFilter(filter: string,): ParsedFilter<readonly (readonly [
  string,
  string,
])[]> {
  if (filter === '')
    return {
      kind: 'ok',
      value: [],
    };
  /**
   Pairs read so far.
   */
  const pairs: (readonly [
    string,
    string,
  ])[] = [];
  for (const part of filter.split(LABEL_FILTER_OR,)) {
    /**
     Trimmed clause.
     */
    const trimmed = part.trim();
    if (!trimmed.startsWith(LABEL_FILTER_PREFIX,))
      return { kind: 'not-understood', };
    /**
     Position of the value separator.
     */
    const equals = trimmed.indexOf(
      '=',
      LABEL_FILTER_PREFIX.length,
    );
    if (equals <= LABEL_FILTER_PREFIX.length)
      return { kind: 'not-understood', };
    /**
     Label key of this clause.
     */
    const key = trimmed.slice(
      LABEL_FILTER_PREFIX.length,
      equals,
    );
    if (!key.split('',)
      .every(isLabelKeyChar,))
      return { kind: 'not-understood', };
    /**
     Label value of this clause.
     */
    const value = trimmed.slice(equals + 1,);
    if ((value === '') || value.includes(' ',))
      return { kind: 'not-understood', };
    pairs.push([
      key,
      value,
    ],);
  }
  return {
    kind: 'ok',
    value: pairs,
  };
}

/**
 Whether a word can stand as a machine name in a targetLink filter.

 @param name - candidate machine name

 @returns whether every character is allowed in a Compute Engine name
 */
function isMachineNameInFilter(name: string,): boolean {
  return (name !== '')
    && name.split('',)
      .every(function machineNameChar(c,) {
        return ((c >= 'a') && (c <= 'z'))
          || ((c >= '0') && (c <= '9'))
          || (c === '-');
      },);
}

/**
 Whether a filter asks for one machine's operations by its target link.

 @param filter - filter word value

 @returns whether it is the form mvm writes for a gone machine

 @example
 ```ts
 isGoneMachineFilter('targetLink:instances/mvm-dev'); // true
 ```
 */
function isGoneMachineFilter(filter: string,): boolean {
  if (!filter.startsWith(TARGET_LINK_FILTER_PREFIX,))
    return false;
  return isMachineNameInFilter(filter.slice(TARGET_LINK_FILTER_PREFIX.length,),);
}

/**
 Whether a word can stand as a machine type name in the filter.

 @param name - candidate name

 @returns whether every character is a lowercase letter, digit or hyphen
 */
function isTypeName(name: string,): boolean {
  return (name !== '')
    && name.split('',)
      .every(function typeNameChar(c,) {
        return ((c >= 'a') && (c <= 'z'))
          || ((c >= '0') && (c <= '9'))
          || (c === '-');
      },);
}

/**
 Parses a `name=(a b)` machine type name filter, or says it is not that form.

 @param filter - filter word value

 @returns the names, or that the filter is not understood

 @example
 ```ts
 parseMachineTypeFilter('name=(n4-highcpu-4)'); // { kind: 'ok', value: ['n4-highcpu-4'] }
 ```
 */
export function parseMachineTypeFilter(filter: string,): ParsedFilter<readonly string[]> {
  if (filter === '')
    return {
      kind: 'ok',
      value: [],
    };
  if ((!filter.startsWith(NAME_FILTER_PREFIX,)) || (!filter.endsWith(')',)))
    return { kind: 'not-understood', };
  /**
   Names collected from the filter.
   */
  const names: string[] = [];
  /**
   Name collected so far.
   */
  const state = { name: '', };
  for (const c of filter.slice(
    NAME_FILTER_PREFIX.length,
    -1,
  )) {
    /**
     Whether this character separates two names.
     */
    const isSeparator = (c === ' ')
      || (c === '\t')
      || (c === '\n')
      || (c === '\r');
    if (isSeparator) {
      if (state.name !== '') {
        names.push(state.name,);
        state.name = '';
      }
    }
    else {
      state.name += c;
    }
  }
  if (state.name !== '')
    names.push(state.name,);
  if ((names.length === 0) || (!names.every(isTypeName,)))
    return { kind: 'not-understood', };
  return {
    kind: 'ok',
    value: names,
  };
}

//endregion Filters

//region Arguments

/**
 Flags each read kind may carry, beyond the `--project` and `--format` words
 handled separately.
 */
const ALLOWED_FLAGS: Readonly<Record<string, readonly string[]>> = {
  'disks:describe': ['zone',],
  'disks:get': ['zone',],
  'disks:list': ['zones',],
  'images:describe-from-family': [],
  'images:list': ['no-standard-images'],
  'instances:describe': ['zone',],
  'instances:get': ['zone',],
  'instances:list': [
    'zones',
    'verbosity',
  ],
  'machine-types:list': [
    'zones',
    'verbosity'
  ],
  'operations:list': [
    'zones',
    'verbosity'
  ],
  'regions:describe': [],
  'routers:list': [],
  'zones:list': [],
};

/**
 Checks every word of a read's arguments against the forms the HTTPS path
 understands, including the filters it understands.

 @param args - gcloud words after the executable

 @param resource - resource word

 @param verb - verb word

 @returns a safe reason to fall back, or empty text when understood

 @example
 ```ts
 readArgumentFallback({ args, resource: 'zones', verb: 'list' });
 ```
 */
export function readArgumentFallback({
  args,
  resource,
  verb,
}: {
  readonly args: readonly string[];
  readonly resource: string;
  readonly verb: string;
},): string {
  /**
   Flags allowed for this read besides project and format.
   */
  const allowed = ALLOWED_FLAGS[`${resource}:${verb}`] ?? [];
  /**
   Position of the first argument after the resource and verb words.
   */
  const firstFlag = 3;
  /**
   Whether the command has a positional resource name after its words.
   */
  const hasName = [
    'describe',
    'describe-from-family',
    'get',
  ].includes(verb,);
  /**
   Whether an images list asks for project images only.
   */
  const state = { projectImagesOnly: !((resource === 'images') && (verb === 'list')), };
  for (let index = firstFlag; index < args.length; index += 1) {
    /**
     Word at the cursor.
     */
    const word = args[index] ?? '';
    if (!word.startsWith('--',)) {
      if (hasName && (index === firstFlag)
        && (!word.startsWith('-',)))
        continue;
      return `the ${resource} ${verb} read carries a word this HTTPS path does not understand`;
    }
    /**
     Flag name and inline value after the dashes.
     */
    const equals = word.indexOf('=',);
    /**
     Flag name without its value.
     */
    const name = word.slice(
      2,
      (equals === (-1)) ? undefined : equals,
    );
    /**
     Inline value, empty when the flag has none.
     */
    const value = (equals === (-1)) ? '' : word.slice(equals + 1,);
    if ((name === 'project') || (name === 'format'))
      continue;
    if ((name === 'filter') && ((resource === 'images') || (resource === 'machine-types'))) {
      /**
       Parsed filter of the form this read uses.
       */
      const parsed = (resource === 'images')
        ? parseLabelFilter(value,)
        : parseMachineTypeFilter(value,);
      if (parsed.kind === 'not-understood')
        return `the ${resource} ${verb} read carries a --filter this HTTPS path does not understand`;
      continue;
    }
    if ((name === 'filter')
      && (resource === 'operations')
      && (verb === 'list')) {
      if (!isGoneMachineFilter(value))
        return `the ${resource} ${verb} read carries a --filter this HTTPS path does not understand`;
      continue;
    }
    if (!allowed.includes(name,))
      return `the ${resource} ${verb} read carries --${name}, which this HTTPS path does not understand`;
    if (name === 'no-standard-images') {
      state.projectImagesOnly = true;
      continue;
    }
    if ((name === 'verbosity') && (value !== 'warning'))
      return `the ${resource} ${verb} read carries --verbosity=${value}, which this HTTPS path does not understand`;
    if (value === '')
      return `the ${resource} ${verb} read carries --${name} without a value this HTTPS path does not understand`;
  }
  if (!state.projectImagesOnly)
    return 'the images list read does not ask for project images only, which this HTTPS path does not understand';
  return '';
}

//endregion Arguments

//region Local test address

/**
 Whether a URL names a local test server: http on 127.0.0.1 or localhost with
 an explicit port, and no credentials or query.

 @param value - address the variable names

 @returns whether a made-up test token may be sent to it

 @example
 ```ts
 isLocalComputeApiUrl('http://127.0.0.1:8080/compute/v1'); // true
 ```
 */
export function isLocalComputeApiUrl(value: string,): boolean {
  try {
    /**
     Parsed address.
     */
    const url = new URL(value,);
    if (url.protocol !== 'http:')
      return false;
    if ((url.hostname !== '127.0.0.1') && (url.hostname !== 'localhost'))
      return false;
    if ((url.port === '') || (url.username !== '')
      || (url.password !== '')
      || (url.search !== ''))
      return false;
    /**
     Port number of the address.
     */
    const port = Number(url.port,);
    return Number.isInteger(port,) && (port > 0)
      && (port <= MAX_PORT_NUMBER);
  }
  catch (error: unknown) {
    l.debug(`a local compute API address could not be parsed: ${caughtValueText(error,)}`,);
    return false;
  }
}

//endregion Local test address
