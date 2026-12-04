use eframe::egui::{self, Color32, FontFamily, FontId, RichText, Stroke};

pub const BACKGROUND: Color32 = Color32::from_rgb(243, 246, 245);
pub const SURFACE: Color32 = Color32::WHITE;
pub const SIDEBAR: Color32 = Color32::from_rgb(238, 242, 241);
pub const HOVER: Color32 = Color32::from_rgb(238, 243, 241);
pub const INK: Color32 = Color32::from_rgb(27, 47, 48);
pub const MUTED: Color32 = Color32::from_rgb(83, 103, 104);
pub const ACCENT: Color32 = Color32::from_rgb(18, 107, 94);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(14, 86, 73);
pub const ACCENT_PRESSED: Color32 = Color32::from_rgb(11, 70, 60);
pub const TINT: Color32 = Color32::from_rgb(229, 242, 237);
pub const LINE: Color32 = Color32::from_rgb(214, 225, 220);
pub const OUTLINE: Color32 = Color32::from_rgb(120, 142, 135);
pub const ERROR: Color32 = Color32::from_rgb(158, 48, 45);
pub const ERROR_HOVER: Color32 = Color32::from_rgb(134, 38, 31);
pub const WARNING: Color32 = Color32::from_rgb(125, 81, 25);
/// Reddened tint behind a pressed ghost danger button and the session-error tile.
pub const ERROR_TINT: Color32 = Color32::from_rgb(249, 236, 235);

const SEMIBOLD: &str = "semibold";
const BUTTON_HEIGHT: f32 = 36.0;

pub fn semibold_family() -> FontFamily {
    FontFamily::Name(SEMIBOLD.into())
}

/// Loads a Windows system font into `family`, first in its fallback list.
fn load_font(fonts: &mut egui::FontDefinitions, file: &str, family: FontFamily) -> bool {
    // Use Windows' installed fonts, without redistributing proprietary font files.
    let Some(windows) = std::env::var_os("WINDIR") else {
        return false;
    };
    let path = std::path::PathBuf::from(windows).join("Fonts").join(file);
    let Ok(bytes) = std::fs::read(path) else {
        return false;
    };
    fonts
        .font_data
        .insert(file.into(), egui::FontData::from_owned(bytes).into());
    fonts
        .families
        .entry(family)
        .or_default()
        .insert(0, file.into());
    true
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    load_font(&mut fonts, "segoeui.ttf", FontFamily::Proportional);
    // "semibold" falls back to the regular face so the family always resolves.
    let proportional = fonts.families[&FontFamily::Proportional].clone();
    fonts.families.insert(semibold_family(), proportional);
    if !load_font(&mut fonts, "segoeuisb.ttf", semibold_family()) {
        eprintln!(
            "Police Segoe UI Semibold introuvable : les titres utilisent la graisse normale."
        );
    }
    load_font(&mut fonts, "consola.ttf", FontFamily::Monospace);
    ctx.set_fonts(fonts);
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::light();
    style.visuals.override_text_color = Some(INK);
    // Hints ("Filtrer", "magnet:?xt=…") at 6:1 instead of INK faded to 60 %.
    style.visuals.weak_text_color = Some(MUTED);
    style.visuals.panel_fill = BACKGROUND;
    style.visuals.window_fill = SURFACE;
    style.visuals.extreme_bg_color = SURFACE;
    style.visuals.faint_bg_color = TINT;
    style.visuals.selection.bg_fill = TINT;
    style.visuals.selection.stroke = Stroke::new(2.0, ACCENT);
    style.visuals.widgets.noninteractive.weak_bg_fill = SURFACE;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, OUTLINE);
    for visual in [
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
    ] {
        visual.corner_radius = 6.into();
        visual.fg_stroke = Stroke::new(1.5, INK);
    }
    // `bg_fill` colours the scroll-bar handle; fields and combos use `extreme_bg_color` / `weak_bg_fill`.
    style.visuals.widgets.inactive.weak_bg_fill = SURFACE;
    style.visuals.widgets.inactive.bg_fill = LINE;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, OUTLINE);
    style.visuals.widgets.hovered.weak_bg_fill = TINT;
    style.visuals.widgets.hovered.bg_fill = OUTLINE;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    style.visuals.widgets.active.weak_bg_fill = TINT;
    style.visuals.widgets.active.bg_fill = OUTLINE;
    style.visuals.widgets.active.bg_stroke = Stroke::new(2.0, ACCENT);
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.interact_size.y = BUTTON_HEIGHT;
    style.spacing.combo_height = 240.0;
    style.spacing.scroll = egui::style::ScrollStyle::floating();
    style.spacing.scroll.foreground_color = false;
    style.spacing.scroll.bar_width = 6.0;
    style.animation_time = 0.12;
    style.text_styles.insert(
        egui::TextStyle::Heading,
        FontId::new(17.0, semibold_family()),
    );
    style
        .text_styles
        .insert(egui::TextStyle::Body, FontId::proportional(15.0));
    style.text_styles.insert(
        egui::TextStyle::Button,
        FontId::new(15.0, semibold_family()),
    );
    style
        .text_styles
        .insert(egui::TextStyle::Small, FontId::proportional(13.0));
    style
        .text_styles
        .insert(egui::TextStyle::Monospace, FontId::monospace(13.0));
    ctx.set_style(style);
}

