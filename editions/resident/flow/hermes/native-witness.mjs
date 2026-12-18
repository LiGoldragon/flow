// Run in the disposable loopback-only network AND PID namespace documented in
// README. The fake provider never chooses a tool, and no provider account is used.
import assert from 'node:assert/strict';
import { spawn, execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { createServer } from 'node:http';
import { readdir, readFile, mkdir, mkdtemp, writeFile } from 'node:fs/promises';
import { networkInterfaces } from 'node:os';
import { join } from 'node:path';
import { randomUUID } from 'node:crypto';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';

const [hermesExecutable, work, seconds] = process.argv.slice(2);
if (!work || !hermesExecutable || !Number.isFinite(Number(seconds)) || Number(seconds) < 1)
  throw Error('usage: native-witness.mjs HERMES_ABSOLUTE_PATH PRIVATE_SCRATCH TIMEOUT_SECONDS');
assert(Object.values(networkInterfaces()).flat().every(a => a.internal), 'offline namespace required');
assert((await readdir(work)).length === 0, 'empty private scratch required');
const pidStatus = await readFile('/proc/1/comm','utf8');
assert(!['systemd','init'].includes(pidStatus.trim()), 'private PID namespace required');
const root = await mkdtemp(join(work, 'fixture-'));
const home = join(root,'home'), hermesHome = join(home,'.hermes'), cwd = join(root,'project');
const runtimeDirectory = join(root,'run'), timeoutMs = Number(seconds) * 1000;
await Promise.all([mkdir(hermesHome,{recursive:true}),mkdir(runtimeDirectory,{mode:0o700}),mkdir(cwd)]);
const configPath = join(root, 'adapter.json');
await writeFile(configPath, JSON.stringify({hermesExecutable,home,hermesHome,runtimeDirectory,
  searchPath:process.env.PATH,timeoutMs}), {mode:0o600});
const adapter = fileURLToPath(new URL('./adapter.mjs',import.meta.url));
let matched = false, blocked = false;
const hold = 'hold-'+randomUUID();
const user = 'Unicode witness π 🌱\nsecond line', system = 'NATIVE-SYSTEM-' + randomUUID(), answer = 'fixture-ok';
const server = createServer(async (req,res) => {
  if (!req.url?.endsWith('/chat/completions')) { res.writeHead(404).end(); return; }
  const buffers = [];
  for await (const b of req) buffers.push(b);
  const body = JSON.parse(Buffer.concat(buffers));
  const contains = (m, text, exact) => (typeof m.content === 'string' ? [m.content]
    : (m.content ?? []).map(p => p.text).filter(Boolean)).some(s => exact ? s === text : s.includes(text));
  matched ||= body.messages.some(m => m.role === 'system' && contains(m,system,false)) &&
    body.messages.some(m => m.role === 'user' && contains(m,user,true));
  if (body.messages.some(m => m.role === 'user' && contains(m,hold,true))) {
    blocked = true;
    res.writeHead(200,{'Content-Type':'text/event-stream'}); res.write(': waiting for native interrupt\n\n');
    return;
  }
  const obj = {id:'chatcmpl-synthetic', model:'fake-model', created:1};
  if (!body.stream) {
    res.writeHead(200,{'Content-Type':'application/json'}).end(JSON.stringify({...obj,object:'chat.completion',
      choices:[{index:0,message:{role:'assistant',content:answer},finish_reason:'stop'}]}));
  } else {
    res.writeHead(200,{'Content-Type':'text/event-stream'});
    for (const [delta,reason] of [[{role:'assistant',content:answer},null],[{},'stop']])
      res.write('data: '+JSON.stringify({...obj,object:'chat.completion.chunk',choices:[
        {index:0,delta,finish_reason:reason}]})+'\n\n');
    res.end('data: [DONE]\n\n');
  }
});
await new Promise(resolve => server.listen(0,'127.0.0.1',resolve));
const port = server.address().port;
await writeFile(join(hermesHome,'config.yaml'), JSON.stringify({model:{provider:'custom',
  default:'fake-model',base_url:'http://127.0.0.1:'+port+'/v1',context_length:128000},
  telemetry:{shared_metrics:{enabled:false,send:false,offer_version:2}},
  auxiliary:{title_generation:{enabled:false}},auth:{adopt_external_logins:false},memory:{memory_enabled:false},updates:{check:false}}));
await writeFile(join(hermesHome,'.env'),'OPENAI_API_KEY=dummy-local-fixture\n', {mode:0o600});
async function run(input) {
  const child = spawn(process.execPath,[adapter,configPath],{stdio:['pipe','pipe','ignore']});
  const chunks = []; child.stdout.on('data', b=>chunks.push(b));
  const exit = new Promise((resolve,reject) => {child.on('error',reject);child.on('close',resolve);});
  child.stdin.end(JSON.stringify(input));
  const kill = setTimeout(()=>child.kill('SIGKILL'),timeoutMs*2);
  let code; try { code = await exit; } finally { clearTimeout(kill); }
  if (code === null || !chunks.length) throw Error(input.op+': adapter failed to answer');
  const out = JSON.parse(Buffer.concat(chunks));
  if (!out.ok) throw Error(input.op+': '+out.error.code);
  assert.equal(code,0);
  return out.result;
}
try {
  const seat = await run({op:'create',requestId:randomUUID(),cwd,provider:'custom',model:'fake-model',
    systemPrompt:system,toolsets:[]});
  assert(seat.sessionId && seat.storedSessionId);
  console.log('native: exact session created');
  const sessionId = seat.sessionId;
  await promisify(execFile)('python3',[fileURLToPath(new URL('./tui-witness.py',import.meta.url)),
    configPath,cwd,sessionId,seat.storedSessionId,join(root,'pane-tmp')],{timeout:timeoutMs+10000});
  console.log('native: stock TUI displayed the same stored session before its first prompt');
  const resumed = await run({op:'resume',sessionId});
  assert.equal(resumed.sessionId,sessionId); assert.equal(resumed.model,'fake-model');
  const admitted = await run({op:'submit',sessionId,submissionId:randomUUID(),text:user});
  const {admissionId} = admitted;
  assert(admissionId);
  const deadline = Date.now()+timeoutMs;
  let receipt = admitted;
  while (receipt.status !== 'terminal' && Date.now()<deadline) {
    assert.notEqual(receipt.status,'unknown');
    await delay(250); receipt = await run({op:'receipt',sessionId,admissionId});
  }
  assert.equal(receipt.status,'terminal'); assert.equal(receipt.outcome,'completed');
  assert(matched,'provider did not see exact Unicode user text with system-role marker');
  const history = await run({op:'transcript',sessionId});
  for (const [role,text] of [['user',user],['assistant',answer]]) {
    assert(history.rows.some(row=>row.role===role && !row.truncated && row.text===text),
      'native transcript missing '+role);
  }
  await assert.rejects(run({op:'receipt',sessionId:randomUUID(),admissionId}),/gateway-rpc-/);
  const held = await run({op:'submit',sessionId,submissionId:randomUUID(),text:hold});
  const limit = Date.now()+timeoutMs;
  while (!blocked && Date.now()<limit) await delay(100);
  assert(blocked,'second native turn did not reach the local provider');
  const active = await run({op:'resume',sessionId});
  assert(active.running);
  await assert.rejects(run({op:'interrupt',sessionId,generation:active.generation+1}), /stale-generation/);
  const stopped = await run({op:'interrupt',sessionId,generation:active.generation});
  assert.equal(stopped.sessionId,sessionId);
  let observed = held;
  while (observed.status !== 'terminal' && Date.now()<limit) {
    await delay(250); observed = await run({op:'receipt',sessionId,admissionId:held.admissionId});
  }
  assert.equal(observed.status,'terminal'); assert.equal(observed.outcome,'interrupted');
  console.log('native: exact active generation interrupted; stale generation refused');
  console.log('PASS: second client resumed; submitted, terminal completed, exact system/user in provider request, transcript and wrong-session refusal');
} finally {
  server.closeAllConnections(); await new Promise(r=>server.close(r));
  // Namespace init exits with this script, reaping the gateway. The enclosing
  // runner removes the entire temp directory only AFTER the namespace exits.
}
