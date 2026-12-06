/**
 Reads and writes the three NUL-separated record shapes one forbidden-strings CI scan moves between its steps.

 Git's `-z` output separates a record from its path with a NUL byte and nothing else, which is what keeps a path holding a
 space, a comma, a quote or a line break in one piece. The steps used to hand these records to each other through files,
 parsing them with `read -r -d ''`; this program parses the same bytes and writes the same shapes, so a run's temporary
 folder and a failing step look as they did.

 @module
 */

/**
 A NUL byte as text, the separator of every record shape here.
 */
const RECORD_SEPARATOR = '\0';

/**
 The colon every diff record's meta fields start with, as `git diff --raw` prints them.
 */
const DIFF_RECORD_PREFIX = ':';

/**
 The tab that ends an index record's meta fields, as `git ls-files --stage` prints them.
 */
const INDEX_META_SEPARATOR = '\t';

/**
 The character that separates the fields of a record's meta line.
 */
const FIELD_SEPARATOR = ' ';

/**
 How many meta fields a `git diff --raw` record holds: old mode, new mode, old object, new object and status.
 */
const DIFF_META_FIELD_COUNT = 5;

/**
 How many meta fields a `git ls-files --stage` record holds: mode, object and stage.
 */
const INDEX_META_FIELD_COUNT = 3;

/**
 How many fields one changed-entry record takes: its meta line and its path.
 */
const FIELDS_PER_ENTRY = 2;

/**
 The status letter a link or gitlink pair carries, which stands where `git diff --raw` puts a change status.
 */
const PAIRED_ENTRY_STATUS = 'A';

/**
 The decoder every record listing is read with: strict, so a byte sequence that is not UTF-8 is a refusal rather than a
 replacement character.
 */
const RECORD_TEXT_DECODER = new TextDecoder(
  'utf-8',
  { fatal: true, }
);

/**
 One record of `git diff --raw --no-renames --diff-filter=ACMRT -z`: the mode each side of the change holds, the object
 each side names, the status letter, and the entry's path.

 The old mode is kept even though a scan reads only the new one, because a record written from it is what the last step
 parses, and the two shapes stay one shape.
 */
export type RawDiffRecord = {
  /**
   The entry's mode in the tree being compared from.
   */
  readonly oldMode: string;
  /**
   The entry's mode in the tree being compared to.
   */
  readonly newMode: string;
  /**
   The object the entry named before the change.
   */
  readonly oldObject: string;
  /**
   The object the entry names after the change.
   */
  readonly newObject: string;
  /**
   The change status letter, such as `M` or `A`.
   */
  readonly status: string;
  /**
   The entry's path, as one string holding whatever bytes Git printed.
   */
  readonly path: string;
};

/**
 One record of `git ls-files --stage -z`: the mode, the object and the stage of the entry the index holds, and its path.
 */
export type RawIndexRecord = {
  /**
   The entry's mode, such as `100644`, `120000` for a link or `160000` for a submodule gitlink.
   */
  readonly mode: string;
  /**
   The object the index records for the entry.
   */
  readonly object: string;
  /**
   The merge stage, `0` for an entry with no conflict.
   */
  readonly stage: string;
  /**
   The entry's path.
   */
  readonly path: string;
};

/**
 Splits a NUL-separated byte stream into its fields.

 @param bytes - What a Git command printed with `-z`

 @returns The fields, in order, without the empty field a trailing NUL leaves

 @example
 ```ts
 const fields = separatorFields({ bytes, }); // [':100644 100644 a b M', 'x.txt']
 ```
 */
export function separatorFields({ bytes, }: { readonly bytes: Buffer; },): readonly string[] {
  /**
   The stream as text, or the refusal {@link recordText} throws when a path in it holds bytes no argument can carry.
   */
  const text = recordText({ bytes, },);
  if (text === '')
    return [];
  /**
   Every field the stream holds, and the empty one its ending separator leaves, which a caller reading pairs drops.
   */
  return text.split(RECORD_SEPARATOR,);
}

