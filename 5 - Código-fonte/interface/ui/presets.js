/* V13.0.0: biblioteca de presets e campos de Biologia em grupos.
 *
 * Três níveis: o preset global (Simulação) aponta para os gerais (Células,
 * Fito e biomassa, Mundo), e cada geral aponta para os presets locais das
 * mini-seções. O motor guarda os arquivos e resolve a cadeia (biblioteca.rs);
 * aqui ficam o seletor, o modal, o "alterado" em cascata e o salvar em cascata.
 * Carregado antes de app.js: só define funções e dados. */

const FAB = 'Padrão de fábrica';
const LIB_LOCAIS = ['reproducao', 'decisoes', 'corpo', 'genoma', 'fito', 'membrana', 'biomassa', 'corrente', 'interacoes'];
const LIB_PARTES = {
  celulas: ['reproducao', 'decisoes', 'corpo', 'genoma'],
  fito_biomassa: ['fito', 'membrana', 'biomassa'],
  mundo: ['corrente', 'sol', 'interacoes', 'construcao'],
  simulacao: ['celulas', 'fito_biomassa', 'mundo'],
};
const LIB_NOME = { reproducao: 'Reprodução', decisoes: 'Decisões caras', corpo: 'Corpo: tamanho e peso', genoma: 'Genoma e mutação', fito: 'Fitoplâncton', membrana: 'Membrana da colônia', biomassa: 'Biomassa', corrente: 'Corrente', sol: 'Sol', interacoes: 'Interações', construcao: 'Construção', celulas: 'Células', fito_biomassa: 'Fito e biomassa', mundo: 'Mundo', simulacao: 'Simulação' };
const LIB_TITULO = t => ({ simulacao: 'Preset global da simulação', celulas: 'Preset geral de células', fito_biomassa: 'Preset geral de fitoplâncton e biomassa', mundo: 'Preset do mundo' }[t] || 'Preset de ' + LIB_NOME[t].toLowerCase());
/* Onde cada tipo aparece no painel: aba e card. */
const LIB_LUGAR = { reproducao: ['biologia', 'b-rep'], decisoes: ['biologia', 'b-dec'], corpo: ['biologia', 'b-corpo'], genoma: ['biologia', 'b-gen'], fito: ['biologia', 'b-fito'], membrana: ['biologia', 'b-memb'], biomassa: ['biologia', 'b-bio'], corrente: ['mundo', 'a-corr'], sol: ['mundo', 'a-sol'], interacoes: ['mundo', 'a-dens'], construcao: ['mundo', 'm-tools'], celulas: ['biologia', null], fito_biomassa: ['biologia', null], mundo: ['mundo', null], simulacao: ['sessao', null] };
const ORIGEM = { fabrica: ['fab', 'fábrica'], meu: ['meu', 'meu'], petri: ['petri', 'placa de Petri'] };

/* Espelha biblioteca::tipo_da_chave (Pressão fica de fora). */
function tipoDaChave(k) {
  if (['min_repro', 'limit', 'dc_division', 'food_energy', 'cannibal_repro'].includes(k)) return 'reproducao';
  if (['mental', 'burn_intensity', 'burn_cost', 'prey_value', 'cannibal_upkeep', 'cannibal_after'].includes(k) || k.startsWith('dc_')) return 'decisoes';
  if (k === 'mutators_on') return 'genoma';
  if (['emission', 'lifetime'].includes(k) || k.startsWith('phyto_') || k.startsWith('red_')) return 'fito';
  if (k.startsWith('move_')) return 'corpo';
  if (k.startsWith('membrane_')) return 'membrana';
  if (k.startsWith('biomass_')) return 'biomassa';
  if (k.startsWith('flow_')) return 'corrente';
  if (k.startsWith('sun_')) return 'sol';
  if (k.startsWith('ac_')) return 'interacoes';
  return null;
}

const LIB = { cur: {}, touched: {}, ready: false };
const libData = () => STORE.data?.biblioteca;
const libItems = t => libData()?.tipos?.[t] || [];
const libFind = (t, n) => libItems(t).find(i => i.nome === n);
const libGeral = t => !!LIB_PARTES[t];
const libSame = (a, b) => typeof a === 'number' && typeof b === 'number' ? Math.abs(a - b) <= 1e-6 * Math.max(1, Math.abs(a), Math.abs(b)) : a === b;

