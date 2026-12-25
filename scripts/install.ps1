# Install a prebuilt Tricks binary. No Rust toolchain is required.
[CmdletBinding()]
param(
    [string]$Version = $env:TRICK_VERSION,
    [string]$InstallDir = $env:TRICK_INSTALL_DIR
)

$ErrorActionPreference = 'Stop'
$repo = if ($env:TRICK_REPO) { $env:TRICK_REPO } else { 'yk445kauod-coder/tricks' }

if (-not $Version) {
    $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/latest" -UseBasicParsing
    $Version = $release.tag_name
}
if (-not $Version) {
    throw 'Could not find the latest release; set TRICK_VERSION=v0.1.1.'
}
if (-not $Version.StartsWith('v')) {
    $Version = "v$Version"
}

if ([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'X64') {
    throw "No prebuilt binary for Windows $([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture). Use a Rust build from source."
}

$asset = "trick-$Version-x86_64-pc-windows-msvc.zip"
$base = "https://github.com/$repo/releases/download/$Version"
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("trick-install-" + [guid]::NewGuid().ToString('N'))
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
    $binary = Join-Path $tmp 'trick.exe'
    if (-not (Test-Path $binary)) {
        throw 'The archive did not contain trick.exe.'
    }

    if (-not $InstallDir) {
        if (-not $env:LOCALAPPDATA) {
            throw 'LOCALAPPDATA is not set; set TRICK_INSTALL_DIR.'
        }
        $InstallDir = Join-Path $env:LOCALAPPDATA 'Programs\Tricks'
    }
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item $binary (Join-Path $InstallDir 'trick.exe') -Force

    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    $parts = @()
    if ($userPath) { $parts = $userPath -split ';' }
    if ($parts -notcontains $InstallDir) {
        $newPath = (@($parts) + $InstallDir) -join ';'
        [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
    }
    $env:Path = "$InstallDir;$env:Path"

    Write-Host "Installed trick $Version to $(Join-Path $InstallDir 'trick.exe')"
    Write-Host 'Open a new terminal, then run: trick --version'
    & (Join-Path $InstallDir 'trick.exe') --version
} finally {
    Remove-Item -Path $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
