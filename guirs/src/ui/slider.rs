use std::ops::RangeInclusive;

use guirs_render::{Color, Rect};

use super::{Canvas, Element, Kind, Num, Painter, Response, Ui, Widget};
use crate::element::Content;
use crate::input::{Key, KeySet};
use crate::style::{Length, Sizing, Style};

const THUMB: f32 = 16.0;
/// Thickness of slider tracks and progress bars.
const TRACK: f32 = 6.0;
/// The share of a progress bar that moves along it while the length of the work is unknown.
const SWEEP: f32 = 0.4;
/// The seconds that part takes to cross the bar.
const SWEEP_SECONDS: f32 = 1.5;
/// The keys a focused thumb claims; see [`nudged`].
const KEYS: KeySet = KeySet::of(&[
    Key::Left,
    Key::Right,
    Key::Up,
    Key::Down,
    Key::Home,
    Key::End,
]);

documented! {
    "A slider, declared with [`Ui::slider`]."; "# let mut volume = 50_u8;"; "ui.slider(&mut volume, 0..=100).step(5).w(200);";
    #[derive(Debug)]
    pub struct Slider<'v, N> {
        value: &'v mut N,
        range: RangeInclusive<N>,
        /// Greater than 0.
        step: Option<N>,
        width: Sizing,
        height: f32,
    }
}

impl<'a> Ui<'a> {
    documented! {
        "A slider setting `value` within `range`.\n\nWhile focused, arrows change the value by the step, and Home and End go to the ends. Without\na step, integers move by 1 and other values by 1% of the range. The width fills by default.\n\nOnly user changes are written. A reversed range such as `10..=0` means `0..=10`."; "# let mut volume = 0.5_f32;"; "if ui.slider(&mut volume, 0.0..=1.0).changed() {\n    // Apply the volume.\n}";
        pub fn slider<'u, N: Num>(
            &'u mut self,
            value: &'u mut N,
            range: RangeInclusive<N>,
        ) -> Element<'u, 'a, Slider<'u, N>> {
            let slider = Slider {
                value,
                range,
                step: None,
                width: Sizing::FILL,
                height: THUMB,
            };
            Element::new(self, slider)
        }
    }

    /// A progress bar filled to `fraction` (0–1), taking the remaining width by default. It eases
    /// to a new value, and a press on it goes to what it is in, such as a clickable row.
    ///
    /// `None` is for work whose length is not known yet, such as a download before its size
    /// arrives: a part of the bar moves along it, redrawing continuously, until there is a
    /// fraction to fill it to.
    ///
    /// # Examples
    ///
    /// ```
    /// # let (done, total) = (3, 8);
    /// # guirs::doctest::show(move |ui| {
    /// ui.progress(done as f64 / total as f64);
    /// # });
    /// ```
    ///
    /// ```
    /// # let (received, size) = (512.0, None::<f64>);
    /// # guirs::doctest::show(move |ui| {
    /// ui.progress(size.map(|size| received / size));
    /// # });
    /// ```
    pub fn progress(&mut self, fraction: impl Into<Option<f64>>) -> Element<'_, 'a, Progress> {
        let fraction = fraction.into().map(|fraction| match fraction.is_nan() {
            true => 0.0,
            false => fraction.clamp(0.0, 1.0),
        });
        let progress = Progress {
            fraction,
            width: Sizing::FILL,
        };
        Element::new(self, progress)
    }
}

impl<N: Num> Element<'_, '_, Slider<'_, N>> {
    self_method! { (self); doc "Snaps to multiples of `step` from the range's start. Both endpoints are reachable."; setup "# let mut size = 14.0_f64;"; ex "ui.slider(&mut size, 10.0..=24.0).step(1.0);";
        step(step: N) {
            self.with(|s| s.step = (step > N::from_f64(0.0)).then_some(step))
        }
    }

    self_method! { (self); doc "The width; a plain length is a fixed width."; setup "# let mut level = 3_u32;"; ex "ui.slider(&mut level, 1..=5).w(160);";
        w(width: impl Into<Sizing>) {
            let width = width.into();
            self.with(|s| s.width = width)
        }
    }

    self_method! { (self); doc "Takes the remaining width (the default)."; ex "ui.row().w_fill().gap(8).children(|ui| {\n    ui.text(\"Name\");\n    ui.slider(&mut 0.5_f32, 0.0..=1.0).w_fill();\n});";
        w_fill() {
            self.w(Sizing::FILL)
        }
    }

    self_method! { (self); doc "Sets the minimum layout and pointer-target height in logical pixels. The track and thumb\nstay centered without growing. Heights below the thumb diameter (16), or non-finite\nheights, use the default height."; setup "# let mut volume = 50_u8;"; ex "ui.slider(&mut volume, 0..=100).min_h(40);";
        min_h(height: impl Length) {
            self.with(|slider| slider.height = slider_height(height))
        }
    }
}

