//! Matrix rain, ported from the Android 0.14.0 background.
//!
//! Black and empty until a connection starts. Each column is a head plus a trail of glyph cells;
//! a cycle spans the screen plus the trail on both sides, so the whole trail leaves through the
//! bottom before the column wraps. Glyphs are cached by egui's galley cache (one layout per glyph
//! per frame, shared by every cell) and tinted per cell, so the cost stays low at 120 Hz.

use egui::{Color32, FontFamily, FontId, Painter, Rect};
const GLYPHS: &str = "ｱｲｳｴｵｶｷｸｹｺｻｼｽｾｿﾀﾁﾂﾃﾄﾅﾆﾇﾈﾉﾊﾋﾌﾍﾎﾏﾐﾑﾒﾓﾔﾕﾖﾗﾘﾙﾚﾛﾜﾝ0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const ASCII_GLYPHS: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const CELL_W: f32 = 14.0;
const CELL_H: f32 = 18.0;

#[derive(Clone, Copy)]
struct Column { speed: f32, trail: i32, lead: f32, brightness: f32 }

/// One glyph of a falling stream. It depends only on the cell and the tick, so a column keeps
/// changing characters while its trail moves down without storing a grid.
fn glyph_index(column: usize, row: i32, tick: i32, count: usize) -> usize {
    let mut hash = (column as u32).wrapping_mul(0x1f123bb5)
        ^ (row as u32).wrapping_mul(0x5f356495)
        ^ (tick as u32).wrapping_mul(0x6c8e9cf5);
    hash ^= hash >> 15;
    hash = hash.wrapping_mul(0x2c1b3c6d);
    hash ^= hash >> 12;
    hash = hash.wrapping_mul(0x297a2d39);
    hash ^= hash >> 15;
    (hash & 0x7fff_ffff) as usize % count.max(1)
}

fn glyph_at(column: usize, row: i32, tick: i32) -> char {
    let glyphs = if super::theme::has_cjk() { GLYPHS } else { ASCII_GLYPHS };
    let count = glyphs.chars().count();
    glyphs.chars().nth(glyph_index(column, row, tick, count)).unwrap_or('0')
}

pub struct MatrixField {
    columns: Vec<Column>,
    elapsed: f32,
    visibility: f32,
    was_connected: bool,
}

fn unit(bytes: &[u8]) -> f32 { u16::from_le_bytes([bytes[0], bytes[1]]) as f32 / 65536.0 }

fn new_column(bytes: &[u8]) -> Column {
    Column {
        speed: 0.07 + unit(bytes) * 0.18,
        trail: 8 + (unit(&bytes[2..]) * 19.0) as i32,
        lead: 0.35 + unit(&bytes[4..]) * 0.6,
        brightness: 0.55 + unit(&bytes[6..]) * 0.45,
    }
}

impl Default for MatrixField {
    fn default() -> Self {
        let mut seeds = [0u8; 8 * 256];
        let _ = getrandom::getrandom(&mut seeds);
        let columns = seeds.chunks_exact(8).map(new_column).collect();
        Self { columns, elapsed: 0.0, visibility: 0.0, was_connected: false }
    }
}

impl MatrixField {
    /// Advance the simulation. Called once per frame, outside the live-backdrop closure.
    pub fn step(&mut self, connected: bool, dt: f32) {
        if connected && !self.was_connected {
            // A new connection starts from an empty screen: all heads are just above the top.
            self.elapsed = 0.0;
            self.visibility = 0.0;
            let mut seeds = [0u8; 8 * 256];
            let _ = getrandom::getrandom(&mut seeds);
            for (column, seed) in self.columns.iter_mut().zip(seeds.chunks_exact(8)) { *column = new_column(seed); }
        }
        self.was_connected = connected;
        if connected {
            self.elapsed += dt;
            self.visibility = (self.visibility + dt * 3.0).min(1.0);
        } else {
            self.visibility = (self.visibility - dt * 3.5).max(0.0);
        }
    }

    pub fn visible(&self) -> bool { self.visibility > 0.0 }
    pub fn connected(&self) -> bool { self.was_connected }
    pub fn visibility(&self) -> f32 { self.visibility }
    pub fn elapsed(&self) -> f32 { self.elapsed }

