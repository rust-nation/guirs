//! Paragraphs of styled runs: bold, italic, inline code, links and tags in one paragraph.

use std::fmt::Display;
use std::ops::Range;

use accesskit::Role;
use guirs_render::{Color, Font, FontKind, FontWeight};

use super::text::InheritedFont;
use super::{Element, Kind, Response, Tone, Ui, Widget};
use crate::element::Content;
use crate::id::Id;
use crate::input::{CursorIcon, KeySet};
use crate::rich::{Look, Run, RunKind, RunWidths};
use crate::style::{Align, Length, Sizing, Style};
use crate::theme::Theme;
use crate::wrap::{LineBox, Measure};

documented! {
    "A paragraph of runs in different styles, made by [`Ui::rich_text`] and set up through\n[`Element`].\n\nThe runs wrap together as one text, select together and copy as plain text. Links and tags\nreport the key they were given when clicked, also with the middle button."; "let opened = ui\n    .rich_text(|t| {\n        t.text(\"Read the \");\n        t.link(\"release notes\", \"notes\");\n        t.text(\" before you run \");\n        t.code(\"cargo update\");\n        t.text(\".\");\n    })\n    .selectable()\n    .clicked_key();\nif let Some(page) = opened {\n    // Open `page`.\n#   let _ = page;\n}";
    #[derive(Debug)]
    pub struct RichText<K> {
        id: Id,
        text: Range<u32>,
        runs: Range<u32>,
        links: Range<u32>,
        /// The key of the link or tag clicked this frame, until taken by `clicked_key`.
        clicked: Option<K>,
        any_clicked: bool,
        /// The key of the link or tag middle-clicked this frame, until taken.
        middle_clicked: Option<K>,
        any_middle_clicked: bool,
        hovered: bool,
        size: f32,
        color: Color,
        line_height: Option<f32>,
        tabular_nums: bool,
        /// What the containers around give runs that set no font of their own.
        font: InheritedFont,
        align: Align,
        wrap: bool,
        line_clamp: Option<u32>,
        width: Sizing,
        selectable: bool,
    }
}

documented! {
    "Declares the runs of a paragraph, passed to the closure of [`Ui::rich_text`].\n\nRuns follow one another with nothing between them: put spaces in their text."; "ui.rich_text(|t| {\n    t.text(\"Assigned to \");\n    t.tag(\"@ada\", 7);\n    t.text(\", due \");\n    t.bold(\"Friday\");\n});";
    pub struct RichTextUi<'u, 'a, K> {
        ui: &'u mut Ui<'a>,
        id: Id,
        /// The paragraph's first link in `Context::links`.
        links: usize,
        clicked: Option<K>,
        any_clicked: bool,
        middle_clicked: Option<K>,
        any_middle_clicked: bool,
        hovered: bool,
    }
}

impl<K> std::fmt::Debug for RichTextUi<'_, '_, K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RichTextUi").finish_non_exhaustive()
    }
}

documented! {
    "A run of a paragraph, returned by the methods of [`RichTextUi`]; its settings chain and\ncombine."; "ui.rich_text::<()>(|t| {\n    t.bold(\"Note:\").italic();\n    t.text(\" moved from \");\n    t.text(\"Monday\").line_through().muted();\n    t.text(\" to Tuesday.\");\n});";
    pub struct TextRun<'r> {
        run: &'r mut Run,
        muted: Color,
    }
}

impl std::fmt::Debug for TextRun<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextRun").finish_non_exhaustive()
    }
}

