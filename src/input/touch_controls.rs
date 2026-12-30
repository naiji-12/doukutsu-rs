use crate::common::Rect;
use crate::engine_constants::EngineConstants;
use crate::framework::context::Context;
use crate::framework::error::GameResult;
use crate::framework::graphics::screen_insets_scaled;
use crate::game::settings::Settings;
use crate::graphics::texture_set::TextureSet;


#[derive(Copy, Clone)]
pub enum TouchLayoutGroup { Move, Action, Jump, Fixed }

pub fn configured_rect(settings: &Settings, canvas: (f32, f32), bounds: Rect, group: TouchLayoutGroup) -> Rect {
    let factor = settings.touch_layout_scale.clamp(0.0, 1.0) + 0.5;
    let width = ((bounds.right - bounds.left) as f32 * factor).round() as isize;
    let height = ((bounds.bottom - bounds.top) as f32 * factor).round() as isize;
    let (gx, gy) = match group {
        TouchLayoutGroup::Move => (settings.touch_layout_move_x, settings.touch_layout_move_y),
        TouchLayoutGroup::Action | TouchLayoutGroup::Jump => (settings.touch_layout_action_x, settings.touch_layout_action_y),
        TouchLayoutGroup::Fixed => (0.5, 0.5),
    };
    let jump_dx = if matches!(group, TouchLayoutGroup::Jump) {
        ((settings.touch_layout_jump_x.clamp(0.0, 1.0) - 0.5) * canvas.0 * 0.4).round() as isize
    } else { 0 };
    let dx = ((gx.clamp(0.0, 1.0) - 0.5) * canvas.0 * 0.8).round() as isize + jump_dx;
    let jump_dy = if matches!(group, TouchLayoutGroup::Jump) {
        ((settings.touch_layout_jump_y.clamp(0.0, 1.0) - 0.5) * canvas.1 * 0.4).round() as isize
    } else { 0 };
    let dy = ((gy.clamp(0.0, 1.0) - 0.5) * canvas.1 * 0.8).round() as isize + jump_dy;
    let left = bounds.left + dx + ((bounds.right - bounds.left) - width) / 2;
    let top = bounds.top + dy + ((bounds.bottom - bounds.top) - height) / 2;
    Rect::new_size(left, top, width, height)
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum TouchControlType {
    None,
    Dialog,
    Controls,
}

#[derive(Copy, Clone, Debug)]
pub struct TouchPoint {
    pub id: u64,
    pub touch_id: u64,
    pub position: (f64, f64),
    pub first_position: (f64, f64),
    pub last_position: (f64, f64),
}

impl TouchPoint {
    pub fn is_in(&self, bounds: Rect) -> bool {
        (self.position.0 as isize) > bounds.left
            && (self.position.0 as isize) < bounds.right
            && (self.position.1 as isize) > bounds.top
            && (self.position.1 as isize) < bounds.bottom
    }
}

pub struct TouchControls {
    pub control_type: TouchControlType,
    pub points: Vec<TouchPoint>,
    pub interact_icon: bool,
    pub touch_id_counter: u64,
    pub clicks: Vec<TouchPoint>,
}

impl TouchControls {
    pub fn new() -> TouchControls {
        TouchControls {
            control_type: TouchControlType::None,
            points: Vec::with_capacity(8),
            interact_icon: false,
            touch_id_counter: 0,
            clicks: Vec::with_capacity(8),
        }
    }

    pub fn find_point_in(&self, bounds: Rect) -> Option<TouchPoint> {
        self.points
            .iter()
            .find(|p| p.is_in(bounds))
            .map(|p| *p)
    }

    pub fn point_in(&self, bounds: Rect) -> Option<u64> {
        self.find_point_in(bounds).map(|p| p.touch_id)
    }

    pub fn consume_click_in(&mut self, bounds: Rect) -> bool {
        self.clicks.retain(|p| p.touch_id != 0);

        if let Some(point) = self.clicks.iter_mut().find(|p| p.is_in(bounds)) {
            point.touch_id = 0;

            return true;
        }

        false
    }

    pub fn draw(
        &self,
        canvas_size: (f32, f32),
        scale: f32,
        constants: &EngineConstants,
        settings: &Settings,
        texture_set: &mut TextureSet,
        ctx: &mut Context,
    ) -> GameResult {
        let color = (255, 255, 255, 160);
        let (left, top, right, bottom) = screen_insets_scaled(ctx, scale);
        let layout_scale = settings.touch_layout_scale.clamp(0.0, 1.0) + 0.5;

        match self.control_type {
            TouchControlType::None => {}
            TouchControlType::Dialog => {
                let batch = texture_set.get_or_load_batch(ctx, constants, "builtin/touch")?;
                let dst = configured_rect(settings, canvas_size, Rect::new_size(
                    (canvas_size.0 - (4.0 + 48.0) + 8.0 - right) as isize,
                    (4.0 + 8.0 + top) as isize, 32, 32), TouchLayoutGroup::Action);
                batch.add_rect_scaled_tinted(dst.left as f32, dst.top as f32, color, layout_scale, layout_scale,
                    &Rect::new_size(2 * 32, 3 * 32, 32, 32));
                batch.draw(ctx)?;
            }
            TouchControlType::Controls => {
                let batch = texture_set.get_or_load_batch(ctx, constants, "builtin/touch")?;
                for x in 0..3 {
                    for y in 0..3 {
                        let mut icon_x = x;
                        if self.interact_icon && x == 1 && y == 2 { icon_x = 3; }
                        let dst = configured_rect(settings, canvas_size, Rect::new_size(
                            (4.0 + 48.0 * x as f32 + 8.0 + left) as isize,
                            (canvas_size.1 - 4.0 - 48.0 * 3.0 + 48.0 * y as f32 + 8.0 - bottom) as isize,
                            32, 32), TouchLayoutGroup::Move);
                        batch.add_rect_scaled_tinted(dst.left as f32, dst.top as f32, color, layout_scale, layout_scale,
                            &Rect::new_size(icon_x * 32, y * 32, 32, 32));
                    }
                }
                for (x, y, sprite_x, sprite_y) in [
                    (canvas_size.0 - 52.0 - right + 8.0, canvas_size.1 - 52.0 - bottom + 8.0, 3, 1),
                    (canvas_size.0 - 52.0 - right + 8.0, canvas_size.1 - 100.0 - bottom + 8.0, 3, 0),
                    (canvas_size.0 - 52.0 - right + 8.0, 4.0 + 8.0 + top, 0, 3),
                    (4.0, 4.0, 1, 3),
                ] {
                    let group = if sprite_x == 1 { TouchLayoutGroup::Fixed }
                        else if sprite_x == 3 && sprite_y == 1 { TouchLayoutGroup::Jump }
                        else { TouchLayoutGroup::Action };
                    let dst = configured_rect(settings, canvas_size, Rect::new_size(x as isize, y as isize, 32, 32), group);
                    batch.add_rect_scaled_tinted(dst.left as f32, dst.top as f32, color, layout_scale, layout_scale,
                        &Rect::new_size(sprite_x * 32, sprite_y * 32, 32, 32));
                }
                let rapid_fire_rect = configured_rect(
                    settings,
                    canvas_size,
                    Rect::new_size(
                        (canvas_size.0 - 104.0 - right) as isize,
                        (canvas_size.1 - 104.0 - bottom) as isize,
                        48,
                        48,
                    ),
                    TouchLayoutGroup::Action,
                );
                let rapid_fire_color = if settings.touch_rapid_fire {
                    (120, 255, 140, 220)
                } else {
                    color
                };
                batch.add_rect_scaled_tinted(
                    rapid_fire_rect.left as f32 + 8.0 * layout_scale,
                    rapid_fire_rect.top as f32 + 8.0 * layout_scale,
                    rapid_fire_color,
                    layout_scale,
                    layout_scale,
                    &Rect::new_size(2 * 32, 2 * 32, 32, 32),
                );
                batch.draw(ctx)?;
            }
        }

        Ok(())
    }
}
