# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Dependency requirements name only the major version (`clap = "4"`, not `"4.6"`).

## [0.1.2] - 2026-12-14

### Fixed

- waypicker on KWin (`kwin`): a point off every output fails with "no output has the point"
  and exit code 1, as on other compositors; it printed KWin's transparent black (`#000000`)
  and exited 0.
- waypicker on KWin (`kwin`): the color under a translucent, blurred window is the one on
  screen; KWin blurs from what it captures, so the 1x1 area waypicker asked for came back
  in other colors (`#1f5093` where the screen showed `#24539a`). It captures the point's
  output now.

## [0.1.1] - 2026-12-13

### Fixed

- waypicker: the binary's crate takes its description from the workspace, so Cargo no longer warns about an unused `workspace.package.description`.

## [0.1.0] - 2026-12-13

### Added

- waypicker: `kwin` feature, pixels on KDE through KWin's ScreenShot2 when the compositor
  lacks ext-image-copy-capture, with `data/waypicker.desktop` granting it.

- `waypicker`, a new binary: `waypicker [-f plain|hex|hexalpha|rgb|rgba|hsl] [X,Y]` prints
  the color of the pixel at a point, taken from the argument or from stdin
  (`waysip -p | waypicker -f hex`); it replaces wayshot's removed `--color`.

### Changed

- waypicker has its own repository, split from wayshot's monorepo branch
  (`experimental/monorepo`, 598cf66).
- New crate `waypicker-core` (BSD-2-Clause): the color module leaves waycapture-core as
  `Color` (`hsl`, `format`) and `ColorOutput` (named `plain`, `hex`, `hexalpha`, `rgb`,
  `rgba`, `hsl`), with `parse_point` (`X,Y` or `X,Y WxH`) and the `PixelSource` port.
  waycapture-core no longer has `ColorOutput`, `format_pixel` or `rgb_to_hsl`.
- New crate `waypicker-app` (GPL-3.0-or-later): `pick` (the color at a point, formatted)
  over the `PixelSource` port, and `WaylandSource`, which captures the one logical pixel
  and reads it from the frame without an image library.

- Every crate moved into `crates/`.
- The crate rules moved from `docs/CRATES.md` to `crates/README.md`.
- `crates/README.md` is the crate spec for every family (`waycapture`, `wayshot`, `waypicker`,
  `waycast`, `wayfreeze`, `waysip`); `crates/EXCEPTIONS.toml` lists where the code doesn't
  follow it yet, and the `crates` gate accepts exactly those.

### Removed

- CONTRIBUTING.md, CODE_OF_CONDUCT.md and `.envrc` (direnv for a Nix flake that is gone),
  left from the old repository.
- The Makefile: build with cargo; the README shows how to install the `.desktop` files that
  `kwin` builds need.

### Fixed

- On a compositor without ext-image-copy-capture (KDE, GNOME), every binary said "bind
  error: the requested global was not found in the registry": it now names the protocol
  (`Cannot find required wayland protocol: ext_image_copy_capture_manager_v1`).
- A region or point on no output was "no outputs supplied" (and wayshot logged an ERROR
  line first): waycapture-wayland's `Error::RegionOnNoOutput` names the region, waypicker
  says "no output has the point (X, Y)".

