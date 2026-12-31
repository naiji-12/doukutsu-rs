use crate::common::{fix9_scale, interpolate_fix9_scale};
use crate::game::shared_game_state::SharedGameState;
use crate::game::stage::Stage;
use crate::util::rng::RNG;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum UpdateTarget {
    Player,
    NPC(u16),
    Boss(u16),
}

pub struct Frame {
    pub x: i32,
    pub y: i32,
    pub prev_x: i32,
    pub prev_y: i32,
    pub update_target: UpdateTarget,
    pub target_x: i32,
    pub target_y: i32,
    pub wait: i32,
}

impl Frame {
    pub fn new() -> Frame {
        Frame {
            x: 0,
            y: 0,
            prev_x: 0,
            prev_y: 0,
            update_target: UpdateTarget::Player,
            target_x: 0,
            target_y: 0,
            wait: 16,
        }
    }

    pub fn xy_interpolated(&self, frame_time: f64) -> (f32, f32) {
        if self.prev_x == self.x && self.prev_y == self.y {
            return (fix9_scale(self.x), fix9_scale(self.y));
        }

        let x = interpolate_fix9_scale(self.prev_x, self.x, frame_time);
        let y = interpolate_fix9_scale(self.prev_y, self.y, frame_time);

        (x, y)
    }

    pub fn immediate_update(&mut self, state: &mut SharedGameState, stage: &Stage) {
        let zoom = match state.settings.world_zoom.min(5) {
            1 => 1.50,
            2 => 1.40,
            3 => 1.30,
            4 => 1.20,
            5 => 1.10,
            _ => 1.0,
        };
        // Camera bounds must use the visible world viewport after scaling.
        let mut screen_width = state.canvas_size.0 / zoom;
        let screen_height = state.canvas_size.1 / zoom;
        if state.constants.is_switch && stage.map.width <= 54 {
            screen_width += 10.0 / zoom; // hack for scrolling, in world-space pixels
        }

        let tile_size = state.tile_size.as_int();

        self.x = self.target_x - (screen_width as i32 * 0x200 / 2);
        let map_height = stage.map.height as i32 * tile_size;
        let viewport_height = screen_height as i32;
        if map_height <= viewport_height {
            self.y = -((viewport_height - map_height) * 0x200 / 2);
        } else {
            let max_y = (map_height - viewport_height) * 0x200;
            self.y = (self.target_y - viewport_height * 0x200 / 2).clamp(0, max_y);
        }

        self.prev_x = self.x;
        self.prev_y = self.y;
    }

    pub fn update(&mut self, state: &mut SharedGameState, stage: &Stage) {
        let zoom = match state.settings.world_zoom.min(5) {
            1 => 1.50,
            2 => 1.40,
            3 => 1.30,
            4 => 1.20,
            5 => 1.10,
            _ => 1.0,
        };
        // Camera bounds must use the visible world viewport after scaling.
        let mut screen_width = state.canvas_size.0 / zoom;
        let screen_height = state.canvas_size.1 / zoom;
        if state.constants.is_switch && stage.map.width <= 54 {
            screen_width += 10.0 / zoom;
        }

        if self.wait == 0 {
            // prevent zero division
            self.wait = 1;
        }

        let tile_size = state.tile_size.as_int();

        self.x += (self.target_x - (screen_width as i32 * 0x200 / 2) - self.x) / self.wait;
        let map_height = stage.map.height as i32 * tile_size;
        let viewport_height = screen_height as i32;
        if map_height <= viewport_height {
            self.y = -((viewport_height - map_height) * 0x200 / 2);
        } else {
            let max_y = (map_height - viewport_height) * 0x200;
            let target_y = self.target_y - viewport_height * 0x200 / 2;
            self.y += (target_y - self.y) / self.wait;
            self.y = self.y.clamp(0, max_y);
        }

        let intensity = state.settings.screen_shake_intensity.to_val();

        if state.super_quake_counter > 0 {
            state.super_quake_counter -= 1;

            let new_x = state.effect_rng.range(-0x300..0x300) * 5;
            let new_y = state.effect_rng.range(-0x300..0x300) * 3;

            self.x += (f64::from(new_x) * intensity).round() as i32;
            self.y += (f64::from(new_y) * intensity).round() as i32;
        }

        if state.quake_counter > 0 {
            state.quake_counter -= 1;

            let new_x = state.effect_rng.range(-0x300..0x300) as i32;
            let new_y = state.effect_rng.range(-0x300..0x300) as i32;

            self.x += (f64::from(new_x) * intensity).round() as i32;
            self.y += (f64::from(new_y) * intensity).round() as i32;
        }
    }
}
