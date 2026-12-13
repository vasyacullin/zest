# Run only on a disposable Android 15 test AVD with the journal installed.
# See docs/android.md for the required display and keyboard configuration.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidatePattern('^emulator-[0-9]+$')][string]$Serial,
    [Parameter(Mandatory)][string]$AvdName,
    [ValidateRange(1,65535)][int]$ServerPort = 5037
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$adb = (Get-Command adb.exe -CommandType Application).Source
function Invoke-JournalDevice {
    $output = & $adb -P $ServerPort -s $Serial @args
    if ($LASTEXITCODE) { throw "adb failed on $Serial ($args)" }
    $output
}
if ((Invoke-JournalDevice emu avd name | Select-Object -First 1).Trim() -cne $AvdName) {
    throw "Expected Android emulator $AvdName at $Serial"
}
if ((Invoke-JournalDevice shell wm size | Select-Object -Last 1) -notmatch '540x1200$' -or
    (Invoke-JournalDevice shell wm density | Select-Object -Last 1) -notmatch ' 210$' -or
    (Invoke-JournalDevice shell wm user-rotation) -ne 'lock 0' -or
    (Invoke-JournalDevice shell settings get secure show_ime_with_hard_keyboard) -ne '1') {
    throw 'Use a portrait 540x1200 AVD at 210 dpi with the soft keyboard enabled.'
}
$package = 'org.zestui.journal'
$activity = "$package/android.app.NativeActivity"

# Sample a handful of solid fills with a small tolerance. A bitmap is read
# directly from adb so a failure leaves no screenshots on the device or host.
function Test-JournalFrame([int]$Width, [int[]]$Points) {
    $command = [System.Diagnostics.ProcessStartInfo]::new(
        $adb, "-P $ServerPort -s $Serial exec-out screencap -p")
    $command.UseShellExecute = $false
    $command.CreateNoWindow = $true
    $command.RedirectStandardOutput = $true
    $capture = [System.Diagnostics.Process]::Start($command)
    $data = [System.IO.MemoryStream]::new()
    $frame = $null
    try {
        $capture.StandardOutput.BaseStream.CopyTo($data)
        $capture.WaitForExit()
        if ($capture.ExitCode -or !$data.Length) { return $false }
        $data.Position = 0
        $frame = [System.Drawing.Bitmap]::new($data)
        if ($frame.Width -ne $Width) { return $false }
        for ($i = 0; $i -lt $Points.Count; $i += 3) {
            $pixel = $frame.GetPixel($Points[$i], $Points[$i+1]).ToArgb()
            $expected = $Points[$i+2]
            foreach ($shift in 0,8,16) {
                $delta = (($pixel -shr $shift) -band 255) - (($expected -shr $shift) -band 255)
                if ([Math]::Abs($delta) -gt 6) { return $false }
            }
        }
        return $true
    } finally {
        if ($frame) { $frame.Dispose() }
        $data.Dispose()
        $capture.Dispose()
    }
}
function Wait-JournalFrame([string]$Name, [int[]]$Points, [int]$Width = 540) {
    $until = [DateTime]::UtcNow.AddSeconds(15)
    do {
        if (Test-JournalFrame $Width $Points) {
            Write-Output "Passed $Name"
            return
        }
        Start-Sleep -Milliseconds 150
    } while ([DateTime]::UtcNow -lt $until)
    throw "Timed out waiting for $Name"
}
function Send-JournalInput {
    $top = Invoke-JournalDevice shell dumpsys activity activities | Select-String 'topResumedActivity='
    if ($top -notmatch [regex]::Escape($package) -or !$top) {
        throw 'The journal is no longer in the foreground'
    }
    Invoke-JournalDevice shell input @args
}
function Resume-StoppedJournal([string]$Key) {
    Send-JournalInput keyevent $Key
    $until = [DateTime]::UtcNow.AddSeconds(15)
    do {
        Start-Sleep -Milliseconds 200
        $stopped = Invoke-JournalDevice shell dumpsys activity $package |
            Select-String 'mResumed=false mStopped=true'
        if ([DateTime]::UtcNow -ge $until) { throw "$Key did not suspend the journal" }
    } while (!$stopped)
    Invoke-JournalDevice shell am start -W -n $activity | Out-Null
    if ((Invoke-JournalDevice shell pidof $package) -ne $processId) {
        throw 'The journal restarted instead of resuming'
    }
}

$list = 69,1109,0x185846, 400,1105,0x185846, 367,195,0xffefbb
$detail = 69,1109,0xfffef9, 400,1105,0x185846, 367,195,0xffefbb
Invoke-JournalDevice shell am start -S -W -n $activity | Out-Null
Wait-JournalFrame 'list' $list
$processId = Invoke-JournalDevice shell pidof $package
Send-JournalInput tap 270 1116
Wait-JournalFrame 'disabled save button above keyboard' (81,703,0xfffef9, 471,703,0xe8ece4)
Send-JournalInput text Frost
Wait-JournalFrame 'title input enables save' (81,703,0xfffef9, 471,703,0x185846)
Resume-StoppedJournal KEYCODE_HOME
Wait-JournalFrame 'draft survives Home and resume' (81,703,0xfffef9, 471,703,0x185846)
Send-JournalInput keyevent KEYCODE_DEL KEYCODE_DEL KEYCODE_DEL KEYCODE_DEL KEYCODE_DEL
Wait-JournalFrame 'five backspaces clear the resumed field' (81,703,0xfffef9, 471,703,0xe8ece4)
Send-JournalInput text Frost
Wait-JournalFrame 'resumed field accepts a new title' (81,703,0xfffef9, 471,703,0x185846)
Send-JournalInput keyevent KEYCODE_BACK
Wait-JournalFrame 'IME dismissed' (50,391,0xf4987a, 400,1105,0x185846)
Send-JournalInput keyevent KEYCODE_BACK
Wait-JournalFrame 'confirm unsaved changes' (123,613,0x185846, 154,692,0xb22243)
Send-JournalInput tap 270 697
Wait-JournalFrame 'discard returns to list' $list
Send-JournalInput tap 171 545
Wait-JournalFrame 'open first note' $detail
try {
    Invoke-JournalDevice shell wm user-rotation lock 1
    Wait-JournalFrame 'two panes in landscape' (296,440,0x185846, 1007,445,0x185846) 1200
} finally {
    Invoke-JournalDevice shell wm user-rotation lock 0
}
Wait-JournalFrame 'note survives rotation' $detail
Send-JournalInput keyevent KEYCODE_BACK
Wait-JournalFrame 'back to list' $list
Resume-StoppedJournal KEYCODE_BACK
Wait-JournalFrame 'surface recreated on resume' $list
