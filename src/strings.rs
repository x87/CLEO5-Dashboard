//! Every string in the menu, in one place.

/// `Yes`/`No` for a flag row or a boolean cell.
pub fn yes_no(value: bool) -> &'static str {
    if value {
        "Yes"
    } else {
        "No"
    }
}

// ------------------------------------------------------------------ window chrome

pub mod tabs {
    pub const SCRIPTS: &str = "Scripts";
    pub const LIBRARIES: &str = "Libraries";
    pub const AUDIO: &str = "Audio";
    pub const LOGS: &str = "Logs";
    pub const SETTINGS: &str = "Settings";
}

pub mod title_bar {
    pub const NAME: &str = "CLEO Dashboard";
    pub const LOGO: &str = "CD";

    pub const DIAGNOSTIC_DUMP: &str = "Diagnostic Dump";
    pub const DIAGNOSTIC_DUMP_FAILED: &str = "Diagnostic dump failed";

    /// Tooltip of the header's diagnostic-dump button.
    pub fn tip_diagnostic_dump(dir: &str) -> String {
        format!(
            "Writes a full diagnostic report to:\n{dir}\n\
             Scripts, loaded modules, CLEO config, save and log excerpts.\n\
             File name: CLEO5.Diagnostics-<date>-<time>.txt"
        )
    }

    /// Transient title-bar notice shown after a dump was written.
    pub fn dump_saved(file: &str) -> String {
        format!("Saved: {file}")
    }
}

pub mod keys {
    pub const PAUSE: &str = "[F5]";
    pub const STEP: &str = "[F10]";
    pub const FIELDS: &str = "[F]";
}

pub mod highlight {
    pub const LABEL: &str = "Syntax Highlight";
    pub const TIP: &str = "Highlights syntax elements in logs and traces.";
}

pub mod footer {
    pub const FPS_LABEL: &str = "FPS:";

    pub const CHECK_UPDATES: &str = "Check Updates";
    pub const CHECKING: &str = "Checking...";
    pub const UPDATE_AVAILABLE: &str = "Update available!";
    pub const UP_TO_DATE: &str = "Up to date";

    /// The footer line of a table page: `12 scripts displayed`.
    pub fn shown(count: usize, singular: &str, plural: &str) -> String {
        match count {
            1 => format!("1 {singular} displayed"),
            _ => format!("{count} {plural} displayed"),
        }
    }

    /// The footer line of the Logs tab: which of the two files is on screen.
    pub fn log_stream(path: &str) -> String {
        format!("Streaming {path}")
    }

    /// The footer line of the Settings tab: the ini the page writes.
    pub fn settings_file(path: &str) -> String {
        format!("Settings file: {path}")
    }

    /// Columns the script table dropped for want of room.
    pub fn hidden_columns(columns: &str) -> String {
        format!("  \u{00B7}  {columns} hidden: no room")
    }

    /// The quick-filter hint under the page summary: the number keys pick a chip.
    pub fn quick_filter(count: usize) -> String {
        format!("  \u{00B7}  Press 1-{count} to filter")
    }

    pub const PRESS_SPACE_PAUSE: &str = "  \u{00B7}  Press Space to Pause";
    pub const PRESS_SPACE_RESUME: &str = "  \u{00B7}  Press Space to Resume";

    pub const CLOSE_HINT_BEFORE: &str = "Press ";
    pub const CLOSE_HINT_MIDDLE: &str = " or ";
    pub const CLOSE_HINT_ESCAPE: &str = "Esc";
    pub const CLOSE_HINT_AFTER: &str = " to close the menu  |  Change the menu hotkey in ";
    pub const SETTINGS_LINK: &str = "Settings";
    pub const TIP_SETTINGS_LINK: &str = "Open the Settings tab";
}

// --------------------------------------------------------------- tables, shared

pub mod table {
    /// Row number, shared by every table.
    pub const HEADER_INDEX: &str = "#";
}

pub mod scripts {
    pub const HEADER_SCRIPT: &str = "Script";
    pub const HEADER_SIZE: &str = "Size";
    pub const HEADER_MODE: &str = "Mode";
    pub const HEADER_STATUS: &str = "Status";
    pub const HEADER_MEMORY: &str = "Memory";

    pub const STATUS_ACTIVE: &str = "Active";
    pub const STATUS_SUSPENDED: &str = "Suspended";

    /// The filter chips above the table.
    pub const CHIP_ALL: &str = "All";
    pub const CHIP_ACTIVE: &str = "Active";
    pub const CHIP_SUSPENDED: &str = "Suspended";
    pub const CHIP_CUSTOM: &str = "Custom";
    pub const CHIP_GAME: &str = "Game";

    /// The column picker beside the chips.
    pub const COLUMNS: &str = "Columns";

    pub const FILTER_PLACEHOLDER: &str = "Filter scripts...  (/ to focus)";

