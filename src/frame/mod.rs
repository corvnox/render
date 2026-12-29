// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only frame contract between terminal state and rendering backends.
//!
//! [`FrameView`](view::FrameView) exposes everything a backend needs (grid
//! size, cell lookup, palette, defaults and cursor) without naming any
//! concrete kernel type. Optional default methods add scrollback rows above
//! the active grid for scrolled viewports. The optional `kernel` feature
//! provides adapters for `corvnox-kernel` in `kernel.rs`; tests and other hosts
//! can implement the contract for their own snapshot type.

mod cell;
mod cursor;
mod scroll;
mod view;

#[cfg(feature = "kernel")]
mod kernel;

pub use cell::{CellExtent, CellView};
pub use cursor::CursorView;
pub(crate) use scroll::{effective_offset, viewport_cell};
pub use view::FrameView;

#[cfg(feature = "kernel")]
pub use kernel::KernelView;
