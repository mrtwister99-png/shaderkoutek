//! Vzhled aplikace: barevné motivy, mezery a zvýrazňování syntaxe GLSL.

use eframe::egui::{
    self, Color32, FontFamily, FontId, TextStyle,
    text::{LayoutJob, TextFormat},
};

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// Barvy pro vlastní prvky (zbytek řeší `egui::Visuals`).
#[derive(Clone, Copy)]
pub struct Pal {
    pub accent: Color32,
    pub on_accent: Color32,
    pub ok: Color32,
    pub err: Color32,
    pub err_bg: Color32,
    pub bar_bg: Color32,
    pub gutter_bg: Color32,
    pub border: Color32,
    pub weak: Color32,
}

pub fn pal(dark: bool) -> Pal {
    if dark {
        Pal {
            accent: rgb(0x5c, 0x9d, 0xf2),
            on_accent: rgb(0x0d, 0x12, 0x1a),
            ok: rgb(0x7f, 0xd6, 0xa0),
            err: rgb(0xf2, 0x7b, 0x80),
            err_bg: rgb(0x2b, 0x1a, 0x1d),
            bar_bg: rgb(0x14, 0x16, 0x1b),
            gutter_bg: rgb(0x15, 0x18, 0x1d),
            border: rgb(0x34, 0x3a, 0x45),
            weak: rgb(0x7d, 0x85, 0x91),
        }
    } else {
        Pal {
            accent: rgb(0x2a, 0x6a, 0xd4),
            on_accent: rgb(0xff, 0xff, 0xff),
            ok: rgb(0x1f, 0x8a, 0x4c),
            err: rgb(0xc2, 0x36, 0x3d),
            err_bg: rgb(0xfb, 0xe9, 0xea),
            bar_bg: rgb(0xe9, 0xe6, 0xdf),
            gutter_bg: rgb(0xf0, 0xed, 0xe6),
            border: rgb(0xd2, 0xcd, 0xc0),
            weak: rgb(0x80, 0x85, 0x8d),
        }
    }
}

/// Nastaví barvy, zaoblení, mezery a velikosti písma. `touch` = větší ovládací prvky pro telefon.
pub fn apply(ctx: &egui::Context, dark: bool, touch: bool) {
    let p = pal(dark);
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };

    let (panel, editor, faint, text, w_bg, w_hover, w_active, win) = if dark {
        (
            rgb(0x1b, 0x1e, 0x24),
            rgb(0x12, 0x14, 0x19),
            rgb(0x21, 0x25, 0x2c),
            rgb(0xd5, 0xd9, 0xe0),
            rgb(0x2a, 0x2f, 0x38),
            rgb(0x36, 0x3d, 0x49),
            rgb(0x42, 0x4b, 0x5a),
            rgb(0x20, 0x24, 0x2b),
        )
    } else {
        (
            rgb(0xf4, 0xf2, 0xed),
            rgb(0xfc, 0xfb, 0xf8),
            rgb(0xeb, 0xe8, 0xe1),
            rgb(0x2a, 0x2e, 0x35),
            rgb(0xe4, 0xe0, 0xd6),
            rgb(0xd9, 0xd4, 0xc7),
            rgb(0xcb, 0xc5, 0xb4),
            rgb(0xfa, 0xf8, 0xf4),
        )
    };

    v.panel_fill = panel;
    v.window_fill = win;
    v.extreme_bg_color = editor;
    v.faint_bg_color = faint;
    v.window_stroke = egui::Stroke::new(1.0, p.border);
    v.selection.bg_fill = p.accent.gamma_multiply(if dark { 0.45 } else { 0.30 });
    v.selection.stroke = egui::Stroke::new(1.0, p.accent);
    v.hyperlink_color = p.accent;
    v.text_cursor.stroke = egui::Stroke::new(2.0, p.accent);

    let r = egui::CornerRadius::same(7);
    v.widgets.noninteractive.corner_radius = r;
    v.widgets.inactive.corner_radius = r;
    v.widgets.hovered.corner_radius = r;
    v.widgets.active.corner_radius = r;
    v.widgets.open.corner_radius = r;
    v.window_corner_radius = egui::CornerRadius::same(10);
    v.menu_corner_radius = egui::CornerRadius::same(8);

    v.widgets.noninteractive.fg_stroke.color = text;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, p.border);
    for (w, fill) in [
        (&mut v.widgets.inactive, w_bg),
        (&mut v.widgets.hovered, w_hover),
        (&mut v.widgets.active, w_active),
        (&mut v.widgets.open, w_hover),
    ] {
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.fg_stroke.color = text;
        w.bg_stroke = egui::Stroke::NONE;
    }
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, p.accent.gamma_multiply(0.7));
    v.widgets.active.fg_stroke.color = if dark { Color32::WHITE } else { Color32::BLACK };
    v.override_text_color = None;
    let theme = if dark { egui::Theme::Dark } else { egui::Theme::Light };
    ctx.set_theme(theme); // nesleduj motiv systému, použij ten vybraný
    ctx.set_visuals_of(theme, v);

    ctx.style_mut_of(theme, |s| {
        s.spacing.item_spacing = egui::vec2(if touch { 6.0 } else { 8.0 }, if touch { 7.0 } else { 6.0 });
        s.spacing.button_padding = egui::vec2(if touch { 8.0 } else { 10.0 }, if touch { 6.0 } else { 4.0 });
        s.spacing.interact_size = egui::vec2(if touch { 30.0 } else { 36.0 }, if touch { 34.0 } else { 28.0 });
        s.spacing.window_margin = egui::Margin::same(12);
        s.spacing.menu_margin = egui::Margin::same(8);
        s.spacing.slider_rail_height = if touch { 8.0 } else { 6.0 };
        s.spacing.icon_width = if touch { 22.0 } else { 18.0 };
        s.spacing.combo_width = 130.0;
        s.interaction.tooltip_delay = 0.4;

        let body = if touch { 15.0 } else { 15.0 };
        for (style, size, fam) in [
            (TextStyle::Body, body, FontFamily::Proportional),
            (TextStyle::Button, body, FontFamily::Proportional),
            (TextStyle::Small, 12.5, FontFamily::Proportional),
            (TextStyle::Heading, 20.0, FontFamily::Proportional),
            (TextStyle::Monospace, 14.0, FontFamily::Monospace),
        ] {
            s.text_styles.insert(style, FontId::new(size, fam));
        }
    });
}

