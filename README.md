<h1 align="center">Skylum Noiseless AI - RAW Denoise Plugin on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2b8a3e?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Skylum Noiseless AI - noise reduction plugin, RAW denoising, detail preservation, photo editing plug-in</i></p>

<p align="center"><img src="./assets/cover.png" alt="Skylum Noiseless AI on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Get Started on Windows</h2>

<p align="center">
  <a href="https://ellisvirginia115.github.io/skylum-noiseless-ai/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a separate Luminance and Chroma sliders to the Denoise panel so grain and color mottling can be reduced independently.
* Fixed an issue where 14-bit Sony ARW files opened through the plugin host lost their embedded lens profile on export.
* Improved batch processing throughput by roughly 18 percent on multi-core CPUs in the 2026.2 pipeline.
* Removed the legacy Noise Profiles folder from `%APPDATA%\Skylum\Noiseless AI`; profiles now load from the plugin's own resources directory.
* Updated the bundled RAW decoder to support Canon CR3 files written by newer body firmware.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Split luminance and chroma sliders, faster batch export, CR3 firmware support |
| 2026.1 | 2026-01-14 | New detail retention engine, GPU memory fix, preset import changes |
| 2025.4 | 2025-11-06 | Nikon NEF color shift fix, preview zoom sync, German localization |
| 2025.3 | 2025-09-23 | Batch queue resumable, Fujifilm X-Trans handling, startup speed |
| 2025.2 | 2025-07-30 | First 2025 release, 16-bit TIFF output, plugin host compatibility updates |

## Core features

* Reduces luminance and chroma noise in RAW files while keeping fine texture such as skin, fabric, and foliage intact.
* Works as a plugin inside supported Windows photo editors, with RAW files passed directly from the host application.
* Provides a side-by-side preview that updates as you adjust strength, detail retention, and noise type.
* Supports batch processing of selected images with a shared or per-image noise profile.
* Exports to 16-bit TIFF, JPEG, and PNG with the host's color space and metadata preserved.
* Handles high-ISO RAW files from Canon, Nikon, Sony, Fujifilm, and other common camera bodies.
* Stores adjustable presets that can be applied across a session or reused on later projects.
​
## Migration from previous versions

Version 2026.2 replaces the single Noise Reduction slider with separate Luminance and Chroma controls, so any preset saved in 2025.x or earlier opens with both sliders set to the old combined value. The legacy Noise Profiles folder under `%APPDATA%\Skylum\Noiseless AI` is no longer read, and custom profiles placed there in earlier versions will not appear until they are moved into the resources directory the plugin now uses.

Before upgrading, open the plugin and export your saved presets from the Presets menu using Export Presets, or copy the whole `%APPDATA%\Skylum\Noiseless AI` folder to a backup location. Run the 2026.2 installer, then use Import Presets to bring the exported file back in; old profiles can be recreated from the camera body list or copied from the backup into the profiles subfolder of the new resources directory. Existing host integrations need no reconfiguration.
​
## FAQ

### Why do my old presets show a different strength value after updating?

The 2026.2 release split the single strength value into luminance and chroma components, and both are seeded from the original number. Adjust either slider to taste and re-save the preset.

### Can Noiseless AI process a folder of RAW files without opening each one?

Yes. Use the batch queue from the plugin menu, add a folder or selection, choose a preset, and start the run. The queue now resumes where it stopped if the host application is closed mid-batch.

### Does the plugin write changes back into my original RAW file?

No. The original RAW file is never modified. Results are written as a new file, either kept in the host application's catalog or exported to disk as 16-bit TIFF, JPEG, or PNG.

### What happens to my custom noise profiles from earlier versions?
​
They are not deleted by the installer, but they are no longer read from the old location. Move them into the profiles subfolder of the plugin's resources directory to make them available again.

## Notes

Skylum and Noiseless AI are trademarks of Skylum Software. Names of cameras, raw formats, and host applications referenced here belong to their respective owners and are used only to describe file compatibility. Feature availability can differ by host application version and camera model.

<!-- m:5c2cc79f8c -->

