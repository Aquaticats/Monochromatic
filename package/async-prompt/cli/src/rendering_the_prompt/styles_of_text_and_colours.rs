//! What:
//! Turns a Starship style string such as `"cyan bold"` or `"208 bold"` into ANSI SGR bytes.
//! Why:
//! The owner chose Starship 1.28.0's default look,
//! whose styles name colours and attributes as words;
//! the prompt writes those as terminal escape sequences,
//! and an old slow value adds the dim attribute to the same style.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // styles_of_text_and_colours.ts
//! type TextStyle = { foreground?: Color; background?: Color; bold: boolean; dimmed: boolean };
//! function styleFromStarship(text: string): TextStyle;
//! function paint(text: string, style: TextStyle, dimmed: boolean): string;
//! ```

/// What:
/// One colour a Starship style string can name.
/// The named variants are the eight ordinary and eight bright ANSI colours,
/// `Fixed(u8)` is the 256-colour palette (siblings:
/// the named colours and `Rgb`),
/// and `Rgb(u8, u8, u8)` is one 24-bit colour (siblings:
/// `Fixed(u8)` and named colours).
/// `u8` holds one channel value 0 to 255 (siblings:
/// `u16`,
/// `u32`).
/// Why:
/// Starship defaults use named colours,
/// 256-colour numbers (`149`,
/// `208`,
/// `105`) and one hex colour (`#0093A7`),
/// all of which become one SGR parameter sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Color =
///   | 'black' | 'red' | 'green' | 'yellow' | 'blue' | 'purple' | 'cyan' | 'white'
///   | 'bright-cyan'
///   | { kind: 'fixed'; index: number }
///   | { kind: 'rgb'; red: number; green: number; blue: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Color {
    /// ANSI black (foreground 30).
    Black,
    /// ANSI red (foreground 31).
    Red,
    /// ANSI green (foreground 32).
    Green,
    /// ANSI yellow (foreground 33).
    Yellow,
    /// ANSI blue (foreground 34).
    Blue,
    /// ANSI purple/magenta (foreground 35),
    /// which Starship calls `purple`.
    Purple,
    /// ANSI cyan (foreground 36).
    Cyan,
    /// ANSI white (foreground 37).
    White,
    /// ANSI bright cyan (foreground 96).
    BrightCyan,
    /// One entry of the 256-colour palette.
    Fixed(
        /// Palette index 0 to 255.
        u8,
    ),
    /// One 24-bit colour from its three channel values.
    Rgb(
        /// Red channel 0 to 255.
        u8,
        /// Green channel 0 to 255.
        u8,
        /// Blue channel 0 to 255.
        u8,
    ),
}

/// What:
/// The attributes and colours of one styled run of prompt text.
/// `bool` fields are plain flags (siblings:
/// `Option<()>` or bitsets would add no value);
/// `Option<Color>` is either a colour or none,
/// because no colour means the terminal default.
/// Why:
/// One parsed style is applied to each segment's visible text,
/// and a dimmed old value reuses the same style with `dimmed` set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TextStyle = {
///   foreground?: Color;
///   background?: Color;
///   bold: boolean;
///   dimmed: boolean;
/// };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TextStyle {
    /// The foreground colour,
    /// or the terminal's default when absent.
    foreground: Option<Color>,
    /// The background colour,
    /// or the terminal's default when absent.
    background: Option<Color>,
    /// Whether the text is bold (SGR 1).
    bold: bool,
    /// Whether the text is faint (SGR 2).
    dimmed: bool,
}

