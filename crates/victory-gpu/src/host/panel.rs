//! The run's numbers on the picture, in every build (`VICTORY_PANEL=1`; off
//! by default; F3 or the settings menu shows and hides it while our window
//! has the focus; the time spent recording is counted in diagnostics builds
//! only): white
//! text on a black box in the upper left corner of what is shown, so that a
//! screenshot carries them, with what it costs itself on the submitting
//! thread. Made again twice a second from the counters of
//! the frame-rate line, memory and textures; a frame itself only copies the
//! box out of a buffer in the card's memory. Copied onto the swap chain's
//! buffer, behind the title's picture: saved frames and the frame recorder
//! see the title's own.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_F3};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use super::font::{colour, colours, glyph};
use super::{Host, HostList, transition};

/// How often the numbers change.
const EVERY: Duration = Duration::from_millis(500);

/// A character's dots, and with the space beside and below it.
const GLYPH: (u32, u32) = (5, 7);
const CELL: (u32, u32) = (6, 9);
/// Characters in a line, lines, and the box's rim in dots.
const COLUMNS: u32 = 36;
const LINES: u32 = 24;
const RIM: u32 = 3;

/// The texts are put into one of these in turn: the card reads the others,
/// at most half a second old.
const UPLOADS: usize = 4;

fn asked() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::switch::on("VICTORY_PANEL"))
}

/// Whether it is shown now.
pub(super) fn shown() -> &'static AtomicBool {
    static SHOWN: OnceLock<AtomicBool> = OnceLock::new();
    SHOWN.get_or_init(|| AtomicBool::new(asked()))
}

/// F3 was pressed since the last call, with one of our windows in front.
fn pressed() -> bool {
    static DOWN: AtomicBool = AtomicBool::new(false);
    // SAFETY: a plain query.
    let down = unsafe { GetAsyncKeyState(i32::from(VK_F3)) } < 0;
    if DOWN.swap(down, Ordering::Relaxed) || !down {
        return false;
    }
    let mut process = 0;
    // SAFETY: plain queries; room for the answer.
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut process) };
    process == std::process::id()
}

/// A box's characters in a line, and lines.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Shape {
    columns: u32,
    lines: u32,
}

/// The numbers panel's box.
const PANEL: Shape = Shape { columns: COLUMNS, lines: LINES };

/// The box's size in pixels, a dot being `scale` of them each way.
const fn size(shape: Shape, scale: u32) -> (u32, u32) {
    ((shape.columns * CELL.0 + 2 * RIM) * scale, (shape.lines * CELL.1 + 2 * RIM) * scale)
}

/// Pixels to a dot for a picture that high: a 720-line screenshot of it
/// shows one and a third.
fn scale(height: u32) -> u32 {
    (height / 540).max(1)
}

/// Whether a dot of the picture of `lines` is white.
fn lit(lines: &[String], shape: Shape, x: u32, y: u32) -> bool {
    let (Some(x), Some(y)) = (x.checked_sub(RIM), y.checked_sub(RIM)) else {
        return false;
    };
    if x % CELL.0 >= GLYPH.0 || y % CELL.1 >= GLYPH.1 || x / CELL.0 >= shape.columns {
        return false;
    }
    let Some(&c) = lines.get((y / CELL.1) as usize).and_then(|l| l.as_bytes().get((x / CELL.0) as usize)) else {
        return false;
    };
    (glyph(c.to_ascii_uppercase())[(y % CELL.1) as usize] >> (GLYPH.0 - 1 - x % CELL.0)) & 1 != 0
}

/// The box as rows of `pitch` bytes.
fn painted(lines: &[String], shape: Shape, scale: u32, colours: [&[u8]; 2], pitch: usize) -> Vec<u8> {
    let (width, height) = size(shape, scale);
    let bytes = colours[0].len();
    let mut out = vec![0; pitch * height as usize];
    for y in 0..height / scale {
        let top = pitch * (y * scale) as usize;
        for x in 0..width / scale {
            let colour = colours[usize::from(lit(lines, shape, x, y))];
            for i in 0..scale {
                let at = top + (x * scale + i) as usize * bytes;
                out[at..at + bytes].copy_from_slice(colour);
            }
        }
        for i in 1..scale as usize {
            out.copy_within(top..top + pitch, top + i * pitch);
        }
    }
    out
}

