// SPDX-License-Identifier: GPL-3.0-or-later

//! Surface alpha probing helper.

use corvnox_render::Surface;

pub(super) fn alpha_at(surface: &Surface, x: u32, y: u32) -> u8 {
    let index = ((y * surface.width() + x) * 4 + 3) as usize;
    surface.rgba()[index]
}
