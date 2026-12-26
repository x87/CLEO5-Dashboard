//! The diagnostic dump: one plain-text report holding everything the dashboard knows about
//! the running game, written next to CLEO's logs when the header button is pressed.
//!
//! The report intentionally overlaps `cleo.log` and `cleo_script.log`: the point is a single
//! file a user can attach to a bug report without collecting the individual logs, the loaded
//! module list and the script table themselves.

pub mod text;

use std::collections::HashMap;
use std::ffi::{c_void, CStr};
use std::fmt::Write as _;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Mutex;

use hudhook::windows::Win32::Foundation::HMODULE;
use hudhook::windows::Win32::System::SystemInformation::{GetLocalTime, GetTickCount};

use crate::debug;
use crate::logtail;
use crate::modules;
use crate::plugins;
use crate::sdk::*;
use crate::settings;
use crate::strings;
use crate::threads;
use crate::utils::{cleo_dir, make_path_relative_to_exe};

use self::text::{
    crc32, format_utc_offset, parse_save_header, redact_users, read_head_lines, scan_script_log,
    utc_offset_minutes, FrameHeader, SaveHeader, ORIGINAL_MAIN_CODE_OFFSET, ORIGINAL_MAIN_HASH,
    ORIGINAL_MAIN_SIZE,
};

/// Section banner rule, identical on both sides of every section title.
const RULE: &str =
    "================================================================================================";
/// Version of this report's layout; bump when sections or field names change meaning.
const REPORT_FORMAT: u32 = 1;
/// Prefix of every dump file, followed by `YYYYMMDD-HHMMSS.txt`.
const FILE_PREFIX: &str = "CLEO5.Diagnostics";
/// How long the header shows the result of a dump.
const NOTICE_MS: u32 = 6000;
/// Sentinel for "no GameBegin callback has been seen".
const NO_SESSION: i32 = i32::MIN;
/// Maximum lines per trace block.
const TRACE_MAX_LINES: usize = 5000;
/// Maximum bytes of a single traced frame block kept.
const TRACE_MAX_BYTES: usize = 256 * 1024;
/// How many lines of each log the report keeps.
const CLEO_LOG_LINES: usize = 400;
const SCRIPT_LOG_HEAD_LINES: usize = 12;
const DASHBOARD_LOG_LINES: usize = 200;
/// How many debugger trace lines per open script are included.
const DEBUGGER_TRACE_LINES: usize = 200;

// ------------------------------------------------------------------ session tracking

static IN_SESSION: AtomicBool = AtomicBool::new(false);
static SESSION_SLOT: AtomicI32 = AtomicI32::new(NO_SESSION);

extern "system" fn on_game_begin(save_slot: u32) {
    IN_SESSION.store(true, Ordering::Relaxed);
    SESSION_SLOT.store(save_slot as i32, Ordering::Relaxed);
}

extern "system" fn on_game_end() {
    IN_SESSION.store(false, Ordering::Relaxed);
    SESSION_SLOT.store(NO_SESSION, Ordering::Relaxed);
}

/// Register the game-session callbacks. Called once from the overlay's `initialize`.
pub fn install() {
    let begin: GameBeginHook = on_game_begin;
    let end: GameEndHook = on_game_end;

    unsafe {
        CLEO_RegisterCallback(CB_GAME_BEGIN, begin as *mut c_void);
        CLEO_RegisterCallback(CB_GAME_END, end as *mut c_void);
    }
    log::info!("diagnostics: game session callbacks registered");
}

/// Unsubscribe the callbacks before the plugin is unloaded.
pub fn unregister() {
    let begin: GameBeginHook = on_game_begin;
    let end: GameEndHook = on_game_end;

    unsafe {
        CLEO_UnregisterCallback(CB_GAME_BEGIN, begin as *mut c_void);
        CLEO_UnregisterCallback(CB_GAME_END, end as *mut c_void);
    }
}

/// The save slot of the session the callbacks reported: `Some(-1)` for a new game,
/// `Some(slot)` (0-based) for a loaded save, `None` when no session started after install.
fn session_slot() -> Option<i32> {
    IN_SESSION
        .load(Ordering::Relaxed)
        .then(|| SESSION_SLOT.load(Ordering::Relaxed))
}

// --------------------------------------------------------------------------- notice

struct Notice {
    text: String,
    error: bool,
    at: u32,
}

static NOTICE: Mutex<Option<Notice>> = Mutex::new(None);

/// What the title bar shows beside the button for a few seconds after a dump.
pub fn notice() -> Option<(String, bool)> {
    let mut slot = NOTICE.lock().ok()?;
    let current = slot.as_ref()?;
    if unsafe { GetTickCount() }.wrapping_sub(current.at) >= NOTICE_MS {
        *slot = None;
        return None;
    }
    Some((current.text.clone(), current.error))
}

fn set_notice(text: String, error: bool) {
    if let Ok(mut slot) = NOTICE.lock() {
        *slot = Some(Notice {
            text,
            error,
            at: unsafe { GetTickCount() },
        });
    }
}

// -------------------------------------------------------------------------- paths

fn c_string(pointer: *const i8) -> Option<String> {
    if pointer.is_null() {
        return None;
    }
    let text = unsafe { CStr::from_ptr(pointer) }.to_string_lossy().into_owned();
    (!text.is_empty()).then_some(text)
}

