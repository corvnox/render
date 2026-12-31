// SPDX-License-Identifier: GPL-3.0-or-later

//! Surface bounds and pixel access tests.

use corvnox_render::{MAX_SURFACE_DIMENSION, RenderError, Rgb8, Surface};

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
