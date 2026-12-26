//! CLEO error interception: a `BeforeErrorShown` handler claims script errors so the game
//! keeps presenting frames, and a standalone ImGui dialog shows the message, context, the
//! last instructions of the faulting script, and diagnostics/debugger actions.

use std::ffi::{c_void, CStr};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use imgui::{Condition, StyleColor, StyleVar, Ui};

use crate::debug;
use crate::diagnostics;
use crate::explain;
use crate::icons::{self, Icon};
use crate::nav::Intent;
use crate::overlay;
use crate::sdk::*;
use crate::strings;
use crate::theme::{self, Role};
use crate::threads::{self, Kind};

static ACTIVE: AtomicBool = AtomicBool::new(false);
static INSTALLED: AtomicBool = AtomicBool::new(false);
/// Mirrors the `Fancy error messages` setting so the opcode callback can skip the always-on
/// trace with one atomic load instead of locking the settings.
static WINDOW_ENABLED: AtomicBool = AtomicBool::new(true);

#[derive(Clone)]
struct ScriptSnapshot {
    key: String,
    name: String,
    label: String,
    kind: Kind,
    ptr: usize,
    bytes: Vec<u8>,
    trace: Vec<(u32, u16)>,
}

#[derive(Clone)]
struct ErrorRecord {
    error_id: u32,
    message: String,
    script: Option<ScriptSnapshot>,
    saved: Option<String>,
    save_error: Option<String>,
    renamed: Option<String>,
    rename_error: Option<String>,
    trace_follow: bool,
}

struct State {
    queue: Vec<ErrorRecord>,
    last: Option<ErrorRecord>,
    pause_owned: bool,
}

static STATE: OnceLock<Mutex<State>> = OnceLock::new();

fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| {
        Mutex::new(State {
            queue: Vec::new(),
            last: None,
            pause_owned: false,
        })
    })
}

/// Whether an error window is waiting to be drawn or is on screen.
pub fn is_active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// Apply the error-related Settings toggles immediately.
pub fn apply_settings(window_enabled: bool, pause_enabled: bool) {
    WINDOW_ENABLED.store(window_enabled, Ordering::Relaxed);
    if !window_enabled {
        crate::debug::clear_global_trace();
        if let Ok(mut st) = state().lock() {
            st.queue.clear();
            ACTIVE.store(false, Ordering::Relaxed);
            if st.pause_owned {
                unsafe { *(USER_PAUSE as *mut u8) = 0 };
                st.pause_owned = false;
            }
        }
    } else if !pause_enabled {
        release_pause();
    }
}

/// Whether the `Fancy error messages` window is enabled.
pub fn window_enabled() -> bool {
    WINDOW_ENABLED.load(Ordering::Relaxed)
}

/// Register the handler that takes over CLEO error presentation.
pub fn install() {
    let version = unsafe { CLEO_GetVersion() };
    if version < CLEO_VER_5_6_0 {
        log::info!(
            "errors: BeforeErrorShown requires CLEO 5.6.0+; error window disabled (running 0x{version:08X})"
        );
        return;
    }

    let handler: ErrorHandler = on_error;
    unsafe {
        CLEO_RegisterCallback(CB_ERROR_HANDLER, handler as *mut c_void);
    }
    INSTALLED.store(true, Ordering::Relaxed);
    log::info!("errors: BeforeErrorShown handler registered");
}

/// Unsubscribe and make sure a pause this module took is released before unload.
pub fn unregister() {
    if INSTALLED.swap(false, Ordering::Relaxed) {
        let handler: ErrorHandler = on_error;
        unsafe {
            CLEO_UnregisterCallback(CB_ERROR_HANDLER, handler as *mut c_void);
        }
    }
    release_pause();
}

extern "system" fn on_error(script: *mut CRunningScript, error_id: u32, message: *const i8) -> i32 {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        handle_error(script, error_id, message)
    }))
    .unwrap_or(0)
}

