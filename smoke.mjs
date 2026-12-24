#!/usr/bin/env node
// Lanternkit — https://github.com/bboxy450/lanternkit Keep origin and credit reuse. https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
// The tool shape is adapted from Lanternmarch's tools/shot.mjs (https://github.com/bboxy450/lanternmarch).
//
// Twin Tides • Keep origin and credit reuse • https://github.com/bboxy450/bboxy450-twin-tides/blob/main/ATTRIBUTION.md
// Adapted from https://github.com/bboxy450/lanternkit test/web.mjs
import { createServer } from 'node:http';
import { readFile, mkdir, mkdtemp } from 'node:fs/promises';
import { writeFileSync, rmSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { tmpdir } from 'node:os';
import { extname, join, normalize } from 'node:path';

const root = import.meta.dirname;
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm' };
let base = process.argv[2], server = null;
if (!base) {
  server = createServer(async (req, res) => {
    const path = normalize(decodeURIComponent(new URL(req.url, 'http://x').pathname)).replace(/^(\.\.[/\\])+/, '');
    if (!['/', '/tides.wasm','/bboxy.js'].includes(path)) {res.writeHead(404);res.end();return}
    try { const body = await readFile(join(root, path === '/' ? 'index.html' : path)); res.writeHead(200, { 'content-type': TYPES[extname(path)] || 'text/html' }); res.end(body); }
    catch { res.writeHead(404); res.end('not found'); }
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  base = `http://127.0.0.1:${server.address().port}/`;
}
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const port = 9400 + Math.floor(Math.random() * 400);
const profile = await mkdtemp(join(tmpdir(), 'tides-'));
await mkdir('target',{recursive:true});
const chrome = spawn(process.env.CHROME || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', [
  '--headless=new', '--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist', '--force-device-scale-factor=1',
  '--window-size=1280,800', '--remote-debugging-port=' + port, '--user-data-dir=' + profile, 'about:blank'], { stdio: 'ignore' });
let ws = null;
try {
for (let i = 0; i < 80 && !ws; i++) {
  await sleep(150);
  try { const page = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === 'page'); if (page) ws = new WebSocket(page.webSocketDebuggerUrl); } catch { /* starting */ }
}
await new Promise((r) => ws.addEventListener('open', r));
let id = 0, thrown = [];
const pending = new Map();
ws.addEventListener('message', (ev) => {
  const m = JSON.parse(ev.data);
  if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); }
  else if (m.method === 'Runtime.exceptionThrown') { const d = m.params.exceptionDetails; thrown.push((d.exception?.description || d.text).slice(0, 600)); }
});
const send = (method, params = {}) => new Promise((r) => { const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const js = async (expression) => (await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true })).result.result?.value;
const until = async (expression, ms = 15000) => { for (let t = 0; t < ms; t += 100) { if (await js(expression)) return true; await sleep(100); } return false; };

await send('Runtime.enable');
await send('Page.enable');
await send('Page.addScriptToEvaluateOnNewDocument',{source:`
const instantiate=WebAssembly.instantiate
WebAssembly.instantiate=async (...args)=>{
 const host=args[1].bboxy
 const box=host.box_yaw
 host.box_yaw=(...v)=>{
  if(v[6]===0xff523b && v[0]===0)window.catchNear=v[2]>0
  box(...v)
 }
 const result=await instantiate(...args)
 window.cart=result.exports
 return result
}`})
await send('Page.navigate',{url:base})
async function expect(state){
 if (!await until('window.cart?.status()==='+state,10000))
  throw Error('Expected '+state+' got '+await js('window.cart?.status()')+thrown)
}
async function shot(name){
 await sleep(350)
 const {data}=(await send('Page.captureScreenshot')).result
 writeFileSync('target/'+name+'.png',Buffer.from(data,'base64'))
}
await expect(0)
await shot('start')
await send('Emulation.setTouchEmulationEnabled',{enabled:true})
async function tap(x=200,y=200){
 await send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x,y}]})
 await send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]})
}
await tap()
await expect(1)
await send('Emulation.setDeviceMetricsOverride',{width:390,height:844,deviceScaleFactor:1,mobile:true})
for(let i=0;i<4;i++){
 if(!await until('cart.round_index()==='+i))throw Error('missed round '+i)
 await sleep(1150)
 if(i===0)await shot('phone')
 if(await js('window.catchNear !== (cart.status()===3)'))await tap()
 await expect(2)
}
await expect(4)
await shot('win')
await tap()
await expect(0)
await shot('mobile')
if(thrown.length) throw Error(thrown.join(' | '))
console.log(base,'WebGL2: strike, follow four catches, repair, celebrate and replay passed')
} finally {
ws?.close(); chrome.kill(); server?.close(); await sleep(250)
rmSync(profile,{recursive:true,force:true})
}
