# VIctory Fire 1.1 - the smart launcher's checks (Fire.cmd runs this).
# Looks at this PC (graphics card, its memory, processor, RAM), checks what makes the game
# slow or stop (wrong graphics card, timeout, page file, free RAM, GPU scheduling, battery),
# looks for a newer Fire, and writes the settings for this PC to -Out for Fire.cmd.
# Exit codes: 0 go on, 10 an update is being installed (Fire.cmd closes), 1 stop.
param(
    [string]$Mode = 'openworld',
    [string]$Victory = '',
    [string]$Here = '',
    [string]$Out = ''
)
$ErrorActionPreference = 'SilentlyContinue'
$Repo = 'HmzMoha/VIctory-Nvidia-Fire'

function Say([string]$t, [string]$c = 'Gray') { Write-Host $t -ForegroundColor $c }
function Ok([string]$t) { Say "  [ OK ] $t" Green }
function Warn([string]$t) { Say "  [ !! ] $t" Yellow }
function Bad([string]$t) { Say "  [ XX ] $t" Red }
function Tip([string]$t) { Say "         $t" DarkGray }
function Ask([string]$q) {
    Write-Host "         $q [Y/N] " -NoNewline -ForegroundColor Cyan
    if ($env:FIRE_ASSUME_NO -eq '1') { Write-Host 'n (test)'; return $false }
    try { $k = $Host.UI.RawUI.ReadKey('NoEcho,IncludeKeyDown').Character } catch { $k = 'n' }
    Write-Host $k
    return ($k -eq 'y' -or $k -eq 'Y')
}

$local = '0.0'
$verFile = Join-Path $Here 'fire-version.txt'
if (Test-Path $verFile) { $local = (Get-Content $verFile -TotalCount 1).Trim() }

Say ''
Say "  ===================  VIctory Fire $local  ===================" DarkYellow
Say ''

# ---------------------------------------------------------------- update
function Find-Update {
    if ($env:FIRE_NO_UPDATE -eq '1') { return }
    try {
        [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
        $rel = Invoke-RestMethod "https://api.github.com/repos/$Repo/releases/latest" -TimeoutSec 4 -Headers @{ 'User-Agent' = 'VIctory-Fire' }
    } catch { Tip 'Update check skipped (no connection).'; return }
    $latest = "$($rel.tag_name)".TrimStart('v', 'V')
    try { $newer = [version]$latest -gt [version]$local } catch { $newer = $false }
    if (-not $newer) { Ok "Fire is up to date ($local)."; return }
    Warn "VIctory Fire $latest is out (you have $local)."
    $asset = $rel.assets | Where-Object { $_.name -like 'VIctory-Fire-*.zip' } | Select-Object -First 1
    $root = Split-Path $Here -Parent
    $package = (Test-Path (Join-Path $root 'victory.exe')) -and $asset
    if (-not $package) { Tip "Download it from https://github.com/$Repo/releases/latest"; return }
    if (-not (Ask "Download and install it now? ($([math]::Round($asset.size / 1MB, 1)) MB)")) { return }
    $tmp = Join-Path $env:TEMP 'victory-fire-update'
    Remove-Item $tmp -Recurse -Force
    New-Item -ItemType Directory $tmp | Out-Null
    $zip = Join-Path $tmp $asset.name
    Say '         Downloading...' Cyan
    try {
        Invoke-WebRequest $asset.browser_download_url -OutFile $zip -UseBasicParsing -TimeoutSec 300 -Headers @{ 'User-Agent' = 'VIctory-Fire' }
    } catch { Bad 'The download failed; playing this version.'; return }
    if ("$($asset.digest)" -like 'sha256:*') {
        $want = "$($asset.digest)".Substring(7)
        $got = (Get-FileHash $zip -Algorithm SHA256).Hash
        if ($got -ne $want) { Bad 'The download is damaged (checksum); playing this version.'; return }
    }
    Expand-Archive $zip -DestinationPath (Join-Path $tmp 'x') -Force
    $exe = Get-ChildItem (Join-Path $tmp 'x') -Recurse -Filter 'victory.exe' | Select-Object -First 1
    if (-not $exe) { Bad 'The download has no victory.exe; playing this version.'; return }
    $new = $exe.DirectoryName
    # Fire.cmd is running: a helper copies the files once this window has closed, then starts it again.
    $cmdPid = (Get-CimInstance Win32_Process -Filter "ProcessId=$PID").ParentProcessId
    $helper = Join-Path $tmp 'install.ps1'
    @"
`$ErrorActionPreference = 'SilentlyContinue'
Wait-Process -Id $cmdPid -Timeout 60
Start-Sleep -Milliseconds 500
Copy-Item '$new\victory.exe' '$root\victory.exe' -Force
Copy-Item '$new\fire\*' '$Here' -Recurse -Force
Get-ChildItem '$new' -File | Where-Object { `$_.Name -ne 'victory.exe' } | Copy-Item -Destination '$root' -Force
Remove-Item '$Here\fire-preloaded-*.txt' -Force
Start-Process cmd.exe -ArgumentList '/c', '"$Here\Fire.cmd"'
"@ | Set-Content $helper -Encoding UTF8
    Start-Process powershell.exe -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-WindowStyle', 'Hidden', '-File', "`"$helper`""
    Ok "Fire $latest downloaded: it installs as this window closes and starts again by itself."
    exit 10
}
Say '  UPDATE' White
Find-Update
Say ''

