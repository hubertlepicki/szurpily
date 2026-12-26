/// Angular turning speed in radians per second for arrow-key & touch-button yaw steering.
pub const TURN_SPEED_RAD_S: f32 = 1.90;

/// Combined keyboard and virtual on-screen touch/button input state for one frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExplorerInput {
    pub forward: bool,
    pub backward: bool,
    pub strafe_left: bool,
    pub strafe_right: bool,
    pub turn_left: bool,
    pub turn_right: bool,
    pub ascend: bool,
    pub descend: bool,
    pub sprint: bool,
    pub jump_just_pressed: bool,
    pub toggle_fly_just_pressed: bool,
}

/// Normalized movement axes and yaw rotation delta derived from [`ExplorerInput`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SteeringOutput {
    pub forward_axis: f32,
    pub strafe_axis: f32,
    pub vertical_axis: f32,
    pub yaw_delta_rad: f32,
}

/// Converts raw directional/turn inputs into movement axes and camera yaw rotation delta.
/// Positive `yaw_delta_rad` turns counter-clockwise (left) in Bevy's right-handed Y-up frame.
pub fn compute_steering(input: &ExplorerInput, dt_secs: f32) -> SteeringOutput {
    let dt = dt_secs.max(0.0);
    let forward_axis = (input.forward as i8 - input.backward as i8) as f32;
    let strafe_axis = (input.strafe_right as i8 - input.strafe_left as i8) as f32;
    let vertical_axis = (input.ascend as i8 - input.descend as i8) as f32;
    let turn_axis = (input.turn_left as i8 - input.turn_right as i8) as f32;
    SteeringOutput {
        forward_axis,
        strafe_axis,
        vertical_axis,
        yaw_delta_rad: turn_axis * TURN_SPEED_RAD_S * dt,
    }
}

/// Detects a rising edge (false -> true transition) for momentary virtual HUD buttons.
pub fn rising_edge(was_pressed: bool, is_pressed: bool) -> bool {
    !was_pressed && is_pressed
}

/// Tests whether a logical point `(px, py)` lies inside an axis-aligned UI button rectangle
/// centered at `(cx, cy)` with width `w` and height `h`.
pub fn point_in_ui_rect(px: f32, py: f32, cx: f32, cy: f32, w: f32, h: f32) -> bool {
    (px - cx).abs() <= w * 0.5 && (py - cy).abs() <= h * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn left_and_right_turn_rotate_yaw_without_strafing() {
        let left = ExplorerInput {
            turn_left: true,
            ..Default::default()
        };
        let out_l = compute_steering(&left, 0.5);
        assert!(out_l.yaw_delta_rad > 0.9, "turn_left must increase yaw");
        assert_eq!(out_l.strafe_axis, 0.0, "turn_left must not strafe");

        let right = ExplorerInput {
            turn_right: true,
            ..Default::default()
        };
        let out_r = compute_steering(&right, 0.5);
        assert!(out_r.yaw_delta_rad < -0.9, "turn_right must decrease yaw");
        assert_eq!(out_r.strafe_axis, 0.0, "turn_right must not strafe");
    }

    #[test]
    fn a_and_d_strafe_without_rotating_yaw() {
        let left = ExplorerInput {
            strafe_left: true,
            ..Default::default()
        };
        let out_l = compute_steering(&left, 0.5);
        assert_eq!(out_l.strafe_axis, -1.0);
        assert_eq!(out_l.yaw_delta_rad, 0.0);

        let right = ExplorerInput {
            strafe_right: true,
            ..Default::default()
        };
        let out_r = compute_steering(&right, 0.5);
        assert_eq!(out_r.strafe_axis, 1.0);
        assert_eq!(out_r.yaw_delta_rad, 0.0);
    }

    #[test]
    fn opposing_inputs_cancel_and_rising_edge_triggers_once() {
        let both = ExplorerInput {
            forward: true,
            backward: true,
            turn_left: true,
            turn_right: true,
            strafe_left: true,
            strafe_right: true,
            ..Default::default()
        };
        let out = compute_steering(&both, 0.25);
        assert_eq!(out.forward_axis, 0.0);
        assert_eq!(out.strafe_axis, 0.0);
        assert_eq!(out.yaw_delta_rad, 0.0);

        assert!(!rising_edge(false, false));
        assert!(rising_edge(false, true));
        assert!(!rising_edge(true, true));
        assert!(!rising_edge(true, false));

        assert!(point_in_ui_rect(100.0, 200.0, 100.0, 200.0, 48.0, 48.0));
        assert!(!point_in_ui_rect(130.0, 200.0, 100.0, 200.0, 48.0, 48.0));
    }
}
