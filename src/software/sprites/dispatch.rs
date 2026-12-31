// SPDX-License-Identifier: GPL-3.0-or-later

//! Sprite range selection and dispatch.

use super::canvas::Canvas;
use super::request::SpriteRequest;
use super::{block, box_drawing, braille};
use crate::surface::Surface;

/// Draws a sprite for `request.text` when its range is enabled.
///
/// Returns `true` when the cluster was handled by a sprite (including empty
/// `U+2800`), so the caller skips glyph-source and bitmap fallback drawing.
pub(crate) fn draw(surface: &mut Surface, request: SpriteRequest<'_>) -> bool {
    let Some(code) = single_code(request.text) else {
        return false;
    };
    let is_box = (0x2500..=0x257F).contains(&code) && request.options.box_drawing;
    let is_block = (0x2580..=0x259F).contains(&code) && request.options.block_elements;
    let is_braille = (0x2800..=0x28FF).contains(&code) && request.options.braille;
    if !is_box && !is_block && !is_braille {
        return false;
    }
    let mut canvas = Canvas::new(
        surface,
        request.origin,
        request.width,
        request.height,
        request.color,
        request.bold,
    );
    if is_box {
        box_drawing::draw(&mut canvas, code);
    } else if is_block {
        block::draw(&mut canvas, code);
    } else {
        braille::draw(&mut canvas, code);
    }
    true
}

fn single_code(text: &str) -> Option<u32> {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(ch), None) => Some(u32::from(ch)),
        _ => None,
    }
}
