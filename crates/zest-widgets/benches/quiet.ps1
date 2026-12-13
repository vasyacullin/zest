# Run the same optimized binary six times. Skip any trial that overlaps
# compiler, linker or Cargo activity. This never stops a background build.
param(
    [Parameter(Mandatory=$true)][string]$Executable,
    [int]$MaxWaitSeconds = 300
)
$ErrorActionPreference = "Stop"
$executablePath = (Resolve-Path -LiteralPath $Executable).Path
$deadline = [DateTime]::UtcNow.AddSeconds($MaxWaitSeconds)
$results = @()
$format = [Globalization.CultureInfo]::InvariantCulture

function Test-ZestBuildActivity {
    $building = $false
    foreach ($process in [Diagnostics.Process]::GetProcesses()) {
        try {
            if ($process.ProcessName -match '^(cargo(-.+)?|rustc|rustdoc|link|lld-link|rust-lld|cl|clang(-cl)?|gcc|g\+\+|cmake|ninja|msbuild|wasm-bindgen|wasm-opt)$') {
                $building = $true
            }
        } finally { $process.Dispose() }
    }
    return $building
}
function Get-ZestMedian([double[]]$Values) {
    if ($Values.Count -ne 3) { throw "Expected three trials" }
    return ($Values | Sort-Object)[1].ToString("F3",$format)
}

foreach ($mode in @("off","on","on","off","off","on")) {
    do {
        if ([DateTime]::UtcNow -gt $deadline) {throw "No build-free interval. Discard the incomplete series."}
        while (Test-ZestBuildActivity) {
            if ([DateTime]::UtcNow -gt $deadline) {throw "A background build is still active. Discard the incomplete series."}
            Start-Sleep -Milliseconds 900
        }
        Start-Sleep -Milliseconds 750
        $retry = Test-ZestBuildActivity
        if ($retry) {continue}
        $info = [Diagnostics.ProcessStartInfo]::new()
        $info.FileName = $executablePath
        $info.UseShellExecute = $false
        $info.CreateNoWindow = $true
        $info.WindowStyle = "Hidden"
        $info.RedirectStandardOutput = $true
        if ($mode -eq "off") { $info.Arguments = "--no-glyph-cache" }
        $process = [Diagnostics.Process]::Start($info)
        try {
            $output = $process.StandardOutput.ReadToEndAsync()
            while (!$process.WaitForExit(100)) {
                if (Test-ZestBuildActivity) { $retry = $true }
            }
            $process.WaitForExit()
            if ($process.ExitCode -ne 0) { throw "frames failed with code $($process.ExitCode)" }
            if (Test-ZestBuildActivity) { $retry = $true }
            if ($retry) { Write-Output "Discarded overlapping trial"; continue }
            $rows = $output.GetAwaiter().GetResult().TrimEnd() -split '\r?\n'
            Write-Output $rows
            foreach ($row in $rows) {
                if ($row -match '^(\w+)\s+p50=([.0-9]+)ms p95=([.0-9]+)ms p99=([.0-9]+)ms') {
                    $results += [pscustomobject]@{
                        Workload = $Matches[1]
                        Cache = $mode
                        P50 = [double]::Parse($Matches[2],$format)
                        P95 = [double]::Parse($Matches[3],$format)
                        P99 = [double]::Parse($Matches[4],$format)
                    }
                }
            }
        } finally { $process.Dispose() }
    } while ($retry)
}
if ($results.Count -ne 30) { throw "Missing benchmark measurements" }
Write-Output "| Workload | Cache | p50 | p95 | p99 |"
Write-Output "| --- | --- | ---: | ---: | ---: |"
foreach ($case in @("Redraw","Animate","Edit","Scroll","Jump")) {
    foreach ($mode in @("off","on")) {
        $runs = $results | Where-Object { $_.Workload -eq $case -and $_.Cache -eq $mode }
        Write-Output "| $case | $mode | $(Get-ZestMedian $runs.P50) | $(Get-ZestMedian $runs.P95) | $(Get-ZestMedian $runs.P99) |"
    }
}
