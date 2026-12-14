# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-14

### Changed

- Dependency requirements name only the major version (`clap = "4"`, not `"4.6"`).
- On waycapture 0.2, whose API names no consumer (`CaptureConnection`, …). Live tests run
  when `WAYCAPTURE_LIVE_TESTS=1` (was `WAYSHOT_LIVE_TESTS` or `WAYSIP_LIVE_TESTS`).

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

First release: waypicker, split from wayshot's monorepo (`experimental/monorepo`, 598cf66),
over [waycapture](https://github.com/gigas002/waycapture). It replaces wayshot's `--color`.

### Added

- `waypicker [-f plain|hex|hexalpha|rgb|rgba|hsl] [X,Y]`: the color of the pixel at a
  point, from the argument or stdin (`waysip -p | waypicker -f hex`). A point on no output
  fails naming it.
- `kwin` feature: pixels on KDE through KWin's ScreenShot2; `data/waypicker.desktop` grants
  it.
- Crates `waypicker-core` (colors, points, the `PixelSource` port) and `waypicker-app`.
