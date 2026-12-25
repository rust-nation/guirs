//! Draws the layout tree in preorder.

use std::hash::{Hash, Hasher};

use guirs_render::{Color, Corners, Direction, Font, Frame, LineCap, Rect, Stroke, StrokeStyle};

use crate::app::App;
use crate::context::Context;
use crate::element::rule;
use crate::element::{Content, Tables, check, drawing, input, radio, rich_text, switch, text};
use crate::layout::NONE;
use crate::style::{BorderStyle, Style};
use crate::theme::Theme;

/// What painting reads from a theme. Everything else is resolved into styles while building, so
/// damage compares these for a node built under a scoped theme.
pub(crate) struct Ink {
    pub(crate) foreground: Color,
    pub(crate) muted_foreground: Color,
    pub(crate) surface: Color,
    pub(crate) border_strong: Color,
    pub(crate) accent: Color,
    pub(crate) accent_hover: Color,
    pub(crate) accent_foreground: Color,
    pub(crate) ring: Color,
    pub(crate) selection: Color,
    pub(crate) radius_sm: f32,
}

impl Ink {
    pub(crate) fn of(theme: &Theme) -> Ink {
        Ink {
            foreground: theme.foreground,
            muted_foreground: theme.muted_foreground,
            surface: theme.surface,
            border_strong: theme.border_strong,
            accent: theme.accent,
            accent_hover: theme.accent_hover,
            accent_foreground: theme.accent_foreground,
            ring: theme.ring,
            selection: theme.selection,
            radius_sm: theme.radius_sm,
        }
    }
}

impl Hash for Ink {
    fn hash<H: Hasher>(&self, h: &mut H) {
        let colors = [
            self.foreground,
            self.muted_foreground,
            self.surface,
            self.border_strong,
            self.accent,
            self.accent_hover,
            self.accent_foreground,
            self.ring,
            self.selection,
        ];
        for c in colors {
            [c.r, c.g, c.b, c.a].map(f32::to_bits).hash(h);
        }
        self.radius_sm.to_bits().hash(h);
    }
}

pub(crate) fn paint<A: App>(ctx: &Context, frame: &mut Frame<'_>, app: &mut A) {
    if !ctx.base.is_empty() {
        frame.base(&ctx.base);
    }
    for layer in 0..=ctx.top_layer {
        paint_layer(ctx, frame, app, layer);
    }
}

fn paint_layer<A: App>(ctx: &Context, frame: &mut Frame<'_>, app: &mut A, layer: u16) {
    paint_range(ctx, frame, app, layer, 0, ctx.tree.nodes.len());
}

fn paint_range<A: App>(
    ctx: &Context,
    frame: &mut Frame<'_>,
    app: &mut A,
    layer: u16,
    i: usize,
    end: usize,
) {
    let mut has_z = false;
    let mut scan = i;
    while scan < end {
        let node = &ctx.tree.nodes[scan];
        if ctx.layers[scan] == layer && node.style.z_index != 0 {
            has_z = true;
            break;
        }
        scan = if node.end as usize > scan {
            node.end as usize
        } else {
            scan + 1
        };
    }
    if has_z {
        let mut children: Vec<(i32, usize, usize)> = Vec::new();
        let mut scan = i;
        while scan < end {
            let node = &ctx.tree.nodes[scan];
            let next = (node.end as usize).max(scan + 1).min(end);
            children.push((node.style.z_index, scan, next));
            scan = next;
        }
        children.sort_by_key(|&(z, _, _)| z);
        for (_, start, next) in children {
            paint_range_in_order(ctx, frame, app, layer, start, next);
        }
        return;
    }
    paint_range_in_order(ctx, frame, app, layer, i, end);
}

#[derive(Clone, Copy)]
struct FilterSpec {
    blur: f32,
    grayscale: f32,
    brightness: f32,
    contrast: f32,
    saturate: f32,
    sepia: f32,
    invert: f32,
    hue_rotate: f32,
}

impl FilterSpec {
    fn from_style(style: &Style) -> Self {
        Self {
            blur: style.blur,
            grayscale: style.grayscale,
            brightness: style.brightness,
            contrast: style.contrast,
            saturate: style.saturate,
            sepia: style.sepia,
            invert: style.invert,
            hue_rotate: style.hue_rotate,
        }
    }

