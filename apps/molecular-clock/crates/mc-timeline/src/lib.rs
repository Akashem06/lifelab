//! Precomputed, read-only view of a gene's history. Every query is a lookup;
//! nothing here recomputes likelihoods (see ADR 0003).

use mc_model::{protocol::Snapshot, Alignment, AncestralState, MutationEvent, Tree};
use serde::{Deserialize, Serialize};

/// Calibrates node ages and derives mutation events from parent/child state changes.
pub fn build(_tree: Tree, _alignment: &Alignment, _ancestors: Vec<AncestralState>) -> Timeline {
    todo!("milestone 4: TimeTree calibration, events at branch midpoints")
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Timeline {
    tree: Tree,
    /// Age of each node in millions of years ago, indexed by `NodeId`.
    node_mya: Vec<f64>,
    ancestors: Vec<AncestralState>,
    /// Sorted by `mya`, youngest first.
    events: Vec<MutationEvent>,
}

impl Timeline {
    pub fn new(
        tree: Tree,
        node_mya: Vec<f64>,
        ancestors: Vec<AncestralState>,
        mut events: Vec<MutationEvent>,
    ) -> Self {
        events.sort_by(|a, b| a.mya.total_cmp(&b.mya));
        Self {
            tree,
            node_mya,
            ancestors,
            events,
        }
    }

    pub fn tree(&self) -> &Tree {
        &self.tree
    }

    pub fn oldest_mya(&self) -> f64 {
        self.node_mya.iter().copied().fold(0.0, f64::max)
    }

    /// Events with `lo <= mya < hi`, i.e. those crossed when the slider moves between them.
    pub fn events_between(&self, lo: f64, hi: f64) -> &[MutationEvent] {
        let start = self.events.partition_point(|e| e.mya < lo);
        let end = self.events.partition_point(|e| e.mya < hi);
        &self.events[start..end.max(start)]
    }

    pub fn site_history(&self, site: u32) -> impl Iterator<Item = &MutationEvent> {
        self.events.iter().filter(move |e| e.site == site)
    }

    pub fn state_at(&self, _mya: f64) -> Snapshot {
        let _ = &self.ancestors;
        todo!("milestone 4: cut tree at mya, emit lineage sequences and recent events")
    }
}

#[cfg(test)]
mod tests {
    use mc_model::NodeId;

    use super::*;

    fn event(site: u32, mya: f64) -> MutationEvent {
        MutationEvent {
            node: NodeId(0),
            site,
            from: b'A',
            to: b'G',
            mya,
        }
    }

    fn timeline() -> Timeline {
        let events = vec![event(1, 300.0), event(2, 10.0), event(1, 90.0)];
        Timeline::new(Tree::default(), vec![0.0, 450.0], Vec::new(), events)
    }

    #[test]
    fn finds_events_in_window() {
        let found: Vec<f64> = timeline()
            .events_between(50.0, 400.0)
            .iter()
            .map(|e| e.mya)
            .collect();
        assert_eq!(found, vec![90.0, 300.0]);
    }

    #[test]
    fn empty_window_is_empty() {
        assert!(timeline().events_between(400.0, 50.0).is_empty());
    }

    #[test]
    fn site_history_filters_by_site() {
        assert_eq!(timeline().site_history(1).count(), 2);
        assert_eq!(timeline().oldest_mya(), 450.0);
    }
}