/**
 Reads a record listing's bytes as text, refusing bytes that are not UTF-8.

 A repository path can hold any byte but NUL, and a path that is not valid UTF-8 cannot be handed to a program as an
 argument: Node encodes its arguments from a JavaScript string, so such a path would reach the scanner with replacement
 characters in it and be scanned under a name that names no file, which is a silent weakening of the gate. The shell steps
 this program replaced passed the raw bytes through. Refusing says so instead.

 @param bytes - What a Git command printed with `-z`

 @returns The listing as text

 @throws {@link Error} When a path or object name in it holds bytes no program argument can carry

 @example
 ```ts
 const text = recordText({ bytes });
 ```
 */
function recordText({ bytes, }: { readonly bytes: Buffer; },): string {
  try {
    return RECORD_TEXT_DECODER.decode(bytes,);
  }
  catch (error) {
    throw new Error(
      `A Git record listing holds a path or object name whose bytes are not valid UTF-8, and Node can pass a program only arguments it encodes from its own text, so such a path would reach the scanner as a different name. The shell steps this program replaced passed the raw bytes instead. Rename the entry to valid UTF-8, or scan the tree with the scanner binary directly, which reads the raw bytes.`,
      { cause: error },
    );
  }
}

/**
 Reads the meta line of one diff record.

 @param meta - The record's fields, starting with the colon

 @returns The record's modes, objects, status and path

 @throws {@link Error} When the meta line does not hold the five fields `git diff --raw` prints

 @example
 ```ts
 const record = diffRecord({ meta: ':100644 100644 a b M', path: 'x.txt', });
 ```
 */
export function diffRecord(
  {
    meta,
    path,
  }: {
    readonly meta: string;
    readonly path: string;
  },
): RawDiffRecord {
  if (!meta.startsWith(DIFF_RECORD_PREFIX,)) {
    throw new Error(
      `A changed-entry record must start with "${DIFF_RECORD_PREFIX}", and this one starts with "${meta}". The raw changed-entry list this step reads is the one \`git diff --raw --no-renames --diff-filter=ACMRT -z\` wrote; if that step changed shape, this one has to as well.`,
    );
  }
  /**
   The record's five meta fields: old mode, new mode, old object, new object and status.
   */
  const fields = meta.slice(DIFF_RECORD_PREFIX.length,)
    .split(FIELD_SEPARATOR,);
  if (fields.length !== DIFF_META_FIELD_COUNT) {
    throw new Error(
      `A changed-entry record must hold five meta fields and holds ${String(fields.length,)}: "${meta}". The record shape is \`:<old mode> <new mode> <old object> <new object> <status>\`, as \`git diff --raw --no-renames --diff-filter=ACMRT -z\` prints it.`,
    );
  }
  /**
   The fields by name, in the order the record shape fixes them, defaulting to nothing rather than asserting a length
   the check above already proved.
   */
  const [oldMode = '', newMode = '', oldObject = '', newObject = '', status = '',] = fields;
  return {
    oldMode,
    newMode,
    oldObject,
    newObject,
    status,
    path,
  };
}

/**
 Reads every diff record of a raw changed-entry list.

 @param bytes - What `git diff --raw --no-renames --diff-filter=ACMRT -z` printed

 @returns One record per changed entry, in Git's order

 @throws {@link Error} When a record holds no path, which means the list is not the shape this program wrote

 @example
 ```ts
 const records = diffRecords({ bytes, });
 ```
 */
export function diffRecords({ bytes, }: { readonly bytes: Buffer; },): readonly RawDiffRecord[] {
  /**
   The list's fields, alternating one meta line and one path.
   */
  const fields = separatorFields({ bytes, },);
  /**
   One record per meta line and the path after it.
   */
  const records: RawDiffRecord[] = [];
  /**
   The fields without the empty one the list's final separator leaves, which is not a record of its own.
   */
  const pairs = (fields.at(-1,) === '') ? fields.slice(
    0,
    -1,
  ) : fields;
  if ((pairs.length % FIELDS_PER_ENTRY) !== 0) {
    throw new Error(
      `The raw changed-entry list holds ${String(pairs.length,)} NUL-separated fields, and every record needs two, its meta line and its path. The list this step reads is the one \`git diff --raw --no-renames --diff-filter=ACMRT -z\` wrote; if that step changed shape, this one has to as well.`,
    );
  }
  for (let index = 0; index < pairs.length; index += FIELDS_PER_ENTRY) {
    records.push(diffRecord({
      meta: pairs[index] ?? '',
      path: pairs[index + 1] ?? '',
    },),);
  }
  return records;
}