    pub const COMPAT_5: &str = "CLEO 5";
    pub const COMPAT_4: &str = "CLEO 4";
    pub const COMPAT_3: &str = "CLEO 3";
    /// A script version that predates CLEO 3 has no mode to map onto.
    pub const COMPAT_UNKNOWN: &str = "Unknown";
    /// Note beside the compat combo while the picked mode is not the loaded one.
    pub const RELOAD_REQUIRED: &str = "Reload required";

    /// Size cell of a script whose bytecode could not be bounded at all.
    pub const SIZE_UNKNOWN: &str = "-";

    /// Memory cell of a script with no allocations, and its tooltip.
    pub const MEMORY_NONE: &str = "-";
    pub const TIP_MEMORY_NONE: &str = "This script has not allocated any memory yet.";

    pub const TIP_COMPAT: &str = "Affects opcode behavior and error handling.\nPress Reload button to restart this script in the selected mode.";
    pub const TIP_COMPAT_NATIVE: &str = "Affects opcode behavior and error handling for every script the game started.\nCLEO keeps one mode for all of them, so this changes them together, at once.";
    pub const TIP_STATUS: &str = "Green: the script is running, and the yellow bar is what a click does - park it.\nYellow: it is parked with its state kept, and the green arrow resumes it.";
    pub const TIP_CHIP_CUSTOM: &str = "Scripts CLEO loaded from a .cs file";
    pub const TIP_CHIP_GAME: &str = "Scripts the game started itself, from main.scm or script.img.";
    pub const TIP_SELECT: &str = "Click a row's number or name to show that script's state on the right.";
    pub const TIP_PAUSE: &str = "Pauses the script. Its state and variables are preserved.\nIt can be resumed from where it stopped.";
    pub const TIP_RESUME: &str = "Lets the parked script run again, from where it stopped.";
    pub const TIP_SUSPEND_LOCKED: &str = "A mission script: parking it mid-mission leaves the mission state inconsistent.\nSet Dashboard.Debug.AllowNativeControl=1 to allow it.";
    pub const TIP_MEMORY_NATIVE: &str = "The game's own scripts allocate through the engine's pools, which CLEO does not count.";
    pub const TIP_SIZE_UNKNOWN_NATIVE: &str = "The engine records no start for this script: the\nscripts main.scm starts carry only a current position, so there is no size to\nmeasure. A mission from script.img is measured from the mission table in the SCM\nheader instead.";

    pub fn size_tooltip(bytes: usize) -> String {
        format!("{bytes} bytes")
    }

    /// Size of a game script: a measurement, not a length it carries.
    pub fn native_size_tooltip(bytes: usize) -> String {
        format!(
            "~{bytes} bytes\nThe game does not record a length per script. A mission out of\n\
             script.img is measured from the mission table in main.scm's header, and a script\n\
             another script or a plugin placed is measured to the next script in its block."
        )
    }

    /// Memory cell: `count/max_count · size`.
    pub fn memory_cell(count: usize, max_count: usize, size: &str) -> String {
        format!("{count}/{max_count} · {size}")
    }

    /// The same numbers, exact, with their share of the limits.
    pub fn memory_tooltip(
        count: usize,
        max_count: usize,
        bytes: usize,
        max_bytes: usize,
    ) -> String {
        use super::pct;

        format!(
            "{count}/{max_count} chunks ({:.2}%)\n\
             {bytes}/{max_bytes} bytes ({:.2}%)",
            pct(count, max_count),
            pct(bytes, max_bytes),
        )
    }
}

/// The Script Info panel beside the script table.
pub mod sidebar {
    pub const HEAD: &str = "Script Info";
    pub const FIELDS: &str = "Script Flags";
    pub const DEBUG_MODE: &str = "Debug mode";
    pub const DEBUGGER: &str = "Debugger";
    pub const DUMP: &str = "Dump";
    pub const RELOAD: &str = "Reload";
    /// What the Script name row says for a script that never ran `03A4`.
    pub const NO_SCRIPT_NAME: &str = "unnamed";
    pub const FIELD_FILE_NAME: &str = "File name";
    pub const FIELD_SCRIPT_NAME: &str = "Script name";

    pub const TIP_DUMP: &str = "Writes this script's bytecode to <name>.dump next to the .cs file.\nNot offered for a\nscript the game started: it is not a file, and records no start to copy from.";
    pub const TIP_RELOAD: &str = "Restarts the script, which is also how a changed compat mode is applied.";

    pub const TIP_NAME: &str = "The file the script was loaded from.";
    pub const TIP_NAME_NATIVE: &str = "The file the game's script came from: main.scm, or script.img for a mission.";
    pub const TIP_SCRIPT_NAME: &str = "The name the script gave itself with `03A4: name_script`, which CLEO's own scripts set too.";
    pub const TIP_OPEN_POINTER: &str = "Opens this script in the debugger.";
    pub const TIP_CLOSE: &str = "Closes this panel. The script keeps running.";
    pub const TIP_DEBUG_MODE: &str = "Enable debug features for this script, like on-screen trace logs and breakpoints.";
    pub const TIP_OPEN_DEBUGGER: &str = "Opens the script's live tracing, flags, and variables, with Pause and Step.";
}

