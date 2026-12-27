/**
 Characters shared by the fish and PowerShell script readers.

 Keeping one definition per character lets every reader name the same quote,
 escape, comment, or expression opener without repeating the character and its meaning.

 @module
 */

//region Characters

/**
 Quote character whose region is literal except for an escaped or doubled quote.
 */
const SINGLE_QUOTE = "'";

/**
 Quote character whose region expands variables and some substitutions.
 */
const DOUBLE_QUOTE = '"';

/**
 Character that protects the next character or continues a line.
 */
const BACKSLASH = '\\';

/**
 Character that protects the next character or continues a line in PowerShell.
 */
const BACKTICK = '`';

/**
 Character that starts a variable or substitution in both shells.
 */
const DOLLAR_SIGN = '$';

/**
 Character that opens a fish command substitution or a PowerShell expression.
 */
const PARENTHESIS = '(';

/**
 Character that starts a fish or PowerShell line comment when a word has not begun.
 */
const COMMENT_START = '#';

/**
 Character that starts a PowerShell here-string after its quote character.
 */
const HERE_STRING_MARKER = '@';

/**
 Opening delimiter of a PowerShell block comment.
 */
const BLOCK_COMMENT_START = '<#';

/**
 Closing delimiter of a PowerShell block comment.
 */
const BLOCK_COMMENT_END = '#>';

//endregion Characters

export {
  BACKSLASH,
  BACKTICK,
  BLOCK_COMMENT_END,
  BLOCK_COMMENT_START,
  COMMENT_START,
  DOLLAR_SIGN,
  DOUBLE_QUOTE,
  HERE_STRING_MARKER,
  PARENTHESIS,
  SINGLE_QUOTE,
};
