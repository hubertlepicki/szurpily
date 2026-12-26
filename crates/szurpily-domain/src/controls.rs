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

/// Physical keys that drive exploration. Arrow keys yaw; A/D strafe; W/S and arrow up/down move.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PhysicalKeys {
    pub w: bool,
    pub a: bool,
    pub s: bool,
    pub d: bool,
    pub arrow_up: bool,
    pub arrow_down: bool,
    pub arrow_left: bool,
    pub arrow_right: bool,
    pub space: bool,
    pub key_e: bool,
    pub key_q: bool,
    pub control: bool,
    pub shift: bool,
    pub space_just_pressed: bool,
    pub f_just_pressed: bool,
}

/// On-screen buttons already resolved for this frame (strafe, not yaw).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VirtualAxes {
    pub forward: bool,
    pub backward: bool,
    pub strafe_left: bool,
    pub strafe_right: bool,
    pub ascend: bool,
    pub descend: bool,
    pub jump_just_pressed: bool,
    pub toggle_fly_just_pressed: bool,
}

/// Merges keyboard and virtual HUD axes. D-pad strafe never becomes yaw.
pub fn build_explorer_input(keys: &PhysicalKeys, virtual_axes: &VirtualAxes) -> ExplorerInput {
    ExplorerInput {
        forward: keys.w || keys.arrow_up || virtual_axes.forward,
        backward: keys.s || keys.arrow_down || virtual_axes.backward,
        strafe_left: keys.a || virtual_axes.strafe_left,
        strafe_right: keys.d || virtual_axes.strafe_right,
        turn_left: keys.arrow_left,
        turn_right: keys.arrow_right,
        ascend: keys.space || keys.key_e || virtual_axes.ascend,
        descend: keys.control || keys.key_q || virtual_axes.descend,
        sprint: keys.shift,
        jump_just_pressed: keys.space_just_pressed || virtual_axes.jump_just_pressed,
        toggle_fly_just_pressed: keys.f_just_pressed || virtual_axes.toggle_fly_just_pressed,
    }
}

/// On-screen control identity used by [`TouchOwnership`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchBinding {
    Forward,
    Backward,
    StrafeLeft,
    StrafeRight,
    Jump,
    Ascend,
    Descend,
    ToggleFly,
    ToggleLanguage,
    ToggleAreaInfo,
    ToggleMinimap,
    Interact,
    DialogueQuestChoice,
    DialogueChoice1,
    DialogueChoice2,
    DialogueClose,
    ToggleQuestTracker,
}

impl TouchBinding {
    /// D-pad directions share one sliding finger. Everything else stays on its origin button.
    pub const fn slides_across_dpad(self) -> bool {
        matches!(
            self,
            Self::Forward | Self::Backward | Self::StrafeLeft | Self::StrafeRight
        )
    }

    pub const fn is_strafe(self) -> bool {
        matches!(self, Self::StrafeLeft | Self::StrafeRight)
    }
}

const TOUCH_SLOTS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TouchSlot {
    id: u64,
    origin: TouchBinding,
    current: Option<TouchBinding>,
}

/// Remembers which finger owns which control until release, cancel, or focus loss.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TouchOwnership {
    slots: [Option<TouchSlot>; TOUCH_SLOTS],
}

impl Default for TouchOwnership {
    fn default() -> Self {
        Self {
            slots: [None; TOUCH_SLOTS],
        }
    }
}

impl TouchOwnership {
    pub fn press(&mut self, id: u64, action: TouchBinding) {
        if let Some(slot) = self.slots.iter_mut().flatten().find(|slot| slot.id == id) {
            slot.origin = action;
            slot.current = Some(action);
            return;
        }
        if let Some(empty) = self.slots.iter_mut().find(|slot| slot.is_none()) {
            *empty = Some(TouchSlot {
                id,
                origin: action,
                current: Some(action),
            });
        }
    }

    /// Moves a captured finger. Sliding updates only inside the D-pad group.
    pub fn slide(&mut self, id: u64, under_finger: Option<TouchBinding>) {
        let Some(slot) = self.slots.iter_mut().flatten().find(|slot| slot.id == id) else {
            return;
        };
        if slot.origin.slides_across_dpad() {
            slot.current = under_finger.filter(|action| action.slides_across_dpad());
        } else {
            slot.current = under_finger.filter(|action| *action == slot.origin);
        }
    }