fn handle_error(script: *mut CRunningScript, error_id: u32, message: *const i8) -> i32 {
    let settings = crate::settings::get();
    if !settings.error_window {
        return 0; // leave presentation to CLEO's default dialog
    }
    if message.is_null() {
        return 0;
    }

    let Ok(text) = (unsafe { CStr::from_ptr(message) }).to_str() else {
        return 0;
    };

    let snapshot = if script.is_null() {
        None
    } else {
        snapshot_script(script)
    };

    let Ok(mut st) = state().try_lock() else {
        return 0; // let CLEO fall back to its own dialog rather than drop the error
    };

    let record = ErrorRecord {
        error_id,
        message: text.to_string(),
        script: snapshot,
        saved: None,
        save_error: None,
        renamed: None,
        rename_error: None,
        trace_follow: true,
    };
    st.last = Some(record.clone());
    st.queue.push(record);
    ACTIVE.store(true, Ordering::Relaxed);

    // Freeze the game simulation at the error frame. `m_UserPause` pauses timers and
    // scripts while the engine still renders and clears its frame, so the translucent
    // Dashboard-style background and the software cursor draw cleanly over it.
    // Only claim the pause if enabled and nothing else already paused the game.
    if settings.error_pause && !st.pause_owned {
        let code_pause = unsafe { *(CODE_PAUSE as *const u8) };
        let user_pause = unsafe { *(USER_PAUSE as *const u8) };
        if code_pause == 0 && user_pause == 0 {
            unsafe { *(USER_PAUSE as *mut u8) = 1 };
            st.pause_owned = true;
        }
    }

    log::info!(
        "errors: claimed CLEO error 0x{error_id:08X}: {}",
        text.lines().next().unwrap_or("")
    );
    1
}

fn snapshot_script(script: *mut CRunningScript) -> Option<ScriptSnapshot> {
    let entry = threads::at(script as usize)?;

    let trace = debug::trace_snapshot(script);

    let base = threads::code_base(script);
    let length = threads::readable(script).unwrap_or(0).min(512 * 1024);
    let bytes = if base != 0 && length > 0 {
        unsafe { std::slice::from_raw_parts(base as *const u8, length) }.to_vec()
    } else {
        Vec::new()
    };

    Some(ScriptSnapshot {
        key: entry.key,
        name: entry.name,
        label: entry.label,
        kind: entry.kind,
        ptr: script as usize,
        bytes,
        trace,
    })
}

fn release_pause() {
    if let Ok(mut st) = state().lock() {
        if st.pause_owned {
            unsafe { *(USER_PAUSE as *mut u8) = 0 };
            st.pause_owned = false;
        }
    }
}

/// Drop the error currently shown; when the last one goes, let the game run again.
pub fn dismiss() {
    if let Ok(mut st) = state().lock() {
        if !st.queue.is_empty() {
            st.queue.remove(0);
        }
        if st.queue.is_empty() {
            ACTIVE.store(false, Ordering::Relaxed);
            if st.pause_owned {
                unsafe { *(USER_PAUSE as *mut u8) = 0 };
                st.pause_owned = false;
            }
        }
    }
}

// ------------------------------------------------------------------- parsing

/// The parts of CLEO's error message the dialog shows separately. The error code selects the
/// tip; this splitting is display formatting only.
struct ParsedError {
    headline: String,
    tip: Option<&'static str>,
}

fn parse_message(message: &str, error_id: u32) -> ParsedError {
    let mut body = message.trim_end().to_string();

    // CLEO's fixed suspension envelope: "<details> in script <info>\nScript suspended."
    if let Some(pos) = body.find("\nScript suspended.") {
        body.truncate(pos);
    }

    let details = match body.rfind(" in script ") {
        Some(pos) => body[..pos].trim().to_string(),
        None => body.trim().to_string(),
    };

    let headline = details
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or(strings::errors::NO_MESSAGE)
        .to_string();

    ParsedError {
        headline,
        tip: explain::tip(error_id),
    }
}

