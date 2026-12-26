//! The Android app's building blocks drawn with egui: glass surfaces, chips, setting rows, switch,
//! pills, flag badges, the connect pill with running packets, the floating navigation, charts.

use super::glass;
use super::icons::{self, Ic};
use super::theme::{alpha, lerp, medium, Palette};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontFamily, FontId, Frame, InnerResponse, Margin, Rect, Response, Sense, Stroke, Ui, Vec2};
use std::sync::Arc;

pub fn font(size: f32) -> FontId { FontId::new(size, FontFamily::Proportional) }
pub fn font_m(size: f32) -> FontId { FontId::new(size, medium()) }

/// Translucent dark surface with a hairline edge: readable over any photo. The fallback when
/// Liquid Glass cannot sample a backdrop (video background, headless screenshots).
pub fn glass(p: &Palette, radius: u8) -> Frame { Frame::new().fill(p.glass).stroke(Stroke::new(1.0_f32, p.stroke)).corner_radius(CornerRadius::same(radius)) }

/// A card: real Liquid Glass, or the legacy translucent frame when glass is
/// unavailable.
pub fn card<R>(ui: &mut Ui, p: &Palette, radius: u8, margin: Margin, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    if glass::enabled() {
        egui_glass::Glass::new(glass::card(p, radius as f32, 0.0)).inner_margin(margin).show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
    } else {
        glass(p, radius).inner_margin(margin).show(ui, |ui| { ui.set_width(ui.available_width()); add(ui) })
    }
}

/// A notice on glass tinted with its own colour.
pub fn tinted<R>(ui: &mut Ui, p: &Palette, color: Color32, radius: u8, margin: Margin, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    if glass::enabled() {
        let mut style = glass::card(p, radius as f32, 0.0);
        style.tint = alpha(color, 0.22);
        egui_glass::Glass::new(style).inner_margin(margin).show(ui, add)
    } else {
        Frame::new().fill(alpha(color, 0.14)).stroke(Stroke::new(1.0_f32, alpha(color, 0.3))).corner_radius(CornerRadius::same(radius)).inner_margin(margin).show(ui, add)
    }
}

/// One line of text, cut with an ellipsis at `max_w`.
pub fn line(ui: &Ui, text: &str, font: FontId, color: Color32, max_w: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap = egui::text::TextWrapping { max_width: max_w.max(10.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    ui.painter().layout_job(job)
}
/// Wrapped text, at most `rows` lines.
pub fn wrapped(ui: &Ui, text: &str, font: FontId, color: Color32, max_w: f32, rows: usize) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(text.to_string(), font, color, max_w.max(10.0));
    job.wrap.max_rows = rows; job.wrap.overflow_character = Some('…');
    ui.painter().layout_job(job)
}
/// Text with extra letter spacing (the "W R A I T H" wordmark).
pub fn spaced(ui: &Ui, text: &str, font: FontId, color: Color32, spacing: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.append(text, 0.0, egui::TextFormat { font_id: font, color, extra_letter_spacing: spacing, ..Default::default() });
    ui.painter().layout_job(job)
}

pub fn latency_color(p: &Palette, ms: i64) -> Color32 { if ms < 0 { p.bad } else if ms < 150 { p.good } else if ms < 400 { p.warn } else { p.bad } }

/// Status chip of the home screen: optional icon or live dot, then one line of text that never wraps.
pub fn chip(ui: &mut Ui, p: &Palette, text: &str, icon: Option<Ic>, tint: Color32, width: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 38.0), Sense::hover());
    if glass::enabled() { glass::paint(ui, rect, &glass::tile(p, 14.0, 0.0)); }
    else { ui.painter().rect(rect, CornerRadius::same(14), p.glass, Stroke::new(1.0_f32, p.stroke), egui::StrokeKind::Inside); }
    let painter = ui.painter();
    // Icon and text stay centred in the cell whatever the numbers are.
    let icon_w = if icon.is_some() { 23.0 } else { 0.0 };
    let g = line(ui, text, font_m(14.5), tint, rect.width() - 20.0 - icon_w);
    let x = rect.center().x - (icon_w + g.size().x) / 2.0;
    if let Some(i) = icon { icons::at(painter, pos2(x + 8.0, rect.center().y), 16.0, i, p.muted); }
    ui.painter().galley(pos2(x + icon_w, rect.center().y - g.size().y / 2.0), g, tint);
}

pub fn section_title(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(22.0);
    ui.horizontal(|ui| { ui.add_space(6.0); ui.label(egui::RichText::new(text).font(font_m(13.0)).color(p.accent)); });
    ui.add_space(4.0);
}

/// A group of rows on one glass card with hairline separators.
pub fn group<R>(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    card(ui, p, 26, Margin::ZERO, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        add(ui)
    }).inner
}
pub fn divider(ui: &mut Ui, p: &Palette) {
    let r = ui.available_rect_before_wrap();
    ui.painter().hline((r.left() + 68.0)..=r.right(), r.top(), Stroke::new(1.0_f32, p.stroke));
}

