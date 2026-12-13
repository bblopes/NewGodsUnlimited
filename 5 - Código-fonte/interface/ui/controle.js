/* V13.5.0 — Claude no controle.
   O Claude grava roteiros em 4 - Dados/Laboratorio/Fila. O programa lê a
   pasta a cada segundo, pede a permissão da pessoa e executa os passos pelos
   mesmos caminhos dos botões, para tudo acontecer na frente dela:
   faixa "Claude no controle", campos acendendo, painel com a narração.
   O mouse continua da pessoa: zoom, arrastar, abas e Demografia ficam livres;
   Rodar, Encerrar, velocidade e os campos ficam com o Claude até Assumir (Esc).
   Carrega depois do petri.js e usa as funções dele e do app.js. */

const CL = {
  L: null, sempre: false, pausada: false, pedido: null, ativo: null, assumido: false, cancelar: false,
  espera: null, narr: [], min: false, fila: false, falasVistas: null, ignorados: new Set(), lockAt: null,
};
const CL_CANCEL = { cancelado: true };
const CL_ABAS = { pexp: 'Experimento', biologia: 'Biologia', mundo: 'Mundo', pdemo: 'Demografia' };
const CL_FIM = ['feito', 'recusado', 'cancelado', 'erro'];
const clSleep = ms => new Promise(r => setTimeout(r, ms));
const clStar = '<svg class="i" viewBox="0 0 24 24" style="stroke-width:2.2"><path d="M12 3l2.2 5.6L20 9.5l-4.5 3.8L17 19l-5-3.1L7 19l1.5-5.7L4 9.5l5.8-.9z"/></svg>';
const clHand = '<svg class="i" viewBox="0 0 24 24" style="stroke-width:2.2"><path d="M8 13V5a1.5 1.5 0 0 1 3 0v6M11 11V4a1.5 1.5 0 0 1 3 0v7M14 11V5.5a1.5 1.5 0 0 1 3 0V14a6 6 0 0 1-6 6h-1a6 6 0 0 1-4.5-2l-3-4a1.5 1.5 0 0 1 2.3-2L8 14"/></svg>';
const clCheck = '<svg class="i" viewBox="0 0 24 24" style="stroke-width:2.4"><path d="M5 12l5 5 9-10"/></svg>';

/** O Claude está com o controle agora (rodando um roteiro e ninguém assumiu). */
function clNoControle() { return !!CL.ativo && CL.ativo.estado === 'rodando' && !CL.assumido; }
function clVel(v) { if (v === 'Máx' || v === 'max' || v === 'maxima') return PETRI_SPEEDS.length - 1; return clamp(Math.round(+v || 0), 0, PETRI_SPEEDS.length - 1); }
function clRotulo(p) {
  if (p.titulo) return p.titulo;
  switch (p.tipo) {
    case 'carregar': return `Carregar a ${p.bateria || 'bateria'}`;
    case 'conferir': return 'Conferir a bateria';
    case 'velocidade': return `Velocidade ${PETRI_SPEEDS[clVel(p.valor)]}`;
    case 'rodar': return 'Rodar';
    case 'pausar': return 'Pausar';
    case 'narrar': return p.no_tick ? `Falar no tick ${fmt(p.no_tick)}` : 'Falar';
    case 'esperar': return p.ate_tick ? `Esperar até o tick ${fmt(p.ate_tick)}` : 'Esperar o ponto de conclusão';
    case 'aba': return `Mostrar ${CL_ABAS[p.aba] || p.aba}`;
    case 'encerrar': return 'Encerrar e gravar o log';
    default: return p.tipo;
  }
}
function clPendentes() {
  const L = CL.L; if (!L) return [];
  return L.roteiros.filter(r => { const e = L.estados[r.id]; return (!e || e.estado === 'pendente') && !CL.ignorados.has(r.id) && r.id !== CL.ativo?.r.id; });
}

/* ---------------- Arquivos ---------------- */
async function clGravar(id, estado, extra = {}) {
  const a = CL.ativo && CL.ativo.r.id === id ? CL.ativo : null;
  const e = { estado, passo: a ? a.passo : 0, total: a ? a.r.passos.length : 0, tick: PETRI.Q?.tick || 0, mensagem: '', log: a?.log || '', ...extra };
  try { const g = await invoke('fila_estado', { id, estado: e }); if (CL.L) CL.L.estados[id] = g; } catch (err) { console.error(err); }
}
function clEvento(tipo, dados) { invoke('petri_evento', { tipo, dados: dados ?? null }).catch(console.error); }
function clNarrar(texto, tipo = 'fala') { CL.narr.push({ texto, tipo, tick: PETRI.Q?.tick || 0 }); if (CL.narr.length > 40) CL.narr.shift(); clRender(); }

