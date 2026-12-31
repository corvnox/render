// SPDX-License-Identifier: GPL-3.0-or-later

//! Oversized surface error tests.

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, RenderError, SoftwareRenderer};

#[test]
fn too_large_terminal_returns_error() {
    let terminal = Terminal::new(TerminalConfig::new(4096, 2048));
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    assert_eq!(renderer.render(&terminal), Err(RenderError::TooLarge));

    let tiny = Terminal::new(TerminalConfig::new(1, 1));
    let padding = CellMetrics::new(8, 16, u32::MAX).expect("metrics");
    assert_eq!(
        SoftwareRenderer::new(padding).render(&tiny),
        Err(RenderError::TooLarge)
    );
}
