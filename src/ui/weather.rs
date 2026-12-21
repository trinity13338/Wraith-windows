use egui::{Color32, Painter, Rect, Stroke, Vec2, vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Weather {
    Rain,
    Snow,
}

impl Weather {
    pub fn from_mode(mode: &str) -> Option<Self> {
        match mode {
            "rain" => Some(Self::Rain),
            "snow" => Some(Self::Snow),
            _ => None,
        }
    }
}

struct Particle {
    start: Vec2,
    depth: f32,
    phase: f32,
}

pub struct Precipitation {
    kind: Weather,
    particles: Vec<Particle>,
    elapsed: f32,
    last_time: f64,
    wind: f32,
    rate: f32,
}

impl Precipitation {
    pub fn new(kind: Weather, now: f64) -> Self {
        let mut seeds = [0; 8 * 420 + 4];
        let _ = getrandom::getrandom(&mut seeds);
        let unit = |bytes: &[u8]| u16::from_le_bytes([bytes[0], bytes[1]]) as f32 / 65536.0;
        let particles = seeds[4..].chunks_exact(8).map(|p| Particle {
            start: vec2(unit(p), unit(&p[2..])),
            depth: unit(&p[4..]),
            phase: unit(&p[6..]) * std::f32::consts::TAU,
        }).collect();
        Self {
            kind, particles, elapsed: 0.0, last_time: now,
            wind: (unit(&seeds) - 0.5) * 2.0,
            rate: 0.75 + unit(&seeds[2..]) * 0.5,
        }
    }

    pub fn kind(&self) -> Weather { self.kind }

    /// Advance the simulation once per frame, outside the live-backdrop closure.
    pub fn advance(&mut self, now: f64) {
        self.elapsed += (now - self.last_time).clamp(0.0, 0.1) as f32;
        self.last_time = now;
    }

    /// Paint the current state. Pure: `advance` mutates.
    pub fn paint(&self, painter: &Painter, rect: Rect) {
        if !rect.is_positive() { return; }
        let snow = self.kind == Weather::Snow;
        let t = self.elapsed;
        let fade = (t / 0.7).min(1.0);
        let density = if snow { 3800.0 } else { 1900.0 };
        let count = ((rect.area() / density) as usize).clamp(45, self.particles.len());

        for p in &self.particles[..count] {
            let z = p.depth;
            let wrap = |at: f32, span: f32| (at + 24.0).rem_euclid(span + 48.0) - 24.0;
            let fall = if snow { 13.0 + 34.0 * z } else { 190.0 + 440.0 * z } * self.rate;
            let drift = if snow { 14.0 * self.wind * t + 17.0 * (t * (0.45 + z) + p.phase).sin() }
                else { self.wind * fall * 0.28 * t };
            let pos = rect.min + vec2(wrap(p.start.x * rect.width() + drift, rect.width()),
                                      wrap(p.start.y * rect.height() + fall * t, rect.height()));
            if snow {
                let radius = 0.7 + 3.2 * z.powi(3);
                let alpha = fade * (80.0 + 155.0 * z);
                if z > 0.7 {
                    painter.circle_filled(pos, radius * 1.65, Color32::from_white_alpha((alpha * 0.16) as u8));
                }
                painter.circle_filled(pos, radius, Color32::from_white_alpha(alpha as u8));
            } else {
                let length = 4.0 + 18.0 * z;
                let tip = pos - vec2(self.wind * length * 0.28, length);
                let color = Color32::from_rgba_unmultiplied(169, 205, 244, (fade * (50.0 + 145.0 * z)) as u8);
                painter.line_segment([tip, pos], Stroke::new(0.55 + 1.05 * z, color));
            }
        }
    }
}
