/* V13.1.0 — Placa de Petri.
   Várias placas de 300 × 300, cada uma um mundo próprio no motor (seed e
   regras próprias), rodando em paralelo. Três jeitos de montar: Manual,
   Todas iguais e Combinação de fatores.
   V13.4.0: tudo que se monta aqui é uma bateria (um preset de execução com
   id BAT-0001…). A bateria carrega pausada, só muda antes de rodar, roda até
   o ponto de conclusão e, ao encerrar, vira um log de execução.
   Este arquivo carrega depois do app.js e usa as funções dele. */

const PETRI = {
  started: false, mode: 'fatores', name: 'Experimento 1', count: 7, seedRand: false, seed: '42',
  base: null, overrides: {}, factors: [], replicas: 1, neural: 'baseline', fitos: 1, celulas: 1, lado: 300, aquecer: 0, invasora: '', invasoraFracao: 5, agenda: [],
  sel: null, Q: null, demo: { versao: -1, placas: [] }, speed: 2, modal: null, draft: null, pickQ: '',
  specs: [], mountedSpecs: null, saved: null, layout: null,
  // V13.4.1: zoom e deslocamento da vista das placas (z = 1: grade inteira).
  cam: { z: 1, x: 0, y: 0 },
  // V13.6.1: threads das placas (0 = todos os núcleos) e a placa vista por dentro.
  threads: (() => { try { return +(localStorage.getItem('ngu-petri-threads') || 0) || 0; } catch { return 0; } })(), focoEnviado: undefined,
  // V13.4.0
  bat: null, snap: null, fixas: null, lista: null,
  bm: { filt: 'todas', q: '', sel: null, del: false, loadAsk: false }, varNome: '', endNote: '', log: null,
};
const BAT_ORIGEM = { claude: ['claude', 'do Claude'], usuario: ['meu', 'minha'] };
const PETRI_SPEEDS = ['1×', '4×', '16×', '64×', '256×', 'Máx'];
const PETRI_MODES = {
  manual: ['Manual', 'Clica numa placa e mexe só nela'],
  iguais: ['Todas iguais', 'Tudo que mexer vale para todas'],
  fatores: ['Combinação de fatores', 'As placas saem dos fatores'],
};
const PETRI_TABS = [{ id: 'pexp', label: 'Experimento', icon: 'flask' }, { id: 'biologia', label: 'Biologia', icon: 'bio' }, { id: 'mundo', label: 'Mundo', icon: 'env' }, { id: 'pdemo', label: 'Demografia', icon: 'demo' }];
const pclone = o => JSON.parse(JSON.stringify(o));

/* ---------------- Catálogo de fatores (mesma lista de Biologia e Mundo) ---------------- */
const PETRI_SECOES = [
  ['Biologia', 'Células', 'b-rep', 'Reprodução'], ['Biologia', 'Células', 'b-dec', 'Decisões caras'],
  ['Biologia', 'Células', 'b-corpo', 'Corpo: tamanho e peso'], ['Biologia', 'Células', 'b-gen', 'Genoma e mutação'],
  ['Biologia', 'Fitoplâncton e biomassa', 'b-fito', 'Fitoplâncton'], ['Biologia', 'Fitoplâncton e biomassa', 'b-memb', 'Membrana da colônia'],
  ['Biologia', 'Fitoplâncton e biomassa', 'b-bio', 'Biomassa'],
];
function petriMundoGroups() {
  const acMax = INFO ? +(INFO.max_exclusion / INFO.min_exclusion).toFixed(2) : 3, acScale = INFO ? 1 / INFO.min_exclusion : 1;
  return {
    'a-sol': [['Luz', [
      ['env.sun_intensity', 'Intensidade do sol', 0, 100, 1, '%', '', 100, 0],
      ['env.sun_basal', 'Luz basal', 0, 10, 0.1, '%', '', 100, 1],
      ['env.sun_threshold', 'Luz mínima para reproduzir', 0, 100, 1, '%', '', 100, 0]]],
    ['Modificador: Estações', [
      ['toggle', 'env.pressure_wave_on', 'Estações ligadas'],
      ['env.pressure_wave_mean', 'Intensidade média', 0, 100, 1, '%', '', 100, 0],
      ['env.pressure_wave_amp', 'Amplitude', 0, 100, 1, '%', '', 100, 0],
      ['env.pressure_wave_period', 'Período (um ano)', 1000, 1000000, 1000, 'ticks', '', 1, 0]]],
    ['Sol que anda', [
      ['toggle', 'env.sun_dynamic', 'Sol dinâmico'],
      ['env.sun_spot_radius', 'Raio da mancha de sol (0 = placa toda)', 0, 1000, 10, 'unid.', '', 1, 0],
      ['env.sun_drift_speed', 'Velocidade da deriva', 0, 50, 0.1, 'casas/1k ticks', '', 1, 1],
      ['env.sun_drift_angle', 'Direção da deriva', 0, 359, 1, 'graus', '', 1, 0]]]],
    'a-dens': [['Anti-cramming', [
      ['toggle', 'env.ac_on', 'Anti-cramming ligado'],
      ['env.ac_force', 'Força', 0, 1, 0.05, '', '', 1, 2],
      ['env.ac_distance', 'Espaço mínimo', 1, acMax, 0.05, '× contato', '', acScale, 2]]]],
  };
}
function petriCatalog() {
  const out = [];
  const bio = typeof BIO_GROUPS === 'object' ? BIO_GROUPS : {};
  for (const [area, grupo, card, titulo] of PETRI_SECOES) for (const [g, specs] of bio[card] || []) for (const s of specs) out.push(petriSpec(s, [area, grupo, titulo, g]));
  const mg = petriMundoGroups();
  for (const [card, titulo] of [['a-sol', 'Sol'], ['a-dens', 'Interações']]) for (const [g, specs] of mg[card]) for (const s of specs) out.push(petriSpec(s, ['Mundo', titulo, g]));
  return out;
}
function petriSpec(s, crumb) {
  if (s[0] === 'toggle') return { path: s[1], label: s[2], crumb, toggle: true, min: 0, max: 1, step: 1, unit: '', scale: 1, digits: 0 };
  const step = s[4];
  return { path: s[0], label: s[1], crumb, toggle: false, min: s[2], max: s[3], step, unit: s[5] || '', scale: s[7] ?? 1, digits: s[8] ?? (step < 1 ? (String(step).split('.')[1] || '').length : 0) };
}
function petriValues(f) {
  if (f.toggle) return [false, true];
  const n = clamp(Math.round(f.steps || 1), 1, 30);
  if (n === 1) return [f.from];
  return Array.from({ length: n }, (_, i) => f.from + (f.to - f.from) * i / (n - 1));
}
function petriFmtV(f, v) { return f.toggle ? (v ? 'ligado' : 'desligado') : fmt(v, Math.min(4, f.digits)) + (f.unit === '%' ? '%' : ''); }
function petriLocked(path) { return PETRI.mode === 'fatores' && PETRI.factors.some(f => f.path === path); }
function petriLockedRow(path, label, unit) {
  const f = PETRI.factors.find(x => x.path === path);
  const vals = f ? petriValues(f).map(v => petriFmtV(f, v)).join(' · ') : '';
  return `<div class="field petri-locked" data-row="${path}"><div class="field-top"><label>${label}</label>${unit ? `<span class="unit">${unit}</span>` : ''}<span class="pill ac" style="margin-left:auto" data-tip="Este campo é um fator do experimento: cada placa recebe um valor. Para mexer, edite o fator na aba Experimento.">fator do experimento</span></div><div class="hint mono">${esc(vals)}</div></div>`;
}

/* Sol na placa: sem pincel nem mapa; as Estações ficam aqui. */
function petriSunExtra() {
  return `${slider('env.sun_spot_radius', 'Mancha de sol: raio (0 = placa toda)', 0, 1000, 10, 'unid.', '<span>com raio, só um círculo no centro da placa recebe sol, com borda suave</span>')}`;
}

/* ---------------- Montagem das placas ---------------- */
function petriSeedOf(i) { const b = PETRI.seed.trim(); if (!/^\d+$/.test(b)) return b + (i ? '-' + i : ''); return (BigInt(b) + BigInt(i)).toString(); }
function petriEnvWith(env, f, v) { const [, k] = f.path.split('.'); env[k] = f.toggle ? !!v : v / (f.scale || 1); if (k === 'pressure_wave_on' && v) env.pressure_on = false; return env; }
function petriBuildSpecs() {
  // V13.4.0: bateria com as placas prontas no arquivo: valem como estão.
  if (PETRI.fixas) return PETRI.fixas.map(x => ({ ...pclone(x), vals: [], idx: [], rep: 0 }));
  const base = PETRI.base || S.envApplied;
  if (PETRI.mode !== 'fatores') {
    return Array.from({ length: PETRI.count }, (_, i) => ({
      env: pclone(PETRI.mode === 'manual' && PETRI.overrides[i] ? PETRI.overrides[i] : base),
      seed: PETRI.seedRand ? petriSeedOf(i) : petriSeedOf(0),
      rotulo: PETRI.mode === 'manual' && PETRI.overrides[i] ? 'editada' : '', vals: [], idx: [], rep: 0,
    }));
  }
  let combos = [{ idx: [], vals: [] }];
  for (const f of PETRI.factors) { const vs = petriValues(f); const next = []; for (const c of combos) vs.forEach((v, i) => next.push({ idx: c.idx.concat(i), vals: c.vals.concat(v) })); combos = next; }
  const out = [];
  for (const c of combos) for (let r = 0; r < PETRI.replicas; r++) {
    const env = pclone(base); PETRI.factors.forEach((f, q) => petriEnvWith(env, f, c.vals[q]));
    out.push({ env, seed: petriSeedOf(r), rotulo: c.vals.map((v, q) => petriFmtV(PETRI.factors[q], v)).join(' · '), vals: c.vals, idx: c.idx, rep: r });
  }
  return out;
}
function petriCountPreview() { if (PETRI.fixas) return PETRI.fixas.length; return PETRI.mode === 'fatores' ? PETRI.factors.reduce((a, f) => a * petriValues(f).length, 1) * PETRI.replicas : PETRI.count; }
/* ---------------- V13.4.0: a bateria ---------------- */
function petriNovaMeta() {
  return { id: '', origem: 'usuario', deriva_de: null, descricao: '', pergunta: '', previsao: '', tese: '', criada: '', ate_tick: null, amostra_a_cada: 1000 };
}
function petriUiState() {
  const { mode, count, seedRand, seed, base, overrides, factors, replicas, neural, fitos, celulas, lado, aquecer, invasora, invasoraFracao, agenda } = PETRI;
  return pclone({ mode, count, seedRand, seed, base, overrides, factors, replicas, neural, fitos, celulas, lado, aquecer, invasora, invasoraFracao, agenda });
}
function petriSnapshot() {
  const m = PETRI.bat || {};
  return JSON.stringify([PETRI.name, m.tese || '', m.pergunta || '', m.previsao || '', m.descricao || '', m.ate_tick ?? null, m.amostra_a_cada || 1000, petriUiState(), PETRI.fixas]);
}
function petriDirty() { return !PETRI.bat?.id || PETRI.snap !== petriSnapshot(); }
function petriClaude() { return PETRI.bat?.origem === 'claude'; }
/** A bateria que está na placa é esta, sem mudanças. */
function petriCarregada() { return petriMounted() && !!PETRI.bat?.id && PETRI.Q.bateria_id === PETRI.bat.id && !petriDirty(); }
/** Já rodou e não encerrou: nada muda, só navegar e a velocidade. */
function petriTravada() { return petriMounted() && !!PETRI.Q.bateria_id && PETRI.Q.travada && !PETRI.Q.encerrado; }
function petriEditavel() { return !!PETRI.bat && !petriClaude() && !petriTravada(); }
function petriTrava() {
  if (!PETRI.bat) return 'Abra ou crie uma bateria.';
  if (petriTravada()) return 'A bateria está rodando: ela não muda até você encerrar. Dá para navegar e mudar a velocidade.';
  if (petriClaude()) return 'Bateria do Claude: não muda. Para mexer em qualquer coisa, salve como variação.';
  return '';
}
function petriBateria() {
  const m = PETRI.bat || petriNovaMeta();
  const specs = petriBuildSpecs();
  return {
    formato: 1, id: m.id || '', origem: m.origem || 'usuario', criada: m.criada || '', modificada: m.modificada || '',
    nome: PETRI.name.trim() || 'Bateria sem nome', deriva_de: m.deriva_de || null, descricao: m.descricao || '',
    pergunta: m.pergunta || '', previsao: m.previsao || '', tese: (m.tese || '').trim() || null, premissas: m.premissas || [], aprendizado: m.aprendizado || '',
    modo: PETRI.fixas ? (m.modo || 'arquivo') : PETRI.mode,
    fatores: PETRI.fixas ? (m.fatores ?? null) : (PETRI.mode === 'fatores' ? PETRI.factors.map(f => ({ campo: f.path, nome: f.label, valores: petriValues(f) })) : null),
    replicas: PETRI.mode === 'fatores' && !PETRI.fixas ? PETRI.replicas : 1,
    experimento: { placas: specs.map(x => ({ env: x.env, seed: String(x.seed), rotulo: x.rotulo, agenda: (PETRI.fixas ? x.agenda : PETRI.agenda) || [] })), neural: PETRI.neural, genoma: m.genoma || null, fitos: PETRI.fitos, celulas: PETRI.celulas, lado: PETRI.lado, aquecer: PETRI.aquecer,
      invasora: PETRI.invasora ? { neural: PETRI.invasora, genoma: m.invasora?.neural === PETRI.invasora ? m.invasora.genoma || null : null, fracao: PETRI.invasoraFracao / 100 } : null },
    conclusao: m.ate_tick ? { ate_tick: Math.round(m.ate_tick) } : {},
    amostra_a_cada: Math.max(1, Math.round(m.amostra_a_cada || 1000)),
    ui: PETRI.fixas ? null : petriUiState(),
  };
}
/** Abre uma bateria no editor (sem montar). */
function petriAbrir(b) {
  const u = b.ui && typeof b.ui === 'object' ? b.ui : null;
  PETRI.fixas = null;
  if (u) {
    Object.assign(PETRI, pclone(u));
    if (!PETRI.base) PETRI.base = pclone(b.experimento.placas[0]?.env || S.envApplied);
  } else {
    // Bateria escrita fora da tela (sem o estado da tela): as placas vêm prontas.
    PETRI.fixas = pclone(b.experimento.placas);
    PETRI.mode = 'iguais'; PETRI.count = PETRI.fixas.length; PETRI.overrides = {}; PETRI.factors = [];
    PETRI.base = pclone(PETRI.fixas[0]?.env || S.envApplied);
    PETRI.neural = b.experimento.neural; PETRI.fitos = b.experimento.fitos || 1;
  }
  PETRI.celulas = b.experimento.celulas || PETRI.celulas || 1;
  PETRI.lado = b.experimento.lado || 300; PETRI.aquecer = b.experimento.aquecer || 0;
  PETRI.agenda = u?.agenda ? pclone(u.agenda) : [];
  PETRI.invasora = b.experimento.invasora?.neural || ''; PETRI.invasoraFracao = +((b.experimento.invasora?.fracao ?? 0.05) * 100).toFixed(2);
  PETRI.name = b.nome;
  PETRI.bat = { id: b.id || '', origem: b.origem || 'usuario', deriva_de: b.deriva_de || null, descricao: b.descricao || '', pergunta: b.pergunta || '', previsao: b.previsao || '', premissas: Array.isArray(b.premissas) ? b.premissas.slice() : [], aprendizado: b.aprendizado || '', tese: b.tese || '', criada: b.criada || '', modificada: b.modificada || '', ate_tick: b.conclusao?.ate_tick ?? null, amostra_a_cada: b.amostra_a_cada || 1000, genoma: b.experimento.genoma || null, invasora: b.experimento.invasora || null, modo: b.modo, fatores: b.fatores };
  PETRI.started = true; PETRI.sel = null;
  PETRI.snap = b.id ? petriSnapshot() : null;
  petriLoadSel();
}
async function petriListar() {
  if (!TAURI) return;
  try { PETRI.lista = await invoke('baterias_listar'); } catch (err) { console.error(err); }
}
/** Monta as placas da bateria, pausadas. */
async function petriCarregar(rodar = false) {
  if (!PETRI.bat?.id) { say('Salve a bateria antes de carregar', false); return false; }
  const b = petriBateria();
  if (b.experimento.placas.length > 400) { say('Mais de 400 placas: diminua passos ou réplicas', false); return false; }
  const specs = petriBuildSpecs();
  PETRI.specs = specs; PETRI.mountedSpecs = pclone(specs); PETRI.sel = null; PETRI.demo = { versao: -1, placas: [] };
  try {
    await invoke('petri_carregar', { bateria: b });
    await invoke('petri_comando', { cmd: { type: 'velocidade', valor: PETRI.speed } });
    if (rodar) await invoke('petri_comando', { cmd: { type: 'rodar', valor: true } });
    say(rodar ? `${b.id} rodando` : `${b.id} carregada e pausada: clique em Rodar`);
  } catch (err) { say('Não foi possível carregar: ' + err, false); return false; }
  petriLoadSel(); renderAll();
  return true;
}
/** Salva. `nova`: id novo, vira do usuário (bateria nova ou variação). */
async function petriSalvar(nova, nome) {
  if (!PETRI.bat) return false;
  if (petriTravada()) { say('Encerre o experimento antes de salvar mudanças', false); return false; }
  if (!nova && petriClaude()) { PETRI.varNome = PETRI.name + ' · variação'; PETRI.modal = 'var'; petriModal(); return false; }
  const b = petriBateria();
  if (nova) { b.deriva_de = PETRI.bat.id || PETRI.bat.deriva_de || null; b.id = ''; b.origem = 'usuario'; if (nome) b.nome = nome; }
  try {
    const salva = await invoke('bateria_salvar', { bateria: b, nova: nova || !b.id });
    petriAbrir(salva);
    await petriListar();
    say(nova ? `Salva como ${salva.id} (minha)` : `${salva.id} salva`);
  } catch (err) { say('Não foi possível salvar: ' + err, false); return false; }
  await petriCarregar(false);
  return true;
}
async function petriEncerrar(nota) {
  try {
    const pasta = await invoke('petri_encerrar', { nota, por: PETRI.Q?.concluido ? 'conclusao' : 'pessoa' });
    await petriListar();
    await petriAbrirLog(pasta);
    return true;
  } catch (err) { say('Não foi possível encerrar: ' + err, false); return false; }
}
async function petriAbrirLog(pasta) {
  let resumo = '';
  try { resumo = await invoke('execucao_resumo', { pasta }); } catch (err) { resumo = 'Não deu para ler o RESUMO.md: ' + err; }
  PETRI.log = { pasta, resumo }; PETRI.modal = 'log'; petriModal(); renderAll();
}
function petriMounted() { return !!PETRI.Q?.montado; }