fn log_dir() -> PathBuf {
    c_string(unsafe { CLEO_GetLogDirectory() })
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok()?.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn user_dir() -> Option<String> {
    c_string(unsafe { CLEO_GetUserDirectory() })
}

fn game_dir() -> Option<String> {
    c_string(unsafe { CLEO_GetGameDirectory() })
}

fn exe_info() -> (String, u64) {
    let Ok(path) = std::env::current_exe() else {
        return ("?".to_string(), 0);
    };
    let size = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
    (path.display().to_string(), size)
}

fn now_stamp() -> String {
    let time = unsafe { GetLocalTime() };
    let utc = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0);
    let offset = utc_offset_minutes(
        [
            time.wYear,
            time.wMonth,
            0,
            time.wDay,
            time.wHour,
            time.wMinute,
            time.wSecond,
            0,
        ],
        utc,
    );
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03} (local, {})",
        time.wYear,
        time.wMonth,
        time.wDay,
        time.wHour,
        time.wMinute,
        time.wSecond,
        time.wMilliseconds,
        format_utc_offset(offset),
    )
}

fn file_stamp() -> String {
    let time = unsafe { GetLocalTime() };
    format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        time.wYear,
        time.wMonth,
        time.wDay,
        time.wHour,
        time.wMinute,
        time.wSecond,
    )
}

fn next_dump_path() -> PathBuf {
    let dir = log_dir();
    let base = format!("{FILE_PREFIX}-{}", file_stamp());
    let mut path = dir.join(format!("{base}.txt"));
    let mut suffix = 2u32;
    while path.exists() {
        path = dir.join(format!("{base}-{suffix}.txt"));
        suffix += 1;
    }
    path
}

// ----------------------------------------------------------------------- entry point

/// Build the report and write it to a timestamped file in CLEO's log directory. Sets the
/// transient title-bar notice on both success and failure.
pub fn write_dump() -> Result<PathBuf, String> {
    let report = redact_users(&build_report());
    let path = next_dump_path();

    if let Some(parent) = path.parent() {
        if !parent.exists() {
            if let Err(err) = std::fs::create_dir_all(parent) {
                let message = format!("{}: {err}", strings::title_bar::DIAGNOSTIC_DUMP_FAILED);
                log::error!("diagnostics: {message}");
                set_notice(message, true);
                return Err(err.to_string());
            }
        }
    }

    if let Err(err) = std::fs::write(&path, report.as_bytes()) {
        let message = format!("{}: {err}", strings::title_bar::DIAGNOSTIC_DUMP_FAILED);
        log::error!("diagnostics: {message}");
        set_notice(message, true);
        return Err(err.to_string());
    }

    log::info!(
        "diagnostics: wrote {} ({} bytes)",
        path.display(),
        report.len()
    );
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    set_notice(strings::title_bar::dump_saved(&name), false);
    Ok(path)
}

/// Directory the next dump will be written to, for the button's tooltip.
pub fn dump_directory() -> String {
    log_dir().display().to_string()
}

// ------------------------------------------------------------------ report builder

fn section(out: &mut String, title: &str) {
    let _ = writeln!(out, "\n{RULE}\n {title}\n{RULE}");
}

fn yn(value: bool) -> &'static str {
    if value {
        "yes"
    } else {
        "no"
    }
}

fn game_version_label(version: i32) -> &'static str {
    match version {
        GV_US10 => "GTA San Andreas 1.0 US (GV_US10)",
        GV_US11 => "GTA San Andreas 1.01 US (GV_US11, unsupported)",
        GV_EU10 => "GTA San Andreas 1.0 EU (GV_EU10)",
        GV_EU11 => "GTA San Andreas 1.01 EU (GV_EU11)",
        GV_STEAM => "GTA San Andreas 3.0 Steam (GV_STEAM)",
        GV_UNK => "unknown (GV_UNK)",
        _ => "unknown",
    }
}

fn compat_label(version: u32) -> String {
    let name = if version >= CLEO_VER_5 {
        "CLEO 5"
    } else if version >= CLEO_VER_4 {
        "CLEO 4"
    } else if version >= CLEO_VER_3 {
        "CLEO 3"
    } else {
        "unknown"
    };
    format!("{name} (0x{version:08X})")
}

fn build_report() -> String {
    let mut out = String::with_capacity(128 * 1024);

    let _ = writeln!(out, "{RULE}\n CLEO Dashboard - Diagnostic Dump\n{RULE}");
    let _ = writeln!(out, "Generated : {}", now_stamp());
    let _ = writeln!(out, "Dashboard : {}", env!("CARGO_PKG_VERSION"));
    let version = unsafe { CLEO_GetVersion() };
    let version_str = c_string(unsafe { CLEO_GetVersionStr() }).unwrap_or_else(|| "?".to_string());
    let _ = writeln!(out, "CLEO      : v{version_str} (0x{version:08X})");
    let _ = writeln!(out, "Format    : {REPORT_FORMAT}");

    let mut sections: Vec<(&str, fn(&mut String))> = vec![
        ("SESSION & ENVIRONMENT", write_session),
        ("CLEO CONFIGURATION", write_config),
        ("CLEO PLUGINS & DASHBOARD CAPABILITIES", write_plugin_status),
        ("LOADED MODULES", write_modules),
        ("AUDIO STREAMS", write_audio),
        ("RUNNING SCRIPTS", write_scripts),
        ("LAST CLEO ERROR", crate::errors::write_diagnostics),
        ("SCRIPT DEBUGGER", write_debugger),
        ("LOG EXCERPTS", write_logs),
    ];
    for (title, write) in sections.drain(..) {
        section(&mut out, title);
        write(&mut out);
    }

    let _ = writeln!(out, "\n=== end of report ===");
    out
}

