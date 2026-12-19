// Metis WebView Viewport Host Helper (zero external dependencies).
//
// Owns pointer capture, drag/wheel input, container resizing, redraw coalescing,
// stale frame dropping, atomic 2D canvas presentation, and visible-frame pick
// coordinate mapping. Rendering, camera math, depth, and surface picking stay
// outside this helper (e.g., in Gaia / the host application).
(function (root) {
  "use strict";

  function clampInt(value, min, max, fallback) {
    const n = Number(value);
    if (!Number.isFinite(n)) return fallback;
    return Math.max(min, Math.min(max, Math.round(n)));
  }

  function clampUnit(value) {
    if (!Number.isFinite(value)) return 0;
    return Math.max(0, Math.min(1, value));
  }

  function cloneState(state) {
    if (!state || typeof state !== "object") return state;
    return Object.assign({}, state);
  }

  function createViewport(canvas, options) {
    if (!canvas) throw new Error("MetisWebViewViewport requires a canvas element");
    const opts = options || {};
    const minWidth = clampInt(opts.minWidth, 1, 8192, 160);
    const maxWidth = clampInt(opts.maxWidth, minWidth, 8192, 960);
    const minHeight = clampInt(opts.minHeight, 1, 8192, 120);
    const maxHeight = clampInt(opts.maxHeight, minHeight, 8192, 720);
    const background = typeof opts.background === "string" ? opts.background : "#06090e";
    const getGeneration = typeof opts.getGeneration === "function" ? opts.getGeneration : () => 0;
    const isActive = typeof opts.isActive === "function" ? opts.isActive : () => true;
    const shouldPick = typeof opts.shouldPick === "function" ? opts.shouldPick : () => false;
    const onDrag = typeof opts.onDrag === "function" ? opts.onDrag : null;
    const onWheel = typeof opts.onWheel === "function" ? opts.onWheel : null;
    const onResize = typeof opts.onResize === "function" ? opts.onResize : null;
    const onRender = typeof opts.onRender === "function" ? opts.onRender : null;
    const onPresent = typeof opts.onPresent === "function" ? opts.onPresent : null;
    const onPick = typeof opts.onPick === "function" ? opts.onPick : null;
    const onError = typeof opts.onError === "function" ? opts.onError : null;

    let targetSize = {
      width: clampInt(canvas.width, minWidth, maxWidth, minWidth),
      height: clampInt(canvas.height, minHeight, maxHeight, minHeight),
    };
    let activePointerId = null;
    let lastX = 0;
    let lastY = 0;
    let inFlight = false;
    let dirty = false;
    let seq = 0;
    let pending = null;
    let presented = null;
    let destroyed = false;

    function reportError(err, stage) {
      if (onError) onError(err, stage);
    }

    function measureTargetSize() {
      const rect = canvas.getBoundingClientRect ? canvas.getBoundingClientRect() : null;
      if (rect && rect.width > 40 && rect.height > 40) {
        const nextW = clampInt(rect.width, minWidth, maxWidth, targetSize.width);
        const nextH = clampInt(rect.height, minHeight, maxHeight, targetSize.height);
        const changed = nextW !== targetSize.width || nextH !== targetSize.height;
        targetSize = { width: nextW, height: nextH };
        return changed;
      }
      return false;
    }

    function syncGeneration() {
      const gen = getGeneration();
      if (presented && presented.generation !== gen) {
        presented = null;
        pending = null;
        dirty = false;
        seq += 1;
      }
      return gen;
    }

    function paintClear() {
      const ctx = canvas.getContext ? canvas.getContext("2d") : null;
      if (!ctx) return;
      ctx.fillStyle = background;
      ctx.fillRect(0, 0, canvas.width, canvas.height);
    }

    function clear() {
      seq += 1;
      pending = null;
      dirty = false;
      presented = null;
      paintClear();
    }

    function invalidate() {
      seq += 1;
      pending = null;
      dirty = false;
      presented = null;
    }

    function releasePointer(pointerId) {
      if (activePointerId === null) return;
      if (pointerId !== undefined && pointerId !== null && activePointerId !== pointerId) return;
      const releasedId = activePointerId;
      activePointerId = null;
      if (typeof canvas.releasePointerCapture === "function") {
        try {
          if (typeof canvas.hasPointerCapture !== "function" || canvas.hasPointerCapture(releasedId)) {
            canvas.releasePointerCapture(releasedId);
          }
        } catch (_) {
          // Capture may already have been released by the browser.
        }
      }
    }

    function mapClientPoint(clientX, clientY) {
      const gen = syncGeneration();
      if (destroyed || !isActive() || !presented || presented.generation !== gen) {
        return null;
      }
      const rect = canvas.getBoundingClientRect ? canvas.getBoundingClientRect() : null;
      if (!rect || rect.width <= 0 || rect.height <= 0) {
        return null;
      }
      const nx = clampUnit((clientX - rect.left) / rect.width);
      const ny = clampUnit((clientY - rect.top) / rect.height);
      return {
        x: nx * presented.width,
        y: ny * presented.height,
        width: presented.width,
        height: presented.height,
        state: cloneState(presented.state),
        revision: presented.revision,
        generation: presented.generation,
      };
    }

    function onPointerDown(e) {
      if (destroyed) return;
      if (shouldPick(e)) {
        e.preventDefault();
        e.stopPropagation();
        const mapped = mapClientPoint(e.clientX, e.clientY);
        if (mapped && onPick) {
          // A new camera frame can supersede an in-flight pick without a scene change.
          const clickedFrame = presented;
          onPick(Object.assign({}, mapped, {
            event: e,
            isCurrent: () => !destroyed && isActive() && presented === clickedFrame &&
              mapped.generation === getGeneration(),
          }));
        }
        return;
      }
      if (e.button !== 0 || activePointerId !== null) return;
      activePointerId = e.pointerId;
      lastX = e.clientX;
      lastY = e.clientY;
      if (typeof canvas.setPointerCapture === "function") {
        try {
          canvas.setPointerCapture(e.pointerId);
        } catch (_) {
          // Synthetic events or detached canvases may reject capture.
        }
      }
    }

    function onPointerMove(e) {
      if (destroyed || activePointerId === null || e.pointerId !== activePointerId) return;
      const dx = e.clientX - lastX;
      const dy = e.clientY - lastY;
      lastX = e.clientX;
      lastY = e.clientY;
      if ((dx !== 0 || dy !== 0) && onDrag) {
        onDrag(dx, dy, e);
      }
    }

    function onPointerEnd(e) {
      releasePointer(e.pointerId);
    }

    function onLostCapture(e) {
      if (activePointerId === e.pointerId) activePointerId = null;
    }

    function onWindowBlur() {
      releasePointer(null);
    }

    function onWheelEvent(e) {
      if (destroyed) return;
      e.preventDefault();
      if (!Number.isFinite(e.deltaY) || e.deltaY === 0) return;
      if (onWheel) onWheel(e.deltaY, e);
    }

    function handleResize() {
      if (destroyed) return;
      const changed = measureTargetSize();
      if (changed && isActive() && onResize) {
        onResize({ width: targetSize.width, height: targetSize.height });
      }
    }

    async function pump() {
      if (destroyed || inFlight || !dirty || !pending || !onRender) return;
      const req = pending;
      dirty = false;
      inFlight = true;
      const reqSeq = ++seq;
      try {
        const res = await onRender({
          width: req.width,
          height: req.height,
          state: cloneState(req.state),
          seq: reqSeq,
          generation: req.generation,
        });
        if (destroyed || reqSeq !== seq || req.generation !== getGeneration() || !isActive()) {
          return;
        }
        if (!res || !res.data_url) return;
        const ImgCtor = typeof Image === "function" ? Image : null;
        if (!ImgCtor) return;
        const img = new ImgCtor();
        img.onload = () => {
          if (destroyed || reqSeq !== seq || req.generation !== getGeneration() || !isActive()) {
            return;
          }
          const fw = clampInt(res.width, minWidth, maxWidth, req.width);
          const fh = clampInt(res.height, minHeight, maxHeight, req.height);
          // Resize the backing store atomically with presentation so picks during
          // an in-flight resize still map onto the currently visible frame.
          if (canvas.width !== fw) canvas.width = fw;
          if (canvas.height !== fh) canvas.height = fh;
          const ctx = canvas.getContext ? canvas.getContext("2d") : null;
          if (!ctx) return;
          ctx.fillStyle = background;
          ctx.fillRect(0, 0, fw, fh);
          ctx.drawImage(img, 0, 0, fw, fh);
          presented = {
            seq: reqSeq,
            generation: req.generation,
            width: fw,
            height: fh,
            revision: res.scene_revision !== undefined ? res.scene_revision : null,
            state: cloneState(req.state),
            meta: res,
          };
          if (onPresent) onPresent(presented, res);
        };
        img.onerror = (err) => {
          reportError(err, "decode");
        };
        img.src = res.data_url;
      } catch (err) {
        reportError(err, "render");
      } finally {
        inFlight = false;
        if (!destroyed && dirty) {
          pump();
        }
      }
    }

    function requestRedraw(state) {
      if (destroyed) return;
      const gen = syncGeneration();
      measureTargetSize();
      pending = {
        state: cloneState(state),
        generation: gen,
        width: targetSize.width,
        height: targetSize.height,
      };
      dirty = true;
      pump();
    }

    let resizeObserver = null;
    if (typeof ResizeObserver === "function") {
      resizeObserver = new ResizeObserver(handleResize);
      try {
        resizeObserver.observe(canvas);
      } catch (_) {
        resizeObserver = null;
      }
    }

    canvas.addEventListener("pointerdown", onPointerDown);
    canvas.addEventListener("pointermove", onPointerMove);
    canvas.addEventListener("pointerup", onPointerEnd);
    canvas.addEventListener("pointercancel", onPointerEnd);
    canvas.addEventListener("lostpointercapture", onLostCapture);
    canvas.addEventListener("wheel", onWheelEvent, { passive: false });
    if (root && typeof root.addEventListener === "function") {
      root.addEventListener("resize", handleResize);
      root.addEventListener("blur", onWindowBlur);
    }

    function destroy() {
      if (destroyed) return;
      destroyed = true;
      releasePointer(null);
      if (resizeObserver) {
        resizeObserver.disconnect();
        resizeObserver = null;
      }
      canvas.removeEventListener("pointerdown", onPointerDown);
      canvas.removeEventListener("pointermove", onPointerMove);
      canvas.removeEventListener("pointerup", onPointerEnd);
      canvas.removeEventListener("pointercancel", onPointerEnd);
      canvas.removeEventListener("lostpointercapture", onLostCapture);
      canvas.removeEventListener("wheel", onWheelEvent);
      if (root && typeof root.removeEventListener === "function") {
        root.removeEventListener("resize", handleResize);
        root.removeEventListener("blur", onWindowBlur);
      }
      invalidate();
    }

    return {
      requestRedraw,
      mapClientPoint,
      clear,
      invalidate,
      getPresented: () => presented,
      getTargetSize: () => ({ width: targetSize.width, height: targetSize.height }),
      destroy,
    };
  }

  const api = { createViewport };
  if (typeof module === "object" && module && module.exports) {
    module.exports = api;
  }
  if (root) {
    root.MetisWebViewViewport = api;
  }
})(typeof window !== "undefined" ? window : globalThis);
