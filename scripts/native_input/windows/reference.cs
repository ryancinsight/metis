// The system EDIT owns input. Only the driver's two private observation
// messages are handled here instead of by WinForms.
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Windows.Forms;

public sealed class ObservedEdit : TextBox
{
    private int keys, processed, characters, starts, previews, results, ends;
    private int posted, sent;
    private readonly Stopwatch shutdown = new Stopwatch();
    private long exitBudgetTicks;

    [DllImport("user32.dll")]
    private static extern uint InSendMessageEx(IntPtr reserved);

    protected override void WndProc(ref Message message)
    {
        const int keyDown = 0x100, character = 0x102, processKey = 0xE5;
        const int start = 0x10D, end = 0x10E, composition = 0x10F;
        const long compositionString = 8, resultString = 0x800;
        switch (message.Msg)
        {
            // Count the actual US layout request at the focused EDIT.
            // InSendMessageEx identifies cross-thread synchronous delivery.
            case 0x50:
                if (ends == 2 && (message.LParam.ToInt64() & 0xffff) == 0x0409)
                {
                    if (InSendMessageEx(IntPtr.Zero) == 0) posted++;
                    else sent++;
                }
                break;
            // Start and end must alternate. Their sum identifies each
            // successive preview and completion without exposing text.
            case 0x8001:
                bool balanced = starts == ends || starts == ends + 1;
                message.Result = new IntPtr(balanced ? starts + ends : -1);
                return;
            case 0x8002:
                // The control must see the restored layout before timing
                // shutdown. A repeated marker cannot extend the deadline.
                long seconds = message.WParam.ToInt64();
                if (exitBudgetTicks != 0 || seconds <= 0 || seconds > long.MaxValue / Stopwatch.Frequency ||
                    starts != 2 || results != 1 || ends != 2 || posted != 1 || sent != 0 ||
                    (InputLanguage.CurrentInputLanguage.Handle.ToInt64() & 0xffff) != 0x0409)
                {
                    message.Result = IntPtr.Zero;
                    return;
                }
                exitBudgetTicks = seconds * Stopwatch.Frequency;
                shutdown.Start();
                message.Result = new IntPtr(1);
                return;
            case keyDown:
                keys++;
                if (message.WParam.ToInt64() == processKey) processed++;
                break;
            case character: characters++; break;
            case start: starts++; break;
            case end: ends++; break;
            case composition:
                long flags = message.LParam.ToInt64();
                if ((flags & compositionString) != 0) previews++;
                if ((flags & resultString) != 0) results++;
                break;
        }
        base.WndProc(ref message);
    }

    public string Counts()
    {
        return String.Format("keys={0} processed={1} chars={2} starts={3} previews={4} results={5} ends={6} posted={7} sent={8}",
            keys, processed, characters, starts, previews, results, ends, posted, sent);
    }

    public void RequireTimelyExit()
    {
        // Compare integer counter ticks. Truncating to milliseconds would
        // accept an exit up to one millisecond past the deadline.
        if (exitBudgetTicks == 0 || shutdown.IsRunning)
            throw new InvalidOperationException("Missing system edit shutdown measurement");
        Console.WriteLine("System edit shutdown ticks={0} limit={1} frequency={2}",
            shutdown.ElapsedTicks, exitBudgetTicks, Stopwatch.Frequency);
        if (shutdown.ElapsedTicks > exitBudgetTicks)
            throw new TimeoutException("System edit exceeded the native exit deadline");
    }

    // A single Application.Run loop owns focus and translation throughout
    // the transaction, including while the driver process starts and exits.
    public string Exercise(Form form, string python, InputLanguage japanese)
    {
        var clock = Stopwatch.StartNew();
        Process driver = null;
        Exception failure = null;
        bool finished = false;
        string value = null;
        using (var timer = new Timer { Interval = 25 })
        {
            timer.Tick += delegate
            {
                try
                {
                    if (driver == null)
                    {
                        form.Activate();
                        if (!Focus()) throw new InvalidOperationException("System edit did not get focus");
                        InputLanguage.CurrentInputLanguage = japanese;
                        ImeMode = ImeMode.Hiragana;
                        var layout = InputLanguage.CurrentInputLanguage.Handle.ToInt64();
                        Console.WriteLine("System edit language {0}, mode {1}", layout & 0xffff, ImeMode);
                        if (!Focused) throw new InvalidOperationException("System edit lost focus");
                        var args = String.Format("-S scripts/native_input/windows/reference.py {0} {1} {2}",
                            form.Handle.ToInt64(), Handle.ToInt64(), layout);
                        driver = Process.Start(new ProcessStartInfo(python, args) { UseShellExecute = false });
                        clock.Restart();
                        return;
                    }
                    if (!driver.HasExited)
                    {
                        if (clock.ElapsedMilliseconds < 10000) return;
                        driver.Kill();
                        throw new TimeoutException("Reference key input timed out");
                    }
                    if (driver.ExitCode != 0) throw new InvalidOperationException("Reference key input failed");
                    if (!finished)
                    {
                        clock.Restart();
                        finished = true;
                    }
                    if (clock.ElapsedMilliseconds < 4000 && (TextLength < 5 || starts > ends)) return;
                    if (starts != 2 || results != 1 || ends != 2)
                        throw new InvalidOperationException("Expected one commit and one cancellation");
                    if (posted != 1 || sent != 0)
                        throw new InvalidOperationException("Expected one posted US layout request on the focused EDIT");
                    value = Text;
                }
                catch (Exception error) { failure = error; }
                timer.Stop();
                Application.ExitThread();
            };
            timer.Start();
            try { Application.Run(form); }
            finally
            {
                // Timer ticks cannot run while ExitThread is blocked.
                shutdown.Stop();
                if (driver != null)
                {
                    if (!driver.HasExited) driver.Kill();
                    driver.Dispose();
                }
            }
        }
        if (failure != null) throw new InvalidOperationException("System edit failed", failure);
        if (value == null) throw new InvalidOperationException("System edit closed before completion");
        return value;
    }
}