/// What:
/// Parses one colour word or number from a Starship style string.
/// `&str` is the borrowed token (sibling:
/// `String`,
/// owned);
/// `Option<Color>` is the parsed colour or nothing for an unknown token.
/// Why:
/// Every colour in the Starship default style strings goes through this one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseColor(token: string): Color | undefined {
///   if (/^#?[0-9a-f]{6}$/.test(token)) { ... }
///   if (/^\d+$/.test(token)) return { kind: 'fixed', index: Number(token) };
///   switch (token) { ... }
/// }
/// ```
fn parse_color(token: &str) -> Option<Color> {
    // What:
    // `token.strip_prefix('#')` removes the hash from a hex colour when present.
    // `let Some(hex)` takes the remaining text; `else` returns no colour.
    // Why:
    // Only hex colours start with `#`, and the remaining six digits name the channels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (token.startsWith('#')) { ... }
    // ```
    if let Some(hex) = token.strip_prefix('#') {
        // `hex.len() == 6` checks for `RRGGBB` with no alpha byte.
        if hex.len() == 6 {
            // What:
            // `u8::from_str_radix(&hex[0..2], 16)` reads one two-digit channel;
            // `.ok()` drops the parse error and `?` returns `None` from this function when it fails.
            // Why:
            // Each pair of hex digits is one channel value 0 to 255.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const red = parseInt(hex.slice(0, 2), 16);
            // if (Number.isNaN(red)) return undefined;
            // ```
            let red: u8 = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let green: u8 = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let blue: u8 = u8::from_str_radix(&hex[4..6], 16).ok()?;
            // What:
            // `Some(Color::Rgb(red, green, blue))` wraps the three channel values as a present colour.
            // Why:
            // Starship's `#0093A7` is written to the terminal as `38;2;r;g;b`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'rgb', red, green, blue };
            // ```
            return Some(Color::Rgb(red, green, blue));
        }
        // `None` means a malformed hex token names no colour.
        return None;
    }
    // What:
    // `token.parse::<u8>()` tries to read a 256-palette index;
    // `.ok()` turns failure into `None`, and `if let Some(index)` wraps a valid index.
    // Why:
    // Starship writes fixed colours as bare numbers (`149`, `208`, `105`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (/^\d+$/.test(token)) return { kind: 'fixed', index: Number(token) };
    // ```
    if let Ok(index) = token.parse::<u8>() {
        // `Some(Color::Fixed(index))` wraps the palette index as a present colour.
        return Some(Color::Fixed(index));
    }
    // What:
    // `match token` maps every named colour Starship uses to its named variant;
    // the `_` arm returns `None` for anything else.
    // Why:
    // Named colours cover the rest of the default styles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (token) { case 'red': return 'red'; ... default: return undefined; }
    // ```
    return match token {
        "black" => Some(Color::Black),
        "red" => Some(Color::Red),
        "green" => Some(Color::Green),
        "yellow" => Some(Color::Yellow),
        "blue" => Some(Color::Blue),
        "purple" | "magenta" => Some(Color::Purple),
        "cyan" => Some(Color::Cyan),
        "white" => Some(Color::White),
        "bright-cyan" => Some(Color::BrightCyan),
        _other => None,
    };
}

