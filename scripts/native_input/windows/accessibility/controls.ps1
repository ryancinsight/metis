# Exercise the unmodified reader against standard WPF text boxes. Give
# UI Automation explicit names independent of Win32 label/tab ordering.
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:RUNNER_OS -ne 'Windows' -or
    ![Environment]::UserInteractive) { throw 'Requires an interactive disposable runner' }
Add-Type -AssemblyName PresentationFramework
function Add-TextField([string]$name, [string]$value) {
    $field = [Windows.Controls.TextBox]::new()
    [Windows.Automation.AutomationProperties]::SetName($field, $name)
    $field.Text = $value
    $null = $panel.Children.Add($field)
}
$python = (Get-Command python.exe -CommandType Application | Select-Object -First 1).Source
$failures = @()
foreach ($mode in 'delayed','duplicate','absent') {
    $form = [Windows.Window]::new()
    $panel = [Windows.Controls.StackPanel]::new()
    $form.Content = $panel
    Add-TextField 'Other' 'unrelated'
    if ($mode -eq 'duplicate') {
        Add-TextField 'Patient ID' 'first'
        Add-TextField 'Patient ID' 'second'
    }

    # Publish halfway through the five-second read budget. The reader
    # must report at least two actual observations to qualify this test.
    $publish = [Windows.Threading.DispatcherTimer]::new()
    $publish.Interval = [TimeSpan]::FromMilliseconds(2500)
    $publish.Add_Tick({
        $publish.Stop()
        Add-TextField 'Patient ID' (-join [char[]](65,0x6771,0x4eac,101,0x301))
        Write-Host 'Published the delayed Patient ID text box'
    })
    $poll = [Windows.Threading.DispatcherTimer]::new()
    $poll.Interval = [TimeSpan]::FromMilliseconds(100)
    $reader = [Diagnostics.Process]::new()
    $form.Add_ContentRendered({
        if ($poll.IsEnabled) { return }
        $handle = [Windows.Interop.WindowInteropHelper]::new($form).Handle.ToInt64()
        $arguments = "-I -B -S scripts/native_input/windows/accessibility/read.py $handle $mode"
        $reader.StartInfo = [Diagnostics.ProcessStartInfo]::new($python, $arguments)
        $reader.StartInfo.UseShellExecute = $false
        if (!$reader.Start()) { throw 'Cannot launch the UI Automation reader' }
        if ($mode -eq 'delayed') { $publish.Start() }
        $poll.Start()
    })
    $poll.Add_Tick({ if ($reader.HasExited) { $form.Close() } })
    try {
        $null = $form.ShowDialog()
        if (!$reader.HasExited -or $reader.ExitCode -ne 0) { $failures += $mode }
    } finally {
        $poll.Stop()
        $publish.Stop()
        $reader.Dispose()
    }
}
if ($failures.Count) { throw "Failed accessibility checks for $failures" }
