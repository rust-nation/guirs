//! Measures where a frame's time goes, drawing offscreen: no window, no GPU.
//!
//! Run with `cargo run --release --example profile`. It reports the cost of a frame as the
//! content grows, so that layout, text shaping and pixel blitting can be told apart:
//!
//! - an empty frame, which is layout and walking the tree alone;
//! - many rows of text, which adds shaping and glyph blending;
//! - many rounded rectangles and shadows, which adds vector fill;
//! - a large flat fill, which is memory bandwidth.
//!
//! Each case is measured twice: once drawing every frame, and once drawing a frame that repeats
//! unchanged, which the renderer skips. The gap between the two is what the damage tracking saves.

use std::time::{Duration, Instant};

use guirs::{App, Color, Offscreen, Rect, Sizing, Theme, Ui};

/// Logical size of the target, chosen so a full redraw is well over a frame at 60 Hz.
const WIDTH: f32 = 1200.0;
const HEIGHT: f32 = 800.0;
const SCALE: f32 = 2.0;

/// Frames drawn per case. Enough to hide the first frame's font loading and allocation.
const FRAMES: usize = 300;

/// Frames skipped before measuring, so warm-up is not counted.
const WARMUP: usize = 30;

/// How many rows of text each text case draws.
const TEXT_ROWS: usize = 400;

/// How many cards each vector case draws.
const CARDS: usize = 300;

/// How many bars each canvas case draws.
const BARS: usize = 400;

/// A body of `rows` lines of text, wrapped in cards.
struct Rows {
    rows: usize,
    tick: u32,
}

impl App for Rows {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().w_fill().px(12).children(|ui| {
            for i in 0..self.rows {
                // A long sentence, so that each row is laid out and shaped, not just placed.
                ui.text(format_args!(
                    "Row {i}: the quick brown fox jumps over the lazy dog, again and again."
                ));
            }
        });
        // Changes the text of the first row, so the frame is always damaged.
        if self.tick.is_multiple_of(2) {
            ui.text(format_args!("tick {}", self.tick));
        }
        self.tick += 1;
    }
}

/// A body of `rows` identical rows, to measure the cost of drawing an unchanged frame.
struct SameRows {
    rows: usize,
}

impl App for SameRows {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().w_fill().px(12).children(|ui| {
            for _ in 0..self.rows {
                ui.text("The quick brown fox jumps over the lazy dog, again and again.");
            }
        });
    }
}

/// A grid of rounded cards with shadows, to measure vector fill and blur.
struct Cards {
    cards: usize,
}

impl App for Cards {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let columns = 6;
        ui.column().w_fill().gap(12).children(|ui| {
            for i in 0..self.cards {
                if i % columns == 0 {
                    ui.row().gap(12);
                }
                ui.column().w(180.0).p(12).rounded_md().shadow_md().children(|ui| {
                    ui.text(format_args!("Card {i}"));
                    ui.text("A line of body text.");
                });
            }
        });
    }
}

/// A canvas drawing `bars` rounded bars, to measure fill rate.
struct Bars {
    bars: usize,
}

impl App for Bars {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.canvas(Sizing::FILL, Sizing::FILL).paint(|p| {
            let (w, h) = p.size();
            p.rect(Rect::new(0.0, 0.0, w, h), Color::hex(0x101418));
            let bar = w / self.bars as f32;
            for i in 0..self.bars {
                let height = h * (0.2 + 0.6 * (i as f32 / self.bars as f32));
                p.rounded(
                    Rect::new(i as f32 * bar + 2.0, h - height, bar - 4.0, height),
                    3.0,
                    Color::hex(0x2563eb),
                );
            }
        });
    }
}

/// Nothing at all: the cost of the frame machinery and one repaint request.
struct Empty;

