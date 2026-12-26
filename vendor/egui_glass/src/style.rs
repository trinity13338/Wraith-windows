use egui::{Color32, Pos2};

/// The picture a glass surface refracts. See [`crate::capture`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The background only.
    Wallpaper = 0,
    /// The background and the page above it.
    Page = 1,
    /// The page and the navigation bar with its icons.
    Bar = 2,
}

/// Optics of one glass surface: a clear slab with a curved rim. Lengths are in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassStyle {
    pub source: Source,
    /// `f32::INFINITY` for a capsule.
    pub corner_radius: f32,
    /// Frost. 0 keeps the picture sharp.
    pub blur: f32,
    /// Width of the curved rim band; only this band bends the picture.
    pub bezel: f32,
    /// Largest displacement of the picture, as a share of the bezel.
    pub bend: f32,
    /// Spread of the seven colours in the rim, as a share of the displacement. 0: no rainbow.
    pub prism: f32,
    /// Share of the backdrop's light that passes, so that light labels stay readable.
    pub light: f32,
    pub tint: Color32,
    /// Strength of the bright line on the outline.
    pub rim: f32,
    /// 0 at rest, 1 while held.
    pub press: f32,
    /// Centre of the glow of a press; the middle of the surface by default.
    pub touch: Option<Pos2>,
    /// Magnification of the flat middle.
    pub zoom: f32,
    pub opacity: f32,
    pub shadow: f32,
    pub shadow_radius: f32,
    pub shadow_offset: f32,
}

impl Default for GlassStyle {
    fn default() -> Self {
        Self {
            source: Source::Wallpaper,
            corner_radius: 26.0,
            blur: 0.0,
            bezel: 24.0,
            bend: 0.44,
            prism: 0.0,
            light: 0.62,
            tint: Color32::from_rgba_unmultiplied_const(106, 102, 128, 26),
            rim: 1.0,
            press: 0.0,
            touch: None,
            zoom: 1.0,
            opacity: 1.0,
            shadow: 0.0,
            shadow_radius: 16.0,
            shadow_offset: 4.0,
        }
    }
}
