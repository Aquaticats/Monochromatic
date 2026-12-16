/**
 Button row construction and action event wiring for task-detail.

 Extracted from task-detail-render.ts to keep each file
 under the line-count limit.
 */
import { hDom as h, } from '@monochromatic-dev/hyperscript-core/ts';
import type { Task, } from '../../lib/types.ts';

/**
 Builds the start/stop/complete/delete button row for a task.

 @param task - Task whose state determines button disabled states

 @param isCreate - Whether the detail panel is in create mode

 @param hasUnresolvedBlockers - Whether any listed blocker still awaits completion

 @returns Button row element

 @example
 ```ts
 const row = buildActionButtonRow({ task, isCreate: false });
 shadow.append(row);
 ```
 */
export function buildActionButtonRow(
  {
    task,
    isCreate,
    hasUnresolvedBlockers,
  }: {
    readonly task: Task;
    readonly isCreate: boolean;
    readonly hasUnresolvedBlockers: boolean;
  },
): HTMLElement {
  /**
   Start button attrs; `disabled` is appended when a timer is already running.
   */
  const startAttrs: Record<string, string> = { 'data-action': 'start', };
  if (task.timerStartedAt
    !== undefined)
    startAttrs.disabled = '';
  /**
   Stop button attrs; `disabled` is appended when no timer is running.
   */
  const stopAttrs: Record<string, string> = { 'data-action': 'stop', };
  if (task.timerStartedAt
    === undefined)
    stopAttrs.disabled = '';
  /**
   Complete button attrs; `disabled` is appended when a blocker remains unresolved.
   */
  const completeAttrs: Record<string, string> = { 'data-action': 'complete', };
  if (hasUnresolvedBlockers)
    completeAttrs.disabled = '';

  /**
   Row captured separately so the create-mode hidden flag can be toggled.
   */
  const btnRow = h({
    tag: 'div',
    class: 'btn-row',
    children: [
      h({
        tag: 'button',
        class: 'btn-outline',
        attrs: startAttrs,
        text: 'Start',
      },),
      h({
        tag: 'button',
        class: 'btn-outline',
        attrs: stopAttrs,
        text: 'Stop',
      },),
      h({
        tag: 'button',
        class: 'btn-primary',
        attrs: completeAttrs,
        text: 'Complete',
      },),
      h({
        tag: 'button',
        class: 'btn-outline',
        attrs: { 'data-action': 'delete', },
        text: 'Delete',
      },),
    ],
  },);
  if (isCreate)
    btnRow.dataset
      .hidden = '';
  return btnRow;
}

/**
 Wires one click-delegation handler on the shadow root that dispatches
 `action` custom events from `[data-action]` buttons, reading the current
 title and description inputs from the rendered shadow tree at click time.

 @param shadow - Shadow root to listen on

 @param host - Host element that receives the dispatched events

 @example
 ```ts
 attachActionHandler({ shadow, host });
 ```
 */
export function attachActionHandler(
  {
    shadow,
    host,
  }: {
    readonly shadow: ShadowRoot;
    readonly host: HTMLElement;
  },
): void {
  shadow.addEventListener(
    'click',
    function onAction(event,): void {
      /* oxlint-disable typescript/no-unsafe-type-assertion -- event.target is always an Element in shadow DOM click handlers */
      /**
       Click target narrowed to `HTMLElement` so `closest()` can be invoked.
       */
      const target = event.target as HTMLElement;
      /* oxlint-enable typescript/no-unsafe-type-assertion */
      /**
       Nearest `[data-action]` button ancestor, or `null` when the click was outside any action.
       */
      const button = target.closest<HTMLElement>('[data-action]',);
      if (button === null)
        return;
      /**
       Action name from the button's `data-action` attribute, forwarded to the custom event.
       */
      const { action, } = button.dataset;
      /**
       Current title input from the rendered shadow tree.
       */
      const titleInput = shadow
        .querySelector<HTMLInputElement>('.title-input',);
      /**
       Current description textarea from the rendered shadow tree.
       */
      const descInput = shadow
        .querySelector<HTMLTextAreaElement>('.desc-input',);

      host.dispatchEvent(
        new CustomEvent(
          'action',
          {
            bubbles: true,
            detail: {
              action,
              title: titleInput?.value
                ?? '',
              description: descInput?.value
                ?? '',
            },
          },
        ),
      );
    },
  );
}