impl App for Empty {
    fn ui(&mut self, _ui: &mut Ui<'_>) {}
}

/// Times `frames` frames of an app built by `build`, returning the median frame time.
///
/// Every frame is invalidated first. Without that the renderer declares no damage and returns at
/// once, so the same content would be measured as free rather than as drawn. `whole` asks for the
/// whole frame to be redrawn; off, only what the app declares.
fn measure<A>(width: f32, height: f32, scale: f32, whole: bool, build: impl Fn() -> A) -> Duration
where
    A: App,
{
    let mut target = Offscreen::new(width, height, scale).unwrap();
    let mut ctx = guirs::Context::new(Theme::light());
    let mut app = build();

    for _ in 0..WARMUP {
        if whole {
            target.invalidate();
        }
        ctx.frame(&mut target, &mut app);
    }

    let mut times = Vec::with_capacity(FRAMES);
    for _ in 0..FRAMES {
        if whole {
            target.invalidate();
        }
        let start = Instant::now();
        ctx.frame(&mut target, &mut app);
        times.push(start.elapsed());
    }
    times.sort_unstable();
    times[times.len() / 2]
}

/// Runs one case: draws every frame, then draws an unchanged frame and reports what it skipped.
fn report<A>(name: &str, width: f32, height: f32, build: impl Fn() -> A)
where
    A: App,
{
    let every = measure(width, height, SCALE, true, &build);

    // The same app, but a frame that does not change: the renderer may skip drawing it.
    let mut target = Offscreen::new(width, height, SCALE).unwrap();
    let mut ctx = guirs::Context::new(Theme::light());
    let mut app = build();
    for _ in 0..WARMUP {
        ctx.frame(&mut target, &mut app);
    }
    let start = Instant::now();
    let output = ctx.frame(&mut target, &mut app);
    let unchanged = start.elapsed();

    println!(
        "{name:<24} {:>9.3} ms/frame   unchanged frame {:>9.3} ms  damaged {:>8.0} px²  drawn {}",
        every.as_secs_f64() * 1e3,
        unchanged.as_secs_f64() * 1e3,
        output.damaged,
        output.drawn,
    );
}

fn main() {
    println!(
        "guirs CPU renderer — {WIDTH}×{HEIGHT} logical pixels at scale {SCALE} ({px}×{py} \
         physical), median of {FRAMES} frames\n",
        px = (WIDTH * SCALE) as u32,
        py = (HEIGHT * SCALE) as u32,
    );

    report("empty", WIDTH, HEIGHT, || Empty);
    report(&format!("{TEXT_ROWS} rows of text"), WIDTH, HEIGHT, || {
        Rows {
            rows: TEXT_ROWS,
            tick: 0,
        }
    });
    report(
        &format!("{TEXT_ROWS} identical rows"),
        WIDTH,
        HEIGHT,
        || SameRows { rows: TEXT_ROWS },
    );
    report(&format!("{CARDS} cards, shadowed"), WIDTH, HEIGHT, || {
        Cards { cards: CARDS }
    });
    report(&format!("{BARS} rounded bars"), WIDTH, HEIGHT, || Bars {
        bars: BARS,
    });

    // A single thread, to see what parallel drawing buys on the heaviest case.
    println!("\nSingle-threaded, same cases:");
    single_threaded(&format!("  {TEXT_ROWS} rows of text"), || Rows {
        rows: TEXT_ROWS,
        tick: 0,
    });
    single_threaded(&format!("  {BARS} rounded bars"), || Bars { bars: BARS });
}

/// Measures with drawing limited to one thread, for comparison with the default.
fn single_threaded<A>(name: &str, build: impl Fn() -> A)
where
    A: App,
{
    let mut target = Offscreen::new(WIDTH, HEIGHT, SCALE).unwrap().with_threads(1);
    let mut ctx = guirs::Context::new(Theme::light());
    let mut app = build();
    for _ in 0..WARMUP {
        ctx.frame(&mut target, &mut app);
    }
    let mut times = Vec::with_capacity(FRAMES);
    for _ in 0..FRAMES {
        target.invalidate();
        let start = Instant::now();
        ctx.frame(&mut target, &mut app);
        times.push(start.elapsed());
    }
    times.sort_unstable();
    println!(
        "{name} {:>9.3} ms/frame",
        times[times.len() / 2].as_secs_f64() * 1e3
    );
}
