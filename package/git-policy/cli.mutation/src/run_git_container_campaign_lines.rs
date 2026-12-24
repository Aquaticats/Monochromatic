//! Line buffering between sink-writing helpers and campaign effects.
//!
//! What:
//!  Implements `Write` by splitting bytes into complete lines and delivers them to effects output.
//! Why:
//!  Existing evidence helpers take chosen writers while the workflow emits lines through effects.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // console.log(message); console.error(message);
//! ```

/// Import the workflow effects seam.
use crate::run_git_container_campaign_effects::GitContainerCampaignEffects;
/// Import the `Write` trait implemented for line buffering.
use std::io::Write;

/// Buffers lines written through the `Write` trait so effects can deliver complete lines.
#[derive(Default)]
pub struct GitContainerCampaignLines {
    /// Completed lines in write order.
    lines: Vec<String>,
    /// Text written after the last newline.
    partial: String,
}

/// Methods that create and flush one line buffer.
impl GitContainerCampaignLines {
    /// Start an empty line buffer.
    pub fn new() -> GitContainerCampaignLines {
        return GitContainerCampaignLines {
            lines: Vec::new(),
            partial: String::new(),
        };
    }

    /// Deliver every completed line and the final partial line to the chosen console sink.
    pub fn flush_to(
        &mut self,
        effects: &dyn GitContainerCampaignEffects,
        is_error: bool,
    ) {
        if !self.partial.is_empty() {
            let tail: String = std::mem::take(&mut self.partial);
            self.lines.push(tail);
        }
        for line in self.lines.drain(..) {
            if is_error {
                effects.error_line(line.as_str());
            } else {
                effects.log_line(line.as_str());
            }
        }
    }
}

/// Buffer complete lines from byte writes.
impl Write for GitContainerCampaignLines {
    /// Append bytes and split completed lines.
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        let text: String = String::from_utf8_lossy(bytes).into_owned();
        let pieces: Vec<&str> = text.split('\n').collect();
        for (index, piece) in pieces.iter().enumerate() {
            self.partial.push_str(piece);
            if index + 1 < pieces.len() {
                let complete: String = std::mem::take(&mut self.partial);
                self.lines.push(complete);
            }
        }
        return Ok(bytes.len());
    }

    /// Accept already written bytes.
    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}
