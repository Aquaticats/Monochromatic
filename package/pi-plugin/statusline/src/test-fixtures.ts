/**
 Test harness helpers for pi-statusline extension registration checks.

 The fake Pi host is the shared one:
 `createFakeExtensionHost()` from
 `@monochromatic-dev/pi-shared-extension-verification`, which the extension's
 verification calls too. This package used to carry a member-by-member copy of
 its own, and the two copies drifted from every other plugin's; what stays here
 is what only pi-statusline's cases need, the provider-response and session-start
 events and the extension context whose footer status the cases read back.

 @module
 */

import type {
  AfterProviderResponseEvent,
  ExtensionContext,
  ExtensionHandler,
  SessionStartEvent,
} from '@earendil-works/pi-coding-agent';

//region Types

/**
 Captured `after_provider_response` handler signature.
 */
export type AfterProviderResponseHandler = ExtensionHandler<AfterProviderResponseEvent>;

/**
 Captured `session_start` handler signature.
 */
export type SessionStartHandler = ExtensionHandler<SessionStartEvent>;

/**
 Fake extension context harness with status writes.
 */
type FakeExtensionContextHarness = {
  /**
   Mock Pi extension context.
   */
  readonly ctx: ExtensionContext;
  /**
   Status values keyed by extension status key.
   */
  readonly statuses: Map<string, string>;
};

//endregion Types

//region Events and context

/**
 Creates provider response event with supplied headers.
 
 @param headers - provider response headers
 
 @returns after-provider-response event
 
 @example
 ```ts
 createAfterProviderResponseEvent({});
 ```
 */
function createAfterProviderResponseEvent(
  headers: Readonly<Record<string, string>>,
): AfterProviderResponseEvent {
  return {
    type: 'after_provider_response',
    status: 200,
    headers: {
      ...headers,
    },
  } satisfies AfterProviderResponseEvent;
}

/**
 Creates session-start event.
 
 @returns session-start event
 
 @example
 ```ts
 createSessionStartEvent();
 ```
 */
function createSessionStartEvent(): SessionStartEvent {
  return {
    type: 'session_start',
    reason: 'startup',
  } satisfies SessionStartEvent;
}

/**
 Creates fake extension context with status capture.
 
 @param hasUI - whether context should report UI availability
 
 @returns {@link FakeExtensionContextHarness}
 
 @example
 ```ts
 const { ctx, statuses } = createExtensionContext();
 ```
 */
function createExtensionContext(hasUI = true,): FakeExtensionContextHarness {
  /**
   Captured footer status writes.
   */
  const statuses = new Map<string, string>();
  /**
   Minimal extension context with UI methods used by pi-statusline.
   */
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- Test double provides the context properties used by pi-statusline and intentionally omits unrelated Pi APIs.
  const ctx = {
    hasUI,
    ui: {
      setStatus(
        key: string,
        value?: string,
      ): void {
        if (value === undefined) {
          statuses.delete(key,);
          return;
        }

        statuses.set(
          key,
          value,
        );
      },
      theme: {
        fg(
          color: string,
          text: string,
        ): string {
          return `<${color}>${text}</${color}>`;
        },
      },
    },
  } as unknown as ExtensionContext;

  return {
    ctx,
    statuses,
  };
}

//endregion Events and context

export {
  createAfterProviderResponseEvent,
  createExtensionContext,
  createSessionStartEvent,
};
export type {
  FakeExtensionContextHarness,
};