    pub fn release(&mut self, id: u64) {
        for slot in &mut self.slots {
            if slot.is_some_and(|held| held.id == id) {
                *slot = None;
            }
        }
    }

    /// Drops every capture (focus loss or a full cancel).
    pub fn clear(&mut self) {
        self.slots = [None; TOUCH_SLOTS];
    }

    /// Retains only slots whose pointer ID satisfies `keep` (used to prune released touches).
    pub fn retain_ids(&mut self, mut keep: impl FnMut(u64) -> bool) {
        for slot in &mut self.slots {
            if let Some(held) = *slot
                && !keep(held.id)
            {
                *slot = None;
            }
        }
    }

    pub fn held(&self, id: u64) -> Option<TouchBinding> {
        self.slots
            .iter()
            .flatten()
            .find(|slot| slot.id == id)
            .and_then(|slot| slot.current)
    }

    pub fn contains(&self, id: u64) -> bool {
        self.slots.iter().flatten().any(|slot| slot.id == id)
    }

    pub fn is_empty(&self) -> bool {
        self.slots.iter().all(Option::is_none)
    }

    pub fn for_each_held(&self, mut visit: impl FnMut(TouchBinding)) {
        for slot in self.slots.iter().flatten() {
            if let Some(action) = slot.current {
                visit(action);
            }
        }
    }
}

/// Sentinel id for the mouse pointer inside [`TouchOwnership`].
pub const POINTER_MOUSE_ID: u64 = u64::MAX;

/// Axis-aligned HUD footprint in viewport pixels (origin at the top-left).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudRect {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

impl HudRect {
    pub const fn right(self) -> f32 {
        self.left + self.width
    }

    pub const fn bottom(self) -> f32 {
        self.top + self.height
    }

    pub fn overlaps(self, other: Self) -> bool {
        if self.width <= 0.0 || self.height <= 0.0 || other.width <= 0.0 || other.height <= 0.0 {
            return false;
        }
        let left = self.left.max(other.left);
        let top = self.top.max(other.top);
        let right = self.right().min(other.right());
        let bottom = self.bottom().min(other.bottom());
        right - left > 0.0 && bottom - top > 0.0
    }

    pub fn inside_viewport(self, viewport_w: f32, viewport_h: f32) -> bool {
        if self.width <= 0.0 || self.height <= 0.0 {
            return true;
        }
        self.left >= -0.01
            && self.top >= -0.01
            && self.right() <= viewport_w + 0.01
            && self.bottom() <= viewport_h + 0.01
    }
}

/// Sizes and footprints for the exploration HUD at one viewport.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResponsiveHudLayout {
    pub compact: bool,
    pub legend_visible: bool,
    pub lore_starts_collapsed: bool,
    pub minimap_starts_collapsed: bool,
    pub margin: f32,
    pub minimap_side_px: f32,
    pub dpad_button_px: f32,
    pub dpad_gap_px: f32,
    pub action_width_px: f32,
    pub action_height_px: f32,
    pub action_gap_px: f32,
    pub info: HudRect,
    pub lore_header: HudRect,
    pub lore_body_expanded: HudRect,
    pub minimap_collapsed: HudRect,
    pub minimap_expanded: HudRect,
    pub dpad: HudRect,
    pub actions_walk: HudRect,
    pub actions_fly: HudRect,
}

/// `true` when the viewport is a short or narrow landscape phone/tablet.
pub fn is_compact_viewport(viewport_w: f32, viewport_h: f32) -> bool {
    viewport_h < 540.0 || viewport_w < 900.0
}

/// Ascend and Descend are on-screen only while free-flying. Descend stays hidden in ground walk.
pub fn show_fly_vertical_buttons(free_fly: bool) -> (bool, bool) {
    (free_fly, free_fly)
}

