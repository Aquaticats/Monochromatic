/**
 Directory one monochromatic tool keeps its scratch files under.

 Import it by its package name, `@monochromatic-dev/scratch-parent`
 (the built Node entry), or from source as
 `@monochromatic-dev/scratch-parent/ts` inside this workspace.

 It is a small private package of its own because the tools that call it ship:
 shipped code must not depend on the test harness,
 and a scratch folder is not the logger's subject.

 @module
 */

export { scratchParent, } from './scratch-parent.ts';