# ---------------------------------------------------------------- this PC
Say '  THIS PC' White
$gpus = @()
$class = 'HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}'
foreach ($key in Get-ChildItem $class) {
    $p = Get-ItemProperty $key.PSPath
    if (-not $p.DriverDesc) { continue }
    $mem = $p.'HardwareInformation.qwMemorySize'
    if (-not $mem) { $mem = $p.'HardwareInformation.MemorySize' }
    if ($mem -is [byte[]]) { $mem = [BitConverter]::ToUInt32($mem, 0) }
    $id = "$($p.MatchingDeviceId)".ToUpper()
    $vendor = if ($id -match 'VEN_10DE') { 'NVIDIA' } elseif ($id -match 'VEN_1002') { 'AMD' } elseif ($id -match 'VEN_8086') { 'Intel' } else { 'Other' }
    $gpus += [pscustomobject]@{ Name = "$($p.DriverDesc)"; Vram = [double]$mem / 1GB; Vendor = $vendor }
}
$smi = (& nvidia-smi --query-gpu=name,memory.total --format=csv,noheader,nounits 2>$null) | Select-Object -First 1
if ($smi) {
    $n, $m = $smi -split ',\s*'
    $g = $gpus | Where-Object { $_.Vendor -eq 'NVIDIA' } | Select-Object -First 1
    if ($g) { $g.Vram = [double]$m / 1024 } else { $gpus += [pscustomobject]@{ Name = $n; Vram = [double]$m / 1024; Vendor = 'NVIDIA' } }
}
$gpu = $gpus | Where-Object { $_.Vendor -eq 'NVIDIA' } | Sort-Object Vram -Descending | Select-Object -First 1
if (-not $gpu) { $gpu = $gpus | Where-Object { $_.Vendor -eq 'AMD' } | Sort-Object Vram -Descending | Select-Object -First 1 }
if (-not $gpu) { $gpu = $gpus | Sort-Object Vram -Descending | Select-Object -First 1 }
$vram = if ($gpu) { [math]::Round($gpu.Vram) } else { 0 }
$rtx = 0
if ($gpu.Name -match 'RTX\s*(\d)0\d0') { $rtx = [int]$Matches[1] }
elseif ($gpu.Name -match 'RTX') { $rtx = 3 }

