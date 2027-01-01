//! What:
//! Builds one segment's visible,
//! styled text using Starship 1.28.0's default style,
//! symbol and format,
//! with the owner's `no-nerd-font` preset changes and the owner's shell names,
//! clock and duration texts.
//! The git,
//! clock,
//! duration,
//! shell and exit-status texts live in `segment_texts_of_git_clock_shell_and_exit_status.rs`.
//! Why:
//! The owner chose "<https://starship.rs/presets/no-nerd-font> ,
//! because it's the future default of starship.",
//! chose "Dimmed (Recommended)" for a slow segment's old value,
//! and chose "The shell names,
//! pw for pwsh.
//! Duration and clock doesn't keep at or took."
//! Every Starship default below is cited to the Starship 1.28.0 clone at tag v1.28.0
//! (`docs/public/presets/toml/no-nerd-font.toml` and `src/configs/<module>.rs`),
//! the preset changes only `nodejs` among the segments this prompt draws,
//! and the shell names,
//! clock and duration follow the owner's answer instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // starships_look_of_each_segment.ts
//! type KnownSegmentText = { kind: 'not-known' } | { kind: 'absent' } | { kind: 'text'; text: string };
//! function textFromKnownAtOnce(name: string, input: PromptRenderInput): KnownSegmentText;
//! function textFromStoredValue(name: string, value: string, dimmed: boolean): string | undefined;
//! ```

/// Import the git,
/// clock,
/// duration,
/// shell and exit-status segment texts.
/// What:
/// `git_branch_segment` and `git_operation_segment` draw the Git segments,
/// `clock_segment` and `duration_segment` draw the time segments,
/// and `shell_segment` and `character_segment` draw the shell and prompt character.
/// Why:
/// The known-at-once dispatch reads each segment's text from those helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitBranchSegment, gitOperationSegment, clockSegment, durationSegment, shellSegment, characterSegment } from './segment_texts_of_git_clock_shell_and_exit_status.ts';
/// ```
use crate::rendering_the_prompt::segment_texts_of_git_clock_shell_and_exit_status::{
    character_segment,
    clock_segment,
    duration_segment,
    git_branch_segment,
    git_operation_segment,
    shell_segment,
};

/// Import the request record.
/// What:
/// `PromptRenderInput` holds the shell,
/// window width,
/// status,
/// times,
/// folder and known-at-once values.
/// Why:
/// The known segments and result segments read their inputs from this one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PromptRenderInput } from './what_render_is_given_and_gives.ts';
/// ```
use crate::rendering_the_prompt::what_render_is_given_and_gives::PromptRenderInput;

/// Import the style parser and painter.
/// What:
/// `style_from_starship` turns a Starship style string into colours and attributes,
/// and `paint` wraps text in ANSI SGR bytes with optional dimming.
/// Why:
/// Every segment's look is written as its Starship default style string and painted through these two functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { paint, styleFromStarship, styleOfSomethingWrong, type TextStyle } from './styles_of_text_and_colours.ts';
/// ```
use crate::rendering_the_prompt::styles_of_text_and_colours::{
    TextStyle,
    paint,
    style_from_starship,
    style_of_something_wrong,
};

/// Import the visible-name function.
/// What:
/// `visible` replaces every character a terminal would obey or hide with a visible name.
/// Why:
/// A folder name,
/// branch name,
/// user,
/// host,
/// container name or tool output is untrusted text
/// and is made visible before styling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { visible } from '../making_text_safe_for_a_shell_and_a_terminal/visible_text_for_a_terminal.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::visible_text_for_a_terminal::visible;

/// Import the branch value and the segment's name.
/// What:
/// `BranchFromHead` is the branch name or short commit id the look is drawn from.
/// Why:
/// A branch `git status` named is drawn exactly as one read from `HEAD`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BranchFromHead } from '../reading_what_is_known_at_once/reading_the_branch_from_head.ts';
/// ```
use crate::reading_what_is_known_at_once::reading_the_branch_from_head::BranchFromHead;

/// Import the container marker enum.
/// What:
/// `ContainerOrNetworkNamespaceMarker` distinguishes a container name from a network namespace name.
/// Why:
/// The `container` and `netns` segments draw their own Starship symbols and styles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ContainerOrNetworkNamespaceMarker } from '../reading_what_is_known_at_once/reading_the_container_or_network_namespace_marker.ts';
/// ```
use crate::reading_what_is_known_at_once::reading_the_container_or_network_namespace_marker::ContainerOrNetworkNamespaceMarker;

/// The configured name of the segment that shows the branch,
/// under which the worker stores the branch `git status` named.
pub const GIT_BRANCH_SEGMENT: &str = "git-branch";

/// What:
/// What `text_from_known_at_once` found for one configured segment name.
/// `NotKnownAtOnce` means a slow segment may supply the value from results or state;
/// `Absent` means this is a known segment whose condition is false;
/// `Text(String)` owns the styled segment text.
/// Why:
/// The render must not fall back to an old slow value for a known segment that is merely hidden,
/// while a slow segment does use results and the state file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KnownSegmentText =
///   | { kind: 'not-known-at-once' }
///   | { kind: 'absent' }
///   | { kind: 'text'; text: string };
/// ```
pub enum KnownSegmentText {
    /// The name is not one of the known-at-once segments.
    NotKnownAtOnce,
    /// The name is known at once,
    /// but its condition or value is absent.
    Absent,
    /// The name is known at once and has styled text.
    Text(
        /// The styled segment text with ANSI SGR sequences.
        String,
    ),
}

