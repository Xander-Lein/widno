[CmdletBinding()]
param(
    [string]$Directory = (Join-Path $env:USERPROFILE 'Pictures\Wallpapers'),
    [int]$Runs = 10,
    [string]$WidnoBinary = (Join-Path $PSScriptRoot '..\target\release\widno.exe'),
    [Parameter(Mandatory)]
    [string]$TowavueBinary,
    [int]$TimeoutSeconds = 15,
    [string]$Output = (Join-Path $PSScriptRoot '..\artifacts\benchmark-wallpapers.csv')
)

$ErrorActionPreference = 'Stop'
$python = Get-Command python -ErrorAction SilentlyContinue
if (-not $python) {
    throw 'Python 3 is required for the visual benchmark.'
}

foreach ($path in @($Directory, $WidnoBinary, $TowavueBinary)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Path does not exist: $path"
    }
}

$helper = Join-Path $PSScriptRoot 'benchmark_wallpapers_visual.py'
$outputPath = if ([IO.Path]::IsPathRooted($Output)) {
    $Output
} else {
    Join-Path (Get-Location) $Output
}
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $outputPath) | Out-Null
& $python.Source $helper `
    --directory (Resolve-Path -LiteralPath $Directory).Path `
    --widno (Resolve-Path -LiteralPath $WidnoBinary).Path `
    --towavue (Resolve-Path -LiteralPath $TowavueBinary).Path `
    --runs $Runs `
    --timeout $TimeoutSeconds `
    --output $outputPath
if ($LASTEXITCODE -ne 0) {
    throw "Visual benchmark failed with exit code $LASTEXITCODE."
}
