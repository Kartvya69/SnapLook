//! The hold-to-look state machine, free of game calls so `cargo test` covers it.

use mod_api::CameraType;

/// How far behind the head the glide starts, in blocks.
pub const NEAR: f32 = 1.25;
/// The longest a single frame can advance the glide, so a stutter doesn't skip it.
const MAX_STEP: f32 = 0.25;

/// The player's options.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Whether the camera glides; off switches instantly.
    pub glide: bool,
    /// Seconds the glide takes, each way.
    pub glide_time: f32,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            glide: true,
            glide_time: 0.15,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Look {
    /// The perspective to go back to; `Some` while the mod owns the camera.
    previous: Option<CameraType>,
    /// 0 at the head, 1 fully out.
    progress: f32,
    /// The player pressed F5 during this hold, so leave the camera alone until release.
    yielded: bool,
}

impl Look {
    /// Advances by `seconds` and returns the perspective to switch to, if it changes.
    pub fn update(
        &mut self,
        held: bool,
        seconds: f32,
        current: CameraType,
        options: &Options,
    ) -> Option<CameraType> {
        if !held {
            self.yielded = false;
        }
        if self.previous.is_some() && current != CameraType::ThirdPersonBack {
            // F5 took over.
            self.previous = None;
            self.progress = 0.0;
            self.yielded = held;
            return None;
        }

        let mut switch = None;
        if self.previous.is_none() {
            // Someone already looking from behind has nothing to switch.
            if !held || self.yielded || current == CameraType::ThirdPersonBack {
                return None;
            }
            self.previous = Some(current);
            self.progress = 0.0;
            switch = Some(CameraType::ThirdPersonBack);
        }

        let step = if options.glide && options.glide_time > 0.0 {
            seconds.clamp(0.0, MAX_STEP) / options.glide_time
        } else {
            1.0
        };
        self.progress = if held {
            (self.progress + step).min(1.0)
        } else {
            (self.progress - step).max(0.0)
        };

        if !held && self.progress <= 0.0 {
            return self.previous.take();
        }
        switch
    }

    /// The camera distance to draw with, or `None` to keep vanilla's.
    /// The glide ends at `vanilla`, the distance F5 shows.
    pub fn distance(&self, vanilla: f32) -> Option<f32> {
        self.previous?;
        let eased = self.progress * self.progress * (3.0 - 2.0 * self.progress);
        Some(NEAR + (vanilla - NEAR) * eased)
    }

    /// Drops the hold at once and returns the perspective to restore, if the mod owns the camera.
    pub fn reset(&mut self) -> Option<CameraType> {
        std::mem::take(self).previous
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use CameraType::{FirstPerson, ThirdPersonBack, ThirdPersonFront};

    const FRAME: f32 = 0.05;

    fn options() -> Options {
        Options {
            glide: true,
            glide_time: 0.2,
        }
    }

    #[test]
    fn hold_glides_out_and_release_glides_back() {
        let (mut look, options) = (Look::default(), options());
        assert_eq!(
            look.update(true, 0.0, FirstPerson, &options),
            Some(ThirdPersonBack)
        );
        assert_eq!(look.distance(4.0), Some(NEAR));
        for _ in 0..5 {
            assert_eq!(look.update(true, FRAME, ThirdPersonBack, &options), None);
        }
        assert_eq!(look.distance(4.0), Some(4.0));

        // Still third person part way back.
        assert_eq!(look.update(false, FRAME, ThirdPersonBack, &options), None);
        let part = look.distance(4.0).unwrap();
        assert!(part > NEAR && part < 4.0, "{part}");
        let restored = (0..5).find_map(|_| look.update(false, FRAME, ThirdPersonBack, &options));
        assert_eq!(restored, Some(FirstPerson));
        assert_eq!(look.distance(4.0), None);
    }

    #[test]
    fn without_glide_it_switches_at_once() {
        let mut look = Look::default();
        let options = Options {
            glide: false,
            ..options()
        };
        assert_eq!(
            look.update(true, FRAME, FirstPerson, &options),
            Some(ThirdPersonBack)
        );
        assert_eq!(look.distance(4.0), Some(4.0));
        assert_eq!(
            look.update(false, FRAME, ThirdPersonBack, &options),
            Some(FirstPerson)
        );
    }

    #[test]
    fn front_view_is_restored() {
        let (mut look, options) = (Look::default(), options());
        look.update(true, 0.0, ThirdPersonFront, &options);
        let restored = (0..9).find_map(|_| look.update(false, FRAME, ThirdPersonBack, &options));
        assert_eq!(restored, Some(ThirdPersonFront));
    }

    #[test]
    fn already_behind_is_left_alone() {
        let (mut look, options) = (Look::default(), options());
        assert_eq!(look.update(true, FRAME, ThirdPersonBack, &options), None);
        assert_eq!(look.distance(4.0), None);
        assert_eq!(look.update(false, FRAME, ThirdPersonBack, &options), None);
    }

    #[test]
    fn f5_during_a_hold_wins_until_release() {
        let (mut look, options) = (Look::default(), options());
        look.update(true, 0.0, FirstPerson, &options);
        assert_eq!(look.update(true, FRAME, ThirdPersonFront, &options), None);
        assert_eq!(look.update(true, FRAME, ThirdPersonFront, &options), None);
        assert_eq!(look.distance(4.0), None);
        assert_eq!(look.update(false, FRAME, FirstPerson, &options), None);
        assert_eq!(
            look.update(true, FRAME, FirstPerson, &options),
            Some(ThirdPersonBack)
        );
    }

    #[test]
    fn pressing_again_while_gliding_back_continues_from_there() {
        let (mut look, options) = (Look::default(), options());
        look.update(true, 0.0, FirstPerson, &options);
        look.update(true, 0.2, ThirdPersonBack, &options);
        look.update(false, FRAME, ThirdPersonBack, &options);
        let before = look.distance(4.0).unwrap();
        assert_eq!(look.update(true, 0.0, ThirdPersonBack, &options), None);
        assert_eq!(look.distance(4.0), Some(before));
    }

    #[test]
    fn the_glide_ends_at_the_distance_f5_shows() {
        let (mut look, options) = (Look::default(), options());
        look.update(true, 0.0, FirstPerson, &options);
        look.update(true, 0.25, ThirdPersonBack, &options);
        assert_eq!(look.distance(8.0), Some(8.0));
    }

    #[test]
    fn reset_restores_only_what_the_mod_changed() {
        let (mut look, options) = (Look::default(), options());
        assert_eq!(look.reset(), None);
        look.update(true, 0.0, FirstPerson, &options);
        assert_eq!(look.reset(), Some(FirstPerson));
        assert_eq!(look.distance(4.0), None);
    }
}
