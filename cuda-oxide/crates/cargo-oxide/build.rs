/*
 * SPDX-FileCopyrightText: Copyright (c) 2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
 * SPDX-License-Identifier: Apache-2.0
 */

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        // The unoptimized clap parser nearly fills MSVC's 1 MiB main stack
        // on its own. Reserve space for its callers and Windows startup.
        println!("cargo::rustc-link-arg-bin=cargo-oxide=/STACK:4194304");
    }
}