async function clLer() {
  if (!TAURI) return;
  try { CL.L = await invoke('fila_ler'); } catch (err) { console.error(err); return; }
  const L = CL.L;
  // Falas soltas que o Claude escreve em falas.jsonl enquanto acompanha.
  if (CL.falasVistas == null) CL.falasVistas = L.falas_total;
  else if (L.falas_total > CL.falasVistas) {
    const novas = L.falas.slice(-(L.falas_total - CL.falasVistas)); CL.falasVistas = L.falas_total;
    if (CL.ativo) novas.filter(f => !f.roteiro || f.roteiro === CL.ativo.r.id).forEach(f => clNarrar(f.texto));
  }
  // O pedido sumiu ou outro .exe pegou: tira o card.
  if (CL.pedido) { const e = L.estados[CL.pedido.id]; if (!L.roteiros.some(r => r.id === CL.pedido.id) || (e && e.estado !== 'pendente')) CL.pedido = null; }
  if (!CL.ativo && !CL.pedido && !CL.pausada) {
    const r = clPendentes()[0];
    if (r) { if (CL.sempre) clIniciar(r); else CL.pedido = r; }
  }
  clRender();
}

/* ---------------- Execução ---------------- */
async function clIniciar(r) {
  CL.pedido = null;
  let ok = false;
  try { ok = await invoke('fila_reservar', { id: r.id }); } catch (err) { say('Não deu para pegar o roteiro: ' + err, false); }
  if (!ok) { CL.ignorados.add(r.id); clRender(); return; }
  CL.ativo = { r, passo: 0, estado: 'rodando', log: '', erro: '', rodandoAntes: false };
  CL.narr = []; CL.assumido = false; CL.cancelar = false; CL.min = false;
  if (S.mode !== 'petri') ACT.mode('petri');
  PETRI.modal = null; petriModal();
  clRender();
  clExecutar(CL.ativo);
}
async function clExecutar(a) {
  const passos = a.r.passos;
  try {
    for (let i = 0; i < passos.length; i++) {
      a.passo = i; clRender();
      await clGravar(a.r.id, 'rodando');
      await clPortao();
      await clPasso(passos[i], a);
    }
    a.passo = passos.length; a.estado = 'fim';
    clEvento('claude_fim', { roteiro: a.r.id });
    await clGravar(a.r.id, 'feito');
  } catch (err) {
    a.estado = 'fim';
    if (err === CL_CANCEL) { a.cancelado = true; await clGravar(a.r.id, 'cancelado', { mensagem: 'cancelado pela pessoa' }); }
    else { a.erro = String(err?.message || err); await clGravar(a.r.id, 'erro', { mensagem: a.erro }); say('O roteiro do Claude parou: ' + a.erro, false); }
  }
  CL.cancelar = false; CL.assumido = false;
  clRender(); renderTop();
  setTimeout(() => { if (CL.ativo === a) { CL.ativo = null; clRender(); renderTop(); clLer(); } }, a.erro ? 20000 : 8000);
}
/** Espera enquanto a pessoa estiver no controle; cancela se ela pediu. */
async function clPortao() {
  while (CL.assumido) await new Promise(r => { CL.espera = r; });
  if (CL.cancelar) throw CL_CANCEL;
}
async function clDormir(ms) { const fim = Date.now() + ms; while (Date.now() < fim) { await clPortao(); await clSleep(Math.min(100, fim - Date.now())); } await clPortao(); }
async function clEsperar(cond) { for (;;) { await clPortao(); if (cond()) return; await clSleep(250); } }

async function clPasso(p, a) {
  const Q = () => PETRI.Q || {};
  switch (p.tipo) {
    case 'carregar': {
      await petriListar();
      const b = (PETRI.lista?.baterias || []).find(x => x.id === p.bateria);
      if (!b) throw new Error(`a bateria ${p.bateria} não está em Presets › Placa de Petri`);
      if (petriTravada()) { await invoke('petri_encerrar', { nota: `Encerrada para o Claude carregar ${b.id}`, por: 'claude' }); await petriListar(); }
      petriAbrir(b); S.tab = 'pexp'; S.collapsed = false;
      if (!(await petriCarregar(false))) throw new Error(`não deu para carregar a ${b.id}`);
      clEvento('claude_roteiro', { roteiro: a.r.id, titulo: a.r.titulo || '', passos: a.r.passos.length });
      renderAll(); clRender();
      await clDormir(700); break;
    }
    case 'conferir': {
      if (S.tab !== 'pexp' || S.collapsed) { S.tab = 'pexp'; S.collapsed = false; renderAll(); }
      if (p.texto) clNarrar(p.texto);
      const n = document.querySelectorAll('#sideInner .field, #sideInner .petri-qa').length;
      for (let i = 0; i < Math.min(n, 12); i++) {
        await clPortao();
        const el = document.querySelectorAll('#sideInner .field, #sideInner .petri-qa')[i]; if (!el) break;
        el.classList.add('cl-lit'); el.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
        await clDormir(p.ms || 550); el.classList.remove('cl-lit');
      }
      break;
    }
    case 'velocidade': PETRI.speed = clVel(p.valor); await invoke('petri_comando', { cmd: { type: 'velocidade', valor: PETRI.speed } }); renderTop(); await clDormir(300); break;
    case 'rodar':
      if (!petriCarregada() && !petriTravada()) throw new Error('nenhuma bateria carregada para rodar');
      if (Q().concluido || Q().encerrado) throw new Error('a bateria já chegou ao fim');
      await invoke('petri_comando', { cmd: { type: 'rodar', valor: true } }); break;
    case 'pausar': await invoke('petri_comando', { cmd: { type: 'rodar', valor: false } }); break;
    case 'narrar':
      if (p.no_tick) await clEsperar(() => (Q().tick || 0) >= p.no_tick || Q().concluido || Q().encerrado);
      clNarrar(p.texto || ''); break;
    case 'esperar':
      if (p.segundos) await clDormir(p.segundos * 1000);
      else await clEsperar(() => Q().concluido || Q().encerrado || (p.ate_tick && (Q().tick || 0) >= p.ate_tick));
      break;
    case 'aba': S.tab = CL_ABAS[p.aba] ? p.aba : 'pexp'; S.collapsed = false; renderAll(); await clDormir(400); break;
    case 'encerrar': {
      a.log = await invoke('petri_encerrar', { nota: p.nota || '', por: 'claude' });
      await petriListar(); renderAll();
      clNarrar('Log gravado em ' + a.log, 'sistema'); break;
    }
    default: throw new Error(`passo desconhecido: ${p.tipo}`);
  }
}

