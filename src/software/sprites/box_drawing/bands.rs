// SPDX-License-Identifier: GPL-3.0-or-later

//! Axis stroke bands for single, heavy and double box lines.

use super::geometry::{Bands, stroke_thickness};

pub(crate) fn axis_bands(dim: u32, style: u8, unit: u32) -> Bands {
    let unit = if unit == 0 { 1 } else { unit };
    if dim == 0 {
        return Bands {
            first: (0, 0),
            second: (0, 0),
        };
    }
    let base = stroke_thickness(dim, unit);
    match style {
        3 => {
            let thickness = base.min(dim);
            let gap = unit.min(dim);
            let total = thickness.saturating_mul(2).saturating_add(gap);
            if total <= dim {
                let start = (dim - total) / 2;
                let a1 = start.saturating_add(thickness);
                let b0 = a1.saturating_add(gap);
                let b1 = b0.saturating_add(thickness);
                Bands {
                    first: (start, a1),
                    second: (b0, b1),
                }
            } else if dim >= 2 {
                let start = (dim - 2) / 2;
                Bands {
                    first: (start, start.saturating_add(1)),
                    second: (start.saturating_add(1), start.saturating_add(2)),
                }
            } else {
                Bands {
                    first: (0, dim),
                    second: (0, 0),
                }
            }
        }
        2 => {
            let thickness = base.saturating_mul(2).min(dim).max(1);
            let start = (dim - thickness) / 2;
            Bands {
                first: (start, start.saturating_add(thickness)),
                second: (0, 0),
            }
        }
        _ => {
            let thickness = base.min(dim).max(1);
            let start = (dim - thickness) / 2;
            Bands {
                first: (start, start.saturating_add(thickness)),
                second: (0, 0),
            }
        }
    }
}
