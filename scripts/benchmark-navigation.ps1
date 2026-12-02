[CmdletBinding()]
param(
    [string]$Binary = '',
    [Parameter(Mandatory)]
    [string]$File,
    [int]$Runs = 5,
    [int]$TimeoutSeconds = 10,
    [ValidateSet('Left', 'Right')]
    [string]$Direction = 'Right'
)

$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($Binary)) {
    $Binary = Join-Path $PSScriptRoot '..\target\release\widno.exe'
}
$binaryPath = (Resolve-Path -LiteralPath $Binary).Path
$resolvedPath = (Resolve-Path -LiteralPath $File).Path
$timingPath = Join-Path $env:TEMP 'widno-load-times.csv'
$env:WIDNO_LOAD_TIMING = '1'
$sendKey = if ($Direction -eq 'Left') { '{LEFT}' } else { '{RIGHT}' }
$shell = New-Object -ComObject WScript.Shell

function Get-TimingSamples {
    param([string]$Path)

    @(Get-Content -LiteralPath $Path | ForEach-Object {
        $columns = $_ -split ','
        [pscustomobject]@{
            Timestamp = [long]$columns[0]
            Milliseconds = [int]$columns[1]
            Kind = $columns[2]
        }
    })
}

function Get-Percentile {
    param(
        [int[]]$Values,
        [double]$Percentile
    )

    if ($Values.Count -eq 0) {
        throw 'Cannot calculate a percentile without samples'
    }

    $sorted = @($Values | Sort-Object)
    $rank = [math]::Ceiling($sorted.Count * $Percentile / 100) - 1
    $index = [math]::Max(0, [math]::Min($rank, $sorted.Count - 1))
    return $sorted[$index]
}

$navigationValues = @()
for ($run = 1; $run -le $Runs; $run++) {
    Remove-Item -LiteralPath $timingPath -Force -ErrorAction SilentlyContinue
    $process = Start-Process -FilePath $binaryPath `
        -ArgumentList @("`"$resolvedPath`"") -PassThru

    Start-Sleep -Milliseconds 2000
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    $samples = @()
    while ($samples.Count -lt 1 -and (Get-Date) -lt $deadline) {
        if (Test-Path -LiteralPath $timingPath) {
            $samples = @(Get-TimingSamples -Path $timingPath)
        }
        if ($samples.Count -lt 1) {
            Start-Sleep -Milliseconds 50
        }
    }

    if ($samples.Count -lt 1) {
        if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
        throw "Widno did not produce the first-load timing sample for run $run"
    }

    if (-not $shell.AppActivate($process.Id)) {
        if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
        throw "Could not focus Widno before navigation run $run"
    }
    $shell.SendKeys($sendKey)

    do {
        Start-Sleep -Milliseconds 50
        $samples = @(Get-TimingSamples -Path $timingPath)
    } while ($samples.Count -lt 2 -and (Get-Date) -lt $deadline)

    if ($samples.Count -lt 2) {
        if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
        throw "Widno did not produce navigation timing for run $run"
    }

    $navigationValues += $samples[1].Milliseconds
    if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
}

[pscustomobject]@{
    File = Split-Path -Leaf $resolvedPath
    Direction = $Direction
    Samples = $navigationValues.Count
    P50Ms = Get-Percentile -Values $navigationValues -Percentile 50
    P95Ms = Get-Percentile -Values $navigationValues -Percentile 95
    MinMs = ($navigationValues | Measure-Object -Minimum).Minimum
    MaxMs = ($navigationValues | Measure-Object -Maximum).Maximum
} | Format-Table -AutoSize
Write-Output "Raw samples: $timingPath"