/// What:
/// Formats a version result the way Starship's default `version_format` does:
/// `v` before the raw version.
/// `segment_name` is borrowed text choosing the one rewrite prefix;
/// `shown` is the borrowed visible result text;
/// `String` is the owned version text.
/// Why:
/// Starship 1.28.0's tool module defaults use `version_format: "v${raw}"` for every tool segment;
/// the shipped default's `zig` rewrite prefixes `"zig "`,
/// which is removed before adding `v`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function versionText(segmentName: string, shown: string): string {
///   const raw = segmentName === 'zig' && shown.startsWith('zig ') ? shown.slice(4) : shown;
///   if (/^v[0-9]/.test(raw)) return raw;
///   return `v${raw}`;
/// }
/// ```
fn version_text(
    segment_name: &str,
    shown: &str,
) -> String {
    // What:
    // `if segment_name == "zig"` selects the shipped default's rewrite prefix case;
    // `shown.strip_prefix("zig ")` removes that prefix when present.
    // Why:
    // Without this the zig segment would show `vzig 0.13.0` instead of Starship's `v0.13.0`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = segmentName === 'zig' && shown.startsWith('zig ') ? shown.slice(4) : shown;
    // ```
    let raw: &str = if segment_name == "zig" {
        match shown.strip_prefix("zig ") {
            Some(rest) => rest,
            None => shown,
        }
    } else {
        shown
    };
    // What:
    // `raw.starts_with('v')` checks the first character;
    // `raw.chars().nth(1).is_some_and(...)` checks the next is an ASCII digit.
    // Why:
    // A result already formatted as `v1.2.3` must not become `vv1.2.3`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (/^v[0-9]/.test(raw)) return raw;
    // ```
    let has_v_prefix: bool = raw.starts_with('v')
        && raw
            .chars()
            .nth(1)
            .is_some_and(|character| return character.is_ascii_digit());
    if has_v_prefix {
        // `raw.to_string()` makes an owned copy of the already formatted version.
        return raw.to_string();
    }
    // What:
    // `format!("v{raw}")` builds the owned version text with Starship's default prefix.
    // Why:
    // Starship's `version_format` default is `v${raw}` for these modules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `v${raw}`;
    // ```
    return format!("v{raw}");
}

/// What:
/// Builds Starship's default `directory` segment text from the working folder.
/// `working_folder` and `home_folder` are borrowed paths;
/// `String` is the owned styled segment text.
/// Why:
/// Starship 1.28.0 `src/configs/directory.rs:56-71` defaults:
/// `format: "[$path]($style)[$read_only]($read_only_style) "`,
/// `style: "cyan bold"`,
/// `read_only: "🔒"`,
/// `read_only_style: "red"`,
/// drawn yellow because red says that something is wrong,
/// `truncation_length: 3`,
/// `truncation_symbol: ""`,
/// `home_symbol: "~"`.
/// `src/modules/utils/directory.rs:5-24` truncates to the last three components.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directorySegment(workingFolder: string, homeFolder: string | undefined): string {
///   ...
/// }
/// ```
fn directory_segment(
    working_folder: &std::path::Path,
    home_folder: Option<&std::path::Path>,
) -> String {
    // What:
    // `working_folder.to_string_lossy()` borrows the path as text, replacing invalid bytes.
    // `.into_owned()` makes the owned `String`.
    // Why:
    // Folder names are path bytes, and the prompt needs UTF-8 text to measure and paint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = workingFolder;
    // ```
    let mut text: String = working_folder.to_string_lossy().into_owned();
    // What:
    // `if let Some(home) = home_folder` runs when a home path is known;
    // `working_folder.strip_prefix(home)` removes it when the working folder is inside it.
    // Why:
    // Starship contracts a path under the home folder to start with `~`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (homeFolder !== undefined) {
    //   if (workingFolder === homeFolder) text = '~';
    //   else if (workingFolder.startsWith(homeFolder + '/')) text = '~/' + workingFolder.slice(homeFolder.length + 1);
    // }
    // ```
    if let Some(home) = home_folder {
        // `working_folder == home` checks the home folder itself.
        if working_folder == home {
            // `String::from("~")` sets the home folder's own display to Starship's home symbol.
            text = String::from("~");
        } else if let Ok(rest) = working_folder.strip_prefix(home) {
            // What:
            // `rest.to_string_lossy()` lends the part under home as text;
            // `format!("~/{}", ...)` puts Starship's home symbol and slash in front.
            // Why:
            // Starship 1.28.0 `home_symbol` default is `~` and paths show slash-separated components.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // text = `~/${rest}`;
            // ```
            text = format!("~/{}", rest.to_string_lossy());
        }
    }
    // What:
    // `text.split('/').collect()` builds an owned `Vec<&str>` of components.
    // Why:
    // Starship's `truncate` counts path components and keeps the last three.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let components = text.split('/');
    // ```
    let mut components: Vec<&str> = text.split('/').collect();
    // What:
    // `components.first() == Some(&"")` tests for a leading slash;
    // `components.remove(0)` drops that empty first component.
    // Why:
    // An absolute path's leading `/` is not a path component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (components[0] === '') components.shift();
    // ```
    if components.first() == Some(&"") {
        // `components.remove(0)` removes the empty component before the first name.
        components.remove(0);
    }
    // What:
    // `if components.len() > 3` tests whether the path has more components than Starship's default truncation length;
    // `components[components.len() - 3..].join("/")` builds the last three joined by slashes.
    // Why:
    // Starship shows at most the last three components, with an empty truncation symbol by default.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (components.length > 3) text = components.slice(-3).join('/');
    // ```
    if components.len() > 3 {
        text = components[components.len() - 3..].join("/");
    }
    // What:
    // `visible(&text)` returns an owned copy with control and hidden characters shown as names.
    // Why:
    // A folder name is untrusted text and must not act on the terminal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shown = visible(text);
    // ```
    let shown: String = visible(&text);
    // What:
    // `style_from_starship("cyan bold")` parses Starship's `directory.style` default.
    // Why:
    // The path text is painted in that style.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const style = styleFromStarship('cyan bold');
    // ```
    let path_style = style_from_starship("cyan bold");
    // `paint(&shown, path_style, false)` builds the styled path text.
    let mut painted: String = paint(&shown, path_style, false);
    // What:
    // `rustix::fs::access(working_folder, rustix::fs::Access::WRITE_OK)` asks whether the folder is writable;
    // `.is_err()` treats a refusal as read-only.
    // Why:
    // Starship's default format appends `read_only` (`🔒`) in `read_only_style` when the folder is not writable;
    // yellow here, because red says that something is wrong.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!canWrite(workingFolder)) painted += paint('🔒', styleFromStarship('yellow'), false);
    // ```
    // What:
    // On Unix `access(..., WRITE_OK)` asks whether the account may write the folder;
    // on Windows the folder's read-only attribute answers whether it may be written.
    // Why:
    // The lock marker follows whether the folder is writable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writable = process.platform === 'win32'
    //   ? !statSync(workingFolder).readonly
    //   : accessSync(workingFolder, constants.W_OK) === undefined;
    // ```
    #[cfg(unix)]
    let folder_is_writable: bool =
        rustix::fs::access(working_folder, rustix::fs::Access::WRITE_OK).is_ok();
    #[cfg(not(unix))]
    let folder_is_writable: bool = match std::fs::metadata(working_folder) {
        // `Ok(metadata)` holds the folder metadata, whose read-only flag clears write permission.
        Ok(metadata) => !metadata.permissions().readonly(),
        // `Err(_)` treats an unreadable folder as not writable.
        Err(_) => false,
    };
    if !folder_is_writable {
        // `paint("🔒", style_from_starship("yellow"), false)` builds the lock text.
        painted.push_str(&paint("🔒", style_from_starship("yellow"), false));
    }
    // What:
    // `painted.push(' ')` appends Starship's trailing space outside the styled path.
    // Why:
    // `directory.format` ends with a space after the last styled bracket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return painted + ' ';
    // ```
    painted.push(' ');
    return painted;
}

