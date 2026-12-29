// Run with Node 22+ after building frontend/dist with Trunk.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdtemp, readFile, readdir, rm } from 'node:fs/promises';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { extname, join } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';

const dist = fileURLToPath(new URL('../frontend/dist/', import.meta.url));
const types = {
  '.html': 'text/html', '.wasm': 'application/wasm', '.js': 'text/javascript',
  '.css': 'text/css', '.svg': 'image/svg+xml',
};
const assets = new Map();
for (const name of await readdir(dist)) {
  const type = types[extname(name)];
  if (type) assets.set('/' + name, { type, body: await readFile(join(dist, name)) });
}
assert(assets.has('/index.html'), 'Build frontend/dist before running browser tests');
// Empty leap year, isolated from the developer's account and local Git service.
const calendar = {
  profile: { id: 'fixture', login: 'studio-test', name: null, url: '', avatar_url: '' },
  start: '2028-01-01', end: '2028-12-31', queried_through: '2028-12-31',
  fetched_at: '2029-01-01T00:00:00Z', reported_total: 0, rate_limit: null,
  days: Array.from({ length: 366 }, (_, index) => {
    const day = new Date(Date.UTC(2028, 0, index + 1));
    return { date: day.toISOString().slice(0, 10), weekday: day.getUTCDay(),
      count: 0, level: 0, color: '#161b22' };
  }),
};
let generationRequests = 0;
const server = createServer((req, res) => {
  if (req.url.startsWith('/api/github/calendar?')) {
    return res.writeHead(200, { 'Content-Type': 'application/json' }).end(JSON.stringify(calendar));
  }
  if (req.url === '/api/git/generate') generationRequests++;
  const asset = assets.get(req.url === '/' ? '/index.html' : req.url);
  if (!asset) return res.writeHead(404).end();
  res.writeHead(200, { 'Content-Type': asset.type }).end(asset.body);
});
server.listen(0, '127.0.0.1');
await once(server, 'listening');
const url = 'http://127.0.0.1:' + server.address().port;
const profile = await mkdtemp(join(tmpdir(), 'pixel-browser-'));
const chrome = spawn(process.env.CHROME_BIN || 'google-chrome', [
  '--headless', '--disable-background-networking', '--no-first-run',
  '--remote-debugging-port=0', '--user-data-dir=' + profile, 'about:blank',
], { windowsHide: true, stdio: 'ignore' });

async function waitFor(check, description) {
  for (let i = 0; i < 200; i++) {
    const result = await check();
    if (result) return result;
    await delay(50);
  }
  throw new Error('Timed out waiting for ' + description);
}

async function connect() {
  const info = await waitFor(async () => {
    try {
      return await readFile(join(profile, 'DevToolsActivePort'), 'utf8');
    } catch (error) {
      if (error.code !== 'ENOENT') throw error;
    }
  }, 'Chrome startup');
  const port = info.split(/\r?\n/)[0];
  const pages = await waitFor(async () => {
    const response = await fetch('http://127.0.0.1:' + port + '/json/list');
    return (await response.json()).find(page => page.type === 'page');
  }, 'test tab');
  const socket = new WebSocket(pages.webSocketDebuggerUrl);
  await once(socket, 'open');
  let id = 0;
  // Commands are sequential. Ignore unrelated page lifecycle notifications.
  async function send(method, params = {}) {
    socket.send(JSON.stringify({ method, params, id: ++id }));
    const signal = AbortSignal.timeout(10000);
    while (true) {
      const [event] = await once(socket, 'message', { signal });
      const message = JSON.parse(event.data);
      if (message.id !== id) continue;
      if (message.error) throw new Error(message.error.message);
      return message.result;
    }
  }
  async function evaluate(expression) {
    const result = await send('Runtime.evaluate', { expression, returnByValue: true });
    assert(!result.exceptionDetails, result.exceptionDetails?.exception?.description);
    return result.result.value;
  }
  return { send, evaluate, socket };
}

