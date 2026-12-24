// SPDX-License-Identifier: GPL-3.0-or-later

//! Cell origin calculation with checked pixel arithmetic.

use crate::metrics::CellMetrics;

pub(crate) fn cell_origin(metrics: CellMetrics, row: usize, col: usize) -> Option<(u32, u32)> {
    let row = u32::try_from(row).ok()?;
    let col = u32::try_from(col).ok()?;
    let x = col
        .checked_mul(metrics.cell_width())?
        .checked_add(metrics.padding())?;
    let y = row
        .checked_mul(metrics.cell_height())?
        .checked_add(metrics.padding())?;
    Some((x, y))
}
