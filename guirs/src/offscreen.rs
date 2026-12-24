//! Drawing into memory without a window.

use guirs_render::{Color, FontSet, Renderer, Snapshot};

use crate::app::Error;

fenced! {
    "An in-memory target of `width` × `height` logical pixels at `scale`.\n\nDraw with [`Context::frame`](crate::Context::frame), read with [`Offscreen::snapshot`]."; "use guirs::{Context, Offscreen, Theme};\n\n# fn main() -> Result<(), guirs::Error> {\n# struct Hello;\n# impl guirs::App for Hello {\n#     fn ui(&mut self, ui: &mut guirs::Ui<'_>) {\n#         ui.text(\"Hello\");\n#     }\n# }\n# let mut app = Hello;\nlet mut target = Offscreen::new(200.0, 100.0, 2.0)?;\nlet mut ctx = Context::new(Theme::dark());\nctx.frame(&mut target, &mut app);\n\nlet snapshot = target.snapshot();\nassert_eq!((snapshot.width, snapshot.height), (400, 200));\nassert_eq!(snapshot.pixels.len(), 400 * 200);\n# Ok(())\n# }";
    pub struct Offscreen {
        pub(crate) renderer: Renderer,
    }
}

impl Offscreen {
    fenced! {
        "Creates a target using the platform's default fonts.\n\n# Errors\n\nReturns an error when no usable font can be found."; "use guirs::Offscreen;\n\n# fn main() -> Result<(), guirs::Error> {\nlet target = Offscreen::new(320.0, 240.0, 2.0)?;\n// The size is converted to physical pixels by the scale factor.\nassert_eq!(target.snapshot().width, 640);\n# Ok(())\n# }";
        pub fn new(width: f32, height: f32, scale: f32) -> Result<Offscreen, Error> {
            let renderer = Renderer::offscreen(width, height, scale, Color::hex(0xffffff));
            renderer
                .map(|renderer| Offscreen { renderer })
                .map_err(|e| Error(e.to_string()))
        }
    }

    fenced! {
        "Like [`Self::new`], drawing with `fonts`, as the app's own embedded with\n[`FontSpec::Bytes`](crate::FontSpec::Bytes); the platform's serve the characters they lack.\nA browser has no fonts of its own, so a target there is created this way. To change the\nfonts later, replace the target: the interface's state stays in its\n[`Context`](crate::Context).\n\n# Errors\n\nReturns an error when no usable font can be found."; "use guirs::{FontSet, FontSpec, Offscreen};\n\n# fn main() -> Result<(), guirs::Error> {\nlet mut fonts = FontSet::default();\nfonts.ui = vec![FontSpec::Name(\"Georgia\".into())];\nlet target = Offscreen::with_fonts(320.0, 240.0, 2.0, &fonts)?;\n# Ok(())\n# }";
        pub fn with_fonts(
            width: f32,
            height: f32,
            scale: f32,
            fonts: &FontSet,
        ) -> Result<Offscreen, Error> {
            let background = Color::hex(0xffffff);
            let renderer = Renderer::offscreen_with(width, height, scale, background, fonts);
            renderer
                .map(|renderer| Offscreen { renderer })
                .map_err(|e| Error(e.to_string()))
        }
    }

    fenced! {
        "Creates a target that keeps per-pixel alpha, for a host that composites the pixels itself,\nsuch as a texture over a game scene. It draws no window background, so what the interface\nleaves empty stays transparent.\n\n[`Offscreen::snapshot`] returns pixels premultiplied by their alpha in sRGB-encoded space,\nwhere GUIRS blends; a host that blends in linear space converts them first. Text is drawn\nfor the theme's background, as in a window. Canvases keep alpha, so a frame is drawn once,\nin the areas it changes. A frame that paints what the last one did is not drawn again: its\n[`damaged`](crate::FrameOutput::damaged) area is 0, and\n[`App::paint`](crate::App::paint) does not run.\n\n# Errors\n\nReturns an error when no usable font can be found."; "use guirs::{Context, Offscreen, Theme};\n\n# fn main() -> Result<(), guirs::Error> {\n# struct Hello;\n# impl guirs::App for Hello {\n#     fn ui(&mut self, ui: &mut guirs::Ui<'_>) {\n#         ui.button(\"Hello\");\n#     }\n# }\n# let mut app = Hello;\nlet mut target = Offscreen::new_transparent(200.0, 100.0, 1.0)?;\nlet mut ctx = Context::new(Theme::light());\nctx.frame(&mut target, &mut app);\n\n// The corner is empty and clear; the button is opaque.\nlet snapshot = target.snapshot();\nassert_eq!(snapshot.pixels[0] >> 24, 0);\nassert!(snapshot.pixels.iter().any(|pixel| pixel >> 24 == 0xff));\n// Nothing changed, so the next frame is not drawn again.\nassert_eq!(ctx.frame(&mut target, &mut app).damaged, 0.0);\n# Ok(())\n# }";
        pub fn new_transparent(width: f32, height: f32, scale: f32) -> Result<Offscreen, Error> {
            Offscreen::new(width, height, scale).map(|target| target.transparent(true))
        }
    }

    fenced! {
        "Sets whether the target keeps per-pixel alpha, as one from [`Self::new_transparent`] does,\nfor one [with fonts of its own](Self::with_fonts)."; "use guirs::{FontSet, Offscreen};\n\n# fn main() -> Result<(), guirs::Error> {\nlet fonts = FontSet::default();\nlet target = Offscreen::with_fonts(320.0, 240.0, 1.0, &fonts)?.transparent(true);\n# Ok(())\n# }";
        #[must_use]
        pub fn transparent(mut self, transparent: bool) -> Offscreen {
            self.renderer.set_transparent(transparent);
            self
        }
    }