async function exercise({ send, evaluate }) {
  const viewport = (width, height) => send('Emulation.setDeviceMetricsOverride', {
    width, height, deviceScaleFactor: 1, mobile: width < 600,
  });
  const levels = id => evaluate(
    "[...document.querySelectorAll('#" + id + " [data-valid=true]')].map(el => +el.dataset.level)"
  );
  await viewport(1440, 900);
  await send('Page.navigate', { url });
  await waitFor(() => evaluate("!!document.querySelector('#editor-canvas [data-valid=true]')"), 'WASM startup');
  await waitFor(() => evaluate("document.querySelector('.brand img')?.naturalWidth > 0"), 'studio logo');
  assert.equal(await evaluate("document.querySelectorAll('.integration-graphs').length"), 0);
  await evaluate(`{
    const year = document.querySelector('.year-input');
    year.value = '2028';
    year.dispatchEvent(new Event('change', { bubbles: true }));
  }`);
  const empty = await levels('editor-canvas');
  assert.equal(empty.length, 366);
  assert(empty.every(value => value === 0));
  assert.equal(await evaluate("document.querySelectorAll('#editor-canvas [data-valid]').length"), 54 * 7);
  const point = await evaluate(`(() => {
    const rect = document.querySelector('#editor-canvas [data-x="24"][data-y="3"]').getBoundingClientRect();
    return { x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 };
  })()`);
  for (const type of ['mousePressed', 'mouseReleased']) {
    await send('Input.dispatchMouseEvent', { type, ...point, button: 'left', clickCount: 1,
      buttons: type === 'mousePressed' ? 1 : 0 });
  }
  const painted = await levels('editor-canvas');
  assert.equal(painted.filter(level => level === 4).length, 1);
  assert.deepEqual(await levels('contribution-preview'), painted);
  await evaluate("document.querySelector('[aria-label=Undo]').click()");
  assert.deepEqual(await levels('editor-canvas'), empty);
  await evaluate("document.querySelector('[aria-label=Redo]').click()");
  assert.deepEqual(await levels('editor-canvas'), painted);
  await evaluate(`document.querySelector('[aria-label="Generate lettering"]').click()`);
  await waitFor(() => evaluate(`!!document.querySelector('dialog[open] [aria-label="Bitmap text"]')`), 'text generator');
  await evaluate(`{
    const input = document.querySelector('[aria-label="Bitmap text"]');
    input.value = 'ART';
    input.dispatchEvent(new Event('input', { bubbles: true }));
  }`);
  await evaluate(`document.querySelector('[aria-label="Apply generated layer"]').click()`);
  const lettering = await levels('editor-canvas');
  assert(lettering.filter(Boolean).length > 20);
  assert.deepEqual(await levels('contribution-preview'), lettering);
  await evaluate("document.querySelector('[aria-label=Undo]').click()");
  assert.deepEqual(await levels('editor-canvas'), painted);
  await evaluate('window.previousPage = true');
  await send('Page.reload');
  await waitFor(() => evaluate("!window.previousPage && !!document.querySelector('#editor-canvas [data-valid]')"), 'restored canvas');
  assert.deepEqual(await levels('editor-canvas'), painted);
  for (let i = 0; i < 2; i++) {
    await evaluate("document.querySelector('.github-launch').click()");
    await waitFor(() => evaluate("!!document.querySelector('#github-dialog[open] .integration-graphs')"), 'contribution graphs');
    assert.deepEqual(await levels('target-contribution-grid'), painted);
    if (i === 0) {
      await evaluate(`document.querySelector('[aria-label="Fetch GitHub contributions"]').click()`);
    }
    await waitFor(() => evaluate("!!document.querySelector('[data-plan-ready=true]')"), 'eligible plan');
    assert.equal(await evaluate("document.querySelector('[data-stat=add]').textContent"), '10');
    const disabled = () => evaluate("document.querySelector('#repository-export > button').disabled");
    assert(await disabled(), 'Reopening must require fresh approval');
    if (i === 0) {
      await evaluate(`{
        for (const [label, value] of [['Git author name', 'Studio'], ['Git author email', 'test@example.invalid']]) {
          const input = document.querySelector('[aria-label="' + label + '"]');
          input.value = value;
          input.dispatchEvent(new Event('input', { bubbles: true }));
        }
      }`);
      assert(await disabled(), 'Filling in author fields must not approve the plan');
      await evaluate(`document.querySelector('[aria-label="Confirm repository generation"]').click()`);
      assert.equal(await disabled(), false);
    }
    await evaluate("document.querySelector('.github-header-actions button').click()");
    await waitFor(() => evaluate("!document.querySelector('.integration-graphs')"), 'release hidden graphs');
  }
  assert.equal(generationRequests, 0, 'Reviewing the plan must never start generation');
  for (const width of [320, 390, 768, 1024]) {
    await viewport(width, 844);
    assert(await evaluate('document.documentElement.scrollWidth <= innerWidth'), 'Overflow at ' + width);
    assert.deepEqual(await levels('contribution-preview'), painted);
  }
  console.log('Passed WASM startup, leap-year mask, pencil, live preview, undo/redo, text layers, reload and mobile checks');
}

let session;
try {
  await once(chrome, 'spawn');
  session = await connect();
  await exercise(session);
} finally {
  session?.socket.close();
  server.close();
  if (chrome.pid && chrome.exitCode === null && chrome.signalCode === null) {
    const closed = once(chrome, 'close');
    chrome.kill();
    await closed;
  }
  await rm(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
