//! Reading the gate record's proof that our podman shadow stood in front,
//! and refusing a record whose container stages ran without it.
//! A record made by an older gate has no proof line and still reads as a record.

/// What:
///  The mark that starts the gate log's proof line.
/// Why:
///  The script writes it and the verdict finds it by this one spelling.
pub const GATE_PODMAN_SHADOW_MARK: &str = "GATE-PODMAN-SHADOW=";

/// What:
///  The proof a gate record carries:
///  what `podman` named,
///  what it resolved to,
///  and both versions.
/// Why:
///  The resolved file name shows whether our shadow or the real podman stood in front.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GatePodmanShadowRecord = { program: string; resolved: string; version: string; podmanVersion: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatePodmanShadowRecord {
    /// The program `command -v podman` named.
    pub program: String,
    /// The canonical file the link resolved to.
    pub resolved: String,
    /// The shadow's own version.
    pub version: String,
    /// The real podman's version the shadow handed over to.
    pub podman_version: String,
}

/// What:
///  `gate_podman_shadow_record_of` reads the last proof line of a gate record.
///  `Error(String)` names a proof line that is there and malformed;
///  `Ok(None)` is an older record.
/// Why:
///  An older gate record stays readable,
///  while a new record that claims an unreadable proof refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gatePodmanShadowRecordOf(text: string): GatePodmanShadowRecord | undefined
/// ```
pub fn gate_podman_shadow_record_of(text: &str) -> Result<Option<GatePodmanShadowRecord>, String> {
    let mut last: Option<&str> = None;
    for line in text.lines() {
        if let Some(at) = line.find(GATE_PODMAN_SHADOW_MARK) {
            last = Some(&line[at + GATE_PODMAN_SHADOW_MARK.len()..]);
        }
    }
    let Some(rest) = last else {
        return Ok(None);
    };
    let words: Vec<&str> = rest.split_whitespace().collect();
    if words.len() != 4 {
        return Err(String::from(
            "its GATE-PODMAN-SHADOW= line does not carry program, RESOLVED, VERSION and PODMAN_VERSION",
        ));
    }
    let program: String = words[0].to_string();
    let Some(resolved) = words[1].strip_prefix("RESOLVED=") else {
        return Err(String::from(
            "its GATE-PODMAN-SHADOW= line names no RESOLVED=",
        ));
    };
    let Some(version) = words[2].strip_prefix("VERSION=") else {
        return Err(String::from(
            "its GATE-PODMAN-SHADOW= line names no VERSION=",
        ));
    };
    let Some(podman_version) = words[3].strip_prefix("PODMAN_VERSION=") else {
        return Err(String::from(
            "its GATE-PODMAN-SHADOW= line names no PODMAN_VERSION=",
        ));
    };
    if program.is_empty() || resolved.is_empty() || version.is_empty() || podman_version.is_empty()
    {
        return Err(String::from(
            "its GATE-PODMAN-SHADOW= line has an empty field",
        ));
    }
    return Ok(Some(GatePodmanShadowRecord {
        program,
        resolved: resolved.to_string(),
        version: version.to_string(),
        podman_version: podman_version.to_string(),
    }));
}

/// What:
///  `podman_shadow_is_in_front` says whether the resolved program is named podman-shadow.
/// Why:
///  A record naming the real podman is no proof that the shadow stood in front.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inFront = (record) => record.resolved.endsWith('/podman-shadow');
/// ```
pub fn podman_shadow_is_in_front(record: &GatePodmanShadowRecord) -> bool {
    return record
        .resolved
        .rsplit('/')
        .next()
        .is_some_and(|name| return name == "podman-shadow");
}

/// What:
///  `container_stage_ran` says whether a container stage of the gate ran.
/// Why:
///  Only a record whose container stages ran needs the shadow proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ran = (text) => /stage (base image|compile|suite|clippy):/.test(text) || text.includes('GATE-GIT=');
/// ```
pub fn container_stage_ran(text: &str) -> bool {
    for line in text.lines() {
        if line.contains("GATE-GIT=") {
            return true;
        }
        for stage in [
            "stage base image:",
            "stage compile:",
            "stage suite:",
            "stage clippy:",
        ] {
            if line.contains(stage) && !line.contains("never began") {
                return true;
            }
        }
    }
    return false;
}

/// What:
///  `podman_shadow_verdict_lines_of` returns the report lines about the shadow
///  and whether the record may read green.
/// Why:
///  A gate whose container stage ran without the proof is refused with the reason printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesOf(text): { lines: string[]; accepted: boolean }
/// ```
pub fn podman_shadow_verdict_lines_of(text: &str) -> (Vec<String>, bool) {
    let ran: bool = container_stage_ran(text);
    let record: Result<Option<GatePodmanShadowRecord>, String> = gate_podman_shadow_record_of(text);
    match record {
        Ok(Some(found)) if podman_shadow_is_in_front(&found) => {
            return (
                vec![format!(
                    "podman shadow: {} version {}, in front of podman version {}",
                    found.resolved, found.version, found.podman_version
                )],
                true,
            );
        }
        Ok(Some(found)) => {
            return (
                vec![format!(
                    "podman shadow: the record says podman resolved to {}, not our podman-shadow, so this gate is not green",
                    found.resolved
                )],
                false,
            );
        }
        Err(reason) => {
            return (
                vec![format!(
                    "podman shadow: the gate record's proof cannot be read ({}), so this gate is not green",
                    reason
                )],
                false,
            );
        }
        Ok(None) => {
            if !ran {
                return (Vec::new(), true);
            }
            return (
                vec![String::from(
                    "podman shadow: a container stage ran and the gate record names no podman shadow (GATE-PODMAN-SHADOW=), so this gate is not green",
                )],
                false,
            );
        }
    }
}

/// Tests of the gate record's shadow proof and the verdict over it.
#[cfg(test)]
#[path = "gate_podman_shadow_record_tests.rs"]
mod gate_podman_shadow_record_tests;
