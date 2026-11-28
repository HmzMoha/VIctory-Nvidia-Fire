# Every run behind VIctory Fire

All runs on one laptop, on 2026-11-28: **RTX 4050 Laptop GPU (6 GB, 5.1 GB budget)**, **Intel i7-13620H** (6P + 4E cores, 16 threads), **16 GB DDR5-4800**, Windows 11, NVIDIA driver 610.47. Series S console profile unless said otherwise.

Figures are the layer's own lines in `%LOCALAPPDATA%\victory\logs` (`N fps, M ms/frame (P preparing: copies ...; G on the GPU; ...)`, `the card's clock per frame`, `video memory as the system counts it`, Streamline's frame-generation counts), plus the F3 panel. "Rendered" is frames the title makes; "shown" adds frame generation.

## How to read a frame on this laptop

A rendered frame took about 100 ms at the start, and only 5-10 ms of it was the GPU drawing. The rest was the layer on the CPU: refreshing its copies of the title's memory (about 20-40 ms), asking Windows which pages the title wrote (about 12 ms), copying to the card (about 11 ms), sending the lists. The GPU was 40-55 % idle, waiting. So on this class of machine **the CPU side of the layer sets the frame rate**, and lowering resolution or graphics quality changes little: Series S at 960x540 is already the floor.

## Runs

| # | Setup | Rendered | Shown (FG) | Result | What we learned |
|---|---|---|---|---|---|
| 1 | Upstream defaults: `victory.exe` alone (Series X, 2560x1440), no DLSS files downloaded | 3-5 | - | Plays | The Series X profile at 1440p is meant for 12 GB cards. Without NVIDIA's files there is no DLSS at all. |
| 2 | Series S, DLSS Performance (960x540 → 1080p), `TEXTURE_ROOM_PERCENT=80` | first run 2-3, then 8-10 | - | Plays | Preparing 75-90 ms a frame; GPU 55-60 % busy. CPU-bound. VRAM: 4.7 of 4.9 GB, textures waiting for room. |
| 3 | Run 2 + DLSS frame generation 2x, `TEXTURE_ROOM_PERCENT=75` | 9-11 | 18-22 | Closed after 5 min on opening the game's menu | `device removed` with the card busy for 2,073 ms: Windows' 2-second GPU timeout (TDR). VRAM 4.9 / 4.9 GB, 5.9 GB more spilled into shared system memory. |
| 4 | Run 3 + `THIN=0`, `ASYNC_SUBMIT=1`, `TEXTURE_ROOM_PERCENT=60` | 9-10 | 18-20 | Closed after 8 min: `0x8007000E` (not enough memory) | No gain from leaving THIN off on this CPU. Lowering the texture share did not lower what the card held (5.1 GB in use). |
| 5 | Run 3 + `LEVELS_ON_DEMAND=1` | 8-10 | 20, then 0 | Frame generation switched itself off after a minute | Streamline: `Exceeded VRAM budget`. The card still held 4.98 GB, plus 5.7 GB shared: nothing saved, and textures were blurrier. Dropped. |
| 6 | Run 3 + game pinned to P-cores (`start /affinity FFF /high`) | 5-8 | - | Not usable | Measured while a build ran beside it, so not a fair test. The layer already keeps its frame-critical threads on the fast cores (`VICTORY_FAST_CORES`), so pinning the whole process only takes the E-cores away from the title. Dropped. |
| 7 | **Run 3 + `THIN_THREADS=4`** | **11.6-12.6** | 23-25 | Closed on returning from a menu (TDR again) | **+25-30 %.** Preparing 80 → 57 ms; copies 30-40 → 16-18 ms. With 8 translating threads plus the title's own on 6 performance cores, the submitting thread was waiting to run. |
| 8 | **Run 7 after: TdrDelay 10 s, restart, NVIDIA *Prefer maximum performance*, Low Latency Off, shader cache unlimited, background apps closed** | **15-20** (median 15.4) | **30-40** | Open world fine; closed right after a cutscene | Preparing 33-40 ms. The crash: the next area loaded 662 MB of copies in one frame with the card at 5.3 / 5.1 GB; DLSS `out of VRAM`, then `0x8007000E`. Frame generation's 1.5-2 GB is what tips a 6 GB card over at scene loads. |
| 9 | Run 8 + `WIDE_THREADS=4`, `LAND_THREADS=2` | lower | - | Worse | Fewer helper threads than the defaults (6 and 4) starve the refreshes. Dropped. |
| 10 | Fire build: texture caps 1024 / 512, pressure cap at 85 %, frame cap 15, frame generation, in the first mission | 6-9 | 12-18 | Froze ("Not responding") | Mission areas are much heavier: copies 40-95 MB a frame against 20-25 in the open world. VRAM still 5.3 / 5.1 GB: textures are only about 2 GB of it; render targets, buffers and frame generation are the rest. Textures arrived sooner, so the picture looked better. |
| 11 | Fire build, no frame generation, frame cap 15, first mission | 15 (capped) | - | The title closed itself after a 33-second freeze | No log line at all for 33 s, then the title's own crash reporter: its watchdog. A frozen process, not a graphics error, which points at paging. |
| 12 | [RAZDA4A-XEN](https://github.com/crossducking/RAZDA4A-XEN) (built from its `dev` source, `safe` profile, 6 GB tweaks) | 0.1-0.2 | - | Unplayable | Its log: built for AMD RDNA; NVIDIA may get black screens or pre-scene crashes. FSR 4 is unavailable here, so it falls back to FSR 3. Not a fit for NVIDIA laptops. It does set `THIN_THREADS=4` too, which matches run 7. |
| 13 | Fire build, no frame generation, frame cap 15, the whole first mission | 15 → 9 → 6 → 2.6 | - | Closed near the mission's end after 11 min | The frame rate decays as the mission goes on. |
| 14 | Upstream `victory.exe`, `THIN_THREADS=4`, no frame generation, the whole first mission | 10-13 → 2.4 | - | Closed at the mission's end | The proof of paging: from the start of the mission to its end, refreshes grew 20 → 100 ms a frame and the write watch 11 → 85 ms, while the GPU fell from 50-63 % busy to 17-20 %. The layer reads the title's memory through the kernel, and those pages were on the SSD. |

## Conclusions

1. **`THIN_THREADS=4` is the setting that matters on 6-core CPUs.** It is the only change that moved the open-world rate a lot (runs 7-8).
2. **The 2-second GPU timeout causes the "closes when I leave a menu" crashes** on full 6 GB cards. 10 seconds stops them (run 8 onwards).
3. **On 6 GB, frame generation and big scene loads don't fit together.** Use it in the open world, not in missions.
4. **16 GB of RAM is the limit for missions.** The decay in runs 13-14 is paging, and no setting in the layer or the title removes it: the Series S profile at 540p is already the least the title asks for, and the layer's copy of the title's memory is how it works on a PC. 32 GB is the fix.
5. Settings that only change texture memory (runs 4, 5, 10) don't help much: on this card textures are about 2 of the 5 GB in use.