// -------------------------------------------------------------------- drawing

enum Action {
    None,
    Save,
    Rename,
    Debugger,
    Dismiss,
}

/// Draw the standalone error window.
pub fn draw(ui: &Ui, intent: Intent) {
    let record = match state().lock() {
        Ok(st) => st.queue.first().cloned(),
        Err(_) => return,
    };
    let Some(record) = record else {
        return;
    };
    let mut trace_follow = record.trace_follow;

    let count = state().lock().map(|st| st.queue.len()).unwrap_or(1);
    let scale = crate::settings::get().ui_scale.max(0.5);
    let display = ui.io().display_size;
    let width = (760.0 * scale).min(display[0] - 24.0);
    let height = (460.0 * scale).min(display[1] - 24.0);
    let origin = [
        ((display[0] - width) * 0.5).max(8.0),
        ((display[1] - height) * 0.5).max(8.0),
    ];

    // The backdrop follows the Dashboard's MenuOpacity setting; the dialog itself and its
    // trace box stay opaque so text is always readable.
    ui.get_background_draw_list()
        .add_rect(
            [0.0, 0.0],
            display,
            theme::with_alpha(theme::background_color(), theme::opacity()),
        )
        .filled(true)
        .build();

    let _bg = ui.push_style_color(
        StyleColor::WindowBg,
        theme::with_alpha(theme::panel_color(), 1.0),
    );

    let parsed = parse_message(&record.message, record.error_id);
    let show_rename = can_rename_to_cs4(&record);
    let mut action = Action::None;

    let base_pad = ui.clone_style().window_padding;
    let _pad = ui.push_style_var(StyleVar::WindowPadding([base_pad[0] + 12.0, base_pad[1]]));

    ui.window(strings::errors::WINDOW_ID)
        .title_bar(false)
        .menu_bar(false)
        .size([width, height], Condition::Always)
        .position(origin, Condition::Always)
        .movable(false)
        .resizable(false)
        .collapsible(false)
        .scroll_bar(false)
        .scrollable(false)
        .build(|| {
            ui.dummy([0.0, 4.0]);
            draw_header(ui, &record, count, &mut action);
            ui.separator();
            draw_summary(ui, &record, &parsed);
            if let Some(script) = &record.script {
                draw_trace(ui, script, &mut trace_follow);
            }
            draw_footer(ui, record.script.is_some(), show_rename, &mut action);
        });

    if trace_follow != record.trace_follow {
        if let Ok(mut st) = state().lock() {
            if let Some(front) = st.queue.first_mut() {
                front.trace_follow = trace_follow;
            }
        }
    }

    // Dismiss is handled by the footer button, the title close button or Esc.
    if intent.close {
        action = Action::Dismiss;
    }

    match action {
        Action::None => {}
        Action::Dismiss => dismiss(),
        Action::Save => {
            let result = diagnostics::write_dump();
            if let Ok(mut st) = state().lock() {
                if let Some(front) = st.queue.first_mut() {
                    match result {
                        Ok(path) => {
                            front.saved = Some(path.display().to_string());
                            front.save_error = None;
                        }
                        Err(err) => {
                            front.saved = None;
                            front.save_error = Some(err);
                        }
                    }
                }
            }
        }
        Action::Rename => {
            if let Some(script) = &record.script {
                let src = std::path::Path::new(&script.key);
                let mut dst = src.to_path_buf();
                dst.set_extension("cs4");
                let result = std::fs::rename(src, &dst);
                if let Ok(mut st) = state().lock() {
                    if let Some(front) = st.queue.first_mut() {
                        match result {
                            Ok(()) => {
                                front.renamed = Some(dst.display().to_string());
                                front.rename_error = None;
                            }
                            Err(err) => {
                                front.renamed = None;
                                front.rename_error = Some(err.to_string());
                            }
                        }
                    }
                }
            }
        }
        Action::Debugger => {
            if let Some(script) = &record.script {
                debug::open(&script.key, &script.name, script.kind);
                overlay::set_open(true);
            }
            dismiss();
        }
    }
}

