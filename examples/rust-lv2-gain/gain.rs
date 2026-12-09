// Example plugin for Anagram using rust
// Copyright (C) 2025 Filipe Coelho <falktx@darkglass.com>
// SPDX-License-Identifier: ISC

use lv2::prelude::*;

// --------------------------------------------------------------------------------------------------------------------
// definitions for this example plugin, matching the Darkglass Gain plugin

const MIN_GAIN_DB : f32 = -40.0;
const MAX_GAIN_DB : f32 = 20.0;

// --------------------------------------------------------------------------------------------------------------------
// dB to coefficient

fn db2coef(g: f32) -> f32
{
    if g > MIN_GAIN_DB {
        return 10_f32.powf(g * 0.05_f32)
    } else {
        return 0_f32
    };
}

// --------------------------------------------------------------------------------------------------------------------
// simple lowpass filtering for parameter smoothing

struct Filter {
    a0: f32,
    b1: f32,
    z1: f32,
    target: f32,
}

impl Filter {
    fn new(sample_rate: f64) -> Self {
        let frequency : f32 = 20.0 / sample_rate as f32;
        let b1 = (-2.0 * std::f32::consts::PI * frequency).exp();
        let a0 = 1.0 - b1;

        Self {
            a0: a0,
            b1: b1,
            z1: 0.0,
            target: db2coef(0_f32),
        }
    }

    fn next(&mut self) -> f32 {
        self.z1 = self.target * self.a0 + self.z1 * self.b1;
        return self.z1;
    }

    fn reset(&mut self) {
        self.z1 = 0.0;
    }
}

// --------------------------------------------------------------------------------------------------------------------
// Plugin implementation

#[derive(PortCollection)]
pub struct Ports {
    input: InputPort<Audio>,
    output: OutputPort<Audio>,
    enabled: InputPort<Control>,
    gain: InputPort<Control>,
    invert_polarity: InputPort<Control>,
}

#[uri("https://github.com/Darkglass-Electronics/Plugin-Dev-Setup#example-gain-rust")]
pub struct GainPlugin {
    smooth_gain: Filter,
}

impl Plugin for GainPlugin {
    type Ports = Ports;

    type InitFeatures = ();
    type AudioFeatures = ();

    fn new(plugin_info: &PluginInfo, _features: &mut ()) -> Option<Self> {
        Some(Self {
            smooth_gain: Filter::new(plugin_info.sample_rate()),
        })
    }

    fn activate(&mut self, _features: &mut ()) {
        self.smooth_gain.reset();
    }

    fn run(&mut self, ports: &mut Ports, _features: &mut (), _: u32) {
        // reuse bypass and gain parameter handling for this simple example
        // if enabled, set smooth gain as the coefficient from dB
        // if bypassed, set smooth gain to 0dB
        self.smooth_gain.target = if *ports.enabled > 0.5 {
            db2coef((*ports.gain).clamp(MIN_GAIN_DB, MAX_GAIN_DB))
        } else {
            db2coef(0_f32)
        };

        // polarity
        let polarity : f32 = if *ports.invert_polarity > 0.5 {
            -1.0
        } else {
            1.0
        };

        // apply gain and polarity
        for (in_frame, out_frame) in Iterator::zip(ports.input.iter(), ports.output.iter_mut()) {
            *out_frame = in_frame * self.smooth_gain.next() * polarity;
        }
    }
}

// --------------------------------------------------------------------------------------------------------------------
// LV2 descriptor, wrapped by C code for the libnickel licensing
//
// This is what `lv2_descriptors!(GainPlugin);` would expand to, minus the exported `lv2_descriptor` function.
// libnickel is a C library and has to be called around instantiate, run and extension_data,
// so when building for Anagram nickel-wrapper.c wraps the rust-lv2 descriptor with those calls.
// The exported `lv2_descriptor` symbol stays on the Rust side, as a cdylib only exports Rust symbols.
// build.rs sets `darkglass_licensing` when it builds the wrapper (CFLAGS has -D_DARKGLASS_DEVICE_PABLITO).

unsafe impl PluginInstanceDescriptor for GainPlugin {
    const DESCRIPTOR: LV2_Descriptor = LV2_Descriptor {
        URI: <Self as UriBound>::URI.as_ptr() as *const std::os::raw::c_char,
        instantiate: Some(PluginInstance::<Self>::instantiate),
        connect_port: Some(PluginInstance::<Self>::connect_port),
        activate: Some(PluginInstance::<Self>::activate),
        run: Some(PluginInstance::<Self>::run),
        deactivate: Some(PluginInstance::<Self>::deactivate),
        cleanup: Some(PluginInstance::<Self>::cleanup),
        #[cfg(darkglass_licensing)]
        extension_data: Some(PluginInstance::<Self>::extension_data),
        #[cfg(not(darkglass_licensing))]
        extension_data: Some(extension_data_without_licensing),
    };
}

