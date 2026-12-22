//! What:
//!  Fixture reading and pure-function calls for the quoted-run and nested path controls.
//! Why:
//!  the five controls replay the same inputs the committed source-move path corpus holds,
//!  so the tests select each input by its distinctive fixture field and call the Rust implementation directly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const caseJson = JSON.parse(readFileSync(join(fixtureRoot, 'cases', name, 'case.json'), 'utf8'));
//! ```

/// Import the folder-twice input record and its spelling check.
///
/// What:
///  `SpellingsThatDisagreeInput` carries the file text before and after one move;
///  `spellings_that_disagree` answers each refusal sentence for a file that names one folder two ways.
/// Why:
///  four of the five controls exercise this function on captured fixture inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { spellingsThatDisagree, type SpellingsThatDisagreeInput } from './native-source-folder-move-a-file-that-writes-a-folder-twice.ts';
/// ```
use git_policy_cli_container_tests::source_move_path_folder_twice::SpellingsThatDisagreeInput;
/// Import the spelling check separately for the call expression below.
///
/// What:
///  `spellings_that_disagree` returns one refusal sentence per path the file writes two ways.
/// Why:
///  the controls compare its exact answer with the captured TypeScript answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spellingsThatDisagree(input);
/// ```
use git_policy_cli_container_tests::source_move_path_folder_twice::spellings_that_disagree;
/// Import the path-attribute input and its rewrite reader.
///
/// What:
///  `PathAttributeRewritesInput` names the moved file and every placement;
///  `path_attribute_rewrites_of` answers the `#[path]` value pairs a move rewrites.
/// Why:
///  the fifth control checks the bare sibling name when both files land in one target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { pathAttributeRewritesOf, type PathAttributeRewritesInput } from './native-source-folder-move-the-path-attributes-of-a-file.ts';
/// ```
use git_policy_cli_container_tests::source_move_path_path_attributes_of_file::PathAttributeRewritesInput;
/// Import the path-attribute rewrite reader for the call expression below.
///
/// What:
///  `path_attribute_rewrites_of` returns the `#[path]` pairs longest first.
/// Why:
///  the control checks the expected pair is present and calls the text rewrite with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await pathAttributeRewritesOf(input);
/// ```
use git_policy_cli_container_tests::source_move_path_path_attributes_of_file::path_attribute_rewrites_of;
/// Import the text rewrite input and its rewrite pass.
///
/// What:
///  `RewriteTextInput` carries one file's text and every rewrite list;
///  `rewrite_text` returns the text after the move's single rewriting pass.
/// Why:
///  the fifth control checks the literal `#[path]` value in a file's text is rewritten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { rewriteText, type RewriteTextInput } from './native-source-folder-move-rewriting-a-files-text.ts';
/// ```
use git_policy_cli_container_tests::source_move_path_rewrite_text::RewriteTextInput;
/// Import the text rewrite pass for the call expression below.
///
/// What:
///  `rewrite_text` answers the whole rewritten text of one file.
/// Why:
///  the control compares the exact output text with the TypeScript assertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // rewriteText(input);
/// ```
use git_policy_cli_container_tests::source_move_path_rewrite_text::rewrite_text;
/// Import the shared path rewrite and carried folder records.
///
/// What:
///  `PathRewrite` is one `from`/`to` pair such as a `#[path]` attribute rewrite;
///  `CarriedFolder` names one moved folder and its old paths.
/// Why:
///  fixture inputs are decoded into these records before the library call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { CarriedFolder, PathRewrite } from './native-source-folder-move-types.ts';
/// ```
use git_policy_cli_container_tests::source_move_path_types::CarriedFolder;
/// Import the path rewrite record for the fixture decoders below.
///
/// What:
///  `PathRewrite` carries one old path and the new path it becomes.
/// Why:
///  `parse::rewrites_of` and the path-attribute result use this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const rewrites: PathRewrite[] = [];
/// ```
use git_policy_cli_container_tests::source_move_path_types::PathRewrite;
/// Import the file placement record.
///
/// What:
///  `FilePlacement` names one moved file's source,
///  target and module facts;
///  its sibling `PlacementAnswer` carries the whole move answer.
/// Why:
///  the path-attribute and text-rewrite calls read placements from the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { FilePlacement } from './native-source-folder-placement.ts';
/// ```
use git_policy_cli_container_tests::source_placement::FilePlacement;
/// Import JSON value reading for the committed fixture text.
///
/// What:
///  `Value` is serde_json's owned JSON tree;
///  its sibling `Map` is one JSON object inside it.
/// Why:
///  every source-move fixture is a JSON document with `request` and `expected` members.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(fixtureText);
/// ```
use serde_json::Value;
/// Import filesystem and path helpers.
///
/// What:
///  `fs` reads one committed fixture file;
///  `Path` and `PathBuf` join paths from the crate manifest directory.
/// Why:
///  nextest may run from another directory,
///  so fixture paths are crate-relative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readFileSync(join(manifestDirectory, 'fixtures/source-move-paths/cases', name, 'case.json'), 'utf8');
/// ```
use std::fs;
/// Import the path types for the fixture root.
///
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` is its owned sibling;
///  the borrowed type is enough for joining below.
/// Why:
///  the fixture root is built from the compile-time manifest directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const root = join(process.cwd(), 'package/git-policy/cli.container-tests/fixtures/source-move-paths');
/// ```
use std::path::Path;
/// Import the owned path type for the fixture root return value.
///
/// What:
///  `PathBuf` owns a growable filesystem path;
///  its sibling `Path` borrows one.
/// Why:
///  returning the joined fixture root needs ownership beyond the function body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const root: string = join(...);
/// ```
use std::path::PathBuf;

