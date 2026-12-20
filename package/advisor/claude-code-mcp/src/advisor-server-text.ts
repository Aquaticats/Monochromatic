/**
 Names, descriptions and model-facing guidance of the Claude Code advisor MCP
 server and its one tool.

 @module
 */

//region Constants

/**
 Name of the MCP server.
 */
export const ADVISOR_SERVER_NAME = 'advisor' as const;

/**
 Human-readable server title reported through `server/discover`.
 */
export const ADVISOR_SERVER_TITLE = 'Claude Code advisor' as const;

/**
 Name of the one tool this server exposes.
 */
export const ADVISOR_TOOL_NAME = 'advisor' as const;

/**
 MCP instructions telling the calling model when to call the advisor tool.

 The three decision points are the owner's Q11 wording, and the guidance says
 nothing about waiting while a review runs in the background (Q30).
 */
export const ADVISOR_SERVER_INSTRUCTIONS = 'Use the advisor tool at three decision points: before committing to an approach; when an error keeps recurring; and before declaring the task done. The tool sends the conversation the worker sees now to a fresh reviewer with no tools, in the caller\'s project folder, and returns the review and the model that answered. The reviewer model comes from the owner\'s settings, not from a tool argument.';

/**
 Tool description telling the calling model when to call the advisor tool.

 The three decision points are the owner's Q11 wording, and the guidance says
 nothing about waiting while a review runs in the background (Q30).
 */
export const ADVISOR_TOOL_DESCRIPTION = 'Ask an independent reviewer to review the current Claude Code conversation and return its advice. Call this tool at three decision points: before committing to an approach; when an error keeps recurring; and before declaring the task done. The reviewer reads the conversation you see now, including your thinking and the latest compaction summary, and runs with no tools in your project folder. Pass an optional `question` to focus the review. The reviewer model is chosen by the owner\'s settings and falls back through the configured list.';

/**
 Description of the tool's optional focus question argument.
 */
export const ADVISOR_QUESTION_DESCRIPTION = 'Optional question the reviewer should answer first; omit it for a general review of the conversation.';

/**
 Tool `_meta` asking Claude Code to load the tool without a tool search.
 */
export const ADVISOR_TOOL_META = { 'anthropic/alwaysLoad': true, } as const;

//endregion Constants
