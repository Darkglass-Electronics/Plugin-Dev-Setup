# Gain plugin example using rust-lv2

This is an example gain plugin using rust-lv2.

It is the most simple possible plugin created with rust-lv2 that meets Anagram requirements:
 - has enable/bypass control
 - has parameter smoothing
 - uses mono IO (a dual-mono version would produce the same sound)
 - uses the libnickel licensing mechanism

TODO:

 - contains name abbreviation
 - contains block images

## Changes compared to stock rust-lv2 plugins

Most custom changes are added in the LV2 ttl meta-data.

TODO show example here

### Licensing

libnickel is a C library, see [LICENSING.md](../../LICENSING.md) for how the licensing mechanism works.
It needs to be called at specific points of the plugin life-cycle, which rust-lv2 does not expose,
so this example uses a small C wrapper around the descriptor created by rust-lv2:

 - `nickel-wrapper.c` adds the libnickel calls to `instantiate`, `run` and `extension_data`, and forwards everything else
 - `build.rs` builds the wrapper and links libnickel, only when building for Anagram (codenamed pablito)
 - `gain.rs` hands its descriptor to the wrapper, instead of using `lv2_descriptors!`

The wrapper needs to know which ports are audio outputs, as these are silenced when the plugin is not licensed.
Keep `AUDIO_OUTPUT_PORTS` in `gain.rs` in sync with the ttl:

```rust
const AUDIO_OUTPUT_PORTS: [u32; 1] = [1];
```

`libnickel.a` contains GCC 9 LTO objects, so it can only be linked by the GCC from "local.env" with `-flto`.
`build.rs` adds that argument, other linkers (lld, zig cc, ...) cannot read the archive.

Builds that are not for Anagram (no `-D_DARKGLASS_DEVICE_PABLITO` in `CFLAGS`) do not use libnickel or need a C compiler.
They still return a licensing interface from `extension_data`, which reports the licensing as unsupported.

The ttl side is the same as for C/C++ plugins:

```ttl
@prefix licns: <http://www.darkglass.com/lv2/ns/lv2ext/license#> .

<https://github.com/Darkglass-Electronics/Plugin-Dev-Setup#example-gain-rust>
    licns:uri <https://github.com/Darkglass-Electronics/Plugin-Dev-Setup#example-gain-rust> ;
    lv2:extensionData licns:interface ;
    lv2:optionalFeature licns:feature ;
```

This example uses `lv2:optionalFeature` so that builds without libnickel still load in regular LV2 hosts.

For a free plugin, build with the `freeware` feature (add `--features freeware` to the cargo command below)
and add `<urn:darkglass:pablito>` to the `licns:uri` list in the ttl, so the Anagram device key is accepted too.
Commercial plugins must not do either of these.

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
