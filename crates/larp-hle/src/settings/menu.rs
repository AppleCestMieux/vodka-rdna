//! The settings menu over the game: toggled with `LARP_MENU_KEY` (default F4), driven by a pad's
//! d-pad or left stick, A and B and the shoulders, or by the keyboard's
//! arrows, Enter, Escape, Tab and the page keys (`crate::modules::gameinput`
//! gives the buttons held at each of its polls). While it is open, and
//! until everything is let go after it closes, the title is given no pad
//! or keyboard input. Drawn by `larp_gpu::overlay`.

use std::time::{Duration, Instant};

use larp_game::settings::{Page, Target, When};
use larp_gpu::overlay::{self, Band, Panel, Row, Span, Tone};

use crate::modules::gameinput::mnk;
use crate::vehicle::AutoCenterMode;

use super::{Pick, QUEUED, State, file, fr, lang::Lang, save, state, zh};

/// The menu's actions, as bits of what is held.
pub const UP: u32 = 1;
pub const DOWN: u32 = 2;
pub const LEFT: u32 = 4;
pub const RIGHT: u32 = 8;
pub const CONFIRM: u32 = 0x10;
pub const BACK: u32 = 0x20;
pub const PREV_PAGE: u32 = 0x40;
pub const NEXT_PAGE: u32 = 0x80;
pub const TOGGLE: u32 = 0x100;
/// F7 switches the `first_person` option even when the menu is closed.
pub const FIRST_PERSON: u32 = 0x200;

const DIRECTIONS: u32 = UP | DOWN | LEFT | RIGHT;
/// A direction held repeats after this, then this often.
const REPEAT_AFTER: Duration = Duration::from_millis(350);
const REPEAT_EVERY: Duration = Duration::from_millis(90);

const COLUMNS: u16 = 76;
/// Options shown at once; the list scrolls past them.
const VISIBLE: usize = 14;
const LABEL_AT: u16 = 2;
const VALUE_AT: u16 = 34;
const WHEN_AT: u16 = 60;
/// Rows of the selected option's description.
const ABOUT_ROWS: usize = 2;
/// Rows of when its change takes effect.
const EFFECT_ROWS: usize = 2;

const PAGES: [Page; 2] = [Page::Picture, Page::Untested];
const CONTROLS_PAGE: usize = 2;
const PAGE_COUNT: usize = 3;

/// Shown on every settings-menu page. GPL-3.0 notice.
const CREDITS: &str = "Basé sur vodka-rdna, VODKA et larp — GPL-3.0";

/// Virtual-key of the settings menu. `LARP_MENU_KEY` accepts `F1`–`F24` or `0xNN`.
/// Empty, unset, or unknown values use F4 (`VK_F4` = `0x73`). F4 is not another
/// hotkey: F5–F9 stay on-foot, cursor, first person, vehicle camera, and the HUD.
pub fn menu_vk() -> u8 {
    static VK: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *VK.get_or_init(|| {
        let spec = std::env::var("LARP_MENU_KEY").ok();
        let vk = menu_vk_from_spec(spec.as_deref());
        if spec.as_deref().is_some_and(|s| {
            let t = s.trim();
            !t.is_empty() && parse_menu_vk(t).is_none()
        }) {
            tracing::warn!(
                key = spec.as_deref().unwrap_or(""),
                "LARP_MENU_KEY is not F1-F24 or 0xNN; using F4"
            );
        }
        vk
    })
}

/// Label drawn in the menu hints (`F4` by default).
pub(super) fn menu_key_label() -> String {
    let vk = menu_vk();
    if (0x70..=0x87).contains(&vk) {
        format!("F{}", u16::from(vk) - 0x6F)
    } else {
        format!("0x{vk:02X}")
    }
}

fn menu_vk_from_spec(spec: Option<&str>) -> u8 {
    const DEFAULT: u8 = 0x73;
    let Some(raw) = spec else {
        return DEFAULT;
    };
    let name = raw.trim();
    if name.is_empty() {
        return DEFAULT;
    }
    parse_menu_vk(name).unwrap_or(DEFAULT)
}

fn parse_menu_vk(name: &str) -> Option<u8> {
    let upper = name.trim().to_ascii_uppercase();
    if let Some(rest) = upper.strip_prefix('F') {
        if let Ok(n) = rest.parse::<u8>() {
            if (1..=24).contains(&n) {
                return Some(0x6F + n);
            }
        }
    }
    if let Some(hex) = upper.strip_prefix("0X") {
        return u8::from_str_radix(hex, 16).ok().filter(|v| (1..255).contains(v));
    }
    None
}

fn credits_row() -> Row {
    row(Band::Plain, vec![span(1, CREDITS, Tone::Dim)])
}

const AIM_SENS_STEPS: &[f32] = &[
    0.0004, 0.0006, 0.0008, 0.0010, 0.0012, 0.0015, 0.0018, 0.0022, 0.0026, 0.0030, 0.0040, 0.0050,
    0.0060,
];

const STICK_SENS_STEPS: &[f32] = &[0.045, 0.075, 0.100, 0.135, 0.175, 0.220, 0.280, 0.350];

#[derive(Clone, Copy, Debug)]
enum ControlRow {
    AimSensitivity,
    StickSensitivity,
    InvertY,
    SprintMode,
    KeyboardDriving,
    VehicleAutoCenter,
    NativeActions,
    WheelWeaponSwitch,
    PromptStyle,
    Bind(usize),
    ApplyStandardPreset,
    ApplyClassicPreset,
    ResetDefaults,
}

fn control_rows() -> Vec<ControlRow> {
    let mut rows = vec![
        ControlRow::AimSensitivity,
        ControlRow::StickSensitivity,
        ControlRow::InvertY,
        ControlRow::SprintMode,
        ControlRow::KeyboardDriving,
        ControlRow::VehicleAutoCenter,
        ControlRow::NativeActions,
        ControlRow::WheelWeaponSwitch,
        ControlRow::PromptStyle,
    ];
    for i in 0..mnk::CONTROLS.len() {
        rows.push(ControlRow::Bind(i));
    }
    rows.push(ControlRow::ApplyStandardPreset);
    rows.push(ControlRow::ApplyClassicPreset);
    rows.push(ControlRow::ResetDefaults);
    rows
}

fn nearest_idx(steps: &[f32], cur: f32) -> usize {
    steps
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| (*a - cur).abs().total_cmp(&(*b - cur).abs()))
        .map_or(0, |(i, _)| i)
}

#[derive(Clone, Copy, Debug)]
struct Rebind {
    control_idx: usize,
    /// Wait for the Enter/A press that started rebinding to be released first.
    wait_release: bool,
}

#[derive(Default)]
pub(super) struct Menu {
    open: bool,
    page: usize,
    /// Per page: the option the cursor is on and the first one shown.
    cursor: [usize; PAGE_COUNT],
    top: [usize; PAGE_COUNT],
    /// While a value is being chosen: its index in the option's picks
    /// (0 the default on settings pages).
    edit: Option<usize>,
    /// While listening for a key or Mouse1..Mouse5 click to rebind.
    rebind: Option<Rebind>,
    /// Swallow keys until all keys are released after a rebind finishes.
    rebind_swallow: bool,
    /// What was held at the last poll.
    held: u32,
    /// The direction repeating and when it repeats next.
    repeat: Option<(u32, Instant)>,
    /// Closed, and the title gets nothing until all is let go.
    swallow: bool,
    /// A line for the next panel (status / feedback note).
    note: Option<String>,
}

/// The options of settings page `page`, by index into the state's: not one given
/// at the launch alone.
fn on_page(s: &State, page: usize) -> Vec<usize> {
    (0..s.opts.len())
        .filter(|&i| s.opts[i].def.page == PAGES[page] && !s.opts[i].def.at_launch() && !s.opts[i].def.ini_only())
        .collect()
}

fn index(pick: Pick) -> usize {
    pick.map_or(0, |i| i + 1)
}