    fn backdrop_from_style(style: &Style) -> Self {
        Self {
            blur: style.backdrop_blur,
            grayscale: style.backdrop_grayscale,
            brightness: style.backdrop_brightness,
            contrast: style.backdrop_contrast,
            saturate: style.backdrop_saturate,
            sepia: style.backdrop_sepia,
            invert: style.backdrop_invert,
            hue_rotate: style.backdrop_hue_rotate,
        }
    }

    fn is_identity(self) -> bool {
        self.blur <= 0.0
            && self.grayscale <= 1e-4
            && (self.brightness - 1.0).abs() <= 1e-4
            && (self.contrast - 1.0).abs() <= 1e-4
            && (self.saturate - 1.0).abs() <= 1e-4
            && self.sepia <= 1e-4
            && self.invert <= 1e-4
            && self.hue_rotate.abs() <= 1e-4
    }

    fn apply(self, frame: &mut Frame<'_>, rect: Rect) {
        if !self.is_identity() {
            frame.filter_rect(
                rect,
                self.blur,
                self.grayscale,
                self.brightness,
                self.contrast,
                self.saturate,
                self.sepia,
                self.invert,
                self.hue_rotate,
            );
        }
    }
}

fn paint_range_in_order<A: App>(
    ctx: &Context,
    frame: &mut Frame<'_>,
    app: &mut A,
    layer: u16,
    mut i: usize,
    end: usize,
) {
    while i < end {
        if ctx.layers[i] != layer {
            i += 1;
            continue;
        }
        let node = &ctx.tree.nodes[i];
        let seen = ctx.reach(i, 0.0);
        if seen.w <= 0.0 || seen.h <= 0.0 || ctx.opacities[i] <= 0.0 || node.style.invisible {
            i = if node.style.clip || ctx.opacities[i] <= 0.0 || node.style.invisible {
                node.end as usize
            } else {
                i + 1
            };
            continue;
        }
        FilterSpec::backdrop_from_style(&node.style).apply(frame, node.rect);
        let filter = FilterSpec::from_style(&node.style);
        if !filter.is_identity() {
            let rect = node.rect;
            in_place(ctx, frame, i, |frame, rect, clip| {
                paint_node(ctx, frame, app, i, rect, clip, true);
            });
            paint_range(ctx, frame, app, layer, i + 1, node.end as usize);
            filter.apply(frame, rect);
            i = node.end as usize;
            continue;
        }
        let transformed = (node.style.scale_x - 1.0).abs() >= 1e-4
            || (node.style.scale_y - 1.0).abs() >= 1e-4
            || node.style.rotate.abs() >= 1e-4
            || node.style.translate.0.abs() >= 1e-4
            || node.style.translate.1.abs() >= 1e-4
            || node.style.skew.0.abs() >= 1e-4
            || node.style.skew.1.abs() >= 1e-4;
        if transformed {
            let (sx, sy) = (node.style.scale_x, node.style.scale_y);
            if sx.abs() < 1e-4 || sy.abs() < 1e-4 {
                i = node.end as usize;
                continue;
            }
            let rect = node.rect;
            let backdrop = frame.capture(rect);
            let opacity = ctx.opacities[i];
            let translate = node.style.translate;
            let skew = node.style.skew;
            let rotate = node.style.rotate;
            let origin = node.style.origin;
            in_place(ctx, frame, i, |frame, rect, clip| {
                paint_node(ctx, frame, app, i, rect, clip, true);
            });
            paint_range(ctx, frame, app, layer, i + 1, node.end as usize);
            let fg = frame.capture(rect);
            frame.restore(&backdrop, Color::hex(0x000000).alpha(0.0));
            frame.blend_transformed(&fg, opacity, translate, (sx, sy), skew, rotate, origin);
            i = node.end as usize;
            continue;
        }
        let has_inner = i + 1 < node.end as usize || !matches!(ctx.elements[i], Content::Box);
        if node.style.clip && node.style.radius.max() > 0.0 && has_inner {
            paint_rounded_clip(ctx, frame, app, layer, i);
            i = node.end as usize;
            continue;
        }
        in_place(ctx, frame, i, |frame, rect, clip| {
            paint_node(ctx, frame, app, i, rect, clip, true);
        });
        i += 1;
    }
}