/// What:
/// Returns the styled `username` or `user` segment text when Starship's user condition holds.
/// `user` is the optional borrowed user name;
/// `user_is_root` chooses the root style;
/// `String` is the owned styled text.
/// Why:
/// Starship 1.28.0 `src/configs/username.rs:25-30` defaults:
/// `format: "[$user]($style) in "` and `style_user: "yellow bold"`,
/// `style_root: "red bold"`,
/// drawn purple because red says that something is wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function userSegment(user: string | undefined, isRoot: boolean): string | undefined {
///   if (user === undefined) return undefined;
///   const style = isRoot ? 'purple bold' : 'yellow bold';
///   return paint(visible(user), styleFromStarship(style), false) + ' in ';
/// }
/// ```
fn user_segment(
    user: Option<&String>,
    user_is_root: bool,
) -> Option<String> {
    // What:
    // `let Some(name) = user else { return None; }` borrows the user name or returns the hidden answer.
    // Why:
    // The known-at-once reader already checked Starship's user conditions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (user === undefined) return undefined;
    // ```
    let Some(name) = user else {
        // `None` means no user segment appears.
        return None;
    };
    // `visible(name)` makes the user name safe for the terminal.
    let shown: String = visible(name);
    // What:
    // `if user_is_root` picks Starship's root style; otherwise its usual user style.
    // Why:
    // Root has to stand out from other users, who are yellow bold, without the red Starship gives it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const style = isRoot ? 'purple bold' : 'yellow bold';
    // ```
    let style_text: &str = if user_is_root {
        "purple bold"
    } else {
        "yellow bold"
    };
    // `paint(&shown, style_from_starship(style_text), false)` styles the user name.
    let painted: String = paint(&shown, style_from_starship(style_text), false);
    // What:
    // `Some(format!("{painted} in "))` appends Starship's unstyled `" in "` suffix and wraps the text as present.
    // Why:
    // `username.format` is `[$user]($style) in `.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${painted} in `;
    // ```
    return Some(format!("{painted} in "));
}

