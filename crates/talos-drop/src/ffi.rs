use std::ffi::{CStr, OsStr, c_char};
use std::path::Path;

use crate::{LaunchError, launch};

pub const TALOS_DROP_OK: i32 = 0;
pub const TALOS_DROP_ERR_NULL_POINTER: i32 = -1;
pub const TALOS_DROP_ERR_INVALID_UTF8: i32 = -2;
pub const TALOS_DROP_ERR_STARTER_NOT_FOUND: i32 = -3;
pub const TALOS_DROP_ERR_GAME_NOT_FOUND: i32 = -4;
pub const TALOS_DROP_ERR_PANIC: i32 = -5;

#[unsafe(no_mangle)]
#[allow(clippy::missing_safety_doc)]
pub unsafe extern "C" fn talos_drop_launch(
    starter_path: *const c_char,
    game_path: *const c_char,
    args: *const c_char,
    out_exit_code: *mut u32,
) -> i32 {
    let result = std::panic::catch_unwind(|| {
        if starter_path.is_null() || game_path.is_null() {
            return TALOS_DROP_ERR_NULL_POINTER;
        }

        let starter = match unsafe { CStr::from_ptr(starter_path) }.to_str() {
            Ok(s) => s,
            Err(_) => return TALOS_DROP_ERR_INVALID_UTF8,
        };
        let game = match unsafe { CStr::from_ptr(game_path) }.to_str() {
            Ok(s) => s,
            Err(_) => return TALOS_DROP_ERR_INVALID_UTF8,
        };
        let extra_args = if args.is_null() {
            None
        } else {
            match unsafe { CStr::from_ptr(args) }.to_str() {
                Ok(s) => Some(OsStr::new(s)),
                Err(_) => return TALOS_DROP_ERR_INVALID_UTF8,
            }
        };

        match launch(Path::new(starter), Path::new(game), extra_args) {
            Ok(code) => {
                if !out_exit_code.is_null() {
                    unsafe {
                        *out_exit_code = code;
                    }
                }
                TALOS_DROP_OK
            }
            Err(LaunchError::StarterNotFound(_)) => TALOS_DROP_ERR_STARTER_NOT_FOUND,
            Err(LaunchError::GameNotFound(_)) => TALOS_DROP_ERR_GAME_NOT_FOUND,
            Err(LaunchError::Win32 { code, .. }) => i32::try_from(code).unwrap_or(i32::MAX).max(1),
        }
    });

    result.unwrap_or(TALOS_DROP_ERR_PANIC)
}
