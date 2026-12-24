//! The rows a walk that is still running has shown,
//! kept in the batches they arrived in,
//! so that a press can hand all of them to another thread without copying one path.

use std::path::PathBuf;
use std::sync::Arc;

/// The rows shown so far,
/// in walk order.
/// A clone copies one pointer for each batch,
/// never a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WalkedRows = { first: number; paths: readonly string[] }[];
/// ```
#[derive(Clone, Default)]
pub(crate) struct WalkedRows {
    /// Each batch with the row its first path lies at.
    batches: Vec<(usize, Arc<Vec<PathBuf>>)>,
}

impl WalkedRows {
    /// How many rows were shown.
    pub(crate) fn len(&self) -> usize {
        return match self.batches.last() {
            Some((first, paths)) => first + paths.len(),
            None => 0,
        };
    }

    /// Take the rows from `first_index` on,
    /// replacing any that lay there or later.
    pub(crate) fn note(&mut self, first_index: usize, paths: Vec<PathBuf>) {
        while self.batches.last().is_some_and(|(first, _)| return *first >= first_index) {
            let _replaced = self.batches.pop();
        }
        if let Some((first, kept)) = self.batches.last_mut()
            && *first + kept.len() > first_index
        {
            Arc::make_mut(kept).truncate(first_index - *first);
        }
        self.batches.push((first_index, Arc::new(paths)));
    }

    /// The path at a row.
    pub(crate) fn get(&self, row: usize) -> Option<&PathBuf> {
        let at: usize = self.batches.partition_point(|(first, _)| return *first <= row).checked_sub(1)?;
        let (first, paths) = &self.batches[at];
        return paths.get(row - first);
    }

    /// Every row's path in a list of its own.
    /// It copies each path,
    /// so it is for a thread that nothing waits for.
    pub(crate) fn to_paths(&self) -> Vec<PathBuf> {
        let mut all: Vec<PathBuf> = Vec::with_capacity(self.len());
        for (_, paths) in &self.batches {
            all.extend_from_slice(paths);
        }
        return all;
    }
}
