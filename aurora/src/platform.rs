//! What a `no_std` program needs from the platform: memory, panics, and the
//! pieces of Rust's prebuilt ARMv5TE library that expect Linux.

use crate::{console, sys, wait_for, Keys};
use core::ffi::c_void;

struct Malloc;

unsafe impl core::alloc::GlobalAlloc for Malloc {
    unsafe fn alloc(&self, l: core::alloc::Layout) -> *mut u8 {
        unsafe {
            if l.align() <= 8 { sys::malloc(l.size()) as *mut u8 } else { sys::memalign(l.align(), l.size()) as *mut u8 }
        }
    }
    unsafe fn dealloc(&self, p: *mut u8, _: core::alloc::Layout) {
        unsafe { sys::free(p as *mut c_void) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: core::alloc::Layout, n: usize) -> *mut u8 {
        if l.align() <= 8 {
            return unsafe { sys::realloc(p as *mut c_void, n) as *mut u8 };
        }
        let q = unsafe { self.alloc(core::alloc::Layout::from_size_align_unchecked(n, l.align())) };
        if !q.is_null() {
            unsafe {
                core::ptr::copy_nonoverlapping(p, q, l.size().min(n));
                self.dealloc(p, l);
            }
        }
        q
    }
}

#[global_allocator]
static ALLOC: Malloc = Malloc;

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    console::write_fmt(format_args!("\nThe app stopped: {}\n", info.message()));
    if let Some(l) = info.location() {
        console::write_fmt(format_args!("at {}:{}\n", l.file(), l.line()));
    }
    console::write_fmt(format_args!("\nPress A to go back.\n"));
    wait_for(Keys::A);
    unsafe { sys::exit(1) }
}

// Rust's prebuilt library carries unwind tables and cleanup paths that name
// these. Panics abort, so nothing ever unwinds; defining them keeps GCC's
// unwinder (and the section symbols it needs) out of the app.
#[unsafe(no_mangle)]
extern "C" fn __aeabi_unwind_cpp_pr0() -> ! {
    unsafe { sys::exit(1) }
}
#[unsafe(no_mangle)]
extern "C" fn __aeabi_unwind_cpp_pr1() -> ! {
    unsafe { sys::exit(1) }
}
#[unsafe(no_mangle)]
extern "C" fn _Unwind_Resume() -> ! {
    unsafe { sys::exit(1) }
}

// ARMv5TE has no atomic instructions, so LLVM calls `__sync_*` helpers, which
// Rust's Linux library implements with the Linux kernel's. An app runs on one
// core with interrupts masked, so a plain read-modify-write is already atomic.
macro_rules! sync_ops {
    ($t:ty, $s:ty, $n:literal) => {
        const _: () = {
            #[unsafe(export_name = concat!("__sync_val_compare_and_swap_", $n))]
            unsafe extern "C" fn cas(p: *mut $t, old: $t, new: $t) -> $t {
                unsafe {
                    let v = p.read_volatile();
                    if v == old {
                        p.write_volatile(new);
                    }
                    v
                }
            }
            #[unsafe(export_name = concat!("__sync_lock_test_and_set_", $n))]
            unsafe extern "C" fn swap(p: *mut $t, new: $t) -> $t {
                unsafe {
                    let v = p.read_volatile();
                    p.write_volatile(new);
                    v
                }
            }
            sync_ops!(@rmw $t, $n, "add", |a: $t, b: $t| a.wrapping_add(b));
            sync_ops!(@rmw $t, $n, "sub", |a: $t, b: $t| a.wrapping_sub(b));
            sync_ops!(@rmw $t, $n, "and", |a: $t, b: $t| a & b);
            sync_ops!(@rmw $t, $n, "or", |a: $t, b: $t| a | b);
            sync_ops!(@rmw $t, $n, "xor", |a: $t, b: $t| a ^ b);
            sync_ops!(@rmw $t, $n, "nand", |a: $t, b: $t| !(a & b));
            sync_ops!(@rmw $t, $n, "umax", |a: $t, b: $t| a.max(b));
            sync_ops!(@rmw $t, $n, "umin", |a: $t, b: $t| a.min(b));
            sync_ops!(@rmw $t, $n, "max", |a: $t, b: $t| (a as $s).max(b as $s) as $t);
            sync_ops!(@rmw $t, $n, "min", |a: $t, b: $t| (a as $s).min(b as $s) as $t);
        };
    };
    (@rmw $t:ty, $n:literal, $op:literal, $f:expr) => {
        const _: () = {
            #[unsafe(export_name = concat!("__sync_fetch_and_", $op, "_", $n))]
            unsafe extern "C" fn rmw(p: *mut $t, v: $t) -> $t {
                unsafe {
                    let old = p.read_volatile();
                    p.write_volatile($f(old, v));
                    old
                }
            }
        };
    };
}

sync_ops!(u8, i8, "1");
sync_ops!(u16, i16, "2");
sync_ops!(u32, i32, "4");
sync_ops!(u64, i64, "8");

#[unsafe(no_mangle)]
extern "C" fn __sync_synchronize() {}
