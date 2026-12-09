'use strict';
const $ = (s, r = document) => r.querySelector(s);
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const S = { view: 'library', games: [], filter: 'all', q: '', sel: null, torrents: [], settings: {} };
const D = { tab: 'one', form: {}, scan: [] };
let confirmCb = null;
const t = k => (I18N[S.settings.lang] || I18N.id)[k] ?? k;

const P = {
  grid: '<rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/>',
  download: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="m7 10 5 5 5-5"/><path d="M12 15V3"/>',
  compass: '<circle cx="12" cy="12" r="10"/><path d="m16.24 7.76-1.8 5.41a2 2 0 0 1-1.27 1.27L7.76 16.24l1.8-5.41a2 2 0 0 1 1.27-1.27z"/>',
  settings: '<path d="M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M1 14h6M9 8h6M17 16h6"/>',
  search: '<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>', plus: '<path d="M5 12h14M12 5v14"/>',
  play: '<polygon points="6 3 20 12 6 21 6 3"/>',
  star: '<path d="M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z"/>',
  pause: '<rect x="14" y="4" width="4" height="16" rx="1"/><rect x="6" y="4" width="4" height="16" rx="1"/>',
  trash: '<path d="M3 6h18M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>',
  trophy: '<path d="M6 9H4.5a2.5 2.5 0 0 1 0-5H6M18 9h1.5a2.5 2.5 0 0 0 0-5H18M4 22h16M10 14.66V17c0 .55-.47.98-.97 1.21C7.85 18.75 7 20.24 7 22M14 14.66V17c0 .55.47.98.97 1.21C16.15 18.75 17 20.24 17 22M18 2H6v7a6 6 0 0 0 12 0V2Z"/>',
  magnet: '<path d="m6 15-4-4 6.75-6.77a7.79 7.79 0 0 1 11 11L13 22l-4-4 6.39-6.36a2.14 2.14 0 0 0-3-3L6 15"/><path d="m5 8 4 4"/><path d="m12 15 4 4"/>',
  x: '<path d="M18 6 6 18M6 6l12 12"/>', check: '<path d="M20 6 9 17l-5-5"/>', lock: '<rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>',
  folder: '<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>',
  ext: '<path d="M15 3h6v6M10 14 21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>',
  sliders: '<path d="M21 4h-7M10 4H3M21 12h-9M8 12H3M21 20h-5M12 20H3M14 2v4M8 10v4M16 18v4"/>', up: '<path d="m5 12 7-7 7 7M12 19V5"/>'
};
const ico = n => `<svg class="i" viewBox="0 0 24 24" aria-hidden="true">${P[n] || ''}</svg>`;

const PAL = [['#0f3d38', '#3fe0c8'], ['#3b2f0b', '#f4c63d'], ['#2a1a33', '#c79bf2'], ['#1d2a14', '#a8dd6a'], ['#3a1612', '#ff8a6b'], ['#122a3a', '#6bc2ff'], ['#3a1230', '#ff7ad1'], ['#1a1a1a', '#d9d9d9']];
function pal(name) { let h = 0; for (const c of String(name)) h = (h * 31 + c.codePointAt(0)) >>> 0; return PAL[h % PAL.length]; }
const fileUrl = p => kova.fileUrl(p);
const bytes = n => { n = +n || 0; const u = ['B', 'KB', 'MB', 'GB', 'TB']; let i = 0; while (n >= 1024 && i < 4) { n /= 1024; i++; } return (i > 1 ? n.toFixed(1) : Math.round(n)) + ' ' + u[i]; };
const eta = ms => { if (!ms || !isFinite(ms)) return ''; const s = Math.round(ms / 1000); return s >= 3600 ? Math.floor(s / 3600) + 'j ' + Math.floor(s % 3600 / 60) + 'm' : s >= 60 ? Math.floor(s / 60) + 'm ' + (s % 60) + 's' : s + 's'; };
const dur = sec => { sec = +sec || 0; if (sec < 60) return '—'; const h = sec / 3600; return h >= 1 ? (h >= 10 ? Math.round(h) : h.toFixed(1)) + (S.settings.lang === 'en' ? ' h' : ' jam') : Math.round(sec / 60) + (S.settings.lang === 'en' ? ' min' : ' mnt'); };
const ago = ts => { if (!ts) return t('never'); const d = Math.floor((Date.now() - ts) / 864e5); const en = S.settings.lang === 'en'; return d <= 0 ? (en ? 'today' : 'hari ini') : d + (en ? ' days ago' : ' hari lalu'); };

