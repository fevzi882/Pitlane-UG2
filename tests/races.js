const assert=require('assert'),fs=require('fs');
let a=new Uint8Array(1750);a.set([78,50,83,86,16,0,0,0,5]);a[692]=1;a[537]=1;a[693]=255;
a.set([0,192,1,192,2,192,3,192,3,193],1736);put(a,1746,hash(a,12,1746),4);
assert(acceptFile(encoded(a)));changeTab(2);let data=fs.readFileSync('tests/map.bin');loadMap(encoded(data));assert(atlas);assert.equal(atlas.rows.length,5);
toggle(1);finishSelected();assert.equal(b[692],2);assert.deepEqual([...b.slice(24,29)],[1,0,0,0,0]);undo(false);assert(!dirty());
fillSelection(true);finishSelected();assert.deepEqual([...b.slice(24,29)],[1,0,0,1,1]);assert.equal(b[692],3);assert.equal(b[1556],1);
setMode(1);toggle(1);finishSelected();assert.equal(b[1560],2);assert.equal(b[26],0);undo(false);fillSelection(true);finishSelected();assert.equal(b[1560],6);assert.equal(b[20],5);let result=output();assert(acceptFile(encoded(result)));assert.equal(b[692],3);assert.equal(b[1560],6);
data[12+2]=7;assert.throws(()=>parseMap(data));assert.throws(()=>parseMap(data.slice(0,30)));sample();changeTab(2);setMode(1);fillSelection(true);finishSelected();assert.equal(b[1560],10);console.log('PASS')
