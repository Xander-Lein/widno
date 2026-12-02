[CmdletBinding()]
param(
    [string]$Binary = '',
    [Parameter(Mandatory)]
    [string[]]$File,
    [int]$Runs = 5,
    [int]$TimeoutSeconds = 10
)

$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($Binary)) {
    $Binary = Join-Path $PSScriptRoot '..\target\release\widno.exe'
}
$binaryPath = (Resolve-Path -LiteralPath $Binary).Path
$timingPath = Join-Path $env:TEMP 'widno-load-times.csv'
$env:WIDNO_LOAD_TIMING = '1'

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

$results = foreach ($path in $File) {
    $resolvedPath = (Resolve-Path -LiteralPath $path).Path
    Remove-Item -LiteralPath $timingPath -Force -ErrorAction SilentlyContinue

    for ($run = 1; $run -le $Runs; $run++) {
        $process = Start-Process -FilePath $binaryPath `
            -ArgumentList @("`"$resolvedPath`"") -PassThru
        Wait-Process -Id $process.Id -Timeout $TimeoutSeconds -ErrorAction SilentlyContinue
        if (-not $process.HasExited) {
            Stop-Process -Id $process.Id -Force
        }
    }

    if (-not (Test-Path -LiteralPath $timingPath)) {
        throw "Widno did not produce timing data for $resolvedPath"
    }

    $samples = @(Get-Content -LiteralPath $timingPath | ForEach-Object {
        $columns = $_ -split ','
        [pscustomobject]@{
            Timestamp = [long]$columns[0]
            Milliseconds = [int]$columns[1]
            Kind = $columns[2]
        }
    })
    if ($samples.Count -lt $Runs) {
        throw "Expected $Runs timing samples for $resolvedPath, got $($samples.Count)"
    }

    $values = @($samples.Milliseconds | Sort-Object)
    [pscustomobject]@{
        File = Split-Path -Leaf $resolvedPath
        Kind = $samples[0].Kind
        Samples = $values.Count
        P50Ms = Get-Percentile -Values $values -Percentile 50
        P95Ms = Get-Percentile -Values $values -Percentile 95
        MinMs = $values[0]
        MaxMs = $values[$values.Count - 1]
    }
}

$results | Format-Table -AutoSize
Write-Output "Raw samples: $timingPath"
