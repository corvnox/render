// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_render::{CellMetrics, MAX_SURFACE_DIMENSION, PpmSink, RenderError, Rgb8, Surface};

#[test]
fn surface_bounds_and_pixels() {
    let fill = Rgb8::new(1, 2, 3);
    let mut surface = Surface::new(2, 2, fill).expect("surface");
    assert_eq!(surface.width(), 2);
    assert_eq!(surface.height(), 2);
    assert_eq!(surface.pixels().len(), 4);
    assert_eq!(surface.as_slice().len(), 4);
    assert_eq!(surface.pixel(0, 0), Some(fill));
    assert_eq!(surface.pixel(1, 1), Some(fill));
    assert_eq!(surface.pixel(2, 0), None);
    assert_eq!(surface.pixel(0, 2), None);

    let updated = Rgb8::new(9, 8, 7);
    assert!(surface.set_pixel(1, 0, updated));
    assert_eq!(surface.pixel(1, 0), Some(updated));
    assert!(!surface.set_pixel(2, 0, updated));
    assert!(!surface.set_pixel(0, 2, updated));
    assert_eq!(surface.pixel(0, 0), Some(fill));
    assert_eq!(surface.pixel(1, 1), Some(fill));
}

#[test]
fn surface_rejects_oversized_dimensions() {
    let fill = Rgb8::new(0, 0, 0);
    assert_eq!(
        Surface::new(MAX_SURFACE_DIMENSION + 1, 1, fill),
        Err(RenderError::TooLarge)
    );
    assert_eq!(
        Surface::new(1, MAX_SURFACE_DIMENSION + 1, fill),
        Err(RenderError::TooLarge)
    );
    assert_eq!(
        Surface::new(MAX_SURFACE_DIMENSION, MAX_SURFACE_DIMENSION, fill),
        Err(RenderError::TooLarge)
    );
    assert_eq!(Surface::new(u32::MAX, 2, fill), Err(RenderError::TooLarge));
}

#[test]
fn ppm_header_and_pixel_bytes() {
    let mut surface = Surface::new(2, 2, Rgb8::new(0, 0, 0)).expect("surface");
    assert!(surface.set_pixel(0, 0, Rgb8::new(1, 2, 3)));
    assert!(surface.set_pixel(1, 0, Rgb8::new(4, 5, 6)));
    assert!(surface.set_pixel(0, 1, Rgb8::new(7, 8, 9)));
    assert!(surface.set_pixel(1, 1, Rgb8::new(10, 11, 12)));

    let mut expected = b"P6\n2 2\n255\n".to_vec();
    expected.extend_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
    let encoded = surface.to_ppm().expect("ppm");
    assert_eq!(encoded, expected);

    let mut written = Vec::new();
    surface.write_ppm(&mut written).expect("write ppm");
    assert_eq!(written, expected);
    assert_eq!(&written[..2], b"P6");
    assert_eq!(&written[written.len() - 6..], &[7, 8, 9, 10, 11, 12]);
}

struct FailingSink;

impl PpmSink for FailingSink {
    fn write_all(&mut self, _bytes: &[u8]) -> Result<(), RenderError> {
        Err(RenderError::WriteFailed)
    }
}

#[test]
fn ppm_sink_errors_are_propagated() {
    let surface = Surface::new(1, 1, Rgb8::new(1, 2, 3)).expect("surface");
    let mut sink = FailingSink;
    assert_eq!(surface.write_ppm(&mut sink), Err(RenderError::WriteFailed));
}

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
