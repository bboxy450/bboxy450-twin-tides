// Twin Tides • Keep origin and credit reuse • https://github.com/bboxy450/bboxy450-twin-tides/blob/main/ATTRIBUTION.md
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const bytes=readFileSync('tides.wasm')
for(const root of ['/Users/','/home/',process.cwd()])assert.ok(!bytes.includes(root))
let boxes=[], pressed=false,clock=0
const {instance:{exports:cart}}=await WebAssembly.instantiate(bytes,{bboxy:{
 sky(){},camera(){},key(){return 0},box_yaw(){if(!clock)boxes.push([...arguments])},
 input(p){
  const v=new DataView(cart.memory.buffer)
  v.setFloat64(p,clock,true)
  v.setFloat32(p+8,900,true)
  v.setFloat32(p+12,600,true)
  v.setUint32(p+28,Number(pressed),true)
 }
}})
function tick(tap=false){
 boxes=[]
 pressed=tap
 cart.frame(.05)
 return cart.status()
}
function spans(){
 const planks=boxes.filter(b=>b[6]===0xe68b48 || b[6]===0xffb85e)
 return [-1,1].map(sign=>planks.filter(b=>sign*b[2]>0 && b[1]>-.5).length)
}
assert.equal(tick(),0)
assert.deepEqual(spans(),[11,11])
assert.equal(tick(true),1)
for(let i=0;i<20;i++)tick()
assert.deepEqual(spans(),[11,0])
const crabs=boxes.filter(b=>b[6]===0xff523b)
assert.equal(crabs.length,2)
assert.equal(Math.abs(crabs[1][0]),0)
assert.ok(crabs[0][0]<-1)
for(let i=0;i<110;i++)tick()
assert.equal(cart.status(),5)
assert.equal(tick(true),0)
assert.deepEqual(spans(),[11,11])
tick(true)
tick(true)
for(let i=0;i<68;i++)tick()
assert.deepEqual(spans(),[11,11])
for(let i=0;i<400;i++)tick()
assert.equal(cart.status(),4)
assert.equal(tick(true),0)
console.log('WASM: one stale bridge, one reactive crab, ghost rejection, repair, star and replay passed')

// Independent random tapping at about one press per second, one attempt per trial.
let seed=42,wins=0
function random(){seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296}
for(let trial=0;trial<2000;trial++){
 clock=random()*120
 tick(true)
 for(let i=0;i<480 && cart.status()<4;i++)tick(random()<0.05)
 assert.ok(cart.status()>=4)
 if(cart.status()===4)wins++
 tick(true)
}
console.log('Blind first-try wins',wins,'/ 2000')
assert.ok(wins<=200)
