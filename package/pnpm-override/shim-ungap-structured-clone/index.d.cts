/**
 Re-export of the runtime's native `structuredClone`.

 The declared surface is the default call with one value argument, which is all this workspace consumes;
 upstream's `lossy` and `json` options and `serialize` and `deserialize` named exports are intentionally omitted.
 */
declare const _: <T,>(value: T,) => T;
export = _;
