<#
.SYNOPSIS
  Checks that the Rust calculator gives the Lua's numbers for real builds.
.DESCRIPTION
  Rebuilds pob-cli and pob-compare if their sources changed (a no-op otherwise), then compares
  each build's Lua mainOutput with the Rust output and with the stats saved in the file.
  Defaults to the builds in Documents\Path of Building (PoE2)\Builds.
.EXAMPLE
  .\tools\compare-builds.ps1
.EXAMPLE
  .\tools\compare-builds.ps1 -Quiet -Stat TotalDPS,Life "C:\builds\spark"
.EXAMPLE
  .\tools\compare-builds.ps1 -LuaRoot C:\pob-release   # a folder holding src\ and runtime\
#>
param(
    [Parameter(ValueFromRemainingArguments)] [string[]] $Path,
    [string] $LuaRoot,
    [string[]] $Stat,
    [int] $Limit = 25,
    [switch] $Quiet,
    [switch] $NoBuild
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $repo 'target' }
if (-not $Path) { $Path = @(Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'Path of Building (PoE2)\Builds') }

if (-not $NoBuild) {
    cargo build --release --quiet -p pob-cli -p pob-compare --manifest-path (Join-Path $repo 'Cargo.toml') --target-dir $target
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
}

$arguments = @('--limit', $Limit)
if ($LuaRoot) { $arguments += @('--lua-root', $LuaRoot) }
if ($Stat) { $arguments += @('--stat', ($Stat -join ',')) }
if ($Quiet) { $arguments += '--quiet' }
& (Join-Path $target 'release\pob-compare.exe') @arguments @Path
exit $LASTEXITCODE
