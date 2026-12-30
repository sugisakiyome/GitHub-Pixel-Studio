// Launched by the backend's browser_export test with an isolated loopback server.
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdir, mkdtemp, readFile, readdir, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';

const url = process.argv[2];
assert(/^http:\/\/127\.0\.0\.1:\d+$/.test(url), 'Run the browser_export Cargo test');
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
  await evaluate(`{
    const year = document.querySelector('.year-input');
    year.value = '2024';
    year.dispatchEvent(new Event('change', { bubbles: true }));
  }`);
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
  let generationRequests = 0;
  session.socket.addEventListener('message', event => {
    const { method, params } = JSON.parse(event.data);
    if (method === 'Network.requestWillBeSent' && params.request.url === url + '/api/git/generate') {
      generationRequests++;
    }
  });
  await send('Network.enable');
  for (let i = 0; i < 2; i++) {
    await evaluate("document.querySelector('.github-launch').click()");
    await waitFor(() => evaluate("!!document.querySelector('#github-dialog[open] .integration-graphs')"), 'contribution graphs');
    await waitFor(() => evaluate("document.querySelector('.integration-fetch')?.disabled === false"), 'local GitHub status');
    assert(await evaluate("document.querySelector('.environment-ready')?.parentElement.textContent.includes('Git ')"));
    const guide = '.environment-guide-toggle';
    assert.equal(await evaluate(`document.querySelector('${guide}').getAttribute('aria-expanded')`), String(i === 0));
    if (i === 0) await evaluate(`document.querySelector('${guide}').click()`);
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
      for (const mode of ['add', 'target']) {
        await evaluate(`{
          const select = document.querySelector('#contribution-blend');
          select.value = '${mode}';
          select.dispatchEvent(new Event('change', { bubbles: true }));
        }`);
        await waitFor(disabled, 'changing contribution mode revokes approval');
        assert.equal(await evaluate("document.querySelector('.plan-table th:nth-child(3)').textContent"), mode === 'add' ? 'Artwork' : 'Target');
      }
      await evaluate(`document.querySelector('[aria-label="Confirm repository generation"]').click()`);
      assert.equal(await disabled(), false);
    } else {
      assert.equal(generationRequests, 0, 'Reviewing a plan must never start generation');
      const downloads = join(profile, 'downloads');
      await mkdir(downloads);
      await send('Browser.setDownloadBehavior', { behavior: 'allow', downloadPath: downloads });
      await evaluate(`document.querySelector('[aria-label="Confirm repository generation"]').click()`);
      await evaluate("document.querySelector('#repository-export > button').click()");
      const name = 'pixel-studio-artwork.bundle';
      await waitFor(async () => (await readdir(downloads)).includes(name), 'verified bundle download');
      assert.equal(generationRequests, 1);
      assert(await disabled(), 'A download consumes the approval');
      const git = (...args) => execFileSync('git', args, { cwd: downloads, encoding: 'utf8' }).trim();
      git('clone', '--quiet', '--template=', name, 'artwork');
      assert.equal(git('-C', 'artwork', 'branch', '--show-current'), 'main');
      const log = git('-C', 'artwork', 'log', '--reverse', '--format=%ae|%aI').split(/\r?\n/);
      assert.equal(log.length, 10);
      for (const [index, line] of log.entries()) {
        // Git versions differ in how they spell a zero UTC offset.
        assert.equal(line.replace(/\+00:00$/, 'Z'), 'test@example.invalid|2024-06-19T12:00:0' + index + 'Z');
      }
    }
    await evaluate("document.querySelector('.github-header-actions button').click()");
    await waitFor(() => evaluate("!document.querySelector('.integration-graphs')"), 'release hidden graphs');
  }
  for (const width of [320, 390, 768, 1024]) {
    await viewport(width, 844);
    assert(await evaluate('document.documentElement.scrollWidth <= innerWidth'), 'Overflow at ' + width);
    assert.deepEqual(await levels('contribution-preview'), painted);
  }
  const sample = fileURLToPath(new URL('../examples/pixel-hearts.json', import.meta.url));
  const { root } = await send('DOM.getDocument');
  const { nodeId } = await send('DOM.querySelector', {
    nodeId: root.nodeId, selector: '.import-button input[type=file]',
  });
  await send('DOM.setFileInputFiles', { nodeId, files: [sample] });
  await waitFor(async () => (await levels('editor-canvas')).filter(Boolean).length === 126, 'README project import');
  assert.deepEqual(await levels('editor-canvas'), await levels('contribution-preview'));
  await evaluate("document.querySelector('.layer-row.active .visibility-button').click()");
  assert.equal((await levels('editor-canvas')).filter(Boolean).length, 72);
  const locales = [
    ['zh-CN', '铅笔'], ['ja', '鉛筆'], ['fr', 'Crayon'], ['ru', 'Карандаш'], ['en', 'Pencil'],
  ];
  for (const [code, pencil] of locales) {
    await evaluate(`{
      const language = document.querySelector('.language-picker select');
      language.value = '${code}';
      language.dispatchEvent(new Event('change', {bubbles: true}));
    }`);
    assert.equal(await evaluate("document.documentElement.lang"), code);
    assert(await evaluate(`(() => {
      const picker = document.querySelector('.language-picker select');
      const label = picker.parentElement;
      return getComputedStyle(picker).opacity === '0' && picker.options.length === 5 &&
        label.querySelector('span').textContent === picker.getAttribute('aria-label') &&
        document.elementFromPoint(label.getBoundingClientRect().x + 8, label.getBoundingClientRect().y + 12) === picker;
    })()`), 'Language button label and click area: ' + code);
    assert.equal(await evaluate("document.querySelector('.tool span').textContent"), pencil);
    const previewDays = await evaluate("[...document.querySelectorAll('#contribution-preview text[x=\"4\"]')].map(e => e.textContent)");
    const editorDays = await evaluate("[...document.querySelectorAll('#editor-canvas text[x=\"7\"]')].map(e => e.textContent)");
    assert.equal(previewDays.length, 3);
    assert.deepEqual(previewDays, [editorDays[1], editorDays[3], editorDays[5]]);
    await evaluate('window.previousPage = true');
    await send('Page.reload');
    await waitFor(() => evaluate("!window.previousPage && !!document.querySelector('.tool span')"), 'saved language');
    assert.equal(await evaluate("document.querySelector('.language-picker select').value"), code);
    assert.equal((await levels('editor-canvas')).filter(Boolean).length, 72);
    for (const width of [320, 390, 768, 1024, 1440]) {
      await viewport(width, 900);
      assert(await evaluate('document.documentElement.scrollWidth <= innerWidth'), code + ' overflow at ' + width);
    }
  }
  // Simulate a restored desktop sign-in without using real credentials.
  await evaluate(`{
    const original = window.fetch.bind(window);
    window.fetch = (request, options) => {
      const path = new URL(request.url || request, location.href).pathname;
      if (path === '/api/github/status') return Promise.resolve(Response.json({
        product:'GitHub Pixel Studio', version:'fixture', git_version:'2.51.0',
        portable:false, desktop:true, configured:true, login:'fixture', client_id_configured:true
      }));
      return original(request,options);
    };
    document.querySelector('.github-launch').click();
  }`);
  await waitFor(() => evaluate("document.querySelector('.studio-tour')?.dataset.step === '2'"), 'restored login starts at calendar');
  await evaluate("document.querySelector('.tour-track button:last-child').click()");
  assert.equal(await evaluate("document.querySelector('.studio-tour').dataset.step"), '5');
  await evaluate("document.querySelector('.tour-action').click()");
  assert.equal(await evaluate("document.querySelector('.studio-tour').dataset.step"), '2');
  await evaluate("document.querySelector('#studio-fetch').click()");
  await waitFor(() => evaluate("document.querySelector('.studio-tour')?.dataset.step === '3'"), 'review plan tutorial');
  await evaluate("document.querySelector('.tour-action').click()");
  await waitFor(() => evaluate("document.querySelector('.studio-tour')?.dataset.step === '4'"), 'generation tutorial');
  await evaluate("document.querySelector('.tour-dismiss').click()");
  assert(await evaluate("!document.querySelector('.studio-tour')"));
  await evaluate("document.querySelector('.environment-guide-toggle').click()");
  assert(await evaluate("!!document.querySelector('.studio-tour')"));
  assert.equal(generationRequests,1,'Tutorial cannot approve or generate');
  console.log('Passed tutorial, editing, preview, history, persistence, approval, bundle download, Git clone and mobile checks');
}

let session;
try {
  await once(chrome, 'spawn');
  session = await connect();
  await exercise(session);
} finally {
  session?.socket.close();
  if (chrome.pid && chrome.exitCode === null && chrome.signalCode === null) {
    const closed = once(chrome, 'close');
    chrome.kill();
    await closed;
  }
  await rm(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
