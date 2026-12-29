# Exercise the unmodified UIA reader against standard WinForms EDITs.
# These controls never receive synthetic keyboard or pointer input.
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:RUNNER_OS -ne 'Windows' -or
    ![Environment]::UserInteractive) { throw 'Requires an interactive disposable runner' }
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @'
using System;
using System.Diagnostics;
using System.Windows.Forms;

public sealed class EditControls : Form
{
    private readonly Timer publish = new Timer { Interval = 500 };
    private bool armed;

    private void AddPatient(string text)
    {
        Controls.Add(new TextBox {
            AccessibleName = "Patient ID", Text = text, Dock = DockStyle.Top
        });
    }

    protected override void WndProc(ref Message message)
    {
        base.WndProc(ref message);
        // WM_GETOBJECT arrives on a real accessibility query. Publish
        // after five normal polling periods, once the empty tree was read.
        if (armed && message.Msg == 0x003D)
        {
            armed = false;
            publish.Start();
        }
    }

    public int Exercise(string python, string mode)
    {
        Controls.Add(new TextBox {
            AccessibleName = "Other", Text = "unrelated", Dock = DockStyle.Top
        });
        if (mode == "duplicate") { AddPatient("first"); AddPatient("second"); }
        publish.Tick += delegate {
            publish.Stop();
            AddPatient("A\u6771\u4eace\u0301");
        };
        using (publish)
        using (var poll = new Timer { Interval = 100 })
        using (var reader = new Process())
        {
            Shown += delegate {
                string args = String.Format("-I -B -S scripts/native_input/windows/accessibility/read.py {0} {1}",
                    Handle.ToInt64(), mode);
                reader.StartInfo = new ProcessStartInfo(python, args) { UseShellExecute = false };
                reader.Start();
                armed = mode == "delayed";
                poll.Start();
            };
            poll.Tick += delegate { if (reader.HasExited) Close(); };
            Application.Run(this);
            return reader.ExitCode;
        }
    }
}
'@ -ReferencedAssemblies System,System.Drawing,System.Windows.Forms
$python = (Get-Command python.exe -CommandType Application | Select-Object -First 1).Source
foreach ($mode in 'delayed','duplicate','absent') {
    $controls = [EditControls]::new()
    try {
        if ($controls.Exercise($python, $mode) -ne 0) { throw "Failed $mode accessibility check" }
    } finally {
        $controls.Dispose()
    }
}