// ───────────────────────────── zvýrazňování syntaxe ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Plain,
    Comment,
    Number,
    Keyword,
    Type,
    Builtin,
    Special,
    Preproc,
}

fn color_of(kind: Kind, dark: bool) -> Color32 {
    match (kind, dark) {
        (Kind::Plain, true) => rgb(0xd5, 0xd9, 0xe0),
        (Kind::Plain, false) => rgb(0x2a, 0x2e, 0x35),
        (Kind::Comment, true) => rgb(0x6f, 0x80, 0x76),
        (Kind::Comment, false) => rgb(0x6e, 0x82, 0x73),
        (Kind::Number, true) => rgb(0xf0, 0xa8, 0x62),
        (Kind::Number, false) => rgb(0xb4, 0x5a, 0x0a),
        (Kind::Keyword, true) => rgb(0xf4, 0x7f, 0xa3),
        (Kind::Keyword, false) => rgb(0xb8, 0x1f, 0x58),
        (Kind::Type, true) => rgb(0x4e, 0xcd, 0xc4),
        (Kind::Type, false) => rgb(0x0d, 0x7a, 0x82),
        (Kind::Builtin, true) => rgb(0x82, 0xb6, 0xff),
        (Kind::Builtin, false) => rgb(0x1f, 0x5f, 0xc2),
        (Kind::Special, true) => rgb(0xe6, 0xc2, 0x7a),
        (Kind::Special, false) => rgb(0x8a, 0x66, 0x00),
        (Kind::Preproc, true) => rgb(0xc7, 0x95, 0xee),
        (Kind::Preproc, false) => rgb(0x7a, 0x3c, 0xb8),
    }
}

fn classify_word(w: &str) -> Kind {
    match w {
        "if" | "else" | "for" | "while" | "do" | "break" | "continue" | "return" | "discard" | "switch" | "case"
        | "default" | "const" | "in" | "out" | "inout" | "uniform" | "struct" | "true" | "false" | "flat"
        | "highp" | "mediump" | "lowp" | "precision" | "layout" => Kind::Keyword,
        "float" | "int" | "uint" | "bool" | "void" | "sampler2D" | "sampler3D" | "samplerCube" => Kind::Type,
        "iResolution" | "iTime" | "iTimeDelta" | "iFrame" | "iMouse" | "iDate" | "iSampleRate"
        | "iChannel0" | "iChannel1" | "iChannel2" | "iChannel3" | "iChannelResolution" | "iChannelTime"
        | "fragCoord" | "fragColor" | "gl_FragCoord" | "mainImage" => Kind::Special,
        "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "sinh" | "cosh" | "tanh" | "pow" | "exp" | "exp2"
        | "log" | "log2" | "sqrt" | "inversesqrt" | "abs" | "sign" | "floor" | "ceil" | "fract" | "trunc"
        | "round" | "mod" | "min" | "max" | "clamp" | "mix" | "step" | "smoothstep" | "length" | "distance"
        | "dot" | "cross" | "normalize" | "reflect" | "refract" | "faceforward" | "radians" | "degrees"
        | "texture" | "texelFetch" | "textureLod" | "dFdx" | "dFdy" | "fwidth" | "transpose" | "inverse"
        | "determinant" | "any" | "all" | "lessThan" | "greaterThan" | "equal" | "not" | "isnan" | "isinf"
        | "textureSize" | "fma" => Kind::Builtin,
        _ => {
            // vec2, ivec3, mat4, mat3x2 …
            let base = w.trim_start_matches(|c| c == 'i' || c == 'u' || c == 'b' || c == 'd');
            let is_vec = (w.starts_with("vec") || base.starts_with("vec")) && w.chars().last().is_some_and(|c| c.is_ascii_digit());
            let is_mat = w.starts_with("mat") && w.chars().last().is_some_and(|c| c.is_ascii_digit());
            if is_vec || is_mat { Kind::Type } else { Kind::Plain }
        }
    }
}

