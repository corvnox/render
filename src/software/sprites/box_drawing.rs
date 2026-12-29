// SPDX-License-Identifier: GPL-3.0-or-later

//! Dynamic geometry for box-drawing characters (`U+2500..=U+257F`).

use super::box_curves;
use super::box_dash;
use super::box_table;
use super::canvas::Canvas;

/// Light stroke width unit derived from the real cell dimensions.
pub(super) const fn unit(width: u32, height: u32) -> u32 {
    let min = if width < height { width } else { height };
    let scaled = min / 8;
    if scaled == 0 { 1 } else { scaled }
}

#[derive(Clone, Copy)]
pub(super) struct Bands {
    pub(super) first: (u32, u32),
    pub(super) second: (u32, u32),
}

impl Bands {
    pub(super) fn each(self, mut draw: impl FnMut(u32, u32)) {
        if self.first.0 < self.first.1 {
            draw(self.first.0, self.first.1);
        }
        if self.second.0 < self.second.1 {
            draw(self.second.0, self.second.1);
        }
    }
}

/// Returns the pixel band(s) for a horizontal or vertical stroke on one axis.
fn stroke_thickness(dim: u32, unit: u32) -> u32 {
    let unit = unit.max(1);
    let scaled = if dim >= 12 {
        unit.saturating_add(1).min(2)
    } else {
        unit
    };
    scaled.min(dim).max(1)
}

pub(super) fn axis_bands(dim: u32, style: u8, unit: u32) -> Bands {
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

pub(super) fn draw_h(canvas: &mut Canvas<'_>, x0: u32, x1: u32, style: u8, unit: u32) {
    if style == 0 || x0 >= x1 || canvas.height() == 0 {
        return;
    }
    let bands = axis_bands(canvas.height(), style, unit);
    bands.each(|y0, y1| {
        for y in y0..y1 {
            for x in x0..x1 {
                canvas.put(x, y);
            }
        }
    });
}

pub(super) fn draw_v(canvas: &mut Canvas<'_>, y0: u32, y1: u32, style: u8, unit: u32) {
    if style == 0 || y0 >= y1 || canvas.width() == 0 {
        return;
    }
    let bands = axis_bands(canvas.width(), style, unit);
    bands.each(|x0, x1| {
        for x in x0..x1 {
            for y in y0..y1 {
                canvas.put(x, y);
            }
        }
    });
}

pub(super) fn draw(canvas: &mut Canvas<'_>, code: u32) {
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
    let unit = unit(canvas.width(), canvas.height());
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
        draw_h(canvas, 0, end, left, unit);
    }
    if right != 0 {
        let start = center_x.saturating_sub(extend_x);
        draw_h(canvas, start, width, right, unit);
    }
    if up != 0 {
        let end = center_y.saturating_add(extend_y).min(height);
        draw_v(canvas, 0, end, up, unit);
    }
    if down != 0 {
        let start = center_y.saturating_sub(extend_y);
        draw_v(canvas, start, height, down, unit);
    }
}
