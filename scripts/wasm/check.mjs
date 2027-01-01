// node scripts/wasm/check.mjs: 50,000 moments converted, written and read inside WebAssembly give
// the same bits as on the computer, and the module needs nothing from outside.
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const MOMENTS = 50_000;
const here = dirname(fileURLToPath(import.meta.url));
const cargo = (args) => execFileSync('cargo', args, { cwd: here, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });

cargo(['build', '--release', '--locked', '--lib', '--target', 'wasm32-unknown-unknown']);
const wasm = new WebAssembly.Module(readFileSync(join(here, 'target/wasm32-unknown-unknown/release/leaptick_wasm_check.wasm')));
const imports = WebAssembly.Module.imports(wasm);
if (imports.length > 0) throw new Error(`the module asks for ${JSON.stringify(imports)}`);
const inside = BigInt.asUintN(64, new WebAssembly.Instance(wasm).exports.leaptick_digest(MOMENTS));
const outside = BigInt(cargo(['run', '--release', '--quiet', '--locked', '--', String(MOMENTS)]).trim());
if (inside !== outside) throw new Error(`WebAssembly got ${inside}, the computer ${outside}`);
console.log(`wasm: ${MOMENTS} moments with the same bits as on the computer, no imports`);
