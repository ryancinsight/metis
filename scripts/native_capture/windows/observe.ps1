# Observe the production form through Windows UI Automation. Only the
# validated UTF-8 value travels over standard input, as one base64 line.
param(
    [Parameter(Mandatory)][long] $WindowHandle,
    [Parameter(Mandatory)][ValidateSet('native', 'webview2')][string] $Surface,
    [Parameter(Mandatory)][int] $PollSeconds,
    [Parameter(Mandatory)][int] $PollMilliseconds,
    [switch] $EditNumbers
)

$ErrorActionPreference = 'Stop'
$clock = [Diagnostics.Stopwatch]::StartNew()
$phases = [ordered]@{}
function Start-Phase([string] $name) {
    $ms = $clock.ElapsedMilliseconds
    $phases[$name] = $ms
    [Console]::Error.WriteLine("METIS-UIA $name $ms")
    [Console]::Error.Flush()
}
Start-Phase 'load'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$handle = [IntPtr]$WindowHandle
$requested = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String([Console]::In.ReadLine()))
$scope = [System.Windows.Automation.TreeScope]::Descendants
$trueCondition = [System.Windows.Automation.Condition]::TrueCondition

# Cache only properties for elements returned by this FindAll. Request
# the raw view to preserve every descendant. Full references keep action
# patterns live. The next retrieval builds a fresh observation.
$cache = [System.Windows.Automation.CacheRequest]::new()
$cache.TreeScope = [System.Windows.Automation.TreeScope]::Element
$cache.TreeFilter = [System.Windows.Automation.Automation]::RawViewCondition
$cache.AutomationElementMode = [System.Windows.Automation.AutomationElementMode]::Full
$cache.Add([System.Windows.Automation.AutomationElement]::NameProperty)
$cache.Add([System.Windows.Automation.AutomationElement]::AutomationIdProperty)
$cache.Add([System.Windows.Automation.AutomationElement]::ControlTypeProperty)
$cache.Add([System.Windows.Automation.AutomationElement]::IsEnabledProperty)
$cache.Add([System.Windows.Automation.AutomationElement]::IsKeyboardFocusableProperty)

function Get-Nodes([System.Windows.Automation.AutomationElement] $root) {
    $cache.Push()
    try { @($root.FindAll($scope, $trueCondition)) }
    finally { $cache.Pop() }
}

function Get-Patient([System.Windows.Automation.AutomationElement[]] $nodes) {
    if ($surface -eq 'webview2') {
        $nodes | Where-Object {
            $_.Cached.AutomationId -eq 'patient-id' -and
            $_.Cached.ControlType.ProgrammaticName -eq 'ControlType.Edit'
        } | Select-Object -First 1
        return
    }
    $nodes | Where-Object {
        $_.Cached.ControlType.ProgrammaticName -eq 'ControlType.Edit' -and
        $_.Cached.Name -eq 'Patient ID'
    } | Select-Object -First 1
}

# Chromium exposes a spinner, the software renderer exposes an edit.
# Resolve by the unit-bearing accessible name and read the live pattern
# back after every write. These fixtures are exactly representable.
function Set-DemoNumber([string] $label, [double] $initial, [double] $wanted) {
    $matchesByName = @(Get-Nodes $root | Where-Object {
        $_.Cached.Name -ceq $label -and
        $_.Cached.ControlType.ProgrammaticName -in 'ControlType.Edit', 'ControlType.Spinner'
    })
    if ($matchesByName.Count -ne 1) { throw "Expected one editable $label" }
    $field = $matchesByName[0]
    if (-not $field.Cached.IsEnabled -or -not $field.Cached.IsKeyboardFocusable) {
        throw "Unavailable field: $label"
    }
    $field.SetFocus()
    $pattern = $null
    $culture = [Globalization.CultureInfo]::InvariantCulture
    if ($field.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$pattern) -and
        -not $pattern.Current.IsReadOnly) {
        $argument = $wanted.ToString($culture)
        $action = 'ValuePattern.SetValue'
    } elseif ($field.TryGetCurrentPattern([System.Windows.Automation.RangeValuePattern]::Pattern, [ref]$pattern) -and
              -not $pattern.Current.IsReadOnly) {
        $argument = $wanted
        $action = 'RangeValuePattern.SetValue'
    } else { throw "No writable UI Automation value for $label" }
    $start = [Convert]::ToDouble($pattern.Current.Value, $culture)
    if ($start -ne $initial) { throw "Unexpected initial value for $label" }
    $pattern.SetValue($argument)
    do {
        $actual = [Convert]::ToDouble($pattern.Current.Value, $culture)
        if ($actual -eq $wanted) {
            return [pscustomobject]@{ name = $label; before = $start; after = $actual; action = $action }
        }
        Start-Sleep -Milliseconds $PollMilliseconds
    } while ($clock.Elapsed.TotalSeconds -lt $deadline)
    throw "The requested edit did not reach $label"
}

function Get-Submit([System.Windows.Automation.AutomationElement[]] $nodes) {
    if ($surface -eq 'webview2') {
        $nodes | Where-Object {
            $_.Cached.ControlType.ProgrammaticName -eq 'ControlType.Button' -and
            $_.Cached.Name -eq 'Submit calculation'
        } | Select-Object -First 1
        return
    }
    $nodes | Where-Object {
        $_.Cached.ControlType.ProgrammaticName -eq 'ControlType.Button' -and
        $_.Cached.Name -like '*SUBMIT CALCULATION*'
    } | Select-Object -First 1
}