impl<'a> Ui<'a> {
    documented! {
        "A paragraph made of runs that each have their own style: bold, italic, inline code,\ncolors, links and tags, declared in order by `build`. It wraps to its container's width\nin the inherited color and size, as [`text`](Ui::text) does.\n\nLinks and tags take a key of any type `K`. They are reached with Tab and activated with\nEnter or Space, like buttons; [`clicked_key`](Element::clicked_key) returns the key of the\none clicked, and [`middle_clicked_key`](Element::middle_clicked_key) that of one clicked\nwith the middle button. A paragraph without them still names `K`, such as\n`rich_text::<()>`.\n\nAll runs share the paragraph's size, so every line is as tall as the others."; "# #[derive(Clone, Copy, PartialEq)]\n# enum Target { Plan, User(u32) }\n# let mut shown = None;"; "let clicked = ui\n    .rich_text(|t| {\n        t.text(\"Assigned to \");\n        t.tag(\"@alice\", Target::User(7));\n        t.text(\". See \");\n        t.link(\"the plan\", Target::Plan);\n        t.text(\" and run \");\n        t.code(\"cargo test\");\n        t.text(\" \");\n        t.bold(\"now\").italic();\n    })\n    .clicked_key();\nif clicked.is_some() {\n    shown = clicked;\n}";
        pub fn rich_text<K>(
            &mut self,
            build: impl FnOnce(&mut RichTextUi<'_, 'a, K>),
        ) -> Element<'_, 'a, RichText<K>> {
            let id = self.next_id(Kind::Text);
            let theme = &self.ctx.theme;
            let size = self.text_size.unwrap_or(theme.font_size);
            let color = self.text_color.unwrap_or(theme.foreground);
            let wrap = !self.single_line;
            let (text, runs) = (self.ctx.strings.len() as u32, self.ctx.runs.len() as u32);
            let links = self.ctx.links.len();
            let mut t = RichTextUi {
                ui: self,
                id,
                links,
                clicked: None,
                any_clicked: false,
                middle_clicked: None,
                any_middle_clicked: false,
                hovered: false,
            };
            build(&mut t);
            let (clicked, any_clicked, hovered) = (t.clicked, t.any_clicked, t.hovered);
            let (middle_clicked, any_middle_clicked) = (t.middle_clicked, t.any_middle_clicked);
            let rich = RichText {
                id,
                text: text..self.ctx.strings.len() as u32,
                runs: runs..self.ctx.runs.len() as u32,
                links: links as u32..self.ctx.links.len() as u32,
                clicked,
                any_clicked,
                middle_clicked,
                any_middle_clicked,
                hovered,
                size,
                color,
                line_height: self.line_height,
                tabular_nums: self.tabular_nums,
                font: self.font,
                align: Align::Start,
                wrap,
                line_clamp: None,
                width: Sizing::Fit,
                selectable: false,
            };
            Element::new(self, rich)
        }
    }
}

impl<K> RichTextUi<'_, '_, K> {
    fn push(&mut self, text: impl Display, kind: RunKind) -> &mut Run {
        let text = self.ui.push_text(text);
        let runs = &mut self.ui.ctx.runs;
        runs.push(Run::new((text.start, text.end), kind));
        let last = runs.len() - 1;
        &mut runs[last]
    }

