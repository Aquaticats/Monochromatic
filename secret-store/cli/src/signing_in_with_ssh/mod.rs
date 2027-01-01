//! What:
//! Signs in to other computers with SSH keys that no program can read.
//! Why:
//! SSH never sends a key anywhere.
//! It only needs somebody who signs with it,
//! and that is the service here.
//! The usual `ssh-agent` works the same way,
//! so every SSH program knows how to ask.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `messages_of_an_agent.rs`
//! - `keys_for_ssh.rs`
//! - `the_agent.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './messages_of_an_agent';
//! export * from './keys_for_ssh';
//! export * from './the_agent';
//! ```

/// The messages between an SSH program and an agent.
pub mod messages_of_an_agent;

/// The keys that the rules name,
/// and signing with one of them.
pub mod keys_for_ssh;

/// Answers SSH programs.
pub mod the_agent;
