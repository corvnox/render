// SPDX-License-Identifier: GPL-3.0-or-later

//! Adapters from `corvnox-kernel` terminal state to the frame view contract.

mod cells;
mod frame_view;
mod terminal;
mod view;

pub use view::KernelView;