/// What:
/// Parses one Starship style string into a `TextStyle`.
/// `&str` is borrowed style text;
/// `TextStyle` is the owned value with optional colour values.
/// Why:
/// Every segment look names its Starship style string once,
/// and this function turns it into SGR attributes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function styleFromStarship(text: string): TextStyle {
///   let style = { bold: false, dimmed: false };
///   for (const token of text.toLowerCase().split(/\\s+/)) { ... }
///   return style;
/// }
/// ```
pub fn style_from_starship(text: &str) -> TextStyle {
    // `TextStyle::default()` starts a style with no colour, not bold and not dimmed.
    // Its sibling struct literal would spell every absent default out.
    // Why:
    // Each token in the style string turns on one attribute or sets one colour.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let style: TextStyle = { bold: false, dimmed: false };
    // ```
    let mut style: TextStyle = TextStyle::default();
    // `for token in text.split_whitespace()` walks the space-separated tokens.
    // Why:
    // Starship style strings such as `"cyan bold"` are a list of words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const token of text.toLowerCase().split(/\\s+/)) { ... }
    // ```
    for token in text.split_whitespace() {
        // `token.to_lowercase()` creates an owned lowercase copy; `.as_str()` borrows it.
        // Why:
        // Starship style strings are case-insensitive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lower = token.toLowerCase();
        // ```
        let lower: String = token.to_lowercase();
        // What:
        // `match lower.as_str()` picks the attribute or colour word.
        // `"bold"` sets `bold`, `"dimmed"` sets `dimmed`,
        // and any other word is tried as a colour with `parse_color`.
        // Why:
        // That covers every token in the Starship default styles this package uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (lower) {
        //   case 'bold': style.bold = true; break;
        //   case 'dimmed': style.dimmed = true; break;
        //   default: { const color = parseColor(lower); if (color) style.foreground = color; }
        // }
        // ```
        match lower.as_str() {
            "bold" => {
                // What: `style.bold = true` turns the bold attribute on.
                // Why: SGR 1 makes the segment's text bold.
                style.bold = true;
            }
            "dimmed" => {
                // What: `style.dimmed = true` turns the faint attribute on.
                // Why: SGR 2 makes the segment's text dim, which Starship uses for some defaults and old values.
                style.dimmed = true;
            }
            _colour_word => {
                // What:
                // `parse_color(_colour_word)` answers `Option<Color>`;
                // `if let Some(colour)` sets the foreground when the token names one.
                // Why:
                // A bare colour word in a Starship style is the foreground colour.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const color = parseColor(lower);
                // if (color !== undefined) style.foreground = color;
                // ```
                if let Some(colour) = parse_color(_colour_word) {
                    // `style.foreground = Some(colour)` stores the parsed foreground colour.
                    style.foreground = Some(colour);
                }
            }
        }
    }
    // `return style;` hands the parsed style back explicitly.
    // Why:
    // The caller paints text with it or copies it with `dimmed` set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return style;
    // ```
    return style;
}

/// What:
/// Returns a copy of a style with the dim attribute turned on.
/// `TextStyle` is copied because it is a small Copy value (siblings:
/// `&TextStyle`,
/// borrowed,
/// or `&mut TextStyle`,
/// changed in place).
/// Why:
/// An old slow-segment value keeps its own colour and boldness and only adds faintness.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withDimmed(style: TextStyle): TextStyle {
///   return { ...style, dimmed: true };
/// }
/// ```
#[must_use]
pub fn with_dimmed(style: TextStyle) -> TextStyle {
    // What:
    // `TextStyle { dimmed: true, ..style }` copies every field from `style`
    // and writes `true` into `dimmed`; the tail expression returns it.
    // Why:
    // The old value must keep its own foreground colour and boldness while gaining faintness.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ...style, dimmed: true };
    // ```
    return TextStyle {
        dimmed: true,
        ..style
    };
}

/// What:
/// Appends one foreground colour's SGR parameter to `parameters`.
/// `&mut String` is a mutable loan of the parameter list (sibling:
/// `String`,
/// moved in and returned).
/// `Option<Color>` is the colour or none.
/// Why:
/// The foreground colour is one part of the complete SGR sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendForeground(parameters: string[], color: Color): void {
///   ...
/// }
/// ```
fn append_foreground(
    parameters: &mut String,
    colour: Color,
) {
    // What:
    // `match colour` writes that colour's SGR parameter into `parameters`.
    // Named colours use their standard foreground numbers, fixed uses `38;5;N`,
    // and RGB uses `38;2;R;G;B`.
    // Why:
    // These are the terminal's standard colour codes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (colour) { ... }
    // ```
    match colour {
        Color::Black => parameters.push_str("30"),
        Color::Red => parameters.push_str("31"),
        Color::Green => parameters.push_str("32"),
        Color::Yellow => parameters.push_str("33"),
        Color::Blue => parameters.push_str("34"),
        Color::Purple => parameters.push_str("35"),
        Color::Cyan => parameters.push_str("36"),
        Color::White => parameters.push_str("37"),
        Color::BrightCyan => parameters.push_str("96"),
        // What:
        // `Color::Fixed(index)` writes the 256-colour foreground introducer and the index;
        // `{index}` formats the copied `u8` in decimal.
        // Why:
        // Starship's `149`, `208` and `105` colours use SGR `38;5;N`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parameters.push(`38;5;${index}`);
        // ```
        Color::Fixed(index) => {
            // `parameters.push_str(&format!("38;5;{index}"))` appends the fixed-colour parameter.
            parameters.push_str(&format!("38;5;{index}"));
        }
        // What:
        // `Color::Rgb(red, green, blue)` writes the 24-bit foreground introducer and three channels;
        // `{red}`, `{green}` and `{blue}` format each copied `u8` in decimal.
        // Why:
        // Starship's `#0093A7` typst style uses SGR `38;2;R;G;B`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parameters.push(`38;2;${red};${green};${blue}`);
        // ```
        Color::Rgb(red, green, blue) => {
            // `parameters.push_str(&format!("38;2;{red};{green};{blue}"))` appends the RGB parameter.
            parameters.push_str(&format!("38;2;{red};{green};{blue}"));
        }
    }
}

