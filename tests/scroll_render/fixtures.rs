// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared terminal and scrolled-render helpers.

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, SoftwareRenderer, Surface};

pub(super) fn new_terminal(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

pub(super) fn renderer() -> SoftwareRenderer {
    SoftwareRenderer::new(CellMetrics::default())
}

pub(super) fn render_scrolled(terminal: &Terminal, offset: usize) -> Surface {
    renderer()
        .render_scrolled(terminal, offset)
        .expect("render scrolled")
}

pub(super) fn render_active(terminal: &Terminal) -> Surface {
    renderer().render(terminal).expect("render active")
}

pub(super) fn trimmed_row(terminal: &Terminal, row: usize) -> String {
    terminal.screen().row_text(row).trim_end().to_string()
}
