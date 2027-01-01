[CmdletBinding()]
param(
    [switch]$Quiet
)

# SPINE Anti-Sycophancy Reality Gateway & HUD Launcher
# Starts the high-performance Rust Gateway on :8080 and React 19 HUD on :3333

if (-not $Quiet) {
    Write-Host "==========================================================" -ForegroundColor Cyan
    Write-Host " 🛡️ Starting SPINE Anti-Sycophancy Reality Gateway & HUD" -ForegroundColor Cyan
    Write-Host "==========================================================" -ForegroundColor Cyan
}

$baseDir = if ($PSScriptRoot) { $PSScriptRoot } else { "." }
$binDir = Join-Path $baseDir "bin"
$binPath = Join-Path $binDir "spine.exe"
$releaseBin = Join-Path $baseDir "backend\target\release\spine-gateway.exe"
$debugBin = Join-Path $baseDir "backend\target\debug\spine-gateway.exe"

if (-not (Test-Path $binDir)) {
    New-Item -ItemType Directory -Path $binDir -Force | Out-Null
}

# Resolve the best available binary (release prioritized) with Windows atomic hot-swap
$staleGatewayBin = Join-Path $binDir "spine-gateway.exe"
if (Test-Path $staleGatewayBin) {
    Remove-Item $staleGatewayBin -Force -ErrorAction SilentlyContinue
}
if (Test-Path $releaseBin) {
    $needsCopy = (-not (Test-Path $binPath)) -or ((Get-FileHash $releaseBin).Hash -ne (Get-FileHash $binPath).Hash)
    if ($needsCopy) {
        try {
            if (Test-Path $binPath) {
                Get-ChildItem "$binDir\*.old*" -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue
                $oldPath = "$binPath.old.$([DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds())"
                Move-Item -Path $binPath -Destination $oldPath -Force -ErrorAction SilentlyContinue
            }
            Copy-Item $releaseBin $binPath -Force -ErrorAction SilentlyContinue
            Get-ChildItem "$binDir\*.old*" -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue
        } catch {}
    }
} elseif (Test-Path $binPath) {
    # Existing bin\spine.exe is ready
} elseif (Test-Path $debugBin) {
    try {
        Copy-Item $debugBin $binPath -Force -ErrorAction SilentlyContinue
    } catch {}
} elseif (-not (Test-Path $binPath)) {
    if (-not $Quiet) { Write-Host "Compiling SPINE backend binary (release)..." -ForegroundColor Yellow }
    cargo build --release --manifest-path (Join-Path $baseDir "backend\Cargo.toml")
    try {
        Copy-Item $releaseBin $binPath -Force -ErrorAction SilentlyContinue
    } catch {}
}

$exeToRun = if (Test-Path $binPath) { $binPath } elseif (Test-Path $releaseBin) { $releaseBin } elseif (Test-Path $debugBin) { $debugBin } else { "spine.exe" }

# Credentials are loaded from %USERPROFILE%\.spine\.env first (outside the git repo)
# with fallback to local .env if present; never duplicate backend\.env into the repo root.

# Start Rust Gateway on port 8080 if not already listening
$port8080 = Get-NetTCPConnection -LocalPort 8080 -State Listen -ErrorAction SilentlyContinue
if (-not $port8080) {
    if (-not $Quiet) { Write-Host "`n[1/2] Launching Rust Reality Gateway on http://127.0.0.1:8080 ..." -ForegroundColor Green }
    $cim = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{
        CommandLine = "`"$exeToRun`""
        CurrentDirectory = $baseDir
    } -ErrorAction SilentlyContinue
    if (-not $cim -or $cim.ReturnValue -ne 0) {
        $windowStyle = if ($Quiet) { "Hidden" } else { "Minimized" }
        Start-Process -FilePath $exeToRun -WorkingDirectory $baseDir -WindowStyle $windowStyle
    }
    Start-Sleep -Seconds 2
} else {
    if (-not $Quiet) { Write-Host "`n[1/2] Rust Reality Gateway already listening on http://127.0.0.1:8080" -ForegroundColor Green }
}

# Start React 19 HUD on port 3333 if not already listening
$port3333 = Get-NetTCPConnection -LocalPort 3333 -State Listen -ErrorAction SilentlyContinue
if (-not $port3333) {
    if (-not $Quiet) { Write-Host "[2/2] Launching React 19 / TypeScript HUD on http://localhost:3333 ..." -ForegroundColor Green }
    $frontWindowStyle = if ($Quiet) { "Hidden" } else { "Minimized" }
    $frontDir = Join-Path $baseDir "frontend"
    Start-Process -FilePath "powershell.exe" -ArgumentList @("-NoProfile", "-Command", "`"npm run dev -- --host 127.0.0.1 --port 3333`"") -WorkingDirectory $frontDir -WindowStyle $frontWindowStyle
    Start-Sleep -Seconds 2
} else {
    if (-not $Quiet) { Write-Host "[2/2] React 19 / TypeScript HUD already active on http://localhost:3333" -ForegroundColor Green }
}

if (-not $Quiet) {
    Start-Process "http://localhost:3333"
    Write-Host "`n[ACTIVE] SPINE HUD is open at http://localhost:3333" -ForegroundColor Cyan
    Write-Host "To stop services at any time, run: .\stop.bat`n" -ForegroundColor Yellow
}
