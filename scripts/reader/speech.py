"""English Orca 48 speech contract for the offline workbench."""

import re
from xml.etree import ElementTree

# Orca also logs generated text, object names, keyboard echo and pre-SSML
# strings. Only the final marked-up request to Speech Dispatcher counts.
REQUEST = re.compile(
    r"\d{2}:\d{2}:\d{2}\.\d{6} - SPEECH DISPATCHER: Speaking '(<speak>.*</speak>)' *"
)
READY = "Controls active; no authorized backend bridge configured"
ERROR = "Input rejected. Enter a number for Weight (kg). [ERR_NUMERIC_INSTABILITY]"
OPENER = ("Session details button.", "opens dialog")
DIALOG = ("Authorized session details Use Left and Right to change tabs. " + READY, "Close button.")
FIRST = "Connection page tab."
SECOND = "Capabilities page tab."
CONCENTRATION = "Drug concentration (mg/mL) spin button 4."
VOLUME = "Volume rate selected radio button."
MASS = "Drug mass rate selected radio button."


def utterances(lines):
    """Keep utterance boundaries. A key, a label and a role cannot be spliced."""
    result = []
    for line in lines:
        match = REQUEST.fullmatch(line)
        if match:
            root = ElementTree.fromstring(match[1])
            if any(node.tag != "mark" or len(node) or node.text for node in root):
                raise ValueError("Unexpected Orca speech markup")
            result.append("".join(root.itertext()))
    return result


def compare(spoken, expected):
    """Require the exact ordered control announcements, including negation."""
    opener = tuple(expected) == OPENER
    observed = []
    for text in spoken:
        if text == READY and ERROR in expected:
            raise ValueError("Contradictory recovery during validation")
        # Dismissing the modal can expose an unrelated, unchanged live
        # region. Only key echo and Orca's own mode change may accompany
        # the opener. Match before the general control vocabulary filter.
        if opener and text in ("tab", "escape", "return", "Focus mode"):
            continue
        if opener or text in expected or re.search(
            r"\b(button|entry|check box|page tab|scroll pane|selected|opens dialog|"
            r"Input rejected|invalid|\d+ of \d+|Authorized session details)\b", text
        ):
            observed.append(text)
    if observed != list(expected):
        # Never put unrecognized desktop speech into the retained report.
        raise ValueError(f"Expected {expected!r}, received {len(observed)} control announcements")
    return observed


def journey(browser):
    """Each row consumes a fresh interval. The dialog and radio actions use real keys."""
    panel = "Capabilities scroll pane" + (" clickable." if browser == "chromium" else "")
    return (
        ("Tab", "Stop host button."),
        ("shift+Tab", "Start host button."),
        ("Tab", "Stop host button."),
        ("Tab", "Commands collapsed button.", "opens menu"),
        ("Tab", *OPENER),
        ("Return", *DIALOG),
        ("Tab", FIRST),
        ("KP_Enter", FIRST, "1 of 2"),
        ("Right", SECOND),
        ("KP_Enter", SECOND, "2 of 2"),
        ("Tab", panel),
        ("shift+Tab", SECOND),
        ("Left", FIRST),
        ("Left", SECOND),
        ("Right", FIRST),
        ("End", SECOND),
        ("Home", FIRST),
        ("Escape", *OPENER),
        ("Return", *DIALOG),
        ("Return", *OPENER),
        ("Tab", "form Authorized clinical form boundary",
         "Patient reference entry PT-9042-ALPHA selected."),
        ("Tab", "Weight (kg) spin button 72.5."),
        ("ctrl+a BackSpace", ERROR),
        ("7", READY),
        ("Tab", CONCENTRATION),
        ("shift+Tab", "Weight (kg) spin button 7."),
        ("Tab", CONCENTRATION),
        ("Tab", "Target dose (mcg/kg/min) spin button 0.5."),
        ("Tab", "Show remote events check box checked."),
        ("Tab", VOLUME),
        ("Insert+a", "Focus mode"),
        ("Right", MASS),
        ("KP_Enter", MASS, "2 of 2"),
        ("Left", VOLUME),
    )
