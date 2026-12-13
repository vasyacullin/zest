# Invoke from any working directory after building zest-adaptive.
# This check opens one temporary journal window and uses Windows UI Automation.
param([string]$Executable = (Join-Path $PSScriptRoot '..\..\target\debug\zest-adaptive.exe'))
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

function Get-ZestJournalControl([string]$Name, [string]$Kind, [bool]$NeedEnabled = $true) {
    $select = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    $limit = [DateTime]::UtcNow.AddSeconds(8)
    do {
        try {
            $hits = $window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $select)
            foreach ($hit in $hits) {
                $current = $hit.Current
                if ($current.ControlType.ProgrammaticName -eq "ControlType.$Kind" -and
                    ($current.IsEnabled -or !$NeedEnabled)) {
                    return $hit
                }
            }
        } catch [System.Windows.Automation.ElementNotAvailableException] {
            # A replacement screen may be published while the old one is being enumerated.
        }
        Start-Sleep -Milliseconds 50
    } while ([DateTime]::UtcNow -lt $limit)
    throw "Unavailable journal control $Kind / $Name"
}

function Invoke-ZestJournalButton([string]$Name) {
    $button = Get-ZestJournalControl $Name 'Button'
    $button.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
}

function Set-ZestJournalText([string]$Name, [string]$Value) {
    $field = Get-ZestJournalControl $Name 'Edit'
    $pattern = $field.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
    $pattern.SetValue($Value)
    $limit = [DateTime]::UtcNow.AddSeconds(5)
    do {
        if ($pattern.Current.Value -eq $Value) { return }
        Start-Sleep -Milliseconds 50
    } while ([DateTime]::UtcNow -lt $limit)
    throw "Journal did not receive text in $Name"
}

function Test-ZestJournalSelection([string]$Name, [string]$Prefix, [string]$Expected) {
    $field = Get-ZestJournalControl $Name 'Edit'
    $pattern = $field.GetCurrentPattern([System.Windows.Automation.TextPattern]::Pattern)
    $range = $pattern.DocumentRange
    if ($range.GetText(-1) -ne "$Prefix$Expected") { throw "Unexpected document in $Name" }
    $null = $range.MoveEndpointByUnit(
        [System.Windows.Automation.Text.TextPatternRangeEndpoint]::Start,
        [System.Windows.Automation.Text.TextUnit]::Character, $Prefix.Length)
    if ($range.GetText(-1) -ne $Expected -or $range.GetBoundingRectangles().Length -eq 0) {
        throw "Unexpected range geometry in $Name"
    }
    $range.Select()
    $limit = [DateTime]::UtcNow.AddSeconds(5)
    do {
        $selected = $pattern.GetSelection()
        if ($selected.Length -eq 1 -and $selected[0].GetText(-1) -eq $Expected) { return }
        Start-Sleep -Milliseconds 50
    } while ([DateTime]::UtcNow -lt $limit)
    throw "Selection did not reach $Name"
}

$demo = Start-Process -FilePath (Resolve-Path -LiteralPath $Executable).Path `
    -ArgumentList @('--width', '390', '--height', '760') -WindowStyle Hidden -PassThru
try {
    # Only inspect the window owned by the process started above.
    $condition = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $demo.Id)
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $end = [DateTime]::UtcNow.AddSeconds(15)
    do {
        $window = $root.FindFirst([System.Windows.Automation.TreeScope]::Children, $condition)
        if ($window -and $window.Current.Name -like 'Zest*') { break }
        if ($demo.HasExited) { throw 'Journal process exited prematurely' }
        Start-Sleep -Milliseconds 90
    } while ([DateTime]::UtcNow -lt $end)
    if (!$window -or $window.Current.Name -notlike 'Zest*') { throw 'No journal window' }
    $window.SetFocus()
    Set-ZestJournalText 'Поиск' 'озеро'
    $record = Get-ZestJournalControl 'Каменный берег' 'ListItem'
    $record.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern).Select()
    $null = Get-ZestJournalControl 'Каменный берег' 'Text'
    Invoke-ZestJournalButton 'Назад'
    Invoke-ZestJournalButton 'Новая запись'
    $disabled = Get-ZestJournalControl 'Сохранить' 'Button' $false
    if ($disabled.Current.IsEnabled) { throw 'Save should be disabled for an empty title' }
    Set-ZestJournalText 'Название' 'Наблюдение UIA'
    Test-ZestJournalSelection 'Название' 'Наблюдение ' 'UIA'
    Set-ZestJournalText 'Заметка' 'Проверка многострочного поля'
    Test-ZestJournalSelection 'Заметка' 'Проверка ' 'многострочного поля'
    Invoke-ZestJournalButton 'Сохранить'
    $null = Get-ZestJournalControl 'Наблюдение UIA' 'Text'
    $null = Get-ZestJournalControl 'Проверка многострочного поля' 'Text'
    Write-Output 'Windows UI Automation passed. Search, navigation, enabled state, values, text ranges, selection and save.'
} finally {
    if (!$demo.HasExited) {
        $null = $demo.CloseMainWindow()
        if (!$demo.WaitForExit(3000)) { $demo.Kill() }
    }
    $demo.Dispose()
}
