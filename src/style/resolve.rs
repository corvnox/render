// SPDX-License-Identifier: GPL-3.0-or-later

//! Resolves `ColorSpec` values against the frame view palette and attributes.

use corvnox_types::{AttrFlags, Attrs, ColorSpec, Rgb8, UnderlineStyle};

use crate::frame::FrameView;
use crate::style::Theme;

/// Resolved colors and simple display flags for one cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CellStyle {
    pub(crate) fg: Rgb8,
    pub(crate) bg: Rgb8,
    pub(crate) explicit_bg: bool,
    pub(crate) underline_color: Rgb8,
    pub(crate) underline: UnderlineStyle,
    pub(crate) bold: bool,
    pub(crate) hidden: bool,
    pub(crate) strikethrough: bool,
    pub(crate) overline: bool,
}

fn resolve_color<V: FrameView + ?Sized>(view: &V, spec: ColorSpec, default: Rgb8) -> Rgb8 {
    match spec {
        ColorSpec::Default => default,
        ColorSpec::Indexed(index) => view.palette_color(index),
        ColorSpec::Rgb(rgb) => rgb,
    }
}

pub(crate) fn resolve<V: FrameView + ?Sized>(view: &V, attrs: Attrs, theme: Theme) -> CellStyle {
    let fg_default = theme.foreground_or(view.default_fg());
    let bg_default = theme.background_or(view.default_bg());
    let mut fg = resolve_color(view, attrs.fg, fg_default);
    let mut bg = resolve_color(view, attrs.bg, bg_default);
    let reverse = attrs.flags.contains(AttrFlags::REVERSE);
    let explicit_bg = reverse || !matches!(attrs.bg, ColorSpec::Default);
    if reverse {
        core::mem::swap(&mut fg, &mut bg);
    }
    if attrs.flags.contains(AttrFlags::DIM) {
        fg = blend(fg, bg);
    }
    let underline_color = match attrs.underline_color {
        Some(spec) => resolve_color(view, spec, fg_default),
        None => fg,
    };
    CellStyle {
        fg,
        bg,
        explicit_bg,
        underline_color,
        underline: attrs.underline,
        bold: attrs.flags.contains(AttrFlags::BOLD),
        hidden: attrs.flags.contains(AttrFlags::HIDDEN),
        strikethrough: attrs.flags.contains(AttrFlags::STRIKETHROUGH),
        overline: attrs.flags.contains(AttrFlags::OVERLINE),
    }
}

fn blend(foreground: Rgb8, background: Rgb8) -> Rgb8 {
    Rgb8::new(
        average(foreground.r, background.r),
        average(foreground.g, background.g),
        average(foreground.b, background.b),
    )
}

fn average(a: u8, b: u8) -> u8 {
    let sum = u16::from(a) + u16::from(b);
    u8::try_from(sum / 2).unwrap_or(a)
}
