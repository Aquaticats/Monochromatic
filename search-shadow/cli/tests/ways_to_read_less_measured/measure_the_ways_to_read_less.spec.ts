// measure_the_ways_to_read_less.spec.ts
// The spec shape `measure_the_ways_to_read_less.ts` reads and its runtime check.

/**
 One option of one tool in the spec.
 */
export type SpecOption = {
  readonly writtenInTheRow: string;
  readonly arguments: readonly string[];
  readonly theRowQualifiesIt?: string;
};

/**
 One tool run in the spec.
 */
export type SpecRun = {
  readonly tool: string;
  readonly carrier: 'host' | 'container';
  readonly measuredIn: string;
  readonly prefix: readonly string[];
  readonly program: string;
  readonly shadowProgram: string;
  readonly arguments: readonly string[];
  readonly options: readonly SpecOption[];
  readonly placeholders?: Readonly<Record<string, string>>;
};

/**
 The whole spec file.
 */
export type Spec = {
  readonly what: string;
  readonly measuredAt: string;
  readonly cap: number;
  readonly placeholderNote: string;
  readonly placeholders: Readonly<Record<string, string>>;
  readonly home: string;
  readonly path: string;
  readonly tmpdir: string;
  readonly runs: readonly SpecRun[];
};

/**
 Whether a value is a plain non-array object.

 @param value - value to check

 @returns true when the value can be read as a string-keyed record
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Whether a value is an array of strings.

 @param value - value to check

 @returns true when every item is a string
 */
function isStringList(value: unknown,): value is readonly string[] {
  return Array.isArray(value,) && value.every(function isString(item: unknown,): boolean {
    return (typeof item) === 'string';
  },);
}

/**
 Whether a value is a record whose values are all strings.

 @param value - value to check

 @returns true when every property value is a string
 */
function isStringRecord(value: unknown,): value is Readonly<Record<string, string>> {
  if (!isRecord(value,)) {
    return false;
  }
  /**
   Properties of the record.
   */
  const values: unknown[] = Object.values(value,);
  return values.every(
    function isString(item: unknown,): boolean {
      return (typeof item) === 'string';
    },
  );
}

/**
 Whether a value is one option of one tool.

 @param value - value to check

 @returns true when the option has its required fields and types
 */
function isSpecOption(value: unknown,): value is SpecOption {
  if (!isRecord(value,)) {
    return false;
  }
  return ((typeof value.writtenInTheRow) === 'string')
    && isStringList(value.arguments,)
    && ((value.theRowQualifiesIt === undefined)
      || ((typeof value.theRowQualifiesIt) === 'string'));
}

/**
 Whether a value is one tool run of the spec.

 @param value - value to check

 @returns true when the tool run has its required fields and types
 */
function isSpecRun(value: unknown,): value is SpecRun {
  if (!isRecord(value,)) {
    return false;
  }
  return ((typeof value.tool) === 'string')
    && ((value.carrier === 'host') || (value.carrier === 'container'))
    && ((typeof value.measuredIn) === 'string')
    && isStringList(value.prefix,)
    && ((typeof value.program) === 'string')
    && ((typeof value.shadowProgram) === 'string')
    && isStringList(value.arguments,)
    && Array.isArray(value.options,)
    && value.options
      .every(isSpecOption,)
    && ((value.placeholders === undefined) || isStringRecord(value.placeholders,));
}

/**
 Whether a value is the whole spec file.

 @param value - value to check

 @returns true when the value has the spec's fields and types
 */
function isSpec(value: unknown,): value is Spec {
  if (!isRecord(value,)) {
    return false;
  }
  return ((typeof value.what) === 'string')
    && ((typeof value.measuredAt) === 'string')
    && ((typeof value.cap) === 'number')
    && ((typeof value.placeholderNote) === 'string')
    && isStringRecord(value.placeholders,)
    && ((typeof value.home) === 'string')
    && ((typeof value.path) === 'string')
    && ((typeof value.tmpdir) === 'string')
    && Array.isArray(value.runs,)
    && value.runs
      .every(isSpecRun,);
}

/**
 Parses the spec file's text, refusing a value that lacks the spec's fields.

 @param text - JSON text of the spec file

 @returns the checked spec

 @throws Error when the text is not a spec

 @internal
 */
export function parseSpec(text: string,): Spec {
  /**
   Parsed JSON value before its shape is checked.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!isSpec(parsed,)) {
    throw new Error('spec JSON lacks the fields the measurement reads',);
  }
  return parsed;
}
