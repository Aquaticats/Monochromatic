//! What:
//! Encoding the model back to JSON values with the key order the lock documents.
//! Why:
//! The lock's byte-stable rendering depends on one fixed order;
//! it is written once,
//! here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // model-encode.ts
//! export function lockEntryValue(tool: LockedTool): Record<string, unknown>
//! export function requestValue(request: Request): Record<string, unknown>
//! ```

/// Imports the JSON value types.
use serde_json::{
    Map,
    Value,
};

/// Imports what this module uses from `super::model`.
use super::model::{
    Declaration,
    LockedTool,
    Options,
    Postinstall,
    Request,
};

/// A JSON array of texts.
fn text_array(items: &[String]) -> Value {
    let mut values: Vec<Value> = Vec::new();
    for item in items {
        values.push(Value::String(item.clone()));
    }
    return Value::Array(values);
}

/// The options as a JSON object with the fields in the fixed order the lock documents.
fn options_value(options: &Options) -> Value {
    let mut map: Map<String, Value> = Map::new();
    if let Some(list) = &options.rust_components {
        map.insert("rustComponents".to_string(), text_array(list));
    }
    if let Some(list) = &options.rust_targets {
        map.insert("rustTargets".to_string(), text_array(list));
    }
    // What: write the `rustupDefault` switch when the row asks for it.
    // Why: the lock records the option like the row's other options,
    //  so a lock check sees it and an install reads it from here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (options.rustupDefault) map.rustupDefault = true;
    // ```
    if options.rustup_default {
        map.insert("rustupDefault".to_string(), Value::Bool(true));
    }
    if let Some(list) = &options.cargo_features {
        map.insert("cargoFeatures".to_string(), text_array(list));
    }
    // What: write the `cargoNoDefaultFeatures` switch when the row sets it.
    // Why: the lock records what the row asked for,
    //  so a lock check sees the switch and an install in CI reads it from here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (options.cargoNoDefaultFeatures) map.cargoNoDefaultFeatures = true;
    // ```
    if options.cargo_no_default_features {
        map.insert("cargoNoDefaultFeatures".to_string(), Value::Bool(true));
    }
    if let Some(pattern) = &options.asset {
        map.insert("asset".to_string(), Value::String(pattern.clone()));
    }
    if let Some(prefix) = &options.tag_prefix {
        map.insert("tagPrefix".to_string(), Value::String(prefix.clone()));
    }
    if let Some(list) = &options.allow_builds {
        map.insert("allowBuilds".to_string(), text_array(list));
    }
    if let Some(list) = &options.android_packages {
        map.insert("androidPackages".to_string(), text_array(list));
    }
    if let Some(package) = &options.system_package {
        map.insert("systemPackage".to_string(), Value::String(package.clone()));
    }
    if let Some(step) = &options.postinstall {
        map.insert("postinstall".to_string(), postinstall_value(step));
    }
    if let Some(aliases) = &options.bin_aliases {
        let mut alias_map: Map<String, Value> = Map::new();
        for (alias, primary) in aliases {
            alias_map.insert(alias.clone(), Value::String(primary.clone()));
        }
        map.insert("binAliases".to_string(), Value::Object(alias_map));
    }
    if let Some(program) = &options.deb_program {
        map.insert("debProgram".to_string(), Value::String(program.clone()));
    }
    if let Some(bootstrap) = &options.bootstrap {
        let mut boot: Map<String, Value> = Map::new();
        if let Some(tool) = &bootstrap.requires_tool {
            boot.insert("requiresTool".to_string(), Value::String(tool.clone()));
        }
        boot.insert(
            "distribution".to_string(),
            Value::String(bootstrap.distribution.clone()),
        );
        map.insert("bootstrap".to_string(), Value::Object(boot));
    }
    return Value::Object(map);
}

