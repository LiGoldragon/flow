// One request on stdin, one result on stdout. No gateway diagnostic, native
// account metadata or request text is ever part of an error.
import { readFile } from 'node:fs/promises';
import { Refusal, operate, validate } from './session.mjs';
import { withGateway } from './gateway.mjs';

try {
  if (process.argv.length !== 3) throw new Refusal('configuration-path-required');
  let config, input;
  try { config = JSON.parse(await readFile(process.argv[2], 'utf8')); }
  catch { throw new Refusal('invalid-configuration'); }
  try {
    const parts = [];
    for await (const data of process.stdin) parts.push(data);
    input = JSON.parse(Buffer.concat(parts).toString('utf8'));
  } catch { throw new Refusal('invalid-request'); }
  validate(input);
  const result = await withGateway(config, input.op,
    rpc => operate(rpc, config.hermesHome, input));
  console.log(JSON.stringify({ok:true,result}));
} catch (e) {
  console.log(JSON.stringify({ok:false,error:{code:e instanceof Refusal ? e.code : 'adapter-failure'}}));
  process.exitCode = 1;
}
