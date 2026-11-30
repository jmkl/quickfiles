//! Subtle transitions: a short fade-in whenever something on screen is swapped out.
//!
//! Nothing here owns drawing; callers ask for a 0..=1 progress and multiply their opacity by it.
//! The timers restart when the content's *serial* changes, so a new view (query, folder, sort)
//! or a new popup fades in once, not every frame.

use std::time::Instant;

/// How long swapped-in content takes to fade in.
pub const FADE_SECS: f32 = 0.14;

/// Fast at first, gently settling (ease-out cubic).
pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

/// Opacity for a fade at `t`: starts part-way visible so content never blinks out entirely.
pub fn opacity(t: f32) -> f32 {
    0.4 + 0.6 * t
}

/// One-shot 0..=1 fade timer that restarts whenever its serial changes.
#[derive(Default, Clone)]
pub struct Fader {
    serial: Option<u64>,
    start: Option<Instant>,
}

impl Fader {
    /// Eased progress for `serial`: 0 on the frame it changes, 1 once `secs` have passed.
    pub fn tick(&mut self, serial: u64, secs: f32) -> f32 {
        if self.serial != Some(serial) {
            self.serial = Some(serial);
            self.start = Some(Instant::now());
            return 0.0;
        }
        match self.start {
            Some(start) => ease_out((start.elapsed().as_secs_f32() / secs).min(1.0)),
            None => 1.0,
        }
    }
}

/// Change token for a view: differs when the query/view or the content it holds changes.
pub fn view_serial(view: &quickfiles_core::View, salt: u64) -> u64 {
    view.id().wrapping_mul(31) ^ view.revision() ^ salt
}
