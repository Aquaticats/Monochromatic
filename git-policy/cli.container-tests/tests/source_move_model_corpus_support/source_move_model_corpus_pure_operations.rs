//! Pure operations of the source move model replayed from captured requests.

use super::object_of;
use super::source_move_model_corpus_shapes::sample_move_report;
use super::source_move_model_corpus_shapes::sample_write_plan;
use super::source_move_model_corpus_values::file_placement;
use super::source_move_model_corpus_values::path_rewrite;
use super::source_move_model_corpus_values::placement_answer;
use super::source_move_model_corpus_values::split_index;
use super::source_move_model_corpus_values::string_map;
use super::source_move_model_corpus_values::strings;
use super::source_move_model_corpus_values::target_blocks;
use super::string_array;
use git_policy_cli_container_tests::sidecar_locks_collation::sort_code_units;
use git_policy_cli_container_tests::source_move_model::AllowLineAnswer;
use git_policy_cli_container_tests::source_move_model::AllowLineContext;
use git_policy_cli_container_tests::source_move_model::AllowLineOptions;
use git_policy_cli_container_tests::source_move_model::DOC_LINE_TEXT_LIMIT;
use git_policy_cli_container_tests::source_move_model::FolderModulePaths;
use git_policy_cli_container_tests::source_move_model::NO_GIT_ANSWER;
use git_policy_cli_container_tests::source_move_model::NoAllowLineAnswer;
use git_policy_cli_container_tests::source_move_model::NoFileAtThePath;
use git_policy_cli_container_tests::source_move_model::NoFilesKept;
use git_policy_cli_container_tests::source_move_model::NoGitAnswer;
use git_policy_cli_container_tests::source_move_model::OLD_TOP_DOCS_PAGE;
use git_policy_cli_container_tests::source_move_model::PATHS_NAMED_IN_A_REFUSAL;
use git_policy_cli_container_tests::source_move_model::THE_FILE_KEYED_MOVERS_TEST_FILE;
use git_policy_cli_container_tests::source_move_model::THE_FILE_SUFFIXES_A_MOVE_READS;
use git_policy_cli_container_tests::source_move_model::THE_REMOVED_ITEM_MARKER;
use git_policy_cli_container_tests::source_move_model::THIS_TOOLS_OWN_FILE_STEM;
use git_policy_cli_container_tests::source_move_model::TestFileNames;
use git_policy_cli_container_tests::source_move_model_files_a_folder_keeps::SidecarsInput;
use git_policy_cli_container_tests::source_move_model_files_a_folder_keeps::TheFilesKept;
use git_policy_cli_container_tests::source_move_model_files_a_folder_keeps::staying_placement;
use git_policy_cli_container_tests::source_move_model_files_a_folder_keeps::the_files_a_folder_keeps;
use git_policy_cli_container_tests::source_move_model_files_a_folder_keeps::the_sidecars_that_follow;
use git_policy_cli_container_tests::source_move_model_files_a_target_folder_holds::FilesOfTargetFolderInput;
use git_policy_cli_container_tests::source_move_model_files_a_target_folder_holds::files_of_target_folder;
use git_policy_cli_container_tests::source_move_model_files_a_target_folder_holds::merged_index;
use git_policy_cli_container_tests::source_move_model_files_a_target_folder_holds::names_of_block;
use git_policy_cli_container_tests::source_move_model_files_a_target_folder_holds::sentence_of_block;
use git_policy_cli_container_tests::source_move_model_files_a_target_folder_holds::test_only_names_of;
use git_policy_cli_container_tests::source_move_model_folder_paths_of_a_move::NestedFolderRewritesInput;
use git_policy_cli_container_tests::source_move_model_folder_paths_of_a_move::nested_folder_rewrites_of;
use git_policy_cli_container_tests::source_move_model_path_of_each_move::LinkTargetAfterTheMoveInput;
use git_policy_cli_container_tests::source_move_model_path_of_each_move::folder_after_the_move;
use git_policy_cli_container_tests::source_move_model_path_of_each_move::last_segment;
use git_policy_cli_container_tests::source_move_model_path_of_each_move::link_target_after_the_move;
use git_policy_cli_container_tests::source_move_model_path_of_each_move::module_prefix_of;
use git_policy_cli_container_tests::source_move_model_path_of_each_move::target_folder_paths;
use git_policy_cli_container_tests::source_move_model_path_of_each_move::targets_of;
use git_policy_cli_container_tests::source_move_model_path_of_each_move::without_level;
use git_policy_cli_container_tests::source_move_model_reading_the_target_blocks::line_of;
use git_policy_cli_container_tests::source_move_model_reading_the_target_blocks::reported_indexes;
use git_policy_cli_container_tests::source_move_model_reading_the_target_blocks::word_of;
use git_policy_cli_container_tests::source_move_model_records::UndoAnswer;
use git_policy_cli_container_tests::source_move_model_records::UndoAnswerIndex;
use git_policy_cli_container_tests::source_move_model_records::UndoStep;
use git_policy_cli_container_tests::source_move_model_report_records::AddedAllowLine;
use serde_json::Value;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// A local implementation of the folder module path seam for the pure nest test.
struct LocalFolderModulePaths;