documented! {
    "A progress bar, declared with [`Ui::progress`]."; "ui.progress(0.4).w(120).tooltip(\"40%\");";
    #[derive(Debug, Clone, Copy)]
    pub struct Progress {
        /// `None` while the length of the work is unknown.
        fraction: Option<f64>,
        width: Sizing,
    }
}

impl Element<'_, '_, Progress> {
    self_method! { (self); doc "The width; a plain length is a fixed width."; ex "ui.progress(0.25).w(112);";
        w(width: impl Into<Sizing>) {
            let width = width.into();
            self.with(|p| p.width = width)
        }
    }

    self_method! { (self); doc "Takes the remaining width (the default)."; ex "ui.row().w_fill().gap(8).children(|ui| {\n    ui.text(\"Name\");\n    ui.progress(0.5).w_fill();\n});";
        w_fill() {
            self.w(Sizing::FILL)
        }
    }
}

impl Widget for Progress {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let fraction = self.fraction;
        let filled = (ui.ctx).animate(ui.peek_id(Kind::Canvas), 0, fraction.unwrap_or(0.0) as f32);
        let (start, end) = match fraction {
            Some(_) => (0.0, filled),
            None => {
                let elapsed = (ui.ctx.now()).saturating_duration_since(ui.ctx.epoch).as_secs_f32();
                let start = (elapsed / SWEEP_SECONDS).fract() * (1.0 + SWEEP) - SWEEP;
                ui.ctx.repaint = true;
                (start.max(0.0), (start + SWEEP).min(1.0))
            }
        };
        let response = ui.canvas(self.width, TRACK).decoration().paint(|p| {
            let (w, h) = p.size();
            let theme = *p.theme();
            p.rounded(Rect::new(0.0, 0.0, w, h), h / 2.0, theme.muted);
            if end > start {
                let fill = (w * (end - start)).max(h);
                let bar = Rect::new((w * start).min(w - fill).max(0.0), 0.0, fill, h);
                p.rounded(bar, h / 2.0, theme.accent);
            }
        });
        if let Some(&(id, node)) = ui.ctx.widgets.last() {
            let access = ui.describe(id, node, accesskit::Role::ProgressIndicator);
            access.numeric = fraction.map(|fraction| (fraction, 0.0, 1.0, None));
        }
        response
    }
}

impl<N: Num> Widget for Slider<'_, N> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let Slider {
            value: target,
            range,
            step,
            width,
            height,
        } = self;
        let disabled = ui.disabled;
        let (lo, hi) = N::bounds(&range);
        let step = step.or_else(|| N::INTEGER.then(|| N::from_f64(1.0)));
        let start = lo.to_f64();
        let previous = *target;
        let mut value = previous;
        let id = ui.peek_id(Kind::Canvas);
        let before = ui.respond(id);
        let (focused, ring) = ui.take_focus(id, KEYS);
        if !disabled {
            ui.grab(&before);
        }
        if !disabled
            && let Some((_, text)) = ui.ctx.access_value.take_if(|(to, _)| *to == id)
            && let Ok(parsed) = text.trim().parse::<f64>()
            && parsed.is_finite()
        {
            let span = hi.to_f64() - lo.to_f64();
            if span > 0.0 {
                let at = ((parsed - lo.to_f64()) / span).clamp(0.0, 1.0);
                value = N::interpolate(lo, hi, at, step);
            } else {
                value = lo;
            }
        }
        if focused {
            value = nudged(ui, value, (lo, hi), step);
        }
        if before.pressed
            && let Some((x, _)) = ui.ctx.input.pointer
        {
            value = value_at(x, before.last_rect, (lo, hi), step);
        }
        let t = fraction_of(value, lo, hi);
        let hover = ui.ctx.fade(id, 0, before.hovered || before.pressed, 1.0);
        let mut response = slider_canvas(ui, width, height).paint(|p| {
            let (track, accent) = slider_track(p, disabled);
            let x = thumb_x(t, track.w);
            p.rounded(Rect { w: x, ..track }, TRACK / 2.0, accent);
            thumb(p, x, accent, ring, hover);
        });
        if let Some(&(_, node)) = ui.ctx.widgets.last() {
            ui.focus_order(id, node);
            let access = ui.describe(id, node, accesskit::Role::Slider);
            let numeric = (value.to_f64(), start, hi.to_f64(), step.map(Num::to_f64));
            access.numeric = Some(numeric);
            access.disabled = disabled;
        }
        response.changed = !value.same(previous);
        if response.changed {
            *target = value;
        }
        response
    }
}

