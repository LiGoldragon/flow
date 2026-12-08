// The canonical Nous Hermes gateway protocol, not the older stdio sidecar protocol.
// This module never receives an attach ticket or the account's credentials.
import { isAbsolute } from 'node:path';

export class Refusal extends Error {
  constructor(code) { super(code); this.code = code; }
}

function requireValue(ok, code = 'invalid-request') {
  if (!ok) throw new Refusal(code);
}

const string = v => typeof v === 'string' && v.length > 0;
const nat = v => Number.isSafeInteger(v) && v >= 0;
const record = v => v !== null && typeof v === 'object' && !Array.isArray(v);

function shape(input, required, optional = []) {
  requireValue(record(input) && required.every(k => Object.hasOwn(input, k)) &&
    Object.keys(input).every(k => ['op', ...required, ...optional].includes(k)));
}

function matchReference(ref, profile, session) {
  requireValue(ref?.profile_id === profile && ref?.session_id === session, 'native-identity-mismatch');
}

function snapshot(reply, expected) {
  requireValue(string(reply?.session_id) && string(reply.stored_session_id), 'invalid-native-snapshot');
  if (expected !== undefined) requireValue(reply.session_id === expected, 'native-identity-mismatch');
  requireValue(nat(reply.execution_generation) && typeof reply.running === 'boolean' && record(reply.info),
    'invalid-native-snapshot');
  return { sessionId: reply.session_id, storedSessionId: reply.stored_session_id,
    generation: reply.execution_generation, running: reply.running,
    provider: reply.info.provider ?? null, model: reply.info.model ?? null,
    reasoning: reply.info.reasoning_effort ?? null };
}

function admission(reply, profile, session, expected) {
  requireValue(record(reply?.ref), 'invalid-native-admission');
  matchReference(reply.ref, profile, session);
  requireValue(string(reply.admission_id) && (expected === undefined || reply.admission_id === expected) &&
    ['queued','started','unknown','terminal'].includes(reply.status) && nat(reply.sequence) &&
    nat(reply.authority_epoch) && (reply.execution_generation === null || nat(reply.execution_generation)) &&
    (reply.outcome === null || typeof reply.outcome === 'string'), 'invalid-native-admission');
  return { sessionId: session, admissionId: reply.admission_id, sequence: reply.sequence,
    status: reply.status, outcome: reply.outcome, authorityEpoch: reply.authority_epoch,
    generation: reply.execution_generation };
}

export function validate(input) {
  requireValue(record(input));
  if (input.op === 'create') {
    shape(input, ['requestId','cwd','provider','model','systemPrompt'], ['reasoning','toolsets']);
    requireValue([input.requestId,input.cwd,input.model,input.provider].every(string) && isAbsolute(input.cwd) &&
      typeof input.systemPrompt === 'string' && (input.reasoning === undefined || string(input.reasoning)) &&
      (input.toolsets === undefined || (Array.isArray(input.toolsets) && input.toolsets.every(string))));
    return;
  }
  requireValue(string(input.sessionId));
  switch (input.op) {
    case 'resume': shape(input, ['sessionId']); break;
    case 'submit':
      shape(input, ['sessionId','submissionId','text']);
      requireValue(string(input.submissionId) && string(input.text)); break;
    case 'receipt':
      shape(input, ['sessionId','admissionId']); requireValue(string(input.admissionId)); break;
    case 'interrupt':
      shape(input, ['sessionId','generation']); requireValue(nat(input.generation)); break;
    case 'transcript':
      shape(input, ['sessionId'], ['cursor']);
      requireValue(input.cursor === undefined || string(input.cursor)); break;
    default: throw new Refusal('unsupported-operation');
  }
}

export async function operate(rpc, profile, input) {
  validate(input);
  requireValue(string(profile));
  if (input.op === 'create') {
    const reply = await rpc('session.create', { request_id: input.requestId, source: 'tui',
      cwd: input.cwd, provider: input.provider, model: input.model,
      ignore_rules: true, client_env: { HERMES_EPHEMERAL_SYSTEM_PROMPT: input.systemPrompt },
      ...(input.reasoning === undefined ? {} : {reasoning: input.reasoning}),
      ...(input.toolsets === undefined ? {} : {toolsets: input.toolsets}) });
    const seat = snapshot(reply);
    requireValue(seat.provider === input.provider && seat.model === input.model, 'native-route-mismatch');
    return seat;
  }
  const sid = input.sessionId;
  const resume = async () => snapshot(await rpc('session.resume',
    {session_id: sid, omit_messages: true}), sid);
  switch (input.op) {
    case 'resume':
      return await resume();
    case 'submit': {
      // Each command owns a new connection. Subscribing to this exact native
      // session (never latest/title) is required before the owner admits input.
      await resume();
      return admission(await rpc('prompt.submit', {session_id: sid, submission_id: input.submissionId,
        text: input.text}), profile, sid);
    }
    case 'receipt':
      return admission(await rpc('prompt.receipt', {session_id: sid, admission_id: input.admissionId}),
        profile, sid, input.admissionId);
    case 'interrupt': {
      const seat = await resume();
      requireValue(seat.generation === input.generation, 'stale-generation');
      const reply = await rpc('session.interrupt', {session_id: sid, execution_generation: input.generation});
      matchReference(reply?.ref, profile, sid);
      requireValue(nat(reply.execution_generation) && string(reply.execution_state), 'invalid-native-handle');
      return {sessionId: sid, generation: reply.execution_generation, state: reply.execution_state};
    }
    case 'transcript': {
      const page = await rpc('session.transcript', {session_id: sid, order: 'oldest',
        ...(input.cursor === undefined ? {} : {cursor:input.cursor})});
      requireValue(page?.session_id === sid, 'native-identity-mismatch');
      requireValue(Array.isArray(page.rows) && typeof page.reset === 'boolean' &&
        (page.next_cursor === null || string(page.next_cursor)), 'invalid-native-transcript');
      return {sessionId: sid, reset: page.reset, nextCursor: page.next_cursor,
        rows: page.rows.map(row => {
          requireValue(record(row) && string(row.role) && string(row.row_kind), 'invalid-native-transcript');
          return {role: row.role, kind: row.row_kind, text: row.text ?? null, truncated: row.truncated === true};
        })};
    }
    default: throw new Refusal('unsupported-operation');
  }
}