/// The folder module path rule the nested-folder rewrites read.
impl FolderModulePaths for LocalFolderModulePaths {
    /// Strip the source root's level from the folder path.
    fn module_path_of_folder(
        &self,
        path: &str,
        source_root: &str,
    ) -> String {
        if source_root.is_empty() {
            return path.to_string();
        }
        let prefix: String = format!("{source_root}/");
        return match path.strip_prefix(prefix.as_str()) {
            Some(rest) => rest.to_string(),
            None => path.to_string(),
        };
    }
}

/// The test-file predicate the mounted-name scan reads.
struct LocalTestFileNames;

/// Whether a crate-root path is a file only tests compile.
impl TestFileNames for LocalTestFileNames {
    /// Read the four test-only shapes the layout rules leave out.
    fn is_a_test_file(
        &self,
        path: &str,
    ) -> bool {
        let segments: Vec<&str> = path.split('/').collect();
        let name: &str = segments.last().copied().unwrap_or("");
        if name.ends_with("_tests.rs") || name.ends_with("_test.rs") || name == "tests.rs" {
            return true;
        }
        if segments.len() > 1 {
            return segments[..segments.len() - 1].contains(&"tests");
        }
        return false;
    }
}

/// Run one pure operation and serialize its value.
pub fn run_pure(
    operation: &str,
    request: &Value,
) -> Result<Value, super::OutcomeError> {
    return match operation {
        "constants" => Ok(run_constants()),
        "path-of-each-move" => Ok(run_path_of_each_move(request)),
        "link-target-after-the-move" => Ok(run_link_targets(request)),
        "folder-maps-of" => Ok(run_folder_maps(request)),
        "nested-folder-rewrites-of" => Ok(run_nested_rewrites(request)),
        "files-of-target-folder" => Ok(run_files_of_target_folder(request)),
        "target-folder-block-helpers" => Ok(run_block_helpers(request)),
        "files-a-folder-keeps" => Ok(run_files_a_folder_keeps(request)),
        "sidecars-that-follow" => Ok(run_sidecars(request)),
        "staying-placement" => Ok(run_staying_placement(request)),
        "test-only-names-of" => Ok(run_test_only_names(request)),
        "reported-indexes" => Ok(run_reported_indexes(request)),
        "line-of" => {
            let lines: Vec<String> = strings(&request["lines"]);
            let position: usize =
                usize::try_from(request["position"].as_u64().expect("line position"))
                    .expect("position fits usize");
            match line_of(lines.as_slice(), position) {
                Ok(line) => Ok(Value::String(line)),
                Err(error) => Err(error.into()),
            }
        }
        "word-of" => {
            let words: Vec<String> = strings(&request["words"]);
            let position: usize =
                usize::try_from(request["position"].as_u64().expect("word position"))
                    .expect("position fits usize");
            match word_of(words.as_slice(), position) {
                Ok(word) => Ok(Value::String(word)),
                Err(error) => Err(error.into()),
            }
        }
        "shape" => run_shape(request),
        other => panic!("unknown pure operation {other}"),
    };
}