/// The Fire panel's colours (sRGB): background, then what `\x01`-`\x07` in a
/// line switch to.
const PALETTE: [[u8; 3]; 8] = [
    [14, 16, 22],    // background
    [236, 238, 242], // 1 values
    [130, 138, 156], // 2 labels
    [255, 122, 40],  // 3 fire orange: titles
    [86, 222, 128],  // 4 good
    [250, 204, 64],  // 5 so-so
    [244, 84, 72],   // 6 bad
    [52, 58, 72],    // 7 rules
];

/// A line's characters, each with its colour (`\x01`-`\x07` switch it and
/// take no room; white from the start).
fn cells(line: &str) -> Vec<(u8, u8)> {
    let mut colour = 1;
    let mut out = Vec::with_capacity(line.len());
    for &c in line.as_bytes() {
        if (1..=7).contains(&c) {
            colour = c;
        } else {
            out.push((c.to_ascii_uppercase(), colour));
        }
    }
    out
}

/// The colour of a dot of the styled box (0: the background).
fn lit_styled(lines: &[Vec<(u8, u8)>], shape: Shape, x: u32, y: u32) -> u8 {
    // A fire-orange stripe down the left edge.
    if x < 1 {
        return 3;
    }
    let (Some(x), Some(y)) = (x.checked_sub(RIM), y.checked_sub(RIM)) else {
        return 0;
    };
    if x % CELL.0 >= GLYPH.0 || y % CELL.1 >= GLYPH.1 || x / CELL.0 >= shape.columns {
        return 0;
    }
    let Some(&(c, colour)) = lines.get((y / CELL.1) as usize).and_then(|l| l.get((x / CELL.0) as usize)) else {
        return 0;
    };
    if (glyph(c)[(y % CELL.1) as usize] >> (GLYPH.0 - 1 - x % CELL.0)) & 1 != 0 { colour } else { 0 }
}

/// The styled box as rows of `pitch` bytes, in `palette`'s colours.
fn painted_styled(lines: &[String], shape: Shape, scale: u32, palette: &[Vec<u8>], pitch: usize) -> Vec<u8> {
    let lines: Vec<Vec<(u8, u8)>> = lines.iter().map(String::as_str).map(cells).collect();
    let (width, height) = size(shape, scale);
    let bytes = palette[0].len();
    let mut out = vec![0; pitch * height as usize];
    for y in 0..height / scale {
        let top = pitch * (y * scale) as usize;
        for x in 0..width / scale {
            let colour = &palette[usize::from(lit_styled(&lines, shape, x, y))];
            for i in 0..scale {
                let at = top + (x * scale + i) as usize * bytes;
                out[at..at + bytes].copy_from_slice(colour);
            }
        }
        for i in 1..scale as usize {
            out.copy_within(top..top + pitch, top + i * pitch);
        }
    }
    out
}

/// Where the panel goes: the upper right corner (`VICTORY_PANEL_POS=left`:
/// the upper left, as before).
fn on_the_left() -> bool {
    static LEFT: OnceLock<bool> = OnceLock::new();
    *LEFT.get_or_init(|| std::env::var("VICTORY_PANEL_POS").is_ok_and(|v| v.eq_ignore_ascii_case("left")))
}

/// The counters read for it. They grow, and go back to 0 with the frame-rate
/// line (right behind a look of ours).
#[derive(Clone, Copy, Default)]
struct Counters([u64; COUNTERS]);

const COUNTERS: usize = 11;

impl Counters {
    fn now() -> Counters {
        use super::{CARD_CLOCK_US, COPY_BACK, PREPARING};
        #[cfg(feature = "diagnostics")]
        let recording = crate::copystat::peek(crate::copystat::C::RecordNs);
        #[cfg(not(feature = "diagnostics"))]
        let recording = 0;
        let get = |a: &std::sync::atomic::AtomicU64| a.load(Ordering::Relaxed);
        Counters([
            super::worked(),
            get(&CARD_CLOCK_US[0]),
            get(&CARD_CLOCK_US[1]),
            get(&CARD_CLOCK_US[2]),
            get(&PREPARING[3]),
            get(&COPY_BACK[0]),
            get(&COPY_BACK[1]),
            get(&crate::shadow::CARD_STATS[0]),
            crate::draw::dropped_now(),
            recording,
            crate::draw::drawn(),
        ])
    }

