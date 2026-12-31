// SPDX-License-Identifier: GPL-3.0-or-later

//! Block shade patterns (`U+2591..=U+2593`).

use super::super::canvas::Canvas;

pub(super) fn draw_shade(canvas: &mut Canvas<'_>, code: u32) {
    let (width, height) = (canvas.width(), canvas.height());
    let (origin_x, origin_y) = canvas.origin();
    for y in 0..height {
        let gy = origin_y.saturating_add(y);
        for x in 0..width {
            let gx = origin_x.saturating_add(x);
            let lit = match code {
                0x2591 => gx % 2 == 0 && gy % 2 == 0,
                0x2592 => (gx + gy) % 2 == 0,
                0x2593 => !(gx % 2 == 1 && gy % 2 == 1),
                _ => false,
            };
            if lit {
                canvas.put(x, y);
            }
        }
    }
}