fn pick(index: usize) -> Pick {
    index.checked_sub(1)
}

/// Whether the menu leaves out choice `index` (as [`index`] counts) of
/// `def`: Native / DLAA on a Series S, where the title asserts at a native
/// render size (`larp_gpu::dlss` answers it as Quality there anyway).
fn hidden(def: &larp_game::settings::Setting, index: usize) -> bool {
    matches!(def.target, Target::UpscalerScale)
        && pick(index).is_some_and(|i| def.choices[i].value >= 0.98)
        && larp_gpu::console::current() == larp_gpu::console::Console::SeriesS
}

/// The next choice from `from` by `step` (1 or `n - 1`) of `n`, past those
/// the menu leaves out.
fn step_choice(def: &larp_game::settings::Setting, from: usize, step: usize, n: usize) -> usize {
    let mut at = from;
    for _ in 0..n {
        at = (at + step) % n;
        if !hidden(def, at) {
            break;
        }
    }
    at
}

/// The menu's share of a poll of the input (without raw keyboard keys).
pub fn input(held: u32, anything: bool) -> bool {
    input_with_keys(held, anything, &[])
}

/// The menu's share of a poll of the input: `held` actions, `anything` pressed,
/// and `raw_vks` (currently held keyboard virtual keys for live key rebinding).
/// Returns true if the title is to get no input from this poll.
pub fn input_with_keys(held: u32, anything: bool, raw_vks: &[u8]) -> bool {
    let mut guard = state();
    let Some(s) = guard.as_mut() else {
        return false;
    };

    // While listening for a rebind, capture the next keyboard key or Mouse1..Mouse5 click.
    if s.menu.open
        && let Some(mut rb) = s.menu.rebind
    {
        if rb.wait_release {
            mnk::set_capturing_rebind(false);
            let _ = mnk::take_rebind_mouse_vk();
            if (held & CONFIRM) == 0 && raw_vks.is_empty() {
                rb.wait_release = false;
                s.menu.rebind = Some(rb);
                mnk::set_capturing_rebind(true);
            }
            s.menu.held = held;
            return true;
        }
        let is_modifier = |vk: u8| matches!(vk, 0x10..=0x12 | 0xA0..=0xA5);
        let key_vk = mnk::take_rebind_mouse_vk()
            .or_else(|| raw_vks.iter().copied().find(|&vk| vk != 0 && !is_modifier(vk)))
            .or_else(|| raw_vks.iter().copied().find(|&vk| vk != 0));
        if let Some(vk) = key_vk {
            mnk::set_capturing_rebind(false);
            if vk == menu_vk() {
                close(s);
                s.menu.held = held;
                return true;
            }
            s.menu.rebind = None;
            s.menu.rebind_swallow = true;
            let meta = mnk::CONTROLS[rb.control_idx];
            let (label, _) = loc_binding(meta.key, meta.label, meta.about);
            if vk == 0x1B /* Esc */ {
                s.menu.note = Some(match lang() {
                    Lang::Zh => "已取消改键。".to_owned(),
                    Lang::Fr => fr::phrase("note_cancelled").to_owned(),
                    Lang::En => "Rebind cancelled.".to_owned(),
                });
            } else if vk == 0x2E /* Delete */ {
                s.menu.note = Some(match mnk::set_binding(meta.key, None) {
                    Ok(path) => {
                        let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("bindings.ini");
                        match lang() {
                            Lang::Zh => format!("已清除 {label} (已保存到 {fname})。"),
                            Lang::Fr => fr::note_cleared(label, fname),
                            Lang::En => format!("Cleared {label} (saved {fname})."),
                        }
                    }
                    Err(e) => match lang() {
                        Lang::Zh => format!("已清除 {label}，但保存失败 ({e})。"),
                        Lang::Fr => fr::note_cleared_err(label, &e),
                        Lang::En => format!("Cleared {label}, could not save ({e})."),
                    },
                });
            } else {
                let name = mnk::vk_name(vk);
                s.menu.note = Some(match mnk::set_binding(meta.key, Some(vk)) {
                    Ok(path) => {
                        let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("bindings.ini");
                        match lang() {
                            Lang::Zh => format!("已绑定 {label} -> {name} ({fname})。"),
                            Lang::Fr => fr::note_bound(label, &name, fname),
                            Lang::En => format!("Bound {label} -> {name} ({fname})."),
                        }
                    }
                    Err(e) => match lang() {
                        Lang::Zh => format!("绑定 {label} -> {name} 失败 ({e})。"),
                        Lang::Fr => fr::note_bound_err(label, &name, &e),
                        Lang::En => format!("Could not bind {label} -> {name} ({e})."),
                    },
                });
            }
            show(s);
        }
        s.menu.held = held;
        return true;
    }

    if s.menu.open && s.menu.rebind_swallow {
        let _ = mnk::take_rebind_mouse_vk();
        if raw_vks.is_empty() && held == 0 {
            s.menu.rebind_swallow = false;
        }
        s.menu.held = held;
        return true;
    }

    let pressed = held & !s.menu.held;
    s.menu.held = held;
    if pressed & FIRST_PERSON != 0
        && let Some(o) = s.opts.iter().position(|o| o.def.target == Target::FirstPerson)
    {
        change(s, o, Some(usize::from(!crate::firstperson::on())));
        if s.menu.open {
            show(s);
        }
    }
    if pressed & TOGGLE != 0 {
        if s.menu.open {
            close(s);
        } else {
            s.menu.open = true;
            s.menu.swallow = false;
            show(s);
        }
        return true;
    }
    if !s.menu.open {
        if s.menu.swallow && anything {
            return true;
        }
        s.menu.swallow = false;
        return false;
    }
    let now = Instant::now();
    let mut act = pressed;
    match s.menu.repeat {
        _ if pressed & DIRECTIONS != 0 => {
            let d = pressed & DIRECTIONS;
            s.menu.repeat = Some((d & d.wrapping_neg(), now + REPEAT_AFTER));
        }
        Some((d, _)) if held & d == 0 => s.menu.repeat = None,
        Some((d, at)) if now >= at => {
            act |= d;
            s.menu.repeat = Some((d, now + REPEAT_EVERY));
        }
        _ => {}
    }
    if act != 0 {
        act_on(s, act);
        if s.menu.open {
            show(s);
        }
    }
    true
}

fn close(s: &mut State) {
    mnk::set_capturing_rebind(false);
    s.menu.open = false;
    s.menu.edit = None;
    s.menu.rebind = None;
    s.menu.rebind_swallow = false;
    s.menu.repeat = None;
    s.menu.note = None;
    s.menu.swallow = true;
    overlay::hide();
}

fn control_choice_count(row: ControlRow) -> usize {
    match row {
        ControlRow::AimSensitivity => AIM_SENS_STEPS.len(),
        ControlRow::StickSensitivity => STICK_SENS_STEPS.len(),
        ControlRow::InvertY
        | ControlRow::KeyboardDriving
        | ControlRow::NativeActions
        | ControlRow::WheelWeaponSwitch => 2,
        ControlRow::SprintMode => mnk::SprintMode::ALL.len(),
        ControlRow::VehicleAutoCenter => 3,
        ControlRow::PromptStyle => mnk::PromptMode::ALL.len(),
        ControlRow::Bind(_) | ControlRow::ApplyStandardPreset | ControlRow::ApplyClassicPreset | ControlRow::ResetDefaults => 0,
    }
}