function toast(msg, err) {
  const el = document.createElement('div'); el.textContent = msg; if (err) el.className = 'err';
  $('#toast').appendChild(el); setTimeout(() => el.remove(), 3200);
}

/* ---------- shell ---------- */
function renderRail() {
  const nav = [['library', 'grid'], ['downloads', 'download'], ['catalog', 'compass']];
  const active = S.torrents.filter(x => !x.done).length;
  $('#rail').innerHTML = `<img class="logo" src="assets/logo.png" alt="KovaTools">` +
    nav.map(([v, i]) => `<button class="nb ${S.view === v ? 'on' : ''}" data-act="nav" data-v="${v}" aria-label="${t(v)}" title="${t(v)}">${ico(i)}${v === 'downloads' && active ? `<span class="badge">${active}</span>` : ''}</button>`).join('') +
    `<div class="sp"></div><button class="nb ${S.view === 'settings' ? 'on' : ''}" data-act="nav" data-v="settings" aria-label="${t('settings')}" title="${t('settings')}">${ico('settings')}</button>`;
}
function render() { renderRail(); renderView(); renderDetail(); renderDock(); }
function renderView() {
  const v = $('#view');
  ({ library: viewLibrary, downloads: viewDownloads, catalog: viewCatalog, settings: viewSettings })[S.view](v);
}

/* ---------- library ---------- */
function cv(g, cls = '') {
  const [bg, fg] = pal(g.name), img = g.cover ? `background-image:url('${esc(fileUrl(g.cover))}');` : '';
  return `<button class="cv ${cls} ${S.sel === g.id ? 'sel' : ''} ${g.cover ? 'img' : ''}" data-act="sel" data-id="${esc(g.id)}" style="background-color:${bg};--fg:${fg};${img}"><b aria-hidden="true">${esc([...g.name][0]?.toUpperCase() || '?')}</b>${g.favorite ? `<i class="fav">${ico('star')}</i>` : ''}<span>${esc(g.name)}</span></button>`;
}
function viewLibrary(v) {
  const F = [['all', 'all'], ['fav', 'favs'], ['steam', 'Steam'], ['epic', 'Epic'], ['manual', 'manual']];
  const cnt = f => S.games.filter(g => matchF(g, f)).length;
  v.innerHTML = `<header class="vh"><h1>${t('library')}</h1><div class="tools">
    <label class="search">${ico('search')}<input id="q" type="search" placeholder="${t('search')}" value="${esc(S.q)}" aria-label="${t('search')}"><kbd>Ctrl K</kbd></label>
    <button class="btn pri" data-act="add">${ico('plus')}${t('add')}</button></div></header>
    <nav class="tabs">${F.map(([f, l]) => `<button class="tab ${S.filter === f ? 'on' : ''}" data-act="filter" data-f="${f}">${I18N.id[l] ? t(l) : l}<small>${cnt(f)}</small></button>`).join('')}</nav>
    <div id="glist"></div>`;
  renderGrid();
}
function matchF(g, f) { return f === 'all' || (f === 'fav' && g.favorite) || g.source === f; }
function renderGrid() {
  const el = $('#glist'); if (!el) return;
  if (!S.games.length) { el.innerHTML = `<div class="empty"><img src="assets/logo.png" alt=""><h2>${t('emptyTitle')}</h2><p>${t('emptyBody')}</p><button class="btn pri" data-act="add">${ico('plus')}${t('addGame')}</button></div>`; return; }
  const q = S.q.trim().toLowerCase();
  const list = S.games.filter(g => matchF(g, S.filter) && (!q || g.name.toLowerCase().includes(q))).sort((a, b) => a.name.localeCompare(b.name));
  const recent = q || S.filter !== 'all' ? [] : [...S.games].filter(g => g.lastPlayed).sort((a, b) => b.lastPlayed - a.lastPlayed).slice(0, 4);
  el.innerHTML = (recent.length ? `<div class="lbl">${t('recent')}</div><div class="grid big">${recent.map(g => cv(g)).join('')}</div>` : '') +
    `<div class="lbl">${t('allGames')} · ${list.length}</div><div class="grid">${list.map(g => cv(g)).join('')}<button class="cv dash" data-act="add">${ico('plus')}<span>${t('addApp')}</span></button></div>`;
}
function renderDetail() {
  const el = $('#detail'), g = S.games.find(x => x.id === S.sel);
  if (S.view !== 'library' || !g) { el.hidden = true; return; }
  el.hidden = false;
  const [bg, fg] = pal(g.name), img = g.cover ? `background-image:url('${esc(fileUrl(g.cover))}');` : '';
  const srcName = { steam: 'Steam', epic: 'Epic Games', manual: t('manual') }[g.source] || g.source;
  el.innerHTML = `<div class="cv ${g.cover ? 'img' : ''}" style="background-color:${bg};--fg:${fg};${img}"><b aria-hidden="true">${esc([...g.name][0]?.toUpperCase() || '?')}</b></div>
    <div><div class="dn">${esc(g.name)}</div><div class="dm">${srcName} · ${ago(g.lastPlayed)}</div></div>
    <button class="btn pri big" data-act="launch" data-id="${esc(g.id)}">${ico('play')}${t('play')}</button>
    <div class="rows"><div><span>${t('playtime')}</span><span>${dur(g.playtimeSec)}</span></div><div><span>${t('lastPlayed')}</span><span>${ago(g.lastPlayed)}</span></div><div><span>${t('source')}</span><span>${srcName}</span></div></div>
    ${g.source === 'steam' ? `<button class="btn" data-act="ach" data-id="${esc(g.id)}">${ico('trophy')}${t('achievements')}</button>` : ''}
    <div class="drow"><button class="btn" data-act="opts" data-id="${esc(g.id)}">${ico('sliders')}${t('options')}</button>
    <button class="btn icon ${g.favorite ? 'fav-on' : ''}" data-act="fav" data-id="${esc(g.id)}" aria-pressed="${!!g.favorite}" aria-label="${t('favs')}">${ico('star')}</button></div>
    <button class="btn danger" data-act="del" data-id="${esc(g.id)}">${ico('trash')}${g.source === 'manual' ? t('remove') : t('hide')}</button>`;
}