pub mod libraries {
    /// Nothing in the process matches the chip that is up.
    pub const EMPTY: &str = "No modules match this filter.";
    /// The loader list could not be read at all.
    pub const UNAVAILABLE: &str = "Could not read the loaded modules.";

    pub const HEADER_MODULE: &str = "Module";
    /// A reference count: how often a script asked CLEO for the library. Only the modules
    /// CLEO's own bookkeeping knows get one.
    pub const HEADER_LOADS: &str = "Times loaded";
    pub const HEADER_BASE: &str = "Base";
    /// A module CLEO never loaded for a script, so it has no count to show.
    pub const NO_LOADS: &str = "-";

    /// The filter chips above the table. They narrow by file extension.
    pub const CHIP_ALL: &str = "All";
    pub const CHIP_CLEO: &str = "CLEO";
    pub const CHIP_DLL: &str = "DLL";
    pub const CHIP_ASI: &str = "ASI";

    pub const TIP_CHIP_CLEO: &str = "Modules loaded by CLEO, i.e. its .cleo plugins";
    pub const TIP_CHIP_DLL: &str = "Plain .dll modules: the game's, the system's, and mods that ship one";
    pub const TIP_CHIP_ASI: &str = "ASI mods, loaded by an ASI loader";

    pub const FILTER_PLACEHOLDER: &str = "Filter modules...  (/ to focus)";

    /// The switch beside the chips: system DLLs are most of the list and rarely what
    /// anyone came for.
    pub const SHOW_SYSTEM: &str = "Show system libs";
    pub const TIP_SHOW_SYSTEM: &str = "Also list the modules Windows loads: System32, WinSxS and the DriverStore";
}

pub mod audio {
    pub const EMPTY: &str = "No audio streams loaded.";

    pub const HEADER_FILENAME: &str = "Filename";
    pub const HEADER_TYPE: &str = "Type";
    pub const HEADER_LENGTH: &str = "Length";
    pub const HEADER_STATE: &str = "State";
    pub const HEADER_3D: &str = "3D";
    pub const HEADER_LOOP: &str = "Loop";
    pub const HEADER_VOLUME: &str = "Volume";
    pub const HEADER_SPEED: &str = "Speed";

    pub const TYPE_NONE: &str = "None";
    pub const TYPE_SFX: &str = "SFX";
    pub const TYPE_MUSIC: &str = "Music";
    pub const TYPE_UI: &str = "UI";
    pub const TYPE_UNKNOWN: &str = "Unknown";

    pub const STATE_STOPPED: &str = "Stopped";
    pub const STATE_INACTIVE: &str = "Inactive";
    pub const STATE_PLAYING: &str = "Playing";
    pub const STATE_PAUSED: &str = "Paused";
    pub const STATE_UNKNOWN: &str = "Unknown";

    pub const SECONDS: &str = "sec";
}

pub mod logs {
    pub const SOURCE_CLEO: &str = "cleo.log";
    pub const TIP_SOURCE_CLEO: &str = "CLEO 5 working log: plugin info, script lifecycle, warnings and errors.";
    pub const SOURCE_SCRIPT: &str = "cleo_script.log";
    pub const TIP_SOURCE_SCRIPT: &str = "Opcode execution log, managed by the DebugUtils plugin.";

    pub const AUTO_SCROLL: &str = "Auto-scroll";
    pub const TIP_AUTO_SCROLL: &str = "Keeps the newest line in view. Scrolling the log manually turns it off and freezes the view.";
    pub const JUMP_TO_LATEST: &str = "Jump to latest";
    pub const TIP_JUMP_TO_LATEST: &str = "Scrolls to the newest line and switches Auto-scroll back on.";

    pub const TRACING_LABEL: &str = "Tracing:";
    pub const TRACING_OFF: &str = "Off";
    pub const TRACING_ON_CRASH: &str = "On crash";
    pub const TRACING_FULL: &str = "Full";
    pub const TIP_TRACING: &str = "Tracing level:\nOff - don't log any opcodes.\nOn crash - keep only opcodes executed in the most recent frame.\nFull - keep all opcodes from the start of the game (slow).";

    /// The toolbar button that opens the script log's own settings.
    pub const TIP_CONFIG: &str = "Configure script log capture options and output style.";

