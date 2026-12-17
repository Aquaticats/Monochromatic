/**
 The five last assistant messages that runs ended on, each of which was a tool call written out as text: a `bash` call, three `edit`
 calls, one of them after a sentence of prose, and the garbled `runtime` call quoted in issue 7008. The first two are copied whole from
 the driver's own copy of the message, `lastAssistantText` in its run's `summary.json`; the next two are copied from what the package's
 `print-the-whole-final-message-of-a-run` task printed for the message; the fifth is copied whole from issue 7008.

 The first four are each the run's own last answer with the home folder's name in its one path replaced by `someone`, and nothing else
 of it changed.

 The record `doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md` names the run each of the first four came from, and
 says why a copy taken from the summary holds one newline in front of what the task prints: the message's first text part is empty, and
 `textOfParts` joins a message's text parts with a newline. A newline in front is a gap, which the reading of a message takes for
 nothing.

 @module
 */

/**
 The last answer of the run `git-policy-cli-the-starting-and-watching-test-files-name-no-program-file-1`:
 a `bash` call written out as the characters of the model's own call markup, 348 characters long, which never ran.
 */
export const THE_BASH_CALL_WRITTEN_AS_TEXT = `
<｜DSML｜ invoke name="bash">
<<｜place▁holder▁no▁572｜> parameter name="command" string="true">cd /home/someone/Monochromatic/.claude/worktrees/pi-git-policy-cli-the-starting-and-watching-test-files-name-no-program-file && sed -n '1055,1120p' doc/planning/cli-git-source-layout-target-tree-files.md</｜DSML｜ parameter>
</｜DSML｜ invoke>
</｜DSML｜ calls>`;

/**
 The last answer of the run
 `pi-shared-subagent-driver-a-last-answer-that-is-only-call-markup-is-continued-instead-of-ending-the-run-1`:
 an `edit` call written out the same way, 2132 characters long, whose own work that run never made.
 */
export const THE_EDIT_CALL_WRITTEN_AS_TEXT = `
<｜DSML｜ invoke name="edit">
<｜DSML｜ parameter name="edits" string="false">[{"newText": "/**\\n The reply a recovering turn produces here, whose settle is what a woken run waits for.\\n */\\nconst RECOVERED_REPLY_TEXT = 'recovered';\\n\\n/**\\n The last answer of the run \`git-policy-cli-the-starting-and-watching-test-files-name-no-program-file-1\`.\\n\\n Copied from the driver's own copy of that message, \`lastAssistantText\` in that run's \`summary.json\`, which is the text the driver's\\n reading of the message joins: the model wrote a \`bash\` call as the characters of its own call markup, so nothing ran. The record\\n \`doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md\` keeps the message whole and says why this copy holds one\\n newline more than the package's \`print-the-whole-final-message-of-a-run\` task prints.\\n */\\nconst A_CALL_WRITTEN_AS_TEXT = \`__CAPTURE_OF_A_CALL_WRITTEN_AS_TEXT__\`;\\n\\n/**\\n A last answer that is a report quoting call markup inside its prose, which says something about the run and is no answer that is only\\n a call written out as text: the control of the reading's scope, green before the state was read and after it.\\n\\n The markup in it is a stand-in, written here in the shape the capture above holds rather than copied from a run of its own.\\n */\\nconst A_REPORT_QUOTING_CALL_MARKUP = 'The call below was written out as text, so nothing ran:'\\n  + '\\\\n\\\\n'\\n  + '<｜DSML｜ invoke name=\\"bash\\">\\\\n'\\n  + '<｜DSML｜ parameter name=\\"command\\" string=\\"true\\">git status --short</parameter>\\\\n'\\n  + '</｜DSML｜ invoke>\\\\n'\\n  + '\\\\n'\\n  + 'Nothing about the tree changed, and the report is whole.';\\n", "oldText": "/**\\n The reply a recovering turn produces here, whose settle is what a woken run waits for.\\n */\\nconst RECOVERED_REPLY_TEXT = 'recovered';\\n"}]</｜DSML｜ parameter>
<｜DSML｜ parameter name="path" string="true">/home/someone/Monochromatic/.claude/worktrees/pi-pi-shared-subagent-driver-a-last-answer-that-is-only-call-markup-is-continued-instead-of-ending-the-run/package/pi-shared/subagent-driver/src/watch-pi-run.unit.test.ts</｜DSML｜ parameter>
</｜DSML｜ invoke>
</｜DSML｜ calls>`;

/**
 The last answer of the run `pi-shared-subagent-driver-a-last-answer-that-is-only-call-markup-is-continued-instead-of-ending-the-run-2`:
 one sentence of prose, "Now I'll add the imports, the prose constant, the answering connection, and the two controls.", and then an
 `edit` call written out as the characters of the model's own call markup, to the last character of the message, which never ran.
 3675 characters: the 3672 that the package's `print-the-whole-final-message-of-a-run` task printed, with its heading line and the
 newline it ends with taken out, and that the run's `summary.json` keeps, each three characters shorter for the home folder's name. The
 run ended `idle` after 38 turns.
 */
