// The scenarios of the bench about the browser's backup copy of the drawing.
// bench.mjs calls backupScenarios() with its own helpers and those files.mjs hands back; nothing here runs
// on import.
//
// What is read, and how: the same rules as bench.mjs and files.mjs (the tab title, the picture, the console,
// the page's own state) plus what the browser calls its own memory. The page keeps its copies in IndexedDB
// (database "asciitect", store "backups", records { id, savedAt, text }) and shows what it found when it opened
// as window.asciitectBackups; both are read here, as any script of the page could. Nothing in the program
// exists for this bench. A copy is made at the first check after 10 seconds of page time (the program's
// rhythm), so a scenario about a copy waits for it to appear in the database instead of sleeping blindly.
// The buttons of the Recover window are pressed by their place in the focus order (WINDOWS.recover and
// WINDOWS.confirm in files.mjs), as the other windows are.
import { readFileSync } from 'node:fs';
import { sleep } from './cdp.mjs';
import { ANIMATION, SAMPLE } from './files.mjs';

const NO_BACKUP = 'this browser keeps no backup';
const NO_ROOM = 'the browser has no room left for it';
const REFUSED = 'the browser refused it';
const STARRED = 'Untitled * - Asciitect';
const PLAIN = 'Untitled - Asciitect';
/** How long a copy takes to appear after a stroke: the check at 10 s of page time, then the write. */
const COPY_WITHIN = 16000;

/** Opens the page's database from the bench; it never creates it (a database made here would have no store). */
const OPEN_DATABASE = `new Promise((resolve, reject) => {
  const open = indexedDB.open('asciitect');
  open.onupgradeneeded = () => open.transaction.abort();
  open.onsuccess = () => resolve(open.result);
  open.onerror = () => reject(open.error);
})`;

/** Every record of the store, in the order of their ids. */
const READ_RECORDS = `(async () => {
  const db = await ${OPEN_DATABASE};
  try {
    return await new Promise((resolve, reject) => {
      const all = db.transaction('backups').objectStore('backups').getAll();
      all.onsuccess = () => resolve(all.result);
      all.onerror = () => reject(all.error);
    });
  } finally { db.close(); }
})()`;

/** Puts the records of the JSON list `records` in the store, as copies that tabs now gone left behind. */
const seedRecords = (records) => `(async () => {
  const db = await ${OPEN_DATABASE};
  try {
    await new Promise((resolve, reject) => {
      const transaction = db.transaction('backups', 'readwrite');
      for (const record of ${JSON.stringify(records)}) transaction.objectStore('backups').put(record);
      transaction.oncomplete = resolve;
      transaction.onabort = () => reject(transaction.error);
    });
  } finally { db.close(); }
})()`;

