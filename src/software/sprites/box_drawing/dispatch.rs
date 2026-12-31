// SPDX-License-Identifier: GPL-3.0-or-later

//! Box-drawing character dispatch.

use super::super::canvas::Canvas;
use super::super::{box_curves, box_dash, box_table};
use super::{arms, geometry};

pub(crate) fn draw(canvas: &mut Canvas<'_>, code: u32) {
    if (0x256D..=0x2573).contains(&code) {
        box_curves::draw(canvas, code);
        return;
    }
    let Some(spec) = box_table::entry(code) else {
        return;
    };
    let up = spec & 0x03;
    let right = (spec >> 2) & 0x03;
    let down = (spec >> 4) & 0x03;
    let left = (spec >> 6) & 0x03;
    let unit = geometry::unit(canvas.width(), canvas.height());
    if let Some(count) = box_dash::dash_count(code) {
        let horizontal = left != 0 || right != 0;
        let style = if horizontal {
            left.max(right)
        } else {
            up.max(down)
        };
        box_dash::draw(canvas, horizontal, style, count, unit);
        return;
    }
    let has_vertical = up != 0 || down != 0;
    let has_horizontal = left != 0 || right != 0;
    let vertical_double = up == 3 || down == 3;
    let horizontal_double = left == 3 || right == 3;
    let extend_x = if has_vertical {
        if vertical_double { unit * 2 } else { unit }
    } else {
        0
    };
    let extend_y = if has_horizontal {
        if horizontal_double { unit * 2 } else { unit }
    } else {
        0
    };
    let width = canvas.width();
    let height = canvas.height();
    let center_x = width / 2;
    let center_y = height / 2;
    if left != 0 {
        let end = center_x.saturating_add(extend_x).min(width);
        arms::draw_h(canvas, 0, end, left, unit);
    }
    if right != 0 {
        let start = center_x.saturating_sub(extend_x);
        arms::draw_h(canvas, start, width, right, unit);
    }
    if up != 0 {
        let end = center_y.saturating_add(extend_y).min(height);
        arms::draw_v(canvas, 0, end, up, unit);
    }
    if down != 0 {
        let start = center_y.saturating_sub(extend_y);
        arms::draw_v(canvas, start, height, down, unit);
    }
}