pub enum Trailing<'a> { None, Chevron, Text(&'a str), Switch(bool), Icon(Ic), Custom(&'a dyn Fn(&mut Ui)) }

/// One line of a settings group: icon tile, title and subtitle, then a value, switch or chevron.
pub fn setting_row(ui: &mut Ui, p: &Palette, title: &str, subtitle: &str, icon: Option<Ic>, danger: bool, trailing: Trailing, clickable: bool) -> Response {
    let width = ui.available_width();
    let left = 18.0 + if icon.is_some() { 50.0 } else { 0.0 };
    let trail_w = match &trailing {
        Trailing::None => 0.0, Trailing::Chevron | Trailing::Icon(_) => 30.0, Trailing::Switch(_) => 64.0,
        Trailing::Text(t) => (ui.painter().layout_no_wrap(t.to_string(), font(14.0), p.muted).size().x + 14.0).min(width * 0.45),
        Trailing::Custom(_) => 150.0,
    };
    let text_w = (width - left - 18.0 - trail_w).max(60.0);
    let tg = wrapped(ui, title, font(16.0), if danger { p.bad } else { p.text }, text_w, 2);
    let sg = (!subtitle.is_empty()).then(|| wrapped(ui, subtitle, font(13.5), p.muted, text_w, 4));
    let text_h = tg.size().y + sg.as_ref().map(|g| g.size().y + 2.0).unwrap_or(0.0);
    let h = (text_h + 24.0).max(60.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, h), if clickable { Sense::click() } else { Sense::hover() });
    let response = if clickable { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response };
    if clickable && response.hovered() { ui.painter().rect_filled(rect.shrink(1.0), CornerRadius::same(24), alpha(p.text, 0.035)); }
    if let Some(i) = icon {
        let tile = Rect::from_min_size(pos2(rect.left() + 18.0, rect.center().y - 18.0), vec2(36.0, 36.0));
        ui.painter().rect_filled(tile, CornerRadius::same(12), if danger { alpha(p.bad, 0.14) } else { p.accent_soft });
        icons::at(ui.painter(), tile.center(), 20.0, i, if danger { p.bad } else { p.accent });
    }
    let mut y = rect.center().y - text_h / 2.0;
    let th = tg.size().y;
    ui.painter().galley(pos2(rect.left() + left, y), tg, p.text); y += th + 2.0;
    if let Some(g) = sg { ui.painter().galley(pos2(rect.left() + left, y), g, p.muted); }
    let right = rect.right() - 18.0;
    match trailing {
        Trailing::None => {}
        Trailing::Chevron => icons::at(ui.painter(), pos2(right - 9.0, rect.center().y), 18.0, Ic::Chevron, p.faint),
        Trailing::Icon(i) => icons::at(ui.painter(), pos2(right - 9.0, rect.center().y), 18.0, i, p.faint),
        Trailing::Text(t) => { let g = line(ui, t, font(14.0), p.muted, trail_w - 8.0); ui.painter().galley(pos2(right - g.size().x, rect.center().y - g.size().y / 2.0), g, p.muted); }
        Trailing::Switch(on) => { let r = Rect::from_min_size(pos2(right - 52.0, rect.center().y - 16.0), vec2(52.0, 32.0)); paint_switch(ui, p, r, on, response.id); }
        Trailing::Custom(f) => {
            let r = Rect::from_min_max(pos2(right - trail_w, rect.top()), pos2(right, rect.bottom()));
            ui.scope_builder(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| f(ui));
        }
    }
    response
}
pub fn switch_row(ui: &mut Ui, p: &Palette, title: &str, subtitle: &str, icon: Option<Ic>, on: bool) -> bool {
    setting_row(ui, p, title, subtitle, icon, false, Trailing::Switch(on), true).clicked()
}

/// M3 switch in the accent colour (track 52×32, the thumb grows when on).
pub fn paint_switch(ui: &Ui, p: &Palette, rect: Rect, on: bool, id: egui::Id) {
    let t = ui.ctx().animate_bool_with_time(id.with("sw"), on, 0.15);
    let painter = ui.painter();
    let track = lerp(p.surface_highest, p.accent, t);
    painter.rect(rect, CornerRadius::same(16), track, if t < 0.5 { Stroke::new(2.0_f32, p.outline) } else { Stroke::NONE }, egui::StrokeKind::Inside);
    let radius = egui::lerp(8.0..=12.0, t);
    let x = egui::lerp((rect.left() + 16.0)..=(rect.right() - 16.0), t);
    painter.circle_filled(pos2(x, rect.center().y), radius, lerp(p.outline, p.on_accent, t));
}

/// Round icon button on glass (44 px by default).
pub fn icon_btn(ui: &mut Ui, p: &Palette, icon: Ic, tooltip: &str, size: f32, active: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let (bg, fg) = if active { (p.accent, p.on_accent) } else { (p.glass, p.text) };
    let press = glass::press(ui.ctx(), response.id, response.is_pointer_button_down_on());
    let gr = glass::swell(rect, press);
    if glass::enabled() {
        let style = if active { glass::accent_glass(p, press) } else { glass::control(p, press) };
        glass::paint(ui, gr, &style);
    } else {
        ui.painter().circle(rect.center(), size / 2.0 - 0.5, bg, Stroke::new(1.0_f32, if active { Color32::TRANSPARENT } else { p.stroke }));
    }
    let painter = ui.painter();
    if response.hovered() { painter.circle_filled(rect.center(), size / 2.0 - 1.0, alpha(fg, 0.08)); }
    icons::at(painter, rect.center(), size * 0.48, icon, fg);
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if tooltip.is_empty() { response } else { response.on_hover_text(tooltip) }
}

