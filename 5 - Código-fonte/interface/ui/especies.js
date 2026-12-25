/* V14.0.0: as duas espécies (vegetal e carnívoro). O que o Sandbox e a Placa
   de Petri têm em comum: a população inicial, a borda e o selo da espécie e os
   cartões da Demografia. Nas chaves, que ficam nos arquivos salvos, os nomes
   continuam os da V14.0.0: vegetariano e canibal. */
const ESP_VEG = '#2fdc7f', ESP_CAN = '#ff5a5f';
/* Ponto de partida em que as duas conviveram nas baterias da V14.0.0: fito
   farto (sol cheio, colônias pequenas) e divisão mais cara. São as de fábrica (`abertura.json`). Com as de
   antes da V14.1.0 o fito é pouco e sobram vegetais de menos para um carnívoro. */
const ESPECIES = {
  residente: 'vegetariano', invasora: 'canibal', fracao: 0.1,
  // O mapa do Sandbox é 23 vezes maior que a placa de 2.000: os carnívoros
  // esperam mais presas para não se perderem no vazio.
  sandbox: { celulas: 400, espera: 1000 }, placa: { celulas: 400, espera: 400 },
  env: {
    min_repro: 600, limit: 5000, dc_division: 0.05, mental: 0.0025, prey_value: 1,
    cannibal_repro: 1500, cannibal_upkeep: 0.15,
    emission: 0.12, lifetime: 600, phyto_gen: 0.552, phyto_limit: 92,
    membrane_knee: 300, membrane_max: 40, membrane_min_colony: 8, membrane_tension: 0.03,
    sun_intensity: 1, sun_basal: 0.01, sun_threshold: 0,
  },
};
/* Nome, cor e resumo de cada espécie (índice = número que vem do motor). */
const ESP = [
  { nome: 'Sem espécie', cor: '#8e969f', texto: 'célula de antes das espécies' },
  { nome: 'Vegetal', um: 'vegetal', muitos: 'vegetais', cor: ESP_VEG, texto: 'come fito · não tem o motor Fagocitar' },
  { nome: 'Carnívoro', um: 'carnívoro', muitos: 'carnívoros', cor: ESP_CAN, texto: 'come células, não come fito · não tem o motor Queimar membrana' },
];
const espContagem = (n, e) => `${fmt(n)} ${ESP[e][n === 1 ? 'um' : 'muitos']}`;
const espSelo = e => ESP[e] ? `<span class="esp-selo" style="background:${ESP[e].cor}">${ESP[e].nome}</span>` : '';
/* Faixa larga do topo da ficha: de que espécie é esta célula. */
const espFaixa = e => ESP[e] ? `<div class="esp-faixa" style="background:${ESP[e].cor}"><b>${ESP[e].nome}</b><span>${ESP[e].texto}</span></div>` : '';

/* Quantas vivas de cada espécie, no canto da arena (Sandbox e Placa). */
function espConta(veg, can) {
  const el = $('#espConta'); if (!el) return;
  const h = veg || can ? [veg, can].map((n, k) => `<span style="--esp:${ESP[k + 1].cor}"><i></i><b class="mono">${fmt(n)}</b>${ESP[k + 1][n === 1 ? 'um' : 'muitos']}</span>`).join('') : '';
  if (espConta.ultimo !== h) { espConta.ultimo = h; el.innerHTML = h; }
}

/* ---------------- População inicial ----------------
   Só existem duas fundadoras, e a tela pergunta quantas de cada. O motor
   continua recebendo residente, invasora, total e parte da invasora, que é
   como as baterias e as runs salvas guardam. Vale igual no Sandbox ('s') e na
   Placa ('p'). */
const popDe = m => m === 'p'
  ? { neural: PETRI.neural, invasora: PETRI.invasora, invasora_fracao: PETRI.invasoraFracao / 100, cells: PETRI.celulas }
  : S.init;
