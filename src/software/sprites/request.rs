// SPDX-License-Identifier: GPL-3.0-or-later

//! Cell-local sprite request description.

use corvnox_types::Rgb8;

use crate::options::RenderOptions;

/// Cell-local request to draw a geometric sprite over the built-in source.
pub(crate) struct SpriteRequest<'a> {
    pub(crate) origin: (u32, u32),
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) text: &'a str,
    pub(crate) color: Rgb8,
    pub(crate) bold: bool,
    pub(crate) options: RenderOptions,
}
