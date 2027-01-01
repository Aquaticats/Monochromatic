//! What:
//!     Lists and deletes the launch templates a stopped create of this machine left,
//!     and pairs their ids and names as today's reader does.
//! Why:
//!     Template cleanup follows pages,
//!     filters by today's tag and name rule,
//!     and reads its answer directly or through the `aws` command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/{fleet-request,machines-found}.ts
//! ```

/// Import the JSON value type for fallback answers.
use serde_json::Value;

/// Import the machine reads' shared change and warning calls.
use crate::aws_destroy_answer::aws_destroy_machine_reads::{
    ec2_change,
    warn_fallback,
};
/// Import the AWS destroy name suffix.
use crate::aws_destroy_answer::aws_destroy_text::full_machine_name;
/// Import the `aws` command JSON runner.
use crate::aws_requests::aws_fallback_reads::run_aws_json;
/// Import the read failure shape.
use crate::aws_requests::aws_http_failures::AwsQueryFailure;
/// Import the request context.
use crate::aws_requests::aws_http_requests::AwsHttpContext;
/// Import the EC2 Query form and filter builders.
use crate::aws_requests::aws_list_requests::{
    filter_params,
    query_body,
};
/// Import the XML root and child readers.
use crate::aws_requests::aws_xml_reading::{
    child_of,
    not_xml,
    parse_xml_root,
};

/// Whether a launch template's name is one a stopped create of this machine left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leftOf = (templateName, full) => templateName.slice(0, templateName.lastIndexOf('-')) === full;
/// ```
fn template_is_left(
    template_name: &str,
    full_name: &str,
) -> bool {
    let prefix: &str = match template_name.rfind('-') {
        Some(index) => &template_name[..index],
        None => {
            if template_name.is_empty() {
                ""
            } else {
                &template_name[..template_name.len() - 1]
            }
        }
    };
    return prefix == full_name;
}

/// Read the launch templates mvm made in one region directly,
/// or through the `aws` command when today's program falls back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function awsLaunchTemplates(region) { const answer = await readAws({ args: ['ec2','describe-launch-templates','--filters','Name=tag:mvm,Values=true'], region }); const ids = textsOfList({ field: 'LaunchTemplateId', key: 'LaunchTemplates', value: answer, what: 'ec2 describe-launch-templates' }); return textsOfList({ field: 'LaunchTemplateName', key: 'LaunchTemplates', value: answer, what: 'ec2 describe-launch-templates' }).map((name, index) => ({ id: ids[index] ?? '', name })); }
/// ```
fn launch_templates(
    context: &AwsHttpContext,
    profile: &str,
    region: &str,
) -> Result<Vec<(String, String)>, String> {
    let what: String = format!("ec2 describe-launch-templates in {region}");
    let filters: Vec<(String, Vec<String>)> =
        vec![(String::from("tag:mvm"), vec![String::from("true")])];
    return match launch_templates_direct(context, region, filters.as_slice(), what.as_str()) {
        Ok(found) => zip_templates(found),
        Err(failure) => {
            if !failure.fallback {
                return Err(failure.message);
            }
            warn_fallback(what.as_str(), failure.message.as_str());
            // What: the fallback answer through the `aws` command,
            // or its failure sentence.
            // Why:  today's read joins it after the fallback.
            let args: Vec<String> = vec![
                String::from("ec2"),
                String::from("describe-launch-templates"),
                String::from("--filters"),
                String::from("Name=tag:mvm,Values=true"),
            ];
            let value: Value = run_aws_json(args.as_slice(), profile, region, what.as_str())?;
            let found: Option<(Vec<String>, Vec<String>)> = value
                .get("LaunchTemplates")
                .and_then(Value::as_array)
                .map(|entries| {
                    return template_texts(entries.as_slice());
                });
            zip_templates(found)
        }
    };
}

/// Read the numbered id and name texts of one page's `launchTemplates`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textsOfList = ({ key, field, value }) => listAt({ key, value, what }).flatMap((entry) => { const text = textAt({ path: [field], value: entry }); return text === '' ? [] : [text]; });
/// ```
fn template_texts(entries: &[Value]) -> (Vec<String>, Vec<String>) {
    let mut ids: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        if let Some(id) = entry.get("LaunchTemplateId").and_then(Value::as_str)
            && !id.is_empty()
        {
            ids.push(id.to_owned());
        }
        if let Some(name) = entry.get("LaunchTemplateName").and_then(Value::as_str)
            && !name.is_empty()
        {
            names.push(name.to_owned());
        }
    }
    return (ids, names);
}

