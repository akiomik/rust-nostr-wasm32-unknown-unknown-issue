use std::{ffi::CString, os::raw::c_char};

use nostr::prelude::*;

// Ok
// #[unsafe(no_mangle)]
// pub extern "C" fn _start() -> *mut c_char {
//     let s = CString::new("Restricted").unwrap();
//     s.into_raw()
// }

// Error
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> *mut c_char {
    let s = CString::new(MachineReadablePrefix::Restricted.as_str()).unwrap();
    s.into_raw()
}
