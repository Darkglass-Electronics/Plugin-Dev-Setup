# Validating plugins for Anagram

This document contains information on validation audio plugins for Anagram.

The starting point for this validation is the [lv2-anagram-validate](lv2-validation/lv2-anagram-validate) script.

Here we list every message the script can print, what triggers it and what it means.

NOTE: This document is a WORK IN PROGRESS. Your feedback is very welcome, please let us know if something in this document needs more explanation!

## Running the script

From this repository:

```sh
./lv2-validation/lv2-anagram-validate [/path/to/bundle.lv2 ...] [--no-pedantic] [--no-warnings] [--verbose]
```

On an Anagram where the script is installed and you have device access:

```sh
lv2-anagram-validate [/path/to/bundle.lv2 ...] [--no-pedantic] [--no-warnings] [--verbose]
```

If you don't give any bundle paths, the script validates every LV2 plugin in `$LV2_PATH`.

## General warnings

#### tiny-host not installed, skipped binary validation on all plugins

[tiny-host](lv2-validation/tiny-host) was not found in `$PATH`, which is required for running plugin-binary related tests.  
It is provided on Anagram by default since version 1.21.

If this tool is missing then every error in [Binary validation](#binary-validation) will be skipped.

You can build it from [lv2-validation/tiny-host](lv2-validation/tiny-host) and put it in `$PATH` to enable these tests.

## Errors

### Binary validation

These come from loading and running the plugin in `tiny-host`.

`tiny-host` will load/instantiate the plugin, connect ports, activate and run for 1 cycle, then deactivate and cleanup the plugin instance.

If the plugin and host have the same architecture and `valgrind` is available, then `valgrind` is used to run the test.

#### valgrind detected memory issues while running plugin in tiny-host

The valgrind tool found invalid memory access, use of uninitialised values, or a definite/indirect memory leak.
The details are in the valgrind output printed below the message.

#### tiny-host was killed by signal <N>

`tiny-host` exited because of a signal (for example 11: segmentation fault, or 6: abort) while loading or running the plugin.

Usually a crash in the plugin's code.

#### tiny-host failed to run (exit code <N>)

`tiny-host` did not start or stopped early, so the plugin was not validated.
The reason is in the output printed below the message.

#### Missing required feature: <feature uri>

The plugin's TTL lists `lv2:requiredFeature` for a feature `tiny-host` does not provide, so the plugin was not instantiated.  
See [LV2-FEATURES.md#host-features](LV2-FEATURES.md#host-features) for the features Anagram provides.

If you see this error please report it to us, so we can extend tiny-host to support more features.

#### Failed to instantiate plugin

The plugin's `instantiate` function returned NULL, or the binary could not be loaded (missing symbols, wrong architecture, missing shared libraries).

#### Declared extension: <license interface uri> [followed by] In ttl but binary does NOT provide it (mismatch!) [or] Binary provides it but ttl does NOT declare it (mismatch!)

The TTL's `lv2:extensionData` for the licensing interface does not match what the binary returns from `extension_data`.

tiny-host checks for both Darkglass (libnickel) and old MOD (libmodla) license interfaces.

If the plugin binary provides one but the TTL data does not, or vice-versa, a warning is generated here.

### TTL syntax

#### TTL syntax errors [followed by] lv2_validate output

`lv2_validate` printed errors while checking the bundle's `.ttl` files.

This covers TTL syntax errors as well as undefined properties, wrong value types, wrong number of values and other spec violations.

### Plugin metadata

#### plugin uri is missing or invalid

The TTL manifest gave an empty URI for the plugin, this shouldn't happen under normal circunstances.

#### plugin uri is local, and thus not suitable for redistribution

The plugin URI uses `file:` protocol, which happens when the TTL uses a relative URI such as `<>` or `<simple-string>` for the plugin subject.

Use an absolute URI (for example `urn:mynamespace:myproject` or `https:mydomain.tld/myproject`).

Note that LV2 uses URIs rather than URLs.
The plugin URI does not need to resolve to an online URL, the URI is just a resource identifier.

#### plugin name is missing

The plugin has no `doap:name`, which is required.

#### plugin binary is missing

The plugin has no `lv2:binary`, which is required.

#### Invalid category: <name>

The plugin has an `rdf:type` of `dg:<name>Block` where `<name>` is not one of the Anagram categories.

See [CATEGORIES.md](CATEGORIES.md) for the valid list.

#### Failed to find categories

Retrieving the plugin's `rdf:type` for the category is throwing an error, this shouldn't happen under normal circunstances.

#### plugin abbreviation is missing

The plugin has no `dg:abbreviation`, which is required.

See [REQUIREMENTS.md#plugin-meta-data](REQUIREMENTS.md#plugin-meta-data).

Possibly also see the framework examples for how to set it: [DPF](examples/dpf-gain-cmake/README.md#anagram-specific-properties), [JUCE](examples/juce-gain-cmake/README.md#provide-name-abbreviation).

#### plugin is missing block images

The plugin has neither `dg:blockImageOn` nor `dg:blockImageOff`, both are required.

See [REQUIREMENTS.md#plugin-meta-data](REQUIREMENTS.md#plugin-meta-data) and [BLOCK-IMAGES.md](BLOCK-IMAGES.md).

#### plugin is missing blockImageOn

The plugin defines `dg:blockImageOff` but not `dg:blockImageOn`, both are required.

#### plugin is missing blockImageOff

The plugin defines `dg:blockImageOn` but not `dg:blockImageOff`, both are required.

See [REQUIREMENTS.md#plugin-meta-data](REQUIREMENTS.md#plugin-meta-data) and [BLOCK-IMAGES.md](BLOCK-IMAGES.md).

### Licensing

#### licensed plugin is missing licensing interface

The plugin uses licensing through feature (as `lv2:requiredFeature` or `lv2:optionalFeature`) but has no `lv2:extensionData` for the interface.
Both are required, one cannot be used without the other.

See [LICENSING.md](LICENSING.md).

#### licensed plugin is missing licensing features

The plugin uses licensing through interface `lv2:extensionData` but does has no required or optional feature set.
Both are required, one cannot be used without the other.

See [LICENSING.md](LICENSING.md).

#### Using old MOD license extensions, please update to use libnickel from Darkglass

The plugin is built using MOD Audio's "libmodla", which we are in the process of phasing out in favour of our own "libnickel".
We kept the API as close as possible to the original, so the update should be quick.

If you are using DPF or JUCE for your plugin, simply update to the latest version of these frameworks and rebuild.

See [LICENSING.md](LICENSING.md).

### Ports

#### port with index <N> has no name

The port has no `lv2:name`, which is required.

#### port with index <N> has no symbol

The port has no `lv2:symbol`, which is required.

#### port symbol '<symbol>' is not unique

2 or more ports share the same `lv2:symbol`, which is not allowed.
Symbols identify ports and must be unique within a plugin.

#### port <name> short name has more than 16 characters

The port's `lv2:shortName` is longer than 16 characters, which is not allowed for Anagram.

#### port <name> short name is using old style 'shortname' instead of 'shortName'

The port uses `lv2:shortname` (lowercase n), which is not part of the LV2 spec and is ignored. Rename it to `lv2:shortName`.

#### enabled/disabled not handled: designation 'http://lv2plug.in/ns/lv2core#enabled' not found

No control has `lv2:designation lv2:enabled` set, so the plugin has no bypass control.

See [REQUIREMENTS.md#parameters](REQUIREMENTS.md#parameters).

#### port <name> is missing value ranges

A control port lacks `lv2:minimum`, `lv2:maximum` or both. 
Applies to input and output ports, except for the port with `lv2:designation lv2:latency`.

#### port <name> is missing default value

An input control port has a minimum and maximum but no `lv2:default`.

#### port <name> <minimum|maximum|default> value is not an integer or float

The value is not a number (integer or float) and so it cannot be used.

#### port <name> has integer property but <minimum|maximum|default> value is not an integer (non-zero decimal)

The port has `lv2:integer` property but the value has a fractional part, such as `2.5`.

Whole-number floats such as `2.0` are accepted.

#### port <name> minimum value is equal or higher than its maximum

The `lv2:minimum` is greater than or equal to `lv2:maximum` for this port.

#### port <name> default value is out of bounds

The `lv2:default` is outside `lv2:minimum` <-> `lv2:maximum` range.

Note that, for ports with `lv2:sampleRate` property, the bounds are multiplied by 48000 before comparing.

### Scale points

#### a port scalepoint is missing its label

An `lv2:scalePoint` has no `rdfs:label` property, which is required.

#### a port scalepoint label is empty

An `lv2:scalePoint` has `rdfs:label` but it is empty.

#### port scalepoint <label> is missing its value

An `lv2:scalePoint` has no `rdf:value`, which is required.

#### port <name> scalepoint <label> value is not an integer (non-zero decimal)

The port has `lv2:integer` property but the scale point value has a fractional part, such as `2.5`.

Whole-number floats such as `2.0` are accepted.

#### port <name> scalepoint <label> value is not an integer or float

The scale point's `rdf:value` is not a number.

#### port scalepoint <label> has an out-of-bounds value

The scale point value is outside the port's minimum <-> maximum range.

#### port <name> wants to use enumeration but doesn't have enough scale points

The port has `lv2:portProperty lv2:enumeration` but fewer than 2 valid scale points (scale points rejected by the checks above don't count).

Anagram uses `lv2:enumeration` as a flag to use a list-style parameter widget, but single-list items don't make sense.

### Units

Only checked on control ports with `units:unit`.

#### port <name> has wrong lv2 unit uri

The port's unit URI is invalid, typically a sign of a typo somewhere.

See [LV2-FEATURES.md#parameter-units](LV2-FEATURES.md#parameter-units) for the units supported in Anagram.

#### port <name> has unknown lv2 unit

The port's unit is valid but it is not one the validation tool knows about.

See [LV2-FEATURES.md#parameter-units](LV2-FEATURES.md#parameter-units) for the units supported in Anagram.

Note that the validation tool accepts a few more than that list.

#### port <name> has custom unit with no <label|render|symbol>

The port uses a unit that is not well defined, typically a sign of a typo somewhere.

See [LV2-FEATURES.md#parameter-units](LV2-FEATURES.md#parameter-units) for the units supported in Anagram.

### Presets

#### preset with label <label> has no uri

A preset has no URI, should not happen under normal circunstances.

#### preset with uri <uri> has no label

A preset has no `rdfs:label` property, which is required for giving it a name.

## Warnings

#### cannot validate: plugin is <arch>, host is <arch>, no emulator available

The plugin binary's architecture differs from `tiny-host`'s and we cannot emulate it through qemu-static tools, so binary validation was skipped for this plugin.

You should only see this warning from Anagram side if your binary was not compiled properly (e.g. built for x86_64 arch instead of arm64 through our plugin-builder).  
See [BUILDING.md](BUILDING.md).

#### plugin is missing darkglass category

The plugin has no `dg:<Category>Block` type.

Anagram falls back to converting from stock LV2 categories, but these don't always match nicely to an Anagram category.  
For this reason we ask developers to set a Darkglass category **together** with a regular LV2 category.

See [CATEGORIES.md](CATEGORIES.md).

#### plugin is missing version information (required by LV2 spec)

The plugin has neither `lv2:minorVersion` nor `lv2:microVersion`, both are required by the LV2 spec.

See [lv2:minorVersion](https://lv2plug.in/ns/lv2core#minorVersion) and [lv2:microVersion](https://lv2plug.in/ns/lv2core#microVersion).

#### plugin is missing minorVersion (required by LV2 spec)

The plugin provides `lv2:microVersion` but it is missing `lv2:minorVersion`, both are required by the LV2 spec.

See [lv2:microVersion](https://lv2plug.in/ns/lv2core#microVersion).

#### plugin is missing microVersion (required by LV2 spec)

The plugin provides `lv2:minorVersion` but it is missing `lv2:microVersion`, both are required by the LV2 spec.

See [lv2:minorVersion](https://lv2plug.in/ns/lv2core#minorVersion).

#### plugin author name is missing (required by LV2 spec)

The plugin has no `doap:maintainer` or `doap:developer` with a `foaf:name` field inside.

#### port <name> name is too big, reduce the name size or provide a shortName

Meant for ports without `lv2:shortName` whose name cannot be shortened to 16 characters.

## Pedantic info

#### port name <name> is not unique

2 or more ports share the same `lv2:name`.
This is allowed but users can't tell them apart on screen.

If you really do not want to rename the ports you can place them in different port groups which will silence this message.