/* ---------------- Assumir ---------------- */
function clAssumir() {
  const a = CL.ativo; if (!a || a.estado !== 'rodando' || CL.assumido) return;
  CL.assumido = true; a.rodandoAntes = !!PETRI.Q?.rodando;
  invoke('petri_comando', { cmd: { type: 'rodar', valor: false } });
  clEvento('assumiu', { roteiro: a.r.id, passo: a.passo + 1 });
  clGravar(a.r.id, 'assumido');
  clNarrar(`Você assumiu no tick ${fmt(PETRI.Q?.tick)}. O Claude parou no passo ${a.passo + 1} de ${a.r.passos.length}.`, 'voce');
  CL.lockAt = null; clRender(); renderTop(); renderPanel();
}
function clDevolver() {
  const a = CL.ativo; if (!a || !CL.assumido) return;
  CL.assumido = false;
  clEvento('devolveu', { roteiro: a.r.id, passo: a.passo + 1 });
  if (a.rodandoAntes && !PETRI.Q?.concluido && !PETRI.Q?.encerrado) invoke('petri_comando', { cmd: { type: 'rodar', valor: true } });
  clNarrar('Você devolveu o controle. O Claude continua de onde parou.', 'voce');
  const r = CL.espera; CL.espera = null; if (r) r();
  clRender(); renderTop(); renderPanel();
}
function clCancelar() {
  const a = CL.ativo; if (!a) return;
  CL.cancelar = true; CL.assumido = false;
  clEvento('cancelou', { roteiro: a.r.id, passo: a.passo + 1 });
  const r = CL.espera; CL.espera = null; if (r) r();
}