    fn run(&mut self, text: impl Display, kind: RunKind) -> TextRun<'_> {
        let muted = self.ui.ctx.theme.muted_foreground;
        let run = self.push(text, kind);
        TextRun { run, muted }
    }

    /// A link or tag: it takes focus, and reports `key` when clicked or middle-clicked.
    fn interactive(&mut self, text: impl Display, key: K, kind: RunKind) -> TextRun<'_> {
        let ui = &mut *self.ui;
        let index = ui.ctx.links.len() - self.links;
        let id = self.id.with((Kind::Button as u8, index as u32));
        let response = ui.respond(id);
        let focused = response.focused;
        if response.clicked || ui.activated(focused) {
            self.any_clicked = true;
            self.clicked.get_or_insert(key);
        } else if response.middle_clicked {
            self.any_middle_clicked = true;
            self.middle_clicked.get_or_insert(key);
        }
        self.hovered |= response.hovered;
        let hover = ui.ctx.animate(id, 0, if response.hovered { 1.0 } else { 0.0 });
        let run = ui.ctx.runs.len() as u32;
        ui.ctx.links.push((id, run));
        let muted = ui.ctx.theme.muted_foreground;
        let run = self.push(text, kind);
        (run.hover, run.pressed) = (hover, response.pressed);
        TextRun { run, muted }
    }

    documented! {
        "Text in the paragraph's style.\n\nIt may hold `\\n`, which starts a new line."; "ui.rich_text::<()>(|t| {\n    t.text(format_args!(\"{} new messages\\n\", 3));\n    t.text(\"Last one 2 minutes ago\").muted();\n});";
        pub fn text(&mut self, text: impl Display) -> TextRun<'_> {
            self.run(text, RunKind::Text)
        }
    }

    documented! {
        "Bold text ([`FontWeight::BOLD`])."; "ui.rich_text::<()>(|t| {\n    t.bold(\"Warning:\");\n    t.text(\" this cannot be undone.\");\n});";
        pub fn bold(&mut self, text: impl Display) -> TextRun<'_> {
            self.text(text).font_bold()
        }
    }

    documented! {
        "Italic text."; "ui.rich_text::<()>(|t| {\n    t.text(\"Saved as \");\n    t.italic(\"draft\");\n});";
        pub fn italic(&mut self, text: impl Display) -> TextRun<'_> {
            self.text(text).italic()
        }
    }

    documented! {
        "Inline code: monospaced, on the [`muted`](crate::Theme::muted) background with a little\nroom on each side."; "ui.rich_text::<()>(|t| {\n    t.text(\"Run \");\n    t.code(\"cargo test\");\n    t.text(\" before you push.\");\n});";
        pub fn code(&mut self, text: impl Display) -> TextRun<'_> {
            self.run(text, RunKind::Code)
        }
    }

    documented! {
        "A link in the [`accent`](crate::Theme::accent) color, underlined under the pointer,\nreporting `key` when clicked.\n\nIt may wrap across lines. A screen reader sees it as a link named by its text."; "let clicked = ui\n    .rich_text(|t| {\n        t.text(\"By signing up you accept the \");\n        t.link(\"terms\", \"/terms\");\n        t.text(\" and the \");\n        t.link(\"privacy policy\", \"/privacy\");\n        t.text(\".\");\n    })\n    .clicked_key();\nif let Some(path) = clicked {\n    // Open `path`.\n#   let _ = path;\n}";
        pub fn link(&mut self, text: impl Display, key: K) -> TextRun<'_> {
            self.interactive(text, key, RunKind::Link)
        }
    }

    documented! {
        "A tag, such as a mention or a topic: a pill in the look of a neutral\n[badge](Ui::badge), kept on one line, reporting `key` when clicked.\n\nA screen reader sees it as a link named by its text."; "ui.rich_text(|t| {\n    t.tag(\"#design\", 1);\n    t.text(\" \");\n    t.tag(\"#review\", 2);\n});";
        pub fn tag(&mut self, text: impl Display, key: K) -> TextRun<'_> {
            self.interactive(text, key, RunKind::Tag)
        }
    }
}