    /// What came since `before`, per frame.
    fn since(self, before: Counters, frames: f64) -> [f64; COUNTERS] {
        let mut out = [0.0; COUNTERS];
        for (i, out) in out.iter_mut().enumerate() {
            let (was, is) = (before.0[i], self.0[i]);
            *out = if is >= was { is - was } else { is } as f64 / frames;
        }
        out
    }
}

/// The process's memory in bytes: in physical memory, and committed
/// (private bytes).
fn process_memory() -> (u64, u64) {
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS {
        cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    // SAFETY: our own process and a sized structure.
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    (c.WorkingSetSize as u64, c.PagefileUsage as u64)
}

/// A value's colour: good at or past `good`, bad under `bad`, so-so between
/// (`higher`: more is better; else less is).
fn rate(v: f64, good: f64, bad: f64, higher: bool) -> char {
    let (good, bad) = if higher { (v >= good, v < bad) } else { (v <= good, v > bad) };
    if good {
        '\x04'
    } else if bad {
        '\x06'
    } else {
        '\x05'
    }
}

/// The settings the run was started with, as the launcher put them in the
/// environment (`apps/victory/src/play.rs`).
fn settings() -> [String; 4] {
    let var = |k: &str| std::env::var(k).unwrap_or_default().to_ascii_uppercase();
    let console = var("VICTORY_MENU_CONSOLE");
    let picture = if console == "SERIES-S" {
        format!("SERIES S {}P", var("VICTORY_MENU_S_RES"))
    } else if console == "SERIES-X" {
        match var("VICTORY_MENU_RES").as_str() {
            "1080TO1440" => "SERIES X 1080-1440".to_owned(),
            "4K" => "SERIES X 4K".to_owned(),
            _ => "SERIES X 1440P".to_owned(),
        }
    } else {
        "-".to_owned()
    };
    let dlss = match var("VICTORY_MENU_DLSS").as_str() {
        "" => "-".to_owned(),
        d => d.to_owned(),
    };
    let fg = match var("VICTORY_MENU_FRAMEGEN").as_str() {
        "" | "0" => "OFF".to_owned(),
        n => format!("{n}X {}", var("VICTORY_MENU_FG_TYPE")),
    };
    let cap = match var("VICTORY_MENU_FPS").as_str() {
        "" | "1000" => "NONE".to_owned(),
        f => f.to_owned(),
    };
    let threads = match var("VICTORY_THIN_THREADS").as_str() {
        "" => "8".to_owned(),
        t => t.to_owned(),
    };
    [picture, dlss, fg, format!("{cap}  \x02THREADS \x01{threads}")]
}

/// The text. `c`: [`Counters`] per frame, `ms` a frame's time, `worst` the
/// longest frame's, `cost` what this takes of a frame, in microseconds,
/// `cpu` the process's share of all processors, in percent.
fn text(c: &[f64; COUNTERS], ms: f64, worst: f64, cost: f64, cpu: f64, host: &Host) -> Vec<String> {
    let gb = |bytes: u64| bytes as f64 / (1u64 << 30) as f64;
    let (working, private) = process_memory();
    let [budget, used, _, shared] = host.video_memory().unwrap_or_default();
    let idle = (c[1] / 1e3).min(ms);
    let fps = 1e3 / ms.max(0.001);
    let per = crate::streamline::shown_per_frame();
    let gpu = if ms > 0.0 { (ms - idle) / ms * 100.0 } else { 0.0 };
    let vram = if budget > 0 { used as f64 / budget as f64 * 100.0 } else { 0.0 };
    let [picture, dlss, fg, cap] = settings();
    let rule = "\x07------------------------------------".to_owned();
    let shown = if crate::streamline::framegen_guarded() {
        "\x02FRAME GEN  \x05AUTO-OFF \x02(VRAM FULL)".to_owned()
    } else if per > 1 {
        format!("\x02FRAME GEN  \x04{per}X  \x02SHOWN \x04{:.1}", fps * f64::from(per))
    } else {
        "\x02FRAME GEN  \x02OFF".to_owned()
    };
    vec![
        "\x03VICTORY FIRE        \x02F3 HIDE  F1 MENU".to_owned(),
        rule.clone(),
        "\x03PERFORMANCE".to_owned(),
        format!("\x02 FPS       {}{fps:.1}  \x02FRAME \x01{ms:.1} MS", rate(fps, 25.0, 12.0, true)),
        format!("\x02 LONGEST   {}{worst:.0} MS", rate(worst, 60.0, 150.0, false)),
        format!(" {shown}"),
        rule.clone(),
        "\x03CPU".to_owned(),
        format!("\x02 PROCESS   {}{cpu:.0}%  \x02OF ALL CORES", rate(cpu, 70.0, 90.0, false)),
        format!("\x02 PREPARE   \x01{:.1} MS  \x02GPU WAIT \x01{:.1}", c[0] / 1e3, c[3] / 1e3),
        format!("\x02 COPY BACK \x01{:.1} MS  \x02UP \x01{:.0} MB", c[5] / 1e3, c[7] / 1e6),
        rule.clone(),
        "\x03GPU".to_owned(),
        format!("\x02 BUSY      {}{gpu:.0}%  \x02IDLE BEHIND \x01{:.1}", rate(gpu, 85.0, 50.0, true), c[2] / 1e3),
        format!("\x02 DRAWS     \x01{:.0}  \x02DROPPED \x01{:.0}", c[10], c[8]),
        rule.clone(),
        "\x03MEMORY".to_owned(),
        format!("\x02 RAM       \x01{:.1} GB  \x02IN USE \x01{:.1}", gb(private), gb(working)),
        format!("\x02 VRAM      {}{:.1}/{:.1} GB  \x02SHR \x01{:.1}", rate(vram, 85.0, 97.0, false), gb(used), gb(budget), gb(shared)),
        rule,
        "\x03SETTINGS".to_owned(),
        format!("\x02 PICTURE   \x01{picture}"),
        format!("\x02 DLSS      \x01{dlss}  \x02FG \x01{fg}"),
        format!("\x02 FPS CAP   \x01{cap}  \x07{cost:.0}US"),
    ]
}

/// The buffers of a box that size and format.
struct Buffers {
    shape: Shape,
    format: DXGI_FORMAT,
    scale: u32,
    pitch: u32,
    uploads: Vec<(ID3D12Resource, *mut u8)>,
    card: ID3D12Resource,
    /// The upload written last.
    turn: usize,
    /// It is not in the card's buffer yet.
    fresh: bool,
}

// SAFETY: free-threaded resources, and memory only written under the presenter's lock.
unsafe impl Send for Buffers {}

impl Buffers {
    fn new(host: &Host, shape: Shape, format: DXGI_FORMAT, scale: u32) -> Option<Buffers> {
        let (width, height) = size(shape, scale);
        let pitch = (width * colours(format)?[0].len() as u32).next_multiple_of(256);
        let bytes = u64::from(pitch) * u64::from(height);
        let uploads = (0..UPLOADS).map(|_| host.upload_buffer(bytes)).collect::<Option<Vec<_>>>()?;
        let heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_DEFAULT,
            ..Default::default()
        };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: bytes,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        let mut card: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a buffer.
        unsafe {
            host.device
                .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut card)
                .ok()?;
        }
        Some(Buffers { shape, format, scale, pitch, uploads, card: card?, turn: 0, fresh: false })
    }

    /// The Fire panel's box, in colour (`write` for a plain one).
    fn write_styled(&mut self, lines: &[String]) {
        let Some(palette) = PALETTE.iter().map(|&rgb| colour(self.format, rgb)).collect::<Option<Vec<_>>>() else {
            return;
        };
        let picture = painted_styled(lines, self.shape, self.scale, &palette, self.pitch as usize);
        self.turn = (self.turn + 1) % UPLOADS;
        // SAFETY: a mapped upload buffer of the picture's size, which the card read a second or more ago.
        unsafe { std::ptr::copy_nonoverlapping(picture.as_ptr(), self.uploads[self.turn].1, picture.len()) };
        self.fresh = true;
    }

    fn write(&mut self, lines: &[String]) {
        let Some(colours) = colours(self.format) else { return };
        let picture = painted(lines, self.shape, self.scale, colours, self.pitch as usize);
        self.turn = (self.turn + 1) % UPLOADS;
        // SAFETY: a mapped upload buffer of the picture's size, which the card read a second or more ago.
        unsafe { std::ptr::copy_nonoverlapping(picture.as_ptr(), self.uploads[self.turn].1, picture.len()) };
        self.fresh = true;
    }

    /// Records the copy of the box onto `back` (of `width` x `height`, in the
    /// state to be copied into), its upper left corner at `at`.
    fn copy(&mut self, list: &ID3D12GraphicsCommandList, back: &ID3D12Resource, at: (u32, u32), (width, height): (u32, u32)) {
        let (w, h) = size(self.shape, self.scale);
        if at.0 >= width || at.1 >= height {
            return;
        }
        // SAFETY: an open list and live resources; the box lies within both.
        unsafe {
            if std::mem::take(&mut self.fresh) {
                list.CopyResource(&self.card, &self.uploads[self.turn].0);
                list.ResourceBarrier(&[transition(&self.card, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
            }
            let from = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&self.card),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: 0,
                        Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                            Format: self.format,
                            Width: w,
                            Height: h,
                            Depth: 1,
                            RowPitch: self.pitch,
                        },
                    },
                },
            };
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(back),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
            };
            let part = D3D12_BOX { left: 0, top: 0, front: 0, right: w.min(width - at.0), bottom: h.min(height - at.1), back: 1 };
            list.CopyTextureRegion(&to, at.0, at.1, 0, &from, Some(&part));
        }
    }
}

