// Test the actual WebView asset with a delayed renderer and a controllable image decoder.
const assert = require("node:assert/strict");
const test = require("node:test");
const { createViewport } = require("../assets/metis_webview_viewport.js");

test("a pick belongs to one presented frame even within a single scene", async () => {
  const handlers = {}, images = [], requests = [], picks = [];
  let gen = 1, width = 320, height = 240, paints = 0;
  const oldImage = global.Image;
  global.Image = class { set src(url) { images.push(this); } };
  const canvas = {
    width, height,
    addEventListener: (type, fn) => { handlers[type] = fn; },
    removeEventListener: type => { delete handlers[type]; },
    getBoundingClientRect: () => ({left:10, top:20, width, height}),
    getContext: () => ({fillRect(){}, drawImage(){++paints;}}),
  };
  const pick = () => handlers.pointerdown({clientX:10+width/2, clientY:20+height/2,
    preventDefault(){}, stopPropagation(){}});
  const flush = () => new Promise(resolve => setImmediate(resolve));
  const vp = createViewport(canvas, {
    getGeneration: () => gen, shouldPick: () => true, onPick: p => picks.push(p),
    onRender: req => new Promise(resolve => requests.push({req, resolve})),
  });
  const finish = async () => {
    const {req,resolve} = requests.shift();
    resolve({width:req.width,height:req.height,data_url:"test",scene_revision:9});
    await flush();
    images.shift().onload();
    await flush();
  };
  try {
    vp.requestRedraw({yaw:0});
    pick();
    assert.equal(picks.length, 0);
    await finish();
    width = 640; height = 360;
    vp.requestRedraw({yaw:1});
    pick();
    assert.equal(picks[0].x,160);
    assert.equal(picks[0].y,120);
    assert.equal(picks[0].state.yaw,0);
    assert.equal(picks[0].revision,9);
    assert.ok(picks[0].isCurrent());
    await finish();
    assert.ok(!picks[0].isCurrent(), "old click cannot affect a new camera frame");
    pick();
    assert.equal(picks[1].x,320);
    assert.equal(picks[1].y,180);
    assert.equal(picks[1].state.yaw,1);
    vp.requestRedraw({yaw:2});
    gen++;
    requests.shift().resolve({data_url:"old"});
    await flush();
    pick();
    assert.equal(picks.length,2);
    assert.ok(!picks[1].isCurrent());
    assert.equal(images.length,0);
    assert.equal(paints,2);
  } finally {
    vp.destroy();
    global.Image = oldImage;
  }
});
