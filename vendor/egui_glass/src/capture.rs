//! Copies what egui has already drawn into a texture that glass can refract.
//!
//! The shapes of the chosen layers are tessellated a second time and rendered off screen just before
//! the frame itself, so the copy never lags behind. Their textures belong to the app's renderer; the
//! off-screen renderers borrow them.

use std::collections::HashMap;
use std::sync::Mutex;

use egui::{epaint::Primitive, ClippedPrimitive, Color32, LayerId, Rect, Shape, TextureId, Ui};
use egui_wgpu::{CallbackResources, CallbackTrait, RenderState, ScreenDescriptor};

use crate::mipgen::Pyramid;
use crate::renderer::GlassResources;
use crate::Source;

/// The off-screen renderers draw gamma-encoded colours, exactly as egui does on screen.
pub(crate) const TARGET: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// Makes the current content of `layers` (bottom first) the picture behind glass with this `source`.
///
/// Call it after that content and before the glass, on a layer that is painted no later than the
/// glass. Only shapes that touch `region` are copied. `mips` is needed for glass with a blur.
/// A texture that is new in this frame shows up in the next one.
pub fn capture(ui: &Ui, render_state: &RenderState, source: Source, layers: &[LayerId], region: Rect, mips: bool, clear: Color32) {
    let ctx = ui.ctx();
    let shapes: Vec<_> = ctx.graphics(|graphics| {
        layers
            .iter()
            .filter_map(|layer| graphics.get(*layer))
            .flat_map(|list| list.all_entries())
            .filter(|entry| !matches!(entry.shape, Shape::Noop) && entry.shape.visual_bounding_rect().intersect(entry.clip_rect).intersects(region))
            .cloned()
            .collect()
    });
    let mut primitives = ctx.tessellate(shapes, ctx.pixels_per_point());
    let mut textures: HashMap<TextureId, wgpu::Texture> = HashMap::new();
    {
        let renderer = render_state.renderer.read();
        primitives.retain(|primitive| {
            let Primitive::Mesh(mesh) = &primitive.primitive else { return true };
            if textures.contains_key(&mesh.texture_id) {
                return true;
            }
            let Some(texture) = renderer.texture(&mesh.texture_id).and_then(|t| t.texture.clone()) else { return false };
            textures.insert(mesh.texture_id, texture);
            true
        });
    }
    let frame = Frame { primitives, textures, clear, mips };
    let callback = CaptureCallback { source, frame: Mutex::new(Some(frame)) };
    ui.painter().add(Shape::Callback(egui_wgpu::Callback::new_paint_callback(region.intersect(ui.clip_rect()), callback)));
}

struct Frame {
    primitives: Vec<ClippedPrimitive>,
    textures: HashMap<TextureId, wgpu::Texture>,
    clear: Color32,
    mips: bool,
}

struct CaptureCallback {
    source: Source,
    /// Taken by the first renderer that prepares it. A capture of a layer with another capture in it
    /// meets that one again, already empty.
    frame: Mutex<Option<Frame>>,
}

impl CallbackTrait for CaptureCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: &ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(mut frame) = self.frame.lock().ok().and_then(|mut f| f.take()) else { return Vec::new() };
        let [w, h] = screen.size_in_pixels;
        if w == 0 || h == 0 {
            return Vec::new();
        }
        let Some(glass) = resources.get::<GlassResources>() else { return Vec::new() };
        let (mipgen, below) = (glass.mipgen.clone(), glass.views());
        let Some(captures) = resources.get_mut::<Captures>() else { return Vec::new() };
        let capture = &mut captures.0[self.source as usize];

        capture.borrow_textures(device, &frame.textures);
        for primitive in &mut frame.primitives {
            if let Primitive::Mesh(mesh) = &mut primitive.primitive {
                if let Some((_, id)) = capture.textures.get(&mesh.texture_id) {
                    mesh.texture_id = *id;
                }
            }
        }
        if capture.target.as_ref().is_none_or(|t| t.size != [w, h]) {
            capture.target = Some(mipgen.create(device, w, h, wgpu::TextureUsages::empty()));
        }
        let Some(target) = &capture.target else { return Vec::new() };
        if let Some(inner) = capture.renderer.callback_resources.get_mut::<GlassResources>() {
            inner.set_views(below);
        }
        let commands = capture.renderer.update_buffers(device, queue, encoder, &frame.primitives, screen);
        {
            let [r, g, b, _] = frame.clear.to_normalized_gamma_f32();
            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("egui_glass_capture"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &target.gamma_view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color { r: r as f64, g: g as f64, b: b as f64, a: 1.0 }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    ..Default::default()
                })
                .forget_lifetime();
            capture.renderer.render(&mut pass, &frame.primitives, screen);
        }
        if frame.mips {
            mipgen.generate(encoder, target);
        }
        let (view, serial) = (target.sample_view.clone(), target.serial);
        let max_lod = if frame.mips { target.mip_levels().saturating_sub(1) as f32 } else { 0.0 };
        if let Some(glass) = resources.get_mut::<GlassResources>() {
            glass.set_view(self.source, view, max_lod, serial);
        }
        commands
    }

    fn paint(&self, _info: egui::PaintCallbackInfo, _pass: &mut wgpu::RenderPass<'static>, _resources: &CallbackResources) {}
}

/// One off-screen renderer for each [`Source`]. Lives in egui-wgpu's `CallbackResources`.
pub(crate) struct Captures([Capture; 3]);

impl Captures {
    pub fn new(render_state: &RenderState) -> Self {
        Self([1, 2, 3].map(|level| {
            let options = egui_wgpu::RendererOptions::default();
            let mut renderer = egui_wgpu::Renderer::new(&render_state.device, TARGET, options);
            renderer.callback_resources.insert(GlassResources::new(&render_state.device, &render_state.queue, TARGET, 1, level));
            Capture { renderer, textures: HashMap::new(), target: None }
        }))
    }
}

struct Capture {
    renderer: egui_wgpu::Renderer,
    /// Texture id in the app -> the texture and its id in this renderer.
    textures: HashMap<TextureId, (wgpu::Texture, TextureId)>,
    target: Option<Pyramid>,
}

impl Capture {
    fn borrow_textures(&mut self, device: &wgpu::Device, wanted: &HashMap<TextureId, wgpu::Texture>) {
        let renderer = &mut self.renderer;
        self.textures.retain(|id, (texture, own)| {
            let keep = wanted.get(id).is_some_and(|t| t == texture);
            if !keep {
                renderer.free_texture(own);
            }
            keep
        });
        for (id, texture) in wanted {
            self.textures.entry(*id).or_insert_with(|| {
                let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
                (texture.clone(), renderer.register_native_texture(device, &view, wgpu::FilterMode::Linear))
            });
        }
    }
}
