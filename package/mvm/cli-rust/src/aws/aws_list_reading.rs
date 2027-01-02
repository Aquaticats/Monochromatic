//! What:
//!     Reads Amazon's region and instance XML answers into the fields the listing prints.
//! Why:
//!     One record's missing field keeps today's failure words,
//!     and a foreign machine is dropped before its row.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/{records,machine-answers}.ts
//! ```

/// Import the XML tree,
/// child lookup,
/// refusal sentence and error sentence.
/// What:
///     `XmlElement` holds one parsed element,
/// `child_of` finds one named child and `parse_xml_root` builds the tree.
///     Their siblings are the entity decoder and refusal reader.
/// Why:
///     Every region,
/// reservation and instance is read from these elements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseXmlRoot } from './aws-answer-text.ts';
/// ```
use crate::aws::aws_requests::aws_xml_reading::{
    XmlElement,
    child_of,
    not_xml,
    parse_xml_root,
};

/// Prefix mvm gives every machine name it owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VM_PREFIX = 'mvm-';
/// ```
const VM_PREFIX: &str = "mvm-";

/// One mvm-owned Amazon machine as the listing uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AwsInstance = { id: string; name: string; region: string; state: string; zone: string; vcpus?: number; endsAt?: string };
/// ```
pub(crate) struct AwsInstance {
    /// Amazon's id of the machine.
    pub(crate) id: String,
    /// Name without the `mvm-` prefix.
    pub(crate) name: String,
    /// Region asked for this machine.
    pub(crate) region: String,
    /// State word Amazon reported.
    pub(crate) state: String,
    /// Availability zone Amazon reported,
    /// empty when absent.
    pub(crate) zone: String,
    /// Cores times threads when both were numbers.
    pub(crate) vcpus: Option<f64>,
    /// End time from the `mvm-ends-at` tag,
    /// when non-empty.
    pub(crate) ends_at: Option<String>,
}

/// One reservation of an instance page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reservation = { instances?: AwsInstance[] };
/// ```
pub(crate) struct Reservation {
    /// Instances of this reservation,
    /// or nothing when its `instancesSet` was absent.
    pub(crate) instances: Option<Vec<AwsInstance>>,
}

/// Every page of one DescribeInstances answer merged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstancesListing = { Reservations?: Reservation[] };
/// ```
pub(crate) struct InstancesListing {
    /// Reservations of every page,
    /// or nothing when no page carried a `reservationSet`.
    pub(crate) reservations: Option<Vec<Reservation>>,
}

/// One parsed page of a DescribeInstances answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstancesPage = { reservations?: Reservation[]; nextToken?: string };
/// ```
pub(crate) struct InstancesPage {
    /// Reservations of this page,
    /// or nothing when its `reservationSet` was absent.
    pub(crate) reservations: Option<Vec<Reservation>>,
    /// Next page token when Amazon gave a non-empty one.
    pub(crate) next_token: Option<String>,
}

/// Whether text is a valid region name:
/// lowercase letters,
/// digits and hyphens only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isRegionName = (name) => name !== '' && name.split('').every(c => (c >= 'a' && c <= 'z') || (c >= '0' && c <= '9') || c === '-');
/// ```
pub(crate) fn is_region_name(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    return name.chars().all(|character| {
        return character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-';
    });
}

/// Answer the direct text of one named child,
/// or empty text when absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textOf = (element, tag) => element.children.find(c => c.tag === tag)?.text ?? '';
/// ```
fn child_text_of(
    element: &XmlElement,
    tag: &str,
) -> String {
    return match child_of(element, tag) {
        Some(child) => child.text.clone(),
        None => String::new(),
    };
}

/// Answer the value of one tag from an instance's `tagSet`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tagOf({ key, value }): string { const tags = value.Tags ?? []; const tag = tags.find(t => t.Key === key); return typeof tag?.Value === 'string' ? tag.Value : ''; }
/// ```
fn tag_of(
    element: &XmlElement,
    key: &str,
) -> String {
    let Some(tag_set) = child_of(element, "tagSet") else {
        return String::new();
    };
    for item in &tag_set.children {
        let item_key: String = child_text_of(item, "key");
        if item_key == key {
            return child_text_of(item, "value");
        }
    }
    return String::new();
}

/// Whether trimmed text is an optional-sign decimal integer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isIntegerText = (text) => /^[+-]?\d+$/.test(text);
/// ```
fn is_integer_text(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    let rest: &str = match text.strip_prefix('+') {
        Some(found) => found,
        None => match text.strip_prefix('-') {
            Some(found) => found,
            None => text,
        },
    };
    if rest.is_empty() {
        return false;
    }
    return rest.chars().all(|character| {
        return character.is_ascii_digit();
    });
}

/// Read one optional integer child,
/// keeping today's unreadable-value failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function integerOf(parent, tag, what): number | undefined { const child = parent.children.find(c => c.tag === tag); if (!child) return undefined; const text = child.text.trim(); if (!isIntegerText(text)) throw new AwsCallError(`aws ${what} answered a integer value mvm cannot read`); return Math.trunc(Number(text)); }
/// ```
fn integer_child(
    element: &XmlElement,
    tag: &str,
    what: &str,
) -> Result<Option<f64>, String> {
    let Some(child) = child_of(element, tag) else {
        return Ok(None);
    };
    let trimmed: &str = child.text.trim();
    if !is_integer_text(trimmed) {
        return Err(format!(
            "aws {what} answered a integer value mvm cannot read"
        ));
    }
    let Ok(value) = trimmed.parse::<f64>() else {
        return Err(format!(
            "aws {what} answered a integer value mvm cannot read"
        ));
    };
    if !value.is_finite() {
        return Err(format!(
            "aws {what} answered a integer value mvm cannot read"
        ));
    }
    return Ok(Some(value.trunc()));
}

