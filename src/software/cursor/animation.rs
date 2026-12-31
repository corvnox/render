// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure blink phase and cell-clamped cursor scaling helpers.

use crate::options::CursorBlink;

const MIN_SCALE_NUM: u32 = 1;
const MIN_SCALE_DEN: u32 = 4;

/// Whether the cursor should be painted at `phase` (`0.0..1.0`).
pub(super) fn visible(style: CursorBlink, phase: f32) -> bool {
    match style {
        CursorBlink::Blink => normalize(phase) < 0.5,
        _ => true,
    }
}

/// Scale in `(0, 1]` applied to the cursor rectangle within its cell.
pub(super) fn scale(style: CursorBlink, phase: f32) -> f32 {
    let p = normalize(phase);
    let min = MIN_SCALE_NUM as f32 / MIN_SCALE_DEN as f32;
    match style {
        CursorBlink::Steady | CursorBlink::Blink => 1.0,
        CursorBlink::Compress => {
            let dist = (p - 0.5).abs() * 2.0;
            let smooth = dist * dist * (3.0 - 2.0 * dist);
            min + (1.0 - min) * smooth
        }
        CursorBlink::Expand => {
            let dist = (p - 0.5).abs() * 2.0;
            let smooth = dist * dist * (3.0 - 2.0 * dist);
            min + (1.0 - min) * (1.0 - smooth)
        }
    }
}

/// Scales a rectangle around its center, clamped to at least 1px and at most
/// the original cell rectangle.
pub(super) fn scaled_rect(
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    scale: f32,
) -> (u32, u32, u32, u32) {
    if !scale.is_finite() || scale >= 1.0 {
        return (x, y, width, height);
    }
    let clamped = if scale < 0.0 { 0.0 } else { scale };
    let sw = ((width as f32 * clamped) + 0.5) as u32;
    let sh = ((height as f32 * clamped) + 0.5) as u32;
    let sw = sw.clamp(1, width.max(1)).min(width);
    let sh = sh.clamp(1, height.max(1)).min(height);
    let ox = x.saturating_add(width.saturating_sub(sw) / 2);
    let oy = y.saturating_add(height.saturating_sub(sh) / 2);
    (ox, oy, sw, sh)
}

fn normalize(phase: f32) -> f32 {
    if !phase.is_finite() {
        return 0.0;
    }
    let wrapped = phase % 1.0;
    if wrapped < 0.0 {
        wrapped + 1.0
    } else {
        wrapped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compress_pulses_full_small_full_within_cell() {
        assert_eq!(scale(CursorBlink::Compress, 0.0), 1.0);
        let mid = scale(CursorBlink::Compress, 0.5);
        assert!((0.24..=0.26).contains(&mid));
        assert_eq!(scale(CursorBlink::Compress, 1.0), 1.0);
        let (x, y, w, h) = scaled_rect(10, 20, 8, 16, mid);
        assert_eq!((w, h), (2, 4));
        assert_eq!((x, y), (13, 26));
    }

    #[test]
    fn blink_hides_second_half_and_steady_stays_full() {
        assert!(visible(CursorBlink::Blink, 0.2));
        assert!(!visible(CursorBlink::Blink, 0.5));
        assert!(visible(CursorBlink::Steady, 0.9));
        assert_eq!(scale(CursorBlink::Steady, 0.5), 1.0);
        assert_eq!(scale(CursorBlink::Expand, 0.0), 0.25);
        assert_eq!(scale(CursorBlink::Expand, 0.5), 1.0);
        assert_eq!(scale(CursorBlink::Compress, f32::NAN), 1.0);
        assert_eq!(
            scale(CursorBlink::Compress, -0.25),
            scale(CursorBlink::Compress, 0.75)
        );
    }
}
