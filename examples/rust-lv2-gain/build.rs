// Build script for the libnickel licensing wrapper
// Copyright (C) 2026 Darkglass Electronics
// SPDX-License-Identifier: ISC

use std::env;
use std::path::PathBuf;

// check if building for Anagram (codenamed pablito), local.env sets _DARKGLASS_DEVICE_PABLITO in CFLAGS
fn is_pablito_build(build: &cc::Build) -> bool {
    build.get_compiler().args().iter().any(|arg| {
        let arg = arg.to_string_lossy();
        match arg.strip_prefix("-D_DARKGLASS_DEVICE_PABLITO") {
            Some("") => true,
            Some(value) => value.starts_with('=') && value != "=0",
            None => false,
        }
    })
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=nickel-wrapper.c");
    println!("cargo:rerun-if-env-changed=STAGING_DIR");
    println!("cargo:rustc-check-cfg=cfg(darkglass_licensing)");

    // CC, AR and CFLAGS come from the environment, as set by local.env
    let mut build = cc::Build::new();
    build.file("nickel-wrapper.c");
    build.warnings(true);

    // use libnickel licensing mechanism only when building for Anagram
    if !is_pablito_build(&build) {
        if env::var_os("CARGO_FEATURE_FREEWARE").is_some() {
            println!(
                "cargo:warning=the freeware feature only has an effect when building for Anagram"
            );
        }
        return;
    }

    if env::var_os("CARGO_FEATURE_FREEWARE").is_some() {
        build.define("NICKEL_WRAPPER_FREEWARE", None);
    }

    build.compile("nickel_wrapper");

    // tells gain.rs to hand its descriptor to the wrapper
    println!("cargo:rustc-cfg=darkglass_licensing");

    if let Some(staging) = env::var_os("STAGING_DIR") {
        let mut libdir = PathBuf::from(staging);
        libdir.push("usr/lib");
        println!("cargo:rustc-link-search=native={}", libdir.display());
    }

    // libnickel.a contains GCC LTO objects, so it must be linked by GCC with -flto
    println!("cargo:rustc-link-lib=nickel");
    println!("cargo:rustc-link-arg=-flto");
}