fn draw_header(ui: &Ui, record: &ErrorRecord, count: usize, action: &mut Action) {
    let origin = ui.cursor_screen_pos();
    let line_h = ui.text_line_height();
    let style = ui.clone_style();

    let version = crate::utils::ptr_to_rust_str(unsafe { CLEO_GetVersionStr() });
    let title = strings::errors::title(version);

    let close_glyph = (line_h * 0.72).round();
    let close_side = close_glyph + 10.0;
    let win = ui.window_pos();
    let win_size = ui.window_size();
    let close_pos = [
        win[0] + win_size[0] - style.window_padding[0] - close_side + 4.0,
        origin[1] - 3.0,
    ];

    ui.set_window_font_scale(1.32);
    ui.set_cursor_screen_pos([origin[0], origin[1] - 2.0]);
    ui.text_colored(theme::text_color().to_rgba_f32s(), &title);
    let title_h = ui.text_line_height();
    ui.set_window_font_scale(1.0);

    ui.set_cursor_screen_pos(close_pos);
    if theme::close_button(ui, strings::errors::CLOSE_ID, close_glyph) {
        *action = Action::Dismiss;
    }

    let subtitle_y = origin[1] + title_h + 2.0;
    ui.set_cursor_screen_pos([origin[0], subtitle_y]);
    if let Some(script) = &record.script {
        ui.text_colored(
            Role::Dim.rgba(1.0),
            strings::errors::subtitle_prefix(&script.label),
        );
        ui.same_line_with_spacing(0.0, 4.0);
        ui.text_colored(
            Role::Error.rgba(1.0),
            strings::errors::subtitle_suspended(count),
        );
    } else {
        ui.dummy([0.0, line_h]);
    }
    ui.dummy([0.0, 4.0]);
}

fn draw_summary(ui: &Ui, record: &ErrorRecord, parsed: &ParsedError) {
    ui.dummy([0.0, 9.0]);

    {
        let _wrap = ui.push_text_wrap_pos();
        ui.set_window_font_scale(1.32);
        let headline_origin = ui.cursor_screen_pos();
        let line_h = ui.text_line_height();
        let icon_size = (line_h * 0.9).round();
        {
            let draw = ui.get_window_draw_list();
            icons::draw(
                &draw,
                Icon::Error,
                [
                    headline_origin[0],
                    headline_origin[1] + (line_h - icon_size) * 0.5,
                ],
                icon_size,
                theme::error_color(),
            );
        }
        ui.set_cursor_screen_pos([headline_origin[0] + icon_size + 6.0, headline_origin[1]]);
        ui.text_colored(Role::Error.rgba(1.0), &parsed.headline);
        ui.set_window_font_scale(1.0);
    }
    // Hovering the headline shows the complete raw message, including anything wrapped
    // below the visible area.
    theme::hint(ui, &record.message);

    if let Some(tip) = parsed.tip {
        let _wrap = ui.push_text_wrap_pos();
        ui.text_colored(Role::Warning.rgba(1.0), strings::errors::TIP_PREFIX);
        ui.same_line_with_spacing(0.0, 4.0);
        ui.text_colored(Role::Text.rgba(1.0), tip);
    }
    if let Some(hint) = compat_hint(record) {
        let _wrap = ui.push_text_wrap_pos();
        ui.text_colored(Role::Text.rgba(1.0), hint);
    }

    if let Some(path) = &record.saved {
        ui.text_colored(Role::Success.rgba(1.0), strings::errors::saved(path));
    } else if let Some(err) = &record.save_error {
        ui.text_colored(Role::Error.rgba(1.0), strings::errors::save_failed(err));
    }
    if let Some(path) = &record.renamed {
        ui.text_colored(Role::Success.rgba(1.0), strings::errors::renamed(path));
    } else if let Some(err) = &record.rename_error {
        ui.text_colored(Role::Error.rgba(1.0), strings::errors::rename_failed(err));
    }
}

