// SPDX-License-Identifier: GPL-3.0-or-later

//! RGB blending and straight-alpha pixel composition helpers.

use corvnox_types::Rgb8;

/// Blends `foreground` over an opaque `background` with 8-bit coverage.
#[cfg(test)]
#[inline]
pub(crate) fn blend(background: Rgb8, foreground: Rgb8, coverage: u8) -> Rgb8 {
    if coverage == 0 {
        return background;
    }
    if coverage == u8::MAX {
        return foreground;
    }
    let alpha = u32::from(coverage);
    let inverse = 255 - alpha;
    let channel = |foreground: u8, background: u8| -> u8 {
        let value = (u32::from(foreground) * alpha + u32::from(background) * inverse + 127) / 255;
        u8::try_from(value).unwrap_or(background)
    };
    Rgb8::new(
        channel(foreground.r, background.r),
        channel(foreground.g, background.g),
        channel(foreground.b, background.b),
    )
}

/// Composites `foreground` with `coverage` onto one straight-alpha pixel.
///
/// The source is `foreground` with alpha `coverage`; the destination keeps its
/// straight RGB and alpha. When the destination is transparent (alpha `0`) the
/// stored RGB is the source colour itself, so later straight-alpha
/// compositing does not double-blend glyph edges against the background.
#[inline]
pub(crate) fn composite(pixel: &mut Rgb8, rgba: &mut [u8; 4], foreground: Rgb8, coverage: u8) {
    if coverage == 0 {
        return;
    }
    if coverage == u8::MAX {
        *pixel = foreground;
        let [red, green, blue, slot] = rgba;
        *red = foreground.r;
        *green = foreground.g;
        *blue = foreground.b;
        *slot = u8::MAX;
        return;
    }
    let source = u32::from(coverage);
    let inverse = 255 - source;
    let destination_alpha = u32::from(rgba[3]);
    let destination_weight = (destination_alpha * inverse + 127) / 255;
    let alpha = source + destination_weight;
    let alpha = alpha.min(255);
    let channel = |fg: u8, bg: u8| -> u8 {
        let value =
            (u32::from(fg) * source + u32::from(bg) * destination_weight + alpha / 2) / alpha;
        u8::try_from(value.min(255)).unwrap_or(fg)
    };
    let color = Rgb8::new(
        channel(foreground.r, pixel.r),
        channel(foreground.g, pixel.g),
        channel(foreground.b, pixel.b),
    );
    *pixel = color;
    let [red, green, blue, slot] = rgba;
    *red = color.r;
    *green = color.g;
    *blue = color.b;
    *slot = u8::try_from(alpha).unwrap_or(u8::MAX);
}