/// Serialize the runtime constants and sentinel descriptions.
fn run_constants() -> Value {
    return object_of(vec![
        (
            "OLD_TOP_DOCS_PAGE",
            Value::String(OLD_TOP_DOCS_PAGE.to_string()),
        ),
        (
            "THE_REMOVED_ITEM_MARKER",
            Value::String(THE_REMOVED_ITEM_MARKER.to_string()),
        ),
        (
            "THIS_TOOLS_OWN_FILE_STEM",
            Value::String(THIS_TOOLS_OWN_FILE_STEM.to_string()),
        ),
        (
            "THE_FILE_KEYED_MOVERS_TEST_FILE",
            Value::String(THE_FILE_KEYED_MOVERS_TEST_FILE.to_string()),
        ),
        (
            "PATHS_NAMED_IN_A_REFUSAL",
            Value::from(PATHS_NAMED_IN_A_REFUSAL),
        ),
        (
            "THE_FILE_SUFFIXES_A_MOVE_READS",
            string_array(
                &THE_FILE_SUFFIXES_A_MOVE_READS
                    .iter()
                    .map(|suffix| return suffix.to_string())
                    .collect::<Vec<String>>(),
            ),
        ),
        ("DOC_LINE_TEXT_LIMIT", Value::from(DOC_LINE_TEXT_LIMIT)),
        (
            "NO_GIT_ANSWER",
            Value::String(NoGitAnswer::DESCRIPTION.to_string()),
        ),
        (
            "NO_ALLOW_LINE_ANSWER",
            Value::String(NoAllowLineAnswer::DESCRIPTION.to_string()),
        ),
        (
            "NO_FILE_AT_THE_PATH",
            Value::String(NoFileAtThePath::DESCRIPTION.to_string()),
        ),
        (
            "NO_FILES_KEPT",
            Value::String(NoFilesKept::DESCRIPTION.to_string()),
        ),
    ]);
}

/// Run the path helper cases and record each family's answers.
fn run_path_of_each_move(request: &Value) -> Value {
    let mut last_segments: Vec<String> = Vec::new();
    for path in strings(&request["lastSegment"]) {
        last_segments.push(last_segment(path.as_str()));
    }
    let mut without_levels: Vec<String> = Vec::new();
    for entry in request["withoutLevel"].as_array().expect("withoutLevel") {
        without_levels.push(without_level(
            entry["path"].as_str().expect("path"),
            entry["sourceRoot"].as_str().expect("sourceRoot"),
        ));
    }
    let mut moved_folders: Vec<String> = Vec::new();
    for entry in request["folderAfterTheMove"]
        .as_array()
        .expect("folderAfterTheMove")
    {
        moved_folders.push(folder_after_the_move(
            entry["path"].as_str().expect("path"),
            entry["levelTake"].as_bool().expect("levelTake"),
            entry["sourceRoot"].as_str().expect("sourceRoot"),
        ));
    }
    let mut prefixes: Vec<String> = Vec::new();
    for path in strings(&request["modulePrefixOf"]) {
        prefixes.push(module_prefix_of(path.as_str()));
    }
    let mut folder_paths: Vec<Value> = Vec::new();
    for entry in request["targetFolderPaths"]
        .as_array()
        .expect("targetFolderPaths")
    {
        let mut placements: Vec<git_policy_cli_container_tests::source_placement::FilePlacement> =
            Vec::new();
        for placement in entry["placements"].as_array().expect("placements") {
            placements.push(file_placement(placement));
        }
        folder_paths.push(Value::Object(
            target_folder_paths(placements.as_slice())
                .into_iter()
                .map(|(key, value)| return (key, Value::String(value)))
                .collect(),
        ));
    }
    let mut target_lists: Vec<Value> = Vec::new();
    for entry in request["targetsOf"].as_array().expect("targetsOf") {
        let mut placements: Vec<git_policy_cli_container_tests::source_placement::FilePlacement> =
            Vec::new();
        for placement in entry["placements"].as_array().expect("placements") {
            placements.push(file_placement(placement));
        }
        target_lists.push(string_array(targets_of(placements.as_slice()).as_slice()));
    }
    return object_of(vec![
        ("lastSegment", string_array(last_segments.as_slice())),
        ("withoutLevel", string_array(without_levels.as_slice())),
        ("folderAfterTheMove", string_array(moved_folders.as_slice())),
        ("modulePrefixOf", string_array(prefixes.as_slice())),
        ("targetFolderPaths", Value::Array(folder_paths)),
        ("targetsOf", Value::Array(target_lists)),
    ]);
}

/// Run the renamed link target cases.
fn run_link_targets(request: &Value) -> Value {
    let mut answers: Vec<Value> = Vec::new();
    for entry in request["cases"].as_array().expect("link cases") {
        let folder_paths: BTreeMap<String, String> = string_map(&entry["folderPaths"]);
        answers.push(Value::String(link_target_after_the_move(
            &LinkTargetAfterTheMoveInput {
                old_target: entry["oldTarget"].as_str().expect("oldTarget"),
                new_link: entry["newLink"].as_str().expect("newLink"),
                crate_root: entry["crateRoot"].as_str().expect("crateRoot"),
                source_folder: entry["sourceFolder"].as_str().expect("sourceFolder"),
                source_root: entry["sourceRoot"].as_str().expect("sourceRoot"),
                level_take: entry["levelTake"].as_bool().expect("levelTake"),
                folder_paths: &folder_paths,
            },
        )));
    }
    return Value::Array(answers);
}