/// Runs `paint` for node `i` at its opacity, where it would be unscrolled, moved by the whole
/// physical pixels its scroll areas move it by, so that it covers the same pixels, moved, and they
/// can be copied. `paint` gets the rect to draw and the clip.
fn in_place(
    ctx: &Context,
    frame: &mut Frame<'_>,
    i: usize,
    paint: impl FnOnce(&mut Frame<'_>, Rect, Rect),
) {
    let run = |frame: &mut Frame<'_>| {
        let rect = ctx.tree.nodes[i].rect;
        let ((x, y), shift) = ctx.tree.drawn[i];
        if shift == (0, 0) {
            return paint(frame, rect, ctx.clips[i]);
        }
        let clip = ctx.clips_px[i];
        if matches!(ctx.elements[i], Content::Custom { .. }) {
            return frame.shifted((0, 0), clip, |f| paint(f, rect, ctx.clips[i]));
        }
        let s = frame.scale();
        let (x0, y0, x1, y1) = clip;
        let (dx, dy) = shift;
        let unscrolled = Rect::new(x, y, rect.w, rect.h);
        let within = Rect::new(
            (x0 - dx) as f32 / s,
            (y0 - dy) as f32 / s,
            (x1 - x0) as f32 / s,
            (y1 - y0) as f32 / s,
        );
        frame.shifted(shift, clip, |f| paint(f, unscrolled, within));
    };
    match ctx.opacities[i] {
        opacity if opacity < 1.0 => frame.with_opacity(opacity, run),
        _ => run(frame),
    }
}

/// Paints a clipping container with rounded corners and its subtree on `layer`: its shadow and
/// ring around it, then its background square and its children clipped to the corners, then its
/// border over them.
fn paint_rounded_clip<A: App>(
    ctx: &Context,
    frame: &mut Frame<'_>,
    app: &mut A,
    layer: u16,
    i: usize,
) {
    let node = &ctx.tree.nodes[i];
    let style = &node.style;
    let scale = frame.scale();
    if style.has_outset() {
        in_place(ctx, frame, i, |frame, rect, clip| {
            decorate_outer(frame, style, boxed(style, rect, scale), clip, false)
        });
    }
    let ((x, y), shift) = ctx.tree.drawn[i];
    let unscrolled = Rect::new(x, y, node.rect.w, node.rect.h);
    let border = style.border.filter(|&(w, c)| w > 0.0 && c.a > 0.0);
    let outer = boxed(style, unscrolled, scale);
    frame.within_rounded(outer, style.radius, shift, ctx.clips_px[i], |frame| {
        let filled = style.background.is_some() || style.gradient.is_some();
        if filled || !matches!(ctx.elements[i], Content::Box) {
            in_place(ctx, frame, i, |frame, rect, clip| {
                if let Some(bg) = style.background {
                    frame.rect_clipped(rect, 0.0, bg, clip);
                }
                if let Some(gradient) = style.gradient {
                    let w = solid_width(style, scale);
                    let (stops, n) = gradient.stops();
                    let inner = rect.inset(w, w);
                    frame.fill_gradient(inner, 0.0, gradient.shape, &stops[..n], clip);
                }
                paint_node(ctx, frame, app, i, rect, clip, false);
            });
        }
        paint_range(ctx, frame, app, layer, i + 1, node.end as usize);
        if border.is_some() || style.border_sides.iter().any(Option::is_some) {
            in_place(ctx, frame, i, |frame, rect, clip| {
                let rect = boxed(style, rect, scale);
                if let Some((w, color)) = border {
                    let w = line_width(w, scale);
                    match style.border_style {
                        BorderStyle::Solid => {
                            paint_clipped_border(frame, rect, style.radius, w, color, clip)
                        }
                        broken => {
                            paint_broken_border(frame, rect, style.radius, (w, color, broken), clip)
                        }
                    }
                }
                paint_border_sides(frame, rect, &style.border_sides, scale, clip);
            });
        }
    });
}

