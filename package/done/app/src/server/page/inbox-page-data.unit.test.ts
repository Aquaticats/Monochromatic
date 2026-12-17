/**
 The inbox page data keeps Suggested distinct from the unranked All list.
 *
 * @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type { Task, } from '../../../dist/final/node/index.mjs';
import { inboxPageData, } from '../../../dist/final/node/index.mjs';

/**
 Builds a minimal inbox task for the page-data cases.
 *
 * @param id - Task identifier
 *
 * @param title - Task title
 *
 * @returns Task shaped like a database row
 *
 * @example
 * ```ts
 * const task = inboxTask('task-1', 'Buy milk');
 * ```
 */
function inboxTask(id: string, title: string,): Task {
  return {
    id,
    title,
    tags: [],
    locations: [],
    reminders: [],
    blockedBy: [],
    trackedTime: 0,
    status: 'inbox',
    source: 'local',
    createdAt: '2026-12-16T00:00:00.000Z',
    updatedAt: '2026-12-16T00:00:00.000Z',
  };
}

await describe({
  name: inboxPageData.name,
  children: [
    it({
      name: 'serves every inbox task under All and leaves Suggested empty until a ranking engine exists',
      fn: async () => {
        const tasks = [
          inboxTask('task-newer', 'Newer task',),
          inboxTask('task-older', 'Older task',),
        ];
        const pageData = inboxPageData({
          inboxTasks: tasks,
          blockedTasksByBlocker: {},
        },);
        expect(pageData.allTasks,).toEqual(tasks,);
        expect(pageData.suggestedTasks,).toEqual([],);
      },
    },),
  ],
},);
