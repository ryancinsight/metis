"""Drive the installed AT-SPI service inside a private desktop session."""

import subprocess
import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib


def nodes(root):
    yield root
    for index in range(root.get_child_count()):
        child = root.get_child_at_index(index)
        if child is not None:
            yield from nodes(child)


def expect(process, label, role, hidden=()):
    deadline = time.monotonic() + 10
    seen = []
    while process.poll() is None and time.monotonic() < deadline:
        context = GLib.MainContext.default()
        while context.pending():
            context.iteration(False)
        try:
            desktop = Atspi.get_desktop(0)
            for index in range(desktop.get_child_count()):
                app = desktop.get_child_at_index(index)
                if app.get_process_id() != process.pid:
                    continue
                app.clear_cache()
                tree = list(nodes(app))
                seen = [(node.get_name(), node.get_role_name()) for node in tree]
                if any(name in hidden for name, _ in seen):
                    continue
                for node in tree:
                    if node.get_name() == label and node.get_role() == role:
                        return node
        except GLib.Error as error:
            seen = [str(error)]
        time.sleep(0.05)
    raise RuntimeError(f"Missing {label}, last AT-SPI observation {seen!r}")


def press(button):
    if button.get_n_actions() < 1 or not button.do_action(0):
        raise RuntimeError(f"Missing AT-SPI action for {button.get_name()}")


def main(executable):
    Atspi.init()
    with subprocess.Popen([executable]) as form:
        try:
            expect(form, "Preferences", Atspi.Role.FRAME)
            field = expect(form, "Workspace name", Atspi.Role.ENTRY)
            if not field.get_state_set().contains(Atspi.StateType.EDITABLE):
                raise RuntimeError("Workspace field not editable")
            radio = expect(form, "Open the last project", Atspi.Role.RADIO_BUTTON)
            press(radio)
            deadline = time.monotonic() + 5
            while time.monotonic() < deadline:
                radio.clear_cache()
                if radio.get_state_set().contains(Atspi.StateType.CHECKED):
                    break
                time.sleep(0.05)
            else:
                raise RuntimeError("Radio selection did not change")
            press(expect(form, "Notifications", Atspi.Role.PUSH_BUTTON))
            expect(form, "Enable notifications", Atspi.Role.CHECK_BOX, ("Workspace name",))
            press(expect(form, "Workspace", Atspi.Role.PUSH_BUTTON))
            expect(form, "Workspace name", Atspi.Role.ENTRY, ("Enable notifications",))
            print("AT-SPI passed: entry, checked radio, page actions and hidden controls")
        finally:
            form.terminate()
            form.wait(timeout=5)
            Atspi.exit()


if __name__ == "__main__":
    main(sys.argv[1])