/* Marca o preset carregado de um tipo e, para geral e global, a cadeia abaixo. */
function libSetChain(t, n) {
  LIB.cur[t] = n; LIB.touched[t] = false;
  const it = libFind(t, n);
  for (const p of LIB_PARTES[t] || []) libSetChain(p, it?.partes?.[p] || FAB);
}
/* Chamado quando a lista chega do motor. Na primeira vez, a cadeia é a da abertura. */
function libOnStorage() {
  const b = libData(); if (!b) return;
  if (!LIB.ready) { LIB.ready = true; libSetChain('simulacao', b.abertura && libFind('simulacao', b.abertura) ? b.abertura : FAB); }
}
/* Valores que um preset local deixa no motor: fábrica do tipo + o preset (e a base, se houver). */
function libExpected(t, n = LIB.cur[t], depth = 0) {
  const fab = libData()?.fabrica || {}, out = {};
  if (t !== 'sol') for (const k of Object.keys(fab)) if (tipoDaChave(k) === t) out[k] = fab[k];
  const it = libFind(t, n);
  if (it?.base && depth < 6) Object.assign(out, libExpected(t, it.base, depth + 1));
  if (it) for (const [k, v] of Object.entries(it.env || {})) if (tipoDaChave(k) === t) out[k] = v;
  return out;
}
/* Por que o tipo está "alterado" (lista vazia = igual ao salvo). */
function libWhy(t) {
  const n = LIB.cur[t];
  if (!n || !STORE.data) return [];
  const it = libFind(t, n); if (!it) return ['o preset carregado não existe mais'];
  if (t === 'construcao') return LIB.touched.construcao ? ['paredes editadas'] : [];
  if (!libGeral(t)) {
    const exp = libExpected(t);
    const out = Object.keys(exp).filter(k => S.env && k in S.env && !libSame(S.env[k], exp[k])).map(k => ENV_LABELS[k] || k);
    if (t === 'sol' && LIB.touched.sol) out.push('malha de luz editada');
    return out;
  }
  const out = [];
  for (const p of LIB_PARTES[t]) {
    const salvo = it.partes?.[p] || FAB;
    if (LIB.cur[p] !== salvo) out.push(`${LIB_NOME[p]}: trocado para “${LIB.cur[p]}”`);
    else if (libWhy(p).length) out.push(`${LIB_NOME[p]} alterado`);
  }
  // V13.3.0: a população inicial padrão fica no preset global.
  if (t === 'simulacao' && S.init && popTexto(S.init) !== popTexto(popPadrao())) out.push(`População inicial: ${popTexto(S.init)}`);
  return out;
}
const libDirty = t => libWhy(t).length > 0;
function libUsedBy(t, n) {
  const out = [];
  for (const [g, partes] of Object.entries(LIB_PARTES)) if (partes.includes(t)) for (const it of libItems(g)) if ((it.partes?.[t] || FAB) === n) out.push([g, it.nome]);
  return out;
}
const libOrg = it => { const o = ORIGEM[it?.origem] || ORIGEM.meu; return `<span class="org ${o[0]}">${o[1]}</span>`; };
const libDate = it => it?.modified ? new Date(it.modified * 1000).toLocaleString('pt-BR', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' }) : 'embutido';
function libFmt(k, v) {
  if (typeof v === 'boolean') return v ? 'ligado' : 'desligado';
  if (typeof v !== 'number') return String(v);
  const a = Math.abs(v); return fmt(v, a >= 100 || Number.isInteger(v) ? 0 : a >= 1 ? 2 : a >= 0.01 ? 3 : 5);
}
function libSummary(t, it) {
  if (libGeral(t)) return LIB_PARTES[t].map(p => `${LIB_NOME[p]}: <i>${esc(it.partes?.[p] || FAB)}</i>`).join(' · ');
  if (t === 'construcao') return 'paredes do mapa';
  const env = Object.entries(it.env || {});
  if (!env.length) return 'tudo como na fábrica';
  return env.slice(0, 4).map(([k, v]) => `${esc(ENV_LABELS[k] || k)} <i>${esc(libFmt(k, v))}</i>`).join(' · ') + (env.length > 4 ? ` · +${env.length - 4}` : '');
}
function libUniq(t, n) { let x = n, i = 2; while (libFind(t, x) || x === FAB) x = `${n} (${i++})`; return x; }

/* ---------- Seletor ---------- */
/* Lista que abre sob um seletor (na seção ou numa linha de um geral). */
function libPopList(t) {
  const cur = LIB.cur[t] || FAB, ab = libData()?.abertura;
  const filt = S.libFilt || 'todos', q = (S.libQ || '').toLowerCase();
  const list = libItems(t).filter(x => (filt === 'todos' || x.origem === filt) && x.nome.toLowerCase().includes(q));
  return `<div class="pop" data-stop="1">
      <input class="txt" data-g="libQ" placeholder="Buscar preset" value="${esc(S.libQ || '')}">
      <div class="filters">${[['todos', 'Todos'], ['fabrica', 'Fábrica'], ['meu', 'Meus'], ['petri', 'Placa de Petri']].map(([f, l]) => `<button class="chip ${filt === f ? 'on' : ''}" data-act="libFilt" data-v="${f}">${l}</button>`).join('')}</div>
      <div class="plist">${list.map(x => `<div class="pitem ${x.nome === cur ? 'cur' : ''}" data-act="libPick" data-k="${t}" data-v="${esc(x.nome)}">
        <div class="body"><div class="l1"><b>${esc(x.nome)}</b>${libOrg(x)}${t === 'simulacao' && x.nome === ab ? '<span class="org open">abertura</span>' : ''}<span class="muted" style="font-size:11px;margin-left:auto">${libDate(x)}</span></div>
        <div class="sum">${libSummary(t, x)}</div></div>
        <button class="info" data-act="libInfo" data-v="${t}" data-n="${esc(x.nome)}" title="Detalhes sem carregar">detalhes ›</button></div>`).join('') || '<div class="hint" style="padding:8px">Nenhum preset com esse filtro.</div>'}</div>
      <div class="hint" style="padding:2px 4px">Clicar num preset carrega na hora. “detalhes” mostra o conteúdo sem carregar.</div>
    </div>`;
}
function libBar(t) {
  const cur = LIB.cur[t] || FAB, w = libWhy(t), open = S.libPop === t;
  const ab = libData()?.abertura;
  return `<div class="pbar">
    <button class="pick" data-act="libPop" data-v="${t}" title="Escolher outro preset">
      <span class="pkc"><span class="kd">${esc(LIB_NOME[t])} · preset${t === 'simulacao' && cur === ab ? ' · <b class="opn">abre com este</b>' : ''} <span class="alt" data-lib-alt="${t}" title="${esc(w.join('\n'))}">${w.length ? '● alterado' : ''}</span></span><span class="nm">${esc(cur)}</span></span>
      <span class="chev2">${ic('chev')}</span></button>
    <button class="btn" data-act="libSave" data-v="${t}" title="Salvar">${ic('save')}</button>
    <button class="btn icon" data-act="libInfo" data-v="${t}" data-n="${esc(cur)}" title="Ver o que tem neste preset">${ic('eye')}</button>
    ${open ? libPopList(t) : ''}
  </div>`;
}
/* Linhas "parte → preset" de um geral ou do global. */
function libComp(t) {
  const it = libFind(t, LIB.cur[t] || FAB); if (!it) return '';
  return `<div class="comp">${LIB_PARTES[t].map(p => {
    const now = LIB.cur[p] || FAB, salvo = it.partes?.[p] || FAB, troc = now !== salvo, alt = !troc && libDirty(p);
    const open = S.libPop === p;
    return `<div class="crow cpick ${troc || alt ? 'warn' : ''}">
      <span class="k">${esc(LIB_NOME[p])}</span>
      <button class="cbtn" data-act="libPop" data-v="${p}" title="Escolher o preset de ${esc(LIB_NOME[p])}"><span class="v">${esc(now)}</span>${ic('chev')}</button>
      ${troc ? `<span class="alt" title="o preset salvo aponta para ${esc(salvo)}">trocado</span>` : alt ? '<span class="alt">● alterado</span>' : '<span class="muted" style="font-size:11px" title="igual ao salvo">✓</span>'}
      <button class="btn icon sm" data-act="libGoto" data-v="${p}" title="Abrir ${esc(LIB_NOME[p])} para mexer nos valores">${ic('right')}</button>
      ${open ? libPopList(p) : ''}</div>`;
  }).join('')}${t === 'simulacao' ? `<div class="crow" style="cursor:default"><span class="k">Condições iniciais</span><span class="v">seed ${esc(it.init?.seed ?? '')} · ${it.init ? esc(popTexto(comEspecies(it.init))) : ''}</span><span class="muted" style="font-size:11px">ao reiniciar</span></div>` : ''}</div>`;
}
function libBox(t) {
  return `<div class="gbox" id="lib-${t}"><h4>${ic('layers')}${esc(LIB_TITULO(t))}</h4>${libBar(t)}${libComp(t)}</div>`;
}
/* V13.3.0: o preset global abre só pelo chip do topo, numa gaveta. */
function libGlobalDrawer() {
  return `<div class="drawer" data-stop="1"><div class="drawer-h"><div style="flex:1"><h3>Preset global da simulação</h3><p>Aponta para os presets gerais (Células, Fito e biomassa, Mundo) e guarda as condições iniciais. Escolha o preset de cada linha aqui mesmo e salve; a seta abre a seção. Pressão fica fora.</p></div><button class="btn icon ghost" data-act="closeLayer">${ic('x')}</button></div>
    <div class="drawer-b">${libData() ? `<div class="openbox">${ic('flag')}<span style="flex:1;min-width:0"><span class="lbl">O programa abre com</span><br><b>${esc(libData().abertura || FAB)}</b></span><button class="btn sm" data-act="libOpenPick">Trocar</button></div>
      ${libBar('simulacao')}${libComp('simulacao')}` : '<div class="hint">Carregando os presets…</div>'}</div></div>`;
}
/* População inicial padrão: a do preset global carregado. Preset de antes das
   espécies vale como a mistura de fábrica com a mesma quantidade de células
   (o motor faz igual na abertura, em `com_as_especies`). */
function comEspecies(init) {
  if (popQuantos(init)) return init;
  return { ...init, neural: ESPECIES.residente, invasora: ESPECIES.invasora, invasora_fracao: ESPECIES.fracao };
}
function popPadrao() {
  const it = libFind('simulacao', LIB.cur.simulacao || FAB), init = it?.init || libData()?.fabrica_init;
  return init ? comEspecies(init) : S.init;
}
/* Aparece na população inicial só quando ela está diferente do padrão. */
function popPadraoHtml() {
  const def = popPadrao();
  return popTexto(def) === popTexto(S.init) ? '' : `<div class="defbox">${ic('flag')}<span style="flex:1;min-width:0"><b class="alt" style="font-size:12.5px">● Alterado</b><br><small class="muted">O padrão é ${esc(popTexto(def))}.</small></span><button class="btn sm pri" data-act="popDefault">Definir como padrão</button></div>`;
}
/* Linha curta no topo da tela. */
function libTopChip() {
  if (!STORE.data) return '';
  const cur = LIB.cur.simulacao || FAB, ab = libData()?.abertura, w = libDirty('simulacao');
  return `<button class="topchip" data-act="libGlobal" title="Preset global: ${esc(cur)}"><span style="display:flex;flex-direction:column;line-height:1.1;min-width:0"><small>preset global${cur === ab ? ' · abertura' : ''}</small><b>${esc(cur)}</b></span><span class="alt" data-lib-alt="simulacao">${w ? '● alterado' : ''}</span></button>`;
}
function libUpdateBadges() {
  document.querySelectorAll('[data-lib-alt]').forEach(el => { const w = libWhy(el.dataset.libAlt); el.textContent = w.length ? '● alterado' : ''; el.title = w.join('\n'); });
}

/* ---------- Modal ---------- */
function libModal() {
  const m = S.libM; if (!m) return '';
  if (m.mode === 'save') return libSaveModal(m);
  if (m.mode === 'open') {
    const ab = libData()?.abertura || FAB;
    return `<div class="modal big" data-stop="1"><div class="modal-b"><h3>Com qual preset global o programa abre?</h3><p>Ao abrir, o programa carrega o preset global escolhido e toda a cadeia abaixo dele (gerais e partes).</p>
      <div class="comp">${libItems('simulacao').map(x => `<button class="crow ${ab === x.nome ? 'warn' : ''}" data-act="libSetOpen" data-v="${esc(x.nome)}"><span class="v" style="flex:none">${esc(x.nome)}</span>${libOrg(x)}${ab === x.nome ? '<span class="org open">abre com este</span>' : ''}<span class="muted" style="font-size:11px;flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(LIB_PARTES.simulacao.map(p => x.partes?.[p] || FAB).join(' · '))}</span></button>`).join('')}</div></div>
      <div class="modal-f"><button class="btn ghost" data-act="closeLayer">Fechar</button></div></div>`;
  }
  const { t, n } = m.stack[m.stack.length - 1], it = libFind(t, n);
  const crumbs = m.stack.map((s, i) => i === m.stack.length - 1 ? `<b>${esc(LIB_NOME[s.t])}: ${esc(s.n)}</b>` : `<button data-act="libCrumb" data-v="${i}">${esc(LIB_NOME[s.t])}: ${esc(s.n)}</button>›`).join(' ');
  if (!it) return `<div class="modal big" data-stop="1"><div class="modal-b"><div class="lcrumbs">${crumbs}</div><p>Este preset não existe mais.</p></div><div class="modal-f"><button class="btn" data-act="closeLayer">Fechar</button></div></div>`;
  const loaded = LIB.cur[t] === n, used = libUsedBy(t, n), fab = it.origem === 'fabrica';
  let body;
  if (libGeral(t)) {
    body = `<div class="lbl">Aponta para</div><div class="comp">${LIB_PARTES[t].map(p => { const pn = it.partes?.[p] || FAB; return `<button class="crow ${LIB.cur[p] !== pn ? 'warn' : ''}" data-act="libDrill" data-k="${p}" data-v="${esc(pn)}"><span class="k">${esc(LIB_NOME[p])}</span><span class="v">${esc(pn)}</span>${libOrg(libFind(p, pn))}${LIB.cur[p] !== pn ? `<span class="alt">agora: ${esc(LIB.cur[p] || '—')}</span>` : ''}${ic('right')}</button>`; }).join('')}
      ${t === 'simulacao' ? `<div class="crow" style="cursor:default"><span class="k">Condições iniciais</span><span class="v">seed ${esc(it.init?.seed ?? '')} · ${fmt(it.init?.cells)} células</span></div>` : ''}</div>`;
  } else if (t === 'construcao') {
    body = '<div class="hint">Guarda só as paredes do mapa.</div>';
  } else {
    const exp = libExpected(t, n);
    const rows = Object.keys(exp).sort((a, b) => (ENV_LABELS[a] || a).localeCompare(ENV_LABELS[b] || b));
    body = `<div class="lbl">Valores</div><table class="vt"><tr><th>Parâmetro</th><th style="text-align:right">neste preset</th><th style="text-align:right">agora</th></tr>
      ${rows.map(k => `<tr class="${S.env && !libSame(S.env[k], exp[k]) ? 'diff' : ''}"><td title="${k}">${esc(ENV_LABELS[k] || k)}</td><td class="n">${esc(libFmt(k, exp[k]))}</td><td class="n">${esc(libFmt(k, S.env?.[k]))}</td></tr>`).join('')}</table>
      ${it.base ? `<div class="hint">Por diferença: parte de “${esc(it.base)}”.</div>` : ''}${t === 'sol' ? '<div class="hint">Também guarda a malha de luz pintada.</div>' : ''}`;
  }
  const ab = libData()?.abertura;
  return `<div class="modal big" data-stop="1"><div class="modal-b"><div class="lcrumbs">${crumbs}</div>
    <div class="mh"><h3>${esc(n)}</h3>${libOrg(it)}${loaded ? '<span class="pill ac">carregado</span>' : ''}${t === 'simulacao' && ab === n ? '<span class="org open">abertura</span>' : ''}</div>
    <p>${esc(LIB_TITULO(t))} · ${it.modified ? 'salvo em ' + libDate(it) : 'embutido no programa'}</p>
    <div class="mgrid">${body}
      <div class="lbl">Usado em</div>${used.length ? `<div class="comp">${used.map(([g, gn]) => `<button class="crow" data-act="libDrill" data-k="${g}" data-v="${esc(gn)}"><span class="k">${esc(LIB_NOME[g])}</span><span class="v">${esc(gn)}</span>${ic('right')}</button>`).join('')}</div>` : `<div class="hint">${t === 'simulacao' ? 'É o topo: nada aponta para ele.' : 'Nenhum preset aponta para este.'}</div>`}
      ${t === 'simulacao' ? `<div class="lbl">Abertura</div><label class="openbox tog"><input type="checkbox" data-g="libOpening" ${ab === n ? 'checked' : ''}><span class="sw"></span><span><b style="font-weight:500">Abrir o programa com este preset</b><br><small class="muted">Só um preset global fica marcado. Sem marcação, abre com o padrão de fábrica.</small></span></label>` : ''}
      ${m.rename ? `<div class="field"><div class="field-top"><label>Novo nome</label></div><div class="row"><input class="txt" id="libNewName" value="${esc(n)}"><button class="btn pri" data-act="libRenameOk">Renomear</button></div></div>` : ''}
    </div></div>
    <div class="modal-f">
      ${fab ? '<span class="hint" style="margin-right:auto">De fábrica: não dá para apagar nem renomear.</span>' : m.del ? `<button class="btn danger" style="margin-right:auto" data-act="libDelOk">Confirmar: apagar${used.length ? ` (usado em ${used.length})` : ''}</button>` : '<button class="btn ghost danger" style="margin-right:auto" data-act="libDel">Apagar…</button>'}
      ${fab ? '' : '<button class="btn" data-act="libRename">Renomear</button>'}<button class="btn" data-act="libDup">Duplicar</button>
      <button class="btn pri" data-act="libLoadM">${loaded ? 'Recarregar' : 'Carregar'}</button>
    </div></div>`;
}
function libSaveModal(m) {
  const t = m.t, cur = LIB.cur[t] || FAB, it = libFind(t, cur), canOver = it && it.origem !== 'fabrica';
  const pend = [];
  const walk = g => { for (const p of LIB_PARTES[g] || []) { if (libGeral(p)) { walk(p); if (libDirty(p)) pend.push(p); } else if (libDirty(p)) pend.push(p); } };
  walk(t);
  const mapWarn = (t === 'sol' || t === 'construcao' || t === 'mundo' || t === 'simulacao') && F?.map_dirty;
  return `<div class="modal big" data-stop="1"><div class="modal-b"><h3>Salvar ${esc(LIB_TITULO(t).toLowerCase())}</h3>
    ${pend.length ? `<p>Este preset aponta para presets salvos. Estas partes têm mudanças que ainda não foram salvas:</p>
      <div class="comp">${pend.map(p => `<div class="crow warn" style="cursor:default"><span class="k">${esc(LIB_NOME[p])}</span><span class="v">${esc(LIB.cur[p] || FAB)}</span><span class="alt">${esc(libWhy(p).slice(0, 2).join(', '))}</span></div>`).join('')}</div>
      <p style="margin-top:8px">Elas serão salvas como presets novos, com o nome abaixo, e este preset vai apontar para elas.</p>` : `<p>${libGeral(t) ? 'Guarda para qual preset cada parte aponta.' : t === 'construcao' ? 'Guarda as paredes aplicadas.' : t === 'sol' ? 'Guarda a malha de luz aplicada e os valores do sol.' : 'Guarda os valores desta seção (os da tela, mesmo antes de aplicar).'}</p>`}
    ${mapWarn ? '<p style="color:var(--wa)">O mapa tem edições não aplicadas: elas não entram. Aplique o mapa antes.</p>' : ''}
    <div class="field" style="margin-top:8px"><div class="field-top"><label>Nome</label></div><input class="txt" id="libSaveName" maxlength="60" value="${esc(S.libSaveName ?? (canOver ? cur : ''))}" placeholder="nome do preset"></div>
    </div><div class="modal-f">
      <button class="btn ghost" data-act="closeLayer">Cancelar</button>
      ${canOver ? `<button class="btn" data-act="libSaveOver">Substituir “${esc(cur)}”</button>` : ''}
      <button class="btn pri" data-act="libSaveNew">Salvar como novo</button></div></div>`;
}

/* ---------- Salvar em cascata ---------- */
function libSaveAs(t, nome, over) {
  for (const p of LIB_PARTES[t] || []) if (libDirty(p)) libSaveAs(p, nome, false);
  const nm = over ? LIB.cur[t] : libUniq(t, nome);
  const item = { nome: nm, origem: 'meu', modified: Math.floor(Date.now() / 1000), env: {}, partes: {}, init: null, base: null };
  if (libGeral(t)) for (const p of LIB_PARTES[t]) item.partes[p] = LIB.cur[p] || FAB;
  else if (t !== 'construcao') for (const [k, v] of Object.entries(S.env)) if (tipoDaChave(k) === t) item.env[k] = v;
  if (t === 'simulacao') item.init = { ...S.init };
  send({ type: 'library_save', tipo: t, nome: nm, env: t === 'construcao' ? {} : { ...S.env }, partes: item.partes, init: item.init });
  // Já entra na lista local, para o "alterado" sair na hora (a lista do motor chega logo depois).
  const list = STORE.data.biblioteca.tipos[t] = libItems(t).filter(x => x.nome !== nm);
  list.splice(1, 0, item);
  LIB.cur[t] = nm; LIB.touched[t] = false;
  return nm;
}
function libLoad(t, n) {
  libSetChain(t, n);
  send({ type: 'library_load', tipo: t, nome: n });
  S.libPop = null;
}
function libGoto(t) {
  if (t === 'simulacao') { S.libPop = null; S.libM = null; S.modal = null; S.drawer = 'global'; renderLayer(); return; }
  const [tab, card] = LIB_LUGAR[t];
  if (S.drawer === 'global') S.drawer = null;
  S.modal = null; S.libM = null; S.libPop = null; renderLayer();
  S.tab = tab; S.collapsed = false; S.sub = S.sub || {}; S.sub[tab] = card; S.mapTool = 'none';
  renderRail(); renderPanel(); renderStage();
  if (!card) setTimeout(() => document.getElementById('lib-' + t)?.scrollIntoView({ block: 'center', behavior: 'smooth' }), 30);
}

const LIB_ACT = {
  libPop(t) { S.libPop = S.libPop === t ? null : t; S.libQ = ''; S.libFilt = 'todos'; renderPanel(); setTimeout(() => document.querySelector('[data-g="libQ"]')?.focus(), 0); },
  libFilt(v) { S.libFilt = v; renderPanel(); },
  libPick(n, el) { libLoad(el.dataset.k, n); renderPanel(); renderTop(); },
  libInfo(t, el) { S.libPop = null; S.libM = { stack: [{ t, n: el.dataset.n }] }; S.modal = 'lib'; renderPanel(); renderLayer(); },
  libDrill(n, el) { S.libM.stack.push({ t: el.dataset.k, n }); S.libM.del = false; S.libM.rename = false; renderLayer(); },
  libCrumb(i) { S.libM.stack = S.libM.stack.slice(0, +i + 1); S.libM.del = false; S.libM.rename = false; renderLayer(); },
  libLoadM() { const { t, n } = S.libM.stack.at(-1); S.modal = null; S.libM = null; renderLayer(); libLoad(t, n); renderAll(); },
  libDel() { S.libM.del = true; renderLayer(); },
  libDelOk() {
    const { t, n } = S.libM.stack.at(-1);
    send({ type: 'library_delete', tipo: t, nome: n });
    STORE.data.biblioteca.tipos[t] = libItems(t).filter(x => x.nome !== n);
    S.libM.stack.pop(); S.libM.del = false; if (!S.libM.stack.length) { S.modal = null; S.libM = null; }
    renderLayer(); renderPanel();
  },
  libRename() { S.libM.rename = true; renderLayer(); setTimeout(() => { const i = document.getElementById('libNewName'); i?.focus(); i?.select(); }, 0); },
  libRenameOk() {
    const { t, n } = S.libM.stack.at(-1), novo = (document.getElementById('libNewName')?.value || '').trim();
    if (!novo || novo === n) { S.libM.rename = false; renderLayer(); return; }
    if (novo === FAB || libFind(t, novo)) { say('Já existe um preset com esse nome', false); return; }
    send({ type: 'library_rename', tipo: t, nome: n, novo });
    const it = libFind(t, n); if (it) it.nome = novo;
    for (const [g, partes] of Object.entries(LIB_PARTES)) if (partes.includes(t)) for (const x of libItems(g)) if (x.partes?.[t] === n) x.partes[t] = novo;
    if (LIB.cur[t] === n) LIB.cur[t] = novo;
    if (t === 'simulacao' && libData().abertura === n) libData().abertura = novo;
    S.libM.stack.at(-1).n = novo; S.libM.rename = false; renderLayer(); renderPanel(); renderTop();
  },
  libDup() {
    const { t, n } = S.libM.stack.at(-1), it = libFind(t, n), novo = libUniq(t, n === FAB ? 'Cópia da fábrica' : n + ' (cópia)');
    if (it.origem === 'fabrica' && t !== 'sol' && t !== 'construcao') send({ type: 'library_save', tipo: t, nome: novo, env: libGeral(t) ? {} : libExpected(t, n), partes: it.partes || {}, init: it.init });
    else send({ type: 'library_duplicate', tipo: t, nome: n, novo });
    STORE.data.biblioteca.tipos[t].push({ ...JSON.parse(JSON.stringify(it)), nome: novo, origem: 'meu', modified: Math.floor(Date.now() / 1000) });
    S.libM.stack[S.libM.stack.length - 1].n = novo; renderLayer();
  },
  libSave(t) { S.libPop = null; S.libSaveName = undefined; S.libM = { mode: 'save', t }; S.modal = 'lib'; renderPanel(); renderLayer(); setTimeout(() => document.getElementById('libSaveName')?.focus(), 0); },
  libSaveNew() {
    const nm = (document.getElementById('libSaveName')?.value || '').trim();
    if (!nm || nm === FAB) { document.getElementById('libSaveName')?.focus(); say('Dê um nome ao preset', false); return; }
    const t = S.libM.t, r = libSaveAs(t, nm, false); S.modal = null; S.libM = null; renderLayer(); renderAll(); say(`Salvo como “${r}”`);
  },
  libSaveOver() { const t = S.libM.t, r = libSaveAs(t, LIB.cur[t], true); S.modal = null; S.libM = null; renderLayer(); renderAll(); say(`“${r}” substituído`); },
  libOpenPick() { S.libM = { mode: 'open' }; S.modal = 'lib'; renderLayer(); },
  libSetOpen(n) { send({ type: 'library_opening', nome: n === FAB ? null : n }); if (libData()) libData().abertura = n === FAB ? null : n; S.modal = null; S.libM = null; renderLayer(); renderPanel(); renderTop(); },
  libGoto(t) { libGoto(t); },
  libGlobal() { libGoto('simulacao'); },
  // V13.3.0: "Definir como padrão" grava a população inicial no preset global carregado.
  popDefault() {
    const nome = LIB.cur.simulacao || FAB, it = libFind('simulacao', nome);
    if (!it || it.origem === 'fabrica') { say('O padrão de fábrica não muda: salve um preset global seu', false); S.drawer = 'global'; ACT.libSave('simulacao'); return; }
    const init = { ...(it.init || S.init), neural: S.init.neural, invasora: S.init.invasora, invasora_fracao: S.init.invasora_fracao, cells: S.init.cells };
    send({ type: 'library_save', tipo: 'simulacao', nome, env: { ...S.env }, partes: { ...(it.partes || {}) }, init });
    it.init = init; it.modified = Math.floor(Date.now() / 1000);
    say(`Padrão da população inicial: ${popTexto(S.init)} (no preset global “${nome}”)`);
    renderPanel(); renderTop();
  },
  goInsert() { S.tab = 'seres'; S.collapsed = false; S.sub = S.sub || {}; S.sub.seres = null; renderRail(); renderPanel(); },
  grp(id) { S.grpOpen = S.grpOpen || {}; S.grpOpen[id] = !S.grpOpen[id]; renderPanel(); },
  grpAll(ids) { S.grpOpen = S.grpOpen || {}; const l = ids.split(','), all = l.every(i => S.grpOpen[i]); l.forEach(i => { S.grpOpen[i] = !all; }); renderPanel(); },
};
/* Clique fora do seletor fecha a lista. */
document.addEventListener('mousedown', e => { if (S.libPop && !e.target.closest('.pbar, .cpick')) { S.libPop = null; renderPanel(); } }, true);

/* ---------- Campos de Biologia em grupos recolhíveis ----------
   Campo: [caminho, rótulo, min, max, passo, unidade, rodapé, escala, casas]
   Chave liga/desliga: ['toggle', caminho, rótulo, subtítulo]. */
const BIO_GROUPS = {
  'b-rep': [
    ['Quando divide', [
      ['env.min_repro', 'Mínimo para reproduzir', 1, 5000, 1, 'energia', '<span>acima disso o motor Reproduzir é aceito</span>'],
      ['env.cannibal_repro', 'Mínimo do carnívoro', 60, 5000, 10, 'energia', '<span>o mesmo, só para o carnívoro</span>'],
      ['env.limit', 'Limite obrigatório', 100, 20000, 50, 'energia', '<span>divisão forçada neste teto</span>']]],
    ['Custo da divisão', [
      ['env.dc_division', 'Perda na divisão', 0, 30, 1, '% da energia', '<span>fração da energia do pai que se perde ao dividir</span>', 100, 0]]],
  ],
  'b-dec': [
    ['Mente e sentidos', [
      ['env.mental', 'Custo mental', 0, 400, 1, 'por conexão/tick', '<span>100 = 0,0025</span>', 40000, 0],
      ['env.dc_sensor', 'Sensores · custo de órgão', 0, 0.01, 0.0005, 'energia/tick', '<span>por sensor lido (químicos contam em dobro; a visão já paga pelo gene)</span>', 1, 4]]],
    ['Queimar', [
      ['env.burn_intensity', 'Intensidade', 0, 5, 0.05, 'pontos/tick', '<span>pontos de membrana por tick numa célula de raio R, com o motor no máximo; a grande queima mais</span>', 1, 2],
      ['env.burn_cost', 'Custo', 0, 10, 0.1, 'energia/ponto', '<span>energia por ponto numa célula de raio R; a grande paga menos por ponto</span>', 1, 1]]],
    ['Fagocitar', [
      ['env.dc_phago', 'Custo', 0, 2, 0.01, 'energia/tick', '<span>com o motor no máximo, numa célula de raio R</span>', 1, 2],
      ['env.prey_value', 'Valor da presa', 0, 500, 5, '% da energia dela', '<span>quanto da energia da presa vai para quem a come; 100 = toda, como sempre foi</span>', 100, 0]]],
    ['Carnívoro (espécie)', [
      ['env.cannibal_upkeep', 'Gasto por tick', 5, 300, 5, '% do vegetal', '<span>o que ele paga para viver, nadar e sentir; com menos, aguenta mais tempo sem comer</span>', 100, 0],
      ['env.cannibal_after', 'Espera por vegetais', 0, 1000, 10, 'nascidos aqui', '<span>os carnívoros fundadores só entram com este tanto de presas vivas; 0 = entram junto</span>']]],
    ['Fadiga e ação sem alvo · Queimar e Fagocitar', [
      ['env.dc_fatigue', 'Fadiga', 0, 10, 0.1, '× no máximo', '<span>usar sem parar multiplica o custo de Queimar e Fagocitar por até 1 + este valor (~100 ticks seguidos); 0 = sem fadiga</span>', 1, 1],
      ['env.dc_idle', 'Cobrança sem alvo', 0, 2, 0.05, '× custo', '<span>Queimar e Fagocitar ligados sem alvo pagam esta fração do custo com alvo; 0 = regra antiga</span>', 1, 2]]],
    ['Doar · canal próprio', [
      ['env.dc_donation', 'Canal aberto', 0, 0.5, 0.01, 'energia/tick', '<span>custo de deixar o motor Doar ligado, com ou sem vizinho</span>', 1, 2]]],
    ['Sinais químicos · canal próprio', [
      ['env.dc_signal', 'Custo de emitir', 0, 50, 1, '×', '<span>multiplica o custo de emitir PG (reforço) e P1–P3; 1 = antigo</span>', 1, 0]]],
  ],
  'b-corpo': [
    ['Peso', [
      ['toggle', 'env.move_on', 'Usar o peso da energia', 'Desligado = regra antiga (pelo raio)'],
      ['env.move_ref', 'Energia que dobra o peso', 100, 10000, 50, 'energia', '<span>com esta energia o peso é 2</span>']]],
    ['Efeito no nado', [
      ['env.move_speed', 'Impacto na velocidade', 0, 1.5, 0.05, 'expoente', '<span>velocidade máx. = 8 ÷ peso^isto · 0 = sem impacto</span>', 1, 2],
      ['env.move_cost', 'Impacto no custo do nado', 0, 2, 0.05, 'expoente', '<span>custo do nado = 0,20 × peso^isto · 1 = proporcional ao peso</span>', 1, 2]]],
  ],
  'b-gen': [
    ['Mutação', [
      ['toggle', 'env.mutators_on', 'Genes mutadores (mutação da mutação)', 'Desligado: todo bit muta na taxa base (1 em 1.024)']]],
  ],
  'b-fito': [
    ['Nascimento', [
      ['env.emission', 'Abiogênese', 0, 1, 0.01, 'fito/tick']]],
    ['Vida', [
      ['env.lifetime', 'Vida-base sem sol', 10, 6000, 10, 'ticks', '<span>sob sol recebe 1,5×</span>'],
      ['env.phyto_metab', 'Metabolismo', 0, 0.2, 0.005, 'energia/tick', '<span>todo fito gasta isto do estoque por tick; abaixo de zero morre de fome, sem biomassa (100 ticks de carência ao nascer)</span>', 1, 3]]],
    ['Crescimento', [
      ['env.phyto_gen', 'Geração no sol', 0, 5.5, 0.01, 'energia/tick', '<span>energia que o fito gera em luz plena; só a parte do estoque faz ele crescer</span>', 1, 2],
      ['env.phyto_limit', 'Estoque em que se divide', 10, 500, 1, 'energia', '<span>ao chegar nele o fito se divide (a área dobra)</span>']]],
    ['Genoma do fito', [
      ['env.phyto_flip', 'Chance de flip por bit', 0, 20, 0.1, '%', '<span>mutação do genoma do fito em cada divisão</span>', 100, 1]]],
    ['Fito vermelho', [
      ['env.red_chance', 'Chance de nascer vermelho', 0, 20, 0.1, '%', '<span>numa colônia com membrana (2% = 1 em 50). Não faz fotossíntese: digere a biomassa presa, fica com 10% e repassa 90% à colônia</span>', 100, 1],
      ['env.red_consumption', 'Consumo de biomassa', 0, 5, 0.01, 'energia/tick', '<span>biomassa presa que cada vermelho digere por tick; sem biomassa ele definha</span>', 1, 2]]],
  ],
  'b-memb': [
    ['Formação', [
      ['env.membrane_min_colony', 'Colônia mínima', 1, 60, 1, 'fitos', '<span>colônia menor que isto não forma membrana (nem aparece)</span>'],
      ['env.membrane_max', 'Grossura máxima', 5, 500, 1, 'pontos', '<span>teto da grossura de qualquer colônia</span>'],
      ['env.membrane_knee', 'Joelho', 10, 2000, 10, 'pontos', '<span>depois dele, engrossar rende cada vez menos</span>']]],
    ['Defesa', [
      ['env.membrane_block', 'Grossura que bloqueia', 0, 100, 0.5, 'pontos', '<span>abaixo disto a membrana não segura células nem protege a comida; queimar até aqui abre passagem</span>', 1, 1]]],
    ['Manutenção', [
      ['env.membrane_decay', 'Desgaste', 0, 1, 0.01, '%/tick', '<span>sustentação: a reserva perde isso por tick</span>', 100, 2],
      ['env.membrane_regen', 'Regeneração do trecho', 0, 2, 0.01, 'pontos/tick', '<span>um trecho atacado volta para a grossura da colônia</span>', 1, 2]]],
    ['Mecânica', [
      ['env.membrane_adhesion', 'Adesão', 0, 0.2, 0.005, '', '<span>a membrana gruda no que toca; com a tensão, borda elástica pode engolir a célula</span>', 1, 3],
      ['env.membrane_tension', 'Tensão', 0, 0.2, 0.005, '', '<span>fecha reentrâncias; fitos de coesão alta cedem menos</span>', 1, 3]]],
  ],
  'b-bio': [
    ['Origem', [
      ['env.biomass_yield', 'Rendimento na morte', 0, 100, 1, '%', '<span>parte da energia de quem morre de velhice que vira biomassa; fome não deixa nada</span>', 100, 0]]],
    ['Biomassa solta', [
      ['env.biomass_decay', 'Degradação', 0, 0.1, 0.001, '%/tick', '<span>parte da energia da biomassa solta que some por tick (0,01% = 1/10.000). A reserva presa numa colônia não degrada</span>', 100, 3]]],
    ['Gravidade', [
      ['env.biomass_gravity', 'Gravidade', 0, 100, 1, '', '<span>atração entre as partículas (0 = desligada); quem encosta se funde</span>'],
      ['env.biomass_range', 'Alcance da gravidade', 20, 300, 5, 'unid.', '<span>cresce um pouco com o tamanho da bolota, até 300</span>']]],
    ['Consumo pelas células', [
      ['env.biomass_bite', 'Mordida', 0, 200, 1, '% de um fito/tick', '<span>por tick encostada, × área da célula (100% = 50 de energia)</span>', 100, 0],
      ['env.biomass_smell', 'Cheiro (PF)', 0, 100, 1, '% de um fito', '<span>PF por 50 de energia de biomassa, relativo a um fito</span>', 100, 0]]],
  ],
};
const specPath = s => s[0] === 'toggle' ? s[1] : s[0];
function specText(s) {
  const v = getF(specPath(s));
  if (s[0] === 'toggle') return v ? 'ligado' : 'desligado';
  const d = s[8] ?? (s[4] < 1 ? String(s[4]).split('.')[1]?.length || 2 : 0);
  return fmt(v * (s[7] ?? 1), d);
}
function specHtml(s) { return s[0] === 'toggle' ? toggle(s[1], s[2], s[3]) : slider(s[0], s[1], s[2], s[3], s[4], s[5] || '', s[6] || '', s[7] ?? 1, s[8] ?? null); }
/* Grupos de um card: recolhidos por padrão; recolhido mostra os valores. */
function bioGroups(card) {
  const gs = BIO_GROUPS[card] || [], ids = gs.map((_, i) => card + ':' + i), open = S.grpOpen || {};
  const all = ids.every(i => open[i]);
  return `<div class="row" style="justify-content:flex-end;margin-top:-4px"><button class="btn sm ghost" data-act="grpAll" data-v="${ids.join(',')}">${all ? 'Recolher tudo' : 'Abrir tudo'}</button></div>` + gs.map(([title, specs], i) => {
    const id = ids[i], on = !!open[id], dirty = specs.some(s => isDirty(specPath(s)));
    const sum = specs.map(s => `${s[0] === 'toggle' ? '' : esc(s[1]) + ' '}${specText(s)}`).join(' · ');
    return `<div class="gsec ${on ? 'open' : ''}"><button class="gh" data-act="grp" data-v="${id}"><span class="chev">${ic('chev')}</span><span style="flex:1;min-width:0"><b>${esc(title)}</b><small>${on ? `${specs.length} ${specs.length > 1 ? 'controles' : 'controle'}` : sum}</small></span>${dirty ? '<span class="dirtydot" title="alteração não aplicada"></span><span class="field dirty" hidden></span>' : ''}</button>
      ${on ? `<div class="gb">${specs.map(specHtml).join('')}</div>` : ''}</div>`;
  }).join('');
}
