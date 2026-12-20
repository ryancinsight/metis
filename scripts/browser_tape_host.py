"""Replay software captures through the existing WASM/Iris input surface."""

from pathlib import Path

from browser_canvas import ensure_canvas_visible, settle_canvas_input
from browser_tape import Input, qualify, run


# Composite a synthetic segmentation plane over the real WASM raster.
# Keep input coordinates in the 100 x 80 source's logical coordinate space.
READ = """
const [width,height,alpha] = arguments;
const source = document.getElementById('canvas-input');
let view = document.getElementById('tape-view');
if (!view) {
  view = document.createElement('canvas');
  view.id = 'tape-view';
  view.style.cssText = 'position:absolute;left:8px;top:48px;pointer-events:none';
  document.body.appendChild(view);
}
if (view.width !== width) view.width = width;
if (view.height !== height) view.height = height;
const ctx = view.getContext('2d', {willReadFrequently:true});
ctx.clearRect(0,0,width,height);
ctx.imageSmoothingEnabled = false;
ctx.drawImage(source,0,0,width,height);
ctx.fillStyle = 'rgba(255,0,0,' + alpha/255 + ')';
ctx.fillRect(width/20,3*height/16,width/10,height/8);
view.setAttribute('aria-label','Viewport '+width+'x'+height+' overlay '+alpha);
const data = ctx.getImageData(0,0,width,height).data;
let hash = 0xcbf29ce484222325n;
for (const byte of data) hash = BigInt.asUintN(64,(hash ^ BigInt(byte))*0x100000001b3n);
const offset = 4*(Math.floor(height/4)*width+Math.floor(width/10));
const probe = Array.from(data.slice(offset,offset+4),v=>v.toString(16).padStart(2,'0')).join('');
return [view.width,view.height,probe,view.getAttribute('aria-label'),hash.toString(16).padStart(16,'0')];
"""


def replay(client, batch):
    for frame in batch:
        if frame.event == Input.MOUNT:
            width, height, alpha, since = 100, 80, 0, frame.ms
            client.execute("""
const control = document.getElementById('canvas-present-aspect');
control.setAttribute('data-case','iris-interactive');
control.click();
""")
        elif frame.event == Input.DRAG:
            x, y, a, b = frame.args
            ensure_canvas_visible(client, "canvas-input")
            client.execute("""
const c = document.getElementById('canvas-input');
window.tapeEndpoints = [];
for (const kind of ['pointerdown','pointerup']) {
  c.addEventListener(kind, e => {
    if (!e.isTrusted || !e.isPrimary || e.button !== 0) return;
    const rect = c.getBoundingClientRect();
    window.tapeEndpoints.push(e.clientX - rect.left, e.clientY - rect.top);
  }, {capture:true,once:true});
}
""")
            client.pointer_drag(client.find("#canvas-input"), (x-50, y-40), (a-50, b-40),
                                source_id="tape-drag")
            settle_canvas_input(client)
            endpoints = client.execute("""
document.getElementById('canvas-drain').click();
const points = window.tapeEndpoints;
delete window.tapeEndpoints;
return points;
""")
            if tuple(endpoints) != frame.args:
                raise ValueError(f"trusted drag differs from tape: {endpoints!r}")
        elif frame.event == Input.OVERLAY:
            alpha, since = frame.args[0], frame.ms
        elif frame.event == Input.RESIZE:
            width, height = frame.args
        elif frame.event == Input.STOP:
            yield client.execute("""
document.getElementById('canvas-stop').click();
document.getElementById('tape-view').remove();
return [document.getElementById('canvas-input-status').textContent];
""")
            continue
        opacity = alpha * min(16, frame.ms - since) // 16
        yield client.execute(READ, [width, height, opacity])


def verify_tapes(client, revision):
    def host(batch):
        return replay(client, batch)

    evidence = dict(qualify(host, revision))
    for name in evidence:
        path = Path("output") / (name + ".tape")
        if path.exists():
            with path.open("rb") as stream:
                run(stream.read(65537), host, revision=revision)
    return evidence
