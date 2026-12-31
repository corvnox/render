// SPDX-License-Identifier: GPL-3.0-or-later

//! PPM encoding and sink error tests.

use corvnox_render::{PpmSink, RenderError, Rgb8, Surface};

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