/// Rozdělí kód na barevné úseky (po souvislých skupinách stejného druhu).
fn tokenize(text: &str) -> Vec<(usize, usize, Kind)> {
    let b = text.as_bytes();
    let n = b.len();
    let mut runs: Vec<(usize, usize, Kind)> = Vec::new();
    let mut push = |s: usize, e: usize, k: Kind| {
        if s >= e {
            return;
        }
        match runs.last_mut() {
            Some(last) if last.2 == k && last.1 == s => last.1 = e,
            _ => runs.push((s, e, k)),
        }
    };
    let is_word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut i = 0;
    let mut line_start = 0;
    while i < n {
        let c = b[i];
        if c == b'\n' {
            push(i, i + 1, Kind::Plain);
            i += 1;
            line_start = i;
        } else if c == b'/' && i + 1 < n && b[i + 1] == b'/' {
            let s = i;
            while i < n && b[i] != b'\n' {
                i += 1;
            }
            push(s, i, Kind::Comment);
        } else if c == b'/' && i + 1 < n && b[i + 1] == b'*' {
            let s = i;
            i += 2;
            while i < n && !(b[i] == b'*' && i + 1 < n && b[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(n);
            push(s, i, Kind::Comment);
        } else if c == b'#' && text[line_start..i].trim().is_empty() {
            let s = i;
            while i < n && b[i] != b'\n' && !(b[i] == b'/' && i + 1 < n && (b[i + 1] == b'/' || b[i + 1] == b'*')) {
                i += 1;
            }
            push(s, i, Kind::Preproc);
        } else if c.is_ascii_digit() || (c == b'.' && i + 1 < n && b[i + 1].is_ascii_digit()) {
            let s = i;
            i += 1;
            while i < n {
                let d = b[i];
                if is_word(d) || d == b'.' {
                    i += 1;
                } else if (d == b'+' || d == b'-') && (b[i - 1] | 32) == b'e' && !text[s..i].starts_with("0x") {
                    i += 1;
                } else {
                    break;
                }
            }
            push(s, i, Kind::Number);
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let s = i;
            while i < n && is_word(b[i]) {
                i += 1;
            }
            push(s, i, classify_word(&text[s..i]));
        } else {
            let len = text[i..].chars().next().map_or(1, |ch| ch.len_utf8());
            push(i, i + len, Kind::Plain);
            i += len;
        }
    }
    runs
}

/// Připraví text s barvami pro `TextEdit::layouter`.
pub fn highlight(text: &str, font: &FontId, dark: bool, wrap_width: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;
    for (s, e, kind) in tokenize(text) {
        job.append(
            &text[s..e],
            0.0,
            TextFormat {
                font_id: font.clone(),
                color: color_of(kind, dark),
                italics: kind == Kind::Comment,
                ..Default::default()
            },
        );
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(code: &str) -> Vec<(&str, bool)> {
        tokenize(code)
            .into_iter()
            .map(|(s, e, k)| (&code[s..e], k != Kind::Plain))
            .collect()
    }

    #[test]
    fn covers_whole_text_without_gaps() {
        let code = "// čeština ✓\nvec3 c = mix(a, 1.0e-3, iTime); /* x */ #define PI 3.14\n";
        let runs = tokenize(code);
        let mut pos = 0;
        for (s, e, _) in &runs {
            assert_eq!(*s, pos);
            pos = *e;
        }
        assert_eq!(pos, code.len());
    }

    #[test]
    fn classifies_common_tokens() {
        let k = |w: &str| classify_word(w);
        assert!(k("vec3") == Kind::Type && k("ivec2") == Kind::Type && k("mat4") == Kind::Type);
        assert!(k("smoothstep") == Kind::Builtin && k("return") == Kind::Keyword);
        assert!(k("iTime") == Kind::Special && k("hash") == Kind::Plain && k("vector") == Kind::Plain);
        let tokens = kinds("float x = 0.5;");
        assert!(tokens.iter().any(|t| *t == ("0.5", true)));
    }
}