    pub const LOG_MAX_SIZE: &str = "Max size (MB)";
    pub const TIP_LOG_MAX_SIZE: &str = "The log is cleared when it reaches this size. 0 keeps it unlimited.";
    pub const LOG_CUSTOM_SCRIPTS: &str = "Custom scripts";
    pub const TIP_LOG_CUSTOM_SCRIPTS: &str = "Log only custom scripts and skip main.scm. Automatic decides from the game state.";
    pub const LOG_SCOPE_AUTO: &str = "Automatic";
    pub const LOG_SCOPE_ALL: &str = "All scripts";
    pub const LOG_SCOPE_CUSTOM: &str = "Custom only";
    pub const LOG_DEBUG_SCRIPTS: &str = "Debug scripts";
    pub const TIP_LOG_DEBUG_SCRIPTS: &str = "Log only the scripts that ran debug_on.";
    pub const LOG_OFFSETS: &str = "Offsets";
    pub const TIP_LOG_OFFSETS: &str = "Write the code offset of every instruction.";
    pub const LOG_OPCODES: &str = "Opcodes";
    pub const TIP_LOG_OPCODES: &str = "Write the opcode number in front of each command.";
    /// Said once at the top of the popup, since none of the rows would be obvious on its
    /// own: the plugin only reads these when its logging starts.
    pub const LOG_CONFIG_NOTE: &str = "Changing these options restarts the log.";

    /// The plugin that writes `cleo_script.log` and owns the tracing level. Without it the
    /// level is a setting nothing reads, so the dropdown is offered disabled.
    pub const TRACING_PLUGIN: &str = "SA.DebugUtils.cleo";
    /// Said where the disabled dropdown is.
    pub const TRACING_NO_PLUGIN: &str = "SA.DebugUtils.cleo not loaded";

    pub const SEARCH_PLACEHOLDER: &str = "Search...  (/ to focus)";
    pub const TIP_SEARCH: &str = "Shows only the lines containing this text. Case does not matter.";
    /// Where the filter leaves nothing at all.
    pub const NO_MATCH: &str = "no line matches the filter";
    /// How much of the log the filter is showing, drawn after the toolbar controls.
    pub fn matching(shown: usize, total: usize) -> String {
        format!("{shown} of {total} lines")
    }

    pub const EMPTY: &str = "(empty)";

    /// The script log is missing because tracing is off.
    pub const NO_LOG_YET: &str = "no log yet: pick Tracing \"On crash\" or \"Full\" below";

    /// The file itself is not there.
    pub fn not_written(path: &str) -> String {
        format!("{path} not written yet")
    }
}

pub mod settings {
    pub const SECTION_APPEARANCE: &str = "Appearance";
    pub const SECTION_BEHAVIOUR: &str = "Behavior";
    pub const SECTION_ERRORS: &str = "Error dialogs";

    /// Theme names, in the order of `theme::Theme`.
    pub const THEME_NAMES: [&str; 3] = ["Blue", "Purple", "Orange"];

    pub const THEME: &str = "Theme";
    pub const TIP_THEME: &str = "Look of the menu. Applied immediately, saved when you pick one.";

    pub const TOGGLE_KEY: &str = "Toggle key";
    pub const TIP_TOGGLE_KEY: &str = "Key that opens and closes this menu. Changes apply immediately.";

    pub const UI_SCALE: &str = "UI scale";
    pub const TIP_UI_SCALE: &str = "Scale of the menu text and widgets (0.5 - 2.0).";

    pub const MENU_OPACITY: &str = "Menu opacity";
    pub const TIP_MENU_OPACITY: &str = "Background transparency of this menu (0.15 - 1.0). Applied while dragging, saved when you let go.";

    pub const FREEZE_INPUT: &str = "Freeze game input";
    pub const TIP_FREEZE_INPUT: &str = "Ignore any input while the menu is open, so the player and camera stay still.";

    pub const RELEASE_CURSOR: &str = "Release mouse cursor";
    pub const TIP_RELEASE_CURSOR: &str = "Hides the game's cursor.";

    pub const SHOW_FPS: &str = "Show FPS";
    pub const TIP_SHOW_FPS: &str = "Shows the frame rate in the footer.";

    pub const OPEN_ON_START: &str = "Open on start";
    pub const TIP_OPEN_ON_START: &str = "Shows the menu as soon as the overlay hooks in.";

    pub const ERROR_WINDOW: &str = "Fancy error messages";
    pub const TIP_ERROR_WINDOW: &str = "Show CLEO script errors in the Dashboard error messages instead of CLEO's default error box. Turn off to let CLEO handle error dialogs.";

    pub const ERROR_PAUSE: &str = "Pause on error";
    pub const TIP_ERROR_PAUSE: &str = "Pause the game while the error window is open.";
}

pub mod debug {
    pub const WINDOW: &str = "Script Debugger";

    // --------------------------------------------------- window layout
    pub const PANE_DISASM: &str = "Disassembly";
    pub const PANE_TRACE: &str = "Trace";

    pub const LISTING_EMPTY: &str = "Nothing to list.";
    pub const LISTING_CAPPED: &str = "listing stops after 20 000 instructions";
    pub const LISTING_BROKEN: &str = "listing stops here: not a valid instruction";

