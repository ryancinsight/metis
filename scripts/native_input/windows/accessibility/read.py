"""Observe actual Windows controls through the verified standalone kit."""

from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path("output/ime/package/scripts").resolve(strict=True)))
from python_native_ime_host import read_patient_value


def observe(handle: int, mode: str) -> None:
    if mode == "delayed":
        value, probes = read_patient_value(handle)
        if value != "A東京e\u0301" or probes < 2:
            raise RuntimeError(f"Delayed field mismatch after {probes} probes")
        print(f"Exact delayed Unicode value after {probes} observations")
        return

    try:
        read_patient_value(handle)
    except RuntimeError as error:
        if mode == "duplicate" and "Ambiguous Patient ID edits: 2" in str(error):
            print("Rejected two matching edits")
            return
        missing = re.search(r"Patient ID edit unavailable after (\d+) probes", str(error))
        if mode == "absent" and missing and int(missing[1]) > 1:
            print(f"Rejected missing field after {missing[1]} observations")
            return
        raise
    raise RuntimeError(f"Unexpected success for {mode} controls")


if __name__ == "__main__":
    observe(int(sys.argv[1]), sys.argv[2])
