const fs=require('fs'),vm=require('vm'),langs=JSON.parse(fs.readFileSync('assets/languages.json','utf8'));
let ok=0,failed=[],signature;
for(let code of Object.keys(langs)){
let file='assets/'+(code==='tr'?'index':code)+'.html';
let js=fs.readFileSync(file,'utf8').split('<script>')[1].split('</script>')[0].replace('/*LIST*/null',JSON.stringify(langs));
let main={},list={},sandbox={require,atob,btoa,console,confirm:()=>true,alert:m=>{throw Error(m)},scrollTo:()=>{},document:{getElementById:k=>k==='langs'?list:main},Uint8Array};
try{
let test=js+`
function controls(){for(let m of root.innerHTML.matchAll(/on(?:click|input|change)="([^"]*)"/g)) new Function(m[1])}
controls();languageMenu();controls();filterLanguages('Türkçe');if(!document.getElementById('langs').innerHTML.includes('data-code="tr"')) throw Error('search');back();
perfIntro();controls();showPerf(true,true,3,1,0);controls();back();
`+fs.readFileSync('tests/races.js','utf8').replace("console.log('PASS')","")+`
for(let i=0;i<4;i++){changeTab(i);controls();if(i===2)for(let j=0;j<3;j++){setMode(j);controls()}}
encoded(output())`;
let result=vm.runInNewContext(test,sandbox);
if(!signature)signature=result;if(signature!==result)throw Error('binary differs');
ok++;
}catch(e){failed.push(code);if(failed.length<4)console.error(code,e.message,e.stack.slice(-300))}
}
console.log(ok,'passed',failed.length,'failed',failed.join(','));
if(failed.length)process.exit(1)