/// Pure layout for desktop (`1280×720+`) and short landscape phones.
/// Footprints reserve the expanded minimap and the free-fly action stack so those states cannot overlap.
pub fn compute_hud_layout(viewport_w: f32, viewport_h: f32) -> ResponsiveHudLayout {
    let w = viewport_w.max(1.0);
    let h = viewport_h.max(1.0);
    let compact = is_compact_viewport(w, h);
    let margin = if compact { 8.0 } else { 16.0 };
    let col_gap = if compact { 6.0 } else { 8.0 };
    let dpad_button_px = if !compact {
        48.0
    } else if h < 400.0 {
        34.0
    } else {
        40.0
    };
    let dpad_gap_px = if compact { 4.0 } else { 6.0 };
    let action_height_px = if !compact {
        44.0
    } else if h < 400.0 {
        32.0
    } else {
        36.0
    };
    let action_width_px = if compact { 68.0 } else { 74.0 };
    let action_gap_px = if compact { 4.0 } else { 8.0 };
    let minimap_side_px = if compact {
        let by_h = (h * 0.30).clamp(116.0, 148.0);
        let by_w = ((w - 280.0) * 0.35).clamp(116.0, 148.0);
        by_h.min(by_w)
    } else {
        216.0
    };
    let pad = if compact { 6.0 } else { 8.0 };
    let header_h = if compact { 22.0 } else { 26.0 };
    let map_gap = if compact { 4.0 } else { 6.0 };
    let header_inner = if compact {
        minimap_side_px.max(200.0)
    } else {
        minimap_side_px
    };
    let minimap_w = header_inner + pad * 2.0;
    let minimap_expanded_h = pad + header_h + map_gap + minimap_side_px + pad;
    let minimap_collapsed_h = pad + header_h + pad;
    let minimap_left = w - margin - minimap_w;
    let max_info_w = if compact { 360.0 } else { 485.0 };
    let info_w = (w - margin * 3.0 - minimap_w).clamp(140.0, max_info_w);
    let info_h = if compact { 48.0 } else { 74.0 };
    let lore_header_h = if compact { 26.0 } else { 32.0 };
    let dpad_span = dpad_button_px * 3.0 + dpad_gap_px * 2.0;
    let dpad = HudRect {
        left: margin,
        top: h - margin - dpad_span,
        width: dpad_span,
        height: dpad_span,
    };
    let fly_h = action_height_px * 3.0 + action_gap_px * 2.0;
    let walk_h = action_height_px * 2.0 + action_gap_px;
    let actions_left = w - margin - action_width_px;
    let actions_fly = HudRect {
        left: actions_left,
        top: h - margin - fly_h,
        width: action_width_px,
        height: fly_h,
    };
    let actions_walk = HudRect {
        left: actions_left,
        top: h - margin - walk_h,
        width: action_width_px,
        height: walk_h,
    };
    let info = HudRect {
        left: margin,
        top: margin,
        width: info_w,
        height: info_h,
    };
    let lore_header = HudRect {
        left: margin,
        top: info.bottom() + col_gap,
        width: info_w,
        height: lore_header_h,
    };
    let body_top = lore_header.bottom() + col_gap;
    let body_avail = (dpad.top - 8.0 - body_top).max(0.0);
    let lore_body_h = if compact {
        body_avail.min(64.0)
    } else {
        body_avail.min(120.0)
    };
    ResponsiveHudLayout {
        compact,
        legend_visible: !compact,
        lore_starts_collapsed: compact,
        minimap_starts_collapsed: compact,
        margin,
        minimap_side_px,
        dpad_button_px,
        dpad_gap_px,
        action_width_px,
        action_height_px,
        action_gap_px,
        info,
        lore_header,
        lore_body_expanded: HudRect {
            left: margin,
            top: body_top,
            width: info_w,
            height: lore_body_h,
        },
        minimap_collapsed: HudRect {
            left: minimap_left,
            top: margin,
            width: minimap_w,
            height: minimap_collapsed_h,
        },
        minimap_expanded: HudRect {
            left: minimap_left,
            top: margin,
            width: minimap_w,
            height: minimap_expanded_h,
        },
        dpad,
        actions_walk,
        actions_fly,
    }
}