/* [vegetais, carnívoros], ou null se as fundadoras são de antes das espécies. */
function popQuantos(i) {
  const veg = ESPECIES.residente, can = ESPECIES.invasora, n = i.cells;
  if (!i.invasora) return i.neural === veg ? [n, 0] : i.neural === can ? [0, n] : null;
  if (![veg, can].includes(i.neural) || ![veg, can].includes(i.invasora) || i.neural === i.invasora) return null;
  const k = clamp(Math.round(n * i.invasora_fracao), 1, Math.max(1, n - 1));
  return i.neural === veg ? [n - k, k] : [k, n - k];
}
function popTexto(i) {
  const q = popQuantos(i);
  if (q) return q.map((n, k) => n ? espContagem(n, k + 1) : '').filter(Boolean).join(' e ');
  return `${fmt(i.cells)} células · ${neuralOption(i.neural).name}${i.invasora ? ' e ' + neuralOption(i.invasora).name : ''}`;
}
function popGravar(m, veg, can) {
  if (veg + can < 1) veg = 1;
  const total = veg + can, novo = { neural: veg ? ESPECIES.residente : ESPECIES.invasora, invasora: veg && can ? ESPECIES.invasora : '', cells: total };
  const parte = veg && can ? can / total : ESPECIES.fracao;
  if (m === 'p') Object.assign(PETRI, { neural: novo.neural, invasora: novo.invasora, celulas: total, invasoraFracao: +(parte * 100).toFixed(4) });
  else Object.assign(S.init, novo, { invasora_fracao: parte });
}
const POP_MAX = { s: 3000, p: 1000 };
function popBlock(m) {
  const q = popQuantos(popDe(m)), regras = m === 'p' ? PETRI.base : S.env;
  const linha = (e, n) => `<div class="esp-linha" style="--esp:${ESP[e].cor}"><i></i><span class="nome"><b>Baseline ${ESP[e].um}</b><small>${ESP[e].texto}</small></span>
      <button class="btn icon ghost" data-act="viewInd" data-v="${e === 1 ? ESPECIES.residente : ESPECIES.invasora}" title="Ver o cérebro e o genoma">${ic('eye')}</button>
      <input class="num" type="number" min="0" max="${POP_MAX[m]}" step="1" data-esp="${m}${e}" value="${n}" aria-label="Quantas do Baseline ${ESP[e].um}"></div>`;
  const espera = ESPECIES[m === 'p' ? 'placa' : 'sandbox'].espera;
  const faltam = regras && Object.entries({ ...ESPECIES.env, cannibal_after: espera }).some(([k, v]) => Math.abs((regras[k] ?? v) - v) > Math.abs(v) * 1e-4);
  return `<div class="esp-pop"><div class="field-top"><label>População inicial</label></div>
    ${q ? linha(1, q[0]) + linha(2, q[1]) + (q[1] && !q[0] ? '<div class="hint" style="color:var(--wa)">Sem vegetais, os carnívoros não têm o que comer.</div>' : '')
      + (q[0] && q[1] && regras?.cannibal_after > 0 ? `<div class="hint">Os carnívoros entram quando houver ${fmt(regras.cannibal_after)} vegetais nascidos aqui.</div>` : '')
    : `<div class="hint">Feita antes das duas espécies: ${esc(popTexto(popDe(m)))}.</div><button class="btn block" data-act="popEspecies" data-v="${m}">Trocar por vegetais e carnívoros</button>`}
    ${q && faltam ? `<div class="hint">As regras de agora são diferentes das que sustentaram as duas espécies nos testes.</div><button class="btn block" data-act="popRegras" data-v="${m}">Usar as regras das duas espécies</button>` : ''}</div>`;
}
Object.assign(ACT, {
  popEspecies(m) { const n = ESPECIES[m === 'p' ? 'placa' : 'sandbox'].celulas, can = Math.round(n * ESPECIES.fracao); popGravar(m, n - can, can); renderAll(); },
  popRegras(m) {
    if (m === 'p') {
      // Placa de 2.000 com fito antes das células: em placas de 1.000 os
      // carnívoros são poucos e somem em parte das seeds.
      Object.assign(PETRI, { fitos: 160, lado: 2000, aquecer: 400 });
      for (const env of [PETRI.base, ...Object.values(PETRI.overrides)]) Object.assign(env, ESPECIES.env, { cannibal_after: ESPECIES.placa.espera });
      petriLoadSel(); say('Regras das duas espécies em todas as placas: clique em Salvar para rodar');
    } else { Object.assign(S.env, ESPECIES.env, { cannibal_after: ESPECIES.sandbox.espera }); say('Regras das duas espécies prontas: clique em Reiniciar com estas condições'); }
    renderAll();
  },
});
document.addEventListener('input', e => {
  const t = e.target, d = t?.dataset?.esp; if (!d) return;
  const m = d[0], n = parseInt(t.value, 10); if (isNaN(n)) return;
  const q = popQuantos(popDe(m)) || [0, 0]; q[+d[1] - 1] = clamp(n, 0, POP_MAX[m]);
  popGravar(m, q[0], q[1]);
  renderTop(); renderRail();
});
document.addEventListener('change', e => { if (e.target?.dataset?.esp) renderPanel(); });