function Get-Status([System.Windows.Automation.AutomationElement[]] $nodes) {
    if ($surface -eq 'webview2') {
        $nodes | Where-Object {
            $_.Cached.AutomationId -eq 'result' -and
            $_.Cached.ControlType.ProgrammaticName -eq 'ControlType.StatusBar'
        } | Select-Object -First 1
        return
    }
    $nodes | Where-Object {
        # Only the child text owns the result. The containing card is unnamed.
        $_.Cached.ControlType.ProgrammaticName -eq 'ControlType.Text' -and
        $_.Cached.Name -like 'Rate: *'
    } | Select-Object -First 1
}

function Get-TreeRecord([System.Windows.Automation.AutomationElement[]] $nodes) {
    $records = @($nodes | Where-Object { $_.Cached.Name -or $_.Cached.AutomationId } | ForEach-Object {
        [pscustomobject]@{
            role = $_.Cached.ControlType.ProgrammaticName
            name = $_.Cached.Name
            automation_id = $_.Cached.AutomationId
            enabled = $_.Cached.IsEnabled
            keyboard_focusable = $_.Cached.IsKeyboardFocusable
        }
    })
    if ($records.Count -eq 0 -or $records.Count -gt 256) { throw 'bounded UI Automation tree is empty or oversized' }
    $records
}

function Get-StatusText([System.Windows.Automation.AutomationElement] $statusNode) {
    if ($surface -eq 'webview2') {
        $text = Get-Nodes $statusNode | Where-Object {
            $_.Cached.ControlType.ProgrammaticName -eq 'ControlType.Text' -and
            $_.Cached.Name
        } | Select-Object -First 1
        if ($null -ne $text) { return [string]$text.Cached.Name }
    }
    return [string]$statusNode.Cached.Name
}

Start-Phase 'discovery'
$patient = $null
$submit = $null
$discoveryDeadline = $clock.Elapsed.TotalSeconds + $PollSeconds
do {
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
    if ($null -ne $root) {
        $nodes = @(Get-Nodes $root)
        $patient = Get-Patient $nodes
        $submit = Get-Submit $nodes
    }
    if ($null -ne $patient -and $null -ne $submit) { break }
    Start-Sleep -Milliseconds $PollMilliseconds
} while ($clock.Elapsed.TotalSeconds -lt $discoveryDeadline)
if ($null -eq $patient -or $null -eq $submit) { throw 'required UI Automation controls are missing' }
$tree = @(Get-TreeRecord $nodes)
Start-Phase 'edit'
$valuePattern = $patient.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
$invokePattern = $submit.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)
$before = $valuePattern.Current.Value
$patient.SetFocus()
$valuePattern.SetValue($requested)
$deadline = $clock.Elapsed.TotalSeconds + $PollSeconds
$after = $null
do {
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
    $patient = Get-Patient @(Get-Nodes $root)
    if ($null -ne $patient) { $after = $patient.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current.Value }
    $applied = [string]::Equals($after, $requested, [StringComparison]::Ordinal)
    if ($applied) { break }
    Start-Sleep -Milliseconds $PollMilliseconds
} while ($clock.Elapsed.TotalSeconds -lt $deadline)
if (-not $applied) { throw 'UI Automation SetValue did not apply the requested value' }
$numbers = @()
if ($EditNumbers) {
    $numbers = @(
        Set-DemoNumber 'Weight (kg)' 60 75
        Set-DemoNumber 'Concentration (mg/mL)' 2 2.5
        Set-DemoNumber 'Target dose (mcg/kg/min)' 0.2 0.5
    )
}
Start-Phase 'submit'
$invokePattern.Invoke()
Start-Phase 'result'
$status = $null
do {
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
    $statusNode = Get-Status @(Get-Nodes $root)
    if ($null -ne $statusNode) { $status = Get-StatusText $statusNode }
    if ($surface -eq 'webview2') {
        if ($status -and $status -notlike 'No calculation submitted.' -and $status -notlike 'Submitting*') { break }
    } elseif ($status -and $status -notlike '*Awaiting Backend Calculation*') { break }
    Start-Sleep -Milliseconds $PollMilliseconds
} while ($clock.Elapsed.TotalSeconds -lt $deadline)
if ($surface -eq 'webview2') {
    if (-not $status -or $status -like 'No calculation submitted.' -or $status -like 'Submitting*') { throw 'UI Automation submit did not produce a WebView2 result' }
} elseif (-not $status -or $status -like '*Awaiting Backend Calculation*') { throw 'UI Automation submit did not produce a backend result' }
Start-Phase 'complete'
[pscustomobject]@{
    schema = 1
    phase_starts_ms = $phases
    surface = $surface
    controls = [pscustomobject]@{
        patient = [pscustomobject]@{ role = $patient.Cached.ControlType.ProgrammaticName; name = $patient.Cached.Name }
        submit = [pscustomobject]@{ role = $submit.Cached.ControlType.ProgrammaticName; name = $submit.Cached.Name }
    }
    tree = [pscustomobject]@{ named_count = $tree.Count; nodes = $tree }
    value = [pscustomobject]@{ before = $before; after = $after; action = 'ValuePattern.SetValue' }
    numbers = $numbers
    submit_action = 'InvokePattern.Invoke'
    status = $status
} | ConvertTo-Json -Compress -Depth 8
