use super::{Theme, contrast};
use guirs_render::Color;

#[test]
fn text_reads_on_what_it_is_set_on() {
    let accents = [0x3b82f6, 0x16a34a, 0xf43f5e, 0xfacc15, 0x7c3aed, 0x0891b2];
    let themes = [
        ("light", Theme::light()),
        ("dark", Theme::dark()),
        ("cupcake", Theme::cupcake()),
        ("emerald", Theme::emerald()),
        ("nord", Theme::nord()),
        ("winter", Theme::winter()),
        ("cyberpunk", Theme::cyberpunk()),
        ("dracula", Theme::dracula()),
        ("synthwave", Theme::synthwave()),
        ("coffee", Theme::coffee()),
    ];
    let derived = [Theme::light(), Theme::dark()]
        .into_iter()
        .flat_map(|t| accents.map(|a| ("with_accent", t.with_accent(Color::hex(a)))));
    for (name, theme) in themes.into_iter().chain(derived) {
        let on = |text, behind, what: &str| {
            let ratio = contrast(text, behind);
            assert!(
                ratio >= 4.5,
                "{name} {what} (dark: {}): {ratio:.2}",
                theme.is_dark()
            );
        };
        for behind in [theme.background, theme.surface, theme.muted] {
            on(theme.foreground, behind, "foreground");
            on(theme.muted_foreground, behind, "muted_foreground");
        }
        on(theme.accent_foreground, theme.accent, "accent_foreground");
        on(theme.danger_foreground, theme.danger, "danger_foreground");
        on(
            theme.success_foreground,
            theme.success,
            "success_foreground",
        );
        on(
            theme.warning_foreground,
            theme.warning,
            "warning_foreground",
        );
    }
}