documented! {
    "A two-thumb slider, declared with [`Ui::range_slider`]."; "# let (mut low, mut high) = (20_u32, 80_u32);"; "ui.range_slider(&mut low, &mut high, 0..=100).step(5).w(240);";
    #[derive(Debug)]
    pub struct RangeSlider<'v, N> {
        low: &'v mut N,
        high: &'v mut N,
        range: RangeInclusive<N>,
        /// Greater than 0.
        step: Option<N>,
        width: Sizing,
        height: f32,
    }
}

impl<'a> Ui<'a> {
    documented! {
        "A two-thumb slider setting `low` and `high` within `range`.\n\n`low` never exceeds `high`. A track press moves the nearer thumb. Thumbs focus separately,\nuse the keys of [`Ui::slider`] and stop at each other. The width fills by default.\n\nThe values are written only when the user changes them."; "# let (mut min_price, mut max_price) = (100.0_f64, 400.0_f64);"; "if ui.range_slider(&mut min_price, &mut max_price, 0.0..=1000.0).changed() {\n    // Filter the list again.\n}";
        pub fn range_slider<'u, N: Num>(
            &'u mut self,
            low: &'u mut N,
            high: &'u mut N,
            range: RangeInclusive<N>,
        ) -> Element<'u, 'a, RangeSlider<'u, N>> {
            let slider = RangeSlider {
                low,
                high,
                range,
                step: None,
                width: Sizing::FILL,
                height: THUMB,
            };
            Element::new(self, slider)
        }
    }
}

impl<N: Num> Element<'_, '_, RangeSlider<'_, N>> {
    self_method! { (self); doc "Snaps both values to multiples of `step` from the range's start, with reachable endpoints."; setup "# let (mut from, mut to) = (9_u8, 17_u8);"; ex "ui.range_slider(&mut from, &mut to, 0..=24).step(1);";
        step(step: N) {
            self.with(|s| s.step = (step > N::from_f64(0.0)).then_some(step))
        }
    }

    self_method! { (self); doc "The width; a plain length is a fixed width."; setup "# let (mut from, mut to) = (2_u32, 4_u32);"; ex "ui.range_slider(&mut from, &mut to, 1..=5).w(160);";
        w(width: impl Into<Sizing>) {
            let width = width.into();
            self.with(|s| s.width = width)
        }
    }

    self_method! { (self); doc "Takes the remaining width (the default)."; setup "# let (mut from, mut to) = (0.2_f32, 0.8_f32);"; ex "ui.row().w_fill().gap(8).children(|ui| {\n    ui.text(\"Range\");\n    ui.range_slider(&mut from, &mut to, 0.0..=1.0).w_fill();\n});";
        w_fill() {
            self.w(Sizing::FILL)
        }
    }

    self_method! { (self); doc "Sets the minimum layout and pointer-target height in logical pixels. The track and both\nthumbs stay centered without growing. Heights below the thumb diameter (16), or non-finite\nheights, use the default height."; setup "# let (mut low, mut high) = (20_u8, 80_u8);"; ex "ui.range_slider(&mut low, &mut high, 0..=100).min_h(40);";
        min_h(height: impl Length) {
            self.with(|slider| slider.height = slider_height(height))
        }
    }
}

