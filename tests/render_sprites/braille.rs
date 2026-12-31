// SPDX-License-Identifier: GPL-3.0-or-later

//! Braille sprite dot tests.

use corvnox_render::{CellMetrics, RenderOptions};

use super::probe::{alpha_at, lit_count, render_text};
use super::view::{BACKGROUND, FOREGROUND};

#[test]
fn braille_lights_exact_dots() {
    let defaults = RenderOptions::default();
    let metrics = CellMetrics::default();

    let empty = render_text("\u{2800}", metrics, defaults);
    assert_eq!(lit_count(&empty, 0, 8, 0, 16), 0);
    assert_eq!(alpha_at(&empty, 1, 1), 0);

    let dot_one = render_text("\u{2801}", metrics, defaults);
    assert_eq!(lit_count(&dot_one, 0, 8, 0, 16), 4);
    assert_eq!(lit_count(&dot_one, 0, 4, 0, 4), 4);
    assert_eq!(dot_one.pixel(1, 1), Some(FOREGROUND));
    assert_eq!(alpha_at(&dot_one, 1, 1), 255);
    assert_eq!(dot_one.pixel(4, 1), Some(BACKGROUND));
    assert_eq!(dot_one.pixel(1, 4), Some(BACKGROUND));

    let all = render_text("\u{28FF}", metrics, defaults);
    for y in [1, 5, 9, 13] {
        for x in [1, 5] {
            assert_eq!(all.pixel(x, y), Some(FOREGROUND), "dot at {x},{y}");
            assert_eq!(alpha_at(&all, x, y), 255);
        }
    }
    assert_eq!(lit_count(&all, 0, 8, 0, 16), 32);
}
