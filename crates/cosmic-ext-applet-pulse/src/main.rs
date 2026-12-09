// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Pulse — Hardware telemetry and sensor monitor for the COSMIC™ desktop.

mod applet;

/// Entrypoint for `cosmic-ext-applet-pulse`.
///
/// Workaround: `libcosmic`'s applet runner ignores custom `App::Executor`
/// implementations and builds a default multi-threaded Tokio runtime sized to
/// logical CPU cores. Defaulting `TOKIO_WORKER_THREADS=1` before starting
/// `cosmic::applet::run` caps idle threads and RSS while keeping user
/// overrides intact.
fn main() -> cosmic::iced::Result {
    if std::env::var_os("TOKIO_WORKER_THREADS").is_none() {
        // SAFETY: Called at the very start of `main` before any threads or
        // async runtimes have been spawned.
        unsafe {
            std::env::set_var("TOKIO_WORKER_THREADS", "1");
        }
    }

    cosmic::applet::run::<applet::PulseApplet>(())
}