/// What:
/// Returns the styled `hostname` or `host` segment text when Starship's SSH condition holds.
/// `host` is the optional borrowed host name;
/// `String` is the owned styled text.
/// Why:
/// Starship 1.28.0 `src/configs/hostname.rs:25-30` defaults:
/// `format: "[$ssh_symbol$hostname]($style) in "`,
/// `ssh_symbol: "🌐 "`,
/// `ssh_only: true`,
/// `style: "green dimmed bold"`,
/// drawn without `dimmed` because dim says that a value is not fresh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostSegment(host: string | undefined): string | undefined {
///   if (host === undefined) return undefined;
///   return paint('🌐 ' + visible(host), styleFromStarship('green bold'), false) + ' in ';
/// }
/// ```
fn host_segment(host: Option<&String>) -> Option<String> {
    // What:
    // `let Some(name) = host else { return None; }` borrows the host name or returns the hidden answer.
    // Why:
    // The host reader already applied `ssh_only` and `trim_at`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (host === undefined) return undefined;
    // ```
    let Some(name) = host else {
        // `None` means no host segment appears.
        return None;
    };
    // `visible(name)` makes the host name safe for the terminal.
    let shown: String = visible(name);
    // What:
    // `format!("🌐 {shown}")` puts Starship's default SSH symbol before the host name.
    // Why:
    // `hostname.ssh_symbol` default is `🌐 ` and the format places it inside the styled group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const content = `🌐 ${shown}`;
    // ```
    let content: String = format!("🌐 {shown}");
    // `paint(&content, style_from_starship("green bold"), false)` styles the symbol and host.
    let painted: String = paint(&content, style_from_starship("green bold"), false);
    // What:
    // `Some(format!("{painted} in "))` adds Starship's unstyled `" in "` suffix and wraps it as present.
    // Why:
    // `hostname.format` is `[$ssh_symbol$hostname]($style) in `.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${painted} in `;
    // ```
    return Some(format!("{painted} in "));
}

/// What:
/// Returns the styled `container` segment text for a container marker,
/// or `None` for a network namespace or no marker.
/// `marker` is the optional borrowed marker;
/// `String` is the owned styled text.
/// Why:
/// Starship 1.28.0 `src/configs/container.rs:20-22` defaults:
/// `format: "[$symbol \\[$name\\]]($style) "`,
/// `symbol: "⬢"`,
/// `style: "red bold dimmed"`,
/// drawn blue because red says that something is wrong,
/// and without `dimmed` because dim says that a value is not fresh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerSegment(marker: ContainerOrNetworkNamespaceMarker | undefined): string | undefined {
///   if (marker?.kind !== 'container') return undefined;
///   return paint(`⬢ [${visible(marker.name)}]`, styleFromStarship('blue bold'), false) + ' ';
/// }
/// ```
fn container_segment(marker: Option<&ContainerOrNetworkNamespaceMarker>) -> Option<String> {
    // What:
    // `if let Some(ContainerOrNetworkNamespaceMarker::Container(name)) = marker` matches only the container variant
    // and borrows its name; any other value returns `None`.
    // Why:
    // The `container` segment shows only a container marker; a network namespace belongs to `netns`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (marker?.kind !== 'container') return undefined;
    // ```
    let Some(ContainerOrNetworkNamespaceMarker::Container(name)) = marker else {
        // `None` means this marker is absent or is a network namespace.
        return None;
    };
    // `visible(name)` returns an owned safe copy of the container name.
    let shown: String = visible(name);
    // What:
    // `format!("⬢ [{shown}]")` builds Starship's symbol and bracketed name.
    // Why:
    // `container.format` is `[$symbol \[$name\]]($style) ` with symbol `⬢`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const content = `⬢ [${shown}]`;
    // ```
    let content: String = format!("⬢ [{shown}]");
    // `paint(&content, style_from_starship("blue bold"), false)` styles it.
    let painted: String = paint(&content, style_from_starship("blue bold"), false);
    // What:
    // `Some(format!("{painted} "))` adds Starship's trailing space outside the styled group.
    // Why:
    // `container.format` ends with a space after `]($style)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${painted} `;
    // ```
    return Some(format!("{painted} "));
}

/// What:
/// Returns the styled `netns` segment text for a network namespace marker,
/// or `None` for a container or no marker.
/// `marker` is the optional borrowed marker;
/// `String` is the owned styled text.
/// Why:
/// Starship 1.28.0 `src/configs/netns.rs:20-22` defaults:
/// `format: "[$symbol \\[$name\\]]($style) "`,
/// `symbol: "🛜"`,
/// `style: "blue bold dimmed"`,
/// drawn without `dimmed` because dim says that a value is not fresh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function netnsSegment(marker: ContainerOrNetworkNamespaceMarker | undefined): string | undefined {
///   if (marker?.kind !== 'network-namespace') return undefined;
///   return paint(`🛜 [${visible(marker.name)}]`, styleFromStarship('blue bold'), false) + ' ';
/// }
/// ```
fn netns_segment(marker: Option<&ContainerOrNetworkNamespaceMarker>) -> Option<String> {
    // What:
    // `if let Some(ContainerOrNetworkNamespaceMarker::NetworkNamespace(name)) = marker`
    // matches only the network namespace variant and borrows its name.
    // Why:
    // The `netns` segment shows only a network namespace marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (marker?.kind !== 'network-namespace') return undefined;
    // ```
    let Some(ContainerOrNetworkNamespaceMarker::NetworkNamespace(name)) = marker else {
        // `None` means this marker is absent or is a container.
        return None;
    };
    // `visible(name)` returns an owned safe copy of the namespace name.
    let shown: String = visible(name);
    // What:
    // `format!("🛜 [{shown}]")` builds Starship's symbol and bracketed name.
    // Why:
    // `netns.format` is `[$symbol \[$name\]]($style) ` with symbol `🛜`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const content = `🛜 [${shown}]`;
    // ```
    let content: String = format!("🛜 [{shown}]");
    // `paint(&content, style_from_starship("blue bold"), false)` styles it.
    let painted: String = paint(&content, style_from_starship("blue bold"), false);
    // What:
    // `Some(format!("{painted} "))` adds Starship's trailing space outside the styled group.
    // Why:
    // `netns.format` ends with a space after `]($style)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${painted} `;
    // ```
    return Some(format!("{painted} "));
}