export const THE_EDIT_CALL_AFTER_A_SENTENCE_WRITTEN_AS_TEXT = `Now I'll add the imports, the prose constant, the answering connection, and the two controls.
<｜DSML｜ invoke name="edit">
<｜DSML｜ parameter name="edits" string="false">[{"newText": "import {\\n  ALREADY_PROCESSING_TEXT,\\n  assistantReply,\\n  CORE_ALREADY_PROCESSING_TEXT,\\n  compactionStart,\\n  failedCompaction,\\n  finishedCompaction,\\n  REFUSAL_FOR_SIZE_TEXT,\\n} from './stand-in-pi-records-fixture.ts';\\nimport {\\n  THE_BASH_CALL_WRITTEN_AS_TEXT,\\n  THE_EDIT_CALL_WRITTEN_AS_TEXT,\\n} from './a-call-written-as-text-fixture.ts';\\n\\n/**\\n A last answer that is a report quoting call markup inside its prose, which says something about the run and is no answer that is\\n only a call written out as text: the control of the reading's scope, green before that state was read and after it.\\n\\n The markup in it is a stand-in, written here in the shape the captures of \`a-call-written-as-text-fixture.ts\` hold rather than\\n copied from a run of its own.\\n */\\nconst A_REPORT_QUOTING_CALL_MARKUP = 'The call below was written out as text, so nothing ran:'\\n  + '\\\\n\\\\n'\\n  + '<｜DSML｜ invoke name=\\"bash\\">\\\\n'\\n  + '<｜DSML｜ parameter name=\\"command\\" string=\\"true\\">git status --short</parameter>\\\\n'\\n  + '</｜DSML｜ invoke>\\\\n'\\n  + '\\\\n'\\n  + 'Nothing about the tree changed, and the report is whole.';", "oldText": "import {\\n  ALREADY_PROCESSING_TEXT,\\n  CORE_ALREADY_PROCESSING_TEXT,\\n  compactionStart,\\n  failedCompaction,\\n  finishedCompaction,\\n  REFUSAL_FOR_SIZE_TEXT,\\n} from './stand-in-pi-records-fixture.ts';"}, {"newText": "/**\\n A connection whose every command is answered at once, and whose Pi then writes the call out as text again and settles, which is what a\\n run asked for the call it wrote out does when its agent answers the same way a second time.\\n\\n @param sent - where the messages the watch sends are recorded\\n\\n @param record - the run's record, which the second answer is observed on\\n\\n @param text - what the second answer says\\n\\n @returns the connection a watch reads\\n */\\nfunction connectionWhoseAgentWritesTheCallAgain({\\n  sent,\\n  record,\\n  text,\\n}: {\\n  readonly sent: string[];\\n  readonly record: RecordOfPiRun;\\n  readonly text: string\\n},): ConnectionToPi {\\n  return {\\n    hasExited: () => false,\\n    exitDetails: () => ({}),\\n    write: function write() {\\n      throw new Error('the watch was not expected to write without waiting for an answer',);\\n    },\\n    send: async function send({ command, }: CommandRequest,) {\\n      const { message } = command;\\n      sent.push((typeof message) === 'string' ? message : '',);\\n      // The agent wrote the call out again instead of making it, which is the answer a run whose bound is spent ends on.\\n      observeAnAnswer({\\n        record,\\n        text,\\n      },);\\n      return {\\n        ending: 'answered',\\n        record: { success: true, },\\n      };\\n    },\\n    shutDown: async () => ({ stopped: true, }),\\n  };\\n}\\n\\n/**\\n A connection whose Pi answers the wake with the error it gives a prompt that meets a running agent, and whose own turn then\\n replies and settles, which is the state the wake of 2026-11-19 found.", "oldText": "/**\\n A connection whose Pi answers the wake with the error it gives a prompt that meets a running agent, and whose own turn then\\n replies and settles, which is the state the wake of 2026-11-19 found."}]</｜DSML｜ parameter>
<｜DSML｜ parameter name="path" string="true">/home/someone/Monochromatic/.claude/worktrees/pi-pi-shared-subagent-driver-a-last-answer-that-is-only-call-markup-is-continued-instead-of-ending-the-run/package/pi-shared/subagent-driver/src/watch-pi-run.unit.test.ts</｜DSML｜ parameter>
</｜DSML｜ invoke>
</｜DSML｜ calls>`;

/**
 The last answer of the run `pi-shared-subagent-driver-a-last-answer-that-is-only-call-markup-is-continued-instead-of-ending-the-run-3`:
 an `edit` call written out as the characters of the model's own call markup and nothing else, no word of prose in front of it.
 3578 characters: the 3575 that the same task printed, with its heading line and its closing newline taken out, each three characters
 shorter for the home folder's name; the run's `summary.json` keeps one newline more in front of them, for the reason the page of this
 record gives for the first two. The run ended `idle` after 8 turns.
 */