/* ---------- downloads ---------- */
function viewDownloads(v) {
  v.innerHTML = `<header class="vh"><h1>${t('downloads')}</h1></header>
    <div class="frm"><input class="fld" id="mag" placeholder="${t('magnetPh')}" aria-label="${t('magnetPh')}"><button class="btn pri" data-act="tadd">${ico('magnet')}${t('add')}</button><button class="btn" data-act="tfile">${ico('folder')}${t('openTorrent')}</button></div>
    <ul class="tl" id="tlist"></ul>`;
  renderTList();
}
function renderTList() {
  const el = $('#tlist'); if (!el) return;
  if (!S.torrents.length) { el.innerHTML = `<li class="empty"><p>${t('noTorrents')}</p></li>`; return; }
  el.innerHTML = S.torrents.map(x => { const p = Math.round(x.progress * 100);
    return `<li class="tr"><div class="tn"><strong title="${esc(x.name)}">${esc(x.name)}</strong><span>${bytes(x.size)} · ${x.done ? t('done') : x.paused ? t('paused') : p + '%'}</span></div>
    <div class="bar"><i style="width:${p}%"></i></div>
    <div class="ts"><span>↓ ${bytes(x.down)}/s · ↑ ${bytes(x.up)}/s</span><span>${x.peers ? x.peers + ' ' + t('peers') : ''} ${x.done ? '' : eta(x.eta)}</span></div>
    <div class="ta">${x.done ? `<button class="btn sm yel" data-act="tolib" data-h="${x.hash}">${t('toLibrary')}</button>` : `<button class="btn icon sm" data-act="${x.paused ? 'tres' : 'tpause'}" data-h="${x.hash}" aria-label="${x.paused ? t('resume') : t('pause')}">${ico(x.paused ? 'play' : 'pause')}</button>`}
    <button class="btn icon sm danger" data-act="tdel" data-h="${x.hash}" aria-label="${t('delTorrent')}">${ico('trash')}</button></div></li>`; }).join('');
}
function renderDock() {
  const el = $('#dock'), a = S.torrents.filter(x => !x.done);
  if (!S.torrents.length) { el.hidden = true; return; }
  el.hidden = false;
  if (!a.length) { el.innerHTML = `<span style="color:var(--y)">${ico('magnet')}</span><span>${t('noActive')}</span>`; return; }
  const x = a[0], p = Math.round(x.progress * 100);
  el.innerHTML = `<span style="color:var(--y)">${ico('magnet')}</span><strong>${esc(x.name)}</strong><div class="bar"><i style="width:${p}%"></i></div><span style="color:var(--tx)">${p}%</span><span>↓ ${bytes(x.down)}/s</span><span>${eta(x.eta)}</span>${a.length > 1 ? `<span>+${a.length - 1}</span>` : ''}`;
}
async function pollTorrents() {
  try { S.torrents = await kova.torrents.list(); } catch { return; }
  renderRail(); renderDock(); if (S.view === 'downloads') renderTList();
}