/// What:
/// Returns the styled `jobs` segment text when at least one background job exists.
/// `background_jobs` is the copied count (siblings:
/// `u32`,
/// `i64`,
/// which would need conversions);
/// `String` is the owned styled text.
/// Why:
/// Starship 1.28.0 `src/configs/jobs.rs:23-28` defaults:
/// `threshold: 1`,
/// `symbol_threshold: 1`,
/// `number_threshold: 2`,
/// `format: "[$symbol$number]($style) "`,
/// `symbol: "✦"`,
/// `style: "bold blue"`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jobsSegment(count: number): string | undefined {
///   if (count === 0) return undefined;
///   const symbol = count >= 1 ? '✦' : '';
///   const number = count >= 2 ? String(count) : '';
///   return paint(symbol + number, styleFromStarship('bold blue'), false) + ' ';
/// }
/// ```
fn jobs_segment(background_jobs: usize) -> Option<String> {
    // What:
    // `if background_jobs == 0` hides the segment when no background job runs.
    // Why:
    // Starship's default `threshold` and `symbol_threshold` of 1 hide the segment at zero jobs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (count === 0) return undefined;
    // ```
    if background_jobs == 0 {
        // `None` means no jobs segment appears.
        return None;
    }
    // What:
    // `let mut symbol = "";` starts the symbol text empty.
    // `&str` is borrowed static text; `mut` lets the threshold set it.
    // Why:
    // The symbol appears at one or more jobs under the default threshold of 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let symbol = '';
    // ```
    let mut symbol: &str = "";
    // What:
    // `if background_jobs >= 1` tests Starship's default `symbol_threshold` of 1.
    // Why:
    // One or more jobs show `✦`.
    if background_jobs >= 1 {
        // `symbol = "✦"` sets Starship's default jobs symbol.
        symbol = "✦";
    }
    // What:
    // `String::new()` starts the number text empty.
    // Why:
    // The count appears only at Starship's default `number_threshold` of 2 jobs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let number = '';
    // ```
    let mut number: String = String::new();
    // `if background_jobs >= 2` tests the default `number_threshold` of 2.
    if background_jobs >= 2 {
        // `background_jobs.to_string()` writes the count in decimal as owned text.
        number = background_jobs.to_string();
    }
    // What:
    // `format!("{symbol}{number}")` joins the symbol and optional count with no separator.
    // Why:
    // `jobs.format` is `[$symbol$number]($style) `.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const content = symbol + number;
    // ```
    let content: String = format!("{symbol}{number}");
    // `paint(&content, style_from_starship("bold blue"), false)` styles the content.
    let painted: String = paint(&content, style_from_starship("bold blue"), false);
    // What:
    // `Some(format!("{painted} "))` adds Starship's trailing space outside the style.
    // Why:
    // `jobs.format` ends with a space after `]($style)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${painted} `;
    // ```
    return Some(format!("{painted} "));
}