impl TextRun<'_> {
    self_method! { (self); doc "The weight of the strokes, as for [text](Ui::text)."; setup ""; ex "ui.rich_text::<()>(|t| {\n    t.text(\"Total \");\n    t.text(\"$120\").font_weight(FontWeight::SEMIBOLD);\n});";
        font_weight(weight: FontWeight) {
            self.run.weight = Some(weight);
            self
        }
    }

    self_method! { (self); doc "Weight 700 ([`FontWeight::BOLD`])."; ex "ui.rich_text(|t| {\n    t.link(\"Docs\", ()).font_bold();\n});";
        font_bold() {
            self.font_weight(FontWeight::BOLD)
        }
    }

    self_method! { (self); doc "Italic."; ex "ui.rich_text::<()>(|t| {\n    t.bold(\"Bold and italic\").italic();\n});";
        italic() {
            self.run.italic = Some(true);
            self
        }
    }

    self_method! { (self); doc "Upright, in place of the italic a container around the paragraph gives."; ex "ui.column().italic().children(|ui| {\n    ui.rich_text::<()>(|t| {\n        t.text(\"Quoted from \");\n        t.bold(\"the handbook\").not_italic();\n    });\n});";
        not_italic() {
            self.run.italic = Some(false);
            self
        }
    }

    self_method! { (self); doc "Monospaced font, without the background of [`code`](RichTextUi::code)."; ex "ui.rich_text::<()>(|t| {\n    t.text(\"Commit \");\n    t.text(\"3f2a9c1\").mono().muted();\n});";
        mono() {
            self.run.mono = true;
            self
        }
    }

    self_method! { (self); doc "The text color, in place of the paragraph's or the kind's own."; ex "let danger = ui.theme().danger;\nui.rich_text::<()>(|t| {\n    t.text(\"Status: \");\n    t.bold(\"failed\").text_color(danger);\n});";
        text_color(color: Color) {
            self.run.color = Some(color);
            self
        }
    }

    self_method! { (self); doc "The secondary text color ([`Theme::muted_foreground`](crate::Theme::muted_foreground))."; ex "ui.rich_text::<()>(|t| {\n    t.text(\"Ada Lovelace \");\n    t.text(\"· 2 min ago\").muted();\n});";
        muted() {
            let muted = self.muted;
            self.text_color(muted)
        }
    }

    self_method! { (self); doc "A line under the text. Links show one under the pointer without it."; ex "ui.rich_text::<()>(|t| {\n    t.text(\"Read the \");\n    t.text(\"whole\").underline();\n    t.text(\" message.\");\n});";
        underline() {
            self.run.underline = true;
            self
        }
    }

    self_method! { (self); doc "A line through the text, as for deleted text."; ex "ui.rich_text::<()>(|t| {\n    t.text(\"Meet on \");\n    t.text(\"Monday\").line_through();\n    t.text(\" Tuesday.\");\n});";
        line_through() {
            self.run.line_through = true;
            self
        }
    }

    self_method! { (self); doc "A background behind the text, such as a highlight; code and tags have their own."; ex "let found = ui.theme().warning.alpha(0.3);\nui.rich_text::<()>(|t| {\n    t.text(\"Matches for \");\n    t.text(\"render\").bg(found);\n    t.text(\" in 3 files.\");\n});";
        bg(color: Color) {
            self.run.background = Some(color);
            self
        }
    }

    self_method! { (self); doc "Whether digits have one width, so that numbers line up in columns and keep their place as\nthey change, as in a timer or a table. Fonts without tabular figures keep their digits.\n`false` keeps the font's own digits, also where the paragraph gives them one width."; ex "ui.rich_text::<()>(|t| {\n    t.text(\"Elapsed \");\n    t.text(\"01:59\").tabular_nums(true);\n});";
        tabular_nums(tabular: bool) {
            self.run.tabular_nums = Some(tabular);
            self
        }
    }
}

impl<K> Element<'_, '_, RichText<K>> {
    self_method! { (self); doc "The font size of every run, in logical pixels."; ex "ui.rich_text::<()>(|t| {\n    t.bold(\"Large\");\n    t.text(\" text\");\n})\n.text_size(20);";
        text_size(size: impl Length) {
            let size = self.ui.ctx.theme.text_size(size);
            self.with(|r| r.size = size)
        }
    }

    self_method! { (self); doc "The theme's small font size."; ex "ui.rich_text::<()>(|t| {\n    t.text(\"PNG and JPG, up to \");\n    t.bold(\"5 MB\");\n})\n.text_sm()\n.muted();";
        text_sm() {
            let small = self.ui.ctx.theme.font_size_sm;
            self.with(|r| r.size = small)
        }
    }

    self_method! { (self); doc "The height of each line in logical pixels, with the glyphs centered in it. One line is\nthis tall, and wrapped text this many times its number of lines."; ex "ui.rich_text::<()>(|t| {\n    t.text(\"Run \");\n    t.code(\"cargo test\");\n    t.text(\" before sending the change.\");\n})\n.line_height(22);";
        line_height(height: impl Length) {
            let height = height.px() * self.ui.ctx.theme.text_scale;
            self.with(|r| r.line_height = Some(height))
        }
    }