impl<N: Num> Widget for RangeSlider<'_, N> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.ctx.composite = true;
        let RangeSlider {
            low: low_target,
            high: high_target,
            range,
            step,
            width,
            height,
        } = self;
        let disabled = ui.disabled;
        let (lo, hi) = N::bounds(&range);
        let step = step.or_else(|| N::INTEGER.then(|| N::from_f64(1.0)));
        let previous = match (*low_target, *high_target) {
            (low, high) if low > high => (high, low),
            values => values,
        };
        let (mut low, mut high) = previous;
        let id = ui.peek_id(Kind::Canvas);
        let upper = id.with("high");
        let whole = id.with("whole");
        let before = ui.respond(id);
        let pressing = !disabled && ui.ctx.input.pressed && ui.ctx.hot == Some(id);
        let pointer = ui.ctx.input.pointer.map(|(x, _)| x);
        let rect = before.last_rect;
        if pressing && let Some(x) = pointer {
            let at = position_at(x, rect);
            let (low, high) = (fraction_of(low, lo, hi), fraction_of(high, lo, hi));
            let (to_low, to_high) = ((at - low).abs(), (high - at).abs());
            let grab_high = to_high < to_low || (to_high == to_low && at > high);
            ui.local_mut((id, "grabbed"), || false, |g| *g = grab_high);
        }
        let grab_high = ui.local((id, "grabbed"), || false);
        let (_, ring_low) = ui.take_focus(id, KEYS);
        if pressing && grab_high {
            ui.ctx.focus = Some(upper);
        }
        let (_, ring_high) = ui.take_focus(upper, KEYS);
        if !disabled {
            ui.grab(&before);
        }
        let focus = ui.ctx.focus.filter(|_| !disabled);
        let (on_low, on_high) = (focus == Some(id), focus == Some(upper));
        if on_low {
            low = nudged(ui, low, (lo, high), step);
        }
        if on_high {
            high = nudged(ui, high, (low, hi), step);
        }
        if before.pressed
            && let Some(x) = pointer
        {
            let value = value_at(x, rect, (lo, hi), step);
            if grab_high {
                high = value.clamp_to(low, hi);
            } else {
                low = value.clamp_to(lo, high);
            }
        }
        let (t_low, t_high) = (fraction_of(low, lo, hi), fraction_of(high, lo, hi));
        let held = before.hovered || before.pressed;
        let hover_low = ui.ctx.fade(id, 0, held && !grab_high, 1.0);
        let hover_high = ui.ctx.fade(upper, 0, held && grab_high, 1.0);
        let around = ui.open(Style::column().w(width).h(height), Content::Box);
        let mut response = slider_canvas(ui, width, height).paint(|p| {
            let (track, accent) = slider_track(p, disabled);
            let (x_low, x_high) = (thumb_x(t_low, track.w), thumb_x(t_high, track.w));
            p.rect(Rect::new(x_low, track.y, x_high - x_low, TRACK), accent);
            let mut thumbs = [
                (x_low, ring_low, hover_low),
                (x_high, ring_high, hover_high),
            ];
            if !grab_high {
                thumbs.swap(0, 1);
            }
            for (x, ring, hover) in thumbs {
                thumb(p, x, accent, ring, hover);
            }
        });
        if let Some(&(_, node)) = ui.ctx.widgets.last() {
            ui.focus_order(id, node);
            ui.focus_order(upper, node);
            let step = step.map(Num::to_f64);
            let locale = ui.ctx.locale;
            let ends = [
                (
                    id,
                    locale.minimum,
                    (low.to_f64(), lo.to_f64(), high.to_f64(), step),
                ),
                (
                    upper,
                    locale.maximum,
                    (high.to_f64(), low.to_f64(), hi.to_f64(), step),
                ),
            ];
            for (thumb, name, numeric) in ends {
                let name = ui.push_text(name);
                let access = ui.describe(thumb, node, accesskit::Role::Slider);
                (access.label, access.owner) = (name, Some(whole));
                access.numeric = Some(numeric);
                access.disabled = disabled;
            }
        }
        ui.ctx.tree.close();
        let group = ui.describe(whole, around, accesskit::Role::Group);
        (group.owner, group.disabled) = (Some(id), disabled);
        response.changed = !low.same(previous.0) || !high.same(previous.1);
        if response.changed {
            (*low_target, *high_target) = (low, high);
        }
        response
    }
}

/// The value after key presses. Arrows move by the step, or 1% of the range without one.
fn nudged<N: Num>(ui: &Ui<'_>, mut value: N, (lo, hi): (N, N), step: Option<N>) -> N {
    let span = hi.to_f64() - lo.to_f64();
    for &key in ui.ctx.input.widget_keys() {
        let up = match key {
            Key::Left | Key::Down => false,
            Key::Right | Key::Up => true,
            Key::Home => {
                value = lo;
                continue;
            }
            Key::End => {
                value = hi;
                continue;
            }
            _ => continue,
        };
        value = match step {
            Some(step) => value.offset(step, up),
            None => {
                let delta = if up { span / 100.0 } else { -span / 100.0 };
                N::from_f64(value.to_f64() + delta)
            }
        }
        .clamp_to(lo, hi);
    }
    value
}

