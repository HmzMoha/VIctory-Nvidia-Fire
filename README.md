# 🔥 VIctory Fire

**VIctory tuned for gaming laptops: 6-core CPUs, 6 GB RTX cards, 16 GB of RAM.**

VIctory Fire is a fork of [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA), the compatibility layer that runs an Xbox Series title natively on Windows. Upstream is developed and measured on desktops with 12-24 GB cards and 32-64 GB of RAM. Fire is what came out of a day of measuring, log by log, on an ordinary gaming laptop, and it takes the open world **from 3-5 frames a second to 15-20 rendered, 30-40 shown with frame generation**.

> **No game files are here, and none ever will be.** You need your own dump of the title. Fire, like upstream, is code only.

## ⬇️ Download

**[Latest release](https://github.com/HmzMoha/VIctory-Nvidia-Fire/releases/latest)**: one zip with Fire's own `victory.exe` (with the colour F3 panel) and all the launchers. Unzip it anywhere and double-click **`fire\Fire.cmd`**: it finds the best settings for your PC by itself. Its `README.txt` has the quick start; the full guide is below.

- [What Fire changes](#what-fire-changes)
- [Results](#results)
- [16 GB vs 32 GB of RAM](#16-gb-vs-32-gb-of-ram)
- [Requirements](#requirements)
- [Install, A to Z](#install-a-to-z)
- [Playing](#playing)
- [Troubleshooting](#troubleshooting)
- [Every run we made](docs/fire-runs.md)
- [Credits and license](#credits-and-license)

---

## What Fire changes

| Change | What it does | Effect measured |
|---|---|---|
| **4 list-translating threads** (`VICTORY_THIN_THREADS=4`, upstream: 8) | On a 6-core CPU, 8 translating threads plus the title's own threads crowd out the thread that submits each frame. | **The biggest gain.** Time to prepare a frame: 75-90 ms → 33-40 ms. Copies: 30-40 ms → 9-18 ms. |
| **Smart launcher** [`fire/Fire.cmd`](fire/Fire.cmd) (1.1) | Looks at the graphics card, its memory, the processor and RAM and picks the settings: DLSS mode by VRAM, DLSS or FSR frame generation by RTX generation (3x on RTX 50), list threads by core count, rendering capped at the game's own 30. Checks Windows first: the game's program on the high-performance card, GPU timeout, hardware GPU scheduling, page file, free RAM (offers to stop WSL), battery. Asks free roam / mission / crashing scene, and looks for a newer Fire on GitHub (asks, downloads, checks the SHA-256, installs, restarts). | No more wrong launcher: an RTX 5080 started on Series X ran 9 fps, on Series S 22. |
| **Frame generation guard** (1.1, `VICTORY_FG_GUARD=0`: off) | When the card's memory in use reaches 96 % of its budget, frame generation turns off and lets its 1.5-2 GB go, and comes back once there is room for it again (after 30 s at least, longer each time it had to turn off again). The F3 panel shows `AUTO-OFF (VRAM FULL)`. | Aimed at the crashes with frame generation in missions on 6-8 GB cards. |
| **More room for buffer copies on 16 GB cards** (1.1) | Upstream keeps at most 2 GB of copies of the title's buffers on a 16 GB card; Fire keeps 20 % of the budget (about 3 GB). Smaller cards are unchanged. | An RTX 5080 had its 2 GB full and sent 35-100 MB a frame from RAM, 11-28 ms of each frame. |
| **Laptop launchers** in [`fire/`](fire/) | One-click profiles: open world with frame generation, missions without it, and a lowest-memory profile. | |
| **GPU timeout raised to 10 s** ([`fire/Set-TdrDelay-10s.cmd`](fire/Set-TdrDelay-10s.cmd)) | Windows resets the GPU when it works for more than 2 s on one job. A big scene load on a full 6 GB card can take longer, and the game then closes. | Stopped the "device removed" closes on returning from menus. |
| **Fire stats panel** (F3, in Fire's build) | The upper-right corner shows sections for performance, CPU, GPU, memory and the run's settings (picture, DLSS, frame generation, frame cap, threads), in colour: titles in fire orange, values green / yellow / red by how good they are. `VICTORY_PANEL=1` shows it from the start, `VICTORY_PANEL_POS=left` puts it on the left. | |
| **Texture caps under VRAM pressure** (experimental, off unless set) | Ported from [VIctory-LITE](https://github.com/vix0e0e/VIctory-LITE). Block-compressed world textures are made from a smaller level; past a share of the card's budget, smaller again. Menus and loading screens are never capped. | Better-looking textures (they arrive instead of waiting), but **did not stop** the out-of-memory crashes. Kept for testing. |

The texture-cap switches (`crates/victory-gpu/src/resource.rs`, `capped_world_mip`):

| Switch | Meaning |
|---|---|
| `VICTORY_TEXTURE_MAX_DIM=1024` | Largest side of block-compressed world textures. Unset: no cap. |
| `VICTORY_TEXTURE_MAX_DIM_AUX=512` | The same for BC4/BC5 maps (normals, roughness, masks). |
| `VICTORY_TEXTURE_PRESSURE_CAP=85` | Once the card's memory in use passes 85 % of its budget, both caps are halved (never under 128). `1` means 90. |

Everything else is upstream's, unchanged.

## Results

Test laptop: **RTX 4050 Laptop GPU (6 GB)**, **Intel i7-13620H** (6 performance + 4 efficiency cores), **16 GB DDR5-4800**, Windows 11, NVIDIA driver 610.47.
Profile: Series S console, 960x540 upscaled by DLSS Performance to 1920x1080. Numbers are the layer's own count (F3 panel and the log) after the first run had built the shaders.

**Open world**

| Setup | Rendered fps | Shown with frame gen | CPU per frame |
|---|---|---|---|
| Upstream defaults (Series X, 2560x1440, no DLSS files) | 3-5 | - | - |
| Series S + DLSS Performance | 8-10 | - | 75-90 ms |
| + frame generation 2x | 9-11 | 18-22 | 80 ms |
| **+ 4 list threads, 10 s GPU timeout, laptop settings (Fire)** | **15-20** | **30-40** | **33-40 ms** |

**Missions (long scripted sequences)** on 16 GB: 10-13 fps at first, then falling as RAM fills (see below), down to 1-4 and a crash after about 10 minutes. This is the one thing Fire does not fix on 16 GB.

The full list, with what failed and why, is in **[docs/fire-runs.md](docs/fire-runs.md)**.

## 16 GB vs 32 GB of RAM

Fire was built and measured on **16 GB**. Upstream asks for **32 GB**, and the logs show why:

- The title expects console memory of its own, and the layer keeps a second copy of much of it for the graphics card (on the console the CPU and GPU share one memory; on a PC they do not). With a 6 GB card, another 5-6 GB of graphics data spills into system RAM.
- On 16 GB that adds up to more than there is. Windows then pages to the SSD. In the logs, reading the title's memory went from **20 ms to 100 ms a frame** and the write watch from **11 ms to 85 ms**, while the GPU sat idle 80 % of the time. The frame rate sinks, and after about 30 s of a frozen frame the title's own watchdog closes it.
- **What 32 GB should change (not yet measured on this laptop):** no paging, so missions should hold the same 10-15 fps as their start instead of decaying, frame generation should stay on during scene loads, and the crashes at mission ends should stop. It will **not** raise the open-world frame rate much: that is limited by the CPU, and Fire already uses it well.

If you test Fire with 32 GB, please open an issue with your numbers, and they will go in this table.

| RAM | Open world | Missions | Frame gen in missions |
|---|---|---|---|
| 16 GB (measured) | 15-20 / 30-40 with FG | decays to 1-4, crashes after ~10 min | runs out of VRAM |
| 32 GB (expected, untested) | about the same | should hold 10-15 | should hold |

## Requirements

- Windows 10 or 11 (x64), a CPU with AVX2
- An NVIDIA RTX card (DLSS). Frame generation needs an RTX 40 or 50.
- **32 GB of RAM recommended.** 16 GB plays the open world; long missions may crash (above).
- An SSD, with a page file of at least 32 GB on it
- Your own dump of the title (`game_scarlett_master.exe` and its files)

## Install, A to Z

### 1. Get `victory.exe`

**Easy way:** download `victory.exe` from upstream's [latest release](https://github.com/trustno1-coder/VIctory-NVIDIA/releases) and put it beside `game_scarlett_master.exe` in your dump folder. The thread change works with it, because it is just a launcher switch. Only the experimental texture caps need Fire's own build.

**Build Fire yourself** (needed for the texture caps):

1. Install Rust from [rustup.rs](https://rustup.rs). When it asks, let it install **Visual Studio Build Tools** with *Desktop development with C++*.
2. Clone this repository and open PowerShell in it.
3. Build:
   ```powershell
   cargo build --release --locked -p victory
   ```
   The first build downloads the pinned Rust version and libraries and takes a few minutes. The result is `target\release\victory.exe`.
4. Copy `target\release\victory.exe` beside `game_scarlett_master.exe` in your dump folder.

### 2. Get NVIDIA's DLSS files (once)

Run `victory.exe` once and answer **Y** when it offers to download NVIDIA's DLSS and frame generation files (about 70 MB, from NVIDIA's GitHub). Or run `Get-NVIDIA-DLSS.cmd` from this repository.

### 3. The Fire launchers

Run them from wherever they are, the [`fire/`](fire/) folder of this repository included. The first time, a launcher asks for your game folder: drag the folder that holds `game_scarlett_master.exe` into its window and press Enter. It remembers it (in `fire/fire-game-folder.txt`) for every launcher after that.

A launcher takes `victory.exe` in this order, Fire's own first: beside the `fire` folder (the Fire release package), then this repository's own build (`target\release\victory.exe`), then your game folder (upstream's release). The black window shows which one it started. You can also copy the launchers into the game folder itself; they work there too.

### 4. Raise the GPU timeout (once)

Right-click `Set-TdrDelay-10s.cmd` → **Run as administrator**, then **restart Windows**. It sets `TdrDelay` and `TdrDdiDelay` to 10 seconds under `HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers`. To undo it, delete those two values and restart. The layer logs the values it sees at start (`GPU timeout detection ... delay=10`).

### 5. Page file

`Win + R` → `sysdm.cpl` → Advanced → Performance *Settings* → Advanced → Virtual memory *Change* → untick *Automatically manage* → pick your SSD → Custom size: initial `16384`, maximum `32768` → Set → OK → restart.

### 6. Windows and NVIDIA settings (laptops)

- Keep it **plugged in**, Windows power mode **Best performance**.
- Settings → System → Display → Graphics: add `victory.exe` and `game_scarlett_master.exe`, set each to **High performance** (the NVIDIA card).
- Same page → *Change default graphics settings* → **Hardware-accelerated GPU scheduling: On** (frame generation needs it).
- NVIDIA Control Panel → Manage 3D settings → Program settings → add `victory.exe`:
  - Power management mode: **Prefer maximum performance**
  - Low Latency Mode: **Off** (the layer uses Reflex)
  - Shader Cache Size: **Unlimited**
- If your laptop has a MUX switch / *dGPU only* / *Ultimate* mode in its vendor app, turn it on.
- Settings → Gaming → **Game Mode: On**.

## Playing

1. **Close everything else**: browsers, Discord, overlays, other launchers. On 16 GB every gigabyte matters.
2. Double-click **`fire\Fire.cmd`** (recommended). It asks what you are playing (free roam, mission, a scene that keeps crashing: 8 seconds, then free roam), checks Windows, shows what it found and starts the game with the settings for your PC. Or pick a fixed launcher yourself:

| Launcher | When | What it sets |
|---|---|---|
| `Fire-OpenWorld-FrameGen.cmd` | Free roam (RTX 40/50) | Series S, DLSS Performance, DLSS frame generation 2x, 4 list threads |
| `Fire-NoFrameGen.cmd` | Missions, cutscenes, heavy loads, RTX 20/30 | Same, without frame generation (frees 1.5-2 GB of VRAM) |
| `Fire-Ultra.cmd` (experimental) | RTX 50 or 4090 with 16+ GB VRAM, 8+ core CPU, 32+ GB RAM | Series S profile (measured on an RTX 5080: Series X ran 9 fps, bound by the CPU), DLSS Quality, DLSS frame generation **4x**, rendering capped at **30** (the title's own rate) so frames come evenly: **120 shown**. Gives textures 90 % of the card and up to 3 GB for buffer copies on the card, so less waits and less traffic over the bus. On RTX 40 edit `--framegen 4` to `2`. Not measured by us yet: please report. |
| `Fire-HighEnd.cmd` | Strong PCs: RTX 40/50 with 10+ GB, 8+ core CPU, 32 GB RAM | Series S profile (an RTX 5080 ran Series X at only 9 fps: the layer is CPU-bound, the card was 30 % busy), DLSS Quality, DLSS frame generation 2x (RTX 50: edit it to `--framegen 3` or `4`), upstream's default 8 list threads. Not measured by us yet: please report your numbers. |
| `Fire-RTX20-30-FSR.cmd` | RTX 20/30 (no DLSS frame generation) | Series S, DLSS Performance, AMD FSR 3 frame generation 2x (run `victory.exe get-fsr` once for AMD's files), 4 list threads |
| `Fire-LowMemory.cmd` | A scene that keeps crashing | No DLSS, no frame generation, smaller textures and texture budget, no reflection or water-light estimate. Ugly but lightest. Texture caps need Fire's build. |

3. The first start of a new `victory.exe` with frame generation plays a little, then **restarts itself once**. That is upstream behaviour.
4. **The first start of each launcher translates every shader before the game opens** (upstream's `--preload`). It can take 5-20 minutes with the CPU at full load, once. Without it the game stops to make shaders while you play, which is the stutter of a first run. Closing the window stops it, and the next start goes on from there. After a new `victory.exe` or a new GPU driver, delete `fire\fire-preloaded-*.txt` to do it again. (Textures can't be loaded ahead like this: the title streams them from disk as you move, and holding them all would take far more RAM and VRAM than any PC has.)

**Keys:** **F1** settings menu, **F3** stats panel: in Fire's build, the colour panel on the right (performance, CPU, GPU, memory, settings); with upstream's `victory.exe`, upstream's white panel on the left.

> `FIRE_MODE=mission` (or `openworld`, `lowmem`) set before `Fire.cmd` skips its question; `FIRE_FPS=60` changes its frame cap; `FIRE_NO_UPDATE=1` skips the update check.

> Settings changed in the F1 menu are saved and override the launcher. Fire's launchers set that file aside at every start (`victory-settings.old.txt`), so each launcher always starts as described.

**Saves** are kept in `%LOCALAPPDATA%\victory\data`. A crash does not delete them, but you lose progress since the last checkpoint. Back the folder up before long missions. **Logs** are in `%LOCALAPPDATA%\victory\logs`.

**Which launcher for which PC?** The 4 list threads help **6-core** CPUs. On 8 or more cores, upstream's 8 are probably better, so use `Fire-HighEnd.cmd` (or remove `--set VICTORY_THIN_THREADS=4` from the others) and compare. Fire needs DLSS, so it is for NVIDIA RTX cards only; AMD cards are better served by an AMD fork such as [Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD).

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| 3-5 fps | Series X profile at 1440p, no DLSS files, or the game on the integrated GPU | Use a Fire launcher; get the DLSS files; set *High performance* in Windows Graphics settings |
| Frame rate is fine, then sinks over minutes in a mission | RAM full, Windows paging to the SSD | Close other apps, restart Windows before long missions, use `Fire-NoFrameGen.cmd`. Real fix: 32 GB. |
| Game closes on returning from a menu; log: `device removed` after about 2000 ms | Windows' 2-second GPU timeout | Step 4 (TdrDelay) and restart |
| Game closes at a scene load; log: `out of VRAM` / `0x8007000E` | Card full, usually with frame generation on | `Fire-NoFrameGen.cmd` through that scene, save, then switch back |
| F3 shows frame gen frames dropping to 0 | Streamline turns frame generation off when the card is over budget (`Exceeded VRAM budget`) | Expected on 6 GB in heavy areas |
| "Not responding", then the game closes by itself | Frozen for about 30 s while paging; the title's watchdog ends it | As for missions above |
| `victory.exe not found` | Neither the game folder nor this repository's `target\release` has `victory.exe` | Download `victory.exe` from upstream's releases into your game folder, or build this repository |
| A launcher keeps asking for the game folder | The folder given has no `game_scarlett_master.exe` | Drag the folder that holds `game_scarlett_master.exe` itself, not one above it |

## Things we tried that did not help (so you don't have to)

- More or fewer helper threads beyond the list threads (`VICTORY_WIDE_THREADS=4`, `VICTORY_LAND_THREADS=2`): worse.
- Pinning the game to performance cores: the layer already keeps its frame-critical threads on them.
- `VICTORY_THIN=0` with `VICTORY_ASYNC_SUBMIT=1`: no gain on this CPU.
- `VICTORY_LEVELS_ON_DEMAND=1`: no VRAM saved here, blurrier textures.
- A lower texture budget (`VICTORY_TEXTURE_ROOM_PERCENT=60`): the card stayed just as full.
- [RAZDA4A-XEN](https://github.com/crossducking/RAZDA4A-XEN) on this NVIDIA laptop: 0.1-0.2 fps. It is built for AMD RDNA cards and says so in its log.

Details for each are in [docs/fire-runs.md](docs/fire-runs.md).

## Credits and license

GPL-3.0-or-later, like everything it builds on. Fire is a thin layer on top of other people's work:

- [Marvisak/VIctory](https://github.com/Marvisak/VIctory): the compatibility layer
- [trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) and the forks it credits: DLSS, frame generation, the NVIDIA work Fire is based on
- [vix0e0e/VIctory-LITE](https://github.com/vix0e0e/VIctory-LITE): the texture-cap idea and code
- [crossducking/RAZDA4A-XEN](https://github.com/crossducking/RAZDA4A-XEN): independently sets the same 4 list threads for 6-core CPUs

Upstream's own README, with how the layer works: [README-upstream.md](README-upstream.md).

Not affiliated with the title's developer or publisher. No game files, keys or assets are included or linked.
