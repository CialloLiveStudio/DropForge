param([string]$GodotConsole = "godot_console", [switch]$SkipShowcase, [switch]$Web)
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
$project = Join-Path $root "godot"
$console = & (Join-Path $PSScriptRoot "resolve-godot.ps1") $GodotConsole

function Invoke-Checked {
    param([string]$File, [string[]]$Arguments)
    & $File @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$File failed with exit code $LASTEXITCODE." }
}

if (!(Get-Command cargo -ErrorAction SilentlyContinue)) { $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path" }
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
    # Allow the opening BallReady cue to finish before checking native teardown.
    Invoke-Checked $console @("--headless", "--path", $project, "--max-fps", "60", "--quit-after", "120")
    if (!$SkipShowcase -and !$Web) {
        Invoke-Checked $console @("--path", $project, "--audio-driver", "Dummy", "--resolution", "720x1040", "--fixed-fps", "60", "--script", "res://scripts/showcase.gd")
    }
    New-Item -ItemType Directory -Force dist/windows | Out-Null
    Invoke-Checked $console @("--headless", "--path", $project, "--export-release", "Windows Desktop")
    if ($Web) {
        Invoke-Checked 'powershell' @('-NoProfile','-ExecutionPolicy','Bypass','-File',(Join-Path $PSScriptRoot 'build-web.ps1'),'-GodotConsole',$GodotConsole)
        if (!$SkipShowcase) {
            Invoke-Checked $console @("--headless", "--path", $project, "--script", "res://scripts/showcase.gd")
        }
    }
} finally {
    Pop-Location
}