/// The value at pointer `x` on the slider `rect`, snapped to the step.
fn value_at<N: Num>(x: f32, rect: Rect, (lo, hi): (N, N), step: Option<N>) -> N {
    let at = position_at(x, rect);
    if at <= 0.0 {
        lo
    } else if at >= 1.0 {
        hi
    } else {
        N::interpolate(lo, hi, f64::from(at), step)
    }
}

fn slider_canvas<'u, 'a>(ui: &'u mut Ui<'a>, width: Sizing, height: f32) -> Canvas<'u, 'a> {
    let disabled = ui.disabled;
    let canvas = ui.canvas(width, height);
    if disabled {
        canvas.pointer_events_none()
    } else {
        canvas
    }
}

fn slider_height(height: impl Length) -> f32 {
    let height = height.px();
    if height.is_finite() {
        height.max(THUMB)
    } else {
        THUMB
    }
}

fn position_at(x: f32, rect: Rect) -> f32 {
    ((x - rect.x - THUMB / 2.0) / (rect.w - THUMB).max(1.0)).clamp(0.0, 1.0)
}

/// The position (0–1) of `value`; 0 for an empty or unbounded range.
fn fraction_of<N: Num>(value: N, lo: N, hi: N) -> f32 {
    let fraction = value.fraction(lo, hi);
    if fraction.is_finite() {
        fraction.clamp(0.0, 1.0) as f32
    } else {
        0.0
    }
}

fn slider_track(p: &mut Painter<'_>, disabled: bool) -> (Rect, Color) {
    let (w, h) = p.size();
    let theme = *p.theme();
    let track = Rect::new(0.0, (h - TRACK) / 2.0, w, TRACK);
    p.rounded(track, TRACK / 2.0, theme.muted);
    let accent = if disabled {
        theme.border_strong
    } else {
        theme.accent
    };
    (track, accent)
}

fn thumb_x(fraction: f32, width: f32) -> f32 {
    fraction * (width - THUMB) + THUMB / 2.0
}

/// A thumb at `x`, its rim thinner as `hover` goes from 0 to 1.
fn thumb(p: &mut Painter<'_>, x: f32, accent: Color, ring: f32, hover: f32) {
    let (_, h) = p.size();
    let theme = *p.theme();
    let thumb = Rect::new(x - THUMB / 2.0, (h - THUMB) / 2.0, THUMB, THUMB);
    if ring > 0.0 {
        let halo = Rect::new(thumb.x - 3.0, thumb.y - 3.0, THUMB + 6.0, THUMB + 6.0);
        p.rounded(halo, halo.w / 2.0, theme.ring.alpha(theme.ring.a * ring));
    }
    p.rounded(thumb, THUMB / 2.0, accent);
    let inner = 3.0 - hover;
    let core = Rect::new(
        thumb.x + inner,
        thumb.y + inner,
        THUMB - 2.0 * inner,
        THUMB - 2.0 * inner,
    );
    p.rounded(core, core.w / 2.0, theme.surface);
}

#[cfg(test)]
mod tests {
    use crate::access::AccessRequest;
    use crate::app::App;
    use crate::context::Context;
    use crate::offscreen::Offscreen;
    use crate::theme::Theme;
    use crate::ui::Ui;

    #[test]
    fn access_set_value_updates_and_clamps_slider() {
        let mut target = Offscreen::new(400.0, 200.0, 1.0).unwrap();
        let mut ctx = Context::new(Theme::light());
        struct Harness(u32);
        impl App for Harness {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                ui.slider(&mut self.0, 0..=100).step(10);
            }
        }
        let mut app = Harness(20);
        ctx.frame(&mut target, &mut app);
        let id = ctx
            .access
            .iter()
            .find(|a| a.role == accesskit::Role::Slider)
            .expect("slider access node")
            .id;
        ctx.access_requests.push_back((id, AccessRequest::SetValue("73".to_owned())));
        ctx.frame(&mut target, &mut app);
        assert_eq!(app.0, 70);

        ctx.access_requests.push_back((id, AccessRequest::SetValue("250".to_owned())));
        ctx.frame(&mut target, &mut app);
        assert_eq!(app.0, 100);
    }
}