/// Pill button: filled with the accent, or glass. `width` 0 = fit the text.
pub fn pill(ui: &mut Ui, p: &Palette, text: &str, icon: Option<Ic>, filled: bool, width: f32) -> Response {
    let fg = if filled { p.on_accent } else { p.text };
    let g = ui.painter().layout_no_wrap(text.to_string(), font_m(15.0), fg);
    let content = g.size().x + if icon.is_some() { 28.0 } else { 0.0 };
    let w = if width > 0.0 { width } else { content + 44.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(w, 50.0), Sense::click());
    let pressed = response.is_pointer_button_down_on();
    let press = glass::press(ui.ctx(), response.id, pressed);
    let gr = glass::swell(rect, press);
    if glass::enabled() {
        let style = if filled { glass::accent_glass(p, press) } else { glass::control(p, press) };
        glass::paint(ui, gr, &style);
    } else {
        let rect = if pressed { rect.shrink(1.5) } else { rect };
        ui.painter().rect(rect, CornerRadius::same(25), if filled { p.accent } else { p.glass }, Stroke::new(1.0_f32, if filled { Color32::TRANSPARENT } else { p.stroke }), egui::StrokeKind::Inside);
    }
    if response.hovered() { ui.painter().rect_filled(rect, CornerRadius::same(25), alpha(fg, 0.07)); }
    let mut x = rect.center().x - content / 2.0;
    if let Some(i) = icon { icons::at(ui.painter(), pos2(x + 10.0, rect.center().y), 19.0, i, fg); x += 28.0; }
    ui.painter().galley(pos2(x, rect.center().y - g.size().y / 2.0), g, fg);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Android's segmented choice: a glass pill, the current option filled with the accent.
pub fn segmented(ui: &mut Ui, p: &Palette, values: &[&str], labels: &[&str], current: &str) -> Option<String> {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 52.0), Sense::hover());
    if glass::enabled() { glass::paint(ui, rect, &glass::card(p, f32::INFINITY, 0.0)); }
    else { ui.painter().rect(rect, CornerRadius::same(26), p.glass, Stroke::new(1.0_f32, p.stroke), egui::StrokeKind::Inside); }
    let inner = rect.shrink(4.0); let each = inner.width() / values.len() as f32;
    let mut picked = None;
    for (i, v) in values.iter().enumerate() {
        let r = Rect::from_min_size(pos2(inner.left() + each * i as f32, inner.top()), vec2(each, inner.height()));
        let resp = ui.interact(r, ui.id().with(("seg", *v, i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let on = *v == current;
        if on { ui.painter().rect_filled(r, CornerRadius::same(22), p.accent); }
        else if resp.hovered() { ui.painter().rect_filled(r, CornerRadius::same(22), alpha(p.text, 0.05)); }
        let g = line(ui, labels[i], font_m(15.0), if on { p.on_accent } else { p.text }, each - 12.0);
        ui.painter().galley(r.center() - g.size() / 2.0, g.clone(), if on { p.on_accent } else { p.text });
        if resp.clicked() && !on { picked = Some(v.to_string()); }
    }
    picked
}

/// Search field: a glass pill with a magnifier and a clear button.
pub fn search_field(ui: &mut Ui, p: &Palette, value: &mut String, hint: &str) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 52.0), Sense::hover());
    if glass::enabled() { glass::paint(ui, rect, &glass::card(p, f32::INFINITY, 0.0)); }
    else { ui.painter().rect(rect, CornerRadius::same(26), p.glass, Stroke::new(1.0_f32, p.stroke), egui::StrokeKind::Inside); }
    icons::at(ui.painter(), pos2(rect.left() + 28.0, rect.center().y), 20.0, Ic::Search, p.muted);
    let clear_w = if value.is_empty() { 0.0 } else { 40.0 };
    let field = Rect::from_min_max(pos2(rect.left() + 50.0, rect.top() + 6.0), pos2(rect.right() - 16.0 - clear_w, rect.bottom() - 6.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(field), |ui| {
        ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT; ui.visuals_mut().text_edit_bg_color = Some(Color32::TRANSPARENT);
        ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE; ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::NONE; ui.visuals_mut().widgets.active.bg_stroke = Stroke::NONE;
        ui.add_sized(field.size(), egui::TextEdit::singleline(value).frame(egui::Frame::NONE).font(font(16.0)).vertical_align(egui::Align::Center)
            .hint_text(egui::RichText::new(hint).color(p.faint).font(font(16.0))).text_color(p.text));
    });
    if !value.is_empty() {
        let c = pos2(rect.right() - 34.0, rect.center().y);
        let r = ui.interact(Rect::from_center_size(c, Vec2::splat(32.0)), ui.id().with("clear-search"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        icons::at(ui.painter(), c, 20.0, Ic::Close, if r.hovered() { p.text } else { p.muted });
        if r.clicked() { value.clear(); }
    }
}

/// Round country flag, or the first emoji / letter of the name, on a rounded glass tile.
pub fn flag_badge(ui: &Ui, p: &Palette, rect: Rect, name: &str, selected: bool, favorite: bool) {
    let size = rect.width();
    let r = CornerRadius::same((size * 0.32) as u8);
    if glass::enabled() {
        glass::paint(ui, rect, &glass::tile(p, size * 0.32, 0.0));
        if selected { ui.painter().rect_stroke(rect, r, Stroke::new(2.0_f32, p.accent), egui::StrokeKind::Inside); }
    } else {
        ui.painter().rect(rect, r, p.glass_high, Stroke::new(if selected { 2.0 } else { 1.0_f32 }, if selected { p.accent } else { p.stroke }), egui::StrokeKind::Inside);
    }
    let painted = super::flags::flag_code(name).is_some_and(|code| super::flags::paint(ui.painter(), &code, rect.center(), size * 0.31, None));
    if !painted {
        let fallback = if favorite { "★".to_string() } else { badge_text(name) };
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, fallback, FontId::new(size * 0.38, medium()), p.accent);
    }
}

/// First emoji (not a flag) or the first letter of a name.
pub fn badge_text(name: &str) -> String {
    let n = display_name(name);
    if let Some(e) = n.chars().find(|c| { let u = *c as u32; (0x1F300..=0x1FAFF).contains(&u) || (0x2600..=0x27BF).contains(&u) }) { return e.to_string(); }
    n.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "•".into())
}
/// Display name without a leading flag emoji (flags are drawn as images in the badge).
pub fn display_name(name: &str) -> String {
    let chars: Vec<char> = name.trim().chars().collect();
    if chars.len() >= 2 && (0x1F1E6..=0x1F1FF).contains(&(chars[0] as u32)) && (0x1F1E6..=0x1F1FF).contains(&(chars[1] as u32)) {
        return chars[2..].iter().collect::<String>().trim().to_string();
    }
    name.trim().to_string()
}

