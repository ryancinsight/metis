"""Value-semantic tests for the built Metis PyO3 wheel."""

import math
import sys
import sysconfig
import threading
import time
from concurrent.futures import ThreadPoolExecutor

import pytest

import metis


def test_calculation_matches_rust_analytical_contract() -> None:
    result = metis.calculate_infusion_rate(
        metis.PatientWeight(60.0),
        metis.DrugConcentration(2.0),
        metis.TargetDose(0.2),
    )

    assert result.rate_ml_hr == pytest.approx(0.36, rel=1e-14)
    assert result.drug_rate_mg_hr == pytest.approx(0.72, rel=1e-14)
    assert result.is_pediatric is False


def test_calculation_is_input_sensitive_and_selects_pediatric_limit() -> None:
    adult = metis.calculate_infusion_rate(
        metis.PatientWeight(60.0),
        metis.DrugConcentration(2.0),
        metis.TargetDose(0.2),
    )
    pediatric = metis.calculate_infusion_rate(
        metis.PatientWeight(25.0),
        metis.DrugConcentration(1.5),
        metis.TargetDose(0.5),
    )

    assert pediatric.rate_ml_hr != adult.rate_ml_hr
    assert pediatric.is_pediatric is True


@pytest.mark.parametrize(
    "constructor, value",
    [
        (metis.PatientWeight, math.nan),
        (metis.PatientWeight, 0.0),
        (metis.DrugConcentration, math.inf),
        (metis.DrugConcentration, 0.0),
        (metis.TargetDose, math.nan),
        (metis.TargetDose, 0.0),
    ],
)
def test_constructors_reject_invalid_values(constructor, value: float) -> None:
    with pytest.raises(ValueError):
        constructor(value)


def test_custom_safety_envelope_rejects_rate() -> None:
    with pytest.raises(ValueError, match="ERR_RATE_EXCEEDS_SAFETY_ENVELOPE"):
        metis.calculate_infusion_rate(
            metis.PatientWeight(60.0),
            metis.DrugConcentration(2.0),
            metis.TargetDose(0.2),
            metis.SafetyEnvelope(0.1, 0.1, 35.0),
        )


def test_default_envelope_matches_explicit_defaults() -> None:
    values = (
        metis.PatientWeight(60.0),
        metis.DrugConcentration(2.0),
        metis.TargetDose(0.2),
    )
    implicit = metis.calculate_infusion_rate(*values)
    explicit = metis.calculate_infusion_rate(*values, metis.SafetyEnvelope())

    assert implicit.rate_ml_hr == explicit.rate_ml_hr
    assert implicit.drug_rate_mg_hr == explicit.drug_rate_mg_hr
    assert implicit.is_pediatric == explicit.is_pediatric


def test_rust_canvas_renders_clipped_image_with_exact_rgba_output() -> None:
    image = metis.RasterImage(
        2,
        1,
        bytes((229, 62, 62, 255, 49, 130, 206, 255)),
    )
    canvas = metis.Canvas(3, 2)
    canvas.clear(255, 255, 255, 255)
    canvas.draw_image(image, metis.Rect(0, 0, 2, 1), metis.Rect(-1, 0, 4, 2))

    row = bytes(
        (
            229,
            62,
            62,
            255,
            49,
            130,
            206,
            255,
            49,
            130,
            206,
            255,
        )
    )
    assert canvas.to_rgba() == row + row


def test_rust_canvas_preserves_alpha_and_rejects_invalid_image_geometry() -> None:
    image = metis.RasterImage(1, 1, bytes((0, 0, 0, 128)))
    canvas = metis.Canvas(1, 1)
    canvas.clear(255, 255, 255, 255)
    canvas.draw_image(image, metis.Rect(0, 0, 1, 1), metis.Rect(0, 0, 1, 1))
    assert canvas.to_rgba() == bytes((127, 127, 127, 255))

    with pytest.raises(ValueError, match="ERR_RENDER_FAILURE"):
        canvas.draw_image(image, metis.Rect(1, 0, 1, 1), metis.Rect(0, 0, 1, 1))

    with pytest.raises(ValueError, match="ERR_RENDER_FAILURE"):
        metis.RasterImage(2, 1, bytes((0, 0, 0, 255)))


