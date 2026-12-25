/* V13.3.0 — Seres vivos: inserir célula e fitoplâncton, fito indivíduo.
   Célula: Acompanhar (a ficha de sempre), Genética e Inserir célula.
   Fitoplâncton: Indivíduo (observar um fito, inserir com genes escolhidos,
   vida projetada × vivida) e Colônia (o painel de colônia de antes).
   Este arquivo carrega depois do app.js e usa as funções dele. */

const PHYTO_GENES = [['Estoque', 'energia que fica com ele'], ['Membrana', 'vai para a membrana da colônia'], ['Coesão', 'deixa as ligações mais fortes'], ['Longevidade', 'quanto da vida máxima ele vive']];
const PHYTO_CAUSES = ['Idade', 'Comido por célula', 'Fome (estoque abaixo de zero)'];
const PHYTO_SIZES = ['Fito isolado', 'Colônia de 2 a 9', 'Colônia de 10 a 29', 'Colônia de 30 ou mais'];
const SUN_LIFE = 1.5; // SUNLIT_PHYTOPLANKTON_LIFESPAN_MULTIPLIER do motor

/* isFito, isFitoInd e sendPhytoPanel ficam no app.js (o desenho usa antes deste arquivo carregar). */

/* ---------------- Indivíduos para inserir ---------------- */
function insGroups() {
  const opts = CATALOG.options.filter(o => o.compatible && o.species);
  const nodes = (GEN?.lineages || []).filter(n => n.alive > 0).sort((a, b) => b.alive - a.alive).slice(0, 6);
  const media = (key, e, n) => n ? [{ key, species: e, name: `Média dos ${ESP[e].muitos}`, description: `${fmt(n)} vivos · cada bit pela maioria`, color: null }] : [];
  const medio = [...media('avg:veg', 1, F?.vegetarians), ...media('avg:can', 2, F?.cannibals)]
    .concat(nodes.map(n => ({ key: 'avg:node:' + n.id, species: n.species, name: `Média do nó #${n.code}`, description: `${fmt(n.alive)} vivas · ${fmt(n.alive / Math.max(1, GEN.population) * 100, 0)}% da população`, color: n.color })));
  return [
    ['emb', 'As duas espécies', 'Baseline vegetal e Baseline carnívoro', opts.filter(o => !o.saved)],
    ['salvos', 'Indivíduos salvos', 'os que você salvou no banco', opts.filter(o => o.saved)],
    ['medio', 'Indivíduo médio da genética atual', 'calculado na hora, das células vivas', medio],
  ];
}
function insName(key = S.insKey) {
  if (!key) return '—';
  for (const [, , , list] of insGroups()) { const o = list.find(x => x.key === key); if (o) return o.name; }
  return key.startsWith('avg:') ? 'Indivíduo médio' : neuralOption(key).name;
}
const insEspecie = (key = S.insKey) => insGroups().flatMap(g => g[3]).find(o => o.key === key)?.species;
function insRow(o) {
  const on = S.insKey === o.key, avg = o.key.startsWith('avg:');
  return `<div class="choice ${on ? 'on' : ''}" style="padding:0;align-items:stretch">
    <button class="choice" style="border:0;background:none;flex:1;min-width:0" data-act="insPick" data-v="${esc(o.key)}"><span class="rd"></span>${o.color ? `<span class="sw-c" style="background:${esc(o.color)};margin-top:1px"></span>` : ''}<span style="min-width:0"><b>${o.species ? espSelo(o.species) + ' ' : ''}${esc(o.name)}</b><small>${esc(o.description)}</small></span></button>
    ${avg ? '' : `<button class="btn icon ghost" style="height:auto;width:34px;border-radius:0 8px 8px 0" data-act="viewInd" data-v="${esc(o.key)}" title="Ver o indivíduo">${ic('eye')}</button>`}</div>`;
}
function insertCellView() {
  S.insOpen = S.insOpen || { emb: true };
  const groups = insGroups();
  const dd = ([g, t, s, list]) => {
    const open = !!S.insOpen[g], has = list.some(o => o.key === S.insKey);
    return `<div class="gsec ${open ? 'open' : ''}"><button class="gh" data-act="insGrp" data-v="${g}"><span class="chev">${ic('chev')}</span><span style="flex:1;min-width:0"><b>${t}</b><small>${has ? 'escolhido: ' + esc(insName()) : `${list.length} · ${s}`}</small></span>${has ? '<span class="dirtydot" style="background:var(--ac)"></span>' : ''}</button>
      ${open ? `<div class="gb" style="gap:6px">${list.length ? list.map(insRow).join('') : `<div class="hint">${g === 'salvos' ? 'Abra uma célula em Acompanhar e clique em Salvar para ela aparecer aqui. Os salvos de antes das espécies continuam no banco, mas não entram mais nesta lista.' : 'Nada aqui.'}</div>`}
        ${g === 'medio' ? `<div class="hint">O genoma médio é montado bit a bit pela maioria (o bit fica ligado se mais da metade tem ele ligado), na hora do clique.${GEN ? '' : ' Carregando os nós da árvore…'}</div>` : ''}</div>` : ''}</div>`;
  };
  const ok = !!S.insKey, cel = S.insert && S.insertKind !== 'fito';
  return `<div class="sec-b" style="padding-top:12px">
    <div class="hint">Escolha quem entra no mapa: uma cópia exata por clique na arena. Não mexe na população inicial.</div>
    ${groups.map(dd).join('')}
    <div class="insbox ${ok ? '' : 'empty2'}">${ok ? `<span style="flex:1;min-width:0"><span class="lbl">Vai inserir</span><br><b>${esc(insName())}</b></span>` : '<span class="muted">Abra um grupo e escolha um indivíduo.</span>'}</div>
    <button class="btn ${cel ? 'pri' : ''} block" data-act="insertCel" ${ok ? '' : 'disabled'}>${ic(cel ? 'x' : 'plus')}${cel ? `Sair do modo de inserção · ${fmt(S.insertCount || 0)} inserida${S.insertCount === 1 ? '' : 's'}` : 'Inserir no mapa'}</button>
    <div class="hint">O modo fica ligado até você sair: Esc, clique direito ou este botão.</div>
  </div>`;
}

