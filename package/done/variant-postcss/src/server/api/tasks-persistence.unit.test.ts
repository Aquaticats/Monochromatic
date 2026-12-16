/**
 Regression coverage for task state saved through the REST handlers.

 The handlers and the data layer share one in-memory database for this process,
 so the cases run one at a time and each uses fresh tasks.

 @module
 */

import {
  setTimeout as delay,
} from 'node:timers/promises';
import {
  HTTP_BAD_REQUEST,
  HTTP_CREATED,
  HTTP_OK,
} from '@monochromatic-dev/const-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type { Task, } from '../../../dist/final/node/index.mjs';

/**
 `DB_PATH` this test process inherited, restored once the artifact loaded.
 */
const inheritedDatabasePath = process.env.DB_PATH;

process.env.DB_PATH = ':memory:';

/**
 Handlers and data-access functions under test, loaded from the built artifact.
 */
const {
  getTaskById,
  handleCreateTask,
  handleDeleteTask,
  handleStartTimer,
  handleStopTimer,
  handleUpdateTask,
} = await import('../../../dist/final/node/testing.mjs');

if (inheritedDatabasePath === undefined)
  delete process.env.DB_PATH;
else
  process.env.DB_PATH = inheritedDatabasePath;

/**
 Builds a JSON request against a local API path.
 
 @param path - API path including `/api`
 @param method - HTTP method
 @param body - JSON-serializable request body
 
 @returns Request the handler can read
 */
function jsonRequest(path: string, method: string, body: unknown,): Request {
  return new Request(
    `http://localhost${path}`,
    {
      method,
      headers: { 'Content-Type': 'application/json', },
      body: JSON.stringify(body,),
    },
  );
}

/**
 Creates a task through the create handler and returns the stored task.
 
 @param input - Create payload
 
 @returns Created task read from the handler response
 */
async function createTaskThroughApi(input: Record<string, unknown>,): Promise<Task> {
  /**
   Handler response; the status assertion fails the case before reading its body.
   */
  const response = await handleCreateTask(jsonRequest('/api/tasks', 'POST', input,),);
  expect(response.status,).toBe(HTTP_CREATED,);
  return await response.json() as Task;
}

/**
 Sends a PUT update through the update handler.
 
 @param id - Task UUID
 @param input - Update payload
 
 @returns Handler response
 */
async function updateTaskThroughApi(id: string, input: Record<string, unknown>,): Promise<Response> {
  return handleUpdateTask({
    id,
    req: jsonRequest(`/api/tasks/${id}`, 'PUT', input,),
  },);
}

/**
 Reads a task by id, failing when the row is missing.
 
 @param id - Task UUID
 
 @returns Stored task
 */
async function readTask(id: string,): Promise<Task> {
  /**
   Lookup result; the assertion fails the case when the sentinel comes back.
   */
  const task = await getTaskById(id,);
  expect(typeof task,).toBe('object',);
  return task as Task;
}