/* Regras: o que está no painel (S.env) vale para a placa selecionada (Manual) ou para a base. */
function petriTargetEnv() { return PETRI.mode === 'manual' && PETRI.sel != null ? (PETRI.overrides[PETRI.sel] || PETRI.base) : PETRI.base; }
function petriLoadSel() { const e = petriTargetEnv(); S.env = pclone(e); S.envApplied = pclone(e); }
function petriApply() {
  if (!envPending().length) return;
  if (!petriEditavel()) { say(petriTrava(), false); return; }
  if (PETRI.fixas) { say('Esta bateria veio com as placas prontas: as regras não mudam pela tela', false); return; }
  if (PETRI.mode === 'manual' && PETRI.sel != null) PETRI.overrides[PETRI.sel] = pclone(S.env);
  else PETRI.base = pclone(S.env);
  S.envApplied = pclone(S.env);
  say((PETRI.mode === 'manual' && PETRI.sel != null ? `Mudou só a placa ${PETRI.sel + 1}` : 'Mudou em todas as placas') + '. Salve a bateria para carregar com a mudança.');
  renderAll();
}

/* ---------------- Entrar e sair do modo ---------------- */
const petriModeOrig = ACT.mode;
ACT.mode = v => {
  if (v === 'petri' && S.mode !== 'petri') {
    PETRI.saved = { env: S.env, envApplied: S.envApplied, tab: S.tab, collapsed: S.collapsed };
    if (!PETRI.base) PETRI.base = pclone(S.envApplied);
    if (!PETRI.neural || !CATALOG.options.some(o => o.key === PETRI.neural)) PETRI.neural = S.init?.neural || 'baseline';
    if (F && !F.paused) { send({ type: 'pause', value: true }); say('O Sandbox foi pausado enquanto a Placa roda'); }
    petriLoadSel(); S.tab = 'pexp'; S.collapsed = false; petriThreads(PETRI.threads);
    if (!PETRI.bat) { PETRI.modal = 'bats'; PETRI.bm.sel = null; }
    petriListar().then(() => { petriModal(); if (S.mode === 'petri') renderPanel(); });
  } else if (v !== 'petri' && S.mode === 'petri') {
    if (petriMounted() && PETRI.Q?.rodando) invoke('petri_comando', { cmd: { type: 'rodar', valor: false } });
    const sv = PETRI.saved || {}; S.env = sv.env || S.env; S.envApplied = sv.envApplied || S.envApplied; S.tab = sv.tab || 'sessao'; S.collapsed = !!sv.collapsed;
    PETRI.modal = null; petriModal();
  }
  petriModeOrig(v); petriModal();
};
function petriBatSel() { return (PETRI.lista?.baterias || []).find(b => b.id === PETRI.bm.sel); }
Object.assign(ACT, {
  async petriRun() {
    const Q = PETRI.Q;
    if (Q?.rodando) { invoke('petri_comando', { cmd: { type: 'rodar', valor: false } }); return; }
    if (!PETRI.bat) { ACT.petriBats(); return; }
    if (petriDirty()) { say(petriClaude() ? 'Bateria do Claude: salve como variação para rodar' : 'Salve a bateria para rodar', false); return; }
    if (Q?.encerrado || Q?.concluido) { say('Experimento no fim: encerre ou recomece', false); return; }
    if (!petriCarregada()) { await petriCarregar(true); return; }
    invoke('petri_comando', { cmd: { type: 'rodar', valor: true } });
  },
  petriFit() { petriFit(); },
  petriDemoModo(v) { if (v === 'sel') return; PETRI.demoModo = v; if (PETRI.sel != null) { PETRI.sel = null; petriLoadSel(); } renderAll(); },
  petriDemoGrupo(v) { PETRI.demoGrupo = v; renderPanel(); },
  petriEntrar() { if (PETRI.sel != null) petriFocusIndex(PETRI.sel); },
  petriSpeed(v) { PETRI.speed = +v; invoke('petri_comando', { cmd: { type: 'velocidade', valor: PETRI.speed } }); renderTop(); },
  petriRecomecar() { petriCarregar(false); },
  petriSave() { petriSalvar(false); },
  petriSaveVar() { PETRI.varNome = PETRI.name + ' · variação'; PETRI.bm.sel = null; PETRI.modal = 'var'; petriModal(); },
  petriEndAsk() { PETRI.endNote = ''; PETRI.modal = 'end'; petriModal(); },
  async petriEndGo() { const n = document.querySelector('[data-pg="endNote"]'); PETRI.modal = null; petriModal(); await petriEncerrar(n ? n.value : ''); },
  petriLogOpen(v) { petriAbrirLog(v); },
  petriLogLast() { if (PETRI.Q?.ultimo_log) petriAbrirLog(PETRI.Q.ultimo_log); },
  petriBats() { PETRI.bm.sel = PETRI.bat?.id || null; PETRI.bm.del = false; PETRI.bm.loadAsk = false; PETRI.modal = 'bats'; petriListar().then(petriModal); petriModal(); },
  petriBmFilt(v) { PETRI.bm.filt = v; PETRI.bm.del = false; petriModal(); },
  petriBmSel(v) { PETRI.bm.sel = v; PETRI.bm.del = false; PETRI.bm.loadAsk = false; petriModal(); },
  async petriBmLoad() {
    const b = petriBatSel(); if (!b) return;
    if (petriTravada() && !PETRI.bm.loadAsk) { PETRI.bm.loadAsk = true; petriModal(); return; }
    if (petriTravada()) { const ok = await petriEncerrar('Encerrada para carregar ' + b.id); if (!ok) return; }
    PETRI.modal = null; petriModal(); petriAbrir(b); await petriCarregar(false);
  },
  async petriBmDel() {
    const b = petriBatSel(); if (!b) return;
    if (!PETRI.bm.del) { PETRI.bm.del = true; petriModal(); return; }
    try { await invoke('bateria_apagar', { id: b.id }); say(`${b.id} apagada`); } catch (err) { say('Não foi possível apagar: ' + err, false); }
    if (PETRI.bat?.id === b.id) { PETRI.bat.id = ''; PETRI.snap = null; }
    PETRI.bm.sel = null; PETRI.bm.del = false; await petriListar(); petriModal(); renderAll();
  },
  petriBmVar() { const b = petriBatSel(); if (!b) return; PETRI.varNome = b.nome + ' · variação'; PETRI.modal = 'var'; petriModal(); },
  petriBmNova() { if (petriTravada()) { say('Encerre o experimento que está rodando antes de criar outra bateria', false); return; } PETRI.modal = 'inicio'; PETRI.bm.nova = true; petriModal(); },
  async petriVarGo() {
    const nome = (document.querySelector('[data-pg="varNome"]')?.value || '').trim();
    const b = PETRI.bm.sel ? petriBatSel() : null;
    if (b && (!PETRI.bat || PETRI.bat.id !== b.id)) {
      if (petriTravada()) { const ok = await petriEncerrar('Encerrada para criar variação de ' + b.id); if (!ok) return; }
      petriAbrir(b);
    }
    PETRI.modal = null; petriModal();
    await petriSalvar(true, nome || PETRI.name + ' · variação');
  },
  petriPickMode(v) {
    if (PETRI.bm.nova || !PETRI.bat) {
      PETRI.bm.nova = false; PETRI.fixas = null; PETRI.overrides = {}; PETRI.factors = [];
      PETRI.bat = petriNovaMeta(); PETRI.snap = null; PETRI.name = 'Nova bateria'; PETRI.base = pclone(S.envApplied);
      // A placa da bateria anterior sai: o que aparece agora é a prévia da nova.
      if (petriMounted()) invoke('petri_comando', { cmd: { type: 'limpar' } }).catch(console.error);
      PETRI.mountedSpecs = null;
    }
    PETRI.mode = v; PETRI.started = true; PETRI.modal = null; PETRI.sel = null; if (v === 'fatores' && !PETRI.factors.length) petriDefaultFactors(); petriLoadSel(); petriModal(); renderAll();
  },
  petriOpenStart() { if (!petriEditavel()) { say(petriTrava(), false); return; } PETRI.modal = 'inicio'; petriModal(); },
  petriCount(v) { PETRI.count = clamp(PETRI.count + (+v), 1, 100); PETRI.sel = null; petriLoadSel(); renderAll(); },
  petriReps(v) { PETRI.replicas = clamp(PETRI.replicas + (+v), 1, 20); renderAll(); },
  petriFitos(v) { const passo = PETRI.lado > 300 ? 10 : 1; PETRI.fitos = clamp(PETRI.fitos + (+v) * passo, 1, PETRI.lado > 300 ? 2000 : 50); renderAll(); },
  petriEspecies() { especiesNaPlaca(); petriLoadSel(); renderAll(); say('Duas espécies prontas: clique em Salvar para rodar'); },
  petriCelulas(v) { PETRI.celulas = clamp(PETRI.celulas + (+v), 1, 500); renderAll(); },
  petriAteOn() { if (!petriEditavel()) return; PETRI.bat.ate_tick = PETRI.bat.ate_tick ? null : 1000000; renderAll(); },
  petriSeedRand() { PETRI.seedRand = !PETRI.seedRand; renderAll(); },
  petriClearSel() { PETRI.sel = null; petriLoadSel(); renderAll(); },
  petriResetPlate() { if (PETRI.sel == null || !petriEditavel()) return; delete PETRI.overrides[PETRI.sel]; petriLoadSel(); renderAll(); say(`Placa ${PETRI.sel + 1} voltou ao conjunto. Salve para valer.`); },
  petriSelect(v) { petriSelect(+v); },
  petriFactorAdd() { if (!petriEditavel()) return; PETRI.modal = 'fator'; PETRI.draft = null; PETRI.pickQ = ''; petriModal(); },
  petriFactorEdit(v) { const f = PETRI.factors[+v]; if (!f || !petriEditavel()) return; PETRI.modal = 'fator'; PETRI.draft = { ...f, editIndex: +v }; petriModal(); },
  petriFactorDel(v) { if (!petriEditavel()) return; PETRI.factors.splice(+v, 1); renderAll(); },
  petriPick(v) { const spec = petriCatalog().find(s => s.path === v); if (!spec) return; const cur = (getF(v) ?? 0) * spec.scale; const span = spec.max - spec.min; PETRI.draft = { ...spec, from: spec.toggle ? 0 : +Math.max(spec.min, Math.min(cur, spec.min + span * 0.2)).toFixed(spec.digits), to: spec.toggle ? 1 : +(spec.min + span * 0.8).toFixed(spec.digits), steps: spec.toggle ? 2 : 5 }; petriModal(); },
  petriDraftOk() { const d = PETRI.draft; if (!d) return; const f = { ...d }; delete f.editIndex; if (d.editIndex != null) PETRI.factors[d.editIndex] = f; else { PETRI.factors = PETRI.factors.filter(x => x.path !== f.path).concat(f); } PETRI.modal = null; PETRI.draft = null; petriModal(); renderAll(); },
  petriModalClose() { PETRI.started = true; PETRI.bm.nova = false; PETRI.modal = null; PETRI.draft = null; petriModal(); renderAll(); },
  petriNeural(v) { PETRI.neural = v; renderAll(); },
});
function petriDefaultFactors() {
  const cat = petriCatalog();
  const sol = cat.find(s => s.path === 'env.sun_intensity');
  if (sol) PETRI.factors = [{ ...sol, from: 30, to: 100, steps: 5 }];
}
function petriSelect(i) {
  if (i == null || i < 0) { PETRI.sel = null; petriLoadSel(); renderAll(); return; }
  if (envPending().length && PETRI.mode === 'manual') say('Mudanças não aplicadas foram descartadas', false);
  PETRI.sel = PETRI.sel === i ? null : i;
  petriLoadSel(); renderAll(); petriCamCtl();
}