/// The panel of a presenter.
pub(super) struct Panel {
    since: Instant,
    frames: u32,
    last: Instant,
    worst: f64,
    /// What this took since the last text.
    cost: Duration,
    before: Counters,
    lines: Vec<String>,
    changed: bool,
    buffers: Option<Buffers>,
    failed: bool,
    /// The process's processor time (100 ns units) when the text was last made.
    cpu_before: u64,
}

/// The process's processor time so far, kernel and user, in 100 ns units.
fn processor_time() -> u64 {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let mut t = [FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 }; 4];
    let [created, exited, kernel, user] = &mut t;
    // SAFETY: our own process and room for the four times.
    if unsafe { GetProcessTimes(GetCurrentProcess(), created, exited, kernel, user) } == 0 {
        return 0;
    }
    let get = |f: &FILETIME| (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime);
    get(kernel) + get(user)
}

impl Panel {
    pub(super) fn new() -> Panel {
        let now = Instant::now();
        Panel {
            since: now,
            frames: 0,
            last: now,
            worst: 0.0,
            cost: Duration::ZERO,
            before: Counters::default(),
            lines: Vec::new(),
            changed: false,
            buffers: None,
            failed: false,
            cpu_before: processor_time(),
        }
    }

    /// A frame was presented; `line`: the counters go back to 0 right behind
    /// this call. (Not shown it asks for the key's state and no more.)
    pub(super) fn frame(&mut self, line: bool) {
        if pressed() {
            shown().fetch_xor(true, Ordering::Relaxed);
        }
        if !shown().load(Ordering::Relaxed) {
            self.frames = 0;
            return;
        }
        let now = Instant::now();
        if self.frames == 0 && now - self.last > 2 * EVERY {
            // (Shown from here on.)
            (self.since, self.last, self.worst, self.before) = (now, now, 0.0, Counters::now());
            self.frames = 0;
        }
        self.frames += 1;
        self.worst = self.worst.max((now - self.last).as_secs_f64() * 1e3);
        self.last = now;
        let elapsed = now - self.since;
        if elapsed < EVERY && !(line && elapsed * 2 >= EVERY) {
            return;
        }
        let Some(host) = super::host() else { return };
        let frames = f64::from(self.frames);
        let counters = Counters::now();
        let c = counters.since(self.before, frames);
        self.before = counters;
        let cost = self.cost.as_secs_f64() * 1e6 / frames;
        let cpu_now = processor_time();
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
        let cpu = cpu_now.saturating_sub(self.cpu_before) as f64 / (elapsed.as_secs_f64() * 1e7 * cores) * 100.0;
        self.cpu_before = cpu_now;
        self.lines = text(&c, elapsed.as_secs_f64() * 1e3 / frames, self.worst, cost, cpu.min(100.0), host);
        self.changed = true;
        (self.since, self.frames, self.worst) = (now, 0, 0.0);
        self.cost = now.elapsed();
    }