export async function backupScenarios(kit) {
  const { scenario, check, stroke, titleBecomes, waitState, main, panels, MEMORY_KEPT, program, allocator } = kit;
  const { WINDOWS, prepare, focusIn, still, apart, within, park, ctrl, silent } = kit;

  const backupScenario = (name, options, body) => scenario(name, options, async (b) => body(await prepare(b)));
  const records = (b) => b.eval(READ_RECORDS);
  const earlier = (b) => b.eval('asciitectBackups.earlier');
  const summary = (list) => JSON.stringify(list.map((r) => ({ id: r.id.slice(0, 8), savedAt: r.savedAt, text: r.text.slice(0, 12) })));

  /** The records once `wanted(list)` holds, polled for `ms`; the last list read otherwise. */
  async function recordsUntil(b, wanted, ms = COPY_WITHIN) {
    let list = [];
    for (const t0 = Date.now(); Date.now() - t0 < ms;) {
      try { list = await records(b); if (wanted(list)) return list; } catch { /* the page is between two loads */ }
      await sleep(200);
    }
    return list;
  }

  /** A stroke, and the copy it leaves in the browser's database: the one record, read once it has appeared. */
  async function drawnAndCopied(b) {
    await stroke(b);
    check('a stroke puts the star in the tab title', (await titleBecomes(b, STARRED)) === STARRED, await b.eval('document.title'));
    const list = await recordsUntil(b, (found) => found.length === 1);
    check('a copy is kept in the database, a project file', list.length === 1 && /^asciitect \d+\n/.test(list[0].text), summary(list));
    return list;
  }

  /**
   * Reloads the page and answers the question of the browser, if it asks one, by leaving. Says which
   * dialog came up ('none' when none did) and whether the page then loaded; the program is running again
   * when this returns.
   */
  async function reload(b) {
    // Every promise gets its handler at once: one that fails while the bench is looking elsewhere
    // must not end the bench as an unhandled rejection.
    const asked = b.waitFor('Page.javascriptDialogOpening', 3000).then((dialog) => dialog.type, () => 'none');
    const loaded = b.waitFor('Page.loadEventFired', 20000).then(() => 'loaded', () => 'no load');
    const reloading = b.send('Page.reload').then(() => 'sent', (error) => `failed: ${error.message}`);
    const dialog = await asked;
    if (dialog !== 'none') await b.send('Page.handleJavaScriptDialog', { accept: true });
    await reloading;
    const load = await loaded;
    await waitState(b, 'running');
    return { dialog, load };
  }

  // -------------------------------------------------------------------------------------------
  await backupScenario('a drawing is copied and offered after a reload', {}, async (page) => {
    const { b } = page;
    const [copy] = await drawnAndCopied(b);
    check('the page says it holds a copy and has no problem with it', (await b.eval('asciitectBackups.holds')) === true && (await b.eval('asciitectBackups.problem()')) === null);
    const left = await reload(b);
    check('reloading a drawing with a star shows the confirmation of the browser', left.dialog === 'beforeunload' && left.load === 'loaded', JSON.stringify(left));
    const offered = await earlier(b);
    check('the copy of the tab that was left is found, once', offered.length === 1 && offered[0].id === copy.id, JSON.stringify(offered));
    check('its time is the one of the database', offered[0]?.savedAt === copy.savedAt, `${offered[0]?.savedAt} against ${copy.savedAt}`);
    check('the new page does not hold a copy yet', (await b.eval('asciitectBackups.holds')) === false);
    check('the new page starts without a star', (await b.eval('document.title')) === PLAIN, await b.eval('document.title'));
    const offer = await still(b);
    await focusIn(page, WINDOWS.recover).press('Recover');
    check('Recover opens the drawing (the title has a star)', (await titleBecomes(b, STARRED)) === STARRED, await b.eval('document.title'));
    check('and closes the window (the picture changes)', apart(await still(b), offer));
    const after = await recordsUntil(b, (found) => found.length === 1 && found[0].id !== copy.id);
    check('the database holds one copy, under the identifier of the new page', after.length === 1 && after[0].id !== copy.id, summary(after));
    check('it is the copy that was recovered, whole', after[0]?.text === copy.text, `${after[0]?.text.length} bytes against ${copy.text.length}`);
    check('the page holds it', (await b.eval('asciitectBackups.holds')) === true);
    silent(b);
  });

  await backupScenario('Later keeps the copy, Discard asks then removes it', {}, async (page) => {
    const { b } = page;
    const [copy] = await drawnAndCopied(b);
    await reload(b);
    check('the copy is offered', (await earlier(b)).length === 1);
    const offer = await still(b);
    await focusIn(page, WINDOWS.recover).press('Later');
    const closed = await still(b);
    check('Later closes the window (the picture changes)', apart(closed, offer));
    check('Later opened nothing (the title has no star)', (await b.eval('document.title')) === PLAIN, await b.eval('document.title'));
    const kept = await records(b);
    check('Later keeps the copy, under the same identifier', kept.length === 1 && kept[0].id === copy.id, summary(kept));

    // The drawing was not touched: the next load goes without a question, and the copy is offered again.
    const left = await reload(b);
    check('reloading an untouched drawing opens no confirmation', left.dialog === 'none' && left.load === 'loaded', JSON.stringify(left));
    const again = await earlier(b);
    check('the copy is offered again, still the same', again.length === 1 && again[0].id === copy.id, JSON.stringify(again));
    // Discard backups asks first; Back goes back to the offer (the window keeps its size, its picture changes).
    // The buttons of the two steps share their places: the focus stays on the second stop of the row, which
    // is Discard backups in the offer and Back in the question.
    const choosing = focusIn(page, WINDOWS.recover);
    await choosing.to('Discard backups');
    const offerOnDiscard = await still(b);
    await choosing.space();
    const question = await still(b);
    check('Discard backups asks before it deletes anything (the picture changes)', apart(question, offerOnDiscard));
    check('nothing is deleted yet', (await records(b)).length === 1);
    const asking = focusIn(page, WINDOWS.confirm);
    asking.startsOn({ end: 0 });
    await asking.press('Back');
    check('Back returns to the offer, the focus where it was (the picture is the offer again)', within(await still(b), offerOnDiscard));
    check('and deletes nothing', (await records(b)).length === 1);
    const asked = focusIn(page, WINDOWS.recover);
    asked.startsOn({ start: 1 });
    await asked.press('Discard backups');
    check('Discard backups asks again (the picture is the question again)', within(await still(b), question));
    const sure = focusIn(page, WINDOWS.confirm);
    sure.startsOn({ end: 0 });
    await sure.press('Discard backups');
    const gone = await recordsUntil(b, (found) => found.length === 0, 4000);
    check('the second Discard backups deletes the copy', gone.length === 0, summary(gone));
    check('and closes the window (the picture changes)', apart(await still(b), question));
    await reload(b);
    check('a page that opens afterwards is offered nothing', (await earlier(b)).length === 0, JSON.stringify(await earlier(b)));
    silent(b);
  });

  await backupScenario('a downloaded drawing leaves no copy', {}, async (page) => {
    const { b } = page;
    await drawnAndCopied(b);
    await park(b);
    await ctrl(b, 's');
    const naming = focusIn(page, WINDOWS.save);
    naming.startsOn({ start: 0 }); // the program puts the focus on the name field
    await naming.press('Download');
    check('Download downloads Untitled.asciitect', !!(await page.download('Untitled.asciitect')), JSON.stringify(page.downloads));
    check('the title has no star again', (await titleBecomes(b, PLAIN)) === PLAIN, await b.eval('document.title'));
    const none = await recordsUntil(b, (found) => found.length === 0, 3000);
    check('the database is empty right away', none.length === 0, summary(none));
    check('the page no longer holds a copy', (await b.eval('asciitectBackups.holds')) === false);
    check('leaving the downloaded drawing asks nothing', (await page.leave()).asked.length === 0);
    silent(b);
  });

  await backupScenario('a live tab’s copy is not offered to a second tab', {}, async (page) => {
    const { b } = page;
    const [copy] = await drawnAndCopied(b);
    /**
     * Another tab on the same site, as the browser opens one; its answers are read from its own session. The
     * commands about tabs go to the browser itself (no session): the session of the first tab may be dead.
     */
    const open = async () => {
      const { targetId } = await b.send('Target.createTarget', { url: `${main.url}/index.html` }, null);
      const { sessionId } = await b.send('Target.attachToTarget', { targetId, flatten: true }, null);
      const read = async (expression) => (await b.send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true }, sessionId)).result.value;
      for (let i = 0; i < 100 && (await read(`typeof asciitectBackups`)) !== 'object'; i++) await sleep(150);
      return { targetId, read };
    };
    const second = await open();
    const found = await second.read('asciitectBackups.earlier');
    check('the second tab is offered nothing: the first one is alive', Array.isArray(found) && found.length === 0, JSON.stringify(found));
    const seen = await second.read(READ_RECORDS);
    check('the copy of the first tab is in the database the second tab reads', seen.length === 1 && seen[0].id === copy.id, summary(seen));
    await b.send('Target.closeTarget', { targetId: second.targetId }, null);
    // The same copy, once its tab is gone, is offered to the next tab that opens: the browser releases the lock of
    // a tab that dies, a crash included (the renderer of the first tab is crashed, nobody answers for it).
    b.send('Page.crash').catch(() => { /* a crashed page does not answer */ });
    // The browser takes its time to let go of the lock of a crashed page (writing the crash report, on a busy machine,
    // can take seconds), and a tab lists the copies of dead tabs once, when it opens: a tab opened too early sees the
    // lock still held. So a tab that is offered nothing is closed and another is opened a moment later, for up to 15 s.
    let third;
    let orphan = [];
    for (let attempt = 0, t0 = Date.now(); attempt === 0 || Date.now() - t0 < 15000; attempt++) {
      await sleep(1000);
      third = await open();
      orphan = await third.read('asciitectBackups.earlier');
      if (Array.isArray(orphan) && orphan.length > 0) break;
      await b.send('Target.closeTarget', { targetId: third.targetId }, null);
      third = null;
    }
    check('a third tab, after the first has crashed, is offered its copy', Array.isArray(orphan) && orphan.length === 1 && orphan[0].id === copy.id, JSON.stringify(orphan));
    if (third) await b.send('Target.closeTarget', { targetId: third.targetId }, null);
  });

  await backupScenario('a stopped page offers its drawing after Reload, without asking to leave', {}, async (page) => {
    const { b } = page;
    const [copy] = await drawnAndCopied(b);
    // The same stop as the memory scenario of bench.mjs: two requests the browser cannot give.
    await b.eval(`import('./${program.glue}').then(async (m) => { const wasm = await m.default(); setTimeout(() => { wasm.${allocator}(0x7fffffff, 1); wasm.${allocator}(0x7fffffff, 1); }, 0); return true; })`);
    await waitState(b, 'out-of-memory');
    check('the memory panel says the drawing will be offered from its last backup', JSON.stringify(await panels(b)) === JSON.stringify([MEMORY_KEPT]), JSON.stringify(await panels(b)));
    const left = await reload(b);
    check('Reload of a stopped page opens no confirmation of the browser', left.dialog === 'none' && left.load === 'loaded', JSON.stringify(left));
    const offered = await earlier(b);
    check('the drawing of the stopped page is offered', offered.length === 1 && offered[0].id === copy.id, JSON.stringify(offered));
    await still(b);
    await focusIn(page, WINDOWS.recover).press('Recover');
    check('Recover opens it (the title has a star)', (await titleBecomes(b, STARRED)) === STARRED, await b.eval('document.title'));
  });

  await backupScenario('a browser without IndexedDB still runs and says it keeps no copy', { inject: ['delete globalThis.indexedDB;'] }, async (page) => {
    const { b } = page;
    check('IndexedDB is really gone', (await b.eval('typeof indexedDB')) === 'undefined');
    await stroke(b);
    check('a stroke puts the star in the tab title', (await titleBecomes(b, STARRED)) === STARRED, await b.eval('document.title'));
    // Past the first check of the program (10 s): it tries to keep a copy, and nothing may go wrong.
    await sleep(11000);
    check('the program still runs', (await b.eval('document.body.dataset.state')) === 'running');
    check('the page says this browser keeps no backup', (await b.eval('asciitectBackups.problem()')) === NO_BACKUP, await b.eval('asciitectBackups.problem()'));
    check('it holds no copy and offers none', (await b.eval('asciitectBackups.holds')) === false && (await earlier(b)).length === 0);
    silent(b);
  });

  // -------------------------------------------------------------------------------------------
  // Beyond the six: the choice among several copies, and the words of a refusal.
  await backupScenario('of several copies Recover opens the most recent, the others wait', {}, async (page) => {
    const { b } = page;
    // The ids are in the opposite order of the times, so that the order of the database is not the right one.
    await b.eval(seedRecords([
      { id: 'a-newer', savedAt: 2000, text: readFileSync(ANIMATION, 'utf8') },
      { id: 'b-older', savedAt: 1000, text: readFileSync(SAMPLE, 'utf8') },
    ]));
    const left = await reload(b);
    check('reloading an untouched drawing opens no confirmation', left.dialog === 'none' && left.load === 'loaded', JSON.stringify(left));
    const ids = (await earlier(b)).map((copy) => copy.id);
    check('the copies are listed from the oldest to the most recent', JSON.stringify(ids) === '["b-older","a-newer"]', JSON.stringify(ids));
    await still(b);
    await focusIn(page, WINDOWS.recover).press('Recover');
    check('Recover opens a drawing (the title has a star)', (await titleBecomes(b, STARRED)) === STARRED, await b.eval('document.title'));
    const after = await recordsUntil(b, (found) => found.length === 2 && found.every((r) => r.id !== 'a-newer'));
    const adopted = after.find((r) => r.id !== 'b-older');
    check('the most recent copy was taken: the other waits, the recovered one has a new identifier', after.length === 2 && after.some((r) => r.id === 'b-older') && !!adopted, summary(after));
    check('the one taken is the most recent, whole', adopted?.text === readFileSync(ANIMATION, 'utf8'));
    silent(b);
  });

  const refusing = `(() => {
    const put = IDBObjectStore.prototype.put;
    IDBObjectStore.prototype.put = function (...args) { if (globalThis.refusal) throw new DOMException('refused', globalThis.refusal); return put.apply(this, args); };
  })()`;
  await backupScenario('a copy the browser refuses is worded, and forgotten once a copy is kept or dropped', { inject: [refusing] }, async (page) => {
    const { b } = page;
    const project = readFileSync(SAMPLE, 'utf8');
    const problem = async (wanted) => {
      let seen;
      for (let i = 0; i < 50; i++) { seen = await b.eval('asciitectBackups.problem()'); if (seen === wanted) break; await sleep(100); }
      return seen;
    };
    const store = (refusal) => b.eval(`globalThis.refusal = ${JSON.stringify(refusal)}; asciitectBackups.store(${JSON.stringify(project)})`);
    check('no copy, no problem to begin with', (await b.eval('asciitectBackups.problem()')) === null && (await b.eval('asciitectBackups.holds')) === false);
    await store('QuotaExceededError');
    check('a full browser is told as "no room left"', (await problem(NO_ROOM)) === NO_ROOM, await b.eval('asciitectBackups.problem()'));
    check('and the page holds no copy', (await b.eval('asciitectBackups.holds')) === false);
    await store('DataCloneError');
    check('any other refusal is told as "refused"', (await problem(REFUSED)) === REFUSED, await b.eval('asciitectBackups.problem()'));
    await store(null);
    check('a copy that is kept forgets the problem', (await problem(null)) === null && (await b.eval('asciitectBackups.holds')) === true);
    check('the database holds it', (await recordsUntil(b, (found) => found.length === 1, 3000)).length === 1);
    await store('QuotaExceededError');
    check('a refusal after a copy was kept is told, and the older copy is still held', (await problem(NO_ROOM)) === NO_ROOM && (await b.eval('asciitectBackups.holds')) === true);
    await b.eval('asciitectBackups.drop()');
    check('dropping the copy forgets the problem too', (await b.eval('asciitectBackups.problem()')) === null && (await b.eval('asciitectBackups.holds')) === false);
    check('and empties the database', (await recordsUntil(b, (found) => found.length === 0, 3000)).length === 0);
    silent(b);
  });

  // The page's store is asynchronous: the browser's refusal of a copy settles after the call that gave it returned.
  // The first put of a copy is refused (as a full browser does), every later one is accepted; each put of the
  // tab's copy is noted, so that the scenario also counts the copies the program gave the page.
  const refusingOnce = `(() => {
    const put = IDBObjectStore.prototype.put;
    globalThis.copyPuts = [];
    IDBObjectStore.prototype.put = function (value, ...rest) {
      if (typeof value?.text !== 'string') return put.call(this, value, ...rest);
      if (globalThis.copyPuts.length === 0) { globalThis.copyPuts.push('refused'); throw new DOMException('refused once', 'QuotaExceededError'); }
      globalThis.copyPuts.push('accepted');
      return put.call(this, value, ...rest);
    };
  })()`;
  await backupScenario('a copy refused after the call is tried again at the next check, without a new edit', { inject: [refusingOnce] }, async (page) => {
    const { b } = page;
    const problem = async (wanted, ms) => {
      let seen;
      for (const t0 = Date.now(); Date.now() - t0 < ms;) { seen = await b.eval('asciitectBackups.problem()'); if (seen === wanted) break; await sleep(200); }
      return seen;
    };
    await stroke(b);
    check('a stroke puts the star in the tab title', (await titleBecomes(b, STARRED)) === STARRED, await b.eval('document.title'));
    // The first check of the program (10 s of page time) gives the copy to the page, which refuses it afterwards.
    check('the first copy is refused, told as "no room left"', (await problem(NO_ROOM, COPY_WITHIN)) === NO_ROOM, await b.eval('asciitectBackups.problem()'));
    check('the database holds none, and the page holds none', (await records(b)).length === 0 && (await b.eval('asciitectBackups.holds')) === false);
    // Nothing is drawn any more: the next check, ten seconds on, gives the same drawing again.
    const list = await recordsUntil(b, (found) => found.length === 1, COPY_WITHIN);
    check('the next check puts a copy in the database without a new edit, a project file', list.length === 1 && /^asciitect \d+\n/.test(list[0].text), summary(list));
    check('the problem goes once the copy is kept', (await problem(null, 3000)) === null, await b.eval('asciitectBackups.problem()'));
    check('the page holds the copy', (await b.eval('asciitectBackups.holds')) === true);
    check('the program gave the page two copies: the refused one and the kept one, no more', JSON.stringify(await b.eval('globalThis.copyPuts')) === '["refused","accepted"]', JSON.stringify(await b.eval('globalThis.copyPuts')));
    check('the title still has its star', (await b.eval('document.title')) === STARRED, await b.eval('document.title'));
    silent(b);
  });

}
