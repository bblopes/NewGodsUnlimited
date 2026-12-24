/* V13.6.12: o que as médias escondem. Os mesmos cartões no Sandbox (Demografia)
   e na Placa de Petri: os dois recebem do motor o mesmo `retrato`. */
const MED_AZUL = 'var(--ac)', MED_ROXO = '#b48cf0', MED_VERDE = '#b8ef7a', MED_CINZA = 'var(--mu)';
/* Retrato vazio = amostra de uma versão anterior à V13.6.12 (ou mundo sem nada). */
const temRetrato = r => !!r && Array.isArray(r.sensores) && (r.faixa_nos?.[4] > 0 || r.colonias > 0);
/* Média de vários retratos (placas). As linhagens não têm média: ficam de fora. */
function retratoMedio(rs) {
  if (rs.length <= 1) return rs[0];
  const media = f => rs.reduce((s, r) => s + (f(r) || 0), 0) / rs.length, out = { linhagens: [] };
  for (const k of ['sensores', 'faixa_sensores', 'faixa_nos', 'faixa_energia']) out[k] = rs[0][k].map((_, i) => media(r => r[k]?.[i]));
  for (const k of ['colonias', 'colonias_com_membrana', 'maior_colonia', 'valor_do_fito']) out[k] = media(r => r[k]);
  return out;
}
const medTh = (l, dir) => `<th style="text-align:${dir ? 'right' : 'left'};color:var(--mu);font-weight:500">${l}</th>`;
const medTd = v => `<td class="mono" style="text-align:right">${v}</td>`;
const medTabela = (cab, linhas) => `<table style="width:100%;border-collapse:collapse;font-size:12px"><tr>${cab.map((c, i) => medTh(c, i)).join('')}</tr>${linhas}</table>`;
/* Tabela dos sensores, do mais lido ao menos lido, com o que mudou na janela. */
function medSensores(ini, fim) {
  const lidos = fim.sensores.map((v, i) => ({ i, v, d: v - (ini.sensores[i] || 0) })).filter(s => s.v >= 0.005 || s.d <= -0.005).sort((a, b) => b.v - a.v || a.i - b.i);
  if (!lidos.length) return '<div class="hint">Nenhuma célula lê sensor externo agora.</div>';
  const linhas = lidos.map(({ i, v, d }) => `<tr title="${esc(slotDesc(i))}"><td style="padding-right:8px"><span class="mono">${SLOT_NAMES[i]}</span> <span class="muted" style="font-size:11px">${esc(SLOT_DESC[i].split(/[:(]/)[0].trim())}</span><div style="height:3px;border-radius:2px;background:var(--ac);width:${Math.max(1, v * 100).toFixed(0)}%"></div></td>${medTd(fmt(v * 100) + '%')}${medTd(Math.abs(d) < 0.005 ? '=' : (d > 0 ? '+' : '−') + fmt(Math.abs(d) * 100))}</tr>`).join('');
  return medTabela(['sensor', 'células', 'na janela'], linhas) + '<div class="hint">Quantas das células vivas leem cada sensor agora, e quantos pontos isso mudou desde o começo da janela.</div>';
}
function medLinhagens(r) {
  const vivas = (r.linhagens || []).filter(l => l.vivas > 0);
  if (!vivas.length) return '';
  return medTabela(['linhagem', 'vivas', 'sensores', 'caçando', 'dividindo', 'energia'],
    vivas.map(l => `<tr><td class="mono">#${l.no}</td>${medTd(fmt(l.vivas))}${medTd(fmt(l.sensores, 1))}${medTd(fmt(l.cacando * 100) + '%')}${medTd(fmt(l.dividindo * 100) + '%')}${medTd(fmt(l.energia))}</tr>`).join('')) +
    '<div class="hint">As linhagens com mais células agora. Caçando e dividindo: parte das células com o motor ligado neste instante.</div>';
}
/* Cartões prontos: { t: título, r: valor à direita, b: corpo, l: legenda }. `serie` = [{ tick, r: retrato }].
   O lineChart de cada corpo é chamado por quem monta o cartão (o Sandbox guarda a série do gráfico na hora). */
function medidasCards(serie, h) {
  serie = serie.filter(x => temRetrato(x.r));
  if (serie.length < 2) return [];
  const ticks = serie.map(x => x.tick), ini = (serie.find(x => x.r.faixa_nos[4] > 0) || serie[0]).r, fim = serie[serie.length - 1].r;
  const col = f => serie.map(x => f(x.r) || 0);
  const faixa = (t, k, dig) => ({
    t, r: `metade entre ${fmt(fim[k][1], dig)} e ${fmt(fim[k][3], dig)}`,
    b: () => lineChart(ticks, [{ d: col(r => r[k][4]), c: MED_CINZA }, { d: col(r => r[k][2]), c: MED_AZUL }, { d: col(r => r[k][0]), c: MED_ROXO }], { h }),
    l: [[MED_CINZA, '10% de cima'], [MED_AZUL, 'célula do meio'], [MED_ROXO, '10% de baixo']],
  });
  const out = [
    { t: 'Sensores, um por um', r: `${fim.sensores.filter(v => v >= 0.5).length} lidos pela maioria`, b: () => medSensores(ini, fim) },
    faixa('Sensores entre as células', 'faixa_sensores', 0),
    faixa('Neurônios entre as células', 'faixa_nos', 0),
    faixa('Energia entre as células', 'faixa_energia', 0),
  ];
  const lin = medLinhagens(fim);
  if (lin) out.push({ t: 'Linhagens comparadas', r: 'agora', b: () => lin });
  if (col(r => r.colonias).some(v => v > 0)) out.push({
    t: 'Colônias com membrana', r: `${fmt(fim.colonias_com_membrana)} de ${fmt(fim.colonias)}`,
    b: () => lineChart(ticks, [{ d: col(r => r.colonias), c: MED_CINZA }, { d: col(r => r.colonias_com_membrana), c: MED_VERDE }], { h }),
    l: [[MED_CINZA, 'todas as colônias'], [MED_VERDE, 'com membrana']],
  });
  if (col(r => r.valor_do_fito).some(v => v > 0)) out.push({
    t: 'Energia por fito', r: fmt(fim.valor_do_fito, 1), b: () => lineChart(ticks, [{ d: col(r => r.valor_do_fito), c: MED_VERDE }], { h }), l: [[MED_VERDE, 'o que um fito rende a quem o come, em média']],
  });
  return out;
}
/* Lucro da caça: energia ganha com presas e gasta puxando, por célula por tick. */
function medCaca(ticks, ganho, custo, h) {
  const g = ganho[ganho.length - 1] || 0, c = custo[custo.length - 1] || 0;
  return {
    t: 'Lucro da caça', r: `${g >= c ? '+' : '−'}${fmt(Math.abs(g - c), 3)} por célula por tick`,
    b: () => lineChart(ticks, [{ d: ganho, c: MED_VERDE }, { d: custo, c: 'var(--dg)' }], { h }), l: [[MED_VERDE, 'ganho com presas'], ['var(--dg)', 'gasto puxando presas']],
  };
}