/// Run the folder-map cases.
fn run_folder_maps(request: &Value) -> Value {
    let mut answers: Vec<Value> = Vec::new();
    for entry in request["cases"].as_array().expect("folder map cases") {
        let mut placements: Vec<git_policy_cli_container_tests::source_placement::FilePlacement> =
            Vec::new();
        for placement in entry["placements"].as_array().expect("placements") {
            placements.push(file_placement(placement));
        }
        let mut placement_moved: Vec<
            git_policy_cli_container_tests::source_move_model_records::MovedPath,
        > = Vec::new();
        for moved in entry["placementMoved"].as_array().expect("placementMoved") {
            placement_moved.push(
                git_policy_cli_container_tests::source_move_model_records::MovedPath {
                    from: moved["from"].as_str().expect("from").to_string(),
                    to: moved["to"].as_str().expect("to").to_string(),
                },
            );
        }
        let maps = git_policy_cli_container_tests::source_move_model_folder_paths_of_a_move::the_folder_maps_of(
            &git_policy_cli_container_tests::source_move_model_folder_paths_of_a_move::FolderMapsInput {
                placements: placements.as_slice(),
                placement_moved: placement_moved.as_slice(),
            },
        );
        answers.push(serde_json::to_value(&maps).expect("folder maps serialize"));
    }
    return Value::Array(answers);
}

/// Run the nested-folder rewrite cases.
fn run_nested_rewrites(request: &Value) -> Value {
    let mut answers: Vec<Value> = Vec::new();
    for entry in request["cases"].as_array().expect("nested cases") {
        let mut placements: Vec<git_policy_cli_container_tests::source_placement::FilePlacement> =
            Vec::new();
        for placement in entry["placements"].as_array().expect("placements") {
            placements.push(file_placement(placement));
        }
        let mut standing: Vec<
            git_policy_cli_container_tests::source_move_model_records::PathRewrite,
        > = Vec::new();
        for rewrite in entry["standing"].as_array().expect("standing") {
            standing.push(path_rewrite(rewrite));
        }
        let rewrites = nested_folder_rewrites_of(
            &NestedFolderRewritesInput {
                placements: placements.as_slice(),
                source_folder: entry["sourceFolder"].as_str().expect("sourceFolder"),
                source_root: entry["sourceRoot"].as_str().expect("sourceRoot"),
                standing: standing.as_slice(),
            },
            &LocalFolderModulePaths,
        );
        answers.push(serde_json::to_value(&rewrites).expect("rewrites serialize"));
    }
    return Value::Array(answers);
}

/// Run the target-folder file list cases.
fn run_files_of_target_folder(request: &Value) -> Value {
    let mut placements: Vec<git_policy_cli_container_tests::source_placement::FilePlacement> =
        Vec::new();
    for placement in request["placements"].as_array().expect("placements") {
        placements.push(file_placement(placement));
    }
    let new_source_text: BTreeMap<String, String> = string_map(&request["newSourceText"]);
    let test_only: BTreeSet<String> = strings(&request["testOnly"]).into_iter().collect();
    let mut results: Vec<Value> = Vec::new();
    for target in strings(&request["targets"]) {
        let files = files_of_target_folder(&FilesOfTargetFolderInput {
            placements: placements.as_slice(),
            new_source_text: &new_source_text,
            target: target.as_str(),
            test_only: &test_only,
        });
        results.push(object_of(vec![
            ("target", Value::String(target)),
            (
                "files",
                serde_json::to_value(&files).expect("target files serialize"),
            ),
        ]));
    }
    return object_of(vec![("results", Value::Array(results))]);
}