@pytest.mark.parametrize(
    "constructor, arguments, code",
    [
        (metis.Canvas, (0, 1), "ERR_SURFACE_ALLOCATION_ERROR"),
        (metis.RasterImage, (0, 1, b""), "ERR_SURFACE_ALLOCATION_ERROR"),
    ],
)
def test_presentation_limits_are_reported_as_stable_errors(
    constructor, arguments, code: str
) -> None:
    with pytest.raises(ValueError, match=code):
        constructor(*arguments)


@pytest.mark.parametrize("alpha", [0, 127, 255])
def test_canvas_and_application_copy_straight_rgba(alpha: int) -> None:
    expected = bytes((17, 151, 243, alpha)) * 6
    canvas = metis.Canvas(3, 2)
    canvas.clear(17, 151, 243, alpha)
    application = metis.Application(3, 2)
    generation = application.generation
    application.clear(generation, 17, 151, 243, alpha)

    assert canvas.to_rgba() == expected
    assert application.to_rgba(generation) == expected


def test_application_preserves_fifo_and_framebuffer_generation() -> None:
    application = metis.Application(2, 1)
    generation = application.generation
    application.clear(generation, 10, 20, 30, 255)
    assert application.to_rgba(generation) == bytes((10, 20, 30, 255)) * 2
    application.key_down(generation, 41)
    application.pointer_down(generation, 7, 9)
    assert application.poll_event(generation) == {"kind": "key_down", "key": 41}
    assert application.poll_event(generation) == {
        "kind": "pointer_down",
        "x": 7,
        "y": 9,
    }
    assert application.poll_event(generation) is None


def test_application_close_reopen_rejects_stale_generation() -> None:
    application = metis.Application(1, 1)
    old_generation = application.generation
    application.close(old_generation)
    with pytest.raises(ValueError, match="Application is closed"):
        application.to_rgba(old_generation)
    new_generation = application.reopen(1, 1)
    assert new_generation == old_generation + 1
    with pytest.raises(ValueError, match="generation is stale"):
        application.clear(old_generation, 1, 2, 3, 255)
    application.clear(new_generation, 1, 2, 3, 255)
    assert application.to_rgba(new_generation) == bytes((1, 2, 3, 255))


def test_application_rgba_export_keeps_channel_order_and_size() -> None:
    application = metis.Application(3, 2)
    generation = application.generation
    application.clear(generation, 1, 2, 3, 4)
    frame = application.to_rgba(generation)
    assert type(frame) is bytes
    assert frame == bytes((1, 2, 3, 4)) * 6
    application.clear(generation, 255, 0, 128, 0)
    assert application.to_rgba(generation) == bytes((255, 0, 128, 0)) * 6


