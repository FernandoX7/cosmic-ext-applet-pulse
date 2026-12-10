// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Pulse — Hardware telemetry and sensor monitor for the COSMIC™ desktop.

mod alerts;
mod applet;
mod bridge;
mod format;
mod icons;
mod localize;
mod model;
mod popup;
mod sandbox;
mod top_bar;
mod views;
mod visuals;
mod widgets;

/// Tunes glibc heap arena count before worker threads spawn to prevent multi-arena
/// RSS bloat across Tokio, Wayland, and poller threads.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn configure_glibc_allocator() {
    use std::os::raw::c_int;

    /// `M_ARENA_MAX` from Linux glibc `<malloc.h>`.
    const M_ARENA_MAX: c_int = -8;
    /// Cap glibc arenas to 2 so idle RSS stays minimal without contention.
    const ARENA_CAP: c_int = 2;

    unsafe extern "C" {
        fn mallopt(param: c_int, value: c_int) -> c_int;
    }

    // SAFETY: Called once at the very top of `main` while single-threaded before
    // any background threads or async runtimes exist.
    unsafe {
        let _ = mallopt(M_ARENA_MAX, ARENA_CAP);
    }
}

/// Returns free glibc heap pages to the OS after closing transient UI surfaces
/// (e.g. popover destruction).
///
/// Note: `libcosmic@3479b2fd` defines `src/malloc.rs` as `pub(crate) mod malloc`,
/// so external applets invoke glibc `malloc_trim(0)` directly.
pub(crate) fn trim_heap() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        unsafe extern "C" {
            fn malloc_trim(pad: usize) -> std::os::raw::c_int;
        }
        // SAFETY: `malloc_trim(0)` is a thread-safe GNU libc heap maintenance call.
        unsafe {
            let _ = malloc_trim(0);
        }
    }
}

/// Entrypoint for `cosmic-ext-applet-pulse`.
///
/// Workaround: `libcosmic@3479b2fd`'s `cosmic::applet::run` calls `iced::daemon`
/// without `.executor::<App::Executor>()`, ignoring `App::Executor` and spawning a
/// multi-threaded Tokio runtime sized to host logical cores (24+ workers on modern
/// laptops). Defaulting `TOKIO_WORKER_THREADS` here while single-threaded caps idle
/// threads and RSS while preserving explicit user overrides.
fn main() -> cosmic::iced::Result {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    configure_glibc_allocator();

    if std::env::var_os("TOKIO_WORKER_THREADS").is_none() {
        // SAFETY: Called at the very start of `main` before any threads or
        // async runtimes have been spawned.
        unsafe {
            std::env::set_var("TOKIO_WORKER_THREADS", "1");
        }
    }

    localize::localize();

    cosmic::applet::run::<applet::PulseApplet>(())
}