/// State of the connect pill's wave, kept across frames.
#[derive(Clone, Copy, Default)]
struct Wave { phase: f32, speed: f32, amp: f32, smooth: f32, last: f64 }

/// The connect control: a wide pill with one line across it. Off, the line is straight and still.
/// Tapped, it rises into a soft wave that runs: fast while connecting (like a Material 3 wavy progress
/// indicator), then as fast and as high as the traffic.
pub fn connect_button(ui: &mut Ui, p: &Palette, state: crate::core::State, rx: i64, tx: i64) -> Response {
    use crate::core::State;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 80.0), Sense::click());
    let on = state == State::Connected; let busy = matches!(state, State::Connecting | State::Stopping);
    let id = response.id;
    let ctx = ui.ctx().clone();
    let now = ctx.input(|i| i.time);
    let mut w: Wave = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    let dt = if w.last == 0.0 { 0.0 } else { ((now - w.last) as f32).min(0.1) };
    w.last = now;
    // 0 when quiet … 1 at about 10 MB/s.
    let level = ((1.0 + (rx + tx).max(0) as f32 / 1024.0).log10() / 4.0).clamp(0.0, 1.0);
    let (speed, amp) = if busy { (11.0, 4.5) } else if on { (2.2 + 9.0 * level, 3.5 + 3.5 * level) } else { (0.0, 3.0) };
    let k = 1.0 - (-dt * 4.0).exp();
    w.speed += (speed - w.speed) * k; w.amp += (amp - w.amp) * k;
    let target = if on || busy { 1.0 } else { 0.0 };
    w.smooth += (target - w.smooth) * (1.0 - (-dt * 5.0).exp());
    if (target - w.smooth).abs() < 0.002 { w.smooth = target; }
    w.phase = (w.phase + w.speed * dt) % (std::f32::consts::TAU * 1000.0);
    ctx.data_mut(|d| d.insert_temp(id, w));

    let fill_t = ctx.animate_value_with_time(id.with("fill"), if on { 1.0 } else if busy { 0.55 } else { 0.0 }, 0.2);
    let fill = if fill_t <= 0.0 { p.glass_high } else { lerp(p.glass_high, p.accent, fill_t) };
    let ink = lerp(p.accent, p.on_accent, ctx.animate_bool_with_time(id.with("ink"), on || busy, 0.2));
    let pressed = response.is_pointer_button_down_on();
    let press = glass::press(ui.ctx(), response.id, pressed);
    let rect = if glass::enabled() {
        let tint_alpha = if fill_t < 0.55 { 0.12 + (0.56 - 0.12) * fill_t / 0.55 } else { 0.56 + (0.74 - 0.56) * (fill_t - 0.55) / 0.45 };
        let style = glass::large(lerp(p.glass_tint, p.accent, (fill_t / 0.55).min(1.0)), tint_alpha, press);
        glass::paint(ui, glass::swell(rect, press), &style);
        rect
    } else {
        let rect = if pressed { rect.shrink2(vec2(rect.width() * 0.0175, 1.4)) } else { rect };
        ui.painter().rect(rect, CornerRadius::same(40), fill, Stroke::new(1.0_f32, if on || busy { Color32::TRANSPARENT } else { p.stroke }), egui::StrokeKind::Inside);
        rect
    };
    let painter = ui.painter_at(rect.expand(2.0));
    if response.hovered() && !pressed { painter.rect_filled(rect, CornerRadius::same(40), alpha(ink, 0.05)); }

    // Off: flat. On: a sine whose crests travel to the right; `smooth` raises it. The ends fade out.
    let area = rect.shrink2(vec2(26.0, 0.0));
    let (left, width, cy) = (area.left(), area.width(), area.center().y);
    let wave_k = std::f32::consts::TAU / 28.0;
    let mut points = Vec::with_capacity((width / 2.0) as usize + 2);
    let mut x = 0.0;
    loop {
        points.push(pos2(left + x, cy + w.amp * w.smooth * (x * wave_k - w.phase).sin()));
        if x >= width { break; }
        x = (x + 2.0).min(width);
    }
    let fade = 30.0;
    painter.add(egui::Shape::line(points, egui::epaint::PathStroke::new_uv(5.0_f32, move |_r, pos| {
        alpha(ink, (((pos.x - left).min(left + width - pos.x)) / fade).clamp(0.0, 1.0))
    })));
    // The wave follows the display: one frame per vsync while it is raised or moving (no FPS cap).
    if w.smooth != target || busy || w.speed > 0.01 { ctx.request_repaint(); }
    let label = if on { crate::tr!("Отключиться", "Disconnect") } else if busy { crate::tr!("Подключение…", "Connecting…") } else { crate::tr!("Подключиться", "Connect") };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}


