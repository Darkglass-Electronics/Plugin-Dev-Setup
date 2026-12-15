# Validating plugins for Anagram

This document contains information on validation audio plugins for Anagram.

The starting point for this validation is the [`lv2-anagram-validate`](lv2-validation/lv2-anagram-validate) script.

Here we list every message the script can print, what triggers it and what it means.

NOTE: This document is a WORK IN PROGRESS.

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

#### `tiny-host not installed, skipped binary validation on all plugins`

[`tiny-host`](lv2-validation/tiny-host) is not in `$PATH`, which we use to run plugin binary related tests.  
It is provided on Anagram by default since version 1.21.

If missing then every error in [Binary validation](#binary-validation) will be skipped.

You can build it from [lv2-validation/tiny-host](lv2-validation/tiny-host) and put it in `$PATH` to enable these tests.

## Errors

### Binary validation

These come from loading and running the plugin in `tiny-host`.

`tiny-host` will load/instantiate the plugin, connect ports, activate and run for 1 cycle, then deactivate and cleanup the plugin instance.

If the plugin and host have the same architecture and `valgrind` is available, then `valgrind` is used to run the test.

#### `valgrind detected memory issues while running plugin in tiny-host:`

The valgrind tool found invalid memory access, use of uninitialised values, or a definite/indirect memory leak.
The details are in the valgrind output printed below the message.

#### `tiny-host was killed by signal <N>`

`tiny-host` exited because of a signal (for example 11: segmentation fault, or 6: abort) while loading or running the plugin.

Usually a crash in the plugin's code.

#### `Missing required feature: <feature uri>`

The plugin's TTL lists `lv2:requiredFeature` for a feature `tiny-host` does not provide, so the plugin was not instantiated.  
See [LV2-FEATURES.md#host-features](LV2-FEATURES.md#host-features) for the features Anagram provides.

If you see this error please report it to us, so we can extend tiny-host to support more features.

#### `Failed to instantiate plugin`

The plugin's `instantiate` function returned NULL, or the binary could not be loaded (missing symbols, wrong architecture, missing shared libraries).

#### `Declared extension: <license interface uri>` followed by `In ttl but binary does NOT provide it (mismatch!)` or `Binary provides it but ttl does NOT declare it (mismatch!)`

The TTL's `lv2:extensionData` for the licensing interface does not match what the binary returns from `extension_data`.

tiny-host checks for both Darkglass (libnickel) and old MOD (libmodla) license interfaces.

If the plugin binary provides one but the TTL data does not, or vice-versa, a warning is generated here.

### TTL syntax

#### `TTL syntax errors:` followed by `lv2_validate` output

`lv2_validate` printed errors while checking the bundle's `.ttl` files.

This covers TTL syntax errors as well as undefined properties, wrong value types, wrong number of items and other spec violations.

### Plugin metadata

#### `plugin uri is missing or invalid`

lilv returned an empty URI for the plugin.

#### `plugin uri is local, and thus not suitable for redistribution`

The plugin URI starts with `file:`, which happens when the TTL uses a relative URI such as `<>` or `<plugin>` for the plugin subject. Use an absolute URI (for example `urn:` or `https:`).

#### `plugin name is missing`

The plugin has no `doap:name`.

#### `plugin binary is missing`

The plugin has no `lv2:binary`.

#### `Invalid category: <name>`

The plugin has an `rdf:type` of `dg:<name>Block` where `<name>` is not one of the Anagram categories.
See [CATEGORIES.md](CATEGORIES.md) for the valid list.

#### `Failed to find categories`

lilv returned nothing at all for the plugin's `rdf:type`. Not expected in practice; a plugin with types but no Darkglass category gets the [`plugin is missing darkglass category`](#plugin-is-missing-darkglass-category) warning instead.
See [CATEGORIES.md](CATEGORIES.md).

#### `plugin abbreviation is missing`

The plugin has no `dg:abbreviation`.
See [REQUIREMENTS.md#plugin-meta-data](REQUIREMENTS.md#plugin-meta-data), and the framework examples for how to set it: [DPF](examples/dpf-gain-cmake/README.md#anagram-specific-properties), [JUCE](examples/juce-gain-cmake/README.md#provide-name-abbreviation).

#### `plugin is missing block images`

The plugin has neither `dg:blockImageOn` nor `dg:blockImageOff`.
See [REQUIREMENTS.md#plugin-meta-data](REQUIREMENTS.md#plugin-meta-data), [BLOCK-IMAGES.md](BLOCK-IMAGES.md) and [STYLING.md#block-image](STYLING.md#block-image).
Not checked for system plugins installed under `/usr` when running on the device.

#### `plugin is missing blockImageOn`

#### `plugin is missing blockImageOff`

Only one of the two block images is set. Both are required.
See [REQUIREMENTS.md#plugin-meta-data](REQUIREMENTS.md#plugin-meta-data) and [BLOCK-IMAGES.md](BLOCK-IMAGES.md).

### Licensing

#### `licensed plugin is missing licensing interface`

The plugin lists the license feature (`lv2:requiredFeature` or `lv2:optionalFeature` of `.../license#feature`) but has no `lv2:extensionData` for the license interface.

#### `licensed plugin is missing licensing features`

The plugin has `lv2:extensionData` for the license interface but does not list the license feature as required or optional.

For both, a licensed plugin needs the feature and the interface declared together, using either the Darkglass or the old MOD URIs.
See [LICENSING.md#ip-protection](LICENSING.md#ip-protection) and [LV2-FEATURES.md#httpwwwdarkglasscomlv2nslv2extlicense](LV2-FEATURES.md#httpwwwdarkglasscomlv2nslv2extlicense).

#### `Using old MOD license extensions, please update to use libnickel from Darkglass`

### Ports

#### `port with index <N> has no name`

The port has no `lv2:name`.

#### `port with index <N> has no symbol`

The port has no `lv2:symbol`.

#### `port symbol '<symbol>' is not unique`

Two ports share the same `lv2:symbol`. Symbols identify ports and must be unique within a plugin.

#### `port '<name>' short name has more than 16 characters`

The port's `lv2:shortName` is longer than 16 characters, the maximum Anagram displays.

#### `port '<name>' short name is using old style 'shortname' instead of 'shortName'`

The port uses `lv2:shortname` (lowercase n), which is not part of the LV2 spec and is ignored. Rename it to `lv2:shortName`.

#### `enabled/disabled not handled: designation 'http://lv2plug.in/ns/lv2core#enabled' not found`

No control or CV port has `lv2:designation lv2:enabled`, so the plugin has no bypass control.
See [REQUIREMENTS.md#parameters](REQUIREMENTS.md#parameters) and [LV2-FEATURES.md#lv2enabled](LV2-FEATURES.md#lv2enabled).

### Port values and ranges

These apply to control and CV ports.

#### `port '<name>' has integer property and CV type`

A CV port has `lv2:portProperty lv2:integer`. CV ports carry continuous signals, so the integer property does not apply.
See [LV2-FEATURES.md#lv2integer](LV2-FEATURES.md#lv2integer).

#### `port '<name>' is missing value ranges`

A control port lacks `lv2:minimum`, `lv2:maximum` or both. Applies to input and output control ports; not reported for CV ports or ports with `lv2:designation lv2:latency`.

#### `port '<name>' is missing default value`

An input control or CV port has a minimum and maximum but no `lv2:default`.

#### `port '<name>' minimum value is not an integer or float`

#### `port '<name>' maximum value is not an integer or float`

#### `port '<name>' default value is not an integer or float`

The value is not a number, for example a quoted string.

#### `port '<name>' has integer property but minimum value is not an integer (non-zero decimal)`

#### `port '<name>' has integer property but maximum value is not an integer (non-zero decimal)`

#### `port '<name>' has integer property but default value is not an integer (non-zero decimal)`

The port has `lv2:integer` but the value has a fractional part, such as `2.5`. Whole-number floats such as `2.0` are accepted.
See [LV2-FEATURES.md#lv2integer](LV2-FEATURES.md#lv2integer).

#### `port '<name>' minimum value is equal or higher than its maximum`

`lv2:minimum` is greater than or equal to `lv2:maximum`.

#### `port '<name>' default value is out of bounds`

`lv2:default` is outside `lv2:minimum`..`lv2:maximum`. For ports with `lv2:sampleRate`, the bounds are multiplied by 48000 before comparing.

### Scale points

#### `a port scalepoint is missing its label`

#### `a port scalepoint label is empty`

An `lv2:scalePoint` has no `rdfs:label`, or an empty one.

#### `port scalepoint '<label>' is missing its value`

An `lv2:scalePoint` has no `rdf:value`.

#### `port '<name>' scalepoint '<label>' value is not an integer (non-zero decimal)`

The port has `lv2:integer` but the scale point value has a fractional part.
See [LV2-FEATURES.md#lv2integer](LV2-FEATURES.md#lv2integer).

#### `port '<name>' scalepoint '<label>' value is not an integer or float`

The scale point's `rdf:value` is not a number.

#### `port scalepoint '<label>' has an out-of-bounds value:` followed by `<minimum> < <value> < <maximum>`

The scale point value is outside the port's minimum..maximum range. The scale point is dropped.

#### `port '<name>' wants to use enumeration but doesn't have enough scale points`

The port has `lv2:portProperty lv2:enumeration` but fewer than 2 valid scale points (scale points rejected by the checks above don't count).
See [LV2-FEATURES.md#lv2enumeration](LV2-FEATURES.md#lv2enumeration) and the [lv2-custom-styling example](examples/lv2-custom-styling/README.md).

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
