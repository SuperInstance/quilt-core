//! # quilt-core
//!
//! The Quilt polyformalism core traits: **BIND / LINK / EFFECT / VIEW /
//! TICK / FORGET** — the 5+1 opcodes that materialize on every substrate.
//!
//! ## The claim
//!
//! Quilt is one reactive grammar expressed on many substrates. A SUBLEQ
//! tape, an `Any`-typed VM, a Q1.15 dial fabric, an edge silicon cell
//! graph — these look different but speak the same six operations.
//!
//! This crate makes the claim **executable** rather than asserted. It
//! defines the traits; each substrate crate implements them; a program
//! written against the traits compiles and runs on any substrate that
//! satisfies the trait bounds.
//!
//! ## The 5+1 opcodes
//!
//! | # | Op       | What it does                          |
//! |---|----------|---------------------------------------|
//! | 0 | `BIND`   | Associate a cell with a value         |
//! | 1 | `LINK`   | Connect two cells (topology)          |
//! | 2 | `EFFECT` | Mutate a cell's state                 |
//! | 3 | `VIEW`   | Read a cell's state (read-only)       |
//! | 4 | `TICK`   | Advance the cell's clock              |
//! | 5 | `FORGET` | Remove / reset a cell's state (+1)    |
//!
//! The "+1" is FORGET — the operation that makes the system *reactive*
//! rather than merely mutable. A Quilt that cannot forget is not Quilt.
//!
//! ## What the traits buy you
//!
//! Without a shared layer, the polyformalism claim lives in prose
//! READMEs and a reader must *trust* that five independently-authored
//! crates agree on what BIND means. With traits, the compiler enforces
//! the agreement. A substrate that forgets to implement `forget()` does
//! not compile; a substrate whose `view()` leaks interior mutability
//! through `&mut self` does not compile either.
//!
//! ## Substrate adapters
//!
//! Each existing Quilt crate implements these traits in a small adapter
//! module (or in future, behind a feature flag on the substrate crate
//! itself):
//!
//! - [`quilt-vm`] — `Any`-typed cells, `HashMap<String, Cell>`
//! - [`quilt-rust-vibe`] — Q1.15 16-dial cells, saturating arithmetic
//! - [`quilt-edge-arch`] — heapless cell graph, no_std-capable
//! - [`quilt-subleq`] — one-instruction tape, SUBLEQ as Quilt
//!
//! [`quilt-vm`]: https://crates.io/crates/quilt-vm
//! [`quilt-rust-vibe`]: https://crates.io/crates/quilt-rust-vibe
//! [`quilt-edge-arch`]: https://crates.io/crates/quilt-edge-arch
//! [`quilt-subleq`]: https://crates.io/crates/quilt-subleq
//!
//! ## Quick start
//!
//! ```
//! use quilt_core::{Cell, Fabric, CellId};
//!
//! // A concrete substrate: SimpleFabric.
//! // (This one lives in this crate for testing; real substrates
//! //  implement the same traits in their adapter modules.)
//! let mut fab = quilt_core::SimpleFabric::new();
//!
//! // BIND: create a cell and give it a value.
//! let id = fab.bind_with(42_i64);
//!
//! // VIEW: read it back.
//! assert_eq!(fab.view(&id), Some(&42_i64));
//!
//! // TICK: advance the clock.
//! fab.tick();
//!
//! // EFFECT: mutate.
//! fab.effect(&id, &mut |v: &mut i64| *v += 1);
//! assert_eq!(fab.view(&id), Some(&43_i64));
//!
//! // FORGET: reset.
//! fab.forget(&id);
//! assert_eq!(fab.view(&id), None);
//!
//! // LINK: connect two cells.
//! let a = fab.bind_with(1_i64);
//! let b = fab.bind_with(2_i64);
//! fab.link(&a, &b);
//! assert_eq!(fab.neighbors(&a), vec![b]);
//! ```

use std::collections::HashMap;
use std::hash::Hash;

/// A typed identifier for a cell.
///
/// Every substrate has its own way of naming cells (string names, u64
/// keys, tape addresses). The trait abstracts over all of them.
pub trait CellId: Clone + Eq + Hash + std::fmt::Debug {}

/// Blanket impl: anything that is Clone + Eq + Hash + Debug is a CellId.
impl<T: Clone + Eq + Hash + std::fmt::Debug> CellId for T {}