/// What:
/// Builds a styled segment text from a slow segment's fresh result or kept last value.
/// `segment_name` and `value` are borrowed text;
/// `dimmed` is true for a kept last value shown while its fresh result is coming;
/// `Option<String>` is the styled text or nothing for an empty value.
/// Why:
/// Every slow segment's result is drawn with its Starship default style,
/// symbol and format,
/// and a kept last value adds the dim attribute to that same look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textFromStoredValue(segmentName: string, value: string, dimmed: boolean): string | undefined;
/// ```
pub fn text_from_stored_value(
    segment_name: &str,
    value: &str,
    dimmed: bool,
) -> Option<String> {
    // What:
    // `visible(value)` makes untrusted text safe; `if shown.is_empty()` returns `None` for nothing to show.
    // Why:
    // An empty result takes no room and renders no segment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shown = visible(value);
    // if (shown.length === 0) return undefined;
    // ```
    let shown: String = visible(value);
    if shown.is_empty() {
        // `None` means the segment has no value.
        return None;
    }
    // What:
    // `match segment_name` chooses the Starship default look for every built-in slow segment;
    // `_other` gives a configured custom segment its plain result text, dimmed when it is old.
    // Why:
    // Built-ins get Starship's defaults, and a declared segment has no Starship default to take.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (segmentName) { ... default: return paint(shown, {}, dimmed); }
    // ```
    let text: String = match segment_name {
        // What:
        // `"git-status"` uses Starship 1.28.0 `src/configs/git_status.rs:43-44`:
        // `format: "([\\[$all_status$ahead_behind\\]]($style) )"`, `style: "red bold"`.
        // The worker result fills the status slot inside the styled bracket group, followed by a trailing space.
        // Why:
        // The look wraps the status result and its brackets in one style:
        // yellow bold, and red bold only when `=` says that files are in conflict,
        // because red says that something is wrong.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'git-status': {
        //   const style = shown.includes('=') ? styleOfSomethingWrong() : styleFromStarship('yellow bold');
        //   return `${paint(`[${shown}]`, style, dimmed)} `;
        // }
        // ```
        "git-status" => {
            // What:
            // `format!("[{shown}]")` puts Starship's brackets around the status result before styling.
            // Why:
            // Starship's `[` and `]` sit inside the `($style)` group, so the whole bracket text shares one style.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const bracketed = `[${shown}]`;
            // ```
            let bracketed: String = format!("[{shown}]");
            // `=` is the mark for files in conflict and stands for nothing else in a status.
            let status_style: TextStyle = if shown.contains('=') {
                style_of_something_wrong()
            } else {
                style_from_starship("yellow bold")
            };
            // `painted` is the bracketed status in its style, dimmed when old.
            let painted: String = paint(&bracketed, status_style, dimmed);
            // `format!("{painted} ")` adds Starship's trailing space outside the style.
            format!("{painted} ")
        }
        // What:
        // `"gcloud"` uses Starship 1.28.0 `src/configs/gcloud.rs:24-26`:
        // `format: "on [$symbol$account(@$domain)(\\($region\\))]($style) "`,
        // `symbol: "☁️  "`, `style: "bold blue"`.
        // Why:
        // The worker joins the masked account and known region with one space,
        // so a second word is shown in Starship's parenthesized region slot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'gcloud': {
        //   const [account, region] = splitFirstWord(shown);
        //   const body = region === undefined ? `☁️  ${account}` : `☁️  ${account}(${region})`;
        //   return `on ${paint(body, styleFromStarship('bold blue'), dimmed)} `;
        // }
        // ```
        "gcloud" => {
            // What:
            // `shown.split_once(' ')` splits the first space into `Some((account, region))` or `None`.
            // Why:
            // The worker's `gcloud_text` joins the account and region in that order with a space.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const split = shown.indexOf(' ') === -1 ? undefined : [shown.slice(0, shown.indexOf(' ')), shown.slice(shown.indexOf(' ') + 1)];
            // ```
            let content: String = match shown.split_once(' ') {
                // `Some((account, region))` is the account and the remaining region text.
                Some((account, region)) if !account.is_empty() && !region.is_empty() => {
                    // `format!` places the region in Starship's parenthesized slot after the account.
                    format!("☁️  {account}({region})")
                }
                // Any other text is placed in the account slot without a region.
                _other_case => format!("☁️  {shown}"),
            };
            // `painted` styles the symbol and result bold blue, dimmed when old.
            let painted: String = paint(&content, style_from_starship("bold blue"), dimmed);
            // `format!("on {painted} ")` adds Starship's unstyled `"on "` prefix and trailing space.
            format!("on {painted} ")
        }
        // What:
        // `"bun"` uses `src/configs/bun.rs:24-27`:
        // `format: "via [$symbol($version )]($style)"`, `version_format: "v${raw}"`,
        // `symbol: "🥟 "`, `style: "bold red"`,
        // drawn purple because red says that something is wrong.
        // Why:
        // The worker's raw version result becomes Starship's `via 🥟 v... ` look.
        "bun" => version_tool_segment(segment_name, &shown, "🥟 ", "bold purple", dimmed),
        // What:
        // `"nodejs"` uses `src/configs/nodejs.rs:25-28` and the owner's preset
        // `docs/public/presets/toml/no-nerd-font.toml:17-18`, which changes `nodejs.symbol` to `[⬢](bold green) `:
        // `format: "via [$symbol($version )]($style)"`, `version_format: "v${raw}"`,
        // `style: "bold green"`, preset symbol `⬢ ` in bold green (the same as the group style).
        // Why:
        // The owner's preset replaces the nerd-font node symbol with the circle glyph.
        "nodejs" => version_tool_segment(segment_name, &shown, "⬢ ", "bold green", dimmed),
        // What:
        // `"rust"` uses `src/configs/rust.rs:24-27`: `via [$symbol($version )]($style)`,
        // `version_format: "v${raw}"`, symbol `🦀 `, style `bold red`,
        // drawn yellow because red says that something is wrong.
        // Why:
        // The worker's version result becomes Starship's Rust segment look.
        "rust" => version_tool_segment(segment_name, &shown, "🦀 ", "bold yellow", dimmed),
        // What:
        // `"zig"` uses `src/configs/zig.rs:24-27`: `via [$symbol($version )]($style)`,
        // `version_format: "v${raw}"`, symbol `↯ `, style `bold yellow`.
        // Why:
        // The worker's zig result becomes Starship's zig segment look.
        "zig" => version_tool_segment(segment_name, &shown, "↯ ", "bold yellow", dimmed),
        // What:
        // `"python"` uses `src/configs/python.rs:38-41`:
        // `format: "via [${symbol}${pyenv_prefix}(${version} )(\\($virtualenv\\) )]($style)"`,
        // `version_format: "v${raw}"`, symbol `🐍 `, style `yellow bold`; default `pyenv_prefix` is empty.
        // Why:
        // The version result becomes Starship's Python segment look.
        "python" => version_tool_segment(segment_name, &shown, "🐍 ", "yellow bold", dimmed),
        // What:
        // `"kotlin"` uses `src/configs/kotlin.rs:25-28`: same `via` format,
        // `version_format: "v${raw}"`, symbol `🅺 `, style `bold blue`.
        // Why:
        // The worker's version result becomes Starship's Kotlin segment look.
        "kotlin" => version_tool_segment(segment_name, &shown, "🅺 ", "bold blue", dimmed),
        // What:
        // `"c"` uses `src/configs/c.rs:19-22`:
        // `format: "via [$symbol($version(-$name) )]($style)"`, `version_format: "v${raw}"`,
        // style `149 bold`, symbol `C `.
        // Why:
        // The worker's version result becomes Starship's C segment look (without the optional compiler name slot).
        "c" => version_tool_segment(segment_name, &shown, "C ", "149 bold", dimmed),
        // What:
        // `"java"` uses `src/configs/java.rs:24-28`: `via [$symbol($version )]($style)`,
        // `version_format: "v${raw}"`, style `red dimmed`, symbol `☕ `,
        // drawn yellow because red says that something is wrong,
        // and without `dimmed` because dim says that a value is not fresh.
        // Why:
        // The worker's version result becomes Starship's Java segment look.
        "java" => version_tool_segment(segment_name, &shown, "☕ ", "yellow", dimmed),
        // What:
        // `"gradle"` uses `src/configs/gradle.rs:25-28`: `via [$symbol($version )]($style)`,
        // `version_format: "v${raw}"`, symbol `🅶 `, style `bold bright-cyan`.
        // Why:
        // The worker's version result becomes Starship's Gradle segment look.
        "gradle" => version_tool_segment(segment_name, &shown, "🅶 ", "bold bright-cyan", dimmed),
        // What:
        // `"deno"` uses `src/configs/deno.rs:24-27`: `via [$symbol($version )]($style)`,
        // `version_format: "v${raw}"`, symbol `🦕 `, style `green bold`.
        // Why:
        // The worker's version result becomes Starship's Deno segment look.
        "deno" => version_tool_segment(segment_name, &shown, "🦕 ", "green bold", dimmed),
        // What:
        // `"terraform"` uses `src/configs/terraform.rs:25-28`:
        // `format: "via [$symbol$workspace]($style) "`, symbol `💠 `, style `bold 105`.
        // The default format shows `$workspace`, not `$version`, and its trailing space is outside the styled group.
        // Why:
        // A terraform result is the workspace text placed in Starship's workspace slot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'terraform': return `via ${paint('💠 ' + shown, styleFromStarship('bold 105'), dimmed)} `;
        // ```
        "terraform" => {
            // `content` puts Starship's terraform symbol before the workspace text.
            let content: String = format!("💠 {shown}");
            // `painted` styles symbol and workspace text bold colour 105, dimmed when old.
            let painted: String = paint(&content, style_from_starship("bold 105"), dimmed);
            // `format!("via {painted} ")` adds Starship's `"via "` and trailing space outside the style.
            format!("via {painted} ")
        }
        // What:
        // `"typst"` uses `src/configs/typst.rs:24-27`: `via [$symbol($version )]($style)`,
        // `version_format: "v${raw}"`, symbol `t `, style `bold #0093A7`.
        // Why:
        // The worker's version result becomes Starship's Typst segment look.
        "typst" => version_tool_segment(segment_name, &shown, "t ", "bold #0093A7", dimmed),
        // What:
        // `"package"` uses `src/configs/package.rs:22-27`:
        // `format: "is [$symbol$version]($style) "`, symbol `📦 `, style `208 bold`,
        // `version_format: "v${raw}"`.
        // Why:
        // The package's version result becomes Starship's package segment look.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'package':
        //   return `is ${paint('📦 ' + versionText('package', shown), styleFromStarship('208 bold'), dimmed)} `;
        // ```
        "package" => {
            // `version` is the result with Starship's `v` version prefix.
            let version: String = version_text(segment_name, &shown);
            // `content` puts Starship's package symbol before the version.
            let content: String = format!("📦 {version}");
            // `painted` styles symbol and version colour 208 bold, dimmed when old.
            let painted: String = paint(&content, style_from_starship("208 bold"), dimmed);
            // `format!("is {painted} ")` adds Starship's `"is "` and trailing space outside the style.
            format!("is {painted} ")
        }
        // What:
        // `_other` matches any configured custom segment name.
        // The result text is painted with an empty style, adding only dim for an old value.
        // Why:
        // A declared segment has no Starship default style, symbol or format to apply.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return paint(shown, {}, dimmed);
        // ```
        _other_segment => paint(&shown, style_from_starship(""), dimmed),
    };
    // `Some(text)` wraps the styled segment text as present.
    // Why:
    // The caller places this text in the layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return Some(text);
}