$cpu = Get-CimInstance Win32_Processor
$cores = ($cpu | Measure-Object NumberOfCores -Sum).Sum
$logical = ($cpu | Measure-Object NumberOfLogicalProcessors -Sum).Sum
$os = Get-CimInstance Win32_OperatingSystem
$ram = [math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB)
$freeRam = [math]::Round($os.FreePhysicalMemory / 1MB, 1)

if ($gpu) { Ok ("Graphics: {0}, {1} GB" -f $gpu.Name, $vram) } else { Bad 'No graphics card found.' }
Ok ("Processor: {0} ({1} cores, {2} threads)" -f "$(($cpu | Select-Object -First 1).Name)".Trim(), $cores, $logical)
Ok "RAM: $ram GB"
Say ''

# ---------------------------------------------------------------- checks
Say '  CHECKS' White
$problems = 0
if (-not $gpu -or $gpu.Vendor -ne 'NVIDIA') {
    Warn 'Fire is made for NVIDIA RTX cards: DLSS and frame generation stay off on this card.'
    $problems++
} elseif ($rtx -eq 0) {
    Warn 'GTX card: no DLSS. Fire runs it without DLSS and frame generation.'
} else { Ok "NVIDIA RTX $($rtx)0 series: DLSS ready." }

# Windows: the game's program on the high-performance card (Settings > Display > Graphics).
if ($Victory -and (Test-Path $Victory)) {
    $full = (Resolve-Path $Victory).Path
    $prefs = 'HKCU:\Software\Microsoft\DirectX\UserGpuPreferences'
    if (-not (Test-Path $prefs)) { New-Item $prefs -Force | Out-Null }
    if ((Get-ItemProperty $prefs).$full -ne 'GpuPreference=2;') {
        New-ItemProperty $prefs -Name $full -Value 'GpuPreference=2;' -PropertyType String -Force | Out-Null
        Ok 'victory.exe set to the high-performance graphics card in Windows.'
    } else { Ok 'victory.exe runs on the high-performance graphics card.' }
}

