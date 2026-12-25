// What:     Unit tests for `playback.rs`, pulled in by
//           `#[cfg(test)] #[path = "playback_tests.rs"] mod tests;` at
//           the bottom of `playback.rs`. Compiles only under
//           `cargo nextest run` / `cargo test`; reaches the module items
//           (including private ones) via `use super::*` because this file is
//           the `tests` CHILD of playback.
// Why:      Keep the tests beside the code without inflating
//           `playback.rs` or its max-lines budget (sibling
//           `*_tests.rs` files are exempt from the linter).

// What:     `use super::*;` imports everything from the parent module into the
//           test scope. `super` means "one level up".
// Why:      Tests need `expand_paths`, `process_sample`, `PathBuf`, etc.
use super::*;
// What:     `use std::fs;` brings the filesystem module into scope.
// Why:      The test builds a real directory tree to walk.
use std::fs;
// What:     `use std::time::{SystemTime, UNIX_EPOCH};`. A clock reading and the
//           1970 epoch reference point.
// Why:      Build a unique temp-dir name so reruns do not collide.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

// What:     `fn unique_temp_dir() -> PathBuf` test helper: make and return a
//           fresh throwaway directory under the test scratch root in the build directory.
// Why:      Verify on a disposable fixture, never real state.
fn unique_temp_dir() -> PathBuf {
    // What:     Read nanoseconds elapsed since the Unix epoch.
    // Why:      A high-resolution component keeps the directory name unique.
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after Unix epoch")
        .as_nanos();
    // What:     `let dir = crate::test_scratch::scratch_root().join(format!("music-player-expand-{}-{}", std::process::id(), nanos));`.
    //           Build the path: test scratch root (build directory) + a name carrying the process
    //           id and the nanosecond stamp. `std::process::id()` is this
    //           process's pid (a `u32`).
    // Why:      Unique per process and per call.
    let dir = crate::test_scratch::scratch_root().join(format!(
        "music-player-expand-{}-{}",
        std::process::id(),
        nanos
    ));
    // What:     Create the directory and any missing parents.
    // Why:      The fixture root must exist before we populate it.
    fs::create_dir_all(&dir).expect("fixture directory should be created");
    // What:     `dir`. Tail expression -> return the created path.
    // Why:      Hand the fixture root to the caller.
    return dir;
}

