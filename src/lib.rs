//! SnapLook: hold a key to glide out to third person, let go to glide back.

mod look;

use std::sync::{Mutex, MutexGuard, PoisonError};

use look::{Look, Options};
use mod_api::{
    BuiltSettingSpec, CameraDistanceEvent, CameraPoseEvent, ClientDisconnectingEvent, ClientHost,
    ClientTickPostEvent, Hooks, KeyConflictContext, KeyRegistration, Registrar,
    RegistrationContext, SettingSpecBuilder,
};

const MOD_ID: &str = "snaplook";
const KEY: &str = "look";
const DEFAULT_KEY: &str = "key.keyboard.v";

#[derive(Default)]
struct State {
    look: Look,
    /// Client ticks so far; with a frame's partial tick this is the clock.
    ticks: u64,
    /// When the last frame was drawn, in ticks.
    last_frame: Option<f64>,
}

#[derive(Default)]
struct Mod(Mutex<State>);

impl Mod {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn options(host: &dyn ClientHost) -> Options {
    let default = Options::default();
    Options {
        glide: host.setting_bool("glide").unwrap_or(default.glide),
        glide_time: host
            .setting_f64("glide_time")
            .map_or(default.glide_time, |seconds| seconds as f32),
    }
}

/// The rows of the mod's page in Options > Mods.
fn settings() -> Vec<BuiltSettingSpec> {
    let mut settings = SettingSpecBuilder::new(MOD_ID);
    settings.toggle("glide", Options::default().glide);
    // A literal, so the default doesn't pick up `f32` rounding.
    settings.range("glide_time", 0.05, 0.5, 0.05, 0.15);
    settings.build()
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let mut key = KeyRegistration::new(KEY, DEFAULT_KEY).context(KeyConflictContext::InGame);
        key.label = "key.snaplook.look".to_owned();
        r.register_key_mapping(key);

        for built in settings() {
            // Only a malformed spec is refused, which `settings_are_accepted` rules out.
            let _ = r.register_setting(built.spec);
        }
    }

    /// Every frame: read the key and move the glide along.
    fn camera_pose(&self, host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        let mut state = self.state();
        let now = state.ticks as f64 + f64::from(event.partial);
        let seconds = state
            .last_frame
            .replace(now)
            .map_or(0.0, |last| ((now - last) / 20.0) as f32);
        let held = host.is_down(MOD_ID, KEY);
        if let Some(camera) = state
            .look
            .update(held, seconds, host.camera_type(), &options(host))
        {
            host.set_camera_type(camera);
        }
    }

    fn camera_distance(&self, _: &dyn ClientHost, event: &mut CameraDistanceEvent<'_>) {
        if let Some(distance) = self.state().look.distance(event.distance) {
            event.distance = distance;
        }
    }

    fn client_tick_post(&self, _: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        self.state().ticks += 1;
    }

    /// Leaving the world mid-hold must not leave the next one in third person.
    fn client_disconnecting(&self, host: &dyn ClientHost, _: &mut ClientDisconnectingEvent) {
        let mut state = self.state();
        state.last_frame = None;
        if let Some(camera) = state.look.reset() {
            host.set_camera_type(camera);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_accepted_and_translated() {
        let lang = include_str!("../assets/snaplook/lang/en_us.json");
        let rows = settings();
        assert_eq!(rows.len(), 2);
        for row in rows {
            row.spec.check().unwrap();
            assert!(lang.contains(&format!("\"{}\"", row.spec.label)));
            assert!(lang.contains(&format!("\"{}\"", row.spec.tooltip.unwrap())));
        }
    }
}
