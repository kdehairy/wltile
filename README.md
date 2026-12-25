[![crates.io](https://img.shields.io/crates/v/wltile.svg)](https://crates.io/crates/wltile)
[![AUR](https://img.shields.io/aur/version/wltile.svg)](https://aur.archlinux.org/packages/wltile)
[![CI](https://github.com/kdehairy/wltile/actions/workflows/ci.yml/badge.svg)](https://github.com/kdehairy/wltile/actions/workflows/ci.yml)

# Overview
`wltile` is a CLI tool for managing outputs/displays on wlroots based compositors, using the
`zwlr-output-management-v1` Wayland protocol. It can list connected outputs, inspect their modes,
position them relative to one another, and set properties like mode, scale, rotation, and
active/disabled state.

It can be used interactively via one-shot commands, or run as a daemon: in daemon mode, it listens
for output changes (displays connected or removed), reads the desired configuration from a
`config.toml` file, and applies it automatically. The config can be reloaded on the fly with
`SIGHUP`, without restarting the daemon.

# Install
## Cargo
```sh
cargo install wltile`
```

### Arch Linux
Available on AUR https://aur.archlinux.org/packages/wltile

```sh
paru wltile
```

# Usage
```sh
wltile <COMMAND>

Commands:
  list      Lists all connected outputs
  show      Shows the current layout. If an output is provided as argument, it shows detailed info
            for the specified output
  position  Position outputs
  set       Sets properties of the output to a desired value
  help      Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```

## List
```sh
$ wltile list
eDP-1:
	Make: Lenovo Group Limited 0x414B
	Size: 2880 x 1800 scale: 2
	Refresh Rate: 120 kHz
	Position: (3440, 540)
DP-2:
	Make: Dell Inc. DELL S3423DWC
	Size: 3440 x 1440 scale: 1
	Refresh Rate: 60 kHz
	Position: (0, 0)
```

Disabled outputs are still listed, suffixed with `(disabled)`.

## Show
```sh
wltile show [OUTPUT]

Arguments:
  [OUTPUT]  Could be a serial number, name or partial match with the screen make

Options:
  -h, --help  Print help
```

Example: Print display's name on each display
```sh
wltile show
```

Example: Show details about a specific display/output
```sh
$ wltile show DP-2
Make: Lenovo Group Limited
Model: 0x414B
Size: 2880 x 1800
Scale: 2
Transform: 0
Physical Size: 300 x 190 mm
Refresh Rate: 120 kHz
Position: (0, 0)
Modes:
        > 0. 2880 x 1800 @ 120 kHz (*)
          1. 2880 x 1800 @ 60 kHz
          2. 1920 x 1200 @ 120 kHz
          3. 1920 x 1080 @ 120 kHz
          4. 1600 x 1200 @ 120 kHz
          5. 1680 x 1050 @ 120 kHz
          6. 1440 x 900 @ 120 kHz
          7. 1280 x 1024 @ 120 kHz
          8. 1280 x 800 @ 120 kHz
          9. 1280 x 720 @ 120 kHz
          10. 1024 x 768 @ 120 kHz
          11. 800 x 600 @ 120 kHz
          12. 640 x 480 @ 120 kHz
```
Modes format is as following: `<ordinal> <resolution> @ <refresh rate> <prefered mode>`.
The `<ordinal>` is used later to refer to the mode in other operations (for
example to set the mode to a desired one).

Modes are always shown ordered from the highest resolution and referesh rate,
to the lowest. This makes the ordinals stable between runs.

## Position
```sh
wltile position <TARGET_OUTPUT> <RELATION> <REFERENCE_OUTPUT> [ALIGNMENT]

Arguments:
  <TARGET_OUTPUT>     Could be a serial number, name or partial match with the screen make
  <RELATION>          How is it positioned to the reference output [possible values: left-of, right-of, top-of, bottom-of]
  <REFERENCE_OUTPUT>  Could be a serial number, name or partial match with the screen make
  [ALIGNMENT]         Alignment. Defaults to `align-bottom` with `left-of`/`right-of` and to `align-left` with `top-of`/`bottom-of` [possible values: align-bottom, align-top, align-right, align-left]

Options:
  -h, --help  Print help
```

The relation fixes one axis and the alignment lines the two outputs up along the
other, so the pair has to straddle both:

| Relation | Alignment |
| --- | --- |
| `left-of`, `right-of` | `align-top` or `align-bottom` (default) |
| `top-of`, `bottom-of` | `align-left` (default) or `align-right` |

Any other combination places the outputs on top of each other, and is rejected —
from `wltile position` and from the daemon's config file alike.

Example:

```sh
$ wltile position DP-2 left-of eDP-1 align-bottom
```

## Set
```sh
wltile set <TARGET_OUTPUT> <PROPERTY> <VALUE>

Arguments:
  <TARGET_OUTPUT>
  <PROPERTY>       [possible values: mode, scale, rotation, active]
  <VALUE>

Options:
  -h, --help  Print help
```

Example:
```sh
$ wltile show DP-2 # Show the supported modes
Make: Lenovo Group Limited
Model: 0x414B
Size: 2880 x 1800
Scale: 2
Transform: 0
Physical Size: 300 x 190 mm
Refresh Rate: 120 kHz
Position: (0, 0)
Modes:
        > 0. 2880 x 1800 @ 120 kHz (*)
          1. 2880 x 1800 @ 60 kHz
          2. 1920 x 1200 @ 120 kHz
          3. 1920 x 1080 @ 120 kHz
          4. 1600 x 1200 @ 120 kHz
          5. 1680 x 1050 @ 120 kHz
          6. 1440 x 900 @ 120 kHz
          7. 1280 x 1024 @ 120 kHz
          8. 1280 x 800 @ 120 kHz
          9. 1280 x 720 @ 120 kHz
          10. 1024 x 768 @ 120 kHz
          11. 800 x 600 @ 120 kHz
          12. 640 x 480 @ 120 kHz

# set the desired mode using shown ordinal
$ wltile set DP-2 mode 3

$ wltile set DP-2 scale 1.5

$ wltile set DP-2 rotation 270

# disable an output
$ wltile set DP-2 active false

# re-enable it
$ wltile set DP-2 active true

```

## Daemon
```sh
wltile daemon [OPTIONS]

Options:
  -c, --config <CONFIG>  config file path. default: ${XDG_CONFIG_HOME}/config.toml
  -l, --log <LOG>        log file path. default:  ${XDG_STATE_HOME}/logs.log
  -e, --err <ERR>        error log file path. default:  ${XDG_STATE_HOME}/errors.log
  -d, --systemd          If the daemon is managed by systemd
  -h, --help             Print help
```

Starts wltile in daemon mode.

In daemon mode, it listens to changes in output displays; displays removed and displays connected.
When that happens, it reads desired configurations from the config.toml file and applies them, when
applicable.

The config file has this specifications:
```toml
[<taret_output>]
scale = <value> #optional
mode = <value> #optional
rotation = <value> #optional
position = "<relation> <reference_output> <alignment>" #optinal
```

`<relation>` and `<alignment>` have to act on different axes, exactly as in
[`wltile position`](#position). A section that pairs them otherwise (`position =
"top-of eDP-1 align-top"`) gets the whole file refused: the daemon logs the offending
section and skips that reload, applying nothing. Unlike the command line, the config file
has no default alignment: all three tokens are required.

Outputs are matched as on the command line: by exact name, then exact serial number, then
partial make. If a section's output or reference matches several connected outputs (`dell`
with two Dell monitors), the daemon logs the candidates and skips that section. Use a name or
a serial number to tell them apart.

Example config file:
```toml
# this laptop
[eDP-1]
scale = 2

# my screen at home
[dell]
position = "left-of eDP-1 align-bottom"

# my screen at office
[phillips]
position = "right-of eDP-1 align-bottom"

# my third vertical screen (serial number)
[B5BTNH3]
position = "top-of eDP-1 align-right"
rotation = -270
```