    // --------------------------------------------------- variables
    pub const VARIABLES: &str = "Variables";
    pub const TIMER_A: &str = "TIMERA";
    pub const TIMER_B: &str = "TIMERB";

    // --------------------------------------------------- flags
    pub const FIELDS: &str = "Script Flags";
    pub const STATE_FLAGS: &str = "State Flags";
    pub const ADDITIONAL_INFO: &str = "Additional Info";

    pub const FIELD_SCRIPT_NAME: &str = "Script Name";
    pub const FIELD_NEXT: &str = "Next";
    pub const FIELD_PREVIOUS: &str = "Previous";
    pub const FIELD_BASE_IP: &str = "BaseIP";
    pub const FIELD_CURRENT_IP: &str = "CurrentIP";
    pub const FIELD_SP: &str = "SP";
    pub const FIELD_WAKE_TIME: &str = "Wake Time";

    // The captions say what the byte does, not what it is called in the engine. The
    // tooltips give the engine name, so a reader can still find it in the struct.
    pub const FLAG_ACTIVE: &str = "m_bIsActive";
    pub const TIP_FLAG_ACTIVE: &str = "m_bIsActive: this script is running";
    pub const FLAG_COND: &str = "m_bCondResult";
    pub const TIP_FLAG_COND: &str = "m_bCondResult: result of the last conditional opcode";
    pub const FLAG_CLEANUP: &str = "m_bUseMissionCleanup";
    pub const TIP_FLAG_CLEANUP: &str = "m_bUseMissionCleanup: this script tracks entities for automatic cleanup";
    pub const FLAG_EXTERNAL: &str = "m_bIsExternal";
    pub const TIP_FLAG_EXTERNAL: &str = "m_bIsExternal: a script from script.img";
    pub const FLAG_TEXT_OVERRIDE: &str = "m_bTextBlockOverride";
    pub const TIP_FLAG_TEXT_OVERRIDE: &str = "m_bTextBlockOverride";
    pub const FLAG_MISSION: &str = "m_bIsMission";
    pub const TIP_FLAG_MISSION: &str = "m_bIsMission: a mission script, enables special behavior for some opcodes";
    pub const FLAG_CUSTOM: &str = "m_bIsCustom";
    pub const TIP_FLAG_CUSTOM: &str = "m_bIsCustom: a CLEO script";
    pub const FLAG_WASTED_CHECK: &str = "m_bWastedBustedCheck";
    pub const TIP_FLAG_WASTED_CHECK: &str = "m_bWastedBustedCheck: unwinds gosub stack on arrest/death";
    pub const FLAG_WASTED: &str = "m_bWastedOrBusted";
    pub const TIP_FLAG_WASTED: &str = "m_bWastedOrBusted: arrested or dead";

    pub const INFO_EXTERNAL_TYPE: &str = "External Type";
    pub const INFO_LOGICAL_OP: &str = "Logical Op";
    pub const INFO_NOT_FLAG: &str = "NotFlag";
    pub const INFO_SCM_FUNCTION: &str = "ScmFunction";

    pub const TIP_FIELDS: &str = "The script's raw fields and state flags. Read-only. F";
    pub const TIP_STATE_FLAGS: &str = "Read-only: they are what the game has right now.";

    /// `Variables (32)`.
    pub fn variables(count: usize) -> String {
        format!("{VARIABLES} ({count})")
    }

    /// `[ 7] = `, the local grid's caption for slot 7. The value beside it is drawn in the
    /// text color, the way every reading in the menu is.
    pub fn local_label(index: usize) -> String {
        format!("[{index:2}] = ")
    }

    /// `TIMERA = `, a timer's caption. The number beside it is drawn in the text color.
    pub fn timer_label(name: &str) -> String {
        format!("{name} = ")
    }

    /// `1234`, a timer's reading. The `TIMERA = ` before it is a label of its own.
    pub fn timer_value(value: i32) -> String {
        value.to_string()
    }

    /// What the window says when the script it was opened for is gone.
    pub const GONE: &str = "This script is no longer running.";
    pub const CLOSE: &str = "Close";
    pub const EMPTY: &str = "Nothing recorded yet.";

    pub const STEP: &str = "Step";
    pub const PAUSE: &str = "Pause";
    pub const RESUME: &str = "Resume";
    pub const PAUSED: &str = "paused";
    /// Badge beside a script's path in the table while its trace is on.
    pub const BADGE_TRACING: &str = "tracing";