/// Semibold text; `.strong()` would not change the weight under `override_text_color`.
pub fn semibold(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).family(semibold_family()).size(size)
}

/// Restores plain white fields inside a scope where `bg_fill` is the scroll-bar colour.
pub fn white_fields(ui: &mut egui::Ui) {
    let widgets = &mut ui.style_mut().visuals.widgets;
    widgets.inactive.bg_fill = SURFACE;
    widgets.hovered.bg_fill = SURFACE;
    widgets.active.bg_fill = SURFACE;
}

/// Background fill and border for the rest, hovered and pressed states.
type States = [(Color32, Stroke); 3];

/// A button whose looks are set through the widget visuals of a `ui.scope`.
/// Disabled: `SURFACE` fill, `LINE` border, `OUTLINE` text, no alpha fade.
fn styled_button(
    ui: &mut egui::Ui,
    text: &str,
    min_size: egui::Vec2,
    text_color: Color32,
    states: States,
) -> egui::Response {
    ui.scope(|ui| {
        let enabled = ui.is_enabled();
        if !enabled {
            ui.set_opacity(1.0);
        }
        let text_color = if enabled { text_color } else { OUTLINE };
        let widgets = &mut ui.style_mut().visuals.widgets;
        let visuals = [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
        ];
        for (visual, (fill, stroke)) in visuals.into_iter().zip(states) {
            visual.weak_bg_fill = if enabled { fill } else { SURFACE };
            visual.bg_stroke = if enabled {
                stroke
            } else {
                Stroke::new(1.0, LINE)
            };
            visual.fg_stroke = Stroke::new(1.0, text_color);
        }
        let response = ui.add(
            egui::Button::new(RichText::new(text).color(text_color))
                .corner_radius(6)
                .min_size(min_size),
        );
        // Filled buttons only change their fill on focus: the ring is the visible indicator.
        if response.has_focus() {
            ui.painter().rect_stroke(
                response.rect.expand(2.0),
                8.0,
                Stroke::new(2.0, ACCENT),
                egui::StrokeKind::Outside,
            );
        }
        response
    })
    .inner
}

pub fn primary(ui: &mut egui::Ui, text: &str) -> egui::Response {
    primary_sized(ui, text, egui::vec2(0.0, BUTTON_HEIGHT))
}

/// `primary` with an explicit minimum size (full-width TV button).
pub fn primary_sized(ui: &mut egui::Ui, text: &str, min_size: egui::Vec2) -> egui::Response {
    let states = [
        (ACCENT, Stroke::NONE),
        (ACCENT_HOVER, Stroke::NONE),
        (ACCENT_PRESSED, Stroke::NONE),
    ];
    styled_button(ui, text, min_size, Color32::WHITE, states)
}

/// Irreversible actions only (second step of removal).
pub fn danger_filled(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let states = [
        (ERROR, Stroke::NONE),
        (ERROR_HOVER, Stroke::NONE),
        (ERROR_HOVER, Stroke::NONE),
    ];
    styled_button(
        ui,
        text,
        egui::vec2(0.0, BUTTON_HEIGHT),
        Color32::WHITE,
        states,
    )
}

/// Outlined danger button leading to the irreversible step.
pub fn danger_ghost(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let states = [
        (Color32::TRANSPARENT, Stroke::new(1.0, OUTLINE)),
        (Color32::TRANSPARENT, Stroke::new(1.0, ERROR)),
        (ERROR_TINT, Stroke::new(1.0, ERROR)),
    ];
    styled_button(ui, text, egui::vec2(0.0, BUTTON_HEIGHT), ERROR, states)
}

/// Borderless accent-coloured text button ("Copier", "Revenir au dossier TorrentBox").
pub fn text_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let states = [
        (Color32::TRANSPARENT, Stroke::NONE),
        (TINT, Stroke::NONE),
        (TINT, Stroke::NONE),
    ];
    styled_button(ui, text, egui::vec2(0.0, 32.0), ACCENT, states)
}

/// `secondary` for buttons that can be disabled: no alpha fade, `OUTLINE` text instead.
pub fn secondary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    secondary_sized(ui, text, egui::vec2(0.0, BUTTON_HEIGHT))
}

pub fn secondary_sized(ui: &mut egui::Ui, text: &str, min_size: egui::Vec2) -> egui::Response {
    let states = [
        (SURFACE, Stroke::new(1.0, OUTLINE)),
        (TINT, Stroke::new(1.0, ACCENT)),
        (TINT, Stroke::new(2.0, ACCENT)),
    ];
    styled_button(ui, text, min_size, INK, states)
}

/// Rest, hover and pressed looks come from the global widget visuals.
pub fn secondary(text: &str) -> egui::Button<'_> {
    egui::Button::new(text)
        .corner_radius(6)
        .min_size(egui::vec2(0.0, BUTTON_HEIGHT))
}