// -------------------------------------------------------------------- session section

fn write_session(out: &mut String) {
    let game_version = unsafe { CLEO_GetGameVersion() };
    let _ = writeln!(out, "Game version : {}", game_version_label(game_version));

    if let Some(dir) = game_dir() {
        let _ = writeln!(out, "Game dir     : {dir}");
    }
    let _ = writeln!(out, "CLEO dir     : {}", cleo_dir());
    match user_dir() {
        Some(dir) => {
            let _ = writeln!(out, "User dir     : {dir}");
        }
        None => {
            let _ = writeln!(out, "User dir     : <unavailable>");
        }
    }
    let logs = log_dir();
    let _ = writeln!(out, "Log dir      : {}", logs.display());

    let (exe_path, exe_size) = exe_info();
    let _ = writeln!(
        out,
        "Game exe     : {exe_path} ({exe_size} bytes)"
    );
    let _ = writeln!(
        out,
        "Log files    : cleo.log {}, cleo_script.log {}, SA.Dashboard.log {}",
        file_note(&logs.join("cleo.log")),
        file_note(&logs.join("cleo_script.log")),
        file_note(&logs.join(dashboard_log_name())),
    );

    let frame = unsafe { *(FRAME_COUNTER as *const u32) };
    let timer = unsafe { *(TIMER_MS as *const u32) };
    let code_pause = unsafe { *(CODE_PAUSE as *const u8) } != 0;
    let user_pause = unsafe { *(USER_PAUSE as *const u8) } != 0;
    let _ = writeln!(out, "Process ID   : {}", unsafe {
        hudhook::windows::Win32::System::Threading::GetCurrentProcessId()
    });
    let _ = writeln!(
        out,
        "Frame / time : frame {frame}, game clock {timer} ms ({:.2} s)",
        timer as f64 / 1000.0
    );
    let _ = writeln!(
        out,
        "Pause flags  : code_pause={}, user_pause={} -> engine_paused={}",
        yn(code_pause),
        yn(user_pause),
        yn(code_pause || user_pause)
    );

    let month = unsafe { *(GAME_CLOCK_MONTH as *const u8) };
    let days = unsafe { *(GAME_CLOCK_DAYS as *const u8) };
    let hours = unsafe { *(GAME_CLOCK_HOURS as *const u8) };
    let minutes = unsafe { *(GAME_CLOCK_MINUTES as *const u8) };
    let _ = writeln!(
        out,
        "In-game clock: month {month:02}, day {days:02}, {hours:02}:{minutes:02}"
    );

    write_save_info(out);
    write_scm_info(out);
}

fn dashboard_log_name() -> &'static str {
    crate::dashboard_log::FILE_NAME
}

fn file_note(path: &Path) -> String {
    match std::fs::metadata(path) {
        Ok(meta) => format!("{} bytes", meta.len()),
        Err(_) => "missing".to_string(),
    }
}

fn write_save_info(out: &mut String) {
    let _ = writeln!(out, "Save session :");
    let slot = match session_slot() {
        Some(slot) => slot,
        None => {
            let menu_slot = unsafe { *(SELECTED_SAVE_GAME as *const i8) } as i32;
            let _ = writeln!(
                out,
                "  session   : not observed (the overlay started after the game session?); \
                 menu's selected save slot = {menu_slot}"
            );
            return;
        }
    };

    if slot < 0 {
        let _ = writeln!(out, "  session   : new game (not loaded from a save)");
        return;
    }

    let one_based = slot + 1;
    let file_name = format!("GTASAsf{one_based}.b");
    let Some(user) = user_dir() else {
        let _ = writeln!(
            out,
            "  session   : loaded from save slot {one_based} (0-based {slot}, {file_name}); user dir unavailable"
        );
        return;
    };
    let path = Path::new(&user).join(&file_name);
    let _ = writeln!(
        out,
        "  session   : loaded from save slot {one_based} (0-based {slot}, {file_name})"
    );
    let _ = writeln!(out, "  save file : {}", path.display());

    let meta = std::fs::metadata(&path);
    match meta {
        Ok(meta) => {
            let _ = writeln!(out, "  file size : {} bytes", meta.len());
        }
        Err(err) => {
            let _ = writeln!(out, "  file      : unreadable ({err})");
            return;
        }
    }

    // Only the first block's header is needed, which is well under one kilobyte.
    let mut bytes = Vec::new();
    match std::fs::File::open(&path).and_then(|file| file.take(512).read_to_end(&mut bytes)) {
        Ok(_) => match parse_save_header(&bytes) {
            Some(header) => write_save_header(out, &header),
            None => {
                let _ = writeln!(out, "  header    : could not be parsed");
            }
        },
        Err(err) => {
            let _ = writeln!(out, "  header    : unreadable ({err})");
        }
    }
}