// What:     `#[test]` marks the next function as a test case.
// Why:      `cargo test` discovers and runs it.
#[test]
fn expand_paths_walks_directories_recursively_and_sorts() {
    // What:     `let root = unique_temp_dir();`. Make the throwaway fixture.
    // Why:      A real tree to expand.
    let root = unique_temp_dir();

    // What:     Create a file named `b.flac` in the fixture root.
    // Why:      Two root files created out of alphabetical order prove the walk sorts them.
    fs::write(root.join("b.flac"), b"x").expect("root fixture should be written");
    // What:     create the second root file.
    // Why:      Out-of-order sibling.
    fs::write(root.join("a.flac"), b"x").expect("root fixture should be written");

    // What:     `let sub = root.join("sub");`. A subfolder path.
    // Why:      Prove the walk descends one level.
    let sub = root.join("sub");
    // What:     create the subfolder.
    // Why:      It must exist before adding files.
    fs::create_dir_all(&sub).expect("subdirectory fixture should be created");
    // What:     a file inside the subfolder.
    // Why:      Expected after the root files.
    fs::write(sub.join("c.flac"), b"x").expect("subdirectory fixture should be written");

    // What:     `let nested = sub.join("nested");`. A deeper folder.
    // Why:      Prove the walk descends more than one level.
    let nested = sub.join("nested");
    // What:     create the nested folder.
    // Why:      Needed before its file.
    fs::create_dir_all(&nested).expect("nested fixture directory should be created");
    // What:     a file two levels down.
    // Why:      Expected last.
    fs::write(nested.join("d.flac"), b"x").expect("nested fixture should be written");

    // What:     `let got = expand_paths(vec![root.clone()]);`. Expand the root
    //           folder. `vec![...]` wraps it in a one-element vector;
    //           `root.clone()` copies the path (we reuse `root` afterwards).
    // Why:      Exercise the recursive walk.
    let got = expand_paths(vec![root.clone()]);

    // What:     `let expected = vec![ ... ];`. The order the walk must produce:
    //           a folder's files (sorted) before its subfolders' files,
    //           depth-first.
    // Why:      Pin the deterministic ordering.
    let expected = vec![
        root.join("a.flac"),
        root.join("b.flac"),
        sub.join("c.flac"),
        nested.join("d.flac"),
    ];
    // What:     `assert_eq!(got, expected);`. Panics (failing the test) unless
    //           the two vectors are equal.
    // Why:      Confirm recursive collection and ordering.
    assert_eq!(got, expected);

    // What:     `let single = expand_paths(vec![root.join("a.flac")]);`. Expand a
    //           plain FILE path (not a directory).
    // Why:      A file should pass through unchanged.
    let single = expand_paths(vec![root.join("a.flac")]);
    // What:     `assert_eq!(single, vec![root.join("a.flac")]);`. One element, the
    //           file itself.
    // Why:      Files are not expanded.
    assert_eq!(single, vec![root.join("a.flac")]);

    // What:     create an AppleDouble sidecar file beside the direct-file case.
    // Why:      The direct sidecar test should exercise an existing file, not a missing path.
    fs::write(root.join("._a.flac"), b"x").expect("sidecar fixture should be written");
    // What:     `let direct_sidecar = expand_paths(vec![root.join("._a.flac")]);`. Expand a
    //           directly supplied AppleDouble sidecar path.
    // Why:      Direct file-open paths need the same `._` rejection as directory scans.
    let direct_sidecar = expand_paths(vec![root.join("._a.flac")]);
    // What:     `assert!(direct_sidecar.is_empty());` fails unless the expanded list has zero
    //           entries.
    // Why:      A direct sidecar must be ignored instead of passed to the decoder.
    assert!(direct_sidecar.is_empty());

    // What:     `let _ = fs::remove_dir_all(&root);`. Delete the throwaway tree;
    //           `let _ =` discards the result (cleanup is best-effort).
    // Why:      Leave no fixture behind.
    let _ = fs::remove_dir_all(&root);
}

// What:     `#[test]` marks the next function as a test case.
// Why:      Cover the audio-extension predicate directly.
#[test]
fn is_audio_file_matches_extensions_case_insensitively() {
    // What:     `assert!(is_audio_file(Path::new("a.flac")));`. `Path::new(s)`
    //           wraps a `&str` as a `&Path` with no allocation. A `.flac` file
    //           is audio.
    // Why:      Baseline positive.
    assert!(is_audio_file(Path::new("a.flac")));
    // What:     uppercase extension still matches.
    // Why:      The check is case-insensitive.
    assert!(is_audio_file(Path::new("A.FLAC")));
    // What:     a mixed-case extension on a nested path matches.
    // Why:      Confirm path components do not affect the extension test.
    assert!(is_audio_file(Path::new("/x/y/b.OpUs")));
    // What:     `assert!(!is_audio_file(Path::new("cover.jpg")));`. `!` negates;
    //           a non-audio extension is rejected.
    // Why:      Cover art must not enter the queue.
    assert!(!is_audio_file(Path::new("cover.jpg")));
    // What:     a dotfile has no extension, so it is rejected.
    // Why:      System files like `.DS_Store` must be skipped.
    assert!(!is_audio_file(Path::new(".DS_Store")));
    // What:     an extensionless name is rejected.
    // Why:      Nothing identifies it as audio.
    assert!(!is_audio_file(Path::new("noext")));
    // What:     an AppleDouble sidecar with an audio-looking extension is rejected.
    // Why:      `._song.mp3` is metadata for `song.mp3`, not a playable track.
    assert!(!is_audio_file(Path::new("._song.mp3")));
    // What:     the sidecar marker is checked on the final path component.
    // Why:      Nested sidecars must be ignored the same way as root-level sidecars.
    assert!(is_apple_double_sidecar(Path::new("/music/._Track.FLAC")));
    // What:     an ordinary track is not classified as a sidecar.
    // Why:      The helper must not reject real files beside AppleDouble metadata.
    assert!(!is_apple_double_sidecar(Path::new("/music/Track.FLAC")));
}