/// What:
/// Paints one tool-version segment in Starship's default `via [$symbol($version )]($style)` shape.
/// `segment_name` chooses the one rewrite prefix (zig);
/// `shown` is the borrowed safe result text;
/// `symbol` and `style_text` are borrowed Starship default strings;
/// `dimmed` is true for an old value;
/// `String` is the owned styled segment.
/// Why:
/// Most tool modules share this exact Starship format,
/// differing only in symbol and style.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function versionToolSegment(segmentName: string, shown: string, symbol: string, styleText: string, dimmed: boolean): string {
///   const version = versionText(segmentName, shown);
///   return `via ${paint(symbol + version + ' ', styleFromStarship(styleText), dimmed)}`;
/// }
/// ```
fn version_tool_segment(
    segment_name: &str,
    shown: &str,
    symbol: &str,
    style_text: &str,
    dimmed: bool,
) -> String {
    // `version_text(segment_name, shown)` adds Starship's default `v` version prefix
    // and removes the shipped zig rewrite's `zig ` prefix first.
    let version: String = version_text(segment_name, shown);
    // What:
    // `format!("{symbol}{version} ")` joins the symbol, version and the inside-group trailing space.
    // Why:
    // The default format `via [$symbol($version )]($style)` has the trailing space inside the styled group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const content = symbol + version + ' ';
    // ```
    let content: String = format!("{symbol}{version} ");
    // `paint(&content, style_from_starship(style_text), dimmed)` styles the whole group.
    let painted: String = paint(&content, style_from_starship(style_text), dimmed);
    // What:
    // `format!("via {painted}")` adds Starship's unstyled `"via "` prefix.
    // Why:
    // `via` stands outside the `[...] ($style)` group in every tool module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `via ${painted}`;
    // ```
    return format!("via {painted}");
}