export const THE_EDIT_CALL_OF_THE_THIRD_RUN_WRITTEN_AS_TEXT = `<｜DSML｜ invoke name="edit">
<｜DSML｜ parameter name="edits" string="false">[{"newText": "import {\\n  ALREADY_PROCESSING_TEXT,\\n  assistantReply,\\n  CORE_ALREADY_PROCESSING_TEXT,\\n  compactionStart,\\n  failedCompaction,\\n  finishedCompaction,\\n  REFUSAL_FOR_SIZE_TEXT,\\n} from './stand-in-pi-records-fixture.ts';\\nimport {\\n  THE_BASH_CALL_WRITTEN_AS_TEXT,\\n  THE_EDIT_CALL_WRITTEN_AS_TEXT,\\n} from './a-call-written-as-text-fixture.ts';\\n\\n/**\\n A last answer that is a report quoting call markup inside its prose, which says something about the run and is no answer that is\\n only a call written out as text: the control of the reading's scope, green before that reading stood and after it.\\n\\n The markup in it is a stand-in, written here in the shape the captures of \`a-call-written-as-text-fixture.ts\` hold rather than\\n copied from a run of its own.\\n */\\nconst A_REPORT_QUOTING_CALL_MARKUP = 'The call below was written out as text, so nothing ran:'\\n  + '\\\\n\\\\n'\\n  + '<｜DSML｜ invoke name=\\"bash\\">\\\\n'\\n  + '<｜DSML｜ parameter name=\\"command\\" string=\\"true\\">git status --short</parameter>\\\\n'\\n  + '</｜DSML｜ invoke>\\\\n'\\n  + '\\\\n'\\n  + 'Nothing about the tree changed, and the report is whole.';", "oldText": "import {\\n  ALREADY_PROCESSING_TEXT,\\n  assistantReply,\\n  CORE_ALREADY_PROCESSING_TEXT,\\n  compactionStart,\\n  failedCompaction,\\n  finishedCompaction,\\n  REFUSAL_FOR_SIZE_TEXT,\\n} from './stand-in-pi-records-fixture.ts';"}, {"newText": "/**\\n A connection whose every command is answered at once, and whose Pi then writes the call out as text again and settles, which is what\\n a run asked for the call it wrote out meets when its agent answers the same way a second time.\\n\\n @param sent - where the messages the watch sends are recorded\\n\\n @param record - the run's record, which the second answer is observed on\\n\\n @param text - what the second answer says\\n\\n @returns the connection a watch reads\\n */\\nfunction connectionWhoseAgentWritesTheCallAgain({\\n  sent,\\n  record,\\n  text,\\n}: {\\n  readonly sent: string[];\\n  readonly record: RecordOfPiRun;\\n  readonly text: string\\n},): ConnectionToPi {\\n  return {\\n    hasExited: () => false,\\n    exitDetails: () => ({}),\\n    write: function write() {\\n      throw new Error('the watch was not expected to write without waiting for an answer',);\\n    },\\n    send: async function send({ command, }: CommandRequest,) {\\n      const { message } = command;\\n      sent.push((typeof message) === 'string' ? message : '',);\\n      // The agent wrote the call out again instead of making it: a reply, and the settle after it.\\n      observeAnAnswer({\\n        record,\\n        text,\\n      },);\\n      return {\\n        ending: 'answered',\\n        record: { success: true, },\\n      };\\n    },\\n    shutDown: async () => ({ stopped: true, }),\\n  };\\n}\\n\\n/**\\n A connection whose Pi answers the wake with the error it gives a prompt that meets a running agent, and whose own turn then\\n replies and settles, which is the state the wake of 2026-11-19 found.", "oldText": "/**\\n A connection whose Pi answers the wake with the error it gives a prompt that meets a running agent, and whose own turn then\\n replies and settles, which is the state the wake of 2026-11-19 found."}]</｜DSML｜ parameter>
<｜DSML｜ parameter name="path" string="true">/home/someone/Monochromatic/.claude/worktrees/pi-pi-shared-subagent-driver-a-last-answer-that-is-only-call-markup-is-continued-instead-of-ending-the-run/package/pi-shared/subagent-driver/src/watch-pi-run.unit.test.ts</｜DSML｜ parameter>
</｜DSML｜ invoke>
</｜DSML｜ calls>`;

/**
 The last answer quoted in issue 7008, whose run ended `idle` after 180 turns on 2026-12-16 because this garbled `runtime` call was
 written out as text: its opening `parameter` element was never written and its `invoke` element carries a `string` attribute, but its
 text ends in closing tags of call markup. Copied whole from the issue.
 */
export const THE_GARBLED_CALL_WRITTEN_AS_TEXT = `<｜DSML｜ invoke name="runtime" string="true">echo</｜DSML｜ parameter>
</｜DSML｜ invoke>
</｜DSML｜ calls>`;