/* ---------------- Barra de cima, trilho e painel ---------------- */
function petriProg() {
  const Q = PETRI.Q, ate = PETRI.bat?.ate_tick;
  if (!ate) return `<div class="kv"><small>Conclusão</small><b>quando você encerrar</b></div>`;
  const tick = petriCarregada() || petriTravada() ? (Q?.tick || 0) : 0, f = Math.min(1, tick / ate), done = f >= 1;
  return `<div class="petri-prog ${done ? 'done' : ''}"><div class="petri-prog-t"><span>${done ? 'conclusão alcançada' : 'até a conclusão'}</span><span class="mono" data-plive="pct">${Math.round(f * 100)}%</span></div><div class="tr"><i data-plive="bar" style="width:${f * 100}%"></i></div></div>`;
}
function petriTop() {
  const Q = PETRI.Q, b = PETRI.bat, ep = envPending().length, run = !!Q?.rodando, dirty = b && petriDirty();
  const org = b ? BAT_ORIGEM[b.origem] || BAT_ORIGEM.usuario : null;
  const chip = `<button class="petri-chip" data-act="petriBats" title="Baterias da Placa de Petri">${ic('folder')}<span class="petri-chip-t"><small>${b ? (b.id ? esc(b.id) : 'nova, não salva') + ` · <span class="org ${org[0]}">${org[1]}</span>` : 'bateria'}</small><b>${b ? esc(PETRI.name) : 'Escolher bateria'}</b></span>${b && b.id && dirty ? '<span class="pill wa">alterada</span>' : ''}</button>`;
  let acts = '';
  if (b) {
    if (Q?.encerrado && petriCarregada()) acts = `<button class="btn" data-act="petriLogLast">${ic('folder')}Ver log</button><button class="btn pri" data-act="petriRecomecar">${ic('restart')}Recomeçar</button>`;
    else if (dirty && !petriTravada()) acts = petriClaude() ? `<button class="btn pri" data-act="petriSaveVar">${ic('plus')}Salvar como variação</button>`
      : `<button class="btn pri" data-act="petriSave" title="A bateria precisa estar salva para rodar">${ic('save')}Salvar para rodar</button>`;
    else {
      const fim = Q?.concluido && petriTravada();
      acts = `${fim ? '' : `<button class="btn ${run ? '' : 'pri'}" data-act="petriRun" title="Espaço">${ic(run ? 'pause' : 'play')}${run ? 'Pausar' : 'Rodar'}</button>`}
        <button class="btn ${fim ? 'pri' : 'stop'}" data-act="petriEndAsk" ${petriTravada() ? '' : 'disabled title="Rode a bateria primeiro"'}>${ic('flag')}Encerrar experimento</button>`;
    }
  }
  return `${chip}<div class="runinfo">
      <div class="kv"><small>Tick</small><b class="mono" data-plive="tick">${fmt(Q?.tick)}</b></div>
      <div class="kv"><small>Placas</small><b class="mono">${fmt(petriMounted() ? Q.placas.length : petriCountPreview())}</b></div>
      <div class="kv"><small>Ticks/s</small><b class="mono" data-plive="tps">${fmt(Q?.tps)}</b></div>
      ${b ? petriProg() : ''}
    </div>
    <div class="grow"></div>
    ${petriTravada() ? `<span class="pill ac" style="white-space:nowrap" title="Durante a execução só dá para navegar e mudar a velocidade">${Q.concluido ? 'concluída' : run ? 'rodando' : 'pausada'} · travada</span>` : ''}
    ${acts}
    ${petriThreadsSel()}
    <div class="seg" style="width:auto" title="Velocidade das placas">${PETRI_SPEEDS.map((s, i) => `<button style="flex:0 0 auto;padding:0 8px" class="${PETRI.speed === i ? 'on' : ''}" data-act="petriSpeed" data-v="${i}">${s}</button>`).join('')}</div>
    ${petriEditavel() && !PETRI.fixas ? `<div class="vsep"></div>
    <div class="pend">
      ${ep ? `<span class="pill wa">${ep} ${ep === 1 ? 'alteração pendente' : 'alterações pendentes'}</span>` : ''}
      <button class="btn ${ep ? 'warn' : ''}" data-act="apply" ${ep ? '' : 'disabled'}>Aplicar</button>
      <button class="btn ghost" data-act="revert" ${ep ? '' : 'disabled'}>Reverter</button>
    </div>` : ''}`;
}
/* V13.6.1: quantas threads as placas usam. Cada placa roda numa thread; com
   várias instâncias abertas, limite aqui para uma não roubar a máquina da outra. */
