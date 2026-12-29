// Run from Windows/native after a full bake. Uses the existing canvas dependency.
const fs = require('node:fs');
const assert = require('node:assert/strict');
const {loadImage} = require('@napi-rs/canvas');

async function checkAtlas() {
    const header = fs.readFileSync('../../dist/native/clips.h','utf8');
    const bytes = fs.readFileSync('../../dist/native/frames.bin');
    const keys = Array.from(header.matchAll(/\{"(\w+)",L"/g), m=>m[1]);
    assert.deepEqual(keys, ['black','orange','calico','golden','panda','maodie','dog','pug','dachshund','retriever','hamster','rabbit']);
    assert.equal(new Set(keys).size, keys.length);

    const stride = Number(header.match(/coatOffset = (\d+);/)[1]);
    const clips = new Map();
    let total = 0;
    for(const [,name,start,dirs,count] of header.matchAll(/Clip (\w+)\{(\d+),(\d+),(\d+)\}/g)){
        assert.equal(+start,total,name);
        assert(!clips.has(name),name);
        clips.set(name,[+start,+dirs,+count]);
        total += dirs*count;
    }
    for(const [name,[start,dirs,count]] of clips){
        if(!name.startsWith('black_'))continue;
        keys.forEach((key,i)=>{
            const id = key+name.slice('black'.length);
            assert.deepEqual(clips.get(id),[start+i*stride,dirs,count],id);
        });
    }
    for(const key of keys){
        const own = ['walk','run','idle','stretch','pawLeft','pawRight','pawBoth','sit','lieDown','sleep','wake','roll','spinFall','purr360','meow'];
        for(const name of own)assert(clips.has(key+'_'+name),key+'_'+name);
    }
    assert.equal(clips.get('ball')[0],stride*keys.length);
    assert.equal(clips.get('ballFlip')[0],clips.get('ball')[0]+clips.get('ball')[2]);
    const tableBytes = total*24;
    let uniqueOffsets = new Set();
    for(let id=0;id<total;id++){
        const [,,w,h,start,length] = Array.from({length:6},(_,j)=>bytes.readInt32LE(id*24+j*4));
        assert(start>=tableBytes && length>0 && start+length<=bytes.length,'Frame '+id+' bounds');
        uniqueOffsets.add(start+':'+length);
        const image = await loadImage(bytes.subarray(start,start+length));
        assert.equal(image.width,w,'Width of frame '+id);
        assert.equal(image.height,h,'Height of frame '+id);
    }
    assert(uniqueOffsets.size<=total);
    console.log(keys.length,'coats,',stride,'frames per coat,',total,'frames decoded,',uniqueOffsets.size,'unique blobs');
}
checkAtlas().catch(error=>{console.error(error);process.exitCode=1;});