await describe({
  name: 'task state saved through the API',
  concurrency: 1,
  children: [
    //region Task creation saves every documented field

    it({
      name: 'stores dueDate, reminders, and blockedBy sent to create',
      fn: async () => {
        /**
         Existing task the new task is blocked by.
         */
        const blocker = await createTaskThroughApi({ title: 'blocker', },);
        /**
         Created task carrying the documented optional fields.
         */
        const task = await createTaskThroughApi({
          title: 'rich task',
          dueDate: '2027-01-15T12:00:00.000Z',
          reminders: ['2027-01-14T09:00:00.000Z',],
          blockedBy: [blocker.id,],
        },);
        expect(task.dueDate,).toBe('2027-01-15T12:00:00.000Z',);
        expect(task.reminders,).toEqual(['2027-01-14T09:00:00.000Z',],);
        expect(task.blockedBy,).toEqual([blocker.id,],);
      },
    },),

    //endregion Task creation saves every documented field

    //region Deleting a task clears references to it

    it({
      name: 'removes the deleted task id from every dependent blockedBy list',
      fn: async () => {
        /**
         Task that will be deleted.
         */
        const blocker = await createTaskThroughApi({ title: 'blocker', },);
        /**
         Task whose blockedBy refers to the blocker.
         */
        const dependent = await createTaskThroughApi({ title: 'dependent', },);
        /**
         Link response; the status assertion fails before deletion below.
         */
        const linkResponse = await updateTaskThroughApi(
          dependent.id,
          { blockedBy: [blocker.id,], },
        );
        expect(linkResponse.status,).toBe(HTTP_OK,);

        /**
         Delete response for the blocker.
         */
        const deleteResponse = await handleDeleteTask(blocker.id,);
        expect(deleteResponse.status,).toBe(HTTP_OK,);

        /**
         Surviving dependent row read back after the blocker is gone.
         */
        const surviving = await readTask(dependent.id,);
        expect(surviving.blockedBy,).toEqual([],);
      },
    },),

    //endregion Deleting a task clears references to it

    //region Update validation and optional-field clearing

    it({
      name: 'rejects a whitespace-only title on update',
      fn: async () => {
        /**
         Task whose title stays unchanged after the refused update.
         */
        const task = await createTaskThroughApi({ title: 'original title', },);
        /**
         Refused update response.
         */
        const response = await updateTaskThroughApi(task.id, { title: '   ', },);
        expect(response.status,).toBe(HTTP_BAD_REQUEST,);
        expect((await readTask(task.id,)).title,).toBe('original title',);
      },
    },),

    it({
      name: 'clears description, dueDate, priority, and complexity on explicit null',
      fn: async () => {
        /**
         Task seeded with every optional scalar field populated.
         */
        const created = await createTaskThroughApi({ title: 'editable task', },);
        /**
         Seed response carrying the populated fields.
         */
        const seedResponse = await updateTaskThroughApi(
          created.id,
          {
            description: 'old description',
            dueDate: '2027-02-01T12:00:00.000Z',
            priority: 'high',
            complexity: 'low',
          },
        );
        expect(seedResponse.status,).toBe(HTTP_OK,);

        /**
         Clear response for an edit save that empties every optional scalar.
         */
        const clearResponse = await updateTaskThroughApi(
          created.id,
          {
            description: null,
            dueDate: null,
            priority: null,
            complexity: null,
          },
        );
        expect(clearResponse.status,).toBe(HTTP_OK,);
        /**
         Task after the clear request.
         */
        const cleared = await clearResponse.json() as Task;
        expect(cleared.description,).toBeUndefined();
        expect(cleared.dueDate,).toBeUndefined();
        expect(cleared.priority,).toBeUndefined();
        expect(cleared.complexity,).toBeUndefined();
      },
    },),

    it({
      name: 'keeps both fields when two updates run concurrently',
      fn: async () => {
        /**
         Task both concurrent updates target.
         */
        const task = await createTaskThroughApi({ title: 'concurrent task', },);
        const [
          titleResponse,
          descriptionResponse,
        ] = await Promise.all([
          updateTaskThroughApi(task.id, { title: 'renamed task', },),
          updateTaskThroughApi(task.id, { description: 'added description', },),
        ],);
        expect(titleResponse.status,).toBe(HTTP_OK,);
        expect(descriptionResponse.status,).toBe(HTTP_OK,);

        /**
         Row read after both updates settled.
         */
        const finalTask = await readTask(task.id,);
        expect(finalTask.title,).toBe('renamed task',);
        expect(finalTask.description,).toBe('added description',);
      },
    },),

    //endregion Update validation and optional-field clearing

    //region Timer state transitions

    it({
      name: 'keeps the first timerStartedAt when start is called twice',
      fn: async () => {
        /**
         Task whose timer is started twice.
         */
        const task = await createTaskThroughApi({ title: 'timer task', },);
        /**
         First start response.
         */
        const firstResponse = await handleStartTimer(task.id,);
        expect(firstResponse.status,).toBe(HTTP_OK,);
        /**
         Task carrying the first start timestamp.
         */
        const firstTask = await firstResponse.json() as Task;
        expect(firstTask.timerStartedAt,).toBeDefined();

        await delay(10,);

        /**
         Second start response; the running interval must continue unchanged.
         */
        const secondResponse = await handleStartTimer(task.id,);
        expect(secondResponse.status,).toBe(HTTP_OK,);
        /**
         Task after the second start request.
         */
        const secondTask = await secondResponse.json() as Task;
        expect(secondTask.timerStartedAt,).toBe(firstTask.timerStartedAt,);
      },
    },),

    it({
      name: 'leaves an idle task unchanged when stop is called with no running timer',
      fn: async () => {
        /**
         Task moved to in_progress without a running timer.
         */
        const task = await createTaskThroughApi({ title: 'idle task', },);
        /**
         Response that sets the status without starting a timer.
         */
        const markedResponse = await updateTaskThroughApi(task.id, { status: 'in_progress', },);
        expect(markedResponse.status,).toBe(HTTP_OK,);
        /**
         Task snapshot before the stray stop request.
         */
        const marked = await markedResponse.json() as Task;
        expect(marked.status,).toBe('in_progress',);

        await delay(10,);

        /**
         Stop response for the task with no running timer.
         */
        const stopResponse = await handleStopTimer(task.id,);
        expect(stopResponse.status,).toBe(HTTP_OK,);
        /**
         Task after the stray stop request.
         */
        const stopped = await stopResponse.json() as Task;
        expect(stopped.status,).toBe('in_progress',);
        expect(stopped.updatedAt,).toBe(marked.updatedAt,);
      },
    },),

    //endregion Timer state transitions
  ],
},);