/// `true` when every visible footprint sits inside the viewport and none overlap.
pub fn hud_layout_is_clear(
    layout: &ResponsiveHudLayout,
    viewport_w: f32,
    viewport_h: f32,
    lore_expanded: bool,
    minimap_expanded: bool,
    free_fly: bool,
) -> bool {
    let regions = [
        layout.info,
        layout.lore_header,
        if lore_expanded {
            layout.lore_body_expanded
        } else {
            HudRect {
                left: 0.0,
                top: 0.0,
                width: 0.0,
                height: 0.0,
            }
        },
        if minimap_expanded {
            layout.minimap_expanded
        } else {
            layout.minimap_collapsed
        },
        layout.dpad,
        if free_fly {
            layout.actions_fly
        } else {
            layout.actions_walk
        },
    ];
    for region in regions {
        if !region.inside_viewport(viewport_w, viewport_h) {
            return false;
        }
    }
    for (index, region) in regions.iter().enumerate() {
        for other in regions.iter().skip(index + 1) {
            if region.overlaps(*other) {
                return false;
            }
        }
    }
    true
}

/// Desktop FPS pointer capture. The app supplies whether the OS or browser currently owns the lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PointerLockState {
    pub engaged: bool,
    /// Frames to wait for the browser or OS to report the lock before treating it as rejected.
    pub confirm_grace: u8,
    pub saw_browser_lock: bool,
    pub discard_next_delta: bool,
}

const POINTER_LOCK_CONFIRM_GRACE: u8 = 45;

/// Inputs for one pointer-lock step. Touch must not set a viewport click that engages capture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PointerLockInput {
    pub viewport_mouse_click: bool,
    pub from_touch: bool,
    pub esc: bool,
    pub focused: bool,
    pub modal_or_dialogue: bool,
    pub release_requested: bool,
    pub actual_locked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointerLockStep {
    pub state: PointerLockState,
    pub request_lock: bool,
    pub request_unlock: bool,
    /// Raw mouse motion turns the camera with no button held.
    pub captured_look: bool,
}

/// Advances pointer capture. A viewport click engages it. Esc, focus loss, a modal, an explicit
/// release, or a confirmed lock that the browser dropped all release it immediately.
pub fn step_pointer_lock(mut state: PointerLockState, input: PointerLockInput) -> PointerLockStep {
    let mut request_lock = false;
    let mut request_unlock = false;
    let release =
        input.esc || !input.focused || input.modal_or_dialogue || input.release_requested;
    if release {
        if state.engaged {
            request_unlock = true;
        }
        state = PointerLockState::default();
    } else if state.engaged {
        if input.actual_locked {
            state.confirm_grace = 0;
            state.saw_browser_lock = true;
        } else if state.confirm_grace > 0 {
            state.confirm_grace -= 1;
        } else {
            request_unlock = true;
            state = PointerLockState::default();
        }
    } else if input.viewport_mouse_click && !input.from_touch {
        state.engaged = true;
        state.confirm_grace = POINTER_LOCK_CONFIRM_GRACE;
        state.discard_next_delta = true;
        state.saw_browser_lock = false;
        request_lock = true;
        if input.actual_locked {
            state.confirm_grace = 0;
            state.saw_browser_lock = true;
        }
    }
    let captured_look = state.engaged && state.saw_browser_lock;
    PointerLockStep {
        state,
        request_lock,
        request_unlock,
        captured_look,
    }
}

/// Returns the yaw/pitch delta while captured. The first sample after the lock is confirmed is `(0, 0)`.
pub fn take_pointer_look_delta(
    state: &mut PointerLockState,
    delta_x: f32,
    delta_y: f32,
) -> Option<(f32, f32)> {
    if !state.engaged || !state.saw_browser_lock {
        return None;
    }
    if state.discard_next_delta {
        if delta_x != 0.0 || delta_y != 0.0 {
            state.discard_next_delta = false;
        }
        return Some((0.0, 0.0));
    }
    Some((delta_x, delta_y))
}

