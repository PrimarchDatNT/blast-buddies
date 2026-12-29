//! The four layers of the world, from the bottom up: the tunnels under the
//! ground, the ground every map has, an upper floor, and the sky. A cell of a
//! layer has its own index in the per-cell arrays of `State` (`lidx`): the
//! ground's cells come first, so code that only knows the ground (`idx`) reads
//! them as it always did.

use serde::{Deserialize, Serialize};

use crate::{CELLS, idx};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layer {
    #[default]
    Ground,
    Under,
    Upper,
    Sky,
}

/// How many layers the per-cell arrays hold.
pub const LAYERS: usize = 4;

impl Layer {
    /// From the bottom up, the order they are drawn in.
    pub const ALL: [Layer; LAYERS] = [Layer::Under, Layer::Ground, Layer::Upper, Layer::Sky];

    /// Where its cells start in the per-cell arrays, in cells: the ground first.
    pub fn slot(self) -> usize {
        match self {
            Layer::Ground => 0,
            Layer::Under => 1,
            Layer::Upper => 2,
            Layer::Sky => 3,
        }
    }

    /// Its bit in `State::levels`.
    pub fn bit(self) -> u8 {
        1 << self.slot()
    }

    /// The layer a cell index of the per-cell arrays belongs to.
    pub fn of(c: usize) -> Layer {
        match c / CELLS {
            0 => Layer::Ground,
            1 => Layer::Under,
            2 => Layer::Upper,
            _ => Layer::Sky,
        }
    }
}

/// The index of cell (tx, ty) of `layer` in the per-cell arrays.
pub fn lidx(layer: Layer, tx: i32, ty: i32) -> usize {
    layer.slot() * CELLS + idx(tx, ty)
}