    /// Head row in glyph cells. A cycle spans the screen plus the trail on both sides: the head
    /// enters from above, then the whole trail leaves through the bottom before the column wraps.
    fn head(&self, column: &Column, rows: i32) -> f32 {
        let span = rows as f32 + 2.0 * column.trail as f32;
        let phase = (self.elapsed * column.speed + column.lead * column.trail as f32 / span) % 1.0;
        -column.trail as f32 + phase * span
    }

    /// Paint the field into `rect`. Pure: the simulation is stepped by `step`.
    pub fn paint(&self, painter: &Painter, rect: Rect, accent: Color32) {
        painter.rect_filled(rect, 0.0, Color32::BLACK);
        if !rect.is_positive() || self.visibility <= 0.0 { return; }
        let rows = (rect.height() / CELL_H).floor().max(1.0) as i32;
        let count = (rect.width() / CELL_W).floor().max(1.0) as usize;
        let count = count.min(self.columns.len());
        let tick = (self.elapsed * 8.0) as i32;
        let head_color = super::theme::lerp(accent, Color32::WHITE, 0.7);
        let tail_color = super::theme::lerp(accent, Color32::WHITE, 0.15);
        let font = FontId::new(CELL_H * 0.84, FontFamily::Proportional);
        let white = Color32::WHITE;
        for (column_index, column) in self.columns.iter().take(count).enumerate() {
            let head_row = self.head(column, rows).floor() as i32;
            for i in 0..column.trail {
                let row = head_row - i;
                if !(0..rows).contains(&row) { continue; }
                let fade = 1.0 - i as f32 / column.trail as f32;
                let alpha = self.visibility * column.brightness
                    * if i == 0 { 1.0 } else { 0.10 + 0.72 * fade * fade };
                let color = if i == 0 { head_color } else { tail_color };
                let color = super::theme::alpha(color, alpha);
                let ch = glyph_at(column_index, row, tick);
                let galley = painter.layout_no_wrap(ch.to_string(), font.clone(), white);
                let pos = egui::pos2(
                    rect.left() + column_index as f32 * CELL_W,
                    rect.top() + row as f32 * CELL_H + (CELL_H - galley.size().y) * 0.5,
                );
                painter.galley_with_override_text_color(pos, galley, color);
            }
        }
    }

    /// The background asks for another frame while connected or while its trails are fading out.
    pub fn wants_frame(&self) -> bool { self.was_connected || self.visibility > 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cycle spans the screen plus the trail on both sides: when the head has just left the
    /// bottom, every trail cell is already below the screen, and a wrapped head is still above it.
    #[test]
    fn whole_trail_leaves_the_bottom_before_wrapping() {
        let mut field = MatrixField::default();
        let rows = 40;
        for column in [field.columns[0], field.columns[7], field.columns[100]] {
            let span = rows as f32 + 2.0 * column.trail as f32;
            let mut saw_below = false;
            let mut saw_wrapped = false;
            for step in 0..4000 {
                field.elapsed = step as f32 * 0.01;
                let head = field.head(&column, rows);
                assert!(head >= -column.trail as f32 && head <= rows as f32 + column.trail as f32, "span {span}, head {head}");
                // Before the wrap the last visible cell (head - trail + 1) has passed the bottom.
                // Sampling is discrete (0.01 s), so allow one step's worth of head movement.
                if head > rows as f32 + column.trail as f32 - 0.3 { saw_below = true; }
                // Just after the wrap the head itself is above the screen.
                if head < 0.0 { saw_wrapped = true; }
            }
            assert!(saw_below && saw_wrapped);
        }
    }

    #[test]
    fn empty_until_connected_and_fades_out_after() {
        let mut field = MatrixField::default();
        field.step(false, 0.1);
        assert!(!field.visible());
        field.step(true, 0.1);
        assert!(field.visible());
        let before = field.elapsed();
        field.step(true, 0.1);
        assert!(field.elapsed() > before);
        for _ in 0..50 { field.step(false, 0.1); }
        assert!(!field.visible());
        // A new connection starts from an empty screen again.
        field.step(true, 0.001);
        assert!(field.visible() && field.elapsed() < 0.01);
    }
}