fn write_save_header(out: &mut String, header: &SaveHeader) {
    let title = if header.title.is_empty() {
        "<empty>"
    } else {
        header.title.as_str()
    };
    let _ = writeln!(out, "  title     : {title}");
    let _ = writeln!(out, "  version   : 0x{:08X}", header.version);
    let _ = writeln!(
        out,
        "  saved at  : {}",
        header
            .saved_at
            .map(|time| time.format())
            .unwrap_or_else(|| "<invalid>".to_string())
    );
    let _ = writeln!(
        out,
        "  game clock: month {:02}, day {:02}, {:02}:{:02}",
        header.clock_month, header.clock_days, header.clock_hours, header.clock_minutes
    );
    let _ = writeln!(out, "  cheated   : {}", yn(header.cheated));
}

fn write_scm_info(out: &mut String) {
    let _ = writeln!(out, "Script space :");
    let scm = unsafe { CLEO_GetScmMainData() };
    if scm.is_null() {
        let _ = writeln!(out, "  main block: not loaded (no game session yet)");
    } else {
        let _ = writeln!(out, "  main block: 0x{:08X}", scm as usize);
        let mission_block = mission_block();
        let mission_count = unsafe { *(MISSION_COUNT as *const usize) };
        let largest = unsafe { *(LARGEST_MISSION_SIZE as *const usize) };
        let _ = writeln!(out, "  mission block: 0x{mission_block:08X}");
        let _ = writeln!(
            out,
            "  mission count: {mission_count}, largest mission: {largest} bytes"
        );

        let offset = ORIGINAL_MAIN_CODE_OFFSET.min(ORIGINAL_MAIN_SIZE);
        let len = ORIGINAL_MAIN_SIZE - offset;
        let hash = unsafe { crc32(std::slice::from_raw_parts(scm.add(offset), len)) };
        let _ = writeln!(
            out,
            "  main.scm  : {} (CRC32 0x{hash:08X}, {} for the original)",
            if hash == ORIGINAL_MAIN_HASH {
                "original"
            } else {
                "modified"
            },
            format_args!("0x{ORIGINAL_MAIN_HASH:08X}")
        );
    }
}

// --------------------------------------------------------------------- config section

fn write_config(out: &mut String) {
    let config_path = Path::new(&cleo_dir()).join(".cleo_config.ini");
    let _ = writeln!(out, "Config file: {}", config_path.display());
    match std::fs::read_to_string(&config_path) {
        Ok(content) => {
            const CAP: usize = 64 * 1024;
            let _ = writeln!(out, "--- .cleo_config.ini ---");
            if content.len() > CAP {
                // CAP is a byte offset; do not split a multi-byte UTF-8 character.
                let mut end = CAP;
                while end > 0 && !content.is_char_boundary(end) {
                    end -= 1;
                }
                let _ = write!(out, "{}", &content[..end]);
                let _ = writeln!(out, "\n... (config truncated at {end} bytes)");
            } else {
                let _ = write!(out, "{content}");
                if !content.ends_with('\n') {
                    let _ = writeln!(out);
                }
            }
            let _ = writeln!(out, "--- end .cleo_config.ini ---");
        }
        Err(err) => {
            let _ = writeln!(out, "--- .cleo_config.ini unreadable or missing: {err} ---");
        }
    }

    let current = settings::get();
    let _ = writeln!(out, "\nDashboard settings (effective values):");
    let _ = writeln!(out, "  theme              : {}", current.theme);
    let _ = writeln!(
        out,
        "  toggle_key         : {} (VK 0x{:02X})",
        current.toggle_key_label(),
        current.toggle_key
    );
    let _ = writeln!(out, "  ui_scale           : {:.2}", current.ui_scale);
    let _ = writeln!(out, "  menu_opacity       : {:.2}", current.menu_opacity);
    let _ = writeln!(out, "  freeze_input       : {}", yn(current.freeze_input));
    let _ = writeln!(out, "  release_cursor     : {}", yn(current.release_cursor));
    let _ = writeln!(out, "  show_fps           : {}", yn(current.show_fps));
    let _ = writeln!(out, "  open_on_start      : {}", yn(current.open_on_start));
    let _ = writeln!(out, "  highlight          : {}", yn(current.highlight));

    let _ = writeln!(out, "\nScript tracing / debugger (effective values):");
    let tracing = settings::tracing_level();
    let _ = writeln!(
        out,
        "  {:<38} : {tracing} ({})",
        "DebugUtils.ScriptLog.Enabled",
        settings::tracing_label(tracing)
    );
    let _ = writeln!(
        out,
        "  {:<38} : {} MB",
        "DebugUtils.ScriptLog.MaxSize",
        settings::log_max_size()
    );
    let scope = settings::log_custom_only();
    let _ = writeln!(
        out,
        "  {:<38} : {scope} ({})",
        "DebugUtils.ScriptLog.OnlyCustomScripts",
        settings::log_scope_label(scope)
    );
    let _ = writeln!(
        out,
        "  {:<38} : {}",
        "DebugUtils.ScriptLog.OnlyDebugScripts",
        yn(settings::log_debug_only())
    );
    let _ = writeln!(
        out,
        "  {:<38} : {}",
        "DebugUtils.ScriptLog.Offsets",
        yn(settings::log_offsets())
    );
    let _ = writeln!(
        out,
        "  {:<38} : {}",
        "DebugUtils.ScriptLog.Opcodes",
        yn(settings::log_opcodes())
    );
    let _ = writeln!(
        out,
        "  {:<38} : {}",
        "Dashboard.Debug.Enabled",
        yn(settings::debug_enabled())
    );
    let _ = writeln!(
        out,
        "  {:<38} : {}",
        "Dashboard.Debug.AllowNativeControl",
        yn(settings::allow_native_control())
    );
    let _ = writeln!(
        out,
        "  {:<38} : {}",
        "Dashboard.Debug.Compact",
        yn(settings::debug_compact())
    );
    let _ = writeln!(
        out,
        "  {:<38} : {}",
        "Dashboard.Debug.ShowFields",
        yn(settings::debug_fields())
    );
    let _ = writeln!(
        out,
        "  {:<38} : {:.0}",
        "Dashboard.Debug.SplitPercent",
        settings::debug_split() * 100.0
    );
}