/**
 Reads one record of `git ls-files --stage -z`.

 @param record - `mode`, `object`, `stage`, a tab, then the path, as that command prints one entry

 @returns The record's mode, object, stage and path

 @throws {@link Error} When the record holds no tab before its path

 @example
 ```ts
 const record = indexRecord({ record: '120000 abc 0\tconsumer/uses/base', });
 ```
 */
export function indexRecord({ record, }: { readonly record: string; },): RawIndexRecord {
  /**
   Where the meta fields end and the path starts.
   */
  const metaEnd = record.indexOf(INDEX_META_SEPARATOR,);
  if (metaEnd === (-1)) {
    throw new Error(
      `An index record must hold a tab between its meta fields and its path, and this one holds none: "${record}". The list this step reads is the one \`git ls-files --stage -z\` printed.`,
    );
  }
  /**
   The record's three meta fields: mode, object and stage.
   */
  const metaFields = record.slice(
    0,
    metaEnd,
  )
    .split(FIELD_SEPARATOR,);
  if (metaFields.length !== INDEX_META_FIELD_COUNT) {
    throw new Error(
      `An index record must hold three meta fields and holds ${String(metaFields.length,)}: "${record}". The record shape is \`<mode> <object> <stage>\\t<path>\`, as \`git ls-files --stage -z\` prints it.`,
    );
  }
  return {
    mode: metaFields[0] ?? '',
    object: metaFields[1] ?? '',
    stage: metaFields[2] ?? '',
    path: record.slice(metaEnd + 1,),
  };
}

/**
 Reads every record of an index listing.

 @param bytes - What `git ls-files --stage -z` printed

 @returns One record per index entry

 @example
 ```ts
 const entries = indexRecords({ bytes, });
 ```
 */
export function indexRecords({ bytes, }: { readonly bytes: Buffer; },): readonly RawIndexRecord[] {
  /**
   Every record of the listing, without the empty one its final separator leaves.
   */
  const records = separatorFields({ bytes, },);
  return records.filter(function isRecord(record: string,) {
    return record !== '';
  },)
    .map(function readOne(record: string,) {
      return indexRecord({ record, },);
    },);
}

/**
 Writes one link or gitlink back as a raw-record pair, the shape both the changed list and the index listing are turned
 into for the last step.

 Both object fields carry the entry's one object, and both mode fields its one mode, because a pair describes one tree
 entry that is not changing: the diff shape needs two sides, and a pair has one.

 @param mode - The entry's tree mode

 @param object - The object the entry names

 @param path - The entry's path

 @returns The pair, NUL bytes included, ready to append to the list file

 @example
 ```ts
 const bytes = pairedRecord({ mode: '120000', object: 'abc', path: 'consumer/uses/base', });
 ```
 */
export function pairedRecord(
  {
    mode,
    object,
    path,
  }: {
    readonly mode: string;
    readonly object: string;
    readonly path: string;
  },
): string {
  /**
   The record's meta line, in the order `git diff --raw` prints its fields.
   */
  const meta = [
    DIFF_RECORD_PREFIX,
    mode,
    FIELD_SEPARATOR,
    mode,
    FIELD_SEPARATOR,
    object,
    FIELD_SEPARATOR,
    object,
    FIELD_SEPARATOR,
    PAIRED_ENTRY_STATUS,
  ].join('',);
  return `${meta}${RECORD_SEPARATOR}${path}${RECORD_SEPARATOR}`;
}
