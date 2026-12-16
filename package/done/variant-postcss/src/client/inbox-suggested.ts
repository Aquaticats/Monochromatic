/**
 Suggested section builder for the Inbox page.
 
 Builds the collapsible "Suggested" section with the suggested task list.
 The location and focus controls stay out until a suggestion engine reads them.
 */
import { hDom as h, } from '@monochromatic-dev/hyperscript-core/ts';
import type {
  BlockedTasksByBlocker,
  Task,
} from '../lib/types.ts';

/**
 Builds the suggested section with controls and task list.
 
 @param suggestedTasks - Tasks to display in the suggested section
 
 @param blockedTasksByBlocker - Map of blocker ID to blocked task links
 
 @param buildTaskList - Function to build a task list element
 
 @returns Suggested section element ready for DOM insertion
 
 @example
 ```ts
 const section = buildSuggestedSection({ suggestedTasks, blockedTasksByBlocker, buildTaskList });
 app.append(section);
 ```
 */
export function buildSuggestedSection(
  {
    suggestedTasks,
    blockedTasksByBlocker,
    buildTaskList,
  }: {
    readonly suggestedTasks: readonly Task[];
    readonly blockedTasksByBlocker: BlockedTasksByBlocker;
    readonly buildTaskList: (
      params: {
        readonly tasks: readonly Task[];
        readonly blockedTasksByBlocker: BlockedTasksByBlocker;
      },
    ) => HTMLUListElement;
  },
): HTMLElement {
  /**
   Collapsible section heading for suggested tasks.
   */
  const suggestedSection = h({
    tag: 'section-heading',
    attrs: {
      icon: '\u2728',
      label: 'Suggested',
    },
  },);

  /**
   Content container for the suggested tasks section.
   */
  const suggestedContent = h({
    tag: 'div',
    style: {
      display: 'flex',
      flexDirection: 'column',
      gap: 'var(--gap)',
    },
    children: [
      suggestedTasks.length
        === 0
        ? h({
          tag: 'p',
          class: 'empty',
          text: 'No tasks yet.',
        },)
        : buildTaskList({
          tasks: suggestedTasks,
          blockedTasksByBlocker,
        },),
    ],
  },);

  suggestedSection.append(suggestedContent,);
  return suggestedSection;
}
