// SPDX-License-Identifier: GPL-3.0-or-later

//! Fractional block fills.

use super::super::canvas::Canvas;

pub(super) fn fraction(dim: u32, eighths: u32) -> u32 {
    let value = u64::from(dim) * u64::from(eighths);
    let rounded = value.div_ceil(8);
    u32::try_from(rounded).unwrap_or(dim).min(dim)
}

pub(super) fn fill_top(canvas: &mut Canvas<'_>, eighths: u32) {
    let size = fraction(canvas.height(), eighths);
    let width = canvas.width();
    canvas.fill(0, 0, width, size);
}