/// Run the target-block helper queries.
fn run_block_helpers(request: &Value) -> Value {
    let blocks = target_blocks(&request["blocks"]);
    let mut names: Vec<Value> = Vec::new();
    for query in request["nameQueries"].as_array().expect("nameQueries") {
        let block = query["block"]
            .as_str()
            .and_then(|key| return blocks.get(key));
        names.push(string_array(names_of_block(block).as_slice()));
    }
    let mut sentences: Vec<Value> = Vec::new();
    for query in request["sentenceQueries"]
        .as_array()
        .expect("sentenceQueries")
    {
        let block = query["block"]
            .as_str()
            .and_then(|key| return blocks.get(key));
        sentences.push(Value::String(sentence_of_block(
            block,
            query["name"].as_str().expect("sentence query name"),
        )));
    }
    let mut merged: Vec<Value> = Vec::new();
    for query in request["merged"].as_array().expect("merged") {
        merged.push(Value::String(merged_index(
            query["standing"].as_str().expect("standing"),
            strings(&query["carried"]).as_slice(),
        )));
    }
    return object_of(vec![
        ("names", Value::Array(names)),
        ("sentences", Value::Array(sentences)),
        ("merged", Value::Array(merged)),
    ]);
}

/// Run the files-a-folder-keeps cases.
fn run_files_a_folder_keeps(request: &Value) -> Value {
    let mut answers: Vec<Value> = Vec::new();
    for entry in request["cases"].as_array().expect("keeps cases") {
        // The placement answer the keeps reader filters.
        let answer = placement_answer(&entry["answer"]);
        let kept = the_files_a_folder_keeps(
            &answer,
            entry["sourceFolder"].as_str().expect("sourceFolder"),
        );
        match kept {
            TheFilesKept::Files(files) => answers.push(object_of(vec![
                ("noFilesKept", Value::Bool(false)),
                (
                    "files",
                    serde_json::to_value(&files).expect("files serialize"),
                ),
            ])),
            TheFilesKept::NoFilesKept(_sentinel) => {
                answers.push(object_of(vec![("noFilesKept", Value::Bool(true))]))
            }
        }
    }
    return Value::Array(answers);
}

/// Run the sidecar chain cases.
fn run_sidecars(request: &Value) -> Value {
    let mut files: Vec<git_policy_cli_container_tests::source_placement::SourceFile> = Vec::new();
    for entry in request["files"].as_array().expect("files") {
        files.push(super::source_move_model_corpus_values::source_file(entry));
    }
    let mut answers: Vec<Value> = Vec::new();
    for entry in request["cases"].as_array().expect("sidecar cases") {
        let subject_path: &str = entry["subjectPath"].as_str().expect("subjectPath");
        let subject = files
            .iter()
            .find(|file| return file.path == subject_path)
            .expect("subject is in the file list");
        let followed: BTreeSet<String> = strings(&entry["followed"]).into_iter().collect();
        let found = the_sidecars_that_follow(&SidecarsInput {
            files: files.as_slice(),
            subject,
            followed: &followed,
        });
        answers.push(string_array(found.as_slice()));
    }
    return Value::Array(answers);
}

/// Run the staying placement cases.
fn run_staying_placement(request: &Value) -> Value {
    let mut answers: Vec<Value> = Vec::new();
    for entry in request["cases"].as_array().expect("staying cases") {
        let file = super::source_move_model_corpus_values::source_file(&entry["file"]);
        let placement = staying_placement(
            &file,
            entry["sourceRoot"].as_str().expect("sourceRoot"),
            entry["programCrate"].as_str().expect("programCrate"),
        );
        answers.push(serde_json::to_value(&placement).expect("placement serializes"));
    }
    return Value::Array(answers);
}

/// Run the mounted test-only name cases.
fn run_test_only_names(request: &Value) -> Value {
    let texts: BTreeMap<String, String> = string_map(&request["texts"]);
    let mut names: Vec<String> = test_only_names_of(&texts, &LocalTestFileNames)
        .into_iter()
        .collect();
    sort_code_units(names.as_mut_slice());
    return string_array(names.as_slice());
}

/// Run the reported index cases.
fn run_reported_indexes(request: &Value) -> Value {
    let mut split_indexes: Vec<
        git_policy_cli_container_tests::source_placement::SplitIndexPlacement,
    > = Vec::new();
    for entry in request["splitIndexes"].as_array().expect("splitIndexes") {
        split_indexes.push(split_index(entry));
    }
    let reported = reported_indexes(split_indexes.as_slice());
    return serde_json::to_value(&reported).expect("reported indexes serialize");
}

