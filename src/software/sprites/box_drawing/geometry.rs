// SPDX-License-Identifier: GPL-3.0-or-later

//! Stroke unit and band geometry helpers.

/// Light stroke width unit derived from the real cell dimensions.
pub(crate) const fn unit(width: u32, height: u32) -> u32 {
    let min = if width < height { width } else { height };
    let scaled = min / 8;
    if scaled == 0 { 1 } else { scaled }
}

#[derive(Clone, Copy)]
pub(crate) struct Bands {
    pub(crate) first: (u32, u32),
    pub(crate) second: (u32, u32),
}

impl Bands {
    pub(crate) fn each(self, mut draw: impl FnMut(u32, u32)) {
        if self.first.0 < self.first.1 {
            draw(self.first.0, self.first.1);
        }
        if self.second.0 < self.second.1 {
            draw(self.second.0, self.second.1);
        }
    }
}

/// Returns the pixel band(s) for a horizontal or vertical stroke on one axis.
pub(super) fn stroke_thickness(dim: u32, unit: u32) -> u32 {
    let unit = unit.max(1);
    let scaled = if dim >= 12 {
        unit.saturating_add(1).min(2)
    } else {
        unit
    };
    scaled.min(dim).max(1)
}