def test_application_rgba_export_is_atomic_against_concurrent_clears() -> None:
    application = metis.Application(64, 64)
    generation = application.generation
    colors = ((200, 10, 20, 255), (5, 150, 250, 128))
    pixels = 64 * 64

    def clear_or_read(index: int) -> bytes:
        if index % 2 == 0:
            application.clear(generation, *colors[(index // 2) % 2])
            return b""
        return application.to_rgba(generation)

    with ThreadPoolExecutor(max_workers=8) as pool:
        results = list(pool.map(clear_or_read, range(64)))
    expected = {bytes(color) * pixels for color in colors} | {bytes(4 * pixels)}
    frames = [frame for frame in results if frame]
    assert frames
    assert all(frame in expected for frame in frames)


def test_application_queue_is_bounded() -> None:
    application = metis.Application(1, 1)
    generation = application.generation
    for key in range(1024):
        application.key_down(generation, key)
    with pytest.raises(ValueError, match="ERR_RENDER_FAILURE"):
        application.key_down(generation, 1024)


def test_application_serializes_concurrent_frame_access() -> None:
    application = metis.Application(2, 2)
    generation = application.generation

    def read_frame() -> bytes:
        return application.to_rgba(generation)

    with ThreadPoolExecutor(max_workers=4) as pool:
        frames = list(pool.map(lambda _: read_frame(), range(16)))
    assert all(frame == bytes(16) for frame in frames)


def test_application_serializes_concurrent_mutation() -> None:
    application = metis.Application(1, 1)
    generation = application.generation

    def enqueue(key: int) -> None:
        application.key_down(generation, key)

    with ThreadPoolExecutor(max_workers=8) as pool:
        list(pool.map(enqueue, range(128)))

    events = [application.poll_event(generation) for _ in range(128)]
    keys = sorted(event["key"] for event in events if event is not None)
    assert keys == list(range(128))


def test_free_threaded_runtime_keeps_the_gil_disabled() -> None:
    gil_probe = getattr(sys, "_is_gil_enabled", None)
    gil_disabled_build = sysconfig.get_config_var("Py_GIL_DISABLED") == 1
    soabi = sysconfig.get_config_var("SOABI") or ""
    abi_name = soabi.split("-", 1)[0]
    gil_disabled_build = gil_disabled_build or abi_name.endswith("t")
    if not gil_disabled_build:
        pytest.skip("a free-threaded CPython build is required for this runtime probe")
    assert gil_probe is not None, "free-threaded CPython must expose _is_gil_enabled"
    assert gil_probe() is False


def test_native_application_is_typed_on_unsupported_platforms() -> None:
    if sys.platform.startswith("win"):
        return
    with pytest.raises(ValueError, match="ERR_UNSUPPORTED_PLATFORM_EVENT"):
        metis.NativeApplication("Metis test", 2, 1, "hidden")


def test_native_application_window_lifecycle_on_windows() -> None:
    if not sys.platform.startswith("win"):
        pytest.skip("Windows native provider is required")
    application = metis.NativeApplication("Metis test", 2, 1, "hidden")
    generation = application.generation
    application.present(generation, bytes((229, 62, 62, 255, 49, 130, 206, 255)))
    events = application.wait_events(generation, 0)
    assert any(event["kind"] == "resized" for event in events)
    application.close(generation)
    with pytest.raises(ValueError, match="ERR_RENDER_FAILURE"):
        application.wait_events(generation, 0)
    reopened = application.reopen()
    assert reopened == generation + 1
    application.close(reopened)


def test_native_applications_keep_two_windows_independent_on_windows() -> None:
    if not sys.platform.startswith("win"):
        pytest.skip("Windows native provider is required")

    first = metis.NativeApplication("Metis first", 320, 240, "hidden")
    second = metis.NativeApplication("Metis second", 400, 300, "hidden")
    first_generation = first.generation
    second_generation = second.generation
    first_open = True
    second_open = True
    try:
        first.present(first_generation, bytes((229, 62, 62, 255)) * (320 * 240))
        second.present(second_generation, bytes((49, 130, 206, 255)) * (400 * 300))

        first_events = first.wait_events(first_generation, 0)
        second_events = second.wait_events(second_generation, 0)
        assert any(
            event["kind"] == "resized"
            and event["width"] == 320
            and event["height"] == 240
            for event in first_events
        )
        assert any(
            event["kind"] == "resized"
            and event["width"] == 400
            and event["height"] == 300
            for event in second_events
        )

        first.close(first_generation)
        first_open = False
        second.present(second_generation, bytes((12, 34, 56, 255)) * (400 * 300))
        second.wait_events(second_generation, 0)
    finally:
        if first_open:
            first.close(first_generation)
        if second_open:
            second.close(second_generation)


def test_generation_reads_do_not_wait_for_a_pending_event_wait_on_windows() -> None:
    if not sys.platform.startswith("win"):
        pytest.skip("Windows native provider is required")
    application = metis.NativeApplication("Metis wait", 2, 1, "hidden")
    generation = application.generation
    application.wait_events(generation, 0)
    wait_entered = threading.Event()
    wait_timeout_ms = 2000
    read_results: list[tuple[int, float]] = []
    failures: list[BaseException] = []

    def wait() -> None:
        wait_entered.set()
        try:
            application.wait_events(generation, wait_timeout_ms)
        except BaseException as error:  # reported on the main thread below
            failures.append(error)

    def read() -> None:
        wait_entered.wait()
        # Gives the waiter time to take the native wait. A shorter gap only
        # lets the read run before it, which can pass a regression but never
        # fail a correct getter; only a read stalled for the 0.5 s bound below
        # could, and that bound is 2.5 times the gap.
        time.sleep(0.2)
        started = time.monotonic()
        value = application.generation
        read_results.append((value, time.monotonic() - started))

    waiter = threading.Thread(target=wait)
    reader = threading.Thread(target=read)
    waiter.start()
    reader.start()
    reader.join()
    waiter.join()
    try:
        assert failures == []
        value, seconds = read_results[0]
        assert value == generation
        # A getter that took the client lock would wait out the native wait.
        assert seconds < wait_timeout_ms / 4000
    finally:
        application.close(generation)
