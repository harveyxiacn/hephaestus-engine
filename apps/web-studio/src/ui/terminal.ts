import type { JsonPatchOp, PresentationMode } from '@heph/api';
import { toPointer } from '@heph/three-bridge';
import { errMsg, MODES, type Studio } from './../studio';

export interface TermIO {
  print(text: string, cls?: 'out' | 'err' | 'ok' | 'dim'): void;
}

const HELP = [
  'Agent command terminal — same verbs an AI agent uses against the daemon.',
  '  help                          this list',
  '  status                        revision / tick / digest / source',
  '  scenes | scene <id>           list or switch scene (kart, platformer, xr-lab)',
  '  mode <2d|3d|vr|ar|mr>         switch presentation',
  '  cam <free|scene>              camera source',
  '  play | pause | step [n] | reset',
  '  entities [filter]             list entities',
  '  get <name|uid>                dump an entity document',
  '  select <name|uid|none>        cosmetic highlight',
  '  set <name|uid> <path> <json>  stage replace, e.g. set PlayerKart components/rigidBody/mass 220',
  '  patch <json-ops>              stage raw RFC 6902 ops array',
  '  dry | apply | discard         dry-run / commit / drop staged patch',
  '  digest                        current Blake3 digest',
  '  xr <left|right|head> <trigger|squeeze> <on|off>   drive the XR simulator',
  '  http <GET|POST> <path> [json] raw daemon request (daemon source only)',
  '  clear                         clear the log',
];

