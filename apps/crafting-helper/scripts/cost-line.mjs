// Measures, in a real Chromium layout, that a route's cost total sits on one
// line of its own and never overflows its pane (`ui-design.md` § "Mode
// planning", the Cost line; since 1.0.2, `crafting-helper-1-0-2-fracture`).
//
// For every view fixture under `fixtures/views/` that carries `prices` and a
// cost with at least one amount, in both themes (`&theme=exile`,
// `&theme=claude`) at 960x680 (the default), 880x680 (the narrowest
// two-column layout) and 600x480 (the smallest window), each drawn total
// (`.cost-total`: Rust's qualifier and the amounts, without the label and the
// basis) must lay out as exactly one line box, no wider than its own box and
// inside its scroll pane's content box, with the label and the basis on lines
// of their own. Then the same again with the stress amounts written into the
// amount elements (`at least 1,250,000 Divine, 12,500 Chaos, 1,250 Exalted`:
// a cost is one amount carried between the orbs since 1.0.5, so a fixture may
// show fewer parts, and the script adds the missing ones).
//
// jsdom does no layout, so this drives headless Edge (Chromium, the engine
// WebView2 runs) over the DevTools protocol with Node's own `WebSocket`, and
// serves the page with the installed Vite's dev server, in the manner of
// `scroll-height.mjs`. No package beyond the app's own is used.
//
//   node apps/crafting-helper/scripts/cost-line.mjs                # measure the fixtures
//   node apps/crafting-helper/scripts/cost-line.mjs --self-check   # the positive control alone
//   node apps/crafting-helper/scripts/cost-line.mjs --total='.cost-line .line'
//
// The positive control runs first in every run (AGENTS.md § "Prove the
// Instrument"): on synthetic pages, a total in a pane too narrow for it must
// be reported as wrapping, a non-wrapping one as overflowing, one beside its
// label and basis as sharing their line, one in a wide pane as passing, and
// the stress amounts must fill a total that showed one part alone.
// `--total=<selector>` measures other elements as the total (the line before
// 1.0.2 was `.cost-line .line`, label and basis inline with it).
//
// Prints each failure and exits 1 on any (or when the control does not
// behave); exits 2, never 0, when Edge or the page cannot start. Edge is
// found at its usual install paths, or at `MSEDGE` when set.

import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createServer as netServer } from 'node:net';

const APP = join(dirname(fileURLToPath(import.meta.url)), '..');
const SIZES = [
  { width: 960, height: 680 },
  { width: 880, height: 680 },
  { width: 600, height: 480 },
];
const THEMES = ['exile', 'claude'];
/** The stress total's parts, in the order Rust writes them. */
const STRESS = [
  ['Divine', '1,250,000'],
  ['Chaos', '12,500'],
  ['Exalted', '1,250'],
];
const STRESS_QUALIFIER = 'at least';
const START_TIMEOUT_MS = 30_000;
const RENDER_TIMEOUT_MS = 15_000;

class StartFailure extends Error {}

function edgePath() {
  const candidates = [
    process.env.MSEDGE,
    'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe',
    'C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe',
  ].filter(Boolean);
  const found = candidates.find((path) => existsSync(path));
  if (!found) throw new StartFailure(`Edge not found (looked at ${candidates.join(', ')}; set MSEDGE)`);
  return found;
}

