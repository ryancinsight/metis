# Observe the same app through UI Automation before consuming NVDA output.
param(
    [Parameter(Mandatory)][int] $ProcessNumber,
    [Parameter(Mandatory)][long] $Window,
    [Parameter(Mandatory)][string] $Label,
    [switch] $Initial,
    [switch] $Activated
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$root = [System.Windows.Automation.AutomationElement]::FromHandle([IntPtr]$Window)
if ($root.Current.ProcessId -ne $ProcessNumber) { throw 'Unexpected UI Automation process' }
$condition = [System.Windows.Automation.PropertyCondition]::new(
    [System.Windows.Automation.AutomationElement]::NameProperty, $Label)
$deadline = [DateTime]::UtcNow.AddSeconds(5)
do {
    $control = $root.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $condition)
    if ($null -ne $control -and ($Initial -or $control.Current.HasKeyboardFocus)) {
        if ($Label -eq 'Enable notifications') {
            $toggle = $control.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern)
            $expected = if ($Activated) { 'Off' } else { 'On' }
            if ($toggle.Current.ToggleState.ToString() -ne $expected) {
                Start-Sleep -Milliseconds 50
                continue
            }
        }
        Write-Host "UI Automation confirmed $Label"
        exit 0
    }
    Start-Sleep -Milliseconds 50
} while ([DateTime]::UtcNow -lt $deadline)
throw "UI Automation did not confirm $Label for the target window"