fn control_current_idx(row: ControlRow) -> usize {
    match row {
        ControlRow::AimSensitivity => nearest_idx(AIM_SENS_STEPS, mnk::aim_sensitivity()),
        ControlRow::StickSensitivity => nearest_idx(STICK_SENS_STEPS, mnk::stick_sensitivity()),
        ControlRow::InvertY => usize::from(mnk::invert_y()),
        ControlRow::SprintMode => mnk::SprintMode::ALL
            .iter()
            .position(|&m| m == mnk::sprint_mode())
            .unwrap_or(0),
        ControlRow::KeyboardDriving => usize::from(mnk::keyboard_driving_setting()),
        ControlRow::VehicleAutoCenter => match mnk::vehicle_auto_center_mode() {
            AutoCenterMode::Off => 0,
            AutoCenterMode::Auto => 1,
            AutoCenterMode::On => 2,
        },
        ControlRow::NativeActions => usize::from(mnk::native_actions_enabled()),
        ControlRow::WheelWeaponSwitch => usize::from(mnk::wheel_weapon_switch_enabled()),
        ControlRow::PromptStyle => mnk::PromptMode::ALL
            .iter()
            .position(|&m| m == mnk::prompt_mode())
            .unwrap_or(0),
        ControlRow::Bind(_) | ControlRow::ApplyStandardPreset | ControlRow::ApplyClassicPreset | ControlRow::ResetDefaults => 0,
    }
}

fn control_choice_text(row: ControlRow, idx: usize) -> String {
    match row {
        ControlRow::AimSensitivity => {
            format!("{:.4}", AIM_SENS_STEPS[idx.min(AIM_SENS_STEPS.len() - 1)])
        }
        ControlRow::StickSensitivity => {
            format!("{:.3}", STICK_SENS_STEPS[idx.min(STICK_SENS_STEPS.len() - 1)])
        }
        ControlRow::InvertY
        | ControlRow::KeyboardDriving
        | ControlRow::NativeActions
        | ControlRow::WheelWeaponSwitch => {
            if idx != 0 { "on" } else { "off" }.to_owned()
        }
        ControlRow::SprintMode => mnk::SprintMode::ALL
            .get(idx)
            .copied()
            .unwrap_or_default()
            .as_str()
            .to_owned(),
        ControlRow::VehicleAutoCenter => match idx {
            0 => "off",
            1 => "auto (1.5s)",
            _ => "on",
        }
        .to_owned(),
        ControlRow::PromptStyle => mnk::PromptMode::ALL
            .get(idx)
            .copied()
            .unwrap_or_default()
            .as_str()
            .to_owned(),
        ControlRow::Bind(_) | ControlRow::ApplyStandardPreset | ControlRow::ApplyClassicPreset | ControlRow::ResetDefaults => String::new(),
    }
}

fn apply_control_choice(s: &mut State, row: ControlRow, idx: usize) {
    let file_label = |p: &std::path::Path| {
        p.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("bindings.ini")
            .to_owned()
    };
    let res = match row {
        ControlRow::AimSensitivity => {
            let v = AIM_SENS_STEPS[idx.min(AIM_SENS_STEPS.len() - 1)];
            mnk::set_aim_sensitivity(v).map(|p| format!("AimSensitivity -> {v:.4} ({})", file_label(&p)))
        }
        ControlRow::StickSensitivity => {
            let v = STICK_SENS_STEPS[idx.min(STICK_SENS_STEPS.len() - 1)];
            mnk::set_stick_sensitivity(v).map(|p| format!("Sensitivity -> {v:.3} ({})", file_label(&p)))
        }
        ControlRow::InvertY => {
            let on = idx != 0;
            mnk::set_invert_y(on).map(|p| {
                format!("InvertY -> {} ({})", if on { "on" } else { "off" }, file_label(&p))
            })
        }
        ControlRow::SprintMode => {
            let mode = mnk::SprintMode::ALL.get(idx).copied().unwrap_or_default();
            mnk::set_sprint_mode(mode)
                .map(|p| format!("SprintMode -> {} ({})", mode.as_str(), file_label(&p)))
        }
        ControlRow::KeyboardDriving => {
            let on = idx != 0;
            mnk::set_keyboard_driving(on).map(|p| {
                format!("KeyboardDriving -> {} ({})", if on { "on" } else { "off" }, file_label(&p))
            })
        }
        ControlRow::VehicleAutoCenter => {
            let mode = match idx {
                0 => AutoCenterMode::Off,
                1 => AutoCenterMode::Auto,
                _ => AutoCenterMode::On,
            };
            mnk::set_vehicle_auto_center_mode(mode)
                .map(|p| format!("VehicleAutoCenter -> {} ({})", mode.as_str(), file_label(&p)))
        }
        ControlRow::NativeActions => {
            let on = idx != 0;
            mnk::set_native_actions_enabled(on).map(|p| {
                format!("NativeActions -> {} ({})", if on { "on" } else { "off" }, file_label(&p))
            })
        }
        ControlRow::WheelWeaponSwitch => {
            let on = idx != 0;
            mnk::set_wheel_weapon_switch_enabled(on).map(|p| {
                format!(
                    "WheelWeaponSwitch -> {} ({})",
                    if on { "on" } else { "off" },
                    file_label(&p)
                )
            })
        }
        ControlRow::PromptStyle => {
            let mode = mnk::PromptMode::ALL.get(idx).copied().unwrap_or_default();
            mnk::set_prompt_mode(mode).map(|p| {
                format!("Prompts -> {} (next start, {})", mode.as_str(), file_label(&p))
            })
        }
        ControlRow::Bind(_) | ControlRow::ApplyStandardPreset | ControlRow::ApplyClassicPreset | ControlRow::ResetDefaults => return,
    };
    s.menu.note = Some(match res {
        Ok(msg) => msg,
        Err(e) => format!("Could not save bindings.ini ({e})."),
    });
}

fn act_on_controls(s: &mut State, act: u32) {
    let list = control_rows();
    let at = s.menu.cursor[CONTROLS_PAGE].min(list.len().saturating_sub(1));
    let Some(&row) = list.get(at) else { return };
    s.menu.note = None;

    if let Some(e) = s.menu.edit {
        let n = control_choice_count(row).max(1);
        if act & (UP | LEFT) != 0 {
            s.menu.edit = Some((e + n - 1) % n);
        } else if act & (DOWN | RIGHT) != 0 {
            s.menu.edit = Some((e + 1) % n);
        } else if act & CONFIRM != 0 {
            s.menu.edit = None;
            apply_control_choice(s, row, e);
        } else if act & BACK != 0 {
            s.menu.edit = None;
        }
        return;
    }

    if act & UP != 0 {
        s.menu.cursor[CONTROLS_PAGE] = (at + list.len() - 1) % list.len();
    } else if act & DOWN != 0 {
        s.menu.cursor[CONTROLS_PAGE] = (at + 1) % list.len();
    } else if act & (LEFT | PREV_PAGE) != 0 {
        s.menu.page = (s.menu.page + PAGE_COUNT - 1) % PAGE_COUNT;
    } else if act & (RIGHT | NEXT_PAGE) != 0 {
        s.menu.page = (s.menu.page + 1) % PAGE_COUNT;
    } else if act & CONFIRM != 0 {
        if !mnk::enabled() {
            s.menu.note = Some(match lang() {
                Lang::Zh => "键鼠控制未启用 (请检查 Enabled=1 或 bindings.ini 语法)。".to_owned(),
                Lang::Fr => fr::phrase("note_inactive").to_owned(),
                Lang::En => "Mouse & Keyboard inactive (check Enabled=1 or bindings.ini syntax).".to_owned(),
            });
            return;
        }
        match row {
            ControlRow::Bind(i) => {
                s.menu.rebind = Some(Rebind { control_idx: i, wait_release: true });
                return;
            }
            ControlRow::ApplyStandardPreset => {
                s.menu.note = Some(match mnk::apply_layout_preset(false) {
                    Ok(p) => {
                        let fname = p.file_name().and_then(|n| n.to_str()).unwrap_or("bindings.ini");
                        match lang() {
                            Lang::Zh => format!("已切换为默认键位预设 (保留灵敏度与其他改键, {fname})。"),
                            Lang::Fr => fr::note_standard(fname),
                            Lang::En => format!("Applied Default (Standard) layout preset ({fname})."),
                        }
                    }
                    Err(e) => match lang() {
                        Lang::Zh => format!("写入 bindings.ini 失败 ({e})。"),
                        Lang::Fr => fr::note_ini_err(&e),
                        Lang::En => format!("Could not update bindings.ini ({e})."),
                    },
                });
            }
            ControlRow::ApplyClassicPreset => {
                s.menu.note = Some(match mnk::apply_layout_preset(true) {
                    Ok(p) => {
                        let fname = p.file_name().and_then(|n| n.to_str()).unwrap_or("bindings.ini");
                        match lang() {
                            Lang::Zh => format!("已切换为经典键位预设 (保留灵敏度与其他改键, {fname})。"),
                            Lang::Fr => fr::note_classic(fname),
                            Lang::En => format!("Applied Classic layout preset ({fname})."),
                        }
                    }
                    Err(e) => match lang() {
                        Lang::Zh => format!("写入 bindings.ini 失败 ({e})。"),
                        Lang::Fr => fr::note_ini_err(&e),
                        Lang::En => format!("Could not update bindings.ini ({e})."),
                    },
                });
            }
            ControlRow::ResetDefaults => {
                s.menu.note = Some(match mnk::reset_defaults() {
                    Ok(p) => {
                        let fname = p.file_name().and_then(|n| n.to_str()).unwrap_or("bindings.ini");
                        match lang() {
                            Lang::Zh => format!("已恢复全部默认键鼠控制 ({fname})。"),
                            Lang::Fr => fr::note_reset(fname),
                            Lang::En => format!("Reset all controls to defaults ({fname})."),
                        }
                    }
                    Err(e) => match lang() {
                        Lang::Zh => format!("重置 bindings.ini 失败 ({e})。"),
                        Lang::Fr => fr::note_reset_err(&e),
                        Lang::En => format!("Could not reset bindings.ini ({e})."),
                    },
                });
            }
            _ => s.menu.edit = Some(control_current_idx(row)),
        }
    } else if act & BACK != 0 {
        close(s);
        return;
    }

    let page = s.menu.page;
    let at = s.menu.cursor[page];
    let top = &mut s.menu.top[page];
    if at < *top {
        *top = at;
    } else if at >= *top + VISIBLE {
        *top = at + 1 - VISIBLE;
    }
}