// What:     `#[test]` marks the next function as a test case.
// Why:      Prove a folder scan keeps only audio files and skips junk.
#[test]
fn expand_paths_keeps_only_audio_files_and_skips_junk() {
    // What:     `let root = unique_temp_dir();`. A throwaway fixture directory.
    // Why:      A real folder to scan.
    let root = unique_temp_dir();

    // What:     create two audio files, deliberately out of alphabetical order.
    // Why:      Confirm they survive and come back sorted.
    fs::write(root.join("song.mp3"), b"x").expect("MP3 fixture should be written");
    fs::write(root.join("tune.flac"), b"x").expect("FLAC fixture should be written");
    // What:     create non-audio and hidden/system files that must be skipped.
    // Why:      These are exactly the kinds of files that leaked into the queue.
    fs::write(root.join("cover.jpg"), b"x").expect("cover fixture should be written");
    fs::write(root.join("playlist.m3u"), b"x").expect("playlist fixture should be written");
    fs::write(root.join(".DS_Store"), b"x").expect("Finder fixture should be written");
    fs::write(root.join(".nomedia"), b"x").expect("media marker fixture should be written");
    fs::write(root.join(".database_uuid"), b"x").expect("database fixture should be written");
    // What:     create an AppleDouble sidecar with an audio-looking extension.
    // Why:      This is the regression case: extension-only filtering would keep it.
    fs::write(root.join("._song.mp3"), b"x").expect("sidecar fixture should be written");

    // What:     `let got = expand_paths(vec![root.clone()]);`. Scan the folder.
    // Why:      Exercise the filtered walk.
    let got = expand_paths(vec![root.clone()]);
    // What:     `let expected = vec![root.join("song.mp3"), root.join("tune.flac")];`.
    //           Only the two audio files, sorted (`s` before `t`).
    // Why:      Pin the filtered, ordered result.
    let expected = vec![root.join("song.mp3"), root.join("tune.flac")];
    // What:     `assert_eq!(got, expected);`. Fail unless equal.
    // Why:      Confirm junk is dropped and audio kept in order.
    assert_eq!(got, expected);

    // What:     `let _ = fs::remove_dir_all(&root);`. Best-effort cleanup.
    // Why:      Leave no fixture behind.
    let _ = fs::remove_dir_all(&root);
}

// What:     `fn approx_eq(a: f32, b: f32) -> bool` test helper: true when two
//           floats sit within a tiny tolerance of each other.
// Why:      Float math is not bit-exact, and a direct `==` on floats is both
//           fragile and flagged by clippy; compare distances instead.
fn approx_eq(
    a: f32,
    b: f32,
) -> bool {
    // What:     `const TOLERANCE: f32 = 1e-6;`. Largest allowed difference;
    //           `1e-6` is scientific notation for 0.000001.
    // Why:      Far below any audible difference, loose enough for f32 rounding.
    const TOLERANCE: f32 = 1e-6;
    // What:     `(a - b).abs() < TOLERANCE`. Subtract, take the magnitude with
    //           `.abs()`, then compare with `<`. Tail expression -> return.
    // Why:      Distance-based equality avoids the float `==` trap.
    return (a - b).abs() < TOLERANCE;
}

// What:     `#[test]` marks the next function as a test case.
// Why:      `cargo test` discovers and runs it.
#[test]
fn process_sample_applies_gain_then_clamps() {
    // What:     `assert!(approx_eq(process_sample(0.0, 1.0), 0.0));`. `assert!(cond)`
    //           panics (failing the test) when `cond` is false.
    // Why:      Silence in must stay silence out, whatever the gain.
    assert!(approx_eq(process_sample(0.0, 1.0), 0.0));

    // What:     unity gain passes a below-range sample through unchanged.
    // Why:      No clamp when within range.
    assert!(approx_eq(process_sample(0.5, 1.0), 0.5));

    // What:     the gain multiplies the sample (0.8 * 0.5 = 0.4).
    // Why:      Prove the combined gain is applied.
    assert!(approx_eq(process_sample(0.8, 0.5), 0.4));

    // What:     a result above 1.0 (1.5 * 1.0) is clamped to exactly 1.0.
    // Why:      The clamp backstops anything that would exceed full scale.
    assert!(approx_eq(process_sample(1.5, 1.0), 1.0));
    // What:     a result below -1.0 (-2.0 * 1.0) is clamped to exactly -1.0.
    // Why:      Clamp is symmetric.
    assert!(approx_eq(process_sample(-2.0, 1.0), -1.0));
}