// ------------------------------------------------------------------ GlassLens navigation
//
// Selection behaviour and timings follow bilalgursen/liquid-glass (MIT), as on Android:
// 100 ms hold, 80 ms grace, +12 % width / +35 % height travel swell, 6 % travel threshold and the
// press (16/0.6), slide (14/0.75) and drag (40/0.999) springs.

const NAV_TRAVEL_W: f32 = 0.12;
const NAV_TRAVEL_H: f32 = 0.35;
const NAV_HOLD: f64 = 0.100;
const NAV_TRAVEL_THRESHOLD: f32 = 0.06;
// The faster the lens moves, the longer and flatter it gets, up to these limits.
const NAV_STRETCH_W: f32 = 0.45;
const NAV_STRETCH_H: f32 = 0.26;
const NAV_STRETCH_SPEED: f32 = 700.0;
const NAV_EDGE_GIVE: f32 = 12.0;
const NAV_REST: f32 = 0.13;

/// Stretch of a lens at this speed: 0 at rest, about 3/4 at `NAV_STRETCH_SPEED`, never above 1.
pub(crate) fn nav_stretch(velocity: f32) -> f32 { (velocity.abs() / NAV_STRETCH_SPEED).tanh() }

/// Keeps `x` between `min` and `max`, giving way by less than `NAV_EDGE_GIVE` when it is pulled past them.
pub(crate) fn nav_rubber(x: f32, min: f32, max: f32) -> f32 {
    let give = |over: f32| NAV_EDGE_GIVE * (over / (NAV_EDGE_GIVE * 8.0)).tanh();
    if x < min { min - give(min - x) } else if x > max { max + give(x - max) } else { x }
}

#[derive(Clone, Copy, Default)]
struct Spring { x: f32, v: f32 }

impl Spring {
    /// Damped spring in the reference engine's omega/zeta form. Returns true while still moving.
    fn step(&mut self, target: f32, omega: f32, zeta: f32, dt: f32) -> bool {
        let d = self.x - target;
        if zeta > 0.9995 {
            let b = self.v + omega * d;
            let e = (-omega * dt).exp();
            self.x = target + (d + b * dt) * e;
            self.v = (self.v - omega * b * dt) * e;
        } else {
            let wd = omega * (1.0 - zeta * zeta).sqrt();
            let b = (self.v + zeta * omega * d) / wd;
            let e = (-zeta * omega * dt).exp();
            let (c, s) = ((wd * dt).cos(), (wd * dt).sin());
            let x = (d * c + b * s) * e;
            self.x = target + x;
            self.v = e * wd * (b * c - d * s) - zeta * omega * x;
        }
        let scale = target.abs().max(1.0);
        let settled = (self.x - target).abs() < 5e-4 * scale && self.v.abs() < 0.005 * scale;
        if settled { self.x = target; self.v = 0.0; }
        !settled
    }
}

#[derive(Clone, Copy, Default)]
struct NavTouch {
    down_x: f32, last_x: f32, down_index: usize, last_hover: usize,
    opened: bool, moved: bool, hold_until: Option<f64>,
}

#[derive(Clone, Default)]
struct NavState {
    prepared: bool,
    center: Spring, press: Spring, bud: Spring, stretch: Spring,
    center_goal: f32,
    last_selected: Option<usize>,
    last_time: f64,
    bar_width: f32,
    lens_held: bool, lens_dragging: bool,
    touch: Option<NavTouch>,
    echo_center: f32, echo_start: f64,
}

/// The accent marks the selected tab. A grey accent would look switched off next to white labels, so
/// plain text colour takes its place.
fn selected_color(p: &Palette) -> Color32 {
    let [r, g, b, _] = p.accent.to_array();
    let (max, min) = (r.max(g).max(b) as f32, r.min(g).min(b) as f32);
    if max - min < 0.12 * max { p.text } else { p.accent }
}