// --------------------------------------------------------------- plugins & modules

fn write_plugin_status(out: &mut String) {
    let audio = if plugins::audio().is_some() {
        "loaded and resolvable"
    } else {
        "not available"
    };
    let memory = if plugins::memory().is_some() {
        "loaded and resolvable"
    } else {
        "not available"
    };
    let debug = if plugins::debug_utils() {
        "loaded"
    } else {
        "not available"
    };
    let _ = writeln!(out, "{:<26}: {audio}", "SA.Audio.cleo");
    let _ = writeln!(out, "{:<26}: {memory}", "SA.MemoryOperations.cleo");
    let _ = writeln!(out, "{:<26}: {debug}", "SA.DebugUtils.cleo");
    if let Some((count, bytes)) = memory_limits() {
        let _ = writeln!(
            out,
            "{:<26}: {count} allocations / {} per script",
            "MemoryOperations limits",
            strings::pretty_size(bytes)
        );
    }
}

fn cleo_libraries() -> HashMap<usize, usize> {
    let mut libraries = HashMap::new();
    let Some(memory) = plugins::memory() else {
        return libraries;
    };

    let num_libs = unsafe { (memory.number_of_libraries)() };
    for i in 0..num_libs {
        let mut handle = HMODULE(std::ptr::null_mut());
        let mut count = 0usize;
        if unsafe { (memory.library_by_index)(i, &mut handle, &mut count) } {
            libraries.insert(handle.0 as usize, count);
        }
    }
    libraries
}

fn memory_limits() -> Option<(usize, usize)> {
    let memory = plugins::memory()?;
    let mut count = 0;
    let mut bytes = 0;
    unsafe { (memory.allocation_limits)(&mut count, &mut bytes) };
    Some((count, bytes))
}

fn write_modules(out: &mut String) {
    let modules = modules::snapshot();
    let loaded = cleo_libraries();
    let system = modules.iter().filter(|module| module.system).count();
    let _ = writeln!(
        out,
        "Modules loaded: {} ({} non-system, {} system)",
        modules.len(),
        modules.len() - system,
        system
    );
    let _ = writeln!(
        out,
        "CleoLoads is the number of times a script asked CLEO for the library (only known when SA.MemoryOperations.cleo is loaded)."
    );
    let _ = writeln!(
        out,
        "{:<6} {:<10} {:>9}  {:<6} {}",
        "Kind", "Base", "CleoLoads", "System", "Path"
    );
    for module in &modules {
        let kind = match module.kind {
            modules::Kind::Exe => "EXE",
            modules::Kind::Asi => "ASI",
            modules::Kind::Cleo => "CLEO",
            modules::Kind::Dll => "DLL",
            modules::Kind::Other => "OTHER",
        };
        let loads = loaded
            .get(&module.base)
            .map(|count| count.to_string())
            .unwrap_or_else(|| "-".to_string());
        let _ = writeln!(
            out,
            "{:<6} 0x{:08X} {:>9}  {:<6} {}",
            kind,
            module.base,
            loads,
            yn(module.system),
            module.path
        );
    }
}

// ---------------------------------------------------------------------- audio section

fn write_audio(out: &mut String) {
    let Some(audio) = plugins::audio() else {
        let _ = writeln!(out, "SA.Audio.cleo is not loaded; no audio stream information.");
        return;
    };

    let count = unsafe { (audio.number_of_streams)() };
    let _ = writeln!(out, "Streams loaded: {count}");
    if count == 0 {
        return;
    }

    for i in 0..count {
        let mut filename = [0i8; 260];
        let name = if unsafe { (audio.filename_by_index)(i, filename.as_mut_ptr(), filename.len()) } {
            let raw = unsafe { CStr::from_ptr(filename.as_ptr()) }
                .to_string_lossy()
                .into_owned();
            make_path_relative_to_exe(&raw)
        } else {
            "<unknown>".to_string()
        };
        let kind = match unsafe { (audio.type_by_index)(i) } {
            0 => "None",
            1 => "SFX",
            2 => "Music",
            3 => "UI",
            _ => "Unknown",
        };
        let state = match unsafe { (audio.state_by_index)(i) } {
            -1 => "Stopped",
            0 => "Inactive",
            1 => "Playing",
            2 => "Paused",
            _ => "Unknown",
        };
        let _ = writeln!(
            out,
            "  [{i}] {name} | type={kind} state={state} length={:.2}s volume={:.2} speed={:.2} 3d={} looped={}",
            unsafe { (audio.length_by_index)(i) },
            unsafe { (audio.volume_by_index)(i) },
            unsafe { (audio.speed_by_index)(i) },
            yn(unsafe { (audio.is_3d_by_index)(i) }),
            yn(unsafe { (audio.is_looped_by_index)(i) }),
        );
    }
}