/// The root folder holding the committed source-move path fixtures.
///
/// What:
///  `fixture_root` joins the crate manifest directory with the fixture folder.
/// Why:
///  every control reads the same captured corpus regardless of the runner's directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureRoot(): string {
///   return join(import.meta.dirname, '..', 'fixtures/source-move-paths');
/// }
/// ```
fn fixture_root() -> PathBuf {
    // `root` owns the joined fixture directory path.
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/source-move-paths");
    // `return` hands the owned path to the caller.
    return root;
}

/// Read one captured case file into its JSON document.
///
/// What:
///  `read_case` reads `cases/<case_name>/case.json` below the fixture root and parses JSON.
/// Why:
///  the tests select inputs from this captured oracle instead of copying input text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readCase(name: string): unknown {
///   return JSON.parse(readFileSync(join(fixtureRoot(), 'cases', name, 'case.json'), 'utf8'));
/// }
/// ```
fn read_case(case_name: &str) -> Value {
    // `path` owns the case file path under the fixture root.
    let path: PathBuf = fixture_root().join("cases").join(case_name).join("case.json");
    // `case_text` is the owned UTF-8 file contents.
    let case_text: String = fs::read_to_string(path).expect("source-move path case file is readable");
    // `parsed` is the parsed JSON document; `return` hands it to the caller.
    let parsed: Value = serde_json::from_str(case_text.as_str()).expect("source-move path case is valid JSON");
    return parsed;
}

/// Select one request input from a captured case by a distinctive field.
///
/// What:
///  `matching_input` scans `request.inputs` and clones the first JSON object the predicate accepts.
/// Why:
///  each control names the exact input it exercises while sharing the committed fixture text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matchingInput(caseName: string, description: string, matches: (input: unknown) => boolean): unknown {
///   const found = readCase(caseName).request.inputs.find(matches);
///   if (found === undefined) throw new Error(`missing ${description}`);
///   return found;
/// }
/// ```
fn matching_input(
    case_name: &str,
    description: &str,
    matches: impl Fn(&Value) -> bool,
) -> Value {
    // `case_document` owns the whole case JSON document.
    let case_document: Value = read_case(case_name);
    // `inputs` borrows the list of request inputs.
    let inputs: &Vec<Value> = case_document["request"]["inputs"]
        .as_array()
        .expect("case request holds an input list");
    // `input` visits each fixture input in captured order.
    for input in inputs {
        if matches(input) {
            // `return` hands back an owned copy of the matched input object.
            return input.clone();
        }
    }
    panic!("case {case_name} holds no input: {description}");
}

/// Read one required string field of a fixture object.
///
/// What:
///  `text_of` returns the string stored under `key`.
/// Why:
///  spelling inputs and placements store every text as a JSON string field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textOf(value: Record<string, unknown>, key: string): string {
///   return value[key] as string;
/// }
/// ```
fn text_of<'a>(
    value: &'a Value,
    key: &str,
) -> &'a str {
    // `return` borrows the string field from the fixture object.
    return value[key].as_str().expect("fixture field is a string");
}

