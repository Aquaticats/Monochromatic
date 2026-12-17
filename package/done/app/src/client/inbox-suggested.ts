/**
 Builds the "Suggested" section DOM for the inbox page.
 */
import { hDom as h, } from '@monochromatic-dev/hyperscript-core/ts';
import {
  buildTaskList,
  type InboxPageData,
} from './inbox-builders.ts';

/**
 Creates the suggested-tasks section with a {@link buildTaskList} task list.
 The location and focus controls stay out until a suggestion engine reads them.
 
 @param pageData - Deserialized inbox page data
 
 @param onOpen - Callback to navigate to task detail
 
 @param onComplete - Callback to complete a task
 
 @returns Section heading element containing the suggested tasks UI
 
 @example
 ```ts
 const section = buildSuggestedSection({ pageData, onOpen: handleOpen, onComplete: handleComplete });
 app.prepend(section);
 ```
 */
export function buildSuggestedSection({
  pageData,
  onOpen,
  onComplete,
}: {
  readonly pageData: InboxPageData;
  readonly onOpen: (taskId: string,) => void;
  readonly onComplete: (taskId: string,) => Promise<void>;
},): HTMLElement {
  /**
   Collapsible section heading for the suggested tasks block.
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
      pageData.suggestedTasks
        .length
        === 0
        ? h({
          tag: 'p',
          class: 'empty',
          text: 'No suggestions right now.',
        },)
        : buildTaskList({
          tasks: pageData.suggestedTasks,
          blockedTasksByBlocker: pageData.blockedTasksByBlocker,
          onOpen,
          onToggleComplete: onComplete,
        },),
    ],
  },);

  suggestedSection.append(suggestedContent,);
  return suggestedSection;
}
