/**
 Autofill controller for the `<task-detail>` component.
 
 Manages debounced AI metadata suggestion requests with abort support and
 loading state tracking. Reads and writes the host component's metadata
 through callbacks so it never mutates a borrowed object.
 */
import type {
  TaskComplexity,
  TaskPriority,
} from '../../lib/types.ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import {
  AUTOFILL_DEBOUNCE_MS,
  type AutofillResult,
  METADATA_UNSET,
  type MetadataState,
} from './task-detail-types.ts';
import { api, } from '../lib/api.ts';

//region Logging

/**
 Logger for this module: the component reports a suggestion request that failed for a reason other than its own abort.
 */
const l = tagged({
  tag: 'done-task-detail-autofill',
  l: logger,
},);

//endregion Logging

/**
 Sentinel for "no debounce timer is scheduled".
 */
const NO_TIMER: unique symbol = Symbol('autofill debounce timer currently not scheduled',);

/**
 Sentinel for "no request is in flight".
 */
const NO_ABORT: unique symbol = Symbol('autofill request abort controller currently absent',);

/**
 Callback interface for the autofill controller to read and update the host component.
 */
export type AutofillCallbacks = {
  /**
   Returns current metadata values.
   */
  readonly getState: () => MetadataState;
  /**
   Applies new metadata values; omitted fields are left unchanged.
   */
  readonly setState: (
    update: {
      readonly tags?: readonly string[];
      readonly locations?: readonly string[];
      readonly priority?: TaskPriority;
      readonly complexity?: TaskComplexity;
    },
  ) => void;
  /**
   Refreshes the pill display.
   */
  readonly updateDisplay: () => void;
};

/**
 Public surface returned by `createAutofillController`.
 */
export type AutofillController = {
  /**
   Debounces an autofill request for the given title.
   */
  readonly request: (title: string,) => void;
  /**
   Whether an autofill request is currently in flight.
   */
  readonly loading: boolean;
  /**
   Field names that were filled by the most recent AI suggestion.
   */
  readonly autofilled: ReadonlySet<string>;
  /**
   Clears the autofilled-field tracking set and any pending request.
   */
  readonly clearAutofilled: () => void;
};

/**
 Creates a debounced autofill controller.
 
 Delegates display and state reads/writes to the host via `callbacks`,
 keeping its own mutable timer/abort/loading state in the closure.
 
 @param callbacks - Host component callbacks
 
 @returns Controller surface for the host to drive
 
 @example
 ```ts
 const autofill = createAutofillController(callbacks);
 autofill.request('Buy groceries');
 ```
 */
export function createAutofillController(callbacks: AutofillCallbacks,): AutofillController {
  /**
   Mutable controller state captured by the closures below.
   */
  const state: {
    readonly autofilled: Set<string>;
    loading: boolean;
    timer: ReturnType<typeof setTimeout> | typeof NO_TIMER;
    abort: AbortController | typeof NO_ABORT;
  } = {
    autofilled: new Set<string>(),
    loading: false,
    timer: NO_TIMER,
    abort: NO_ABORT,
  };

  /**
   Sends an autofill request and merges results into empty metadata fields.
   
   @param title - Trimmed title text
   */
  async function fetchSuggestions(title: string,): Promise<void> {
    /**
     Captured locally so the abort signal can be reused for the in-flight check and abort.
     */
    const controller = new AbortController();
    state.abort = controller;
    state.loading = true;
    callbacks.updateDisplay();

    try {
      /**
       Suggested metadata from the shared API client, which shows a toast and
       throws on a rejected request, so a 429 or 500 reaches the person instead
       of leaving the field silently empty.
       */
      const result = await api<AutofillResult>({
        path: 'api/ai/autofill',
        options: {
          method: 'POST',
          body: JSON.stringify({ title, },),
          signal: controller.signal,
        },
      },);
      if (state.abort
        !== controller)
        return;

      state.autofilled
        .clear();
      /**
       Current field values from the host so empty-field merging can be done.
       */
      const current = callbacks.getState();
      /**
       Patch accumulating only fields that were empty before the AI suggestion.
       */
      const update: {
        tags?: readonly string[];
        locations?: readonly string[];
        priority?: TaskPriority;
        complexity?: TaskComplexity;
      } = {};

      if ((result.tags
        .length
        > 0) && (current.tags
          .length
          === 0)) {
        update.tags = result.tags;
        state.autofilled
          .add('tags',);
      }
      if ((result.locations
        .length
        > 0) && (current.locations
          .length
          === 0)) {
        update.locations = result.locations;
        state.autofilled
          .add('locations',);
      }
      if ((result.priority
        !== undefined) && (current.priority
          === METADATA_UNSET)) {
        update.priority = result.priority;
        state.autofilled
          .add('priority',);
      }
      if ((result.complexity
        !== undefined) && (current.complexity
          === METADATA_UNSET)) {
        update.complexity = result.complexity;
        state.autofilled
          .add('complexity',);
      }

      callbacks.setState(update,);
    }
    catch (error: unknown) {
      if (state.abort
        !== controller)
        return;
      if (!((error instanceof DOMException) && (error.name
        === 'AbortError'))) {
        l.error(`autofill request failed: ${caughtValueText(error,)}`,);
      }
    }

    if (state.abort
      !== controller)
      return;
    state.abort = NO_ABORT;
    state.loading = false;
    callbacks.updateDisplay();
  }

  /**
   Debounces an autofill request.
   
   @param title - Current title input value
   */
  function request(title: string,): void {
    if (state.timer
      !== NO_TIMER)
      clearTimeout(state.timer,);
    if (state.abort
      !== NO_ABORT) {
      state.abort
        .abort();
      state.abort = NO_ABORT;
      state.loading = false;
      callbacks.updateDisplay();
    }
    if (title.trim()
      .length
      === 0)
      return;

    state.timer = setTimeout(
      function triggerAutofill(): void {
        void fetchSuggestions(title.trim(),);
      },
      AUTOFILL_DEBOUNCE_MS,
    );
  }

  /**
   Clears the autofilled-field tracking set and cancels any pending request.
   */
  function clearAutofilled(): void {
    if (state.timer
      !== NO_TIMER) {
      clearTimeout(state.timer,);
      state.timer = NO_TIMER;
    }
    if (state.abort
      !== NO_ABORT) {
      state.abort
        .abort();
      state.abort = NO_ABORT;
    }
    state.loading = false;
    state.autofilled
      .clear();
  }

  return {
    request,
    /**
     Whether an autofill request is currently in flight.
     */
    get loading(): boolean {
      return state.loading;
    },
    /**
     Field names filled by the most recent AI suggestion.
     */
    get autofilled(): ReadonlySet<string> {
      return state.autofilled;
    },
    clearAutofilled,
  };
}