// builds without libnickel still declare the licensing interface in the ttl,
// so return a callable stand-in for it, which also makes lv2lint and tiny-host happy

// mirrors LV2_License_Interface from dg-license.h
#[cfg(not(darkglass_licensing))]
#[repr(C)]
struct LicenseInterface {
    status: unsafe extern "C" fn(instance: *mut std::ffi::c_void) -> std::os::raw::c_int,
    licensee: unsafe extern "C" fn(instance: *mut std::ffi::c_void) -> *mut std::os::raw::c_char,
    free: unsafe extern "C" fn(instance: *mut std::ffi::c_void, licensee: *mut std::os::raw::c_char),
}

// LV2_LICENSE_ERR_UNSUPPORTED, this build has no licensing
#[cfg(not(darkglass_licensing))]
unsafe extern "C" fn license_status_unsupported(_instance: *mut std::ffi::c_void) -> std::os::raw::c_int {
    3
}

#[cfg(not(darkglass_licensing))]
unsafe extern "C" fn license_licensee_none(_instance: *mut std::ffi::c_void) -> *mut std::os::raw::c_char {
    std::ptr::null_mut()
}

#[cfg(not(darkglass_licensing))]
unsafe extern "C" fn license_free_nothing(_instance: *mut std::ffi::c_void, _licensee: *mut std::os::raw::c_char) {}

#[cfg(not(darkglass_licensing))]
static UNSUPPORTED_LICENSE_INTERFACE: LicenseInterface = LicenseInterface {
    status: license_status_unsupported,
    licensee: license_licensee_none,
    free: license_free_nothing,
};

#[cfg(not(darkglass_licensing))]
unsafe extern "C" fn extension_data_without_licensing(uri: *const std::os::raw::c_char) -> *const std::ffi::c_void {
    if !uri.is_null()
        && std::ffi::CStr::from_ptr(uri).to_bytes() == b"http://www.darkglass.com/lv2/ns/lv2ext/license#interface"
    {
        return &UNSUPPORTED_LICENSE_INTERFACE as *const LicenseInterface as *const std::ffi::c_void;
    }
    PluginInstance::<GainPlugin>::extension_data(uri)
}

#[cfg(not(darkglass_licensing))]
#[no_mangle]
pub unsafe extern "C" fn lv2_descriptor(index: u32) -> *const LV2_Descriptor {
    if index == 0 {
        &<GainPlugin as PluginInstanceDescriptor>::DESCRIPTOR
    } else {
        std::ptr::null()
    }
}

// port indexes of the audio outputs, must match the lv2:index of the audio output ports in the ttl
// (and the order of the fields in Ports), the licensing silences these when the plugin is not licensed
#[cfg(darkglass_licensing)]
const AUDIO_OUTPUT_PORTS: [u32; 1] = [1];

#[cfg(darkglass_licensing)]
extern "C" {
    // implemented in nickel-wrapper.c
    fn nickel_wrap_descriptor(
        inner: *const LV2_Descriptor,
        audio_output_ports: *const u32,
        num_audio_output_ports: u32,
    ) -> *const LV2_Descriptor;
}

// raw pointers are not Sync, the wrapped descriptor is immutable once created so sharing it is fine
#[cfg(darkglass_licensing)]
struct WrappedDescriptor(*const LV2_Descriptor);
#[cfg(darkglass_licensing)]
unsafe impl Send for WrappedDescriptor {}
#[cfg(darkglass_licensing)]
unsafe impl Sync for WrappedDescriptor {}

#[cfg(darkglass_licensing)]
#[no_mangle]
pub unsafe extern "C" fn lv2_descriptor(index: u32) -> *const LV2_Descriptor {
    static WRAPPED: std::sync::OnceLock<WrappedDescriptor> = std::sync::OnceLock::new();

    if index != 0 {
        return std::ptr::null();
    }

    WRAPPED
        .get_or_init(|| {
            WrappedDescriptor(nickel_wrap_descriptor(
                &<GainPlugin as PluginInstanceDescriptor>::DESCRIPTOR,
                AUDIO_OUTPUT_PORTS.as_ptr(),
                AUDIO_OUTPUT_PORTS.len() as u32,
            ))
        })
        .0
}
