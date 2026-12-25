/**
 Tests for the notification a settled agent posts.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  NOTIFICATION_BODY_WITHOUT_FOLDER,
  notificationBody,
  settledNotification,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Working folder of one agent, distinct from the folder the next case uses.
 */
const AGENT_FOLDER = '/var/mnt/encrypted/repository/example/.claude/worktrees/agent-7';

/**
 Working folder of a second agent, whose last segment differs from the first.
 */
const OTHER_AGENT_FOLDER = '/var/mnt/encrypted/repository/example/.claude/worktrees/agent-8';

/**
 Folder Pi reports as whitespace only, which must read as absent.
 */
const BLANK_FOLDER = '   ';

/**
 What an agent settled in {@link AGENT_FOLDER} posts: the words the extension has always shown, on the channel the
 owner reads in System Settings, popping up.
 */
const POSTED_FOR_AGENT_FOLDER = {
  appName: 'Pi',
  title: 'Pi agent finished',
  body: `Idle in ${AGENT_FOLDER}`,
  channel: {
    name: 'monochromatic-pi-agent-finished',
    title: 'Pi agent finished',
    description: 'An agent is idle and ready for input',
    icon: '',
    startsWithoutPopUp: false,
  },
} as const;

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: notificationBody.name,
      children: [
        it({
          name: 'names the working folder of the settled agent',
          fn: async () => {
            expect(notificationBody({ folder: AGENT_FOLDER, },),).toBe(`Idle in ${AGENT_FOLDER}`,);
          },
        },),

        it({
          name: 'tells two agents in different folders apart',
          fn: async () => {
            expect(notificationBody({ folder: AGENT_FOLDER, },),).not.toBe(
              notificationBody({ folder: OTHER_AGENT_FOLDER, },),
            );
          },
        },),
      ],
    },),

    describe({
      name: settledNotification.name,
      children: [
        it({
          name: 'keeps the words it always showed and puts them on the channel "Pi agent finished"',
          fn: async () => {
            expect(settledNotification({ folder: AGENT_FOLDER, },),).toStrictEqual(POSTED_FOR_AGENT_FOLDER,);
          },
        },),

        it({
          name: 'surrounding whitespace never reaches the body',
          fn: async () => {
            expect(settledNotification({ folder: `  ${AGENT_FOLDER}\n`, },),).toStrictEqual(POSTED_FOR_AGENT_FOLDER,);
          },
        },),

        it({
          name: 'falls back to the folderless body when no folder is reported',
          fn: async () => {
            expect(settledNotification({},).body,).toBe(NOTIFICATION_BODY_WITHOUT_FOLDER,);
          },
        },),

        it({
          name: 'falls back to the folderless body when the folder is blank',
          fn: async () => {
            expect(settledNotification({ folder: BLANK_FOLDER, },).body,).toBe(NOTIFICATION_BODY_WITHOUT_FOLDER,);
          },
        },),
      ],
    },),
  ],
},);