$gd = Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers'
if ([int]$gd.TdrDelay -ge 10) { Ok 'GPU timeout (TDR) is 10 s.' } else {
    Warn 'GPU timeout (TDR) is 2 s: heavy loads can reset the card and close the game.'
    $problems++
    if (Ask 'Fix it now? (asks for administrator, then restart Windows)') {
        Start-Process cmd.exe -ArgumentList '/c', "`"$Here\Set-TdrDelay-10s.cmd`"" -Verb RunAs -Wait
        Tip 'Restart Windows before playing for it to count.'
    }
}
if ($rtx -ge 4 -and [int]$gd.HwSchMode -ne 2) {
    Warn 'Hardware-accelerated GPU scheduling is off: DLSS frame generation needs it.'
    Tip 'Settings > System > Display > Graphics > Change default graphics settings > turn it on, restart.'
    $problems++
}

$commit = [math]::Round($os.TotalVirtualMemorySize / 1MB)
$want = $ram + 16
if ($commit -lt $want) {
    Warn "Page file too small: RAM + page file is $commit GB; the game wants $want GB or more."
    Tip 'System > About > Advanced system settings > Performance > Settings > Advanced > Virtual memory:'
    Tip 'untick Automatically, pick your fastest SSD, Custom size 16384 to 32768 MB, Set, OK, restart.'
    $problems++
} else { Ok "Memory with page file: $commit GB." }

if ($freeRam -lt 6) {
    Warn "Only $freeRam GB RAM free. These use the most:"
    Get-Process | Where-Object { $_.Id -ne $PID } | Sort-Object WorkingSet64 -Descending | Select-Object -First 5 | ForEach-Object {
        Tip ("{0,-28} {1,6:N1} GB" -f $_.ProcessName, ($_.WorkingSet64 / 1GB))
    }
    $problems++
    if (Get-Process vmmem, vmmemWSL) {
        if (Ask 'WSL / Docker (vmmem) is running. Shut it down for this session?') { & wsl.exe --shutdown; Ok 'WSL shut down.' }
    }
    Tip 'Close browsers, Discord and other apps before playing.'
} else { Ok "Free RAM: $freeRam GB." }

$battery = Get-CimInstance Win32_Battery
if ($battery -and @(2, 6, 7, 8, 9) -notcontains [int]$battery.BatteryStatus) {
    Warn 'The laptop is on battery: plug it in, the card and processor run much slower on battery.'
    $problems++
}
if ($ram -le 16) { Tip '16 GB RAM: long missions may slow down or crash; Fire-LowMemory helps there, 32 GB fixes it.' }
Say ''

# ---------------------------------------------------------------- settings for this PC
$a = @('--series-s')
$name = ''
$dlssOk = $gpu -and $gpu.Vendor -eq 'NVIDIA' -and $rtx -ge 2
if ($Mode -eq 'lowmem') {
    $a += '--dlss', 'off', '--set', 'VICTORY_TEXTURE_ROOM_PERCENT=50', '--set', 'VICTORY_TEXTURE_MAX_DIM=512', '--set', 'VICTORY_TEXTURE_MAX_DIM_AUX=256', '--set', 'VICTORY_TEXTURE_PRESSURE_CAP=75', '--set', 'VICTORY_AMBIENT_SPECULAR=', '--set', 'VICTORY_WATER_LIGHT=0'
    $name = 'low memory, DLSS off, no frame generation'
} else {
    $dlss = if (-not $dlssOk) { 'off' } elseif ($vram -ge 10) { 'quality' } elseif ($vram -ge 8) { 'balanced' } else { 'performance' }
    $a += '--dlss', $dlss
    $fg = ''
    if ($Mode -eq 'openworld' -and $dlssOk -and $vram -ge 6) {
        $times = if ($rtx -ge 5) { 3 } else { 2 }
        $type = if ($rtx -ge 4) { 'dlss' } else { 'fsr' }
        if ($type -eq 'fsr') { $times = 2 }
        $a += '--framegen', "$times", '--fg-type', $type
        $fg = ", frame generation $($times)x ($($type.ToUpper()))"
    }
    $name = "DLSS $dlss$fg"
    if ($Mode -eq 'mission') { $name += ', no frame generation (missions)' }
}
$fps = if ($env:FIRE_FPS) { $env:FIRE_FPS } else { '30' }
$a += '--fps', $fps
$threads = if ($cores -le 10) { 4 } elseif ($cores -le 14) { 6 } else { 0 }
if ($threads -gt 0) { $a += '--set', "VICTORY_THIN_THREADS=$threads" }
if ($gpu -and $gpu.Vendor -eq 'NVIDIA' -and $gpu.Name -match 'RTX\s*\d{4}') { $a += '--set', "VICTORY_ADAPTER=$($Matches[0])" }

Say '  SETTINGS FOR THIS PC' White
Ok "Series S picture, $name, rendering capped at $fps (the game's own rate)$(if ($threads) { ", $threads list threads" })."
if ($Mode -eq 'openworld' -and $a -contains '--framegen') { Tip 'If the card''s memory fills up (big scenes), frame generation turns off by itself and back on later.' }
if ($problems -gt 0) { Say ''; Warn "$problems thing(s) above slow the game down or can stop it: fix them for the best result." }
Say ''

$quoted = ($a | ForEach-Object { if ($_ -match '\s') { "`"$_`"" } else { $_ } }) -join ' '
$md5 = [Security.Cryptography.MD5]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes(($a -join ' ')))
$key = $Mode + '-' + (($md5[0..3] | ForEach-Object { $_.ToString('x2') }) -join '')
@(
    "set `"FIRE_ARGS=$quoted`"",
    "set `"FIRE_KEY=$key`""
) | Set-Content $Out -Encoding ASCII
exit 0