    self_method! { (self); doc "Whether the digits of runs without a setting of their own have one width, so that numbers\nline up in columns and keep their place as they change. Fonts without tabular figures\nkeep their digits.\n`false` keeps the font's own digits, also where a container around it gives them one\nwidth."; ex "ui.rich_text::<()>(|t| {\n    t.bold(\"3 \");\n    t.text(\"of 12 uploaded\");\n})\n.tabular_nums(true);";
        tabular_nums(tabular: bool) {
            self.with(|r| r.tabular_nums = tabular)
        }
    }

    self_method! { (self); doc "The color of runs without their own."; ex "let danger = ui.theme().danger;\nui.rich_text::<()>(|t| {\n    t.text(\"Could not reach \");\n    t.code(\"api.example.com\");\n})\n.text_color(danger);";
        text_color(color: Color) {
            self.with(|r| r.color = color)
        }
    }

    self_method! { (self); doc "The secondary text color ([`Theme::muted_foreground`](crate::Theme::muted_foreground)) for\nruns without their own."; ex "ui.rich_text::<()>(|t| {\n    t.text(\"Edited by \");\n    t.bold(\"Ada\");\n})\n.muted();";
        muted() {
            let muted = self.ui.ctx.theme.muted_foreground;
            self.text_color(muted)
        }
    }

    self_method! { (self); doc "The horizontal alignment of each line: start (default), center or end."; setup ""; ex "ui.column().w(240).children(|ui| {\n    ui.rich_text::<()>(|t| {\n        t.bold(\"Centered\");\n        t.text(\" line by line, even when it wraps\");\n    })\n    .w_fill()\n    .text_align(Align::Center);\n});";
        text_align(align: Align) {
            self.with(|r| r.align = align)
        }
    }

    self_method! { (self); doc "Lets the user select across the runs and copy them as plain text.\n\nDragging selects, a double click selects a word and a triple click everything, as in\nselectable [text](Ui::text). A press on a link or tag clicks it instead."; ex "ui.rich_text::<()>(|t| {\n    t.text(\"Order \");\n    t.code(\"20261118-0042\");\n})\n.selectable();";
        selectable() {
            self.with(|r| r.selectable = true)
        }
    }

    self_method! { (self); doc "One line, shortened with an ellipsis when it does not fit."; ex "ui.row().w(160).children(|ui| {\n    ui.rich_text::<()>(|t| {\n        t.bold(\"Ada: \");\n        t.text(\"the build is green again, merging now\");\n    })\n    .truncate();\n});";
        truncate() {
            self.with(|r| r.wrap = false)
        }
    }

    self_method! { (self); doc "Wraps to at most `lines` lines, the last ending with an ellipsis when the paragraph goes on.\nFor one line that may shrink to its ellipsis, use [`truncate`](Self::truncate)."; ex "ui.column().w(200).children(|ui| {\n    ui.rich_text::<()>(|t| {\n        t.bold(\"Ada: \");\n        t.text(\"the build is green again, the flaky test is fixed, and I am merging now\");\n    })\n    .line_clamp(2);\n});";
        line_clamp(lines: u32) {
            self.with(|r| (r.wrap, r.line_clamp) = (true, Some(lines.max(1))))
        }
    }

    self_method! { (self); doc "The width; a plain length is a fixed width."; ex "ui.rich_text::<()>(|t| {\n    t.text(\"Wraps at \");\n    t.bold(\"200\");\n    t.text(\" logical pixels, whatever its container's width.\");\n})\n.w(200);";
        w(width: impl Into<Sizing>) {
            let width = width.into();
            self.with(|r| r.width = width)
        }
    }

    self_method! { (self); doc "Takes the remaining width."; ex "ui.row().w_fill().gap(8).children(|ui| {\n    ui.rich_text::<()>(|t| {\n        t.bold(\"main\");\n        t.text(\" is 3 commits ahead\");\n    })\n    .w_fill();\n    ui.button(\"Pull\");\n});";
        w_fill() {
            self.w(Sizing::FILL)
        }
    }