    pub const TIP_PAUSE: &str = "Stops the script. F5";
    pub const TIP_RESUME: &str = "Lets the script run again. F5";
    pub const TIP_STEP: &str = "Runs next instruction, then stops. F10";
    /// Why Step cannot do anything right now: the engine is stopped, so no script runs.
    /// Not a lock - releasing the breakpoint (or closing the menu) makes it work again.
    pub const TIP_ENGINE_PAUSED: &str = "The game is paused (menu, cutscene, or a CLEO script breakpoint), so no script is running.\nStep takes effect once the game runs again.";
    /// Why the two controls are greyed out: a mission script is the one script they refuse.
    pub const TIP_LOCKED: &str = "A mission script: parking it mid-mission leaves the mission state inconsistent.\nSet Dashboard.Debug.AllowNativeControl=1 to allow it.";

    pub const AUTO_SCROLL: &str = "Auto-scroll";
    pub const TIP_AUTO_SCROLL: &str = "Keeps the active line in view. A turn of the wheel, either direction, turns it off.";
    pub const COMPACT: &str = "Compact";
    pub const TIP_COMPACT: &str = "Leaves out the {argument} comments and opcode numbers.";
    pub const TIP_CLEAR: &str = "Clears the recorded lines.";
    pub const TIP_COPY: &str = "Copies the lines shown to the clipboard.";
    pub const TIP_MORE: &str = "How the lines are written.";
    /// What the count beside the buttons means: recorded lines out of the cap.
    pub const TIP_LINE_COUNT: &str = "Instructions recorded so far, against the cap on how many are kept. The oldest are dropped once it is reached.";
    /// The same count on the disassembly, where the lines are the script rather than a
    /// recording and there is no cap to show.
    pub const TIP_LISTING_COUNT: &str = "Instructions in this script: the whole listing, all of it kept. Nothing is recorded and nothing is dropped.";

    // What a local holds: a slot the trace has seen used says what the command that used
    // it reads it as, and `window::local_hint` only guesses for the rest.
    pub const HINT_ZERO: &str = "zero";
    pub const HINT_INT: &str = "looks like an integer";
    pub const HINT_FLOAT: &str = "looks like a float";
    pub const HINT_POINTER: &str = "looks like an address";
    pub const HINT_TYPED_INT: &str = "an integer, from the instruction that last used it";
    pub const HINT_TYPED_FLOAT: &str = "a float, from the instruction that last used it";

    /// `gosub stack: 0x00401234 > 0x00401A2B`.
    pub fn gosub_stack(stack: &str) -> String {
        format!("gosub stack: {stack}")
    }

    /// `40/2000`: the lines recorded, and the most that are kept.
    pub fn line_count(count: usize, cap: usize) -> String {
        format!("{count}/{cap}")
    }

    /// `1420 lines`: what the disassembly shows, which has no cap to count against.
    pub fn listing_count(count: usize) -> String {
        format!("{count} lines")
    }

    /// `... 12 earlier lines`.
    pub fn earlier(count: usize) -> String {
        format!("\u{2026} {count} earlier lines")
    }

    /// The message CLEO logged when it suspended the script.
    pub fn suspended_reason(summary: &str) -> String {
        format!("suspended: {summary}")
    }
}

pub mod errors {
    pub fn title(version: &str) -> String {
        format!("CLEO {version}")
    }
    pub const WINDOW_ID: &str = "##cleo_error_window";
    pub const CLOSE_ID: &str = "##cleo_error_close";
    pub const KIND_CLEO: &str = "CLEO";
    pub const KIND_GAME: &str = "game";
    pub const LAST_INSTRUCTIONS: &str = "Last instructions";
    pub const TRACE_CHILD_ID: &str = "##cleo_error_trace";
    pub const TRACE_EMPTY: &str = "(no instructions recorded for this script)";
    pub const MARK_LAST: &str = ">";
    pub const MARK_PLAIN: &str = " ";
    pub const SAVE_DIAGNOSTICS: &str = "Save Diagnostics";
    pub const OPEN_DEBUGGER: &str = "Open in Debugger";
    pub const RENAME_CS4: &str = "Rename to .cs4";
    pub const DISMISS: &str = "Dismiss  [Esc]";
    pub const NO_MESSAGE: &str = "(no message)";
    pub const HINT_CS4: &str = "If you don't have access to the source code, change the script extension to '.cs4'";
    pub const HINT_MAIN_SCM: &str = "If you don't have access to the source code, set MainScmLegacyMode=4 in .cleo_config.ini";

    pub const NO_ERROR_IN_SESSION: &str = "No CLEO error has been reported in this session.";
    pub const DIAG_MESSAGE: &str = "message   :";
    pub const DIAG_SCRIPT: &str = "script    :";
    pub const DIAG_SCRIPT_NONE: &str = "script    : <none>";
    pub const DIAG_IDENTITY: &str = "identity  :";
    pub const DIAG_POINTER: &str = "pointer   :";
    pub const DIAG_SAVED: &str = "saved     :";

    pub fn subtitle_prefix(label: &str) -> String {
        format!("Error in {label}")
    }

    pub fn subtitle_suspended(total: usize) -> String {
        if total > 1 {
            format!("(suspended) (1 of {total})")
        } else {
            "(suspended)".to_string()
        }
    }