    /// Records the copy of the box onto `back`, a buffer of the swap chain of
    /// that size and format in the state to be copied into.
    pub(super) fn draw(
        &mut self,
        host: &Host,
        list: &HostList,
        back: &ID3D12Resource,
        (width, height): (u32, u32),
        format: DXGI_FORMAT,
    ) {
        if !shown().load(Ordering::Relaxed) || self.lines.is_empty() || self.failed {
            return;
        }
        let began = Instant::now();
        // Not the title's: the frame recorder leaves it out.
        #[cfg(feature = "diagnostics")]
        let _ours = crate::replay::record::unrecorded();
        let scale = scale(height);
        if self.buffers.as_ref().is_none_or(|b| (b.format, b.scale) != (format, scale)) {
            // (What the card may still read stays: a picture's size changes once or twice in a run.)
            std::mem::forget(self.buffers.take());
            self.buffers = Buffers::new(host, PANEL, format, scale);
            self.failed = self.buffers.is_none();
            self.changed = true;
        }
        let Some(buffers) = &mut self.buffers else { return };
        if std::mem::take(&mut self.changed) {
            buffers.write_styled(&self.lines);
        }
        let (w, _) = size(PANEL, scale);
        let at = if on_the_left() { (0, 0) } else { (width.saturating_sub(w), 0) };
        buffers.copy(&list.list, back, at, (width, height));
        self.cost += began.elapsed();
    }
}