/// Run one report or record shape case.
fn run_shape(request: &Value) -> Result<Value, super::OutcomeError> {
    let name: &str = request["value"].as_str().expect("shape value");
    return match name {
        "move-report" => Ok(serde_json::to_value(sample_move_report()).expect("report serializes")),
        "write-plan" => Ok(serde_json::to_value(sample_write_plan()).expect("plan serializes")),
        "undo-steps" => {
            let steps: Vec<UndoStep> = vec![
                UndoStep::Rename {
                    from: "src/a.rs".to_string(),
                    to: "src/b.rs".to_string(),
                },
                UndoStep::Write {
                    path: "src/a.rs".to_string(),
                    before: "old\n".to_string(),
                },
                UndoStep::WriteCreated {
                    path: "src/new.rs".to_string(),
                },
                UndoStep::Link {
                    from: "src/uses/a".to_string(),
                    to: "src/uses/b".to_string(),
                    target: "../a".to_string(),
                },
                UndoStep::FolderMade {
                    path: "src/new_folder".to_string(),
                },
                UndoStep::FolderRemoved {
                    path: "src/old_folder".to_string(),
                },
                UndoStep::LinkMade {
                    path: "src/uses/c".to_string(),
                },
                UndoStep::LinkRemoved {
                    path: "src/uses/d".to_string(),
                    target: "../d".to_string(),
                },
            ];
            Ok(serde_json::to_value(&steps).expect("steps serialize"))
        }
        "allow-line-options" => {
            let options: AllowLineOptions = sample_allow_options();
            Ok(serde_json::to_value(&options).expect("options serialize"))
        }
        "allow-line-context" => {
            let context: AllowLineContext = sample_allow_context();
            Ok(serde_json::to_value(&context).expect("context serialize"))
        }
        "allow-line-answer" => {
            let answer: AllowLineAnswer = AllowLineAnswer {
                lines: vec!["uses src/native/target_folder -> src/native/target_one".to_string()],
                added: vec![AddedAllowLine {
                    line: "uses src/native/target_folder -> src/native/target_one".to_string(),
                    used_by: vec!["native/target_folder/alpha.rs".to_string()],
                    stood_before: vec!["native/source_folder/alpha.rs".to_string()],
                }],
            };
            Ok(serde_json::to_value(&answer).expect("answer serializes"))
        }
        "undo-answer" => {
            let answer: UndoAnswer = UndoAnswer {
                paths: vec!["src/a.rs".to_string()],
                index: UndoAnswerIndex::NoGitAnswer(NO_GIT_ANSWER),
            };
            Ok(serde_json::to_value(&answer).expect("undo answer serializes"))
        }
        other => panic!("unknown shape {other}"),
    };
}

/// The sample allow-line options record.
fn sample_allow_options() -> AllowLineOptions {
    let mut old_source_text: BTreeMap<String, String> = BTreeMap::new();
    old_source_text.insert(
        "src/native/source_folder/alpha.rs".to_string(),
        "use crate::other;".to_string(),
    );
    let mut new_source_text: BTreeMap<String, String> = BTreeMap::new();
    new_source_text.insert(
        "src/native/source_folder/alpha.rs".to_string(),
        "use crate::target_one;".to_string(),
    );
    let mut folder_paths: BTreeMap<String, String> = BTreeMap::new();
    folder_paths.insert("target_folder".to_string(), "target_folder".to_string());
    return AllowLineOptions {
        line: "uses src/native/source_folder -> src/native/target_one".to_string(),
        old_folder: "source_folder".to_string(),
        source_folder: "native/source_folder".to_string(),
        placements: vec![super::source_move_model_corpus_shapes::sample_placement()],
        links: vec![git_policy_cli_container_tests::source_move_model_records::MovedPath {
            from: "src/native/source_folder/uses/old".to_string(),
            to: "src/native/target_folder/uses/old".to_string(),
        }],
        old_source_text,
        new_source_text,
        module_paths: folder_paths.clone(),
        folder_paths,
        crate_root: "<crate>".to_string(),
        source_root: "native".to_string(),
        group: git_policy_cli_container_tests::source_placement_group_record::TheGroupOfEachTargetFolder::default(),
        split_indexes: Vec::new(),
        level_take: false,
    };
}

/// The sample allow-line context record.
fn sample_allow_context() -> AllowLineContext {
    let mut used_by_target: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut used: BTreeSet<String> = BTreeSet::new();
    used.insert("native/target_one".to_string());
    used_by_target.insert("target_folder".to_string(), used);
    return AllowLineContext {
        options: sample_allow_options(),
        words: vec![
            "uses".to_string(),
            "src/native/source_folder".to_string(),
            "->".to_string(),
            "src/native/target_one".to_string(),
        ],
        old_path: "src/native/source_folder".to_string(),
        second: "src/native/source_folder".to_string(),
        each_target: vec!["target_folder".to_string()],
        used_by_target,
    };
}
