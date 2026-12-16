/**
 DOM construction for the `<task-card>` Shadow DOM.
 
 Kept apart from the custom element class so the rendered controls can be
 exercised without registering an element, and so each file stays under the
 line-count limit.
 */
import { hDom as h, } from '@monochromatic-dev/hyperscript-core/ts';
import type { Task, } from '../../lib/types.ts';
import {
  buildChipTexts,
  type TaskCardOptions,
} from './task-card-helpers.ts';
import { TASK_CARD_STYLES, } from './task-card-styles.ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

//region Logging

/**
 Logger for this module: a toggle that failed leaves the card in its previous state.
 */
const l = tagged({
  tag: 'done-task-card-render',
  l: logger,
},);

//endregion Logging

/**
 Renders the card content (checkbox, title button, chips) into the shadow root.
 
 @param options - Shadow root, task data, and interaction callbacks
 
 @example
 ```ts
 renderTaskCardContent({ shadow, task, options: { onOpen: openTask } });
 ```
 */
export function renderTaskCardContent(
  {
    shadow,
    task,
    options,
  }: {
    readonly shadow: ShadowRoot;
    readonly task: Task;
    readonly options: TaskCardOptions;
  },
): void {
  /**
   Chip label strings built from the task fields.
   */
  const chipTexts = buildChipTexts(task,);
  /**
   Chip DOM nodes mutated below when the blocked badge needs to be appended.
   */
  const chipElements: HTMLElement[] = chipTexts.map(function toChipElement(text,) {
    return h({
      tag: 'span',
      class: 'chip',
      text,
    },);
  },);
  if (options.showBlockedBadge
    === true) {
    chipElements.push(h({
      tag: 'span',
      class: 'chip blocked',
      text: 'blocked',
    },),);
  }

  shadow
    .replaceChildren(
    h({
      tag: 'style',
      text: TASK_CARD_STYLES,
    },),
    h({
      tag: 'div',
      class: 'row',
      children: [
        h({
          tag: 'button',
          class: 'checkbox',
          attrs: {
            type: 'button',
            title: 'Complete task',
          },
          children: [h({
            tag: 'span',
            class: 'checkbox-box',
          },),],
          on: {
            click: function handleCheckboxClick(event,): void {
              event.stopPropagation();
              /**
               Completion handler supplied by the list, when present.
               */
              const { onToggleComplete, } = options;
              if (onToggleComplete !== undefined) {
                void (async function onCheckboxClickAsync(): Promise<void> {
                  try {
                    await onToggleComplete(task.id,);
                  }
                  catch (error: unknown) {
                    l.error(`toggle complete failed: ${caughtValueText(error,)}`,);
                  }
                })();
              }
            },
          },
        },),
        h({
          tag: 'button',
          class: 'title',
          attrs: { type: 'button', },
          text: task.title,
          on: {
            click: function handleTitleClick(event,): void {
              event.stopPropagation();
              options.onOpen(task.id,);
            },
          },
        },),
      ],
    },),
    h({
      tag: 'div',
      class: 'chips',
      children: chipElements,
    },),
    );
}