/// How long the start's notice stays.
const NOTICE_FOR: Duration = Duration::from_secs(30);
/// The longest notice line, in characters.
const NOTICE_COLUMNS: u32 = 52;

/// What this card does for frame generation, said at the top of the picture
/// for the first [`NOTICE_FOR`] of a run (`crate::streamline::notice`); in
/// every build, nothing without a notice.
pub(super) struct Notice {
    lines: Vec<String>,
    shape: Shape,
    since: Option<Instant>,
    buffers: Option<Buffers>,
    written: bool,
    done: bool,
}

impl Notice {
    pub(super) fn new() -> Notice {
        // The first start of a new victory.exe says first that it restarts by itself (menu.rs).
        let warmup = super::menu::warmup_seconds().map(super::menu::warmup_notice).unwrap_or_default();
        let lines: Vec<String> =
            warmup.into_iter().chain(crate::streamline::notice()).map(|l| l.to_ascii_uppercase()).collect();
        let columns = lines.iter().map(|l| l.len() as u32).max().unwrap_or(0).min(NOTICE_COLUMNS);
        let shape = Shape { columns, lines: lines.len() as u32 };
        Notice { done: lines.is_empty(), lines, shape, since: None, buffers: None, written: false }
    }

    /// Records the copy of the notice onto `back` (as [`Panel::draw`]), at
    /// the top in the middle, while it is due.
    pub(super) fn draw(&mut self, host: &Host, list: &HostList, back: &ID3D12Resource, (width, height): (u32, u32), format: DXGI_FORMAT) {
        if self.done {
            return;
        }
        let since = *self.since.get_or_insert_with(Instant::now);
        if since.elapsed() > NOTICE_FOR {
            // (Its buffers stay: the card may still read them.)
            std::mem::forget(self.buffers.take());
            self.done = true;
            return;
        }
        #[cfg(feature = "diagnostics")]
        let _ours = crate::replay::record::unrecorded();
        let scale = scale(height);
        if self.buffers.as_ref().is_none_or(|b| (b.format, b.scale) != (format, scale)) {
            std::mem::forget(self.buffers.take());
            self.buffers = Buffers::new(host, self.shape, format, scale);
            self.written = false;
            if self.buffers.is_none() {
                self.done = true;
                return;
            }
        }
        let Some(buffers) = &mut self.buffers else { return };
        if !std::mem::replace(&mut self.written, true) {
            buffers.write(&self.lines);
        }
        let (w, _) = size(self.shape, scale);
        let at = (width.saturating_sub(w) / 2, 24 * scale);
        buffers.copy(&list.list, back, at, (width, height));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every character the lines use has its own picture, and no two look
    /// alike.
    #[test]
    fn characters_differ() {
        let used: Vec<u8> = (b'0'..=b'9').chain(b'A'..=b'Z').chain(*b"./- ").collect();
        for (i, a) in used.iter().enumerate() {
            assert_ne!(glyph(*a), glyph(b'#'), "{} has a picture", *a as char);
            assert!(glyph(*a).iter().all(|row| row >> GLYPH.0 == 0));
            for b in &used[i + 1..] {
                assert_ne!(glyph(*a), glyph(*b), "{} {}", *a as char, *b as char);
            }
        }
    }

    #[test]
    fn a_box_is_painted() {
        let lines = vec!["I".to_owned(), " i".to_owned()];
        for scale in [1, 2, 4] {
            let (width, height) = size(PANEL, scale);
            let pitch = (width * 4).next_multiple_of(256) as usize;
            let colours = colours(DXGI_FORMAT_R10G10B10A2_UNORM).unwrap();
            let picture = painted(&lines, PANEL, scale, colours, pitch);
            assert_eq!(picture.len(), pitch * height as usize);
            let at = |x: u32, y: u32| &picture[y as usize * pitch + x as usize * 4..][..4];
            // The rim is black, the first letter's top row lit in its middle.
            assert_eq!(at(0, 0), colours[0]);
            assert_eq!(at((RIM + 2) * scale, RIM * scale), colours[1]);
            assert_eq!(at((RIM + 2) * scale + scale - 1, RIM * scale + scale - 1), colours[1]);
            assert_eq!(at(RIM * scale, RIM * scale), colours[0]);
            // Small letters are shown as capitals, a line and a cell on.
            assert_eq!(at((RIM + CELL.0 + 2) * scale, (RIM + CELL.1) * scale), colours[1]);
            // Nothing past a line's end.
            assert_eq!(at((RIM + CELL.0 * 2 + 2) * scale, (RIM + CELL.1) * scale), colours[0]);
        }
    }

    /// Colour marks take no room, and every Fire panel line fits the box.
    #[test]
    fn styled_lines_fit() {
        assert_eq!(cells("\x02AB\x04C"), vec![(b'A', 2), (b'B', 2), (b'C', 4)]);
        let c = [99_999.0; COUNTERS];
        let lines = [
            "\x03VICTORY FIRE        \x02F3 HIDE  F1 MENU".to_owned(),
            format!("\x02 FPS       \x04{:.1}  \x02FRAME \x01{:.1} MS", 999.9, 999.9),
            format!("\x02 PREPARE   \x01{:.1} MS  \x02GPU WAIT \x01{:.1}", c[0] / 1e3, c[3] / 1e3),
            format!("\x02 BUSY      \x04{:.0}%  \x02IDLE BEHIND \x01{:.1}", 100.0, c[2] / 1e3),
            format!("\x02 VRAM      \x04{:.1}/{:.1} GB  \x02SHR \x01{:.1}", 23.9, 23.9, 31.9),
        ];
        for line in &lines {
            assert!(cells(line).len() <= COLUMNS as usize, "{line:?}");
        }
        assert_eq!(rate(30.0, 25.0, 12.0, true), '\x04');
        assert_eq!(rate(5.0, 25.0, 12.0, true), '\x06');
        assert_eq!(rate(99.0, 85.0, 97.0, false), '\x06');
    }

    #[test]
    fn counters_that_went_back_to_nothing_count_from_there() {
        let (mut a, mut b) = (Counters::default(), Counters::default());
        (a.0[0], b.0[0]) = (10, 30);
        (a.0[1], b.0[1]) = (50, 20);
        let c = b.since(a, 10.0);
        assert_eq!((c[0], c[1]), (2.0, 2.0));
    }
}