/* ---------- catalog ---------- */
function viewCatalog(v) {
  const en = S.settings.lang === 'en';
  v.innerHTML = `<header class="vh"><h1>${t('catalog')}</h1></header><p class="hint" style="margin-bottom:16px">${t('catalogHint')}</p>
    <div class="cat">${CATALOG.map(c => `<div class="card"><span class="tag">${esc(c.k)} · ${esc(c.l)}</span><h3>${esc(c.n)}</h3><p>${esc(en ? c.d.en : c.d.id)}</p><button class="btn sm" data-act="site" data-u="${esc(c.u)}">${ico('ext')}${t('openSite')}</button></div>`).join('')}</div>`;
}

/* ---------- settings ---------- */
function viewSettings(v) {
  const s = S.settings;
  v.innerHTML = `<header class="vh"><h1>${t('settings')}</h1></header><div class="set">
    <h2>${t('language')}</h2><div class="srow"><span>${t('language')}</span><select class="fld" id="s-lang" style="width:160px"><option value="id" ${s.lang === 'id' ? 'selected' : ''}>Indonesia</option><option value="en" ${s.lang === 'en' ? 'selected' : ''}>English</option></select></div>
    <h2>${t('behavior')}</h2>
    <div class="srow"><span>${t('closeToTray')}<small>${t('closeToTrayD')}</small></span><input class="sw" type="checkbox" id="s-tray" ${s.closeToTray ? 'checked' : ''} aria-label="${t('closeToTray')}"></div>
    <div class="srow"><span>${t('autoStart')}</span><input class="sw" type="checkbox" id="s-auto" ${s.autoStart ? 'checked' : ''} aria-label="${t('autoStart')}"></div>
    <div class="srow"><span>${t('dlFolder')}<small id="s-dl-v">${esc(s.downloadDir || t('default'))}</small></span><button class="btn sm" data-act="pickdl">${ico('folder')}${t('choose')}</button></div>
    <h2>${t('steam')}</h2>
    <div class="sf"><label for="s-sp">${t('steamPath')}</label><input class="fld" id="s-sp" value="${esc(s.steamPath)}"></div>
    <div class="sf"><label for="s-key">${t('apiKey')}</label><input class="fld" id="s-key" type="password" autocomplete="off" value="${esc(s.steamApiKey)}"></div>
    <div class="sf"><label for="s-id">${t('steamId')}</label><input class="fld" id="s-id" value="${esc(s.steamId)}"></div>
    <h2>${t('about')}</h2><div class="srow"><span>KovaTools<small id="ver"></small></span><img src="assets/logo.png" alt="" width="34" style="image-rendering:pixelated"></div></div>`;
  kova.version().then(x => { const e = $('#ver'); if (e) e.textContent = 'v' + x; });
}

