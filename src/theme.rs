//! Visual design: fonts, palette (light + dark), and small custom widgets.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Response, Sense,
    Stroke, Theme, Ui, Vec2,
};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
}

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

// Warm neutrals in the spirit of the Claude apps: ivory paper, charcoal ink,
// a clay accent, and a warm charcoal dark mode.
pub const LIGHT: Palette = Palette {
    bg: hex(0xFAF9F5),
    surface: hex(0xFFFFFF),
    hover: hex(0xF0EEE6),
    border: hex(0xE3E0D6),
    text: hex(0x141413),
    muted: hex(0x6F6D66),
    faint: hex(0xA3A097),
    accent: hex(0xD97757),
    on_accent: hex(0xFFFFFF),
    success: hex(0x5A8F5E),
    warning: hex(0xB98533),
    danger: hex(0xBF4D43),
};

pub const DARK: Palette = Palette {
    bg: hex(0x262624),
    surface: hex(0x30302E),
    hover: hex(0x3A3A37),
    border: hex(0x43423E),
    text: hex(0xF5F4EE),
    muted: hex(0xA8A59C),
    faint: hex(0x75736C),
    accent: hex(0xD97757),
    on_accent: hex(0xFFFFFF),
    success: hex(0x7DB482),
    warning: hex(0xD6A656),
    danger: hex(0xE0776D),
};

pub fn palette(ctx: &egui::Context) -> &'static Palette {
    if ctx.global_style().visuals.dark_mode {
        &DARK
    } else {
        &LIGHT
    }
}

pub const MEDIUM: &str = "medium";
pub const SEMIBOLD: &str = "semibold";
pub const SERIF: &str = "serif";

pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MEDIUM.into()))
}
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}
/// Display serif for titles and names.
pub fn serif(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SERIF.into()))
}
pub fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let add = |fonts: &mut FontDefinitions, name: &str, bytes: &'static [u8]| {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add(
        &mut fonts,
        "sans",
        include_bytes!("../assets/fonts/DMSans-Regular.ttf"),
    );
    add(
        &mut fonts,
        "sans-medium",
        include_bytes!("../assets/fonts/DMSans-Medium.ttf"),
    );
    add(
        &mut fonts,
        "sans-semibold",
        include_bytes!("../assets/fonts/DMSans-SemiBold.ttf"),
    );
    add(
        &mut fonts,
        "serif",
        include_bytes!("../assets/fonts/Lora-Medium.ttf"),
    );

    let prop = fonts.families.entry(FontFamily::Proportional).or_default();
    prop.insert(0, "sans".to_owned());
    let fallback = prop.clone();
    for (fam, main) in [
        (MEDIUM, "sans-medium"),
        (SEMIBOLD, "sans-semibold"),
        (SERIF, "serif"),
    ] {
        let mut list = vec![main.to_owned()];
        list.extend(fallback.iter().cloned());
        fonts.families.insert(FontFamily::Name(fam.into()), list);
    }
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    // phosphor registers itself as a proportional fallback; mirror that for named families
    for fam in [MEDIUM, SEMIBOLD, SERIF] {
        if let Some(l) = fonts.families.get_mut(&FontFamily::Name(fam.into())) {
            l.push("phosphor".to_owned());
        }
    }
    ctx.set_fonts(fonts);

    ctx.set_visuals_of(Theme::Light, visuals(&LIGHT, false));
    ctx.set_visuals_of(Theme::Dark, visuals(&DARK, true));
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = Vec2::new(8.0, 8.0);
        s.spacing.button_padding = Vec2::new(14.0, 7.0);
        s.spacing.interact_size.y = 32.0;
        s.spacing.menu_margin = egui::Margin::same(6);
        s.text_styles.insert(egui::TextStyle::Body, regular(14.0));
        s.text_styles.insert(egui::TextStyle::Button, medium(13.5));
        s.text_styles.insert(egui::TextStyle::Small, regular(12.0));
        s.interaction.selectable_labels = false;
    });
}