fn draw_trace(ui: &Ui, script: &ScriptSnapshot, follow: &mut bool) {
    let lines = debug::format_trace_entries(&script.bytes, &script.trace);
    let count = lines.len();
    let left = strings::errors::LAST_INSTRUCTIONS;
    let count_text = strings::errors::recorded(count);
    let style = ui.clone_style();
    let line_h = ui.text_line_height();
    let visible = count.min(8).max(1) as f32;
    let gap = style.item_spacing[1];
    let pad_y = 8.0;
    let wanted = visible * line_h + visible * gap + pad_y * 2.0 + 2.0;
    let footer_y = footer_y(ui) - 8.0;
    let top = ui.cursor_screen_pos()[1] + 6.0;
    let fixed_h = line_h + 4.0;
    let room = (footer_y - 10.0 - top - fixed_h).max(60.0);
    let trace_h = wanted.min(240.0).min(room);
    // Keep the trace block anchored just above the footer buttons; any spare vertical
    // space becomes breathing room between the error message and "Last instructions".
    let slack = (footer_y - 10.0 - top - fixed_h - trace_h).max(0.0);

    ui.dummy([0.0, 6.0 + slack]);

    ui.text_colored(theme::text_color().to_rgba_f32s(), left);
    let count_w = ui.calc_text_size(&count_text)[0];
    theme::same_line_at(ui, ui.content_region_max()[0] - count_w);
    ui.text_colored(Role::Dim.rgba(1.0), count_text);

    ui.dummy([0.0, 4.0]);

    let _bg = ui.push_style_color(
        StyleColor::ChildBg,
        theme::with_alpha(theme::background_color(), 1.0),
    );
    let _pad = ui.push_style_var(StyleVar::WindowPadding([12.0, pad_y]));

    ui.child_window(strings::errors::TRACE_CHILD_ID)
        .size([ui.content_region_avail()[0], trace_h])
        .border(false)
        .scroll_bar(count > 8 || wanted > room)
        .always_use_window_padding(true)
        .build(|| {
            if count == 0 {
                ui.text_colored(Role::Dim.rgba(1.0), strings::errors::TRACE_EMPTY);
                return;
            }

            let _mono = theme::mono_font(ui);
            let row_w = ui.content_region_avail()[0];
            let row_h = ui.text_line_height();
            for (index, line) in lines.iter().enumerate() {
                let last = index + 1 == count;
                let top = ui.cursor_screen_pos();
                let offset = script.trace.get(index).map(|entry| entry.0).unwrap_or(0);
                let (opcode_part, body_part) = match line.split_once(": ") {
                    Some((opcode, body)) => (format!("{opcode}: "), body),
                    None => (String::new(), line.as_str()),
                };
                let marker = if last {
                    strings::errors::MARK_LAST
                } else {
                    strings::errors::MARK_PLAIN
                };

                {
                    let draw = ui.get_window_draw_list();
                    if last {
                        draw.add_rect(
                            [top[0] - 6.0, top[1] - 1.0],
                            [top[0] + row_w + 6.0, top[1] + row_h + 1.0],
                            theme::with_alpha(theme::error_color(), 16.0 / 255.0),
                        )
                        .filled(true)
                        .rounding(4.0)
                        .build();
                    }

                    let mut x = top[0];
                    let marker_text = format!("{marker} ");
                    let marker_color = if last {
                        theme::error_color()
                    } else {
                        theme::dim_color()
                    };
                    draw.add_text([x, top[1]], marker_color, &marker_text);
                    x += ui.calc_text_size(&marker_text)[0];

                    let offset_text = format!("{offset:07}  ");
                    draw.add_text([x, top[1]], theme::dim_color(), &offset_text);
                    x += ui.calc_text_size(&offset_text)[0];

                    if !opcode_part.is_empty() {
                        draw.add_text([x, top[1]], theme::text_color(), &opcode_part);
                        x += ui.calc_text_size(&opcode_part)[0];
                    }

                    draw.add_text([x, top[1]], theme::text_color(), body_part);
                }
                ui.dummy([row_w, row_h]);
            }

            // Follow the newest instructions until the user scrolls the box; the wheel
            // turns following off the way the debugger trace's Auto-scroll does.
            if *follow {
                if theme::wheel_scrolled(ui) {
                    *follow = false;
                } else {
                    ui.set_scroll_here_y_with_ratio(1.0);
                }
            }
        });
}

