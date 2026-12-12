/* V13.1.0 — Placa de Petri.
   Várias placas de 300 × 300, cada uma um mundo próprio no motor (seed e
   regras próprias), rodando em paralelo e sem parar. Três jeitos de montar:
   Manual (clica numa placa e mexe só nela), Todas iguais (mexe em todas) e
   Combinação de fatores (as placas saem do produto dos fatores × réplicas).
   Este arquivo carrega depois do app.js e usa as funções dele. */

const PETRI = {
  started: false, mode: 'fatores', name: 'Experimento 1', count: 7, seedRand: false, seed: '42',
  base: null, overrides: {}, factors: [], replicas: 1, neural: 'baseline', fitos: 1,
  sel: null, Q: null, demo: { versao: -1, placas: [] }, speed: 2, modal: null, draft: null, pickQ: '',
  specs: [], mountedSpecs: null, saved: null, layout: null,
};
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
    ['Estações', [
      ['toggle', 'env.pressure_wave_on', 'Estações ligadas'],
      ['env.pressure_wave_mean', 'Intensidade média', 0, 100, 1, '%', '', 100, 0],
      ['env.pressure_wave_amp', 'Amplitude', 0, 100, 1, '%', '', 100, 0],
      ['env.pressure_wave_period', 'Período (um ano)', 1000, 1000000, 1000, 'ticks', '', 1, 0]]]],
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
  return `<div class="hint">Na placa a luz é igual em todo lugar: quem manda é a intensidade. As Estações fazem o sol subir e descer em onda.</div>
      ${toggle('env.pressure_wave_on', 'Estações', 'O sol sobe e desce em onda: verão, inverno, verão.')}
      ${slider('env.pressure_wave_mean', 'Intensidade média', 0, 100, 1, '%', '', 100, 0)}
      ${slider('env.pressure_wave_amp', 'Amplitude (quanto sobe e desce)', 0, 100, 1, '%', '', 100, 0)}
      ${slider('env.pressure_wave_period', 'Período (um ano)', 1000, 1000000, 1000, 'ticks')}`;
}

