//! C ABI for `wasm32-unknown-unknown`.
//!
//! The browser loads the `.wasm` directly (no wasm-bindgen): it allocates an
//! input buffer with `fip1_paper_alloc`, copies the certificate bytes in,
//! calls `fip1_paper_render`, copies the PNG out, and releases both buffers
//! with `fip1_paper_free`.

use std::slice;

use crate::{render_png, Lang};

/// Allocate `len` zeroed bytes owned by the module. Returns null on failure.
#[no_mangle]
pub extern "C" fn fip1_paper_alloc(len: usize) -> *mut u8 {
    let mut buf = vec![0u8; len].into_boxed_slice();
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Release a buffer obtained from `fip1_paper_alloc` (or returned by
/// `fip1_paper_render`). `len` must be the exact length used at allocation.
#[no_mangle]
pub extern "C" fn fip1_paper_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    unsafe {
        drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)));
    }
}

/// Render a certificate to PNG.
///
/// `lang`: 0 = mixed, 1 = en, 2 = zh.
/// On success writes the PNG length to `out_len` and returns a buffer of that
/// length (release with `fip1_paper_free`). Returns null on any error.
#[no_mangle]
pub extern "C" fn fip1_paper_render(
    cert: *const u8,
    cert_len: usize,
    lang: u32,
    out_len: *mut usize,
) -> *mut u8 {
    if cert.is_null() || out_len.is_null() {
        return std::ptr::null_mut();
    }
    let Some(lang) = Lang::from_abi(lang) else {
        return std::ptr::null_mut();
    };
    let raw = unsafe { slice::from_raw_parts(cert, cert_len) };
    match render_png(raw, lang) {
        Ok(png) => {
            let boxed = png.into_boxed_slice();
            let len = boxed.len();
            unsafe { *out_len = len };
            Box::into_raw(boxed) as *mut u8
        }
        Err(_) => std::ptr::null_mut(),
    }
}
