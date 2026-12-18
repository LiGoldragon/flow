import test from 'node:test';
import assert from 'node:assert/strict';
import { verifiedAttach, childEnvironment } from './gateway.mjs';

const profile = '/isolated/hermes';
function grant() {
  return {state:'ready',protocol:'hermes-gateway-v1',endpoint:{profile_id:profile,
    instance_id:'owner',api_origin:'http://127.0.0.1:12345'},url:'ws://127.0.0.1:12345/api/ws',
    protocols:['hermes-gateway-v1','hermes-gateway-ticket.synthetic']};
}
test('a local grant is bound to the profile and owner and never redirected', () => {
  assert.equal(verifiedAttach(JSON.stringify(grant()),profile).instanceId,'owner');
  for (const edit of [g=>g.state='starting',g=>g.endpoint.profile_id+='x',
    g=>g.url='ws://example.org/api/ws',g=>g.endpoint.api_origin='http://127.0.0.1:9',
    g=>g.url+='?ticket=x',g=>g.url='ws://abc@127.0.0.1:12345/api/ws',
    g=>g.protocols=['hermes-gateway-v1','wrong'],g=>g.protocols.reverse()]) {
    const g=grant(); edit(g);
    assert.throws(()=>verifiedAttach(JSON.stringify(g),profile),e=>e.code==='invalid-gateway-grant' &&
      !e.message.includes('synthetic'));
  }
});
test('only declared filesystem roots and executable search path reach the child', () => {
  const config = {home:'/test/user',hermesHome:profile,runtimeDirectory:'/test/run',searchPath:'/bin:/configured',
    hermesExecutable:'/bin/hermes',timeoutMs:1000};
  assert.deepEqual(childEnvironment(config),{HOME:'/test/user',HERMES_HOME:profile,CODEX_HOME:'/test/user/.codex',
    XDG_RUNTIME_DIR:'/test/run', XDG_CACHE_HOME:'/test/user/.cache', XDG_CONFIG_HOME:'/test/user/.config',
    XDG_DATA_HOME:'/test/user/.local/share',XDG_STATE_HOME:'/test/user/.local/state', PATH:'/bin:/configured'});
  for (const bad of [{home:''},{hermesHome:'relative'},{timeoutMs:0},{searchPath:'/bin:'}])
    assert.throws(()=>childEnvironment({...config,...bad}),e=>e.code==='invalid-configuration');
});

test('unauthenticated discovery emits no account material or prompt, and delivery never starts a gateway',async () => {
  const {mkdtemp,writeFile,readFile,rm} = await import('node:fs/promises');
  const {tmpdir} = await import('node:os');
  const {join} = await import('node:path');
  const {withGateway} = await import('./gateway.mjs');
  const dir = await mkdtemp(join(tmpdir(),'hermes-grant-fixture-'));
  try {
    const executable = join(dir,'hermes');
    await writeFile(executable, '#!'+process.execPath+'\n'+
      "require('node:fs').writeFileSync('args', JSON.stringify(process.argv.slice(2)));"+
      "process.stderr.write('SENSITIVE-FIXTURE-DIAGNOSTIC');process.exitCode=1", {mode:0o700});
    const c = {home:dir,hermesHome:dir,runtimeDirectory:dir,searchPath:'/bin',hermesExecutable:executable,timeoutMs:10000};
    await assert.rejects(withGateway(c,'submit',()=>assert.fail('no RPC without a grant')),
      e=>e.code==='gateway-attach-refused' && !String(e).includes('SENSITIVE'));
    assert.deepEqual(JSON.parse(await readFile(join(dir,'args'),'utf8')),['gateway','attach','--json','--timeout','10']);
  } finally {await rm(dir,{recursive:true,force:true});}
});

test('disconnect after sending is uncertain, never retried; a notification is not a response',async () => {
  const {mkdtemp,writeFile,rm} = await import('node:fs/promises');
  const {tmpdir} = await import('node:os');
  const {join} = await import('node:path');
  const {withGateway} = await import('./gateway.mjs');
  const dir = await mkdtemp(join(tmpdir(),'hermes-disconnect-fixture-'));
  const native = globalThis.WebSocket, methods = [];
  try {
    const g = grant(); g.endpoint.profile_id = dir;
    const executable = join(dir,'hermes');
    await writeFile(executable, '#!'+process.execPath+'\nconsole.log('+JSON.stringify(JSON.stringify(g))+');', {mode:0o700});
    globalThis.WebSocket = class extends EventTarget {
      static OPEN = 1;
      readyState = 1;
      protocol = 'hermes-gateway-v1';
      constructor() { super(); queueMicrotask(()=>this.dispatchEvent(new Event('open'))); }
      send(data) {
        const {id,method}=JSON.parse(data); methods.push(method);
        const message = value => this.dispatchEvent(new MessageEvent('message',{data:JSON.stringify(value)}));
        if (method === 'runtime.describe') {
          message({jsonrpc:'2.0',id,result:{instance_id:g.endpoint.instance_id,profile_id:dir,
            capabilities:['durable-admission-v1'],session_create:{sources:['tui']}}});
        } else {
          message({jsonrpc:'2.0',method:'event',params:{type:'message.complete'}});
          this.close();
        }
      }
      close() {this.readyState=3; this.dispatchEvent(new Event('close'));}
    };
    const c={home:dir,hermesHome:dir,runtimeDirectory:dir,searchPath:'/bin',hermesExecutable:executable,timeoutMs:10000};
    await assert.rejects(withGateway(c,'submit',rpc=>rpc('prompt.submit',{})),e=>e.code==='gateway-outcome-unknown');
    assert.deepEqual(methods,['runtime.describe','prompt.submit']);
  } finally {globalThis.WebSocket=native; await rm(dir,{recursive:true,force:true});}
});
