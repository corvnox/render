// SPDX-License-Identifier: GPL-3.0-or-later

//! Dynamic 2x4 braille dot-matrix geometry (`U+2800..=U+28FF`).

use super::canvas::Canvas;

const LEFT_BITS: [u8; 4] = [0, 1, 2, 6];
const RIGHT_BITS: [u8; 4] = [3, 4, 5, 7];

pub(super) fn draw(canvas: &mut Canvas<'_>, code: u32) {
    let pattern = u8::try_from(code.saturating_sub(0x2800)).unwrap_or(0);
    if pattern == 0 {
        return;
    }
    let (width, height) = (canvas.width(), canvas.height());
    for column in 0..2_u32 {
        let x0 = column * width / 2;
        let x1 = (column + 1) * width / 2;
        if x0 >= x1 {
            continue;
        }
        for row in 0..4_usize {
            let bit = if column == 0 {
                LEFT_BITS[row]
            } else {
                RIGHT_BITS[row]
            };
            if pattern & (1_u8 << bit) == 0 {
                continue;
            }
            let y0 = u32::try_from(row).unwrap_or(0) * height / 4;
            let y1 = u32::try_from(row + 1).unwrap_or(4) * height / 4;
            if y0 >= y1 {
                continue;
            }
            let cell_w = x1 - x0;
            let cell_h = y1 - y0;
            let dot_w = (cell_w / 2).max(1);
            let dot_h = cell_h.div_ceil(2).max(1);
            let dx = x0 + (cell_w - dot_w) / 2;
            let dy = y0 + (cell_h - dot_h) / 2;
            canvas.fill(dx, dy, dx.saturating_add(dot_w), dy.saturating_add(dot_h));
        }
    }
}
