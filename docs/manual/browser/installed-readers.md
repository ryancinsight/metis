# Installed reader observations

[Browser accessibility](accessibility.md) · [#712](https://github.com/ryancinsight/metis/issues/712) · [Replay](../../../scripts/reader/README.md)

On 2026-12-28 the English WASM workbench ran without a backend on
Debian GNU/Linux 13.8 arm64, kernel `6.12.122+deb13-cloud-arm64`, in a
1440 × 1000 Xvfb desktop with Openbox. Both runs used installed Orca 48.1,
AT-SPI 2.56.2 and Speech Dispatcher 0.12.0 with eSpeak NG. The runner
observed Orca's final speech requests. This measures what the reader queues.
It cannot establish audible playback, pronunciation or user comprehension.

| Executed host | Command | Result |
| --- | --- | --- |
| Chromium 156.0.8078.159 | `sh scripts/reader/run.sh chromium` | 34 of 34 command groups |
| Firefox 153.9.0esr | `sh scripts/reader/run.sh firefox-esr` | 34 of 34 command groups |

The locally built WASM SHA-256 is `b799c5c20f0e01b77d6c783b80244029e4acf7e2b05d7b35cea13ca4cc04dd36`.
On [the base](https://github.com/ryancinsight/metis/commit/90af9b56bef3a0c54462ca574f4807939fb89100),
six Tabs, Ctrl+A and Backspace cleared Weight. Chromium announced
“Input rejected [ERR_NUMERIC_INSTABILITY]”. Firefox announced “0” and
“Unavailable”. Neither identified the field. The original dialog had no tabs.

## Compare intent with speech

Start a fresh workbench and press Tab once to enter the controls. Then
follow the table in order. KP Enter means the keypad Enter key for Orca's
Where Am I command. Insert+A switches to focus mode for the radio group.
The table omits key echo and ancillary announcements. The
[executable expectations](../../../scripts/reader/speech.py) compare the
complete matched utterances, including the synthetic reference.

| Steps | Input | Intended result | Observed on both hosts unless specified |
| --- | --- | --- | --- |
| 1–4 | Tab, Shift+Tab, Tab, Tab | Reverse then resume host traversal | “Stop host button”, “Start host button”, “Stop host button”, “Commands collapsed button”, “opens menu” |
| 5–6 | Tab, Enter | Announce modal opener, title and first action | “Session details button”, “opens dialog”, “Authorized session details Use Left and Right to change tabs. Controls active; no authorized backend bridge configured”, “Close button” |
| 7–10 | Tab, KP Enter, Right, KP Enter | First tab, then second | “Connection page tab”, “1 of 2”, “Capabilities page tab”, “2 of 2” |
| 11–12 | Tab, Shift+Tab | Enter only the active panel and return to its tab | Chromium says “Capabilities scroll pane clickable.” Firefox says “Capabilities scroll pane”. Both return to “Capabilities page tab”. |
| 13–17 | Left, Left, Right, End, Home | Wrap at both ends and reach both endpoints | Each says “page tab” with Connection, Capabilities, Connection, Capabilities, Connection in sequence. |
| 18–20 | Escape, Enter, Enter | Dismiss, reopen and activate Close | Both exits announce “Session details button” and “opens dialog”. Reopening repeats the dialog title and “Close button”. |
| 21–22 | Tab, Tab | Named form, selected text and numeric control | “form Authorized clinical form boundary”, “Patient reference entry PT-9042-ALPHA selected”, “Weight (kg) spin button 72.5” |
| 23–24 | Ctrl+A, Backspace, 7 | Reject empty weight, then clear rejection | “Input rejected. Enter a number for Weight (kg). [ERR_NUMERIC_INSTABILITY]” once, then “Controls active; no authorized backend bridge configured” |
| 25–29 | Tab, Shift+Tab, Tab, Tab, Tab | Retain repair, skip disabled Submit | Drug concentration 4, Weight 7, Drug concentration 4 and Target dose 0.5 with units and “spin button”, then “Show remote events check box checked” |
| 30–34 | Tab, Insert+A, Right, KP Enter, Left | Switch units, verify position and restore | “Volume rate selected radio button”, “Focus mode”, “Drug mass rate selected radio button”, “2 of 2”, “Volume rate selected radio button” |

Orca names each page tab and gives its position on request. It omits the
word “selected” for these tabs. The separate AT-SPI check finds exactly
one selected tab and one focused tab, both with the announced name. Orca
calls the HTML tab panel a scroll pane. Only the radio and text selection
checks above establish explicit spoken selection.

## Unavailable in this run

| Platform or path | Limit and next verification |
| --- | --- |
| Windows with NVDA or Narrator | No interactive Windows desktop. Capture the same commands and spoken feedback on a signed-in host. |
| macOS with VoiceOver | No isolated VoiceOver session. Local accessibility and keyboard preferences stayed unchanged. Replay on a dedicated desktop. |
| Native Preferences | The Linux native path at this revision lacks a reader bridge for the tabbed form. Capture Workspace and Notifications on the installed native provider separately. |

No other engine, translated form, physical audio output, forced-colors,
zoom or reduced-motion combination is qualified by these runs.