fn act_on(s: &mut State, act: u32) {
    let page = s.menu.page;
    if page == CONTROLS_PAGE {
        act_on_controls(s, act);
        return;
    }
    let list = on_page(s, page);
    let at = s.menu.cursor[page].min(list.len().saturating_sub(1));
    let Some(&o) = list.get(at) else { return };
    s.menu.note = None;
    if let Some(e) = s.menu.edit {
        let def = s.opts[o].def;
        let n = def.choices.len() + 1;
        if act & (UP | LEFT) != 0 {
            s.menu.edit = Some(step_choice(def, e, n - 1, n));
        } else if act & (DOWN | RIGHT) != 0 {
            s.menu.edit = Some(step_choice(def, e, 1, n));
        } else if act & CONFIRM != 0 {
            s.menu.edit = None;
            if !hidden(def, e) {
                change(s, o, pick(e));
            }
        } else if act & BACK != 0 {
            s.menu.edit = None;
        }
        return;
    }
    if act & UP != 0 {
        s.menu.cursor[page] = (at + list.len() - 1) % list.len();
    } else if act & DOWN != 0 {
        s.menu.cursor[page] = (at + 1) % list.len();
    } else if act & (LEFT | PREV_PAGE) != 0 {
        s.menu.page = (page + PAGE_COUNT - 1) % PAGE_COUNT;
    } else if act & (RIGHT | NEXT_PAGE) != 0 {
        s.menu.page = (page + 1) % PAGE_COUNT;
    } else if act & CONFIRM != 0 {
        match s.opts[o].def.env.filter(|_| s.opts[o].env.is_some()) {
            Some(var) => {
                s.menu.note = Some(match lang() {
                    Lang::Zh => format!("已被环境变量 {var} 锁定，无法在此修改。"),
                    Lang::Fr => fr::note_env(var),
                    Lang::En => format!("Fixed by {var} in the environment: not changed here."),
                })
            }
            None => s.menu.edit = Some(index(s.opts[o].wanted)),
        }
    } else if act & BACK != 0 {
        close(s);
        return;
    }
    let page = s.menu.page;
    let at = s.menu.cursor[page];
    let top = &mut s.menu.top[page];
    if at < *top {
        *top = at;
    } else if at >= *top + VISIBLE {
        *top = at + 1 - VISIBLE;
    }
}

/// The file's value of option `o` becomes `to`: written to the file at
/// once, and given to the title at once or at the next start.
fn change(s: &mut State, o: usize, to: Pick) {
    let opt = &mut s.opts[o];
    if opt.wanted == to {
        return;
    }
    let (was, def) = (opt.text(opt.wanted), opt.def);
    opt.wanted = to;
    let text = to.map_or("default", |i| def.choices[i].text);
    s.file.set(def.key, text, def.page);
    let saved = if !s.writable {
        format!(
            "not written: {} could not be read at the start",
            s.path.display()
        )
    } else {
        match save(&s.path, &s.file.text()) {
            Ok(()) => format!("written to {}", s.path.display()),
            Err(e) => format!("not written to {} ({e})", s.path.display()),
        }
    };
    let opt = &mut s.opts[o];
    let when = match opt.when(s.live) {
        w @ (When::Now | When::Reset) if !def.target.in_block() => {
            opt.running = to;
            super::ours(def.target, to.map(|i| def.choices[i].value));
            if w == When::Now { "at once, by the layer" } else { "at the title's frame reset, which the layer asks for" }
                .to_owned()
        }
        w @ (When::Now | When::Reset) => {
            opt.queued = Some(to);
            QUEUED.store(true, std::sync::atomic::Ordering::Release);
            if w == When::Now { "at once" } else { "at once, by the title's frame reset" }.to_owned()
        }
        When::Start(why) => format!("at the next start ({why})"),
    };
    println!(
        "settings       menu: {} {} -> {}, {when}; {saved}",
        def.key,
        was,
        opt.text(to)
    );
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    let mut col = 0usize;
    let mut chars = text.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            continue;
        }
        // Collect a single CJK/wide character as its own breakable token, or a
        // contiguous run of non-whitespace narrow characters as one word.
        let mut token = String::new();
        let mut token_w = 0usize;
        if overlay::char_width(c) > 1 {
            let ch = chars.next().unwrap();
            token.push(ch);
            token_w = overlay::char_width(ch);
        } else {
            while let Some(&ch) = chars.peek() {
                if ch.is_whitespace() || overlay::char_width(ch) > 1 {
                    break;
                }
                token.push(ch);
                token_w += overlay::char_width(ch);
                chars.next();
            }
        }
        let line = lines.last_mut().expect("one line at least");
        let need_space = !line.is_empty()
            && line.chars().last().is_some_and(|prev| overlay::char_width(prev) == 1)
            && token.chars().next().is_some_and(|next| overlay::char_width(next) == 1);
        let sep = usize::from(need_space);
        if !line.is_empty() && col + sep + token_w > width {
            lines.push(token);
            col = token_w;
        } else {
            if need_space {
                line.push(' ');
                col += 1;
            }
            line.push_str(&token);
            col += token_w;
        }
    }
    lines
}

fn span(column: u16, text: impl Into<String>, tone: Tone) -> Span {
    Span { column, text: text.into(), tone }
}

fn row(band: Band, spans: Vec<Span>) -> Row {
    Row { band, spans }
}

fn rule() -> Row {
    row(Band::Rule, Vec::new())
}

fn lang() -> Lang {
    super::lang::current()
}

fn loc_choice(text: &str) -> String {
    match lang() {
        Lang::En => text.to_owned(),
        Lang::Zh => zh::choice(text),
        Lang::Fr => fr::choice(text),
    }
}

fn loc_setting<'a>(key: &str, label: &'a str, about: &'a str) -> (&'a str, &'a str) {
    match lang() {
        Lang::En => (label, about),
        Lang::Zh => zh::setting(key).unwrap_or((label, about)),
        Lang::Fr => fr::setting(key).unwrap_or((label, about)),
    }
}