function petriThreadsSel() {
  const Q = PETRI.Q, max = Q?.threads_max || navigator.hardwareConcurrency || 1, cur = PETRI.threads;
  const opts = [[0, `Auto (${max})`]].concat([1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64].filter(n => n < max).map(n => [n, String(n)])).concat(max > 1 ? [[max, String(max)]] : []);
  return `<label class="petri-thr" title="Threads de cálculo da Placa: cada placa roda numa thread, várias placas rodam em paralelo. Com várias instâncias abertas, divida os núcleos entre elas. O resultado é o mesmo com qualquer número; só muda a velocidade.">${ic('bolt')}<select class="txt" data-pg="threads">${opts.map(([n, l]) => `<option value="${n}" ${n === cur ? 'selected' : ''}>${l}</option>`).join('')}</select><small class="mono" data-plive="thr">${Q?.threads_em_uso ? 'em uso ' + Q.threads_em_uso : ''}</small></label>`;
}
function petriThreads(n) {
  PETRI.threads = Math.max(0, n | 0);
  try { localStorage.setItem('ngu-petri-threads', String(PETRI.threads)); } catch { }
  if (TAURI) invoke('petri_comando', { cmd: { type: 'threads', valor: PETRI.threads } }).catch(console.error);
}
function petriRail() {
  $('#rail').innerHTML = PETRI_TABS.map(t => `<button class="${t.id === S.tab && !S.collapsed ? 'on' : ''}" data-act="tab" data-v="${t.id}" title="${t.label}">${ic(t.icon)}${t.label}</button>`).join('') +
    `<div class="sp"></div><button data-act="collapse" title="${S.collapsed ? 'Abrir painel' : 'Recolher painel'}">${ic(S.collapsed ? 'collapse' : 'expand')}${S.collapsed ? 'Abrir' : 'Recolher'}</button>`;
  $('#main').classList.toggle('collapsed', !!S.collapsed);
  $('#rail').style.display = ''; $('#main').style.gridTemplateColumns = '';
}
function petriScopeText() {
  const t = petriTrava();
  if (t) return [t, true];
  if (PETRI.fixas) return ['Esta bateria veio com as placas prontas: as regras aparecem, mas não mudam pela tela.', true];
  if (PETRI.mode === 'manual' && PETRI.sel != null) return [`Editando só a placa ${PETRI.sel + 1}. Vale depois de salvar.`, true];
  if (PETRI.mode === 'fatores') return ['Editando a base da bateria (vale depois de salvar). Os campos que viraram fator ficam travados.', false];
  return ['Editando todas as placas (vale depois de salvar)', false];
}
function petriScope(html) {
  const [t, warn] = petriScopeText();
  const box = `<div class="petri-scope ${warn ? 'wa' : ''}">${esc(t)}${PETRI.mode === 'manual' && PETRI.sel != null ? ' <button class="btn sm ghost" data-act="petriClearSel">Voltar ao conjunto</button>' : ''}</div>`;
  return html.replace('<div class="side-body">', '<div class="side-body">' + box);
}
function petriPanel() { return S.tab === 'pdemo' ? petriDemo() : petriExp(); }
function petriStep(act, v, label) { return `<div class="row"><span style="flex:1">${label}</span><button class="btn sm icon" data-act="${act}" data-v="-1" aria-label="menos">−</button><b class="mono" style="min-width:26px;text-align:center">${v}</b><button class="btn sm icon" data-act="${act}" data-v="1" aria-label="mais">+</button></div>`; }
function petriExecucoes(id) { return (PETRI.lista?.execucoes || []).filter(e => id && e.bateria_id === id); }
/* V13.6.3: quantas vezes rodou e quando foi a última. */
function petriQuando(iso) {
  const t = Date.parse(iso); if (!isFinite(t)) return { data: iso || '—', ha: '' };
  const d = new Date(t), m = Math.round((Date.now() - t) / 60000);
  const ha = m < 1 ? 'agora há pouco' : m < 60 ? `há ${m} min` : m < 1440 ? `há ${Math.round(m / 60)} h` : `há ${Math.round(m / 1440)} ${Math.round(m / 1440) === 1 ? 'dia' : 'dias'}`;
  return { data: d.toLocaleString('pt-BR', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' }), ha };
}
function petriExecResumo(id) {
  const ex = petriExecucoes(id); if (!ex.length) return null;
  const u = ex.reduce((a, e) => (e.inicio > a.inicio ? e : a), ex[0]);
  return { n: ex.length, ultima: petriQuando(u.inicio), ticks: ex.reduce((t, e) => t + (e.ticks || 0), 0) };
}
function petriExecCurto(id) { const r = petriExecResumo(id); return r ? `${r.n}× · última ${r.ultima.ha}` : 'nunca rodou'; }
function petriExecHtml(id) {
  const ex = petriExecucoes(id), r = petriExecResumo(id);
  const topo = r ? `<div class="petri-exsum"><div><b class="mono">${r.n}</b><small>${r.n === 1 ? 'execução' : 'execuções'}</small></div><div><b>${esc(r.ultima.data)}</b><small>última · ${esc(r.ultima.ha)}</small></div><div><b class="mono">${fmt(r.ticks)}</b><small>ticks no total</small></div></div>` : '';
  return ex.length ? topo + `<div class="petri-list">${ex.map(e => `<button class="petri-li" data-act="petriLogOpen" data-v="${esc(e.pasta)}">${ic('folder')}<span><b>${esc(petriQuando(e.inicio).data)} · ${fmt(e.ticks)} ticks</b><small>encerrada por ${esc(petriPor(e.encerrado_por))}</small></span></button>`).join('')}</div>` : '<div class="hint">Nenhuma execução encerrada ainda. Ao encerrar, o log aparece aqui.</div>';
}
function petriPor(p) { return { pessoa: 'você', conclusao: 'conclusão', claude: 'Claude' }[p] || p || '—'; }
function petriPlacasHtml() {
  const [mt, ms] = PETRI_MODES[PETRI.mode];
  if (PETRI.fixas) return `<div class="petri-card"><b>${fmt(PETRI.fixas.length)} placas definidas no arquivo</b><div class="hint">Esta bateria foi escrita com as placas prontas (seed e regras de cada uma). Para montar do seu jeito, crie uma bateria nova.</div>
    <div class="petri-chips">${PETRI.fixas.slice(0, 24).map((p, i) => `<span>${i + 1}: ${esc(p.rotulo || 'seed ' + p.seed)}</span>`).join('')}${PETRI.fixas.length > 24 ? '<span>…</span>' : ''}</div></div>`;
  let body = `<div class="row"><span class="muted" style="flex:1">${mt} · ${ms}</span><button class="btn sm" data-act="petriOpenStart">Trocar modo</button></div>`;
  if (PETRI.mode !== 'fatores') {
    body += `<div class="petri-card">${petriStep('petriCount', PETRI.count, '<b>Quantidade de placas</b>')}
      <div class="hint">As placas se arrumam sozinhas em favo, sempre buscando formar um quadrado.</div></div>`;
  }
  if (PETRI.mode === 'manual') {
    body += PETRI.sel == null
      ? `<div class="petri-card dashed hint">Clique numa placa para editar só ela. Com uma placa selecionada, Biologia e Mundo mexem só nela; sem seleção, mexem no conjunto.</div>`
      : `<div class="petri-card wa"><div class="row"><b style="flex:1">Placa ${PETRI.sel + 1} selecionada</b><button class="btn sm" data-act="petriClearSel">Voltar ao conjunto</button></div>
         <div class="hint">${PETRI.overrides[PETRI.sel] ? 'Esta placa tem regras próprias.' : 'Igual ao conjunto até você aplicar uma mudança.'} Abra Biologia ou Mundo para mexer só nela.</div>
         ${PETRI.overrides[PETRI.sel] ? '<button class="btn sm" data-act="petriResetPlate">Voltar às regras do conjunto</button>' : ''}</div>`;
  }
  if (PETRI.mode === 'fatores') {
    body += `<div class="grp">Fatores de variação</div>` + (PETRI.factors.length ? PETRI.factors.map((f, i) => `<div class="petri-card">
        <div class="row"><div style="flex:1;min-width:0"><b>${esc(f.label)}</b><div class="hint">${esc(f.crumb.join(' › '))}</div></div>
        <button class="btn sm ghost" data-act="petriFactorEdit" data-v="${i}">Editar</button><button class="btn sm icon ghost" data-act="petriFactorDel" data-v="${i}" aria-label="Remover fator">${ic('x')}</button></div>
        <div class="petri-chips">${petriValues(f).map(v => `<span>${esc(petriFmtV(f, v))}</span>`).join('')}</div>
        ${!f.toggle && (f.from < f.min || f.to > f.max) ? `<div class="hint" style="color:var(--wa)">Fora da faixa do Sandbox (${fmt(f.min)} a ${fmt(f.max)}). A placa aceita.</div>` : ''}</div>`).join('') : '<div class="hint">Nenhum fator ainda: todas as placas ficam iguais à base.</div>');
    body += `<button class="btn block petri-add" data-act="petriFactorAdd">${ic('plus')}Adicionar fator</button>
      <div class="petri-card">${petriStep('petriReps', PETRI.replicas, '<b>Réplicas</b><div class="hint">seeds por combinação</div>')}
        <div class="row" style="border-top:1px solid var(--bd);padding-top:8px"><span class="mono muted" style="flex:1">${PETRI.factors.map(f => petriValues(f).length).concat(PETRI.replicas).join(' × ')}</span><b style="font-size:16px">${fmt(petriCountPreview())} placas</b></div></div>`;
  }
  if (PETRI.mode !== 'fatores') {
    body += `<div class="petri-card"><label class="tog"><input type="checkbox" data-pg="seedRand" ${PETRI.seedRand ? 'checked' : ''}><span class="sw"></span><span class="tl"><span>Seed diferente em cada placa</span><small>${PETRI.seedRand ? `placa 1 = ${esc(petriSeedOf(0))}, placa 2 = ${esc(petriSeedOf(1))}…` : `todas com a seed ${esc(petriSeedOf(0))}`}</small></span></label></div>`;
  }
  body += `<div class="grp">Em cada placa</div>
    <div class="petri-card">
      <div class="field"><div class="field-top"><label>Seed base</label><input class="num" type="text" data-pg="seed" value="${esc(PETRI.seed)}" style="width:120px"></div></div>
      <div class="field"><div class="field-top"><label>Célula</label></div><select class="txt" data-pg="neural">${CATALOG.options.filter(o => o.compatible !== false).map(o => `<option value="${esc(o.key)}" ${o.key === PETRI.neural ? 'selected' : ''}>${esc(o.name)}</option>`).join('')}</select></div>
      ${especiesBotao('petriEspecies', ESPECIES.placa)}
      ${petriStep('petriCelulas', PETRI.celulas, 'Células fundadoras')}
      <div class="field"><div class="field-top"><label>Misturar com outra fundadora</label></div><select class="txt" data-pg="invasora">${invasoraOpcoes(PETRI.invasora, PETRI.neural)}</select></div>
      ${PETRI.invasora ? `<div class="field"><div class="field-top"><label>Parte das fundadoras</label><span class="unit">%</span><input class="num" type="number" min="1" max="99" step="1" data-pg="invasoraFracao" value="${PETRI.invasoraFracao}" style="width:90px;margin-left:auto"></div>${PETRI.celulas < 2 ? '<div class="hint" style="color:var(--wa)">Para misturar, use 2 células fundadoras ou mais.</div>' : ''}</div>` : ''}
      ${petriStep('petriFitos', PETRI.fitos, PETRI.lado > 300 ? 'Fitos <span class="hint">(colônias espalhadas pela placa)</span>' : 'Fitos no centro <span class="hint">(cada um vira uma colônia)</span>')}
      <div class="field"><div class="field-top"><label>Lado da placa</label><span class="unit">300 a 7.200</span><input class="num" type="number" min="100" max="7200" step="100" data-pg="lado" value="${PETRI.lado}" style="width:90px;margin-left:auto"></div></div>
      <div class="field"><div class="field-top"><label>Pré-aquecimento</label><span class="unit">fitos antes das células · 0 = desligado</span><input class="num" type="number" min="0" max="50000" step="50" data-pg="aquecer" value="${PETRI.aquecer}" style="width:90px;margin-left:auto"></div></div>
      <div class="hint">Placa de ${fmt(PETRI.lado)} × ${fmt(PETRI.lado)} sem corrente e sem paredes. Com o sol de 9%, o fito sustenta cerca de 0,5 fito por 1.000 u²: placas pequenas passam fome. A primeira célula entra na borda esquerda e as outras em espiral; o fito, no centro. A abiogênese vale proporcional à área da placa.</div>
    </div>
    <div class="grp">Agenda de regras</div>
    <div class="hint">Regras que mudam sozinhas num tick marcado, em todas as placas.</div>${agendaHtml(PETRI.agenda)}`;
  return body;
}
function petriExp() {
  const b = PETRI.bat;
  if (!b) return head('Experimento', 'nenhuma bateria aberta', '') + `<div class="side-body"><div class="sec-b" style="padding-top:12px"><div class="petri-card dashed hint">Cada experimento da Placa é uma bateria: as placas, as regras de cada uma, a célula, o ponto de conclusão, a pergunta e a previsão.</div><button class="btn pri block" data-act="petriBats">${ic('folder')}Abrir as baterias</button></div></div>`;
  const ed = petriEditavel(), trava = petriTrava(), dirty = petriDirty(), org = BAT_ORIGEM[b.origem] || BAT_ORIGEM.usuario;
  const dis = ed ? '' : 'disabled';
  const txt = (k, label, ph, area, unit = '') => {
    const v = b[k] || '';
    if (!ed && !v) return '';
    return `<div class="field"><div class="field-top"><label>${label}</label>${unit ? `<span class="unit">${unit}</span>` : ''}</div>${area ? `<textarea class="txt" rows="2" data-pb="${k}" placeholder="${esc(ph)}" ${dis}>${esc(v)}</textarea>` : `<input class="txt" data-pb="${k}" value="${esc(v)}" placeholder="${esc(ph)}" ${dis}>`}</div>`;
  };
  const bateria = `
    <div class="row" style="gap:6px;flex-wrap:wrap"><b class="mono">${b.id ? esc(b.id) : 'sem id (não salva)'}</b><span class="org ${org[0]}">${org[1]}</span>${b.deriva_de ? `<span class="org var">variação de ${esc(b.deriva_de)}</span>` : ''}${b.id && dirty ? '<span class="pill wa">alterada, não salva</span>' : ''}</div>
    ${trava ? `<div class="petri-card wa hint">${esc(trava)}</div>` : ''}
    <div class="field"><div class="field-top"><label>Nome</label></div><input class="txt" data-pg="name" value="${esc(PETRI.name)}" ${dis}></div>
    ${txt('tese', 'Tese', 'por exemplo H4', false)}
    ${txt('pergunta', 'Pergunta', 'O que esta bateria quer descobrir?', true)}
    ${txt('previsao', 'Previsão', 'O que deve acontecer se a tese estiver certa?', true, 'escrita antes de rodar')}
    ${petriPremissasHtml(petriBateria())}
    <div class="field"><div class="field-top"><label>Ponto de conclusão</label><span class="unit">ticks</span></div>
      <div class="row"><label class="tog"><input type="checkbox" data-act="petriAteOn" ${b.ate_tick ? 'checked' : ''} ${dis}><span class="sw"></span></label><input class="txt mono" style="flex:1" data-pb="ate_tick" value="${b.ate_tick ? b.ate_tick : ''}" placeholder="sem ponto: só quando você encerrar" ${b.ate_tick && ed ? '' : 'disabled'}></div>
      <div class="hint">Ao chegar aqui as placas pausam sozinhas e pedem para encerrar e gravar o log.</div></div>
    <div class="field"><div class="field-top"><label>Uma amostra de indicadores a cada</label><span class="unit">ticks</span></div><input class="txt mono" data-pb="amostra_a_cada" value="${b.amostra_a_cada || 1000}" ${dis}></div>
    <div class="row" style="gap:8px;flex-wrap:wrap">
      <button class="btn" data-act="petriSaveVar" ${petriTravada() ? 'disabled' : ''}>${ic('plus')}Salvar como variação</button>
      ${petriClaude() ? '' : `<button class="btn pri" data-act="petriSave" ${ed && dirty ? '' : 'disabled'}>${ic('save')}Salvar bateria</button>`}
    </div>
    ${dirty && !petriClaude() && !petriTravada() ? '<div class="hint">Para rodar, salve. Ao salvar, as placas são montadas de novo, pausadas.</div>' : ''}`;
  const placas = `${ed ? '<div class="hint">Fatores, réplicas e regras só mudam antes de rodar. Depois de mudar, salve: as placas montam de novo, pausadas.</div>' : ''}
    <fieldset class="petri-fs" ${ed ? '' : 'disabled'}>${petriPlacasHtml()}</fieldset>`;
  const sec = (t, body, meta = '') => `<div class="grp" style="display:flex;align-items:center;gap:6px">${t}${meta}</div>${body}`;
  return head('Experimento', b.id ? `${esc(b.id)} · ${petriCarregada() ? 'carregada' : 'aberta'}` : 'bateria nova', `<button class="btn sm" data-act="petriBats">${ic('folder')}Baterias</button>`) +
    `<div class="side-body"><div class="sec-b" style="padding-top:12px">${sec('Bateria', bateria)}${sec('Placas', placas, ` <span class="pill">${fmt(PETRI.fixas ? PETRI.fixas.length : petriCountPreview())}</span>`)}${sec('Execuções desta bateria', petriExecHtml(b.id), ` <span class="pill">${petriExecucoes(b.id).length}</span>`)}</div></div>`;
}
document.addEventListener('input', e => {
  const kb = e.target?.dataset?.pb;
  if (kb && PETRI.bat && petriEditavel()) {
    const v = e.target.value;
    if (kb === 'ate_tick' || kb === 'amostra_a_cada') { const n = parseInt(v.replace(/\D/g, ''), 10); PETRI.bat[kb] = isNaN(n) ? (kb === 'ate_tick' ? null : 1000) : n; }
    else PETRI.bat[kb] = v;
    renderTop(); renderStage(); return;
  }
  const k = e.target?.dataset?.pg; if (!k) return;
  if (k === 'seedRand') { PETRI.seedRand = e.target.checked; renderAll(); return; }
  if (k === 'seed') { PETRI.seed = e.target.value || '42'; return; }
  if (k === 'name') { PETRI.name = e.target.value; renderTop(); renderStage(); return; }
  if (k === 'bmq') { PETRI.bm.q = e.target.value; const pos = e.target.selectionStart; petriModal(); const q = document.querySelector('[data-pg="bmq"]'); if (q) { q.focus(); q.setSelectionRange(pos, pos); } return; }
  if (k === 'neural') { PETRI.neural = e.target.value; return; }
  if (k === 'invasora') { PETRI.invasora = e.target.value; renderAll(); return; }
  if (k === 'invasoraFracao') { const v = parseFloat(e.target.value); if (!isNaN(v)) PETRI.invasoraFracao = clamp(v, 1, 99); renderTop(); return; }
  if (k === 'lado') { const v = parseInt(e.target.value, 10); if (!isNaN(v)) PETRI.lado = clamp(v, 100, 7200); renderTop(); return; }
  if (k === 'aquecer') { const v = parseInt(e.target.value, 10); PETRI.aquecer = isNaN(v) ? 0 : clamp(v, 0, 50000); renderTop(); return; }
  if (k === 'pickQ') { PETRI.pickQ = e.target.value; const pos = e.target.selectionStart; petriModal(); const q = document.querySelector('[data-pg="pickQ"]'); if (q) { q.focus(); q.setSelectionRange(pos, pos); } return; }
  if (PETRI.draft && ['from', 'to', 'steps'].includes(k)) { const v = parseFloat(e.target.value); if (!isNaN(v)) { PETRI.draft[k] = v; petriDraftPreview(); } }
});

document.addEventListener('change', e => { if (S.mode === 'petri' && e.target?.dataset?.pg === 'threads') { petriThreads(+e.target.value); return; } if (S.mode === 'petri' && (e.target?.dataset?.pb || ['name', 'seed', 'neural', 'lado', 'aquecer', 'invasoraFracao'].includes(e.target?.dataset?.pg))) renderPanel(); });

/* ---------------- Modais: baterias, variação, início, fator, encerrar, log ---------------- */
function petriModalEl() { let el = $('#petriModal'); if (!el) { el = document.createElement('div'); el.id = 'petriModal'; document.body.appendChild(el); } return el; }
function petriModal() {
  const el = petriModalEl();
  if (S.mode !== 'petri' || !PETRI.modal) { el.innerHTML = ''; el.style.display = 'none'; return; }
  el.style.display = 'flex';
  if (PETRI.modal === 'bats') { el.innerHTML = petriBatsHtml(); return; }
  if (PETRI.modal === 'var') { el.innerHTML = petriVarHtml(); const i = el.querySelector('[data-pg="varNome"]'); if (i) { i.focus(); i.select(); } return; }
  if (PETRI.modal === 'end') { el.innerHTML = petriEndHtml(); return; }
  if (PETRI.modal === 'log') { el.innerHTML = petriLogHtml(); return; }
  if (PETRI.modal === 'inicio') {
    el.innerHTML = `<div class="petri-dlg" style="max-width:760px">
      <div class="petri-dlg-h"><div style="flex:1"><div class="grp" style="margin:0">${PETRI.bm.nova || !PETRI.bat ? 'Nova bateria' : 'Trocar modo'}</div><h3>Como as placas vão ser montadas?</h3></div><button class="btn icon ghost" data-act="petriModalClose" aria-label="Fechar">${ic('x')}</button></div>
      <div class="petri-dlg-b">
        <div class="petri-modes">${Object.entries(PETRI_MODES).map(([k, [t, d]]) => `<button class="choice ${PETRI.mode === k && PETRI.started ? 'on' : ''}" data-act="petriPickMode" data-v="${k}"><span><b>${t}</b><small>${d}</small><small class="petri-more">${k === 'manual' ? 'Você escolhe quantas placas. Clica numa e mexe só nela nas abas Biologia e Mundo.' : k === 'iguais' ? 'Você escolhe quantas placas. A seed pode variar entre elas.' : 'Você diz o que varia (de, até, passos). As placas saem da combinação de todos os fatores, vezes as réplicas.'}</small></span></button>`).join('')}</div>
      </div></div>`;
    return;
  }
  // Adicionar ou editar fator
  const cat = petriCatalog(), q = PETRI.pickQ.toLowerCase(), d = PETRI.draft;
  const groups = {};
  cat.filter(s => !q || (s.label + ' ' + s.crumb.join(' ')).toLowerCase().includes(q)).forEach(s => { const g = s.crumb.slice(0, -1).join(' › '); (groups[g] = groups[g] || []).push(s); });
  const list = Object.entries(groups).map(([g, specs]) => `<div class="grp">${esc(g)}</div>` + specs.map(s => {
    const used = PETRI.factors.some(f => f.path === s.path) && (!d || d.path !== s.path);
    return `<button class="petri-pick ${d && d.path === s.path ? 'on' : ''}" data-act="petriPick" data-v="${s.path}"><span>${esc(s.label)}</span><small>${esc(s.crumb[s.crumb.length - 1])}${used ? ' · já é fator' : ''}</small></button>`;
  }).join('')).join('');
  el.innerHTML = `<div class="petri-dlg" style="max-width:900px;height:min(640px,90vh)">
    <div class="petri-dlg-h"><h3 style="flex:1">${d?.editIndex != null ? 'Editar fator' : 'Adicionar fator'}</h3><button class="btn icon ghost" data-act="petriModalClose" aria-label="Fechar">${ic('x')}</button></div>
    <div class="petri-dlg-split">
      <div class="petri-dlg-list"><input class="txt" data-pg="pickQ" placeholder="Buscar campo" value="${esc(PETRI.pickQ)}">${list || '<div class="hint">Nada encontrado.</div>'}</div>
      <div class="petri-dlg-b" id="petriDraft">${petriDraftHtml()}</div>
    </div></div>`;
}
function petriResumoBat(b) {
  const n = b.experimento?.placas?.length || 0, ate = b.conclusao?.ate_tick;
  return `${fmt(n)} placas · ${ate ? fmt(ate) + ' ticks' : 'sem ponto de conclusão'}`;
}
function petriModoNome(b) { return (PETRI_MODES[b.modo] || [b.modo || 'arquivo'])[0]; }
/* V13.6.3: o que a bateria assume (escrito por quem criou) e as condições
   tiradas do próprio arquivo, para comparar uma bateria com a outra de relance. */
function petriCondicoes(b) {
  const x = b.experimento || {}, pl = x.placas || [], e = pl[0]?.env || {};
  const varia = k => new Set(pl.map(p => JSON.stringify(p.env?.[k]))).size > 1;
  const v = (k, f) => varia(k) ? 'varia' : f(e[k]);
  const pct = n => n == null ? '—' : Math.round(n * 100) + '%';
  const dyn = e.sun_dynamic === undefined ? (e.sun_drift_speed > 0) : e.sun_dynamic;
  return [
    ['Placas', `${pl.length} de ${fmt(x.lado || 300)} × ${fmt(x.lado || 300)}`],
    ['Fundadoras', `${x.celulas || 1} por placa · ${esc(x.neural || '—')}`],
    ...(x.invasora ? [['Mistura', `${fmt(x.invasora.fracao * 100, 1)}% das fundadoras: ${esc(x.invasora.neural)}`]] : []),
    ...(pl.some(p => p.agenda?.length) ? [['Agenda', new Set(pl.map(p => JSON.stringify(p.agenda || []))).size > 1 ? 'varia entre as placas' : agendaLinhas(pl[0].agenda).map(l => `tick ${fmt(l.tick)}: ${esc(l.texto)}`).join(' · ')]] : []),
    ['Fito no começo', `${x.fitos || 1} colônias${x.aquecer ? ` · células entram com ${fmt(x.aquecer)} fitos` : ''}`],
    ['Sol', `${v('sun_intensity', pct)}${e.sun_spot_radius > 0 ? ` · mancha ${fmt(e.sun_spot_radius)}` : ''}${varia('sun_drift_speed') ? ' · andando: varia' : dyn && e.sun_drift_speed > 0 ? ` · anda ${fmt(e.sun_drift_speed, 1)}` : ' · parado'}`],
    ['Comida', `fito vale ${v('food_energy', n => fmt(n))} · divide com ${v('min_repro', n => fmt(n))}`],
    ['Vida', `${v('lifetime', n => fmt(n))} ticks · membrana a partir de ${v('membrane_min_colony', n => fmt(n))} fitos`],
    ['Até', b.conclusao?.ate_tick ? fmt(b.conclusao.ate_tick) + ' ticks' : 'sem ponto de conclusão'],
  ];
}
function petriPremissasHtml(b) {
  const pr = Array.isArray(b.premissas) ? b.premissas : [];
  return `<div class="petri-prem">
    ${pr.length ? `<small>O que esta bateria assume</small><ul>${pr.map(p => `<li>${esc(p)}</li>`).join('')}</ul>` : ''}
    ${b.aprendizado ? `<small>Aprendeu com as anteriores</small><div class="hint">${esc(b.aprendizado)}</div>` : ''}
    <small>Condições</small><div class="petri-cond">${petriCondicoes(b).map(([k, t]) => `<span><i>${k}</i>${t}</span>`).join('')}</div>
  </div>`;
}
function petriBatsHtml() {
  const L = PETRI.lista || { baterias: [], execucoes: [], erros: [], pasta: '' }, bm = PETRI.bm, q = bm.q.toLowerCase();
  const list = L.baterias.filter(b => (bm.filt === 'todas' || (bm.filt === 'claude' ? b.origem === 'claude' : b.origem !== 'claude')) && (!q || (b.id + ' ' + b.nome + ' ' + (b.tese || '')).toLowerCase().includes(q)));
  const b = petriBatSel();
  const org = x => { const o = BAT_ORIGEM[x.origem] || BAT_ORIGEM.usuario; return `<span class="org ${o[0]}">${o[1]}</span>`; };
  const aberta = x => PETRI.bat?.id && x.id === PETRI.bat.id;
  const nEx = id => L.execucoes.filter(e => e.bateria_id === id).length;
  const fat = Array.isArray(b?.fatores) ? b.fatores : [];
  const det = b ? `<div class="row" style="gap:6px;flex-wrap:wrap"><b class="mono">${esc(b.id)}</b>${org(b)}${b.tese ? `<span class="pill ac">${esc(b.tese)}</span>` : ''}${aberta(b) ? '<span class="pill ok">aberta</span>' : ''}</div>
    <h3 style="margin:0">${esc(b.nome)}</h3>
    <div class="hint">${b.deriva_de ? `Variação de <b>${esc(b.deriva_de)}</b> · ` : ''}${b.modificada ? 'salva em ' + esc(b.modificada) + ' · ' : ''}${petriResumoBat(b)}</div>
    ${b.pergunta ? `<div class="petri-qa"><small>Pergunta</small>${esc(b.pergunta)}</div>` : ''}${b.previsao ? `<div class="petri-qa"><small>Previsão</small>${esc(b.previsao)}</div>` : ''}${petriPremissasHtml(b)}${b.descricao ? `<div class="hint">${esc(b.descricao)}</div>` : ''}
    <div class="petri-tbl"><table><tbody>
      <tr><td>Modo</td><td class="mono">${esc(petriModoNome(b))}</td></tr>
      ${fat.map(f => `<tr><td>${esc(f.nome || f.campo)}</td><td class="mono">${esc((f.valores || []).map(v => typeof v === 'number' ? fmt(v, 4) : String(v)).join(' · '))}</td></tr>`).join('')}
      <tr><td>Réplicas (seeds por condição)</td><td class="mono">${b.replicas || 1}</td></tr>
      <tr><td>Célula · fundadoras · fitos</td><td class="mono">${esc(b.experimento.neural)}${b.experimento.genoma ? ' (genoma no arquivo)' : ''} · ${b.experimento.celulas || 1} · ${b.experimento.fitos || 1}</td></tr>
      <tr><td>Amostra a cada</td><td class="mono">${fmt(b.amostra_a_cada)} ticks</td></tr>
    </tbody></table></div>
    <div class="grp">Execuções</div>${petriExecHtml(b.id)}
    ${bm.loadAsk ? `<div class="petri-card wa hint">Há um experimento rodando (${esc(PETRI.Q?.bateria_id || '')}, tick ${fmt(PETRI.Q?.tick)}). Carregar outra bateria encerra o atual e grava o log dele.</div>` : ''}`
    : `<div class="hint">${L.baterias.length ? 'Escolha uma bateria à esquerda.' : 'Nenhuma bateria ainda. Crie a primeira, ou peça uma ao Claude.'}</div>`;
  return `<div class="petri-dlg" style="max-width:1040px;height:min(700px,92vh)">
    <div class="petri-dlg-h"><div style="flex:1"><div class="grp" style="margin:0">Presets › Placa de Petri</div><h3>Baterias</h3></div><button class="btn" data-act="petriBmNova">${ic('plus')}Nova bateria</button>${PETRI.bat ? `<button class="btn icon ghost" data-act="petriModalClose" aria-label="Fechar">${ic('x')}</button>` : ''}</div>
    <div class="petri-dlg-split">
      <div class="petri-dlg-list">
        <div class="row" style="gap:6px">${[['todas', 'Todas'], ['claude', 'Do Claude'], ['minhas', 'Minhas']].map(([f, l]) => `<button class="chip ${bm.filt === f ? 'on' : ''}" data-act="petriBmFilt" data-v="${f}">${l}</button>`).join('')}</div>
        <input class="txt" data-pg="bmq" placeholder="buscar por id, nome ou tese" value="${esc(bm.q)}">
        ${list.map(x => `<button class="petri-pick ${b && x.id === b.id ? 'on' : ''}" data-act="petriBmSel" data-v="${esc(x.id)}"><span class="row" style="gap:6px"><b class="mono" style="font-size:11.5px">${esc(x.id)}</b>${org(x)}${aberta(x) ? '<span class="pill ok">aberta</span>' : ''}</span><span>${esc(x.nome)}</span><small>${x.tese ? esc(x.tese) + ' · ' : ''}${x.deriva_de ? 'variação de ' + esc(x.deriva_de) + ' · ' : ''}${petriResumoBat(x)}</small><small class="petri-exline ${nEx(x.id) ? '' : 'nunca'}">${petriExecCurto(x.id)}</small></button>`).join('') || '<div class="hint">Nada aqui.</div>'}
        ${L.erros.length ? `<div class="hint" style="color:var(--wa)">${L.erros.length} arquivo(s) não abriram: ${esc(L.erros.join('; '))}</div>` : ''}
        <div class="hint mono" style="margin-top:auto;word-break:break-all">${esc(L.pasta)}</div>
      </div>
      <div class="petri-dlg-b">${det}</div>
    </div>
    <div class="petri-dlg-f">
      ${b ? `<button class="btn ghost ${bm.del ? 'danger-on' : ''}" data-act="petriBmDel">${bm.del ? `Confirmar: apagar ${esc(b.id)}` : 'Apagar…'}</button>` : ''}
      <span class="hint" style="flex:1">${b && b.origem === 'claude' ? 'Preparada pelo Claude: para mudar, crie uma variação.' : ''}</span>
      <button class="btn" data-act="petriBmVar" ${b ? '' : 'disabled'}>${ic('plus')}Criar variação</button>
      <button class="btn pri" data-act="petriBmLoad" ${b ? '' : 'disabled'}>${bm.loadAsk ? 'Encerrar a atual e carregar' : 'Carregar (pausada)'}</button>
    </div></div>`;
}
function petriVarHtml() {
  const b = PETRI.bm.sel ? petriBatSel() : null, nome = b ? b.nome : PETRI.name, id = b ? b.id : PETRI.bat?.id;
  return `<div class="petri-dlg" style="max-width:560px">
    <div class="petri-dlg-h"><h3 style="flex:1">Salvar como variação${id ? ' de ' + esc(id) : ''}</h3><button class="btn icon ghost" data-act="petriModalClose" aria-label="Fechar">${ic('x')}</button></div>
    <div class="petri-dlg-b">
      <div class="hint">A variação ganha um id novo, fica com a etiqueta <span class="org meu">minha</span> e guarda de qual bateria veio. ${b ? '' : 'Ela leva o que está na tela agora. '}A original não muda.</div>
      <div class="field"><div class="field-top"><label>Nome da variação</label></div><input class="txt" data-pg="varNome" value="${esc(PETRI.varNome || nome + ' · variação')}"></div>
    </div>
    <div class="petri-dlg-f"><span style="flex:1"></span><button class="btn ghost" data-act="petriModalClose">Cancelar</button><button class="btn pri" data-act="petriVarGo">Salvar e carregar</button></div></div>`;
}
function petriEndHtml() {
  const Q = PETRI.Q || {}, b = PETRI.bat || {}, ate = Q.ate_tick;
  const fase = Q.concluido ? 'Chegou ao ponto de conclusão.' : ate ? `Faltam ${fmt(ate - Q.tick)} ticks para o ponto de conclusão; o log vai marcar que foi encerrada antes.` : 'Esta bateria não tem ponto de conclusão.';
  return `<div class="petri-dlg" style="max-width:600px">
    <div class="petri-dlg-h"><h3 style="flex:1">Encerrar experimento</h3><button class="btn icon ghost" data-act="petriModalClose" aria-label="Fechar">${ic('x')}</button></div>
    <div class="petri-dlg-b">
      <div><b>${esc(b.id || '')} · ${esc(PETRI.name)}</b> · tick ${fmt(Q.tick)} · ${fmt(Q.placas?.length || 0)} placas. ${fase}</div>
      <div class="hint">As placas param e tudo vira um log de execução: a bateria como rodou, os indicadores de cada placa, o que aconteceu no caminho e um resumo.</div>
      <div class="field"><div class="field-top"><label>Nota (opcional)</label><span class="unit">vai para o log</span></div><textarea class="txt" rows="3" data-pg="endNote" placeholder="O que você viu? Ex.: placa 7 ficou com duas espécies até o fim.">${esc(PETRI.endNote)}</textarea></div>
    </div>
    <div class="petri-dlg-f"><span style="flex:1"></span><button class="btn ghost" data-act="petriModalClose">Voltar</button><button class="btn pri" data-act="petriEndGo">${ic('flag')}Encerrar e gravar o log</button></div></div>`;
}
/* Markdown mínimo do RESUMO.md: títulos, negrito, código, tabelas e parágrafos. */
function petriMd(md) {
  const inl = t => esc(t).replace(/\*\*(.+?)\*\*/g, '<b>$1</b>').replace(/`(.+?)`/g, '<code>$1</code>');
  const out = []; let tbl = null;
  const flush = () => { if (tbl) { out.push(`<div class="petri-tbl"><table>${tbl.map((r, i) => `<tr>${r.map(c => i ? `<td>${inl(c)}</td>` : `<th>${inl(c)}</th>`).join('')}</tr>`).join('')}</table></div>`); tbl = null; } };
  for (const line of md.split('\n')) {
    const l = line.trim();
    if (l.startsWith('|')) { const cells = l.replace(/^\||\|$/g, '').split('|').map(c => c.trim()); if (cells.every(c => /^-+$/.test(c))) continue; (tbl = tbl || []).push(cells); continue; }
    flush();
    if (!l) continue;
    if (l.startsWith('# ')) out.push(`<h3 style="margin:0">${inl(l.slice(2))}</h3>`);
    else if (l.startsWith('## ')) out.push(`<div class="grp">${inl(l.slice(3))}</div>`);
    else if (l.startsWith('- ')) out.push(`<div class="hint">• ${inl(l.slice(2))}</div>`);
    else out.push(`<div>${inl(l)}</div>`);
  }
  flush();
  return out.join('');
}
function petriLogHtml() {
  const L = PETRI.log || { pasta: '', resumo: '' };
  return `<div class="petri-dlg" style="max-width:1000px;height:min(700px,92vh)">
    <div class="petri-dlg-h"><div style="flex:1"><div class="grp" style="margin:0">Log de execução <span class="pill ok">gravado</span></div><h3>O Claude lê esta pasta para escrever o veredito</h3></div><button class="btn icon ghost" data-act="petriModalClose" aria-label="Fechar">${ic('x')}</button></div>
    <div class="petri-dlg-b">
      <div class="hint mono" style="word-break:break-all">${esc(L.pasta)}</div>
      <div class="hint mono">manifesto.json · bateria.json · eventos.jsonl · placas/NN/indicadores.jsonl · RESUMO.md</div>
      <div class="petri-md">${petriMd(L.resumo)}</div>
    </div>
    <div class="petri-dlg-f"><span style="flex:1"></span><button class="btn pri" data-act="petriModalClose">Fechar</button></div></div>`;
}
function petriDraftHtml() {
  const d = PETRI.draft;
  if (!d) return '<div class="hint">Escolha à esquerda o que vai variar. Vale tudo de Biologia (células, fitoplâncton e biomassa), mais Sol e Interações.</div>';
  const vals = petriValues(d), base = PETRI.factors.filter((f, i) => i !== d.editIndex && f.path !== d.path).reduce((a, f) => a * petriValues(f).length, 1) * PETRI.replicas;
  const out = !d.toggle && (d.from < d.min || d.to > d.max);
  return `<div><b style="font-size:15px">${esc(d.label)}</b><div class="hint">${esc(d.crumb.join(' › '))}${d.toggle ? '' : ` · faixa no Sandbox: ${fmt(d.min)} a ${fmt(d.max)} ${esc(d.unit)}`}</div></div>
    ${d.toggle ? '<div class="hint">Chave liga/desliga: o fator tem dois valores, desligado e ligado.</div>' : `<div class="petri-3">
      <label>De<input class="txt" type="number" data-pg="from" value="${d.from}" step="${d.step}"></label>
      <label>Até<input class="txt" type="number" data-pg="to" value="${d.to}" step="${d.step}"></label>
      <label>Passos<input class="txt" type="number" data-pg="steps" min="1" max="30" value="${d.steps}"></label></div>`}
    <div><div class="hint" style="margin-bottom:4px">Valores que vão rodar</div><div class="petri-chips" data-pd="chips">${vals.map(v => `<span>${esc(petriFmtV(d, v))}</span>`).join('')}</div></div>
    <div class="hint" data-pd="warn" style="color:var(--wa);${out ? '' : 'display:none'}">Fora da faixa do Sandbox. A placa aceita, mas o valor fica marcado.</div>
    <div class="petri-card row"><span class="muted" style="flex:1">Com este fator</span><b class="mono" data-pd="total">${fmt(base)} → ${fmt(base * vals.length)} placas</b></div>
    <div class="row"><button class="btn pri" data-act="petriDraftOk">${d.editIndex != null ? 'Salvar fator' : 'Adicionar fator'}</button></div>`;
}
function petriDraftPreview() {
  const d = PETRI.draft; if (!d) return;
  const vals = petriValues(d), base = PETRI.factors.filter((f, i) => i !== d.editIndex && f.path !== d.path).reduce((a, f) => a * petriValues(f).length, 1) * PETRI.replicas;
  const c = document.querySelector('[data-pd="chips"]'); if (c) c.innerHTML = vals.map(v => `<span>${esc(petriFmtV(d, v))}</span>`).join('');
  const t = document.querySelector('[data-pd="total"]'); if (t) t.textContent = `${fmt(base)} → ${fmt(base * vals.length)} placas`;
  const w = document.querySelector('[data-pd="warn"]'); if (w) w.style.display = !d.toggle && (d.from < d.min || d.to > d.max) ? '' : 'none';
}

/* ---------------- Arena: placas em favo ---------------- */
function petriHex(n) {
  let best = null;
  for (let c = 1; c <= Math.max(1, n); c++) for (const startShort of [true, false]) {
    const rows = []; let sum = 0, r = 0;
    while (sum < n && r < 400) { let k = ((r % 2 === 0) === startShort) ? c - 1 : c; if (k < 1) k = 1; k = Math.min(k, n - sum); rows.push(k); sum += k; r++; }
    const h = 1 + 0.866 * (rows.length - 1);
    const score = Math.abs(Math.log(c / h)) + (c - rows[rows.length - 1]) * 0.08 / c;
    if (!best || score < best.score) best = { score, rows, c };
  }
  return best;
}
function petriLayout(cw, ch, n) {
  const pad = 20, lay = petriHex(n), rowsN = lay.rows.length, c = lay.c;
  const d = Math.min((cw - pad * 2) / c, (ch - pad * 2 - 24) / (1 + 0.866 * (rowsN - 1)));
  const totW = c * d, totH = d * (1 + 0.866 * (rowsN - 1)), ox = (cw - totW) / 2, oy = (ch - totH) / 2;
  const R = d * 0.46, out = []; let k = 0;
  lay.rows.forEach((cnt, r) => { for (let j = 0; j < cnt; j++) { out.push({ i: k++, x: ox + (c - cnt) / 2 * d + j * d + d / 2, y: oy + r * 0.866 * d + d / 2, R }); } });
  // V13.4.1: aplica o zoom e o deslocamento da vista.
  const C = PETRI.cam, cx = cw / 2, cy = ch / 2;
  for (const p of out) { p.x = (p.x - cx) * C.z + cx + C.x; p.y = (p.y - cy) * C.z + cy + C.y; p.R *= C.z; }
  return { plates: out, rows: lay.rows };
}
/* V13.4.1: zoom no ponto do cursor, arrastar e duplo clique para enquadrar uma placa. */
const PETRI_ZOOM_MAX = 60;
function petriCanvasSize() { const d = window.devicePixelRatio || 1; return [cv.width / d, cv.height / d]; }
function petriZoomAt(mx, my, fator) {
  const C = PETRI.cam, [cw, ch] = petriCanvasSize();
  const z = clamp(C.z * fator, 1, PETRI_ZOOM_MAX), f = z / C.z;
  // O ponto embaixo do cursor fica parado.
  C.x = (mx - cw / 2) - ((mx - cw / 2) - C.x) * f;
  C.y = (my - ch / 2) - ((my - ch / 2) - C.y) * f;
  C.z = z;
  if (z === 1) { C.x = 0; C.y = 0; }
  petriCamCtl(); renderStage();
}
function petriPan(dx, dy) { if (PETRI.cam.z <= 1) return; PETRI.cam.x += dx; PETRI.cam.y += dy; renderStage(); }
function petriFit() { PETRI.cam = { z: 1, x: 0, y: 0 }; petriCamCtl(); renderStage(); }
function petriFocus(mx, my) {
  const L = PETRI.layout; if (!L) return;
  const hit = L.plates.find(p => (mx - p.x) ** 2 + (my - p.y) ** 2 <= p.R * p.R); if (!hit) return;
  const [cw, ch] = petriCanvasSize(), C = PETRI.cam;
  // Volta ao tamanho de grade para saber o raio e o centro sem zoom.
  const R0 = hit.R / C.z, x0 = (hit.x - cw / 2 - C.x) / C.z, y0 = (hit.y - ch / 2 - C.y) / C.z;
  const z = clamp(Math.min(cw, ch) * 0.47 / R0, 1, PETRI_ZOOM_MAX);
  PETRI.cam = { z, x: -x0 * z, y: -y0 * z };
  petriCamCtl(); renderStage();
}
function petriFocusIndex(i) {
  const L = PETRI.layout, p = L?.plates?.[i]; if (!p) return;
  const [cw, ch] = petriCanvasSize(), C = PETRI.cam;
  const R0 = p.R / C.z, x0 = (p.x - cw / 2 - C.x) / C.z, y0 = (p.y - ch / 2 - C.y) / C.z;
  const z = clamp(Math.min(cw, ch) * 0.47 / R0, 1, PETRI_ZOOM_MAX);
  PETRI.cam = { z, x: -x0 * z, y: -y0 * z };
  petriCamCtl(); renderStage();
}
/** V13.6.1: placa grande o bastante na tela para ver por dentro. */
const PETRI_DENTRO_R = 110;
function petriCamCtl() {
  const el = $('#camCtl'); if (!el || S.mode !== 'petri') return;
  const dentro = PETRI.Q?.foco != null && PETRI.cam.z > 1.5;
  el.innerHTML = (PETRI.sel != null && !dentro ? `<button class="btn sm" data-act="petriEntrar" title="Ver a placa por dentro: células e fitos com as cores e as membranas">${ic('search')}Entrar na placa ${PETRI.sel + 1}</button>` : '') + `<button class="btn sm" data-act="petriFit" title="Ver a grade inteira">${ic('fit')}Encaixar</button><span class="pill mono" style="height:26px;background:var(--ov)" title="Roda do mouse: zoom · arrastar: mover · duplo clique numa placa: enquadrar">${Math.round(PETRI.cam.z * 100)}%</span>`;
}
const PETRI_RIM = 'rgba(255,255,255,.16)';
function petriDraw(ctx, cw, ch) {
  const Q = PETRI.Q, mounted = petriMounted();
  const specs = mounted ? (PETRI.mountedSpecs || []) : petriBuildSpecs();
  const n = mounted ? Q.placas.length : specs.length;
  // Outra quantidade de placas: a vista volta para a grade inteira.
  if (PETRI.camN !== n) { PETRI.camN = n; PETRI.cam = { z: 1, x: 0, y: 0 }; }
  const L = petriLayout(cw, ch, n); PETRI.layout = L;
  let foco = null, focoD = Infinity;
  const side = Q?.lado || 300, light = document.body.classList.contains('light');
  for (const p of L.plates) {
    // Fora da tela: não desenha.
    if (p.x + p.R < 0 || p.x - p.R > cw || p.y + p.R < 0 || p.y - p.R > ch) continue;
    const dc = (p.x - cw / 2) ** 2 + (p.y - ch / 2) ** 2; if (dc < focoD) { focoD = dc; foco = p; }
    const pl = mounted ? Q.placas[p.i] : null, sp = specs[p.i];
    const sun = pl ? pl.sol : (sp?.env?.sun_intensity ?? 1);
    ctx.save();
    ctx.beginPath(); ctx.arc(p.x, p.y, p.R, 0, Math.PI * 2);
    ctx.fillStyle = light ? '#f2f4f6' : '#15191d'; ctx.fill();
    ctx.fillStyle = `rgba(227,179,65,${(0.03 + clamp(sun, 0, 1.5) * 0.12).toFixed(3)})`; ctx.fill();
    ctx.clip();
    // A placa é o quadrado inscrito no disco.
    const s = p.R * Math.SQRT2, x0 = p.x - s / 2, y0 = p.y - s / 2, k = s / side;
    // V13.6.0: a mancha de sol, levada pelo sol que anda (com volta pelas bordas).
    const mancha = pl ? pl.sol_mancha : (sp?.env?.sun_spot_radius ?? 0);
    if (mancha > 0) {
      const d = pl?.sol_desloc || [0, 0], r = mancha * k;
      ctx.save(); ctx.beginPath(); ctx.rect(x0, y0, s, s); ctx.clip();
      for (const ox of [-side, 0, side]) for (const oy of [-side, 0, side]) {
        const cx = x0 + (side / 2 + d[0] + ox) * k, cy = y0 + (side / 2 + d[1] + oy) * k;
        if (cx + r < x0 || cx - r > x0 + s || cy + r < y0 || cy - r > y0 + s) continue;
        const g = ctx.createRadialGradient(cx, cy, r * 0.6, cx, cy, r);
        g.addColorStop(0, `rgba(227,179,65,${(0.10 + clamp(sun, 0, 1.5) * 0.25).toFixed(3)})`); g.addColorStop(1, 'rgba(227,179,65,0)');
        ctx.fillStyle = g; ctx.beginPath(); ctx.arc(cx, cy, r, 0, Math.PI * 2); ctx.fill();
      }
      ctx.restore();
    }
    ctx.strokeStyle = light ? 'rgba(0,0,0,.08)' : 'rgba(255,255,255,.06)'; ctx.lineWidth = 1; ctx.strokeRect(x0, y0, s, s);
    if (pl && pl.detalhe && p.R >= PETRI_DENTRO_R) petriDentro(ctx, pl, x0, y0, k, cw, ch, light);
    else if (pl) {
      ctx.fillStyle = '#5fbf86';
      const fr = Math.max(0.8, 5 * k);
      for (const f of pl.fitos) { ctx.beginPath(); ctx.arc(x0 + f[0] * k, y0 + f[1] * k, fr, 0, Math.PI * 2); ctx.fill(); }
      // V13.6.1: cada célula com a sua cor genética, como no Sandbox.
      ctx.strokeStyle = light ? '#1b2026' : '#e6e8ea'; ctx.lineWidth = 1;
      pl.celulas.forEach((c, j) => { const v = pl.cores?.[j]; ctx.fillStyle = v != null ? '#' + (v & 0xFFFFFF).toString(16).padStart(6, '0') : '#5aa9e6'; ctx.beginPath(); ctx.arc(x0 + c[0] * k, y0 + c[1] * k, Math.max(2, c[2] * k), 0, Math.PI * 2); ctx.fill(); if (p.R > 40) ctx.stroke(); if (pl.especies?.length) { especieContorno(ctx, pl.especies[j], x0 + c[0] * k, y0 + c[1] * k, Math.max(2, c[2] * k)); ctx.strokeStyle = light ? '#1b2026' : '#e6e8ea'; ctx.lineWidth = 1; } });
    }
    ctx.restore();
    const sel = PETRI.sel === p.i, dead = pl && pl.vivas === 0;
    ctx.beginPath(); ctx.arc(p.x, p.y, p.R, 0, Math.PI * 2);
    ctx.lineWidth = sel ? 3 : 1.5; ctx.strokeStyle = sel ? '#e3b341' : dead ? '#5f6770' : (light ? 'rgba(0,0,0,.25)' : PETRI_RIM); ctx.stroke();
    if (sel) { ctx.beginPath(); ctx.arc(p.x, p.y, p.R + 5, 0, Math.PI * 2); ctx.lineWidth = 4; ctx.strokeStyle = 'rgba(227,179,65,.2)'; ctx.stroke(); }
    const fs = clamp(p.R * 0.16, 9, 13);
    ctx.font = `${fs}px JetBrains Mono, ui-monospace, monospace`; ctx.textAlign = 'center'; ctx.fillStyle = light ? '#5b6570' : '#8e969f';
    ctx.fillText(String(p.i + 1), p.x, p.y - p.R + fs + 4);
    const tag = sp?.rotulo || '';
    if (p.R > 34) {
      const lines = [tag, pl ? `${pl.vivas} cél · ${pl.n_fitos} fito` : ''].filter(Boolean);
      lines.forEach((t, li) => { const y = p.y + p.R - 8 - (lines.length - 1 - li) * (fs + 3); const w = ctx.measureText(t).width + 8; ctx.fillStyle = light ? 'rgba(255,255,255,.85)' : 'rgba(14,16,18,.75)'; ctx.fillRect(p.x - w / 2, y - fs, w, fs + 4); ctx.fillStyle = light ? '#1b2026' : '#c9ced3'; ctx.fillText(t, p.x, y); });
    }
  }
  // V13.6.1: a placa do centro, grande na tela, recebe o detalhe (vista por dentro).
  const quer = mounted && foco && PETRI.cam.z > 1.5 && foco.R >= PETRI_DENTRO_R ? foco.i : null;
  if (quer !== PETRI.focoEnviado && TAURI) { PETRI.focoEnviado = quer; invoke('petri_comando', { cmd: { type: 'foco', placa: quer } }).catch(console.error); petriCamCtl(); }
  if (PETRI.hover && !(foco && quer === foco.i)) PETRI.hover = null;
  const tip = $('#tip'); if (tip && S.mode === 'petri') { if (PETRI.hover) { const h = PETRI.hover; tip.style.display = 'block'; tip.style.left = (mouse.x + 14) + 'px'; tip.style.top = (mouse.y + 12) + 'px'; tip.innerHTML = `<b>Célula #${h.id}</b><br><span class="muted">energia</span> <span class="mono">${fmt(h.e)}</span> · <span class="muted">raio</span> <span class="mono">${fmt(h.r, 1)}</span>`; } else tip.style.display = 'none'; }
  // V13.4.1: com zoom, a etiqueta da placa do centro fica fixa no canto.
  if (foco && PETRI.cam.z > 1.5) {
    const pl = mounted ? Q.placas[foco.i] : null, sp = specs[foco.i];
    const t = [`Placa ${foco.i + 1}`, sp?.rotulo || '', sp?.seed != null && !(sp?.rotulo || '').includes('seed') ? 'seed ' + sp.seed : '', pl ? `${pl.vivas} cél · ${pl.n_fitos} fito` : ''].filter(Boolean).join(' · ');
    ctx.font = '12px JetBrains Mono, ui-monospace, monospace'; ctx.textAlign = 'left';
    const w = ctx.measureText(t).width + 14;
    ctx.fillStyle = light ? 'rgba(255,255,255,.9)' : 'rgba(14,16,18,.82)'; ctx.fillRect(10, ch - 34, w, 22);
    ctx.fillStyle = light ? '#1b2026' : '#c9ced3'; ctx.fillText(t, 17, ch - 19);
  }
  ctx.textAlign = 'left';
}
/* V13.6.1: a placa por dentro, desenhada como o Sandbox: membranas das colônias,
   fitos com a cor dos genes e o tamanho pelo estoque, células com a cor genética.
   Sem as ligações entre fitos e sem biomassa. */
let petriMemCv = null;
function petriDentro(ctx, pl, x0, y0, k, cw, ch, light) {
  const n = pl.fitos.length, col = pl.fito_colonia || [], th = pl.fito_membrana || [], st = pl.fito_estilo || [];
  const sx = new Float32Array(n), sy = new Float32Array(n);
  for (let i = 0; i < n; i++) { sx[i] = x0 + pl.fitos[i][0] * k; sy[i] = y0 + pl.fitos[i][1] * k; }
  // Membranas: borda (círculos maiores nos nós) menos o miolo, numa tela à parte.
  // A grossura desenhada para em 30 (com sol pleno a membrana passa de 900 e
  // viraria um disco cobrindo a placa).
  if (col.length === n && n) {
    const d = window.devicePixelRatio || 1, pw = Math.round(cw * d), ph = Math.round(ch * d);
    if (!petriMemCv) petriMemCv = document.createElement('canvas');
    if (petriMemCv.width !== pw || petriMemCv.height !== ph) { petriMemCv.width = pw; petriMemCv.height = ph; }
    const m = petriMemCv.getContext('2d'); m.setTransform(1, 0, 0, 1, 0, 0); m.clearRect(0, 0, pw, ph); m.setTransform(d, 0, 0, d, 0, 0);
    const groups = new Map(); for (let i = 0; i < n; i++) { if (!col[i]) continue; let g = groups.get(col[i]); if (!g) groups.set(col[i], g = []); g.push(i); }
    const burning = new Set(pl.fito_queima || []), rIn = 27 * k;
    const edge = light ? 'rgba(90,170,40,.9)' : 'rgba(184,239,122,.9)', inner = light ? 'rgba(120,190,90,.14)' : 'rgba(120,200,110,.12)';
    const vis = i => sx[i] > -60 && sy[i] > -60 && sx[i] < cw + 60 && sy[i] < ch + 60;
    for (const idx of groups.values()) {
      if (!idx.some(i => th[i] > 0.5) || !idx.some(vis)) continue;
      m.globalCompositeOperation = 'source-over'; m.fillStyle = edge; m.beginPath();
      for (const i of idx) { const t = th[i], w = (t > 0.5 ? 0.6 + Math.min(t, 30) / 5 : 0) * k * (burning.has(i) ? 0.5 : 1); m.moveTo(sx[i] + rIn + w, sy[i]); m.arc(sx[i], sy[i], rIn + w, 0, 6.2832); }
      m.fill();
      m.globalCompositeOperation = 'destination-out'; m.beginPath();
      for (const i of idx) { m.moveTo(sx[i] + rIn, sy[i]); m.arc(sx[i], sy[i], rIn, 0, 6.2832); }
      m.fill();
      const hot = idx.filter(i => burning.has(i));
      if (hot.length) { m.globalCompositeOperation = 'source-atop'; m.fillStyle = 'rgba(240,200,60,.95)'; m.beginPath(); for (const i of hot) { const r = rIn + (0.6 + Math.min(th[i], 30) / 5) * k + 2; m.moveTo(sx[i] + r, sy[i]); m.arc(sx[i], sy[i], r, 0, 6.2832); } m.fill(); }
      m.globalCompositeOperation = 'source-over'; m.fillStyle = inner; m.beginPath();
      for (const i of idx) { m.moveTo(sx[i] + rIn, sy[i]); m.arc(sx[i], sy[i], rIn, 0, 6.2832); }
      m.fill();
    }
    ctx.drawImage(petriMemCv, 0, 0, cw, ch);
  }
  // Fitos: quadradinhos com a cor dos genes; o tamanho cresce com o estoque.
  const fr = Math.max(1.1, 5 * k);
  ctx.fillStyle = 'rgba(140,210,140,.85)';
  for (let i = 0; i < n; i++) {
    if (sx[i] < -4 || sy[i] < -4 || sx[i] > cw + 4 || sy[i] > ch + 4) continue;
    let r = fr;
    if (st.length === n) { const v = st[i] >>> 0; ctx.fillStyle = '#' + (v & 0xFFFFFF).toString(16).padStart(6, '0'); r = fr * Math.sqrt(1 + (v >>> 24) / 255); }
    ctx.fillRect(sx[i] - r, sy[i] - r, r * 2, r * 2);
  }
  // Células: cor genética, brilho, e a do mouse com anel e balão.
  let hover = null;
  const [mx, my] = [mouse.x, mouse.y];
  pl.celulas.forEach((c, j) => {
    const x = x0 + c[0] * k, y = y0 + c[1] * k, r = Math.max(2.4, c[2] * k);
    if (x < -r - 4 || y < -r - 4 || x > cw + r + 4 || y > ch + r + 4) return;
    const v = pl.cores?.[j] ?? 0x5aa9e6, R = v >> 16 & 255, G = v >> 8 & 255, B = v & 255;
    ctx.fillStyle = `rgba(${R},${G},${B},.92)`; ctx.beginPath(); ctx.arc(x, y, r, 0, 6.283); ctx.fill();
    if (r > 4) { ctx.fillStyle = 'rgba(255,255,255,.28)'; ctx.beginPath(); ctx.arc(x - r * 0.28, y - r * 0.28, r * 0.3, 0, 6.283); ctx.fill(); }
    if (pl.especies?.length) especieContorno(ctx, pl.especies[j], x, y, r);
    if (mouse.inside && (mx - x) ** 2 + (my - y) ** 2 <= (r + 2) ** 2) hover = { id: pl.ids?.[j], e: pl.energias?.[j], r: c[2], x, y, rr: r };
  });
  if (hover) { ctx.strokeStyle = 'rgba(255,255,255,.7)'; ctx.lineWidth = 1.5; ctx.beginPath(); ctx.arc(hover.x, hover.y, hover.rr + 3, 0, 6.283); ctx.stroke(); }
  PETRI.hover = hover;
}
function petriClick(mx, my) {
  const L = PETRI.layout; if (!L) return;
  const hit = L.plates.find(p => (mx - p.x) ** 2 + (my - p.y) ** 2 <= p.R * p.R);
  if (!hit) { if (PETRI.sel != null) petriSelect(null); return; }
  petriSelect(hit.i);
}
function petriStage(ov) {
  const L = PETRI.layout, Q = PETRI.Q;
  ov.innerHTML = '';
  $('#layerChips').innerHTML = ''; petriCamCtl();
  const n = petriMounted() ? Q.placas.length : petriCountPreview();
  let aviso = '';
  if (!PETRI.bat) aviso = `<span class="pill wa">abra uma bateria</span>`;
  else if (petriTravada() && Q.concluido) aviso = `<span class="pill wa">ponto de conclusão alcançado: as placas pausaram</span><button class="btn sm pri" data-act="petriEndAsk">${ic('flag')}Encerrar experimento</button>`;
  else if (petriCarregada() && Q.encerrado) aviso = `<span class="pill">encerrado · log gravado</span><button class="btn sm" data-act="petriLogLast">Ver log</button><button class="btn sm" data-act="petriRecomecar">${ic('restart')}Recomeçar</button>`;
  else if (petriDirty()) aviso = `<span class="pill wa">prévia: ${petriClaude() ? 'salve como variação' : 'salve a bateria'} para carregar</span>`;
  else if (petriCarregada() && !Q.travada) aviso = `<span class="pill ac">carregada e pausada: clique em Rodar</span>`;
  $('#stageBanner').innerHTML = `<div class="petri-banner"><span>${fmt(n)} placas em favo${L ? ' · ' + L.rows.join('-') + ' por linha' : ''}</span><span>cada placa: ${fmt(Q?.lado && petriMounted() ? Q.lado : PETRI.lado)} × ${fmt(Q?.lado && petriMounted() ? Q.lado : PETRI.lado)}</span>${aviso}</div>`;
}

/* ---------------- Demografia (V13.6.1: completa) ----------------
   Média das placas, a placa selecionada ou todas lado a lado (uma linha por placa). */
const PETRI_CORES = ['#5aa9e6', '#e3a14a', '#5fbf86', '#d68cff', '#e5686b', '#e3d34a', '#4ad3c9', '#f08fb8', '#9aa5ff', '#b8d86b', '#ff9f6b', '#8fd1ff', '#c9a27e', '#7be0a3', '#ff7bd5', '#a0a0a0'];
const PETRI_MOTORES = ['nado', 'reproduzir', 'fagocitar', 'PG', 'P1', 'P2', 'P3', 'doar', 'queimar'];
const PETRI_DEMO_GRUPOS = [
  ['pop', 'População'], ['esp', 'Espécies'], ['mortes', 'Mortes e nascimentos'], ['idade', 'Idade e gerações'], ['mente', 'Cérebro e sentidos'], ['comp', 'Comportamento'], ['sol', 'Sol e estações'], ['lin', 'Linhagens'], ['variacao', 'Entre as células'],
];
function petriSerie(a, k) {
  // Valores por amostra; taxas (_taxa) viram eventos por 1k ticks entre duas amostras.
  if (k.endsWith('_taxa')) { const b = k.slice(0, -5); return a.map((x, j) => j ? (x[b] - a[j - 1][b]) / Math.max(1, x.tick - a[j - 1].tick) * 1000 : 0).slice(1); }
  if (k.startsWith('motor')) { const m = +k.slice(5); return a.map(x => (x.motores?.[m] || 0) * 100); }
  if (k === 'precisao') return a.map(x => x.ativacao?.[2] > 0 ? x.com_alvo[2] / x.ativacao[2] * 100 : 0);
  if (k === 'lucro_da_caca') return a.map(x => (x.ganho_da_caca || 0) - (x.custo_da_caca || 0));
  if (k === 'mediana_sensores') return a.map(x => x.retrato?.faixa_sensores?.[2] || 0);
  if (k === 'vegetarianos' || k === 'canibais') return a.map(x => x.retrato?.[k]?.vivas || 0);
  if (k === 'com_membrana') return a.map(x => x.retrato?.colonias_com_membrana || 0);
  if (k === 'invasoras') return a.map(x => (x.invasoras || 0) * 100);
  if (k === 'segue') return a.map(x => (x.luz_da_placa || 0) > 0 ? (x.luz_nas_celulas || 0) / x.luz_da_placa : 0);
  if (k === 'n_linhagens') return a.map(x => (x.linhagens || []).length);
  if (k === 'top_linhagem') return a.map(x => { const v = x.vivas || 0; return v ? ((x.linhagens?.[0]?.[1] || 0) / v) * 100 : 0; });
  return a.map(x => +x[k] || 0);
}
function petriDemo() {
  const P = PETRI.demo.placas || [];
  const modo = PETRI.demoModo || 'media';
  const sel = modo !== 'todas' && PETRI.sel != null && P[PETRI.sel] ? PETRI.sel : null;
  const idx = sel != null ? [sel] : P.map((a, i) => a.length ? i : -1).filter(i => i >= 0);
  const len = idx.length ? Math.min(...idx.map(i => P[i].length)) : 0;
  const lado = modo === 'todas' && sel == null && idx.length > 1;
  const ticks = len ? P[idx[0]].slice(0, len).map(x => x.tick) : [];
  const grupo = PETRI.demoGrupo || 'pop';
  const last = d => (d.length ? d[d.length - 1] : 0);
  const lg = items => `<div class="legend">${items.map(([c, t]) => `<span><i style="background:${c}"></i>${t}</span>`).join('')}</div>`;
  // Uma métrica: média (ou a placa) numa linha, ou uma linha por placa.
  const metric = (t, k, cor, unid = '', dig = 1) => {
    const taxa = k.endsWith('_taxa'), tk = taxa ? ticks.slice(1) : ticks;
    const series = idx.map(i => petriSerie(P[i].slice(0, len), k));
    let svg, right;
    if (lado) { svg = lineChart(tk, series.map((d, n) => ({ d, c: PETRI_CORES[idx[n] % PETRI_CORES.length] })), { h: 90 }); right = 'por placa'; }
    else { const d = series[0] ? series[0].map((_, j) => series.reduce((s, x) => s + x[j], 0) / series.length) : []; svg = lineChart(tk, [{ d, c: cor }], { h: 90 }); right = fmt(last(d), dig) + unid; }
    return `<div class="chartcard"><div class="ct"><b>${t}</b><span class="mono">${right}</span></div>${svg}</div>`;
  };
  // Várias métricas no mesmo gráfico (só na média ou na placa).
  const multi = (t, ks, unid = '', nota = '') => {
    const taxa = ks[0][0].endsWith('_taxa'), tk = taxa ? ticks.slice(1) : ticks;
    const series = ks.map(([k, c]) => { const per = idx.map(i => petriSerie(P[i].slice(0, len), k)); return { d: per[0] ? per[0].map((_, j) => per.reduce((s, x) => s + x[j], 0) / per.length) : [], c }; });
    return `<div class="chartcard"><div class="ct"><b>${t}</b><span class="mono">${unid}</span></div>${lineChart(tk, series, { h: 96 })}${lg(ks.map(([, c, l]) => [c, l]))}${nota}</div>`;
  };
  let charts = '';
  if (len < 2) charts = '<div class="hint">Os gráficos aparecem depois das primeiras amostras.</div>';
  else if (grupo === 'pop') charts = [metric('Células vivas', 'vivas', 'var(--ac)'), metric('Fitoplâncton', 'fitos', 'var(--ok)'), metric('Energia média', 'energia_media', '#e3a14a'), metric('Comida por célula por tick', 'comida', '#5fbf86', '', 3)].join('');
  else if (grupo === 'esp') {
    const cartao = m => `<div class="chartcard"><div class="ct"><b>${m.t}</b><span class="mono">${m.r}</span></div>${m.b()}${m.l ? lg(m.l) : ''}</div>`;
    const cards = especiesCards(ticks.map((tick, j) => ({ tick, r: especiesMedias(idx.map(i => P[i][j].retrato)) })), 90);
    charts = !cards.length ? '<div class="hint">Nenhuma das duas espécies nestas placas. Em Experimento, use "Preparar as duas espécies".</div>'
      : (lado ? metric('Vegetarianos', 'vegetarianos', ESP_VEG, '', 0) + metric('Canibais', 'canibais', ESP_CAN, '', 0) + '<div class="hint">Os outros gráficos ficam em Média ou numa placa só.</div>' : cards.map(cartao).join(''));
  }
  else if (grupo === 'mortes') charts = (lado ? [metric('Nascimentos por 1k ticks', 'nascimentos_taxa', 'var(--ok)'), metric('Mortes por 1k ticks', 'mortes_taxa', 'var(--dg)'), metric('Mortes de fome por 1k ticks', 'mortes_fome_taxa', '#e3a14a'), metric('Mortes por idade por 1k ticks', 'mortes_idade_taxa', '#9aa5ff'), metric('Comidas (fagocitose) por 1k ticks', 'mortes_fagocitose_taxa', '#e5686b')]
    : [multi('Nascimentos e mortes', [['nascimentos_taxa', 'var(--ok)', 'nascimentos'], ['mortes_taxa', 'var(--dg)', 'mortes']], 'por 1k ticks'), multi('Causa da morte', [['mortes_fome_taxa', '#e3a14a', 'fome'], ['mortes_idade_taxa', '#9aa5ff', 'idade'], ['mortes_fagocitose_taxa', '#e5686b', 'comida por outra']], 'por 1k ticks')]).join('');
  else if (grupo === 'idade') charts = [metric('Idade média das vivas', 'idade_media', 'var(--ac)', ' ticks', 0), metric('Idade média ao morrer', 'idade_ao_morrer', 'var(--dg)', ' ticks', 0), metric('Idade da mãe ao dividir', 'idade_ao_dividir', 'var(--ok)', ' ticks', 0), metric('Vida máxima pelo gene', 'vida_do_gene', '#d68cff', ' ticks', 0), metric('Geração média', 'geracao_media', '#e3a14a'), metric('Geração máxima', 'geracao_max', '#e3d34a', '', 0)].join('');
  else if (grupo === 'mente') charts = [metric('Sensores externos lidos', 'sensores_lidos', 'var(--ac)', ' por tick', 2), metric('Nós ativos por célula', 'nos_ativos', '#d68cff', '', 1), metric('Ligações por célula', 'ligacoes', '#4ad3c9', '', 1)].join('') + '<div class="hint">Sensores lidos: quantos sensores de fora a célula usa por tick. É o termômetro de "a informação vale a pena".</div>';
  else if (grupo === 'comp') charts = (lado ? PETRI_MOTORES.map((m, i) => metric(`Motor ${m}`, 'motor' + i, PETRI_CORES[i], '%')) : [multi('Motores ligados', PETRI_MOTORES.slice(0, 3).map((m, i) => ['motor' + i, PETRI_CORES[i], m]), '% das células-tick'), multi('Feromônios e outros', PETRI_MOTORES.slice(3).map((m, i) => ['motor' + (i + 3), PETRI_CORES[i + 3], m]), '% das células-tick')]).join('');
  else if (grupo === 'sol') charts = [metric('As células seguem o sol?', 'segue', '#e3a14a', '×', 2), metric('Estações por vida', 'estacoes_por_vida', 'var(--wa)', '', 2), metric('Luz onde as células estão', 'luz_nas_celulas', '#e3d34a', '', 3), metric('Luz média da placa', 'luz_da_placa', '#c9a27e', '', 3)].join('') + '<div class="hint">Seguir o sol: luz onde as células estão ÷ luz média da placa. 1 = ao acaso; acima de 1, elas vão atrás da luz.</div>';
  else if (grupo === 'variacao') {
    // V13.6.12: os mesmos cartões do Sandbox; placa a placa, só o que cabe numa linha por placa.
    const cartao = m => `<div class="chartcard"><div class="ct"><b>${m.t}</b><span class="mono">${m.r}</span></div>${m.b()}${m.l ? lg(m.l) : ''}</div>`;
    const serie = ticks.map((tick, j) => ({ tick, r: retratoMedio(idx.map(i => P[i][j].retrato).filter(temRetrato)) }));
    const media = k => ticks.map((_, j) => idx.reduce((s, i) => s + (P[i][j][k] || 0), 0) / idx.length);
    charts = metric('Precisão da caça', 'precisao', '#b48cf0', '% com presa ao alcance', 1);
    charts += lado ? metric('Lucro da caça por célula por tick', 'lucro_da_caca', '#b8ef7a', '', 3) + metric('Sensores da célula do meio', 'mediana_sensores', 'var(--ac)', '', 0) + metric('Colônias com membrana', 'com_membrana', '#b8ef7a', '', 0)
      : [medCaca(ticks, media('ganho_da_caca'), media('custo_da_caca'), 90)].concat(medidasCards(serie, 90)).map(cartao).join('');
    if (idx.length > 1) charts += '<div class="hint">Para comparar as linhagens, escolha uma placa.</div>';
  }
  else if (grupo === 'lin') {
    charts = [metric('Linhagens vivas (no top)', 'n_linhagens', 'var(--ac)', '', 0), metric('Fatia da maior linhagem', 'top_linhagem', '#d68cff', '%', 0)].concat(idx.some(i => P[i][0]?.invasoras != null) ? [metric('Descendentes da invasora', 'invasoras', '#ff8a3d', '% das células', 1)] : []).join('');
    const tops = idx.map(i => { const a = P[i][len - 1]; return `<tr><td class="mono">${i + 1}</td><td>${(a?.linhagens || []).slice(0, 5).map(([n, v]) => `<span class="mono">#${n}</span> ${v}`).join(' · ') || '—'}</td></tr>`; }).join('');
    charts += `<div class="grp">Maiores linhagens agora</div><div class="petri-tbl"><table><thead><tr><th>#</th><th>nó · vivas</th></tr></thead><tbody>${tops}</tbody></table></div>`;
  }
  if (typeof DEMO === 'object') DEMO.pending.length = 0;
  const title = sel != null ? `Placa ${sel + 1}${PETRI.mountedSpecs?.[sel]?.rotulo ? ' · ' + esc(PETRI.mountedSpecs[sel].rotulo) : ''}` : lado ? `${idx.length} placas lado a lado` : `Média de ${idx.length} placas`;
  const legenda = lado ? lg(idx.map(i => [PETRI_CORES[i % PETRI_CORES.length], `${i + 1}${PETRI.mountedSpecs?.[i]?.rotulo ? ' · ' + esc(PETRI.mountedSpecs[i].rotulo) : ''}`])) : '';
  const rows = (PETRI.Q?.placas || []).map((p, i) => `<tr class="${PETRI.sel === i ? 'on' : ''}" data-act="petriSelect" data-v="${i}"><td class="mono"><i class="petri-dot" style="background:${PETRI_CORES[i % PETRI_CORES.length]}"></i>${i + 1}</td><td>${esc(PETRI.mountedSpecs?.[i]?.rotulo || '—')}</td><td class="mono">${p.vivas}</td><td class="mono">${p.n_fitos}</td><td class="mono">${fmt(p.energia_media)}</td><td class="mono">${fmt(p.nascimentos)}</td><td class="mono">${fmt(p.mortes)}</td></tr>`).join('');
  const seg = (act, cur, opts) => `<div class="seg">${opts.map(([v, l]) => `<button class="${cur === v ? 'on' : ''}" data-act="${act}" data-v="${v}">${l}</button>`).join('')}</div>`;
  return head('Demografia', esc(title), sel != null ? '<button class="btn sm" data-act="petriClearSel">Ver todas</button>' : '') +
    `<div class="side-body"><div class="sec-b" style="padding-top:12px;display:flex;flex-direction:column;gap:10px">
      ${seg('petriDemoModo', sel != null ? 'sel' : modo, [['media', 'Média'], ['todas', 'Placa a placa']].concat(sel != null ? [['sel', 'Placa ' + (sel + 1)]] : []))}
      <div class="petri-tabs">${PETRI_DEMO_GRUPOS.map(([v, l]) => `<button class="${grupo === v ? 'on' : ''}" data-act="petriDemoGrupo" data-v="${v}">${l}</button>`).join('')}</div>
      ${legenda}${charts}
      <div class="grp">Placas agora</div>
      ${rows ? `<div class="petri-tbl"><table><thead><tr><th>#</th><th>Condição</th><th>Cél.</th><th>Fito</th><th>Energia</th><th>Nasc.</th><th>Mortes</th></tr></thead><tbody>${rows}</tbody></table></div>` : '<div class="hint">Nenhuma placa montada.</div>'}
      <div class="hint">Clique numa placa (aqui ou na arena) para ver só ela. "Placa a placa" põe uma linha por placa em cada gráfico.</div></div></div>`;
}

/* ---------------- Laços ---------------- */
let petriBusy = false, petriLastKey = '';
async function petriPoll() {
  if (S.mode !== 'petri' || petriBusy || !TAURI) return; petriBusy = true;
  try {
    const q = await invoke('petri_quadro'); const prev = PETRI.Q; PETRI.Q = q;
    // V13.6.2: o gráfico das Estações acompanha o tick das placas.
    { const wv = document.getElementById('waveBox'); if (wv && (q.tick >> 7) !== PETRI.waveK) { PETRI.waveK = q.tick >> 7; wv.innerHTML = waveSvg(); } }
    const key = `${q.montado}|${q.rodando}|${q.velocidade}|${q.placas.length}|${q.versao}|${q.bateria_id}|${q.travada}|${q.concluido}|${q.encerrado}|${q.threads_em_uso}`;
    if (key !== petriLastKey) {
      petriLastKey = key; renderTop(); renderStage();
      if (!prev || prev.versao !== q.versao || prev.travada !== q.travada || prev.encerrado !== q.encerrado) renderPanel();
      if (prev && !prev.concluido && q.concluido) say('Ponto de conclusão alcançado: as placas pausaram. Encerre para gravar o log.');
    }
    const ate = PETRI.bat?.ate_tick;
    if (ate && (petriCarregada() || petriTravada())) { const f = Math.min(1, q.tick / ate); const pc = document.querySelector('[data-plive="pct"]'); if (pc) pc.textContent = Math.round(f * 100) + '%'; const br = document.querySelector('[data-plive="bar"]'); if (br) br.style.width = f * 100 + '%'; }
    const t = document.querySelector('[data-plive="tick"]'); if (t) t.textContent = fmt(q.tick);
    const s = document.querySelector('[data-plive="tps"]'); if (s) s.textContent = fmt(q.tps);
  } catch (err) { console.error(err); }
  petriBusy = false;
}
async function petriPollDemo() {
  if (S.mode !== 'petri' || !TAURI || !petriMounted()) return;
  try {
    const D = PETRI.demo, desde = D.placas.length ? Math.min(...D.placas.map(a => a.length)) : 0;
    const r = await invoke('petri_demografia', { versao: Math.max(0, D.versao), desde });
    if (r.versao !== D.versao) PETRI.demo = { versao: r.versao, placas: r.placas };
    else r.placas.forEach((a, i) => { const cur = D.placas[i] || (D.placas[i] = []); cur.length = Math.min(cur.length, desde); cur.push(...a); });
    if (S.tab === 'pdemo' && !S.collapsed) renderPanel();
  } catch (err) { console.error(err); }
}
setInterval(petriPoll, 50);
setInterval(petriPollDemo, 1000);

/* ---------------- Estilos ---------------- */
(() => {
  const st = document.createElement('style');
  st.textContent = `
  .petri-card{background:var(--s2);border:1px solid var(--bd);border-radius:8px;padding:10px 12px;display:flex;flex-direction:column;gap:8px}
  .petri-card.dashed{background:none;border-style:dashed}
  .petri-card.wa{background:var(--was);border-color:rgba(227,179,65,.45)}
  .petri-card.row{flex-direction:row;align-items:center}
  .petri-chips{display:flex;flex-wrap:wrap;gap:4px}
  .petri-chips span{font-family:'JetBrains Mono',ui-monospace,monospace;font-size:11.5px;padding:2px 6px;border-radius:5px;background:var(--s3);border:1px solid var(--bd2)}
  .petri-add{border-style:dashed;border-color:var(--acb);color:var(--ac);background:var(--acs)}
  .petri-scope{margin:10px 16px 0;padding:8px 10px;border-radius:7px;font-size:12.5px;background:var(--s2);border:1px solid var(--bd);color:var(--mu);display:flex;align-items:center;gap:8px;justify-content:space-between}
  .petri-scope.wa{background:var(--was);border-color:rgba(227,179,65,.45);color:var(--wa)}
  .petri-locked{opacity:.85}
  #petriModal{position:fixed;inset:0;z-index:60;background:rgba(8,10,12,.66);display:none;align-items:center;justify-content:center;padding:20px}
  .petri-dlg{width:100%;background:var(--s1);border:1px solid var(--bd2);border-radius:12px;box-shadow:0 24px 64px rgba(0,0,0,.6);display:flex;flex-direction:column;overflow:hidden}
  .petri-dlg-h{display:flex;align-items:center;gap:8px;padding:16px 18px;border-bottom:1px solid var(--bd)}
  .petri-dlg-h h3{margin:2px 0 0;font-size:17px;font-weight:600}
  .petri-dlg-b{padding:16px 18px;display:flex;flex-direction:column;gap:14px;overflow:auto;flex:1;min-width:0}
  .petri-dlg-split{flex:1;display:flex;min-height:0}
  .petri-dlg-list{width:340px;flex:none;overflow:auto;border-right:1px solid var(--bd);padding:10px;display:flex;flex-direction:column;gap:2px}
  .petri-pick{display:flex;flex-direction:column;align-items:flex-start;text-align:left;border:0;background:none;border-radius:6px;padding:6px 8px;color:var(--tx)}
  .petri-pick small{color:var(--mu);font-size:11px}
  .petri-pick:hover{background:var(--s2)} .petri-pick.on{background:var(--acs)}
  .petri-modes{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:10px}
  .petri-modes .choice{min-height:150px;align-items:flex-start}
  .petri-more{margin-top:6px}
  .petri-3{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:10px}
  .petri-3 label{display:flex;flex-direction:column;gap:4px;color:var(--mu);font-size:12px}
  .petri-banner{display:flex;gap:8px;flex-wrap:wrap;font-size:12px;color:var(--mu)}
  .petri-banner span:not(.pill){background:var(--s1);border:1px solid var(--bd);border-radius:6px;padding:3px 8px}
  .petri-tbl{overflow:auto;max-height:320px;border:1px solid var(--bd);border-radius:8px}
  .petri-tbl table{width:100%;border-collapse:collapse;font-size:12px}
  .petri-tbl th{position:sticky;top:0;background:var(--s2);text-align:left;font-weight:500;color:var(--mu);padding:6px 8px}
  .petri-tbl td{padding:5px 8px;border-top:1px solid var(--bd);cursor:pointer}
  .petri-tbl tr.on td{background:var(--was)}
  .petri-tbl tr:hover td{background:var(--s2)}
  .petri-chip{display:flex;align-items:center;gap:8px;border:1px solid var(--bd2);background:var(--s2);border-radius:8px;padding:4px 10px;color:var(--tx);max-width:300px;min-width:0}
  .petri-chip:hover{border-color:var(--acb)}
  .petri-chip-t{display:flex;flex-direction:column;line-height:1.15;min-width:0;text-align:left}
  .petri-chip-t small{font-size:10.5px;color:var(--mu)} .petri-chip-t b{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .petri-prog{display:flex;flex-direction:column;gap:3px;min-width:180px}
  .petri-prog-t span:first-child{margin-right:10px;white-space:nowrap}
  .petri-prog-t{display:flex;justify-content:space-between;font-size:10.5px;color:var(--mu);text-transform:uppercase;letter-spacing:.05em}
  .petri-prog .tr{height:5px;border-radius:3px;background:var(--s3);overflow:hidden} .petri-prog .tr i{display:block;height:100%;background:var(--ac)}
  .petri-prog.done .tr i{background:var(--ok)}
  .btn.stop{border-color:rgba(227,179,65,.5);color:var(--wa)}
  .org{font-size:10.5px;padding:1px 6px;border-radius:5px;background:var(--s3);color:var(--mu)}
  .org.claude{background:rgba(214,140,255,.14);color:#d68cff} .org.meu{background:rgba(90,169,230,.14);color:#5aa9e6} .org.var{background:var(--s3);color:var(--mu)}
  .petri-fs{border:0;margin:0;padding:0;min-width:0;display:flex;flex-direction:column;gap:10px}
  .petri-fs[disabled]{opacity:.62}
  .petri-list{display:flex;flex-direction:column;gap:4px}
  .petri-li{display:flex;align-items:center;gap:8px;text-align:left;border:1px solid var(--bd);background:var(--s2);border-radius:7px;padding:6px 8px;color:var(--tx)}
  .petri-li span{display:flex;flex-direction:column} .petri-li small{color:var(--mu);font-size:11px}
  .petri-li:hover{border-color:var(--acb)}
  .petri-qa{background:var(--s2);border:1px solid var(--bd);border-radius:7px;padding:8px 10px;font-size:13px}
  .petri-qa small{display:block;font-size:10.5px;color:var(--mu);text-transform:uppercase;letter-spacing:.05em;margin-bottom:2px}
  .petri-dlg-f{display:flex;align-items:center;gap:8px;padding:12px 18px;border-top:1px solid var(--bd)}
  .btn.danger-on{border-color:rgba(240,110,110,.6);color:#f07c7c}
  .petri-md{display:flex;flex-direction:column;gap:8px;font-size:13px}
  .petri-md code{font-size:11px}
  .petri-pick .row{display:flex;align-items:center}
  .petri-tabs{display:flex;flex-wrap:wrap;gap:4px} .petri-tabs button{border:1px solid var(--bd2);background:var(--s2);color:var(--mu);border-radius:6px;padding:3px 8px;font-size:12px} .petri-tabs button.on{background:var(--acs);color:var(--ac);border-color:var(--acb)}
  .petri-dot{display:inline-block;width:8px;height:8px;border-radius:50%;margin-right:5px}
  .petri-exsum{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:8px;margin-bottom:6px}
  .petri-exsum div{background:var(--s2);border:1px solid var(--bd);border-radius:7px;padding:6px 9px;display:flex;flex-direction:column}
  .petri-exsum small{font-size:10.5px;color:var(--mu)}
  .petri-pick small.petri-exline{color:var(--ac)} .petri-pick small.petri-exline.nunca{color:var(--mu);opacity:.7}
  .petri-prem{background:var(--s2);border:1px solid var(--bd);border-radius:8px;padding:8px 10px;display:flex;flex-direction:column;gap:4px;font-size:12.5px}
  .petri-prem small{font-size:10.5px;color:var(--mu);text-transform:uppercase;letter-spacing:.05em;margin-top:4px}
  .petri-prem ul{margin:0;padding-left:18px;display:flex;flex-direction:column;gap:2px}
  .petri-cond{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:4px 10px}
  .petri-cond span{display:flex;flex-direction:column} .petri-cond i{font-style:normal;font-size:10.5px;color:var(--mu)}
  .petri-thr{display:flex;align-items:center;gap:5px;color:var(--mu)} .petri-thr select{height:28px;width:78px;padding:0 4px} .petri-thr small{font-size:10.5px;white-space:nowrap}
  `;
  document.head.appendChild(st);
})();
