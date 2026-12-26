use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use egui::Rect;
use egui_wgpu::{CallbackResources, CallbackTrait, RenderState, ScreenDescriptor};

use crate::capture::Captures;
use crate::mipgen::MipGen;
use crate::{GlassStyle, Source};

const SLOT_SIZE: u64 = 256; // >= min_uniform_buffer_offset_alignment on all backends
const INITIAL_SLOTS: u32 = 64;
/// The app's own renderer and the three off-screen ones each prepare the same callbacks.
const LEVELS: usize = 4;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    rect_min: [f32; 2],
    rect_max: [f32; 2],
    screen: [f32; 2],
    touch: [f32; 2],
    tint: [f32; 4],
    radius: f32,
    blur: f32,
    bezel: f32,
    shift: f32,
    prism: f32,
    light: f32,
    rim: f32,
    press: f32,
    zoom: f32,
    opacity: f32,
    line: f32,
    max_lod: f32,
    shadow: f32,
    shadow_radius: f32,
    shadow_offset: f32,
    srgb_out: f32,
}

/// A picture that glass can refract.
#[derive(Clone)]
pub(crate) struct View {
    view: wgpu::TextureView,
    max_lod: f32,
    serial: u64,
}

struct Bound {
    group: wgpu::BindGroup,
    /// Serials of the view and of the uniform buffer it was made for.
    made_for: (u64, u64),
}

/// GPU state shared by the glass surfaces of one renderer. Lives in egui-wgpu's `CallbackResources`.
pub(crate) struct GlassResources {
    pub(crate) mipgen: Arc<MipGen>,
    level: usize,
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    placeholder: View,
    views: [Option<View>; 3],
    bound: [Option<Bound>; 3],
    uniforms: wgpu::Buffer,
    uniforms_serial: u64,
    capacity: u32,
    next_slot: u32,
    last_pass: u64,
    srgb_out: bool,
}

impl GlassResources {
    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat, msaa_samples: u32, level: usize) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("glass.wgsl"));
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::FRAGMENT, ty, count: None };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("egui_glass"),
            entries: &[
                entry(0, wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<Uniforms>() as u64),
                }),
                entry(1, wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                }),
                entry(2, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("egui_glass"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("egui_glass"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs_main"), buffers: &[], compilation_options: Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState { count: msaa_samples.max(1), ..Default::default() },
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("egui_glass"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        // Dark until the first capture.
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("egui_glass_placeholder"),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            &[11, 10, 16, 255],
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4), rows_per_image: Some(1) },
            wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        );
        Self {
            mipgen: Arc::new(MipGen::new(device)),
            level,
            pipeline,
            layout,
            sampler,
            placeholder: View { view: texture.create_view(&Default::default()), max_lod: 0.0, serial: 0 },
            views: [None, None, None],
            bound: [None, None, None],
            uniforms: Self::create_uniforms(device, INITIAL_SLOTS),
            uniforms_serial: 0,
            capacity: INITIAL_SLOTS,
            next_slot: 0,
            last_pass: u64::MAX,
            srgb_out: format.is_srgb(),
        }
    }

    fn create_uniforms(device: &wgpu::Device, slots: u32) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("egui_glass_uniforms"),
            size: SLOT_SIZE * slots as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        })
    }

    pub(crate) fn views(&self) -> [Option<View>; 3] {
        self.views.clone()
    }

    pub(crate) fn set_views(&mut self, views: [Option<View>; 3]) {
        self.views = views;
    }

    pub(crate) fn set_view(&mut self, source: Source, view: wgpu::TextureView, max_lod: f32, serial: u64) {
        self.views[source as usize] = Some(View { view, max_lod, serial });
    }

    /// Hands out the next uniform slot for this pass, growing the buffer if needed.
    /// Earlier slots of this pass are copied over so their callbacks still paint.
    fn alloc_slot(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, pass_nr: u64) -> u32 {
        if self.last_pass != pass_nr {
            self.last_pass = pass_nr;
            self.next_slot = 0;
        }
        if self.next_slot >= self.capacity {
            let old = std::mem::replace(&mut self.uniforms, Self::create_uniforms(device, self.capacity * 2));
            encoder.copy_buffer_to_buffer(&old, 0, &self.uniforms, 0, SLOT_SIZE * self.capacity as u64);
            self.capacity *= 2;
            self.uniforms_serial += 1;
        }
        let slot = self.next_slot;
        self.next_slot += 1;
        slot
    }

    /// Binds the picture of `source`, or the wallpaper while that one does not exist yet.
    /// Returns its highest mip level.
    fn bind(&mut self, device: &wgpu::Device, source: Source) -> f32 {
        let index = source as usize;
        let view = self.views[index].as_ref().or(self.views[0].as_ref()).unwrap_or(&self.placeholder);
        let made_for = (view.serial, self.uniforms_serial);
        if self.bound[index].as_ref().is_none_or(|b| b.made_for != made_for) {
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("egui_glass"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                            buffer: &self.uniforms,
                            offset: 0,
                            size: wgpu::BufferSize::new(std::mem::size_of::<Uniforms>() as u64),
                        }),
                    },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view.view) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                ],
            });
            self.bound[index] = Some(Bound { group, made_for });
        }
        view.max_lod
    }
}

