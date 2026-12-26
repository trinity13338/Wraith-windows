//! Liquid Glass surfaces for egui, rendered on the GPU through egui-wgpu paint callbacks.
//!
//! Call [`init`] once per renderer. Each frame, draw the background and [`capture`] it as
//! [`Source::Wallpaper`]; glass painted afterwards refracts that picture. Glass on a higher layer can
//! refract everything below it: capture those layers as [`Source::Page`] first.

mod capture;
mod mipgen;
mod renderer;
mod style;
mod widgets;

pub use capture::capture;
pub use renderer::init;
pub use style::{GlassStyle, Source};
pub use widgets::{paint_glass, Glass};
