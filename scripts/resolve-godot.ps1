param([Parameter(Mandatory = $true)][string]$Command)
$ErrorActionPreference = "Stop"
$application = Get-Command $Command -CommandType Application -ErrorAction SilentlyContinue
if ($application) { return $application[0].Source }
$link = Join-Path $env:LOCALAPPDATA "Microsoft/WinGet/Links/$Command.exe"
if (Test-Path -LiteralPath $link -PathType Leaf) { return $link }
throw "Could not locate $Command on PATH or in the WinGet links directory."