/// Paints node `i` in `rect` within `clip`, with its background, border and shadow when
/// `decorated`.
fn paint_node<A: App>(
    ctx: &Context,
    frame: &mut Frame<'_>,
    app: &mut A,
    i: usize,
    rect: Rect,
    clip: Rect,
    decorated: bool,
) {
    let theme = ctx.ink(i);
    let style = &ctx.tree.nodes[i].style;
    let visible = clip.intersect(rect);
    let decorated = decorated && !ctx.based[i];
    let inside = decorated && ring_inside(ctx, i);
    if decorated {
        let drawn = match ctx.elements[i] {
            Content::Rule => rule(rect, frame.scale()),
            _ => rect,
        };
        decorate(frame, style, drawn, clip, inside);
    }

    let inner = ctx.tree.nodes[i].content_in(rect);
    let tables = Tables::of(ctx);
    match &ctx.elements[i] {
        Content::Box | Content::Rule => {}
        content @ Content::Rich { .. } => {
            rich_text::paint(frame, &tables, theme, content, inner, clip)
        }
        content @ Content::Text { .. } => text::paint(frame, &tables, theme, content, inner, clip),
        content @ Content::Input { .. } => {
            input::paint(frame, &tables, theme, content, inner, clip)
        }
        Content::Check {
            checked,
            mixed,
            hover,
        } => check::paint(frame, theme, rect, clip, (*checked, *mixed, *hover)),
        Content::Radio { on, hover } => radio::paint(frame, theme, rect, clip, *on, *hover),
        Content::Switch { on, hover, press } => {
            switch::paint(frame, theme, rect, clip, (*on, *hover, *press))
        }
        content @ Content::Drawing { .. } => {
            drawing::paint(frame, &tables, content, (rect.x, rect.y), visible)
        }
        Content::Image(bitmap) => {
            let bitmap = ctx.images.get(bitmap, inner, ctx.scale).unwrap_or(bitmap);
            let (w, h) = bitmap.size();
            frame.pixels_scaled(inner, w, h, bitmap.rgba(), visible);
        }
        Content::Custom { key, .. } => {
            let key = *key;
            frame.within_damage(visible, |frame| app.paint(key, frame, rect));
        }
    }
    if let Some((w, color)) = style.ring.filter(|_| inside) {
        let middle = boxed(style, rect, frame.scale()).inset(w / 2.0, w / 2.0);
        let path = Stroke::rounded_rect(middle, style.radius.map(|r| (r - w / 2.0).max(0.0)));
        frame.stroke(&path, w, color, clip);
    }
}

/// Whether node `i` draws its ring inside: where the edge of what it is shown in would cut it, the
/// window's, as around a window button in its corner, or a scroll area's, and there is room for
/// it, which a thin line has not.
fn ring_inside(ctx: &Context, i: usize) -> bool {
    let node = &ctx.tree.nodes[i];
    let Some((w, _)) = node.style.ring else {
        return false;
    };
    let window = ctx.tree.nodes[0].rect;
    let shown = match node.parent {
        parent if parent == NONE || node.float.is_some() => window,
        parent => window.intersect(ctx.clips[parent as usize]),
    };
    let laid = node.rect;
    let outer = laid.inset(-w, -w);
    let room = laid.w >= 4.0 * w && laid.h >= 4.0 * w;
    let cut = outer.x < shown.x
        || outer.y < shown.y
        || outer.right() > shown.right()
        || outer.bottom() > shown.bottom();
    room && cut
}

/// Paints the shadow and, unless it goes `inside`, the ring around the box.
fn decorate_outer(frame: &mut Frame<'_>, style: &Style, rect: Rect, clip: Rect, inside: bool) {
    let radius = style.radius;
    let opaque = style.background.is_some_and(|c| c.a >= 1.0);
    if let Some(shadow) = style.visible_shadow()
        && let Some(caster) = shadow.caster(rect)
    {
        let covered = Some(frame.covered(rect, radius));
        let radii = shadow.caster_radii(rect, radius);
        frame.within(clip, |f| {
            f.shadow(caster, radii, shadow.blur, 0.0, shadow.color, covered)
        });
    }
    if let Some((w, color)) = style.ring.filter(|_| !inside) {
        let outer = Rect::new(rect.x - w, rect.y - w, rect.w + 2.0 * w, rect.h + 2.0 * w);
        if opaque || radius.max() <= 0.0 {
            let covered = frame.covered(rect, radius);
            let around = radius.map(|r| r + w);
            frame.within(clip, |f| f.rect_except(outer, around, color, covered));
        } else {
            let middle = rect.inset(-w / 2.0, -w / 2.0);
            let path = Stroke::rounded_rect(middle, radius.map(|r| r + w / 2.0));
            frame.stroke(&path, w, color, clip);
        }
    }
}