/* ---------------- Montagem das placas ---------------- */
function petriSeedOf(i) { const b = PETRI.seed.trim(); if (!/^\d+$/.test(b)) return b + (i ? '-' + i : ''); return (BigInt(b) + BigInt(i)).toString(); }
function petriEnvWith(env, f, v) { const [, k] = f.path.split('.'); env[k] = f.toggle ? !!v : v / (f.scale || 1); if (k === 'pressure_wave_on' && v) env.pressure_on = false; return env; }
function petriBuildSpecs() {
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
function petriCountPreview() { return PETRI.mode === 'fatores' ? PETRI.factors.reduce((a, f) => a * petriValues(f).length, 1) * PETRI.replicas : PETRI.count; }
async function petriStart() {
  const specs = petriBuildSpecs();
  if (specs.length > 400) { say('Mais de 400 placas: diminua passos ou réplicas', false); return; }
  PETRI.specs = specs; PETRI.mountedSpecs = pclone(specs); PETRI.sel = null; PETRI.demo = { versao: -1, placas: [] };
  try {
    await invoke('petri_montar', { experimento: { placas: specs.map(s => ({ env: s.env, seed: String(s.seed), rotulo: s.rotulo })), neural: PETRI.neural, fitos: PETRI.fitos } });
    await invoke('petri_comando', { cmd: { type: 'velocidade', valor: PETRI.speed } });
    await invoke('petri_comando', { cmd: { type: 'rodar', valor: true } });
    say(`${specs.length} placas montadas e rodando`);
  } catch (err) { say('Não foi possível montar: ' + err, false); }
  petriLoadSel(); renderAll();
}
function petriMounted() { return !!PETRI.Q?.montado; }
function petriStale() { if (!petriMounted() || !PETRI.mountedSpecs) return false; const now = petriBuildSpecs(); return now.length !== PETRI.mountedSpecs.length || now.some((s, i) => s.seed !== PETRI.mountedSpecs[i].seed || s.rotulo !== PETRI.mountedSpecs[i].rotulo); }

/* Regras: o que está no painel (S.env) vale para a placa selecionada (Manual) ou para a base. */
function petriTargetEnv() { return PETRI.mode === 'manual' && PETRI.sel != null ? (PETRI.overrides[PETRI.sel] || PETRI.base) : PETRI.base; }
function petriLoadSel() { const e = petriTargetEnv(); S.env = pclone(e); S.envApplied = pclone(e); }
function petriApply() {
  if (!envPending().length) return;
  if (PETRI.mode === 'manual' && PETRI.sel != null) PETRI.overrides[PETRI.sel] = pclone(S.env);
  else PETRI.base = pclone(S.env);
  S.envApplied = pclone(S.env);
  if (petriMounted() && PETRI.mountedSpecs) {
    const now = petriBuildSpecs();
    now.forEach((s, i) => {
      if (i >= PETRI.mountedSpecs.length) return;
      if (JSON.stringify(s.env) !== JSON.stringify(PETRI.mountedSpecs[i].env)) { PETRI.mountedSpecs[i].env = s.env; invoke('petri_comando', { cmd: { type: 'regras', placa: i, env: s.env } }).catch(console.error); }
    });
  }
  say(PETRI.mode === 'manual' && PETRI.sel != null ? `Aplicado só na placa ${PETRI.sel + 1}` : 'Aplicado em todas as placas');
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
    petriLoadSel(); S.tab = 'pexp'; S.collapsed = false;
    if (!PETRI.started) PETRI.modal = 'inicio';
  } else if (v !== 'petri' && S.mode === 'petri') {
    if (petriMounted() && PETRI.Q?.rodando) invoke('petri_comando', { cmd: { type: 'rodar', valor: false } });
    const sv = PETRI.saved || {}; S.env = sv.env || S.env; S.envApplied = sv.envApplied || S.envApplied; S.tab = sv.tab || 'sessao'; S.collapsed = !!sv.collapsed;
    PETRI.modal = null; petriModal();
  }
  petriModeOrig(v); petriModal();
};
Object.assign(ACT, {
  petriRun() { if (!petriMounted()) { petriStart(); return; } invoke('petri_comando', { cmd: { type: 'rodar', valor: !PETRI.Q.rodando } }); },
  petriSpeed(v) { PETRI.speed = +v; invoke('petri_comando', { cmd: { type: 'velocidade', valor: PETRI.speed } }); renderTop(); },
  petriStart() { petriStart(); },
  petriPickMode(v) { PETRI.mode = v; PETRI.started = true; PETRI.modal = null; PETRI.sel = null; if (v === 'fatores' && !PETRI.factors.length) petriDefaultFactors(); petriLoadSel(); petriModal(); renderAll(); },
  petriOpenStart() { PETRI.modal = 'inicio'; petriModal(); },
  petriCount(v) { PETRI.count = clamp(PETRI.count + (+v), 1, 100); PETRI.sel = null; petriLoadSel(); renderAll(); },
  petriReps(v) { PETRI.replicas = clamp(PETRI.replicas + (+v), 1, 20); renderAll(); },
  petriFitos(v) { PETRI.fitos = clamp(PETRI.fitos + (+v), 1, 50); renderPanel(); },
  petriSeedRand() { PETRI.seedRand = !PETRI.seedRand; renderAll(); },
  petriClearSel() { PETRI.sel = null; petriLoadSel(); renderAll(); },
  petriResetPlate() { if (PETRI.sel == null) return; delete PETRI.overrides[PETRI.sel]; petriLoadSel(); renderAll(); say(`Placa ${PETRI.sel + 1} voltou ao conjunto (aplica ao recomeçar ou ao clicar Aplicar)`); },
  petriSelect(v) { petriSelect(+v); },
  petriFactorAdd() { PETRI.modal = 'fator'; PETRI.draft = null; PETRI.pickQ = ''; petriModal(); },
  petriFactorEdit(v) { const f = PETRI.factors[+v]; if (!f) return; PETRI.modal = 'fator'; PETRI.draft = { ...f, editIndex: +v }; petriModal(); },
  petriFactorDel(v) { PETRI.factors.splice(+v, 1); renderAll(); },
  petriPick(v) { const spec = petriCatalog().find(s => s.path === v); if (!spec) return; const cur = (getF(v) ?? 0) * spec.scale; const span = spec.max - spec.min; PETRI.draft = { ...spec, from: spec.toggle ? 0 : +Math.max(spec.min, Math.min(cur, spec.min + span * 0.2)).toFixed(spec.digits), to: spec.toggle ? 1 : +(spec.min + span * 0.8).toFixed(spec.digits), steps: spec.toggle ? 2 : 5 }; petriModal(); },
  petriDraftOk() { const d = PETRI.draft; if (!d) return; const f = { ...d }; delete f.editIndex; if (d.editIndex != null) PETRI.factors[d.editIndex] = f; else { PETRI.factors = PETRI.factors.filter(x => x.path !== f.path).concat(f); } PETRI.modal = null; PETRI.draft = null; petriModal(); renderAll(); },
  petriModalClose() { if (PETRI.modal === 'inicio' && !PETRI.started) { PETRI.started = true; } PETRI.modal = null; PETRI.draft = null; petriModal(); renderAll(); },
  petriNeural(v) { PETRI.neural = v; renderPanel(); },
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
  petriLoadSel(); renderAll();
}

/* ---------------- Barra de cima, trilho e painel ---------------- */
function petriTop() {
  const Q = PETRI.Q, ep = envPending().length, run = !!Q?.rodando;
  return `<div class="runinfo">
      <div class="kv"><small>Experimento</small><b>${esc(PETRI.name)}</b></div>
      <div class="kv"><small>Tick</small><b class="mono" data-plive="tick">${fmt(Q?.tick)}</b></div>
      <div class="kv"><small>Placas</small><b class="mono">${fmt(petriMounted() ? Q.placas.length : petriCountPreview())}</b></div>
      <div class="kv"><small>Ticks/s</small><b class="mono" data-plive="tps">${fmt(Q?.tps)}</b></div>
    </div>
    <div class="grow"></div>
    <button class="btn ${run ? '' : 'pri'}" data-act="petriRun" title="Espaço">${ic(run ? 'pause' : 'play')}${!petriMounted() ? 'Começar' : run ? 'Pausar' : 'Continuar'}</button>
    <div class="seg" style="width:auto" title="Velocidade das placas">${PETRI_SPEEDS.map((s, i) => `<button style="flex:0 0 auto;padding:0 8px" class="${PETRI.speed === i ? 'on' : ''}" data-act="petriSpeed" data-v="${i}">${s}</button>`).join('')}</div>
    <div class="vsep"></div>
    <div class="pend">
      ${ep ? `<span class="pill wa">${ep} ${ep === 1 ? 'alteração pendente' : 'alterações pendentes'}</span>` : ''}
      <button class="btn ${ep ? 'warn' : ''}" data-act="apply" ${ep ? '' : 'disabled'}>Aplicar</button>
      <button class="btn ghost" data-act="revert" ${ep ? '' : 'disabled'}>Reverter</button>
    </div>`;
}
function petriRail() {
  $('#rail').innerHTML = PETRI_TABS.map(t => `<button class="${t.id === S.tab && !S.collapsed ? 'on' : ''}" data-act="tab" data-v="${t.id}" title="${t.label}">${ic(t.icon)}${t.label}</button>`).join('') +
    `<div class="sp"></div><button data-act="collapse" title="${S.collapsed ? 'Abrir painel' : 'Recolher painel'}">${ic(S.collapsed ? 'collapse' : 'expand')}${S.collapsed ? 'Abrir' : 'Recolher'}</button>`;
  $('#main').classList.toggle('collapsed', !!S.collapsed);
  $('#rail').style.display = ''; $('#main').style.gridTemplateColumns = '';
}
function petriScopeText() {
  if (PETRI.mode === 'manual' && PETRI.sel != null) return [`Editando só a placa ${PETRI.sel + 1}`, true];
  if (PETRI.mode === 'fatores') return ['Editando a base do experimento. Os campos que viraram fator ficam travados.', false];
  return ['Editando todas as placas', false];
}
function petriScope(html) {
  const [t, warn] = petriScopeText();
  const box = `<div class="petri-scope ${warn ? 'wa' : ''}">${esc(t)}${warn ? ' <button class="btn sm ghost" data-act="petriClearSel">Voltar ao conjunto</button>' : ''}</div>`;
  return html.replace('<div class="side-body">', '<div class="side-body">' + box);
}
function petriPanel() { return S.tab === 'pdemo' ? petriDemo() : petriExp(); }
function petriStep(act, v, label) { return `<div class="row"><span style="flex:1">${label}</span><button class="btn sm icon" data-act="${act}" data-v="-1" aria-label="menos">−</button><b class="mono" style="min-width:26px;text-align:center">${v}</b><button class="btn sm icon" data-act="${act}" data-v="1" aria-label="mais">+</button></div>`; }
function petriExp() {
  const [mt, ms] = PETRI_MODES[PETRI.mode];
  const stale = petriStale();
  let body = '';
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
    body += `<div class="grp">Fatores</div>` + (PETRI.factors.length ? PETRI.factors.map((f, i) => `<div class="petri-card">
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
      ${petriStep('petriFitos', PETRI.fitos, 'Fitos no centro <span class="hint">(cada um vira uma colônia)</span>')}
      <div class="hint">Placa de 300 × 300 sem corrente e sem paredes. A célula entra na borda esquerda; o fito, no centro. A abiogênese vale proporcional à área da placa. As placas nunca param.</div>
    </div>
    <div class="field"><div class="field-top"><label>Nome do experimento</label></div><input class="txt" data-pg="name" value="${esc(PETRI.name)}"></div>
    ${stale ? '<div class="petri-card wa hint">A configuração mudou desde que as placas foram montadas. Clique em Recomeçar para montar de novo.</div>' : ''}
    <button class="btn ${petriMounted() ? '' : 'pri'} block" data-act="petriStart">${ic(petriMounted() ? 'restart' : 'play')}${petriMounted() ? 'Recomeçar as placas' : 'Começar'}</button>`;
  return head('Experimento', `${mt} · ${ms}`, `<button class="btn sm" data-act="petriOpenStart">Trocar modo</button>`) + `<div class="side-body"><div class="sec-b" style="padding-top:12px">${body}</div></div>`;
}
document.addEventListener('input', e => {
  const k = e.target?.dataset?.pg; if (!k) return;
  if (k === 'seedRand') { PETRI.seedRand = e.target.checked; renderAll(); return; }
  if (k === 'seed') { PETRI.seed = e.target.value || '42'; return; }
  if (k === 'name') { PETRI.name = e.target.value; renderTop(); return; }
  if (k === 'neural') { PETRI.neural = e.target.value; return; }
  if (k === 'pickQ') { PETRI.pickQ = e.target.value; const pos = e.target.selectionStart; petriModal(); const q = document.querySelector('[data-pg="pickQ"]'); if (q) { q.focus(); q.setSelectionRange(pos, pos); } return; }
  if (PETRI.draft && ['from', 'to', 'steps'].includes(k)) { const v = parseFloat(e.target.value); if (!isNaN(v)) { PETRI.draft[k] = v; petriDraftPreview(); } }
});

/* ---------------- Modal: início de sessão e adicionar fator ---------------- */
function petriModalEl() { let el = $('#petriModal'); if (!el) { el = document.createElement('div'); el.id = 'petriModal'; document.body.appendChild(el); } return el; }
function petriModal() {
  const el = petriModalEl();
  if (S.mode !== 'petri' || !PETRI.modal) { el.innerHTML = ''; el.style.display = 'none'; return; }
  el.style.display = 'flex';
  if (PETRI.modal === 'inicio') {
    el.innerHTML = `<div class="petri-dlg" style="max-width:760px">
      <div class="petri-dlg-h"><div style="flex:1"><div class="grp" style="margin:0">Início de sessão</div><h3>Como vamos trabalhar aqui?</h3></div>${PETRI.started ? `<button class="btn icon ghost" data-act="petriModalClose" aria-label="Fechar">${ic('x')}</button>` : ''}</div>
      <div class="petri-dlg-b">
        <div class="field"><div class="field-top"><label>Nome do experimento</label></div><input class="txt" data-pg="name" value="${esc(PETRI.name)}"></div>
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
  return { plates: out, rows: lay.rows };
}
const PETRI_RIM = 'rgba(255,255,255,.16)';
function petriDraw(ctx, cw, ch) {
  const Q = PETRI.Q, mounted = petriMounted();
  const specs = mounted ? (PETRI.mountedSpecs || []) : petriBuildSpecs();
  const n = mounted ? Q.placas.length : specs.length;
  const L = petriLayout(cw, ch, n); PETRI.layout = L;
  const side = Q?.lado || 300, light = document.body.classList.contains('light');
  for (const p of L.plates) {
    const pl = mounted ? Q.placas[p.i] : null, sp = specs[p.i];
    const sun = pl ? pl.sol : (sp?.env?.sun_intensity ?? 1);
    ctx.save();
    ctx.beginPath(); ctx.arc(p.x, p.y, p.R, 0, Math.PI * 2);
    ctx.fillStyle = light ? '#f2f4f6' : '#15191d'; ctx.fill();
    ctx.fillStyle = `rgba(227,179,65,${(0.03 + clamp(sun, 0, 1.5) * 0.12).toFixed(3)})`; ctx.fill();
    ctx.clip();
    // A placa é o quadrado inscrito no disco.
    const s = p.R * Math.SQRT2, x0 = p.x - s / 2, y0 = p.y - s / 2, k = s / side;
    ctx.strokeStyle = light ? 'rgba(0,0,0,.08)' : 'rgba(255,255,255,.06)'; ctx.lineWidth = 1; ctx.strokeRect(x0, y0, s, s);
    if (pl) {
      ctx.fillStyle = '#5fbf86';
      const fr = Math.max(0.8, 5 * k);
      for (const f of pl.fitos) { ctx.beginPath(); ctx.arc(x0 + f[0] * k, y0 + f[1] * k, fr, 0, Math.PI * 2); ctx.fill(); }
      ctx.fillStyle = '#5aa9e6'; ctx.strokeStyle = light ? '#1b2026' : '#e6e8ea'; ctx.lineWidth = 1;
      for (const c of pl.celulas) { ctx.beginPath(); ctx.arc(x0 + c[0] * k, y0 + c[1] * k, Math.max(2, c[2] * k), 0, Math.PI * 2); ctx.fill(); if (p.R > 40) ctx.stroke(); }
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
  ctx.textAlign = 'left';
}
function petriClick(mx, my) {
  const L = PETRI.layout; if (!L) return;
  const hit = L.plates.find(p => (mx - p.x) ** 2 + (my - p.y) ** 2 <= p.R * p.R);
  if (!hit) { if (PETRI.sel != null) petriSelect(null); return; }
  petriSelect(hit.i);
}
function petriStage(ov) {
  const L = PETRI.layout;
  ov.innerHTML = '';
  $('#layerChips').innerHTML = ''; $('#camCtl').innerHTML = '';
  const n = petriMounted() ? PETRI.Q.placas.length : petriCountPreview();
  $('#stageBanner').innerHTML = `<div class="petri-banner"><span>${fmt(n)} placas em favo${L ? ' · ' + L.rows.join('-') + ' por linha' : ''}</span><span>cada placa: 300 × 300</span>${petriMounted() ? '' : '<span class="pill wa">prévia: clique em Começar</span>'}</div>`;
}

/* ---------------- Demografia: média de todas ou a placa selecionada ---------------- */
function petriDemo() {
  const P = PETRI.demo.placas || [];
  const sel = PETRI.sel != null && P[PETRI.sel] ? PETRI.sel : null;
  const src = sel != null ? [P[sel]] : P.filter(a => a.length);
  const len = src.length ? Math.min(...src.map(a => a.length)) : 0;
  const ticks = [], viv = [], fit = [], en = [], nas = [], mor = [];
  for (let j = 0; j < len; j++) {
    ticks.push(src[0][j].tick);
    const avg = k => src.reduce((t, a) => t + a[j][k], 0) / src.length;
    viv.push(avg('vivas')); fit.push(avg('fitos')); en.push(avg('energia_media'));
    if (j > 0) { const dt = Math.max(1, src[0][j].tick - src[0][j - 1].tick) / 1000; nas.push(src.reduce((t, a) => t + a[j].nascimentos - a[j - 1].nascimentos, 0) / src.length / dt); mor.push(src.reduce((t, a) => t + a[j].mortes - a[j - 1].mortes, 0) / src.length / dt); }
  }
  const last = i => (i.length ? i[i.length - 1] : 0);
  const card = (t, right, svg, legend = '') => `<div class="chartcard"><div class="ct"><b>${t}</b><span class="mono">${right}</span></div>${svg}${legend}</div>`;
  const lg = items => `<div class="legend">${items.map(([c, t]) => `<span><i style="background:${c}"></i>${t}</span>`).join('')}</div>`;
  const title = sel != null ? `Placa ${sel + 1}${PETRI.mountedSpecs?.[sel]?.rotulo ? ' · ' + esc(PETRI.mountedSpecs[sel].rotulo) : ''}` : `Média de ${src.length} placas`;
  const charts = len < 2 ? '<div class="hint">Os gráficos aparecem depois das primeiras amostras (uma a cada 250 ticks).</div>' : [
    card('Células vivas', fmt(last(viv), 1), lineChart(ticks, [{ d: viv, c: 'var(--ac)' }], { h: 90 })),
    card('Fitoplâncton', fmt(last(fit), 1), lineChart(ticks, [{ d: fit, c: 'var(--ok)' }], { h: 90 })),
    card('Energia média', fmt(last(en), 1), lineChart(ticks, [{ d: en, c: '#e3a14a' }], { h: 90 })),
    card('Nascimentos e mortes', 'por 1k ticks', lineChart(ticks.slice(1), [{ d: nas, c: 'var(--ok)' }, { d: mor, c: 'var(--dg)' }], { h: 90 }), lg([['var(--ok)', 'nascimentos'], ['var(--dg)', 'mortes']])),
  ].join('');
  if (typeof DEMO === 'object') DEMO.pending.length = 0;
  const rows = (PETRI.Q?.placas || []).map((p, i) => `<tr class="${PETRI.sel === i ? 'on' : ''}" data-act="petriSelect" data-v="${i}"><td class="mono">${i + 1}</td><td>${esc(PETRI.mountedSpecs?.[i]?.rotulo || '—')}</td><td class="mono">${p.vivas}</td><td class="mono">${p.n_fitos}</td><td class="mono">${fmt(p.energia_media)}</td></tr>`).join('');
  return head('Demografia', esc(title), sel != null ? '<button class="btn sm" data-act="petriClearSel">Ver a média</button>' : '') +
    `<div class="side-body"><div class="sec-b" style="padding-top:12px">${charts}
      <div class="grp">Placas agora</div>
      ${rows ? `<div class="petri-tbl"><table><thead><tr><th>#</th><th>Condição</th><th>Cél.</th><th>Fito</th><th>Energia</th></tr></thead><tbody>${rows}</tbody></table></div>` : '<div class="hint">Nenhuma placa montada.</div>'}
      <div class="hint">Clique numa placa (aqui ou na arena) para ver só a demografia dela.</div></div></div>`;
}

/* ---------------- Laços ---------------- */
let petriBusy = false, petriLastKey = '';
async function petriPoll() {
  if (S.mode !== 'petri' || petriBusy || !TAURI) return; petriBusy = true;
  try {
    const q = await invoke('petri_quadro'); const prev = PETRI.Q; PETRI.Q = q;
    const key = `${q.montado}|${q.rodando}|${q.velocidade}|${q.placas.length}|${q.versao}`;
    if (key !== petriLastKey) { petriLastKey = key; renderTop(); if (!prev || prev.versao !== q.versao) { renderPanel(); renderStage(); } }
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
  `;
  document.head.appendChild(st);
})();