pub fn caption(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(RichText::new(text).size(13.0).color(MUTED));
}

/// Wrapped label cut to `max_rows` lines with an ellipsis; the full text is its tooltip when cut.
pub fn clamped_label(ui: &mut egui::Ui, text: RichText, max_rows: usize) -> egui::Response {
    let full = text.text().to_owned();
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = ui.available_width();
    job.wrap.max_rows = max_rows;
    job.wrap.overflow_character = Some('…');
    text.append_to(
        &mut job,
        ui.style(),
        egui::FontSelection::Default,
        egui::Align::Center,
    );
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let elided = galley.elided;
    let response = ui.add(egui::Label::new(galley));
    if elided {
        response.on_hover_text(full)
    } else {
        response
    }
}

pub fn badge(ui: &mut egui::Ui, text: &str, color: Color32, fill: Color32) {
    egui::Frame::new()
        .fill(fill)
        .corner_radius(4)
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.label(semibold(text, 12.0).color(color));
        });
}

/// 6 px status dot; the word next to it carries the meaning.
pub fn status_dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(6.0, 6.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.0, color);
}

#[derive(Clone, Copy)]
pub enum Icon {
    Download,
    Tv,
    File,
    /// Down-pointing chevron for combos and collapsing headers.
    Chevron,
    /// Filled triangle for the "now playing" pill of the status bar.
    Play,
}

/// Rounded tile with a one-colour glyph inside.
pub fn icon(ui: &mut egui::Ui, kind: Icon, size: f32, color: Color32, fill: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    ui.painter().rect_filled(rect, 10.0, fill);
    paint_icon(ui.painter(), rect.shrink(size * 0.25), kind, color);
}

/// Paints the glyph alone inside `r`, for callers that own the surrounding tile.
pub fn paint_icon(painter: &egui::Painter, r: egui::Rect, kind: Icon, color: Color32) {
    let stroke = Stroke::new(1.6, color);
    match kind {
        Icon::Tv => {
            let screen = egui::Rect::from_min_max(r.min, egui::pos2(r.max.x, r.max.y - 4.0));
            painter.rect_stroke(screen, 2.0, stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [
                    egui::pos2(r.center().x, r.max.y - 3.0),
                    egui::pos2(r.center().x, r.max.y + 1.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(r.center().x - 5.0, r.max.y + 1.0),
                    egui::pos2(r.center().x + 5.0, r.max.y + 1.0),
                ],
                stroke,
            );
        }
        Icon::Download => {
            let center = r.center();
            painter.line_segment(
                [
                    egui::pos2(center.x, r.min.y),
                    egui::pos2(center.x, r.max.y - 6.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(center.x - 6.0, center.y - 1.0),
                    egui::pos2(center.x, r.max.y - 6.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(center.x + 6.0, center.y - 1.0),
                    egui::pos2(center.x, r.max.y - 6.0),
                ],
                stroke,
            );
            painter.line_segment([egui::pos2(r.min.x, r.max.y), r.max], stroke);
        }
        Icon::File => {
            painter.rect_stroke(r, 3.0, stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [
                    egui::pos2(r.min.x + 5.0, r.center().y),
                    egui::pos2(r.max.x - 5.0, r.center().y),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(r.min.x + 5.0, r.center().y + 5.0),
                    egui::pos2(r.max.x - 8.0, r.center().y + 5.0),
                ],
                stroke,
            );
        }
        Icon::Chevron => chevron(painter, r, 1.0, stroke),
        Icon::Play => {
            let c = r.center();
            let s = r.width().min(r.height()) * 0.5;
            painter.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(c.x - s * 0.8, c.y - s),
                    egui::pos2(c.x + s, c.y),
                    egui::pos2(c.x - s * 0.8, c.y + s),
                ],
                color,
                Stroke::NONE,
            ));
        }
    }
}

/// Chevron turning from right (`openness` 0) to down (`openness` 1), like egui's triangle.
fn chevron(painter: &egui::Painter, rect: egui::Rect, openness: f32, stroke: Stroke) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.25;
    let turn = egui::remap(openness, 0.0..=1.0, -std::f32::consts::TAU / 4.0..=0.0);
    let rot = egui::emath::Rot2::from_angle(turn);
    let points = [
        egui::vec2(-s, -s * 0.5),
        egui::vec2(0.0, s * 0.5),
        egui::vec2(s, -s * 0.5),
    ]
    .map(|v| c + rot * v)
    .to_vec();
    painter.add(egui::Shape::line(points, stroke));
}

/// Drop-in for `ComboBox::icon`.
pub fn combo_chevron(
    ui: &egui::Ui,
    rect: egui::Rect,
    visuals: &egui::style::WidgetVisuals,
    _open: bool,
) {
    paint_icon(ui.painter(), rect, Icon::Chevron, visuals.text_color());
}

/// Drop-in for `CollapsingHeader::icon`.
pub fn collapsing_chevron(ui: &mut egui::Ui, openness: f32, response: &egui::Response) {
    let color = ui.style().interact(response).text_color();
    chevron(
        ui.painter(),
        response.rect,
        openness,
        Stroke::new(1.6, color),
    );
}
