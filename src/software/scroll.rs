// SPDX-License-Identifier: GPL-3.0-or-later

//! Convenience methods for rendering a terminal scrolled into scrollback.

use corvnox_kernel::Terminal;

use crate::error::RenderError;
use crate::frame::KernelView;
use crate::software::SoftwareRenderer;
use crate::style::Theme;
use crate::surface::Surface;

impl SoftwareRenderer {
    /// Renders `terminal` scrolled up by `scroll_offset` history rows.
    ///
    /// Offset `0` matches [`SoftwareRenderer::render`]. Positive offsets show
    /// the newest history rows at the top, fill remaining rows from active row
    /// `0`, and hide the cursor; offsets beyond `scrollback_len()` clamp.
    pub fn render_scrolled(
        &self,
        terminal: &Terminal,
        scroll_offset: usize,
    ) -> Result<Surface, RenderError> {
        self.render_scrolled_themed(terminal, scroll_offset, Theme::default())
    }

    /// Renders `terminal` scrolled up by `scroll_offset` history rows with
    /// optional theme overrides.
    pub fn render_scrolled_themed(
        &self,
        terminal: &Terminal,
        scroll_offset: usize,
        theme: Theme,
    ) -> Result<Surface, RenderError> {
        let view = KernelView::from_terminal(terminal).with_scroll_offset(scroll_offset);
        self.render_frame(&view, theme, &[])
    }
}