/* ---------------- Fitoplâncton ---------------- */
function phytoCalc(genes, light) {
  const E = S.env || {}, g = genes.map(b => (b + 0.5) / 9), tot = g[0] + g[1] + g[2];
  const fr = [g[0] / tot, g[1] / tot, g[2] / tot];
  const grows = light > 0 && light >= (E.sun_threshold ?? 0);
  const gerada = grows ? (E.phyto_gen ?? 0) * light : 0;
  const own = fr[0] * gerada - (E.phyto_metab ?? 0);
  const life = Math.ceil((E.lifetime ?? 0) * (1 + (SUN_LIFE - 1) * light)) * (0.4 + 0.6 * genes[3] / 8);
  const half = (E.phyto_limit ?? 0) / 4; // nasce, em média, com 1/4 do limite
  const div = own > 0 ? Math.round(((E.phyto_limit ?? 0) - half) / own) : null;
  return { fr, gerada, own, life, div, grows };
}
const sunFull = () => { const E = S.env || {}; return clamp((E.sun_basal ?? 0) + (1 - (E.sun_basal ?? 0)) * (E.sun_intensity ?? 0), 0, 1); };
const genesBar = genes => `<div class="gbits">${PHYTO_GENES.map(([g], i) => `<div class="gl"><span>${g}</span><span class="bitrow">${Array.from({ length: 8 }, (_, j) => `<i class="${j < genes[i] ? 'b' : ''}"></i>`).join('')}</span><span class="mono muted">${genes[i]}/8</span></div>`).join('')}</div>`;
const PHYTO_COLS = ['var(--ok)', 'var(--ac)', 'var(--wa)'];