    documented! {
        "Places the paragraph and returns the key of the link or tag clicked this frame, or\nactivated with Enter or Space.\n\n[`clicked`](Element::clicked) tells only whether one was."; "# let mut page = 0;"; "let clicked = ui\n    .rich_text(|t| {\n        t.text(\"Pages: \");\n        t.link(\"1\", 1);\n        t.text(\", \");\n        t.link(\"2\", 2);\n    })\n    .clicked_key();\nif let Some(clicked) = clicked {\n    page = clicked;\n}";
        pub fn clicked_key(mut self) -> Option<K> {
            let key = self.spec().clicked.take();
            let response = self.response();
            key.filter(|_| response.clicked)
        }
    }

    documented! {
        "Places the paragraph and returns the key of the link or tag clicked with the middle\nbutton this frame, such as one to open in a new tab. A middle click does not take focus.\nA trackpad has no middle button: as browsers do, also open in a new tab on a click while\n[`Input::command`](crate::Input::command) is held, with [`Self::key_with_response`]."; "let opened = ui\n    .rich_text(|t| {\n        t.text(\"See \");\n        t.link(\"the plan\", \"plan.md\");\n    })\n    .middle_clicked_key();\nif let Some(path) = opened {\n    // Open `path` in a new tab.\n#   let _ = path;\n}";
        pub fn middle_clicked_key(mut self) -> Option<K> {
            let key = self.spec().middle_clicked.take();
            let response = self.response();
            key.filter(|_| response.middle_clicked)
        }
    }

    documented! {
        "Places the paragraph and returns the key of the link or tag clicked, activated or\nmiddle-clicked this frame, with the paragraph's response. Its\n[`clicked`](Response::clicked) tells a click or activation, which comes first, from a\n[middle click](Response::middle_clicked)."; "let (key, response) = ui\n    .rich_text(|t| {\n        t.text(\"See \");\n        t.link(\"the plan\", \"plan.md\");\n    })\n    .key_with_response();\nif let Some(path) = key {\n    if response.clicked() {\n        // Open `path` here.\n    } else {\n        // Open `path` in a new tab.\n    }\n#   let _ = path;\n}";
        pub fn key_with_response(mut self) -> (Option<K>, Response) {
            let spec = self.spec();
            let (clicked, middle) = (spec.clicked.take(), spec.middle_clicked.take());
            let response = self.response();
            let middle = middle.filter(|_| response.middle_clicked);
            (clicked.filter(|_| response.clicked).or(middle), response)
        }
    }
}

