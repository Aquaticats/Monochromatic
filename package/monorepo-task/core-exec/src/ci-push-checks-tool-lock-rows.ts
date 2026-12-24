/**
 The rows of the repository's tool lock a check depends on, read by content: the lock changes many times a day, and most
 of its tools decide nothing about most checks.

 Imports nothing, because the push-checks plan runs it on the runner's own Node before any dependency is installed.

 @module
 */

/**
 The entries of some tools of the lock, as one text, or nothing when the lock cannot be read.

 @param text - the tool lock's text

 @param names - the tools whose rows matter

 @returns the rows as JSON text, or an empty string for a text that is no tool lock

 @example
 ```ts
 toolRowsOf({ text: '{"tools":{"rust":{"version":"nightly-2026-12-24"}}}', names: ['rust'] });
 ```
 */
export function toolRowsOf({
  text,
  names,
}: {
  readonly text: string;
  readonly names: readonly string[];
},): string {
  try {
    /**
     The lock as a value.
     */
    const lock: unknown = JSON.parse(text,);
    if (((typeof lock) !== 'object') || (lock === null)
      || (!('tools' in lock))) return '';
    /**
     The lock's tool rows.
     */
    const { tools, } = lock;
    if (((typeof tools) !== 'object') || (tools === null)) return '';
    return JSON.stringify(names.map(function rowOf(name: string,): unknown {
      return Reflect.get(
        tools,
        name,
      ) ?? null;
    },),);
  }
  catch (error) {
    // A lock that is not JSON reads as no tool lock, which the caller answers by checking everything.
    void String(error,);
    return '';
  }
}
