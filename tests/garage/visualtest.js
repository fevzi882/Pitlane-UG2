const fs=require('fs'),vm=require('vm'),assert=require('assert')
let catalog=Object.fromEntries(fs.readFileSync('tables','utf8').trim().split('\n').map(x=>x.split(' ')))
let files=fs.readdirSync('app/assets').filter(x=>x.endsWith('.html'))
for(let file of files){
 const js=fs.readFileSync('app/assets/'+file,'utf8').split('<script>')[1].split('</script>')[0]
 vm.runInNewContext(js+`
 visualDemo();assert.equal(kind,'N2MC');assert.equal(visualModel(),'PEUGOT');assert.equal(n,31);assert.equal(carTitle('206'),'Peugeot 206');assert.equal(carTitle('CUSTOM'),'CUSTOM');assert(root.innerHTML.includes('Opel Corsa'));
 visualTarget='PEUGOT';visualLoad(visualTicket,catalog);assert.deepEqual(visualData.rims,[[2,'GRAVIS I · 17″']]);assert.equal(visualData.parts[1][0],'Body2');assert.equal(visualData.vinyl[0],'Fire');assert.equal(visualData.audio[0][1],'Speaker');assert.equal(visualData.decals[0],'Brand');
 assert.equal(visualData.titles.size,2);assert.equal(visualData.titles.get(shopHash('PEUGOT_KIT01_FRONT_BUMPER')),'SNYPER');
 assert.equal(shopTitle(visualData,11,'KITW01'),'VAPOR');assert(root.innerHTML.includes('SNYPER'));assert(root.innerHTML.includes('VAPOR'));
 const before=output();applyKit(1);assert.deepEqual([b[45],b[142],b[143],b[111]],[1,2,1,0]);undo(false);assert.deepEqual(output(),before);
 importTitles(visualTicket,'AA==');assert(visualData.badFile);assert.equal(visualData.titles.size,2);importTitles(visualTicket,catalog.names);assert(visualData.manual);
 const original=output();let el={value:'1',parentNode:{firstChild:{textContent:'X'}}};
 for(let i=0;i<9;i++){
 visualPage=i;draw();assert(root.innerHTML.includes('vshop'));for(let m of root.innerHTML.matchAll(/on(?:click|input|change)="([^"]*)"/g))new Function(m[1])}
 visualChange(el,45,1,64,0);visualChange(el,46,1,64,0);visualChange({...el,value:'2'},140,2,4095,48);visualBit(151,4,'carbon');visualChange(el,154,1,3,0);visualChange(el,63,1,95,0);visualChange(el,112,2,4095,0)
 let out=output();assert.equal(out[45],1);assert.equal(out[46],1);assert.equal(get(out,140,2),2);assert.equal(out[151],4);assert.equal(out[63],1);assert.equal(out[117],0);assert.deepEqual(out.slice(158),original.slice(158));assert.equal(get(out,20,4),hash(out,24,out.length));
 while(historyList.length)undo(false);assert.deepEqual(output(),original);while(redoList.length)undo(true);assert.deepEqual(output(),out);
 assert(acceptFile(encoded(out),true));assert.deepEqual(output(),out);
 slot=1;visualChange(el,213,1,64,0);assert.deepEqual(output().slice(24,192),out.slice(24,192));
 `,{assert,catalog,atob,btoa,Uint8Array,scrollTo:()=>{},alert:m=>{throw Error(m)},document:{getElementById:()=>({})}})
}
console.log(files.length,'visual tests passed')
