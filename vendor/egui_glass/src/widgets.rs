use egui::{InnerResponse, Margin, Rect, Sense, Shape, Ui};

use crate::renderer::GlassCallback;
use crate::GlassStyle;

/// Paints a glass surface filling `rect`.
pub fn paint_glass(ui: &Ui, rect: Rect, style: &GlassStyle) {
    ui.painter().add(glass_shape(ui, rect, style));
}

fn glass_shape(ui: &Ui, rect: Rect, style: &GlassStyle) -> Shape {
    let margin = if style.shadow > 0.0 { style.shadow_radius * 1.5 } else { 1.0 };
    let callback = GlassCallback::new(rect, *style, ui.ctx().cumulative_pass_nr());
    Shape::Callback(egui_wgpu::Callback::new_paint_callback(rect.expand(margin), callback))
}

/// A glass container: card, dialog, message.
pub struct Glass {
    style: GlassStyle,
    inner_margin: Margin,
}

impl Glass {
    pub fn new(style: GlassStyle) -> Self {
        Self { style, inner_margin: Margin::same(16) }
    }

    /// Sets the space between the glass edge and its contents.
    pub fn inner_margin(mut self, margin: impl Into<Margin>) -> Self {
        self.inner_margin = margin.into();
        self
    }

    /// Lays out the contents and paints glass behind them.
    pub fn show<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let background = ui.painter().add(Shape::Noop);
        let max_rect = ui.available_rect_before_wrap() - self.inner_margin;
        let mut content = ui.new_child(egui::UiBuilder::new().max_rect(max_rect));
        let inner = add_contents(&mut content);
        let rect = content.min_rect() + self.inner_margin;
        ui.painter().set(background, glass_shape(ui, rect, &self.style));
        let response = ui.allocate_rect(rect, Sense::hover());
        InnerResponse::new(inner, response)
    }
}
