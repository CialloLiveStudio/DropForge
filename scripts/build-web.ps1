param(
    [string]$Emsdk = "$env:USERPROFILE\tools\emsdk",
    [string]$Toolchain = "nightly-2026-11-21",
    [string]$GodotConsole = "godot_console"
)
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
$console = & (Join-Path $PSScriptRoot "resolve-godot.ps1") $GodotConsole
Push-Location $root
try {
    $env:Path = "$env:USERPROFILE\.cargo\bin;$Emsdk\upstream\emscripten;$env:Path"
    $env:CARGO_TARGET_WASM32_UNKNOWN_EMSCRIPTEN_LINKER = Join-Path $Emsdk "upstream/emscripten/emcc.bat"
    $env:RUSTUP_TOOLCHAIN = $Toolchain
    $env:EM_CONFIG = Join-Path $Emsdk "upstream/emscripten_config"
    $env:EM_NODE_JS = (Get-ChildItem "$Emsdk/node/*/node.exe" | Select-Object -Last 1).FullName
    $env:EMSDK_PYTHON = (Get-ChildItem "$Emsdk/python/*/python.exe" | Select-Object -Last 1).FullName
    $env:CARGO_TARGET_WASM32_UNKNOWN_EMSCRIPTEN_RUSTFLAGS = "-Z unstable-options -C panic=immediate-abort"
    $env:CARGO_UNSTABLE_BUILD_STD = "std,panic_abort"
    # Rebuild libstd with the extension's abort ABI. Use the SDK's environment in the child shell.
    $command = 'call "{0}\emsdk_env.bat" && set "EMSDK_PYTHON={1}" && cargo build -p drop-forge-extension --target wasm32-unknown-emscripten --no-default-features --features web --release' -f $Emsdk,$env:EMSDK_PYTHON
    & cmd /d /c $command
    if ($LASTEXITCODE) { throw "Emscripten build failed ($LASTEXITCODE)" }
    Copy-Item target/wasm32-unknown-emscripten/release/drop_forge_extension.wasm godot/native/ -Force
    if (Test-Path (Join-Path $env:APPDATA "Godot/export_templates/4.7.2.stable/web_dlink_nothreads_release.zip")) {
        New-Item -ItemType Directory -Force dist/web | Out-Null
        & $console --headless --path godot --export-release Web
        if ($LASTEXITCODE) { throw "Godot Web export failed ($LASTEXITCODE)" }
    } else { Write-Output "Web extension built. The Godot Web export template is unavailable." }
} finally { Pop-Location }