/** A port nothing listens on right now, from the OS. */
function freePort() {
  return new Promise((resolve, reject) => {
    const server = netServer();
    server.unref();
    server.on('error', reject);
    server.listen(0, '127.0.0.1', () => {
      const { port } = server.address();
      server.close(() => resolve(port));
    });
  });
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function until(what, timeoutMs, probe) {
  const deadline = Date.now() + timeoutMs;
  for (;;) {
    const value = await probe();
    if (value) return value;
    if (Date.now() > deadline) throw new StartFailure(`timed out after ${timeoutMs} ms waiting for ${what}`);
    await sleep(100);
  }
}

/** One DevTools connection to the browser; commands carry a session id once attached to the page. */
async function devtools(url) {
  const socket = new WebSocket(url);
  await new Promise((resolve, reject) => {
    socket.addEventListener('open', resolve, { once: true });
    socket.addEventListener('error', () => reject(new StartFailure(`DevTools socket ${url} failed to open`)), { once: true });
  });
  let next = 0;
  const pending = new Map();
  const listeners = new Set();
  socket.addEventListener('message', (event) => {
    const message = JSON.parse(String(event.data));
    if (message.id !== undefined && pending.has(message.id)) {
      const { resolve, reject } = pending.get(message.id);
      pending.delete(message.id);
      if (message.error) reject(new Error(`${message.error.message} (${message.error.code})`));
      else resolve(message.result);
    } else {
      for (const listener of listeners) listener(message);
    }
  });
  return {
    send(method, params = {}, sessionId) {
      const id = ++next;
      socket.send(JSON.stringify({ id, method, params, ...(sessionId ? { sessionId } : {}) }));
      return new Promise((resolve, reject) => pending.set(id, { resolve, reject }));
    },
    on(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    close() {
      socket.close();
    },
  };
}

// --- Runs in the page -------------------------------------------------------

// Each total's line boxes and extent against its own box and its pane. Only
// text in the flow counts: a visually hidden part (absolute, 1 px, clipped) is
// not on the line, though its text still has a layout box.
function measureTotalsInPage(selector) {
  const describe = (el) =>
    el.tagName.toLowerCase() +
    Array.from(el.classList)
      .filter((name) => !name.startsWith('svelte-'))
      .map((name) => `.${name}`)
      .join('');
  const path = (el) => {
    const parts = [];
    for (let at = el; at && at !== document.body; at = at.parentElement) parts.unshift(describe(at));
    return parts.slice(-3).join(' > ');
  };
  const outOfFlow = (node, stop) => {
    for (let at = node.parentElement; at && at !== stop.parentElement; at = at.parentElement) {
      const style = getComputedStyle(at);
      if (style.display === 'none' || ['absolute', 'fixed'].includes(style.position)) return true;
    }
    return false;
  };
  const textRects = (el) => {
    const rects = [];
    const walker = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      if (!node.textContent.trim() || outOfFlow(node, el)) continue;
      const range = document.createRange();
      range.selectNodeContents(node);
      for (const r of range.getClientRects()) if (r.width > 0 && r.height > 0) rects.push(r);
    }
    return rects;
  };
  // Rects whose vertical spans overlap share a line box.
  const lines = (rects) => {
    const sorted = [...rects].sort((a, b) => a.top - b.top);
    const out = [];
    for (const r of sorted) {
      const last = out.at(-1);
      if (last && r.top < last.bottom - 1) last.bottom = Math.max(last.bottom, r.bottom);
      else out.push({ top: r.top, bottom: r.bottom });
    }
    return out;
  };
  const paneOf = (el) => {
    for (let at = el.parentElement; at; at = at.parentElement) {
      if (at === document.body || at === document.documentElement) break;
      const style = getComputedStyle(at);
      if (style.overflowX !== 'visible' || style.overflowY !== 'visible') return at;
    }
    return document.documentElement;
  };

  const out = [];
  for (const total of document.querySelectorAll(selector)) {
    const rects = textRects(total);
    const where = path(total);
    if (rects.length === 0) {
      out.push({ where, problems: ['draws no text'] });
      continue;
    }
    const left = Math.min(...rects.map((r) => r.left));
    const right = Math.max(...rects.map((r) => r.right));
    const box = total.getBoundingClientRect();
    const pane = paneOf(total);
    const paneBox = pane.getBoundingClientRect();
    const paneStyle = getComputedStyle(pane);
    const paneLeft = paneBox.left + pane.clientLeft + parseFloat(paneStyle.paddingLeft);
    const paneRight = paneBox.left + pane.clientLeft + pane.clientWidth - parseFloat(paneStyle.paddingRight);
    const own = lines(rects);
    const problems = [];
    if (own.length !== 1) problems.push(`wraps onto ${own.length} lines`);
    if (right > box.right + 0.5) problems.push(`overflows its own box by ${(right - box.right).toFixed(1)} px`);
    if (right > paneRight + 0.5 || left < paneLeft - 0.5) {
      problems.push(`overflows its pane ${path(pane)} by ${Math.max(right - paneRight, paneLeft - left).toFixed(1)} px`);
    }
    // The label and the basis sit off the total's line.
    const block = total.closest('.cost-line') ?? total.parentElement;
    for (const other of block.querySelectorAll('.label, .basis')) {
      if (total.contains(other) || other.contains(total)) continue;
      const shared = lines(textRects(other)).some((l) => own.some((o) => l.top < o.bottom - 1 && o.top < l.bottom - 1));
      if (shared) problems.push(`shares its line with ${describe(other)}`);
    }
    out.push({ where, lines: own.length, width: Math.round(right - left), pane: Math.round(paneRight - paneLeft), problems });
  }
  return out;
}

// Writes the stress total into every total: its qualifier, then one amount
// element per part, each a copy of the total's first, so the page's own
// styles apply. A total has no qualifier unless it is a lower bound, and only
// the parts that are not 0. Returns how many totals hold every part.
function stressInPage(selector, parts, qualifier) {
  let full = 0;
  for (const total of document.querySelectorAll(selector)) {
    const amounts = [...total.querySelectorAll('.amount[data-unit]')];
    if (amounts.length === 0) continue;
    const model = amounts[0].cloneNode(true);
    const own = total.querySelector('.qualifier');
    const q = own ? own.cloneNode(true) : document.createElement('span');
    q.className = own ? own.className : 'qualifier';
    q.textContent = qualifier;
    const nodes = [q];
    parts.forEach(([unit, value], i) => {
      const amount = model.cloneNode(true);
      amount.setAttribute('data-unit', unit);
      amount.querySelector('.value').textContent = value;
      amount.querySelector('.unit').textContent = unit;
      amount.querySelector('.sep')?.remove();
      if (i < parts.length - 1) amount.append(',');
      nodes.push(' ', amount);
    });
    total.replaceChildren(...nodes);
    if (total.querySelectorAll('.amount[data-unit]').length === parts.length) full += 1;
  }
  return full;
}

// --- The browser ------------------------------------------------------------

async function openBrowser(cleanups) {
  const profile = mkdtempSync(join(tmpdir(), 'ch-cost-line-'));
  cleanups.push(() => removeProfile(profile));
  const edge = spawn(
    edgePath(),
    [
      '--headless=new',
      '--remote-debugging-port=0',
      `--user-data-dir=${profile}`,
      '--no-first-run',
      '--no-default-browser-check',
      '--disable-extensions',
      '--disable-gpu',
      '--hide-scrollbars=false',
      'about:blank',
    ],
    { stdio: 'ignore' },
  );
  let edgeExit = null;
  edge.on('exit', (code) => (edgeExit = code));
  edge.on('error', (error) => (edgeExit = String(error)));
  cleanups.push(() => killTree(edge));

  // Edge writes its DevTools port to the profile; its launcher may hand the
  // browser to a process of its own and exit 0 at once (`scroll-height.mjs`).
  const activePort = join(profile, 'DevToolsActivePort');
  const [devtoolsPort, browserPath] = await until('Edge to open its DevTools port', START_TIMEOUT_MS, () => {
    if (edgeExit !== null && edgeExit !== 0) throw new StartFailure(`Edge exited early (${edgeExit})`);
    if (!existsSync(activePort)) return null;
    const lines = readFileSync(activePort, 'utf8').split(/\r?\n/);
    return lines.length >= 2 && lines[1] ? lines : null;
  });
  const cdp = await devtools(`ws://127.0.0.1:${devtoolsPort}${browserPath}`);
  cleanups.push(() => cdp.close());
  cleanups.push(() => Promise.race([cdp.send('Browser.close').catch(() => {}), sleep(2000)]));

  const { targetId } = await cdp.send('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
  const page = (method, params) => cdp.send(method, params, sessionId);
  const errors = [];
  cdp.on((message) => {
    if (message.sessionId !== sessionId) return;
    if (message.method === 'Runtime.exceptionThrown') {
      errors.push(message.params.exceptionDetails.exception?.description ?? message.params.exceptionDetails.text);
    }
  });
  await page('Page.enable');
  await page('Runtime.enable');
  const evaluate = async (expression) => {
    const result = await page('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (result.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description ?? result.exceptionDetails.text);
    return result.result.value;
  };
  const settle = () => evaluate('document.fonts.ready.then(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))))');
  const resize = (size) => page('Emulation.setDeviceMetricsOverride', { ...size, deviceScaleFactor: 1, mobile: false });
  return { page, evaluate, settle, resize, errors };
}

const call = (fn, ...args) => `(${fn.toString()})(${args.map((a) => JSON.stringify(a)).join(', ')})`;

// The synthetic pages of the positive control: what each must report.
const CONTROL_STYLE = `
  body { margin: 0; font: 14px/20px sans-serif; }
  .pane { overflow-y: auto; padding: 0 8px; box-sizing: border-box; }
  .nowrap { white-space: nowrap; display: block; }`;
const CONTROL_TOTAL = `<span class="qualifier">at least</span> <span class="amount" data-unit="Divine"><span class="value">1,250,000</span> <span class="unit">Divine</span><span class="sep">,</span></span> <span class="amount" data-unit="Chaos"><span class="value">12,500</span> <span class="unit">Chaos</span><span class="sep">,</span></span> <span class="amount" data-unit="Exalted"><span class="value">1,250</span> <span class="unit">Exalted</span></span>`;
const CONTROL_ONE = `<span class="amount" data-unit="Chaos"><span class="value">2</span> <span class="unit">Chaos</span></span>`;
const CONTROLS = [
  {
    name: 'a wrapping total in a narrow pane',
    expect: /wraps onto/,
    html: `<div class="pane" style="width:160px"><div class="cost"><p class="cost-line"><span class="cost-total">${CONTROL_TOTAL}</span></p></div></div>`,
  },
  {
    name: 'a non-wrapping total in a narrow pane',
    expect: /overflows/,
    html: `<div class="pane" style="width:160px"><div class="cost"><p class="cost-line"><span class="cost-total nowrap">${CONTROL_TOTAL}</span></p></div></div>`,
  },
  {
    name: 'a total beside its label and basis on one line',
    expect: /shares its line/,
    html: `<div class="pane" style="width:2000px"><div class="cost"><p class="cost-line"><span class="label">Cost</span> <span class="cost-total">${CONTROL_TOTAL}</span> <span class="basis">per attempt</span></p></div></div>`,
  },
  {
    name: 'a total on its own line in a wide pane',
    expect: null,
    html: `<div class="pane" style="width:2000px"><div class="cost"><p class="cost-line"><span class="label" style="display:block">Cost</span><span class="cost-total nowrap">${CONTROL_TOTAL}</span><span class="basis" style="display:block">per attempt</span></p></div></div>`,
  },
  {
    name: 'one part alone in a narrow pane',
    expect: null,
    html: `<div class="pane" style="width:160px"><div class="cost"><p class="cost-line"><span class="cost-total nowrap">${CONTROL_ONE}</span></p></div></div>`,
  },
  {
    name: 'one part alone in a narrow pane, with the stress total written in',
    expect: /overflows/,
    stress: true,
    html: `<div class="pane" style="width:160px"><div class="cost"><p class="cost-line"><span class="cost-total nowrap">${CONTROL_ONE}</span></p></div></div>`,
  },
];

/** Runs the positive control; returns the lines that say where it failed (none when it behaved). */
async function selfCheck(browser) {
  const failures = [];
  await browser.resize({ width: 960, height: 680 });
  for (const control of CONTROLS) {
    const doc = `<!doctype html><html><head><style>${CONTROL_STYLE}</style></head><body>${control.html}</body></html>`;
    await browser.page('Page.navigate', { url: `data:text/html;charset=utf-8,${encodeURIComponent(doc)}` });
    await until(`the control page "${control.name}"`, RENDER_TIMEOUT_MS, () =>
      browser.evaluate(`document.readyState === 'complete' && !!document.querySelector('.cost-total')`).catch(() => false),
    );
    if (control.stress) await browser.evaluate(call(stressInPage, '.cost-total', STRESS, STRESS_QUALIFIER));
    await browser.settle();
    const totals = await browser.evaluate(call(measureTotalsInPage, '.cost-total'));
    const problems = totals.flatMap((t) => t.problems);
    const said = problems.join('; ') || 'passes';
    if (totals.length !== 1) failures.push(`${control.name}: measured ${totals.length} totals, expected 1`);
    else if (control.expect === null ? problems.length > 0 : !problems.some((p) => control.expect.test(p))) {
      failures.push(`${control.name}: reported "${said}", expected ${control.expect === null ? 'a pass' : control.expect}`);
    } else {
      console.log(`control ok: ${control.name}: ${said}`);
    }
  }
  return failures;
}

/** The fixtures whose views draw a cost total: `prices`, and a cost with an amount anywhere in the view. */
function costStates() {
  const hasAmounts = (value) => {
    if (Array.isArray(value)) return value.some(hasAmounts);
    if (!value || typeof value !== 'object') return false;
    if (Array.isArray(value.amounts) && value.amounts.length > 0) return true;
    return Object.values(value).some(hasAmounts);
  };
  return readdirSync(join(APP, 'fixtures', 'views'))
    .filter((name) => name.endsWith('.json'))
    .sort()
    .filter((name) => {
      const view = JSON.parse(readFileSync(join(APP, 'fixtures', 'views', name), 'utf8'));
      return view.prices !== undefined && view.prices !== null && hasAmounts(view);
    })
    .map((name) => name.slice(0, -'.json'.length));
}

async function main() {
  const args = process.argv.slice(2);
  const onlyControl = args.includes('--self-check');
  const selector = args.find((a) => a.startsWith('--total='))?.slice('--total='.length) || '.cost-total';
  const unknown = args.filter((a) => a !== '--self-check' && !a.startsWith('--total='));
  if (unknown.length) throw new StartFailure(`unknown argument ${unknown.join(' ')}`);

  const cleanups = [];
  try {
    const browser = await openBrowser(cleanups);
    const controlFailures = await selfCheck(browser);
    for (const line of controlFailures) console.log(`CONTROL FAIL ${line}`);
    if (controlFailures.length) {
      console.log(`self-check: ${controlFailures.length} of ${CONTROLS.length} controls misbehaved; the instrument cannot be trusted`);
      return 1;
    }
    console.log(`self-check: ${CONTROLS.length} controls behaved`);
    if (onlyControl) return 0;

    const states = costStates();
    if (states.length === 0) throw new StartFailure('no view fixture under fixtures/views/ carries prices and a cost with an amount');

    const { createServer } = await import('vite');
    const port = await freePort();
    const vite = await createServer({
      root: APP,
      configFile: join(APP, 'vite.config.ts'),
      logLevel: 'error',
      clearScreen: false,
      server: { port, strictPort: true, host: '127.0.0.1', hmr: false },
    });
    cleanups.unshift(() => vite.close());
    await vite.listen();
    const origin = `http://127.0.0.1:${port}`;

    const failures = [];
    let pages = 0;
    let totalsMeasured = 0;
    let fullStress = 0;
    const widest = new Map();
    for (const size of SIZES) {
      await browser.resize(size);
      for (const theme of THEMES) {
        for (const state of states) {
          const search = `?state=${encodeURIComponent(state)}&theme=${theme}`;
          const where = `${state} ${theme} ${size.width}x${size.height}`;
          browser.errors.length = 0;
          await browser.page('Page.navigate', { url: `${origin}/${search}` });
          await until(`the page to render ${search}`, RENDER_TIMEOUT_MS, async () => {
            if (browser.errors.length) throw new StartFailure(`the page threw on ${search}: ${browser.errors[0]}`);
            return browser
              .evaluate(
                `document.readyState === 'complete' && location.search === ${JSON.stringify(search)} && document.documentElement.dataset.theme === ${JSON.stringify(theme)} && !!document.querySelector('#app .app[data-mode]')`,
              )
              .catch(() => false);
          });
          await browser.settle();
          const inner = await browser.evaluate('[window.innerWidth, window.innerHeight]');
          if (inner[0] !== size.width || inner[1] !== size.height) {
            throw new StartFailure(`the window is ${inner.join('x')}, not ${size.width}x${size.height}`);
          }
          pages += 1;

          const shipped = await browser.evaluate(call(measureTotalsInPage, selector));
          if (shipped.length === 0) failures.push(`${where}: no cost total drawn (${selector})`);
          totalsMeasured += shipped.length;
          for (const t of shipped) for (const p of t.problems) failures.push(`${where} as shipped: ${t.where} ${p} (${t.width} px in a ${t.pane} px pane)`);

          fullStress += await browser.evaluate(call(stressInPage, selector, STRESS, STRESS_QUALIFIER));
          await browser.settle();
          const stressed = await browser.evaluate(call(measureTotalsInPage, selector));
          totalsMeasured += stressed.length;
          for (const t of stressed) for (const p of t.problems) failures.push(`${where} with the stress amounts: ${t.where} ${p} (${t.width} px in a ${t.pane} px pane)`);
          for (const t of stressed) widest.set(theme, Math.max(widest.get(theme) ?? 0, t.width ?? 0));
        }
      }
    }

    const expected = states.length * SIZES.length * THEMES.length;
    if (pages !== expected) throw new StartFailure(`measured ${pages} pages, expected ${expected}`);
    if (fullStress === 0) failures.push('the stress amounts were never written into a total with all three orbs');
    for (const line of failures) console.log(`FAIL ${line}`);
    for (const [theme, width] of widest) console.log(`the stress total: ${width} px (${theme})`);
    console.log(
      `${pages} pages measured (${states.length} states x ${THEMES.length} themes x ${SIZES.length} sizes), ${totalsMeasured} totals, ${failures.length} failing`,
    );
    return failures.length ? 1 : 0;
  } finally {
    for (const cleanup of cleanups.reverse()) {
      try {
        await cleanup();
      } catch (error) {
        console.error(`cost-line: cleanup failed: ${error}`);
      }
    }
  }
}

function killTree(child) {
  if (child.exitCode !== null || child.pid === undefined) return;
  if (process.platform === 'win32') spawnSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], { stdio: 'ignore' });
  else child.kill('SIGKILL');
}

async function removeProfile(path) {
  // Edge's children let go of the profile a moment after the kill.
  for (let attempt = 0; attempt < 20; attempt += 1) {
    try {
      rmSync(path, { recursive: true, force: true });
      return;
    } catch {
      await sleep(250);
    }
  }
  rmSync(path, { recursive: true, force: true });
}

main().then(
  (code) => process.exit(code),
  (error) => {
    console.error(`cost-line: ${error instanceof StartFailure ? 'could not start' : 'failed'}: ${error.message ?? error}`);
    process.exit(2);
  },
);
