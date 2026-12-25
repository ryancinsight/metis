# M PLUS 1p

Métis embeds the unmodified static Regular and Bold fonts, version 1.062,
from [google/fonts at d714b17c](https://github.com/google/fonts/tree/d714b17ce2379f06daf6295617f961df605dccb5/ofl/mplus1p).
Copyright 2016 The M+ Project Authors. The [SIL Open Font License 1.1](OFL.txt)
accompanies the fonts. Each original binary also retains its name table.
Distribute the copyright notice and license with the fonts.

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| `MPLUS1p-Regular.ttf` | 1,758,688 | `2f294ad496432b1608f070d310e3aa2adcf1de4af429f4901df97ec4bd361ed1` |
| `MPLUS1p-Bold.ttf` | 1,766,552 | `76eb077b0a31ca33ca40238e47da5a17e2786741607cec09678d7d2e5ab1afc1` |

## Coverage

For a missing Atkinson glyph, the [software text renderer](../../src/typeface/faces/design.md)
consults the same weight in this family for the 27 Hebrew letters U+05D0–05EA
and 5,497 scalars in U+3000–30FF, U+31F0–31FF, U+3400–4DBF, U+4E00–9FFF,
U+F900–FAFF and U+FF01–FFEF. The 5,524 mappings per weight include the blank
ideographic space. Unmapped characters still use the primary missing glyph.
The renderer does not choose locale-specific Han variants, combine marks,
shape runs or consult installed fonts.

For a font change, verify both SHA-256 values and rerun the full mapping,
metric, pixel and pointer tests. The visual gate hashes the original bytes
of every embedded TrueType file, including this directory.
