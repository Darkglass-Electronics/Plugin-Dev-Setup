/*
 * libnickel licensing wrapper for LV2 plugins written in Rust
 * Copyright (C) 2026 Darkglass Electronics
 * SPDX-License-Identifier: ISC
 *
 * The Rust side (rust-lv2) builds a normal LV2_Descriptor. This file wraps that descriptor,
 * adding the libnickel calls that Anagram licensing needs around instantiate, run and extension_data.
 * It is plugin-agnostic, the only plugin specific information is which ports are audio outputs.
 *
 * build.rs only compiles this file when building for Anagram (CFLAGS has -D_DARKGLASS_DEVICE_PABLITO,
 * as set by local.env), other builds use the Rust descriptor directly.
 * The wrapper state is global, so it wraps a single plugin per binary.
 */

#include <lv2/core/lv2.h>
#include <libnickel.h>

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#define NICKEL_WRAPPER_MAX_OUTPUTS 8

typedef struct {
    LV2_Handle inner;
    float* outputs[NICKEL_WRAPPER_MAX_OUTPUTS];
    // counter for the licensing mechanism
    uint32_t runFrameCount;
} NickelWrapper;

// the plugin descriptor given by the Rust side, and the one we hand out to the host
static const LV2_Descriptor* sInner;
static LV2_Descriptor sOuter;

// port indexes of the audio outputs, to silence them when the license requires so
static uint32_t sOutputPorts[NICKEL_WRAPPER_MAX_OUTPUTS];
static uint32_t sNumOutputPorts;

static LV2_Handle wrap_instantiate(const LV2_Descriptor* descriptor,
                                   double sampleRate,
                                   const char* bundlePath,
                                   const LV2_Feature* const* features)
{
    (void)descriptor;

    // check for the license of this plugin
    if (! nickel_init(sampleRate, features, sInner->URI))
    {
       #ifdef NICKEL_WRAPPER_FREEWARE
        // if no license (or unsupported host), try the Anagram (codenamed pablito) device key too
        // since this is a free plugin, so we want to accept the device key
        // NOTE for commercial plugins make sure this is not enabled!
        nickel_init(sampleRate, features, "urn:darkglass:pablito");
       #endif
    }

    NickelWrapper* wrapper = calloc(1, sizeof(NickelWrapper));
    if (wrapper == NULL)
        return NULL;

    // the wrapped plugin must see its own descriptor, as it reads the URI from there
    wrapper->inner = sInner->instantiate(sInner, sampleRate, bundlePath, features);
    if (wrapper->inner == NULL)
    {
        free(wrapper);
        return NULL;
    }

    return wrapper;
}

static void wrap_connect_port(LV2_Handle handle, uint32_t port, void* data)
{
    NickelWrapper* wrapper = handle;

    for (uint32_t i = 0; i < sNumOutputPorts; ++i)
    {
        if (sOutputPorts[i] == port)
        {
            wrapper->outputs[i] = data;
            break;
        }
    }

    sInner->connect_port(wrapper->inner, port, data);
}

static void wrap_activate(LV2_Handle handle)
{
    NickelWrapper* wrapper = handle;

    if (sInner->activate != NULL)
        sInner->activate(wrapper->inner);
}

static void wrap_run(LV2_Handle handle, uint32_t numSamples)
{
    NickelWrapper* wrapper = handle;

    wrapper->runFrameCount = nickel_license_run_begin(wrapper->runFrameCount, numSamples);

    sInner->run(wrapper->inner, numSamples);

    for (uint32_t i = 0; i < sNumOutputPorts; ++i)
    {
        if (wrapper->outputs[i] != NULL)
            nickel_license_run_silence(wrapper->runFrameCount, wrapper->outputs[i], numSamples, i);
    }
}

static void wrap_deactivate(LV2_Handle handle)
{
    NickelWrapper* wrapper = handle;

    if (sInner->deactivate != NULL)
        sInner->deactivate(wrapper->inner);
}

static void wrap_cleanup(LV2_Handle handle)
{
    NickelWrapper* wrapper = handle;

    sInner->cleanup(wrapper->inner);
    free(wrapper);
}

static const void* wrap_extension_data(const char* uri)
{
    // the wrapped plugin gets to answer first
    if (sInner->extension_data != NULL)
    {
        const void* const data = sInner->extension_data(uri);
        if (data != NULL)
            return data;
    }

    // NOTE this must be the last thing that extension_data asks
    return nickel_license_interface(uri);
}

// called once from the Rust side, returns the descriptor to give to the host (or NULL on bad input)
const LV2_Descriptor* nickel_wrap_descriptor(const LV2_Descriptor* inner,
                                             const uint32_t* audioOutputPorts,
                                             uint32_t numAudioOutputPorts);

const LV2_Descriptor* nickel_wrap_descriptor(const LV2_Descriptor* inner,
                                             const uint32_t* audioOutputPorts,
                                             uint32_t numAudioOutputPorts)
{
    if (inner == NULL || inner->instantiate == NULL || inner->connect_port == NULL
        || inner->run == NULL || inner->cleanup == NULL)
    {
        fprintf(stderr, "nickel-wrapper: incomplete plugin descriptor\n");
        return NULL;
    }
    if (numAudioOutputPorts > NICKEL_WRAPPER_MAX_OUTPUTS)
    {
        fprintf(stderr, "nickel-wrapper: %u audio outputs, at most %d are supported\n",
                numAudioOutputPorts, NICKEL_WRAPPER_MAX_OUTPUTS);
        return NULL;
    }
    if (numAudioOutputPorts != 0 && audioOutputPorts == NULL)
    {
        fprintf(stderr, "nickel-wrapper: missing audio output port list\n");
        return NULL;
    }

    sInner = inner;
    sNumOutputPorts = numAudioOutputPorts;
    for (uint32_t i = 0; i < numAudioOutputPorts; ++i)
        sOutputPorts[i] = audioOutputPorts[i];

    sOuter.URI = inner->URI;
    sOuter.instantiate = wrap_instantiate;
    sOuter.connect_port = wrap_connect_port;
    sOuter.activate = wrap_activate;
    sOuter.run = wrap_run;
    sOuter.deactivate = wrap_deactivate;
    sOuter.cleanup = wrap_cleanup;
    sOuter.extension_data = wrap_extension_data;
    return &sOuter;
}