fn footer_y(ui: &Ui) -> f32 {
    let style = ui.clone_style();
    let win = ui.window_pos();
    let win_size = ui.window_size();
    let pad = style.window_padding;
    win[1] + win_size[1] - pad[1] - ui.frame_height() - 38.0
}

fn compat_hint(record: &ErrorRecord) -> Option<&'static str> {
    if !explain::is_compat_error(record.error_id) {
        return None;
    }
    let script = record.script.as_ref()?;
    Some(if script.kind == Kind::Cleo {
        strings::errors::HINT_CS4
    } else {
        strings::errors::HINT_MAIN_SCM
    })
}

fn can_rename_to_cs4(record: &ErrorRecord) -> bool {
    if record.renamed.is_some() || !explain::is_compat_error(record.error_id) {
        return false;
    }
    let Some(script) = &record.script else {
        return false;
    };
    if script.kind != Kind::Cleo {
        return false;
    }
    std::path::Path::new(&script.key)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("cs"))
}

fn draw_footer(ui: &Ui, has_script: bool, show_rename: bool, action: &mut Action) {
    let style = ui.clone_style();
    let win = ui.window_pos();
    let pad = style.window_padding;
    let left = win[0] + pad[0];
    let footer_y = footer_y(ui);

    ui.set_cursor_screen_pos([left, footer_y]);
    ui.separator();
    ui.dummy([0.0, 12.0]);
    let _btn_pad = ui.push_style_var(StyleVar::FramePadding([14.0, 7.0]));

    if primary_button(ui, strings::errors::SAVE_DIAGNOSTICS) {
        *action = Action::Save;
    }
    if has_script {
        ui.same_line_with_spacing(0.0, 14.0);
        if outline_button(ui, strings::errors::OPEN_DEBUGGER) {
            *action = Action::Debugger;
        }
        if show_rename {
            ui.same_line_with_spacing(0.0, 14.0);
            if outline_button(ui, strings::errors::RENAME_CS4) {
                *action = Action::Rename;
            }
        }
    }

    let dismiss = strings::errors::DISMISS;
    let dismiss_w = ui.calc_text_size(dismiss)[0] + ui.clone_style().frame_padding[0] * 2.0;
    theme::same_line_at(ui, ui.content_region_max()[0] - dismiss_w);
    if dim_button(ui, dismiss) {
        *action = Action::Dismiss;
    }
}

fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Cleo => strings::errors::KIND_CLEO,
        Kind::Game => strings::errors::KIND_GAME,
    }
}

fn primary_button(ui: &Ui, label: &str) -> bool {
    let _bg = ui.push_style_color(
        StyleColor::Button,
        theme::with_alpha(theme::accent_color(), 0.9),
    );
    let _hover = ui.push_style_color(
        StyleColor::ButtonHovered,
        theme::with_alpha(theme::accent_color(), 1.0),
    );
    let _active = ui.push_style_color(
        StyleColor::ButtonActive,
        theme::with_alpha(theme::accent_color(), 0.75),
    );
    let _text = ui.push_style_color(
        StyleColor::Text,
        theme::with_alpha(theme::on_accent_color(), 1.0),
    );
    ui.button(label)
}