/// Join the id and name texts as today's `awsLaunchTemplates` pairs them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// names.map((name, index) => ({ id: ids[index] ?? '', name }));
/// ```
fn zip_templates(
    found: Option<(Vec<String>, Vec<String>)>
) -> Result<Vec<(String, String)>, String> {
    let Some((ids, names)) = found else {
        return Err(String::from(
            "aws ec2 describe-launch-templates answered no list named LaunchTemplates",
        ));
    };
    let mut paired: Vec<(String, String)> = Vec::with_capacity(names.len());
    for (index, name) in names.into_iter().enumerate() {
        let id: String = match ids.get(index) {
            Some(found_id) => found_id.clone(),
            None => String::new(),
        };
        paired.push((id, name));
    }
    return Ok(paired);
}

/// Read every page of `ec2 describe-launch-templates` directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function describeAwsLaunchTemplates({ filters, region }) { return await followPages({ ask: async ({ token }) => askEc2({ body: queryBody({ action: 'DescribeLaunchTemplates', params: [...filterParams(filters), ...(token ? [['NextToken', token]] : [])] }), operation: 'DescribeLaunchTemplates', region, service: 'ec2', what }), firstPageKeys: [], resultKeys: ['LaunchTemplates'], what }); }
/// ```
fn launch_templates_direct(
    context: &AwsHttpContext,
    region: &str,
    filters: &[(String, Vec<String>)],
    what: &str,
) -> Result<Option<(Vec<String>, Vec<String>)>, AwsQueryFailure> {
    let mut ids: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut saw_list: bool = false;
    let mut token: Option<String> = None;
    let mut previous: Option<String> = None;
    loop {
        let params: Vec<(String, String)> = filter_params(filters, token.as_deref());
        let body: String = query_body("DescribeLaunchTemplates", params.as_slice());
        let text: String =
            context.send_query(region, "DescribeLaunchTemplates", body.as_str(), what)?;
        let root = match parse_xml_root(text.as_str(), what) {
            Ok(found) => found,
            Err(message) => {
                return Err(AwsQueryFailure {
                    message,
                    fallback: true,
                });
            }
        };
        if root.tag != "DescribeLaunchTemplatesResponse" {
            return Err(AwsQueryFailure {
                message: not_xml(what),
                fallback: true,
            });
        }
        let next_token: Option<String> = match child_of(&root, "nextToken") {
            Some(found) if !found.text.is_empty() => Some(found.text.clone()),
            _ => None,
        };
        if let Some(list) = child_of(&root, "launchTemplates") {
            saw_list = true;
            for item in list.children.iter() {
                if let Some(found) = child_of(item, "launchTemplateId")
                    && !found.text.is_empty()
                {
                    ids.push(found.text.clone());
                }
                if let Some(found) = child_of(item, "launchTemplateName")
                    && !found.text.is_empty()
                {
                    names.push(found.text.clone());
                }
            }
        }
        let Some(next) = next_token else {
            return Ok(if saw_list { Some((ids, names)) } else { None });
        };
        if previous.as_deref() == Some(next.as_str()) {
            return Err(AwsQueryFailure {
                message: format!("aws {what} answered the same next page token twice"),
                fallback: true,
            });
        }
        previous = Some(next.clone());
        token = Some(next);
    }
}

/// Remove the launch templates a stopped create of one machine left in a region.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeLeftTemplates({ name, region }) { const left = (await awsLaunchTemplates(region)).filter((t) => t.name.slice(0, t.name.lastIndexOf('-')) === `mvm-${name}`); await Promise.all(left.map((t) => deleteLaunchTemplate({ region, templateId: t.id }))); return left.length; }
/// ```
pub(crate) fn remove_left_templates(
    context: &AwsHttpContext,
    profile: &str,
    name: &str,
    region: &str,
) -> Result<usize, String> {
    let templates: Vec<(String, String)> = launch_templates(context, profile, region)?;
    // What: the full name a left template's prefix must equal.
    // Why:  another machine's template, and one named only with the same start, stays.
    let full_name: String = full_machine_name(name);
    let mut left: Vec<String> = Vec::new();
    for (id, template_name) in templates {
        if template_is_left(template_name.as_str(), full_name.as_str()) {
            left.push(id);
        }
    }
    // What: the delete call word.
    // Why:  refusals and deadlines name it.
    let what: String = format!("ec2 delete-launch-template in {region}");
    for template_id in left.iter() {
        // What: the LaunchTemplateId parameter of this delete.
        // Why:  Amazon's Query form names the template to remove.
        let params: Vec<(String, String)> =
            vec![(String::from("LaunchTemplateId"), template_id.clone())];
        ec2_change(
            context,
            region,
            "DeleteLaunchTemplate",
            "DeleteLaunchTemplate",
            params.as_slice(),
            what.as_str(),
        )?;
    }
    return Ok(left.len());
}