    pub fn recorded(count: usize) -> String {
        format!("{count} recorded")
    }

    pub fn trace_row(last: bool, offset: u32, line: &str) -> String {
        let marker = if last { MARK_LAST } else { MARK_PLAIN };
        // The debugger trace's offset: seven decimal digits and two spaces before the
        // opcode number, not the hex four-digit form the error window used to print.
        format!("{marker} {offset:07}  {line}")
    }

    pub fn saved(path: &str) -> String {
        format!("Saved: {path}")
    }

    pub fn save_failed(err: &str) -> String {
        format!("Save failed: {err}")
    }

    pub fn renamed(path: &str) -> String {
        format!("Renamed: {path}")
    }

    pub fn rename_failed(err: &str) -> String {
        format!("Rename failed: {err}")
    }

    pub fn diag_trace_count(count: usize) -> String {
        format!("trace     : {count} entries")
    }

    pub const TIP_PREFIX: &str = "Tip:";
}

/// Quick tips shown in the error window.
///
/// Every tip is chosen from the CLEO error code (`CLEO_Errors.h`) alone; nothing
/// here depends on the text of the error message.
pub mod explain {
    // Division / modulo
    pub const DIVISION_ZERO_TIP: &str = "Check the divisor before dividing; it must not be 0.";
    pub const MODULO_ZERO_TIP: &str = "Check the divisor before using MOD or %=; it must not be 0.";

    // Sizes / bit indices
    pub const SIZE_NEG_TIP: &str = "Pass 0 or a positive size within the opcode's limit.";
    pub const SIZE_SIGN_EXTEND_TIP: &str = "Pass 1, 2, 3 or 4.";
    pub const SIZE_READ_TIP: &str = "Pass a byte count from 0 to 4.";
    pub const SIZE_TOO_LARGE_TIP: &str = "Pass a smaller byte count within the opcode's limit.";
    pub const BIT_INDEX_TIP: &str = "Use 0 for the lowest bit through 31 for the highest.";

    // Pointers / handles
    pub const POINTER_LOW_TIP: &str = "Check that the value is a real pointer, not 0 or a small integer.";
    pub const STRING_PTR_TIP: &str = "Pass a valid string or string variable.";
    pub const STRING_SOURCE_TIP: &str = "Check the source string variable or pointer.";
    pub const STRING_TARGET_TIP: &str = "Pass a valid string variable as the output.";
    pub const LIBRARY_PTR_TIP: &str = "Use the handle returned by load_dynamic_library while the library is loaded.";
    pub const FREED_MEMORY_TIP: &str = "Use a pointer returned by allocate_memory and free it only once.";
    pub const SCRIPT_PTR_TIP: &str = "Use get_this_script_struct or get_script_struct_* and check the script is still running.";
    pub const FILE_HANDLE_TIP: &str = "Only use the handle returned by open_file, and don't use it after close_file.";
    pub const AUDIO_HANDLE_TIP: &str = "Use the handle returned when the stream was loaded or opened, before it is released.";
    pub const ENTITY_HANDLE_TIP: &str = "Use a handle from a script variable that still points to a live entity.";
    pub const INVALID_PLAYER_ID_TIP: &str = "Pass a valid player index (0 for single-player).";

    // Argument types
    pub const TYPE_ARG_TIP: &str = "Check the opcode's argument list and pass the expected type.";
    pub const OUTPUT_TYPE_TIP: &str = "Pass a variable (for example 0@) as the output; constants cannot receive values.";
    pub const INPUT_STRING_TIP: &str = "Pass a string literal or a string variable.";
    pub const INVALID_INPUT_ARG_TIP: &str = "Check the argument's value and type against the opcode definition.";
    pub const FORMAT_TIP: &str = "Check the format specifiers (for example %s, %d) and their arguments.";
    pub const FORBIDDEN_PATH_TIP: &str = "Use a relative path or a path inside the game folder.";
    pub const OUTPUT_STRING_TIP: &str = "Pass a string variable (for example 0@s) as the output.";

