# Windows icons and code signing

## Set the application icon

If you omit `icon` and your application has no embedded icon, Métis uses its
built-in mark. You need no local artwork. To customize a native project
created by `metis init`, replace `application.ico`. To restore the built-in
mark, remove the `icon` field. A declared missing or unreadable file fails
the build.

For an existing native project, set the top-level `icon` field in
`metis.json` to a relative file path. For example, use
`"icon": "assets/application.ico"`. The ICO can hold up to 16 static PNG
representations and must fit in 1 MiB. Use the [native image format](../adr/0029-image-orientation.md)
with at most eight bits per channel. Export without extra metadata such
as color profiles, text or physical pixel spacing. The project mark supplies 16, 24,
32, 48, 64, 128 and 256 pixel images.

On Windows x64 with the MSVC toolchain, choose a new output directory
for each build.

```powershell
metis dev metis.json --once
metis build metis.json portable
metis package metis.json installer
```

- With an explicit ICO, the CLI links group 1 into the entry EXE. Reserve
  group 1 and the one-based image ordinals for that purpose. Invalid
  overrides fail before linking.
- With no override, the CLI inspects the normal Cargo entry EXE for icon
  groups. If absent, it links just that entry again with the built-in ICO.
  Companion executables keep their own resources. When the application
  already supplies artwork, the CLI preserves it and leaves the MSI
  product icon unset. Use group 1 for the PAL title bar. For a matching
  Installed Apps icon, give the manifest sole ownership of the ICO.
- Apps built with Moirai PAL 0.12.2 use group 1 for the small title-bar
  icon and large Alt+Tab icon. Both the native surface and the WebView2
  parent use this path. Windows chooses the taskbar presentation. The
  notification area has a separate tray API.
- The Start Menu shortcut inherits the installed EXE's first icon.
  For CLI-linked icons, Installed Apps uses the same ICO in the MSI.
  A program that opens only a console has no Métis window frame.
- Rebuild the application with the updated dependencies. Installing a new CLI
  alone cannot change a window already compiled with the previous PAL.
  A bare Cargo command does not read `metis.json`. Browser projects opened
  by `metis dev` use the Windows CLI host's own Métis mark. Their page
  favicon and macOS ICNS settings remain independent.
- When the CLI links either the default or a declared icon, `metis dev`
  launches the executable directly. Projects that supply their own icon
  group without a manifest override retain Cargo's runner. Direct launch
  supports apps that run from the Windows shell without a
  custom Cargo runner. Put required runtime DLLs beside the executable
  or on PATH. Cargo's extra runtime search directories do not apply.

## Inspect the Windows icons

For the repository demo, open two terminals in the packaged `app`
directory. Run one command in each terminal.

```powershell
.\metis-app.exe --metis-native-window 60 2 0.2
```

```powershell
.\metis-app.exe --metis-webview 60 2 0.2
```

Look for the Métis mark to the left of each title.
These [Windows captures](https://github.com/ryancinsight/metis/actions/runs/49075120061)
show the native and WebView2 forms at 96 DPI.

![Métis mark beside the native window title](images/windows-native-caption.png)

![Métis mark beside the WebView2 title](images/windows-webview-caption.png)

Hold Alt and press Tab to inspect both previews. Check the running app
on the taskbar and the EXE in File Explorer. For a default-icon check,
save a copy of the demo's `metis.json` beside the original as
`implicit.json`. In the copy, remove the top-level `icon` field and set
`resources` to `[]`. From the repository root, build into a new directory.

```powershell
metis build implicit.json implicit
```

Repeat the checks from `implicit\app`.

## Sign an application

Signing is optional. It records publisher identity and protects file
integrity. It cannot promise a particular antivirus or SmartScreen result.
A self-signed test certificate is free. Public users do not automatically
trust it. For public distribution, Microsoft offers free signing of
[Store-distributed MSIX packages](https://learn.microsoft.com/windows/apps/package-and-deploy/code-signing-options).
The current Métis Windows installer is an MSI. That Store service does
not sign this installer.

Use a Windows SDK shell with [SignTool](https://learn.microsoft.com/windows/win32/seccrypto/signtool)
on an absolute PATH entry. Choose a code-signing certificate with a
private key in the current user's Personal store. For a self-signed
identity, use a test machine that already trusts it. The CLI creates no
certificates and changes no trust settings. To sign, pass the selected
certificate's 40-digit hexadecimal thumbprint explicitly.

```powershell
$thumbprint = Read-Host 'Code-signing certificate thumbprint'
metis build metis.json signed-portable --sign $thumbprint
metis package metis.json signed-installer --sign $thumbprint
```

The CLI signs each staged Cargo executable with SHA-256, verifies it
against Windows Authenticode policy and records its final size and digest.
The MSI embeds those same files. The CLI signs and verifies the finished
MSI before computing the installer digest. A verification failure stops
the build. Discard partial output from failed commands. Use an output only
after successful exit and creation of `inventory.json`. These signatures
have no trusted timestamp. Plan certificate expiry accordingly.

## Verify on Windows

From the repository root run `cargo nextest run --locked -p metis-cli`
and `python scripts/verify.py --install`. The first checks the hidden
window and reopen. The second checks each embedded PNG against its source
in the portable and installed EXE, plus shortcut and uninstall behavior.
It also removes the starter's ICO and manifest override, then checks the
development, portable and packaged EXEs, the MSI's selected icon stream,
a custom override and an application-owned group at ordinal 101.
To exercise an authorized test identity separately, run the following
from a Windows SDK shell after building the CLI in release mode.

```powershell
python scripts/distribution.py --tool (Resolve-Path target/release/metis.exe) --output output/distribution --install --sign $thumbprint
```

Check `output/distribution/latest/workflow.json` for both signer
thumbprints, both icon size lists and the inventory digests. This command
installs and removes the demonstration for the current Windows user.