/// Paints a border inside `rect` within an active outer rounded clip, leaving the inner rounded
/// area untouched so its inner edge antialiases directly onto the clipped children.
fn paint_clipped_border(
    frame: &mut Frame<'_>,
    rect: Rect,
    radius: Corners,
    width: f32,
    color: Color,
    clip: Rect,
) {
    let inner = rect.inset(width, width);
    if inner.w <= 0.0 || inner.h <= 0.0 {
        frame.rect_clipped(rect, 0.0, color, clip);
        return;
    }
    let covered = frame.covered(inner, 0.0);
    frame.within(clip, |f| {
        f.rect_except(rect, 0.0, color, covered);
        f.round_corners(inner, radius.map(|r| (r - width).max(0.0)), color);
    });
}

/// Paints the box's decorations, but its ring if that goes `inside`, over what the node draws.
fn decorate(frame: &mut Frame<'_>, style: &Style, rect: Rect, clip: Rect, inside: bool) {
    let radius = style.radius;
    let opaque = style.background.is_some_and(|c| c.a >= 1.0);
    let scale = frame.scale();
    let rect = boxed(style, rect, scale);
    let border = style.border.map(|(w, color)| (line_width(w, scale), color));
    decorate_outer(frame, style, rect, clip, inside);
    let solid = border.filter(|_| style.border_style == BorderStyle::Solid);
    match (solid, style.background) {
        (Some((w, border)), Some(bg)) if opaque => {
            frame.rect_clipped(rect, radius, border, clip);
            frame.rect_clipped(rect.inset(w, w), radius.map(|r| (r - w).max(0.0)), bg, clip);
        }
        (Some((w, border)), bg) => {
            if let Some(bg) = bg {
                frame.rect_clipped(rect, radius, bg, clip);
            }
            if radius.max() > 0.0 {
                outline(frame, rect, radius, w, border, clip);
            } else {
                let covered = frame.covered(rect.inset(w, w), 0.0);
                frame.within(clip, |f| f.rect_except(rect, 0.0, border, covered));
            }
        }
        (None, Some(bg)) => frame.rect_clipped(rect, radius, bg, clip),
        (None, None) => {}
    }
    if let Some(gradient) = style.gradient {
        let w = solid_width(style, scale);
        let inner = radius.map(|r| (r - w).max(0.0));
        let (stops, n) = gradient.stops();
        frame.fill_gradient(rect.inset(w, w), inner, gradient.shape, &stops[..n], clip);
    }
    if let Some((w, color)) = border.filter(|_| solid.is_none()) {
        paint_broken_border(frame, rect, radius, (w, color, style.border_style), clip);
    }
    paint_border_sides(frame, rect, &style.border_sides, scale, clip);
}

fn paint_border_sides(
    frame: &mut Frame<'_>,
    rect: Rect,
    sides: &[Option<(f32, Color)>; 4],
    scale: f32,
    clip: Rect,
) {
    let [top, right, bottom, left] = *sides;
    if let Some((w, color)) = top.filter(|&(w, c)| w > 0.0 && c.a > 0.0) {
        let w = line_width(w, scale).min(rect.h);
        frame.rect_clipped(Rect::new(rect.x, rect.y, rect.w, w), 0.0, color, clip);
    }
    if let Some((w, color)) = right.filter(|&(w, c)| w > 0.0 && c.a > 0.0) {
        let w = line_width(w, scale).min(rect.w);
        frame.rect_clipped(
            Rect::new(rect.x + rect.w - w, rect.y, w, rect.h),
            0.0,
            color,
            clip,
        );
    }
    if let Some((w, color)) = bottom.filter(|&(w, c)| w > 0.0 && c.a > 0.0) {
        let w = line_width(w, scale).min(rect.h);
        frame.rect_clipped(
            Rect::new(rect.x, rect.y + rect.h - w, rect.w, w),
            0.0,
            color,
            clip,
        );
    }
    if let Some((w, color)) = left.filter(|&(w, c)| w > 0.0 && c.a > 0.0) {
        let w = line_width(w, scale).min(rect.w);
        frame.rect_clipped(Rect::new(rect.x, rect.y, w, rect.h), 0.0, color, clip);
    }
}

/// The width of a solid border, which a gradient stays inside; dashes and dots are drawn over it.
fn solid_width(style: &Style, scale: f32) -> f32 {
    match (style.border, style.border_style) {
        (Some((w, _)), BorderStyle::Solid) => line_width(w, scale),
        _ => 0.0,
    }
}

