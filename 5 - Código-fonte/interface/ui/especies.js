/* V14.0.0: as duas espécies (vegetariano e canibal). O que o Sandbox e a Placa
   de Petri têm em comum: o botão que prepara tudo, o contorno do canibal na
   arena e os cartões da Demografia. */
const ESP_VEG = '#5fbf86', ESP_CAN = '#ff5a5f';
/* Ponto de partida em que as duas conviveram nas baterias da V14.0.0: fito
   farto (sol cheio, colônias pequenas) e divisão mais cara. Com as regras de
   fábrica o fito é pouco e sobram vegetarianos de menos para um canibal. */
const ESPECIES = {
  residente: 'vegetariano', invasora: 'canibal', fracao: 0.1,
  // O mapa do Sandbox é 23 vezes maior que a placa de 2.000: os canibais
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
/* Prepara o Sandbox; vale ao reiniciar, como toda condição inicial. */
function especiesNoSandbox() {
  Object.assign(S.init, { neural: ESPECIES.residente, invasora: ESPECIES.invasora, invasora_fracao: ESPECIES.fracao, cells: ESPECIES.sandbox.celulas, amadeus: false });
  Object.assign(S.env, ESPECIES.env, { cannibal_after: ESPECIES.sandbox.espera });
}
/* Prepara o conjunto da Placa: placa de 2.000 com fito antes das
   células. Em placas de 1.000 os canibais são poucos e somem em parte das seeds. */
function especiesNaPlaca() {
  Object.assign(PETRI, { neural: ESPECIES.residente, invasora: ESPECIES.invasora, invasoraFracao: ESPECIES.fracao * 100, celulas: ESPECIES.placa.celulas, fitos: 160, lado: 2000, aquecer: 400 });
  const regras = { ...ESPECIES.env, cannibal_after: ESPECIES.placa.espera };
  for (const env of [PETRI.base, ...Object.values(PETRI.overrides)]) Object.assign(env, regras);
}
const especiesBotao = (act, m) => `<button class="btn block" data-act="${act}">Preparar as duas espécies</button>
  <div class="hint">Vegetariano (come fito, nunca fagocita) e canibal (come células, tromba no fito). ${fmt(m.celulas)} células, ${fmt(ESPECIES.fracao * 100)}% canibais, que entram quando houver ${fmt(m.espera)} vegetarianos nascidos aqui. Troca também as regras de reprodução, do fito e do sol para as que sustentam as duas.</div>`;
/* Contorno do canibal. É só desenho: as células não veem. */
function especieContorno(ctx, especie, x, y, r) {
  if (especie !== 2) return;
  ctx.strokeStyle = ESP_CAN; ctx.lineWidth = Math.max(1.5, r * 0.14);
  ctx.beginPath(); ctx.arc(x, y, r + ctx.lineWidth * 0.5, 0, 6.283); ctx.stroke();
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
    { t: 'Vegetarianos e canibais', r: `${fmt(fim.vegetarianos.vivas)} · ${fmt(fim.canibais.vivas)}`,
      b: () => lineChart(ticks, [{ d: col(r => r.vegetarianos.vivas), c: ESP_VEG }, { d: col(r => r.canibais.vivas), c: ESP_CAN }], { h }), l: [[ESP_VEG, 'vegetarianos'], [ESP_CAN, 'canibais']] },
    { t: 'As duas espécies', r: 'na janela', b: () => medTabela(['', 'vegetarianos', 'canibais'], [
      linha('energia média agora', agora('energia')), linha('nascimentos', naJanela('births')),
      linha('energia de fito', naJanela('phyto_energy')), linha('energia de biomassa', naJanela('biomass_energy')), linha('energia de presas', naJanela('prey_energy')),
      linha('sentem o PC', agora('sentem_pc', 100, 0, '%')), linha('emitem PC agora', agora('emitem_pc', 100, 0, '%'))].join('')) +
      '<div class="hint">PC é o feromônio do canibal. Todo canibal emite; vegetariano que emite é imitador, e foi a evolução que inventou.</div>' },
    mortes('vegetarianos', 'vegetarianos'), mortes('canibais', 'canibais'),
    { t: 'O feromônio do canibal nos vegetarianos', r: `${fmt(fim.vegetarianos.sentem_pc * 100)}% sentem · ${fmt(fim.vegetarianos.emitem_pc * 100)}% imitam`,
      b: () => lineChart(ticks, [{ d: col(r => r.vegetarianos.sentem_pc * 100), c: ESP_VEG }, { d: col(r => r.vegetarianos.emitem_pc * 100), c: '#d68cff' }], { h }), l: [[ESP_VEG, '% que sentem o PC'], ['#d68cff', '% que emitem PC (imitadores)']] },
  ];
}