// What:     `MACOS_SYSTEM_EXTENSIONS_BY_TYPE` maps each UTI the bundle declares to
//           the filename extensions macOS itself gives it.
// Why:      The plist names UTIs, not extensions, so the test translates them to compare
//           with `AUDIO_EXTENSIONS`.
// Source:   copied from `/System/Library/CoreServices/CoreTypes.bundle/Contents/Info.plist`
//           on macOS 27.2.1 (UTExportedTypeDeclarations' public.filename-extension tags).
const MACOS_SYSTEM_EXTENSIONS_BY_TYPE: &[(&str, &[&str])] = &[
    ("org.xiph.flac", &["flac"]),
    ("com.microsoft.waveform-audio", &["wav", "wave"]),
    ("public.mp3", &["mp3"]),
    ("org.xiph.ogg-audio", &["ogg", "oga", "opus"]),
    ("com.apple.m4a-audio", &["m4a"]),
    ("com.apple.protected-mpeg-4-audio-b", &["m4b"]),
    ("public.mpeg-4-audio", &["mp4"]),
    ("public.mpeg-4", &["mp4"]),
    ("public.aac-audio", &["aac"]),
    ("public.aiff-audio", &["aiff", "aif"]),
    ("public.aifc-audio", &["aifc"]),
];

// What:     `declared_content_types` reads every UTI listed under a
//           `LSItemContentTypes` key in the plist text.
// Why:      The test compares what Finder will be told the player opens with the code's list.
fn declared_content_types(plist: &str) -> Vec<String> {
    // What:     `types` collects the UTI strings in the order the plist lists them.
    // Why:      The test needs all of them.
    let mut types: Vec<String> = Vec::new();
    // What:     `in_item_types` is true between `<key>LSItemContentTypes</key>` and its `</array>`.
    // Why:      Only the strings in that array are UTIs; names and roles are other strings.
    let mut in_item_types = false;
    // What:     `for line in plist.lines()` visits each line of the plist text.
    // Why:      The plist is written one key or value per line.
    for line in plist.lines() {
        // What:     `let trimmed = line.trim();` drops surrounding whitespace.
        // Why:      XML indentation differs between keys and strings.
        let trimmed = line.trim();
        // What:     `if trimmed == "<key>LSItemContentTypes</key>"` starts reading a UTI array.
        // Why:      The UTIs follow this key inside its array.
        if trimmed == "<key>LSItemContentTypes</key>" {
            in_item_types = true;
            continue;
        }
        // What:     `if !in_item_types { continue; }` skips lines outside that array.
        // Why:      Other document-type strings are not UTIs.
        if !in_item_types {
            continue;
        }
        // What:     `if trimmed == "</array>"` ends the UTI array.
        // Why:      The next document type starts after this close tag.
        if trimmed == "</array>" {
            in_item_types = false;
            continue;
        }
        // What:     `if let Some(inner) = trimmed.strip_prefix("<string>")` reads a value line's text;
        //           `.and_then(|rest| rest.strip_suffix("</string>"))` removes the closing tag.
        // Why:      Each UTI is one `<string>` line in the array.
        if let Some(inner) = trimmed
            .strip_prefix("<string>")
            .and_then(|rest| return rest.strip_suffix("</string>"))
        {
            types.push(inner.to_string());
        }
    }
    // What:     `return types;` hands back the collected UTIs.
    // Why:      The caller compares them with the code's extensions.
    return types;
}

