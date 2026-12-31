// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic ASCII snapshot tests.

use super::fixtures::{SNAPSHOT_HASH, fnv1a, hidden_terminal, render};

#[test]
fn ascii_text_differs_from_background_and_has_snapshot_hash() {
    let mut terminal = hidden_terminal(4, 2);
    terminal.feed_str("Hi");
    let surface = render(&terminal);
    let background = terminal.screen().default_bg();
    let foreground = terminal.screen().default_fg();
    assert_eq!((surface.width(), surface.height()), (32, 32));

    let mut changed = 0_usize;
    for pixel in surface.pixels() {
        if *pixel != background {
            assert_eq!(*pixel, foreground);
            changed += 1;
        }
    }
    assert!(changed > 0);
    assert_eq!(fnv1a(&surface), SNAPSHOT_HASH);

    let second = render(&terminal);
    assert_eq!(surface, second);
    assert_eq!(fnv1a(&second), SNAPSHOT_HASH);
}
