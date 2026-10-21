//! Absolute playback time avoids cumulative redraw jitter and unbounded catch-up loops.
use asciitect_core::Frame;

#[derive(Default)]
pub struct Playback {
    started: Option<f64>,
    offset_ms: f64,
}
impl Playback {
    pub fn is_playing(&self) -> bool {
        self.started.is_some()
    }
    pub fn stop(&mut self) {
        self.started = None;
    }
    /// Starts playing from `frame`. Fewer than two frames start nothing: looping on one would
    /// never stop, and the canvas stays frozen while playing.
    pub fn start(&mut self, now: f64, frame: usize, frames: &[Frame]) {
        if frames.len() < 2 {
            return;
        }
        self.started = Some(now);
        self.offset_ms = frames
            .iter()
            .take(frame)
            .map(|f| f64::from(f.duration_ms.max(1)))
            .sum();
    }
    pub fn advance(&mut self, now: f64, frames: &[Frame], looping: bool) -> Option<(usize, f64)> {
        let start = self.started?;
        if frames.is_empty() {
            self.stop();
            return None;
        }
        let total: f64 = frames.iter().map(|f| f64::from(f.duration_ms.max(1))).sum();
        let elapsed = (now - start).max(0.0) * 1000.0 + self.offset_ms;
        if !looping && elapsed >= total {
            self.stop();
            return Some((frames.len() - 1, 0.0));
        }
        let mut phase = elapsed % total;
        for (i, frame) in frames.iter().enumerate() {
            let duration = f64::from(frame.duration_ms.max(1));
            if phase < duration {
                return Some((i, (duration - phase) / 1000.0));
            }
            phase -= duration;
        }
        Some((0, 0.001))
    }
}