// What:     `#[test]` marks the next function as a test case.
// Why:      The macOS Info.plist cannot share AUDIO_EXTENSIONS, so this guard checks they agree.
#[test]
fn macos_document_types_cover_exactly_the_players_audio_extensions() {
    // What:     `let plist = include_str!("../macos/Info.plist");` inlines the plist at compile time.
    // Why:      The test reads the committed document types.
    let plist = include_str!("../macos/Info.plist");
    // What:     `let types = declared_content_types(plist);` lists every declared UTI.
    // Why:      It is the plist's side of the comparison.
    let types = declared_content_types(plist);
    // What:     `assert!(plist.contains("<key>CFBundleDocumentTypes</key>"), ...)` checks the key exists.
    // Why:      Without it, Finder offers the player for no file.
    assert!(
        plist.matches("<key>CFBundleDocumentTypes</key>").count() == 1,
        "macos/Info.plist must declare CFBundleDocumentTypes once"
    );
    // What:     `LSHandlerRank`, `Alternate`, `CFBundleTypeRole` and `Viewer` counts must all be two.
    // Why:      Both the audio and folder document types must be Alternate viewers.
    assert_eq!(
        plist.matches("<key>LSHandlerRank</key>").count(),
        2,
        "each document type must have an LSHandlerRank"
    );
    assert_eq!(
        plist.matches("<string>Alternate</string>").count(),
        2,
        "each document type must rank Alternate"
    );
    assert_eq!(
        plist.matches("<key>CFBundleTypeRole</key>").count(),
        2,
        "each document type must have a role"
    );
    assert_eq!(
        plist.matches("<string>Viewer</string>").count(),
        2,
        "each document type must be Viewer"
    );
    // What:     `assert!(types.iter().any(|name| name == "public.folder"), ...)` checks folders are declared.
    // Why:      Finder offers the player for folders dropped on the Dock icon or Open With.
    assert!(
        types.iter().any(|name| return name == "public.folder"),
        "macos/Info.plist must declare public.folder"
    );
    // What:     `declared_extensions` collects the extensions the macOS system tags give the declared UTIs,
    //           other than the folder UTI.
    // Why:      It lets the test compare the plist with the code's `AUDIO_EXTENSIONS`.
    let mut declared_extensions: Vec<&str> = Vec::new();
    for name in &types {
        if name == "public.folder" {
            continue;
        }
        // What:     `entry` finds the system tags of this UTI; `match` fails the test for an unknown UTI.
        // Why:      Every declared audio UTI must be one macOS itself declares.
        match MACOS_SYSTEM_EXTENSIONS_BY_TYPE
            .iter()
            .find(|(known, _extensions)| return *known == name)
        {
            Some((_name, extensions)) => {
                for extension in *extensions {
                    declared_extensions.push(extension);
                }
            }
            None => panic!("macos/Info.plist declares an unknown UTI: {name}"),
        }
    }
    // What:     Sort and deduplicate the extensions the plist covers.
    // Why:      `public.mpeg-4-audio` and `public.mpeg-4` both carry `mp4`, so one extension repeats.
    declared_extensions.sort();
    declared_extensions.dedup();
    // What:     `expected` is the sorted copy of `AUDIO_EXTENSIONS`.
    // Why:      Comparing sorted lists checks both directions: nothing extra and nothing missing.
    let mut expected: Vec<&str> = AUDIO_EXTENSIONS.to_vec();
    expected.sort();
    // What:     `assert_eq!(declared_extensions, expected, ...)` compares both lists.
    // Why:      A new audio extension in code or a dropped plist type fails here.
    assert_eq!(
        declared_extensions, expected,
        "macos/Info.plist document types must cover exactly AUDIO_EXTENSIONS"
    );
}