// --------------------------------------------------------------------- scripts section

fn write_scripts(out: &mut String) {
    let entries = threads::all();
    let bases = threads::bases();
    let limits = memory_limits();

    let cleo_count = entries.iter().filter(|entry| entry.is_cleo()).count();
    let game_count = entries.len() - cleo_count;
    let suspended = entries
        .iter()
        .filter(|entry| threads::is_suspended(entry.ptr))
        .count();
    let debugged = entries
        .iter()
        .filter(|entry| {
            let (traced, paused) = debug::flags(&entry.key);
            traced || paused
        })
        .count();

    let _ = writeln!(
        out,
        "Total: {} ({} CLEO custom, {} game) | active/not-suspended: {} | suspended: {} | debugger: {}",
        entries.len(),
        cleo_count,
        game_count,
        entries.len() - suspended,
        suspended,
        debugged
    );
    let _ = writeln!(
        out,
        "Engine pause: {} (a paused engine does not process scripts)",
        yn(engine_paused())
    );

    for (index, entry) in entries.iter().enumerate() {
        write_one_script(out, index + 1, entry, &bases, limits);
    }
}

fn write_one_script(
    out: &mut String,
    ordinal: usize,
    entry: &threads::Entry,
    bases: &[usize],
    limits: Option<(usize, usize)>,
) {
    let script = entry.ptr;
    let _ = writeln!(out, "\n----[{ordinal}]-------------------------------------------");
    if entry.is_cleo() {
        let _ = writeln!(out, "CLEO script : {}", entry.label);
    } else {
        let _ = writeln!(out, "Game script : {}", entry.label);
    }
    let _ = writeln!(out, "  key               : {}", entry.key);
    let _ = writeln!(out, "  script name       : {}", entry.name);

    if script.is_null() {
        let _ = writeln!(out, "  pointer           : null");
        return;
    }

    let alive = threads::alive(script);
    let status = if threads::is_suspended(script) {
        "Suspended"
    } else {
        "Active"
    };
    let version = unsafe { CLEO_GetScriptVersion(script) };
    let debug_mode = unsafe { CLEO_GetScriptDebugMode(script) };
    let (traced, paused) = debug::flags(&entry.key);
    let _ = writeln!(out, "  status            : {status} (alive={})", yn(alive));
    let _ = writeln!(out, "  compatibility     : {}", compat_label(version));
    let _ = writeln!(out, "  debug mode        : {}", yn(debug_mode));
    let _ = writeln!(
        out,
        "  dashboard debugger: traced={}, paused={}",
        yn(traced),
        yn(paused)
    );

    let base = entry.base;
    let ip = unsafe { (*script).m_nIp };
    let offset = unsafe {
        CLEO_GetScriptBaseRelativeOffset(script as *const CRunningScript, ip as *const u8)
    };
    let size = threads::region_between(script, bases);
    let size_label = match size {
        Some(bytes) if entry.is_cleo() => {
            format!("{bytes} bytes ({})", strings::pretty_size(bytes))
        }
        Some(bytes) => format!(
            "~{bytes} bytes ({}; estimated for a game thread)",
            strings::pretty_size(bytes)
        ),
        None => "unknown".to_string(),
    };

    let _ = writeln!(out, "  thread pointer    : 0x{:08X}", script as usize);
    let _ = writeln!(out, "  previous/next     : 0x{:08X} / 0x{:08X}", unsafe {
        (*script).m_pPrev
    }, unsafe {
        (*script).m_pNext
    });
    let _ = writeln!(out, "  code base         : 0x{base:08X}");
    let _ = writeln!(out, "  current IP        : 0x{ip:08X} (relative offset {offset})");
    let _ = writeln!(out, "  code size         : {size_label}");
    if entry.is_cleo() {
        let work_dir = unsafe { CLEO_GetScriptWorkDir(script) };
        let work_dir = if work_dir.is_null() {
            "<none>".to_string()
        } else {
            unsafe { CStr::from_ptr(work_dir) }
                .to_string_lossy()
                .into_owned()
        };
        let _ = writeln!(out, "  work dir          : {work_dir}");
    }

    let flags_byte = unsafe { (*script).m_bScriptFlags };
    let _ = writeln!(
        out,
        "  script flags byte : 0x{flags_byte:02X} (custom={}, processing={})",
        yn(unsafe { (*script).is_custom() }),
        yn(unsafe { (*script).is_processing() })
    );
    let _ = writeln!(
        out,
        "  flags             : active={} cond={} missionCleanup={} external={} textBlockOverride={} mission={} wastedBustedCheck={} wastedOrBusted={} notFlag={} externalType={}",
        yn(unsafe { (*script).m_bIsActive }),
        yn(unsafe { (*script).m_bCondResult }),
        yn(unsafe { (*script).m_bUseMissionCleanup }),
        yn(unsafe { (*script).m_bIsExternal }),
        yn(unsafe { (*script).m_bTextBlockOverride }),
        yn(unsafe { (*script).m_bIsMission }),
        yn(unsafe { (*script).m_bWastedBustedCheck }),
        yn(unsafe { (*script).m_bWastedOrBusted }),
        yn(unsafe { (*script).m_bNotFlag }),
        unsafe { (*script).m_nExternalType },
    );
    let _ = writeln!(
        out,
        "  state             : andOr=0x{:04X} scmFunction={} sceneSkipIP={}",
        unsafe { (*script).m_nAndOrState },
        unsafe { (*script).scm_function() },
        unsafe { (*script).m_nSceneSkipIp },
    );

    let now = unsafe { *(TIMER_MS as *const u32) };
    let wake = unsafe { (*script).m_nWakeTime };
    let wake_note = if wake == SUSPENDED_WAKE_TIME {
        "SUSPENDED (0xFFFFFFFF)".to_string()
    } else if wake > now {
        format!("sleeping for {} ms (wake at {wake}, now {now})", wake - now)
    } else {
        format!("runnable (wake at {wake}, now {now}, {} ms ago)", now.saturating_sub(wake))
    };
    let _ = writeln!(out, "  wake time         : {wake} - {wake_note}");

    let sp = unsafe { (*script).m_nStackPointer } as usize;
    let stack = unsafe { (*script).m_anStack };
    let stack_entries: Vec<String> = stack
        .iter()
        .take(sp.min(stack.len()))
        .map(|address| format!("0x{address:08X}"))
        .collect();
    let _ = writeln!(
        out,
        "  gosub stack       : SP={sp}/{} [{}]",
        stack.len(),
        if stack_entries.is_empty() {
            String::new()
        } else {
            stack_entries.join(", ")
        }
    );
    let cleo_stack = unsafe { CLEO_GetCleoCallStackSize(script) };
    let _ = writeln!(out, "  cleo_call stack   : {cleo_stack}");

    let _ = writeln!(
        out,
        "  timers            : TIMERA={} TIMERB={}",
        unsafe { (*script).m_nTimerA },
        unsafe { (*script).m_nTimerB }
    );

    match (entry.is_cleo(), limits, plugins::memory()) {
        (true, Some((max_count, max_size)), Some(memory)) => {
            let mut count = 0usize;
            let mut bytes = 0usize;
            unsafe { (memory.allocation_info)(script, &mut count, &mut bytes) };
            let _ = writeln!(
                out,
                "  memory            : {count}/{max_count} chunks, {} / {} ({} bytes)",
                strings::pretty_size(bytes),
                strings::pretty_size(max_size),
                bytes
            );
        }
        (true, _, _) => {
            let _ = writeln!(
                out,
                "  memory            : SA.MemoryOperations.cleo not loaded; allocation info unavailable"
            );
        }
        (false, _, _) => {
            let _ = writeln!(
                out,
                "  memory            : engine pools (not tracked by CLEO)"
            );
        }
    }

    let locals = unsafe { (*script).m_anLocalVariables };
    let _ = writeln!(out, "  locals ({}):", locals.len());
    for start in (0..locals.len()).step_by(2) {
        let mut line = String::from("   ");
        for slot in start..(start + 2).min(locals.len()) {
            let value = locals[slot];
            let _ = write!(line, " @{slot:02}={value} (0x{:08X})", value as u32);
        }
        let _ = writeln!(out, "{line}");
    }
}

