# Gain plugin example using rust-lv2

This is an example gain plugin using rust-lv2.

It is the most simple possible plugin created with rust-lv2 that meets Anagram requirements:
 - has enable/bypass control
 - has parameter smoothing
 - uses mono IO (a dual-mono version would produce the same sound)
 - uses the libnickel licensing mechanism, see [Licensing (libnickel)](#licensing-libnickel) below

TODO:

 - contains name abbreviation
 - contains block images

## Changes compared to stock rust-lv2 plugins

Most custom changes are in the LV2 ttl meta-data.

TODO show example here

The licensing support adds, on top of a stock rust-lv2 plugin:

 - `nickel-wrapper.c`, a small generic C file that wraps the LV2 descriptor with the libnickel calls
 - `build.rs`, which builds that file and links libnickel when building for Anagram
 - `gain.rs` hands the rust-lv2 descriptor to the wrapper, instead of using `lv2_descriptors!`
 - the `licns:` entries in the ttl, see [LICENSING.md](../../LICENSING.md)

## Licensing (libnickel)

libnickel is a C library (`libnickel.h` + `libnickel.a`, installed in `$STAGING_DIR/usr/include` and `$STAGING_DIR/usr/lib`).
See [LICENSING.md](../../LICENSING.md) for what the licensing mechanism does and for the ttl side.

There are two obstacles to using it from Rust directly:

 - `libnickel.a` contains GCC 9 "slim" LTO objects (GIMPLE only, no machine code).
   It can only be linked by the matching GCC with LTO enabled (`-flto`), other linkers (lld, zig cc, ...) cannot read it.
   The linker set by `local.env` (`${CC}`) is the right one, `build.rs` adds the `-flto` argument.
 - libnickel needs to be called at specific points of the plugin life-cycle, which rust-lv2 does not expose.

So the licensing is done by `nickel-wrapper.c`, which wraps the descriptor created by rust-lv2:

 - `instantiate` calls `nickel_init` (with the plugin URI) first, then the Rust `instantiate`
 - `run` calls `nickel_license_run_begin` before the Rust `run`, then `nickel_license_run_silence` for each audio output
 - `extension_data` asks the Rust plugin first, then `nickel_license_interface`, as that must be the last thing asked
 - `connect_port`, `activate`, `deactivate` and `cleanup` are just forwarded

`gain.rs` implements `PluginInstanceDescriptor` by hand (this is what `lv2_descriptors!` does for you) and calls `nickel_wrap_descriptor` once, with the audio output port indexes.
`lv2_descriptor` itself is still exported from Rust, as a `cdylib` only exports Rust symbols.
Keep `AUDIO_OUTPUT_PORTS` in `gain.rs` in sync with the audio output ports in the ttl.

`build.rs` only builds the wrapper and links libnickel when `CFLAGS` has `-D_DARKGLASS_DEVICE_PABLITO`, which is what `local.env` provides
(it uses `CC`, `AR` and `CFLAGS` from the environment, so the staging headers and libraries are found).
Other builds need no C compiler: they use the Rust descriptor directly, with no licensing,
and return a stand-in for the licensing interface from `extension_data` whose `status()` reports `LV2_LICENSE_ERR_UNSUPPORTED` (so lv2lint and tiny-host are happy).
The ttl declares `licns:feature` as optional so these builds still load in regular LV2 hosts;
a device-only commercial plugin can use `lv2:requiredFeature` as shown in [LICENSING.md](../../LICENSING.md).

### Commercial plugins

The build command in [Building and deploy](#building-and-deploy) is the commercial one.
Only a license for the plugin URI is accepted.

### Freeware plugins

Build with the `freeware` feature, which makes the wrapper also accept the Anagram device key:

```sh
~/.cargo/bin/cargo build --release --features freeware ... # same remaining arguments as below
```

and uncomment the `licns:uri <urn:darkglass:pablito>` line in `DarkglassExampleGainRust.ttl`.
Commercial plugins must not do either of these.

### What we observed

These are observations from testing on an Anagram (Dec 2026), not a specification:

 - without a license file the license status reads UNKNOWN (1), not UNLICENSED (2), also on the device
 - the plugin then runs in demo mode, with periodic silence:
   the first silent block starts around frame 1,802,752 (~37.6 s at 48 kHz) and it repeats roughly every 43.7 s
 - a build that accepts `urn:darkglass:pablito` plays clean, and the "trial" label is removed

Off the device the device key is not available, so the freeware build also runs in demo mode there.
Test renders made outside the Anagram should therefore use a build without libnickel (no `-D_DARKGLASS_DEVICE_PABLITO`).

The build above was checked in an arm64 `gcc:9.4` container (GCC 9.4, glibc 2.28) with `libnickel-gcc9.a` 1.0.1d:
only `lv2_descriptor` is exported, the newest glibc symbol needed is 2.28,
and an unlicensed instance processing 512-frame blocks at 48 kHz went silent first at frame 1,803,264.
Asked through the licensing interface, `status()` returned UNKNOWN (1) there too, whether the host passed no license feature,
a feature without a license file, or an invalid license, and the same for both builds.
`status()` gave the same answer for any instance handle, so the host getting the wrapper's handle instead of the Rust plugin's does not matter.

### If the linker cannot LTO-link the archive

If your toolchain does not manage to link the archive through cargo, build the crate as a static library
and do the final link with `${CC}` yourself (`build.rs` already puts the wrapper inside the static library):

```sh
# same environment and --target/--config arguments as in "Building and deploy"
~/.cargo/bin/cargo rustc --release --crate-type staticlib ...

# exports.map contains: { global: lv2_descriptor; local: *; };
${CC} -shared -fPIC -flto ${CFLAGS} \
    -o DarkglassExampleGainRust.lv2/librust_lv2_gain.so \
    target/aarch64-unknown-linux-gnu/release/librust_lv2_gain.a \
    ${STAGING_DIR}/usr/lib/libnickel.a \
    -Wl,--undefined=lv2_descriptor -Wl,--gc-sections -Wl,--version-script=exports.map \
    --sysroot=${STAGING_DIR} -lpthread -ldl -lm
```

`--undefined=lv2_descriptor` makes the linker take the descriptor out of the static library, as nothing else refers to it.

## Building and deploy

Note: this step assumes you either are using the docker shell or have imported the build environment through "local.env".

```sh
# change to this directory
cd /path/to/rust-lv2-gain/

# build the project
~/.cargo/bin/cargo build \
    --release \
    --target aarch64-unknown-linux-gnu \
    --config "target.aarch64-unknown-linux-gnu.rustflags=['-Ctarget-cpu=cortex-a76','-Ctarget-feature=+neon','-Clink-args=--sysroot=${STAGING_DIR}']" \
    --config "target.aarch64-unknown-linux-gnu.linker='${CC}'"

# copy over lv2 bundles into Anagram
scp -O -r *.lv2 root@192.168.51.1:/root/.lv2/

# restart Anagram system services that use plugins
ssh root@192.168.51.1 "systemctl restart jack2 lvgl-app"
```