/// Unlocked click-drag look. Captured mode does not also drag. HUD-owned left clicks do not drag.
pub fn unlocked_drag_look(
    left_held: bool,
    right_held: bool,
    left_owned_by_hud: bool,
    pointer_captured: bool,
) -> bool {
    if pointer_captured {
        return false;
    }
    right_held || (left_held && !left_owned_by_hud)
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

    #[test]
    fn keyboard_wasd_strafes_and_arrows_yaw_or_move() {
        let left = build_explorer_input(
            &PhysicalKeys {
                a: true,
                ..Default::default()
            },
            &VirtualAxes::default(),
        );
        let steered = compute_steering(&left, 0.5);
        assert!(left.strafe_left);
        assert!(!left.turn_left);
        assert_eq!(steered.strafe_axis, -1.0);
        assert_eq!(steered.yaw_delta_rad, 0.0);

        let right = build_explorer_input(
            &PhysicalKeys {
                d: true,
                ..Default::default()
            },
            &VirtualAxes::default(),
        );
        assert!(right.strafe_right);
        assert_eq!(compute_steering(&right, 0.5).yaw_delta_rad, 0.0);

        let yaw_left = build_explorer_input(
            &PhysicalKeys {
                arrow_left: true,
                ..Default::default()
            },
            &VirtualAxes::default(),
        );
        let yaw = compute_steering(&yaw_left, 0.5);
        assert!(yaw_left.turn_left);
        assert!(!yaw_left.strafe_left);
        assert!(yaw.yaw_delta_rad > 0.9);
        assert_eq!(yaw.strafe_axis, 0.0);

        let yaw_right = build_explorer_input(
            &PhysicalKeys {
                arrow_right: true,
                ..Default::default()
            },
            &VirtualAxes::default(),
        );
        assert!(compute_steering(&yaw_right, 0.5).yaw_delta_rad < -0.9);

        let forward = build_explorer_input(
            &PhysicalKeys {
                w: true,
                ..Default::default()
            },
            &VirtualAxes::default(),
        );
        let arrow_forward = build_explorer_input(
            &PhysicalKeys {
                arrow_up: true,
                ..Default::default()
            },
            &VirtualAxes::default(),
        );
        assert_eq!(compute_steering(&forward, 0.1).forward_axis, 1.0);
        assert_eq!(compute_steering(&arrow_forward, 0.1).forward_axis, 1.0);
        assert_eq!(compute_steering(&arrow_forward, 0.1).yaw_delta_rad, 0.0);

        let back = build_explorer_input(
            &PhysicalKeys {
                s: true,
                ..Default::default()
            },
            &VirtualAxes::default(),
        );
        let arrow_back = build_explorer_input(
            &PhysicalKeys {
                arrow_down: true,
                ..Default::default()
            },
            &VirtualAxes::default(),
        );
        assert_eq!(compute_steering(&back, 0.1).forward_axis, -1.0);
        assert_eq!(compute_steering(&arrow_back, 0.1).forward_axis, -1.0);
    }

    #[test]
    fn on_screen_dpad_chevrons_strafe_instead_of_yaw() {
        assert!(TouchBinding::StrafeLeft.is_strafe());
        assert!(TouchBinding::StrafeRight.is_strafe());
        assert!(TouchBinding::StrafeLeft.slides_across_dpad());
        assert!(!TouchBinding::Jump.slides_across_dpad());

        let from_dpad = build_explorer_input(
            &PhysicalKeys::default(),
            &VirtualAxes {
                strafe_left: true,
                strafe_right: false,
                ..Default::default()
            },
        );
        let steered = compute_steering(&from_dpad, 0.5);
        assert!(from_dpad.strafe_left);
        assert!(!from_dpad.turn_left);
        assert_eq!(steered.strafe_axis, -1.0);
        assert_eq!(steered.yaw_delta_rad, 0.0);

        let right = build_explorer_input(
            &PhysicalKeys::default(),
            &VirtualAxes {
                strafe_right: true,
                ..Default::default()
            },
        );
        assert_eq!(compute_steering(&right, 0.5).strafe_axis, 1.0);
        assert_eq!(compute_steering(&right, 0.5).yaw_delta_rad, 0.0);
    }

    #[test]
    fn touch_ownership_slides_dpad_and_locks_jump_descend_and_toggles() {
        let mut own = TouchOwnership::default();
        own.press(1, TouchBinding::Forward);
        own.slide(1, Some(TouchBinding::StrafeRight));
        assert_eq!(own.held(1), Some(TouchBinding::StrafeRight));
        own.slide(1, Some(TouchBinding::Jump));
        assert_eq!(own.held(1), None, "a D-pad finger must not adopt Jump");

        own.press(2, TouchBinding::Jump);
        own.slide(2, Some(TouchBinding::StrafeLeft));
        assert_eq!(own.held(2), None);
        own.slide(2, Some(TouchBinding::Jump));
        assert_eq!(own.held(2), Some(TouchBinding::Jump));

        own.press(3, TouchBinding::Descend);
        own.slide(3, Some(TouchBinding::Ascend));
        assert_eq!(own.held(3), None);
        own.slide(3, Some(TouchBinding::Descend));
        assert_eq!(own.held(3), Some(TouchBinding::Descend));

        own.press(4, TouchBinding::ToggleFly);
        own.slide(4, Some(TouchBinding::ToggleMinimap));
        assert_eq!(own.held(4), None);
        own.slide(4, Some(TouchBinding::ToggleFly));
        assert_eq!(own.held(4), Some(TouchBinding::ToggleFly));

        own.release(2);
        assert_eq!(own.held(2), None);
        assert!(own.contains(4));

        own.clear();
        assert!(own.is_empty());
        assert_eq!(own.held(1), None);
        assert!(!own.contains(3));
    }

    #[test]
    fn touch_cancel_clears_one_capture_and_focus_loss_clears_all() {
        let mut own = TouchOwnership::default();
        own.press(7, TouchBinding::StrafeLeft);
        own.press(8, TouchBinding::Backward);
        own.release(7);
        assert!(!own.contains(7));
        assert_eq!(own.held(8), Some(TouchBinding::Backward));
        own.clear();
        assert!(own.is_empty());
    }

    #[test]
    fn compact_and_desktop_layouts_do_not_overlap_when_minimap_and_fly_are_open() {
        let sizes = [
            (1280.0, 720.0),
            (667.0, 375.0),
            (844.0, 390.0),
            (915.0, 412.0),
        ];
        for (w, h) in sizes {
            let layout = compute_hud_layout(w, h);
            let compact = is_compact_viewport(w, h);
            assert_eq!(layout.compact, compact);
            assert_eq!(layout.legend_visible, !compact);
            assert_eq!(layout.lore_starts_collapsed, compact);
            assert_eq!(layout.minimap_starts_collapsed, compact);
            if compact {
                assert!(
                    (116.0..=148.0).contains(&layout.minimap_side_px),
                    "minimap {} at {w}x{h}",
                    layout.minimap_side_px
                );
            }
            let (show_up, show_down) = show_fly_vertical_buttons(true);
            assert!(show_up && show_down);
            let (walk_up, walk_down) = show_fly_vertical_buttons(false);
            assert!(!walk_up && !walk_down);
            for lore in [false, true] {
                for map in [false, true] {
                    for fly in [false, true] {
                        assert!(
                            hud_layout_is_clear(&layout, w, h, lore, map, fly),
                            "overlap at {w}x{h} lore={lore} map={map} fly={fly}"
                        );
                    }
                }
            }
        }
    }

    fn focused_mouse() -> PointerLockInput {
        PointerLockInput {
            focused: true,
            ..Default::default()
        }
    }

    #[test]
    fn viewport_click_engages_lock_and_hud_or_touch_clicks_do_not() {
        let engaged = step_pointer_lock(
            PointerLockState::default(),
            PointerLockInput {
                viewport_mouse_click: true,
                ..focused_mouse()
            },
        );
        assert!(engaged.request_lock);
        assert!(engaged.state.engaged);
        assert!(engaged.state.discard_next_delta);
        assert!(!engaged.captured_look);

        let hud = step_pointer_lock(PointerLockState::default(), focused_mouse());
        assert!(!hud.state.engaged);
        assert!(!hud.request_lock);

        let touch = step_pointer_lock(
            PointerLockState::default(),
            PointerLockInput {
                viewport_mouse_click: true,
                from_touch: true,
                ..focused_mouse()
            },
        );
        assert!(!touch.state.engaged);
        assert!(!touch.request_lock);
    }

    #[test]
    fn first_motion_after_confirmed_lock_is_discarded() {
        let engaged = step_pointer_lock(
            PointerLockState::default(),
            PointerLockInput {
                viewport_mouse_click: true,
                actual_locked: true,
                ..focused_mouse()
            },
        );
        assert!(engaged.captured_look);
        let mut state = engaged.state;
        assert_eq!(take_pointer_look_delta(&mut state, 0.0, 0.0), Some((0.0, 0.0)));
        assert!(state.discard_next_delta);
        assert_eq!(
            take_pointer_look_delta(&mut state, 12.0, -5.0),
            Some((0.0, 0.0))
        );
        assert_eq!(
            take_pointer_look_delta(&mut state, 12.0, -5.0),
            Some((12.0, -5.0))
        );
        assert!(!unlocked_drag_look(true, true, false, true));
    }

    #[test]
    fn esc_focus_loss_modal_and_external_unlock_release_immediately() {
        let locked = PointerLockState {
            engaged: true,
            confirm_grace: 0,
            saw_browser_lock: true,
            discard_next_delta: false,
        };
        for input in [
            PointerLockInput {
                esc: true,
                actual_locked: true,
                ..focused_mouse()
            },
            PointerLockInput {
                focused: false,
                actual_locked: true,
                ..Default::default()
            },
            PointerLockInput {
                modal_or_dialogue: true,
                actual_locked: true,
                ..focused_mouse()
            },
            PointerLockInput {
                release_requested: true,
                actual_locked: true,
                ..focused_mouse()
            },
            PointerLockInput {
                actual_locked: false,
                ..focused_mouse()
            },
        ] {
            let step = step_pointer_lock(locked, input);
            assert!(!step.state.engaged, "{input:?}");
            assert!(step.request_unlock);
            assert!(!step.captured_look);
        }
    }

    #[test]
    fn unlocked_drag_look_works_and_a_rejected_lock_does_not_stick() {
        assert!(unlocked_drag_look(true, false, false, false));
        assert!(unlocked_drag_look(false, true, true, false));
        assert!(!unlocked_drag_look(true, false, true, false));

        let requested = step_pointer_lock(
            PointerLockState::default(),
            PointerLockInput {
                viewport_mouse_click: true,
                ..focused_mouse()
            },
        );
        let mut state = requested.state;
        while state.confirm_grace > 0 {
            let waiting = step_pointer_lock(
                state,
                PointerLockInput {
                    actual_locked: false,
                    ..focused_mouse()
                },
            );
            assert!(waiting.state.engaged);
            assert!(!waiting.captured_look);
            state = waiting.state;
        }
        let rejected = step_pointer_lock(
            state,
            PointerLockInput {
                actual_locked: false,
                ..focused_mouse()
            },
        );
        assert!(!rejected.state.engaged);
        assert!(rejected.request_unlock);
    }

    #[test]
    fn single_frame_touch_tap_and_fast_mouse_click_fire_once_without_sticking_or_locking() {
        let mut own = TouchOwnership::default();
        let mut prev_fly = false;

        // Frame 1: fast touch tap starts and ends in the same frame.
        // Press happens before activation readout; release & stale-id prune happen after readout.
        own.press(42, TouchBinding::ToggleFly);
        let mut fly_held = false;
        own.for_each_held(|b| {
            if b == TouchBinding::ToggleFly {
                fly_held = true;
            }
        });
        assert!(rising_edge(prev_fly, fly_held));
        prev_fly = fly_held;
        own.release(42);
        own.retain_ids(|id| id == POINTER_MOUSE_ID);
        assert!(!own.contains(42), "single-frame touch tap must not stick");

        // Frame 2: idle frame sees button released cleanly.
        let mut fly_held_next = false;
        own.for_each_held(|b| {
            if b == TouchBinding::ToggleFly {
                fly_held_next = true;
            }
        });
        assert!(!fly_held_next);
        assert!(!rising_edge(prev_fly, fly_held_next));

        // Fast mouse click (just_pressed && !mouse_down in same frame) must capture UI for this frame
        // so pointer lock does not engage, then release before the next frame.
        own.press(POINTER_MOUSE_ID, TouchBinding::ToggleMinimap);
        let captured_by_ui = own.contains(POINTER_MOUSE_ID);
        assert!(captured_by_ui);
        let lock_step = step_pointer_lock(
            PointerLockState::default(),
            PointerLockInput {
                viewport_mouse_click: !captured_by_ui,
                ..focused_mouse()
            },
        );
        assert!(!lock_step.request_lock, "fast HUD click must not leak into pointer lock");
        own.release(POINTER_MOUSE_ID);
        assert!(own.is_empty());

        // Stale non-mouse touch missing from active touches is pruned while active mouse capture stays.
        own.press(POINTER_MOUSE_ID, TouchBinding::Forward);
        own.press(99, TouchBinding::Jump);
        own.retain_ids(|id| id == POINTER_MOUSE_ID);
        assert!(own.contains(POINTER_MOUSE_ID));
        assert!(!own.contains(99));
    }
}