// -------------------------------------------------------------------- debugger section

fn write_debugger(out: &mut String) {
    let snapshot = debug::diagnostics_snapshot(DEBUGGER_TRACE_LINES);
    if snapshot.scripts.is_empty() {
        let _ = writeln!(out, "No script debugger windows are open.");
    } else {
        let _ = writeln!(out, "Open debugger windows: {}", snapshot.scripts.len());
        for script in &snapshot.scripts {
            let kind = if script.kind == threads::Kind::Cleo {
                "CLEO"
            } else {
                "Game"
            };
            let _ = writeln!(
                out,
                "\n- {kind}: {} ({}) ptr=0x{:08X} traced={} paused={}",
                script.key,
                script.name,
                script.ptr,
                yn(script.trace),
                yn(script.paused),
            );
            let _ = writeln!(
                out,
                "  trace lines: {} recorded (capacity {}, dropped {}; {} included below)",
                script.trace_total,
                script.trace_capacity,
                script.trace_dropped,
                script.trace_lines.len()
            );
            if script.trace_lines.is_empty() {
                let _ = writeln!(out, "  (no instructions recorded yet)");
            } else if script.trace_lines.len() < script.trace_total {
                let _ = writeln!(
                    out,
                    "  last {} lines:",
                    script.trace_lines.len()
                );
            } else {
                let _ = writeln!(out, "  lines:");
            }
            for line in &script.trace_lines {
                let _ = writeln!(out, "    {line}");
            }
        }
    }

    if let Some(error) = &snapshot.last_error {
        let _ = writeln!(out, "\nLast CLEO error seen by the debugger: {error}");
    }
}

