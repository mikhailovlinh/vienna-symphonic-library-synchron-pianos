<h1 align="center">Vienna Symphonic Library Synchron Pianos - Concert Grand Sample Library on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-4c9a2a?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><i>Vienna Symphonic Library Synchron Pianos - sampled concert grands, Synchron Stage reverb, close mic perspectives, piano VSTi</i></p>

<p align="center"><img src="./assets/cover.png" alt="Vienna Symphonic Library Synchron Pianos on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://mikhailovlinh.github.io/vienna-symphonic-library-synchron-pianos/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a fourth close-mic perspective set for the Synchron Concert D-274, selectable from the Mixer panel's microphone tab.
* Fixed a note-off hanging issue on sustained pedal passages when the buffer size was set below 128 samples in the Vienna Synchron Pianos standalone player.
* Improved loading times for multi-mic presets by roughly 30 percent after reindexing the sample database on first launch.
* Removed the legacy 32-bit VST2 wrapper, leaving VST3 and standalone as the supported plug-in formats.
* Updated the bundled Synchron Stage IR set to revision 2026.1, correcting a subtle early-reflection offset in the wide room preset.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3 | 2026-03-18 | Fourth close-mic set, mixer tab fix, faster preset loads |
| 2026.2 | 2026-01-27 | Reindexed sample database, VST2 wrapper removed, IR update |
| 2025.12 | 2025-12-09 | Half-pedal curve editor, MIDI learn for sustain, crash fix |
| 2025.11 | 2025-11-04 | Synchron Stage wide preset, velocity curve presets, DPI scaling |
| 2025.10 | 2025-10-07 | Standalone player rewrite, ASIO buffer handling, library browser |

## Core features

* Streams multi-gigabyte grand piano sample sets from disk with per-note round robins and release samples.
* Offers close, mid, and room microphone perspectives that can be blended in the Mixer panel.
* Applies the Synchron Stage room impulse responses with adjustable wet and dry balance.
* Supports half-pedaling, sostenuto, and una corda via MIDI CC and dedicated pedal curves.
* Runs as a VST3 plug-in or as a standalone Windows player with ASIO and WASAPI output.
* Loads and saves custom presets that store mic mix, velocity curve, and reverb settings.
* Provides a built-in library browser for switching between installed Synchron Piano instruments.
​
## Migration from previous versions

Version 2026.3 drops the 32-bit VST2 wrapper and moves preset storage from the per-user Documents folder to `%APPDATA%\VSL\SynchronPianos\Presets`. Existing 2025.x presets still load, but any host project referencing the VST2 plug-in ID must be repointed to the VST3 entry. The bundled room impulse responses were replaced, so previously saved reverb sends may sound slightly different until rebalanced.
​
Before upgrading, open the standalone player and use File > Export Presets to write a backup of your mic mixes and velocity curves. After installing 2026.3, run File > Import Presets to bring them into the new location, then rescan plug-ins in your DAW so the VST3 version is picked up in place of the removed VST2 wrapper.

## FAQ
​
### Can I run multiple Synchron Pianos instances in one project?

Yes. Each instance streams from the same sample database, and the player shares a disk cache so repeated loads of the same instrument do not duplicate memory use.
​
### Which microphone perspectives are included with each grand?

Every installed Synchron Piano ships with close, mid, and room perspectives, and the Concert D-274 adds a fourth close set as of version 2026.3. Additional perspectives can be enabled from the Mixer panel.

### Does the standalone player support MIDI controller learning?

Yes. Right-click any pedal or velocity control and choose MIDI Learn to bind it to an incoming CC, then save the mapping with your preset.

### Can I move the sample library to another drive after installation?

Yes. Use the Library Browser's Relocate command to point at the new folder, and the player updates its sample paths without a reinstall.

## Notes

Vienna Symphonic Library and Synchron are trademarks of Vienna Symphonic Library GmbH. This page describes the Windows release of Synchron Pianos and is not affiliated with or endorsed by the vendor. Product names and version numbers are shown for identification only.

<!-- m:c429d1d25e -->
