//! Pure text helpers for the diagnostic dump: redaction, save-file parsing, CRC-32 and the
//! `cleo_script.log` frame extractor. Only `std` is used here so the tests can compile this
//! file without the plugin's Windows dependencies.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

// ---------------------------------------------------------------- CLEO main.scm hash

/// The original `main.scm` size and the code region `DebugUtils` hashes to tell whether the
/// script was modified (`ScriptLogHooks.cpp`).
pub const ORIGINAL_MAIN_SIZE: usize = 200_000;
pub const ORIGINAL_MAIN_CODE_OFFSET: usize = 55_976;
pub const ORIGINAL_MAIN_HASH: u32 = 0xBD4E_2FCF;

/// Days since 1970-01-01 for a civil date (Howard Hinnant's algorithm).
pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400; // 0..=399
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Format a UTC offset in minutes as `UTC+HH:MM` or `UTC-HH:MM`.
pub fn format_utc_offset(minutes: i64) -> String {
    let sign = if minutes >= 0 { '+' } else { '-' };
    let abs = minutes.abs();
    format!("UTC{sign}{:02}:{:02}", abs / 60, abs % 60)
}

/// The UTC offset in minutes for a local `SYSTEMTIME` snapshot and the current UTC epoch.
pub fn utc_offset_minutes(local: [u16; 8], utc_epoch_seconds: i64) -> i64 {
    let local_seconds = days_from_civil(local[0] as i64, local[1] as i64, local[3] as i64) * 86_400
        + local[4] as i64 * 3_600
        + local[5] as i64 * 60
        + local[6] as i64;
    ((local_seconds - utc_epoch_seconds) as f64 / 60.0).round() as i64
}

/// The CRC-32 variant CLEO uses: reflected polynomial, no final inversion.
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for byte in bytes {
        crc ^= *byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                0xEDB8_8320 ^ (crc >> 1)
            } else {
                crc >> 1
            };
        }
    }
    crc
}

// ------------------------------------------------------------------- path redaction

