//! Reading what a person typed as a port,
//! a program or a folder.

use std::path::PathBuf;

use wfwc_core::Result;
use wfwc_core::error::WfwcError;
use wfwc_core::model::{
    PROTOCOL_TCP,
    PROTOCOL_UDP,
};
use wfwc_core::scan_path::{
    resolve_program,
    strip_verbatim,
};

/// The thing a command is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// A port number and protocol.
    Port {
        /// Port number.
        port: u16,
        /// IP protocol number.
        protocol: i32,
    },
    /// A program file,
    /// as the path rules must name.
    Program(String),
    /// A folder.
    Folder(String),
}

impl Target {
    /// Understand a port such as `6739` or `53/udp`,
    /// or an existing file or folder.
    pub fn parse(text: &str) -> Result<Self> {
        let (number, protocol) = match text.split_once('/') {
            Some((number, "tcp" | "TCP")) => (number, Some(PROTOCOL_TCP)),
            Some((number, "udp" | "UDP")) => (number, Some(PROTOCOL_UDP)),
            _ => (text, None),
        };
        if let Ok(port) = number.parse::<u16>()
            && port > 0
        {
            return Ok(Self::Port {
                port,
                protocol: protocol.unwrap_or(PROTOCOL_TCP),
            });
        }
        let path = PathBuf::from(text);
        if path.is_dir() {
            let full = std::fs::canonicalize(&path)?;
            return Ok(Self::Folder(
                strip_verbatim(&full).to_string_lossy().into_owned(),
            ));
        }
        if path.is_file() {
            return Ok(Self::Program(resolve_program(&path)?));
        }
        return Err(WfwcError::Invalid(format!(
            "{text:?} is not a port, a program or a folder\n\
             hint: a port looks like 22, 6739/tcp or 53/udp; a path must exist on this computer"
        )));
    }
}

#[cfg(test)]
#[path = "target_tests.rs"]
mod tests;
