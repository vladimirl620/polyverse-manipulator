<h1 align="center">Polyverse Manipulator - Real-Time 3D Scene Remixing on Windows 10/11</h1>

<p align="center"><i>Polyverse Manipulator is a Windows 10/11 application for editing, recording, and remixing 3D scenes with live effects and motion capture. This page documents requirements, configuration, keyboard and CLI interfaces, and troubleshooting for studio operators and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-0969da?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Polyverse Manipulator on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://vladimirl620.github.io/polyverse-manipulator/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Polyverse Manipulator combines a node-based scene graph editor, a live effects compositor, and a motion-capture ingest pipeline in a single Windows desktop application. This section summarizes what ships in the build and who it targets.

### What It Does

Polyverse Manipulator loads 3D scene files and motion-capture streams, applies real-time effect chains, and renders the result either to disk (MP4, WebM, PNG sequence) or to a live output window for streaming and projection. All operations are performed inside a timeline-based editor with optional scripting through the bundled command-line helper.

### Who It Is For

The application targets VJ and stage operators, motion-capture technicians, and content creators who need to drive 3D visuals interactively without writing shader or engine code. Administrators deploying the app across multiple workstations use the configuration files and CLI flags documented below.

### What Ships in the Build

The installer includes the main editor executable, the `pvman-cli.exe` helper for headless rendering and scene validation, a set of built-in effect presets, and the motion-capture bridge service that listens for live input over UDP. Sample scenes are placed in the `Samples` folder under the install directory.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 version 21H2 (x64) | Windows 11 version 23H2 (x64) |
| CPU | 4 cores, 2.4 GHz | 8 cores, 3.4 GHz or higher |
| RAM | 8 GB | 16 GB or higher |
| GPU or display | DirectX 11 capable, 2 GB VRAM | DirectX 12 capable, 6 GB VRAM or higher |
| Storage | 512 MB free for install | 8 GB free SSD for scene and capture cache |
| Motion capture ingest | Webcam only, 30 fps | Depth camera or mocap rig over UDP, 60 fps |

## Key Features

* **Live Effect Chains** , stack reorderable effects on any scene node and preview changes at the target output resolution.
* **Motion Capture Bridge** , ingest skeletal and facial pose data over UDP and bind it to scene rigs per frame.
* **Timeline Recording** , capture effect parameter changes and camera moves as keyframes for later playback.
* **Unattended Export** , render timelines to MP4, WebM, or PNG sequences from the CLI without opening the editor.
* **Scene Graph Remixing** , duplicate, swap, and rewire subtrees between preset scenes while preserving effect bindings.
* **Projection Output** , stream the live canvas to a second monitor or capture device at a selectable frame rate.
* **Preset Library** , save and recall full effect stacks and scene bindings as portable `.pvpreset` files.
* **UDP Diagnostic Monitor** , inspect incoming motion-capture packets and frame timing without external tools.

## Configuration

| Path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\Polyverse\Manipulator\settings.json` | Primary user settings, keybinds, and last-active project path |
| `%LOCALAPPDATA%\Polyverse\Manipulator\cache\` | Compiled shader cache and thumbnail previews |
| `%APPDATA%\Polyverse\Manipulator\presets\` | User-saved `.pvpreset` effect stacks and scene templates |
| `%APPDATA%\Polyverse\Manipulator\logs\` | Rolling application and CLI logs |
| `%PROGRAMDATA%\Polyverse\Manipulator\bridge.json` | Machine-wide motion-capture bridge port and interface bindings |

| Setting | Default | Notes |
| --- | --- | --- |
| `render.exportCodec` | `h264` | Options: `h264`, `vp9`, `png_sequence`. Applies to editor and CLI exports. |
| `bridge.udpPort` | `7400` | Port the motion-capture bridge listens on. Must match the mocap source. |
| `bridge.bindAddress` | `0.0.0.0` | Restrict to `127.0.0.1` to disable LAN ingest. |
| `update.channel` | `stable` | Options: `stable`, `beta`. Change here or via `pvman-cli config set`. |
| `log.level` | `info` | Options: `error`, `warn`, `info`, `debug`, `trace`. |
| `telemetry.enabled` | `false` | Off by default. Crash dumps are still written locally regardless. |
| `editor.targetFps` | `60` | Preview frame rate ceiling; independent of export frame rate. |

## Engine Comparison

Polyverse Manipulator ships with multiple output paths for captured scenes. The table below compares them as configured on a reference Windows 11 workstation with the recommended hardware.

| Output engine | Max resolution | Typical frame rate | Motion capture supported | Best for |
| --- | --- | --- | --- | --- |
| Realtime Preview | 1920x1080 | 60 fps | Yes, live | Stage operation and interactive performance |
| Realtime Projection | 3840x2160 | 30 fps | Yes, live | Large-venue projection |
| Offline Render | 3840x2160 | N/A (per-frame) | Yes, replayed from timeline | Finalized clip export |
| Headless CLI Render | 3840x2160 | N/A (per-frame) | Replay only | Batch and automated pipelines |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Play or pause timeline | `Space` |
| Step one frame forward or back | `Right` / `Left` |
| Add keyframe on selected parameter | `K` |
| Duplicate selected scene node | `Ctrl+D` |
| Open effect stack panel | `Ctrl+E` |
| Toggle live projection window | `Ctrl+Shift+P` |
| Start or stop recording | `Ctrl+R` |
| Re-arm motion-capture bridge | `Ctrl+Shift+B` |
| Insert marker at playhead | `M` |
| Focus search in preset library | `Ctrl+F` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--scene` | `<path.pvscene>` | Load a scene file before running the requested operation. |
| `--render` | `<output.mp4\|.webm\|.png sequence dir>` | Render the active timeline to the given output. |
| `--preset` | `<name>` | Apply a saved `.pvpreset` stack before rendering. |
| `--fps` | `<integer>` | Override the export frame rate for this invocation only. |
| `--bind-bridge` | `<host:port>` | Point the CLI at a running motion-capture bridge. |
| `--log-level` | `error\|warn\|info\|debug\|trace` | Set log verbosity for this run. |
| `--validate` | `<path.pvscene>` | Check a scene file for broken bindings without rendering. |
| `--quiet` | none | Suppress progress output; errors still go to stderr. |

