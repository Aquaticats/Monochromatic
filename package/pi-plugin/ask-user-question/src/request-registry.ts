import {
  disposableWithEffect,
  type DisposableWithEffect,
} from '@monochromatic-dev/test-harness-core/ts/process-state.ts';

//region Registry

/**
 Tracks active external-answer controllers for session shutdown cleanup.
 
 @example
 ```ts
 const registry = createRequestRegistry();
 using request = registry.open();
 ```
 */
export type RequestRegistry = {
  /**
   Opens one active request cancellation scope.
   */
  readonly open: () => DisposableWithEffect<'releases'> & {
    readonly signal: AbortSignal;
    readonly abort: () => void;
  };
  /**
   Aborts every active request and empties registry.
   */
  readonly abortAll: () => void;
};

/**
 Creates session-scoped registry for pending answer requests.
 
 @returns request cancellation registry
 
 @example
 ```ts
 const registry = createRequestRegistry();
 registry.abortAll();
 ```
 */
export function createRequestRegistry(): RequestRegistry {
  /**
   Mutable controller set owned by one extension instance.
   */
  const controllers = new Set<AbortController>();
  return {
    open(): DisposableWithEffect<'releases'> & {
      readonly signal: AbortSignal;
      readonly abort: () => void;
    } {
      /**
       Controller cancelled by session shutdown.
       */
      const controller = new AbortController();
      controllers.add(controller,);
      /**
       Scope releases only this request from the registry without cancelling
       its signal.
       */
      const scope = disposableWithEffect({
        effect: 'releases',
        dispose(): void {
          controllers.delete(controller,);
        },
      },);
      return {
        ...scope,
        signal: controller.signal,
        abort(): void {
          controller.abort();
        },
      };
    },
    abortAll(): void {
      for (const controller of controllers)
        controller.abort();
      controllers.clear();
    },
  };
}

//endregion Registry
