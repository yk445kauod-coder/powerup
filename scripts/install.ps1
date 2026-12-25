# Install a prebuilt Powerup binary. No Rust toolchain is required.
[CmdletBinding()]
param(
    [string]$Version = $env:POWERUP_VERSION,
    [string]$InstallDir = $env:POWERUP_INSTALL_DIR
)

$ErrorActionPreference = 'Stop'
$repo = if ($env:POWERUP_REPO) { $env:POWERUP_REPO } else { 'yk445kauod-coder/powerup' }

if (-not $Version) {
    $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/latest" -UseBasicParsing
    $Version = $release.tag_name
}
if (-not $Version) {
    throw 'Could not find the latest release; set POWERUP_VERSION=v0.5.0.'
}
if (-not $Version.StartsWith('v')) {
    $Version = "v$Version"
}

if ([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'X64') {
    throw "No prebuilt binary for Windows $([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture). Use a Rust build from source."
}

$asset = "powerup-$Version-x86_64-pc-windows-msvc.zip"
$base = "https://github.com/$repo/releases/download/$Version"
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("powerup-install-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $tmp | Out-Null
try {
    $zip = Join-Path $tmp $asset
    Invoke-WebRequest -Uri "$base/$asset" -OutFile $zip -UseBasicParsing

    $checksumPath = "$base/$asset.sha256"
    try {
        $checksumText = (Invoke-WebRequest -Uri $checksumPath -UseBasicParsing).Content
        $expected = (($checksumText -split '\s+')[0]).ToLowerInvariant()
        $actual = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($actual -ne $expected) {
            throw "Checksum mismatch for $asset."
        }
    } catch {
        if ($_.Exception.Message -match 'Checksum mismatch') {
            throw
        }
        Write-Warning "No checksum published for $asset; continuing."
    }

    Expand-Archive -Path $zip -DestinationPath $tmp -Force
    $binary = Join-Path $tmp 'powerup.exe'
    if (-not (Test-Path $binary)) {
        throw 'The archive did not contain powerup.exe.'
    }

    if (-not $InstallDir) {
        if (-not $env:LOCALAPPDATA) {
            throw 'LOCALAPPDATA is not set; set POWERUP_INSTALL_DIR.'
        }
        $InstallDir = Join-Path $env:LOCALAPPDATA 'Programs\Powerup'
    }
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item $binary (Join-Path $InstallDir 'powerup.exe') -Force

    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    $parts = @()
    if ($userPath) { $parts = $userPath -split ';' }
    if ($parts -notcontains $InstallDir) {
        $newPath = (@($parts) + $InstallDir) -join ';'
        [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
    }
    $env:Path = "$InstallDir;$env:Path"

    Write-Host "Installed powerup $Version to $(Join-Path $InstallDir 'powerup.exe')"
    Write-Host 'Open a new terminal, then run: powerup --version'
    & (Join-Path $InstallDir 'powerup.exe') --version
} finally {
    Remove-Item -Path $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