/* ---------------- Tela ---------------- */
function clFaixaHtml() {
  const a = CL.ativo; if (!a) return '';
  const n = a.r.passos.length, nome = esc(a.r.titulo || a.r.id);
  const barras = a.r.passos.map((_, i) => `<i class="${i < a.passo || a.estado === 'fim' && !a.erro && !a.cancelado ? 'd' : i === a.passo && a.estado === 'rodando' ? 'c' : ''}"></i>`).join('');
  if (a.estado === 'fim') {
    const [cls, t, sub] = a.erro ? ['err', 'O roteiro do Claude parou', esc(a.erro)] : a.cancelado ? ['you', 'Roteiro cancelado', `${nome} parou no passo ${a.passo + 1} de ${n}`] : ['done', 'O Claude terminou o roteiro', a.log ? `Log gravado em <span class="mono">${esc(a.log)}</span>` : nome];
    return `<div class="cl-faixa ${cls}"><div class="ic">${a.erro || a.cancelado ? clHand : clCheck}</div><div class="tt"><b>${t}</b><span>${sub}</span></div><div class="steps">${barras}</div><span class="sp"></span>${a.log ? `<button class="btn sm ghost" data-cl="log">${ic('folder')}Abrir o log</button>` : ''}<button class="btn sm ghost" data-cl="fechar">Fechar</button></div>`;
  }
  if (CL.assumido) return `<div class="cl-faixa you"><div class="ic">${clHand}</div><div class="tt"><b>Você assumiu o controle</b><span>Pausado no tick ${fmt(PETRI.Q?.tick)}. O Claude parou no passo ${a.passo + 1} de ${n} (${esc(clRotulo(a.r.passos[a.passo]))}) e espera.</span></div><div class="steps">${barras}</div><span class="sp"></span><button class="btn sm ghost" data-cl="cancelar">Cancelar roteiro</button><button class="btn sm cl-pri" data-cl="devolver">Devolver ao Claude</button></div>`;
  return `<div class="cl-faixa"><div class="ic">${clStar}</div><div class="tt"><b>Claude no controle</b><span>${nome} · passo ${a.passo + 1} de ${n}: ${esc(clRotulo(a.r.passos[a.passo]))}</span></div><div class="steps">${barras}</div><span class="sp"></span><span class="cl-hint">Zoom, arrastar, abas e Demografia continuam livres.</span><button class="btn cl-assumir" data-cl="assumir">Assumir <span class="kbd">Esc</span></button></div>`;
}
function clNarrHtml() {
  const a = CL.ativo; if (!a) return '';
  const passos = a.r.passos.map((p, i) => {
    const st = i < a.passo || (a.estado === 'fim' && !a.erro && !a.cancelado) ? 'd' : i === a.passo && a.estado === 'rodando' ? (CL.assumido ? 'you' : 'c') : 'p';
    return `<div class="cl-st ${st}"><span class="ck"></span><div>${esc(clRotulo(p))}${p.detalhe ? `<small>${esc(p.detalhe)}</small>` : ''}</div></div>`;
  }).join('');
  const falas = CL.narr.slice(-6).map(f => `<div class="cl-say ${f.tipo}">${f.tipo === 'fala' ? `<b>Claude · tick ${fmt(f.tick)}:</b> ` : ''}${esc(f.texto)}</div>`).join('');
  const sub = a.estado === 'fim' ? 'pronto' : `passo ${Math.min(a.passo + 1, a.r.passos.length)} de ${a.r.passos.length}`;
  return `<div class="cl-narr ${CL.min ? 'min' : ''}"><div class="cl-narr-h"><span class="cl-dot ${clNoControle() ? 'pulse' : ''}"></span><b>O que o Claude está fazendo</b><small>${sub}</small><span class="sp"></span><button data-cl="min" title="${CL.min ? 'Abrir' : 'Recolher'}">${ic('chev')}</button></div><div class="cl-narr-b">${passos}${falas}</div></div>`;
}
function clPedidoHtml() {
  const r = CL.pedido; if (!r) return '';
  const trav = S.mode === 'petri' && petriTravada() && PETRI.Q?.bateria_id;
  return `<div class="cl-req"><div class="cl-req-h"><div class="ic">${clStar}</div><div><h3>O Claude quer rodar um roteiro</h3><p>Chegou em <span class="mono">Laboratorio\\Fila</span>. Nada acontece até você permitir.</p></div></div>
    <div class="cl-req-b"><div class="cl-box"><div class="row" style="gap:8px;margin-bottom:6px"><b class="mono">${esc(r.id)}</b><span>${esc(r.titulo || '')}</span></div>${r.descricao ? `<div class="hint" style="margin-bottom:6px">${esc(r.descricao)}</div>` : ''}<ol>${r.passos.map(p => `<li>${esc(clRotulo(p))}</li>`).join('')}</ol></div>
    ${trav ? `<div class="petri-card wa hint">A ${esc(PETRI.Q.bateria_id)} está carregada e já rodou. Se o roteiro carregar outra bateria, ela é encerrada e o log dela é gravado.</div>` : ''}
    <div class="hint">Durante o roteiro, o mouse continua seu. Os campos e os botões de rodar ficam com o Claude até você clicar <b>Assumir</b> (ou Esc).</div></div>
    <div class="cl-req-f"><label class="cl-tog"><input type="checkbox" data-cl="sempre" ${CL.sempre ? 'checked' : ''}><span class="sw"></span>Não perguntar de novo até fechar o programa</label><span class="sp"></span><button class="btn sm ghost" data-cl="recusar">Recusar</button><button class="btn cl-pri" data-cl="permitir">Permitir</button></div></div>`;
}
function clFilaHtml() {
  if (!CL.fila) return '';
  const L = CL.L || { roteiros: [], estados: {}, erros: [] }, a = CL.ativo;
  const pend = clPendentes(), feitos = L.roteiros.filter(r => CL_FIM.includes(L.estados[r.id]?.estado)).reverse();
  const nomeEst = { feito: 'feito', recusado: 'recusado', cancelado: 'cancelado', erro: 'parou com erro' };
  return `<div class="cl-scrim" data-cl="filaFora"><div class="cl-drawer">
    <div class="cl-drawer-h"><div style="flex:1"><h3>Fila do Claude</h3><p>Roteiros em <span class="mono">${esc(L.pasta || 'Laboratorio\\Fila')}</span>. Um por vez, na ordem; cada um pede a sua permissão.</p></div><button class="btn sm ghost" data-cl="filaFechar">Fechar</button></div>
    <div class="cl-drawer-b">
      ${a && a.estado !== 'fim' ? `<div class="lbl">Agora</div><div class="cl-qi cur"><span class="cl-dot pulse"></span><div class="m"><b>${esc(a.r.id)} · ${esc(a.r.titulo || '')}</b><small>${CL.assumido ? 'você assumiu' : 'rodando'} · passo ${a.passo + 1} de ${a.r.passos.length}</small></div></div>` : ''}
      <div class="lbl">Na fila</div>
      ${pend.length ? pend.map((r, i) => `<div class="cl-qi"><span class="n">${i + 1}</span><div class="m"><b>${esc(r.id)} · ${esc(r.titulo || '')}</b><small>${r.passos.length} passos${r.descricao ? ' · ' + esc(r.descricao) : ''}</small></div><button class="btn sm ghost" data-cl="tirar" data-v="${esc(r.id)}">Tirar</button></div>`).join('') : '<div class="hint">Nada esperando.</div>'}
      ${feitos.length ? `<div class="lbl">Já passaram</div>` + feitos.slice(0, 12).map(r => { const e = L.estados[r.id]; return `<div class="cl-qi"><span class="n" style="color:${e.estado === 'feito' ? 'var(--ok)' : 'var(--mu2)'}">${e.estado === 'feito' ? '✓' : '·'}</span><div class="m"><b>${esc(r.id)} · ${esc(r.titulo || '')}</b><small>${nomeEst[e.estado] || e.estado} · ${esc((e.atualizado || '').replace('T', ' ').slice(0, 16))}${e.mensagem ? ' · ' + esc(e.mensagem) : ''}</small></div>${e.log ? `<button class="btn sm ghost" data-cl="logDe" data-v="${esc(e.log)}">Log</button>` : ''}</div>`; }).join('') : ''}
      ${L.erros?.length ? `<div class="lbl">Arquivos com problema</div>${L.erros.map(e => `<div class="hint mono" style="color:var(--wa)">${esc(e)}</div>`).join('')}` : ''}
    </div>
    <div class="cl-drawer-f"><label class="cl-tog"><input type="checkbox" data-cl="sempre" ${CL.sempre ? 'checked' : ''}><span class="sw"></span>Não perguntar de novo até fechar o programa</label><span class="sp"></span><button class="btn sm ${CL.pausada ? 'warn' : 'ghost'}" data-cl="pausarFila">${CL.pausada ? 'Fila pausada: retomar' : 'Pausar a fila'}</button></div>
  </div></div>`;
}
function clEl(id, pai) { let el = document.getElementById(id); if (!el) { el = document.createElement('div'); el.id = id; (pai || document.body).appendChild(el); } return el; }
function clRender() {
  const faixa = $('#clFaixa'); if (faixa) faixa.innerHTML = clFaixaHtml();
  const stage = $('#stage');
  if (stage) { clEl('clNarr', stage).innerHTML = S.mode === 'petri' ? clNarrHtml() : ''; stage.classList.toggle('cl-modo', clNoControle() && S.mode === 'petri'); }
  clEl('clPedido').innerHTML = clPedidoHtml();
  clEl('clFila').innerHTML = clFilaHtml();
  const lp = clEl('clLock');
  lp.innerHTML = CL.lockAt && clNoControle() ? `<div class="cl-lock" style="left:${CL.lockAt[0]}px;top:${CL.lockAt[1]}px"><b>Isso está com o Claude agora.</b><br>Para mexer aqui, assuma o controle. As placas pausam e o Claude para no passo em que está.<div class="row" style="justify-content:flex-end;gap:6px;margin-top:10px"><button class="btn sm ghost" data-cl="lockNao">Deixar com ele</button><button class="btn sm cl-assumir" data-cl="assumir">Assumir</button></div></div>` : '';
  const chip = $('#clChip'); if (chip) chip.outerHTML = clChipHtml();
  const nb = document.querySelector(".cl-narr-b"); if (nb) nb.scrollTop = nb.scrollHeight;
}
function clChipHtml() {
  const n = clPendentes().length + (CL.ativo && CL.ativo.estado !== 'fim' ? 1 : 0);
  return `<button class="cl-chip ${n || CL.ativo ? 'on' : ''}" id="clChip" data-cl="fila" title="Fila do Claude"><span class="cl-dot ${CL.pedido || clNoControle() ? 'pulse' : ''}"></span>Claude${n ? ` <span class="n">${n}</span>` : ''}</button>`;
}
// O chip da fila entra no fim da barra de cima da Placa.
const clRenderTopOrig = renderTop;
renderTop = function () {
  clRenderTopOrig();
  if (S.mode !== 'petri') return;
  $('#top').insertAdjacentHTML('beforeend', clChipHtml());
  if (clNoControle()) $('#top').querySelectorAll('[data-act="petriRun"],[data-act="petriEndAsk"],[data-act="petriSpeed"],[data-act="petriSave"],[data-act="petriSaveVar"],[data-act="petriRecomecar"],[data-act="petriBats"]').forEach(b => b.classList.add('cl-trava'));
};

