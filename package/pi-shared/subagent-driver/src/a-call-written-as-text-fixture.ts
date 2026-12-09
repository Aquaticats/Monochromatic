/**
 The two last assistant messages a run of 2026-12-08 ended on, each of which was a tool call written out as text: one `bash` call and
 one `edit` call, copied whole from the driver's own copy of the message, `lastAssistantText` in its run's `summary.json`.

 The record `doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md` keeps both messages whole, names the run each came
 from, and says why each copy holds one newline in front of what the package's `print-the-whole-final-message-of-a-run` task prints:
 the message's first text part is empty, and `textOfParts` joins a message's text parts with a newline.

 @module
 */

/**
 The last answer of the run `git-policy-cli-the-starting-and-watching-test-files-name-no-program-file-1`:
 a `bash` call written out as the characters of the model's own call markup, 345 characters long, which never ran.
 */
export const THE_BASH_CALL_WRITTEN_AS_TEXT = `
<｜DSML｜ invoke name="bash">
<<｜place▁holder▁no▁572｜> parameter name="command" string="true">cd /home/user/Monochromatic/.claude/worktrees/pi-git-policy-cli-the-starting-and-watching-test-files-name-no-program-file && sed -n '1055,1120p' doc/planning/cli-git-source-layout-target-tree-files.md</｜DSML｜ parameter>
</｜DSML｜ invoke>
</｜DSML｜ calls>`;

/**
 The last answer of the run
 `pi-shared-subagent-driver-a-last-answer-that-is-only-call-markup-is-continued-instead-of-ending-the-run-1`:
 an `edit` call written out the same way, 2129 characters long, whose own work that run never made.
 */
export const THE_EDIT_CALL_WRITTEN_AS_TEXT = `
<｜DSML｜ invoke name="edit">
<｜DSML｜ parameter name="edits" string="false">[{"newText": "/**\\n The reply a recovering turn produces here, whose settle is what a woken run waits for.\\n */\\nconst RECOVERED_REPLY_TEXT = 'recovered';\\n\\n/**\\n The last answer of the run \`git-policy-cli-the-starting-and-watching-test-files-name-no-program-file-1\`.\\n\\n Copied from the driver's own copy of that message, \`lastAssistantText\` in that run's \`summary.json\`, which is the text the driver's\\n reading of the message joins: the model wrote a \`bash\` call as the characters of its own call markup, so nothing ran. The record\\n \`doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md\` keeps the message whole and says why this copy holds one\\n newline more than the package's \`print-the-whole-final-message-of-a-run\` task prints.\\n */\\nconst A_CALL_WRITTEN_AS_TEXT = \`__CAPTURE_OF_A_CALL_WRITTEN_AS_TEXT__\`;\\n\\n/**\\n A last answer that is a report quoting call markup inside its prose, which says something about the run and is no answer that is only\\n a call written out as text: the control of the reading's scope, green before the state was read and after it.\\n\\n The markup in it is a stand-in, written here in the shape the capture above holds rather than copied from a run of its own.\\n */\\nconst A_REPORT_QUOTING_CALL_MARKUP = 'The call below was written out as text, so nothing ran:'\\n  + '\\\\n\\\\n'\\n  + '<｜DSML｜ invoke name=\\"bash\\">\\\\n'\\n  + '<｜DSML｜ parameter name=\\"command\\" string=\\"true\\">git status --short</parameter>\\\\n'\\n  + '</｜DSML｜ invoke>\\\\n'\\n  + '\\\\n'\\n  + 'Nothing about the tree changed, and the report is whole.';\\n", "oldText": "/**\\n The reply a recovering turn produces here, whose settle is what a woken run waits for.\\n */\\nconst RECOVERED_REPLY_TEXT = 'recovered';\\n"}]</｜DSML｜ parameter>
<｜DSML｜ parameter name="path" string="true">/home/user/Monochromatic/.claude/worktrees/pi-pi-shared-subagent-driver-a-last-answer-that-is-only-call-markup-is-continued-instead-of-ending-the-run/package/pi-shared/subagent-driver/src/watch-pi-run.unit.test.ts</｜DSML｜ parameter>
</｜DSML｜ invoke>
</｜DSML｜ calls>`;