/// Floating navigation: a glass capsule for the main sections and a separate round settings
/// button. The selected tab rests on a flat light pill. Selecting another tab, holding the selected one,
/// or dragging all use the same clear lens; it lies above the bar and bends its icons and labels.
/// `page` is the layer below, and `runtime` copies it and the bar for the glass.
pub fn floating_nav(ui: &mut Ui, p: &Palette, runtime: Option<&glass::Runtime>, page: egui::LayerId, items: &[(Ic, &str)], selected: usize, settings: bool) -> Option<usize> {
    let mut picked = None;
    let total = ui.available_width();
    let height = 66.0;
    let pill = Rect::from_min_size(ui.cursor().min, vec2(total - 78.0, height));
    let round = Rect::from_min_size(pos2(pill.right() + 12.0, pill.top()), vec2(height, height));
    ui.allocate_rect(pill.union(round), Sense::hover());
    let bar_resp = ui.interact(pill, ui.id().with("nav-bar"), Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let id = ui.id().with("nav-state");
    let ctx = ui.ctx().clone();
    let now = ctx.input(|i| i.time);
    let n = items.len().max(1);
    let slot = pill.width() / n as f32;
    let gap = 6.0;
    let pill_w = (slot - gap * 2.0).max(0.0);
    let pill_h = (height - gap * 2.0).max(0.0);
    let sel = selected.min(n - 1);
    let sel_center = sel as f32 * slot + slot / 2.0;
    let center_of = |i: usize| i as f32 * slot + slot / 2.0;
    let index_at = |local_x: f32| ((local_x / slot.max(1.0)).floor() as i32).clamp(0, n as i32 - 1) as usize;
    let clamp_x = |x: f32| nav_rubber(x, slot / 2.0, (n as f32 - 0.5) * slot);

    let mut state: NavState = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    let dt = if state.last_time == 0.0 { 0.0 } else { ((now - state.last_time) as f32).clamp(0.0, 0.05) };
    state.last_time = now;
    if !state.prepared || (state.bar_width - pill.width()).abs() > 0.5 {
        state.center = Spring { x: sel_center, v: 0.0 };
        state.press = Spring::default(); state.stretch = Spring::default(); state.bud = Spring { x: 1.0, v: 0.0 };
        state.center_goal = sel_center; state.bar_width = pill.width();
        state.prepared = true; state.lens_held = false; state.lens_dragging = false; state.touch = None;
    }
    if state.last_selected != Some(sel) {
        if !state.lens_held && !state.lens_dragging { state.center_goal = sel_center; }
        state.last_selected = Some(sel);
    }

    // ---- pointer handling: press the selected tab to open at once, hold another 100 ms or drag
    // more than 4 dp to grow the lens under the pointer; drag follows; release selects.
    let down = bar_resp.is_pointer_button_down_on();
    let pointer = ctx.input(|i| i.pointer.interact_pos()).or_else(|| ctx.input(|i| i.pointer.latest_pos()));
    let local = pointer.map(|p| p.x - pill.left());
    if down {
        let x = local.unwrap_or(pill.center().x - pill.left());
        if state.touch.is_none() {
            let index = index_at(x);
            let opened = index == sel;
            state.touch = Some(NavTouch { down_x: x, last_x: x, down_index: index, last_hover: index, opened, moved: false, hold_until: if opened { None } else { Some(now + NAV_HOLD) } });
            if opened { state.lens_held = true; state.lens_dragging = false; state.center_goal = center_of(index); }
        }
        let touch = state.touch.as_mut().unwrap();
        let ax = clamp_x(x);
        // HOLD elapsed on another option: glass grows out of the press.
        if !touch.opened && touch.hold_until.is_some_and(|deadline| now >= deadline) {
            state.center = Spring { x: ax, v: 0.0 }; state.center_goal = ax;
            state.press = Spring { x: 1.0, v: 0.0 }; state.bud = Spring { x: 0.0, v: 0.0 };
            state.lens_held = true; state.lens_dragging = false;
            touch.opened = true; touch.hold_until = None; touch.last_hover = index_at(ax);
            state.echo_center = center_of(sel); state.echo_start = now;
        }
        // DRAG past 4 dp opens the lens too.
        if !touch.moved && (x - touch.down_x).abs() > 4.0 {
            touch.moved = true;
            if !touch.opened {
                state.center = Spring { x: ax, v: 0.0 }; state.center_goal = ax;
                state.press = Spring { x: 1.0, v: 0.0 }; state.bud = Spring { x: 0.0, v: 0.0 };
                state.lens_held = true; touch.opened = true;
                state.echo_center = center_of(sel); state.echo_start = now;
            }
            state.lens_dragging = true; touch.hold_until = None;
        }
        if touch.opened {
            if touch.moved {
                state.center_goal = ax;
                let hover = index_at(ax);
                if hover != touch.last_hover { touch.last_hover = hover; }
            }
            touch.last_x = x;
        }
    } else if let Some(touch) = state.touch.take() {
        let x = local.unwrap_or(touch.last_x);
        let hover = index_at(clamp_x(x));
        if touch.opened {
            state.lens_held = false; state.lens_dragging = false;
            state.center_goal = center_of(hover);
            if hover != sel { picked = Some(hover); }
        } else if touch.down_index != sel && (x - touch.down_x).abs() <= 4.0 && touch.hold_until.is_none_or(|d| now < d) {
            // A quick tap (before the hold): select at once, the lens slides over.
            state.center_goal = center_of(touch.down_index);
            picked = Some(touch.down_index);
        } else { state.center_goal = center_of(sel); }
    }
    // egui-reported click for presses that begin and end between two frames.
    if picked.is_none() && bar_resp.clicked() {
        if let Some(pos) = bar_resp.interact_pointer_pos() {
            let index = index_at((pos.x - pill.left()).clamp(0.0, slot * n as f32));
            if index != sel { state.center_goal = center_of(index); picked = Some(index); }
        }
    }

    // ---- springs: press 16/0.6, slide 14/0.75, drag 40/0.999. Only while moving.
    let dragging = state.lens_dragging;
    let center_moving = state.center.step(state.center_goal, if dragging { 40.0 } else { 14.0 }, if dragging { 0.999 } else { 0.75 }, dt);
    let traveling = !dragging && (state.center.x - state.center_goal).abs() > slot * NAV_TRAVEL_THRESHOLD;
    let open_target = if state.lens_held || traveling { 1.0 } else { 0.0 };
    let press_moving = state.press.step(open_target, 16.0, 0.6, dt);
    let bud_moving = state.bud.step(1.0, 16.0, 0.6, dt);
    let stretch_moving = state.stretch.step(nav_stretch(state.center.v), 24.0, 0.5, dt);

    let press_clear = state.press.x.clamp(0.0, 1.0);
    let press_swell = state.press.x.clamp(0.0, 1.15);
    let bud_scale = state.bud.x.clamp(0.0, 1.15);
    let pull = state.stretch.x.clamp(-0.3, 1.1) * press_clear;
    let lens_index = index_at(state.center.x);
    let lens_shown = state.lens_held || traveling || state.press.x > 0.5;
    let active_index = if lens_shown { Some(lens_index) } else if settings { None } else { Some(sel) };
    let bubble_target = if settings && !state.lens_held && state.press.x < 0.01 { 0.0 } else { 1.0 };
    let bubble = ctx.animate_value_with_time(ui.id().with("nav-bubble"), bubble_target, 0.16);
    let echo = ((now - state.echo_start) / 0.14).clamp(0.0, 1.0);
    if echo < 1.0 { ctx.request_repaint(); }

    // ---- paint: the bar, the resting pill, icons and labels, then the lens above all of them.
    let real = glass::enabled();
    if real { glass::paint(ui, pill, &glass::bar(p, 0.0)); }
    else { ui.painter().rect(pill, CornerRadius::same(33), p.glass_high, Stroke::new(1.0_f32, p.stroke), egui::StrokeKind::Inside); }
    let white = |a: f32| Color32::from_white_alpha((a.clamp(0.0, 1.0) * 255.0) as u8);
    if echo < 1.0 && pill_w > 0.0 {
        let r = Rect::from_center_size(pos2(pill.left() + state.echo_center, pill.center().y), vec2(pill_w, pill_h));
        ui.painter().rect_filled(r, CornerRadius::same(27), white(NAV_REST * (1.0 - echo) as f32));
    }
    let shown = state.prepared && pill_w > 0.0 && pill_h > 0.0;
    if shown && bubble > 0.001 {
        let r = Rect::from_center_size(pos2(pill.left() + state.center.x, pill.center().y), vec2(pill_w, pill_h));
        ui.painter().rect_filled(r, CornerRadius::same(27), white(NAV_REST * bubble * (1.0 - press_clear)));
    }
    for (i, (icon, text)) in items.iter().enumerate() {
        let r = Rect::from_min_size(pos2(pill.left() + i as f32 * slot, pill.top()), vec2(slot, pill.height()));
        let active = active_index == Some(i);
        let t = ctx.animate_value_with_time(ui.id().with(("nav-active", i)), if active { 1.0 } else { 0.0 }, 0.15);
        let icon_color = lerp(lerp(p.text, p.muted, 0.35), selected_color(p), t);
        let label_color = icon_color;
        let g = line(ui, text, font_m(11.5), label_color, slot - 6.0);
        let total_h = 21.0 + 3.0 + g.size().y;
        let top = r.center().y - total_h / 2.0;
        icons::at(ui.painter(), pos2(r.center().x, top + 10.5), 21.0, *icon, icon_color);
        ui.painter().galley(pos2(r.center().x - g.size().x / 2.0, top + 24.0), g, label_color);
    }
    if shown && press_clear > 0.01 {
        let w = pill_w * (1.0 + NAV_TRAVEL_W * press_swell + NAV_STRETCH_W * pull) * bud_scale;
        let h = pill_h * (1.0 + NAV_TRAVEL_H * press_swell - NAV_STRETCH_H * pull) * bud_scale;
        let lens = Rect::from_center_size(pos2(pill.left() + state.center.x, pill.center().y), vec2(w, h));
        match runtime.filter(|_| real) {
            Some(rt) => {
                rt.capture(ui, glass::Source::Bar, &[page, ui.layer_id()], lens.expand(40.0), false, p.bg);
                glass::paint(ui, lens, &glass::lens(p, press_clear));
            }
            None => { ui.painter().rect(lens, CornerRadius::same(27), white(NAV_REST * press_clear), Stroke::new(1.0_f32, white(0.3 * press_clear)), egui::StrokeKind::Inside); }
        }
    }

    // ---- the separate settings circle
    let settings_resp = ui.interact(round, ui.id().with("nav-settings"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(crate::tr!("Настройки", "Settings"));
    let sp = glass::press(&ctx, settings_resp.id, settings_resp.is_pointer_button_down_on());
    let sr = Rect::from_center_size(round.center(), round.size() * (1.0 + 0.04 * sp));
    if glass::enabled() {
        glass::paint(ui, sr, &glass::bar(p, sp));
        let rest = ctx.animate_bool_with_time(ui.id().with("nav-settings-rest"), settings, 0.16);
        ui.painter().circle_filled(round.center(), height / 2.0 - gap, Color32::from_white_alpha((NAV_REST * rest * 255.0) as u8));
    } else {
        ui.painter().circle(round.center(), 33.0, if settings { p.accent } else { p.glass_high }, Stroke::new(1.0_f32, p.stroke));
        if settings_resp.hovered() && !settings { ui.painter().circle_filled(round.center(), 32.0, alpha(p.text, 0.05)); }
    }
    icons::at(ui.painter(), round.center(), 24.0, Ic::Settings, if !settings { lerp(p.text, p.muted, 0.35) } else if glass::enabled() { selected_color(p) } else { p.on_accent });
    if settings_resp.clicked() { picked = Some(usize::MAX); }

    if center_moving || press_moving || bud_moving || stretch_moving || down || state.lens_held || state.lens_dragging {
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(id, state));
    picked
}

/// Live speed: download as a filled area, upload as a line (the last 60 seconds).
pub fn speed_chart(ui: &mut Ui, p: &Palette, samples: &[(i64, i64)], height: f32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let painter = ui.painter();
    for i in 1..=3 { let y = rect.top() + rect.height() * i as f32 / 4.0; painter.hline(rect.x_range(), y, Stroke::new(1.0_f32, p.stroke)); }
    if samples.len() < 2 { return rect; }
    let n = 60.0;
    let max = samples.iter().map(|s| s.0.max(s.1)).max().unwrap_or(0).max(16 * 1024) as f32 * 1.15;
    let step = rect.width() / (n - 1.0);
    let offset = (n - samples.len() as f32) * step;
    let y = |v: i64| rect.bottom() - (v as f32 / max) * rect.height();
    let down: Vec<egui::Pos2> = samples.iter().enumerate().map(|(i, s)| pos2(rect.left() + offset + i as f32 * step, y(s.0))).collect();
    let up: Vec<egui::Pos2> = samples.iter().enumerate().map(|(i, s)| pos2(rect.left() + offset + i as f32 * step, y(s.1))).collect();
    // Area under the download line, fading downwards.
    let mut mesh = egui::Mesh::default();
    for (i, pt) in down.iter().enumerate() {
        mesh.colored_vertex(*pt, alpha(p.accent, 0.35 * ((rect.bottom() - pt.y) / rect.height()).clamp(0.15, 1.0)));
        mesh.colored_vertex(pos2(pt.x, rect.bottom()), Color32::TRANSPARENT);
        if i > 0 { let b = (i as u32 - 1) * 2; mesh.add_triangle(b, b + 1, b + 2); mesh.add_triangle(b + 1, b + 3, b + 2); }
    }
    painter.add(mesh);
    painter.add(egui::Shape::line(down, Stroke::new(2.5_f32, p.accent)));
    painter.add(egui::Shape::line(up, Stroke::new(1.6_f32, alpha(p.text, 0.7))));
    rect
}

/// Daily totals as rounded bars, today in full accent.
pub fn day_bars(ui: &mut Ui, p: &Palette, days: &[(String, i64)], height: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let max = days.iter().map(|d| d.1).max().unwrap_or(0).max(1) as f32;
    let slot = rect.width() / days.len().max(1) as f32; let bar = slot * 0.56;
    for (i, (_, v)) in days.iter().enumerate() {
        let h = (*v as f32 / max * rect.height()).max(4.0);
        let r = Rect::from_min_size(pos2(rect.left() + i as f32 * slot + (slot - bar) / 2.0, rect.bottom() - h), vec2(bar, h));
        let c = if *v > 0 { alpha(p.accent, if i + 1 == days.len() { 1.0 } else { 0.55 }) } else { p.glass_high };
        ui.painter().rect_filled(r, CornerRadius::same((bar / 2.0).min(255.0) as u8), c);
    }
    let (labels, _) = ui.allocate_exact_size(vec2(rect.width(), 16.0), Sense::hover());
    for (i, (d, _)) in days.iter().enumerate() {
        if i % 2 == 1 { ui.painter().text(pos2(labels.left() + i as f32 * slot + slot / 2.0, labels.center().y), Align2::CENTER_CENTER, d, font(10.5), p.faint); }
    }
}