/// Registers glass with egui-wgpu. Call once per renderer.
/// `msaa_samples` must match `NativeOptions::multisampling` (0 or 1 when unset).
pub fn init(render_state: &RenderState, msaa_samples: u32) {
    let glass = GlassResources::new(&render_state.device, &render_state.queue, render_state.target_format, msaa_samples, 0);
    let captures = Captures::new(render_state);
    let mut renderer = render_state.renderer.write();
    renderer.callback_resources.insert(glass);
    renderer.callback_resources.insert(captures);
}

/// One glass surface. See [`crate::paint_glass`].
pub(crate) struct GlassCallback {
    rect: Rect,
    style: GlassStyle,
    pass_nr: u64,
    slots: [AtomicU32; LEVELS],
}

impl GlassCallback {
    pub fn new(rect: Rect, style: GlassStyle, pass_nr: u64) -> Self {
        Self { rect, style, pass_nr, slots: Default::default() }
    }

    fn uniforms(&self, screen: &ScreenDescriptor, srgb_out: bool, max_lod: f32) -> Uniforms {
        let (s, ppp) = (&self.style, screen.pixels_per_point);
        let half = 0.5 * self.rect.width().min(self.rect.height());
        // The two rims must never meet, or the middle would have no calm area.
        let bezel = s.bezel.min(half * 0.84);
        let touch = s.touch.unwrap_or(self.rect.center());
        // Color32 is premultiplied; the shader mixes towards straight colours.
        let [r, g, b, a] = s.tint.to_normalized_gamma_f32();
        Uniforms {
            rect_min: [self.rect.min.x * ppp, self.rect.min.y * ppp],
            rect_max: [self.rect.max.x * ppp, self.rect.max.y * ppp],
            screen: screen.size_in_pixels.map(|v| v as f32),
            touch: [touch.x * ppp, touch.y * ppp],
            tint: if a > 0.0 { [r / a, g / a, b / a, a] } else { [0.0; 4] },
            radius: s.corner_radius.clamp(0.0, half) * ppp,
            blur: s.blur * ppp,
            bezel: bezel * ppp,
            shift: s.bend * bezel * ppp,
            prism: s.prism,
            light: s.light,
            rim: s.rim,
            press: s.press.clamp(0.0, 1.0),
            zoom: s.zoom.max(0.1),
            opacity: s.opacity.clamp(0.0, 1.0),
            line: ppp,
            max_lod,
            shadow: s.shadow,
            shadow_radius: s.shadow_radius.max(0.01) * ppp,
            shadow_offset: s.shadow_offset * ppp,
            srgb_out: srgb_out as u32 as f32,
        }
    }
}

impl CallbackTrait for GlassCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: &ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(res) = resources.get_mut::<GlassResources>() else { return Vec::new() };
        let slot = res.alloc_slot(device, encoder, self.pass_nr);
        self.slots[res.level].store(slot, Ordering::Relaxed);
        let max_lod = res.bind(device, self.style.source);
        let uniforms = self.uniforms(screen, res.srgb_out, max_lod);
        queue.write_buffer(&res.uniforms, SLOT_SIZE * slot as u64, bytemuck::bytes_of(&uniforms));
        Vec::new()
    }

    fn paint(&self, _info: egui::PaintCallbackInfo, pass: &mut wgpu::RenderPass<'static>, resources: &CallbackResources) {
        let Some(res) = resources.get::<GlassResources>() else { return };
        let Some(bound) = &res.bound[self.style.source as usize] else { return };
        let offset = (SLOT_SIZE * self.slots[res.level].load(Ordering::Relaxed) as u64) as u32;
        pass.set_pipeline(&res.pipeline);
        pass.set_bind_group(0, &bound.group, &[offset]);
        pass.draw(0..3, 0..1);
    }
}