/// Draws a dashed or dotted border inside `rect`, its pattern stretched to fit the edges evenly.
fn paint_broken_border(
    frame: &mut Frame<'_>,
    rect: Rect,
    radius: Corners,
    (width, color, kind): (f32, Color, BorderStyle),
    clip: Rect,
) {
    let middle = rect.inset(width / 2.0, width / 2.0);
    if width <= 0.0 || middle.w <= 0.0 || middle.h <= 0.0 {
        return;
    }
    let limit = middle.w.min(middle.h) / 2.0;
    let radius = radius.map(|r| (r - width / 2.0).clamp(0.0, limit));
    let arcs: f32 = radius.to_array().iter().sum();
    let length = 2.0 * (middle.w + middle.h) - (2.0 - std::f32::consts::FRAC_PI_2) * arcs;
    let (period, cap) = match kind {
        BorderStyle::Dotted => (2.0 * width, LineCap::Round),
        _ => (6.0 * width, LineCap::Butt),
    };
    let period = length / (length / period).round().max(1.0);
    let dashes = match kind {
        BorderStyle::Dotted => [0.0, period],
        _ => [period / 2.0, period / 2.0],
    };
    let style = StrokeStyle::new(width).cap(cap).dash(&dashes, 0.0);
    frame.stroke_rounded(middle, radius, style, color, clip);
}

/// Strokes `width` inside a rounded rect, leaving the inside clear, each pixel once so that a
/// translucent border has no darker seams: the sides between the corners, and in each corner's
/// square an arc, or a square rounded outside where the radius is under `width`. The squares end
/// on whole physical pixels, where the sides start.
fn outline(
    frame: &mut Frame<'_>,
    rect: Rect,
    radius: Corners,
    width: f32,
    color: Color,
    clip: Rect,
) {
    let limit = (rect.w / 2.0).min(rect.h / 2.0);
    if width >= limit {
        return frame.rect_clipped(rect, radius, color, clip);
    }
    let radius = radius.map(|r| r.clamp(0.0, limit));
    let scale = frame.scale();
    let (before, after) = (
        |v: f32| (v * scale).floor() / scale,
        |v: f32| (v * scale).ceil() / scale,
    );
    let nudge = 0.25 / scale;
    let (x0, y0, x1, y1) = (rect.x, rect.y, rect.right(), rect.bottom());
    let [tl, tr, br, bl] = radius.to_array();
    let reach = |r: f32| r.max(width);
    let (left, right) = (before(x0 + reach(tl)), after(x1 - reach(tr)));
    let (left_b, right_b) = (before(x0 + reach(bl)), after(x1 - reach(br)));
    let (top, bottom) = (before(y0 + reach(tl)), after(y1 - reach(bl)));
    let (top_r, bottom_r) = (before(y0 + reach(tr)), after(y1 - reach(br)));
    for edge in [
        Rect::new(left, y0, right - left, width),
        Rect::new(left_b, y1 - width, right_b - left_b, width),
        Rect::new(x0, top, width, bottom - top),
        Rect::new(x1 - width, top_r, width, bottom_r - top_r),
    ] {
        frame.rect_clipped(edge, 0.0, color, clip);
    }
    let quarter = std::f32::consts::FRAC_PI_2;
    let out = width + 1.0;
    for (r, (cx, cy), from, (a, b, c, d), corner) in [
        (
            tl,
            (x0 + tl, y0 + tl),
            -2.0 * quarter,
            (x0 - out, y0 - out, left, top),
            0,
        ),
        (
            tr,
            (x1 - tr, y0 + tr),
            -quarter,
            (right, y0 - out, x1 + out, top_r),
            1,
        ),
        (
            br,
            (x1 - br, y1 - br),
            0.0,
            (right_b, bottom_r, x1 + out, y1 + out),
            2,
        ),
        (
            bl,
            (x0 + bl, y1 - bl),
            quarter,
            (x0 - out, bottom, left_b, y1 + out),
            3,
        ),
    ] {
        let square = Rect::new(
            a + nudge,
            b + nudge,
            c - a - 2.0 * nudge,
            d - b - 2.0 * nudge,
        );
        let square = clip.intersect(square);
        if r >= width {
            let arc = Stroke::Arc(cx, cy, r - width / 2.0, from, from + quarter);
            frame.stroke(&[arc], width, color, square);
        } else {
            let mut radii = [0.0; 4];
            radii[corner] = r;
            frame.rect_clipped(rect, radii, color, square);
        }
    }
}

