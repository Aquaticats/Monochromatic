// `@types/sinon` 22.0.1 published an `index.d.mts` that only default-exported
// the runtime namespace, so named imports of `sinon` members failed under
// TypeScript (TS2614) while working at runtime and under oxlint's resolver.
// `@types/sinon` 22.0.2 exports this named surface itself; the declarations below
// restate it for every program that includes this file via the
// `/// <reference path>` in `sinon.ts`.
// See doc/troubleshooting/sinon-types-esm-named-imports.md.

import sinon from 'sinon';

declare module 'sinon' {
  export const createSandbox: typeof sinon.createSandbox;
  export const match: typeof sinon.match;
  export type SinonMatcher = sinon.SinonMatcher;
  export type SinonSandbox = sinon.SinonSandbox;
  export type SinonSandboxConfig = sinon.SinonSandboxConfig;
  export type SinonSpy = sinon.SinonSpy;
  export type SinonStub = sinon.SinonStub;
}
