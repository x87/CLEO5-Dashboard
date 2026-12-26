//! Maps CLEO error codes (`CLEO_Errors.h`) to an actionable tip.
//!
//! Classification is based on the error code only - the error message text is never parsed.

use crate::strings::explain as text;

/// `true` for errors raised through `SUSPEND_COMPAT`: they can be ignored by changing a
/// `.cs` script's extension to `.cs4` (or with `MainScmLegacyMode=4` for `main.scm` scripts).
pub fn is_compat_error(error_id: u32) -> bool {
    matches!(
        error_id,
        0x010A9B
            | 0x010AA3
            | 0x010AAE
            | 0x010AC9
            | 0x012408
            | 0x020AD4
            | 0x130000
            | 0x170000
            | 0x260000
            | 0x270000
    )
}

/// Return the tip for a CLEO error from its code alone.
pub fn tip(error_id: u32) -> Option<&'static str> {
    Some(match error_id {
        // Global / runtime errors
        0x010000 => text::VIRTUAL_PROTECT_TIP,
        0x020000 => text::CANNOT_REGISTER_OPCODE_TIP,
        0x030000 => text::CDMA_FIX_TIP,
        0x040000 => text::EXPORT_NOT_FOUND_TIP,
        0x050000 => text::SAVE_FILE_MISMATCH_TIP,
        0x060000 => text::FUNCTION_STORAGE_OVERFLOW_TIP,
        0x070000 => text::DUPLICATE_COPY_TIP,
        0x080000 => text::INVALID_BASS_VERSION_TIP,
        0x090000 => text::PLUGIN_VERSION_MISMATCH_TIP,
        0x0A0000 => text::UNSUPPORTED_GAME_VERSION_TIP,
        0x0B0000 => text::UNEXPECTED_OPCODE_TIP,
        0x0C0000 => text::END_OF_SCRIPT_TIP,
        0x0D0000 => text::OPCODE_OUT_OF_RANGE_TIP,
        0x0E0000 => text::OPCODE_NOT_FOUND_TIP,
        0x0F0000 => text::CLEO_CALL_REF_TIP,
        0x100000 => text::OPCODE_ARGS_TIP,
        0x110000 => text::OPCODE_ARGS_TIP,
        0x120000 => text::ARG_TYPE_TIP,
        0x130000 => text::OPCODE_RETURN_MISMATCH_TIP,
        0x140000 => text::STACK_MISMATCH_TIP,
        0x150000 | 0x160000 => text::TOO_MANY_ARGS_TIP,
        0x170000 => text::ARG_COUNT_MISMATCH_TIP,
        0x180000 => text::TOO_MANY_STRING_ARGS_TIP,
        0x190000 => text::ARG_TYPE_TIP,
        0x1E0000 | 0x200000 => text::POINTER_LOW_TIP,
        0x1F0000 => text::INVALID_PLAYER_ID_TIP,
        0x210000 => text::ENTITY_HANDLE_TIP,
        0x220000 => text::ENTITY_HANDLE_TIP,
        0x230000 => text::ENTITY_HANDLE_TIP,
        0x240000 => text::FILE_HANDLE_TIP,
        0x250000 => text::AUDIO_HANDLE_TIP,
        0x260000 => text::TYPE_ARG_TIP,
        0x270000 => text::OUTPUT_TYPE_TIP,
        0x280000 => text::INPUT_STRING_TIP,
        0x290000 => text::STRING_PTR_TIP,
        0x2A0000 => text::INVALID_INPUT_ARG_TIP,
        0x2B0000 | 0x310000 => text::STRING_SOURCE_TIP,
        0x2C0000 | 0x330000 => text::STRING_TARGET_TIP,
        0x2F0000 => text::FORMAT_TIP,
        0x300000 => text::FORBIDDEN_PATH_TIP,
        0x320000 => text::OUTPUT_STRING_TIP,
        0x340000 => text::DEBUG_INFINITE_LOOP_TIP,
        0x350000 => text::DEBUG_TIME_EXCEEDED_TIP,

        // Opcode-specific errors
        0x010050 | 0x010AA0 => text::CALL_STACK_TIP,
        0x010051 | 0x010AA1 => text::RETURN_NO_CALL_TIP,
        0x010A8C | 0x010A9D | 0x010A9E | 0x010AC8 | 0x010AD7 | 0x012301 | 0x012302 | 0x012400
        | 0x012402 | 0x012407 => text::SIZE_NEG_TIP,
        0x010A8D | 0x012401 => text::SIZE_READ_TIP,
        0x010A91 => text::DIVISION_ZERO_TIP,
        0x010A9B => text::FILE_HANDLE_TIP,
        0x010AA3 => text::LIBRARY_PTR_TIP,
        0x010AAE => text::AUDIO_HANDLE_TIP,
        0x010AB1 | 0x010AB2 => text::ARG_TYPE_TIP,
        0x010AB3 | 0x010AB4 => text::VARIABLE_INDEX_TIP,
        0x010AC7 => text::VARIABLE_EXPECTED_TIP,
        0x010AC9 => text::FREED_MEMORY_TIP,
        0x010AD4 => text::FORMAT_TIP,
        0x010B14 | 0x010B1B => text::MODULO_ZERO_TIP,
        0x010B1E => text::SIZE_SIGN_EXTEND_TIP,
        0x012000 => text::ARG_COUNT_QUERY_TIP,
        0x012002 => text::CONDITION_RESULT_TIP,
        0x012003 => text::TOO_MANY_2003_TIP,
        0x012080 | 0x012083 | 0x012084 => text::KEY_CODE_TIP,
        0x012081 | 0x022081 | 0x012082 | 0x022082 => text::KEY_RANGE_TIP,
        0x012085 | 0x022085 => text::ACTION_ARG_TIP,
        0x012408 => text::SCRIPT_PTR_TIP,
        0x012700..=0x012703 => text::BIT_INDEX_TIP,
        0x012705..=0x012707 => text::INSUFFICIENT_ARGS_TIP,
        0x020A8C | 0x020A9E | 0x022402 => text::SIZE_TOO_LARGE_TIP,
        0x020AB1 => text::MODULE_REF_TIP,
        0x020AB2 => text::RETURN_MISMATCH_TIP,
        0x020AD4 => text::TOO_MANY_FORMAT_TIP,
        0x030AB1 => text::MODULE_NOT_FOUND_TIP,
        0x040AB1 => text::ARG_TYPE_TIP,
        0x050AB1 => text::ARG_COUNT_MISMATCH_TIP,
        0x060AB1 => text::ARG_COUNT_RANGE_TIP,
        0x070AB1 => text::ARG_TYPE_TIP,
        0x080AB1 => text::RETURN_VARIABLE_TIP,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_by_error_code_alone() {
        assert!(tip(0x010A91).unwrap().contains("divisor"));
        assert!(tip(0x010AC8).unwrap().contains("positive size"));
        assert!(tip(0x010A9B).unwrap().contains("open_file"));
    }

    #[test]
    fn size_tips_follow_the_error_code() {
        assert!(tip(0x010B1E).unwrap().contains("1, 2, 3 or 4"));
        assert!(tip(0x012401).unwrap().contains("0 to 4"));
        assert!(tip(0x012402).unwrap().contains("positive"));
    }

    #[test]
    fn compat_errors_are_flagged_for_cs4() {
        for id in [
            0x010A9B, 0x010AA3, 0x010AAE, 0x010AC9, 0x012408, 0x020AD4, 0x130000, 0x170000,
            0x260000, 0x270000,
        ] {
            assert!(is_compat_error(id), "0x{id:08X} should be a compat error");
        }
        assert!(!is_compat_error(0x010A91));
        assert!(!is_compat_error(0x010A8D));
    }

    #[test]
    fn unknown_code_has_no_tip() {
        assert!(tip(0).is_none());
        assert!(tip(0xDEADBEEF).is_none());
    }

    #[test]
    fn covers_every_code_in_cleo_errors_h() {
        let codes = [
            0x00010000, 0x00020000, 0x00030000, 0x00040000, 0x00050000, 0x00060000, 0x00070000,
            0x00080000, 0x00090000, 0x000A0000, 0x000B0000, 0x000C0000, 0x000D0000, 0x000E0000,
            0x000F0000, 0x00100000, 0x00110000, 0x00120000, 0x00130000, 0x00140000, 0x00150000,
            0x00160000, 0x00170000, 0x00180000, 0x00190000, 0x001E0000, 0x001F0000, 0x00200000,
            0x00210000, 0x00220000, 0x00230000, 0x00240000, 0x00250000, 0x00260000, 0x00270000,
            0x00280000, 0x00290000, 0x002A0000, 0x002B0000, 0x002C0000, 0x002F0000, 0x00300000,
            0x00310000, 0x00320000, 0x00330000, 0x00340000, 0x00350000, 0x00010050, 0x00010051,
            0x00010A8C, 0x00020A8C, 0x00010A8D, 0x00010A91, 0x00010A9B, 0x00010A9D, 0x00010A9E,
            0x00020A9E, 0x00010AA0, 0x00010AA1, 0x00010AA3, 0x00010AAE, 0x00010AB1, 0x00020AB1,
            0x00030AB1, 0x00040AB1, 0x00050AB1, 0x00060AB1, 0x00070AB1, 0x00080AB1, 0x00010AB2,
            0x00020AB2, 0x00010AB3, 0x00010AB4, 0x00010AC7, 0x00010AC8, 0x00010AC9, 0x00010AD4,
            0x00020AD4, 0x00010AD7, 0x00010B14, 0x00010B1B, 0x00010B1E, 0x00012000, 0x00012002,
            0x00012003, 0x00012080, 0x00012081, 0x00022081, 0x00012082, 0x00022082, 0x00012083,
            0x00012084, 0x00012085, 0x00022085, 0x00012301, 0x00012302, 0x00012400, 0x00012401,
            0x00012402, 0x00022402, 0x00012407, 0x00012408, 0x00012700, 0x00012701, 0x00012702,
            0x00012703, 0x00012705, 0x00012706, 0x00012707,
        ];
        for id in codes {
            assert!(tip(id).is_some(), "no tip for 0x{id:08X}");
        }
    }
}