fn loc_binding<'a>(key: &str, label: &'a str, about: &'a str) -> (&'a str, &'a str) {
    match lang() {
        Lang::En => (label, about),
        Lang::Zh => zh::binding(key).unwrap_or((label, about)),
        Lang::Fr => fr::binding(key).unwrap_or((label, about)),
    }
}

/// Tone of a control-row when-badge. French badges are [`fr::phrase`] `badge_later` / `badge_rebind`.
fn when_tone(when: &str) -> Tone {
    match when {
        "next start" | "下次启动" | "relance" => Tone::Later,
        "rebind" | "改键" | "touche" => Tone::Dim,
        _ => Tone::Now,
    }
}

fn when_text(when: When) -> (&'static str, Tone) {
    let tone = match when {
        When::Now | When::Reset => Tone::Now,
        When::Start(_) => Tone::Later,
    };
    let text = match lang() {
        Lang::Zh => zh::when_short(when),
        Lang::Fr => fr::when_short(when),
        Lang::En => match when {
            When::Now => "now",
            When::Reset => "now, resets",
            When::Start(_) => "next start",
        },
    };
    (text, tone)
}

fn title_bar(page: usize) -> Row {
    let heading = "Pomme d'API";
    let names: [&str; 3] = match lang() {
        Lang::Zh => ["画面", "实验性", "控制"],
        Lang::Fr => [fr::phrase("tab_image"), fr::phrase("tab_essais"), fr::phrase("tab_controls")],
        Lang::En => ["Picture", "Untested", "Controls"],
    };
    let mut title = vec![span(1, heading, Tone::Heading)];
    let tabs: Vec<(String, Tone, u16)> = names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let tone = if i == page { Tone::Value } else { Tone::Dim };
            let text = if i == page {
                format!("[{name}]")
            } else {
                format!(" {name} ")
            };
            let w = overlay::display_width(&text) as u16;
            (text, tone, w)
        })
        .collect();
    let total_w: u16 = tabs.iter().map(|(_, _, w)| *w + 1).sum();
    let mut column = COLUMNS.saturating_sub(total_w + 1);
    for (text, tone, w) in tabs {
        title.push(span(column, text, tone));
        column += w + 1;
    }
    row(Band::Title, title)
}

fn control_copy(
    en_label: &'static str,
    zh_label: &'static str,
    en_about: &'static str,
    zh_about: &'static str,
    fr_key: &'static str,
) -> (&'static str, &'static str) {
    match lang() {
        Lang::En => (en_label, en_about),
        Lang::Zh => (zh_label, zh_about),
        Lang::Fr => fr::extra(fr_key).unwrap_or((en_label, en_about)),
    }
}

fn control_row_view(r: ControlRow) -> (&'static str, String, &'static str, &'static str) {
    let when_now = match lang() {
        Lang::Zh => "立即生效",
        Lang::Fr => fr::phrase("badge_now"),
        Lang::En => "now",
    };
    let when_next = match lang() {
        Lang::Zh => "下次启动",
        Lang::Fr => fr::phrase("badge_later"),
        Lang::En => "next start",
    };
    let when_rebind = match lang() {
        Lang::Zh => "改键",
        Lang::Fr => fr::phrase("badge_rebind"),
        Lang::En => "rebind",
    };
    match r {
        ControlRow::AimSensitivity => {
            let (label, about) = control_copy(
                "Aim sensitivity",
                "瞄准灵敏度",
                "1:1 native mouse sensitivity (rad/count). Hotkeys: [ / ] adjust live.",
                "1:1 原生鼠标灵敏度 (弧度/计数)。快捷键：[ / ] 实时微调。",
                "aim_sensitivity",
            );
            (label, format!("{:.4}", mnk::aim_sensitivity()), when_now, about)
        }
        ControlRow::StickSensitivity => {
            let (label, about) = control_copy(
                "Stick sensitivity",
                "摇杆模拟灵敏度",
                "Mouse-to-right-stick speed (used on weapon wheel and Alt RightStickMouse).",
                "鼠标转右摇杆速度 (用于武器轮与按住 Alt 时的右摇杆模式)。",
                "stick_sensitivity",
            );
            (label, format!("{:.3}", mnk::stick_sensitivity()), when_now, about)
        }
        ControlRow::InvertY => {
            let (label, about) = control_copy(
                "Invert Y",
                "反转 Y 轴",
                "Invert vertical 1:1 mouse aiming.",
                "反转 1:1 鼠标瞄准的垂直方向。",
                "invert_y",
            );
            (label, loc_choice(if mnk::invert_y() { "on" } else { "off" }), when_now, about)
        }
        ControlRow::SprintMode => {
            let (label, about) = control_copy(
                "Sprint mode",
                "冲刺模式",
                "Optional Auto-Sprint mode: tap (auto-tap A), holda (hold A), click/hold (LS for Standard FPS).",
                "可选自动冲刺模式：tap (自动连点A)、holda (按住A)、click/hold (标准FPS左摇杆)。",
                "sprint_mode",
            );
            (label, loc_choice(mnk::sprint_mode().as_str()), when_now, about)
        }
        ControlRow::KeyboardDriving => {
            let (label, about) = control_copy(
                "Keyboard driving",
                "键盘驾驶",
                "W/S gas/brake, Shift/Ctrl lean, Space handbrake (boats keep jump), Q/E aircraft yaw. F5 toggles.",
                "W/S 油门刹车，Shift/Ctrl 压车，Space 手刹(船只跳跃)，Q/E 飞机偏航。F5 切换。",
                "keyboard_driving",
            );
            (label, loc_choice(if mnk::keyboard_driving_setting() { "on" } else { "off" }), when_now, about)
        }
        ControlRow::VehicleAutoCenter => {
            let (label, about) = control_copy(
                "Vehicle auto-center",
                "载具镜头自动回正",
                "Vehicle follow camera: auto (1.5s mouse hold), off (never), or on (stock). F8 cycles live.",
                "载具跟随镜头：自动 (移动鼠标后暂停1.5秒)、关 (从不) 或 开 (原版)。F8 实时切换。",
                "vehicle_auto_center",
            );
            let value = loc_choice(match mnk::vehicle_auto_center_mode() {
                AutoCenterMode::Off => "off",
                AutoCenterMode::Auto => "auto (1.5s)",
                AutoCenterMode::On => "on",
            });
            let when = if crate::vehicle::auto_center_hook_active() { when_now } else { when_next };
            (label, value, when, about)
        }
        ControlRow::NativeActions => {
            let (label, about) = control_copy(
                "Native PC actions",
                "原生 PC 动作",
                "Surgical GTA VI native controls: wheel weapon switch, H headlights, G quick-throw, X shoulder, Ctrl dive, RMB car aim.",
                "原生 PC 操控增强：滚轮切枪、H 车灯、G 快捷投掷、X 换肩、Ctrl 下潜、右键车内瞄准。",
                "native_actions",
            );
            (label, loc_choice(if mnk::native_actions_enabled() { "on" } else { "off" }), when_now, about)
        }
        ControlRow::WheelWeaponSwitch => {
            let (label, about) = control_copy(
                "Wheel weapon switch",
                "滚轮切换武器",
                "Scroll wheel cycles weapons on foot and items inside Weapon Wheel (Map zoom and Menus unaffected).",
                "步行时用鼠标滚轮切换武器，并在武器轮内切换物品 (不影响地图缩放和菜单)。",
                "wheel_weapon_switch",
            );
            (label, loc_choice(if mnk::wheel_weapon_switch_enabled() { "on" } else { "off" }), when_now, about)
        }
        ControlRow::PromptStyle => {
            let (label, about) = control_copy(
                "Button prompts",
                "按键图标风格",
                "On-screen icon style: auto (PC key caps with bindings.ini), keys, xbox, or playstation.",
                "屏幕按键提示风格：自动 (带 bindings.ini 显示键鼠)、键鼠、Xbox 或 PlayStation。",
                "prompt_style",
            );
            (label, loc_choice(mnk::prompt_mode().as_str()), when_next, about)
        }
        ControlRow::Bind(i) => {
            let m = mnk::CONTROLS[i];
            let (label, about) = loc_binding(m.key, m.label, m.about);
            (label, mnk::format_binding(m.key), when_rebind, about)
        }
        ControlRow::ApplyStandardPreset => {
            let (label, about) = control_copy(
                "Preset: GTA VI Standard",
                "键位预设: GTA VI 标准方案 (Standard)",
                "Updates A/B/X/LS/View/Sprint for GTA VI Standard (preserves sensitivity & other settings).",
                "仅更新 A/B/X/LS/View/Sprint 匹配游戏内默认方案 (保留灵敏度与其他设置)。",
                "preset_standard",
            );
            (label, loc_choice("press Enter"), when_now, about)
        }
        ControlRow::ApplyClassicPreset => {
            let (label, about) = control_copy(
                "Preset: GTA V Default (Classic)",
                "键位预设: GTA V 默认 (经典/Classic)",
                "Updates A/B/X/LS/View/Sprint for GTA V Default / Classic (preserves sensitivity & other settings).",
                "仅更新 A/B/X/LS/View/Sprint 匹配 GTA V 默认键位与游戏内 Classic 方案 (保留灵敏度与其他设置)。",
                "preset_classic",
            );
            (label, loc_choice("press Enter"), when_now, about)
        }
        ControlRow::ResetDefaults => {
            let (label, about) = control_copy(
                "Reset all controls to defaults",
                "恢复全部默认控制设置",
                "Restore all sensitivity, toggle, and key binding values in bindings.ini to defaults.",
                "将 bindings.ini 中的所有灵敏度、开关与按键绑定全部恢复为默认值。",
                "reset_defaults",
            );
            (label, loc_choice("press Enter"), when_now, about)
        }
    }
}