/// A single reactive unit on some substrate.
///
/// The five value operations (BIND is the constructor, so it appears on
/// [`Fabric`] rather than here).
pub trait Cell {
    /// The value type this cell holds.
    type Value;

    /// VIEW — read the cell's current state, if any.
    ///
    /// Returns `None` after FORGET or before BIND.
    fn view(&self) -> Option<&Self::Value>;

    /// EFFECT — mutate the cell's state in place.
    ///
    /// A no-op if the cell has no bound value.
    fn effect(&mut self, f: &mut dyn FnMut(&mut Self::Value));

    /// TICK — advance the cell's clock by one tick.
    fn tick(&mut self);

    /// The current tick count.
    fn tick_count(&self) -> u64;

    /// FORGET — remove the cell's state (+1).
    ///
    /// After forget, `view()` returns `None`. The cell itself remains
    /// alive; only its value is cleared. (To remove the cell from the
    /// topology entirely, use [`Fabric::unlink_all`].)
    fn forget(&mut self);
}

/// The substrate — the material that cells live on.
///
/// A Fabric is a topology of cells plus the operations that operate on
/// the topology (BIND creates, LINK connects).
pub trait Fabric {
    /// The cell type this substrate materializes.
    type Cell: Cell;
    /// The identifier type for cells on this substrate.
    type Id: CellId;

    /// BIND — create a cell holding the given value.
    ///
    /// Returns the identifier of the newly-created cell.
    fn bind_with(&mut self, value: <Self::Cell as Cell>::Value) -> Self::Id;

    /// LINK — connect two cells.
    ///
    /// The link is directed: `a → b`. After linking, `b` appears in
    /// `neighbors(&a)`. If the link already exists, this is a no-op.
    fn link(&mut self, a: &Self::Id, b: &Self::Id);

    /// VIEW a specific cell's state.
    ///
    /// Returns `None` if the cell does not exist on this substrate.
    fn view(&self, id: &Self::Id) -> Option<&<Self::Cell as Cell>::Value>;

    /// EFFECT a specific cell.
    ///
    /// No-op if the cell does not exist or has no bound value.
    fn effect(&mut self, id: &Self::Id, f: &mut dyn FnMut(&mut <Self::Cell as Cell>::Value));

    /// TICK — advance every cell's clock by one.
    fn tick(&mut self);

    /// FORGET a specific cell's value.
    ///
    /// No-op if the cell does not exist.
    fn forget(&mut self, id: &Self::Id);

    /// The neighbors of a cell (cells it links *to*).
    fn neighbors(&self, id: &Self::Id) -> Vec<Self::Id>;

    /// Remove all links to and from a cell.
    fn unlink_all(&mut self, id: &Self::Id);

    /// Number of live cells on this substrate.
    fn cell_count(&self) -> usize;
}

// ---------------------------------------------------------------------------
// Reference implementation: SimpleFabric
//
// A minimal in-memory Fabric used for:
//   1. Doctests and unit tests in this crate.
//   2. A reference for substrate authors implementing the traits.
//   3. A fallback substrate for prototyping.
// ---------------------------------------------------------------------------

/// A simple cell: named, typed, with a tick counter.
#[derive(Debug)]
pub struct SimpleCell<V> {
    value: Option<V>,
    tick_count: u64,
}

impl<V> SimpleCell<V> {
    fn new(value: V) -> Self {
        Self {
            value: Some(value),
            tick_count: 0,
        }
    }
}

impl<V> Cell for SimpleCell<V> {
    type Value = V;

    fn view(&self) -> Option<&V> {
        self.value.as_ref()
    }

    fn effect(&mut self, f: &mut dyn FnMut(&mut V)) {
        if let Some(ref mut v) = self.value {
            f(v);
        }
    }

    fn tick(&mut self) {
        self.tick_count = self.tick_count.wrapping_add(1);
    }

    fn tick_count(&self) -> u64 {
        self.tick_count
    }

    fn forget(&mut self) {
        self.value = None;
    }
}

/// A simple in-memory substrate.
///
/// This is the reference implementation. It is not the fastest, the
/// most memory-efficient, or the most interesting substrate. It exists
/// so that:
///
/// - Every trait method has a working example.
/// - Substrate authors can diff their implementation against it.
/// - Programs written against the traits can be tested without pulling
///   in a real substrate.
#[derive(Debug)]
pub struct SimpleFabric<V> {
    cells: HashMap<u64, SimpleCell<V>>,
    edges: HashMap<u64, Vec<u64>>,
    next_id: u64,
}