/* ---------------- Travas e cliques ---------------- */
const CL_ACTS_TRAVADOS = new Set(['petriRun', 'petriEndAsk', 'petriEndGo', 'petriSpeed', 'petriSave', 'petriSaveVar', 'petriRecomecar', 'petriBats', 'apply', 'revert', 'mode', 'petriLogLast']);
const CL_ACTS_LIVRES = new Set(['tab', 'collapse', 'sec', 'petriFit']);
function clBloqueado(t) {
  if (!clNoControle() || S.mode !== 'petri') return false;
  if (t.closest('#clFaixa,#clNarr,#clPedido,#clFila,#clLock')) return false;
  const a = t.closest('[data-act]');
  if (a && CL_ACTS_TRAVADOS.has(a.dataset.act)) return true;
  if (t.closest('#sideInner') && S.tab !== 'pdemo') {
    if (a && CL_ACTS_LIVRES.has(a.dataset.act)) return false;
    if (a || t.closest('input,textarea,select')) return true;
  }
  return false;
}
function clBarrar(e) {
  if (!clBloqueado(e.target)) return;
  e.preventDefault(); e.stopImmediatePropagation();
  if (e.type === 'click' || e.type === 'mousedown') { CL.lockAt = [Math.min(e.clientX, innerWidth - 300), e.clientY + 12]; clRender(); }
  if (e.type === 'focusin') e.target.blur();
}
['mousedown', 'click', 'focusin'].forEach(k => window.addEventListener(k, clBarrar, true));
window.addEventListener('keydown', e => {
  if (!clNoControle()) return;
  if (e.key === 'Escape') { e.preventDefault(); e.stopImmediatePropagation(); clAssumir(); return; }
  if (S.mode === 'petri' && e.key === ' ' && !e.target.matches('input,textarea,select')) { e.preventDefault(); e.stopImmediatePropagation(); CL.lockAt = [innerWidth / 2 - 140, 120]; clRender(); }
}, true);
document.addEventListener('mousedown', e => { if (CL.lockAt && !e.target.closest('#clLock')) { CL.lockAt = null; clRender(); } });
document.addEventListener('click', e => {
  const t = e.target.closest('[data-cl]'); if (!t) return;
  const v = t.dataset.v;
  switch (t.dataset.cl) {
    case 'permitir': if (CL.pedido) clIniciar(CL.pedido); break;
    case 'recusar': if (CL.pedido) { const id = CL.pedido.id; CL.ignorados.add(id); CL.pedido = null; clGravar(id, 'recusado', { mensagem: 'recusado pela pessoa' }); clRender(); } break;
    case 'assumir': CL.lockAt = null; clAssumir(); break;
    case 'devolver': clDevolver(); break;
    case 'cancelar': clCancelar(); break;
    case 'lockNao': CL.lockAt = null; clRender(); break;
    case 'min': CL.min = !CL.min; clRender(); break;
    case 'log': if (CL.ativo?.log) petriAbrirLog(CL.ativo.log); break;
    case 'logDe': CL.fila = false; clRender(); petriAbrirLog(v); break;
    case 'fechar': if (CL.ativo?.estado === 'fim') { CL.ativo = null; clRender(); renderTop(); clLer(); } break;
    case 'fila': CL.fila = true; clLer(); clRender(); break;
    case 'filaFechar': CL.fila = false; clRender(); break;
    case 'filaFora': if (e.target === t) { CL.fila = false; clRender(); } break;
    case 'tirar': CL.ignorados.add(v); clGravar(v, 'recusado', { mensagem: 'tirado da fila' }); if (CL.pedido?.id === v) CL.pedido = null; clRender(); break;
    case 'pausarFila': CL.pausada = !CL.pausada; if (CL.pausada) CL.pedido = null; clRender(); clLer(); break;
  }
});
document.addEventListener('change', e => { const t = e.target; if (t.dataset?.cl === 'sempre') { CL.sempre = t.checked; clRender(); if (CL.sempre && CL.pedido) clIniciar(CL.pedido); } });