    fenced! {
        "Returns the most recently completed frame."; "# struct Hello;\n# impl guirs::App for Hello {\n#     fn ui(&mut self, ui: &mut guirs::Ui<'_>) {\n#         ui.button(\"Hello\");\n#     }\n# }\n# fn main() -> Result<(), guirs::Error> {\n# let mut target = guirs::Offscreen::new(200.0, 100.0, 1.0)?;\n# let mut ctx = guirs::Context::new(guirs::Theme::light());\n# let mut app = Hello;\n# ctx.frame(&mut target, &mut app);\nlet snapshot = target.snapshot();\nassert_eq!((snapshot.width, snapshot.height), (200, 100));\n// Each pixel is 0xAARRGGBB; the top-left corner is the white background.\nassert_eq!(snapshot.pixels[0] & 0x00ff_ffff, 0xffffff);\n# Ok(())\n# }";
        pub fn snapshot(&self) -> &Snapshot {
            static EMPTY: Snapshot = Snapshot {
                pixels: Vec::new(),
                width: 0,
                height: 0,
            };
            self.renderer.snapshot().unwrap_or(&EMPTY)
        }
    }

    fenced! {
        "Redraws all of the next frame."; "# struct Hello;\n# impl guirs::App for Hello {\n#     fn ui(&mut self, ui: &mut guirs::Ui<'_>) {\n#         ui.button(\"Hello\");\n#     }\n# }\n# fn main() -> Result<(), guirs::Error> {\n# let mut target = guirs::Offscreen::new(200.0, 100.0, 1.0)?;\n# let mut ctx = guirs::Context::new(guirs::Theme::light());\n# let mut app = Hello;\n# ctx.frame(&mut target, &mut app);\ntarget.invalidate();\nlet output = ctx.frame(&mut target, &mut app);\nassert!(output.drawn);\n# Ok(())\n# }";
        pub fn invalidate(&mut self) {
            self.renderer.invalidate();
        }
    }

    /// Hints glyphs or not, whatever the platform's default (off on macOS, on elsewhere).
    #[doc(hidden)]
    #[must_use]
    pub fn with_hinting(self, hinting: bool) -> Offscreen {
        self.rebuilt(|renderer| renderer.with_hinting(hinting))
    }

    /// Limits drawing threads: 1 disables parallel drawing, 0 (default) decides by redrawn area.
    #[doc(hidden)]
    #[must_use]
    pub fn with_threads(self, threads: usize) -> Offscreen {
        self.rebuilt(|renderer| renderer.with_threads(threads))
    }

    /// Cycles through `buffers` images, like a window's buffers, to test partial redraws.
    #[doc(hidden)]
    #[must_use]
    pub fn with_buffers(self, buffers: usize) -> Offscreen {
        self.rebuilt(|renderer| renderer.with_buffers(buffers))
    }

    /// The same target drawn by `renderer`, which draws anew.
    fn rebuilt(self, renderer: impl FnOnce(Renderer) -> Renderer) -> Offscreen {
        let transparent = self.renderer.is_transparent();
        let mut renderer = renderer(self.renderer);
        renderer.set_transparent(transparent);
        Offscreen { renderer }
    }
}

#[cfg(test)]
mod tests {
    use super::Offscreen;
    use crate::{App, Context, TextAntialias, Theme, Ui};

    struct Card;

    impl App for Card {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().p(24).children(|ui| {
                let card = ui.column().p(12).rounded_md().shadow_md().bg_surface();
                card.children(|ui| {
                    ui.text("Overlay");
                });
            });
        }
    }

    #[test]
    fn a_context_draws_a_new_target_as_it_drew_the_first() {
        let mut ctx = Context::new(Theme::dark());
        let mut draw = || {
            let mut target = Offscreen::new(160.0, 100.0, 1.0).unwrap();
            ctx.frame(&mut target, &mut Card);
            target.snapshot().pixels.clone()
        };
        let first = draw();
        assert_eq!(draw(), first);
    }

    #[test]
    fn a_transparent_frame_over_the_background_is_the_opaque_frame() {
        let theme = Theme::dark();
        let mut opaque = Offscreen::new(160.0, 100.0, 2.0).unwrap();
        Context::new(theme).frame(&mut opaque, &mut Card);
        let mut target = Offscreen::new_transparent(160.0, 100.0, 2.0).unwrap();
        let mut ctx = Context::new(theme);
        ctx.frame(&mut target, &mut Card);

        let (drawn, kept) = (opaque.snapshot(), target.snapshot());
        assert_eq!(kept.pixels[0] >> 24, 0, "empty pixels are clear");
        let background = drawn.pixels[0];
        let matches = |kept: u32, drawn: u32| {
            let alpha = kept >> 24;
            [16, 8, 0].into_iter().all(|shift| {
                let [c, b, d] = [kept, background, drawn].map(|p| (p >> shift) & 0xff);
                (c + ((255 - alpha) * b + 127) / 255).abs_diff(d) <= 1
            })
        };
        assert!(kept.pixels.iter().zip(&drawn.pixels).all(|(&k, &d)| matches(k, d)));

        assert_eq!(ctx.frame(&mut target, &mut Card).damaged, 0.0);
        ctx.set_text_antialias(TextAntialias::System);
        assert!(ctx.frame(&mut target, &mut Card).damaged > 0.0);
        target.invalidate();
        assert!(ctx.frame(&mut target, &mut Card).damaged > 0.0);
    }
}