/// Read one optional string field of a fixture object.
///
/// What:
///  `optional_text_of` returns the string under `key` or `None` when absent.
/// Why:
///  a placement's `shelf` field may be omitted in captured fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionalTextOf(value: Record<string, unknown>, key: string): string | undefined {
///   return typeof value[key] === 'string' ? value[key] : undefined;
/// }
/// ```
fn optional_text_of(
    value: &Value,
    key: &str,
) -> Option<String> {
    // `return` maps an absent or non-string field to `None` and copies a present one.
    return value
        .get(key)
        .and_then(Value::as_str)
        .map(|field| return field.to_string());
}

/// Read one string list field of a fixture object.
///
/// What:
///  `strings_of` collects a JSON string array into owned `String` values.
/// Why:
///  carried folder paths and child-folder lists are stored as string arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stringsOf(value: Record<string, unknown>, key: string): string[] {
///   return (value[key] as unknown[]).map((item) => item as string);
/// }
/// ```
fn strings_of(
    value: &Value,
    key: &str,
) -> Vec<String> {
    // `return` copies each string element of the field array.
    return value[key]
        .as_array()
        .expect("fixture field is a string list")
        .iter()
        .map(|item| return item.as_str().expect("fixture list item is a string").to_string())
        .collect();
}

/// Read one placement record from a fixture object.
///
/// What:
///  `placement_of` maps the TypeScript wire field names into `FilePlacement`.
/// Why:
///  path-attribute and text-rewrite inputs carry their placement rows as JSON objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placementOf(row: Record<string, unknown>): FilePlacement {
///   return { source: row.source, module: row.module, target: row.target, targetModule: row.targetModule,
///     targetFolder: row.targetFolder, modulePath: row.modulePath, shelf: row.shelf, crate: row.crate, rule: row.rule };
/// }
/// ```
fn placement_of(value: &Value) -> FilePlacement {
    // `return` builds the borrowed-field values into an owned placement record.
    return FilePlacement {
        source: text_of(value, "source").to_string(),
        module: text_of(value, "module").to_string(),
        target: text_of(value, "target").to_string(),
        target_module: text_of(value, "targetModule").to_string(),
        target_folder: text_of(value, "targetFolder").to_string(),
        module_path: text_of(value, "modulePath").to_string(),
        shelf: optional_text_of(value, "shelf"),
        crate_name: text_of(value, "crate").to_string(),
        rule: text_of(value, "rule").to_string(),
    };
}

/// Read one placement list from a fixture object.
///
/// What:
///  `placements_of` maps each placement row into a `FilePlacement`.
/// Why:
///  the path-attribute and text-rewrite calls take the whole placement list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placementsOf(value: unknown): FilePlacement[] {
///   return (value as unknown[]).map(placementOf);
/// }
/// ```
fn placements_of(value: &Value) -> Vec<FilePlacement> {
    // `return` collects each converted placement row.
    return value
        .as_array()
        .expect("placements field is a list")
        .iter()
        .map(placement_of)
        .collect();
}

/// Read one path rewrite list from a fixture object.
///
/// What:
///  `rewrites_of` deserializes each `from`/`to` pair into a `PathRewrite`.
/// Why:
///  the spelling and text-rewrite calls take captured rewrite lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewritesOf(value: unknown): PathRewrite[] {
///   return value as PathRewrite[];
/// }
/// ```
fn rewrites_of(value: &Value) -> Vec<PathRewrite> {
    // `return` decodes the JSON array through the record's serde implementation.
    return serde_json::from_value(value.clone()).expect("path rewrite list parses");
}

/// Read one carried folder list from a fixture object.
///
/// What:
///  `carried_of` deserializes each carried folder record into `CarriedFolder`.
/// Why:
///  spelling controls hand the captured carried folder list to the library function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function carriedOf(value: unknown): CarriedFolder[] {
///   return value as CarriedFolder[];
/// }
/// ```
fn carried_of(value: &Value) -> Vec<CarriedFolder> {
    // `return` decodes the JSON array through the record's serde implementation.
    return serde_json::from_value(value.clone()).expect("carried folder list parses");
}

