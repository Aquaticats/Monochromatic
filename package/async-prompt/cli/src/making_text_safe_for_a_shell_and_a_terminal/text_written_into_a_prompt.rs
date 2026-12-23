//! What:
//! Prepares a prompt's text for the shell that will receive it.
//! Why:
//! The text is made visible before layout,
//! and at the point it is written each shell's prompt syntax could read part of it as code or another character.
//! Colour and boldness arrive as ANSI SGR escape sequences that cover no columns,
//! so each shell's line editor needs them marked (or already skips them).
//! Bash receives the text through a shell variable named in `PS1`,
//! zsh receives it in `PROMPT` with each `%` doubled,
//! and fish and PowerShell receive it unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // text_written_into_a_prompt.ts
//! export function writtenIntoPrompt(shell: PromptShell, text: string): string;
//! ```

/// Import the shell whose prompt receives the text.
/// What:
/// `PromptShell` is the closed choice of bash,
/// zsh,
/// fish and PowerShell defined in this folder.
/// Why:
/// The function below picks its rule by this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type PromptShell } from './shell_whose_prompt_receives_text.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the SGR sequence finder.
/// What:
/// `style_sequence_length` gives the byte length of one ANSI SGR sequence at the start of text.
/// Why:
/// Style bytes must be wrapped in each shell's non-printing markers while visible text is escaped separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { styleSequenceLength } from './style_sequence_in_prompt_text.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::style_sequence_in_prompt_text::style_sequence_length;

/// What:
/// The two control bytes GNU Readline treats as the start and end of non-printing prompt text.
/// `char` is one Unicode scalar value (sibling:
/// `u8`,
/// one byte);
/// `char` is used because it is appended with `String::push`.
/// Why:
/// Bash reads the prompt variable's bytes through Readline,
/// and Readline's own documentation names these two markers.
/// In GNU Readline's manual,
/// function `rl_set_prompt` (the section on `rl_expand_prompt` and the prompt),
/// applications bracket sequences that take no screen space with
/// `RL_PROMPT_START_IGNORE` and `RL_PROMPT_END_IGNORE`,
/// "declared in readline.h as '\001' and '\002',
/// respectively",
/// and warn that without them redisplay produces screen contents that do not match the line buffer
/// (`/usr/share/doc/readline/readline.html`,
/// lines 3594 to 3607;
/// `/usr/include/readline/readline.h`,
/// lines 908 and 909).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READLINE_START_IGNORE = '\x01';
/// ```
const READLINE_START_IGNORE: char = '\u{1}';

/// What:
/// The end marker paired with `READLINE_START_IGNORE`.
/// `char` is used because it is appended with `String::push`.
/// Why:
/// It closes the non-printing span Readline skips when it counts prompt width
/// (same source as `READLINE_START_IGNORE`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READLINE_END_IGNORE = '\x02';
/// ```
const READLINE_END_IGNORE: char = '\u{2}';

/// What:
/// Zsh's `%{` opener for a literal escape sequence that takes no cursor columns.
/// `&str` is a borrowed fixed text slice (sibling:
/// `String`,
/// owned and growable).
/// Why:
/// Zsh's `PROMPT` counts `%{...%}` as zero width;
/// `zshmisc(1)`,
/// section `Prompt Expansion`,
/// `%{...%}` says:
/// "Include a string as a literal escape sequence.
/// The string within the braces should not change the cursor position."
/// (read from `/usr/share/man/man1/zshmisc.1.gz`,
/// lines 2622 to 2625 of its rendered form).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZSH_STYLE_START = '%{';
/// ```
const ZSH_STYLE_START: &str = "%{";

/// What:
/// Zsh's `%}` closer paired with `ZSH_STYLE_START`.
/// `&str` is borrowed fixed text.
/// Why:
/// It ends the zero-width span Zsh's prompt counter skips
/// (same source as `ZSH_STYLE_START`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZSH_STYLE_END = '%}';
/// ```
const ZSH_STYLE_END: &str = "%}";