// What:     `fn windows_setup_audio_extensions(script: &str) -> Vec<String>` reads the audio
//           extensions the Windows setup script registers under `OpenWithProgids`.
//           `Vec<String>` is an owned growable list, the sibling of the borrowed slice `&[String]`.
// Why:      The installer script is not Rust, so this guard compares its registered types with
//           `AUDIO_EXTENSIONS`.
//
// In TS you'd write (pseudocode):
// ```ts
// function windowsSetupAudioExtensions(script: string): string[] {
//   return script.split("\n")
//     .filter((line) => line.includes("\\OpenWithProgids\"") && line.includes("Monochromatic.MusicPlayer.Song"))
//     .map((line) => line.match(/Software\\\\Classes\\\\.([^\\\\]+)\\\\OpenWithProgids/)?.[1])
//     .filter((ext): ext is string => ext !== undefined);
// }
// ```
fn windows_setup_audio_extensions(script: &str) -> Vec<String> {
    // What:     `extensions` collects the `.ext` names in the order the script lists them.
    // Why:      The caller sorts and compares them with `AUDIO_EXTENSIONS`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extensions: string[] = [];
    // ```
    let mut extensions: Vec<String> = Vec::new();
    // What:     `for line in script.lines()` visits each line of the installer script.
    // Why:      Each OpenWithProgids registration is one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of script.split("\n")) { ... }
    // ```
    for line in script.lines() {
        // What:     `if !line.contains("\\OpenWithProgids\"")` skips lines that are not an extension's
        //           OpenWithProgids value.
        // Why:      Only those lines carry the subkey with the extension.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!line.includes("\\OpenWithProgids\"")) continue;
        // ```
        if !line.contains("\\OpenWithProgids\"") {
            continue;
        }
        // What:     `if let Some(start) = line.find("Software\\Classes\\.")` finds the start of the
        //           extension inside the subkey; `if let Some(...)` is a one-arm match that runs only
        //           when the text is present.
        // Why:      The text between this marker and `\OpenWithProgids` is the extension without its dot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = line.indexOf("Software\\\\Classes\\\\.");
        // if (start === -1) continue;
        // ```
        if let Some(start) = line.find("Software\\Classes\\.") {
            // What:     `let from_extension = &line[start + "Software\\Classes\\.".len()..]` borrows
            //           the rest of the line after the prefix; `[..]` is a string slice by byte range.
            // Why:      The extension ends where `\OpenWithProgids` begins.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const fromExtension = line.slice(start + prefix.length);
            // ```
            let from_extension = &line[start + "Software\\Classes\\.".len()..];
            // What:     `if let Some(end) = from_extension.find("\\OpenWithProgids")` finds the end of
            //           the extension; `.push(from_extension[..end].to_owned())` copies it into the list.
            // Why:      `to_owned()` turns the borrowed slice into an owned `String` the vector keeps.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const end = fromExtension.indexOf("\\OpenWithProgids");
            // if (end !== -1) extensions.push(fromExtension.slice(0, end));
            // ```
            if let Some(end) = from_extension.find("\\OpenWithProgids") {
                extensions.push(from_extension[..end].to_owned());
            }
        }
    }
    // What:     `return extensions;` hands back the collected extension names.
    // Why:      The caller compares them with the player's own list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return extensions;
    // ```
    return extensions;
}

// What:     `#[test]` marks a function the test runner calls.
// Why:      The Inno Setup script cannot share `AUDIO_EXTENSIONS`, so this guard fails when the two
//           lists differ.
// In TS you'd write (pseudocode): test('Windows setup registers exactly the player audio types', () => { ... });
#[test]
fn windows_setup_registers_exactly_the_players_audio_extensions() {
    // What:     `include_str!("../windows/music-player.iss")` inlines the setup script.
    // Why:      It is the installer's side of the comparison.
    let script = include_str!("../windows/music-player.iss");
    // What:     `let mut declared = windows_setup_audio_extensions(script);` lists the registered
    //           extensions.
    // Why:      Sorting both sides makes the comparison order-independent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const declared = windowsSetupAudioExtensions(script).sort();
    // ```
    let mut declared = windows_setup_audio_extensions(script);
    declared.sort();
    // What:     `let mut expected: Vec<&str> = AUDIO_EXTENSIONS.to_vec(); expected.sort();` copies the
    //           player's own list and sorts it.
    // Why:      Compare both directions: nothing extra and nothing missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = [...AUDIO_EXTENSIONS].sort();
    // ```
    let mut expected: Vec<&str> = AUDIO_EXTENSIONS.to_vec();
    expected.sort();
    // What:     `assert_eq!(declared, expected, ...)` compares the two sorted lists.
    // Why:      A new audio extension in code or a dropped installer entry fails here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(declared).toEqual(expected);
    // ```
    assert_eq!(
        declared, expected,
        "windows/music-player.iss OpenWithProgids entries must cover exactly AUDIO_EXTENSIONS"
    );
}