/// What:
/// Builds the bytes that turn one text style on,
/// or nothing for an unstyled one.
/// `TextStyle` is copied because it is a small Copy value (sibling:
/// `&TextStyle`,
/// borrowed).
/// `Option<String>` is the SGR sequence or nothing for plain text
/// (sibling:
/// `String`,
/// whose empty value could not tell absent from an empty sequence).
/// Why:
/// `paint` wraps text with this on the left and a reset on the right.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sgrPrefix(style: TextStyle): string | undefined {
///   const parts: string[] = [];
///   if (style.bold) parts.push('1');
///   if (style.dimmed) parts.push('2');
///   if (style.foreground) parts.push(fgCode(style.foreground));
///   if (style.background) parts.push(bgCode(style.background));
///   return parts.length === 0 ? undefined : `\x1b[${parts.join(';')}m`;
/// }
/// ```
fn sgr_prefix(style: TextStyle) -> Option<String> {
    // `String::new()` starts an empty parameter list.
    // Why:
    // Attributes and colours append their parameter separated by `;`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let parameters = '';
    // ```
    let mut parameters: String = String::new();
    // What:
    // `if style.bold` tests the bold flag; a non-empty list already gets a `;` before the next parameter.
    // Why:
    // SGR parameters are semicolon-separated and order does not change their meaning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (style.bold) parameters += (parameters ? ';' : '') + '1';
    // ```
    if style.bold {
        // `if !parameters.is_empty()` separates this parameter from an earlier one.
        if !parameters.is_empty() {
            // `parameters.push(';')` appends the separator between SGR parameters.
            parameters.push(';');
        }
        // `parameters.push('1')` appends the bold SGR parameter.
        parameters.push('1');
    }
    // `if style.dimmed` tests the faint flag.
    if style.dimmed {
        // `if !parameters.is_empty()` adds a separator only when a parameter came before.
        if !parameters.is_empty() {
            // `parameters.push(';')` appends the separator between SGR parameters.
            parameters.push(';');
        }
        // `parameters.push('2')` appends the faint SGR parameter.
        parameters.push('2');
    }
    // What:
    // `if let Some(colour) = style.foreground` runs when a foreground colour is present.
    // Why:
    // The foreground parameter comes before any background parameter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (style.foreground) { ... }
    // ```
    if let Some(colour) = style.foreground {
        // `if !parameters.is_empty()` adds a separator before the colour parameter.
        if !parameters.is_empty() {
            // `parameters.push(';')` appends the separator between SGR parameters.
            parameters.push(';');
        }
        // `append_foreground(&mut parameters, colour)` writes the colour's parameter into the list.
        append_foreground(&mut parameters, colour);
    }
    // What:
    // `if let Some(colour) = style.background` runs when a background colour is present.
    // Why:
    // No Starship default used here sets a background, but a parsed style may still hold one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (style.background) { ... }
    // ```
    if let Some(colour) = style.background {
        // `if !parameters.is_empty()` adds a separator before the background parameter.
        if !parameters.is_empty() {
            // `parameters.push(';')` appends the separator between SGR parameters.
            parameters.push(';');
        }
        // What:
        // `match colour` writes the matching background SGR parameter, 40 to 47 or 106 for bright cyan,
        // and 48;5;N or 48;2;R;G;B for fixed and RGB colours.
        // Why:
        // Background codes differ from foreground codes for every colour kind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // same shape as appendForeground, with 4x codes
        // ```
        match colour {
            Color::Black => parameters.push_str("40"),
            Color::Red => parameters.push_str("41"),
            Color::Green => parameters.push_str("42"),
            Color::Yellow => parameters.push_str("43"),
            Color::Blue => parameters.push_str("44"),
            Color::Purple => parameters.push_str("45"),
            Color::Cyan => parameters.push_str("46"),
            Color::White => parameters.push_str("47"),
            Color::BrightCyan => parameters.push_str("106"),
            Color::Fixed(index) => {
                // `format!` builds the 256-colour background parameter.
                parameters.push_str(&format!("48;5;{index}"));
            }
            Color::Rgb(red, green, blue) => {
                // `format!` builds the 24-bit background parameter.
                parameters.push_str(&format!("48;2;{red};{green};{blue}"));
            }
        }
    }
    // What:
    // `if parameters.is_empty()` tests whether the style asks for nothing.
    // Why:
    // Plain text is written with no escape bytes at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parameters === '') return undefined;
    // ```
    if parameters.is_empty() {
        // What: `None` means this style has no visible effect.
        // Why: `paint` then copies the text with no escape bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:
    // `Some(format!("\\x1b[{parameters}m"))` builds the complete SGR sequence as an owned `String`.
    // Why:
    // A terminal reads `ESC [` then parameters then `m`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `\x1b[${parameters}m`;
    // ```
    return Some(format!("\x1b[{parameters}m"));
}

/// What:
/// Returns `text` wrapped in the ANSI SGR bytes for `style`,
/// adding the dim attribute when `dimmed` is true.
/// `&str` is borrowed text (sibling:
/// `String`,
/// owned);
/// `TextStyle` is copied;
/// `bool` is true for an old slow value;
/// `String` is the owned painted text (sibling:
/// `&str`,
/// borrowed).
/// Why:
/// Every styled segment and every dimmed last value goes through this one painting step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paint(text: string, style: TextStyle, dimmed: boolean): string {
///   const finalStyle = dimmed ? { ...style, dimmed: true } : style;
///   const prefix = sgrPrefix(finalStyle);
///   return prefix === undefined ? text : prefix + text + '\x1b[0m';
/// }
/// ```
pub fn paint(
    text: &str,
    style: TextStyle,
    dimmed: bool,
) -> String {
    // What:
    // `if text.is_empty()` tests for no characters to paint.
    // Why:
    // An empty run needs no escape bytes and keeps its width zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (text === '') return '';
    // ```
    if text.is_empty() {
        // `String::new()` is the empty owned result.
        return String::new();
    }
    // What:
    // `if dimmed { with_dimmed(style) } else { style }` picks the final style,
    // adding faintness only for an old value.
    // Why:
    // The fresh value keeps Starship's own style, while the old one adds the dim attribute.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finalStyle = dimmed ? withDimmed(style) : style;
    // ```
    let final_style: TextStyle = if dimmed { with_dimmed(style) } else { style };
    // What:
    // `sgr_prefix(final_style)` returns `Option<String>`; `Some(prefix)` is the opening escape bytes.
    // Why:
    // Plain text with no attributes or colours is copied without escapes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = sgrPrefix(finalStyle);
    // ```
    match sgr_prefix(final_style) {
        // What: `Some(prefix)` is the opening SGR sequence for this style.
        // Why: The text sits between that sequence and a reset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return prefix + text + '\x1b[0m';
        // ```
        Some(prefix) => {
            // `String::new()` starts the result; the two pushes append prefix, text and reset.
            let mut painted: String = String::new();
            painted.push_str(&prefix);
            painted.push_str(text);
            painted.push_str("\x1b[0m");
            // `return painted;` hands the styled text back explicitly.
            return painted;
        }
        // What: `None` means the style has no attributes or colours.
        // Why: The text is copied without escape bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return text;
        // ```
        None => {
            // `text.to_string()` allocates an owned copy of the borrowed text.
            return text.to_string();
        }
    }
}