/* ---------- modals ---------- */
function modal(title, body, wide) {
  closeModal();
  $('#modal-root').innerHTML = `<div class="scrim" data-act="closeModal"><div class="modal ${wide ? 'wide' : ''}" role="dialog" aria-modal="true" aria-label="${esc(title)}"><header><h2>${esc(title)}</h2><button class="btn icon sm" data-act="closeModal" aria-label="${t('close')}">${ico('x')}</button></header><div class="mb">${body}</div></div></div>`;
  $('#modal-root').querySelector('input,textarea,.btn.pri')?.focus();
}
const closeModal = () => { $('#modal-root').innerHTML = ''; };
function confirmBox(title, msg, ok, cb, danger = true) {
  confirmCb = cb;
  modal(title, `<p style="font-family:var(--f-game)">${esc(msg)}</p><div class="mf"><button class="btn" data-act="closeModal">${t('cancel')}</button><button class="btn ${danger ? 'danger' : 'pri'}" data-act="confirmOk">${esc(ok)}</button></div>`);
}
function readAdd() {
  for (const k of ['name', 'args', 'wrapper']) { const e = $('#a-' + k); if (e) D.form[k] = e.value; }
}
function addBody() {
  const f = D.form;
  const tabs = `<nav class="tabs" style="margin-bottom:6px"><button class="tab ${D.tab === 'one' ? 'on' : ''}" data-act="atab" data-tab="one">${t('oneApp')}</button><button class="tab ${D.tab === 'scan' ? 'on' : ''}" data-act="atab" data-tab="scan">${t('scanFolder')}</button></nav>`;
  if (D.tab === 'one') return tabs + `<button class="drop" id="drop" data-act="pickexe">${f.path ? esc(f.path) : t('dropHere')}</button>
    <div><label class="l" for="a-name">${t('name')}</label><input class="fld" id="a-name" value="${esc(f.name || '')}"></div>
    <div><label class="l" for="a-args">${t('args')}</label><input class="fld" id="a-args" value="${esc(f.args || '')}"></div>
    <div><label class="l" for="a-wrapper">${t('wrapper')}</label><input class="fld" id="a-wrapper" value="${esc(f.wrapper || '')}"></div>
    <div class="drow"><button class="btn" data-act="pickcover" style="flex:1">${ico('folder')}${t('cover')}</button><span class="hint" style="align-self:center;flex:2;word-break:break-all">${esc(f.cover || '')}</span></div>
    <div class="mf"><button class="btn" data-act="closeModal">${t('cancel')}</button><button class="btn pri" data-act="addone">${t('addToLib')}</button></div>`;
  return tabs + `<button class="btn" data-act="pickscan">${ico('folder')}${t('pickFolder')}</button>
    ${D.scanned ? (D.scan.length ? `<div class="cands">${D.scan.map((c, i) => `<label><input type="checkbox" data-i="${i}" checked><span>${esc(c.name)}<small>${esc(c.path)}</small></span></label>`).join('')}</div>` : `<p class="hint">${t('nothingFound')}</p>`) : ''}
    <div class="mf"><button class="btn" data-act="closeModal">${t('cancel')}</button><button class="btn pri" data-act="addscan">${t('addSelected')}</button></div>`;
}
function openAdd(prefill) {
  D.tab = 'one'; D.form = prefill || {}; D.scan = []; D.scanned = false;
  modal(t('addGame'), addBody(), true);
  bindDrop();
}
function refreshAdd() { const b = $('#modal-root .mb'); if (b) { b.innerHTML = addBody(); bindDrop(); } }
function bindDrop() {
  const d = $('#drop'); if (!d) return;
  d.addEventListener('dragover', e => { e.preventDefault(); d.classList.add('over'); });
  d.addEventListener('dragleave', () => d.classList.remove('over'));
}
function setPath(p) {
  readAdd(); D.form.path = p;
  if (!D.form.name) D.form.name = p.split(/[\\/]/).pop().replace(/\.[^.]+$/, '');
  refreshAdd();
}
function openOpts(g) {
  const ro = g.source !== 'manual';
  modal(t('options') + ' · ' + g.name, ro ? `<p class="hint">${t('steamNote')}</p>` :
    `<div><label class="l" for="o-args">${t('args')}</label><input class="fld" id="o-args" value="${esc(g.args || '')}"></div>
    <div><label class="l" for="o-env">${t('env')}</label><textarea class="fld" id="o-env">${esc(g.env || '')}</textarea></div>
    <div><label class="l" for="o-wrap">${t('wrapper')}</label><input class="fld" id="o-wrap" value="${esc(g.wrapper || '')}"></div>
    <div><label class="l" for="o-cwd">${t('cwd')}</label><input class="fld" id="o-cwd" value="${esc(g.cwd || '')}"></div>
    <div class="mf"><button class="btn" data-act="closeModal">${t('cancel')}</button><button class="btn pri" data-act="saveopts" data-id="${esc(g.id)}">${t('save')}</button></div>`);
}
async function openAch(g) {
  modal(t('achievements') + ' · ' + g.name, `<p class="hint">…</p>`, true);
  const r = await kova.games.achievements(g.id), b = $('#modal-root .mb'); if (!b) return;
  if (r.error === 'NO_KEY') { b.innerHTML = `<p class="hint">${t('noKey')}</p><div class="mf"><button class="btn pri" data-act="gosettings">${t('goSettings')}</button></div>`; return; }
  if (r.error) { b.innerHTML = `<p class="hint">${t('achFail')}</p>`; return; }
  const done = r.list.filter(a => a.done).length, p = r.list.length ? Math.round(done / r.list.length * 100) : 0;
  b.innerHTML = `<div style="display:flex;gap:12px;align-items:center;font-family:var(--f-game)"><strong>${done} / ${r.list.length} ${t('unlocked')}</strong><div class="bar"><i style="width:${p}%"></i></div></div>
    <div class="ach">${[...r.list].sort((a, b) => b.done - a.done).map(a => `<div class="${a.done ? 'ok' : ''}">${ico(a.done ? 'trophy' : 'lock')}<span>${esc(a.name)}<small>${esc(a.desc)}</small></span></div>`).join('')}</div>`;
}

