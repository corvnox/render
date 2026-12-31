// SPDX-License-Identifier: GPL-3.0-or-later

//! Arc and diagonal dispatch for rounded box characters.

use super::super::canvas::Canvas;
use super::{arcs, diagonals};

pub(crate) fn draw(canvas: &mut Canvas<'_>, code: u32) {
    match code {
        0x256D..=0x2570 => arcs::draw_arc(canvas, code),
        0x2571..=0x2573 => diagonals::draw_diagonals(canvas, code),
        _ => {}
    }
}
