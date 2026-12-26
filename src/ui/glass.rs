//! Liquid Glass surfaces, the same materials as in Wraith for Android 0.15.
//!
//! `egui_glass` (vendor/egui_glass) paints them on the wgpu renderer. Every surface is clear and
//! refracts what is behind it: surfaces inside a page see the background, the navigation, dialogs and
//! messages see the whole page. The headless screenshot harness has no wgpu renderer and falls back
//! to translucent fills.

use super::theme::Palette;
use egui::{Color32, Context, Id, LayerId, Rect, Ui};
pub use egui_glass::{GlassStyle, Source};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};

/// The wgpu renderer of one window.
pub struct Runtime { pub render: eframe::egui_wgpu::RenderState }

impl Runtime {
    pub fn new(render: eframe::egui_wgpu::RenderState) -> Self {
        egui_glass::init(&render, 1);
        Self { render }
    }
    /// Copies the shapes on `layers` that touch `region`; glass with this source refracts them.
    pub fn capture(&self, ui: &Ui, source: Source, layers: &[LayerId], region: Rect, blur: bool, clear: Color32) {
        egui_glass::capture(ui, &self.render, source, layers, region, blur, clear);
    }
}

/// None when eframe is not on wgpu.
pub fn init(cc: &eframe::CreationContext<'_>) -> Option<Runtime> { cc.wgpu_render_state.clone().map(Runtime::new) }

static ENABLED: AtomicBool = AtomicBool::new(false);
static MOVING: AtomicBool = AtomicBool::new(false);
thread_local! { static SOURCE: Cell<Source> = const { Cell::new(Source::Wallpaper) }; }

pub fn enabled() -> bool { ENABLED.load(Ordering::Relaxed) }
pub fn set_enabled(on: bool) { ENABLED.store(on, Ordering::Relaxed); }
/// Things move behind the glass: Matrix glyphs, rain, snow, stars. Only they are split into colours at
/// the rim; a gradient, a photo or a video is bent without a rainbow.
pub fn set_moving(on: bool) { MOVING.store(on, Ordering::Relaxed); }

/// Glass painted by `add` floats above the whole page (dialogs, messages, the navigation).
pub fn above_page<R>(add: impl FnOnce() -> R) -> R {
    struct Restore(Source);
    impl Drop for Restore { fn drop(&mut self) { SOURCE.with(|s| s.set(self.0)); } }
    let _restore = Restore(SOURCE.with(|s| s.replace(Source::Page)));
    add()
}

fn style(tint: Color32, tint_alpha: f32, press: f32) -> GlassStyle {
    GlassStyle {
        source: SOURCE.with(|s| s.get()),
        prism: if MOVING.load(Ordering::Relaxed) { 0.42 } else { 0.0 },
        tint: super::theme::alpha(tint, tint_alpha * (1.0 - 0.35 * press.clamp(0.0, 1.0))),
        press: press.clamp(0.0, 1.0),
        ..Default::default()
    }
}

/// Cards, rows and fields.
pub fn card(p: &Palette, radius: f32, press: f32) -> GlassStyle { GlassStyle { corner_radius: radius, ..style(p.glass_tint, 0.10, press) } }

/// Round buttons, pills and chips: the same material with a rim that fits the smaller shape.
pub fn control(p: &Palette, press: f32) -> GlassStyle { GlassStyle { corner_radius: f32::INFINITY, bezel: 17.0, bend: 0.42, ..style(p.glass_tint, 0.10, press) } }

/// A control filled with the accent; it still refracts.
pub fn accent_glass(p: &Palette, press: f32) -> GlassStyle { GlassStyle { tint: super::theme::alpha(p.accent, 0.78 * (1.0 - 0.35 * press.clamp(0.0, 1.0))), ..control(p, press) } }

/// A chip or badge with an explicit radius.
pub fn tile(p: &Palette, radius: f32, press: f32) -> GlassStyle { GlassStyle { corner_radius: radius, ..control(p, press) } }

/// The connect control: a large capsule with its own fill.
pub fn large(tint: Color32, tint_alpha: f32, press: f32) -> GlassStyle { GlassStyle { corner_radius: f32::INFINITY, bezel: 26.0, light: 0.60, ..style(tint, tint_alpha, press) } }

/// The navigation: page text passes under its labels, so it lets less light through.
pub fn bar(p: &Palette, press: f32) -> GlassStyle {
    GlassStyle { corner_radius: f32::INFINITY, bezel: 26.0, light: 0.40, source: Source::Page, shadow: 0.30, shadow_radius: 18.0, ..style(p.glass_tint, 0.12, press) }
}

/// The moving navigation lens. It always has a prism, because it passes over icons and labels.
pub fn lens(p: &Palette, press: f32) -> GlassStyle {
    GlassStyle { corner_radius: f32::INFINITY, bend: 0.32, prism: 0.36, light: 0.96, rim: 1.15, zoom: 1.04, source: Source::Bar, press: 0.0, opacity: (press * 3.0).min(1.0), ..style(p.glass_tint, 0.03, 0.0) }
}

/// Dialogs and messages lie on other text, so they keep a light frost.
pub fn sheet(p: &Palette, radius: f32) -> GlassStyle {
    GlassStyle { corner_radius: radius, blur: 10.0, bezel: 28.0, light: 0.42, source: Source::Page, shadow: 0.35, shadow_radius: 30.0, shadow_offset: 8.0, ..style(p.glass_tint, 0.30, 0.0) }
}

/// Paints one glass surface. The caller draws the content on top.
pub fn paint(ui: &Ui, rect: Rect, style: &GlassStyle) {
    let mut style = *style;
    if style.press > 0.0 && style.touch.is_none() { style.touch = ui.input(|i| i.pointer.latest_pos()).filter(|at| rect.contains(*at)); }
    egui_glass::paint_glass(ui, rect, &style);
}

/// Animated press amount for a control, 0 at rest and 1 while held.
pub fn press(ctx: &Context, id: Id, pressed: bool) -> f32 {
    ctx.animate_bool_with_time_and_easing(id.with("glass-press"), pressed, 0.22, egui::emath::easing::cubic_out)
}

/// The slightly swollen glass rectangle under the pointer. The hit area stays the original rect.
pub fn swell(rect: Rect, t: f32) -> Rect {
    rect.expand2(egui::vec2(rect.width() * 0.012 * t, rect.height() * 0.026 * t))
}
