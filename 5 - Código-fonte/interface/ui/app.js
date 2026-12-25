/* =========================================================================
   New Gods Unlimited — interface nova (V2.0.0)
   Os dados vêm do motor Rust pela ponte Tauri (src/engine.rs). Este arquivo
   só desenha e envia pedidos; nenhuma regra da simulação vive aqui.
   Estrutura: cada render* corresponde a um componente da tela
   (TopBar, Rail, abas da lateral, Arena, gavetas, modais, status).
   ========================================================================= */
'use strict';

const TAURI = window.__TAURI__;
const invoke = (cmd, args) => TAURI.core.invoke(cmd, args);
const send = cmd => invoke('command', { cmd }).catch(err => console.error(cmd, err));

const $ = s => document.querySelector(s);
const fmt = (n, d = 0) => Number(n ?? 0).toLocaleString('pt-BR', { minimumFractionDigits: d, maximumFractionDigits: d });
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
const esc = s => String(s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));

const IC = {
  pulse: '<path d="M3 12h4l3-8 4 16 3-8h4"/>',
  flag: '<path d="M5 21V4h12l-2 4 2 4H5"/>',
  play: '<path d="M7 4.5v15l12-7.5z"/>', pause: '<path d="M8 5v14M16 5v14"/>',
  moon: '<path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z"/>',
  save: '<path d="M5 4h11l3 3v13H5z"/><path d="M8 4v5h7V4M8 20v-6h8v6"/>',
  restart: '<path d="M4 12a8 8 0 1 0 2.4-5.7"/><path d="M4 4v4h4"/>', chev: '<path d="M6 9l6 6 6-6"/>',
  session: '<circle cx="12" cy="12" r="8"/><path d="M12 8v4l3 2"/>', env: '<path d="M3 9c3-3 6 3 9 0s6 3 9 0M3 15c3-3 6 3 9 0s6 3 9 0"/>',
  map: '<path d="M9 4l-5 2v14l5-2 6 2 5-2V4l-5 2z"/><path d="M9 4v14M15 6v14"/>', cells: '<circle cx="9" cy="10" r="5"/><circle cx="16.5" cy="15.5" r="3.5"/>',
  colony: '<circle cx="8" cy="8" r="3"/><circle cx="16" cy="8" r="3"/><circle cx="12" cy="15" r="3"/><circle cx="12" cy="11" r="9" stroke-dasharray="3 2"/>',
  demo: '<path d="M4 19V5M4 19h16"/><path d="M7 15l4-5 3 3 5-7"/>', layers: '<path d="M12 4l9 5-9 5-9-5z"/><path d="M3 14l9 5 9-5"/>',
  collapse: '<path d="M15 6l-6 6 6 6"/>', expand: '<path d="M9 6l6 6-6 6"/>', fit: '<path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"/>',
  target: '<circle cx="12" cy="12" r="7"/><circle cx="12" cy="12" r="2"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3"/>',
  plus: '<path d="M12 5v14M5 12h14"/>', x: '<path d="M6 6l12 12M18 6L6 18"/>', left: '<path d="M15 6l-6 6 6 6"/>', right: '<path d="M9 6l6 6-6 6"/>',
  search: '<circle cx="11" cy="11" r="6"/><path d="M20 20l-4.5-4.5"/>', bolt: '<path d="M13 3L5 14h6l-1 7 8-11h-6z"/>',
  wall: '<rect x="4" y="5" width="16" height="14" rx="1"/><path d="M4 12h16M10 5v7M14 12v7"/>', eraser: '<path d="M8 20h12M5 14l8-8 6 6-8 8H8z"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M2 12h2M20 12h2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>',
  cursor: '<path d="M5 3l14 8-6 2-2 6z"/>', undo: '<path d="M9 14L4 9l5-5"/><path d="M4 9h11a5 5 0 0 1 0 10h-3"/>',
  maxim: '<path d="M14 4h6v6M10 20H4v-6M20 4l-7 7M4 20l7-7"/>', flask: '<path d="M9 3h6M10 3v6l-5 9a2 2 0 0 0 1.7 3h10.6a2 2 0 0 0 1.7-3l-5-9V3"/><path d="M7.5 15h9"/>',
  shuffle: '<path d="M4 7h3l10 10h3M4 17h3l3-3M14 10l3-3h3"/><path d="M18 5l2 2-2 2M18 15l2 2-2 2"/>', folder: '<path d="M3 6h6l2 2h10v11H3z"/>',
  eye: '<path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>',
  bio: '<path d="M12 21c-4-2-7-6-7-11a7 7 0 0 1 14 0c0 5-3 9-7 11z"/><path d="M12 21V9M12 13l-3-3M12 16l3-3"/>', storm: '<path d="M7 16a4 4 0 1 1 .8-7.9A6 6 0 0 1 19 10a3.5 3.5 0 0 1-1 6.9"/><path d="M12 14l-2 4h3l-2 4"/>',
};
const ic = n => `<svg class="i" viewBox="0 0 24 24">${IC[n] || ''}</svg>`;

/* ------------------------------ Estado da interface ------------------------------ */
const SPEEDS = ['1×', '10×', '100×', '1.000×', '10.000×', '100.000×', '1.000.000×'];
const MENTAL_SCALE = 40000;
const TABS = [
  { id: 'sessao', label: 'Execução', icon: 'session' }, { id: 'biologia', label: 'Biologia', icon: 'bio' }, { id: 'mundo', label: 'Mundo', icon: 'env' },
  { id: 'seres', label: 'Seres vivos', icon: 'cells' },
  { id: 'demografia', label: 'Demografia', icon: 'demo' }, { id: 'camadas', label: 'Camadas', icon: 'layers' },
  { id: 'spotter', label: 'Behavior Spotter', icon: 'target' },
  { id: 'pressao', label: 'Pressão', icon: 'pulse' },
];
// Configurações neurais: geradores fixos + indivíduos salvos no banco (vem do motor).
// População inicial: indivíduos embutidos (Baseline, PF guia) + os salvos no banco (vem do motor).
let CATALOG = { version: 0, bank_path: '', bank_error: null, options: [
  { key: 'baseline', name: 'Baseline', description: 'Segue PFx/PFy direto nos motores, sem internos, e se divide no fim da vida.', saved: false, compatible: true },
  { key: 'baseline_auto', name: 'Baseline automutação', description: 'Baseline que já nasce com mutadores ligados: geral ×2,6 e neurônios ×4,4.', saved: false, compatible: true },
  { key: 'vegetariano', name: 'Vegetariano', description: 'Come fito e nunca fagocita. Sente o feromônio do canibal (PC) e nada para longe dele.', saved: false, compatible: true },
  { key: 'canibal', name: 'Canibal', description: 'Come células e tromba no fito sem comer. Sempre emite PC. Precisa de vegetarianos no mundo.', saved: false, compatible: true },
  { key: 'pfguia', name: 'PF guia', description: 'Escolhe um eixo de cada vez pelo PF (com internos) e se divide no fim da vida.', saved: false, compatible: true },
] };
// Topologia da rede: vem do motor (INFO.topology); estes são os valores da V13.2.0.
let TOPO = { external: 31, internal_start: 31, timer_start: 47, motor_start: 50, slot_count: 62, age_slot: 26 };
const neuralOption = key => CATALOG.options.find(o => o.key === key) || CATALOG.options[0];
const ENV_LABELS = { mutators_on: 'Genes mutadores', move_on: 'Peso da energia', move_ref: 'Energia que dobra o peso', move_speed: 'Peso · impacto na velocidade', move_cost: 'Peso · impacto no custo do nado', min_repro: 'Mínimo reprodução', limit: 'Limite obrigatório', mental: 'Custo mental', emission: 'Abiogênese', lifetime: 'Vida-base sem sol', phyto_rate: 'Multiplicação sob luz', phyto_gen: 'Geração no sol', phyto_limit: 'Limite do fito', phyto_flip: 'Chance de flip por bit', membrane_knee: 'Joelho da membrana', membrane_decay: 'Desgaste da membrana', membrane_regen: 'Regeneração do trecho', membrane_tension: 'Tensão da membrana', burn_intensity: 'Queimar · intensidade', dc_idle: 'Cobrança sem alvo', dc_phago: 'Fagocitar · custo', prey_value: 'Valor da presa', cannibal_repro: 'Canibal · mínimo reprodução', cannibal_upkeep: 'Canibal · gasto por tick', cannibal_after: 'Canibal · espera por vegetarianos', dc_fatigue: 'Fadiga', dc_threshold: 'Limiar de ação', dc_division: 'Perda na divisão', dc_donation: 'Doar · canal aberto', dc_signal: 'Sinais químicos · custo', dc_sensor: 'Sensores · custo de órgão', burn_cost: 'Queimar · custo', membrane_adhesion: 'Adesão da membrana', biomass_yield: 'Biomassa · rendimento', biomass_gravity: 'Biomassa · gravidade', biomass_range: 'Biomassa · alcance', biomass_bite: 'Biomassa · mordida', biomass_smell: 'Biomassa · cheiro', red_chance: 'Fito vermelho · chance', red_consumption: 'Fito vermelho · consumo', phyto_metab: 'Fito · metabolismo', biomass_decay: 'Biomassa solta · degradação', membrane_min_colony: 'Membrana · colônia mínima', membrane_block: 'Membrana · grossura que bloqueia', membrane_max: 'Membrana · grossura máxima', food_energy: 'Energia por fito', flow_on: 'Corrente ligada', flow_intensity: 'Intensidade da corrente', flow_preset: 'Modelo de corrente', ac_on: 'Anti-cramming', ac_force: 'Força anti-cramming', ac_distance: 'Espaço anti-cramming', sun_intensity: 'Intensidade do sol', sun_basal: 'Luz basal', sun_threshold: 'Luz mínima para reproduzir', pressure_on: 'Cortes brutos de Sol', pressure_wave_on: 'Estações', pressure_wave_mean: 'Estações · média', pressure_wave_amp: 'Estações · amplitude', pressure_wave_period: 'Estações · período', sun_dynamic: 'Sol dinâmico', sun_drift_speed: 'Sol que anda · velocidade', sun_drift_angle: 'Sol que anda · direção', sun_spot_radius: 'Mancha de sol (placa) · raio', pressure_survive: 'Fitos que sobrevivem (protocolo)', stab_window: 'Janela de estabilidade', stab_windows: 'Janelas seguidas', stab_tolerance: 'Variação máxima', stab_min_cells: 'População mínima', stab_quiet: 'Sem mudança manual', pressure_brake: 'Freio de extinção' };
const SLOT_NAMES = ['V<', 'V>', 'V^', 'Vv', 'Cx', 'Cy', 'En', '+1', 'Ct', 'PG', 'PGx', 'PGy', 'P1', 'P1x', 'P1y', 'P2', 'P2x', 'P2y', 'P3', 'P3x', 'P3y', 'Fx', 'Fy', 'PF', 'PFx', 'PFy', 'Id', 'Mb', 'Lz', 'Lzx', 'Lzy',
  'I0', 'I1', 'I2', 'I3', 'I4', 'I5', 'I6', 'I7', 'I8', 'I9', 'I10', 'I11', 'I12', 'I13', 'I14', 'I15', 'T1', 'T2', 'T3',
  '←', '→', '↑', '↓', 'Rep', 'Fag', 'EG', 'E1', 'E2', 'E3', 'Doar', 'Qm'];
const SLOT_DESC = ['Visão · entidade à esquerda', 'Visão · entidade à direita', 'Visão · entidade acima', 'Visão · entidade abaixo', 'Corrente no eixo X', 'Corrente no eixo Y', 'Energia relativa', 'Sinal constante', 'Contato com outra célula', 'Intensidade de PG (assinatura genética)', 'Gradiente X de PG', 'Gradiente Y de PG', 'Intensidade de P1', 'Gradiente X de P1', 'Gradiente Y de P1', 'Intensidade de P2', 'Gradiente X de P2', 'Gradiente Y de P2', 'Intensidade de P3', 'Gradiente X de P3', 'Gradiente Y de P3', 'Força externa X', 'Força externa Y', 'Intensidade de PF (fitoplâncton)', 'Gradiente X de PF', 'Gradiente Y de PF', 'Idade relativa: fração da própria vida já vivida (0 ao nascer, 1 ao morrer)', 'Contato com membrana: fração do perímetro encostada na membrana de uma colônia (1 = engolida)', 'Claridade do sol: luz no ponto da célula (0 = escuro, 1 = sol pleno)', 'Direção da luz no eixo X (positivo = mais luz à direita)', 'Direção da luz no eixo Y (positivo = mais luz acima)'];
const slotDesc = i => i < TOPO.external ? SLOT_DESC[i] : i < TOPO.timer_start ? `Neurônio interno ${SLOT_NAMES[i]}` : i < TOPO.motor_start ? `Temporizador ${SLOT_NAMES[i]}` : ['Motor · nadar à esquerda', 'Motor · nadar à direita', 'Motor · nadar acima', 'Motor · nadar abaixo', 'Motor · reproduzir', 'Motor · fagocitar', 'Motor · reforçar PG', 'Motor · emitir P1', 'Motor · emitir P2', 'Motor · emitir P3', 'Motor · doar energia', 'Motor · queimar membrana'][i - TOPO.motor_start];

let INFO = null;
const S = {
  mode: 'sessao', tab: 'sessao', collapsed: false, speedMenu: false, recMenu: false, keepAwake: true,
  insert: false, insertOk: false, selected: null, follow: false,
  cellsView: 'ind', genView: 'resumo', linSel: null, linOpen: {}, linExt: false, linHl: null, circView: 'con', demoWin: '30k', demoFull: false, pressFull: false, pressWin: 'ult',
  cellGroups: { resumo: true, familia: true, corpo: false, sensores: false, rede: true, genoma: false }, showRecords: false,
  layers: { flow: false, cones: false, conflicts: false, sun: true, chem: false, chemSel: 'PF', biomass: true },
  visual: (() => { try { return localStorage.getItem('ngu-visual') === 'ascii' ? 'ascii' : 'classico'; } catch { return 'classico'; } })(),
  sections: {}, mapTool: 'none', brush: 3,
  drawer: null, modal: null,
  init: null, initApplied: null, env: null, envApplied: null,
  events: [], msg: null, lastNoticeSeq: 0,
};
let F = null;                 // último Frame do motor
let MAP = null;               // último MapData
// epoch 0 = "ainda sem amostras"; o motor numera as runs a partir de 1 (u64, nunca negativo).
let TEL = { epoch: 0, samples: [] };
let LEGEND = {};
let GEN = null;
let FLOW = { key: '', data: [] };
let VIEW = null;               // indivíduo aberto na gaveta
let lastBankVersion = -1;

/* ------------------------------ Componentes ------------------------------ */
const getF = path => { if (!path.includes('.')) return S[path]; const [g, k] = path.split('.'); return S[g][k]; };
const setF = (path, v) => { const [g, k] = path.split('.'); S[g][k] = v;
  // V13.6.0: Estações e Cortes brutos convivem (o corte vale por cima).
  if (g === 'env' && k.startsWith('pressure_wave')) { const wv = document.getElementById('waveBox'); if (wv) wv.innerHTML = waveSvg(); }
};
const isDirty = path => { const [g, k] = path.split('.'); if (g === 'env') return S.env[k] !== S.envApplied[k]; if (g === 'init') return S.init[k] !== S.initApplied[k]; return false; };
const envPending = () => Object.keys(S.env).filter(k => S.env[k] !== S.envApplied[k]);
const BIO_KEYS = ['mutators_on', 'move_on', 'move_ref', 'move_speed', 'move_cost', 'min_repro', 'limit', 'mental', 'emission', 'lifetime', 'phyto_gen', 'phyto_limit', 'phyto_flip', 'membrane_knee', 'membrane_decay', 'membrane_regen', 'membrane_tension', 'burn_intensity', 'burn_cost', 'membrane_adhesion', 'dc_idle', 'dc_phago', 'prey_value', 'cannibal_repro', 'cannibal_upkeep', 'cannibal_after', 'dc_fatigue', 'dc_division', 'dc_donation', 'dc_signal', 'dc_sensor', 'membrane_min_colony', 'membrane_block', 'membrane_max', 'biomass_yield', 'biomass_gravity', 'biomass_range', 'biomass_bite', 'biomass_smell', 'red_chance', 'red_consumption', 'phyto_metab', 'biomass_decay'];
const bioPending = () => envPending().filter(k => BIO_KEYS.includes(k));
const physPending = () => envPending().filter(k => !BIO_KEYS.includes(k));
const initPending = () => Object.keys(S.init).filter(k => S.init[k] !== S.initApplied[k]);

// V9.1.0: presets de parâmetros por seção (e o global "simulacao").
const PRESET_SECTIONS = {
  celulas: k => ['min_repro', 'limit', 'food_energy', 'mutators_on', 'cannibal_repro'].includes(k),
  decisoes: k => k === 'mental' || k === 'prey_value' || k === 'cannibal_upkeep' || k === 'cannibal_after' || k.startsWith('dc_') || k.startsWith('burn_'),
  peso: k => k.startsWith('move_'),
  fito: k => ['emission', 'lifetime'].includes(k) || k.startsWith('phyto_') || k.startsWith('membrane_') || k.startsWith('red_'),
  biomassa: k => k.startsWith('biomass_'),
  corrente: k => k.startsWith('flow_'),
  sol: k => k.startsWith('sun_') || k.startsWith('pressure_wave'),
  interacoes: k => k.startsWith('ac_'),
  pressao: k => (k.startsWith('pressure_') && !k.startsWith('pressure_wave')) || k.startsWith('stab_'),
};
function presetBar(sec) {
  const list = STORE.data?.presets?.[sec] || [];
  S.presetSel = S.presetSel || {}; S.presetName = S.presetName || {};
  const sel = S.presetSel[sec] && list.some(p => p.file === S.presetSel[sec]) ? S.presetSel[sec] : (list[0]?.file || '');
  const opening = sec === 'simulacao' ? STORE.data?.opening_preset : (STORE.data?.openings || {})[sec] || null;
  const base = (S.presetBase || {})[sec];
  const badge = `<span data-preset-dirty="${sec}" class="mono" style="font-size:11px;align-self:center;color:var(--wa)">${base && base.snap !== presetSnap(sec) ? 'Alterado' : ''}</span>`;
  return `<div class="row" style="gap:6px;margin:2px 0 8px;flex-wrap:wrap">
    <select class="txt" data-g="presetSel" data-sec="${sec}" style="flex:1;min-width:110px;height:28px">${list.length ? list.map(p => `<option value="${esc(p.file)}" ${sel === p.file ? 'selected' : ''}>${esc(p.name)}${opening === p.file ? ' · abre com este' : ''}</option>`).join('') : '<option value="">nenhum preset salvo</option>'}</select>
    <button class="btn sm" data-act="presetLoad" data-v="${sec}" ${list.length ? '' : 'disabled'} title="Carrega e aplica">Carregar</button>
    <button class="btn sm ghost" data-act="presetDelete" data-v="${sec}" ${list.length ? '' : 'disabled'} title="Apagar o preset selecionado">${S.delArm === 'preset:' + sec ? 'Confirmar' : ic('x')}</button>
    <input class="txt" data-g="presetName" data-sec="${sec}" placeholder="nome do preset" value="${esc(S.presetName[sec] || '')}" style="flex:1;min-width:100px;height:28px">
    <button class="btn sm" data-act="presetSave" data-v="${sec}">${ic('save')}Salvar</button>
    ${badge}
  </div>`;
}
// V9.4.0: retrato dos valores da seção, para o indicador "Alterado".
function presetSnap(sec) {
  const pick = PRESET_SECTIONS[sec];
  const env = S.env || {};
  const keys = Object.keys(env).filter(k => sec === 'simulacao' || (pick && pick(k))).sort();
  return JSON.stringify(keys.map(k => [k, env[k]])) + (sec === 'simulacao' ? JSON.stringify(S.init || {}) : '');
}
function updatePresetBadges() {
  libUpdateBadges();
  document.querySelectorAll('[data-preset-dirty]').forEach(el => { const sec = el.dataset.presetDirty, base = (S.presetBase || {})[sec]; el.textContent = base && base.snap !== presetSnap(sec) ? 'Alterado' : ''; });
}
function section(key, title, body, meta = '', defOpen = true) {
  if (CARD.on) {
    if (CARD.skip.has(key)) return '';
    if (CARD.pass.has(key)) return body;
    CARD.found.push({ key, title, meta, dirty: /class="(field|tog|seg)[^"]*\bdirty\b/.test(body) });
    if (CARD.sel === key) CARD.body = body;
    return '';
  }
  const open = S.sections[key] ?? defOpen;
  return `<div class="sec ${open ? '' : 'closed'}"><button class="sec-h" data-act="sec" data-v="${key}"><span class="chev">${ic('chev')}</span>${title}<span class="meta">${meta}</span></button><div class="sec-b">${body}</div></div>`;
}
// Campo com valor exibido em unidade humana: `scale` converte do valor físico para a tela.
function slider(path, label, min, max, step, unit = '', foot = '', scale = 1, digits = null) {
  if (S.mode === 'petri' && typeof petriLocked === 'function' && petriLocked(path)) return petriLockedRow(path, label, unit, scale, digits);
  const raw = getF(path); const v = +(raw * scale).toFixed(digits ?? 6);
  return `<div class="field ${isDirty(path) ? 'dirty' : ''}" data-row="${path}"><div class="field-top"><label>${label}</label>${unit ? `<span class="unit">${unit}</span>` : ''}<input class="num" type="number" data-f="${path}" data-scale="${scale}" min="${min}" max="${max}" step="${step}" value="${v}"></div><input type="range" data-f="${path}" data-scale="${scale}" min="${min}" max="${max}" step="${step}" value="${v}">${foot ? `<div class="field-foot">${foot}</div>` : ''}</div>`;
}
function toggle(path, label, sub = '', layer = false) {
  if (!layer && S.mode === 'petri' && typeof petriLocked === 'function' && petriLocked(path)) return petriLockedRow(path, label, '', 1, 0);
  const v = layer ? S.layers[path] : getF(path);
  const attr = layer ? `data-layer="${path}"` : `data-f="${path}"`;
  return `<label class="tog ${!layer && path.includes('.') && isDirty(path) ? 'dirty' : ''}" data-row="${path}"><input type="checkbox" ${attr} ${v ? 'checked' : ''}><span class="sw"></span><span class="tl"><span>${label}</span>${sub ? `<small>${sub}</small>` : ''}</span></label>`;
}
function segF(path, opts) {
  const v = getF(path);
  return `<div class="seg ${isDirty(path) ? 'dirty' : ''}" data-row="${path}">${opts.map(o => `<button class="${o === v ? 'on' : ''}" data-act="setf" data-f="${path}" data-v="${o}">${o}</button>`).join('')}</div>`;
}
const segUI = (key, opts, cur) => `<div class="seg">${opts.map(([id, l]) => `<button class="${id === cur ? 'on' : ''}" data-act="ui" data-k="${key}" data-v="${id}">${l}</button>`).join('')}</div>`;
const ro = (label, val, cls = '', live = '') => `<div class="ro ${cls}"><small>${label}</small><b class="mono" ${live ? `data-live="${live}"` : ''}>${val}</b></div>`;
const head = (title, sub, right = '') => `<div class="side-head"><div style="flex:1;min-width:0"><h2>${title}</h2>${sub ? `<div class="sub">${sub}</div>` : ''}</div>${right}</div>`;
const hex = c => '#' + c.toString(16).padStart(6, '0');

/* ------------------------------ Gravador de sessão ------------------------------ */
const REC_MODES = [
  ['ecossistema', 'Ecossistema', 'parâmetros, mapa, corrente e demografia'],
];
const mmss = s => { s = Math.floor(s || 0); return `${String(Math.floor(s / 60)).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`; };
function recControl() {
  if (F?.rec_mode) {
    const label = F.rec_mode === 'sistema' ? 'eco + sistema' : 'ecossistema';
    return `<button class="btn rec" data-act="recStop" title="Parar e salvar a gravação (${label})"><span class="recdot"></span><span class="mono" data-live="rec">${mmss(F.rec_seconds)}</span>Parar</button>
      <button class="btn icon ghost" data-act="recMark" title="Marcar este momento (F8)">${ic('flag')}</button>`;
  }
  return `<div class="recw"><button class="btn" data-act="recMenu" title="Gravar a sessão"><span class="recdot"></span>Gravar${ic('chev')}</button>
    ${S.recMenu ? `<div class="menu">${REC_MODES.map(([v, t, d]) => `<button class="opt" data-act="recStart" data-v="${v}"><b>${t}</b><small>${d}</small></button>`).join('')}</div>` : ''}</div>`;
}

/* Captura de entradas: só enquanto grava no modo sistema. Movimento do mouse
   amostrado a no máximo 20 Hz; cliques, roda e teclas, todos. Vai em lotes. */
const REC_IN = { buf: [], lastMove: 0 };
function recTarget(el) {
  if (!el || !el.closest) return '';
  const a = el.closest('[data-act]'); if (a) return `act:${a.dataset.act}${a.dataset.v != null ? '=' + a.dataset.v : ''}`;
  if (el.id) return '#' + el.id;
  if (el.dataset?.f) return 'campo:' + el.dataset.f;
  return el.tagName ? el.tagName.toLowerCase() : '';
}
function recInput(e) {
  if (F?.rec_mode !== 'sistema') return;
  const t = Math.round(performance.now());
  if (e.type === 'mousemove') { if (t - REC_IN.lastMove < 50) return; REC_IN.lastMove = t; }
  const ev = { t, k: e.type };
  if ('clientX' in e) { ev.x = Math.round(e.clientX); ev.y = Math.round(e.clientY); }
  if (e.type === 'mousedown' || e.type === 'mouseup') ev.b = e.button;
  if (e.type === 'wheel') ev.dy = Math.round(e.deltaY);
  if (e.key !== undefined) ev.key = e.key;
  const mods = (e.ctrlKey ? 'c' : '') + (e.shiftKey ? 's' : '') + (e.altKey ? 'a' : '');
  if (mods) ev.mods = mods;
  if (e.type !== 'mousemove') ev.alvo = recTarget(e.target);
  if (e.target === cv && 'clientX' in e) { const r = cv.getBoundingClientRect(); ev.arena = [Math.round(e.clientX - r.left), Math.round(e.clientY - r.top)]; }
  REC_IN.buf.push(ev);
}
['mousedown', 'mouseup', 'mousemove', 'wheel', 'keydown', 'keyup'].forEach(k => window.addEventListener(k, recInput, { capture: true, passive: true }));
// V11.0.0: botão lateral "voltar" do mouse (button 3). O avançar (4) fica livre.
window.addEventListener('mousedown', e => { if (e.button === 3) e.preventDefault(); });
window.addEventListener('mouseup', e => { if (e.button === 3) { e.preventDefault(); ACT.back(); } });
window.addEventListener('auxclick', e => { if (e.button === 3) e.preventDefault(); });
setInterval(() => {
  if (!REC_IN.buf.length) return;
  const events = REC_IN.buf; REC_IN.buf = [];
  if (F?.rec_mode === 'sistema') send({ type: 'ui_input', events });
}, 500);

/* ------------------------------ Barra superior ------------------------------ */
function cellsText() { return F?.warmup_phyto ? `${fmt(F.warmup_cells)} aguardando` : fmt(F?.population); }
function canibaisText() { return F?.waiting_cannibals ? `${fmt(F.waiting_now)} / ${fmt(F.waiting_target)} vegetarianos` : 'entraram'; }
function warmText() { return F?.warmup_phyto ? `${fmt(F.food_count)} / ${fmt(F.warmup_phyto)} fitos` : 'concluído'; }
let lastWarm = null, lastWait = null;
function renderTop() {
  const top = $('#top');
  const brand = `<div class="brand"><div class="logo"></div>New Gods Unlimited <span class="pill">V${INFO.version}</span></div>`;
  const modes = `<div class="modesw"><button class="${S.mode === 'sessao' ? 'on' : ''}" data-act="mode" data-v="sessao">Sandbox</button><button class="${S.mode === 'petri' ? 'on' : ''}" data-act="mode" data-v="petri">Placa de Petri</button><button class="${S.mode === 'lab' ? 'on' : ''}" data-act="mode" data-v="lab">Viveiro</button></div>`;
  if (S.mode === 'petri') { top.innerHTML = `${brand}${modes}<div class="vsep"></div>${petriTop()}`; return; }
  if (S.mode === 'lab') { top.innerHTML = `${brand}${modes}<div class="vsep"></div><span class="muted">Viveiro · experimentos, campanhas e replay gravado</span>`; return; }
  const ep = envPending().length, ip = initPending().length, paused = F?.paused;
  top.innerHTML = `${brand}${modes}<div class="vsep"></div>${libTopChip()}
    <div class="runinfo">
      <div class="kv"><small>Run</small><b class="mono" data-live="run">#${String(F?.run_id ?? '').slice(-7)}</b></div>
      <div class="kv"><small>Tick</small><b class="mono" data-live="tick">${fmt(F?.tick)}</b></div>
      <div class="kv"><small>Células</small><b class="mono" data-live="cells">${cellsText()}</b></div>
      ${F?.warmup_phyto ? `<div class="kv" title="As células entram quando o fito chegar na meta; enquanto isso a simulação roda na velocidade máxima"><small>Pré-aquecimento</small><b class="mono" data-live="warm">${warmText()}</b></div>` : ''}
      ${F?.waiting_cannibals ? `<div class="kv" title="Os canibais entram quando houver vegetarianos nascidos aqui em número suficiente"><small>Canibais esperando</small><b class="mono" data-live="canw">${canibaisText()}</b></div>` : ''}
      <div class="kv"><small>Fitoplâncton</small><b class="mono" data-live="food">${fmt(F?.food_count)}</b></div>
      <div class="kv"><small>Ticks/s</small><b class="mono" data-live="tps">${fmt(F?.tps)}</b></div>
    </div>
    <div class="grow"></div>
    <button class="btn ${paused ? 'pri' : ''}" data-act="pause" title="Espaço">${ic(paused ? 'play' : 'pause')}${paused ? 'Iniciar' : 'Pausar'}</button>
    <button class="btn ${F?.headless ? 'warn' : ''}" data-act="drawToggle" aria-pressed="${!F?.headless}" title="Desligado: a simulação calcula sem desenhar a arena (headless)">${ic('eye')}${F?.headless ? 'Desenho desligado' : 'Desenho ligado'}</button>
    <div class="seg" style="width:auto" title="Visual da arena (tecla A)"><button style="flex:0 0 auto;padding:0 10px" class="${isAscii() ? '' : 'on'}" data-act="visual" data-v="classico">Clássico</button><button style="flex:0 0 auto;padding:0 10px" class="${isAscii() ? 'on' : ''}" data-act="visual" data-v="ascii">ASCII</button></div>
    <div class="speed"><button class="btn" data-act="speedMenu" title="Teclas 1–7"><span class="mono">${SPEEDS[F?.speed ?? 0]}</span>${ic('chev')}</button>
      ${S.speedMenu ? `<div class="menu">${SPEEDS.map((s, i) => `<button class="${i === F?.speed ? 'on' : ''}" data-act="speed" data-v="${i}"><span class="mono">${s}</span><span class="kbd">${i + 1}</span></button>`).join('')}</div>` : ''}</div>
    <button class="btn icon ghost" data-act="theme" title="${S.theme === 'light' ? 'Modo noturno' : 'Modo dia'}">${ic(S.theme === 'light' ? 'moon' : 'sun')}</button>
    ${recControl()}
    <div class="vsep"></div>
    <div class="pend">
      ${ep ? `<span class="pill wa">${ep} ${ep === 1 ? 'alteração pendente' : 'alterações pendentes'}</span>` : ''}
      ${ip ? `<span class="pill">${ip} ao reiniciar</span>` : ''}
      <button class="btn ${ep ? 'warn' : ''}" data-act="apply" ${ep ? '' : 'disabled'}>Aplicar</button>
      <button class="btn ghost" data-act="revert" ${ep || ip ? '' : 'disabled'}>Reverter</button>
    </div>
    <button class="btn icon ghost" data-act="askRestart" title="Reiniciar sessão">${ic('restart')}</button>
    <button class="btn" data-act="drawer" data-v="runs" title="Ctrl+S">${ic('save')}Salvar</button>`;
}

/* ------------------------------ Trilho de abas ------------------------------ */
function renderRail() {
  if (S.mode === 'petri') { petriRail(); return; }
  const lab = S.mode === 'lab';
  const dots = { biologia: bioPending().length > 0, mundo: physPending().length > 0 || !!F?.map_dirty, sessao: initPending().length > 0 };
  $('#rail').innerHTML = lab ? '' : TABS.map(t => `<button class="${t.id === S.tab && !S.collapsed ? 'on' : ''}" data-act="tab" data-v="${t.id}" title="${t.label}">${ic(t.icon)}${t.label}${dots[t.id] ? '<span class="dot"></span>' : ''}</button>`).join('') +
    `<div class="sp"></div><button data-act="collapse" title="${S.collapsed ? 'Abrir painel' : 'Recolher painel'}">${ic(S.collapsed ? 'collapse' : 'expand')}${S.collapsed ? 'Abrir' : 'Recolher'}</button>`;
  $('#main').classList.toggle('collapsed', S.collapsed || lab);
  $('#rail').style.display = lab ? 'none' : '';
  $('#main').style.gridTemplateColumns = lab ? '1fr 0 0' : '';
}

/* ------------------------------ Painel lateral ------------------------------ */
function renderPanel() {
  if (S.mode === 'lab') { $('#sideInner').innerHTML = ''; return; }
  const keep = $('.side-body')?.scrollTop || 0;
  if (S.mode === 'petri' && !['biologia', 'mundo'].includes(S.tab)) { $('#sideInner').innerHTML = petriPanel(); const sb0 = $('.side-body'); if (sb0 && renderPanel.lastTab === S.tab) sb0.scrollTop = keep; renderPanel.lastTab = S.tab; return; }
  const fn = { sessao: tabSessao, biologia: tabBiologiaCards, mundo: tabMundo, seres: tabSeres, demografia: tabDemografia, camadas: tabCamadas, spotter: tabSpotter, pressao: tabPressao, colonia: tabColonia }[S.tab];
  $('#sideInner').innerHTML = S.mode === 'petri' ? petriScope(fn()) : fn();
  const sb = $('.side-body'); if (sb && renderPanel.lastTab === S.tab) sb.scrollTop = keep;
  renderPanel.lastTab = S.tab;
  if (S.drawer === 'global') renderLayer();
}