setInterval(clLer, 1000);
setInterval(() => { if (CL.assumido || clNoControle()) { const f = $('#clFaixa'); if (f && CL.assumido) f.innerHTML = clFaixaHtml(); } }, 1000);

/* ---------------- Estilos ---------------- */
(() => {
  const st = document.createElement('style');
  st.textContent = `
  :root{--cl:#c58af0;--cls:rgba(197,138,240,.13);--clb:rgba(197,138,240,.45)}
  :root[data-theme=light]{--cl:#8a3fc4;--cls:rgba(138,63,196,.10);--clb:rgba(138,63,196,.4)}
  .cl-faixa{display:flex;align-items:center;gap:12px;padding:8px 14px;border-bottom:1px solid var(--clb);background:linear-gradient(90deg,rgba(197,138,240,.20),rgba(197,138,240,.06) 70%);min-width:0}
  .cl-faixa .ic{width:26px;height:26px;border-radius:8px;background:var(--cl);display:flex;align-items:center;justify-content:center;color:#1a0b26;flex:none}
  .cl-faixa .tt{display:flex;flex-direction:column;line-height:1.3;min-width:0}
  .cl-faixa .tt b{font-weight:600}
  .cl-faixa .tt span{color:var(--mu);font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .cl-faixa .steps{display:flex;gap:3px;margin-left:12px;flex:none}
  .cl-faixa .steps i{width:18px;height:5px;border-radius:3px;background:var(--s4)}
  .cl-faixa .steps i.d{background:var(--cl)} .cl-faixa .steps i.c{background:var(--cl);animation:clpulse 1.2s infinite}
  .cl-faixa .sp{flex:1}
  .cl-hint{color:var(--mu);font-size:12px;white-space:nowrap}
  .cl-faixa.you{border-bottom-color:rgba(227,179,65,.45);background:linear-gradient(90deg,rgba(227,179,65,.16),rgba(227,179,65,.04) 70%)}
  .cl-faixa.you .ic{background:var(--wa)}
  .cl-faixa.done{border-bottom-color:rgba(95,191,134,.45);background:linear-gradient(90deg,rgba(95,191,134,.16),rgba(95,191,134,.04) 70%)}
  .cl-faixa.done .ic{background:var(--ok)}
  .cl-faixa.err{border-bottom-color:rgba(229,104,107,.45);background:linear-gradient(90deg,rgba(229,104,107,.16),rgba(229,104,107,.04) 70%)}
  .cl-faixa.err .ic{background:var(--dg)}
  .btn.cl-assumir{background:var(--tx);color:var(--bg);border-color:var(--tx);font-weight:600}
  .btn.cl-assumir .kbd{border-color:var(--bg);color:var(--bg);opacity:.6}
  .btn.cl-pri{background:var(--cl);border-color:var(--cl);color:#1a0b26}
  @keyframes clpulse{50%{opacity:.25}}
  .stage.cl-modo{box-shadow:inset 0 0 0 2px var(--clb)}
  .btn.cl-trava{opacity:.5;position:relative}
  .btn.cl-trava::after{content:'';position:absolute;right:-5px;top:-5px;width:14px;height:14px;border-radius:50%;background:var(--cl)}
  .cl-narr{position:absolute;left:12px;bottom:12px;width:380px;max-height:60%;display:flex;flex-direction:column;background:var(--ov);backdrop-filter:blur(8px);border:1px solid var(--clb);border-radius:12px;box-shadow:0 14px 40px rgba(0,0,0,.5);overflow:hidden;z-index:12}
  .cl-narr.min .cl-narr-b{display:none}
  .cl-narr.min .cl-narr-h button svg{transform:rotate(180deg)}
  .cl-narr-h{display:flex;align-items:center;gap:8px;padding:10px 12px;border-bottom:1px solid var(--bd)}
  .cl-narr-h b{font-weight:600} .cl-narr-h small{color:var(--mu);font-size:11.5px} .cl-narr-h .sp{flex:1}
  .cl-narr-h button{border:0;background:none;color:var(--mu);padding:3px;border-radius:5px;display:flex}
  .cl-narr-b{overflow-y:auto;padding:8px 12px 12px;display:flex;flex-direction:column;gap:7px}
  .cl-dot{width:8px;height:8px;border-radius:50%;background:var(--cl);flex:none}
  .cl-dot.pulse{animation:clpulse 1.4s ease-in-out infinite}
  .cl-st{display:grid;grid-template-columns:18px 1fr;gap:8px;align-items:start;font-size:12.5px;line-height:1.45}
  .cl-st .ck{width:16px;height:16px;border-radius:50%;border:1.5px solid var(--mu2);margin-top:1px;display:flex;align-items:center;justify-content:center}
  .cl-st.d .ck{background:var(--cl);border-color:var(--cl)}
  .cl-st.d .ck::after{content:'';width:6px;height:3px;border-left:2px solid #1a0b26;border-bottom:2px solid #1a0b26;transform:rotate(-45deg) translate(1px,-1px)}
  .cl-st.c .ck{border-color:var(--cl);box-shadow:0 0 0 3px var(--cls)}
  .cl-st.c .ck::after{content:'';width:6px;height:6px;border-radius:50%;background:var(--cl);animation:clpulse 1.2s infinite}
  .cl-st.you .ck{background:var(--wa);border-color:var(--wa)}
  .cl-st.p{color:var(--mu)} .cl-st small{display:block;color:var(--mu);font-size:11.5px}
  .cl-say{background:var(--cls);border:1px solid var(--clb);border-radius:9px;padding:8px 10px;font-size:12.5px;line-height:1.5}
  .cl-say b{color:var(--cl);font-weight:600}
  .cl-say.voce{background:var(--was);border-color:rgba(227,179,65,.45)}
  .cl-say.sistema{background:var(--s2);border-color:var(--bd);color:var(--mu);font-size:11.5px;word-break:break-all}
  .field.cl-lit,.petri-qa.cl-lit{background:var(--cls);box-shadow:0 0 0 1.5px var(--cl);border-radius:8px;position:relative;transition:box-shadow .25s,background .25s}
  .field.cl-lit::after,.petri-qa.cl-lit::after{content:'Claude';position:absolute;right:8px;top:4px;font-size:10.5px;font-weight:600;color:var(--cl)}
  .cl-req{position:fixed;right:16px;top:64px;width:420px;max-height:calc(100vh - 100px);display:flex;flex-direction:column;background:var(--s1);border:1px solid var(--clb);border-radius:14px;box-shadow:0 24px 64px rgba(0,0,0,.6);z-index:70;overflow:hidden}
  .cl-req-h{display:flex;gap:10px;padding:16px 16px 10px;align-items:flex-start}
  .cl-req-h .ic{width:30px;height:30px;border-radius:9px;background:var(--cl);color:#1a0b26;display:flex;align-items:center;justify-content:center;flex:none}
  .cl-req-h h3{margin:0 0 3px;font-size:14.5px} .cl-req-h p{margin:0;color:var(--mu);font-size:12px;line-height:1.45}
  .cl-req-b{padding:2px 16px 10px;display:flex;flex-direction:column;gap:8px;overflow:auto}
  .cl-req ol{margin:0;padding-left:18px;display:flex;flex-direction:column;gap:3px;font-size:12.5px;line-height:1.45}
  .cl-box{background:var(--s2);border:1px solid var(--bd);border-radius:9px;padding:9px 11px}
  .cl-req-f{display:flex;gap:8px;padding:12px 16px 16px;border-top:1px solid var(--bd);align-items:center}
  .cl-req-f .sp,.cl-drawer-f .sp{flex:1}
  .cl-tog{display:flex;align-items:center;gap:9px;cursor:pointer;user-select:none;font-size:12px;color:var(--mu)}
  .cl-tog input{display:none}
  .cl-tog .sw{width:28px;height:16px;border-radius:8px;background:var(--s4);position:relative;flex:none}
  .cl-tog .sw::after{content:'';position:absolute;left:2px;top:2px;width:12px;height:12px;border-radius:50%;background:var(--mu);transition:all .15s}
  .cl-tog input:checked+.sw{background:var(--cl)} .cl-tog input:checked+.sw::after{left:14px;background:#1a0b26}
  .cl-chip{display:flex;align-items:center;gap:7px;height:30px;padding:0 10px;border-radius:8px;border:1px solid var(--bd2);background:var(--s2);font-weight:500;white-space:nowrap;flex:none}
  .cl-chip.on{border-color:var(--clb);background:var(--cls);color:var(--cl)}
  .cl-chip .n{background:var(--cl);color:#1a0b26;border-radius:9px;font-size:11px;padding:0 6px;font-weight:600}
  .cl-lock{position:fixed;z-index:90;width:280px;background:var(--s1);border:1px solid var(--clb);border-radius:10px;padding:12px;box-shadow:0 16px 40px rgba(0,0,0,.55);font-size:12.5px;line-height:1.5}
  .cl-lock b{color:var(--cl)}
  .cl-scrim{position:fixed;inset:0;background:rgba(0,0,0,.45);z-index:65;display:flex}
  .cl-drawer{margin-left:auto;width:460px;max-width:94vw;height:100%;background:var(--s1);border-left:1px solid var(--bd2);display:flex;flex-direction:column}
  .cl-drawer-h{padding:18px 18px 12px;border-bottom:1px solid var(--bd);display:flex;gap:10px;align-items:flex-start}
  .cl-drawer-h h3{margin:0 0 3px;font-size:15px} .cl-drawer-h p{margin:0;color:var(--mu);font-size:12px;line-height:1.45;word-break:break-all}
  .cl-drawer-b{padding:14px 18px;overflow-y:auto;flex:1;display:flex;flex-direction:column;gap:10px}
  .cl-drawer-b .lbl{font-size:10.5px;color:var(--mu2);text-transform:uppercase;letter-spacing:.07em}
  .cl-qi{display:flex;gap:10px;align-items:flex-start;background:var(--s2);border:1px solid var(--bd);border-radius:9px;padding:10px 11px}
  .cl-qi.cur{border-color:var(--clb);background:var(--cls)}
  .cl-qi .cl-dot{margin-top:5px}
  .cl-qi .m{flex:1;min-width:0;display:flex;flex-direction:column;gap:2px} .cl-qi .m b{font-weight:600} .cl-qi .m small{color:var(--mu);font-size:11.5px;line-height:1.45}
  .cl-qi .n{color:var(--mu2);font-size:11px;width:18px;text-align:center;margin-top:2px}
  .cl-drawer-f{padding:12px 18px;border-top:1px solid var(--bd);display:flex;gap:8px;align-items:center}
  `;
  document.head.appendChild(st);
})();