impl<K> Widget for RichText<K> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let disabled = ui.disabled;
        let mut response = ui.respond(self.id);
        for i in self.links.start as usize..self.links.end as usize {
            let (id, run) = ui.ctx.links[i];
            let (start, end) = ui.ctx.runs[run as usize].text;
            if start < end {
                let (_, ring) = ui.take_focus(id, KeySet::ACTIVATE);
                ui.ctx.runs[run as usize].ring = ring;
            }
        }
        let ctx = &mut *ui.ctx;
        let theme = ctx.theme;
        let runs = self.runs.start as usize..self.runs.end as usize;
        for run in &mut ctx.runs[runs.clone()] {
            if disabled {
                (run.hover, run.pressed, run.ring) = (0.0, false, 0.0);
            }
            run.look = look(run, &theme, self.size, self.color, self.font);
            run.look.font.tabular_nums = run.tabular_nums.unwrap_or(self.tabular_nums);
        }
        let fonts = ui.renderer.font_system();
        let face = Font::ui(self.size);
        let s = &ctx.strings[self.text.start as usize..self.text.end as usize];
        let mut widths = RunWidths {
            fonts,
            runs: &ctx.runs[runs],
            base: self.text.start,
            font: face,
        };
        let m = fonts.metrics(face);
        let metrics = LineBox::new(&m, self.size, self.line_height);
        let (content, min) = if self.wrap {
            let (w, min) = crate::wrap::measure(s, widths);
            (w.ceil(), min.ceil())
        } else {
            let w = widths.width(s, 0..s.len());
            (w.ceil(), fonts.measure(face, crate::wrap::ELLIPSIS))
        };
        let style = Style::default().w(self.width);
        let node = ctx.tree.wrap_leaf(style, (content, metrics.line), min);
        ctx.tree.set_baseline(node, crate::paint::baseline_in(&m, metrics.line));
        ctx.elements.push(Content::Rich {
            text: self.text.clone(),
            font: face,
            color: self.color,
            wrap: self.wrap,
            line_clamp: self.line_clamp,
            runs: self.runs.clone(),
            links: self.links.clone(),
            lines: 0..0,
            pieces: 0..0,
            metrics,
            ellipsis: None,
            align: self.align,
            selection: 0..0,
        });
        if self.selectable {
            ctx.widgets.push((self.id, node));
            ctx.selectables.push((self.id, node));
            if ctx.hot == Some(self.id) || ctx.active == Some(self.id) {
                ctx.cursor = CursorIcon::Text;
            }
        }
        let links = (self.links.start as usize..self.links.end as usize).filter(|&i| {
            let (start, end) = ctx.runs[ctx.links[i].1 as usize].text;
            start < end
        });
        if !disabled {
            for i in links.clone() {
                let (id, _) = ctx.links[i];
                ctx.widgets.push((id, node));
                ctx.focusables.push((id, node));
            }
            if self.hovered {
                ctx.cursor = CursorIcon::Pointer;
            }
        }
        ui.describe(self.id, node, Role::Label).value = self.text;
        for i in self.links.start as usize..self.links.end as usize {
            let (id, run) = ui.ctx.links[i];
            let (start, end) = ui.ctx.runs[run as usize].text;
            if start == end {
                continue;
            }
            let access = ui.describe(id, node, Role::Link);
            (access.label, access.own_rect, access.disabled) = (start..end, true, disabled);
        }
        response.clicked = self.any_clicked && !disabled;
        response.middle_clicked = self.any_middle_clicked && !disabled;
        response.hovered |= self.hovered && !disabled;
        response
    }
}

/// Room on each side of inline code, in logical pixels.
const CODE_PAD: f32 = 4.0;
/// Room on each side of a tag's text.
const TAG_PAD: f32 = 6.0;

/// Returns how `run` is drawn in a paragraph of `size` in `color` whose containers give `inherited`,
/// from its settings, its kind and the theme.
fn look(run: &Run, t: &Theme, size: f32, color: Color, inherited: InheritedFont) -> Look {
    let kind = match run.mono || run.kind == RunKind::Code {
        true => FontKind::Mono,
        false => inherited.kind.unwrap_or(FontKind::Ui),
    };
    let weight = run.weight.or(inherited.weight).unwrap_or_default();
    let mut font = Font::new(kind, size).weight(weight);
    font.italic = run.italic.or(inherited.italic).unwrap_or(false);
    let hover = run.hover;
    let (ink, background, pad, radius) = match run.kind {
        RunKind::Text => (color, None, 0.0, t.radius_sm),
        RunKind::Code => (color, Some(t.muted), CODE_PAD, t.radius_sm),
        RunKind::Link => (t.accent.mix(t.accent_hover, hover), None, 0.0, t.radius_sm),
        RunKind::Tag => {
            let (bg, fg) = Tone::Neutral.colors(t);
            let shade = if run.pressed { 0.1 } else { 0.06 * hover };
            (fg, Some(bg.mix(fg, shade)), TAG_PAD, f32::MAX)
        }
    };
    let underline = match run.kind {
        RunKind::Link => hover,
        _ => 0.0,
    };
    Look {
        font,
        color: run.color.unwrap_or(ink),
        background: run.background.or(background),
        pad,
        radius,
        underline: if run.underline { 1.0 } else { underline },
        line_through: run.line_through,
    }
}

#[cfg(test)]
mod tests;
