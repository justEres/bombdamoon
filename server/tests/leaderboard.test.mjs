// DOM/Fetch-Vertrag ohne Browser- oder WASM-Build prüfen.
import test from 'node:test';
import assert from 'node:assert/strict';
import vm from 'node:vm';
import {readFileSync} from 'node:fs';
const source = readFileSync(new URL('../../web/leaderboard.js', import.meta.url), 'utf8');

function setup(href='https://bombdamoon.example/', startResponse, boardEntries=[]) {
  const elements = new Map();
  class Element {
    constructor(id) {this.id=id;this.value='';this.checked=false;this.hidden=['score-form','load-more-board'].includes(id);this.disabled=false;this.children=[];this.handlers={};this.textContent='';}
    addEventListener(name,fn){this.handlers[name]=fn;}
    replaceChildren(){this.children=[];}
    append(child){this.children.push(child);}
    scrollIntoView(){this.scrolled=true;}
    focus(){this.focused=true;}
  }
  const element=id=>{if(!elements.has(id))elements.set(id,new Element(id));return elements.get(id);};
  const platformFilters=['browser','desktop'].map(value=>{
    const input=element(`platform-${value}`);input.value=value;input.checked=true;return input;
  });
  const difficultyFilters=['easy','normal','hard'].map(value=>{
    const input=element(`difficulty-${value}`);input.value=value;input.checked=true;return input;
  });
  const events={};const requests=[];const history=[];
  const context={
    document:{getElementById:element,createElement:()=>new Element(''),querySelectorAll:selector=>selector.includes('board-platform')?platformFilters:difficultyFilters},
    window:{addEventListener:(name,fn)=>events[name]=fn},
    localStorage:{getItem:()=>'',setItem(){}},
    location:{href},history:{replaceState:(_,__,url)=>history.push(url)},URL,URLSearchParams,Number,console,
    fetch:async(path,options)=>{
      const body=options.body?JSON.parse(options.body):null;
      requests.push({path,body});
      if(path==='/api/runs'&&startResponse)return startResponse(body);
      if(path.startsWith('/api/leaderboard?')) {
        const params=new URL(path,'https://bombdamoon.example').searchParams;
        const selectedPlatforms=params.get('platform').split(',');
        const selectedDifficulties=params.get('difficulty').split(',');
        const offset=Number(params.get('offset'));
        const limit=Number(params.get('limit'));
        const filtered=boardEntries.filter(entry=>selectedPlatforms.includes(entry.platform)&&selectedDifficulties.includes(entry.difficulty));
        return {ok:true,json:async()=>({entries:filtered.slice(offset,offset+limit),total:filtered.length,offset,limit})};
      }
      return {ok:true,json:async()=>path==='/api/runs'?{run_token:'a'.repeat(32)}:{}};
    },
  };
  vm.runInNewContext(source,context);
  return {context,elements,element,events,requests,history,platformFilters,difficultyFilters};
}
const flush=()=>new Promise(resolve=>setImmediate(resolve));

