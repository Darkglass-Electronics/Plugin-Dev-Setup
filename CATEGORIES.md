# Audio Plugin Documentation for Darkglass Anagram

This document contains information on plugin categories implemented on the [Darkglass Anagram](https://www.darkglass.com/products/anagram/).  
Note that some of this information only applies to KosmOS 1.21 release and above.

The Anagram has the following plugin categories:

 - Amp & Cabs
 - Overdrive & Distortion
 - EQs, Filters & Dynamics
 - Modulation, Synth & Pitch
 - Delays & Reverbs
 - Loaders & Utilities

Inside these it also has the following sub-categories:

Amp & Cabs:
 - Amp
 - Cab

Overdrive & Distortion:
 - Distortion
 - Fuzz
 - Overdrive

EQs, Filters & Dynamics
 - Dynamic
 - EQ
 - Filter

Modulation, Synth & Pitch
 - Modulation
 - Pitch
 - Synth

Delays & Reverbs
 - Delay
 - Reverb

Loaders & Utilities
 - Loader
 - System (note: only for system plugins, not available for 3rd-party / marketplace plugins)
 - Utility

When defining these categories in your plugin, assuming `dg:` prefix for the Darkglass LV2 Properties extension, you can copy & paste from this list:

```
dg:AmpBlock
dg:CabBlock
dg:DelayBlock
dg:DistortionBlock
dg:DynamicBlock
dg:EQBlock
dg:FilterBlock
dg:FuzzBlock
dg:LoaderBlock
dg:ModulationBlock
dg:OverdriveBlock
dg:PitchBlock
dg:ReverbBlock
dg:SynthBlock
dg:UtilityBlock
```

We prefer that plugins use these categories directly when possible, rather than stock LV2 ones.

When one of the above is not provided, the Anagram will translate / convert the LV2 plugin category as such:

 - [lv2:AllpassPlugin](http://lv2plug.in/ns/lv2core#AllpassPlugin) -> Filter -> EQs, Filters & Dynamics
 - [lv2:AmplifierPlugin](http://lv2plug.in/ns/lv2core#AmplifierPlugin) -> Amp -> Amp & Cabs
 - [lv2:AnalyserPlugin](http://lv2plug.in/ns/lv2core#AnalyserPlugin) -> Utility -> Loaders & Utilities
 - [lv2:BandpassPlugin](http://lv2plug.in/ns/lv2core#BandpassPlugin) -> Filter -> EQs, Filters & Dynamics
 - [lv2:ChorusPlugin](http://lv2plug.in/ns/lv2core#ChorusPlugin) -> Modulation -> Modulation, Synth & Pitch
 - [lv2:CombPlugin](http://lv2plug.in/ns/lv2core#CombPlugin) -> Filter -> EQs, Filters & Dynamics
 - [lv2:CompressorPlugin](http://lv2plug.in/ns/lv2core#CompressorPlugin) -> Dynamic -> EQs, Filters & Dynamics
 - [lv2:DelayPlugin](http://lv2plug.in/ns/lv2core#DelayPlugin) -> Delay -> Delays & Reverbs
 - [lv2:DistortionPlugin](http://lv2plug.in/ns/lv2core#DistortionPlugin) -> Overdrive & Distortion
 - [lv2:DynamicsPlugin](http://lv2plug.in/ns/lv2core#DynamicsPlugin) -> Dynamic -> EQs, Filters & Dynamics
 - [lv2:EQPlugin](http://lv2plug.in/ns/lv2core#EQPlugin) -> EQ -> EQs, Filters & Dynamics
 - [lv2:EnvelopePlugin](http://lv2plug.in/ns/lv2core#EnvelopePlugin) -> EQs, Filters & Dynamics
 - [lv2:ExpanderPlugin](http://lv2plug.in/ns/lv2core#ExpanderPlugin) -> Dynamics -> EQs, Filters & Dynamics
 - [lv2:FilterPlugin](http://lv2plug.in/ns/lv2core#FilterPlugin) -> Filter -> EQs, Filters & Dynamics
 - [lv2:FlangerPlugin](http://lv2plug.in/ns/lv2core#FlangerPlugin) -> Modulation -> Modulation, Synth & Pitch
 - [lv2:GatePlugin](http://lv2plug.in/ns/lv2core#GatePlugin) -> Dynamics -> EQs, Filters & Dynamics
 - [lv2:HighpassPlugin](http://lv2plug.in/ns/lv2core#HighpassPlugin) -> Filter -> EQs, Filters & Dynamics
 - [lv2:LimiterPlugin](http://lv2plug.in/ns/lv2core#LimiterPlugin) -> Dynamic -> EQs, Filters & Dynamics
 - [lv2:LowpassPlugin](http://lv2plug.in/ns/lv2core#LowpassPlugin) -> Filter -> EQs, Filters & Dynamics
 - [lv2:MixerPlugin](http://lv2plug.in/ns/lv2core#MixerPlugin) -> Utility -> Loaders & Utilities
 - [lv2:ModulatorPlugin](http://lv2plug.in/ns/lv2core#ModulatorPlugin) -> Modulation -> Modulation, Synth & Pitch
 - [lv2:MultiEQPlugin](http://lv2plug.in/ns/lv2core#MultiEQPlugin) -> EQ -> EQs, Filters & Dynamics
 - [lv2:ParaEQPlugin](http://lv2plug.in/ns/lv2core#ParaEQPlugin) -> EQ -> EQs, Filters & Dynamics
 - [lv2:PhaserPlugin](http://lv2plug.in/ns/lv2core#PhaserPlugin) -> Modulation -> Modulation, Synth & Pitch
 - [lv2:PitchPlugin](http://lv2plug.in/ns/lv2core#PitchPlugin) -> Pitch -> Modulation, Synth & Pitch
 - [lv2:ReverbPlugin](http://lv2plug.in/ns/lv2core#ReverbPlugin) -> Reverb -> Delays & Reverbs
 - [lv2:SimulatorPlugin](http://lv2plug.in/ns/lv2core#SimulatorPlugin) -> Amp & Cabs
 - [lv2:SpectralPlugin](http://lv2plug.in/ns/lv2core#SpectralPlugin) -> Modulation, Synth & Pitch
 - [lv2:UtilityPlugin](http://lv2plug.in/ns/lv2core#UtilityPlugin) -> Utility -> Loaders & Utilities
 - [lv2:WaveshaperPlugin](http://lv2plug.in/ns/lv2core#WaveshaperPlugin) -> Overdrive & Distortion

Everything else will appear under Loaders & Utilities.

## Instrument filter

Besides the block category, a plugin can also say whether it is better suited for guitar or for bass. Declare this on the plugin with `dg:betterSuitedFor`, using one of these values:

- `dg:guitar`: better suited for guitar
- `dg:bass`: better suited for bass

Only one value is allowed. If `dg:betterSuitedFor` is not set, the plugin is considered suited for all instruments.

```turtle
@prefix dg:    <http://www.darkglass.com/lv2/ns#> .
@prefix lv2:   <http://lv2plug.in/ns/lv2core#> .

<https://example.com/plugins/my-bass-amp>
    a lv2:Plugin, dg:AmpBlock ;
    dg:betterSuitedFor dg:bass ;
```
