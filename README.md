<h1 align="center">Cartoon Animator 5 Pipeline - 2D Character Rigging and Animation Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0a65c2?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>Cartoon Animator 5 Pipeline - 2D animation software, sprite rigging, motion capture import, pipeline tools</i></p>

<p align="center"><img src="./assets/cover.png" alt="Cartoon Animator 5 Pipeline on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Setup Assistant</h2>

<p align="center">
  <a href="https://guptaaminata.github.io/cartoon-animator-5-pipeline/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release
​
* Added batch motion capture retargeting that applies a single recorded take to multiple character rigs from File > Retarget Motion.
* Fixed a crash when exporting sprite swaps with layered Photoshop files containing smart objects.
* Improved timeline scrubbing performance for projects with more than 60 characters on the stage.
* Updated the SVG import path to support gradients in sprite layers on Windows 10 and 11.
* Removed the legacy Flash SWF export option, which had no working dependency since version 5.0.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 5.4.2 | 2025-06-10 | Batch mocap retargeting, SVG gradient import, scrubbing performance |
| 5.4.1 | 2025-04-22 | G3 character skinning fix, Elastic Motion curves, DPI scaling |
| 5.4.0 | 2025-02-18 | Motion Live 2D sync, layered PSD swaps, new bone solver |
| 5.3.3 | 2024-11-05 | Import fix for MOV alpha, scene layer sorting, crash logs |
| 5.3.2 | 2024-09-12 | Keyframe copy paste across projects, license renewal fix |

## Core features

* Rig characters from layered Photoshop or vector sprites with a bone and mesh solver.
* Import motion capture data from Motion Live 2D, iClone, and VML files.
* Assemble scenes with multiple characters, props, and camera controls on a 2D stage.
* Reuse motion clips across rigs through a shared motion library and timeline presets.
* Export to PNG sequences, MOV with alpha, and image series for compositing pipelines.
* Run batch rendering on scene sets created in the Render Queue.
* Sync character files and motion assets with team folders for collaborative productions.

## Migration from previous versions

Projects saved in version 5.3 and earlier open without conversion, but the stage now stores character files as G3 rigs by default. Older G3 characters are upgraded on first load, and the original file is not overwritten unless you save to it. The legacy SWF export has been removed, and its settings entry under Preferences no longer exists.

Before upgrading, copy your Custom and Templates folders from Documents > Reallusion to a backup location. After installing version 5.4, open Preferences > File Locations and point the content paths at the same folders, or use Import Settings to bring over the previous configuration. Reimport any shared motion presets that referenced the old clip format.

## FAQ
​
### Can several artists share one character rig without overwriting each other?

Place the character file in a Team Pipeline folder, then load it through the content library. Cartoon Animator writes local edits to the project file, not the shared asset, so concurrent work stays separate.

### Which motion capture formats can be loaded directly?

VML, FBX, and iClone motion files import through Motion Live 2D or the Motion Import command. Other formats need conversion in Motion Live before importing into a project.

### Do layered PSD files keep their layer order after import?

Yes, layer order and grouping are preserved on import, and each layer maps to a sprite element you can bind to a rig. Smart objects are flattened to bitmaps on the latest release.

### What happens to an animation project when the subscription lapses?

Projects stay on disk and remain visible in the library, but editing, rendering, and export are locked until the license is renewed or a new key is entered under Help > Activation.

## Notes

Cartoon Animator 5 Pipeline is a commercial product of Reallusion Inc. Windows, Photoshop, and other names referenced here are trademarks of their respective owners. Release dates and version numbers listed reflect the distribution builds published for Windows 10 and 11.

<!-- m:f354e35488 -->