    // Opcode / argument validation
    pub const ARG_TYPE_TIP: &str = "Check the argument order and types at this instruction.";
    pub const ARG_COUNT_MISMATCH_TIP: &str = "Make the declared argument count match the number of values passed.";
    pub const OPCODE_ARGS_TIP: &str = "Check the opcode's argument list and add or remove values to match.";
    pub const TOO_MANY_ARGS_TIP: &str = "Pass no more than the supported number of arguments.";
    pub const TOO_MANY_STRING_ARGS_TIP: &str = "Pass no more than five string arguments.";
    pub const RETURN_NO_CALL_TIP: &str = "Put return only inside a function entered with gosub or 0AB1 cleo_call.";
    pub const CALL_STACK_TIP: &str = "Return from some calls before nesting further.";
    pub const END_OF_SCRIPT_TIP: &str = "End CLEO scripts with terminate_this_custom_script, or game threads with 004E.";
    pub const CLEO_CALL_REF_TIP: &str = "Call the subroutine with 0AB1 before returning with 0AB2.";
    pub const MODULE_REF_TIP: &str = "Use the 'module@export' format for external calls.";
    pub const MODULE_NOT_FOUND_TIP: &str = "Check the module file name, path and export name.";
    pub const ARG_COUNT_RANGE_TIP: &str = "Pass at most 32 arguments.";
    pub const RETURN_VARIABLE_TIP: &str = "Pass a variable (for example 0@) to receive the return value.";
    pub const RETURN_MISMATCH_TIP: &str = "Match the declared return count to the variables passed.";
    pub const VARIABLE_INDEX_TIP: &str = "Use a variable or array index that fits the script's variable space.";
    pub const VARIABLE_EXPECTED_TIP: &str = "Pass a variable (for example 0@) so the opcode has somewhere to write the result.";
    pub const TOO_MANY_FORMAT_TIP: &str = "Match the number of format specifiers to the supplied arguments.";
    pub const ARG_COUNT_QUERY_TIP: &str = "Use 2000 only inside a function entered with 0AB1.";
    pub const CONDITION_RESULT_TIP: &str = "Pass the condition result value as the argument.";
    pub const TOO_MANY_2003_TIP: &str = "Call 2003 without any arguments.";
    pub const KEY_CODE_TIP: &str = "Use a valid key code (check the allowed range in the opcode definition).";
    pub const KEY_RANGE_TIP: &str = "Ensure minKeyCode <= maxKeyCode and both are valid key codes.";
    pub const ACTION_ARG_TIP: &str = "Pass a valid action index and key slot.";
    pub const INSUFFICIENT_ARGS_TIP: &str = "Add the missing arguments according to the opcode definition.";

    // Global / runtime errors
    pub const VIRTUAL_PROTECT_TIP: &str = "Check whether another program blocks memory patching and verify the game executable version.";
    pub const CANNOT_REGISTER_OPCODE_TIP: &str = "Register an opcode within the supported range and check the plugin version.";
    pub const CDMA_FIX_TIP: &str = "Use GTA San Andreas 1.0 US (Hoodlum or Compact).";
    pub const EXPORT_NOT_FOUND_TIP: &str = "Check the export name and that the providing plugin is installed and loaded.";
    pub const SAVE_FILE_MISMATCH_TIP: &str = "Start a new game or load a save made on this installation.";
    pub const FUNCTION_STORAGE_OVERFLOW_TIP: &str = "Avoid deeply nested or recursive cleo_call usage and return from active calls.";
    pub const DUPLICATE_COPY_TIP: &str = "Remove duplicated CLEO.asi files from the game folder.";
    pub const INVALID_BASS_VERSION_TIP: &str = "Replace bass.dll with the version bundled with CLEO 5.";
    pub const PLUGIN_VERSION_MISMATCH_TIP: &str = "Update CLEO.asi or remove the newer plugin.";
    pub const UNSUPPORTED_GAME_VERSION_TIP: &str = "Downgrade gta_sa.exe to GTA SA 1.0 US (Hoodlum or Compact).";
    pub const UNEXPECTED_OPCODE_TIP: &str = "Check the script for a broken opcode or argument mismatch and fix it.";
    pub const OPCODE_OUT_OF_RANGE_TIP: &str = "Check the opcode number; the script may be corrupt or for another game version.";
    pub const OPCODE_NOT_FOUND_TIP: &str = "Install the plugin that provides this opcode, or fix the opcode number.";
    pub const OPCODE_RETURN_MISMATCH_TIP: &str = "Match the number of return variables to the function's return values.";
    pub const STACK_MISMATCH_TIP: &str = "Verify the calling convention and set pop to the number of bytes the callee cleans.";
    pub const DEBUG_INFINITE_LOOP_TIP: &str = "Reduce work per frame or add wait 0; adjust DebugUtils.Limits.Command if intentional.";
    pub const DEBUG_TIME_EXCEEDED_TIP: &str = "Spread work across frames or add wait 0; adjust DebugUtils.Limits.Time if intentional.";
}

// --------------------------------------------------------------- text formatting

/// Pretty size: `84 B`, `5.7 KB`, `3.03 MB`.
pub fn pretty_size(bytes: usize) -> String {
    const KIB: f64 = 1024.0;
    let value = bytes as f64;
    if value < KIB {
        format!("{bytes} B")
    } else if value < KIB * KIB {
        format!("{:.1} KB", value / KIB)
    } else {
        format!("{:.2} MB", value / (KIB * KIB))
    }
}

/// `value` as a percentage of `limit`, or `0.0` when the limit is zero.
pub fn pct(value: usize, limit: usize) -> f64 {
    if limit == 0 {
        0.0
    } else {
        value as f64 / limit as f64 * 100.0
    }
}