/// What:
/// Builds the styled segment text for a segment whose value is known when the prompt appears,
/// or says that the name belongs to a slow segment or has no value.
/// `name` is the borrowed configured segment name;
/// `input` is the borrowed request.
/// `KnownSegmentText` separates a hidden known segment from a slow segment name.
/// Why:
/// Render must choose known values first,
/// then fresh results,
/// then kept last values,
/// and never show a last slow value for a hidden known segment such as `git-branch` outside a repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textFromKnownAtOnce(name: string, input: PromptRenderInput): KnownSegmentText {
///   switch (name) { ... default: return { kind: 'not-known-at-once' }; }
/// }
/// ```
pub fn text_from_known_at_once(
    name: &str,
    input: &PromptRenderInput,
) -> KnownSegmentText {
    // What:
    // `match name` picks the known segment by its configured name;
    // the `_other` arm reports that a slow segment may supply it.
    // Why:
    // The configuration names known-at-once segments with these words in the shipped default and design.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (name) { ... default: return { kind: 'not-known-at-once' }; }
    // ```
    return match name {
        "folder" => KnownSegmentText::Text(directory_segment(
            &input.working_folder,
            input.home_folder.as_deref(),
        )),
        "git-branch" => match (
            input.results.get(GIT_BRANCH_SEGMENT),
            &input.known_at_once.git_branch,
        ) {
            // What: `Some(text)` is the branch `git status` named, written only where it differs from `HEAD`'s answer.
            // Why: Git's own answer wins, and it is the only one in a repository that keeps its references in reftable.
            (Some(text), _) => {
                KnownSegmentText::Text(git_branch_segment(&BranchFromHead::OnBranch(text.clone())))
            }
            // What: `Some(branch)` borrows the branch value read from `HEAD`.
            // Why: It is drawn in Starship's git-branch look.
            (None, Some(branch)) => KnownSegmentText::Text(git_branch_segment(branch)),
            // What: Both are `None` when there is no repository, or `HEAD` holds the reftable placeholder.
            // Why: The owner chose to show nothing until `git status` names the branch.
            (None, None) => KnownSegmentText::Absent,
        },
        "git-operation" => match &input.known_at_once.git_operation {
            // `Some(operation)` borrows the operation from Git's marker files.
            Some(operation) => KnownSegmentText::Text(git_operation_segment(operation)),
            // `None` means no operation is in progress.
            None => KnownSegmentText::Absent,
        },
        "clock" => KnownSegmentText::Text(clock_segment(input.now_ms)),
        "duration" => match input.command_started_at_ms {
            // What: `Some(started_at)` checks whether the current moment is at or after the start time.
            // `(input.now_ms - started_at).max(0)` computes a nonnegative elapsed millisecond count.
            // Why:
            // The duration is the difference between the prompt's moment and the command's start time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const elapsed = Math.max(0, input.nowMs - startedAt);
            // ```
            Some(started_at) if input.now_ms >= started_at => {
                // `elapsed_millis` is the unsigned count of milliseconds since the command started.
                let elapsed_millis: u128 = (input.now_ms - started_at) as u128;
                match duration_segment(elapsed_millis) {
                    // `Some(text)` is the styled duration segment.
                    Some(text) => KnownSegmentText::Text(text),
                    // `None` means the duration is under Starship's 2000 ms threshold.
                    None => KnownSegmentText::Absent,
                }
            }
            // `Some(_future)` or `None` means no elapsed command duration is shown.
            _other => KnownSegmentText::Absent,
        },
        "shell" => KnownSegmentText::Text(shell_segment(input.shell)),
        "character" => KnownSegmentText::Text(character_segment(input.exit_status)),
        "user" | "username" => match user_segment(
            input.known_at_once.user_and_host.user.as_ref(),
            input.user_is_root,
        ) {
            // `Some(text)` is the styled user segment.
            Some(text) => KnownSegmentText::Text(text),
            // `None` means Starship's user condition is false.
            None => KnownSegmentText::Absent,
        },
        "host" | "hostname" => {
            match host_segment(input.known_at_once.user_and_host.host.as_ref()) {
                // `Some(text)` is the styled host segment.
                Some(text) => KnownSegmentText::Text(text),
                // `None` means Starship's host condition is false.
                None => KnownSegmentText::Absent,
            }
        }
        "container" => {
            match container_segment(input.known_at_once.container_or_network_namespace.as_ref()) {
                // `Some(text)` is the styled container segment.
                Some(text) => KnownSegmentText::Text(text),
                // `None` means there is no container marker.
                None => KnownSegmentText::Absent,
            }
        }
        "netns" => match netns_segment(input.known_at_once.container_or_network_namespace.as_ref())
        {
            // `Some(text)` is the styled network namespace segment.
            Some(text) => KnownSegmentText::Text(text),
            // `None` means there is no network namespace marker.
            None => KnownSegmentText::Absent,
        },
        "jobs" => match jobs_segment(input.background_jobs) {
            // `Some(text)` is the styled jobs segment.
            Some(text) => KnownSegmentText::Text(text),
            // `None` means there are no background jobs.
            None => KnownSegmentText::Absent,
        },
        // What:
        // `_other` matches every slow or custom segment name.
        // Why:
        // The caller then looks for a fresh result and otherwise a kept last value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return { kind: 'not-known-at-once' };
        // ```
        _other => KnownSegmentText::NotKnownAtOnce,
    };
}
