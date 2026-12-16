/**
 Builds task list markup in which every list child is a list item.
 
 The card factory is passed in so the list structure can be exercised without
 registering the `<task-card>` custom element.
 */
import { hDom as h, } from '@monochromatic-dev/hyperscript-core/ts';
import type {
  BlockedTaskLink,
  Task,
} from '../../lib/types.ts';
import type { TaskCardOptions, } from './task-card-helpers.ts';

/**
 Map of blocker task ID to the tasks it blocks.
 
 Deeply readonly; under `noUncheckedIndexedAccess` an index lookup already
 yields `... | undefined` for blocker IDs with no blocked tasks, so no
 explicit `| undefined` value union (banned by `no-nullish-union`) is needed.
 */
export type BlockedTasksByBlocker = Readonly<
  Record<string, readonly BlockedTaskLink[]>
  >;

/**
 Creates a configured task card element for a list item.
 */
export type CreateTaskCard = (
  params: {
    readonly task: Task;
    readonly options: TaskCardOptions;
  },
) => HTMLElement;

/**
 Wraps a card in the `<li>` a task-list `<ul>` requires for every child.
 
 @param card - Task card element to place inside the list item
 
 @returns List item containing the card
 
 @example
 ```ts
 const item = createTaskListItem(card);
 list.append(item);
 ```
 */
export function createTaskListItem(card: HTMLElement,): HTMLLIElement {
  return h({
    tag: 'li',
    children: [card,],
  },);
}

/**
 Builds a task list with optional blocked-child nesting, rendering each
 task through `createCard` inside a list item.

 @returns UL element whose direct children are LI elements
 
 @example
 ```ts
 const list = buildTaskListItems({ tasks, blockedTasksByBlocker, onOpen, onToggleComplete, createCard });
 app.append(list);
 ```
 */
export function buildTaskListItems(
  {
    tasks,
    blockedTasksByBlocker,
    onOpen,
    onToggleComplete,
    createCard,
  }: {
    readonly tasks: readonly Task[];
    readonly blockedTasksByBlocker: BlockedTasksByBlocker;
    readonly onOpen: (taskId: string,) => void;
    readonly onToggleComplete: (taskId: string,) => Promise<void>;
    readonly createCard: CreateTaskCard;
  },
): HTMLUListElement {
  /**
   Top-level list mutated in-place as the loop appends list items.
   */
  const list = h({
    tag: 'ul',
    class: 'task-list',
  },);

  for (const task of tasks) {
    /**
     Owning list item; blocked tasks are nested inside this item below.
     */
    const item = createTaskListItem(createCard({
      task,
      options: {
        onOpen,
        onToggleComplete,
      },
    },),);

    /**
     Tasks blocked by `task`; empty when nothing depends on it.
     */
    const childLinks = blockedTasksByBlocker[task.id]
      ?? [];
    if (childLinks.length
      > 0) {
      item.append(
        h({
          tag: 'div',
          class: 'task-children',
          children: [
            h({
              tag: 'ul',
              class: 'task-list',
              children: childLinks.map(function buildBlockedItem(childLink,) {
                return createTaskListItem(createCard({
                  task: childLink.task,
                  options: {
                    showBlockedBadge: true,
                    onOpen,
                    onToggleComplete,
                  },
                },),);
              },),
            },),
          ],
        },),
      );
    }
    list.append(item,);
  }

  return list;
}
