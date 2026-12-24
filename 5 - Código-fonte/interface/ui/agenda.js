/* V13.7.0: agenda de regras. A mesma lista e o mesmo formulário no Sandbox
   (vale na hora) e na Placa de Petri (vale para todas as placas da bateria). */
const AG = { tick: '', path: 'env.dc_phago', valor: '' };
const agendaCampos = () => petriCatalog();
function agendaTexto(campo, valor) {
  const c = agendaCampos().find(x => x.path === 'env.' + campo);
  return c ? `${c.crumb[c.crumb.length - 1]} · ${c.label}: ${petriFmtV(c, c.toggle ? valor : valor * c.scale)}${c.unit && c.unit !== '%' ? ' ' + c.unit : ''}` : `${campo}: ${valor}`;
}
const agendaLinhas = itens => (itens || []).flatMap((m, i) => Object.entries(m.regras).map(([k, v]) => ({ i, k, tick: m.tick, texto: agendaTexto(k, v) })));
/* `agora`: tick da run, para marcar o que já aconteceu. */
function agendaHtml(itens, { editavel = true, agora = -1 } = {}) {
  const linhas = agendaLinhas(itens), campos = agendaCampos(), c = campos.find(x => x.path === AG.path) || campos[0];
  const lista = linhas.length ? linhas.map(l => `<div class="row" style="gap:8px"><span class="mono" style="min-width:74px">${fmt(l.tick)}</span><span style="flex:1;min-width:0;font-size:12px">${esc(l.texto)}${l.tick < agora ? ' <span class="muted">(já mudou)</span>' : ''}</span>${editavel ? `<button class="btn icon ghost" data-act="agendaDel" data-v="${l.i}:${l.k}" title="Tirar da agenda">${ic('x')}</button>` : ''}</div>`).join('') : '<div class="hint">Nenhuma mudança marcada.</div>';
  if (!editavel) return lista;
  const grupos = {}; campos.forEach(x => { (grupos[x.crumb.slice(0, -1).join(' › ')] ||= []).push(x); });
  const valor = c.toggle ? `<select class="txt" data-ag="valor" style="flex:1"><option value="1" ${AG.valor === '1' ? 'selected' : ''}>ligado</option><option value="0" ${AG.valor === '0' ? 'selected' : ''}>desligado</option></select>`
    : `<input class="txt mono" data-ag="valor" inputmode="decimal" value="${esc(AG.valor)}" placeholder="novo valor${c.unit ? ' (' + esc(c.unit) + ')' : ''}" style="flex:1;min-width:0">`;
  return `${lista}
    <div class="petri-card">
      <select class="txt" data-ag="path">${Object.entries(grupos).map(([g, xs]) => `<optgroup label="${esc(g)}">${xs.map(x => `<option value="${x.path}" ${x === c ? 'selected' : ''}>${esc(x.crumb[x.crumb.length - 1] + ' · ' + x.label)}</option>`).join('')}</optgroup>`).join('')}</select>
      <div class="row" style="gap:6px"><input class="txt mono" data-ag="tick" inputmode="numeric" value="${esc(AG.tick)}" placeholder="no tick" style="flex:1;min-width:0">${valor}<button class="btn" data-act="agendaAdd">${ic('plus')}Marcar</button></div>
    </div>`;
}
/* Junta a mudança à lista; no mesmo tick, vira uma só entrada. Devolve o erro, se houver. */
function agendaComMais(itens) {
  const c = agendaCampos().find(x => x.path === AG.path) || agendaCampos()[0], tick = parseInt(String(AG.tick).replace(/\D/g, ''), 10);
  const n = c.toggle ? (AG.valor === '0' ? 0 : 1) : parseFloat(String(AG.valor).replace(',', '.'));
  if (isNaN(tick)) return { erro: 'Diga o tick da mudança' };
  if (isNaN(n)) return { erro: 'Diga o novo valor' };
  const nova = pclone(itens || []), k = c.path.split('.')[1];
  let m = nova.find(x => x.tick === tick); if (!m) nova.push(m = { tick, regras: {} });
  m.regras[k] = c.toggle ? !!n : n / c.scale;
  return { itens: nova.sort((a, b) => a.tick - b.tick) };
}
function agendaSem(itens, v) {
  const [i, k] = v.split(':'), nova = pclone(itens || []);
  if (nova[+i]) delete nova[+i].regras[k];
  return nova.filter(m => Object.keys(m.regras).length);
}
function agendaTrocar(itens) {
  if (S.mode === 'petri') { PETRI.agenda = itens; renderAll(); return; }
  S.init.agenda = S.initApplied.agenda = itens;
  send({ type: 'agenda', itens }); renderPanel();
}
const agendaAtual = () => S.mode === 'petri' ? PETRI.agenda : S.init.agenda;
Object.assign(ACT, {
  agendaAdd() {
    const r = agendaComMais(agendaAtual()); if (r.erro) { say(r.erro, false); return; }
    if (S.mode !== 'petri' && parseInt(String(AG.tick).replace(/\D/g, ''), 10) < (F?.tick ?? 0)) { say('Esse tick já passou', false); return; }
    AG.tick = AG.valor = ''; agendaTrocar(r.itens);
  },
  agendaDel(v) { agendaTrocar(agendaSem(agendaAtual(), v)); },
});
document.addEventListener('input', e => {
  const k = e.target?.dataset?.ag; if (!k) return;
  AG[k] = e.target.value;
  if (k === 'path') { AG.valor = ''; renderPanel(); }
});
/* Marca nos gráficos do Sandbox as mudanças que acabaram de acontecer. */
function agendaEventos(antes, agora) {
  for (const l of agendaLinhas(S.init.agenda)) if (l.tick >= antes && l.tick <= agora) S.events.push({ tick: l.tick, label: 'agenda · ' + l.texto });
}
/* Escolha da fundadora invasora: as opções do banco, mais a do arquivo se ela não estiver nele. */
function invasoraOpcoes(atual, residente) {
  const ops = CATALOG.options.filter(o => o.compatible !== false && o.key !== residente);
  const fora = atual && !ops.some(o => o.key === atual) ? `<option value="${esc(atual)}" selected>${esc(atual)}</option>` : '';
  return `<option value="">nenhuma: todas iguais</option>${fora}${ops.map(o => `<option value="${esc(o.key)}" ${o.key === atual ? 'selected' : ''}>${esc(o.name)}</option>`).join('')}`;
}