fn show_controls(s: &State) {
    let list = control_rows();
    let at = s.menu.cursor[CONTROLS_PAGE].min(list.len().saturating_sub(1));
    let top = s.menu.top[CONTROLS_PAGE];
    let mut rows = Vec::new();
    rows.push(title_bar(CONTROLS_PAGE));
    rows.push(row(
        Band::Plain,
        vec![
            span(
                1,
                match lang() {
                    Lang::Zh => "实时键鼠设置 (默认 GTA V 键位 / Classic 方案；底部可切换 GTA VI 标准预设)。",
                    Lang::Fr => fr::phrase("intro_controls"),
                    Lang::En => "Live Mouse & Keyboard (GTA V / Classic default; GTA VI Standard preset below).",
                },
                Tone::Dim,
            ),
            span(WHEN_AT + 6, format!("{}/{}", at + 1, list.len()), Tone::Dim),
        ],
    ));
    rows.push(rule());

    for slot in 0..VISIBLE {
        let Some(&item) = list.get(top + slot) else {
            rows.push(row(Band::Plain, Vec::new()));
            continue;
        };
        let selected = top + slot == at;
        let (label, value, when, _) = control_row_view(item);
        let label_tone = if selected { Tone::Heading } else { Tone::Text };
        let tone = when_tone(when);
        let mut spans = vec![span(LABEL_AT, label, label_tone)];
        if selected && s.menu.rebind.is_some() {
            spans.push(span(
                VALUE_AT,
                match lang() {
                    Lang::Zh => "[ 请按键... ]",
                    Lang::Fr => fr::phrase("press_key"),
                    Lang::En => "[ Press key... ]",
                },
                Tone::Later,
            ));
            spans.push(span(
                WHEN_AT,
                match lang() {
                    Lang::Zh => "等待按键",
                    Lang::Fr => fr::phrase("badge_listen"),
                    Lang::En => "listening",
                },
                Tone::Later,
            ));
        } else if let Some(e) = s.menu.edit.filter(|_| selected) {
            let choice = loc_choice(&control_choice_text(item, e));
            spans.push(span(VALUE_AT, format!("< {choice} >"), Tone::Value));
            spans.push(span(WHEN_AT, when, tone));
        } else {
            spans.push(span(VALUE_AT, value, Tone::Value));
            spans.push(span(WHEN_AT, when, tone));
        }
        rows.push(row(if selected { Band::Selected } else { Band::Plain }, spans));
    }

    rows.push(rule());
    let about_text = list.get(at).map_or("", |&item| control_row_view(item).3);
    let mut about = wrap(about_text, (COLUMNS - 2) as usize);
    about.resize(ABOUT_ROWS, String::new());
    for line in about.into_iter().take(ABOUT_ROWS) {
        rows.push(row(Band::Plain, vec![span(1, line, Tone::Text)]));
    }

    let effect_text = if s.menu.rebind.is_some() {
        match lang() {
            Lang::Zh => "按任意键盘按键或鼠标1..5键进行绑定。Esc 取消；Delete 清除绑定。".to_owned(),
            Lang::Fr => fr::phrase("effect_rebind").to_owned(),
            Lang::En => "Press any keyboard key or Mouse1..Mouse5 to bind. Esc cancels; Delete clears.".to_owned(),
        }
    } else if let Some(ControlRow::Bind(i)) = list.get(at).copied() {
        let def = mnk::CONTROLS[i].default_text;
        match lang() {
            Lang::Zh => format!("默认: {def}。立即生效并自动保存到 bindings.ini。"),
            Lang::Fr => fr::effect_default(def),
            Lang::En => format!("Default: {def}. Applies immediately and saves to bindings.ini."),
        }
    } else {
        match lang() {
            Lang::Zh => "立即生效并保存到 bindings.ini。快捷键：F5 步行模式、F6 光标、F8 镜头回正、[/] 灵敏度。".to_owned(),
            Lang::Fr => fr::phrase("effect_hotkeys").to_owned(),
            Lang::En => "Applies immediately and saves to bindings.ini. Hotkeys: F5 on-foot, F6 cursor, F8 auto-center, [/] sens.".to_owned(),
        }
    };
    let mut effect = wrap(&effect_text, (COLUMNS - 2) as usize);
    effect.resize(EFFECT_ROWS, String::new());
    for line in effect.into_iter().take(EFFECT_ROWS) {
        rows.push(row(
            Band::Plain,
            vec![span(1, line, if s.menu.rebind.is_some() { Tone::Later } else { Tone::Now })],
        ));
    }

    let status = s.menu.note.clone().unwrap_or_else(|| match mnk::bindings_path() {
        Some(p) => match lang() {
            Lang::Zh => format!("文件: {}", p.display()),
            Lang::Fr => fr::file_status(&p.display().to_string()),
            Lang::En => format!("File: {}", p.display()),
        },
        None => match lang() {
            Lang::Zh => "未启用：键鼠控制已关闭 (LARP_MNK=0、Enabled=0 或 bindings.ini 语法错误)。".to_owned(),
            Lang::Fr => fr::phrase("status_inactive").to_owned(),
            Lang::En => "Inactive: Mouse & Keyboard disabled (LARP_MNK=0, Enabled=0, or invalid bindings.ini).".to_owned(),
        },
    });
    let max_status = (COLUMNS - 2) as usize;
    let status = if overlay::display_width(&status) > max_status {
        let mut kept = Vec::new();
        let mut w = 3usize;
        for c in status.chars().rev() {
            let cw = overlay::char_width(c);
            if w + cw > max_status {
                break;
            }
            kept.push(c);
            w += cw;
        }
        let tail: String = kept.into_iter().rev().collect();
        format!("...{tail}")
    } else {
        status
    };
    rows.push(row(Band::Plain, vec![span(1, status, Tone::Later)]));
    rows.push(rule());
    let key = menu_key_label();
    let hints = if s.menu.rebind.is_some() {
        match lang() {
            Lang::Zh => "按键盘或鼠标1-5键绑定   Esc 取消   Delete 清除".to_owned(),
            Lang::Fr => fr::phrase("hint_rebind").to_owned(),
            Lang::En => "Press key or Mouse1-5   Esc cancel   Delete clear".to_owned(),
        }
    } else if s.menu.edit.is_some() {
        match lang() {
            Lang::Zh => "左右键选择   A/Enter 确认   B/Esc 取消".to_owned(),
            Lang::Fr => fr::phrase("hint_edit").to_owned(),
            Lang::En => "Left/Right choose   A/Enter set   B/Esc cancel".to_owned(),
        }
    } else {
        match lang() {
            Lang::Zh => format!("上下移动  左右切页  Enter 修改/改键  Esc 关闭  {key} 隐藏"),
            Lang::Fr => fr::hint_controls(&key),
            Lang::En => format!("Up/Down move  Left/Right tab  Enter edit/rebind  Esc close  {key} hide"),
        }
    };
    rows.push(row(Band::Plain, vec![span(1, hints, Tone::Dim)]));
    rows.push(credits_row());
    overlay::show(Panel { columns: COLUMNS, rows });
}

