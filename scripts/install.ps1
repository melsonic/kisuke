#Requires -Version 5.1
[CmdletBinding()]
param(
    [Parameter(Mandatory, Position = 0)]
    [ValidatePattern('\A[A-Za-z0-9][A-Za-z0-9-]*/(?!\.{1,2}\z)[A-Za-z0-9_.-]+\z')]
    [string]$Repository
)

$ErrorActionPreference = 'Stop'
$architecture = $env:PROCESSOR_ARCHITEW6432
if (-not $architecture) { $architecture = $env:PROCESSOR_ARCHITECTURE }
if ($env:OS -ne 'Windows_NT' -or $architecture -ne 'AMD64') {
    throw 'The Windows Kisuke binary requires Windows x86-64.'
}

$asset = 'devlab-windows-x86_64.exe'
$release = Invoke-RestMethod -UseBasicParsing -TimeoutSec 30 -Headers @{ Accept = 'application/vnd.github+json' } `
    -Uri "https://api.github.com/repos/$Repository/releases/latest"
$tag = $release.tag_name
if ($tag -cnotmatch '\Av[0-9]+\.[0-9]+\.[0-9]+\z') {
    throw "Could not resolve a stable Kisuke release for $Repository."
}
$downloads = "https://github.com/$Repository/releases/download/$tag"

$directory = $env:DEVLAB_INSTALL_DIR
if (-not $directory) {
    $directory = Join-Path $env:LOCALAPPDATA 'DevLab\bin'
}
$directory = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($directory)
$destination = Join-Path $directory 'devlab.exe'
New-Item -ItemType Directory -Force -Path $directory | Out-Null
$stage = Join-Path $directory ('.devlab-install-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $stage | Out-Null

try {
    $manifest = Join-Path $stage 'SHA256SUMS'
    Invoke-WebRequest -UseBasicParsing -TimeoutSec 30 -Uri "$downloads/SHA256SUMS" -OutFile $manifest
    $pattern = '\A([0-9a-fA-F]{64})  ' + [regex]::Escape($asset) + '\z'
    $checksums = @(Get-Content -LiteralPath $manifest | Select-String -Pattern $pattern)
    if ($checksums.Count -ne 1) { throw "Missing or invalid SHA-256 checksum for $asset." }
    $expected = $checksums[0].Matches[0].Groups[1].Value

    $download = Join-Path $stage 'devlab.exe'
    Invoke-WebRequest -UseBasicParsing -TimeoutSec 300 -Uri "$downloads/$asset" -OutFile $download
    if ((Get-FileHash -Algorithm SHA256 -LiteralPath $download).Hash -ne $expected) {
        throw "SHA-256 check failed for $asset."
    }

    if ([IO.File]::Exists($destination)) {
        [IO.File]::Replace($download, $destination, [NullString]::Value)
    } else {
        [IO.File]::Move($download, $destination)
    }
    Write-Output "Installed Kisuke $tag at $destination"
} finally {
    Remove-Item -LiteralPath $stage -Recurse -Force
}