/* V11.0.1: população inicial numa lista só, com busca, arquivar e apagar. */
const ARCH = { set: new Set((() => { try { return JSON.parse(localStorage.getItem('ngu-arquivados') || '[]'); } catch { return []; } })()) };
function archSave() { try { localStorage.setItem('ngu-arquivados', JSON.stringify([...ARCH.set])); } catch { } }
function popBlock() {
  const cur = neuralOption(S.init.neural), open = S.popOpen === true, showArch = !!S.popArch;
  const def = popDefaultKey(), isDef = S.init.neural === def;
  const list = CATALOG.options.filter(o => ARCH.set.has(o.key) === showArch);
  const nArch = CATALOG.options.filter(o => ARCH.set.has(o.key)).length;
  const q = (S.popQuery || '').toLowerCase();
  const row = o => `<div class="choice ${S.init.neural === o.key ? 'on' : ''}" data-popname="${esc(o.name.toLowerCase())}" style="padding:0;align-items:stretch;${q && !o.name.toLowerCase().includes(q) ? 'display:none' : ''}">
      <button class="choice" style="border:0;background:none;flex:1;min-width:0" data-act="neural" data-v="${esc(o.key)}" ${o.compatible && !showArch ? '' : 'disabled'}><span class="rd"></span>${o.color ? `<span class="sw-c" style="background:${esc(o.color)};margin-top:1px"></span>` : ''}<span style="min-width:0"><b>${esc(o.name)} <span class="tag">${o.saved ? 'salvo' : 'embutido'}</span></b><small>${esc(o.description)}</small></span></button>
      <button class="btn icon ghost" style="height:auto;width:34px;border-radius:0" data-act="viewInd" data-v="${esc(o.key)}" title="Ver o indivíduo">${ic('eye')}</button>
      <button class="btn icon ghost" style="height:auto;width:34px;border-radius:0 ${showArch && o.saved ? '0 0' : '8px 8px'} 0" data-act="popArchive" data-v="${esc(o.key)}" title="${showArch ? 'Reativar' : 'Arquivar'}">${ic(showArch ? 'undo' : 'x')}</button>
      ${showArch && o.saved ? `<button class="btn sm ghost danger" style="height:auto;border-radius:0 8px 8px 0" data-act="popDelete" data-v="${esc(o.key)}">${S.delArm === 'ind:' + o.key ? 'Confirmar' : 'Apagar'}</button>` : ''}</div>`;
  return `<div class="field" style="border:1px solid var(--bd2);border-radius:8px;overflow:hidden;gap:0">
    <button class="sec-h" style="padding:9px 10px;background:var(--s2)" data-act="popToggle"><span class="chev" style="display:inline-flex;transform:${open ? 'none' : 'rotate(-90deg)'}">${ic('chev')}</span>População inicial<span class="meta">${cur.color ? `<span class="sw-c" style="background:${esc(cur.color)}"></span>` : ''}${esc(cur.name)}${isDef ? '' : ' <span class="alt">● fora do padrão</span>'}</span></button>
    ${open ? `<div style="padding:8px;display:flex;flex-direction:column;gap:6px">
      <div class="hint">As células iniciais são cópias deste indivíduo, cada uma com uma rodada de mutação.</div>
      ${isDef ? `<div class="defbox ok">${ic('flag')}<span style="flex:1;min-width:0"><b>É o padrão</b><br><small class="muted">Salvo no preset global “${esc(LIB.cur.simulacao || FAB)}”.</small></span></div>`
        : `<div class="defbox">${ic('flag')}<span style="flex:1;min-width:0"><b class="alt" style="font-size:12.5px">● Alterado</b><br><small class="muted">O padrão é ${esc(neuralOption(def).name)}.</small></span><button class="btn sm pri" data-act="popDefault">Definir como padrão</button></div>`}
      <input class="txt" data-g="popQuery" placeholder="Buscar indivíduo" value="${esc(S.popQuery || '')}">
      ${showArch ? '<div class="hint" style="color:var(--wa)">Arquivados: não aparecem na lista. Reative ou apague de vez (só os salvos).</div>' : ''}
      <div class="choices">${list.length ? list.map(row).join('') : `<div class="hint">${showArch ? 'Nenhum arquivado.' : 'Nada aqui.'}</div>`}</div>
      <button class="btn sm ghost" style="align-self:flex-start" data-act="popArchToggle">${showArch ? 'Voltar para a lista' : `Mostrar arquivados (${nArch})`}</button>
      ${CATALOG.bank_error ? `<div class="hint" style="color:var(--dg)">${esc(CATALOG.bank_error)}</div>` : ''}
      ${!showArch && !CATALOG.options.some(o => o.saved) ? `<div class="hint">Abra uma célula e clique em <b>${ic('save')} Salvar</b> para ela aparecer aqui.</div>` : ''}
    </div>` : ''}</div>`;
}
function tabSessao() {
  const ip = initPending().length;
  const neural = neuralOption(S.init.neural);
  const saved = CATALOG.options.filter(o => o.saved);
  const option = o => `<div class="choice ${S.init.neural === o.key ? 'on' : ''}" style="padding:0;align-items:stretch">
      <button class="choice" style="border:0;background:none;flex:1" data-act="neural" data-v="${esc(o.key)}" ${o.compatible ? '' : 'disabled'}><span class="rd"></span>${o.color ? `<span class="sw-c" style="background:${esc(o.color)};margin-top:1px"></span>` : ''}<span><b>${esc(o.name)}</b><small>${esc(o.description)}</small></span></button>
      <button class="btn icon ghost" style="height:auto;width:38px;border-radius:0 8px 8px 0" data-act="viewInd" data-v="${esc(o.key)}" title="Ver o indivíduo">${ic('eye')}</button></div>`;
  const body = `
    ${section('s-exec', 'Execução', `
      <div class="readouts">${ro('Tick', fmt(F?.tick), '', 'tick')}${ro('Células vivas', fmt(F?.population), '', 'cells')}${ro('Ticks/s', fmt(F?.tps), '', 'tps')}${ro('Publicação', fmt(F?.publish_hz) + ' Hz', '', 'pub')}${ro('Teto de cálculo (sem limitador)', fmt(F?.capacity_tps) + ' ticks/s', 'wide', 'cap')}</div>
      <div class="hint">Ticks/s é a velocidade real da sessão (1× ≈ 10 ticks/s). O teto é quanto o motor conseguiria sem o limitador de velocidade.</div>
      ${threadsControl()}
      <div class="hint">O desenho da arena (execução headless) liga e desliga no botão do cabeçalho, ao lado de Pausar.</div>
      ${toggle('keepAwake', 'Manter Windows ativo', 'Impede a suspensão enquanto a simulação calcula')}
    `)}
    ${S.mode === 'petri' ? '' : section('s-ciclos', 'Ciclos do mundo', ciclosBlock(), `<span data-pending="phys">${pendingPill(physPending())}</span>`)}
    ${S.mode === 'petri' ? '' : section('s-agenda', 'Agenda de regras', `<div class="hint">Regras que mudam sozinhas num tick marcado. Vale na run em curso e se repete ao reiniciar.</div>${agendaHtml(S.init.agenda, { agora: F?.tick ?? 0 })}`)}
    ${section('s-init', 'Condições iniciais', `
      <div class="hint">Estes valores só valem quando a sessão é reiniciada.</div>
      ${especiesBotao('especies', ESPECIES.sandbox)}
      <div class="field ${isDirty('init.seed') ? 'dirty' : ''}" data-row="init.seed"><div class="field-top"><label>Seed</label></div>
        <div class="row"><input class="txt mono" type="text" data-f="init.seed" value="${esc(S.init.seed)}"><button class="btn sm" data-act="newSeed">${ic('shuffle')}Nova</button></div></div>
      ${slider('init.cells', 'Células iniciais', 1, 3000, 1)}
      ${toggle('init.warmup', 'Pré-aquecimento', 'A run começa só com fito, em velocidade máxima; as células entram quando houver fito suficiente')}
      ${S.init.warmup !== false ? slider('init.warmup_phyto', 'Fitos para as células entrarem', 200, 20000, 100, 'fitos', '<span>no mapa padrão, 3000 fitos levam uns 6 mil ticks</span>') : ''}
      ${popBlock()}
      <div class="field ${isDirty('init.invasora') ? 'dirty' : ''}" data-row="init.invasora"><div class="field-top"><label>Misturar com outra fundadora</label></div>
        <select class="txt" data-f="init.invasora">${invasoraOpcoes(S.init.invasora, S.init.neural)}</select></div>
      ${S.init.invasora ? slider('init.invasora_fracao', 'Parte das células iniciais', 1, 50, 1, '%', '<span>a Demografia mostra quem toma o mundo</span>', 100, 0) : ''}
      ${toggle('init.amadeus', 'Modo Amadeus', 'Uma única célula central; descendentes ainda mutam')}
      <button class="btn ${ip ? 'warn' : ''} block" data-act="askRestart">${ic('restart')}Reiniciar com estas condições</button>
    `, `<span class="tag ${ip ? 'wa' : ''}">ao reiniciar</span>`)}
    ${section('s-persist', 'Runs salvas', runsBlock())}
    <div class="sec-b" style="padding-top:12px"><div class="hint">O preset global da simulação abre pelo chip no topo. Inserir células e fitoplâncton fica em <a href="#" data-act="goInsert" style="color:var(--ac)">Seres vivos</a>.</div></div>`;
  return head('Execução', `run #${String(F?.run_id ?? '').slice(-7)}`) + `<div class="side-body">${body}</div>`;
}

function pendingPill(list) { const n = list.length; return n ? `<span class="pill wa">${n} pendente${n > 1 ? 's' : ''}</span>` : ''; }
/* V8.1.0: peso pela energia guardada (espelha MovementWeight do motor). */
function moveFactors(e, E) {
  const rr = Math.sqrt(1 + 3 * Math.max(0, e) / 2000);
  if (!E.move_on) return { speed: 1 / Math.sqrt(rr), cost: Math.pow(rr, 0.485427) };
  const m = 1 + Math.max(0, e) / Math.max(1, E.move_ref);
  return { speed: Math.pow(m, -E.move_speed), cost: Math.pow(m, E.move_cost) };
}
function pesoBlock() {
  // V13.0.0: os controles ficam nos grupos (presets.js); aqui o texto e o gráfico.
  return `<div class="hint">O peso vem da <b>energia guardada</b>: peso = 1 + energia ÷ energia de referência. A velocidade máxima cai e o custo do nado sobe com o peso. O basal continua pelo raio.</div>
    <canvas id="moveChart" style="width:100%;height:230px;display:block;margin-top:6px;border:1px solid rgba(127,127,127,.25);border-radius:8px"></canvas>
    <div class="hint" style="margin-top:6px"><span style="color:#5fd3a0">━</span> velocidade máx. (% de 8) · <span style="color:#f08a5d">━</span> custo do nado (× de uma célula vazia) · tracejado = regra antiga · pontos = células vivas · mostra os valores dos campos antes de aplicar</div>
    <div id="moveTable"></div>`;
}
function drawMoveChart() {
  const cv = document.getElementById('moveChart'); if (!cv || !S.env) return;
  const dpr = devicePixelRatio || 1, w = cv.clientWidth, h = cv.clientHeight; if (!w) return;
  if (cv.width !== Math.round(w * dpr)) { cv.width = Math.round(w * dpr); cv.height = Math.round(h * dpr); }
  const ctx = cv.getContext('2d'); ctx.setTransform(dpr, 0, 0, dpr, 0, 0); ctx.clearRect(0, 0, w, h);
  const E = S.env, emax = Math.max(1000, E.limit || 20000), old = { ...E, move_on: false };
  const L = 34, R = 38, T = 12, B = 24, pw = w - L - R, ph = h - T - B;
  let cmax = 2; for (let i = 0; i <= 60; i++) { const e = emax * i / 60; cmax = Math.max(cmax, moveFactors(e, E).cost, moveFactors(e, old).cost); }
  cmax = Math.ceil(cmax);
  const X = e => L + pw * e / emax, Ys = v => T + ph * (1 - v), Yc = v => T + ph * (1 - v / cmax);
  const txt = getComputedStyle(document.body).color || '#999';
  ctx.font = '10px system-ui'; ctx.fillStyle = txt; ctx.strokeStyle = txt; ctx.lineWidth = .5;
  for (let k = 0; k <= 4; k++) { const y = T + ph * k / 4; ctx.globalAlpha = .15; ctx.beginPath(); ctx.moveTo(L, y); ctx.lineTo(L + pw, y); ctx.stroke(); ctx.globalAlpha = .6;
    ctx.textAlign = 'right'; ctx.fillText(`${100 - 25 * k}%`, L - 4, y + 3); ctx.textAlign = 'left'; ctx.fillText(`${(cmax * (1 - k / 4)).toFixed(cmax < 5 ? 1 : 0)}×`, L + pw + 4, y + 3); }
  ctx.textAlign = 'center'; for (let k = 0; k <= 4; k++) { const e = emax * k / 4; ctx.fillText(e >= 1000 ? (e / 1000).toFixed(e % 1000 ? 1 : 0) + ' mil' : String(e | 0), X(e), h - 8); }
  ctx.globalAlpha = 1;
  const curve = (Ef, key, Y, color, dash) => { ctx.strokeStyle = color; ctx.lineWidth = dash ? 1.2 : 2; ctx.setLineDash(dash ? [4, 4] : []); ctx.beginPath();
    for (let i = 0; i <= 120; i++) { const e = emax * i / 120, v = moveFactors(e, Ef)[key]; i ? ctx.lineTo(X(e), Y(v)) : ctx.moveTo(X(e), Y(v)); } ctx.stroke(); ctx.setLineDash([]); };
  if (E.move_on) { curve(old, 'speed', Ys, 'rgba(95,211,160,.55)', true); curve(old, 'cost', Yc, 'rgba(240,138,93,.55)', true); }
  curve(E, 'speed', Ys, '#5fd3a0', false); curve(E, 'cost', Yc, '#f08a5d', false);
  if (F?.energies) { ctx.fillStyle = 'rgba(95,211,160,.8)'; const n = F.energies.length, stepN = Math.max(1, Math.floor(n / 1500));
    for (let i = 0; i < n; i += stepN) { const e = F.energies[i]; if (e > emax) continue; ctx.beginPath(); ctx.arc(X(e), Ys(moveFactors(e, E).speed), 2, 0, 6.283); ctx.fill(); } }
  const pts = [Math.round(E.min_repro || 800), 5000, emax].filter((v, i, a) => a.indexOf(v) === i);
  const row = e => { const n = moveFactors(e, E), o = moveFactors(e, old); return `<tr><td class="mono">${fmt(e)}</td><td class="mono">${(8 * n.speed).toFixed(2)} <small>(${(n.speed * 100).toFixed(0)}%)</small></td><td class="mono">${(8 * o.speed).toFixed(2)}</td><td class="mono">${(0.2 * n.cost).toFixed(3)} <small>(${n.cost.toFixed(1)}×)</small></td><td class="mono">${(0.2 * o.cost).toFixed(3)}</td></tr>`; };
  const tb = document.getElementById('moveTable');
  const html = `<table style="width:100%;font-size:11px;margin-top:8px;border-collapse:collapse"><tr style="opacity:.6;text-align:left"><th>Energia</th><th>Vel. máx.</th><th>antiga</th><th>Nado/tick</th><th>antigo</th></tr>${pts.map(row).join('')}</table>`;
  if (tb && tb.innerHTML !== html) tb.innerHTML = html;
}
/* V11.0.2: abas em cards. As seções viram cards; clicar abre a seção; voltar (ou o botão voltar do mouse) sobe um nível. */
const CARD = { on: false, sel: null, found: [], body: null, skip: new Set(), pass: new Set() };
const CARD_INFO = {
  'b-rep': ['Reprodução', 'quando divide e quanto custa', 'cells'], 'b-dec': ['Decisões caras', 'mente, queimar, fagocitar, doar, sinais', 'bolt'], 'b-corpo': ['Corpo: tamanho e peso', 'energia guardada pesa no nado (com gráfico)', 'pulse'], 'b-gen': ['Genoma e mutação', 'genes mutadores', 'bio'],
  'b-fito': ['Fitoplâncton', 'nascimento, vida, crescimento, vermelho', 'bio'], 'b-memb': ['Membrana da colônia', 'formação, defesa, manutenção, mecânica', 'colony'], 'b-bio': ['Biomassa', 'origem, degradação, gravidade, consumo', 'colony'],
  'a-corr': ['Corrente', 'modelo e intensidade', 'env'], 'a-sol': ['Sol', 'malha de luz, valores e preset', 'sun'], 'a-dens': ['Interações', 'anti-cramming', 'cells'], 'm-tools': ['Construção', 'paredes e preset de construção', 'map'],
};
function cardTab(tab, title, sub, extraHead, render, groups, homeExtra) {
  S.sub = S.sub || {};
  CARD.on = true; CARD.sel = S.sub[tab] || null; CARD.found = []; CARD.body = null;
  try { render(); } finally { CARD.on = false; }
  const found = Object.fromEntries(CARD.found.map(c => [c.key, c]));
  if (CARD.sel && CARD.body != null) {
    const info = CARD_INFO[CARD.sel] || [found[CARD.sel]?.title || ''];
    return `<div class="side-head"><button class="btn sm ghost" data-act="subBack">${ic('left')}${title}</button><h2>${info[0]}</h2>${extraHead || ''}</div><div class="side-body"><div class="sec-b" style="padding-top:12px">${CARD.body}</div></div>`;
  }
  const card = k => { const c = found[k]; if (!c) return ''; const info = CARD_INFO[k] || [c.title, '', 'chev']; const dirty = c.dirty || (k === 'm-tools' || k === 'a-sol') && !!F?.map_dirty;
    const lt = Object.keys(LIB_LUGAR).find(t => LIB_LUGAR[t][1] === k), cur = lt && STORE.data ? `<span class="cur">${esc(LIB.cur[lt] || FAB)}${libDirty(lt) ? ' · alterado' : ''}</span>` : '';
    return `<button class="choice cardnav" data-act="subOpen" data-v="${k}">${ic(info[2])}<span style="flex:1;min-width:0"><b>${info[0]}</b><small>${info[1]}</small>${cur}</span>${dirty ? '<span class="dirtydot" title="alteração não aplicada"></span>' : ''}${ic('right')}</button>`; };
  const home = groups.map(([g, keys, extra]) => `<div class="grp">${g}</div>${keys.map(card).join('')}${extra ? extra() : ''}`).join('');
  return head(title, sub, extraHead) + `<div class="side-body"><div class="sec-b" style="padding-top:8px">${home}${homeExtra ? homeExtra() : ''}</div></div>`;
}
function tabMundo() {
  CARD.skip = new Set(['p-sun-presets', 'm-build-presets', 'm-presets']); CARD.pass = new Set();
  return cardTab('mundo', 'Mundo', 'física e mapa', `<span data-pending="phys">${pendingPill(physPending())}</span>${F?.map_dirty ? '<span class="pill wa">mapa não aplicado</span>' : ''}`,
    () => { tabAmbiente(); tabMapa(); },
    S.mode === 'petri' ? [['Física', ['a-sol', 'a-dens']]] : [['Física', ['a-corr', 'a-sol', 'a-dens']], ['Mapa', ['m-tools'], () => libBox('mundo')]]);
}
function worldPresets() {
  const st = STORE.data, presets = st?.map_presets || [];
  return `<div class="grp">Presets do mundo</div>
    <div class="hint">Preset local: junta construção, sol, corrente e interações. Não é o preset global (esse fica em Execução).</div>
    <div class="row"><input class="txt" placeholder="Nome do preset do mundo" data-g="mapName" value="${esc(S.mapName || '')}" style="flex:1;height:28px"><button class="btn sm pri" data-act="worldPresetSave">${ic('save')}Salvar</button></div>
    ${presets.length ? `<div class="list">${presets.map(p => `<div class="li"><div class="meta"><b>${esc(p.name)}</b><small>${new Date(p.modified * 1000).toLocaleString('pt-BR')}</small></div><button class="btn sm" data-act="worldPresetLoad" data-v="${esc(p.file)}" data-name="${esc(p.name)}">Carregar</button><button class="btn sm ${S.delArm === p.file ? 'danger' : 'ghost'}" data-act="mapPresetDelete" data-v="${esc(p.file)}">${S.delArm === p.file ? 'Confirmar' : ic('x')}</button></div>`).join('')}</div>` : '<div class="hint">Nenhum preset do mundo salvo.</div>'}`;
}
function tabBiologiaCards() {
  CARD.skip = new Set(); CARD.pass = new Set();
  return cardTab('biologia', 'Biologia', 'células e fitoplâncton', `<span data-pending="bio">${pendingPill(bioPending())}</span>`, () => { tabBiologia(); },
    [['Células', ['b-rep', 'b-dec', 'b-corpo', 'b-gen'], () => libBox('celulas')], ['Fitoplâncton e biomassa', ['b-fito', 'b-memb', 'b-bio'], () => libBox('fito_biomassa')]]);
}
function tabBiologia() {
  // V13.0.0: uma seção por preset local; os campos em grupos recolhíveis (presets.js).
  const body = `
    ${section('b-rep', 'Reprodução', `${libBar('reproducao')}${bioGroups('b-rep')}`)}
    ${section('b-dec', 'Decisões caras', `${libBar('decisoes')}${bioGroups('b-dec')}
      <div class="hint">Desde a V9.1 não existe mais limiar fixo: cada neurônio tem viés, inclinação e limiar no genoma. Abaixo do limiar, o motor não age nem cobra.</div>`)}
    ${section('b-corpo', 'Corpo: tamanho e peso', `${libBar('corpo')}${pesoBlock()}${bioGroups('b-corpo')}`)}
    ${section('b-gen', 'Genoma e mutação', `${libBar('genoma')}${bioGroups('b-gen')}
      <div class="hint">Os genes mutadores continuam no genoma e passam para os filhos, mas ficam sem efeito enquanto isto estiver desligado.</div>`)}
    ${section('b-fito', 'Fitoplâncton', `${libBar('fito')}
      <div class="readouts">${ro('No mapa', fmt(F?.food_count), '', 'food')}${ro('Vermelhos', fmt(F?.red_count ?? 0), '', 'red')}${ro('Vida sob sol', fmt(Math.round(S.env.lifetime * 1.5)) + ' ticks', '', 'lifeSun')}</div>
      ${bioGroups('b-fito')}
      <div class="hint">Cor do fito: verde = estoque (faz filhos), marrom = membrana, amarelo = coesão, vermelho = Doomsday Protocol (digere a biomassa presa e repassa).</div>`)}
    ${section('b-memb', 'Membrana da colônia', `${libBar('membrana')}${bioGroups('b-memb')}
      <div class="hint">Coesão (amarelo) deixa as ligações mais fortes e a borda mais rígida; membrana (marrom) engrossa a membrana da colônia toda.</div>`)}
    ${section('b-bio', 'Biomassa', `${libBar('biomassa')}
      <div class="readouts">${ro('Bolotas', fmt(F?.biomass ? F.biomass.length / 3 : 0), '', 'bioCount')}</div>
      ${bioGroups('b-bio')}
      <div class="hint">Biomassa: marrom. A que nasce de um fito dentro de uma colônia fica presa nela (contorno mais escuro) e só fica solta quando a colônia acaba.</div>`)}`;
  return head('Biologia', 'Células e fitoplâncton · valem ao aplicar', `<span data-pending="bio">${pendingPill(bioPending())}</span>`) + `<div class="side-body">${body}</div>`;
}

function meanLight() { if (!MAP) return 0; let sum = 0, n = 0; for (let i = 0; i < MAP.sun.length; i++) { if (MAP.walls[i]) continue; sum += lightOf(MAP.sun[i]); n++; } return n ? sum / n : 0; }
function tabAmbiente() {
  const dirty = !!F?.map_dirty;
  const body = `
    ${section('a-corr', 'Física do mapa · Corrente', `
      ${libBar('corrente')}
      ${toggle('env.flow_on', 'Corrente ligada')}
      ${slider('env.flow_intensity', 'Intensidade', 0, 100, 1, '%', '', 100, 0)}
      <div class="field"><div class="field-top"><label>Modelo</label></div>${segF('env.flow_preset', ['Clássico', 'Oásis', 'Esquerda', 'Redemoinho', 'Circular'])}</div>
      <div class="hint">Clássico: recirculante com giros locais. Esquerda: vento contínuo. Oásis: giro em torno do oásis. Redemoinho: espiral que abre do centro e vira anel na borda. Circular: anéis girando em torno do centro. Vetores: aba Camadas.</div>
    `)}
    ${section('a-sol', 'Sol', `
      ${libBar('sol')}
      <div class="grp">Luz</div>
      ${slider('env.sun_intensity', 'Intensidade do sol', 0, 100, 1, '%', '<span>escala toda a luz pintada</span>', 100, 0)}
      ${slider('env.sun_basal', 'Luz basal', 0, 10, 0.1, '%', '<span>luz no mapa inteiro, até na sombra</span>', 100, 1)}
      ${slider('env.sun_threshold', 'Luz mínima para reproduzir', 0, 100, 1, '%', '<span>abaixo disso o fitoplâncton não se multiplica</span>', 100, 0)}
      ${S.mode === 'petri' ? petriSunExtra() : `
      <div class="grp">Desenho da luz</div>
      <div class="readouts">${ro('Luz média do mapa', fmt(meanLight() * 100, 1) + '%')}${ro('Mais escuro', fmt(lightOf(0) * 100, 1) + '%')}</div>
      <div class="field-top" style="margin-top:8px"><label>Pincel de luz</label></div>
      <div class="seg">${[['sun', 'Pintar luz', 'sun'], ['shade', 'Sombra', 'eraser']].map(([id, l, i]) => `<button class="${S.mapTool === id ? 'on' : ''}" data-act="tool" data-v="${S.mapTool === id ? 'none' : id}" style="display:flex;align-items:center;justify-content:center;gap:5px">${ic(i)}${l}</button>`).join('')}</div>
      <div class="field"><div class="field-top"><label>Raio</label><span class="unit mono" style="margin-left:auto">${fmt(SUNB.radius)} u</span></div><input type="range" data-g="sunRadius" min="80" max="3000" step="20" value="${SUNB.radius}"></div>
      <div class="field"><div class="field-top"><label>Intensidade máxima</label><span class="unit mono" style="margin-left:auto">${fmt(SUNB.peak * 100)}%</span></div><input type="range" data-g="sunPeak" min="0" max="100" step="1" value="${Math.round(SUNB.peak * 100)}"></div>
      <div class="field"><div class="field-top"><label>Força</label><span class="unit mono" style="margin-left:auto">${fmt(SUNB.hardness * 100)}%</span></div><input type="range" data-g="sunHard" min="0" max="100" step="1" value="${Math.round(SUNB.hardness * 100)}"></div>
      <div class="hint">Força 100%: pinta a intensidade máxima até a borda do pincel. Força 0%: só o pico no centro, caindo a zero na borda. Pode pintar quantas regiões quiser; passar de novo não estoura a intensidade.</div>
      <div class="row"><button class="btn sm" data-act="mapUndo">${ic('undo')}Desfazer</button><button class="btn sm" data-act="mapClearSun">Limpar sol</button><div class="grow"></div>${toggle('sun', 'Ver intensidade', '', true)}</div>
      <div class="row"><button class="btn ${dirty ? 'warn' : ''}" style="flex:1" data-act="mapApply" ${dirty ? '' : 'disabled'}>Aplicar mapa${dirty ? ' *' : ''}</button><button class="btn ghost" data-act="mapRevert" ${dirty ? '' : 'disabled'}>Descartar</button></div>
      `}
      ${sunModeBlock()}
      ${sunModifiersBlock()}
    `)}
    ${section('p-sun-presets', 'Presets de sol', presetList('sun'))}
    ${section('a-dens', 'Interações', `
      ${libBar('interacoes')}
      ${toggle('env.ac_on', 'Anti-cramming', 'Separa células sobrepostas')}
      ${slider('env.ac_force', 'Força', 0, 1, 0.05)}
      ${slider('env.ac_distance', 'Espaço mínimo', 1, +(INFO.max_exclusion / INFO.min_exclusion).toFixed(2), 0.05, '× contato', '', 1 / INFO.min_exclusion, 2)}
      <div class="li"><div class="meta"><b class="mono" data-live="conflicts">${fmt(F?.crowding_pairs)} pares em conflito</b><small>abaixo do espaço mínimo</small></div><button class="btn sm" data-act="layerOn" data-v="conflicts">${ic('eye')}Ver na arena</button></div>
    `)}`;
  return head('Física', 'Corrente, sol e interações · valem ao aplicar', `<span data-pending="phys">${pendingPill(physPending())}</span>`) + `<div class="side-body">${body}</div>`;
}

function tabMapa() {
  const tools = [['none', 'Selecionar', 'cursor'], ['wall', 'Parede', 'wall'], ['eraser', 'Borracha', 'eraser']];
  const dirty = !!F?.map_dirty;
  const st = STORE.data;
  const presets = st?.map_presets || [];
  const body = `
    ${section('m-tools', 'Construção', `
      ${libBar('construcao')}
      <div class="seg">${tools.map(([id, l, i]) => `<button class="${S.mapTool === id ? 'on' : ''}" data-act="tool" data-v="${id}" style="display:flex;align-items:center;justify-content:center;gap:5px">${ic(i)}${l}</button>`).join('')}</div>
      <div class="field"><div class="field-top"><label>Raio do pincel</label><span class="unit">pixels do mapa</span><input class="num" type="number" data-g="brush" min="0" max="12" value="${S.brush}"></div><input type="range" data-g="brush" min="0" max="12" step="1" value="${S.brush}"></div>
      <div class="hint">Parede e Borracha: arraste na arena para pintar. Nada entra no mundo antes de aplicar o mapa. O sol fica no card Sol.</div>
      <div class="row"><button class="btn sm" data-act="mapUndo">${ic('undo')}Desfazer</button></div>
      <div class="row"><button class="btn ${dirty ? 'warn' : ''}" style="flex:1" data-act="mapApply" ${dirty ? '' : 'disabled'}>Aplicar mapa${dirty ? ' *' : ''}</button><button class="btn ghost" data-act="mapRevert" ${dirty ? '' : 'disabled'}>Descartar</button></div>
    `)}
    ${section('m-build-presets', 'Presets de construção', presetList('build'))}
    ${section('m-presets', 'Presets de mapa', `
      <div class="hint">Guarda paredes, sol e corrente do mundo como está aplicado agora. Carregar aplica tudo de uma vez.</div>
      ${(st?.build_presets?.length && st?.sun_presets?.length) ? `<div class="hint">Ou monte um mapa juntando uma construção e um sol (a corrente é a atual):</div>
      <div class="row"><select class="txt" data-g="mixBuild" style="flex:1;height:28px">${st.build_presets.map(p => `<option value="${esc(p.file)}" ${S.mixBuild === p.file ? 'selected' : ''}>${esc(p.name)}</option>`).join('')}</select><select class="txt" data-g="mixSun" style="flex:1;height:28px">${st.sun_presets.map(p => `<option value="${esc(p.file)}" ${S.mixSun === p.file ? 'selected' : ''}>${esc(p.name)}</option>`).join('')}</select></div>
      <div class="row"><button class="btn sm" style="flex:1" data-act="mapCompose">Aplicar combinação</button></div>` : ''}
      <div class="row"><input class="txt" placeholder="Nome do mapa" data-g="mapName" value="${esc(S.mapName || '')}" style="flex:1;height:28px"><button class="btn sm pri" data-act="mapPresetSave">${ic('save')}Salvar</button></div>
      ${presets.length ? `<div class="list">${presets.map(p => `<div class="li"><div class="meta"><b>${esc(p.name)}</b><small>${new Date(p.modified * 1000).toLocaleString('pt-BR')}</small></div><button class="btn sm" data-act="mapPresetLoad" data-v="${esc(p.file)}">Carregar</button><button class="btn sm ${S.delArm === p.file ? 'danger' : 'ghost'}" data-act="mapPresetDelete" data-v="${esc(p.file)}">${S.delArm === p.file ? 'Confirmar' : ic('x')}</button></div>`).join('')}</div>` : '<div class="hint">Nenhum mapa salvo ainda.</div>'}
      ${st ? `<div class="hint">Pasta: <span class="mono">${esc(st.maps_folder)}</span>. Para importar ou exportar, copie arquivos <b>.ngumapa</b> para dentro ou para fora dela.</div>` : ''}
    `)}`;
  return head('Mapa', S.mapTool === 'none' ? 'Construção e presets' : 'Editando · arraste na arena', dirty ? '<span class="pill wa">não aplicado</span>' : '') + `<div class="side-body">${body}</div>`;
}

/* V11.0.2: preset de Sol ou de Construção numa faixa só: lista, Carregar, Apagar e salvar com nome. */
function presetRow(kind) {
  const st = STORE.data, list = (kind === 'sun' ? st?.sun_presets : st?.build_presets) || [];
  const g = kind === 'sun' ? 'sunPresetName' : 'buildPresetName', pre = kind === 'sun' ? 'sunPreset' : 'buildPreset', pk = kind === 'sun' ? 'sunPick' : 'buildPick';
  const sel = list.some(p => p.file === S[pk]) ? S[pk] : list[0]?.file || '';
  return `<div class="row" style="gap:6px;flex-wrap:wrap"><select class="txt" data-g="${pk}" style="flex:1;min-width:120px;height:28px">${list.length ? list.map(p => `<option value="${esc(p.file)}" ${p.file === sel ? 'selected' : ''}>${esc(p.name)}</option>`).join('') : '<option value="">nenhum preset salvo</option>'}</select>
    <button class="btn sm" data-act="${pre}Load" data-v="${esc(sel)}" ${sel ? '' : 'disabled'}>Carregar</button><button class="btn sm ${S.delArm === sel ? 'danger' : 'ghost'}" data-act="${pre}Delete" data-v="${esc(sel)}" ${sel ? '' : 'disabled'}>${S.delArm === sel ? 'Confirmar' : ic('x')}</button></div>
    <div class="row" style="gap:6px"><input class="txt" placeholder="Salvar como…" data-g="${g}" value="${esc(S[g] || '')}" style="flex:1;height:28px"><button class="btn sm" data-act="${pre}Save">${ic('save')}Salvar</button></div>
    <div class="hint">${kind === 'sun' ? 'O preset de sol guarda a malha pintada e os controles de intensidade, basal e limiar.' : 'Guarda só as paredes aplicadas.'} Carregar aplica na hora.</div>`;
}
/* Lista de presets de Sol ou de Construção (V5.1.1). kind: 'sun' | 'build' */
function presetList(kind) {
  const st = STORE.data;
  const list = (kind === 'sun' ? st?.sun_presets : st?.build_presets) || [];
  const g = kind === 'sun' ? 'sunPresetName' : 'buildPresetName';
  const pre = kind === 'sun' ? 'sunPreset' : 'buildPreset';
  const what = kind === 'sun' ? 'a malha de luz aplicada e os controles de intensidade, basal e limiar' : 'só as paredes aplicadas';
  return `<div class="hint">Salva ${what}. Carregar aplica na hora e descarta edições não aplicadas.</div>
    <div class="row"><input class="txt" placeholder="Nome do preset" data-g="${g}" value="${esc(S[g] || '')}" style="flex:1;height:28px"><button class="btn sm pri" data-act="${pre}Save">${ic('save')}Salvar</button></div>
    ${list.length ? `<div class="list">${list.map(p => `<div class="li"><div class="meta"><b>${esc(p.name)}</b></div><button class="btn sm" data-act="${pre}Load" data-v="${esc(p.file)}">Carregar</button><button class="btn sm ${S.delArm === p.file ? 'danger' : 'ghost'}" data-act="${pre}Delete" data-v="${esc(p.file)}">${S.delArm === p.file ? 'Confirmar' : ic('x')}</button></div>`).join('')}</div>` : '<div class="hint">Nenhum preset ainda.</div>'}`;
}

/* ------------------------------ Runs salvas e presets (V5.0.3) ------------------------------ */
const STORE = { data: null };
async function refreshStorage() {
  try { STORE.data = await invoke('storage'); } catch { return; }
  libOnStorage(); renderTop();
  // V9.4.0: Biologia e Pressão também têm presets (antes não redesenhavam).
  if (['mundo', 'sessao', 'biologia', 'pressao'].includes(S.tab)) renderPanel();
  if (S.drawer === 'runs') renderLayer();
}
function runsBlock() {
  const st = STORE.data, runs = st?.runs || [];
  return `<div class="hint">Salva o mundo inteiro (células, fitoplâncton, mapa), as configurações e a telemetria. Carregar continua a run de onde parou.</div>
    <div class="row"><input class="txt" placeholder="Nome da run" data-g="runName" value="${esc(S.runName || '')}" style="flex:1;height:28px"><button class="btn sm pri" data-act="runSave">${ic('save')}Salvar run</button></div>
    ${runs.length ? `<div class="list">${runs.map(f => `<div class="li"><div class="meta"><b>${esc(f.name)}</b><small>${new Date(f.modified * 1000).toLocaleString('pt-BR')} · ${fmt(f.bytes / 1048576, 1)} MB</small></div><button class="btn sm" data-act="runLoad" data-v="${esc(f.file)}">Carregar</button></div>`).join('')}</div>` : '<div class="hint">Nenhuma run salva ainda.</div>'}
    ${st ? `<div class="hint">Pasta: <span class="mono">${esc(st.runs_folder)}</span></div>` : ''}`;
}