/// The panel for the menu as it stands, shown from the next present.
fn show(s: &State) {
    let page = s.menu.page;
    if page == CONTROLS_PAGE {
        show_controls(s);
        return;
    }
    let list = on_page(s, page);
    let at = s.menu.cursor[page].min(list.len().saturating_sub(1));
    let top = s.menu.top[page];
    let mut rows = Vec::new();
    rows.push(title_bar(page));
    let about_page = match (PAGES[page], lang()) {
        (Page::Picture, Lang::Zh) => "由游戏代码直接读取的核心画面设置。",
        (Page::Picture, Lang::Fr) => fr::phrase("page_picture"),
        (Page::Picture, Lang::En) => "Read in the title's code.",
        (Page::Untested, Lang::Zh) => "游戏内部读取的高级选项，在当前平台上的效果尚未完全验证。",
        (Page::Untested, Lang::Fr) => fr::phrase("page_untested"),
        (Page::Untested, Lang::En) => "Read by the title; their effect on this host is not known.",
    };
    rows.push(row(
        Band::Plain,
        vec![
            span(1, about_page, Tone::Dim),
            span(WHEN_AT + 6, format!("{}/{}", at + 1, list.len()), Tone::Dim),
        ],
    ));
    rows.push(rule());
    for slot in 0..VISIBLE {
        let Some(&o) = list.get(top + slot) else {
            rows.push(row(Band::Plain, Vec::new()));
            continue;
        };
        let opt = &s.opts[o];
        let selected = top + slot == at;
        let label_tone = if selected { Tone::Heading } else { Tone::Text };
        let (label, _) = loc_setting(opt.def.key, opt.def.label, opt.def.about);
        let mut spans = vec![span(LABEL_AT, label, label_tone)];
        match (&opt.env, s.menu.edit.filter(|_| selected)) {
            (Some((text, _)), _) => {
                spans.push(span(VALUE_AT, loc_choice(text), Tone::Fixed));
                spans.push(span(
                    WHEN_AT,
                    match lang() {
                        Lang::Zh => "环境变量",
                        Lang::Fr => fr::phrase("badge_env"),
                        Lang::En => "environment",
                    },
                    Tone::Fixed,
                ));
            }
            (None, Some(e)) => {
                let val = loc_choice(&opt.text(pick(e)));
                spans.push(span(VALUE_AT, format!("< {val} >"), Tone::Value));
                let (w, t) = when_text(opt.when(s.live));
                spans.push(span(WHEN_AT, w, t));
            }
            (None, None) => {
                let val = loc_choice(&opt.text(opt.wanted));
                spans.push(span(VALUE_AT, val, Tone::Value));
                let (w, t) = when_text(opt.when(s.live));
                spans.push(span(WHEN_AT, w, t));
            }
        }
        rows.push(row(
            if selected {
                Band::Selected
            } else {
                Band::Plain
            },
            spans,
        ));
    }
    rows.push(rule());
    let selected = list.get(at).map(|&o| &s.opts[o]);
    let mut about = selected.map_or_else(Vec::new, |o| {
        let (_, desc) = loc_setting(o.def.key, o.def.label, o.def.about);
        wrap(desc, (COLUMNS - 2) as usize)
    });
    about.resize(ABOUT_ROWS, String::new());
    for line in about.into_iter().take(ABOUT_ROWS) {
        rows.push(row(Band::Plain, vec![span(1, line, Tone::Text)]));
    }
    let (effect, effect_tone, state_line) = match selected {
        Some(o) => match (&o.env, o.def.env) {
            (Some((text, _)), Some(var)) => (
                match lang() {
                    Lang::Zh => format!("已被环境变量 {var}={text} 锁定，settings.ini 中的值不会生效。"),
                    Lang::Fr => fr::env_locked(var, text),
                    Lang::En => format!("Fixed by {var}={text} in the environment; the file's value is not used."),
                },
                Tone::Fixed,
                String::new(),
            ),
            _ => {
                let when = o.when(s.live);
                let tone = if matches!(when, When::Now | When::Reset) {
                    Tone::Now
                } else {
                    Tone::Later
                };
                let running = if o.wanted != o.running && !matches!(when, When::Now | When::Reset) {
                    let cur = o.text(o.running);
                    match lang() {
                        Lang::Zh => format!("本次运行值: {}。", zh::choice(&cur)),
                        Lang::Fr => fr::this_run(&loc_choice(&cur)),
                        Lang::En => format!("This run: {cur}."),
                    }
                } else {
                    super::ours_status(o.def.target)
                };
                let detail = match lang() {
                    Lang::Zh => zh::when_detail(when),
                    Lang::Fr => fr::when_detail(when),
                    Lang::En => file::when(when),
                };
                (detail, tone, running)
            }
        },
        None => (String::new(), Tone::Dim, String::new()),
    };
    let mut effect = wrap(&effect, (COLUMNS - 2) as usize);
    effect.resize(EFFECT_ROWS, String::new());
    for line in effect.into_iter().take(EFFECT_ROWS) {
        rows.push(row(Band::Plain, vec![span(1, line, effect_tone)]));
    }
    let line = s.menu.note.clone().unwrap_or(state_line);
    rows.push(row(Band::Plain, vec![span(1, line, Tone::Later)]));
    if s.manager.is_none() && selected.is_some_and(|o| o.def.target.in_block()) {
        let last = rows.len() - 1;
        rows[last] = row(
            Band::Plain,
            vec![span(
                1,
                match lang() {
                    Lang::Zh => "当前游戏版本无设置钩子：无法修改游戏内设置。",
                    Lang::Fr => fr::phrase("note_no_hooks"),
                    Lang::En => "No hooks for this build: the title's settings are not changed.",
                },
                Tone::Fixed,
            )],
        );
    }
    rows.push(rule());
    let key = menu_key_label();
    let hints = if s.menu.edit.is_some() {
        match lang() {
            Lang::Zh => "左右键选择   A/Enter 确认   B/Esc 取消".to_owned(),
            Lang::Fr => fr::phrase("hint_edit").to_owned(),
            Lang::En => "Left/Right choose   A/Enter set   B/Esc cancel".to_owned(),
        }
    } else {
        match lang() {
            Lang::Zh => format!("上下移动   左右切页   A/Enter 修改   B/Esc 关闭   {key} 隐藏"),
            Lang::Fr => fr::hint_settings(&key),
            Lang::En => format!("Up/Down move   Left/Right page   A/Enter change   B/Esc close   {key} hide"),
        }
    };
    rows.push(row(Band::Plain, vec![span(1, hints, Tone::Dim)]));
    rows.push(credits_row());
    overlay::show(Panel {
        columns: COLUMNS,
        rows,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The screen effects' help texts carry their warnings: each is shown whole in the
    /// panel's rows for it, and each label fits before the value's column.
    #[test]
    fn menu_key_spec_defaults_to_f4_and_parses_function_keys() {
        assert_eq!(menu_vk_from_spec(None), 0x73);
        assert_eq!(menu_vk_from_spec(Some("")), 0x73);
        assert_eq!(menu_vk_from_spec(Some("  ")), 0x73);
        assert_eq!(menu_vk_from_spec(Some("nope")), 0x73);
        assert_eq!(menu_vk_from_spec(Some("F4")), 0x73);
        assert_eq!(menu_vk_from_spec(Some("f10")), 0x79);
        assert_eq!(menu_vk_from_spec(Some("F24")), 0x87);
        assert_eq!(parse_menu_vk("F0"), None);
        assert_eq!(parse_menu_vk("F25"), None);
        assert_eq!(parse_menu_vk("0x73"), Some(0x73));
        assert_eq!(menu_vk_from_spec(Some("0x78")), 0x78);
        let credits_w = overlay::display_width(CREDITS);
        assert!(credits_w < usize::from(COLUMNS - 2), "credits too wide: {credits_w}");
        assert!(overlay::display_width("Pomme d'API") < 20);
    }

    #[test]
    fn the_screen_effects_help_fits_the_panel() {
        for key in ["depth_of_field", "vignette", "aim_vignette", "dark_edges", "heat_haze"] {
            let def = larp_game::settings::SETTINGS.iter().find(|s| s.key == key).expect(key);
            let about = wrap(def.about, (COLUMNS - 2) as usize);
            assert!(about.len() <= ABOUT_ROWS, "{key}: {about:?}");
            assert!(def.about.starts_with("Experimental"), "{key}");
            assert!(def.label.chars().count() < usize::from(VALUE_AT - LABEL_AT), "{key}");
        }
    }

    #[test]
    fn chinese_menu_translations_cover_all_items_and_fit_panel() {
        let max_label = usize::from(VALUE_AT - LABEL_AT);
        let max_about = usize::from(COLUMNS - 2);
        for def in larp_game::settings::SETTINGS {
            if def.at_launch() || def.ini_only() {
                continue;
            }
            let (label, about) = zh::setting(def.key)
                .unwrap_or_else(|| panic!("missing Chinese translation for setting {}", def.key));
            assert!(
                overlay::display_width(label) < max_label,
                "setting {} Chinese label too wide: {label} ({})",
                def.key,
                overlay::display_width(label)
            );
            let lines = wrap(about, max_about);
            assert!(
                lines.len() <= ABOUT_ROWS,
                "setting {} Chinese about overflows {} rows: {lines:?}",
                def.key,
                ABOUT_ROWS
            );
        }
        for meta in mnk::CONTROLS {
            let (label, about) = zh::binding(meta.key)
                .unwrap_or_else(|| panic!("missing Chinese translation for binding {}", meta.key));
            assert!(
                overlay::display_width(label) < max_label,
                "binding {} Chinese label too wide: {label} ({})",
                meta.key,
                overlay::display_width(label)
            );
            let lines = wrap(about, max_about);
            assert!(
                lines.len() <= ABOUT_ROWS,
                "binding {} Chinese about overflows {} rows: {lines:?}",
                meta.key,
                ABOUT_ROWS
            );
        }
    }

    /// French catalog: every menu row has a translation, and none overflows its column.
    #[test]
    fn french_menu_translations_cover_all_items_and_fit_panel() {
        let max_label = usize::from(VALUE_AT - LABEL_AT);
        let max_about = usize::from(COLUMNS - 2);
        let max_when = usize::from(COLUMNS - WHEN_AT);
        let mut texts = 0usize;
        let fit = |what: &str, label: &str, about: &str| {
            assert!(
                overlay::display_width(label) < max_label,
                "{what} label too wide: {label} ({})",
                overlay::display_width(label)
            );
            let lines = wrap(about, max_about);
            assert!(lines.len() <= ABOUT_ROWS, "{what} about overflows: {lines:?}");
            for line in &lines {
                assert!(
                    overlay::display_width(line) <= max_about,
                    "{what} about line too wide: {line}"
                );
            }
        };
        for def in larp_game::settings::SETTINGS {
            match fr::setting(def.key) {
                Some((label, about)) => {
                    texts += 2;
                    fit(&format!("setting {}", def.key), label, about);
                },
                None if def.at_launch() || def.ini_only() => {}
                None => panic!("missing French translation for setting {}", def.key),
            }
        }
        for meta in mnk::CONTROLS {
            let (label, about) = fr::binding(meta.key)
                .unwrap_or_else(|| panic!("missing French translation for binding {}", meta.key));
            texts += 2;
            fit(&format!("binding {}", meta.key), label, about);
        }
        for &(key, label, about) in fr::extras() {
            texts += 2;
            fit(&format!("extra {key}"), label, about);
        }
        for &(key, text) in fr::phrases() {
            texts += 1;
            let w = overlay::display_width(text);
            if key.starts_with("badge_") {
                assert!(w <= max_when, "{key} badge too wide: {text} ({w})");
            } else if key.starts_with("intro_") || key.starts_with("page_") {
                assert!(w < usize::from(WHEN_AT + 6), "{key} shares its row with the counter: {text} ({w})");
            } else if key.starts_with("effect_") {
                let lines = wrap(text, max_about);
                assert!(lines.len() <= EFFECT_ROWS, "{key} overflows: {lines:?}");
            } else {
                assert!(w <= max_about, "{key} too wide for one row: {text} ({w})");
            }
        }
        for &(en, fr_text) in fr::CHOICES {
            texts += 1;
            let w = overlay::display_width(fr_text);
            assert!(w <= 22, "choice {en:?} -> {fr_text} is {w} columns");
        }
        texts += 2; // "défaut" and "jeu" prefixes
        let composed = fr::choice("default (DLSS where the card has it, else FSR)");
        assert!(overlay::display_width(&composed) < usize::from(WHEN_AT - VALUE_AT), "{composed}");
        for when in [When::Now, When::Reset, When::Start("next boot")] {
            texts += 2;
            let detail = fr::when_detail(when);
            let lines = wrap(&detail, max_about);
            assert!(lines.len() <= EFFECT_ROWS, "{detail}");
            assert!(overlay::display_width(fr::when_short(when)) <= max_when);
        }
        let notes = [
            fr::note_cleared("Sprint / valider (A)", "bindings.ini"),
            fr::note_cleared_err("Sprint / valider (A)", "refus"),
            fr::note_bound("Sprint / valider (A)", "Mouse2", "bindings.ini"),
            fr::note_bound_err("Sprint / valider (A)", "Mouse2", "refus"),
            fr::note_standard("bindings.ini"),
            fr::note_classic("bindings.ini"),
            fr::note_ini_err("refus"),
            fr::note_reset("bindings.ini"),
            fr::note_reset_err("refus"),
            fr::note_env("LARP_UPSCALER_SCALE"),
            fr::this_run("ultra perf"),
            fr::file_status("bindings.ini"),
            fr::hint_controls("0x7B"),
            fr::hint_settings("0x7B"),
        ];
        for sample in &notes {
            texts += 1;
            assert!(
                overlay::display_width(sample) <= max_about,
                "note too wide ({}): {sample}",
                overlay::display_width(sample)
            );
        }
        for sample in [fr::effect_default("Shift, Enter"), fr::env_locked("LARP_UPSCALER_SCALE", "ultra perf")] {
            texts += 1;
            let lines = wrap(&sample, max_about);
            assert!(
                lines.len() <= EFFECT_ROWS && lines.iter().all(|l| overlay::display_width(l) <= max_about),
                "chrome overflows: {sample} -> {lines:?}"
            );
        }
        assert!(overlay::display_width(&fr::hint_controls("0x7B")) <= max_about);
        assert!(overlay::display_width(&fr::hint_settings("0x7B")) <= max_about);
        eprintln!("FRENCH_TEXT_COUNT={texts}");
        assert_eq!(texts, 398, "French catalog size changed; update the report");
    }
}
