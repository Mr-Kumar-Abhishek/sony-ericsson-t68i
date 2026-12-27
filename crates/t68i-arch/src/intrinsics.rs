//! Freestanding C memory intrinsics required when linking with `-nostdlib`.
#![allow(unknown_lints)]
#![allow(suspicious_runtime_symbol_definitions)]

/// Copy `n` bytes from `src` to non-overlapping `dest`.
///
/// # Safety
/// `dest` and `src` must be valid for `n`-byte reads/writes and must not overlap.
#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn memcpy(dest: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    let mut i = 0;
    while i < n {
        unsafe {
            *dest.add(i) = *src.add(i);
        }
        i += 1;
    }
    dest
}

/// Copy `n` bytes from `src` to `dest`, supporting overlapping regions.
///
/// # Safety
/// `dest` and `src` must be valid for `n`-byte reads and writes.
#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn memmove(dest: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    if (dest as usize) < (src as usize) {
        let mut i = 0;
        while i < n {
            unsafe {
                *dest.add(i) = *src.add(i);
            }
            i += 1;
        }
    } else if (dest as usize) > (src as usize) {
        let mut i = n;
        while i > 0 {
            i -= 1;
            unsafe {
                *dest.add(i) = *src.add(i);
            }
        }
    }
    dest
}

/// Fill `n` bytes starting at `s` with `c as u8`.
///
/// # Safety
/// `s` must be valid for `n`-byte writes.
#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn memset(s: *mut u8, c: i32, n: usize) -> *mut u8 {
    let byte = c as u8;
    let mut i = 0;
    while i < n {
        unsafe {
            *s.add(i) = byte;
        }
        i += 1;
    }
    s
}

/// Compare `n` bytes at `s1` and `s2`.
///
/// # Safety
/// `s1` and `s2` must be valid for `n`-byte reads.
#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn memcmp(s1: *const u8, s2: *const u8, n: usize) -> i32 {
    let mut i = 0;
    while i < n {
        let a = unsafe { *s1.add(i) };
        let b = unsafe { *s2.add(i) };
        if a != b {
            return (a as i32) - (b as i32);
        }
        i += 1;
    }
    0
}

/// Compare `n` bytes at `s1` and `s2` (BSD alias for `memcmp`).
///
/// # Safety
/// `s1` and `s2` must be valid for `n`-byte reads.
#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn bcmp(s1: *const u8, s2: *const u8, n: usize) -> i32 {
    unsafe { memcmp(s1, s2, n) }
}