/// Read one instance element into a machine row,
/// dropping foreign or nameless ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function instanceOf(element, region, what): AwsInstance | undefined { ... }
/// ```
fn instance_of(
    element: &XmlElement,
    region: &str,
    what: &str,
) -> Result<Option<AwsInstance>, String> {
    let id: String = child_text_of(element, "instanceId");
    let full_name: String = tag_of(element, "Name");
    let state: String = match child_of(element, "instanceState") {
        Some(found) => child_text_of(found, "name"),
        None => String::new(),
    };
    let zone: String = match child_of(element, "placement") {
        Some(found) => child_text_of(found, "availabilityZone"),
        None => String::new(),
    };
    let cores: Option<f64> = match child_of(element, "cpuOptions") {
        Some(found) => integer_child(found, "coreCount", what)?,
        None => None,
    };
    let threads: Option<f64> = match child_of(element, "cpuOptions") {
        Some(found) => integer_child(found, "threadsPerCore", what)?,
        None => None,
    };
    let vcpus: Option<f64> = match (cores, threads) {
        (Some(core_count), Some(thread_count)) => Some(core_count * thread_count),
        _ => None,
    };
    let ends_text: String = tag_of(element, "mvm-ends-at");
    let ends_at: Option<String> = if ends_text.is_empty() {
        None
    } else {
        Some(ends_text)
    };
    if id.is_empty() || !full_name.starts_with(VM_PREFIX) {
        return Ok(None);
    }
    let name: String = full_name[VM_PREFIX.len()..].to_owned();
    return Ok(Some(AwsInstance {
        id,
        name,
        region: region.to_owned(),
        state,
        zone,
        vcpus,
        ends_at,
    }));
}

/// Read every region name a DescribeRegions answer carries,
/// sorted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function regionNamesOf(answer): string[] { ... }
/// ```
pub(crate) fn region_names_of(
    xml: &str,
    what: &str,
) -> Result<Vec<String>, String> {
    let root: XmlElement = parse_xml_root(xml, what)?;
    if root.tag != "DescribeRegionsResponse" {
        return Err(not_xml(what));
    }
    let Some(region_info) = child_of(&root, "regionInfo") else {
        return Err(String::from(
            "aws ec2 describe-regions answered no list named Regions",
        ));
    };
    let mut names: Vec<String> = Vec::new();
    for item in &region_info.children {
        let Some(region_name) = child_of(item, "regionName") else {
            continue;
        };
        if is_region_name(region_name.text.as_str()) {
            names.push(region_name.text.clone());
        }
    }
    if names.is_empty() {
        return Err(String::from("aws ec2 describe-regions named no region"));
    }
    names.sort();
    return Ok(names);
}

/// Read one DescribeInstances page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseInstancesPage({ text, what }): InstancesPage { ... }
/// ```
pub(crate) fn parse_instances_page(
    xml: &str,
    what: &str,
    region: &str,
) -> Result<InstancesPage, String> {
    let root: XmlElement = parse_xml_root(xml, what)?;
    if root.tag != "DescribeInstancesResponse" {
        return Err(not_xml(what));
    }
    let next_token: Option<String> = match child_of(&root, "nextToken") {
        Some(found) if !found.text.is_empty() => Some(found.text.clone()),
        _ => None,
    };
    let reservations: Option<Vec<Reservation>> = match child_of(&root, "reservationSet") {
        None => None,
        Some(set) => {
            let mut list: Vec<Reservation> = Vec::new();
            for item in &set.children {
                let instances: Option<Vec<AwsInstance>> = match child_of(item, "instancesSet") {
                    None => None,
                    Some(instances_set) => {
                        let mut machines: Vec<AwsInstance> = Vec::new();
                        for instance_element in &instances_set.children {
                            if let Some(machine) = instance_of(instance_element, region, what)? {
                                machines.push(machine);
                            }
                        }
                        Some(machines)
                    }
                };
                list.push(Reservation {
                    instances,
                });
            }
            Some(list)
        }
    };
    return Ok(InstancesPage {
        reservations,
        next_token,
    });
}

/// Join every reservation's instances,
/// refusing a missing reservations or instances list as today's `instancesOf` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function instancesOf({ answer }): AwsInstance[] { return listAt({ key: 'Reservations', value: answer, what: 'ec2 describe-instances' }).flatMap(r => listAt({ key: 'Instances', value: r, what: 'ec2 describe-instances' }).flatMap(...)); }
/// ```
pub(crate) fn instances_of_listing(listing: InstancesListing) -> Result<Vec<AwsInstance>, String> {
    let Some(reservations) = listing.reservations else {
        return Err(String::from(
            "aws ec2 describe-instances answered no list named Reservations",
        ));
    };
    let mut machines: Vec<AwsInstance> = Vec::new();
    for reservation in reservations {
        let Some(instances) = reservation.instances else {
            return Err(String::from(
                "aws ec2 describe-instances answered no list named Instances",
            ));
        };
        machines.extend(instances);
    }
    return Ok(machines);
}
