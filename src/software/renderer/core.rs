// SPDX-License-Identifier: GPL-3.0-or-later

//! Renderer configuration and accessors.

use crate::metrics::CellMetrics;
use crate::options::{CursorBlink, RenderOptions};

/// Renders a read-only frame view into an RGB surface.
///
/// The renderer holds only [`CellMetrics`]; the built-in bitmap font is
/// static. Rendering never mutates the view, takes no locks, and performs no
/// I/O. Output dimensions are `padding * 2 + cols * cell_width` by
/// `padding * 2 + rows * cell_height`; dimensions that overflow or exceed the
/// surface limits return [`RenderError::TooLarge`](crate::RenderError::TooLarge).
///
/// The `render_frame*` methods accept any [`FrameView`](crate::frame::FrameView)
/// implementation. With the default `kernel` feature, the `render*` methods
/// accept a `corvnox_kernel::Terminal` and delegate to the same pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SoftwareRenderer {
    metrics: CellMetrics,
    options: RenderOptions,
}

impl SoftwareRenderer {
    /// Creates a renderer with the given cell metrics and all sprite options on.
    #[must_use]
    pub const fn new(metrics: CellMetrics) -> Self {
        Self {
            metrics,
            options: RenderOptions {
                prefer_font: false,
                box_drawing: true,
                block_elements: true,
                braille: true,
                cursor_blink: CursorBlink::Compress,
            },
        }
    }

    /// Creates a renderer with explicit cell metrics and sprite options.
    #[must_use]
    pub const fn with_options(metrics: CellMetrics, options: RenderOptions) -> Self {
        Self { metrics, options }
    }

    /// Returns the metrics used by this renderer.
    #[must_use]
    pub const fn metrics(&self) -> CellMetrics {
        self.metrics
    }

    /// Returns the sprite options used by this renderer.
    #[must_use]
    pub const fn options(&self) -> RenderOptions {
        self.options
    }

    /// Replaces the sprite options used by this renderer.
    pub fn set_options(&mut self, options: RenderOptions) {
        self.options = options;
    }
}
