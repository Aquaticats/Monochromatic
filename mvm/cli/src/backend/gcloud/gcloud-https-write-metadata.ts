/**
 Splitting a gcloud `--metadata` value into Compute Engine metadata items.

 @module
 */

/**
 Separator gcloud's list flags use between entries.
 */
const LIST_SEPARATOR = ',';

/**
 Separator gcloud's `--disk` word uses between key and value.
 */
const KEY_VALUE_SEPARATOR = '=';

/**
 Splits metadata entries separated by a gcloud separator (`^sep^`) or a comma.

 @param value - the `--metadata` value

 @returns `key=value` entries, whole

 @example
 ```ts
 splitMetadataEntries('a=1,b=2');
 ```
 */
export function splitMetadataEntries(value: string,): readonly string[] {
  if (!value.startsWith('^',))
    return value.split(LIST_SEPARATOR,);
  /**
   Position of the closing separator caret.
   */
  const closing = value.indexOf(
    '^',
    1,
  );
  if (closing === (-1))
    return [value,];
  /**
   Separator gcloud chose between entries.
   */
  const separator = value.slice(
    1,
    closing,
  );
  if (separator === '')
    return [value.slice(closing + 1,),];
  return value.slice(closing + 1,)
    .split(separator,);
}

/**
 Turns a `--metadata` value into the API metadata items.

 @param value - the `--metadata` value

 @returns metadata items

 @example
 ```ts
 metadataItems('ssh-keys=ubuntu:ssh-ed25519 AAAA');
 ```
 */
export function metadataItems(value: string,): readonly {
  readonly key: string;
  readonly value: string
}[] {
  return splitMetadataEntries(value,)
    .flatMap(function item(entry,) {
      /**
       Position of the key separator.
       */
      const equals = entry.indexOf(KEY_VALUE_SEPARATOR,);
      if (equals <= 0)
        return [];
      return [{
        key: entry.slice(
          0,
          equals,
        ),
        value: entry.slice(equals + 1,),
      },];
    },);
}