/// What:
/// `fn written_into_prompt(shell: PromptShell, text: &str) -> String` returns `text`
/// prepared for placement in `shell`'s prompt.
/// `PromptShell` is copied in by value because it is a Copy enum.
/// `&str` is the borrowed text it reads (sibling:
/// `String`,
/// which owns its characters);
/// `String` is the owned result it returns (sibling:
/// `&str`,
/// which cannot outlive its source).
/// Why:
/// The caller writes the result into bash's prompt variable or `PS1`,
/// zsh's `PROMPT`,
/// a fish prompt function or a PowerShell prompt function.
/// Bash receives the visible text unchanged:
/// the hook of piece 4 sets a shell variable to the returned text and names that variable in `PS1`,
/// as `/usr/share/git/completion/git-prompt.sh` lines 437 to 450 tells Git's own prompt to do:
///
/// ```text
/// If the shell would expand the contents of PS1 when drawing
/// the prompt, a raw ref name must not be included in PS1.
/// ...
/// Instead, the ref name should be placed in a separate global
/// variable (in the __git_ps1_* namespace to avoid colliding
/// with the user's environment) and that variable should be
/// referenced from PS1.  For example:
///
///     __git_ps1_foo=$(do_something_to_get_ref_name)
///     PS1="...stuff...\${__git_ps1_foo}...stuff..."
/// ```
///
/// Bash expands that variable once,
/// and it neither decodes backslash escapes nor expands `$` or backquotes inside its value.
/// Escaping `$` as `\$` in `PS1` is not used,
/// because a root probe on 2026-12-20 with bash 5.3 through `${PS1@P}` showed:
///
/// ```text
/// as root in a container: PS1='a\$b' gives a#b, and PS1='a\$(echo HACKED)b' gives a#(echo HACKED)b;
/// as a normal user: a$b and a$(echo HACKED)b;
/// PS1='a\044(echo HACKED)b' gives aHACKEDb for both:
/// an octal escape is decoded and then expanded, so it runs the command.
/// ```
///
/// Zsh doubles `%` because `PROMPT` reads `%` escapes,
/// and our text is never subject to `PROMPT_SUBST`.
/// Fish's prompt layout counts a sequence beginning with ESC as width 0:
/// fish-shell 4.9.3 `src/screen.rs`,
/// lines 1706 to 1715 in `measure_run_from`,
/// says "This is the start of an escape code;
/// we assume it has width 0",
/// and `escape_code_length` recognizes CSI sequences ending in `m` (lines 1543 to 1557),
/// so fish needs no marker around styles.
/// PowerShell's PSReadLine counts a CSI sequence ending in `m` as zero width:
/// PSReadLine v2.4.5 `PSReadLine/Render.Helper.cs`,
/// lines 49 to 72,
/// `LengthInBufferCells`,
/// skips `0x1b` `[` through the next `m`,
/// and `PSReadLine/Render.cs`,
/// lines 42 to 64,
/// repeats that skip for physical line counting;
/// so PowerShell needs no marker either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writtenIntoPrompt(shell: PromptShell, text: string): string
/// ```
pub fn written_into_prompt(
    shell: PromptShell,
    text: &str,
) -> String {
    // What:
    // `String::with_capacity(text.len())` makes an empty owned string with room for the input's bytes.
    // Its sibling `String::new()` reserves nothing;
    // the input length is a cheap lower bound because escapes and markers add bytes.
    // Why:
    // The loop copies the text in pieces as it finds style sequences and shell escapes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let out = '';
    // ```
    let mut out: String = String::with_capacity(text.len());
    // What:
    // `rest` is the borrowed, not-yet-copied suffix of `text`;
    // `&str` is a borrowed slice (sibling: `String`, owned).
    // Why:
    // Each turn consumes one style sequence or one character from the start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rest = text;
    // ```
    let mut rest: &str = text;
    // What:
    // `while !rest.is_empty()` repeats until every byte has been copied.
    // Why:
    // Style sequences and ordinary characters are handled in one left-to-right pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (rest.length > 0) { ... }
    // ```
    while !rest.is_empty() {
        // What:
        // `style_sequence_length(rest)` answers `Option<usize>`:
        // the byte length when `rest` starts with an SGR style sequence, or `None` otherwise.
        // `if let Some(sequence_length) = ...` enters the block only for a style sequence.
        // Why:
        // Style bytes must not have their text escaped, and each shell marks them differently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sequenceLength = styleSequenceLength(rest);
        // if (sequenceLength !== undefined) { ... }
        // ```
        if let Some(sequence_length) = style_sequence_length(rest) {
            // What:
            // `&rest[..sequence_length]` borrows the whole SGR sequence bytes as one slice.
            // Why:
            // The sequence is copied as one unit into the marked span.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const sequence = rest.slice(0, sequenceLength);
            // ```
            let sequence: &str = &rest[..sequence_length];
            // What:
            // `match shell` picks this shell's non-printing marker or none.
            // Why:
            // Each shell's own reader counts the style bytes differently.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // switch (shell) { ... }
            // ```
            match shell {
                // What:
                // `PromptShell::Bash` appends Readline's start marker, the sequence, and its end marker.
                // Why:
                // Bash's line editor then counts the style bytes as zero columns
                // through the variable route the hook uses.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // case 'bash': out += '\x01' + sequence + '\x02'; break;
                // ```
                PromptShell::Bash => {
                    // What: appends Readline's start-of-non-printing marker.
                    // Why: It tells the line editor the style bytes take no columns.
                    out.push(READLINE_START_IGNORE);
                    // `out.push_str(sequence)` copies the style bytes into the result.
                    out.push_str(sequence);
                    // What: appends Readline's end-of-non-printing marker.
                    // Why: It closes the span the editor must skip.
                    out.push(READLINE_END_IGNORE);
                }
                // What:
                // `PromptShell::Zsh` appends `%{`, the sequence, and `%}`.
                // Why:
                // Zsh's `PROMPT` counter reads that pair as a zero-width escape sequence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // case 'zsh': out += '%{' + sequence + '%}'; break;
                // ```
                PromptShell::Zsh => {
                    // What: appends zsh's zero-width prompt-opener text.
                    // Why: Zsh's prompt expansion counts this span as zero columns.
                    out.push_str(ZSH_STYLE_START);
                    // `out.push_str(sequence)` copies the style bytes into the marked span.
                    out.push_str(sequence);
                    // What: appends zsh's zero-width prompt-closer text.
                    // Why: It ends the span zsh leaves out of cursor movement.
                    out.push_str(ZSH_STYLE_END);
                }
                // What:
                // `PromptShell::Fish | PromptShell::PowerShell` appends the sequence unchanged.
                // Why:
                // Fish's prompt layout and PSReadLine both recognize CSI SGR sequences as zero width themselves.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // case 'fish': case 'powershell': out += sequence; break;
                // ```
                PromptShell::Fish | PromptShell::PowerShell => {
                    // `out.push_str(sequence)` copies the style bytes unchanged for this shell.
                    out.push_str(sequence);
                }
            }
            // `rest = &rest[sequence_length..]` advances past the copied style sequence.
            rest = &rest[sequence_length..];
            // `continue` skips the ordinary-character branch for the rest of this turn.
            continue;
        }
        // What:
        // `rest.chars().next()` reads the first character of the remaining text.
        // `let Some(character) = ... else { break; }` binds it or leaves the loop;
        // the else branch is unreachable on non-empty `rest`.
        // Why:
        // Ordinary text is escaped one character at a time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const character = rest[0];
        // ```
        let Some(character) = rest.chars().next() else {
            break;
        };
        // What:
        // `match shell` uses the shell's rule for a visible character.
        // `character == '%'` in zsh doubles it; every other shell copies it unchanged.
        // Why:
        // Zsh's `PROMPT` reads `%` as a prompt escape, while the other shells evaluate nothing in their prompt text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (shell === 'zsh' && character === '%') out += '%%';
        // else out += character;
        // ```
        match shell {
            // What:
            // `PromptShell::Zsh` doubles a `%` and copies any other character unchanged.
            // Why:
            // `%%` shows one literal percent sign in zsh's `PROMPT`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'zsh':
            //   if (character === '%') out += '%%'; else out += character;
            //   break;
            // ```
            PromptShell::Zsh => {
                // `if character == '%'` tests whether this character starts a zsh prompt escape.
                if character == '%' {
                    // What: `out.push_str("%%")` appends two percent signs for one in the text.
                    // Why: zsh reads `%%` as one literal percent sign.
                    out.push_str("%%");
                } else {
                    // What: `out.push(character)` copies a non-percent character unchanged.
                    // Why: zsh reads no prompt escape from it.
                    out.push(character);
                }
            }
            // What:
            // `PromptShell::Bash`, `PromptShell::Fish` and `PromptShell::PowerShell`
            // copy the character unchanged.
            // Why:
            // Bash expands only the variable's value as literal text,
            // and fish and PowerShell print the text without evaluating it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // default: out += character; break;
            // ```
            PromptShell::Bash | PromptShell::Fish | PromptShell::PowerShell => {
                // `out.push(character)` copies this character unchanged for these shells.
                out.push(character);
            }
        }
        // `rest = &rest[character.len_utf8()..]` advances past the copied character's bytes.
        rest = &rest[character.len_utf8()..];
    }
    // What:
    // `return out;` hands the encoded owned text back to the caller.
    // Why:
    // The crate denies implicit returns and the caller writes this text into the shell's prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out;
    // ```
    return out;
}