// V9.5.0: painel da colônia (C1) e idade (C2).
// Colônia (2+ fitos) com um fito a até 32 u do ponto, ou null.
function colonyAt(wx, wy) {
  if (!F?.food_colony?.length) return null;
  let best = -1, bd = 32 * 32; const fd = F.food;
  for (let i = 0, n = F.food_colony.length; i < n; i++) { const dx = fd[i * 2] - wx, dy = fd[i * 2 + 1] - wy, q = dx * dx + dy * dy; if (q < bd) { bd = q; best = i; } }
  if (best < 0) return null;
  const id = F.food_colony[best]; let n = 0; for (const c of F.food_colony) if (c === id) n++;
  return n >= 2 ? { id, n } : null;
}
function sendColonyPanel() { send({ type: 'colony_panel', open: isCol() && !S.collapsed, id: S.colonySel ?? null }); sendPhytoPanel(); }
// V9.5.1: ordena por qualquer coluna (clique no cabeçalho; clicar de novo inverte).
function colonyOrder() {
  const list = (F?.colonies || []).slice(), k = S.colSort || 'size', dir = S.colDesc === false ? 1 : -1;
  const key = { id: c => c.id, size: c => c.size, age: c => c.age ?? -1, reserve: c => c.reserve, reds: c => c.reds }[k] || (c => c.size);
  list.sort((a, b) => (key(a) - key(b)) * dir || a.id - b.id);
  return list;
}
function openColony(id) {
  S.colonySel = id; S.colHist = { id, pts: [], last: -1 }; S.colGone = false;
  // Centraliza pela posição dos fitos (a lista só vem com a aba aberta).
  let sx = 0, sy = 0, n = 0; const fc = F?.food_colony || [];
  for (let i = 0; i < fc.length; i++) if (fc[i] === id) { sx += F.food[i * 2]; sy += F.food[i * 2 + 1]; n++; }
  if (n) { cam.cx = sx / n; cam.cy = sy / n; }
  if (!isCol() || S.collapsed) { S.tab = 'seres'; S.sub = S.sub || {}; S.sub.seres = 'fito'; S.fitoView = 'col'; S.collapsed = false; renderRail(); }
  sendColonyPanel(); renderPanel(); renderStage();
}
const ageText = a => a == null ? 'antes da abertura' : fmt(a) + ' ticks';
function colonyBody() {
  const c = F?.colony;
  if (S.colonySel != null) {
    if (!c) return `<div class="empty">${S.colGone ? `A colônia #${S.colonySel} não existe mais (morreu, foi comida ou se juntou a outra).` : 'Carregando…'}<br><br><button class="btn" data-act="colList">Ver a lista</button></div>`;
    const h = S.colHist; const pts = h && h.id === c.id ? h.pts : [];
    const max = Math.max(1, ...pts), spark = pts.length > 1 ? `<svg viewBox="0 0 300 46" width="100%" height="46" style="display:block"><polyline fill="none" stroke="#57c785" stroke-width="2" points="${pts.map((v, i) => `${(i / (pts.length - 1) * 300).toFixed(1)},${(44 - v / max * 40).toFixed(1)}`).join(' ')}"/></svg>` : '<div class="hint">o gráfico começa a encher agora</div>';
    const g = c.genes.map(v => fmt(v, 2));
    const row = (k, v, cls = '') => `<tr style="border-bottom:1px solid rgba(128,128,128,.12)"><td class="muted" style="padding:5px 8px 5px 0">${k}</td><td class="mono ${cls}" style="text-align:right;padding:5px 0 5px 8px">${v}</td></tr>`;
    return `
      <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;margin-bottom:8px">
        <div><b style="font-size:15px">Colônia #${c.id}</b><div class="muted" style="font-size:12px">idade ${ageText(c.age)}${c.parent ? ` · nasceu da divisão da #${c.parent}` : ''}</div></div>
        <span class="mono" style="font-size:11px;padding:2px 8px;border-radius:6px;background:${c.membrane ? 'rgba(87,199,133,.18)' : 'rgba(160,170,180,.15)'}">${c.membrane ? 'com membrana' : 'sem membrana'}</span>
      </div>
      <div style="display:flex;gap:6px;margin-bottom:10px">
        <button class="btn sm" data-act="colStep" data-v="-1" title="Colônia anterior da lista">◀ Anterior</button>
        <button class="btn sm" data-act="colStep" data-v="1" title="Próxima colônia da lista">Próxima ▶</button>
        <button class="btn sm ${S.colFollow ? 'pri' : ''}" data-act="colFollow">Seguir com a câmera</button>
        <button class="btn sm ghost" data-act="colList">Lista</button>
      </div>
      <div class="readouts">${ro('Fitos', `${fmt(c.size)} <small class="muted">${fmt(c.border)} borda · ${fmt(c.interior)} miolo</small>`)}${ro('Vermelhos', fmt(c.reds))}${ro('Reserva (biomassa presa)', fmt(c.reserve))}</div>
      <table style="width:100%;font-size:12.5px;border-collapse:collapse;margin-top:8px">
        ${row('Estoque dos fitos', `${fmt(c.stock)} · média ${fmt(c.stock / Math.max(1, c.size), 1)} / ${fmt(c.stock_limit)}`)}
        ${row('Membrana (borda)', c.border ? `média ${fmt(c.membrane_mean, 1)} · mín ${fmt(c.membrane_min, 1)} · máx ${fmt(c.membrane_max, 1)}` : '—')}
        ${row('Energia guardada p/ membrana', fmt(c.membrane_reserve, 1))}
        ${row('Coesão acumulada', fmt(c.cohesion, 1))}
        ${row('Trechos queimando', fmt(c.burning), c.burning ? 'warn' : '')}
        ${row('Membrana rompida', `${fmt(c.open_segments)} trechos abertos agora · ${fmt(c.breaches)} rompimentos desde a abertura`, c.open_segments ? 'warn' : '')}
        ${row('Células dentro', fmt(c.cells_inside))}
        ${row('Tamanho', `≈ ${fmt(c.radius * 2)} u · centro (${fmt(c.x)}, ${fmt(c.y)})`)}
        ${row('Genes médios', `estoque ${g[0]} · membrana ${g[1]} · coesão ${g[2]} · vida ${g[3]}`)}
      </table>
      <div class="muted" style="font-size:12px;margin-top:10px">fitos ao longo do tempo (desde que você abriu a colônia)</div>
      ${spark}`;
  }
  const list = colonyOrder();
  if (!list.length) return `<div class="empty">Nenhuma colônia com 2 fitos ou mais.</div>`;
  const k = S.colSort || 'size', arrow = S.colDesc === false ? ' ▲' : ' ▼';
  const th = (key, label, right = true) => `<th data-act="colSort" data-v="${key}" title="Ordenar (clique de novo para inverter)" style="cursor:pointer;font-weight:500;padding:6px 8px;text-align:${right ? 'right' : 'left'};${k === key ? 'color:var(--tx)' : ''}">${label}${k === key ? arrow : ''}</th>`;
  return `<table class="coltable" style="width:100%;font-size:12.5px;border-collapse:collapse">
      <tr class="muted" style="border-bottom:1px solid var(--s4)">${th('id', 'Colônia', false)}${th('size', 'Fitos')}${th('reds', 'Verm.')}${th('age', 'Idade')}${th('reserve', 'Reserva')}</tr>
      ${list.slice(0, 200).map(c => `<tr data-act="colOpen" data-v="${c.id}" style="cursor:pointer;border-bottom:1px solid rgba(128,128,128,.12)"><td style="padding:5px 8px">#${c.id}${c.membrane ? ' <span title="com membrana">◎</span>' : ''}</td><td class="mono" style="text-align:right;padding:5px 8px">${fmt(c.size)}</td><td class="mono" style="text-align:right;padding:5px 8px;${c.reds ? 'color:#e2504a' : ''}">${c.reds || '—'}</td><td class="mono" style="text-align:right;padding:5px 8px">${c.age == null ? '—' : fmt(c.age)}</td><td class="mono" style="text-align:right;padding:5px 8px">${fmt(c.reserve)}</td></tr>`).join('')}
    </table>
    <div class="hint" style="margin-top:10px">Clique no cabeçalho para ordenar (de novo inverte). Passe o mouse numa colônia na arena e clique para abrir. Idade "—" = nasceu antes de abrir este save. ◎ = com membrana.</div>`;
}
/* V11.0.3: Seres vivos (Célula e Colônia). Sempre há um ser observado, com halo na arena. */
function isCel() { return S.tab === 'seres' && (S.sub || {}).seres === 'cel'; }
function isCol() { return S.tab === 'seres' && (S.sub || {}).seres === 'fito' && S.fitoView === 'col'; }
// V13.3.0: Seres vivos › Fitoplâncton (o resto fica em seres.js).
function isFito() { return S.tab === 'seres' && (S.sub || {}).seres === 'fito'; }
function isFitoInd() { return isFito() && S.fitoView !== 'col'; }

/* Painel do fito no motor: aberto só com Fitoplâncton › Indivíduo na tela. */
function sendPhytoPanel(point) {
  const open = isFitoInd() && !S.collapsed;
  const msg = { type: 'phyto_panel', open };
  if (open && point) { msg.x = point[0]; msg.y = point[1]; }
  send(msg);
}

function colonyCenters() { const m = new Map(), fc = F?.food_colony || []; for (let i = 0; i < fc.length; i++) { const id = fc[i]; if (!id) continue; const c = m.get(id) || { x: 0, y: 0, n: 0 }; c.x += F.food[i * 2]; c.y += F.food[i * 2 + 1]; c.n++; m.set(id, c); } m.forEach(c => { c.x /= c.n; c.y /= c.n; }); return m; }
function nearestCell(x, y, skip) { let best = -1, bd = Infinity; if (!F) return null; for (let i = 0; i < F.ids.length; i++) { if (F.ids[i] === skip) continue; const d = (F.xs[i] - x) ** 2 + (F.ys[i] - y) ** 2; if (d < bd) { bd = d; best = i; } } return best >= 0 ? F.ids[best] : null; }
function ensureObservedCell() { if (!F || !F.ids.length) return; if (S.selected != null && cellIndex(S.selected) >= 0) return; const id = nearestCell(cam.cx, cam.cy); if (id != null) { S.selected = id; send({ type: 'select', id }); pendingDetailRender = true; } }
function tabSeres() {
  const sub = (S.sub || {}).seres;
  if (sub === 'col') { S.sub.seres = 'fito'; S.fitoView = 'col'; }
  if (sub === 'cel' || sub === 'fito' || sub === 'col') {
    const crumb = `<div class="crumbbar"><button class="btn sm ghost" data-act="subBack">${ic('left')}Seres vivos</button><span class="pill ac">${sub === 'cel' ? 'célula' : 'fitoplâncton'}</span></div>`;
    return crumb + (sub === 'cel' ? tabCelulas() : tabFitoplancton());
  }
  const nCol = S.colCount ?? '—';
  return head('Seres vivos', 'observar e inserir') + `<div class="side-body"><div class="sec-b" style="padding-top:12px">
    <button class="choice bigcard" data-act="seresOpen" data-v="cel"><span class="cdot" style="background:var(--ac)"></span><span><b>Célula</b><small>${fmt(F?.population)} vivas · acompanhar, genética e inserir</small></span></button>
    <button class="choice bigcard" data-act="seresOpen" data-v="fito"><span class="cdot" style="background:transparent;box-shadow:inset 0 0 0 3px var(--ok)"></span><span><b>Fitoplâncton</b><small>${fmt(F?.food_count)} fitos · ${nCol} colônias · indivíduo (observar e inserir) e colônia</small></span></button>
    <div class="hint">Dentro de Célula ou Fitoplâncton sempre tem um ser observado, com destaque na arena. Clicar na arena troca o observado; o botão voltar do mouse volta para cá.</div></div></div>`;
}
function tabColonia() {
  const sub = S.colonySel != null ? `colônia #${S.colonySel}` : `${fmt((F?.colonies || []).length)} colônias com 2+ fitos`;
  return head('Colônia', sub) + `<div class="side-body"><div id="colBody" style="padding:6px 16px 0">${colonyBody()}</div></div>`;
}

function tabCelulas() {
  const top = `<div class="subnav"><div class="seg">${[['ind', 'Acompanhar'], ['gen', 'Genética'], ['ins', 'Inserir célula']].map(([id, l]) => `<button class="${id === S.cellsView ? 'on' : ''}" data-act="celView" data-v="${id}">${l}</button>`).join('')}</div></div>`;
  if (S.cellsView === 'ins') return head('Inserir célula', 'cópias exatas, uma por clique na arena') + top + `<div class="side-body">${insertCellView()}</div>`;
  if (S.cellsView === 'gen') return head('Células', `${fmt(F?.population)} vivas · relatório a cada ~1,5 s`) + top + `<div class="side-body">${genetics()}</div>`;
  const d = F?.detail;
  if (!d) return head('Células', `${fmt(F?.population)} vivas`) + top + `<div class="empty">Clique numa célula na arena<br>ou use <span class="kbd">[</span> <span class="kbd">]</span> para navegar.</div>`;
  const g = S.cellGroups;
  const sec = (k, t, b) => `<div class="sec ${g[k] ? '' : 'closed'}"><button class="sec-h" data-act="cgroup" data-v="${k}"><span class="chev">${ic('chev')}</span>${t}</button><div class="sec-b">${b}</div></div>`;
  const r = d.radius / INFO.cell_radius;
  const body = `
    <div class="cellhead">
      <button class="btn icon" data-act="cellNav" data-v="-1" title="[">${ic('left')}</button>
      <div class="who"><span class="cdot" style="background:${d.color}"></span><div class="meta"><b>Célula #${d.id}</b><small>geração ${fmt(d.generation)} · cor ${d.color}</small></div></div>
      <button class="btn icon ${S.follow ? 'pri' : ''}" data-act="follow" title="Seguir na arena">${ic('target')}</button>
      <button class="btn icon" data-act="cellNav" data-v="1" title="]">${ic('right')}</button>
    </div>
    <div style="padding:10px 16px 0"><button class="btn block" data-act="askSave">${ic('save')}Salvar este indivíduo no banco</button></div>
    <div style="padding:10px 16px;border-bottom:1px solid var(--bd)"><div class="row"><span class="muted">${ic('search')}</span><input class="txt mono" placeholder="Buscar por id e Enter…" data-g="cellSearch" style="height:28px"></div></div>
    ${sec('resumo', 'Resumo', `
      <div class="field"><div class="field-top"><label>Energia</label><span class="mono" style="margin-left:auto" data-live="cE">${fmt(d.energy, 1)} / ${fmt(d.capacity)}</span></div><div class="bar"><i data-live="cEbar" style="width:${clamp(d.energy / d.capacity * 100, 0, 100)}%"></i></div></div>
      <div class="readouts">
        ${ro('Tempo viva / limite', `${fmt(d.age)} / ${fmt(d.max_age)}`, 'wide', 'cAge')}
        ${ro('Filhos produzidos', fmt(d.children), '', 'cKids')}${ro('Conexões / nós ativos', `${d.connections} / ${d.active_nodes}`, '', 'cConn')}
        ${ro('Mais parecida', d.similar_id != null ? `#${d.similar_id} · ${fmt(d.similar * 100, 1)}%` : 'sem outra célula', 'wide', 'cSim')}
      </div>`)}
    ${sec('familia', 'Família e herança', familyUI(d.family))}
    ${sec('corpo', 'Corpo', `<div class="readouts">${ro('Raio físico', fmt(d.radius, 1) + ' u', '', 'cRad')}${ro('Tamanho', fmt(r, 2) + ' R', '', 'cSize')}${ro('Velocidade máx.', fmt(8 / Math.sqrt(Math.max(r, 0.01)), 2) + ' u/tick', 'wide', 'cSpeed')}</div>`)}
    ${sec('sensores', 'Sensores', `<div class="readouts">${ro('Alcance visual', fmt(d.sensor_range) + ' u', '', 'cRange')}${ro('Custo do sensor', fmt(d.sensor_cost, 4) + '/tick', '', 'cCost')}${ro('Alcance químico', '500 u')}${ro('Idade máxima (alelo)', fmt(d.max_age) + ' ticks')}</div><button class="btn sm" data-act="layerOn" data-v="cones">${ic('eye')}Mostrar cones na arena</button>`)}
    ${sec('rede', `Rede neural ao vivo`, `<div class="hint">P1, P2 e P3 deste indivíduo: <b class="mono">${d.genome_map ? d.genome_map.channels.map((c, k) => `P${k + 1}=${chemName(c)}`).join(' · ') : '—'}</b></div><div id="nnBox">${neuralNet({ ...d, channels: d.genome_map?.channels })}</div><div class="legend"><span><i style="background:var(--ok)"></i>sinal positivo</span><span><i style="background:var(--dg)"></i>negativo</span><span><i style="background:var(--s4)"></i>nó fora de um caminho até motor (não funciona, não custa)</span><span><i style="background:none;border:1px dashed var(--mu2)"></i>sensor não lido (não calculado)</span><span><i style="background:none;border-top:1px dashed var(--mu2);border-radius:0;height:0;margin-top:5px"></i>ligação inerte (não chega a um motor)</span></div>`)}
    ${sec('genoma', 'Código genético', genomeDisclosure(d.genome, d.genome_map))}
  `;
  return head('Células', `${fmt(F?.population)} vivas`) + top + `<div class="side-body" style="padding-top:0">${body}</div>`;
}

// Rede neural: 27 sensores, 19 internos, 11 motores; fios e nós coloridos pelo sinal real.
function nnLayout() {
  const rowH = 13, w = 300, hgt = TOPO.external * rowH + 26, pos = [];
  const col = (from, to, x) => { const n = to - from, off = 18 + (hgt - 18 - n * rowH) / 2; for (let i = 0; i < n; i++) pos[from + i] = [x, off + i * rowH + rowH / 2]; };
  col(0, TOPO.external, 34); col(TOPO.internal_start, TOPO.motor_start, 150); col(TOPO.motor_start, TOPO.slot_count, 266);
  return { w, hgt, pos };
}
// P1/P2/P3 (sensores 12–20) e E1/E2/E3 (8º a 10º motores) trabalham com a substância escolhida pelo genoma.
/* V13.8.0: o canal 8 é o PC, o feromônio do canibal. */
const chemName = c => c === 8 ? 'PC' : `C${c}`;
const emitSlots = () => [TOPO.motor_start + 7, TOPO.motor_start + 8, TOPO.motor_start + 9];
function chemOf(i, channels) {
  if (!channels) return null;
  if (i >= 12 && i <= 20) return channels[Math.floor((i - 12) / 3)];
  const k = emitSlots().indexOf(i);
  return k >= 0 ? channels[k] : null;
}
const slotTitle = (i, channels) => { const c = chemOf(i, channels); return c == null ? SLOT_NAMES[i] : `${SLOT_NAMES[i]} (${chemName(c)})`; };
const sigColor = v => v > 0.05 ? 'var(--ok)' : v < -0.05 ? 'var(--dg)' : 'var(--mu)';
function neuralNet(d) {
  const { w, hgt, pos } = nnLayout();
  // Sensores lidos por alguma ligação efetiva. Os demais não influenciam o
  // cérebro e, desde a V3.0.4, nem são calculados pelo motor.
  const readSensors = new Set(d.wires.map(([a]) => a | 0).filter(a => a < TOPO.external));
  // Ligações que existem no genoma (registro ligado e válido) mas não
  // funcionam porque um dos nós está desligado.
  const inert = (d.genome_map?.records || []).filter(r => r.active && r.legal && !r.effective);
  const inertWires = inert.map(r => {
    const pa = pos[r.source], pb = pos[r.destination]; if (!pa || !pb) return '';
    const [x1, y1] = pa, [x2, y2] = pb;
    return `<path d="M${x1} ${y1} C${(x1 + x2) / 2} ${y1} ${(x1 + x2) / 2} ${y2} ${x2} ${y2}" stroke="var(--mu2)" stroke-opacity=".45" stroke-width="0.8" stroke-dasharray="3 3" fill="none" data-tip="${esc(`Registro #${r.index}: ${SLOT_NAMES[r.source]} → ${SLOT_NAMES[r.destination]} · existe no genoma, mas não funciona (nó desligado)`)}"></path>`;
  }).join('');
  const wires = d.wires.map(([a, b, wt, sig], i) => {
    const pa = pos[a | 0], pb = pos[b | 0]; if (!pa || !pb) return '';
    const [x1, y1] = pa, [x2, y2] = pb;
    return `<path data-w="${i}" d="M${x1} ${y1} C${(x1 + x2) / 2} ${y1} ${(x1 + x2) / 2} ${y2} ${x2} ${y2}" stroke="${wt >= 0 ? 'var(--ok)' : 'var(--dg)'}" stroke-opacity="${0.15 + Math.min(1, Math.abs(sig)) * 0.7}" stroke-width="${0.6 + Math.min(4, Math.abs(wt)) * 0.45}" fill="none"/>`;
  }).join('');
  const nodes = pos.map(([x, y], i) => {
    const inactive = !d.active[i]; const v = d.slots[i] || 0;
    const kind = i < TOPO.external ? 's' : i < TOPO.motor_start ? 'i' : 'm';
    const unread = kind === 's' && !readSensors.has(i);
    const anchor = kind === 's' ? 'end' : kind === 'm' ? 'start' : 'middle'; const tx = kind === 's' ? x - 8 : kind === 'm' ? x + 8 : x;
    const ch = chemOf(i, d.channels), label = [12, 15, 18, ...emitSlots()].includes(i) && ch != null ? `${SLOT_NAMES[i]}·${chemName(ch)}` : SLOT_NAMES[i];
    const chemNote = ch != null ? ` · trabalha com a substância C${ch}` : '';
    // Tooltip próprio, instantâneo, num círculo invisível maior que o nó:
    // nome sempre; "inativo" só quando o nó está desligado.
    const tip = `${slotTitle(i, d.channels)} · ${slotDesc(i)}${chemNote}${inactive && kind !== 's' ? ' · inativo' : ''}${unread ? ' · nenhuma ligação lê este sensor: não é calculado' : ''}`;
    const hit = `<circle class="nn-hit" cx="${x}" cy="${y}" r="7" fill="transparent" data-tip="${esc(tip)}" data-tipslot="${i}" data-tiplive="${unread || (inactive && kind !== 's') ? 0 : 1}"/>`;
    if (unread) return `<g style="opacity:.55"><circle data-nn="${i}" data-unread="1" cx="${x}" cy="${y}" r="3" fill="none" stroke="var(--mu2)" stroke-width="1" stroke-dasharray="1.5 1.5"/><text x="${tx}" y="${y + 3}" text-anchor="${anchor}" style="fill:var(--mu2)">${label}</text>${hit}</g>`;
    return `<g><circle data-nn="${i}" cx="${x}" cy="${y}" r="${inactive ? 3 : 3 + Math.min(1, Math.abs(v)) * 2}" fill="${inactive ? 'var(--s4)' : sigColor(v)}" stroke="var(--s1)" stroke-width="1"/>${kind !== 'i' ? `<text x="${tx}" y="${y + 3}" text-anchor="${anchor}">${label}</text>` : ''}${hit}</g>`;
  }).join('');
  return `<svg class="nn" viewBox="0 0 ${w} ${hgt}" style="max-height:420px;width:100%">
    <text x="34" y="9" text-anchor="middle" style="fill:var(--mu2)">sensores</text><text x="150" y="9" text-anchor="middle" style="fill:var(--mu2)">internos</text><text x="266" y="9" text-anchor="middle" style="fill:var(--mu2)">motores</text>
    ${inertWires}${wires}${nodes}</svg>`;
}
const SECTION_COLORS = { fiacao: 'var(--ac)', canais: '#b48cf0', alcance: 'var(--ok)', atividade: 'var(--wa)', reserva: 'var(--mu2)', mutadores: '#e0628a', neuronios: '#4fb3d9', longevidade: '#d9a64f' };
function genomeGrid(bits, map) {
  const colorAt = i => {
    if (!map) return 'var(--ac)';
    if (i >= map.sections.find(x => x.key === 'canais').start && i < map.sections.find(x => x.key === 'canais').start + 9) return SECTION_COLORS.canais;
    for (const sec of map.sections) if (sec.length && i >= sec.start && i < sec.start + sec.length && sec.key !== 'canais') return SECTION_COLORS[sec.key] || 'var(--ac)';
    return 'var(--ac)';
  };
  let s = ''; for (let i = 0; i < bits.length; i++) s += `<i style="${bits[i] === '1' ? `background:${colorAt(i)};opacity:.85` : ''}" title="bit ${i}"></i>`;
  return `<div class="genome">${s}</div>`;
}
const groupBits = (bits, sizes) => { let out = [], p = 0; for (const n of sizes) { out.push(bits.slice(p, p + n)); p += n; } return out.join(' '); };
function genomeDisclosure(bits, map) {
  if (!map) return genomeGrid(bits);
  const legend = `<div class="legend">${map.sections.filter(x => x.length).map(x => `<span><i style="background:${SECTION_COLORS[x.key]}"></i>${esc(x.name)}</span>`).join('')}</div>`;
  const sections = map.sections.map(x => `<div class="li" style="flex-direction:column;align-items:stretch;gap:4px">
      <div class="row"><span class="sw-c" style="background:${SECTION_COLORS[x.key] || 'var(--s4)'}"></span><b style="font-weight:500">${esc(x.name)}</b><span class="mono muted" style="margin-left:auto;font-size:11px">${x.length ? `bits ${x.start}–${x.start + x.length - 1} · ${x.length} bits` : 'fora do genoma'}</span></div>
      <div class="mono" style="color:var(--tx)">${esc(x.summary)}</div>
      ${x.bits ? `<div class="mono muted" style="font-size:11px;word-break:break-all">${x.key === 'canais' ? groupBits(x.bits, [3, 3, 3]) : esc(x.bits)}</div>` : ''}
      <small class="muted" style="line-height:1.4">${esc(x.note)}</small></div>`).join('');
  const recs = map.records.map(r => {
    const status = r.effective ? '<span class="pill ok">no cérebro</span>' : !r.active ? '<span class="pill">desligado</span>' : !r.legal ? '<span class="pill dg">ilegal</span>' : '<span class="pill wa">nó desligado</span>';
    return `<div class="li" style="flex-direction:column;align-items:stretch;gap:2px;padding:6px 10px;${r.effective ? '' : 'opacity:.6'}">
      <div class="row"><span class="mono muted" style="width:26px">#${r.index}</span><b class="mono" style="font-weight:500">${esc(slotTitle(r.source, map.channels))} → ${esc(slotTitle(r.destination, map.channels))}</b><span class="mono" style="margin-left:auto">${r.weight >= 0 ? '+' : '−'}${fmt(Math.abs(r.weight), 3)}</span>${status}</div>
      <span class="mono muted" style="font-size:10.5px;padding-left:34px">${groupBits(r.bits, [6, 6, 6, 1])} · bits ${r.start}–${r.start + 18}</span></div>`;
  }).join('');
  const shown = S.showRecords;
  return `<div class="hint mono">${map.total_bits} bits · cor dos bits = trecho</div>${genomeGrid(bits, map)}${legend}
    <div class="list">${sections}</div>
    <button class="btn sm" data-act="toggleRecords">${ic(shown ? 'chev' : 'right')}${shown ? 'Esconder' : 'Ver'} os 64 registros de fiação</button>
    ${shown ? `<div class="hint">Cada registro: <span class="mono">origem · destino · peso · ativo</span>. Pesos de −4 a +3,875 em passos de 0,125.</div><div class="list">${recs}</div>` : ''}`;
}


/* ------------------------------ V10: Linhagens ------------------------------ */
// Cada nó é uma amarração (ligações que funcionam). Correntes de nós sem vivas
// e com um filho só viram uma barra "N amarrações em linha".
let LIN_PREV = { tick: -1, alive: {}, last: {} };
const wireTxt = w => `${SLOT_NAMES[w[0]] ?? w[0]}→${SLOT_NAMES[w[1]] ?? w[1]}${w[2] < 0 ? ' (−)' : ''}`;
function linName(n) {
  if (n.parent == null) return 'Fundador';
  const parts = [...n.gained.map(w => '+' + wireTxt(w)), ...n.lost.map(w => '−' + wireTxt(w))];
  return parts.length ? parts.slice(0, 2).join(' · ') + (parts.length > 2 ? ` · +${parts.length - 2}` : '') : 'mesma fiação';
}
function linTrend(n) {
  const prev = LIN_PREV.last[n.id];
  if (prev == null || prev === n.alive) return ['', 'var(--mu)'];
  return n.alive > prev ? ['↑', 'var(--ok)'] : ['↓', 'var(--dg)'];
}
function driftTxt(d) {
  const sg = v => (v >= 0 ? '+' : '−') + fmt(Math.abs(v), 2);
  if (d.kind === 'w') return [`peso ${SLOT_NAMES[d.a]}→${SLOT_NAMES[d.b]}`, `${sg(d.from)} → ${sg(d.to)}`];
  if (d.kind === 'vida') return ['longevidade', `${fmt(d.from)} → ${fmt(d.to)} ticks`];
  return [`${d.kind} de ${SLOT_NAMES[d.a]}`, `${fmt(d.from, 2)} → ${fmt(d.to, 2)}`];
}
// V10.0.2: família (mãe, avó, filhos, nó) e o que mudou em relação à mãe.
function familyUI(f) {
  if (!f) return '<div class="hint">Sem dados de família.</div>';
  const who = (id, alive) => id == null ? '—' : alive ? `<button class="btn sm mono" data-act="openRep" data-v="${id}">#${id}</button>` : `<span class="mono">#${id}</span> <small class="muted">morta</small>`;
  const node = f.node_id != null ? `<button class="btn sm mono" data-act="linGo" data-v="${f.node_id}">#${esc(f.node_code)}</button> <small class="muted">${f.node_name_gained.length ? esc(f.node_name_gained.slice(0, 2).map(w => '+' + wireTxt(w)).join(' · ')) : (f.node_code.includes('.') ? '' : 'fundador')}</small>` : '—';
  const kids = f.children_alive.length ? f.children_alive.map(id => `<button class="btn sm mono" data-act="openRep" data-v="${id}">#${id}</button>`).join(' ') : '<span class="muted">nenhum vivo</span>';
  let her = '';
  if (f.heritage) {
    const h = f.heritage;
    const kind = { w: ['peso', 'ac'], L: ['gene', ''], k: ['gene', ''], b: ['gene', ''], vida: ['vida', 'wa'], '+': ['ganhou', 'ok'], '-': ['perdeu', 'dg'] };
    const item = d => {
      const [k, c] = kind[d.kind] || ['?', ''];
      let what, val = '';
      if (d.kind === '+' || d.kind === '-') what = wireTxt([d.a, d.b, d.from]);
      else { const t = driftTxt(d); what = t[0]; val = t[1]; }
      return `<div class="row" style="gap:8px;font-size:12px"><span class="pill ${c}">${k}</span><span style="flex:1">${esc(what)}</span><span class="mono muted">${val}</span></div>`;
    };
    her = `<div class="hint">Herança</div>
      <div class="ro"><small>Igual à mãe</small><b class="mono">${fmt(h.same * 100, 2)}% · ${h.flips}${h.capped ? '+' : ''} bits mudaram</b></div>
      ${h.items.length ? h.items.map(item).join('') : '<div class="hint">Nenhuma mudança no que funciona: é uma cópia da mãe no comportamento.</div>'}
      ${h.silent ? `<div class="hint">${h.silent} bit${h.silent > 1 ? 's' : ''} sem efeito visível (ligação desligada, nó inativo, mutadores, canais).</div>` : ''}`;
  } else {
    her = `<div class="hint">${f.parent_id == null ? 'Fundadora: não tem mãe na simulação.' : 'Nasceu antes de esta run ser aberta: a herança da mãe não foi registrada.'}</div>`;
  }
  return `<div class="readouts">${ro('Mãe', who(f.parent_id, f.parent_alive))}${ro('Avó', who(f.grandparent_id, f.grandparent_alive))}
    ${ro('Nó da árvore', node, 'wide')}${ro('Linhagem', f.lineage ? `${f.lineage} · desde o tick ${fmt(f.lineage_opened_tick)}` : '—', 'wide')}
    ${ro('Nasceu no tick', fmt(f.birth_tick))}${ro('Nó com', `${fmt(f.node_generations)} gerações`)}</div>
    <div class="hint">Filhos vivos</div><div class="row" style="flex-wrap:wrap;gap:4px">${kids}</div>${her}`;
}

function lineagesUI(G) {
  const L = G.lineages || [];
  if (G.tick !== LIN_PREV.tick) { LIN_PREV.last = LIN_PREV.alive; LIN_PREV.alive = Object.fromEntries(L.map(n => [n.id, n.alive])); LIN_PREV.tick = G.tick; }
  if (!L.length) return `<div class="empty">A árvore ainda está vazia.</div>`;
  const by = Object.fromEntries(L.map(n => [n.id, n]));
  const pop = Math.max(1, G.population);
  const show = n => S.linExt || n.alive_below > 0;
  const kids = {};
  for (const n of L) if (n.parent != null && by[n.parent] && show(n)) (kids[n.parent] ||= []).push(n);
  for (const k in kids) kids[k].sort((a, b) => b.alive_below - a.alive_below || a.id - b.id);
  const roots = L.filter(n => (n.parent == null || !by[n.parent]) && show(n)).sort((a, b) => b.alive_below - a.alive_below || a.id - b.id);
  const alive = L.filter(n => n.alive > 0);
  const top = alive.reduce((a, n) => (!a || n.alive > a.alive ? n : a), null);
  if (S.linSel == null || !by[S.linSel]) S.linSel = top ? top.id : L[0].id;
  const rows = [];
  const nodeRow = (n, d) => {
    const dead = n.alive === 0, on = n.id === S.linSel, [tr, trc] = linTrend(n);
    const sub = `${fmt(n.generations)} gerações nessa amarração · ` + (dead ? (n.alive_below > 0 ? 'sem vivas, segue nos filhos' : `extinto no tick ${fmt(n.extinct_tick ?? 0)}`) : `${fmt(n.alive)} vivas (${fmt(n.alive / pop * 100, 0)}%)`);
    rows.push(`<div class="li click" data-act="linSel" data-v="${n.id}" style="margin-left:${Math.min(d, 9) * 12}px;flex-direction:column;align-items:stretch;gap:3px;padding:6px 10px;${dead ? 'border-style:dashed;' : ''}${on ? 'border-color:var(--ac);background:var(--acs);' : ''}">
      <div class="row" style="gap:7px"><span class="sw-c" style="background:${dead ? 'var(--mu2)' : n.color}"></span><b class="mono" style="font-weight:500">#${esc(n.code)}</b><span style="color:${dead ? 'var(--mu)' : 'var(--tx)'};white-space:nowrap;overflow:hidden;text-overflow:ellipsis;font-size:12px">${esc(linName(n))}</span><span style="margin-left:auto;color:${trc};font-size:11px">${tr}</span></div>
      <small class="muted">${sub}${n.pruned_children ? ` · +${fmt(n.pruned_children)} pequenos` : ''}</small>
      <span style="display:block;height:3px;border-radius:2px;background:${dead ? 'var(--mu2)' : n.color};width:${dead ? 2 : Math.max(3, n.alive / pop * 100)}%"></span></div>`);
  };
  const walk = (n, d) => {
    // Corrente: nós sem vivas, com um filho visível só, fora da seleção.
    const chain = [];
    let k = n;
    while (k && k.alive === 0 && (kids[k.id] || []).length === 1 && k.id !== S.linSel && k.parent != null) { chain.push(k); k = kids[k.id][0]; }
    if (chain.length >= 2 && !S.linOpen[chain[0].id]) {
      const g = chain.reduce((a, c) => a + c.generations, 0);
      rows.push(`<button class="btn sm" data-act="linChain" data-v="${chain[0].id}" style="margin-left:${Math.min(d, 9) * 12}px;justify-content:flex-start;border-style:dashed;color:var(--mu)">⋯ ${chain.length} amarrações em linha · ${fmt(g)} gerações (abrir)</button>`);
      walk(k, d + 1);
      return;
    }
    if (chain.length >= 2) rows.push(`<button class="btn sm" data-act="linChain" data-v="${chain[0].id}" style="margin-left:${Math.min(d, 9) * 12}px;justify-content:flex-start;color:var(--mu)">▴ recolher as ${chain.length} amarrações em linha</button>`);
    nodeRow(n, d);
    for (const c of kids[n.id] || []) walk(c, d + 1);
  };
  for (const r of roots) walk(r, 0);
  const share = top ? top.alive / pop : 0;
  const sweep = share >= 0.9 ? `<div class="li" style="border-color:rgba(227,179,65,.55);background:var(--was);color:var(--wa);font-size:12px;line-height:1.45;display:block"><b>Varredura:</b> #${esc(top.code)} tem ${fmt(share * 100, 0)}% da população (${fmt(top.generations)} gerações nessa amarração). Risco de clone.</div>` : '';
  const n = by[S.linSel];
  const path = []; for (let k = n; k; k = by[k.parent]) path.unshift(k);
  const inv = n.parent == null ? `<span class="pill">fundador: amarração de origem (${n.wires} ligações)</span>`
    : [...n.gained.map(w => `<span class="pill ok mono">+${esc(wireTxt(w))}</span>`), ...n.lost.map(w => `<span class="pill dg mono">−${esc(wireTxt(w))}</span>`)].join('') || '<span class="pill">mesma fiação</span>';
  const drift = n.drift.length ? n.drift.map(d => { const [a, b] = driftTxt(d); return `<div class="row" style="font-size:12px"><span>${esc(a)}</span><span class="mono muted" style="margin-left:auto">${b}</span></div>`; }).join('')
    : `<div class="hint">${n.alive ? 'Sem deriva relevante: as vivas estão iguais ao fundador do nó.' : 'Sem vivas para medir.'}</div>`;
  const hl = S.linHl != null;
  const sens = [1, 2, 3].map(v => `<button class="${G.lineage_sensitivity === v ? 'on' : ''}" data-act="linSens" data-v="${v}">${v}</button>`).join('');
  return `<div class="sec-b" style="padding-top:12px">
    ${sweep}
    <div class="row" style="gap:8px"><span class="hint" style="flex:1">${fmt(alive.length)} nós vivos · ${fmt(L.length)} na árvore${G.lineage_pruned ? ` · ${fmt(G.lineage_pruned)} pequenos podados` : ''}</span><button class="btn sm" data-act="linExt">${S.linExt ? 'Esconder extintos' : 'Mostrar extintos'}</button></div>
    <div class="list" style="gap:4px">${rows.join('')}</div>
    <div style="border-top:1px solid var(--bd);padding-top:12px;display:flex;flex-direction:column;gap:10px">
      <div class="row" style="gap:8px"><span class="sw-c" style="background:${n.alive ? n.color : 'var(--mu2)'}"></span><b style="font-size:14px">Nó #${esc(n.code)}</b><span class="muted" style="font-size:12px">linhagem ${n.lineage}</span></div>
      <div class="readouts">${ro('Vivas agora', n.alive ? `${fmt(n.alive)} (${fmt(n.alive / pop * 100, 0)}%)` : '0')}${ro('Pico', fmt(n.peak))}
        ${ro('Nessa amarração', `${fmt(n.generations)} gerações`)}${ro('Abriu · fechou', `${fmt(n.opened_tick)} · ${n.alive ? 'vivo' : n.extinct_tick != null ? fmt(n.extinct_tick) : 'nos filhos'}`)}
        ${ro('Nascimentos', fmt(n.births))}${ro('Vivas abaixo', fmt(n.alive_below))}</div>
      <div class="hint">O que inventou (em relação ao nó-pai)</div><div class="row" style="flex-wrap:wrap;gap:6px">${inv}</div>
      <div class="hint">Deriva dentro do nó (fundador do nó → média das vivas)</div>${drift}
      <div class="hint">Herança (caminho até o fundador)</div>
      <div class="row" style="flex-wrap:wrap;gap:4px">${path.map(k => `<button class="btn sm mono" data-act="linSel" data-v="${k.id}">#${esc(k.code)}</button>`).join('<span class="muted">›</span>')}</div>
      <div class="row" style="gap:6px;flex-wrap:wrap">
        <button class="btn sm ${hl ? 'on' : ''}" data-act="linHl" style="${hl ? 'border-color:var(--ac);background:var(--acs)' : ''}">${hl ? 'Tirar o destaque' : 'Destacar na arena'}</button>
        ${n.sample_id != null ? `<button class="btn sm" data-act="openRep" data-v="${n.sample_id}">Seguir uma célula</button>` : ''}
      </div>
    </div>
    <div class="field" style="border-top:1px solid var(--bd);padding-top:12px;display:flex;flex-direction:column;gap:6px">
      <div class="row"><span>Sensibilidade da árvore</span><div class="seg" style="margin-left:auto;width:120px">${sens}</div></div>
      <div class="hint">Quantas ligações diferentes abrem um nó novo. Vale para os próximos nascimentos.</div>
    </div>
  </div>`;
}

function linTop(G) {
  const t = (G.lineages || []).reduce((a, n) => (!a || n.alive > a.alive ? n : a), null);
  return t && t.alive ? `#${esc(t.code)} · ${fmt(t.alive / Math.max(1, G.population) * 100, 0)}%` : '—';
}
function genetics() {
  const G = GEN;
  if (S.genView === 'grupos') S.genView = 'lin';
  const sub = `<div class="subnav" style="border-bottom:0;padding-bottom:0">${segUI('genView', [['resumo', 'Resumo'], ['lin', 'Linhagens'], ['circ', 'Circuitos']], S.genView)}</div>`;
  if (!G) return sub + `<div class="empty">Calculando o relatório genético…</div>`;
  if (!G.population) return sub + `<div class="empty">Não há células vivas.</div>`;
  if (S.genView === 'lin') return sub + lineagesUI(G);
  if (S.genView === 'circ') {
    const sub2 = `<div style="padding:10px 16px 0">${segUI('circView', [['con', 'Conexões'], ['neu', 'Neurônios']], S.circView)}</div>`;
    if (S.circView === 'neu') {
      const top = (key) => { const best = [...G.slots].sort((a, b) => b[key] - a[key])[0]; return best ? `${SLOT_NAMES[best.slot]} · ${fmt(best[key] * 100, 1)}%` : '—'; };
      const motor = [...G.slots].filter(s => s.slot >= TOPO.motor_start).sort((a, b) => b.as_destination - a.as_destination)[0];
      return sub + sub2 + `<div class="sec-b" style="padding-top:12px"><div class="readouts">${ro('Origem mais usada', top('as_source'), 'wide')}${ro('Destino mais recrutado', top('as_destination'), 'wide')}${ro('Motor mais alimentado', motor ? `${SLOT_NAMES[motor.slot]} · ${fmt(motor.as_destination * 100, 1)}%` : '—', 'wide')}</div><div class="hint">Participação por slot</div><div class="list">${G.slots.slice(0, 16).map(s => `<div class="li"><span class="mono" style="width:38px">${SLOT_NAMES[s.slot]}</span><div class="meta"><div class="bar"><i style="width:${s.used * 100}%"></i></div><small>uso ${fmt(s.used * 100)}% · sai ${fmt(s.as_source * 100)}% · entra ${fmt(s.as_destination * 100)}%</small></div></div>`).join('')}</div></div>`;
    }
    return sub + sub2 + `<div class="sec-b" style="padding-top:12px"><div class="hint">Pares origem → destino mais presentes</div><div class="list">${G.connections.map(c => `<div class="li"><div class="meta"><b class="mono">${SLOT_NAMES[c.source]} → ${SLOT_NAMES[c.destination]}</b><small>${fmt(c.frequency * 100, 1)}% dos cérebros · ${c.groups} grupos</small></div><span class="pill ${c.mean_weight < 0 ? 'dg' : 'ok'} mono">peso ${c.mean_weight >= 0 ? '+' : '−'}${fmt(Math.abs(c.mean_weight), 2)}</span></div>`).join('')}</div></div>`;
  }
  const c0 = G.connections[0], s0 = G.slots[0];
  return sub + `<div class="sec-b" style="padding-top:12px"><div class="readouts">
    ${ro('População analisada', fmt(G.population))}${ro('Nós vivos', fmt((G.lineages || []).filter(n => n.alive > 0).length))}
    ${ro('Nó dominante', linTop(G))}${ro('Concordância consenso', fmt(G.consensus * 100, 1) + '%')}
    ${ro('Circuito mais recorrente', c0 ? `${SLOT_NAMES[c0.source]} → ${SLOT_NAMES[c0.destination]} · ${fmt(c0.frequency * 100)}%` : '—', 'wide')}
    ${ro('Slot mais usado', s0 ? `${SLOT_NAMES[s0.slot]} · ${fmt(s0.used * 100)}% dos cérebros` : '—', 'wide')}
  </div><div class="hint">Relatório do tick ${fmt(G.tick)}.</div></div>`;
}

/* ------------------------------ Demografia ------------------------------ */
const WIN_TICKS = { '5k': 5000, '30k': 30000, '100k': 100000, '25%': null, 'Tudo': Infinity };
function windowSamples() {
  const all = TEL.samples; if (!all.length) return [];
  const last = all[all.length - 1].tick;
  let from;
  if (S.demoWin === 'custom' && S.demoRange) { const r = S.demoRange, span = r.to - r.from, to = S.demoFollow ? last : r.to, fr = S.demoFollow ? last - span : r.from; return all.filter(s => s.tick >= fr && s.tick <= to); }
  if (S.demoWin === '25%') from = last * 0.75; else if (S.demoWin === 'Tudo') from = -1; else from = last - WIN_TICKS[S.demoWin];
  let i = all.length - 1; while (i > 0 && all[i - 1].tick >= from) i--;
  return all.slice(Math.max(0, i - 1));
}
function rate(series, key) {
  const out = []; for (let i = 1; i < series.length; i++) { const dt = series[i].tick - series[i - 1].tick; out.push(dt > 0 ? (series[i][key] - series[i - 1][key]) / dt * 1000 : 0); } return out;
}
function demoHeader() { if (TEL.error) return 'erro ao ler a telemetria: ' + esc(TEL.error); const w = windowSamples(); if (!w.length) return 'coletando telemetria…'; const a = w[0], b = w[w.length - 1]; return `${w.length} amostras · ticks ${fmt(a.tick)} a ${fmt(b.tick)} · nasc. ${fmt(b.births_total - a.births_total)} · mortes ${fmt(b.deaths_total - a.deaths_total)}`; }
function demoKpis() {
  const w = windowSamples(); const b = w[w.length - 1] || {}, a = w[0] || {};
  const live = F?.population ?? b.population, d = (live ?? 0) - (a.population ?? live ?? 0);
  return `<div class="kpis">${ro('Células vivas', fmt(live), '', 'cells')}${ro('Fitoplâncton vivo', fmt(F?.food_count ?? b.phytoplankton), '', 'food')}${ro('Ticks/s', fmt(F?.tps), '', 'tps')}${ro('Variação na janela', (d >= 0 ? '+' : '') + fmt(d))}${ro('Gerações', `máx ${fmt(b.max_generation)} · méd ${fmt(b.average_generation, 1)}`)}${ro('Diversidade genética', fmt((b.genetic_diversity ?? 0) * 100, 1) + '%')}</div>`;
}
/* V11.0.4: Demografia em componentes. Ordem, altura, combinados e presets de visão ficam no computador. */
const DEMO = { pending: [], ser: {}, all: [], sel: new Set(), busy: false, hover: null, drag: null,
  layout: (() => { try { return JSON.parse(localStorage.getItem('ngu-demo-layout') || 'null'); } catch { return null; } })(),
  presets: (() => { try { return JSON.parse(localStorage.getItem('ngu-demo-presets') || '{}'); } catch { return {}; } })() };
function demoSave() { try { localStorage.setItem('ngu-demo-layout', JSON.stringify(DEMO.layout)); localStorage.setItem('ngu-demo-presets', JSON.stringify(DEMO.presets)); } catch { } }
function demoLayout() { return DEMO.layout || DEMO.all.map(k => ({ ks: [k] })); }
function areaize(html) { return html.replace(/<path d="(M[^"]+)" stroke="([^"]+)" fill="none" stroke-width="1.5"/g, (m, d, c) => { const xs = d.match(/[ML]([\d.]+) /g) || []; const x0 = (xs[0] || 'M0 ').slice(1), x1 = (xs[xs.length - 1] || 'L320 ').slice(1); return `<path d="${d}L${x1}999L${x0}999Z" fill="${c}" fill-opacity=".14" stroke="none"/>` + m; }); }
function demoAssemble(items, big) {
  const by = {}; items.forEach(i => { by[i.t] = i; });
  DEMO.all = items.map(i => i.t);
  const lay = demoLayout(), ed = !!S.demoEdit, nSel = DEMO.sel.size, add = !!S.demoAdd;
  let out = ''; let shown = 0;
  lay.forEach((e, idx) => {
    const ks = e.ks.filter(k => by[k]); if (!ks.length) return; shown++;
    if (add) out += `<button class="dplus" data-act="demoPlus" data-v="${idx}">+ adicionar aqui</button>`;
    const multi = ks.length > 1, hh = e.h ? `--h:${Math.round(e.h / ks.length)}px` : '';
    const ctl = ed ? `<div class="dctl"><span class="dhandle ${nSel ? 'off' : ''}" draggable="${nSel ? 'false' : 'true'}" data-idx="${idx}" title="${nSel ? 'Com seleção ativa não dá para arrastar' : 'Arraste para trocar de posição'}"><i></i><i></i><i></i></span><button class="dck ${DEMO.sel.has(idx) ? 'on' : ''}" data-act="demoSel" data-v="${idx}" aria-label="Selecionar"></button><span class="muted" style="font-size:11px">${multi ? 'combinado · ' + ks.length + ' gráficos' : ''}</span></div>` : (multi ? '<div class="muted" style="font-size:11px;margin-bottom:4px">combinado</div>' : '');
    const body = ks.map(k => e.area ? areaize(by[k].html) : by[k].html).join('<div class="dsep"></div>');
    out += `<div class="chartcard dcomp ${DEMO.sel.has(idx) ? 'dsel' : ''} ${e.h ? 'dh' : ''}" data-idx="${idx}" style="${hh}">${ctl}${body}<div class="dhov"></div>${ed ? `<div class="dgrip" data-idx="${idx}" title="Arraste para mudar a altura"><i></i></div>` : ''}</div>`;
  });
  if (add) out += `<button class="dplus" data-act="demoPlus" data-v="${lay.length}">+ adicionar aqui</button>`;
  if (!shown) out += '<div class="empty">Painel vazio. Use + Adicionar componente.</div>';
  return out;
}
function demoToolbar() {
  const names = Object.keys(DEMO.presets), cur = S.demoPreset || '';
  const n = DEMO.sel.size, lay = demoLayout();
  const oneMulti = n === 1 && (lay[[...DEMO.sel][0]]?.ks.length > 1);
  return `<div class="row" style="gap:6px;flex-wrap:wrap">
      <select class="txt" data-g="demoPreset" style="width:160px;height:28px"><option value="">Completa (todas)</option>${names.map(k => `<option value="${esc(k)}" ${k === cur ? 'selected' : ''}>${esc(k)}</option>`).join('')}</select>
      <input class="txt" data-g="demoPresetName" placeholder="nome da visão" value="${esc(S.demoPresetName || '')}" style="width:120px;height:28px"><button class="btn sm" data-act="demoPresetSave">${ic('save')}Salvar visão</button>
      ${cur ? `<button class="btn sm ghost" data-act="demoPresetDel" title="Apagar esta visão">${ic('x')}</button>` : ''}
      <button class="btn sm ${S.demoEdit ? 'pri' : ''}" data-act="demoEdit">${S.demoEdit ? 'Concluir edição' : 'Editar'}</button>
      <button class="btn sm ${S.demoAdd ? 'pri' : ''}" data-act="demoAdd">${S.demoAdd ? 'Concluir' : '+ Adicionar componente'}</button></div>
    <div class="dwin">
      <label class="field" style="gap:4px"><span class="muted" style="font-size:11.5px">Coleta da demografia</span><select class="txt" data-g="sampling" style="height:28px">${SAMPLING.map(v => `<option value="${v}" ${v === (F?.telemetry_interval ?? 500) ? 'selected' : ''}>a cada ${fmt(v)} ticks</option>`).join('')}</select></label>
      <label class="field" style="gap:4px"><span class="muted" style="font-size:11.5px">Janela do gráfico</span><select class="txt" data-g="demoWin" style="height:28px">${[['5k', 'Últimos 5 mil ticks'], ['30k', 'Últimos 30 mil'], ['100k', 'Últimos 100 mil'], ['25%', 'Último quarto da run'], ['Tudo', 'Run inteira'], ['custom', 'Personalizada (arraste)']].map(([v, l]) => `<option value="${v}" ${v === S.demoWin ? 'selected' : ''}>${l}</option>`).join('')}</select></label>
      <label class="tog" style="align-self:end;padding-bottom:4px"><input type="checkbox" data-act="demoFollow" ${S.demoFollow !== false ? 'checked' : ''}><span class="sw"></span><span class="tl"><span>Acompanhar o fim</span></span></label>
    </div>
    ${demoBrush()}
    ${S.demoEdit ? `<div class="debar">${n ? `<b>${n} selecionado${n > 1 ? 's' : ''}</b><button class="btn sm" data-act="demoCombine" ${n > 1 ? '' : 'disabled'}>Combinar</button>${oneMulti ? '<button class="btn sm" data-act="demoSplit">Separar</button>' : ''}<button class="btn sm warn" data-act="demoDelete">Deletar</button><div class="grow"></div><button class="btn sm ghost" data-act="demoClearSel">Limpar seleção</button>` : `<span><b>Modo de edição</b> <span class="muted">· ≡ arrasta · marque para combinar ou deletar · a alça embaixo muda a altura</span></span>`}</div>` : ''}`;
}
function demoBrush() {
  const all = TEL.samples; if (all.length < 2) return '';
  const first = all[0].tick, last = all[all.length - 1].tick, span = Math.max(1, last - first);
  const ys = all.map(s => s.population ?? 0), mx = Math.max(...ys, 1);
  const step = Math.max(1, Math.floor(all.length / 300));
  let d = ''; for (let i = 0; i < all.length; i += step) d += `${d ? 'L' : 'M'}${((all[i].tick - first) / span * 100).toFixed(2)} ${(38 - ys[i] / mx * 34).toFixed(1)}`;
  const w = windowSamples(); const a = w[0]?.tick ?? first, b = w[w.length - 1]?.tick ?? last;
  const L = (a - first) / span * 100, W = Math.max(1, (b - a) / span * 100);
  const marks = S.events.map(e => `<span class="bmark" style="left:${((e.tick - first) / span * 100).toFixed(2)}%"></span>`).join('');
  return `<div class="dbrush" data-first="${first}" data-last="${last}"><svg viewBox="0 0 100 40" preserveAspectRatio="none"><path d="${d}" stroke="var(--ac)" stroke-width="1.2" fill="none" vector-effect="non-scaling-stroke"/></svg>${marks}<div class="bwin" style="left:${L}%;width:${W}%" data-bw="m"><span class="bh l" data-bw="a"></span><span class="bh r" data-bw="b"></span></div></div>
    <div class="hint mono" style="display:flex;justify-content:space-between;gap:8px"><span>ticks ${fmt(a)} → ${fmt(b)} · ${w.length} amostras</span><span>arraste a janela ou as bordas</span></div>`;
}
function demoCharts(big) {
  const w = windowSamples(); const h = big ? 170 : 96;
  if (w.length < 2) return `<div class="empty">Os gráficos aparecem a partir da segunda amostra (a cada ${fmt(F?.telemetry_interval ?? 500)} ticks).</div>`;
  const ticks = w.map(s => s.tick);
  DEMO.pending.length = 0;
  const card = (t, right, svg, legend = '') => { const data = DEMO.pending.splice(0); DEMO.ser[t] = data[data.length - 1] || null; return { t, line: !!data.length, html: `<div class="ct"><b>${t}</b><span class="mono dval" data-k="${esc(t)}">${right}</span></div>${svg}${legend}` }; };
  const lg = items => `<div class="legend">${items.map(([c, l]) => `<span><i style="background:${c}"></i>${l}</span>`).join('')}</div>`;
  const last = w[w.length - 1];
  const rt = ticks.slice(1);
  const items = [
    card('População viva', fmt(last.population) + ' células', lineChart(ticks, [{ d: w.map(s => s.population), c: 'var(--ac)' }], { h })),
    card('População de fitoplâncton', fmt(last.phytoplankton ?? 0) + ' partículas', lineChart(ticks, [{ d: w.map(s => s.phytoplankton ?? 0), c: 'var(--ok)' }], { h })),
    card('Velocidade da simulação', fmt(last.tps ?? 0) + ' ticks/s', lineChart(ticks, [{ d: w.map(s => s.tps ?? 0), c: 'var(--wa)' }], { h }), lg([['var(--wa)', 'ticks por segundo no momento da amostra']])),
    card('Energia média', fmt(last.average_energy, 1), lineChart(ticks, [{ d: w.map(s => s.average_energy), c: 'var(--ac)' }], { h, step: w.map(s => s.reproduction_minimum) }), lg([['var(--ac)', 'energia média'], ['var(--wa)', 'mín. reprodução (em vigor)']])),
    card('Idade média', fmt(last.average_age) + ' ticks', lineChart(ticks, [{ d: w.map(s => s.average_age), c: 'var(--ac)' }], { h })),
    card('Diversidade genética', fmt(last.genetic_diversity * 100, 1) + '%', lineChart(ticks, [{ d: w.map(s => s.genetic_diversity * 100), c: '#b48cf0' }], { h })),
    ...especiesCards(w.map(s => ({ tick: s.tick, r: s.retrato })), h).map(m => card(m.t, m.r, m.b(), m.l ? lg(m.l) : '')),
    ...riverCard(w, ticks, h, card, lg),
    ...(w.some(s => s.sun_intensity != null) ? [card('Intensidade do sol', fmt((last.sun_intensity ?? 0) * 100) + '%', lineChart(ticks, [{ d: w.map(s => (s.sun_intensity ?? 0) * 100), c: 'var(--wa)' }], { h }), lg([['var(--wa)', 'intensidade (Estações ou Cortes brutos)']]))] : []),
    card('Gerações', `máx ${fmt(last.max_generation)} · méd ${fmt(last.average_generation, 1)}`, lineChart(ticks, [{ d: w.map(s => s.max_generation), c: 'var(--ac)' }, { d: w.map(s => s.average_generation), c: 'var(--mu)' }], { h }), lg([['var(--ac)', 'máxima'], ['var(--mu)', 'média']])),
    card('Natalidade', 'eventos / 1k ticks', lineChart(rt, [{ d: rate(w, 'births_neural'), c: 'var(--ok)' }, { d: rate(w, 'births_limit'), c: 'var(--wa)' }], { h }), lg([['var(--ok)', 'decisão neural'], ['var(--wa)', 'limite energético']])),
    card('Mortalidade', 'eventos / 1k ticks', lineChart(rt, [{ d: rate(w, 'deaths_starvation'), c: 'var(--dg)' }, { d: rate(w, 'deaths_age'), c: 'var(--mu)' }, { d: rate(w, 'deaths_phagocytosis'), c: '#b48cf0' }], { h }), lg([['var(--dg)', 'fome'], ['var(--mu)', 'idade'], ['#b48cf0', 'fagocitose']])),
    card('Energia atual', 'distribuição', histogram(h)),
    ...ledgerCards(w, ticks, h, card, lg),
    ...behaviorCards(w, ticks, h, card, lg),
    ...(last.invasoras != null ? [card('Descendentes da invasora', fmt(last.invasoras * 100, 1) + '% das células', lineChart(ticks, [{ d: w.map(s => (s.invasoras ?? 0) * 100), c: '#ff8a3d' }], { h }))] : []),
    ...medidasSandbox(w, h).map(m => card(m.t, m.r, m.b(), m.l ? lg(m.l) : '')),
    ...(last.biomass_count != null && (last.biomass_count > 0 || (last.biomass_from_phyto ?? 0) > 0) ? [card('Biomassa', `${fmt(last.biomass_count)} bolotas (${fmt(last.biomass_trapped ?? 0)} presas) · ${fmt(last.biomass_energy ?? 0)} de energia · maior ${fmt(last.biomass_max ?? 0)}`, lineChart(ticks, [{ d: w.map(s => s.biomass_energy ?? 0), c: '#9a6a3a' }, { d: w.map(s => s.biomass_eaten ?? 0), c: 'var(--ok)' }], { h }), lg([['#9a6a3a', 'energia guardada'], ['var(--ok)', 'comida pelas células (acumulado)']]))] : []),
    ...(last.membrane_max ? [card('Membrana das colônias', `média ${fmt(last.membrane_mean)} · maior ${fmt(last.membrane_max)} pontos`, lineChart(ticks, [{ d: w.map(s => s.membrane_max ?? 0), c: '#b8ef7a' }, { d: w.map(s => s.membrane_mean ?? 0), c: 'var(--mu)' }], { h }), lg([['#b8ef7a', 'maior grossura'], ['var(--mu)', 'grossura média (por fito)']]))] : []),
    ...(last.membrane_max || last.membrane_breaches ? [card('Membranas rompidas', `${fmt(last.membrane_open ?? 0)} trechos abertos agora em ${fmt(last.membrane_open_colonies ?? 0)} colônias · ${fmt(last.membrane_breaches ?? 0)} rompimentos no total`, lineChart(rt, [{ d: rate(w, 'membrane_breaches'), c: 'var(--wa)' }], { h }), lg([['var(--wa)', 'rompimentos / 1k ticks (Queimar abrindo um trecho)']])), card('Trechos de membrana abertos', 'agora, a cada amostra', lineChart(ticks, [{ d: w.map(s => s.membrane_open ?? 0), c: 'var(--dg)' }, { d: w.map(s => s.membrane_open_colonies ?? 0), c: 'var(--mu)' }], { h }), lg([['var(--dg)', 'trechos abertos'], ['var(--mu)', 'colônias com trecho aberto']]))] : []),
    ...(last.phyto_colonies ? [card('Colônias de fitoplâncton', `${fmt(last.phyto_colonies)} colônias · maior ${fmt(last.phyto_colony_max)} · média ${fmt(last.phyto_colony_mean, 1)}`, lineChart(ticks, [{ d: w.map(s => s.phyto_colony_max ?? 0), c: 'var(--ok)' }, { d: w.map(s => s.phyto_colony_mean ?? 0), c: 'var(--mu)' }], { h }), lg([['var(--ok)', 'maior colônia (fitos)'], ['var(--mu)', 'tamanho médio']]))] : []),
    ...(last.phyto_gene_stock != null && last.phyto_gene_stock > 0 ? [card('Genoma do fitoplâncton', `estoque ${fmt(last.phyto_gene_stock * 100)}% · membrana ${fmt(last.phyto_gene_membrane * 100)}% · coesão ${fmt(last.phyto_gene_cohesion * 100)}%`, lineChart(ticks, [{ d: w.map(s => (s.phyto_gene_stock ?? 0) * 100), c: '#2fa84f' }, { d: w.map(s => (s.phyto_gene_membrane ?? 0) * 100), c: '#8c5a2d' }, { d: w.map(s => (s.phyto_gene_cohesion ?? 0) * 100), c: '#e1c83c' }, { d: w.map(s => (s.phyto_stock ?? 0) * 100), c: 'var(--mu)' }], { h }), lg([['#2fa84f', 'estoque %'], ['#8c5a2d', 'membrana %'], ['#e1c83c', 'coesão %'], ['var(--mu)', 'estoque cheio %']]))] : []),
  ].flat();
  return demoAssemble(items, big);
}
/* V13.6.12: os cartões de medidas.js, com a caça tirada do livro-caixa. */
function medidasSandbox(w, h) {
  const porCelula = k => w.slice(1).map((x, i) => { const c = (x.beh_cell_ticks ?? 0) - (w[i].beh_cell_ticks ?? 0); return c > 0 ? ((x[k] ?? 0) - (w[i][k] ?? 0)) / c : 0; });
  const ganho = porCelula('ledger_prey'), custo = porCelula('ledger_suction');
  const caca = ganho.some(v => v > 0) || custo.some(v => v > 0) ? [medCaca(w.slice(1).map(s => s.tick), ganho, custo, h)] : [];
  return caca.concat(medidasCards(w.map(s => ({ tick: s.tick, r: s.retrato })), h));
}
/* Livro-caixa de energia das células (V6.0.0): de onde vem e para onde vai. */
const LEDGER_IN = [['ledger_food', 'comida (fito)'], ['ledger_biomass', 'biomassa'], ['ledger_prey', 'presas'], ['ledger_inserted', 'células inseridas']];
const LEDGER_OUT = [['ledger_basal', 'basal'], ['ledger_swim', 'nado'], ['ledger_mental', 'mental'], ['ledger_pheromone', 'feromônio'], ['ledger_food_sensor', 'sensor de comida'], ['ledger_senescence', 'acréscimo pela idade'], ['ledger_suction', 'sucção'], ['ledger_donation_cost', 'taxa de doação'], ['ledger_burn', 'queimar membrana'], ['ledger_idle_action', 'ligado sem alvo'], ['ledger_donation_open', 'canal de doação'], ['ledger_sensor_organs', 'órgãos dos sensores']];
const LEDGER_LOSS = [['ledger_prey_removed', 'presas removidas'], ['ledger_death_age', 'morte por idade'], ['ledger_death_starvation', 'morte por fome'], ['ledger_food_cap_loss', 'comida perdida no teto'], ['ledger_division_loss', 'perda na divisão']];
function ledgerCosts(s) { return LEDGER_OUT.reduce((t, [k]) => t + (s[k] ?? 0), 0); }
function ledgerCards(w, ticks, h, card, lg) {
  const a = w[0], b = w[w.length - 1];
  if (!b || b.ledger_basal == null || (b.ledger_basal === 0 && b.ledger_food === 0)) {
    return [card('Livro-caixa', 'sem dados', '<div class="empty">Esta run vem de uma versão anterior à V6.0.0: o livro-caixa começa a contar a partir de agora.</div>')];
  }
  const dt = Math.max(1, b.tick - a.tick), pop = Math.max(1, ((a.population ?? 0) + (b.population ?? 0)) / 2), per = dt * pop;
  const d = k => (b[k] ?? 0) - (a[k] ?? 0);
  const food = d('ledger_food') + d('ledger_prey'), costs = ledgerCosts(b) - ledgerCosts(a);
  const roi = costs > 0 ? food / costs : 0, costTick = costs / per, fito = b.food_energy || 0;
  const row = (sign, [k, label]) => `<tr><td>${sign} ${label}</td><td class="mono" style="text-align:right">${fmt(d(k) / per, 4)}</td></tr>`;
  const table = `<table style="width:100%;border-collapse:collapse;font-size:12px">
    <tr><th style="text-align:left;color:var(--mu);font-weight:500">por célula por tick</th><th></th></tr>
    ${LEDGER_IN.map(x => row('➕', x)).join('')}${LEDGER_OUT.map(x => row('➖', x)).join('')}${LEDGER_LOSS.map(x => row('·', x)).join('')}
  </table>
  <div class="hint">ROI = comida ganha ÷ gastos de existir e agir. ${costTick > 0 && fito > 0 ? `Um fito (${fmt(fito)}) paga <b>${fmt(fito / costTick)}</b> ticks de vida de uma célula média.` : ''} Fechamento das contas: ${fmt(b.ledger_error ?? 0, 2)} (precisa ficar perto de zero).</div>`;
  const perCell = (key) => { const out = []; for (let i = 1; i < w.length; i++) { const t = w[i].tick - w[i - 1].tick, p = Math.max(1, (w[i].population + w[i - 1].population) / 2); out.push(t > 0 ? key(w[i], w[i - 1]) / (t * p) : 0); } return out; };
  const inS = perCell((x, y) => (x.ledger_food + x.ledger_prey) - (y.ledger_food + y.ledger_prey));
  const outS = perCell((x, y) => ledgerCosts(x) - ledgerCosts(y));
  return [
    card('Livro-caixa', `ROI ${fmt(roi, 2)}×`, table),
    card('Energia: entra × sai', 'por célula por tick', lineChart(ticks.slice(1), [{ d: inS, c: 'var(--ok)' }, { d: outS, c: 'var(--dg)' }], { h }), lg([['var(--ok)', 'comida (fito + presas)'], ['var(--dg)', 'gastos']])),
  ];
}
/* Comportamento dos motores (V7.0.0): quanto tempo cada motor fica ligado e,
   nos que têm alvo, quanto da ativação aconteceu com alvo (precisão). */
const BEH_NAMES = ['nado', 'reproduzir', 'fagocitar', 'emitir PG', 'emitir P1', 'emitir P2', 'emitir P3', 'doar', 'queimar membrana'];
const BEH_TARGET = [false, false, true, false, false, false, false, true, true];
function behaviorCards(w, ticks, h, card, lg) {
  const a = w[0], b = w[w.length - 1];
  const ct = (b?.beh_cell_ticks ?? 0) - (a?.beh_cell_ticks ?? 0);
  if (!b || !Array.isArray(b.beh_active) || ct <= 0) {
    return [card('Comportamento dos motores', 'sem dados', '<div class="empty">As medidas de comportamento começam a contar nesta versão (V7.0.0) e recomeçam quando uma run é carregada.</div>')];
  }
  const d = (k, i) => (b[k]?.[i] ?? 0) - (a[k]?.[i] ?? 0);
  const rows = BEH_NAMES.map((name, i) => {
    const act = d('beh_activation', i);
    const prec = BEH_TARGET[i] ? (act > 0 ? fmt(d('beh_effective', i) / act * 100, 1) + '%' : '—') : '';
    return `<tr><td>${name}</td><td class="mono" style="text-align:right">${fmt(d('beh_active', i) / ct * 100, 1)}%</td><td class="mono" style="text-align:right">${fmt(act / ct, 3)}</td><td class="mono" style="text-align:right">${prec}</td></tr>`;
  }).join('');
  const sensors = ((b.beh_sensors_read ?? 0) - (a.beh_sensors_read ?? 0)) / ct;
  const table = `<table style="width:100%;border-collapse:collapse;font-size:12px">
    <tr><th style="text-align:left;color:var(--mu);font-weight:500">motor</th><th style="text-align:right;color:var(--mu);font-weight:500">ligado</th><th style="text-align:right;color:var(--mu);font-weight:500">ativação</th><th style="text-align:right;color:var(--mu);font-weight:500">precisão</th></tr>${rows}
  </table>
  <div class="hint">Ligado = ativação acima de 0,1. Precisão = parte da ativação gasta com alvo (fagocitar: presa ao alcance; doar: doação feita; queimar: membrana encostada). Sensores lidos por célula: <b>${fmt(sensors, 1)}</b> de ${TOPO.external}.</div>`;
  const step = (fn) => { const out = []; for (let i = 1; i < w.length; i++) { const x = w[i], y = w[i - 1]; const c = (x.beh_cell_ticks ?? 0) - (y.beh_cell_ticks ?? 0); out.push(c > 0 && Array.isArray(x.beh_active) && Array.isArray(y.beh_active) ? fn(x, y, c) : 0); } return out; };
  const on = i => step((x, y, c) => (x.beh_active[i] - y.beh_active[i]) / c * 100);
  const prec = i => step((x, y) => { const s = x.beh_activation[i] - y.beh_activation[i]; return s > 0 ? (x.beh_effective[i] - y.beh_effective[i]) / s * 100 : 0; });
  const rt = ticks.slice(1);
  return [
    card('Comportamento dos motores', `sensores lidos ${fmt(sensors, 1)}`, table),
    card('Tempo ligado', '% das células', lineChart(rt, [{ d: on(8), c: '#ff8a3d' }, { d: on(2), c: '#b48cf0' }, { d: on(7), c: 'var(--ok)' }], { h }), lg([['#ff8a3d', 'queimar'], ['#b48cf0', 'fagocitar'], ['var(--ok)', 'doar']])),
    card('Precisão', '% da ativação com alvo', lineChart(rt, [{ d: prec(8), c: '#ff8a3d' }, { d: prec(2), c: '#b48cf0' }, { d: prec(7), c: 'var(--ok)' }], { h }), lg([['#ff8a3d', 'queimar'], ['#b48cf0', 'fagocitar'], ['var(--ok)', 'doar']])),
  ];
}
let memCv = null;
function drawMembranes(cw, ch, d) {
  if (!memCv) memCv = document.createElement('canvas');
  const pw = Math.round(cw * d), ph = Math.round(ch * d);
  if (memCv.width !== pw || memCv.height !== ph) { memCv.width = pw; memCv.height = ph; }
  const m = memCv.getContext('2d'); m.setTransform(1, 0, 0, 1, 0, 0); m.clearRect(0, 0, pw, ph); m.setTransform(d, 0, 0, d, 0, 0);
  const groups = new Map(), col = F.food_colony, th = F.food_membrane || [];
  const burning = new Set(F.food_burning || []);
  for (let i = 0; i < col.length; i++) { let g = groups.get(col[i]); if (!g) groups.set(col[i], g = []); g.push(i); }
  const rIn = 27 * view.s, light = document.documentElement.dataset.theme === 'light';
  const edge = light ? 'rgba(90,170,40,.9)' : 'rgba(184,239,122,.9)', inner = light ? 'rgba(120,190,90,.14)' : 'rgba(120,200,110,.12)';
  for (const idx of groups.values()) {
    // V6.0.6: só desenha colônia que tem membrana (grupo pequeno não tem).
    if (!idx.some(i => th[i] > 0.5)) continue;
    const sx = [], sy = []; let visible = false;
    for (const i of idx) { const [x, y] = toScreen(F.food[i * 2], F.food[i * 2 + 1]); sx.push(x); sy.push(y); if (x > -60 && y > -60 && x < cw + 60 && y < ch + 60) visible = true; }
    if (!visible) continue;
    m.globalCompositeOperation = 'source-over'; m.fillStyle = edge; m.beginPath();
    // V9.4.0: o trecho queimado afina (metade da grossura) e fica amarelo.
    idx.forEach((i, k) => { const t = th[i]; const w = (t > 0.5 ? 0.6 + t / 5 : 0) * view.s * (burning.has(i) ? 0.5 : 1); m.moveTo(sx[k] + rIn + w, sy[k]); m.arc(sx[k], sy[k], rIn + w, 0, 6.2832); });
    m.fill();
    m.globalCompositeOperation = 'destination-out'; m.beginPath();
    idx.forEach((i, k) => { m.moveTo(sx[k] + rIn, sy[k]); m.arc(sx[k], sy[k], rIn, 0, 6.2832); });
    m.fill();
    if (burning.size) {
      const hot = idx.map((i, k) => [i, k]).filter(([i]) => burning.has(i));
      if (hot.length) {
        m.globalCompositeOperation = 'source-atop'; m.fillStyle = 'rgba(240,200,60,.95)'; m.beginPath();
        hot.forEach(([i, k]) => { const r = rIn + (0.6 + th[i] / 5) * view.s + 2; m.moveTo(sx[k] + r, sy[k]); m.arc(sx[k], sy[k], r, 0, 6.2832); });
        m.fill();
      }
    }
    m.globalCompositeOperation = 'source-over'; m.fillStyle = inner; m.beginPath();
    idx.forEach((i, k) => { m.moveTo(sx[k] + rIn, sy[k]); m.arc(sx[k], sy[k], rIn, 0, 6.2832); });
    m.fill();
  }
  ctx.drawImage(memCv, 0, 0, cw, ch);
}
// V10.0.3: gráfico de rio. Cada faixa é um nó da árvore; altura = fatia da população.
function riverCard(w, ticks, h, card, lg) {
  if (!w.some(s => s.lin_ids && s.lin_ids.some(id => id))) return [];
  const total = {};
  w.forEach(s => (s.lin_ids || []).forEach((id, k) => { if (id) total[id] = (total[id] || 0) + s.lin_alive[k] / Math.max(1, s.population); }));
  const ids = Object.keys(total).map(Number).sort((a, b) => total[b] - total[a]).slice(0, 12).sort((a, b) => a - b);
  const col = id => LEGEND[id]?.color || `hsl(${(id * 137) % 360} 45% 55%)`;
  const code = id => LEGEND[id] ? '#' + LEGEND[id].code : '#?' + id;
  const W = 320, t0 = ticks[0], t1 = ticks[ticks.length - 1] || t0 + 1;
  const X = t => (t - t0) / Math.max(1, t1 - t0) * W;
  const base = w.map(() => 0);
  const shares = id => w.map(s => { const k = (s.lin_ids || []).indexOf(id); return k >= 0 ? s.lin_alive[k] / Math.max(1, s.population) : 0; });
  const layers = ids.map(id => ({ id, d: shares(id) }));
  layers.push({ id: 0, d: w.map((s, i) => Math.max(0, 1 - layers.reduce((a, l) => a + l.d[i], 0))) });
  const paths = layers.map(l => {
    const lo = base.slice(), hi = base.map((b, i) => b + l.d[i]);
    for (let i = 0; i < base.length; i++) base[i] = hi[i];
    const up = hi.map((v, i) => `${X(ticks[i]).toFixed(1)},${(h - v * h).toFixed(1)}`), dn = lo.map((v, i) => `${X(ticks[i]).toFixed(1)},${(h - v * h).toFixed(1)}`).reverse();
    return `<path d="M${up.join('L')}L${dn.join('L')}Z" fill="${l.id ? col(l.id) : 'var(--s4)'}" fill-opacity="${l.id ? .85 : .6}"><title>${l.id ? code(l.id) : 'outros'}</title></path>`;
  }).join('');
  const last = w[w.length - 1];
  const top = (last.lin_ids || []).map((id, k) => [id, last.lin_alive[k]]).filter(([id]) => id).slice(0, 5);
  const svg = `<svg viewBox="0 0 ${W} ${h}" preserveAspectRatio="none" style="height:${h}px">${paths}</svg>`;
  return [card('Linhagens no tempo', 'fatia da população por nó', svg, lg(top.map(([id, n]) => [col(id), `${code(id)} · ${fmt(n / Math.max(1, last.population) * 100, 0)}%`]).concat([['var(--s4)', 'outros']])))];
}
function lineChart(ticks, series, { h = 96, step, bands }) {
  const w = 320, pad = 4, all = series.flatMap(s => s.d).concat(step || []).filter(Number.isFinite);
  if (!all.length || ticks.length < 2) return `<svg viewBox="0 0 ${w} ${h}" style="height:${h}px"></svg>`;
  let mn = Math.min(...all), mx = Math.max(...all); if (mx - mn < 1e-6) mx = mn + 1; const span = mx - mn; mn -= span * 0.08; mx += span * 0.08;
  const t0 = ticks[0], t1 = ticks[ticks.length - 1] || t0 + 1;
  const X = t => pad + (t - t0) / Math.max(1, t1 - t0) * (w - pad * 2), Y = v => h - pad - (v - mn) / (mx - mn) * (h - pad * 2);
  const path = d => d.map((v, i) => `${i ? 'L' : 'M'}${X(ticks[i]).toFixed(1)} ${Y(v).toFixed(1)}`).join('');
  const grid = [0.25, 0.5, 0.75].map(f => `<line x1="0" x2="${w}" y1="${h * f}" y2="${h * f}" stroke="var(--bd)"/>`).join('');
  const stepPath = step ? `<path d="${step.map((v, i) => `${i ? 'H' + X(ticks[i]).toFixed(1) + 'V' : 'M' + X(ticks[i]).toFixed(1) + ' '}${Y(v).toFixed(1)}`).join('')}" stroke="var(--wa)" stroke-dasharray="4 3" fill="none" stroke-width="1.2" vector-effect="non-scaling-stroke"/>` : '';
  const markers = S.events.filter(e => e.tick >= t0 && e.tick <= t1).map(e => { const x = X(e.tick); return `<line x1="${x}" x2="${x}" y1="0" y2="${h}" stroke="var(--wa)" stroke-dasharray="3 3" stroke-opacity=".7"><title>tick ${fmt(e.tick)} · ${esc(e.label)}</title></line><circle cx="${x}" cy="5" r="3" fill="var(--wa)"><title>tick ${fmt(e.tick)} · ${esc(e.label)}</title></circle>`; }).join('');
  const bandSvg = (bands || []).filter(b => (b.t1 ?? t1) >= t0 && b.t0 <= t1).map(b => { const x0 = X(Math.max(b.t0, t0)), x1 = X(Math.min(b.t1 ?? t1, t1)); return `<rect x="${x0}" y="0" width="${Math.max(1, x1 - x0)}" height="${h}" fill="var(--dg)" fill-opacity=".12"><title>${esc(b.label)}</title></rect><line x1="${X(b.t0)}" x2="${X(b.t0)}" y1="0" y2="${h}" stroke="var(--dg)" stroke-dasharray="3 3" vector-effect="non-scaling-stroke"><title>${esc(b.label)}</title></line>`; }).join('');
  DEMO.pending.push({ ticks, series, t0, t1 });
  return `<svg viewBox="0 0 ${w} ${h}" preserveAspectRatio="none" style="height:${h}px">${grid}${bandSvg}${stepPath}${series.map(s => `<path d="${path(s.d)}" stroke="${s.c}" fill="none" stroke-width="1.5" vector-effect="non-scaling-stroke"/>`).join('')}${markers}</svg>`;
}
function histogram(h) {
  const w = 320, b = 14, cap = F?.energy_capacity || 1, counts = new Array(b).fill(0);
  (F?.energies || []).forEach(e => counts[clamp(Math.floor(e / cap * b), 0, b - 1)]++);
  const m = Math.max(...counts, 1), bw = w / b;
  return `<svg viewBox="0 0 ${w} ${h}" preserveAspectRatio="none" style="height:${h}px">${counts.map((k, i) => `<rect x="${i * bw + 1}" y="${h - k / m * (h - 6)}" width="${bw - 2}" height="${k / m * (h - 6)}" rx="2" fill="var(--ac)" fill-opacity=".75"><title>${fmt(i * cap / b)}–${fmt((i + 1) * cap / b)}: ${k}</title></rect>`).join('')}</svg>`;
}
function threadsControl() {
  const max = F?.max_threads || 1, req = F?.threads_requested ?? 1;
  const opts = [[0, 'Auto']].concat([1, 2, 4, 8, 16].filter(n => n < max).map(n => [n, String(n)])).concat(max > 1 ? [[max, String(max)]] : []);
  return `<div class="field"><div class="field-top"><label>Threads de cálculo</label><span class="unit mono" style="margin-left:auto" data-live="threads">em uso: ${fmt(F?.threads ?? 1)} de ${fmt(max)}</span></div>
    <div class="seg">${opts.map(([n, l]) => `<button class="${n === req ? 'on' : ''}" data-act="threads" data-v="${n}">${l}</button>`).join('')}</div>
    <div class="hint">O resultado da simulação é o mesmo com qualquer número de threads; só muda a velocidade. Padrão: 1. Com o tick curto, mais threads podem até atrasar; compare o "Teto de cálculo" acima.</div></div>`;
}
const SAMPLING = [250, 500, 1000, 2000, 5000];
function samplingControl() {
  const cur = F?.telemetry_interval ?? 500;
  return `<div class="field"><div class="field-top"><label>Coleta da demografia</label><span class="unit" style="margin-left:auto">a cada N ticks</span></div>
    <div class="seg">${SAMPLING.map(n => `<button class="${n === cur ? 'on' : ''}" data-act="sampling" data-v="${n}">${fmt(n)}</button>`).join('')}</div></div>`;
}

/* ------------------------------ V8.0.0 · Protocolo de pressão ------------------------------ */
const hhmm = ms => ms ? new Date(ms).toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' }) : '—';
function pressStatus() {
  const p = F?.pressure;
  if (!p) return { t: '—', s: '', c: 'var(--mu)' };
  if (p.estado === 'sol_desligado') return { t: 'SOL DESLIGADO', s: `sem luz (nem a basal) e sem abiogênese · ${fmt(F.food_count)} fitos · religa com ${fmt(p.alvo_fitos)} (de ${fmt(p.fitos_no_corte)} no desligamento)`, c: 'var(--dg)' };
  const sub = p.estavel ? 'simulação estável' : `${p.janelas_ok} de ${p.janelas_exigidas} janelas estáveis · janela atual ${fmt(p.progresso_janela * 100)}%`;
  if (!p.ligado) return { t: 'PROTOCOLO DESLIGADO', s: 'só medindo · ' + sub, c: 'var(--mu)' };
  return { t: 'AGUARDANDO ESTABILIDADE', s: p.estavel ? 'estável: o sol desliga na próxima amostra' : sub, c: p.estavel ? 'var(--ok)' : 'var(--wa)' };
}
function pressLiveHtml() {
  const p = F?.pressure, st = pressStatus(), n = p?.janelas_exigidas || 4, ok = p?.janelas_ok || 0;
  return `<div class="pst" style="border-color:${st.c}"><span class="pdot" style="background:${st.c}"></span><div style="min-width:0"><b style="color:${st.c}">${st.t}</b><small>${st.s}</small></div></div>
    <div class="pbars">${Array.from({ length: n }, (_, i) => `<i style="background:${i < ok ? 'var(--ok)' : 'var(--s4)'}"></i>`).join('')}</div>
    <div class="hint">Janelas estáveis seguidas · ${fmt(p?.cortes?.length || 0)} desligamentos nesta run</div>`;
}
function pressRulesHtml() {
  const p = F?.pressure, e = S.envApplied;
  if (!p || !e) return '';
  const r = [
    [p.janelas_ok >= p.janelas_exigidas, 'Janelas seguidas estáveis', `${p.janelas_ok} / ${p.janelas_exigidas}`],
    [p.desvio_celulas < e.stab_tolerance, 'Variação das células', `${fmt(p.desvio_celulas * 100)}% · máx. ${fmt(e.stab_tolerance * 100)}%`],
    [p.desvio_fitos < e.stab_tolerance, 'Variação dos fitos', `${fmt(p.desvio_fitos * 100)}% · máx. ${fmt(e.stab_tolerance * 100)}%`],
    [p.janelas_coletadas > 0 && p.ultima_celulas >= e.stab_min_cells, 'População mínima', p.janelas_coletadas > 0 ? `${fmt(p.ultima_celulas)} na última janela · agora ${fmt(p.celulas_agora)} · mín. ${fmt(e.stab_min_cells)}` : `coletando 1ª janela · agora ${fmt(p.celulas_agora)} · mín. ${fmt(e.stab_min_cells)}`],
    [p.quieto, 'Sem mudança manual', `${fmt(e.stab_quiet)} janelas`],
  ];
  return `<div class="prules">${r.map(([ok, t, v]) => `<div><span style="color:${ok ? 'var(--ok)' : 'var(--mu2)'}">${ok ? '✓' : '·'}</span><span>${t}</span><span class="mono muted">${v}</span></div>`).join('')}</div>`;
}
function pressRows(cortes) {
  if (!cortes.length) return `<div class="empty">Nenhum desligamento ainda.</div>`;
  return `<div class="ptab"><div class="ph"><span>Nº</span><span>Hora</span><span>Tick</span><span>Células</span><span>Fitos</span><span>Mín. cél.</span><span>Duração</span></div>${cortes.slice().reverse().map(c => `<div><b>${c.numero}º</b><span class="muted">${hhmm(c.unix_ms)}</span><span>${fmt(c.tick)}</span><span>${fmt(c.celulas)}</span><span>${fmt(c.fitos)} → ${c.fim_tick != null ? fmt(c.fitos_fim) : '…'}</span><span style="color:${c.celulas_min <= (S.envApplied?.pressure_brake ?? 10) ? 'var(--dg)' : 'inherit'}">${fmt(c.celulas_min)}</span><span>${c.fim_tick != null ? fmt(c.fim_tick - c.tick) : 'em curso'}</span></div>`).join('')}</div>`;
}
// V10.1.0: a onda das Estações (dois anos), com o ponto de agora.
function waveSvg() {
  const e = S.env || {}, W = 320, H = 90, P = Math.max(1, e.pressure_wave_period || 40000);
  const val = t => Math.min(1, Math.max(0, (e.pressure_wave_mean ?? .6) + (e.pressure_wave_amp ?? .4) * Math.sin(2 * Math.PI * (t % P) / P)));
  const petri = S.mode === 'petri', tick = (petri ? PETRI?.Q?.tick : F?.tick) ?? 0, t0 = tick - (tick % P), pts = [];
  for (let i = 0; i <= 120; i++) { const t = t0 + i / 120 * 2 * P; pts.push(`${(i / 120 * W).toFixed(1)},${(H - 6 - val(t) * (H - 12)).toFixed(1)}`); }
  const nx = ((tick - t0) / (2 * P)) * W, ny = H - 6 - val(tick) * (H - 12);
  const on = !!(petri ? e : (S.envApplied || {})).pressure_wave_on;
  const lbl = (x, t) => `<text x="${x}" y="11" font-size="9" fill="var(--mu)" text-anchor="middle">${t}</text>`;
  return `<svg viewBox="0 0 ${W} ${H}" style="height:${H}px;width:100%">
    <line x1="0" x2="${W}" y1="${H - 6 - (e.pressure_wave_mean ?? .6) * (H - 12)}" y2="${H - 6 - (e.pressure_wave_mean ?? .6) * (H - 12)}" stroke="var(--bd2)" stroke-dasharray="3 3"/>
    ${lbl(W * .125, 'verão')}${lbl(W * .375, 'inverno')}${lbl(W * .625, 'verão')}${lbl(W * .875, 'inverno')}
    <polyline points="${pts.join(' ')}" fill="none" stroke="var(--wa)" stroke-width="1.6"/>
    ${on ? `<circle cx="${nx.toFixed(1)}" cy="${ny.toFixed(1)}" r="4" fill="var(--wa)"/>` : ''}</svg>
    <div class="hint mono">${on ? `agora: ${fmt(val(tick) * 100)}% · tick ${fmt(tick % P)} de ${fmt(P)} no ano` : 'desligado: a curva mostra como ficaria'}</div>`;
}
/* ------------------------------ V13.6.0 · Ciclos do mundo ------------------------------ */
// Estações (sol em onda) e sol que anda, como relógio do próprio mundo.
// V13.6.2: o sol tem um modo (estático ou dinâmico) e modificadores por
// cima (Estações). Os dois blocos valem no Sandbox e na Placa de Petri.
function sunModeBlock() {
  const petri = S.mode === 'petri', dyn = !!S.env?.sun_dynamic;
  const seg = petri && typeof petriLocked === 'function' && petriLocked('env.sun_dynamic') ? petriLockedRow('env.sun_dynamic', 'Modo do sol', '')
    : `<div class="seg ${isDirty('env.sun_dynamic') ? 'dirty' : ''}" data-row="env.sun_dynamic">${[[0, 'Estático'], [1, 'Dinâmico']].map(([v, l]) => `<button class="${(v === 1) === dyn ? 'on' : ''}" data-act="sunMode" data-v="${v}">${l}</button>`).join('')}</div>`;
  return `<div class="grp">Modo do sol</div>
    ${seg}
    <div class="hint">${dyn ? (petri ? 'Dinâmico: a mancha de sol anda pela placa e dá a volta pelas bordas. Sem mancha (raio 0) a luz é igual em todo lugar, então andar não muda nada.' : 'Dinâmico: a luz pintada desliza pelo mapa e dá a volta pelas bordas. O fito que ficou para trás vive até a idade acabar, e a comida vira um rastro atrás da luz.') : (petri ? 'Estático: a luz fica parada onde está (na placa toda, ou na mancha do centro).' : 'Estático: a luz fica onde foi pintada.')}</div>
    ${dyn ? `${slider('env.sun_drift_speed', 'Velocidade', 0, 50, 0.1, 'casas/1k ticks', '<span>uma casa = 40 unidades, um pouco mais que uma célula</span>')}
      ${slider('env.sun_drift_angle', 'Direção', 0, 359, 1, 'graus', '<span>0 = leste · 90 = sul · 180 = oeste · 270 = norte</span>')}` : ''}`;
}
function sunModifiersBlock() {
  return `<div class="grp">Modificadores</div>
    ${toggle('env.pressure_wave_on', 'Estações', 'Por cima do modo do sol: a intensidade sobe e desce em onda (verão, inverno, verão). Funciona com o sol estático ou dinâmico.')}
    ${slider('env.pressure_wave_mean', 'Intensidade média', 0, 100, 1, '%', '', 100, 0)}
    ${slider('env.pressure_wave_amp', 'Amplitude (quanto sobe e desce)', 0, 100, 1, '%', '', 100, 0)}
    ${slider('env.pressure_wave_period', 'Período (um ano = verão + inverno)', 1000, 1000000, 100, 'ticks')}
    <div id="waveBox">${waveSvg()}</div>
    <div class="hint">Intensidade = média + amplitude × seno(2π × tick ÷ período), entre 0% e 100%. Com as Estações ligadas, ela toma o lugar da "Intensidade do sol" acima.</div>`;
}
// Execução › Ciclos do mundo: o gráfico e a estatística (os controles
// ficam em Mundo › Sol).
function ciclosBlock() {
  const e = S.envApplied || {};
  return `<div id="waveBox">${waveSvg()}</div>
    <div class="hint">Sol ${e.sun_dynamic ? `dinâmico (${fmt(e.sun_drift_speed, 1)} casas/1k ticks, ${fmt(e.sun_drift_angle)}°)` : 'estático'} · Estações ${e.pressure_wave_on ? 'ligadas' : 'desligadas'}. Para mudar, vá em <a href="#" data-act="goSol" style="color:var(--ac)">Mundo › Sol</a>.${F?.sun_offset && (F.sun_offset[0] || F.sun_offset[1]) ? ` Deslocamento da luz agora: <span class="mono">${fmt(F.sun_offset[0])}, ${fmt(F.sun_offset[1])}</span>.` : ''}</div>
    ${section('s-ciclos-est', 'Estatística: estações × vida das células', `<div id="cicloStats">${cicloStatsHtml()}</div>`, '', false)}`;
}
// Médias de idade na janela: das amostras que cobrem os dois últimos anos
// (ou as 40 últimas, sem Estações), pela diferença das somas.
function cicloJanela() {
  const all = TEL.samples || [];
  if (all.length < 2) return null;
  let start = all.length - 1;
  // Uma run carregada zera as somas: a janela começa depois do zero.
  while (start > 0 && (all[start - 1].life_deaths ?? 0) <= (all[start].life_deaths ?? 0) && (all[start - 1].life_divisions ?? 0) <= (all[start].life_divisions ?? 0)) start--;
  const e = S.envApplied || {}, P = e.pressure_wave_period || 40000, last = all[all.length - 1];
  let a = start;
  if (e.pressure_wave_on) { while (a < all.length - 2 && last.tick - all[a].tick > 2 * P) a++; }
  else a = Math.max(start, all.length - 41);
  const b = all[a];
  const m = (sum, n) => { const dn = (last[n] ?? 0) - (b[n] ?? 0); return dn > 0 ? ((last[sum] ?? 0) - (b[sum] ?? 0)) / dn : 0; };
  return { t0: b.tick, t1: last.tick, death: m('life_death_age_sum', 'life_deaths'), old: m('life_old_age_sum', 'life_old_deaths'), div: m('life_division_age_sum', 'life_divisions'), first: m('life_first_division_age_sum', 'life_first_divisions'), gene: last.life_gene_mean || 0, deaths: (last.life_deaths ?? 0) - (b.life_deaths ?? 0), from: a };
}
function cicloStatsHtml() {
  const e = S.envApplied || {}, P = Math.max(1, e.pressure_wave_period || 40000), est = P / 2, J = cicloJanela();
  if (!J) return '<div class="hint">Os números aparecem depois das primeiras amostras de telemetria.</div>';
  const per = v => v > 0 ? v / est : 0;
  const tone = r => r <= 0 ? 'var(--mu)' : (r >= 2 && r <= 3 ? 'var(--ok)' : (r >= 1.5 && r <= 4 ? 'var(--wa)' : 'var(--dg)'));
  const big = (label, r, sub) => `<div class="ro wide"><small>${label}</small><b class="mono" style="color:${tone(r)}">${r > 0 ? fmt(r, 2) : '—'}</b><small>${sub}</small></div>`;
  const alvo = J.death > 0 ? Math.round(J.death / 2.5 * 2 / 100) * 100 : 0;
  // Série: estações por vida entre amostras vizinhas (média móvel de 5).
  const all = TEL.samples || [], pts = [];
  for (let i = Math.max(J.from + 5, 5); i < all.length; i++) {
    const x = all[i], y = all[i - 5], dn = (x.life_deaths ?? 0) - (y.life_deaths ?? 0);
    if (dn > 0 && (x.life_deaths ?? 0) >= (y.life_deaths ?? 0)) pts.push([x.tick, ((x.life_death_age_sum - y.life_death_age_sum) / dn) / est]);
  }
  let chart = '';
  if (pts.length > 1) {
    const W = 320, H = 80, t0 = pts[0][0], t1 = pts[pts.length - 1][0], mx = Math.max(4, ...pts.map(p => p[1]));
    const X = t => (t - t0) / Math.max(1, t1 - t0) * W, Y = v => H - 4 - v / mx * (H - 8);
    chart = `<svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" style="height:${H}px;width:100%">
      <rect x="0" width="${W}" y="${Y(3)}" height="${Y(2) - Y(3)}" fill="var(--ok)" fill-opacity=".12"/>
      <polyline points="${pts.map(p => `${X(p[0]).toFixed(1)},${Y(p[1]).toFixed(1)}`).join(' ')}" fill="none" stroke="var(--wa)" stroke-width="1.5" vector-effect="non-scaling-stroke"/></svg>
      <div class="hint">Estações por vida ao longo da run (média móvel de 5 amostras). Faixa verde: de 2 a 3.</div>`;
  }
  return `${e.pressure_wave_on ? '' : '<div class="hint">As Estações estão desligadas: as razões mostram como ficaria com o período escolhido.</div>'}
    <div class="readouts">
      ${ro('Período (um ano)', fmt(P) + ' ticks')}${ro('Uma estação', fmt(est) + ' ticks')}
      ${ro('Idade média ao morrer', J.death > 0 ? fmt(J.death) + ' ticks' : '—')}${ro('Só de velhice', J.old > 0 ? fmt(J.old) + ' ticks' : '—')}
      ${ro('Vida pelo gene (vivas)', J.gene > 0 ? fmt(J.gene) + ' ticks' : '—')}${ro('Idade da mãe ao dividir', J.div > 0 ? fmt(J.div) + ' ticks' : '—')}
      ${ro('Idade na 1ª divisão', J.first > 0 ? fmt(J.first) + ' ticks' : '—')}${ro('Mortes na janela', fmt(J.deaths))}
    </div>
    <div class="readouts">
      ${big('Estações por vida', per(J.death), 'idade média ao morrer ÷ uma estação')}
      ${big('Estações por vida do gene', per(J.gene), 'quanto caberia se ninguém morresse antes da hora')}
      ${big('Estações por geração', per(J.div), 'idade da mãe ao dividir ÷ uma estação')}
    </div>
    ${chart}
    <div class="hint">Janela: tick ${fmt(J.t0)} a ${fmt(J.t1)}${e.pressure_wave_on ? ' (os dois últimos anos)' : ''}. Verde = de 2 a 3 estações, a faixa combinada para premiar a memória. Amarelo = perto disso. Vermelho = longe.</div>
    ${alvo > 0 ? `<div class="row" style="margin-top:6px"><span class="hint" style="flex:1">Para 2,5 estações por vida, o período seria de <b class="mono">${fmt(alvo)}</b> ticks.</span><button class="btn sm" data-act="cicloAlvo" data-v="${alvo}">Usar</button></div>` : ''}`;
}
function tabPressao() {
  const cortes = F?.pressure?.cortes || [];
  const body = `<div class="sec-b" style="padding-top:12px">
      ${toggle('env.pressure_on', 'Cortes brutos de Sol', 'Desliga o sol quando a simulação estabiliza e religa quando sobra o % escolhido de fitos')}
      <div class="hint">As Estações agora são um modificador do sol, em <a href="#" data-act="goSol" style="color:var(--ac)">Mundo › Sol</a> (o gráfico e a estatística ficam em Execução › Ciclos do mundo). As duas coisas podem ficar ligadas juntas: durante um corte o sol fica desligado, e quando ele religa a onda continua de onde estava.</div>
      <div class="field"><div class="field-top"><label>Status da simulação</label></div><div id="pressLive">${pressLiveHtml()}</div></div>
      <div class="field"><div class="field-top"><label>Modelo</label></div><select class="txt psel"><option>Cortes brutos de Sol</option></select></div>
      ${slider('env.pressure_survive', 'Fitos que sobrevivem para religar o sol', 0, 95, 1, '%', '<span>em relação aos fitos no momento do desligamento</span>', 100, 0)}
    </div>
    ${section('pr-regras', 'Regras de estabilidade', `${presetBar('pressao')}<div id="pressRules">${pressRulesHtml()}</div>
      ${slider('env.stab_window', 'Janela de medição', 5000, 1000000, 5000, 'ticks')}
      ${slider('env.stab_windows', 'Janelas seguidas', 2, 12, 1)}
      ${slider('env.stab_tolerance', 'Variação máxima da mediana', 1, 100, 1, '%', '', 100, 0)}
      ${slider('env.stab_min_cells', 'População mínima', 0, 1000, 1, 'células')}
      ${slider('env.stab_quiet', 'Sem mudança manual há', 0, 10, 1, 'janelas')}
      ${slider('env.pressure_brake', 'Freio: religa o sol com células ≤', 0, 200, 1)}
      <div class="hint">Estável = as medianas de células e de fitos das últimas janelas ficam dentro da variação máxima, sem mudança manual recente. Calibrado em 6 gravações (22/11 a 29/11/2026).</div>`, '', false)}
    ${section('pr-hist', 'Desligamentos', `<div id="pressHist">${pressRows(cortes.slice(-8))}</div>`)}`;
  return head('Protocolos de pressão', 'Valem ao aplicar', `<span data-pending="phys">${pendingPill(physPending())}</span><button class="btn sm" data-act="pressFull">${ic('maxim')}Abrir em aba</button>`) + `<div class="side-body">${body}</div>`;
}
function pressSamples() {
  const all = TEL.samples || [], cortes = F?.pressure?.cortes || [];
  if (S.pressWin === 'ult' && cortes.length) {
    const first = cortes[Math.max(0, cortes.length - 10)].tick, last = all.length ? all[all.length - 1].tick : first;
    const from = first - Math.max(20000, (last - first) * 0.08);
    return all.filter(x => x.tick >= from);
  }
  return all;
}
const INC = ['ledger_food', 'ledger_prey', 'ledger_biomass'];
const COST = ['ledger_basal', 'ledger_swim', 'ledger_mental', 'ledger_pheromone', 'ledger_food_sensor', 'ledger_senescence', 'ledger_suction', 'ledger_donation_cost', 'ledger_burn'];
function roiSeries(w) {
  const out = [w.length ? 0 : 0];
  for (let i = 1; i < w.length; i++) {
    const a = w[Math.max(0, i - 5)], b = w[i];
    const g = INC.reduce((t, k) => t + ((b[k] ?? 0) - (a[k] ?? 0)), 0), c = COST.reduce((t, k) => t + ((b[k] ?? 0) - (a[k] ?? 0)), 0);
    out.push(c > 0 ? g / c : out[out.length - 1]);
  }
  return out;
}
function pressFullHtml() {
  const p = F?.pressure, st = pressStatus(), cortes = p?.cortes || [], w = pressSamples();
  const bands = cortes.map(c => ({ t0: c.tick, t1: c.fim_tick, label: `${c.numero}º desligamento · ${hhmm(c.unix_ms)} · tick ${fmt(c.tick)}` }));
  const roi = roiSeries(w), last = w[w.length - 1] || {};
  const kpis = `<div class="kpis pk">${ro('Status', `<span style="color:${st.c}">${st.t}</span>`)}${ro('Desligamentos', fmt(cortes.length))}${ro('Células', fmt(F?.population), '', 'cells')}${ro('Fitos', fmt(F?.food_count), '', 'food')}${ro('ROI (últimas amostras)', fmt(roi[roi.length - 1] ?? 0, 2))}${ro('Velocidade', fmt(F?.tps) + ' ticks/s', '', 'tps')}</div>`;
  let charts = `<div class="empty">Os gráficos aparecem a partir da segunda amostra da demografia.</div>`;
  if (w.length >= 2) {
    const ticks = w.map(x => x.tick), h = 150;
    const card = (t, right, svg) => `<div class="chartcard"><div class="ct"><b>${t}</b><span class="mono">${right}</span></div>${svg}</div>`;
    charts = [
      card('Células', fmt(last.population), lineChart(ticks, [{ d: w.map(x => x.population), c: 'var(--ac)' }], { h, bands })),
      card('Fitoplâncton', fmt(last.phytoplankton ?? 0), lineChart(ticks, [{ d: w.map(x => x.phytoplankton ?? 0), c: 'var(--ok)' }], { h, bands })),
      card('ROI das células (ganho ÷ gasto)', fmt(roi[roi.length - 1] ?? 0, 2), lineChart(ticks, [{ d: roi, c: '#b48cf0' }], { h, bands })),
      card('Energia média', fmt(last.average_energy ?? 0), lineChart(ticks, [{ d: w.map(x => x.average_energy), c: '#e3a14a' }], { h, bands })),
      card('Velocidade', fmt(last.tps ?? 0) + ' ticks/s', lineChart(ticks, [{ d: w.map(x => x.tps ?? 0), c: 'var(--mu)' }], { h, bands })),
      card('Gerações', `máx ${fmt(last.max_generation)}`, lineChart(ticks, [{ d: w.map(x => x.max_generation), c: 'var(--ac)' }, { d: w.map(x => x.average_generation), c: 'var(--mu)' }], { h, bands })),
    ].join('');
  }
  return `<div class="demofull"><div class="demofull-h"><h2>Protocolo de pressão</h2><span class="pill" style="color:${st.c}">${st.t}</span><span class="muted">${st.s}</span><div class="grow"></div>
      <div style="width:300px">${segUI('pressWin', [['ult', 'Últimos 10 desligamentos'], ['tudo', 'Completo']], S.pressWin)}</div><button class="btn" data-act="pressFull">${ic('x')}Fechar</button></div>
    ${kpis}<div class="demogrid" style="margin-top:12px">${charts}</div>
    <div class="chartcard" style="margin-top:12px"><div class="ct"><b>Desligamentos</b><span>faixas vermelhas nos gráficos = sol desligado</span></div>${pressRows(cortes)}</div></div>`;
}
function tabDemografia() {
  const body = `<div class="sec-b" style="padding-top:12px">${demoToolbar()}
    <div class="hint mono">${demoHeader()}</div>${demoKpis()}${demoCharts(false)}</div>`;
  return head('Demografia', `Telemetria da sessão · amostra a cada ${fmt(F?.telemetry_interval ?? 500)} ticks`, `<button class="btn sm" data-act="demoFull">${ic('maxim')}Expandir</button>`) + `<div class="side-body">${body}</div>`;
}

// Edição do mapa ativa: paredes na aba Mapa, sol na aba Física.
const SUN_TOOLS = ['sun', 'shade'];
function editingMap() { const sub = (S.sub || {}).mundo; return S.mapTool !== 'none' && S.tab === 'mundo' && ((sub === 'm-tools' && !SUN_TOOLS.includes(S.mapTool)) || (sub === 'a-sol' && SUN_TOOLS.includes(S.mapTool))); }
// Pincel de luz: raio (unidades do mundo), intensidade máxima e força da borda.
const SUNB = { radius: 600, peak: 0.6, hardness: 0.4 };
// Luz efetiva de uma casa da malha, com a luz basal e a intensidade aplicadas.
function lightOf(v) { const e = S.envApplied, b = e.sun_basal ?? 0.01, I = e.sun_intensity ?? 1; return b + (1 - b) * I * (v / 255); }
function lightAt(wx, wy) { if (!MAP) return 0; const so = F?.sun_offset; if (so && (so[0] || so[1])) { const Wm = MAP.world_width, Hm = MAP.world_height; wx = (((wx - so[0]) % Wm) + Wm) % Wm; wy = (((wy - so[1]) % Hm) + Hm) % Hm; } const x = Math.floor(wx / MAP.world_width * MAP.width), y = Math.floor(wy / MAP.world_height * MAP.height); if (x < 0 || y < 0 || x >= MAP.width || y >= MAP.height) return 0; return lightOf(MAP.sun[y * MAP.width + x]); }
const HEAT = [[18, 24, 70], [40, 80, 190], [80, 170, 210], [240, 200, 70], [255, 250, 225]];
function heatColor(t) { t = clamp(t, 0, 1) * (HEAT.length - 1); const i = Math.min(HEAT.length - 2, Math.floor(t)), f = t - i, a = HEAT[i], b = HEAT[i + 1]; return [0, 1, 2].map(k => Math.round(a[k] + (b[k] - a[k]) * f)); }

/* ------------------------------ Tema dia / noite ------------------------------ */
// O escuro de sempre é o modo noturno; o claro é o modo dia. Tudo que for
// desenhado precisa usar as variáveis de tema (CSS) ou ARENA (canvas).
const ARENA = { bg: '#121518', grid: 'rgba(255,255,255,.025)', bd: '#2a3036' };
function setTheme(t) {
  S.theme = t === 'light' ? 'light' : 'dark';
  document.documentElement.dataset.theme = S.theme;
  try { localStorage.setItem('ngu-theme', S.theme); } catch { }
  const cs = getComputedStyle(document.documentElement);
  ARENA.bg = cs.getPropertyValue('--arena').trim() || ARENA.bg;
  ARENA.grid = cs.getPropertyValue('--arena-grid').trim() || ARENA.grid;
  ARENA.bd = cs.getPropertyValue('--arena-bd').trim() || ARENA.bd;
}

/* ------------------------------ Behavior Spotter ------------------------------ */
// Rastreio de uma fagocitose: { predator, prey }. A câmera segue o predador.
const SPOT = { track: null, idx: -1, lastRender: 0 };
function tabSpotter() {
  const list = F?.spotter || [], ended = (F?.spotter_ended || []).slice().reverse();
  const on = !!F?.spotter_pause;
  const row = (p, i) => {
    const tracked = SPOT.track && SPOT.track.predator === p.predator && SPOT.track.prey === p.prey;
    return `<div class="li ${tracked ? 'on' : ''}"><span class="sw-c" style="background:#e5484d"></span><div class="meta"><b class="mono">#${p.predator} puxando #${p.prey}</b><small>raio ${fmt(p.ratio, 2)}× · força ${fmt(p.force, 2)} · há ${fmt(p.since)} ticks</small></div><button class="btn sm ${tracked ? 'pri' : ''}" data-act="spotGo" data-v="${i}">${ic('target')}Ir até</button></div>`;
  };
  const body = `
    ${section('sp-fag', 'Fagocitose', `
      <div class="li"><div class="meta"><b>Pausar ao encontrar</b><small>pausa no primeiro tick com uma célula puxando outra; enquanto ligado, fica pausado</small></div><button class="btn sm ${on ? 'pri' : ''}" data-act="spotPause">${on ? 'Ligado' : 'Desligado'}</button></div>
      <div class="row"><b class="mono">${fmt(list.length)} em curso</b><div class="grow"></div><button class="btn sm" data-act="spotNext" ${list.length ? '' : 'disabled'}>Próxima${ic('right')}</button></div>
      ${list.length ? `<div class="list">${list.map(row).join('')}</div>` : '<div class="hint">Nenhuma fagocitose acontecendo agora. Ligue "Pausar ao encontrar" e deixe rodar.</div>'}
      ${SPOT.track ? `<div class="hint">Rastreando #${SPOT.track.predator} → #${SPOT.track.prey}. A câmera segue o predador.</div>` : ''}
    `)}
    ${section('sp-fim', 'Terminaram há pouco', ended.length ? `<div class="list">${ended.map(e => `<div class="li"><div class="meta"><b class="mono">#${e.predator} → #${e.prey}</b><small>${e.outcome} · tick ${fmt(e.tick)}</small></div></div>`).join('')}</div>` : '<div class="hint">Ainda nenhuma.</div>')}`;
  return head('Behavior Spotter', 'Achar comportamentos acontecendo') + `<div class="side-body">${body}</div>`;
}
function spotGo(p) {
  if (!p) return;
  SPOT.track = { predator: p.predator, prey: p.prey };
  S.selected = p.predator; S.follow = true; send({ type: 'select', id: p.predator });
  cam.zoom = Math.max(cam.zoom, 8); cam.cx = p.x; cam.cy = p.y;
  renderStage(); renderPanel();
}
function spotUpdate() {
  // Fim da puxada rastreada: mostra o desfecho e solta a câmera.
  if (SPOT.track && F) {
    const live = (F.spotter || []).some(p => p.predator === SPOT.track.predator && p.prey === SPOT.track.prey);
    if (!live) {
      const end = (F.spotter_ended || []).find(e => e.predator === SPOT.track.predator && e.prey === SPOT.track.prey);
      if (end || !F.paused) {
        say(`Fagocitose #${SPOT.track.predator} → #${SPOT.track.prey}: ${end ? end.outcome : 'terminou'}`, !!end && end.outcome === 'capturada');
        SPOT.track = null; S.follow = false; renderStage();
      }
    }
  }
  // Pausou por causa do detector: aponta para a primeira ocorrência.
  if (F?.spotter_pause && F.paused && !SPOT.track && F.spotter?.length) { SPOT.idx = 0; spotGo(F.spotter[0]); }
  const now = performance.now();
  if (S.tab === 'spotter' && now - SPOT.lastRender > 400) { SPOT.lastRender = now; renderPanel(); }
}
// V12.0.2: o que o ASCII desenha por cima, em caracteres (colônia aberta e sob o
// mouse, célula sob o mouse, Spotter, flags, pincel e fantasma de inserção).
function asciiOverlay(ghost, hoverCellIdx) {
  const o = { colonySel: isCol() && !S.collapsed && S.colonySel != null ? S.colonySel : null, colonyHover: S.hoverColony ? S.hoverColony.id : null,
    hoverCell: hoverCellIdx >= 0 ? F.ids[hoverCellIdx] : null, flags: S.flags || [], spotter: [], tool: null };
  if (F.spotter && F.spotter.length) {
    const showAll = F.spotter_pause || S.tab === 'spotter';
    const pos = id => { const i = cellIndex(id); return i >= 0 ? [F.xs[i], F.ys[i], F.radii[i]] : null; };
    for (const p of F.spotter) {
      const tracked = !!(SPOT.track && SPOT.track.predator === p.predator && SPOT.track.prey === p.prey);
      if (!showAll && !tracked) continue;
      o.spotter.push({ tracked, predator: pos(p.predator), prey: pos(p.prey) || [p.x, p.y, p.prey_radius] });
    }
  }
  if (ghost) o.tool = { kind: 'insert', x: mouse.x, y: mouse.y, r: ghost.r, ok: ghost.ok, fito: ghost.fito };
  else if (editingMap() && mouse.inside && MAP) {
    if (SUN_TOOLS.includes(S.mapTool)) o.tool = { kind: S.mapTool, x: mouse.x, y: mouse.y, r: Math.max(3, SUNB.radius * view.s), r2: Math.max(2, SUNB.radius * SUNB.hardness * view.s) };
    else o.tool = { kind: S.mapTool === 'eraser' ? 'eraser' : 'wall', x: mouse.x, y: mouse.y, r: Math.max(3, (S.brush + 0.5) * (MAP.world_width / MAP.width) * view.s) };
  }
  return o;
}
function drawSpotter() {
  if (!F?.spotter?.length) return;
  const showAll = F.spotter_pause || S.tab === 'spotter';
  const pulse = 1 + 0.12 * Math.sin(performance.now() / 180);
  ctx.strokeStyle = '#e5484d'; ctx.lineWidth = 2;
  for (const p of F.spotter) {
    const tracked = SPOT.track && SPOT.track.predator === p.predator && SPOT.track.prey === p.prey;
    if (!showAll && !tracked) continue;
    const [sx, sy] = toScreen(p.x, p.y);
    const r = Math.max(12, p.prey_radius * 1.3 * view.s) * pulse;
    ctx.globalAlpha = tracked ? 1 : 0.85;
    ctx.beginPath(); ctx.arc(sx, sy, r, 0, 6.283); ctx.stroke();
  }
  ctx.globalAlpha = 1;
}

// V12.0.3: medição do desenho da arena, Clássico × ASCII, e do frame × ascii_frame.
const DRAWLOG = { on: false, ms: [] };
let BENCH = { running: false, step: '', res: null };
const median = a => { if (!a.length) return 0; const b = [...a].sort((x, y) => x - y); return b[b.length >> 1]; };
const pct = (a, p) => { if (!a.length) return 0; const b = [...a].sort((x, y) => x - y); return b[Math.min(b.length - 1, Math.floor(b.length * p))]; };
async function drawBench() {
  if (BENCH.running || !F) return;
  if (F.headless) { say('Ligue o desenho da arena para medir', false); return; }
  const was = S.visual, secs = 3, wait = ms => new Promise(r => setTimeout(r, ms));
  BENCH = { running: true, step: '', res: null }; renderPanel();
  const res = { visual: {}, ipc: {} };
  try {
    for (const v of ['classico', 'ascii']) {
      BENCH.step = `desenhando ${v === 'ascii' ? 'ASCII' : 'Clássico'}…`; renderPanel();
      S.visual = v; renderStage(); await wait(400);
      DRAWLOG.ms = []; DRAWLOG.on = true; const t0 = performance.now();
      await wait(secs * 1000);
      DRAWLOG.on = false; const dt = (performance.now() - t0) / 1000, ms = DRAWLOG.ms;
      res.visual[v] = { fps: ms.length / dt, med: median(ms), p95: pct(ms, 0.95), n: ms.length };
    }
    S.visual = was; renderStage();
    BENCH.step = 'medindo frame × ascii_frame…'; renderPanel();
    const d = window.devicePixelRatio || 1, cw = cv.width / d, ch = cv.height / d;
    const [a0, b0] = toWorld(0, 0), [a1, b1] = toWorld(cw, ch), [cW, cH] = NGU_ASCII.cell();
    const args = { x0: a0, y0: b0, x1: a1, y1: b1, cols: Math.ceil(cw / cW), rows: Math.ceil(ch / cH) };
    const ipc = async (fn) => { const t = [], size = []; let last = null; for (let i = 0; i < 15; i++) { const s0 = performance.now(); last = await fn(); t.push(performance.now() - s0); if (i === 0) size.push(JSON.stringify(last).length); } return { ms: median(t), kb: size[0] / 1024, last }; };
    res.ipc.frame = await ipc(() => invoke('frame'));
    try { res.ipc.ascii = await ipc(() => invoke('ascii_frame', args)); res.ipc.ascii.micros = res.ipc.ascii.last.micros; res.ipc.ascii.grid = args.cols + '×' + args.rows; }
    catch (err) { res.ipc.ascii = { err: String(err) }; }
    res.ipc.frame.last = null; if (res.ipc.ascii) res.ipc.ascii.last = null;
    res.ctx = { cells: F.ids.length, food: F.food.length / 2, size: Math.round(cw) + '×' + Math.round(ch), level: NGU_ASCII.levelName(asciiScale()) };
    BENCH.res = res;
  } finally { DRAWLOG.on = false; S.visual = was; BENCH.running = false; BENCH.step = ''; renderStage(); renderPanel(); }
}
function benchBlock() {
  const r = BENCH.res, f1 = v => fmt(v, 1);
  const btn = `<button class="btn sm" data-act="drawBench" ${BENCH.running ? 'disabled' : ''}>${ic('bolt')}${BENCH.running ? esc(BENCH.step || 'medindo…') : r ? 'Medir de novo' : 'Medir desenho (≈ 7 s)'}</button>`;
  if (!r) return btn + `<div class="hint">Desenha 3 s em cada visual com a câmera de agora e compara quadros/s e tempo de desenho. Depois mede o frame completo contra o frame rasterizado pelo motor (ascii_frame), só leitura.</div>`;
  const c = r.visual.classico, a = r.visual.ascii, i = r.ipc;
  return btn + `<table class="res mono" style="margin-top:8px;font-size:11.5px"><tr><th></th><th>Clássico</th><th>ASCII</th></tr>
    <tr><td>quadros/s</td><td>${f1(c.fps)}</td><td>${f1(a.fps)}</td></tr>
    <tr><td>desenho, mediana</td><td>${f1(c.med)} ms</td><td>${f1(a.med)} ms</td></tr>
    <tr><td>desenho, pior 5%</td><td>${f1(c.p95)} ms</td><td>${f1(a.p95)} ms</td></tr></table>
    <table class="res mono" style="margin-top:6px;font-size:11.5px"><tr><th>leitura do motor</th><th>tamanho</th><th>tempo</th></tr>
    <tr><td>frame</td><td>${f1(i.frame.kb)} KB</td><td>${f1(i.frame.ms)} ms</td></tr>
    <tr><td>ascii_frame ${i.ascii.grid || ''}</td><td>${i.ascii.err ? '—' : f1(i.ascii.kb) + ' KB'}</td><td>${i.ascii.err ? esc(i.ascii.err) : f1(i.ascii.ms) + ' ms (motor ' + fmt(i.ascii.micros) + ' µs)'}</td></tr></table>
    <div class="hint">Arena ${r.ctx.size} · ${fmt(r.ctx.cells)} células · ${fmt(r.ctx.food)} fitos · nível ASCII ${r.ctx.level}. Compare só medições da mesma sessão e com a mesma câmera.</div>`;
}
function tabCamadas() {
  const chemOpts = ['PG', 'PF', 'C0', 'C1', 'C2', 'C3', 'C4', 'C5', 'C6', 'C7', 'PC'].concat(isAscii() ? [] : ['Todos']);
  const body = `
    ${section('l-visual', 'Visual da arena', `
      <div class="seg"><button class="${isAscii() ? '' : 'on'}" data-act="visual" data-v="classico">Clássico</button><button class="${isAscii() ? 'on' : ''}" data-act="visual" data-v="ascii">ASCII</button></div>
      <div class="hint">Tecla A alterna. No ASCII, o mapa químico vira um modo: um químico por vez, fundo na cor dele e células em cor de contraste. No PG, o matiz é a assinatura e a força da cor é a intensidade.</div>
    `)}
    ${section('l-bench', 'Medir desenho', benchBlock(), '', false)}
    ${section('l-world', 'Mundo', `
      ${toggle('flow', 'Vetores da corrente', 'Direção do fluxo; tamanho visual fixo', true)}
      ${toggle('sun', 'Intensidade da luz', 'Escala de cores da luz efetiva, com o valor sob o mouse', true)}
      ${toggle('cones', 'Cones dos sensores', 'Alcance visual de cada célula', true)}
      ${toggle('conflicts', 'Conflitos de densidade', 'Células abaixo do espaço mínimo', true)}
      ${toggle('biomass', 'Biomassa', 'Bolotas marrons (presas em colônias com contorno escuro)', true)}
    `)}
    ${section('l-chem', 'Mapa químico instantâneo', `
      ${toggle('chem', 'Mostrar mapa químico', 'Reconstruído a cada tick', true)}
      <div class="field"><div class="field-top"><label>Substância</label><span class="unit mono" style="margin-left:auto" data-live="peak">${F?.chem ? 'pico ' + fmt(F.chem.max, 2) + ' ppm' : ''}</span></div>
        <div class="seg" style="flex-wrap:wrap">${chemOpts.map(o => `<button style="flex:0 0 auto" class="${S.layers.chemSel === o ? 'on' : ''}" data-act="chemSel" data-v="${o}">${o}</button>`).join('')}</div></div>
    `)}
    ${section('l-future', 'Clima', `<div class="hint">Temperatura e umidade entram aqui quando existirem no motor.</div>`)}`;
  return head('Camadas', 'Só muda a visualização · vale na hora') + `<div class="side-body">${body}</div>`;
}

/* ------------------------------ Gavetas e modais ------------------------------ */
function renderLayer() {
  const L = $('#layer');
  // V13.3.0: a gaveta do preset global pode ter um modal por cima; redesenhar
  // a mesma camada não refaz a animação nem perde a rolagem.
  const key = `${S.drawer || ''}|${S.modal || ''}`, same = renderLayer.last === key, sameDrawer = (renderLayer.last || '').split('|')[0] === (S.drawer || '');
  const keep = L.querySelector('.drawer-b')?.scrollTop || 0;
  let h = '';
  if (S.drawer) h += `<div class="scrim ${sameDrawer ? 'noanim' : ''}" data-act="closeLayer">${drawerContent(S.drawer)}</div>`;
  if (S.modal && (!S.drawer || S.drawer === 'global')) h += `<div class="scrim ${same ? 'noanim' : ''}" data-act="closeLayer">${modalContent(S.modal)}</div>`;
  L.innerHTML = h;
  renderLayer.last = key;
  const db = L.querySelector('.drawer-b'); if (db && sameDrawer) db.scrollTop = keep;
}
function individualDrawer() {
  const v = VIEW;
  if (!v) return `<div class="drawer" data-stop="1"><div class="drawer-h"><div style="flex:1"><h3>Indivíduo</h3><p>Carregando…</p></div><button class="btn icon ghost" data-act="closeLayer">${ic('x')}</button></div></div>`;
  const d = { slots: new Array(TOPO.slot_count).fill(0), active: v.active, wires: v.wires.map(([a, b, w]) => [a, b, w, w / 4]), channels: v.genome_map?.channels, genome_map: v.genome_map };
  const when = v.created_at ? new Date(v.created_at * 1000).toLocaleString('pt-BR') : null;
  return `<div class="drawer" data-stop="1"><div class="drawer-h"><span class="cdot" style="background:${esc(v.color)};margin-top:2px"></span><div style="flex:1"><h3>${esc(v.name)}</h3><p>${esc(v.description)}</p></div><button class="btn icon ghost" data-act="closeLayer">${ic('x')}</button></div>
    <div class="drawer-b">
      <div class="readouts">${ro('Origem', esc(v.origin), 'wide')}${v.generation != null ? ro('Geração', fmt(v.generation)) : ''}${ro('Conexões ativas', fmt(v.connections))}${when ? ro('Salvo em', when, 'wide') : ''}${ro('Cor genética', esc(v.color))}</div>
      <div class="hint">Fiação do genoma (os sinais aparecem quando a célula está viva na arena).</div>
      ${neuralNet(d)}
      <div class="hint">${v.last_hour_reproduction ? 'Tem a <b>reprodução de última hora</b>: o sensor de idade (Id) liga o motor Reproduzir perto do fim da vida.' : 'Ainda não tem a reprodução de última hora (Id → Reproduzir).'}</div>
      <div class="legend"><span><i style="background:var(--ok)"></i>peso positivo</span><span><i style="background:var(--dg)"></i>negativo</span><span><i style="background:var(--s4)"></i>nó inativo</span><span><i style="background:none;border-top:1px dashed var(--mu2);border-radius:0;height:0;margin-top:5px"></i>ligação inerte</span><span>passe o mouse num nó para ver o nome</span></div>
      ${genomeDisclosure(v.genome, v.genome_map)}
    </div>
    <div class="drawer-f">${v.saved ? `<button class="btn danger ghost" data-act="askDelete" style="margin-right:auto">Apagar do banco</button>` : '<span class="muted" style="margin-right:auto">embutido · não pode ser apagado</span>'}${!v.last_hour_reproduction ? `<button class="btn" data-act="addUrgency" data-v="${esc(v.key)}" title="Cria uma cópia no banco com Id → Reproduzir">Adicionar reprodução de última hora</button>` : ''}<button class="btn" data-act="closeLayer">Fechar</button><button class="btn pri" data-act="useInd" data-v="${esc(v.key)}">Usar como população inicial</button></div></div>`;
}
function drawerContent(d) {
  if (d === 'individual') return individualDrawer();
  if (d === 'global') return libGlobalDrawer();
  if (d === 'runs') return `<div class="drawer" data-stop="1"><div class="drawer-h"><div style="flex:1"><h3>Estado da sessão</h3><p>Salvar e carregar runs completas (.ngurun).</p></div><button class="btn icon ghost" data-act="closeLayer">${ic('x')}</button></div>
    <div class="drawer-b">${runsBlock()}</div>
    <div class="drawer-f"><button class="btn" data-act="closeLayer">Fechar</button></div></div>`;
  return '';
}
function modalContent(m) {
  if (m === 'lib') return libModal();
  if (m === 'phytoIns') return phytoModal();
  const shell = (t, p, f) => `<div class="modal" data-stop="1"><div class="modal-b"><h3>${t}</h3>${p}</div><div class="modal-f">${f}</div></div>`;
  if (m === 'restart') return shell('Reiniciar a sessão?', `<p>A run atual (tick ${fmt(F?.tick)}) será descartada e uma nova começa com as condições iniciais${initPending().length ? ' editadas' : ''} e o mapa do editor.</p><p>Nesta versão ainda não dá para salvar a run antes.</p>`, `<button class="btn ghost" data-act="closeLayer">Cancelar</button><button class="btn pri" data-act="restart">Reiniciar</button>`);
  if (m === 'saveInd') {
    const d = F?.detail;
    if (!d) return shell('Salvar indivíduo', '<p>A célula selecionada não está mais viva.</p>', `<button class="btn" data-act="closeLayer">Fechar</button>`);
    return shell('Salvar indivíduo no banco', `<p>O genoma da célula #${d.id} (geração ${fmt(d.generation)}) fica guardado no banco e aparece em <b>Sessão › População inicial</b>, inclusive nas próximas versões.</p>
      <div class="field"><div class="field-top"><label>Nome</label></div><input class="txt" id="saveName" maxlength="60" value="Célula #${d.id} · gen ${d.generation}"></div>`,
      `<button class="btn ghost" data-act="closeLayer">Cancelar</button><button class="btn pri" data-act="saveInd" data-v="${d.id}">${ic('save')}Salvar</button>`);
  }
  if (m === 'delInd') return shell('Apagar indivíduo?', `<p>“${esc(VIEW?.name || '')}” será removido do banco. Runs em andamento não mudam.</p><p>Esta ação não pode ser desfeita.</p>`, `<button class="btn ghost" data-act="closeLayer">Cancelar</button><button class="btn danger" data-act="deleteInd" data-v="${esc(VIEW?.key || '')}">Apagar</button>`);
  if (m === 'demoAdd') {
    const k = S.demoAddK, isLine = k && DEMO.ser[k];
    const inPanel = new Set(demoLayout().flatMap(e => e.ks));
    const list = DEMO.all.map(x => `<button class="choice ${x === k ? 'on' : ''}" data-act="demoAddPick" data-v="${esc(x)}" style="padding:7px 10px"><span style="flex:1"><b>${esc(x)}</b><small>${DEMO.ser[x] ? 'ao longo do tempo' : 'tabela ou distribuição'}${inPanel.has(x) ? ' · já está no painel' : ''}</small></span></button>`).join('');
    const kinds = !k ? '<div class="hint">Escolha a estatística à esquerda; aqui aparecem os jeitos de mostrar.</div>' : isLine ? `<div class="choices"><button class="choice ${!S.demoAddArea ? 'on' : ''}" data-act="demoAddArea" data-v="0"><span><b>Linha</b><small>valor ao longo dos ticks</small></span></button><button class="choice ${S.demoAddArea ? 'on' : ''}" data-act="demoAddArea" data-v="1"><span><b>Área</b><small>linha preenchida: bom para volume</small></span></button></div>` : '<div class="choices"><button class="choice on"><span><b>Como hoje</b><small>tabela ou histograma, com os valores</small></span></button></div>';
    return `<div class="modal" style="width:720px"><div class="modal-b"><h3>Qual estatística entra aqui?</h3><div style="display:grid;grid-template-columns:1fr 1fr;gap:14px;max-height:60vh;overflow:auto"><div class="choices">${list}</div><div>${kinds}</div></div></div><div class="modal-f"><button class="btn ghost" data-act="closeLayer">Cancelar</button><button class="btn ${k ? 'pri' : ''}" data-act="demoAddOk" ${k ? '' : 'disabled'}>Adicionar</button></div></div>`;
  }
  if (m === 'headless') return shell('Ativar execução headless?', `<p>A simulação continua, mas a arena deixa de ser desenhada e o motor para de enviar o mundo para a tela. Você verá tick, população e ticks/s.</p><p>Use para medir o teto de cálculo; o estado biológico continua o mesmo.</p>`, `<button class="btn ghost" data-act="closeLayer">Cancelar</button><button class="btn pri" data-act="headlessOn">${ic('bolt')}Ativar</button>`);
  return '';
}

/* ------------------------------ Palco: overlays ------------------------------ */
function renderStage() {
  const ov = $('#stageOverlay');
  if (S.mode === 'petri') { petriStage(ov); return; }
  if (S.mode === 'lab') {
    ov.innerHTML = `<div class="lab"><div class="lab-in"><h1>Viveiro · laboratório de experimentos</h1><p class="lead">Campanhas offline em paralelo, sem renderizar durante o cálculo. Cada mundo grava configuração, resultado e replay.</p>
      <div class="cards3">
        <button class="bigcard" disabled>${ic('shuffle')}<b>Varredura de seeds aleatórias</b><span>Mesmo ambiente; vários começos aleatórios.</span></button>
        <button class="bigcard" disabled>${ic('storm')}<b>Estressar uma seed por ambiente</b><span>Uma condição inicial; o meio varia dentro de faixas.</span></button>
        <button class="bigcard" disabled>${ic('folder')}<b>Simulações salvas</b><span>Abrir, reproduzir ou duplicar campanhas.</span></button>
      </div>
      <div class="soon" style="margin-top:16px"><b>O Viveiro chega numa próxima versão.</b> O layout já está reservado aqui; as campanhas ainda rodam no executável <span class="mono">laboratorio_experimentos</span> do código-fonte.</div></div></div>`;
    $('#layerChips').innerHTML = ''; $('#camCtl').innerHTML = ''; $('#stageBanner').innerHTML = ''; return;
  }
  if (F?.headless) {
    ov.innerHTML = `<div class="headless"><div class="hl-card"><h3>Execução headless</h3><div class="muted">Cálculo ativo sem desenhar a arena nem copiar o mundo para a tela.</div>
      <div class="hl-big">${ro('Tick', fmt(F.tick), '', 'tick')}${ro('População', fmt(F.population), '', 'cells')}${ro('Ticks/s', fmt(F.tps), '', 'tps')}</div>
      <div class="hint" style="margin-bottom:14px">O limite de velocidade da interface está suspenso para mostrar o teto de cálculo.</div>
      <div class="row"><button class="btn" data-act="pause">${ic(F.paused ? 'play' : 'pause')}${F.paused ? 'Retomar' : 'Pausar'}</button><div class="grow"></div><button class="btn pri" data-act="headlessOff">Voltar à visualização <span class="kbd">Esc</span></button></div></div></div>`;
    return;
  }
  if (S.pressFull) {
    ov.innerHTML = pressFullHtml();
  } else if (S.demoFull) {
    ov.innerHTML = `<div class="demofull"><div class="demofull-h"><h2>Demografia da sessão</h2><span class="muted mono">${demoHeader()}</span><div class="grow"></div><button class="btn" data-act="demoFull">${ic('x')}Fechar</button></div><div style="max-width:900px;margin-bottom:12px">${demoToolbar()}</div>
      <div class="demogrid">${demoKpis()}${demoCharts(true)}</div></div>`;
  } else ov.innerHTML = '';
  let b = '';
  if (S.insert) b = `<div class="banner">${ic('plus')}<span>Inserindo <b>${S.insertKind === 'fito' ? 'fitoplâncton' : 'célula ' + esc(insName())}</b> · cada clique insere um · clique direito sai</span><span class="pill ac">${fmt(S.insertCount || 0)} inseridas</span><span class="kbd">Esc</span><button class="btn sm ghost" data-act="insert">Sair</button></div>`;
  else if (editingMap()) b = `<div class="banner wa">${ic(S.mapTool === 'shade' ? 'sun' : S.mapTool)}<span>Editando mapa · ${{ wall: 'Parede', eraser: 'Borracha', sun: 'Pincel de luz', shade: 'Sombra' }[S.mapTool]}${SUN_TOOLS.includes(S.mapTool) ? ` · raio ${fmt(SUNB.radius)} u · pico ${fmt(SUNB.peak * 100)}% · força ${fmt(SUNB.hardness * 100)}%` : ' · raio ' + S.brush}</span>${F?.map_dirty ? '<button class="btn sm warn" data-act="mapApply">Aplicar mapa</button>' : ''}<button class="btn sm ghost" data-act="tool" data-v="none">Sair</button></div>`;
  $('#stageBanner').innerHTML = b;
  renderChips();
  $('#camCtl').innerHTML = `<button class="btn sm ${S.follow ? 'pri' : ''}" data-act="follow" title="Seguir célula selecionada">${ic('target')}Seguir</button><button class="btn sm" data-act="fit">${ic('fit')}Encaixar</button><button class="btn sm" data-act="visual" style="${isAscii() ? 'color:var(--ac);border-color:var(--ac)' : ''}" title="Desenho da arena: clássico ou ASCII (V12)"><span class="mono">${isAscii() ? 'ASCII' : 'Clássico'}</span></button><span class="pill mono" style="height:26px;background:var(--ov)">${isAscii() ? NGU_ASCII.levelName(asciiScale()) : Math.round(cam.zoom * 100) + '%'}</span>`;
}
function renderChips() {
  if (S.mode === 'petri') return;
  const L = S.layers, chips = [];
  if (L.chem) chips.push(`<span class="pill">mapa químico · ${L.chemSel}${F?.chem ? ` · pico ${fmt(F.chem.max, 2)} ppm` : ''}</span>`);
  if (L.flow) chips.push(`<span class="pill">corrente · ${S.envApplied.flow_preset}</span>`);
  if (L.sun) chips.push(`<span class="pill">iluminação</span>`);
  if (L.cones) chips.push(`<span class="pill">cones</span>`);
  if (L.conflicts) chips.push(`<span class="pill dg">conflitos</span>`);
  if (F?.pressure?.ligado) chips.push(F.pressure.estado === 'sol_desligado' ? `<span class="pill dg">protocolo · sol desligado</span>` : `<span class="pill">protocolo · aguardando estabilidade</span>`);
  $('#layerChips').innerHTML = chips.join('');
}

/* ------------------------------ Barra de status ------------------------------ */
function renderStatus() {
  const m = S.msg ? `<span class="msg ${S.msg.ok ? 'ok' : ''}" style="${S.msg.ok === false ? 'color:var(--dg)' : ''}">${esc(S.msg.text)}</span>` : '';
  const ep = envPending().length;
  $('#status').innerHTML = `<span class="mono" data-live="pubhz">pub. ${fmt(F?.publish_hz)} Hz</span><span class="mono" data-live="fps">${fps} FPS</span>${ep ? `<span style="color:var(--wa)">${ep} ${ep === 1 ? 'alteração não aplicada' : 'alterações não aplicadas'}</span>` : ''}${S.insert ? '<span style="color:var(--ac)">inserção armada</span>' : ''}${m}
     <span class="proto"><span class="kbd">Espaço</span> pausa · <span class="kbd">1–7</span> velocidade · <span class="kbd">[ ]</span> células · <span class="kbd">Esc</span> cancela</span>`;
}
function say(text, ok = true) { S.msg = { text, ok }; renderStatus(); clearTimeout(say.t); say.t = setTimeout(() => { S.msg = null; renderStatus(); }, 5000); }
function renderAll() { renderTop(); renderRail(); renderPanel(); renderStage(); renderLayer(); renderStatus(); }

/* ------------------------------ Ações ------------------------------ */
const ACT = {
  // V11.0.0: desenho da arena no cabeçalho (headless sem confirmação).
  drawToggle() { send({ type: 'headless', value: !F?.headless }); },
  petriSoon() { say('A Placa de Petri chega na V11.1.0'); },
  // V11.0.0: botão "voltar" do mouse. Fecha camada aberta; senão volta um nível no painel.
  back() {
    if (S.modal || S.drawer) { S.modal = null; S.drawer = null; renderLayer(); return; }
    if (S.sub && S.sub[S.tab]) { S.sub[S.tab] = null; S.mapTool = 'none'; if (S.tab === 'seres') sendColonyPanel(); renderPanel(); renderStage(); return; }
    const prev = (S.navHist || []).pop();
    if (prev && prev !== S.tab) { S.tab = prev; S.collapsed = false; S.mapTool = 'none'; sendColonyPanel(); renderRail(); renderPanel(); renderStage(); }
  },
  presetSave(sec) {
    const name = ((S.presetName || {})[sec] || '').trim(); if (!name) { say('Dê um nome ao preset', false); return; }
    const pick = PRESET_SECTIONS[sec];
    const valores = sec === 'simulacao' ? { ...S.env } : Object.fromEntries(Object.entries(S.env).filter(([k]) => pick(k)));
    send({ type: 'env_preset_save', secao: sec, name, valores, init: sec === 'simulacao' ? { ...S.init } : null });
    S.presetBase = S.presetBase || {}; S.presetBase[sec] = { snap: presetSnap(sec) };
    setTimeout(refreshStorage, 500);
  },
  presetPicked(sec) { const list = STORE.data?.presets?.[sec] || []; const want = (S.presetSel || {})[sec]; return list.some(p => p.file === want) ? want : list[0]?.file; },
  presetLoad(sec) { const file = ACT.presetPicked(sec); if (file) { S.presetPending = S.presetPending || {}; S.presetPending[sec] = file; send({ type: 'env_preset_load', secao: sec, file }); } },
  presetDelete(sec) { const file = ACT.presetPicked(sec); if (!file) return; if (S.delArm !== 'preset:' + sec) { S.delArm = 'preset:' + sec; renderPanel(); return; } S.delArm = null; send({ type: 'env_preset_delete', secao: sec, file }); setTimeout(refreshStorage, 500); },
  presetOpening(sec) { sec = sec || 'simulacao'; const file = ACT.presetPicked(sec); if (file) { send({ type: 'opening_preset', secao: sec, file }); setTimeout(refreshStorage, 500); } },
  presetOpeningClear(sec) { send({ type: 'opening_preset', secao: sec || 'simulacao', file: null }); setTimeout(refreshStorage, 500); },
  mode(v) { S.mode = v; S.speedMenu = false; S.demoFull = false; S.pressFull = false; renderAll(); },
  tab(v) { if (S.tab === v && !S.collapsed) S.collapsed = true; else { if (S.tab !== v) { S.navHist = (S.navHist || []).concat(S.tab).slice(-20); S.sub = S.sub || {}; S.sub[v] = null; if (S.insert) { S.insert = false; renderStatus(); } } S.tab = v; S.collapsed = false; } S.libPop = null; S.mapTool = 'none'; sendColonyPanel(); renderRail(); renderPanel(); renderStage(); },
  // V9.5.0: painel da colônia
  colOpen(id) { openColony(+id); },
  colList() { S.colonySel = null; S.colFollow = false; sendColonyPanel(); renderPanel(); },
  colStep(dir) {
    const list = colonyOrder(); if (!list.length) return;
    let i = list.findIndex(c => c.id === S.colonySel); i = i < 0 ? 0 : (i + (+dir) + list.length) % list.length;
    openColony(list[i].id);
  },
  colFollow() { S.colFollow = !S.colFollow; renderPanel(); },
  colSort(v) { if (S.colSort === v || (!S.colSort && v === 'size')) S.colDesc = S.colDesc === false; else { S.colSort = v; S.colDesc = v !== 'id'; } renderPanel(); },
  collapse() { S.collapsed = !S.collapsed; renderRail(); if (!S.collapsed) renderPanel(); },
  pause() { send({ type: 'pause', value: !F?.paused }); },
  speedMenu() { S.speedMenu = !S.speedMenu; renderTop(); },
  recMenu() { S.recMenu = !S.recMenu; renderTop(); },
  recStart(v) { S.recMenu = false; REC_IN.buf = []; send({ type: 'record_start', mode: v }); renderTop(); },
  recStop() { send({ type: 'record_stop' }); },
  // V9.4.0: a flag marca o momento; o próximo clique no mapa dá o lugar (Esc cancela).
  recMark() { if (!F?.rec_mode) return; const n = (F.rec_marks || 0) + 1; send({ type: 'record_mark', text: '' }); S.flagPlacing = n; renderStage(); },
  speed(v) { S.speedMenu = false; send({ type: 'speed', value: +v }); say('Velocidade ' + SPEEDS[+v]); renderTop(); },
  apply() {
    if (S.mode === 'petri') { petriApply(); return; }
    const ch = envPending(); if (!ch.length) return;
    ch.forEach(k => S.events.push({ tick: F?.tick ?? 0, label: `${ENV_LABELS[k]}: ${S.envApplied[k]} → ${S.env[k]}` }));
    S.envApplied = { ...S.env }; send({ type: 'apply', env: S.env }); if (MAP) buildMap(MAP); renderAll();
  },
  revert() { S.env = { ...S.envApplied }; S.init = { ...S.initApplied }; renderAll(); say('Campos revertidos ao último valor aplicado'); },
  askRestart() { S.modal = 'restart'; S.drawer = null; renderLayer(); },
  restart() {
    S.modal = null; S.initApplied = { ...S.init }; S.envApplied = { ...S.env }; S.events = []; S.selected = null; S.follow = false;
    TEL = { epoch: 0, samples: [] }; GEN = null;
    send({ type: 'restart', init: S.init, env: S.env }); renderAll();
  },
  newSeed() { const a = Math.floor(Math.random() * 9e8 + 1e8), b = Math.floor(Math.random() * 1e9); S.init.seed = `${a}${String(b).padStart(9, '0')}`; renderPanel(); renderTop(); renderRail(); },
  especies() { especiesNoSandbox(); renderPanel(); renderTop(); renderRail(); say('Duas espécies prontas: clique em Reiniciar com estas condições'); },
  neural(v) { S.init.neural = v; renderPanel(); renderTop(); renderRail(); },
  subOpen(k) { S.sub = S.sub || {}; S.sub[S.tab] = k; S.mapTool = 'none'; if (S.tab === 'seres') { if (k === 'cel') { S.cellsView = 'ind'; ensureObservedCell(); } if (k === 'col') S.colPick = S.colonySel == null; sendColonyPanel(); } renderPanel(); renderStage(); },
  subBack() { S.sub = S.sub || {}; S.sub[S.tab] = null; S.mapTool = 'none'; if (S.tab === 'seres') sendColonyPanel(); renderPanel(); renderStage(); },
  worldPresetSave() { const name = (S.mapName || '').trim(); if (!name) { say('Dê um nome ao preset do mundo', false); return; } send({ type: 'map_preset_save', name }); S.presetName = S.presetName || {}; S.presetName.interacoes = name; ACT.presetSave('interacoes'); setTimeout(refreshStorage, 500); },
  worldPresetLoad(v, el) { send({ type: 'map_preset_load', file: v }); const name = el?.dataset?.name; const inter = (STORE.data?.presets?.interacoes || []).find(p => p.name === name); if (inter) { S.presetSel = S.presetSel || {}; S.presetSel.interacoes = inter.file; ACT.presetLoad('interacoes'); } },
  demoEdit() { S.demoEdit = !S.demoEdit; DEMO.sel.clear(); S.demoAdd = false; demoRender(); },
  demoAdd() { S.demoAdd = !S.demoAdd; demoRender(); },
  demoSel(v) { const i = +v; DEMO.sel.has(i) ? DEMO.sel.delete(i) : DEMO.sel.add(i); demoRender(); },
  demoClearSel() { DEMO.sel.clear(); demoRender(); },
  demoCombine() { const lay = demoLayout().slice(), idx = [...DEMO.sel].sort((a, b) => a - b); if (idx.length < 2) return; const ks = idx.flatMap(i => lay[i].ks), h = idx.reduce((s, i) => s + (lay[i].h || 140), 0); const first = idx[0]; DEMO.layout = lay.map((e, i) => i === first ? { ks, h: Math.min(900, h) } : e).filter((_, i) => !idx.includes(i) || i === first); DEMO.sel.clear(); demoSave(); say('Combinados: as marcações e o mouse cruzam todos os gráficos'); demoRender(); },
  demoSplit() { const lay = demoLayout(), i = [...DEMO.sel][0]; DEMO.layout = lay.flatMap((e, j) => j === i ? e.ks.map(k => ({ ks: [k] })) : [e]); DEMO.sel.clear(); demoSave(); demoRender(); },
  demoDelete() { const n = DEMO.sel.size; DEMO.layout = demoLayout().filter((_, i) => !DEMO.sel.has(i)); DEMO.sel.clear(); demoSave(); say(`${n} removido${n > 1 ? 's' : ''} do painel (voltam por + Adicionar componente)`); demoRender(); },
  demoPlus(v) { S.demoAddAt = +v; S.demoAddK = null; S.demoAddArea = false; S.modal = 'demoAdd'; renderLayer(); },
  demoAddPick(v) { S.demoAddK = v; renderLayer(); },
  demoAddArea(v) { S.demoAddArea = v === '1'; renderLayer(); },
  demoAddOk() { if (!S.demoAddK) return; const lay = demoLayout().slice(); lay.splice(S.demoAddAt, 0, { ks: [S.demoAddK], area: S.demoAddArea || undefined }); DEMO.layout = lay; demoSave(); S.modal = null; renderLayer(); say(`${S.demoAddK} adicionado`); demoRender(); },
  demoPresetSave() { const name = (S.demoPresetName || '').trim(); if (!name) { say('Dê um nome à visão', false); return; } DEMO.presets[name] = demoLayout(); S.demoPreset = name; demoSave(); say(`Visão "${name}" salva`); demoRender(); },
  demoPresetDel() { delete DEMO.presets[S.demoPreset]; S.demoPreset = ''; demoSave(); demoRender(); },
  demoFollow(v, el) { S.demoFollow = el.checked; demoRender(); },
  popToggle() { S.popOpen = !S.popOpen; renderPanel(); },
  popArchToggle() { S.popArch = !S.popArch; renderPanel(); },
  popArchive(k) { const o = neuralOption(k); if (ARCH.set.has(k)) { ARCH.set.delete(k); say(`${o.name} voltou para a lista`); } else { if (S.init.neural === k) { say('Escolha outro indivíduo antes de arquivar o selecionado', false); return; } ARCH.set.add(k); say(`${o.name} arquivado`); } archSave(); renderPanel(); },
  popDelete(k) { if (S.delArm !== 'ind:' + k) { S.delArm = 'ind:' + k; renderPanel(); return; } S.delArm = null; ARCH.set.delete(k); archSave(); send({ type: 'delete_individual', key: k }); say('Indivíduo apagado do banco'); },
  insertKind(v) { S.insertKind = v; renderPanel(); renderStage(); },
  insert() { S.insert = !S.insert; if (S.insert) { S.mapTool = 'none'; S.insertCount = 0; } renderPanel(); renderStage(); renderStatus(); },
  setf(v, t) { setF(t.dataset.f, v); renderPanel(); renderTop(); renderRail(); renderStatus(); },
  sunMode(v) { S.env.sun_dynamic = v === '1' || v === 1; renderPanel(); },
  goSol() { S.tab = 'mundo'; S.sub = S.sub || {}; S.sub.mundo = 'a-sol'; S.collapsed = false; renderRail(); renderPanel(); },
  goCiclos() { S.sections['s-ciclos'] = true; S.tab = 'sessao'; S.collapsed = false; renderRail(); renderPanel(); },
  cicloAlvo(v) { S.env.pressure_wave_period = Math.max(1000, Math.min(1000000, +v)); renderPanel(); },
  sec(v) { const el = document.querySelector(`[data-act="sec"][data-v="${v}"]`)?.parentElement; const cur = el ? !el.classList.contains('closed') : (S.sections[v] ?? true); S.sections[v] = !cur; if (el) el.classList.toggle('closed', cur); },
  cgroup(v) { S.cellGroups[v] = !S.cellGroups[v]; renderPanel(); },
  ui(v, t) { S[t.dataset.k] = v; renderPanel(); if (S.demoFull) renderStage(); if (t.dataset.k === 'cellsView' && v === 'gen') pollGenetics(true); },
  drawer(v) { S.drawer = v; S.modal = null; renderLayer(); },
  modal(v) { S.modal = v; S.drawer = null; renderLayer(); },
  closeLayer(v, t, e) { if (t.classList.contains('scrim') && e.target.closest('[data-stop]')) return; if (S.modal && S.drawer === 'global') S.modal = null; else { if (S.drawer === 'global') S.libPop = null; S.drawer = null; S.modal = null; } renderLayer(); },
  headlessOn() { S.modal = null; renderLayer(); send({ type: 'headless', value: true }); },
  headlessOff() { send({ type: 'headless', value: false }); },
  runSave() { const name = (S.runName || '').trim() || `run ${new Date().toLocaleString('pt-BR').replace(/[/:]/g, '-')}`; send({ type: 'run_save', name }); setTimeout(refreshStorage, 800); },
  runLoad(v) { send({ type: 'run_load', file: v }); S.drawer = null; renderLayer(); },
  mapPresetSave() { const name = (S.mapName || '').trim(); if (!name) { say('Dê um nome ao mapa', false); return; } send({ type: 'map_preset_save', name }); setTimeout(refreshStorage, 500); },
  sunPresetSave() { const name = (S.sunPresetName || '').trim(); if (!name) { say('Dê um nome ao preset de sol', false); return; } send({ type: 'sun_preset_save', name }); setTimeout(refreshStorage, 500); },
  mapCompose() { const st = STORE.data; const build = S.mixBuild || st?.build_presets?.[0]?.file, sun = S.mixSun || st?.sun_presets?.[0]?.file; if (!build || !sun) return; send({ type: 'build_preset_load', file: build }); send({ type: 'sun_preset_load', file: sun }); },
  sunPresetLoad(v) { send({ type: 'sun_preset_load', file: v }); },
  sunPresetDelete(v) { if (S.delArm !== v) { S.delArm = v; renderPanel(); return; } S.delArm = null; send({ type: 'sun_preset_delete', file: v }); setTimeout(refreshStorage, 500); },
  buildPresetSave() { const name = (S.buildPresetName || '').trim(); if (!name) { say('Dê um nome ao preset de construção', false); return; } send({ type: 'build_preset_save', name }); setTimeout(refreshStorage, 500); },
  buildPresetLoad(v) { send({ type: 'build_preset_load', file: v }); },
  buildPresetDelete(v) { if (S.delArm !== v) { S.delArm = v; renderPanel(); return; } S.delArm = null; send({ type: 'build_preset_delete', file: v }); setTimeout(refreshStorage, 500); },
  mapPresetLoad(v) { send({ type: 'map_preset_load', file: v }); },
  mapPresetDelete(v) { if (S.delArm !== v) { S.delArm = v; renderPanel(); return; } S.delArm = null; send({ type: 'map_preset_delete', file: v }); setTimeout(refreshStorage, 500); },
  theme() { setTheme(S.theme === 'light' ? 'dark' : 'light'); renderTop(); },
  spotPause() { send({ type: 'spotter_pause', on: !F?.spotter_pause }); if (F?.spotter_pause) { /* desligando: segue o predador */ } },
  spotGo(v) { SPOT.idx = +v; spotGo((F?.spotter || [])[+v]); },
  spotNext() { const l = F?.spotter || []; if (!l.length) return; SPOT.idx = (SPOT.idx + 1) % l.length; spotGo(l[SPOT.idx]); },
  layerOn(v) { S.layers[v] = true; renderStage(); say('Camada ligada: ' + ({ conflicts: 'conflitos de densidade', cones: 'cones dos sensores' }[v] || v)); },
  chemSel(v) { S.layers.chemSel = v; S.layers.chem = true; send({ type: 'chem', display: v }); renderPanel(); renderStage(); },
  tool(v) { S.mapTool = v; S.insert = false; renderPanel(); renderStage(); },
  mapApply() { send({ type: 'map_apply' }); },
  mapRevert() { send({ type: 'map_revert' }); },
  mapUndo() { send({ type: 'map_undo' }); },
  mapClearSun() { send({ type: 'map_clear_sun' }); },
  cellNav(v) {
    if (!F || !F.ids.length) return;
    const i = Math.max(0, F.ids.indexOf(S.selected));
    selectCell(F.ids[(i + (+v) + F.ids.length) % F.ids.length]);
  },
  follow() { S.follow = !S.follow; if (S.follow && S.selected == null && F?.ids.length) selectCell(F.ids[0]); renderStage(); if (isCel()) renderPanel(); },
  drawBench() { drawBench(); },
  visual(v) { S.visual = v === 'ascii' || v === 'classico' ? v : (isAscii() ? 'classico' : 'ascii'); if (S.visual === 'ascii' && S.layers.chemSel === 'Todos') ACT.chemSel('PF'); try { localStorage.setItem('ngu-visual', S.visual); } catch { } if (!isAscii() && cam.zoom > 40) cam.zoom = 40; renderTop(); renderStage(); if (S.tab === 'camadas') renderPanel(); },
  fit() { cam.zoom = 1; cam.cx = INFO.world_width / 2; cam.cy = INFO.world_height / 2; S.follow = false; renderStage(); },
  openRep(v) { selectCell(+v); S.cellsView = 'ind'; renderPanel(); },
  linSel(v) { S.linSel = +v; if (S.linHl != null) { S.linHl = +v; send({ type: 'lineage_highlight', node: +v }); } renderPanel(); },
  linGo(v) { S.cellsView = 'gen'; S.genView = 'lin'; S.linSel = +v; renderPanel(); pollGenetics(true); },
  linChain(v) { S.linOpen[v] = !S.linOpen[v]; renderPanel(); },
  linExt() { S.linExt = !S.linExt; renderPanel(); },
  linHl() { S.linHl = S.linHl == null ? S.linSel : null; send({ type: 'lineage_highlight', node: S.linHl }); renderPanel(); },
  linSens(v) { send({ type: 'lineage_sensitivity', value: +v }); if (GEN) GEN.lineage_sensitivity = +v; renderPanel(); },
  demoFull() { S.demoFull = !S.demoFull; if (S.demoFull) S.pressFull = false; renderStage(); },
  pressFull() { S.pressFull = !S.pressFull; if (S.pressFull) S.demoFull = false; renderStage(); },
  threads(v) { send({ type: 'threads', count: +v }); setTimeout(() => { if (S.tab === 'sessao') renderPanel(); }, 200); },
  sampling(v) { send({ type: 'telemetry_interval', ticks: +v }); setTimeout(() => { if (S.tab === 'demografia') renderPanel(); if (S.demoFull) renderStage(); }, 150); },
  toggleRecords() { S.showRecords = !S.showRecords; if (S.drawer === 'individual') renderLayer(); else renderPanel(); },
  askSave() { S.modal = 'saveInd'; S.drawer = null; renderLayer(); setTimeout(() => { const i = $('#saveName'); if (i) { i.focus(); i.select(); } }, 30); },
  saveInd(v) { const name = $('#saveName')?.value || ''; S.modal = null; renderLayer(); send({ type: 'save_individual', id: +v, name }); },
  async viewInd(v) { VIEW = null; S.drawer = 'individual'; S.modal = null; renderLayer(); try { VIEW = await invoke('individual_view', { key: v }); } catch (err) { console.error(err); } if (!VIEW) { S.drawer = null; say('Não foi possível abrir este indivíduo', false); } renderLayer(); },
  useInd(v) { S.init.neural = v; S.drawer = null; renderLayer(); renderAll(); say('Indivíduo escolhido para a população inicial; vale ao reiniciar'); },
  addUrgency(v) { S.drawer = null; renderLayer(); send({ type: 'add_last_hour_reproduction', key: v }); },
  askDelete() { S.modal = 'delInd'; S.drawer = null; renderLayer(); },
  deleteInd(v) { S.modal = null; renderLayer(); send({ type: 'delete_individual', key: v }); say('Indivíduo apagado do banco'); },
};
Object.assign(ACT, LIB_ACT); // V13.0.0: presets (presets.js)
async function refreshCatalog() {
  try {
    CATALOG = await invoke('neural_catalog');
    if (!CATALOG.options.some(o => o.key === S.init.neural)) S.init.neural = 'baseline';
    if (!CATALOG.options.some(o => o.key === S.initApplied.neural)) S.initApplied.neural = 'baseline';
    if (S.tab === 'sessao') renderPanel();
  } catch (err) { console.error(err); }
}
function selectCell(id) {
  S.selected = id; send({ type: 'select', id });
  if (S.mode !== 'lab') { S.tab = 'seres'; S.sub = S.sub || {}; S.sub.seres = 'cel'; S.cellsView = 'ind'; S.collapsed = false; renderRail(); }
  pendingDetailRender = true;
}
let pendingDetailRender = false;

/* ------------------------------ Eventos globais ------------------------------ */
document.addEventListener('click', e => {
  if (S.speedMenu && !e.target.closest('.speed')) { S.speedMenu = false; renderTop(); }
  if (S.recMenu && !e.target.closest('.recw')) { S.recMenu = false; renderTop(); }
  const t = e.target.closest('[data-act]'); if (!t || t.disabled) return;
  const fn = ACT[t.dataset.act]; if (fn) fn(t.dataset.v, t, e);
});
document.addEventListener('input', e => {
  const t = e.target;
  if (t.dataset.f) {
    const path = t.dataset.f; let v;
    if (t.type === 'checkbox') v = t.checked;
    else if (t.type === 'text' || t.tagName === 'SELECT') v = t.value;
    else { v = parseFloat(t.value); if (isNaN(v)) return; v = v / (parseFloat(t.dataset.scale) || 1); }
    if (path === 'keepAwake') { S.keepAwake = v; send({ type: 'keep_awake', value: v }); return; }
    if (['init.cells', 'init.warmup_phyto', 'env.lifetime'].includes(path)) v = Math.round(v);
    setF(path, v);
    document.querySelectorAll(`[data-f="${path}"]`).forEach(o => { if (o !== t) { if (o.type === 'checkbox') o.checked = t.checked; else o.value = t.value; } });
    document.querySelectorAll(`[data-row="${path}"]`).forEach(r => r.classList.toggle('dirty', isDirty(path)));
    updatePresetBadges();
    if (path === 'init.invasora') renderPanel();
    if (path === 'env.lifetime') { const el = document.querySelector('[data-live="lifeSun"]'); if (el) el.textContent = fmt(Math.round(v * 1.5)) + ' ticks'; }
    renderTop(); renderRail(); renderStatus();
    const pb = document.querySelector('[data-pending="bio"]'); if (pb) pb.innerHTML = pendingPill(bioPending());
    const pp = document.querySelector('[data-pending="phys"]'); if (pp) pp.innerHTML = pendingPill(physPending());
    return;
  }
  if (t.dataset.layer) {
    const k = t.dataset.layer; S.layers[k] = t.checked; document.querySelectorAll(`[data-layer="${k}"]`).forEach(o => o.checked = t.checked);
    if (k === 'chem') send({ type: 'chem', display: t.checked ? S.layers.chemSel : null });
    if (k === 'flow' && t.checked) FLOW.key = '';
    renderStage(); return;
  }
  if (t.dataset.g === 'sunRadius') { SUNB.radius = +t.value; t.closest('.field').querySelector('.unit').textContent = fmt(SUNB.radius) + ' u'; return; }
  if (t.dataset.g === 'sunPeak') { SUNB.peak = +t.value / 100; t.closest('.field').querySelector('.unit').textContent = t.value + '%'; return; }
  if (t.dataset.g === 'sunHard') { SUNB.hardness = +t.value / 100; t.closest('.field').querySelector('.unit').textContent = t.value + '%'; return; }
  if (t.dataset.g === 'demoPresetName') { S.demoPresetName = t.value; return; }
  if (t.dataset.g === 'demoPreset') { S.demoPreset = t.value; DEMO.layout = t.value ? JSON.parse(JSON.stringify(DEMO.presets[t.value] || [])) : null; DEMO.sel.clear(); demoSave(); demoRender(); return; }
  if (t.dataset.g === 'sampling') { ACT.sampling(t.value); return; }
  if (t.dataset.g === 'demoWin') { S.demoWin = t.value; if (t.value === 'custom' && !S.demoRange) { const w = windowSamples(); S.demoRange = { from: w[0]?.tick ?? 0, to: w[w.length - 1]?.tick ?? 1 }; } demoRender(); return; }
  if (t.dataset.g === 'sunPick' || t.dataset.g === 'buildPick') { S[t.dataset.g] = t.value; renderPanel(); return; }
  if (t.dataset.g === 'popQuery') { S.popQuery = t.value; const q = t.value.toLowerCase(); document.querySelectorAll('[data-popname]').forEach(el => { el.style.display = !q || el.dataset.popname.includes(q) ? '' : 'none'; }); return; }
  if (t.dataset.g === 'libQ') { S.libQ = t.value; const pos = t.selectionStart; renderPanel(); const q = document.querySelector('[data-g="libQ"]'); if (q) { q.focus(); q.setSelectionRange(pos, pos); } return; }
  if (t.dataset.g === 'libOpening') { const n = S.libM?.stack?.at(-1)?.n; if (!n) return; ACT.libSetOpen(t.checked ? n : FAB); return; }
  if (t.dataset.g === 'runName') { S.runName = t.value; return; }
  if (t.dataset.g === 'mapName') { S.mapName = t.value; return; }
  if (['sunPresetName', 'buildPresetName', 'mixSun', 'mixBuild'].includes(t.dataset.g)) { S[t.dataset.g] = t.value; return; }
  if (t.dataset.g === 'presetSel' || t.dataset.g === 'presetName') { S[t.dataset.g] = S[t.dataset.g] || {}; S[t.dataset.g][t.dataset.sec] = t.value; return; }
  if (t.dataset.g === 'brush') { S.brush = clamp(+t.value || 0, 0, 12); document.querySelectorAll('[data-g="brush"]').forEach(o => { if (o !== t) o.value = t.value; }); renderStage(); return; }
});
document.addEventListener('keydown', e => {
  const typing = e.target.matches('input,textarea,select');
  if (e.target.id === 'libSaveName' && e.key === 'Enter') { ACT.libSaveNew(); return; }
  if (e.target.id === 'libNewName' && e.key === 'Enter') { ACT.libRenameOk(); return; }
  if (e.target.id === 'saveName' && e.key === 'Enter') { const b = document.querySelector('[data-act="saveInd"]'); if (b) ACT.saveInd(b.dataset.v); return; }
  if (e.target.dataset?.g === 'cellSearch' && e.key === 'Enter') { const id = +e.target.value; if (F?.ids.includes(id)) selectCell(id); else say('Nenhuma célula viva com esse id', false); return; }
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') { e.preventDefault(); if (S.mode !== 'lab') ACT.drawer('runs'); return; }
  if (e.key === 'Escape') {
    if (S.drawer || S.modal) { if (S.modal && S.drawer === 'global') S.modal = null; else { if (S.drawer === 'global') S.libPop = null; S.drawer = null; S.modal = null; } renderLayer(); return; }
    if (S.libPop) { S.libPop = null; renderPanel(); return; }
    if (F?.headless) { ACT.headlessOff(); return; }
    if (S.flagPlacing) { say(`Flag ${S.flagPlacing} fica só com o momento (sem lugar)`, true); S.flagPlacing = null; renderStage(); return; }
    if (S.insert) { ACT.insert(); return; }
    if (S.mapTool !== 'none') { ACT.tool('none'); return; }
    if (S.pressFull) { ACT.pressFull(); return; }
    if (S.demoFull) { ACT.demoFull(); return; }
    return;
  }
  if (e.key === 'F8') { e.preventDefault(); ACT.recMark(); return; }
  if (S.mode === 'petri') { if (!typing && e.key === ' ') { e.preventDefault(); ACT.petriRun(); } return; }
  if (typing || S.mode === 'lab') return;
  if (e.key === ' ') { e.preventDefault(); ACT.pause(); }
  else if (/^[1-7]$/.test(e.key)) ACT.speed(+e.key - 1);
  else if (e.key === '[') ACT.cellNav(-1);
  else if (e.key === ']') ACT.cellNav(1);
  else if (e.key === 'a' || e.key === 'A') ACT.visual();
});
(function resizer() {
  const r = $('#resizer'); let drag = false;
  r.addEventListener('mousedown', e => { drag = true; r.classList.add('drag'); e.preventDefault(); });
  window.addEventListener('mousemove', e => { if (!drag) return; const w = clamp(window.innerWidth - e.clientX - 56, 320, 560); document.documentElement.style.setProperty('--sw', w + 'px'); });
  window.addEventListener('mouseup', () => { drag = false; r.classList.remove('drag'); });
})();

/* ------------------------------ Arena ------------------------------ */
const cv = $('#arena'), ctx = cv.getContext('2d');
const cam = { zoom: 1, cx: 0, cy: 0 };
const view = { s: 1, ox: 0, oy: 0 };
const mouse = { x: -1, y: -1, inside: false, down: false, moved: false, sx: 0, sy: 0, btn: 0, lasso: [] };
const wallCv = document.createElement('canvas'), sunCv = document.createElement('canvas'), chemCv = document.createElement('canvas');
let lastMapVersion = -1;
function buildMap(m) {
  wallCv.width = sunCv.width = m.width; wallCv.height = sunCv.height = m.height;
  const wc = wallCv.getContext('2d'), sc = sunCv.getContext('2d');
  const wi = wc.createImageData(m.width, m.height), si = sc.createImageData(m.width, m.height);
  for (let i = 0; i < m.walls.length; i++) {
    if (m.walls[i]) { wi.data[i * 4] = 78; wi.data[i * 4 + 1] = 88; wi.data[i * 4 + 2] = 100; wi.data[i * 4 + 3] = 255; }
    const c = heatColor(lightOf(m.sun[i]));
    si.data[i * 4] = c[0]; si.data[i * 4 + 1] = c[1]; si.data[i * 4 + 2] = c[2]; si.data[i * 4 + 3] = 150;
  }
  wc.putImageData(wi, 0, 0); sc.putImageData(si, 0, 0);
}
// Escala da luz no canto da arena e valor sob o mouse.
function drawLightLegend(cw, ch) {
  const w = 160, h = 10, x = 16, y = ch - 40;
  const g = ctx.createLinearGradient(x, 0, x + w, 0);
  for (let k = 0; k <= 10; k++) { const c = heatColor(k / 10); g.addColorStop(k / 10, `rgb(${c[0]},${c[1]},${c[2]})`); }
  ctx.fillStyle = ARENA.bd; ctx.fillRect(x - 6, y - 18, w + 12, h + 34);
  ctx.fillStyle = g; ctx.fillRect(x, y, w, h);
  ctx.fillStyle = getComputedStyle(document.documentElement).getPropertyValue('--tx'); ctx.font = '11px Segoe UI, sans-serif';
  ctx.fillText('luz 0%', x, y + h + 13); ctx.fillText('100%', x + w - 28, y + h + 13);
  if (mouse.inside) { const [wx, wy] = toWorld(mouse.x, mouse.y); ctx.fillText(`aqui: ${(lightAt(wx, wy) * 100).toFixed(1)}%`, x, y - 5); }
}
// O canvas precisa ter o mesmo tamanho que ocupa na tela; senão o desenho é
// esticado e o clique erra a célula. A área da arena muda sem a janela mudar
// (painel lateral arrastado, recolhido ou alargado, tela cheia da Demografia),
// por isso observamos o próprio canvas e ainda conferimos a cada quadro.
function resize() {
  const r = cv.getBoundingClientRect(), d = window.devicePixelRatio || 1;
  const w = Math.max(1, Math.round(r.width * d)), h = Math.max(1, Math.round(r.height * d));
  if (cv.width !== w) cv.width = w;
  if (cv.height !== h) cv.height = h;
}
window.addEventListener('resize', resize);
if (window.ResizeObserver) new ResizeObserver(resize).observe(cv);
function cellIndex(id) { return F ? F.ids.indexOf(id) : -1; }
function isAscii() { return S.visual === 'ascii' && !!window.NGU_ASCII; }
// Escala (px por unidade do mundo) que o próximo quadro vai usar; a etiqueta do zoom não fica um passo atrasada.
function asciiScale() { const d = window.devicePixelRatio || 1, cw = cv.width / d, ch = cv.height / d; return Math.min((cw - 48) / INFO.world_width, (ch - 48) / INFO.world_height) * cam.zoom; }
function computeView() {
  const d = window.devicePixelRatio || 1, cw = cv.width / d, ch = cv.height / d, pad = 24;
  const W = INFO.world_width, H = INFO.world_height;
  const fit = Math.min((cw - pad * 2) / W, (ch - pad * 2) / H);
  if (S.colFollow && isCol() && F.colony) { cam.cx += (F.colony.x - cam.cx) * 0.15; cam.cy += (F.colony.y - cam.cy) * 0.15; }
  if (S.follow && S.selected != null) { const i = cellIndex(S.selected); if (i >= 0) { cam.cx += (F.xs[i] - cam.cx) * 0.15; cam.cy += (F.ys[i] - cam.cy) * 0.15; } }
  view.s = fit * cam.zoom; view.ox = cw / 2 - cam.cx * view.s; view.oy = ch / 2 - cam.cy * view.s;
}
const toScreen = (x, y) => [view.ox + x * view.s, view.oy + y * view.s];
const toWorld = (x, y) => [(x - view.ox) / view.s, (y - view.oy) / view.s];
function cellAt(wx, wy) {
  if (!F) return -1; let best = -1, bd = 1e18;
  for (let i = 0; i < F.ids.length; i++) { const dx = F.xs[i] - wx, dy = F.ys[i] - wy, d2 = dx * dx + dy * dy, r = F.radii[i] + 8 / view.s; if (d2 < r * r && d2 < bd) { bd = d2; best = i; } }
  return best;
}
function isWallAt(wx, wy) {
  if (!MAP) return false; const gx = Math.floor(wx / MAP.world_width * MAP.width), gy = Math.floor(wy / MAP.world_height * MAP.height);
  if (gx < 0 || gy < 0 || gx >= MAP.width || gy >= MAP.height) return true; return MAP.walls[gy * MAP.width + gx] === 1;
}
function draw() {
  resize();
  const d = window.devicePixelRatio || 1;
  ctx.setTransform(d, 0, 0, d, 0, 0);
  const cw = cv.width / d, ch = cv.height / d;
  ctx.clearRect(0, 0, cw, ch);
  if (S.mode === 'petri') { petriDraw(ctx, cw, ch); return; }
  if (!F || !INFO) return;
  computeView();
  const W = INFO.world_width, H = INFO.world_height;
  const [x0, y0] = toScreen(0, 0), ww = W * view.s, hh = H * view.s;
  ctx.fillStyle = ARENA.bg; ctx.fillRect(x0, y0, ww, hh);
  ctx.save(); ctx.beginPath(); ctx.rect(x0, y0, ww, hh); ctx.clip();
  // V12.0.0: arena ASCII (ascii.js). Mesma câmera; as camadas e ferramentas abaixo continuam por cima.
  const ascii = isAscii();
  // V9.5.0: colônia sob o mouse (superfície clareia; ID no balão). V12.0.2: calculada antes, vale nos dois visuais.
  S.hoverColony = null;
  const canHover = mouse.inside && !mouse.down && !S.insert && !S.flagPlacing && !editingMap() && F.food_colony && F.food_colony.length;
  let hoverCellIdx = -1;
  if (mouse.inside && !S.insert && !S.flagPlacing && !editingMap()) { const [hx, hy] = toWorld(mouse.x, mouse.y); hoverCellIdx = cellAt(hx, hy); if (canHover && hoverCellIdx < 0) S.hoverColony = colonyAt(hx, hy); }
  // V12.0.2: fantasma de inserção calculado antes do desenho (o ASCII desenha em caracteres).
  let ghost = null;
  if (S.insert && mouse.inside) {
    const fito = S.insertKind === 'fito', [wx, wy] = toWorld(mouse.x, mouse.y), rr = fito ? 5 : INFO.cell_radius * 1.1;
    let ok = !isWallAt(wx, wy) && wx > rr && wy > rr && wx < W - rr && wy < H - rr;
    if (ok && !fito) for (let i = 0; i < F.ids.length; i++) { const dx = F.xs[i] - wx, dy = F.ys[i] - wy; if (dx * dx + dy * dy < (F.radii[i] + rr) ** 2) { ok = false; break; } }
    S.insertOk = ok; ghost = { fito, ok, r: Math.max(5, rr * view.s) };
  }
  if (ascii) {
    const sunOn = MAP && (S.layers.sun || (S.tab === 'mundo' && (S.sub || {}).mundo === 'a-sol' && SUN_TOOLS.includes(S.mapTool)));
    NGU_ASCII.draw({ ctx, cw, ch, F, view, W, H, isWallAt: MAP ? isWallAt : null, selected: S.selected, layers: S.layers, detail: F.detail, arenaBg: ARENA.bg,
      light: sunOn ? (wx, wy) => heatColor(lightAt(wx, wy)) : null, flow: S.layers.flow ? flowData() : null,
      chem: S.layers.chem && F.chem ? { layer: F.chem, sel: S.layers.chemSel } : null,
      overlay: asciiOverlay(ghost, hoverCellIdx) });
  }
  else {
  ctx.strokeStyle = ARENA.grid; ctx.lineWidth = 1;
  const g = 800;
  for (let gx = 0; gx <= W; gx += g) { const [sx] = toScreen(gx, 0); ctx.beginPath(); ctx.moveTo(sx, y0); ctx.lineTo(sx, y0 + hh); ctx.stroke(); }
  for (let gy = 0; gy <= H; gy += g) { const [, sy] = toScreen(0, gy); ctx.beginPath(); ctx.moveTo(x0, sy); ctx.lineTo(x0 + ww, sy); ctx.stroke(); }
  if (S.layers.chem && F.chem) drawChem(x0, y0, ww, hh);
  if (MAP && (S.layers.sun || (S.tab === 'mundo' && (S.sub || {}).mundo === 'a-sol' && SUN_TOOLS.includes(S.mapTool)))) {
    ctx.imageSmoothingEnabled = true;
    // V13.6.0: sol que anda: a malha desliza e dá a volta pelas bordas.
    const so = F?.sun_offset || [0, 0];
    if (so[0] || so[1]) {
      const ox = so[0] / W * ww, oy = so[1] / H * hh;
      ctx.save(); ctx.beginPath(); ctx.rect(x0, y0, ww, hh); ctx.clip();
      for (const dx of [0, -ww]) for (const dy of [0, -hh]) ctx.drawImage(sunCv, x0 + ox + dx, y0 + oy + dy, ww, hh);
      ctx.restore();
    } else ctx.drawImage(sunCv, x0, y0, ww, hh);
  }
  if (MAP) { ctx.imageSmoothingEnabled = false; ctx.drawImage(wallCv, x0, y0, ww, hh); }
  if (S.layers.flow) drawFlow();
  // fitoplâncton
  // V6.0.3: membrana. Camada própria: borda (círculos maiores nos nós),
  // miolo recortado e preenchido translúcido, colônia por colônia.
  if (F.food_colony && F.food_colony.length && S.layers.membrane !== false) drawMembranes(cw, ch, d);
  const colonyPath = (id, r) => {
    ctx.beginPath(); let any = false;
    for (let i = 0, n = F.food_colony.length; i < n; i++) {
      if (F.food_colony[i] !== id) continue;
      const [sx, sy] = toScreen(F.food[i * 2], F.food[i * 2 + 1]); if (sx < -r || sy < -r || sx > cw + r || sy > ch + r) continue;
      ctx.moveTo(sx + r, sy); ctx.arc(sx, sy, r, 0, 6.2832); any = true;
    }
    return any;
  };
  // V9.5.1: a colônia aberta no painel fica amarela, com contorno forte.
  const selId = isCol() && !S.collapsed && S.colonySel != null ? S.colonySel : null;
  if (selId != null) {
    const pulse = 0.75 + 0.25 * Math.sin(performance.now() / 260);
    const ring = Math.max(3, 4 * view.s);
    // Contorno numa tela à parte: disco grande menos disco pequeno = anel só por fora.
    const hl = window.__colHL || (window.__colHL = document.createElement("canvas"));
    if (hl.width !== cv.width || hl.height !== cv.height) { hl.width = cv.width; hl.height = cv.height; }
    const h = hl.getContext('2d'), k = cv.width / cw; h.setTransform(1, 0, 0, 1, 0, 0); h.clearRect(0, 0, hl.width, hl.height); h.setTransform(k, 0, 0, k, 0, 0);
    const pathOn = (g, r) => { g.beginPath(); for (let i = 0, n = F.food_colony.length; i < n; i++) { if (F.food_colony[i] !== selId) continue; const [sx, sy] = toScreen(F.food[i * 2], F.food[i * 2 + 1]); if (sx < -r || sy < -r || sx > cw + r || sy > ch + r) continue; g.moveTo(sx + r, sy); g.arc(sx, sy, r, 0, 6.2832); } };
    pathOn(h, 36 * view.s + ring); h.fillStyle = `rgba(245,200,50,${(0.9 * pulse).toFixed(3)})`; h.fill();
    pathOn(h, 36 * view.s); h.globalCompositeOperation = 'destination-out'; h.fillStyle = '#000'; h.fill(); h.globalCompositeOperation = 'source-over';
    h.fillStyle = 'rgba(245,200,50,.28)'; h.fill();
    ctx.save(); ctx.setTransform(1, 0, 0, 1, 0, 0); ctx.drawImage(hl, 0, 0); ctx.restore();
  }
  if (S.hoverColony && S.hoverColony.id !== selId && colonyPath(S.hoverColony.id, 30 * view.s)) { ctx.fillStyle = 'rgba(170,240,200,.16)'; ctx.fill(); }
  // V9.4.0: reserva presa da colônia, atrás dos fitos, semitransparente.
  if (F.biomass && F.biomass.length && S.layers.biomass !== false) {
    const bio = F.biomass, trapped = F.biomass_trapped || [];
    ctx.fillStyle = 'rgba(122,78,40,.45)';
    for (let k = 0, n = 0; k < bio.length; k += 3, n++) {
      if (!trapped[n]) continue;
      const [sx, sy] = toScreen(bio[k], bio[k + 1]); const r = Math.max(1.4, bio[k + 2] * view.s);
      if (sx < -r - 4 || sy < -r - 4 || sx > cw + r + 4 || sy > ch + r + 4) continue;
      ctx.beginPath(); ctx.arc(sx, sy, r, 0, 6.283); ctx.fill();
    }
  }
  // V6.0.2: ligações entre fitos da mesma colônia
  const links = F.food_links;
  if (links && links.length) {
    ctx.strokeStyle = 'rgba(184,239,122,.55)'; ctx.lineWidth = Math.max(0.6, 2.2 * view.s); ctx.beginPath();
    for (let k = 0; k < links.length; k += 2) {
      const a = links[k] * 2, b = links[k + 1] * 2;
      const [ax, ay] = toScreen(F.food[a], F.food[a + 1]), [bx, by] = toScreen(F.food[b], F.food[b + 1]);
      if ((ax < -40 && bx < -40) || (ay < -40 && by < -40) || (ax > cw + 40 && bx > cw + 40) || (ay > ch + 40 && by > ch + 40)) continue;
      ctx.moveTo(ax, ay); ctx.lineTo(bx, by);
    }
    ctx.stroke();
  }
  ctx.fillStyle = 'rgba(140,210,140,.85)';
  const fr = Math.max(1.1, 5 * view.s), style = F.food_style;
  for (let i = 0; i < F.food.length; i += 2) {
    const [sx, sy] = toScreen(F.food[i], F.food[i + 1]); if (sx < -4 || sy < -4 || sx > cw + 4 || sy > ch + 4) continue;
    let r = fr;
    if (style && style.length) { const v = style[i >> 1] >>> 0; ctx.fillStyle = '#' + (v & 0xFFFFFF).toString(16).padStart(6, '0'); r = fr * Math.sqrt(1 + (v >>> 24) / 255); }
    ctx.fillRect(sx - r, sy - r, r * 2, r * 2);
  }
  // V6.1.0: biomassa (marrom; presa com contorno escuro)
  const bio = F.biomass;
  if (bio && bio.length && S.layers.biomass !== false) {
    const trapped = F.biomass_trapped || [];
    for (let k = 0, n = 0; k < bio.length; k += 3, n++) {
      const [sx, sy] = toScreen(bio[k], bio[k + 1]); const r = Math.max(1.4, bio[k + 2] * view.s);
      if (trapped[n] || sx < -r - 4 || sy < -r - 4 || sx > cw + r + 4 || sy > ch + r + 4) continue;
      ctx.fillStyle = 'rgba(166,112,60,.85)';
      ctx.beginPath(); ctx.arc(sx, sy, r, 0, 6.283); ctx.fill();
    }
  }
  // células
  const selIdx = S.selected != null ? cellIndex(S.selected) : -1;
  for (let i = 0; i < F.ids.length; i++) {
    const [sx, sy] = toScreen(F.xs[i], F.ys[i]); const r = Math.max(2.4, F.radii[i] * view.s);
    if (sx < -r - 50 || sy < -r - 50 || sx > cw + r + 50 || sy > ch + r + 50) continue;
    const c = F.colors[i], R = c >> 16 & 255, G = c >> 8 & 255, B = c & 255;
    if (S.layers.cones) { ctx.strokeStyle = `rgba(${R},${G},${B},${i === selIdx ? .6 : .14})`; ctx.lineWidth = 1; ctx.beginPath(); ctx.arc(sx, sy, F.ranges[i] * view.s, 0, 6.283); ctx.stroke(); }
    const dim = F.lineage_mask && F.lineage_mask.length === F.ids.length && !F.lineage_mask[i];
    ctx.fillStyle = `rgba(${R},${G},${B},${dim ? .1 : .92})`; ctx.beginPath(); ctx.arc(sx, sy, r, 0, 6.283); ctx.fill();
    if (r > 4) { ctx.fillStyle = 'rgba(255,255,255,.28)'; ctx.beginPath(); ctx.arc(sx - r * 0.28, sy - r * 0.28, r * 0.3, 0, 6.283); ctx.fill(); }
    if (F.species?.length && !dim) especieContorno(ctx, F.species[i], sx, sy, r);
    if (S.layers.conflicts && F.crowded[i]) { ctx.strokeStyle = 'rgba(229,104,107,.95)'; ctx.lineWidth = 1.5; ctx.beginPath(); ctx.arc(sx, sy, r + 2.5, 0, 6.283); ctx.stroke(); }
  }
  if (selIdx >= 0) {
    const [sx, sy] = toScreen(F.xs[selIdx], F.ys[selIdx]), r = Math.max(2, F.radii[selIdx] * view.s);
    ctx.strokeStyle = '#fff'; ctx.lineWidth = 2; ctx.beginPath(); ctx.arc(sx, sy, r + 4, 0, 6.283); ctx.stroke();
    ctx.strokeStyle = 'rgba(90,169,230,.6)'; ctx.lineWidth = 1; ctx.beginPath(); ctx.arc(sx, sy, r + 9, 0, 6.283); ctx.stroke();
    if (isCel()) { const k = (Math.sin(performance.now() / 260) + 1) / 2; ctx.save(); ctx.shadowColor = '#5aa9e6'; ctx.shadowBlur = 14 + 10 * k; ctx.strokeStyle = `rgba(90,169,230,${0.55 + 0.4 * k})`; ctx.lineWidth = 3; ctx.beginPath(); ctx.arc(sx, sy, r + 14 + 6 * k, 0, 6.283); ctx.stroke(); ctx.restore(); }
    if (S.layers.cones) { ctx.setLineDash([3, 4]); ctx.strokeStyle = 'rgba(255,255,255,.4)'; const R = F.ranges[selIdx] * view.s; for (let k = 0; k < 4; k++) { const a = Math.PI / 4 + k * Math.PI / 2; ctx.beginPath(); ctx.moveTo(sx, sy); ctx.lineTo(sx + Math.cos(a) * R, sy + Math.sin(a) * R); ctx.stroke(); } ctx.setLineDash([]); }
  }
    // V13.3.0: fito observado (Seres vivos › Fitoplâncton › Indivíduo).
    if (isFitoInd() && !S.collapsed && F.phyto) {
      const [px, py] = toScreen(F.phyto.x, F.phyto.y), k = (Math.sin(performance.now() / 260) + 1) / 2, pr = Math.max(6, 7 * view.s);
      ctx.save(); ctx.shadowColor = '#5fbf86'; ctx.shadowBlur = 10 + 8 * k; ctx.strokeStyle = `rgba(95,191,134,${0.6 + 0.4 * k})`; ctx.lineWidth = 2.5;
      ctx.beginPath(); ctx.arc(px, py, pr, 0, 6.283); ctx.stroke(); ctx.restore();
    }
  } // fim do desenho clássico
  // hover
  const tip = $('#tip');
  // V9.4.0: flags com lugar (V12.0.2: no ASCII viram caracteres)
  if (!ascii) for (const f of (S.flags || [])) {
    const [fx, fy] = toScreen(f.x, f.y); if (fx < -30 || fy < -30 || fx > cw + 30 || fy > ch + 30) continue;
    ctx.strokeStyle = '#e3b341'; ctx.lineWidth = 2; ctx.beginPath(); ctx.moveTo(fx, fy); ctx.lineTo(fx, fy - 22); ctx.stroke();
    ctx.fillStyle = '#e3b341'; ctx.beginPath(); ctx.moveTo(fx, fy - 22); ctx.lineTo(fx + 16, fy - 17); ctx.lineTo(fx, fy - 12); ctx.fill();
    ctx.fillStyle = '#111'; ctx.font = 'bold 9px sans-serif'; ctx.fillText(String(f.n), fx + 2, fy - 14);
  }
  if (S.flagPlacing && mouse.inside) {
    $('#tip').style.display = 'block'; $('#tip').style.left = (mouse.x + 14) + 'px'; $('#tip').style.top = (mouse.y + 12) + 'px';
    $('#tip').innerHTML = `<b>🚩 colocando a flag nº ${S.flagPlacing}</b><br><span class="muted">clique no mapa · Esc cancela</span>`;
    cv.style.cursor = 'crosshair';
  } else if (mouse.inside && !S.insert && !(editingMap())) {
    const [wx, wy] = toWorld(mouse.x, mouse.y); const h = cellAt(wx, wy);
    if (h >= 0) {
      const [sx, sy] = toScreen(F.xs[h], F.ys[h]), r = Math.max(2, F.radii[h] * view.s);
      if (!ascii) { ctx.strokeStyle = 'rgba(255,255,255,.55)'; ctx.lineWidth = 1; ctx.beginPath(); ctx.arc(sx, sy, r + 3, 0, 6.283); ctx.stroke(); }
      tip.style.display = 'block'; tip.style.left = (mouse.x + 14) + 'px'; tip.style.top = (mouse.y + 12) + 'px';
      tip.innerHTML = `<b>Célula #${F.ids[h]}</b><br><span class="muted">energia</span> <span class="mono">${fmt(F.energies[h])}</span> · <span class="muted">raio</span> <span class="mono">${fmt(F.radii[h], 1)}</span><br><span class="muted">clique para abrir</span>`;
      cv.style.cursor = 'pointer';
    } else if (S.hoverColony) {
      tip.style.display = 'block'; tip.style.left = (mouse.x + 14) + 'px'; tip.style.top = (mouse.y + 12) + 'px';
      tip.innerHTML = `<b>Colônia #${S.hoverColony.id}</b> · <span class="mono">${fmt(S.hoverColony.n)}</span> fitos<br><span class="muted">clique para abrir</span>`;
      cv.style.cursor = 'pointer';
    } else { tip.style.display = 'none'; cv.style.cursor = mouse.down && mouse.moved ? 'grabbing' : 'default'; }
  } else tip.style.display = 'none';
  // fantasma de inserção
  if (ghost) {
    const ok = ghost.ok;
    if (!ascii) {
    ctx.fillStyle = ok ? 'rgba(90,169,230,.35)' : 'rgba(229,104,107,.3)'; ctx.strokeStyle = ok ? '#5aa9e6' : '#e5686b'; ctx.lineWidth = 1.5; ctx.setLineDash([4, 3]);
    ctx.beginPath(); ctx.arc(mouse.x, mouse.y, ghost.r, 0, 6.283); ctx.fill(); ctx.stroke(); ctx.setLineDash([]);
    }
    cv.style.cursor = ok ? 'crosshair' : 'not-allowed';
  }
  // pincel e laço do mapa
  if (editingMap() && mouse.inside && MAP) {
    if (SUN_TOOLS.includes(S.mapTool)) {
      cv.style.cursor = 'crosshair';
      if (!ascii) {
      ctx.strokeStyle = S.mapTool === 'shade' ? '#8fa3b8' : '#e3b341'; ctx.lineWidth = 1.5;
      ctx.beginPath(); ctx.arc(mouse.x, mouse.y, Math.max(3, SUNB.radius * view.s), 0, 6.283); ctx.stroke();
      ctx.setLineDash([4, 4]); ctx.beginPath(); ctx.arc(mouse.x, mouse.y, Math.max(2, SUNB.radius * SUNB.hardness * view.s), 0, 6.283); ctx.stroke(); ctx.setLineDash([]);
      }
    } else {
      const cell = MAP.world_width / MAP.width;
      if (!ascii) { ctx.strokeStyle = S.mapTool === 'eraser' ? '#e5686b' : '#cfd6dd'; ctx.lineWidth = 1.5; ctx.beginPath(); ctx.arc(mouse.x, mouse.y, Math.max(3, (S.brush + 0.5) * cell * view.s), 0, 6.283); ctx.stroke(); }
      cv.style.cursor = 'none';
    }
  }
  if (!ascii) drawSpotter();
  ctx.restore();
  ctx.strokeStyle = ARENA.bd; ctx.lineWidth = 1; ctx.strokeRect(x0 + .5, y0 + .5, ww - 1, hh - 1);
  if (MAP && (S.layers.sun || (S.tab === 'mundo' && (S.sub || {}).mundo === 'a-sol' && SUN_TOOLS.includes(S.mapTool)))) drawLightLegend(cw, ch);
}
function drawChem(x0, y0, ww, hh) {
  const c = F.chem; chemCv.width = c.width; chemCv.height = c.height;
  const g = chemCv.getContext('2d'), img = g.createImageData(c.width, c.height);
  const col = { PG: [90, 169, 230], PF: [110, 205, 120] }[S.layers.chemSel] || [190, 140, 240];
  for (let i = 0; i < c.values.length; i++) { img.data[i * 4] = col[0]; img.data[i * 4 + 1] = col[1]; img.data[i * 4 + 2] = col[2]; img.data[i * 4 + 3] = Math.floor(c.values[i] * 0.55); }
  g.putImageData(img, 0, 0); ctx.imageSmoothingEnabled = true; ctx.drawImage(chemCv, x0, y0, ww, hh);
}
function flowData() {
  const key = `${S.envApplied.flow_preset}|${S.envApplied.flow_intensity}|${S.envApplied.flow_on}|${F.map_version}`;
  if (FLOW.key !== key && !FLOW.loading) {
    FLOW.loading = true;
    invoke('flow_vectors', { columns: 48, rows: 27 }).then(v => { FLOW = { key, data: v }; }).catch(() => { FLOW.loading = false; });
  }
  return FLOW.data;
}
function drawFlow() {
  const v = flowData(); ctx.fillStyle = 'rgba(160,175,190,.38)';
  for (let i = 0; i < v.length; i += 4) {
    const m = Math.hypot(v[i + 2], v[i + 3]); if (m < 0.05) continue;
    const [sx, sy] = toScreen(v[i], v[i + 1]), a = Math.atan2(v[i + 3], v[i + 2]), L = 8;
    ctx.save(); ctx.translate(sx, sy); ctx.rotate(a); ctx.beginPath(); ctx.moveTo(L, 0); ctx.lineTo(-L * 0.6, -L * 0.45); ctx.lineTo(-L * 0.6, L * 0.45); ctx.closePath(); ctx.fill(); ctx.restore();
  }
}
let lastStroke = 0;
function stroke(wx, wy) {
  const now = performance.now(); if (now - lastStroke < 25) return; lastStroke = now;
  LIB.touched[SUN_TOOLS.includes(S.mapTool) ? 'sol' : 'construcao'] = true;
  if (SUN_TOOLS.includes(S.mapTool)) { send({ type: 'map_sun_paint', x: wx, y: wy, radius: SUNB.radius, peak: SUNB.peak, hardness: SUNB.hardness, erase: S.mapTool === 'shade' }); return; }
  send({ type: 'map_stroke', erase: S.mapTool === 'eraser', x: wx, y: wy, radius: S.brush });
}
cv.addEventListener('mousemove', e => {
  const r = cv.getBoundingClientRect(); mouse.x = e.clientX - r.left; mouse.y = e.clientY - r.top; mouse.inside = true;
  if (!mouse.down) return;
  if (Math.abs(mouse.x - mouse.sx) + Math.abs(mouse.y - mouse.sy) > 4) mouse.moved = true;
  if (S.mode === 'petri') { if (mouse.moved) petriPan(e.movementX, e.movementY); return; }
  const editing = editingMap() && mouse.btn === 0;
  if (editing) { const [wx, wy] = toWorld(mouse.x, mouse.y); stroke(wx, wy); }
  else if (mouse.moved) { cam.cx -= e.movementX / view.s; cam.cy -= e.movementY / view.s; S.follow = false; }
});
cv.addEventListener('mouseleave', () => { mouse.inside = false; if (mouse.down && mouse.lasso.length) finishLasso(); mouse.down = false; });
cv.addEventListener('mousedown', e => {
  mouse.down = true; mouse.moved = false; mouse.sx = mouse.x; mouse.sy = mouse.y; mouse.btn = e.button;
  if (S.mode === 'petri') return;
  if (e.button === 2 && S.insert) { ACT.insert(); return; }
  if (editingMap() && e.button === 0) { const [wx, wy] = toWorld(mouse.x, mouse.y); lastStroke = 0; stroke(wx, wy); }
});
function finishLasso() { if (mouse.lasso.length >= 3) send({ type: 'map_sun', points: mouse.lasso }); mouse.lasso = []; }
cv.addEventListener('contextmenu', e => e.preventDefault());
// V13.4.1: duplo clique numa placa enquadra só ela.
cv.addEventListener('dblclick', e => { if (S.mode !== 'petri') return; const r = cv.getBoundingClientRect(); petriFocus(e.clientX - r.left, e.clientY - r.top); });
cv.addEventListener('mouseup', e => {
  const click = mouse.down && !mouse.moved; mouse.down = false;
  if (S.mode === 'petri') { if (click && e.button === 0) petriClick(mouse.x, mouse.y); return; }
  if (!click || e.button !== 0) return;
  const [wx, wy] = toWorld(mouse.x, mouse.y);
  if (S.flagPlacing) {
    const numero = S.flagPlacing; S.flagPlacing = null;
    S.flags = S.flags || []; S.flags.push({ n: numero, x: wx, y: wy });
    send({ type: 'record_mark', text: '', numero, x: wx, y: wy }); renderStage(); return;
  }
  if (S.insert) {
    if (S.insertKind === 'fito') { send({ type: 'insert_phyto', x: wx, y: wy, genes: S.insertGenes || null }); }
    else { if (!S.insertOk) { say('Posição inválida: parede, borda ou célula no lugar', false); return; } send({ type: 'insert', x: wx, y: wy, neural: S.insKey || S.init.neural }); }
    S.insertCount = (S.insertCount || 0) + 1; renderPanel(); renderStage(); return;
  }
  if (editingMap()) return;
  if (isFitoInd()) { sendPhytoPanel([wx, wy]); return; }
  const h = cellAt(wx, wy); if (h >= 0) { selectCell(F.ids[h]); return; }
  // V9.5.1: procura a colônia na hora do clique (enquanto o botão está
  // apertado o hover fica desligado, e por isso o clique não abria nada).
  const col = colonyAt(wx, wy); if (col) openColony(col.id);
});
cv.addEventListener('wheel', e => {
  e.preventDefault(); if (S.mode === 'petri') { petriZoomAt(mouse.x, mouse.y, e.deltaY < 0 ? 1.15 : 1 / 1.15); return; } const [wx, wy] = toWorld(mouse.x, mouse.y);
  if (isAscii()) cam.zoom = NGU_ASCII.nextZoom(cam.zoom, asciiScale() / cam.zoom, e.deltaY < 0 ? 1 : -1);
  else cam.zoom = clamp(cam.zoom * (e.deltaY < 0 ? 1.15 : 1 / 1.15), 1, 40);
  const d = window.devicePixelRatio || 1, cw = cv.width / d, ch = cv.height / d, fit = Math.min((cw - 48) / INFO.world_width, (ch - 48) / INFO.world_height), s = fit * cam.zoom;
  cam.cx = wx - (mouse.x - cw / 2) / s; cam.cy = wy - (mouse.y - ch / 2) / s;
  if (cam.zoom === 1) { cam.cx = INFO.world_width / 2; cam.cy = INFO.world_height / 2; }
  renderStage();
}, { passive: false });

/* ------------------------------ Laços de dados ------------------------------ */
let fps = 60, frames = 0, fpsT = performance.now(), lastPaused = null, lastSpeed = null, lastHeadless = null, lastMapDirty = null, lastRec = null, lastEnvVersion = null;
let frameBusy = false;
async function pollFrame() {
  if (frameBusy) return; frameBusy = true;
  try {
    const f = await invoke('frame');
    const prev = F; F = f;
    if (F.notice && F.notice.seq !== S.lastNoticeSeq) { S.lastNoticeSeq = F.notice.seq; if (F.notice.text) say(F.notice.text, F.notice.ok); refreshStorage(); }
    if (F.bank_version !== lastBankVersion) { lastBankVersion = F.bank_version; refreshCatalog(); }
    if (F.env && F.env_version !== lastEnvVersion) {
      const first = lastEnvVersion === null; lastEnvVersion = F.env_version;
      if (!first) { agendaEventos(prev?.tick ?? 0, F.tick); S.env = { ...F.env }; S.envApplied = { ...F.env }; if (F.init) { S.init = { ...F.init }; S.initApplied = { ...F.init }; } FLOW.key = ''; if (MAP) buildMap(MAP); if (S.presetPending) { S.presetBase = S.presetBase || {}; for (const sec of Object.keys(S.presetPending)) S.presetBase[sec] = { snap: presetSnap(sec) }; S.presetPending = null; } renderAll(); }
    }
    if (F.map_version !== lastMapVersion) { lastMapVersion = F.map_version; MAP = await invoke('map_data'); buildMap(MAP); }
    if (F.paused !== lastPaused || F.speed !== lastSpeed || (F.rec_mode || '') !== lastRec) { lastPaused = F.paused; lastSpeed = F.speed; lastRec = F.rec_mode || ''; renderTop(); }
    if (F.headless !== lastHeadless) { lastHeadless = F.headless; renderStage(); renderTop(); }
    if (F.map_dirty !== lastMapDirty) { lastMapDirty = F.map_dirty; renderRail(); if (S.tab === 'mundo') { renderPanel(); renderStage(); } }
    if (S.selected != null && !F.detail && prev && prev.detail) { pendingDetailRender = true; }
    if (pendingDetailRender && isCel()) { pendingDetailRender = false; renderPanel(); }
  } catch (err) { console.error(err); }
  frameBusy = false;
}
async function pollTelemetry() {
  try {
    TEL.error = null;
    const b = await invoke('telemetry', { from: TEL.samples.length, epoch: TEL.epoch });
    if (b.epoch !== TEL.epoch) TEL = { epoch: b.epoch, samples: b.samples };
    else if (b.start === TEL.samples.length) TEL.samples.push(...b.samples);
    else TEL.samples = TEL.samples.slice(0, b.start).concat(b.samples);
    if (b.total < TEL.samples.length) { TEL = { epoch: 0, samples: [] }; }
    LEGEND = Object.fromEntries((b.legend || []).map(e => [e.id, e]));
  } catch (err) { console.error(err); TEL.error = String(err); }
}
async function pollGenetics(force) {
  if (!force && !(isCel() && S.cellsView === 'gen' && !S.collapsed && S.mode === 'sessao')) return;
  try { const g = await invoke('genetics'); if (g) { GEN = g; if (isCel() && (S.cellsView === 'gen' || S.cellsView === 'ins')) renderPanel(); } } catch (err) { console.error(err); }
}
function updateLive() {
  if (typeof updatePhytoLive === 'function') updatePhytoLive();
  if (!F) return;
  drawMoveChart();
  spotUpdate();
  const set = (k, v) => document.querySelectorAll(`[data-live="${k}"]`).forEach(el => { if (el.textContent !== v) el.textContent = v; });
  const warmNow = !!F.warmup_phyto; if (lastWarm !== null && warmNow !== lastWarm) renderTop(); lastWarm = warmNow;
  const waitNow = !!F.waiting_cannibals; if (lastWait !== null && waitNow !== lastWait) renderTop(); lastWait = waitNow; set('canw', canibaisText());
  set('warm', warmText());
  set('tick', fmt(F.tick)); set('cells', cellsText()); set('tps', fmt(F.tps)); set('food', fmt(F.food_count)); set('red', fmt(F.red_count ?? 0)); set('cap', fmt(F.capacity_tps) + ' ticks/s'); set('threads', `em uso: ${fmt(F.threads ?? 1)} de ${fmt(F.max_threads ?? 1)}`);
  set('fps', fps + ' FPS'); set('pubhz', `pub. ${fmt(F.publish_hz)} Hz`); set('pub', `${fmt(F.publish_hz)} Hz`);
  if (F.rec_mode) set('rec', mmss(F.rec_seconds));
  set('run', '#' + String(F.run_id).slice(-7)); set('conflicts', `${fmt(F.crowding_pairs)} pares em conflito`);
  if (F.chem) set('peak', 'pico ' + fmt(F.chem.max, 2) + ' ppm');
  { const wv = document.getElementById('waveBox'); if (wv && (F.tick >> 7) !== updateLive.wk) { updateLive.wk = F.tick >> 7; wv.innerHTML = waveSvg(); } }
  if (S.tab === 'sessao') {
    const cs = document.getElementById('cicloStats'), n = (TEL.samples || []).length; if (cs && n !== updateLive.cn) { updateLive.cn = n; cs.innerHTML = cicloStatsHtml(); }
  }
  if (S.tab === 'pressao' && F.pressure) {
    const key = JSON.stringify([F.pressure.estado, F.pressure.janelas_ok, F.pressure.estavel, Math.round(F.pressure.progresso_janela * 50), F.pressure.cortes.length, F.pressure.ligado, F.food_count >> 6]);
    if (key !== updateLive.pk) {
      updateLive.pk = key;
      const a = document.getElementById('pressLive'); if (a) a.innerHTML = pressLiveHtml();
      const b = document.getElementById('pressRules'); if (b) b.innerHTML = pressRulesHtml();
      const c = document.getElementById('pressHist'); if (c) c.innerHTML = pressRows(F.pressure.cortes.slice(-8));
    }
  }
  if (F.pressure) { const sk = F.pressure.ligado + F.pressure.estado; if (sk !== updateLive.sk) { updateLive.sk = sk; renderChips(); } }
  if (F.colonies) S.colCount = F.colonies.length;
  if (isCol() && !S.collapsed && F.colonies && F.colonies.length && (S.colPick || S.colonySel == null && S.colGone)) {
    S.colPick = false; const cs = colonyCenters(), from = S.colLastPos;
    let pick = null, bd = Infinity;
    for (const c of F.colonies) { if (c.id === S.colonySel) continue; const p = cs.get(c.id); const d2 = from && p ? (p.x - from[0]) ** 2 + (p.y - from[1]) ** 2 : -c.size; if (d2 < bd) { bd = d2; pick = c.id; } }
    if (pick != null) { const was = S.colGone ? S.colonySel : null; openColony(pick); if (was != null) say(`Colônia #${was} acabou · seguindo a #${pick}, a mais próxima`, true); }
  }
  if (isCol() && !S.collapsed) {
    if (F.colony && F.colony.id === S.colonySel && F.colony.x != null) S.colLastPos = [F.colony.x, F.colony.y];
    if (S.colonySel != null && F.colony && F.colony.id === S.colonySel) {
      const h = S.colHist; if (h && h.id === F.colony.id && F.tick - h.last >= 100) { h.last = F.tick; h.pts.push(F.colony.size); if (h.pts.length > 300) h.pts.shift(); }
    } else if (S.colonySel != null && F.colonies && !F.colony && !S.colGone && !F.colonies.some(c => c.id === S.colonySel)) {
      S.colGone = true; S.colPick = true;
    }
    const now = performance.now();
    if (!updateLive.ct || now - updateLive.ct > 400) { updateLive.ct = now; const b = document.getElementById('colBody'); if (b) b.innerHTML = colonyBody(); }
  }
  const d = F.detail;
  if (d && isCel() && S.cellsView === 'ind') {
    if (!document.querySelector(`.cellhead`) || !document.querySelector('.cellhead b')?.textContent.includes('#' + d.id)) { renderPanel(); return; }
    set('cE', `${fmt(d.energy, 1)} / ${fmt(d.capacity)}`); set('cAge', `${fmt(d.age)} / ${fmt(d.max_age)}`); set('cKids', fmt(d.children));
    set('cConn', `${d.connections} / ${d.active_nodes}`); set('cSim', d.similar_id != null ? `#${d.similar_id} · ${fmt(d.similar * 100, 1)}%` : 'sem outra célula');
    set('cRad', fmt(d.radius, 1) + ' u'); set('cSize', fmt(d.radius / INFO.cell_radius, 2) + ' R'); set('cRange', fmt(d.sensor_range) + ' u'); set('cCost', fmt(d.sensor_cost, 4) + '/tick');
    const b = document.querySelector('[data-live="cEbar"]'); if (b) b.style.width = clamp(d.energy / d.capacity * 100, 0, 100) + '%';
    document.querySelectorAll('[data-nn]').forEach(n => { const i = +n.dataset.nn; if (!d.active[i] || n.dataset.unread) return; const v = d.slots[i] || 0; n.setAttribute('fill', sigColor(v)); n.setAttribute('r', 3 + Math.min(1, Math.abs(v)) * 2); });
    document.querySelectorAll('[data-w]').forEach(p => { const w = d.wires[+p.dataset.w]; if (w) p.setAttribute('stroke-opacity', 0.15 + Math.min(1, Math.abs(w[3])) * 0.7); });
  } else if (S.selected != null && !d && isCel() && S.cellsView === 'ind' && document.querySelector('.cellhead') && cellIndex(S.selected) < 0) {
    const dead = S.selected, kids = (S.obsKids || []).filter(id => cellIndex(id) >= 0);
    let next = kids.length ? kids[Math.floor(Math.random() * kids.length)] : null, why = 'o filho';
    if (next == null && S.obsPos) { next = nearestCell(S.obsPos[0], S.obsPos[1], dead); why = 'a mais próxima (sem filhos vivos)'; }
    if (next != null) { say(`#${dead} morreu · seguindo ${why} #${next}`, true); S.selected = next; send({ type: 'select', id: next }); pendingDetailRender = true; renderPanel(); }
    else { say(`A célula #${dead} morreu`, false); S.selected = null; S.follow = false; send({ type: 'select', id: null }); renderPanel(); }
  }
  if (d && isCel()) { S.obsKids = d.family?.children_alive || []; const i = cellIndex(d.id); if (i >= 0) S.obsPos = [F.xs[i], F.ys[i]]; }
}
function demoRender() { if (S.tab === 'demografia' && !S.collapsed) renderPanel(); if (S.demoFull) renderStage(); demoHoverApply(); }
function demoValAt(k, frac) {
  const s = DEMO.ser[k]; if (!s || !s.ticks.length) return null;
  const tt = s.t0 + frac * (s.t1 - s.t0); let bi = 0, bd = Infinity; s.ticks.forEach((x, i) => { const d = Math.abs(x - tt); if (d < bd) { bd = d; bi = i; } });
  return { tick: s.ticks[bi], vals: s.series.map(se => ({ c: se.c, v: se.d[bi] })) };
}
function demoHoverApply() {
  const f = DEMO.hover;
  document.querySelectorAll('.dcomp').forEach(c => { const h = c.querySelector('.dhov'); const svg = c.querySelector('svg'); if (!h) return; if (f == null || !svg) { h.style.display = 'none'; return; } const r = svg.getBoundingClientRect(), cr = c.getBoundingClientRect(); h.style.display = 'block'; h.style.left = (r.left - cr.left + f * r.width) + 'px'; });
  document.querySelectorAll('.dval').forEach(el => { if (el.dataset.orig == null) el.dataset.orig = el.innerHTML; if (f == null) { el.innerHTML = el.dataset.orig; return; } const v = demoValAt(el.dataset.k, f); if (!v) return; el.innerHTML = `<span class="muted">tick ${fmt(v.tick)}</span> ` + v.vals.map(x => `<b style="color:${x.c}">${fmt(x.v, Math.abs(x.v) < 10 ? 2 : 0)}</b>`).join(' · '); });
}
document.addEventListener('mousemove', e => {
  const g = DEMO.drag;
  if (g && g.kind === 'grip') { const h = Math.max(70, Math.min(900, g.h0 + e.clientY - g.y0)); g.el.style.setProperty('--h', Math.round(h / g.n) + 'px'); g.el.classList.add('dh'); g.h = h; return; }
  if (g && g.kind === 'brush') { const dx = (e.clientX - g.x0) / g.w * (g.last - g.first); let a = g.a0, b = g.b0; if (g.which === 'a') a = Math.min(g.b0 - 1, g.a0 + dx); else if (g.which === 'b') b = Math.max(g.a0 + 1, g.b0 + dx); else { const span = g.b0 - g.a0; a = Math.max(g.first, Math.min(g.last - span, g.a0 + dx)); b = a + span; } S.demoRange = { from: a, to: b }; S.demoWin = 'custom'; S.demoFollow = b >= g.last - 1 && S.demoFollow !== false; const bw = g.el.querySelector('.bwin'); bw.style.left = ((a - g.first) / (g.last - g.first) * 100) + '%'; bw.style.width = ((b - a) / (g.last - g.first) * 100) + '%'; return; }
  const svg = e.target.closest && e.target.closest('.dcomp svg');
  if (svg) { const r = svg.getBoundingClientRect(); DEMO.hover = clamp((e.clientX - r.left) / r.width, 0, 1); demoHoverApply(); }
  else if (DEMO.hover != null && !(e.target.closest && e.target.closest('.dcomp'))) { DEMO.hover = null; demoHoverApply(); }
});
document.addEventListener('mousedown', e => {
  const gr = e.target.closest && e.target.closest('.dgrip');
  if (gr) { e.preventDefault(); const el = gr.closest('.dcomp'), lay = demoLayout(), i = +gr.dataset.idx; DEMO.busy = true; DEMO.drag = { kind: 'grip', el, i, y0: e.clientY, h0: lay[i]?.h || el.getBoundingClientRect().height - 40, n: lay[i]?.ks.length || 1 }; return; }
  const bw = e.target.closest && e.target.closest('[data-bw]');
  if (bw) { e.preventDefault(); const el = bw.closest('.dbrush'), w = windowSamples(); DEMO.busy = true; DEMO.drag = { kind: 'brush', el, which: bw.dataset.bw, x0: e.clientX, w: el.getBoundingClientRect().width, first: +el.dataset.first, last: +el.dataset.last, a0: w[0]?.tick ?? +el.dataset.first, b0: w[w.length - 1]?.tick ?? +el.dataset.last }; e.stopPropagation(); }
}, true);
window.addEventListener('mouseup', () => {
  const g = DEMO.drag; if (!g) return; DEMO.drag = null; DEMO.busy = false;
  if (g.kind === 'grip' && g.h) { const lay = demoLayout().slice(); lay[g.i] = { ...lay[g.i], h: Math.round(g.h) }; DEMO.layout = lay; demoSave(); }
  demoRender();
});
document.addEventListener('dragstart', e => { const h = e.target.closest && e.target.closest('.dhandle'); if (!h || DEMO.sel.size) return; DEMO.dragIdx = +h.dataset.idx; e.dataTransfer.effectAllowed = 'move'; try { e.dataTransfer.setData('text/plain', h.dataset.idx); } catch { } DEMO.busy = true; });
document.addEventListener('dragover', e => { const c = e.target.closest && e.target.closest('.dcomp'); if (DEMO.dragIdx == null || !c) return; e.preventDefault(); document.querySelectorAll('.dcomp.dover').forEach(x => x.classList.remove('dover')); c.classList.add('dover'); });
document.addEventListener('drop', e => { const c = e.target.closest && e.target.closest('.dcomp'); if (DEMO.dragIdx == null || !c) return; e.preventDefault(); const from = DEMO.dragIdx, to = +c.dataset.idx; DEMO.dragIdx = null; DEMO.busy = false; if (from === to) { demoRender(); return; } const lay = demoLayout().slice(); const [it] = lay.splice(from, 1); lay.splice(to, 0, it); DEMO.layout = lay; demoSave(); demoRender(); });
document.addEventListener('dragend', () => { if (DEMO.dragIdx != null) { DEMO.dragIdx = null; DEMO.busy = false; demoRender(); } });
function loop(now) {
  frames++; if (now - fpsT > 1000) { fps = Math.round(frames * 1000 / (now - fpsT)); frames = 0; fpsT = now; }
  if (S.mode === 'petri' || (!F?.headless && S.mode !== 'lab')) { if (DRAWLOG.on) { const t = performance.now(); draw(); DRAWLOG.ms.push(performance.now() - t); } else draw(); }
  requestAnimationFrame(loop);
}

/* ------------------------------ Tooltip próprio ------------------------------ */
// O tooltip nativo (<title>) demora e quase não se acerta nos nós pequenos da
// rede. Este aparece na hora sobre qualquer elemento com data-tip.
function tipEl() { let t = $('#uitip'); if (!t) { t = document.createElement('div'); t.id = 'uitip'; t.className = 'uitip'; document.body.appendChild(t); } return t; }
document.addEventListener('mousemove', e => {
  const el = e.target?.closest?.('[data-tip]');
  const t = tipEl();
  if (!el) { t.style.display = 'none'; return; }
  let text = el.dataset.tip;
  const slot = el.dataset.tipslot;
  if (slot != null && el.dataset.tiplive === '1' && el.closest('#nnBox') && F?.detail?.slots) text += ` · ${(+F.detail.slots[+slot] || 0).toFixed(2)}`;
  t.textContent = text; t.style.display = 'block';
  const x = Math.min(e.clientX + 14, window.innerWidth - t.offsetWidth - 8), y = Math.min(e.clientY + 14, window.innerHeight - t.offsetHeight - 8);
  t.style.left = x + 'px'; t.style.top = y + 'px';
});

/* ------------------------------ Início ------------------------------ */
async function boot() {
  if (!TAURI) { $('#boot').innerHTML = '<b>New Gods Unlimited</b><span>Esta página precisa rodar dentro do aplicativo.</span>'; return; }
  INFO = await invoke('info');
  if (INFO.topology) TOPO = INFO.topology;
  let savedTheme = 'dark'; try { savedTheme = localStorage.getItem('ngu-theme') || 'dark'; } catch { }
  setTheme(savedTheme);
  refreshStorage();
  S.env = { ...INFO.env }; S.envApplied = { ...INFO.env };
  S.init = { ...INFO.init }; S.initApplied = { ...INFO.init };
  cam.cx = INFO.world_width / 2; cam.cy = INFO.world_height / 2;
  resize();
  await pollFrame(); await pollTelemetry();
  $('#boot').remove();
  renderAll();
  setInterval(pollFrame, 33);
  setInterval(updateLive, 250);
  setInterval(async () => { await pollTelemetry(); if (DEMO.busy) return; if (S.tab === 'demografia' && !S.collapsed) { renderPanel(); demoHoverApply(); } if (S.demoFull || S.pressFull) { renderStage(); demoHoverApply(); } }, 1500);
  setInterval(() => pollGenetics(false), 2000);
  setInterval(renderChips, 1000);
  requestAnimationFrame(loop);
}
boot().catch(err => { console.error(err); const b = $('#boot'); if (b) b.innerHTML = `<b>Não foi possível iniciar</b><span class="mono">${esc(err)}</span>`; });