fn find_sub(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// Replace user names in `\\users\\<name>\\`-style paths with `[redacted]`, the same way
/// CLEO does before writing `cleo.log`. Works for both slash directions.
pub fn redact_users(text: &str) -> String {
    const NAME_END: &[u8] = b"\\/*\"<>:|?\r\n";

    let bytes = text.as_bytes();
    let lower: Vec<u8> = bytes.iter().map(u8::to_ascii_lowercase).collect();
    let mut result = String::with_capacity(text.len());
    let mut copied = 0usize;
    let mut search = 0usize;

    while search + 5 <= lower.len() {
        let Some(offset) = find_sub(&lower[search..], b"users") else {
            break;
        };
        let users = search + offset;
        search = users + 1;

        let separator = users + 5;
        let preceded = users > 0 && matches!(lower[users - 1], b'\\' | b'/');
        let followed = separator < lower.len() && matches!(lower[separator], b'\\' | b'/');
        if !preceded || !followed {
            continue;
        }

        let name_begin = separator + 1;
        let mut name_end = name_begin;
        while name_end < lower.len() && !NAME_END.contains(&lower[name_end]) {
            name_end += 1;
        }
        if name_end == name_begin {
            continue;
        }

        result.push_str(&text[copied..name_begin]);
        result.push_str("[redacted]");
        copied = name_end;
        search = name_end;
    }

    result.push_str(&text[copied..]);
    result
}

// ------------------------------------------------------------------ save-file header

/// The fields of `CSimpleVariablesSaveStructure` the dump shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveHeader {
    pub version: u32,
    pub title: String,
    pub clock_month: u8,
    pub clock_days: u8,
    pub clock_hours: u8,
    pub clock_minutes: u8,
    pub cheated: bool,
    pub saved_at: Option<SaveTime>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaveTime {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
    pub millisecond: u16,
}

impl SaveTime {
    pub fn format(&self) -> String {
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

fn u16_at(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn u32_at(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn printable(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| {
            if *byte == b'\t' || (0x20..0x7F).contains(byte) {
                *byte as char
            } else {
                '.'
            }
        })
        .collect::<String>()
        .trim()
        .to_string()
}

/// Parse the first `CSimpleVariablesSaveStructure` block of a save file (`GTASAsfN.b`).
///
/// The file begins with the 5-byte `BLOCK` tag followed by the structure: version at 0,
/// mission/title name at 4 (100 bytes), game clock at 0x84, cheated flag at 0x90 and the
/// `SYSTEMTIME` save date at 0x11E.
pub fn parse_save_header(bytes: &[u8]) -> Option<SaveHeader> {
    const TAG_LEN: usize = 5;
    const BASE: usize = TAG_LEN;
    const STRUCT_LEN: usize = 0x11E + 16;

    if bytes.len() < BASE + STRUCT_LEN {
        return None;
    }

    // `BLOCK` is the only block tag the game writes at the start of a save.
    if &bytes[..TAG_LEN] != b"BLOCK" {
        return None;
    }

    let version = u32_at(bytes, BASE)?;
    let title_raw = bytes.get(BASE + 4..BASE + 4 + 100)?;
    let title_end = title_raw
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(title_raw.len());
    let title = printable(&title_raw[..title_end]);

    let clock_month = *bytes.get(BASE + 0x84)?;
    let clock_days = *bytes.get(BASE + 0x85)?;
    let clock_hours = *bytes.get(BASE + 0x86)?;
    let clock_minutes = *bytes.get(BASE + 0x87)?;
    let cheated = *bytes.get(BASE + 0x90)? != 0;

    let mut time = [0u16; 8];
    for (i, slot) in time.iter_mut().enumerate() {
        *slot = u16_at(bytes, BASE + 0x11E + i * 2)?;
    }
    let [year, month, _dow, day, hour, minute, second, millisecond] = time;
    let saved_at = (2000..=2100).contains(&year)
        .then_some(())
        .and_then(|_| {
            ((1..=12).contains(&month) && (1..=31).contains(&day)).then_some(SaveTime {
                year,
                month,
                day,
                hour,
                minute,
                second,
                millisecond,
            })
        });

    Some(SaveHeader {
        version,
        title,
        clock_month,
        clock_days,
        clock_hours,
        clock_minutes,
        cheated,
        saved_at,
    })
}

// ------------------------------------------------------------- cleo_script.log parsing

const FRAME_MARKER: &[u8] = b"--|-- Frame ";
const SCRIPT_MARKER: &[u8] = b" -|-- Script ";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameHeader {
    pub raw: String,
    pub frame: u64,
    pub active_scripts: Option<u64>,
}

/// `--|-- Frame 1234 - Active Scripts: 32  |` -> frame number and script count.
pub fn parse_frame_header(line: &str) -> Option<FrameHeader> {
    let rest = line.strip_prefix("--|-- Frame ")?;
    let (number, after) = match rest.split_once(" - Active Scripts: ") {
        Some((number, after)) => (number, Some(after)),
        None => (rest, None),
    };
    let frame = number.trim().parse::<u64>().ok()?;
    let active_scripts = after.and_then(|tail| tail.split_whitespace().next()?.parse::<u64>().ok());

    Some(FrameHeader {
        raw: line.trim_end().to_string(),
        frame,
        active_scripts,
    })
}

/// Whether a frame block holds anything besides its header and the lone `|` separator line.
fn has_content(lines: &[String]) -> bool {
    lines.iter().any(|line| {
        let trimmed = line.trim();
        !trimmed.is_empty() && trimmed != "|"
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TracedFrame {
    pub header: FrameHeader,
    pub lines: Vec<String>,
    /// The frame block was cut at the line cap.
    pub truncated: bool,
}

#[derive(Clone, Debug, Default)]
pub struct TraceScan {
    /// The newest frame header in the log, even when that frame executed nothing.
    pub latest: Option<FrameHeader>,
    /// The newest frame that actually recorded opcode lines.
    pub traced: Option<TracedFrame>,
}

impl TraceScan {
    /// How many logged frames separate the newest header from the newest traced one.
    pub fn frames_after_traced(&self) -> Option<u64> {
        let latest = self.latest.as_ref()?;
        let traced = self.traced.as_ref()?;
        (latest.frame >= traced.header.frame).then_some(latest.frame - traced.header.frame)
    }
}

fn frame_from_block(header: &FrameHeader, block: &[String], max_lines: usize) -> TracedFrame {
    let truncated = block.len() > max_lines;
    let mut lines = block[..block.len().min(max_lines)].to_vec();
    if truncated {
        lines.push(format!(
            "... {} more lines in this frame omitted",
            block.len() - max_lines
        ));
    }
    TracedFrame {
        header: header.clone(),
        lines,
        truncated,
    }
}

/// Pick the newest non-empty frame block out of `lines`. `lines` is in file order.
pub fn last_frame_in_lines(lines: &[String], max_lines: usize) -> TraceScan {
    let headers: Vec<(usize, FrameHeader)> = lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| parse_frame_header(line).map(|header| (index, header)))
        .collect();

    let latest = headers.last().map(|(_, header)| header.clone());

    // The last header's block runs to the end of the file and is checked first.
    if let Some((start, header)) = headers.last() {
        let block = &lines[*start + 1..];
        if has_content(block) {
            return TraceScan {
                latest,
                traced: Some(frame_from_block(header, block, max_lines)),
            };
        }
    }

    for pair in headers.windows(2).rev() {
        let (start, header) = &pair[0];
        let end = pair[1].0;
        let block = &lines[*start + 1..end];
        if has_content(block) {
            return TraceScan {
                latest,
                traced: Some(frame_from_block(header, block, max_lines)),
            };
        }
    }

    TraceScan {
        latest,
        traced: None,
    }
}

fn read_tail_lines(path: &Path, max_bytes: u64, max_lines: usize) -> std::io::Result<Vec<String>> {
    let mut file = File::open(path)?;
    let len = file.metadata()?.len();
    let start = len.saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(start))?;

    let mut buf = Vec::new();
    file.take(max_bytes).read_to_end(&mut buf)?;
    let text = String::from_utf8_lossy(&buf);
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    if start > 0 && !lines.is_empty() {
        lines.remove(0);
    }
    if lines.len() > max_lines {
        lines.drain(..lines.len() - max_lines);
    }
    Ok(lines)
}

/// Read the first `max_lines` lines of a text file, for the script log's session header.
pub fn read_head_lines(path: &Path, max_lines: usize) -> std::io::Result<Vec<String>> {
    const HEAD_BYTES: u64 = 8 * 1024;
    let file = File::open(path)?;
    let mut buf = Vec::new();
    file.take(HEAD_BYTES).read_to_end(&mut buf)?;
    Ok(String::from_utf8_lossy(&buf)
        .lines()
        .take(max_lines)
        .map(str::to_string)
        .collect())
}

fn read_range(file: &mut File, len: u64, start: u64, max_bytes: usize) -> std::io::Result<Vec<u8>> {
    if start >= len {
        return Ok(Vec::new());
    }
    let take = (len - start).min(max_bytes as u64) as usize;
    let mut buf = vec![0u8; take];
    file.seek(SeekFrom::Start(start))?;
    file.read_exact(&mut buf)?;
    Ok(buf)
}

fn rfind_in(bytes: &[u8], needle: &[u8], max_start: usize) -> Option<usize> {
    if needle.is_empty() || bytes.len() < needle.len() {
        return None;
    }
    let last = (bytes.len() - needle.len()).min(max_start);
    (0..=last)
        .rev()
        .find(|start| &bytes[*start..*start + needle.len()] == needle)
}

/// The highest offset in the file where `needle` starts at a line beginning and lies before
/// `before`.
fn find_prev_line_marker(
    file: &mut File,
    len: u64,
    before: u64,
    needle: &[u8],
) -> std::io::Result<Option<u64>> {
    const CHUNK: u64 = 64 * 1024;
    let overlap = needle.len() as u64 - 1;
    let mut upper = before.min(len);

    while upper > 0 {
        let lower = upper.saturating_sub(CHUNK);
        let read_end = (lower + CHUNK + overlap).min(len);
        let buf = read_range(file, len, lower, (read_end - lower) as usize)?;

        let max_start = (upper.saturating_sub(lower)).min(buf.len() as u64) as usize;
        let max_start = max_start.saturating_sub(1);
        if let Some(pos) = rfind_in(&buf, needle, max_start) {
            let abs = lower + pos as u64;
            let at_line_start = abs == 0 || {
                let mut prev = [0u8; 1];
                file.seek(SeekFrom::Start(abs - 1))?;
                file.read_exact(&mut prev)?;
                prev[0] == b'\n'
            };
            if at_line_start && abs < before {
                return Ok(Some(abs));
            }
        }
        upper = lower;
    }

    Ok(None)
}

fn read_block_lines(
    file: &mut File,
    len: u64,
    start: u64,
    max_bytes: usize,
    max_lines: usize,
) -> std::io::Result<(Vec<String>, bool)> {
    let buf = read_range(file, len, start, max_bytes)?;
    let text = String::from_utf8_lossy(&buf);
    let mut lines: Vec<String> = Vec::new();
    let mut truncated = false;

    for line in text.lines() {
        if !lines.is_empty() && line.starts_with("--|-- Frame ") {
            break;
        }
        if lines.len() >= max_lines {
            truncated = true;
            break;
        }
        lines.push(line.to_string());
    }
    if !truncated && buf.len() == max_bytes {
        // The read stopped mid-block, so there is more of this frame on disk.
        truncated = true;
    }

    Ok((lines, truncated))
}

/// Read the newest traced frame out of `cleo_script.log`, plus the newest frame header.
///
/// The file may be huge and most frames of a quiet game log only their header, so a fast
/// path reads the last two megabytes first and only scans backwards when every one of those
/// frames is empty.
pub fn scan_script_log(
    path: &Path,
    max_block_bytes: usize,
    max_lines: usize,
) -> std::io::Result<TraceScan> {
    const TAIL_BYTES: u64 = 2 * 1024 * 1024;
    const TAIL_LINES: usize = 100_000;

    let tail = read_tail_lines(path, TAIL_BYTES, TAIL_LINES)?;
    let scan = last_frame_in_lines(&tail, max_lines);
    if scan.traced.is_some() {
        return Ok(scan);
    }

    // The recent frames are empty. Look for the last opcode line anywhere in the file.
    let mut file = File::open(path)?;
    let len = file.metadata()?.len();
    if len == 0 {
        return Ok(scan);
    }

    let Some(script_offset) = find_prev_line_marker(&mut file, len, len, SCRIPT_MARKER)? else {
        return Ok(scan);
    };
    let Some(frame_offset) = find_prev_line_marker(&mut file, len, script_offset, FRAME_MARKER)?
    else {
        return Ok(scan);
    };

    let (lines, truncated) =
        read_block_lines(&mut file, len, frame_offset, max_block_bytes, max_lines)?;
    let Some(header) = lines.first().and_then(|line| parse_frame_header(line)) else {
        return Ok(scan);
    };

    // A frame block that is not just a header and separator confirms it has content.
    if !has_content(&lines[1..]) {
        return Ok(scan);
    }

    let mut traced_lines = lines[1..].to_vec();
    if truncated {
        traced_lines.push("... frame output truncated".to_string());
    }

    Ok(TraceScan {
        latest: scan.latest.or_else(|| Some(header.clone())),
        traced: Some(TracedFrame {
            header,
            lines: traced_lines,
            truncated,
        }),
    })
}
