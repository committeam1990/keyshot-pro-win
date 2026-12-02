<h1 align="center">Keyshot Pro - Real-Time Ray Tracing Renderer on Windows 10/11</h1>

<p align="center"><i>KeyShot Pro is a 3D rendering and animation application that uses CPU-based ray tracing to produce images from imported CAD and polygon models. The Windows build renders stills and turntable animations, edits physically based materials, and exports to image and video formats. It runs as a desktop x64 application without a separate render node or GPU compute requirement.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-dc2626?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Keyshot Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://committeam1990.github.io/keyshot-pro-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

KeyShot Pro is a Windows desktop application for rendering 3D scenes with real-time ray tracing on the CPU. The build imports CAD formats (STEP, IGES, SolidWorks, JT, CATIA) and polygon meshes, applies material and lighting edits in a live viewport, and writes out still images, image sequences, or encoded video. Rendering runs locally on the machine's processor; no network render farm is required for the Pro tier described here.

The application installs under `%PROGRAMFILES%\KeyShot` and registers file associations for its scene format (`.bip`) with the Windows shell. It reads license state from the local Luxion licensing service and writes preferences and the material library cache to the per-user profile. The installer selects the program directory and shortcuts; the user selects the render output directory, color management profile, and whether the local license server is used or a floating license is pointed at on the LAN.

## Capabilities

* Runs the real-time viewport renderer on the CPU and updates the preview as materials, cameras, and HDRI environments change.
* Imports STEP, IGES, JT, SolidWorks, and CATIA files through the installed CAD translators and keeps part hierarchy in the scene tree.
* Writes rendered output to PNG, JPEG, TIFF, EXR, and PSD, and encodes image sequences to MP4 via the built-in animation exporter.
* Registers `.bip` scene files and common CAD extensions with the Windows shell so double-click opens the scene in KeyShot.
* Installs a local licensing service that binds to the loopback interface for node-locked seats and can be configured to query a network license server.
* Exposes render queue and batch processing through the command-line `keyshot.exe -progress` interface for scheduled runs.
* Stores the material library, environment maps, and backplate textures in a per-user cache that the application rebuilds when the version changes.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 x64 (1809) | Windows 11 x64 (22H2) |
| CPU | 4-core x64, SSE4.2 | 16-core x64 or dual-socket workstation |
| RAM | 8 GB | 32 GB or more |
| GPU | OpenGL 2.1 capable, 1 GB VRAM | OpenGL 4.5 capable, 4 GB VRAM |
| Storage | 8 GB free for install and cache | 50 GB SSD for scene and output scratch |
| License | Node-locked local seat | Floating license server on LAN |

## Engine Comparison

KeyShot Pro ships several render modes selectable per scene; the table lists what each mode does and its load profile on a 16-core reference workstation.

| Mode | Path traced | Denoiser | Relative render time (16-core, 1080p) | Best for |
|---|---|---|---|---|
| Real-time | No (raster preview) | None | under 1 s per frame | Material and camera framing |
| GPU | Yes | OptiX | 12 s per frame | Fast iteration on supported GPUs |
| CPU | Yes | Built-in | 95 s per frame | Final stills without GPU dependency |
| CPU + denoise | Yes | Built-in | 40 s per frame | Animation frames at reduced samples |
| Headless queue | Yes | Built-in | varies by job | Overnight batch renders |

Pick real-time mode while editing materials and cameras, then switch to GPU or CPU for the final frame. Use CPU with the denoiser for animation sequences where GPU memory is the limiting factor.

## Configuration Reference

Paths below are per-user unless noted; the installer creates them on first launch.

| Path | Purpose |
|---|---|
| `%APPDATA%\Luxion\KeyShot\` | User preferences, recent scenes, workspace layout |
| `%LOCALAPPDATA%\Luxion\KeyShot\Cache\` | Material library and environment map cache |
| `%LOCALAPPDATA%\Luxion\KeyShot\Logs\` | Render and licensing logs |
| `%PROGRAMDATA%\Luxion\KeyShot\` | Shared license configuration and floating server settings |
| `%PROGRAMFILES%\KeyShot\` | Application binaries, translators, and default resources |
| `%USERPROFILE%\Documents\KeyShot\` | Default output directory for renders and animations |

## Everyday Usage

* Drag a STEP or SolidWorks file onto the KeyShot window to import it and keep the assembly tree in the scene panel.
* Open the Library tab, double-click an environment map, and confirm the HDRI reloads in the real-time viewport.
* Switch the render mode dropdown to GPU or CPU, set samples, then press Render to write a still to the output folder.
* Open the Animation timeline, add a turntable, set frame count and output resolution, then queue the sequence to the animation exporter.

## FAQ

### Does KeyShot Pro require a GPU to render?

No. The CPU render path uses the processor only. The GPU path requires an OpenGL 4.5 capable card with sufficient VRAM, and it is optional rather than mandatory.

### How does the floating license server get discovered?

The local licensing service reads the server address from the shared configuration under `%PROGRAMDATA%\Luxion\KeyShot\`. Set the address there or through the license dialog on first launch.

### Can renders be batched without opening the GUI?

Yes. The command-line interface accepts a scene file and output parameters and runs without the main window. It is intended for scheduled tasks and the headless render queue.

### What does the material library cache contain and when is it rebuilt?

The cache holds downloaded material definitions, environment maps, and backplate textures. It is rebuilt when the application version changes or when the cache folder is deleted.

## Notes

KeyShot and Luxion are trademarks of Luxion ApS. Windows, OpenGL, and OptiX references belong to their respective vendors. This page documents the Pro Windows build only; behavior of other tiers and versions may differ.