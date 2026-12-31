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
        let width = state.canvas_size.0;
        let height = state.canvas_size.1;
        let tile_size = state.tile_size.as_int();

        let map_width = stage.map.width as i32 * tile_size;
        let visible_width = width / zoom;
        if map_width as f32 <= visible_width {
            self.x = (map_width - width as i32) * 0x200 / 2;
        } else {
            let half_width = width * 0.5;
            let edge_margin = (half_width * (1.0 - 1.0 / zoom)) as i32;
            let min_x = (map_width - width as i32 + edge_margin * 2) * 0x200;
            let max_x = -edge_margin * 2 * 0x200;
            let target_x = self.target_x - (width as i32 * 0x200 / 2);
            self.x = target_x.clamp(min_x.min(max_x), max_x.max(min_x));
        }

        let map_height = stage.map.height as i32 * tile_size;
        let visible_height = height / zoom;
        if map_height as f32 <= visible_height {
            self.y = (map_height - height as i32) * 0x200 / 2;
        } else {
            let half_height = height * 0.5;
            let top_margin = (half_height * (1.0 - 1.0 / zoom)) as i32;
            let min_y = -top_margin * 0x200;
            let max_y = (map_height as f32 - half_height * (1.0 + 1.0 / zoom)) as i32 * 0x200;
            let target_y = self.target_y - (height as i32 * 0x200 / 2);
            self.y = target_y.clamp(min_y, max_y.max(min_y));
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
        let width = state.canvas_size.0;
        let height = state.canvas_size.1;
        if self.wait == 0 {
            self.wait = 1;
        }

        let tile_size = state.tile_size.as_int();
        let map_width = stage.map.width as i32 * tile_size;
        let visible_width = width / zoom;
        if map_width as f32 <= visible_width {
            self.x = (map_width - width as i32) * 0x200 / 2;
        } else {
            let half_width = width * 0.5;
            let edge_margin = (half_width * (1.0 - 1.0 / zoom)) as i32;
            let min_x = (map_width - width as i32 + edge_margin * 2) * 0x200;
            let max_x = -edge_margin * 2 * 0x200;
            let target_x = self.target_x - (width as i32 * 0x200 / 2);
            self.x += (target_x - self.x) / self.wait;
            self.x = self.x.clamp(min_x.min(max_x), max_x.max(min_x));
        }

        let map_height = stage.map.height as i32 * tile_size;
        let visible_height = height / zoom;
        if map_height as f32 <= visible_height {
            self.y = (map_height - height as i32) * 0x200 / 2;
        } else {
            let half_height = height * 0.5;
            let top_margin = (half_height * (1.0 - 1.0 / zoom)) as i32;
            let min_y = -top_margin * 0x200;
            let max_y = (map_height as f32 - half_height * (1.0 + 1.0 / zoom)) as i32 * 0x200;
            let target_y = self.target_y - (height as i32 * 0x200 / 2);
            self.y += (target_y - self.y) / self.wait;
            self.y = self.y.clamp(min_y, max_y.max(min_y));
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
