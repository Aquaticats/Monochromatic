/**
 Parsing JSON text for the package tests check's manifest reads, naming a malformed text by no value at all.

 Imports only sibling files that import only `node:` modules, because the check chooser runs with the runner's own Node.

 @module
 */

/**
 One JSON text as a parsed value, or nothing when it is not JSON.

 @param text - the JSON text

 @returns the parsed value, or nothing for invalid JSON

 @example
 ```ts
 parsedJsonOf('{}'); // {}
 ```
 */
export function parsedJsonOf(text: string,): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    // A manifest that is not JSON cannot say what changed, so the present rule chooses its package's users.
    void String(error,);
    return undefined;
  }
}
