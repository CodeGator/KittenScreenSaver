# KittenScreenSaver

A screen saver for Windows, written in Rust: a kitten on a front porch. It wanders, naps, chases moths, unravels
the yarn, hides in the delivery carton and under the welcome mat, bats at the wind chime and pushes the flowerpot over,
leaving paw prints behind, until someone comes out with a broom. It stalks a bird on the railing, gets the zoomies,
walks about with a paper bag over it, and climbs the post and has to be rescued. People pass along the sidewalk, and some stop to pet it.
Day and night follow your clock and the seasons follow your calendar. The porch is on the main monitor, and the others
go dark.

<p align="center">
  <a href="https://github.com/CodeGator/KittenScreenSaver/actions/workflows/check.yml?query=branch%3Amain"><img alt="Check status" src="https://img.shields.io/github/actions/workflow/status/CodeGator/KittenScreenSaver/check.yml?branch=main&style=flat-square&label=check&labelColor=16222c&logo=github&logoColor=white"></a>
  <a href="https://github.com/CodeGator/KittenScreenSaver/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/CodeGator/KittenScreenSaver?style=flat-square&label=release&labelColor=16222c&color=fad21e"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-fad21e?style=flat-square&labelColor=16222c"></a>
  <br>
  <img alt="Runs on Windows x64" src="https://img.shields.io/badge/runs%20on-Windows%20x64-fad21e?style=flat-square&labelColor=16222c">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-fad21e?style=flat-square&labelColor=16222c&logo=rust&logoColor=white">
</p>

<p align="center">
  <a href="https://github.com/CodeGator/KittenScreenSaver/releases/latest"><img alt="Download KittenScreenSaver for Windows" height="40" src="https://img.shields.io/badge/Download%20for%20Windows-16222c?style=for-the-badge"></a>
</p>

![A mail carrier stops to pet the kitten](docs/images/porch.png)

## Install

Download the `.msi` from the
[latest release](https://github.com/CodeGator/KittenScreenSaver/releases/latest) and run it,
then choose **KittenScreenSaver** in Windows' screen saver settings. The
installer is not code-signed, so Windows may warn before running it.

## Build

```powershell
cargo build --release
Copy-Item target\release\KittenScreenSaver.exe target\release\KittenScreenSaver.scr
```

Copy `KittenScreenSaver.scr` somewhere permanent, then right click it and choose
**Install**. Windows runs the file from where it is.

To build the installer (`.msi`), run `tools\build-installer.ps1`. It needs the WiX Toolset v5.
The installer is not code-signed, so Windows may warn before running it.

## Switches

| Switch | Does |
| --- | --- |
| `/s` | Run full screen on every monitor |
| `/p <handle>` | Draw in the preview box |
| `/c` or none | Show the settings |

## Where things are

| Path | Holds |
| --- | --- |
| `src/porch/mod.rs` | The porch: the yarn, the weather and the small creatures |
| `src/porch/kitten.rs` | What the kitten does |
| `src/porch/visitors.rs` | The people |
| `src/porch/paint.rs`, `actors.rs` | Drawing |
| `src/scene.rs`, `src/blit.wgsl` | Putting the drawing on the screen |
| `src/gpu.rs` | The graphics device |
| `src/saver.rs` | Windows, timer and input |
| `src/solo.rs` | Keeps CodeGator screen savers from running on top of one another |
| `src/host.rs` | Whether the computer is on its battery |
| `src/settings.rs` | The Settings dialog |
| `src/options.rs` | Settings stored in the registry |
| `src/about.rs` | The About window |
| `src/picture.rs` | Saves pictures of a few porches: `cargo test --release -- --ignored` |
| `assets/` | The About icon |

## Settings

| Setting | Does |
| --- | --- |
| Quality | Low, Medium or High. Choose a lower one if it stutters or the computer runs hot |
| Kitten | Orange tabby, gray tabby, black, calico, or a surprise |
| Visitors | Never, rarely, now and then or often |
| Time of Day | Follow the clock, or always day, evening or night |
| Playfulness | From 1, sleepy, to 5, wild |
| Go Dark After | 15 minutes, 30 minutes, 1 hour, or never, to protect the display |
| Dim and slow down on battery | Dimmer, and half as much work, while unplugged |

<img alt="The Settings window" src="docs/images/settings.png" width="304">

## Battery

With **Dim and slow down on battery**, the screen saver is dimmer, coarser and draws half as often
while the computer is unplugged.

## License

MIT; see [LICENSE](LICENSE).

Copyright (c) 2026 CodeGator