/// Replays `cmd` offset by the canvas origin.
/// Returns the selection's x spans in a line, at most [`SPANS`]; the rest are not drawn.
pub(crate) fn spans(
    frame: &mut Frame<'_>,
    face: Font,
    s: &str,
    dir: Direction,
    range: std::ops::Range<usize>,
) -> ([(f32, f32); SPANS], usize) {
    let mut bands = [(0.0, 0.0); SPANS];
    let mut n = 0;
    frame.selection_spans(face, s, dir, range, |x1, x2| {
        if n < SPANS {
            bands[n] = (x1, x2);
            n += 1;
        }
    });
    (bands, n)
}

/// More direction changes in one line are very rare.
pub(crate) const SPANS: usize = 16;

/// Returns the baseline of text in a line box `line` tall that starts at `top`, on a physical
/// pixel; see [`baseline_in`].
///
/// A whole logical pixel would be sharp too, but on a dense screen it moves the text up or down
/// by half a pixel depending on where the box happens to start, and off the icon beside it.
pub(crate) fn baseline_of(
    frame: &Frame<'_>,
    top: f32,
    m: &guirs_render::Metrics,
    line: f32,
) -> f32 {
    let scale = frame.scale();
    round_half_up((top + baseline_in(m, line)) * scale) / scale
}

/// Rounds a position in physical pixels half up, as the renderer does: halves rounded away from
/// zero would put content one pixel off after it scrolls across the window's top or left edge.
pub(crate) fn round_half_up(v: f32) -> f32 {
    let floor = v.floor();
    if v - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// Physical pixel edges `(x0, y0, x1, y1)`.
pub(crate) type Pixels = (i32, i32, i32, i32);

/// The thickness of a line `width` logical pixels thick at `scale`, in logical pixels: whole
/// physical pixels, so that lines of one width look alike wherever they are. At least one, and
/// else rounded down, as borders are on the web.
pub(crate) fn line_width(width: f32, scale: f32) -> f32 {
    if width > 0.0 {
        (width * scale + 0.001).floor().max(1.0) / scale
    } else {
        width
    }
}

/// A line as thick as the shorter side of `rect`, on whole physical pixels at `scale`.
/// Where a box in `rect` is drawn: one with a border on whole physical pixels, so that its border
/// is as thick on every side. Layout and input keep `rect`.
pub(crate) fn boxed(style: &Style, rect: Rect, scale: f32) -> Rect {
    match style.border {
        Some(_) => snap(rect, scale),
        None => rect,
    }
}

/// `rect` on the physical pixels it fills at `scale`.
pub(crate) fn snap(rect: Rect, scale: f32) -> Rect {
    let (x0, y0, x1, y1) = pixels(rect, scale);
    let logical = |v: i32| v as f32 / scale;
    Rect::new(logical(x0), logical(y0), logical(x1 - x0), logical(y1 - y0))
}

/// The physical pixels `rect` fills, each edge rounded as the renderer rounds them.
pub(crate) fn pixels(rect: Rect, scale: f32) -> Pixels {
    let edge = |v: f32| round_half_up(v * scale) as i32;
    (
        edge(rect.x),
        edge(rect.y),
        edge(rect.right()),
        edge(rect.bottom()),
    )
}

/// The physical pixels a clip `rect` keeps: those it covers even in part, as the renderer clips.
pub(crate) fn clip_pixels(rect: Rect, scale: f32) -> Pixels {
    if rect.w <= 0.0 || rect.h <= 0.0 {
        return (0, 0, 0, 0);
    }
    let (x0, y0) = ((rect.x * scale).floor(), (rect.y * scale).floor());
    let (x1, y1) = (
        (rect.right() * scale).ceil(),
        (rect.bottom() * scale).ceil(),
    );
    (x0 as i32, y0 as i32, x1 as i32, y1 as i32)
}

/// Returns where the baseline lies in a line box `line` tall, from its top: where the capital
/// letters are in the middle of the box.
///
/// The middle of ascent and descent is not the middle of what is seen: fonts leave more room
/// above capitals than below the baseline, each by its own amount, so text would sit low and
/// beside an icon or a checkbox look off by a pixel. Han characters land in the middle too.
pub(crate) fn baseline_in(m: &guirs_render::Metrics, line: f32) -> f32 {
    match m.cap_height > 0.0 {
        true => (line + m.cap_height) / 2.0,
        false => (line - m.ascent - m.descent) / 2.0 + m.ascent,
    }
}