function phytoLifeTable() {
  const L = F?.phyto_life || [];
  if (L.length < 12) return '<div class="hint">Os dados aparecem com o painel aberto.</div>';
  const cell = (c, b) => L[c * 4 + b] || [0, 0, 0];
  const sum = rows => rows.reduce((a, r) => [a[0] + r[0], a[1] + r[1], a[2] + r[2]], [0, 0, 0]);
  const total = sum(L);
  if (!total[0]) return '<div class="hint">Nenhum fito acompanhado morreu ainda. Conta só quem nasceu depois que o programa abriu (ou que a run foi carregada).</div>';
  const line = (name, r, hl) => `<tr class="${hl ? 'diff' : ''}"><td>${name}</td><td class="n">${fmt(r[0])}</td><td class="n">${r[0] ? fmt(r[1] / r[0]) : '—'}</td><td class="n">${r[0] ? fmt(r[2] / r[0]) : '—'}</td><td class="n">${r[1] ? fmt(r[2] / r[1] * 100, 0) + '%' : '—'}</td></tr>`;
  const bySize = [0, 1, 2, 3].map(b => sum([0, 1, 2].map(c => cell(c, b))));
  const best = bySize.reduce((bi, r, i) => (r[0] && r[2] / r[1] > (bySize[bi][0] ? bySize[bi][2] / bySize[bi][1] : -1) ? i : bi), 0);
  const byCause = [0, 1, 2].map(c => sum([0, 1, 2, 3].map(b => cell(c, b))));
  const head = '<tr><th>Grupo</th><th style="text-align:right">mortos</th><th style="text-align:right">projetado</th><th style="text-align:right">vivido</th><th style="text-align:right">viveu</th></tr>';
  return `<table class="vt">${head}${bySize.map((r, i) => line(PHYTO_SIZES[i], r, i === best && r[0] > 0)).join('')}${line('<b>Todos</b>', total)}</table>
    <table class="vt" style="margin-top:8px">${head.replace('Grupo', 'Causa da morte')}${byCause.map((r, i) => line(PHYTO_CAUSES[i], r)).join('')}</table>
    <div class="hint">Projetado e vivido em ticks reais, média por fito. “Viveu” = vivido ÷ projetado. O tamanho é o da colônia na hora da morte; a linha destacada é a que chega mais perto da vida projetada.</div>`;
}
function phytoBody() {
  const p = F?.phyto;
  const insertBtn = `<button class="btn block ${S.insert && S.insertKind === 'fito' ? 'pri' : ''}" data-act="${S.insert && S.insertKind === 'fito' ? 'insertStop' : 'phytoModal'}">${ic(S.insert && S.insertKind === 'fito' ? 'x' : 'plus')}${S.insert && S.insertKind === 'fito' ? `Sair do modo de inserção · ${fmt(S.insertCount || 0)} inserido${S.insertCount === 1 ? '' : 's'}` : 'Inserir fitoplâncton…'}</button>`;
  const stats = `<div class="lbl" style="margin-top:6px">Projetado × vivido · fitos mortos desde a abertura</div>${phytoLifeTable()}`;
  if (!p) return `${insertBtn}<div class="empty">Clique num fito na arena para observar.</div>${stats}`;
  const proj = p.projected_life || p.projected_here, age = p.lived ?? p.age_ticks;
  const own = p.own_energy, toDiv = own > 0 ? Math.max(0, Math.round((p.stock_limit - p.stock) / own)) : null;
  return `${insertBtn}
    <div class="cellhead" style="padding:8px 0;border:0"><div class="who"><span class="cdot" style="background:${p.red ? 'var(--dg)' : 'var(--ok)'}"></span><div class="meta"><b>Fito #${p.id}${p.red ? ' · vermelho' : ''}</b><small>${p.colony_size > 1 ? `colônia #${p.colony} · ${fmt(p.colony_size)} fitos` : 'isolado'} · luz ${fmt(p.light, 2)}</small></div></div>
      ${p.colony_size > 1 ? `<button class="btn sm" data-act="colOpen" data-v="${p.colony}" title="Abrir a colônia">Colônia</button>` : ''}</div>
    <div class="field"><div class="field-top"><label>${p.lived != null ? 'Vivido' : 'Idade'} / vida projetada</label><span class="mono" style="margin-left:auto">${fmt(age)} / ${fmt(proj)}</span></div><div class="bar"><i style="width:${clamp(age / Math.max(1, proj) * 100, 0, 100)}%"></i></div></div>
    <div class="readouts">
      ${ro('Energia própria agora', `${fmt(own, 3)}/tick`)}${ro('Estoque', `${fmt(p.stock, 1)} / ${fmt(p.stock_limit)}`)}
      ${ro('Divide em', toDiv != null ? `~${fmt(toDiv)} ticks` : 'não divide nesta luz', 'wide')}
    </div>
    <div class="lbl">Genoma</div>${genesBar(p.genes)}
    <div class="split" style="margin-top:4px">${p.fractions.map((x, i) => `<i style="flex:${x};background:${PHYTO_COLS[i]}"></i>`).join('')}</div>
    <div class="legend">${p.fractions.map((x, i) => `<span><i style="background:${PHYTO_COLS[i]}"></i>${PHYTO_GENES[i][0]} ${fmt(x * 100, 0)}%</span>`).join('')}</div>
    <div class="lbl">Projeção de vida</div>
    <table class="vt"><tr><td>Projetada ao nascer (luz de onde nasceu)</td><td class="n">${p.projected_life ? fmt(p.projected_life) : '—'}</td></tr>
      <tr><td>Se ficasse onde está agora</td><td class="n">${fmt(p.projected_here)}</td></tr>
      <tr><td>Já viveu</td><td class="n">${p.lived != null ? fmt(p.lived) : 'veio de um save'}</td></tr></table>
    <div class="hint">A projeção usa o gene de longevidade e a luz; a colônia, a corrente e as células mudam o resto. A tabela abaixo mostra o quanto.</div>
    ${stats}`;
}
function tabFitoplancton() {
  const cur = S.fitoView === 'col' ? 'col' : 'ind';
  const top = `<div class="subnav"><div class="seg">${[['ind', 'Indivíduo'], ['col', 'Colônia']].map(([id, l]) => `<button class="${id === cur ? 'on' : ''}" data-act="fitoView" data-v="${id}">${l}</button>`).join('')}</div></div>`;
  if (S.fitoView === 'col') return tabColonia().replace('<div class="side-body">', top + '<div class="side-body">');
  return head('Fitoplâncton', `${fmt(F?.food_count)} fitos`) + top + `<div class="side-body"><div class="sec-b" id="fitoBody" style="padding-top:12px">${phytoBody()}</div></div>`;
}

/* Modal de inserir fito. Os números se refazem sem redesenhar os controles. */
function phytoModal() {
  const m = S.fm;
  return `<div class="modal big" data-stop="1"><div class="modal-b">
    <h3>Inserir fitoplâncton</h3><p>Monte o código genético do fito. Os números são o esperado para ele sozinho, parado nessa luz; a colônia, a corrente e as células mudam isso depois.</p>
    <div class="row" style="gap:6px;margin-bottom:10px;flex-wrap:wrap">${F?.phyto ? '<button class="btn sm" data-act="fmPreset" data-v="obs">Copiar o fito observado</button>' : ''}<button class="btn sm" data-act="fmPreset" data-v="rand">Aleatório</button><button class="btn sm" data-act="fmPreset" data-v="stock">Só estoque</button><button class="btn sm" data-act="fmPreset" data-v="mid">Meio a meio</button></div>
    <div class="mgrid">
      ${PHYTO_GENES.map(([g, s], i) => `<div class="field"><div class="field-top"><label>${g}</label><span class="unit">${s}</span><span class="mono" style="margin-left:auto" id="fmv${i}">${m.genes[i]} de 8 bits</span></div><input type="range" min="0" max="8" step="1" value="${m.genes[i]}" data-g="fmGene" data-i="${i}"></div>`).join('')}
      <div class="field"><div class="field-top"><label>Luz onde vai nascer</label><span class="unit">o sol pleno agora é ${fmt(sunFull(), 2)}</span><span class="mono" style="margin-left:auto" id="fmvL">${fmt(m.light, 2)}</span></div><input type="range" min="0" max="1" step="0.01" value="${m.light}" data-g="fmLight"></div>
      <div id="fmOut">${phytoOut()}</div>
    </div></div>
    <div class="modal-f"><button class="btn ghost" data-act="closeLayer">Cancelar</button><button class="btn pri" data-act="fmGo">${ic('plus')}Inserir no mapa</button></div></div>`;
}
function phytoOut() {
  const m = S.fm, f = phytoCalc(m.genes, m.light), E = S.env || {};
  return `<div class="lbl">Para onde vai a energia gerada</div>
    <div class="split">${f.fr.map((x, i) => `<i style="flex:${x};background:${PHYTO_COLS[i]}"></i>`).join('')}</div>
    <div class="legend">${f.fr.map((x, i) => `<span><i style="background:${PHYTO_COLS[i]}"></i>${PHYTO_GENES[i][0]} ${fmt(x * 100, 0)}%</span>`).join('')}</div>
    <div class="readouts" style="margin-top:8px">
      ${ro('Energia própria esperada', `${fmt(f.own, 3)}/tick`)}${ro('Gerada no total', `${fmt(f.gerada, 3)}/tick`)}
      ${ro('Vida projetada', `${fmt(f.life)} ticks`)}${ro('Primeira divisão', f.div ? `~${fmt(f.div)} ticks` : 'não divide')}
    </div>
    ${!f.grows ? `<div class="hint" style="color:var(--wa)">Luz abaixo do mínimo para crescer (${fmt(E.sun_threshold ?? 0, 2)}): não gera energia nem divide aqui.</div>` : f.own <= 0 ? '<div class="hint" style="color:var(--dg)">Gasta mais do que guarda: vive do estoque inicial e não divide.</div>' : ''}
    <div class="hint">Nasce com colônia própria. Ao inserir, ele vira o fito observado.</div>`;
}

/* ---------------- Ações ---------------- */
Object.assign(ACT, {
  seresOpen(k) {
    S.sub = S.sub || {}; S.sub.seres = k; S.mapTool = 'none'; S.insert = false;
    if (k === 'cel') { S.cellsView = 'ind'; ensureObservedCell(); }
    if (k === 'fito') S.fitoView = 'ind';
    sendColonyPanel(); sendPhytoPanel(F?.phyto ? null : [cam.cx, cam.cy]); renderPanel(); renderStage(); renderStatus();
  },
  fitoView(v) {
    S.fitoView = v; if (S.insert && S.insertKind === 'fito' && v === 'col') S.insert = false;
    if (v === 'col') S.colPick = S.colonySel == null;
    sendColonyPanel(); if (v === 'ind') sendPhytoPanel(F?.phyto ? null : [cam.cx, cam.cy]);
    renderPanel(); renderStage(); renderStatus();
  },
  celView(v) {
    S.cellsView = v; if (S.insert && v !== 'ins') { S.insert = false; renderStatus(); }
    if (v === 'ins') { S.insOpen = {}; pollGenetics(true); }
    if (v === 'gen') pollGenetics(true);
    renderPanel(); renderStage();
  },
  insGrp(g) { S.insOpen = S.insOpen || {}; S.insOpen[g] = !S.insOpen[g]; if (g === 'medio') pollGenetics(true); renderPanel(); },
  insPick(k) { S.insKey = k; renderPanel(); renderStage(); },
  insertCel() { if (!S.insKey) return; if (S.insert && S.insertKind !== 'fito') { S.insert = false; } else { S.insert = true; S.insertKind = 'cel'; S.mapTool = 'none'; S.insertCount = 0; } renderPanel(); renderStage(); renderStatus(); },
  insertStop() { S.insert = false; renderPanel(); renderStage(); renderStatus(); },
  phytoModal() { const p = F?.phyto; S.fm = S.fm || { genes: p ? [...p.genes] : [4, 4, 4, 4], light: p ? +p.light.toFixed(2) : +sunFull().toFixed(2) }; S.modal = 'phytoIns'; S.drawer = null; renderLayer(); },
  fmPreset(v) {
    const p = F?.phyto;
    S.fm.genes = v === 'obs' && p ? [...p.genes] : v === 'stock' ? [8, 0, 0, S.fm.genes[3]] : v === 'mid' ? [4, 4, 4, 4] : S.fm.genes.map(() => Math.floor(Math.random() * 9));
    renderLayer();
  },
  fmGo() { S.modal = null; renderLayer(); S.insert = true; S.insertKind = 'fito'; S.insertGenes = [...S.fm.genes]; S.mapTool = 'none'; S.insertCount = 0; say('Clique na arena para inserir o fito · Esc ou clique direito para sair'); renderPanel(); renderStage(); renderStatus(); },
});

/* Sliders do modal: só atualizam os números. */
document.addEventListener('input', e => {
  const t = e.target;
  if (t.dataset.g === 'fmGene') { const i = +t.dataset.i; S.fm.genes[i] = +t.value; const v = document.getElementById('fmv' + i); if (v) v.textContent = `${t.value} de 8 bits`; }
  else if (t.dataset.g === 'fmLight') { S.fm.light = +t.value; const v = document.getElementById('fmvL'); if (v) v.textContent = fmt(+t.value, 2); }
  else return;
  const o = document.getElementById('fmOut'); if (o) o.innerHTML = phytoOut();
});

/* Ficha do fito ao vivo (4 vezes por segundo). */
function updatePhytoLive() {
  if (!isFitoInd() || S.collapsed) return;
  const now = performance.now(); if (updatePhytoLive.t && now - updatePhytoLive.t < 250) return; updatePhytoLive.t = now;
  const b = document.getElementById('fitoBody'); if (b) b.innerHTML = phytoBody();
}
