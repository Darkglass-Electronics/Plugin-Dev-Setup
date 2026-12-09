// Build script for the libnickel licensing wrapper
// Copyright (C) 2026 Darkglass Electronics
// SPDX-License-Identifier: ISC

use std::env;
use std::path::PathBuf;

// true when the C compiler flags define _DARKGLASS_DEVICE_PABLITO (non-zero), as local.env does for Anagram.
// The flags are the ones cc resolves from CFLAGS and its target-specific variants, so this check and the
// compile below always agree.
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

    // cc picks up CC, AR and CFLAGS from the environment, which local.env sets for the device
    // (CFLAGS there has the staging include path and the pablito define)
    let mut build = cc::Build::new();
    build.file("nickel-wrapper.c");
    build.warnings(true);

    // licensing is only used when building for Anagram (codenamed pablito);
    // other builds need neither a C compiler nor the LV2 and libnickel headers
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

    // libnickel.a contains GCC 9 slim-LTO objects (GIMPLE only), so the final link
    // must be done by the matching GCC driver with LTO enabled
    println!("cargo:rustc-link-lib=nickel");
    println!("cargo:rustc-link-arg=-flto");
}