fn visuals(p: &Palette, dark: bool) -> egui::Visuals {
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    let r = CornerRadius::same(9);
    v.panel_fill = p.bg;
    v.window_fill = p.surface;
    v.extreme_bg_color = p.surface;
    v.faint_bg_color = p.hover;
    v.window_stroke = Stroke::new(1.0, p.border);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(12);
    v.window_shadow.color = Color32::from_black_alpha(if dark { 110 } else { 22 });
    v.popup_shadow = v.window_shadow;
    v.override_text_color = Some(p.text);
    v.hyperlink_color = p.accent;
    v.selection.bg_fill = p.accent.gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.text_cursor.stroke = Stroke::new(1.5, p.accent);

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.surface;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    w.noninteractive.corner_radius = r;

    w.inactive.bg_fill = p.surface;
    w.inactive.weak_bg_fill = p.surface;
    w.inactive.bg_stroke = Stroke::new(1.0, p.border);
    w.inactive.fg_stroke = Stroke::new(1.0, p.text);
    w.inactive.corner_radius = r;

    w.hovered.bg_fill = p.hover;
    w.hovered.weak_bg_fill = p.hover;
    w.hovered.bg_stroke = Stroke::new(1.0, p.border);
    w.hovered.fg_stroke = Stroke::new(1.0, p.text);
    w.hovered.corner_radius = r;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = p.hover;
    w.active.weak_bg_fill = p.hover;
    w.active.bg_stroke = Stroke::new(1.0, p.faint);
    w.active.fg_stroke = Stroke::new(1.0, p.text);
    w.active.corner_radius = r;
    w.active.expansion = 0.0;

    w.open = w.hovered;
    v
}

/// Muted, distinguishable avatar colours. Picked by a stable hash of the name.
const AVATARS: [u32; 8] = [
    0xD97757, 0x6A8FB8, 0x7F9563, 0xB3874A, 0x9B7AA8, 0x5E9792, 0xB86B6B, 0x8A7E6B,
];

pub fn avatar_color(name: &str) -> Color32 {
    let mut h = name
        .bytes()
        .fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
    // FNV's low bits are weak; finish with murmur3's fmix32.
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    hex(AVATARS[(h as usize) % AVATARS.len()])
}

pub fn initials(name: &str) -> String {
    let mut words = name
        .split(|c: char| c.is_whitespace() || c == '-' || c == '_' || c == '.')
        .filter(|w| !w.is_empty());
    let a = words.next().and_then(|w| w.chars().next());
    let b = words.next().and_then(|w| w.chars().next());
    match (a, b) {
        (Some(a), Some(b)) => format!("{a}{b}").to_uppercase(),
        (Some(a), None) => a.to_uppercase().to_string(),
        _ => "?".into(),
    }
}

pub fn paint_avatar(ui: &Ui, center: egui::Pos2, radius: f32, name: Option<&str>) {
    let p = palette(ui.ctx());
    let painter = ui.painter();
    match name {
        Some(n) => {
            painter.circle_filled(center, radius, avatar_color(n));
            painter.text(
                center,
                egui::Align2::CENTER_CENTER,
                initials(n),
                semibold(radius * 0.78),
                Color32::WHITE,
            );
        }
        None => {
            painter.circle(center, radius, p.hover, Stroke::new(1.0, p.border));
            painter.text(
                center,
                egui::Align2::CENTER_CENTER,
                egui_phosphor::regular::USER,
                regular(radius * 0.95),
                p.muted,
            );
        }
    }
}

fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

/// iOS-style toggle switch.
pub fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    let p = palette(ui.ctx());
    let size = Vec2::new(36.0, 20.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(resp.id, *on);
    let off_bg = if ui.visuals().dark_mode {
        p.border
    } else {
        hex(0xD9D3CA)
    };
    let bg = lerp(off_bg, p.accent, t);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(10), bg);
    let x = egui::lerp((rect.left() + 10.0)..=(rect.right() - 10.0), t);
    painter.circle_filled(egui::pos2(x, rect.center().y), 8.0, Color32::WHITE);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Small uppercase section label.
pub fn section(ui: &mut Ui, text: &str) {
    let p = palette(ui.ctx());
    ui.label(egui::RichText::new(text).font(medium(12.5)).color(p.muted));
}

/// Flat icon button (no frame) used in headers and rows.
pub fn icon_button(ui: &mut Ui, icon: &str, size: f32, tooltip: &str) -> Response {
    let p = palette(ui.ctx());
    let side = size + 12.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(7), p.hover);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let col = if resp.hovered() { p.text } else { p.muted };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        icon,
        regular(size),
        col,
    );
    resp.on_hover_text(tooltip)
}

/// Filled accent button.
pub fn primary_button(ui: &mut Ui, text: &str) -> Response {
    let p = palette(ui.ctx());
    ui.add(
        egui::Button::new(
            egui::RichText::new(text)
                .font(medium(13.5))
                .color(p.on_accent),
        )
        .fill(p.accent)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(9))
        .min_size(Vec2::new(0.0, 30.0)),
    )
}

/// Quiet secondary button.
pub fn ghost_button(ui: &mut Ui, text: &str) -> Response {
    let p = palette(ui.ctx());
    ui.add(
        egui::Button::new(egui::RichText::new(text).font(medium(13.5)).color(p.muted))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .min_size(Vec2::new(0.0, 30.0)),
    )
}
