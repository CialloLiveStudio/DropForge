param([string]$GodotConsole = "godot_console", [switch]$SkipShowcase)
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
$project = Join-Path $root "godot"
$console = & (Join-Path $PSScriptRoot "resolve-godot.ps1") $GodotConsole

function Invoke-Checked {
    param([string]$File, [string[]]$Arguments)
    & $File @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$File failed with exit code $LASTEXITCODE." }
}

Push-Location $root
try {
    $version = Invoke-Checked $console @("--version")
    if ($version -notmatch '^4\.7\.2\.stable') { throw "Godot 4.7.2 is required. Found $version." }
    Write-Output $version
    Invoke-Checked "cargo" @("build", "--release", "--locked", "-p", "drop-forge-extension")
    Copy-Item "target/release/drop_forge_extension.dll" "godot/native/drop_forge_extension.dll" -Force
    # Isolate asset import from native extension teardown in the headless editor.
    Invoke-Checked $console @("--headless", "--path", $project, "--recovery-mode", "--import")
    Invoke-Checked $console @("--headless", "--path", $project, "--check-only", "--script", "res://scripts/main.gd")
    Invoke-Checked $console @("--headless", "--path", $project, "--quit-after", "10")
    if (!$SkipShowcase) {
        Invoke-Checked $console @("--path", $project, "--audio-driver", "Dummy", "--resolution", "640x360", "--fixed-fps", "30", "--script", "res://scripts/showcase.gd")
    }
} finally {
    Pop-Location
}
