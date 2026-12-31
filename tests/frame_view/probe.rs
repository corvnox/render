// SPDX-License-Identifier: GPL-3.0-or-later

//! Surface pixel counting helper.

use corvnox_render::Surface;

use super::palette::BACKGROUND;

pub(super) fn count_non_background(surface: &Surface, x0: u32, x1: u32) -> usize {
    let mut count = 0_usize;
    for y in 0..surface.height() {
        for x in x0..x1 {
            if surface.pixel(x, y).is_some_and(|pixel| pixel != BACKGROUND) {
                count += 1;
            }
        }
    }
    count
}
