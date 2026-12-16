//! Local silent video. FFmpeg decodes on a worker; at most two frames wait for the UI.
use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

const PERIOD: Duration = Duration::from_nanos(1_000_000_000 / 24);

pub fn file() -> PathBuf { crate::store::folder().join("background.video") }

fn ffmpeg() -> Result<PathBuf, String> {
    let name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    let local = crate::util::app_dir().join(name);
    if local.is_file() { return Ok(local); }
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .filter(|dir| dir.is_absolute()).map(|dir| dir.join(name)).find(|path| path.is_file())
        .ok_or_else(|| crate::tr!("Для видео установите FFmpeg или положите его рядом с Wraith", "Install FFmpeg or put it next to Wraith for video backgrounds").into())
}

fn invalid() -> String {
    crate::tr!("Не удалось воспроизвести видео. Попробуйте MP4 с H.264.", "Cannot play video. Try an H.264 MP4.").into()
}

// FFmpeg's P6 header carries the dimensions after rotation and scaling.
fn read_frame(reader: &mut impl BufRead) -> Option<ColorImage> {
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    if line.trim() != "P6" { return None; }
    line.clear();
    reader.read_line(&mut line).ok()?;
    let mut dimensions = line.split_whitespace();
    let w: usize = dimensions.next()?.parse().ok()?;
    let h: usize = dimensions.next()?.parse().ok()?;
    if !(1..=960).contains(&w) || !(1..=960).contains(&h) { return None; }
    line.clear();
    reader.read_line(&mut line).ok()?;
    if line.trim() != "255" { return None; }
    let mut rgb = vec![0; w * h * 3];
    reader.read_exact(&mut rgb).ok()?;
    Some(ColorImage::from_rgb([w,h], &rgb))
}

pub struct Player {
    child: Child,
    frames: Receiver<ColorImage>,
    texture: Option<TextureHandle>,
    next: Instant,
    last_frame: Instant,
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Player {
    pub fn open(path: &Path) -> Result<Self, String> {
        let mut child = crate::util::hidden(&ffmpeg()?)
            .args(["-nostdin", "-v", "error", "-stream_loop", "-1", "-threads", "2",
                   "-protocol_whitelist", "file", "-format_whitelist", "mov,matroska,webm,avi", "-i"])
            .arg(path)
            .args(["-map","0:V:0","-an","-sn","-dn","-vf",
                   "fps=24,scale='min(iw,960)':'min(ih,960)':force_original_aspect_ratio=decrease:flags=bilinear",
                   "-threads","1","-c:v","ppm","-f","image2pipe","pipe:1"])
            .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null())
            .spawn().map_err(|e| format!("FFmpeg: {e}"))?;
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        let (tx, frames) = mpsc::sync_channel(2);
        std::thread::spawn(move || {
            while let Some(frame) = read_frame(&mut reader) {
                if tx.send(frame).is_err() { break; }
            }
        });
        let now = Instant::now();
        Ok(Self { child, frames, texture: None, next: now, last_frame: now })
    }

    pub fn tick(&mut self, ctx: &Context) -> Result<Option<&TextureHandle>,String> {
        let now = Instant::now();
        if now >= self.next {
            match self.frames.try_recv() {
                Ok(image) => {
                    self.last_frame = now;
                    self.next = (self.next + PERIOD).max(now);
                    match self.texture.as_mut() {
                        Some(t) => t.set(image, TextureOptions::LINEAR),
                        None => self.texture = Some(ctx.load_texture("video", image, TextureOptions::LINEAR)),
                    }
                }
                Err(TryRecvError::Empty) if self.last_frame.elapsed() < Duration::from_secs(12) => {}
                _ => return Err(invalid()),
            }
        }
        ctx.request_repaint_after(self.next.saturating_duration_since(now).max(Duration::from_millis(5)));
        Ok(self.texture.as_ref())
    }
}

pub fn import(path: &Path) -> Result<(), String> {
    let dest = file();
    let tmp = dest.with_extension("video.tmp");
    let result = (|| {
        std::fs::copy(path, &tmp).map_err(|e| e.to_string())?;
        let preview = Player::open(&tmp)?;
        preview.frames.recv_timeout(Duration::from_secs(12)).map_err(|_| invalid())?;
        drop(preview);
        std::fs::rename(&tmp, &dest).map_err(|e| e.to_string())
    })();
    if result.is_err() { let _ = std::fs::remove_file(tmp); }
    result
}

#[test]
fn reads_framed_pixels_and_rejects_truncation() {
    let mut stream = &b"P6\n1 1\n255\n\xff\0\0P6\n1 1\n255\n\x02"[..];
    assert_eq!(read_frame(&mut stream).unwrap().pixels, [egui::Color32::RED]);
    assert!(read_frame(&mut stream).is_none());
}

#[test]
#[ignore = "requires FFmpeg and WRAITH_TEST_VIDEO pointing at a short local clip"]
fn loops_local_video() {
    let Some(path) = std::env::var_os("WRAITH_TEST_VIDEO").map(PathBuf::from) else { return };
    let player = Player::open(&path).unwrap();
    let mut changed = false;
    let first = player.frames.recv_timeout(Duration::from_secs(5)).unwrap();
    for _ in 0..48 {
        let frame = player.frames.recv_timeout(Duration::from_secs(2)).unwrap();
        changed |= first.pixels != frame.pixels;
    }
    assert!(changed);
}
