# Control colors and spacing

[#713](https://github.com/ryancinsight/metis/issues/713) extends the [theme decision](../../docs/adr/0016-theme-and-branding.md)
and the [software focus contract](../../docs/adr/0049-keyboard-focus-ring.md).
[The catalog](control_tokens.json) defines opaque sRGB colors in light, dark and
high-contrast order. A role can name an earlier role in the same column.
[The generator](../control_tokens.py) maps each host's fields explicitly.
Run `python3 scripts/control_tokens.py --write` after editing the source.
The default command checks the shipped projections. The Python suite also
checks the standalone light defaults in the public `CLINICAL_SCREEN_XML`
asset. Keep its button styles and toolbar gap synchronized when changing
these roles. The mounted form applies the selected palette to both each
button and its text child.

| Role | Native controls | Software form | Browser workbench |
| --- | --- | --- | --- |
| Control gap | Base unit at 96 DPI, compact density has its own unit | Toolbar gap in authored pixels | Toolbar and form gap in rem relative to a 16 px root |
| Primary action | Solid button with hover and press states | Two gradient stops and a white label | Teal accent with its foreground |
| Focus | Inward stroke and a paper separator on primary buttons | Outside the border with a clear gap | Offset CSS outline on keyboard focus |
| Disabled | Disabled button in the focus order is skipped | Closing the session disables Copy and restores focus to its menu anchor | The disconnected workbench disables Submit |
| High contrast | Standard density with an explicit palette | Host selects the high-contrast theme | Document mode, independent of OS forced colors |

Native density, the form gradient and the workbench's teal accent are deliberate
host differences. A single literal color per widget would discard these choices.
The localized example keeps its own text roles and consumes shared spacing and
high-contrast colors. Static Rust data and a generated block in the existing
stylesheet keep packages self-contained. No file reads, palette parsing, CSS
injection or extra asset requests occur during rendering. Callers can still
supply custom native palettes and override CSS variables.

The same role can paint differently after compositing, clipping or a cascade
override. Compare actual RGBA rows, layout coordinates and focused versus
unfocused browser captures using the [verification procedure](../../docs/VERIFICATION.md#semantic-control-tokens).
