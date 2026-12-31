// SPDX-License-Identifier: GPL-3.0-or-later

//! Metrics validation and error display tests.

use corvnox_render::{CellMetrics, RenderError};

#[test]
fn metrics_defaults_and_validation() {
    let defaults = CellMetrics::default();
    assert_eq!(defaults, CellMetrics::DEFAULT);
    assert_eq!(defaults.cell_width(), 8);
    assert_eq!(defaults.cell_height(), 16);
    assert_eq!(defaults.padding(), 0);

    let custom = CellMetrics::new(6, 10, 2).expect("metrics");
    assert_eq!(custom.cell_width(), 6);
    assert_eq!(custom.cell_height(), 10);
    assert_eq!(custom.padding(), 2);

    assert_eq!(CellMetrics::new(0, 8, 0), Err(RenderError::InvalidMetrics));
    assert_eq!(CellMetrics::new(8, 0, 0), Err(RenderError::InvalidMetrics));
}

#[test]
fn errors_display_descriptions() {
    assert_eq!(RenderError::TooLarge.to_string(), "surface too large");
    assert_eq!(
        RenderError::InvalidMetrics.to_string(),
        "invalid cell metrics"
    );
    assert_eq!(RenderError::WriteFailed.to_string(), "ppm write failed");
}
