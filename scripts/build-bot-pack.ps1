[CmdletBinding()]
param(
    [string]$Version = "1.0.0",
    [string]$PackDir = "bots/GrimForge-Pack",
    [string]$OutDir = "dist",
    [switch]$InPlace,
    [string]$Changelog = "Safe Speedup Pack: optimized ExitCombatBeforeQuest, capped BotDelay/SkillDelay, trimmed excessive CmdDelay, and removed Originals duplicates."
)

$ErrorActionPreference = "Stop"
$RootDir = Split-Path -Parent $PSScriptRoot
Set-Location $RootDir

$ScriptArgs = @(
    (Join-Path $PSScriptRoot "optimize_bot_pack.py"),
    "--pack-dir", $PackDir,
    "--out-dir", $OutDir,
    "--version", $Version,
    "--changelog", $Changelog
)
if ($InPlace) {
    $ScriptArgs += "--in-place"
}

Write-Host "==> Running GrimForge-Pack Safe Speedup Optimizer (v$Version)..."
& python @ScriptArgs
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

Write-Host ""
Write-Host "Ready to publish to GitHub Release tag 'bot-pack-latest':"
Write-Host "  1. dist/GrimForge-Pack.zip"
Write-Host "  2. dist/pack-manifest.json"
Write-Host "Tip: Keep the 'bot-pack-latest' release marked as Pre-release (or unchecked 'Set as the latest release') so the app binary updater stays on v*."