```
pvman-cli --scene "C:\Scenes\halloween.pvscene" --preset "warm_glow" --render "C:\Out\clip.mp4" --fps 60
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Operation completed successfully. |
| `1` | Invalid arguments or unreadable input file. |
| `2` | Scene validation failed (broken bindings or missing assets). |
| `3` | Render failed, typically a codec or encoder issue. |
| `4` | Motion-capture bridge unreachable when required. |

## Troubleshooting

### Editor shows a black preview after loading a scene

The preview canvas stays black even though the scene tree and timeline load normally.

1. Confirm the GPU driver is current and that DirectX 12 is available; run `dxdiag` and check the Display tab.
2. Open `%LOCALAPPDATA%\Polyverse\Manipulator\cache\` and delete its contents, then relaunch to force shader recompilation.
3. Set `log.level` to `debug` in `settings.json`, relaunch, and check `%APPDATA%\Polyverse\Manipulator\logs\` for shader compile errors.
4. Temporarily disable third-party overlay software (GPU vendor overlays, screen recorders) that hook into DirectX.

### Motion-capture bridge receives no frames

The bridge status indicator stays grey and the UDP packet counters do not increment.

1. Verify the mocap source is sending to the host and port set in `%PROGRAMDATA%\Polyverse\Manipulator\bridge.json`.
2. Check Windows Defender Firewall inbound rules for the bridge executable and allow the UDP port.
3. If the source is on another machine, confirm `bridge.bindAddress` is not set to `127.0.0.1`.
4. Use the built-in UDP diagnostic monitor to confirm packets arrive before binding to a scene rig.

### Export from CLI produces zero-byte files

`pvman-cli --render` returns a file but it is empty or unplayable.

1. Run the same command with `--validate` on the scene to rule out missing assets.
2. Confirm there is free space on the destination drive equal to the estimated export size.
3. Re-run with `--log-level debug` and check stderr for encoder initialization failures.
4. If exporting to PNG sequence, confirm the target directory exists and is writable by the current user.

### Projection output window tears or drops frames

The second-monitor projection window shows tearing or stutters during live operation.

1. Lower `editor.targetFps` to match the projection monitor refresh rate exactly.
2. Set the projection display to a fixed refresh rate in Windows Settings instead of adaptive sync.
3. Close preview-only effect nodes that are not required for the final projection.
4. If using a capture device, confirm the device's output resolution matches the projection resolution.

## FAQ

### Can I run the editor and the CLI renderer at the same time on one machine?

Yes, but both processes share the shader cache under `%LOCALAPPDATA%\Polyverse\Manipulator\cache\`. Concurrent first-run launches may briefly contend on cache writes; subsequent launches reuse the compiled cache without conflict.

### How do I move a saved effect stack to another workstation?

Copy the corresponding `.pvpreset` file from `%APPDATA%\Polyverse\Manipulator\presets\` to the same folder on the target machine. The preset references scene node paths, so the target scene must expose the same node names or rebind them in the effect stack panel.

### Does the motion-capture bridge support multiple simultaneous sources?

The bridge accepts one primary skeletal source per session. Additional sources can be configured as facial-only or auxiliary streams, but only the primary source drives the bound scene rig by default.

## Notes

Polyverse Manipulator is a product of Polyverse. Windows is a trademark of Microsoft Corporation. DirectX, H.264, and VP9 references identify third-party technologies used by the application; all trademarks remain the property of their respective owners.