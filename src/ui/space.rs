//! Small stars at different depths. Integrate motion, so changing speed never resets their positions.
use egui::{Color32, Painter, Rect, Stroke, Vec2, vec2};
use std::time::Duration;

struct Star {
    start: Vec2,
    depth: f32,
    brightness: u8,
}

pub struct Sky {
    stars: Vec<Star>,
    direction: Vec2,
    offset: [f64; 2],
    flying: bool,
    speed: f32,
    last_time: Option<f64>,
}

fn direction() -> Vec2 {
    let mut bytes = [0; 4];
    let _ = getrandom::getrandom(&mut bytes);
    Vec2::angled(u32::from_ne_bytes(bytes) as f32 * (std::f32::consts::TAU / u32::MAX as f32))
}

impl Default for Sky {
    fn default() -> Self {
        let mut seeds = [0u8; 8 * 1600];
        let _ = getrandom::getrandom(&mut seeds);
        let stars = seeds.chunks_exact(8).map(|p| {
            let frac = |i: usize| u16::from_le_bytes([p[i], p[i+1]]) as f32 / 65536.0;
            Star {
                start: vec2(frac(0), frac(2)),
                depth: frac(4).powi(2),
                brightness: (65.0 + 190.0 * frac(6)) as u8,
            }
        }).collect();
        Self { stars, direction: direction(), offset: [0.0; 2], flying: false, speed: 0.0, last_time: None }
    }
}

impl Sky {
    fn step(&mut self, now: f64, connected: bool) {
        let dt = (now - self.last_time.replace(now).unwrap_or(now)).clamp(0.0, 0.1) as f32;
        if connected && !self.flying { self.direction = direction(); }
        self.flying = connected;
        let target = if connected { 1.0 } else { 0.0 };
        self.speed += (target - self.speed) * (1.0 - (-3.0 * dt).exp());
        let delta = self.direction * ((1.3 + 218.0 * self.speed) * dt);
        self.offset[0] += delta.x as f64;
        self.offset[1] += delta.y as f64;
    }

    pub fn paint(&mut self, painter: &Painter, rect: Rect, connected: bool) {
        let ctx = painter.ctx();
        self.step(ctx.input(|i| i.time), connected);
        painter.rect_filled(rect, 0.0, Color32::BLACK);
        if !rect.is_positive() { return; }
        let count = ((rect.area() / 1350.0) as usize).clamp(100, self.stars.len());
        for star in &self.stars[..count] {
            let z = star.depth;
            let wrap = |start: f32, span: f32, offset: f64| {
                ((start * span) as f64 + offset * (0.25 + z as f64)).rem_euclid(span as f64) as f32
            };
            let at = rect.min + vec2(wrap(star.start.x, rect.width(), self.offset[0]),
                                     wrap(star.start.y, rect.height(), self.offset[1]));
            let light = |alpha: f32| Color32::from_rgba_unmultiplied(242, 246, 255, (alpha * star.brightness as f32) as u8);
            let r = 0.42 + 0.74 * z;
            if self.speed > 0.02 {
                let tail = self.direction * ((1.0 + 8.0 * z) * self.speed);
                painter.line_segment([at - tail, at], Stroke::new(1.15 * r, light(0.5 * self.speed)));
            }
            if z > 0.8 { painter.circle_filled(at, 2.4 * r, light(0.12)); }
            painter.circle_filled(at, r, light(1.0));
        }
        ctx.request_repaint_after(Duration::from_millis(if connected || self.speed > 0.01 { 16 } else { 66 }));
    }
}

#[test]
fn flight_accelerates_then_returns_to_drift() {
    let mut sky = Sky::default();
    for i in 0..=60 { sky.step(i as f64 / 60.0, false); }
    assert!((sky.offset[0].hypot(sky.offset[1]) - 1.3).abs() < 0.001);
    sky.step(1.01, true);
    let direction = sky.direction;
    for i in 61..=180 { sky.step(i as f64 / 60.0, true); }
    assert!(sky.speed > 0.99);
    assert_eq!(direction, sky.direction);
    for i in 181..=300 { sky.step(i as f64 / 60.0, false); }
    assert!(sky.speed < 0.01);
}