impl<V> SimpleFabric<V> {
    /// Create an empty fabric.
    pub fn new() -> Self {
        Self {
            cells: HashMap::new(),
            edges: HashMap::new(),
            next_id: 0,
        }
    }
}

impl<V> Default for SimpleFabric<V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<V: 'static> Fabric for SimpleFabric<V> {
    type Cell = SimpleCell<V>;
    type Id = u64;

    fn bind_with(&mut self, value: V) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.cells.insert(id, SimpleCell::new(value));
        id
    }

    fn link(&mut self, a: &u64, b: &u64) {
        self.edges.entry(*a).or_default().push(*b);
    }

    fn view(&self, id: &u64) -> Option<&V> {
        self.cells.get(id).and_then(|c| c.value.as_ref())
    }

    fn effect(&mut self, id: &u64, f: &mut dyn FnMut(&mut V)) {
        if let Some(cell) = self.cells.get_mut(id) {
            cell.effect(f);
        }
    }

    fn tick(&mut self) {
        for cell in self.cells.values_mut() {
            cell.tick();
        }
    }

    fn forget(&mut self, id: &u64) {
        if let Some(cell) = self.cells.get_mut(id) {
            cell.forget();
        }
    }

    fn neighbors(&self, id: &u64) -> Vec<u64> {
        self.edges.get(id).cloned().unwrap_or_default()
    }

    fn unlink_all(&mut self, id: &u64) {
        self.edges.remove(id);
        for targets in self.edges.values_mut() {
            targets.retain(|t| t != id);
        }
    }

    fn cell_count(&self) -> usize {
        self.cells.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bind_view_roundtrip() {
        let mut fab: SimpleFabric<i64> = SimpleFabric::new();
        let id = fab.bind_with(42);
        assert_eq!(fab.view(&id), Some(&42));
        assert_eq!(fab.cell_count(), 1);
    }

    #[test]
    fn effect_mutates() {
        let mut fab: SimpleFabric<i64> = SimpleFabric::new();
        let id = fab.bind_with(10);
        fab.effect(&id, &mut |v: &mut i64| *v += 5);
        assert_eq!(fab.view(&id), Some(&15));
    }

    #[test]
    fn effect_on_missing_cell_is_noop() {
        let mut fab: SimpleFabric<i64> = SimpleFabric::new();
        // Should not panic.
        fab.effect(&999, &mut |v: &mut i64| *v += 1);
    }

    #[test]
    fn forget_clears_value() {
        let mut fab: SimpleFabric<i64> = SimpleFabric::new();
        let id = fab.bind_with(42);
        fab.forget(&id);
        assert_eq!(fab.view(&id), None);
        // Cell still exists (topology intact).
        assert_eq!(fab.cell_count(), 1);
    }

    #[test]
    fn tick_advances_all() {
        let mut fab: SimpleFabric<i64> = SimpleFabric::new();
        let a = fab.bind_with(1);
        let b = fab.bind_with(2);
        fab.tick();
        // Tick is tracked per-cell; view still works.
        assert_eq!(fab.view(&a), Some(&1));
        assert_eq!(fab.view(&b), Some(&2));
        // tick_count is accessible through the Cell trait.
        let cell = fab.cells.get(&a).unwrap();
        assert_eq!(cell.tick_count(), 1);
    }

    #[test]
    fn link_connects() {
        let mut fab: SimpleFabric<i64> = SimpleFabric::new();
        let a = fab.bind_with(1);
        let b = fab.bind_with(2);
        fab.link(&a, &b);
        assert_eq!(fab.neighbors(&a), vec![b]);
        assert!(fab.neighbors(&b).is_empty());
    }

    #[test]
    fn unlink_all_removes_edges() {
        let mut fab: SimpleFabric<i64> = SimpleFabric::new();
        let a = fab.bind_with(1);
        let b = fab.bind_with(2);
        let c = fab.bind_with(3);
        fab.link(&a, &b);
        fab.link(&c, &b);
        fab.unlink_all(&b);
        assert!(fab.neighbors(&a).is_empty());
        assert!(fab.neighbors(&c).is_empty());
    }

    #[test]
    fn cell_trait_object_safety() {
        // Cell must be object-safe so substrates can use dyn Cell.
        let mut cell = SimpleCell::new(10_i64);
        let _: &mut dyn Cell<Value = i64> = &mut cell;
        cell.effect(&mut |v: &mut i64| *v *= 2);
        assert_eq!(cell.view(), Some(&20));
    }
}
