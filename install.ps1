param([string]$BinDir = "$env:LOCALAPPDATA\Spinfetch\bin", [switch]$NoPath)
$ErrorActionPreference = 'Stop'
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'Install Rust, Cargo and Visual Studio C++ Build Tools first.'
}
Push-Location $PSScriptRoot
try {
    cargo build --release --locked --target-dir target
    if ($LASTEXITCODE -ne 0) { throw 'Cargo build failed' }
    $base = if ($env:XDG_CONFIG_HOME -and [IO.Path]::IsPathRooted($env:XDG_CONFIG_HOME)) { $env:XDG_CONFIG_HOME } else { $env:APPDATA }
    $conf = Join-Path $base 'spinfetch'
    New-Item -ItemType Directory -Force -Path $BinDir, $conf | Out-Null
    Copy-Item 'target\release\spinfetch.exe' (Join-Path $BinDir 'spinfetch.exe') -Force
    $file = Join-Path $conf 'config.toml'
    if (-not (Test-Path -LiteralPath $file)) { Copy-Item 'config.toml' $file }
    if (-not $NoPath) {
        $path = [Environment]::GetEnvironmentVariable('Path', 'User')
        if (($path -split ';') -notcontains $BinDir) {
            [Environment]::SetEnvironmentVariable('Path', ("$path;$BinDir").TrimStart(';'), 'User')
        }
        if (($env:Path -split ';') -notcontains $BinDir) { $env:Path += ";$BinDir" }
    }
    Write-Host "Installed $BinDir\spinfetch.exe"
} finally { Pop-Location }
