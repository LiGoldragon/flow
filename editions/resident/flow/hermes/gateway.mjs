// Hermes owns authentication. Its short-lived attach grant travels only over
// a private pipe to the local WebSocket handshake, never over Flow's boundary.
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { isAbsolute, join } from 'node:path';
import { Refusal } from './session.mjs';

const protocol = 'hermes-gateway-v1';
const runFile = promisify(execFile);

export function childEnvironment(c) {
  const fields = ['hermesExecutable','home','hermesHome','runtimeDirectory'];
  if (!c || !fields.every(k => typeof c[k] === 'string' && isAbsolute(c[k])) ||
      typeof c.searchPath !== 'string' || !c.searchPath.split(':').every(p => isAbsolute(p)) ||
      !Number.isSafeInteger(c.timeoutMs) || c.timeoutMs < 1 || c.timeoutMs > 2147483647) {
    throw new Refusal('invalid-configuration');
  }
  // No ambient API key, proxy, gateway URL, credential store or live XDG
  // socket is forwarded. Provider logins belong to this private Hermes home.
  return {HOME:c.home, HERMES_HOME:c.hermesHome, CODEX_HOME:join(c.home,'.codex'),
    XDG_CONFIG_HOME:join(c.home,'.config'), XDG_DATA_HOME:join(c.home,'.local/share'),
    XDG_STATE_HOME:join(c.home,'.local/state'), XDG_CACHE_HOME:join(c.home,'.cache'),
    XDG_RUNTIME_DIR:c.runtimeDirectory, PATH:c.searchPath};
}

export function verifiedAttach(raw, profile) {
  let g, url;
  try { g = JSON.parse(raw); url = new URL(g.url); } catch { throw new Refusal('invalid-gateway-grant'); }
  if (g.state !== 'ready' || g.protocol !== protocol || g.endpoint?.profile_id !== profile ||
      typeof g.endpoint.instance_id !== 'string' || !g.endpoint.instance_id ||
      url.protocol !== 'ws:' || !['127.0.0.1','[::1]'].includes(url.hostname) ||
      url.username || url.password || url.search || url.hash || url.pathname !== '/api/ws' ||
      g.endpoint.api_origin !== 'http://' + url.host ||
      !Array.isArray(g.protocols) || g.protocols.length !== 2 || g.protocols[0] !== protocol ||
      typeof g.protocols[1] !== 'string' || !/^hermes-gateway-ticket\.[A-Za-z0-9._~-]+$/.test(g.protocols[1])) {
    throw new Refusal('invalid-gateway-grant');
  }
  return {url:url.href, protocols:g.protocols, instanceId:g.endpoint.instance_id};
}

export async function withGateway(c, operation, work) {
  const env = childEnvironment(c);
  let stdout;
  try {
    ({stdout} = await runFile(c.hermesExecutable,
      ['gateway','attach','--json', ...(operation === 'create' ? ['--start'] : []), '--timeout',String(c.timeoutMs / 1000)],
      {env, cwd:c.home, timeout:c.timeoutMs, maxBuffer:1024*1024}));
  } catch { throw new Refusal('gateway-attach-refused'); }
  const grant = verifiedAttach(stdout, c.hermesHome);
  let socket;
  try { socket = new WebSocket(grant.url, grant.protocols); }
  catch { throw new Refusal('gateway-connection-refused'); }
  const pending = new Map();
  let id = 0, ended = false;
  function end() {
    ended = true;
    for (const waiter of pending.values()) waiter.reject(new Refusal('gateway-outcome-unknown'));
  }
  socket.addEventListener('close', end);
  socket.addEventListener('error', end);
  socket.addEventListener('message', ({data}) => {
    let r;
    try { r = JSON.parse(data); } catch { end(); return; }
    if (!r || r.jsonrpc !== '2.0') { end(); return; }
    // Notifications and server-initiated requests (including approvals)
    // are not responses. This observer must never answer them for the user.
    if (Object.hasOwn(r, 'method')) return;
    const waiter = pending.get(r.id);
    if (!waiter) return;
    if (r.error && !Object.hasOwn(r, 'result') && Number.isSafeInteger(r.error.code))
      waiter.reject(new Refusal('gateway-rpc-' + r.error.code));
    else if (!Object.hasOwn(r, 'error') && Object.hasOwn(r, 'result')) waiter.resolve(r.result);
    else waiter.reject(new Refusal('gateway-outcome-unknown'));
  });
  async function rpc(method, params) {
    if (ended || socket.readyState !== WebSocket.OPEN) throw new Refusal('gateway-not-connected');
    const key = ++id;
    let timer;
    try {
      return await new Promise((resolve, reject) => {
        timer = setTimeout(() => reject(new Refusal('gateway-outcome-unknown')), c.timeoutMs);
        pending.set(key, {resolve, reject});
        try { socket.send(JSON.stringify({jsonrpc:'2.0',id:key,method,params})); }
        catch { reject(new Refusal('gateway-outcome-unknown')); }
      });
    } finally { clearTimeout(timer); pending.delete(key); }
  }
  let opening;
  try {
    await new Promise((resolve, reject) => {
      opening = setTimeout(() => reject(new Refusal('gateway-connect-timeout')), c.timeoutMs);
      socket.addEventListener('open', resolve, {once:true});
      for (const event of ['close','error']) socket.addEventListener(event,
        () => reject(new Refusal('gateway-connection-refused')), {once:true});
    });
    clearTimeout(opening);
    if (socket.protocol !== protocol) throw new Refusal('gateway-protocol-mismatch');
    const d = await rpc('runtime.describe', {});
    if (d?.instance_id !== grant.instanceId || d?.profile_id !== c.hermesHome ||
      !d?.capabilities?.includes('durable-admission-v1') || !d?.session_create?.sources?.includes('tui'))
      throw new Refusal('gateway-owner-mismatch');
    return await work(rpc);
  } finally { clearTimeout(opening); socket.close(); }
}
