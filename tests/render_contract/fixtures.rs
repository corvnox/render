// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared hidden terminal fixture.

use corvnox_kernel::{Terminal, TerminalConfig};

pub(super) fn hidden_terminal(cols: usize, rows: usize) -> Terminal {
    let mut terminal = Terminal::new(TerminalConfig::new(cols, rows));
    terminal.feed(b"\x1b[?25l");
    terminal
}