test('browser starts token at actual run start and finish preserves checkbox selections',async()=>{
  const s=setup();await flush();
  assert.equal(s.requests.some(r=>r.path==='/api/runs'),false);
  s.element('platform-desktop').checked=false;
  s.element('difficulty-hard').checked=false;
  await s.events['bombdamoon:run-start']({detail:{difficulty:'hard'}});
  assert.equal(s.element('score-form').hidden,true);
  await s.events['bombdamoon:run-finish']({detail:{elapsed_ms:854300}});
  assert.equal(s.element('score-form').hidden,false);
  assert.equal(s.element('platform-desktop').checked,false);
  assert.equal(s.element('difficulty-hard').checked,false);
  assert.match(s.element('score-summary').textContent,/Browser · Schwer/);
  s.element('player-name').value='Jürgen';
  await s.element('score-form').handlers.submit({preventDefault(){}});
  const post=s.requests.find(r=>r.path==='/api/leaderboard');
  assert.equal(post.body.run_token,'a'.repeat(32));assert.equal(post.body.elapsed_ms,854300);assert.equal(post.body.name,'Jürgen');
  assert.equal(s.element('score-form').hidden,true);
});
test('a restart discards a late previous token and its pending finish',async()=>{
  const resolvers=[];
  const s=setup(undefined,()=>new Promise(resolve=>resolvers.push(resolve)));
  const oldStart=s.context.window.bombdamoonLeaderboard.startRun('normal');
  const oldFinish=s.context.window.bombdamoonLeaderboard.finishRun(9000);
  const newStart=s.context.window.bombdamoonLeaderboard.startRun('easy');
  resolvers[0]({ok:true,json:async()=>({run_token:'a'.repeat(32)})});
  await oldStart;await oldFinish;
  assert.equal(s.element('score-form').hidden,true);
  resolvers[1]({ok:true,json:async()=>({run_token:'b'.repeat(32)})});await newStart;
  await s.context.window.bombdamoonLeaderboard.finishRun(7000);
  s.element('player-name').value='New';await s.element('score-form').handlers.submit({preventDefault(){}});
  assert.equal(s.requests.find(r=>r.path==='/api/leaderboard').body.run_token,'b'.repeat(32));
});
test('desktop result links preserve token only in memory without selecting a separate board',async()=>{
  const token='c'.repeat(32);
  const s=setup(`https://bombdamoon.example/?run_token=${token}&elapsed_ms=9000&difficulty=easy&platform=desktop#leaderboard`);
  await flush();
  assert.ok([...s.platformFilters,...s.difficultyFilters].every(input=>input.checked));
  assert.match(s.element('score-summary').textContent,/Desktop · Leicht/);
  assert.equal(s.element('score-form').hidden,false);
  assert.ok(!s.history[0].includes('run_token'));assert.ok(!s.history[0].includes('elapsed_ms'));
  assert.equal(s.requests.some(r=>r.path==='/api/runs'),false);
  s.element('player-name').value='Desktop';await s.element('score-form').handlers.submit({preventDefault(){}});
  assert.equal(s.requests.find(r=>r.path==='/api/leaderboard').body.run_token,token);
});
test('end screen button opens the board and focuses the pending result name',async()=>{
  const s=setup();await flush();
  s.events['bombdamoon:leaderboard-open']();
  assert.equal(s.element('leaderboard').scrolled,true);
  assert.notEqual(s.element('player-name').focused,true);
  await s.context.window.bombdamoonLeaderboard.startRun('normal');
  await s.context.window.bombdamoonLeaderboard.finishRun(9000);
  s.element('player-name').focused=false;
  s.events['bombdamoon:leaderboard-open']();
  assert.equal(s.element('player-name').focused,true);
});
test('one table includes all categories and pagination exposes every entry',async()=>{
  const entries=Array.from({length:145},(_,i)=>({id:i,name:`Name${i}`,elapsed_ms:1000+i,platform:i%2?'desktop':'browser',difficulty:['easy','normal','hard'][i%3]}));
  const s=setup(undefined,undefined,entries);await flush();
  const table=s.element('board-rows');
  assert.equal(table.children.length,100);
  assert.equal(table.children[0].children.length,5);
  assert.deepEqual(table.children[0].children.map(c=>c.textContent),['1','Name0','0:01,0','Browser','Leicht']);
  assert.deepEqual(table.children[1].children.map(c=>c.textContent),['2','Name1','0:01,0','Desktop','Normal']);
  assert.equal(s.element('load-more-board').hidden,false);
  await s.element('load-more-board').handlers.click();
  assert.equal(table.children.length,145);
  assert.equal(table.children.at(-1).children[0].textContent,'145');
  assert.equal(s.element('load-more-board').hidden,true);
  s.element('platform-desktop').checked=false;
  await s.element('platform-desktop').handlers.change();
  assert.equal(table.children.length,73);
  assert.ok(table.children.every(row=>row.children[3].textContent==='Browser'));
  s.element('difficulty-hard').checked=false;
  await s.element('difficulty-hard').handlers.change();
  assert.ok(table.children.every(row=>row.children[4].textContent!=='Schwer'));
  s.element('platform-browser').checked=false;
  await s.element('platform-browser').handlers.change();
  assert.equal(table.children.length,0);
  assert.equal(s.element('load-more-board').hidden,true);
  assert.equal(s.element('board-status').textContent,'Keine Kategorien ausgewählt.');
});
