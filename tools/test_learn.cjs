'use strict';
const fs=require('node:fs');
const vm=require('node:vm');
const assert=require('node:assert/strict');
const html=fs.readFileSync('catalog/dist/learn.html','utf8');
const elements=new Map();
function element(){
    return {dataset:{},children:[],append(child){this.children.push(child)},
        setAttribute(name,value){this[name]=String(value)}};
}
for(const [,id] of html.matchAll(/ id="([^"]+)"/g))elements.set(id,element());
const get=id=>elements.get(id);
get('examples').textContent=html.split('type="application/json">')[1].split('</script>')[0];
const context={document:{getElementById:get,createElement:element},window:{},location:{hash:'#native'}};
vm.runInNewContext(html.split('<script>')[1].split('</script>')[0],context,{timeout:1000});
assert.equal(get('file').textContent,'examples/native.nx');
assert.equal(get('tabs').children.length,4);
for (const b of get('tabs').children){
    b.onclick();
    assert.equal(b['aria-pressed'],'true');
    assert.equal(get('cmd').textContent,'nexa run examples/'+b.dataset.file+'.nx --workers 2');
    get('mode').value='build';
    get('mode').onchange();
    assert.equal(get('cmd').textContent,'nexa build examples/'+b.dataset.file+'.nx --native --output '+b.dataset.file+'.exe');
    get('mode').value='run';
}
console.log('Lesson navigation, deep links and command switching passed');
