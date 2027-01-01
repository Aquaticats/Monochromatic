//! JSON result records shared by the reference case replayers.

use git_policy_cli_container_tests::base_image_command_error::BaseImageCommandError;
use serde_json::Value;

pub fn ok_value(value: Value) -> Value {
    let mut object = serde_json::Map::new();
    object.insert(String::from("ok"), Value::Bool(true));
    object.insert(String::from("value"), value);
    return Value::Object(object);
}

pub fn error_value(error: &BaseImageCommandError) -> Value {
    let mut detail = serde_json::Map::new();
    detail.insert(String::from("name"), Value::String(error.name().to_owned()));
    detail.insert(
        String::from("message"),
        Value::String(error.message().to_owned()),
    );
    let mut object = serde_json::Map::new();
    object.insert(String::from("ok"), Value::Bool(false));
    object.insert(String::from("error"), Value::Object(detail));
    return Value::Object(object);
}
