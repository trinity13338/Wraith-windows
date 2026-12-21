//! Liquid Glass integration for the Linux window.
//!
//! The surfaces themselves are painted by `egui_glass` on the wgpu renderer: each glass shape
//! samples, blurs and refracts a live copy of the app background. The headless screenshot harness
//! has no wgpu render context, and video backgrounds (a decoded texture the off-screen copy cannot
//! see) fall back to the legacy translucent surfaces, exactly like Android before API 31.

use super::theme::{alpha, lerp, Palette};
use egui::{Color32, Context, Id, Rect, Ui};
use egui_glass::{paint_glass, GlassStyle};
use std::sync::atomic::{AtomicBool, Ordering};

/// The wgpu renderer state and its live backdrop, kept for the life of one window.
pub struct Runtime {
    pub live: egui_glass::LiveBackdrop,
    pub render: eframe::egui_wgpu::RenderState,
    /// (photo stamp, blur key) of the static backdrop uploaded for photo mode.
    pub photo: Option<(u64, i32)>,
}

/// Creates the Liquid Glass renderer resources. None when eframe is not on wgpu (the headless
/// screenshot harness has no render state, and then the legacy translucent surfaces are used).
pub fn init(cc: &eframe::CreationContext<'_>, fonts: egui::FontDefinitions) -> Option<Runtime> {
    let render = cc.wgpu_render_state.as_ref()?.clone();
    egui_glass::init(&render, 1);
    let live = egui_glass::LiveBackdrop::new(&render, Some(fonts));
    Some(Runtime { live, render, photo: None })
}

/// True when glass surfaces may sample a live or static backdrop in this frame.
static ENABLED: AtomicBool = AtomicBool::new(false);

pub fn enabled() -> bool { ENABLED.load(Ordering::Relaxed) }
pub fn set_enabled(on: bool) { ENABLED.store(on, Ordering::Relaxed); }

/// Dark glass derived from Wraith's palette. `press` is the animated press amount (0 at rest):
/// the tint clears, the rim brightens and the glass gains a little light, as on Android.
pub fn style(_p: &Palette, radius: f32, tint: Color32, press: f32) -> GlassStyle {
    let t = press.clamp(0.0, 1.25);
    let mut tint = tint;
    let [r, g, b, a] = tint.to_srgba_unmultiplied();
    tint = Color32::from_rgba_unmultiplied(r, g, b, (a as f32 * (1.0 - 0.55 * t).clamp(0.0, 1.0)).round() as u8);
    GlassStyle {
        corner_radius: radius,
        corner_smoothing: 0.6,
        blur: 10.0,
        refraction: 16.0,
        edge_width: 12.0,
        chromatic: 0.25,
        tint,
        brightness: 0.94 + 0.08 * t,
        saturation: 1.08,
        specular: (0.34 + 0.42 * t).min(1.0),
        border: (0.36 + 0.24 * t).min(1.0),
        shadow: 0.22,
        shadow_radius: 20.0,
        shadow_offset: 5.0,
        shadow_spread: 0.0,
    }
}

/// A card or group: dark frosted glass with a soft shadow.
pub fn card(p: &Palette, radius: f32, press: f32) -> GlassStyle {
    style(p, radius, alpha(lerp(p.surface, p.bg, 0.30), 0.60), press)
}

/// A capsule surface (nav bar, chips, buttons, fields): a little clearer and deeper lensing.
pub fn control(p: &Palette, press: f32) -> GlassStyle {
    let mut s = style(p, f32::INFINITY, alpha(lerp(p.surface_high, p.bg, 0.22), 0.72), press);
    s.blur = 8.0; s.refraction = 18.0; s.edge_width = 14.0; s.chromatic = 0.30;
    s.shadow = 0.16; s.shadow_radius = 16.0; s.shadow_offset = 4.0;
    s
}

/// An accent-filled glass control. It still refracts at the rim while staying accent-coloured.
pub fn accent_glass(p: &Palette, press: f32) -> GlassStyle {
    let mut s = style(p, f32::INFINITY, alpha(p.accent, 0.92), press);
    s.blur = 8.0; s.refraction = 18.0; s.edge_width = 14.0; s.chromatic = 0.30;
    s.shadow = 0.16; s.shadow_radius = 16.0; s.shadow_offset = 4.0;
    s
}

/// A small dark glass badge/tile with an explicit radius.
pub fn tile(p: &Palette, radius: f32, press: f32) -> GlassStyle {
    let mut s = style(p, radius, alpha(lerp(p.surface_high, p.bg, 0.15), 0.74), press);
    s.blur = 6.0; s.refraction = 12.0; s.edge_width = 9.0;
    s.shadow = 0.12; s.shadow_radius = 14.0; s.shadow_offset = 3.0;
    s
}

/// Paint one glass surface. The caller keeps drawing the content/icon/text on top.
pub fn paint(ui: &Ui, rect: Rect, style: &GlassStyle) {
    paint_glass(ui, rect, style);
}

/// Animated press amount for a control, 0 at rest and 1 while held. egui requests repaint while
/// it animates, so the transparency/bloom eases out over a few frames.
pub fn press(ctx: &Context, id: Id, pressed: bool) -> f32 {
    ctx.animate_bool_with_time_and_easing(id.with("glass-press"), pressed, 0.22, egui::emath::easing::cubic_out)
}

/// The slightly swollen glass rectangle under the pointer. The hit area stays the original rect.
pub fn swell(rect: Rect, t: f32) -> Rect {
    rect.expand2(egui::vec2(rect.width() * 0.012 * t, rect.height() * 0.026 * t))
}