/// Run the spelling check on one selected fixture input.
///
/// What:
///  `spellings_for` loads one captured spelling input and converts it to `SpellingsThatDisagreeInput`.
/// Why:
///  the four spelling controls assert the exact answer for their distinctive inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spellingsFor(caseName: string, description: string, matches: (input: unknown) => boolean): string[] {
///   const input = matchingInput(caseName, description, matches);
///   return spellingsThatDisagree(input);
/// }
/// ```
pub fn spellings_for(
    case_name: &str,
    description: &str,
    matches: impl Fn(&Value) -> bool,
) -> Vec<String> {
    // `input` owns the selected fixture input object.
    let input: Value = matching_input(case_name, description, matches);
    // `carried` owns the carried folder records decoded from the input.
    let carried: Vec<CarriedFolder> = carried_of(&input["carried"]);
    // `rewrites` owns the path rewrite records decoded from the input.
    let rewrites: Vec<PathRewrite> = rewrites_of(&input["rewrites"]);
    // `child_folders` owns the listed child folder names.
    let child_folders: Vec<String> = strings_of(&input, "childFolders");
    // `return` hands the library's refusal sentences to the control.
    return spellings_that_disagree(&SpellingsThatDisagreeInput {
        path: text_of(&input, "path"),
        before: text_of(&input, "before"),
        after: text_of(&input, "after"),
        carried: carried.as_slice(),
        rewrites: rewrites.as_slice(),
        source_root: text_of(&input, "sourceRoot"),
        child_folders: child_folders.as_slice(),
    });
}

/// Run the path-attribute rewrite reader on the fixture input for one source file.
///
/// What:
///  `path_attribute_rewrites_for_source` selects the input whose source is the given path.
/// Why:
///  the fifth control checks the pair produced when both files land in one target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pathAttributeRewritesForSource(source: string): Promise<PathRewrite[]> {
///   const input = matchingInput('path-attribute-rewrites', source, (one) => one.source === source);
///   return await pathAttributeRewritesOf({ source, placements: input.placements });
/// }
/// ```
pub fn path_attribute_rewrites_for_source(
    case_name: &str,
    source: &str,
) -> Vec<PathRewrite> {
    // `input` owns the selected path-attribute fixture input.
    let input: Value = matching_input(case_name, source, |one| {
        return one["source"].as_str() == Some(source);
    });
    // `placements` owns the placement rows the fixture names.
    let placements: Vec<FilePlacement> = placements_of(&input["placements"]);
    // `return` hands the library's longest-first rewrite pairs to the control.
    return path_attribute_rewrites_of(&PathAttributeRewritesInput {
        source,
        placements: placements.as_slice(),
        text: "",
        crate_root: None,
        source_root: "",
    })
    .expect("path attribute rewrite reads no tree");
}

/// Run the text rewrite pass on one selected fixture input.
///
/// What:
///  `rewrite_text_for` selects the input by its folder and a text marker.
/// Why:
///  the fifth control checks the literal `#[path]` value is rewritten in a whole file text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewriteTextFor(caseName: string, folder: string, marker: string): string {
///   const input = matchingInput(caseName, marker, (one) => one.folder === folder && one.text.includes(marker));
///   return rewriteText({ ...input, folder, placements: input.placements, paths: input.paths,
///     pathAttributes: input.pathAttributes, bareFolder: input.bareFolder });
/// }
/// ```
pub fn rewrite_text_for(
    case_name: &str,
    folder: &str,
    marker: &str,
) -> String {
    // `input` owns the selected rewrite-text fixture input.
    let input: Value = matching_input(case_name, marker, |one| {
        return one["folder"].as_str() == Some(folder)
            && one["text"]
                .as_str()
                .is_some_and(|text| return text.contains(marker));
    });
    // `placements` owns the placement rows the fixture names.
    let placements: Vec<FilePlacement> = placements_of(&input["placements"]);
    // `paths` owns the ordinary path rewrite pairs; this input carries none.
    let paths: Vec<PathRewrite> = rewrites_of(&input["paths"]);
    // `path_attributes` owns the `#[path]` value pairs the control supplies.
    let path_attributes: Vec<PathRewrite> = rewrites_of(&input["pathAttributes"]);
    // `bare_folder` states whether the folder's bare backticked name is rewritten.
    let bare_folder: bool = input["bareFolder"]
        .as_bool()
        .expect("bareFolder field is a boolean");
    // `return` hands the library's rewritten text to the control.
    return rewrite_text(&RewriteTextInput {
        text: text_of(&input, "text"),
        folder: text_of(&input, "folder"),
        source_folder: input.get("sourceFolder").and_then(Value::as_str),
        placements: placements.as_slice(),
        paths: paths.as_slice(),
        reexports: None,
        super_rewrites: None,
        path_attributes: Some(path_attributes.as_slice()),
        includes: None,
        braced_uses: None,
        declared_pairs: None,
        bare_folder,
        the_folder_goes: input.get("theFolderGoes").and_then(Value::as_bool),
        names_every_target_folder: input.get("namesEveryTargetFolder").and_then(Value::as_bool),
    });
}
