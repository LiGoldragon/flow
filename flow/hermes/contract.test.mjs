import test from 'node:test';
import assert from 'node:assert/strict';
import {operate} from './session.mjs';

const profile = 'profile-a';
const sid = 'session-a';
const snapshot = (overrides = {}) => ({session_id: sid, stored_session_id: 'stored-a',
  execution_generation: 3, running: false,
  info: {provider: 'fake', model: 'model-a', reasoning_effort: 'none'}, ...overrides});
const admission = (overrides = {}) => ({ref: {profile_id: profile, session_id: sid},
  admission_id: 'admission-a', sequence: 1, status: 'queued', outcome: null,
  authority_epoch: 1, execution_generation: null, ...overrides});
const rpcTable = (table, calls = []) => async (method, params) => {
  calls.push({method, params});
  const reply = table[method];
  if (typeof reply === 'function') return reply(params);
  if (reply === undefined) throw new Error(`unexpected ${method}`);
  return structuredClone(reply);
};
const rejectsCode = async (promise, code) => {
  await assert.rejects(promise, error => error?.code === code);
};

test('create uses the canonical gateway request and returns the bound seat', async () => {
  const calls = [];
  const result = await operate(rpcTable({'session.create': snapshot()}, calls), profile, {
    op: 'create', requestId: 'request-a', cwd: '/tmp/project', provider: 'fake',
    model: 'model-a', systemPrompt: 'SYSTEM-A', reasoning: 'none', toolsets: ['terminal']
  });
  assert.deepEqual(result, {sessionId: sid, storedSessionId: 'stored-a', generation: 3,
    running: false, provider: 'fake', model: 'model-a', reasoning: 'none'});
  assert.deepEqual(calls, [{method: 'session.create', params: {
    request_id: 'request-a', source: 'tui', cwd: '/tmp/project', provider: 'fake',
    model: 'model-a', ignore_rules: true,
    client_env: {HERMES_EPHEMERAL_SYSTEM_PROMPT: 'SYSTEM-A'}, reasoning: 'none',
    toolsets: ['terminal']
  }}]);
});

test('submit resumes the exact session before admitting exactly one submission', async () => {
  const calls = [];
  const result = await operate(rpcTable({'session.resume': snapshot(), 'prompt.submit': admission()}, calls), profile, {
    op: 'submit', sessionId: sid, submissionId: 'submission-a', text: 'hello Δ'
  });
  assert.equal(result.admissionId, 'admission-a');
  assert.deepEqual(calls.map(c => c.method), ['session.resume', 'prompt.submit']);
  assert.deepEqual(calls[1].params, {session_id: sid, submission_id: 'submission-a', text: 'hello Δ'});
});

test('receipt requires exact admission correlation and preserves native status', async () => {
  const calls = [];
  const result = await operate(rpcTable({'prompt.receipt': admission({status: 'started', admission_id: 'admission-b'})}, calls), profile, {
    op: 'receipt', sessionId: sid, admissionId: 'admission-b'
  });
  assert.equal(result.status, 'started');
  assert.deepEqual(calls, [{method: 'prompt.receipt', params: {session_id: sid, admission_id: 'admission-b'}}]);
  await rejectsCode(operate(rpcTable({'prompt.receipt': admission({admission_id: 'other'})}), profile,
    {op: 'receipt', sessionId: sid, admissionId: 'admission-b'}), 'invalid-native-admission');
});

test('wrong identity, malformed replies, and unknown operations never succeed', async () => {
  await rejectsCode(operate(rpcTable({'session.resume': snapshot({session_id: 'other'})}), profile,
    {op: 'resume', sessionId: sid}), 'native-identity-mismatch');
  await rejectsCode(operate(rpcTable({'session.resume': {...snapshot(), info: null}}), profile,
    {op: 'resume', sessionId: sid}), 'invalid-native-snapshot');
  await rejectsCode(operate(async () => ({}), profile,
    {op: 'receipt', sessionId: sid, admissionId: 'a'}), 'invalid-native-admission');
  await rejectsCode(operate(async () => ({}), profile, {op: 'bogus', sessionId: sid}), 'unsupported-operation');
});

test('interrupt is generation-bound and cannot use stale or foreign handles', async () => {
  const calls = [];
  const result = await operate(rpcTable({
    'session.resume': snapshot({execution_generation: 7}),
    'session.interrupt': {ref: {profile_id: profile, session_id: sid}, execution_generation: 7, execution_state: 'interrupting'}
  }, calls), profile, {op: 'interrupt', sessionId: sid, generation: 7});
  assert.deepEqual(result, {sessionId: sid, generation: 7, state: 'interrupting'});
  await rejectsCode(operate(rpcTable({'session.resume': snapshot({execution_generation: 7})}), profile,
    {op: 'interrupt', sessionId: sid, generation: 6}), 'stale-generation');
  await rejectsCode(operate(rpcTable({'session.resume': snapshot(), 'session.interrupt': {
    ref: {profile_id: 'other', session_id: sid}, execution_generation: 3, execution_state: 'done'
  }}), profile, {op: 'interrupt', sessionId: sid, generation: 3}), 'native-identity-mismatch');
});

test('transcript reads only the requested session and returns cursor/readback fields', async () => {
  const calls = [];
  const result = await operate(rpcTable({'session.transcript': {
    session_id: sid, reset: false, next_cursor: 'cursor-2',
    rows: [{role: 'user', row_kind: 'message', text: 'hello'}, {role: 'assistant', row_kind: 'message', text: null, truncated: true}]
  }}, calls), profile, {op: 'transcript', sessionId: sid, cursor: 'cursor-1'});
  assert.deepEqual(result, {sessionId: sid, reset: false, nextCursor: 'cursor-2', rows: [
    {role: 'user', kind: 'message', text: 'hello', truncated: false},
    {role: 'assistant', kind: 'message', text: null, truncated: true}
  ]});
  assert.deepEqual(calls[0].params, {session_id: sid, order: 'oldest', cursor: 'cursor-1'});
  await rejectsCode(operate(rpcTable({'session.transcript': {session_id: 'other', reset: false, next_cursor: null, rows: []}}), profile,
    {op: 'transcript', sessionId: sid}), 'native-identity-mismatch');
});

test('invalid local inputs are refused before any RPC and never replay/fallback', async () => {
  let count = 0;
  const rpc = async () => { count++; return snapshot(); };
  await rejectsCode(operate(rpc, profile, {op: 'create', requestId: 'r', cwd: 'relative', provider: 'p', model: 'm', systemPrompt: ''}), 'invalid-request');
  await rejectsCode(operate(rpc, profile, {op: 'submit', sessionId: sid, submissionId: '', text: 'x'}), 'invalid-request');
  await rejectsCode(operate(rpc, profile, {op: 'transcript', sessionId: sid, cursor: 4}), 'invalid-request');
  assert.equal(count, 0);
});