/* ---------- data ---------- */
async function loadGames(force) {
  S.games = await kova.games.list(force);
  if (S.sel && !S.games.some(g => g.id === S.sel)) S.sel = null;
  if (S.view === 'library') { renderGrid(); renderDetail(); const c = $('.tab.on'); }
}
async function launchGame(id) {
  const r = await kova.games.launch(id);
  if (!r.ok) toast(`${t('launchFail')}: ${r.error === 'NO_FILE' ? t('noFile') : r.error}`, true);
  await loadGames();
}
const setSetting = async (k, v) => { S.settings = await kova.settings.set({ [k]: v }); };

/* ---------- events ---------- */
document.addEventListener('click', async e => {
  const el = e.target.closest('[data-act]'); if (!el) return;
  const a = el.dataset.act, id = el.dataset.id, h = el.dataset.h;
  if (el.classList.contains('scrim') && e.target !== el) return;
  const g = S.games.find(x => x.id === id);
  switch (a) {
    case 'nav': S.view = el.dataset.v; render(); break;
    case 'filter': S.filter = el.dataset.f; renderView(); break;
    case 'sel': S.sel = id; renderGrid(); renderDetail(); break;
    case 'add': openAdd(); break;
    case 'launch': launchGame(id); break;
    case 'fav': await kova.games.update(id, { favorite: !g.favorite }); await loadGames(); break;
    case 'opts': g && openOpts(g); break;
    case 'ach': g && openAch(g); break;
    case 'del': g && confirmBox(g.source === 'manual' ? t('removeTitle') : t('hide'), (g.source === 'manual' ? t('removeMsg') : t('hideMsg')).replace('{n}', g.name), g.source === 'manual' ? t('remove') : t('hide'), async () => { await kova.games.remove(id); S.sel = null; await loadGames(); }); break;
    case 'confirmOk': { const cb = confirmCb; closeModal(); cb && cb(); break; }
    case 'closeModal': closeModal(); break;
    case 'atab': readAdd(); D.tab = el.dataset.tab; refreshAdd(); break;
    case 'pickexe': { const p = await kova.pick('exe'); if (p) setPath(p); break; }
    case 'pickcover': { readAdd(); const p = await kova.pick('image'); if (p) { D.form.cover = p; refreshAdd(); } break; }
    case 'addone': { readAdd(); if (!D.form.path) { toast(t('dropHere'), true); break; } await kova.games.add(D.form); closeModal(); toast(t('added')); await loadGames(); break; }
    case 'pickscan': { const p = await kova.pick('folder'); if (p) { D.scan = await kova.games.scanFolder(p); D.scanned = true; refreshAdd(); } break; }
    case 'addscan': {
      const picked = [...document.querySelectorAll('.cands input:checked')].map(i => D.scan[+i.dataset.i]);
      if (picked.length) { await kova.games.addMany(picked); toast(`${t('added')} · ${picked.length}`); await loadGames(); }
      closeModal(); break;
    }
    case 'saveopts': await kova.games.update(id, { args: $('#o-args').value, env: $('#o-env').value, wrapper: $('#o-wrap').value, cwd: $('#o-cwd').value }); closeModal(); toast(t('saved')); await loadGames(); break;
    case 'gosettings': closeModal(); S.view = 'settings'; render(); break;
    case 'tadd': { const i = $('#mag'); const r = await kova.torrents.add(i.value); if (r.error) toast(r.error, true); else { i.value = ''; toast(t('torrentAdded')); } pollTorrents(); break; }
    case 'tfile': { const p = await kova.pick('torrent'); if (p) { const r = await kova.torrents.addFile(p); r.error ? toast(r.error, true) : toast(t('torrentAdded')); pollTorrents(); } break; }
    case 'tpause': await kova.torrents.pause(h); pollTorrents(); break;
    case 'tres': await kova.torrents.resume(h); pollTorrents(); break;
    case 'tdel': { const x = S.torrents.find(q => q.hash === h); modal(t('delTorrent'), `<p style="font-family:var(--f-game)">${esc(t('delTorrentMsg').replace('{n}', x?.name || ''))}</p><div class="mf"><button class="btn" data-act="closeModal">${t('cancel')}</button><button class="btn danger" data-act="tdelgo" data-h="${h}" data-files="0">${t('delOnly')}</button><button class="btn danger" data-act="tdelgo" data-h="${h}" data-files="1">${t('delFiles')}</button></div>`); break; }
    case 'tdelgo': closeModal(); await kova.torrents.remove(h, el.dataset.files === '1'); pollTorrents(); break;
    case 'tolib': { const r = await kova.torrents.toLibrary(h); if (r.error) toast(t('noExe'), true); else { toast(t('added')); S.view = 'library'; S.sel = r.game.id; await loadGames(); render(); } break; }
    case 'site': kova.openExternal(el.dataset.u); break;
    case 'pickdl': { const p = await kova.pick('folder'); if (p) { await setSetting('downloadDir', p); const v = $('#s-dl-v'); if (v) v.textContent = p; } break; }
  }
});
document.addEventListener('input', e => { if (e.target.id === 'q') { S.q = e.target.value; renderGrid(); } });
document.addEventListener('change', async e => {
  const id = e.target.id;
  if (id === 's-lang') { await setSetting('lang', e.target.value); document.documentElement.lang = e.target.value; render(); }
  else if (id === 's-tray') setSetting('closeToTray', e.target.checked);
  else if (id === 's-auto') setSetting('autoStart', e.target.checked);
  else if (id === 's-sp') { await setSetting('steamPath', e.target.value.trim()); loadGames(true); }
  else if (id === 's-key') setSetting('steamApiKey', e.target.value.trim());
  else if (id === 's-id') setSetting('steamId', e.target.value.trim());
});
document.addEventListener('keydown', e => {
  if (e.key === 'Escape') closeModal();
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); if (S.view !== 'library') { S.view = 'library'; render(); } $('#q')?.focus(); }
  if (e.key === 'Enter' && e.target.id === 'mag') $('[data-act="tadd"]')?.click();
});
kova.onDrop(async paths => {
  const p = paths && paths[0]; if (!p) return;
  const k = await kova.games.inspect(p);
  if (k === 'torrent') { const r = await kova.torrents.addFile(p); r.error ? toast(r.error, true) : toast(t('torrentAdded')); S.view = 'downloads'; render(); }
  else if (k === 'dir') { openAdd(); D.tab = 'scan'; D.scan = await kova.games.scanFolder(p); D.scanned = true; refreshAdd(); }
  else if (k === 'file') { openAdd(); setPath(p); }
});

(async function init() {
  S.settings = await kova.settings.get();
  document.documentElement.lang = S.settings.lang || 'id';
  S.games = await kova.games.list();
  render();
  pollTorrents();
  setInterval(pollTorrents, 1500);
  kova.onGamesChanged(() => loadGames());
})();