/// The postinstall step as the JSON object the lock stores.
fn postinstall_value(step: &Postinstall) -> Value {
    let mut map: Map<String, Value> = Map::new();
    map.insert("when".to_string(), Value::String("always".to_string()));
    match step {
        Postinstall::Link(link) => {
            let mut inner: Map<String, Value> = Map::new();
            inner.insert(
                "sourceBin".to_string(),
                Value::String(link.source_bin.clone()),
            );
            inner.insert(
                "linkName".to_string(),
                Value::String(link.link_name.clone()),
            );
            if let Some(directory) = &link.link_dir {
                inner.insert("linkDir".to_string(), Value::String(directory.clone()));
            }
            map.insert("link".to_string(), Value::Object(inner));
        }
        Postinstall::Run(command) => {
            let mut inner: Map<String, Value> = Map::new();
            inner.insert(
                "sourceBin".to_string(),
                Value::String(command.source_bin.clone()),
            );
            inner.insert("args".to_string(), text_array(&command.args));
            map.insert("run".to_string(), Value::Object(inner));
        }
    }
    return Value::Object(map);
}

/// The request as the text the plan and lock store.
pub fn request_value(request: &Request) -> Value {
    return Value::String(request.text());
}

/// One lock entry as a JSON object with the keys in the fixed order `request, version, route, manager,
///           packageId, bins, os, env, options, artifacts`;
/// absent optional fields are omitted,
/// never written as null.
/// Why:
/// The order keeps the committed file's diffs small;
/// omission matches the TypeScript lock's owner decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function lockEntryValue(tool: LockedTool): Record<string, unknown>
/// ```
pub fn lock_entry_value(tool: &LockedTool) -> Value {
    let declaration: &Declaration = &tool.declaration;
    let mut map: Map<String, Value> = Map::new();
    map.insert("request".to_string(), request_value(&declaration.request));
    map.insert("version".to_string(), Value::String(tool.version.clone()));
    map.insert(
        "route".to_string(),
        Value::String(declaration.route.as_str().to_string()),
    );
    if let Some(manager) = &declaration.manager {
        map.insert("manager".to_string(), Value::String(manager.clone()));
    }
    if let Some(package_id) = &declaration.package_id {
        map.insert("packageId".to_string(), Value::String(package_id.clone()));
    }
    map.insert("bins".to_string(), text_array(&declaration.bins));
    if let Some(families) = &declaration.os {
        let mut names: Vec<String> = Vec::new();
        for family in families {
            names.push(family.as_str().to_string());
        }
        map.insert("os".to_string(), text_array(&names));
    }
    let mut env: Map<String, Value> = Map::new();
    for (name, text) in &declaration.env {
        env.insert(name.clone(), Value::String(text.clone()));
    }
    map.insert("env".to_string(), Value::Object(env));
    map.insert("options".to_string(), options_value(&declaration.options));
    let mut rows: Map<String, Value> = Map::new();
    for (platform, artifact) in &tool.artifacts {
        let mut row: Map<String, Value> = Map::new();
        row.insert("url".to_string(), Value::String(artifact.url.clone()));
        row.insert("sha256".to_string(), Value::String(artifact.sha256.clone()));
        rows.insert(platform.clone(), Value::Object(row));
    }
    map.insert("artifacts".to_string(), Value::Object(rows));
    return Value::Object(map);
}

/// What:
/// One plan entry as this command writes it:
/// `request`,
/// `route` and `bins`,
/// the three fields a request and its route's own source settle.
/// Why:
/// A hand-written entry may carry any of the other fields,
/// but nothing here can know them,
/// so the entry that is added holds no key with an invented value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function addedPlanEntryValue(declaration: Declaration): Record<string, unknown>
/// ```
pub fn added_plan_entry_value(declaration: &Declaration) -> Value {
    let mut map: Map<String, Value> = Map::new();
    map.insert("request".to_string(), request_value(&declaration.request));
    map.insert(
        "route".to_string(),
        Value::String(declaration.route.as_str().to_string()),
    );
    map.insert("bins".to_string(), text_array(&declaration.bins));
    return Value::Object(map);
}

/// What:
/// The pretty-printed JSON text of `document`:
/// two-space indentation,
/// no trailing newline.
/// Why:
/// Serializing an in-memory `Value` cannot fail (there is no I/O,
/// and every text is valid UTF-8),
/// so the impossible error panics here instead of being written into a file as an error document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function renderPrettyJson(document: Value): string  // throws
/// ```
pub fn render_pretty_json(document: &Value) -> String {
    return serde_json::to_string_pretty(document)
        .expect("an in-memory JSON value always serializes");
}
