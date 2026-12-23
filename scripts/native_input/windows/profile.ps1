# Load the installed Japanese input processor for this disposable desktop.
# A keyboard layout ID alone cannot specify a Text Services Framework profile.
param([Parameter(Mandatory)][string] $Tip)
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'Disposable desktop required' }
if ($Tip -notmatch '^0411:({[0-9a-f-]+})({[0-9a-f-]+})$') { throw 'Expected the installed Japanese TIP' }
$processor = [Guid]$Matches[1]
$profile = [Guid]$Matches[2]
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
[ComImport, Guid("71C6E74C-0F28-11D8-A82A-00065B84435C"),
 InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface ITfInputProcessorProfileMgr {
    // ActivateProfile is the first method following IUnknown.
    [PreserveSig] int ActivateProfile(uint type, ushort language,
        ref Guid service, ref Guid profile, IntPtr layout, uint flags);
}
public static class JapaneseInput {
    public static void Activate(Guid service, Guid profile) {
        var type = Type.GetTypeFromCLSID(new Guid("33C53A50-F456-4884-B049-85FD643ECFED"), true);
        var profiles = (ITfInputProcessorProfileMgr)Activator.CreateInstance(type);
        try {
            const uint inputProcessor = 1, forSession = 0x20000000, onLanguageChange = 4;
            int result = profiles.ActivateProfile(inputProcessor, 0x0411, ref service,
                ref profile, IntPtr.Zero, forSession | onLanguageChange);
            if (result != 0) throw new COMException("Cannot activate Japanese input processor", result);
        } finally {
            Marshal.ReleaseComObject(profiles);
        }
    }
}
'@
[JapaneseInput]::Activate($processor, $profile)
Write-Host "Activated installed Japanese profile $profile"