/* Borda da espécie, sempre para dentro da célula. É só desenho: as células não veem. */
function especieBorda(ctx, especie, x, y, r) {
  if (!especie) return;
  const g = Math.min(r * 0.6, Math.max(1.6, r * 0.24));
  ctx.strokeStyle = ESP[especie].cor; ctx.lineWidth = g;
  ctx.beginPath(); ctx.arc(x, y, r - g / 2, 0, 6.283); ctx.stroke();
}
const temEspecies = r => !!r?.vegetarianos && !!r?.canibais && [r.vegetarianos, r.canibais].some(e => e.vivas > 0 || e.contas.births > 0);
/* Média das duas espécies entre várias placas. */
function especiesMedias(rs) {
  rs = rs.filter(r => r?.vegetarianos && r?.canibais);
  if (rs.length <= 1) return rs[0];
  const media = f => rs.reduce((s, r) => s + (f(r) || 0), 0) / rs.length;
  const uma = k => {
    // Energia e PC são por célula: placa sem a espécie não puxa a média.
    const vivas = media(r => r[k].vivas), porCelula = c => vivas > 0 ? media(r => r[k][c] * r[k].vivas) / vivas : 0;
    return { vivas, energia: porCelula('energia'), sentem_pc: porCelula('sentem_pc'), emitem_pc: porCelula('emitem_pc'),
      contas: Object.fromEntries(Object.keys(rs[0][k].contas).map(c => [c, media(r => r[k].contas[c])])) };
  };
  return { vegetarianos: uma('vegetarianos'), canibais: uma('canibais') };
}
/* Cartões no formato de medidas.js: { t, r, b, l }. `serie` = [{ tick, r: retrato }]. */
function especiesCards(serie, h) {
  serie = serie.filter(x => x.r?.vegetarianos && x.r?.canibais);
  if (serie.length < 2 || !serie.some(x => temEspecies(x.r))) return [];
  const ticks = serie.map(x => x.tick), ini = serie[0].r, fim = serie[serie.length - 1].r;
  const col = f => serie.map(x => f(x.r) || 0);
  const taxa = (k, c) => serie.slice(1).map((x, i) => Math.max(0, x.r[k].contas[c] - serie[i].r[k].contas[c]) / Math.max(1, x.tick - serie[i].tick) * 1000);
  const mortes = (nome, k) => ({
    t: `De que morrem os ${nome}`, r: 'mortes / 1k ticks',
    b: () => lineChart(ticks.slice(1), [{ d: taxa(k, 'eaten'), c: ESP_CAN }, { d: taxa(k, 'starved'), c: '#e3a14a' }, { d: taxa(k, 'aged'), c: '#9aa5ff' }], { h }),
    l: [[ESP_CAN, 'comidos'], ['#e3a14a', 'fome'], ['#9aa5ff', 'idade']],
  });
  const linha = (nome, f) => `<tr><td>${nome}</td>${medTd(f('vegetarianos'))}${medTd(f('canibais'))}</tr>`;
  const naJanela = c => k => fmt(Math.max(0, fim[k].contas[c] - ini[k].contas[c]));
  const agora = (c, x = 1, dig = 0, u = '') => k => fim[k].vivas > 0 ? fmt(fim[k][c] * x, dig) + u : '—';
  return [
    { t: 'Vegetais e carnívoros', r: `${fmt(fim.vegetarianos.vivas)} · ${fmt(fim.canibais.vivas)}`,
      b: () => lineChart(ticks, [{ d: col(r => r.vegetarianos.vivas), c: ESP_VEG }, { d: col(r => r.canibais.vivas), c: ESP_CAN }], { h }), l: [[ESP_VEG, 'vegetais'], [ESP_CAN, 'carnívoros']] },
    { t: 'As duas espécies', r: 'na janela', b: () => medTabela(['', 'vegetais', 'carnívoros'], [
      linha('energia média agora', agora('energia')), linha('nascimentos', naJanela('births')),
      linha('energia de fito', naJanela('phyto_energy')), linha('energia de biomassa', naJanela('biomass_energy')), linha('energia de presas', naJanela('prey_energy')),
      linha('sentem o PC', agora('sentem_pc', 100, 0, '%')), linha('emitem PC agora', agora('emitem_pc', 100, 0, '%'))].join('')) +
      '<div class="hint">PC é o feromônio do carnívoro. Todo carnívoro emite; vegetal que emite é imitador, e foi a evolução que inventou.</div>' },
    mortes('vegetais', 'vegetarianos'), mortes('carnívoros', 'canibais'),
    { t: 'O feromônio do carnívoro nos vegetais', r: `${fmt(fim.vegetarianos.sentem_pc * 100)}% sentem · ${fmt(fim.vegetarianos.emitem_pc * 100)}% imitam`,
      b: () => lineChart(ticks, [{ d: col(r => r.vegetarianos.sentem_pc * 100), c: ESP_VEG }, { d: col(r => r.vegetarianos.emitem_pc * 100), c: '#d68cff' }], { h }), l: [[ESP_VEG, '% que sentem o PC'], ['#d68cff', '% que emitem PC (imitadores)']] },
  ];
}