fn outline_button(ui: &Ui, label: &str) -> bool {
    let p = theme::palette();
    let style = ui.clone_style();
    let text = ui.calc_text_size(label);
    let width = text[0] + style.frame_padding[0] * 2.0;
    let height = ui.frame_height();
    let origin = ui.cursor_screen_pos();
    let clicked = ui.invisible_button(format!("##outline_{label}"), [width, height]);
    let hovered = ui.is_item_hovered();
    let active = ui.is_item_active();

    {
        let draw = ui.get_window_draw_list();
        if hovered {
            let alpha = if active { 0.22 } else { 0.12 };
            draw.add_rect(
                origin,
                [origin[0] + width, origin[1] + height],
                theme::with_alpha(theme::accent_color(), alpha),
            )
            .filled(true)
            .rounding(p.frame_rounding)
            .build();
        }
        draw.add_rect(
            origin,
            [origin[0] + width, origin[1] + height],
            theme::with_alpha(theme::dim_color(), 0.55),
        )
        .filled(false)
        .rounding(p.frame_rounding)
        .thickness(1.0)
        .build();
        draw.add_text(
            [
                origin[0] + style.frame_padding[0],
                origin[1] + (height - text[1]) * 0.5,
            ],
            theme::text_color(),
            label,
        );
    }
    clicked
}

fn dim_button(ui: &Ui, label: &str) -> bool {
    let _bg = ui.push_style_color(
        StyleColor::Button,
        theme::with_alpha(theme::accent_color(), 0.0),
    );
    let _hover = ui.push_style_color(
        StyleColor::ButtonHovered,
        theme::with_alpha(theme::accent_color(), 0.12),
    );
    let _active = ui.push_style_color(
        StyleColor::ButtonActive,
        theme::with_alpha(theme::accent_color(), 0.24),
    );
    let _text = ui.push_style_color(StyleColor::Text, theme::with_alpha(theme::dim_color(), 1.0));
    ui.button(label)
}

/// Section of the Dashboard diagnostic dump describing the latest CLEO error.
pub fn write_diagnostics(out: &mut String) {
    let record = state().lock().ok().and_then(|st| st.last.clone());
    let Some(record) = record else {
        let _ = writeln!(out, "{}", strings::errors::NO_ERROR_IN_SESSION);
        return;
    };

    for line in record.message.lines() {
        let _ = writeln!(out, "{} {line}", strings::errors::DIAG_MESSAGE);
    }
    if let Some(script) = &record.script {
        let _ = writeln!(
            out,
            "{} {} ({})",
            strings::errors::DIAG_SCRIPT,
            script.label,
            kind_label(script.kind)
        );
        let _ = writeln!(out, "{} {}", strings::errors::DIAG_IDENTITY, script.key);
        let _ = writeln!(
            out,
            "{} 0x{:08X}",
            strings::errors::DIAG_POINTER,
            script.ptr
        );
        let _ = writeln!(
            out,
            "{}",
            strings::errors::diag_trace_count(script.trace.len())
        );
        let lines = debug::format_trace_entries(&script.bytes, &script.trace);
        for (index, line) in lines.iter().enumerate() {
            let offset = script.trace.get(index).map(|entry| entry.0).unwrap_or(0);
            let _ = writeln!(
                out,
                "  {}",
                strings::errors::trace_row(index + 1 == lines.len(), offset, line)
            );
        }
    } else {
        let _ = writeln!(out, "{}", strings::errors::DIAG_SCRIPT_NONE);
    }
    if let Some(path) = &record.saved {
        let _ = writeln!(out, "{} {path}", strings::errors::DIAG_SAVED);
    }
}