export async function runCommand(studio: Studio, line: string, io: TermIO): Promise<void> {
  const trimmed = line.trim();
  if (!trimmed) return;
  const [cmd = '', ...rest] = tokenize(trimmed);
  const arg = rest.join(' ');
  try {
    switch (cmd.toLowerCase()) {
      case 'help':
      case '?':
        HELP.forEach((l) => io.print(l, 'dim'));
        return;
      case 'status': {
        const s = studio.adapter.status();
        io.print(`source=${studio.adapter.label}  scene=${studio.doc?.name ?? '—'}  rev=${s.revision}  tick=${s.tick}  ${s.paused ? 'paused' : 'running'}  hz=${s.hz}`);
        io.print(`digest=${s.digest}`, 'dim');
        return;
      }
      case 'digest':
        io.print(studio.adapter.status().digest || '(none yet)');
        return;
      case 'scenes':
        studio.scenes.forEach((s) => io.print(`${s.id.padEnd(12)} ${s.name}  [${s.dimension}]`));
        return;
      case 'scene': {
        if (!arg) return io.print('usage: scene <id>', 'err');
        if (!studio.scenes.some((s) => s.id === arg)) return io.print(`unknown scene "${arg}"`, 'err');
        await studio.switchScene(arg);
        return io.print(`scene → ${arg}`, 'ok');
      }
      case 'mode': {
        const m = arg.toLowerCase() as PresentationMode;
        if (!MODES.includes(m)) return io.print(`mode must be one of ${MODES.join(', ')}`, 'err');
        studio.setMode(m);
        return io.print(`presentation → ${m}`, 'ok');
      }
      case 'cam':
        if (arg !== 'free' && arg !== 'scene') return io.print('usage: cam <free|scene>', 'err');
        studio.bridge.setCameraSource(arg);
        return io.print(`camera → ${arg}`, 'ok');
      case 'play':
        await studio.play();
        return io.print('playing', 'ok');
      case 'pause':
        await studio.pause();
        return io.print('paused', 'ok');
      case 'step': {
        const n = arg ? Number(arg) : 1;
        if (!Number.isInteger(n) || n < 1 || n > 100000) return io.print('usage: step [n]', 'err');
        await studio.step(n);
        return io.print(`tick ${studio.adapter.status().tick}  digest ${studio.adapter.status().digest.slice(0, 16)}`, 'ok');
      }
      case 'reset':
        await studio.reset();
        return io.print('reset to tick 0', 'ok');
      case 'entities': {
        const q = arg.toLowerCase();
        const list = (studio.doc?.entities ?? []).filter((e) => !q || e.name.toLowerCase().includes(q) || (e.tags ?? []).some((t) => t.includes(q)));
        list.slice(0, 80).forEach((e) => io.print(`${e.uid}  ${e.name}${e.parent ? '  ⟵ ' + e.parent : ''}`));
        if (list.length > 80) io.print(`… ${list.length - 80} more`, 'dim');
        return;
      }
      case 'get': {
        const e = studio.findEntity(arg);
        return e ? io.print(JSON.stringify(e, null, 2)) : io.print(`no entity "${arg}"`, 'err');
      }
      case 'select': {
        if (arg === 'none' || arg === '') {
          studio.select(null);
          return io.print('selection cleared', 'dim');
        }
        const e = studio.findEntity(arg);
        if (!e) return io.print(`no entity "${arg}"`, 'err');
        studio.select(e.uid);
        return io.print(`selected ${e.name} (${e.uid})`, 'ok');
      }
      case 'set': {
        const [key, path, ...valParts] = rest;
        if (!key || !path || valParts.length === 0) return io.print('usage: set <name|uid> <path> <json>', 'err');
        const e = studio.findEntity(key);
        if (!e) return io.print(`no entity "${key}"`, 'err');
        let value: unknown;
        try {
          value = JSON.parse(valParts.join(' '));
        } catch {
          value = valParts.join(' ');
        }
        const idx = studio.entityIndex(e.uid);
        const tokens = path.replace(/^\//, '').split('/');
        const op: JsonPatchOp = { op: 'replace', path: toPointer(['entities', idx, ...tokens]), value };
        studio.stage(op);
        io.print(`staged ${op.op} ${op.path}`, 'ok');
        const r = await studio.dryRun();
        if (r) io.print(r.ok ? 'dry-run OK — type "apply" to commit' : `dry-run failed: ${r.error}`, r.ok ? 'ok' : 'err');
        return;
      }
      case 'patch': {
        const ops = JSON.parse(arg) as JsonPatchOp[];
        if (!Array.isArray(ops)) return io.print('patch expects a JSON array of ops', 'err');
        ops.forEach((o) => studio.stage(o));
        return io.print(`staged ${ops.length} ops`, 'ok');
      }
      case 'dry': {
        const r = await studio.dryRun();
        return io.print(r ? (r.ok ? `dry-run OK (${r.applied} ops)` : `dry-run failed: ${r.error}`) : 'nothing staged', r?.ok ? 'ok' : 'err');
      }
      case 'apply': {
        const r = await studio.apply();
        return io.print(r ? (r.ok ? `applied → revision ${r.revision}` : `rejected: ${r.error}`) : 'nothing staged', r?.ok ? 'ok' : 'err');
      }
      case 'discard':
        studio.discard();
        return io.print('staged patch dropped', 'dim');
      case 'xr': {
        const [who, what, onoff] = rest;
        const sim = studio.bridge.xrSimulator;
        if (who === 'head' || who === 'left' || who === 'right') {
          if (!what) {
            sim.setActive(who);
            return io.print(`simulator device → ${who}`, 'ok');
          }
          if (who !== 'head' && (what === 'trigger' || what === 'squeeze')) {
            sim.setButton(who, what, onoff !== 'off');
            return io.print(`${who} ${what} ${onoff === 'off' ? 'released' : 'pressed'}`, 'ok');
          }
        }
        return io.print('usage: xr <left|right|head> [trigger|squeeze on|off]', 'err');
      }
      case 'http': {
        if (!studio.adapter.request) return io.print('raw requests need the daemon source', 'err');
        const [method, path, ...b] = rest;
        if ((method !== 'GET' && method !== 'POST') || !path) return io.print('usage: http <GET|POST> <path> [json]', 'err');
        const res = await studio.adapter.request(method, path, b.length ? JSON.parse(b.join(' ')) : undefined);
        return io.print(JSON.stringify(res, null, 2));
      }
      case 'clear':
        studio.log.length = 0;
        studio.bus.emit('log');
        return;
      default:
        return io.print(`unknown command "${cmd}" — try "help"`, 'err');
    }
  } catch (err) {
    io.print(errMsg(err), 'err');
  }
}

/** Splits on whitespace but keeps JSON (…{}/[]/quotes…) intact after the first 3 tokens of set/patch/http. */
function tokenize(s: string): string[] {
  return s.split(/\s+/);
}