// ------------------------------------------------------------------------- log section

fn write_logs(out: &mut String) {
    let dir = log_dir();
    write_cleo_log(out, &dir);
    write_script_log(out, &dir);
    write_dashboard_log(out, &dir);
}

fn write_cleo_log(out: &mut String, dir: &Path) {
    const HEAD_LINES: usize = 80;
    let path = dir.join("cleo.log");
    let _ = writeln!(out, "\n--- cleo.log: {} ---", path.display());
    let large = std::fs::metadata(&path)
        .map(|meta| meta.len() > 128 * 1024)
        .unwrap_or(false);
    if large {
        if let Ok(head) = read_head_lines_ext(&path, HEAD_LINES) {
            let _ = writeln!(out, "(first {} lines; startup and plugin loading)", head.len());
            for line in head {
                let _ = writeln!(out, "  {line}");
            }
        }
    }
    match logtail::read_tail(&path, 256 * 1024, CLEO_LOG_LINES) {
        Ok(lines) => {
            let _ = writeln!(out, "(last {} lines)", lines.len());
            for line in lines {
                let _ = writeln!(out, "  {line}");
            }
        }
        Err(err) => {
            let _ = writeln!(out, "  unavailable: {err}");
        }
    }
}

/// First `max_lines` lines of a text file, reading a wider head than the script-log helper
/// so the whole CLEO startup banner fits.
fn read_head_lines_ext(path: &Path, max_lines: usize) -> std::io::Result<Vec<String>> {
    const HEAD_BYTES: u64 = 64 * 1024;
    let file = std::fs::File::open(path)?;
    let mut buf = Vec::new();
    file.take(HEAD_BYTES).read_to_end(&mut buf)?;
    Ok(String::from_utf8_lossy(&buf)
        .lines()
        .take(max_lines)
        .map(str::to_string)
        .collect())
}

fn write_script_log(out: &mut String, dir: &Path) {
    let path = dir.join("cleo_script.log");
    let tracing = settings::tracing_level();
    let _ = writeln!(out, "\n--- cleo_script.log: {} ---", path.display());
    let _ = writeln!(
        out,
        "Tracing level: {tracing} ({})",
        settings::tracing_label(tracing)
    );
    let _ = writeln!(
        out,
        "(the DebugUtils plugin flushes its buffer periodically, so the newest in-memory frame may not be on disk yet)"
    );

    match std::fs::metadata(&path) {
        Ok(meta) => {
            let _ = writeln!(out, "File size: {} bytes", meta.len());
        }
        Err(err) => {
            let _ = writeln!(out, "  not available: {err}");
            return;
        }
    }

    if let Ok(head) = read_head_lines(&path, SCRIPT_LOG_HEAD_LINES) {
        if !head.is_empty() {
            let _ = writeln!(out, "Session header:");
            for line in head {
                let _ = writeln!(out, "  {line}");
            }
        }
    }

    match scan_script_log(&path, TRACE_MAX_BYTES, TRACE_MAX_LINES) {
        Ok(scan) => {
            if let Some(latest) = &scan.latest {
                report_frame_header(out, "Newest frame header", latest);
            }
            match &scan.traced {
                Some(traced) => {
                    report_frame_header(out, "Newest traced frame", &traced.header);
                    if let Some(after) = scan.frames_after_traced() {
                        if after > 0 {
                            let _ = writeln!(
                                out,
                                "({after} newer frame(s) recorded no opcode lines)"
                            );
                        }
                    }
                    let _ = writeln!(out, "Traced frame output:");
                    for line in &traced.lines {
                        let _ = writeln!(out, "  {line}");
                    }
                    if traced.truncated {
                        let _ = writeln!(out, "  (frame output truncated)");
                    }
                }
                None => {
                    let _ = writeln!(
                        out,
                        "No traced opcode output found in the log (it may contain only frame headers, or tracing may be off)."
                    );
                }
            }
        }
        Err(err) => {
            let _ = writeln!(out, "  could not scan script log: {err}");
        }
    }
}

fn report_frame_header(out: &mut String, label: &str, header: &FrameHeader) {
    let active = header
        .active_scripts
        .map(|count| format!(", active scripts: {count}"))
        .unwrap_or_default();
    let _ = writeln!(
        out,
        "{label}: frame {}{active}",
        header.frame
    );
    let _ = writeln!(out, "  {}", header.raw);
}

fn write_dashboard_log(out: &mut String, dir: &Path) {
    let path = dir.join(crate::dashboard_log::FILE_NAME);
    let _ = writeln!(out, "\n--- {}: {} ---", crate::dashboard_log::FILE_NAME, path.display());
    match logtail::read_tail(&path, 128 * 1024, DASHBOARD_LOG_LINES) {
        Ok(lines) => {
            if lines.is_empty() {
                let _ = writeln!(out, "  (file is empty)");
            } else {
                let _ = writeln!(out, "(last {} lines)", lines.len());
                for line in lines {
                    let _ = writeln!(out, "  {line}");
                }
            }
        }
        Err(err) => {
            let _ = writeln!(out, "  unavailable: {err}");
        }
    }
}
