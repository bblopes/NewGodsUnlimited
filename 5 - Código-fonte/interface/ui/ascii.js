// V12.0.0 — Arena ASCII.
// Desenha a arena em caracteres coloridos no mesmo canvas, com a mesma câmera
// do app.js (toScreen/toWorld continuam valendo para clique, dica e ferramentas).
// Só leitura: recebe o frame e não manda nada para o motor.
(function () {
  'use strict';
  const FS = 12, LH = 14;
  const FONT = FS + 'px "Cascadia Mono", Consolas, "DejaVu Sans Mono", "Courier New", monospace';
  // Raio da célula de 1000 de energia no motor: 14 · √(1 + 3·1000/2000) ≈ 22,1.
  const REF_R = 14 * Math.sqrt(2.5);
  // Nível de detalhe: raio, em linhas, da célula de 1000 (6 linhas = 1×).
  const LEVELS = [
    { max: 2.25, name: '0,25×' }, { max: 4.5, name: '0,5×' }, { max: 9, name: '1×' },
    { max: 18, name: '2×' }, { max: Infinity, name: '4×' },
  ];
  const WALL = 0x6b7178, FITO = 0x8cd28c, COLONY = 0x5ea83a, BIO = 0xa6703c, BIO_T = 0x7a4e28, DIM = 0x4a4f55, RED = 0xe5686b;
  const FLOWC = 0x7d8894;
  // Modo químico (V12.0.1): cor do químico no fundo e cor de contraste nas células.
  const CHEM_RGB = { PF: [110, 205, 120] }, CHEM_OTHER = [190, 140, 240];
  const CONTRAST = { PG: 0xffffff, PF: 0xff4fd8 }, CONTRAST_OTHER = 0xffd23f, CHEM_FITO = 0x9aa3ab, CHEM_BIO = 0x8f8478;
  const C = s => s.charCodeAt(0);
  const G_BLOCK = 0x2588, G_SPACE = 32;

  let CW = 7.2, CH = LH, DPR = 0, SW = 8, SH = 14;
  const atlas = document.createElement('canvas'), actx = atlas.getContext('2d');
  const SLOTS_X = 64;
  let cap = 0, slots = new Map();

  function setup() {
    const d = window.devicePixelRatio || 1;
    if (d === DPR) return;
    DPR = d;
    actx.setTransform(1, 0, 0, 1, 0, 0); actx.font = FONT;
    CW = Math.max(5, actx.measureText('M').width); CH = LH;
    SW = Math.ceil(CW * d); SH = Math.ceil(CH * d);
    resetAtlas(1024);
  }
  function resetAtlas(n) {
    cap = n; slots = new Map();
    atlas.width = SLOTS_X * SW; atlas.height = Math.ceil(n / SLOTS_X) * SH;
    actx.setTransform(DPR, 0, 0, DPR, 0, 0);
    actx.font = FONT; actx.textBaseline = 'middle'; actx.textAlign = 'center';
  }
  const hex = rgb => '#' + (rgb & 0xFFFFFF).toString(16).padStart(6, '0');
  // Cada par (caractere, cor) é desenhado uma vez no atlas e depois só copiado.
  function slot(code, rgb) {
    const key = code * 16777216 + (rgb & 0xFFFFFF);
    let s = slots.get(key);
    if (s !== undefined) return s;
    if (slots.size >= cap) resetAtlas(cap >= 8192 ? 1024 : cap * 2);
    s = slots.size; slots.set(key, s);
    const x = (s % SLOTS_X) * SW / DPR, y = Math.floor(s / SLOTS_X) * SH / DPR;
    actx.fillStyle = hex(rgb);
    if (code === G_BLOCK) actx.fillRect(x, y, SW / DPR, SH / DPR);
    else actx.fillText(String.fromCharCode(code), x + CW / 2, y + CH / 2 + 0.5);
    return s;
  }

  let N = 0, glyph = new Uint16Array(0), fg = new Uint32Array(0), bg = new Int32Array(0), cnt = new Uint16Array(0), colf = new Uint8Array(0);
  let cols = 0, rows = 0;
  function ensure(n) {
    if (n <= glyph.length) return;
    glyph = new Uint16Array(n); fg = new Uint32Array(n); bg = new Int32Array(n); cnt = new Uint16Array(n); colf = new Uint8Array(n);
  }
  function put(i, j, code, rgb, b) {
    if (i < 0 || j < 0 || i >= cols || j >= rows) return;
    const k = j * cols + i; glyph[k] = code; fg[k] = rgb; if (b !== undefined) bg[k] = b;
  }
  function text(i, j, str, rgb, b) { for (let n = 0; n < str.length; n++) put(i + n, j, str.charCodeAt(n), rgb, b); }
  const darken = rgb => (((rgb >> 16 & 255) * 0.22) << 16) | (((rgb >> 8 & 255) * 0.22) << 8) | ((rgb & 255) * 0.22);
  const ARROWS = [C('>'), C('\\'), C('v'), C('/'), C('<'), C('\\'), C('^'), C('/')];
  const arrow = a => ARROWS[Math.round(((a % 6.2832) + 6.2832) % 6.2832 / 0.7854) % 8];

  // Disco de caracteres. Centro e raio em pixels de tela.
  // mode 0: borda # e corpo o (pouco detalhe); 1: # o : (detalhe cheio);
  // 2: fito (% e ,); 3: biomassa (O e .).
  function disc(sx, sy, rpx, rgb, back, mode) {
    const j0 = Math.max(0, Math.floor((sy - rpx) / CH)), j1 = Math.min(rows - 1, Math.floor((sy + rpx) / CH));
    const i0 = Math.max(0, Math.floor((sx - rpx) / CW)), i1 = Math.min(cols - 1, Math.floor((sx + rpx) / CW));
    for (let j = j0; j <= j1; j++) {
      const dy = ((j + 0.5) * CH - sy) / rpx;
      for (let i = i0; i <= i1; i++) {
        const dx = ((i + 0.5) * CW - sx) / rpx, d = Math.sqrt(dx * dx + dy * dy);
        if (d > 1) continue;
        let g;
        if (mode === 0) g = d > 0.7 ? 35 : 111;
        else if (mode === 2) g = d > 0.6 ? 37 : 44;
        else if (mode === 3) g = d > 0.6 ? 79 : 46;
        else g = d > 0.85 ? 35 : d > 0.6 ? 111 : d > 0.3 ? 58 : G_SPACE;
        const k = j * cols + i; glyph[k] = g; fg[k] = rgb; if (back !== undefined) bg[k] = back;
      }
    }
  }

  const parseHex = h => { const m = /^#?([0-9a-f]{6})$/i.exec((h || '').trim()); const v = m ? parseInt(m[1], 16) : 0x121518; return [v >> 16 & 255, v >> 8 & 255, v & 255]; };
  // Mistura e arredonda (passos de 4) para o fundo formar faixas de cor iguais.
  const mix = (a, b, t) => { const r = (a[0] + (b[0] - a[0]) * t) & ~3, g = (a[1] + (b[1] - a[1]) * t) & ~3, c = (a[2] + (b[2] - a[2]) * t) & ~3; return r << 16 | g << 8 | c; };
  function hueRgb(h) {
    const f = n => { const k = (n + h * 12) % 12; return Math.round(255 * (0.5 - 0.5 * Math.max(-1, Math.min(k - 3, 9 - k, 1)))); };
    return [f(0), f(8), f(4)];
  }
  function chemValue(L, wx, wy, W, H) {
    const fx = Math.max(0, Math.min(L.width - 1.001, wx / W * L.width - 0.5)), fy = Math.max(0, Math.min(L.height - 1.001, wy / H * L.height - 0.5));
    const x0 = fx | 0, y0 = fy | 0, tx = fx - x0, ty = fy - y0, v = L.values, w = L.width;
    const a = v[y0 * w + x0], b = v[y0 * w + x0 + 1], c = v[(y0 + 1) * w + x0], d = v[(y0 + 1) * w + x0 + 1];
    return ((a * (1 - tx) + b * tx) * (1 - ty) + (c * (1 - tx) + d * tx) * ty) / 255;
  }
  let flowRef = null, flowGrid = null;
  const FCOLS = 48, FROWS = 27;
  function flowLookup(v, W, H) {
    if (v === flowRef) return flowGrid;
    const g = new Float32Array(FCOLS * FROWS * 2).fill(NaN);
    for (let i = 0; i + 3 < v.length; i += 4) {
      const c = Math.min(FCOLS - 1, Math.floor(v[i] / W * FCOLS)), r = Math.min(FROWS - 1, Math.floor(v[i + 1] / H * FROWS));
      g[(r * FCOLS + c) * 2] = v[i + 2]; g[(r * FCOLS + c) * 2 + 1] = v[i + 3];
    }
    flowRef = v; flowGrid = g; return g;
  }

  function levelOf(s) {
    const ry = REF_R * s / LH;
    for (let n = 0; n < LEVELS.length; n++) if (ry < LEVELS[n].max) return n;
    return LEVELS.length - 1;
  }

  const heading = new Map(), lastPos = new Map();
  let lastTick = -1;
  function updateHeadings(F) {
    if (F.tick === lastTick) return;
    lastTick = F.tick;
    const seen = new Set();
    for (let i = 0; i < F.ids.length; i++) {
      const id = F.ids[i], x = F.xs[i], y = F.ys[i], p = lastPos.get(id);
      if (p) { const dx = x - p[0], dy = y - p[1]; if (dx * dx + dy * dy > 0.01) heading.set(id, Math.atan2(dy, dx)); }
      lastPos.set(id, [x, y]); seen.add(id);
    }
    if (lastPos.size > seen.size * 2 + 64) for (const id of lastPos.keys()) if (!seen.has(id)) { lastPos.delete(id); heading.delete(id); }
  }

  // o: { ctx, cw, ch, F, view, W, H, isWallAt, selected, layers, detail }
  function draw(o) {
    setup();
    const { ctx, F, view } = o, s = view.s, ox = view.ox, oy = view.oy;
    cols = Math.ceil(o.cw / CW); rows = Math.ceil(o.ch / CH); N = cols * rows;
    ensure(N); glyph.fill(G_SPACE, 0, N); bg.fill(-1, 0, N);
    const lvl = levelOf(s);
    const blink = (performance.now() / 450 | 0) % 2 === 0;
    const sxOf = x => ox + x * s, syOf = y => oy + y * s;

    const chemL = o.chem && o.chem.layer && o.chem.layer.values && o.chem.layer.values.length ? o.chem.layer : null;
    const chemSel = chemL ? o.chem.sel : null;
    const contrast = chemL ? (CONTRAST[chemSel] ?? CONTRAST_OTHER) : 0;
    // fundo de cada caractere: modo químico ou intensidade da luz
    if (chemL || o.light) {
      const arena = parseHex(o.arenaBg), base = chemL ? (chemSel === 'PG' ? null : CHEM_RGB[chemSel] || CHEM_OTHER) : null;
      const hue = chemL && chemL.hue && chemL.hue.length === chemL.values.length ? chemL.hue : null;
      const ja = Math.max(0, Math.floor(oy / CH)), jb = Math.min(rows - 1, Math.floor((oy + o.H * s) / CH));
      const ia = Math.max(0, Math.floor(ox / CW)), ib = Math.min(cols - 1, Math.floor((ox + o.W * s) / CW));
      for (let j = ja; j <= jb; j++) {
        const wy = ((j + 0.5) * CH - oy) / s; if (wy < 0 || wy > o.H) continue;
        for (let i = ia; i <= ib; i++) {
          const wx = ((i + 0.5) * CW - ox) / s; if (wx < 0 || wx > o.W) continue;
          const k = j * cols + i;
          if (chemL) {
            const v = chemValue(chemL, wx, wy, o.W, o.H); if (v < 0.02) continue;
            let col = base;
            if (!col) { const hx = Math.min(chemL.width - 1, wx / o.W * chemL.width | 0), hy = Math.min(chemL.height - 1, wy / o.H * chemL.height | 0); col = hue ? hueRgb(hue[hy * chemL.width + hx] / 255) : [90, 169, 230]; }
            bg[k] = mix(arena, col, Math.min(1, v) * 0.55);
          } else bg[k] = mix(arena, o.light(wx, wy), 0.35);
        }
      }
    }

    // paredes
    if (o.isWallAt) {
      const ja = Math.max(0, Math.floor(oy / CH)), jb = Math.min(rows - 1, Math.floor((oy + o.H * s) / CH));
      const ia = Math.max(0, Math.floor(ox / CW)), ib = Math.min(cols - 1, Math.floor((ox + o.W * s) / CW));
      for (let j = ja; j <= jb; j++) {
        const wy = ((j + 0.5) * CH - oy) / s; if (wy < 0 || wy > o.H) continue;
        for (let i = ia; i <= ib; i++) {
          const wx = ((i + 0.5) * CW - ox) / s; if (wx < 0 || wx > o.W) continue;
          if (o.isWallAt(wx, wy)) { const k = j * cols + i; glyph[k] = G_BLOCK; fg[k] = WALL; }
        }
      }
    }

    // corrente: setas em grade esparsa, tamanho visual fixo
    if (o.flow && o.flow.length) {
      const g = flowLookup(o.flow, o.W, o.H);
      for (let j = 1; j < rows; j += 3) {
        const wy = ((j + 0.5) * CH - oy) / s; if (wy < 0 || wy >= o.H) continue;
        for (let i = 3; i < cols; i += 6) {
          const wx = ((i + 0.5) * CW - ox) / s; if (wx < 0 || wx >= o.W) continue;
          const k = j * cols + i; if (glyph[k] !== G_SPACE) continue;
          const q = (Math.min(FROWS - 1, wy / o.H * FROWS | 0) * FCOLS + Math.min(FCOLS - 1, wx / o.W * FCOLS | 0)) * 2;
          const vx = g[q], vy = g[q + 1]; if (!(vx * vx + vy * vy > 0.0025)) continue;
          glyph[k] = arrow(Math.atan2(vy, vx)); fg[k] = FLOWC;
        }
      }
    }

    // fitoplâncton
    const food = F.food || [], style = F.food_style, fcol = F.food_colony;
    const rfPx = 5 * s;
    if (rfPx / CH < 1.6) {
      cnt.fill(0, 0, N); colf.fill(0, 0, N);
      for (let n = 0, m = 0; n < food.length; n += 2, m++) {
        const i = Math.floor(sxOf(food[n]) / CW), j = Math.floor(syOf(food[n + 1]) / CH);
        if (i < 0 || j < 0 || i >= cols || j >= rows) continue;
        const k = j * cols + i; if (glyph[k] === G_BLOCK) continue;
        cnt[k]++;
        const inCol = fcol && fcol.length && fcol[m];
        if (inCol) colf[k] = 1;
        fg[k] = chemL ? CHEM_FITO : style && style.length ? (style[m] & 0xFFFFFF) : (inCol ? COLONY : FITO);
      }
      for (let k = 0; k < N; k++) {
        const n = cnt[k]; if (!n) continue;
        glyph[k] = colf[k] ? 37 : n >= 4 ? 37 : n >= 2 ? 58 : 44;
      }
    } else {
      for (let n = 0, m = 0; n < food.length; n += 2, m++) {
        const sx = sxOf(food[n]), sy = syOf(food[n + 1]);
        if (sx < -rfPx || sy < -rfPx || sx > o.cw + rfPx || sy > o.ch + rfPx) continue;
        const inCol = fcol && fcol.length && fcol[m];
        disc(sx, sy, rfPx, chemL ? CHEM_FITO : style && style.length ? (style[m] & 0xFFFFFF) : (inCol ? COLONY : FITO), undefined, 2);
      }
    }

    // biomassa
    const bio = F.biomass;
    if (bio && bio.length && (!o.layers || o.layers.biomass !== false)) {
      const trapped = F.biomass_trapped || [];
      for (let k = 0, n = 0; k < bio.length; k += 3, n++) {
        const sx = sxOf(bio[k]), sy = syOf(bio[k + 1]), r = bio[k + 2] * s, c = chemL ? CHEM_BIO : trapped[n] ? BIO_T : BIO;
        if (sx < -r || sy < -r || sx > o.cw + r || sy > o.ch + r) continue;
        if (r / CH < 1.3) put(Math.floor(sx / CW), Math.floor(sy / CH), 111, c);
        else disc(sx, sy, r, c, undefined, 3);
      }
    }

    // cones dos sensores: anel pontilhado no alcance (no selecionado, mais forte e com raios)
    if (o.layers && o.layers.cones && F.ranges) {
      for (let i = 0; i < F.ids.length; i++) {
        const R = F.ranges[i] * s; if (R < CW * 2) continue;
        const sx = sxOf(F.xs[i]), sy = syOf(F.ys[i]);
        if (sx < -R || sy < -R || sx > o.cw + R || sy > o.ch + R) continue;
        const isSel = F.ids[i] === o.selected;
        const col = chemL ? contrast : (F.lineage_mask && F.lineage_mask.length === F.ids.length && !F.lineage_mask[i] ? DIM : (F.colors[i] & 0xFFFFFF));
        const n = Math.max(12, Math.min(720, Math.round(6.2832 * R / (CW * (isSel ? 1.5 : 3)))));
        for (let t = 0; t < n; t++) {
          const a = t / n * 6.2832, ii = Math.floor((sx + Math.cos(a) * R) / CW), jj = Math.floor((sy + Math.sin(a) * R) / CH);
          if (ii < 0 || jj < 0 || ii >= cols || jj >= rows) continue;
          const k = jj * cols + ii; if (glyph[k] === G_SPACE) { glyph[k] = 0xb7; fg[k] = col; }
        }
        if (isSel) for (let q = 0; q < 4; q++) {
          const a = 0.7854 + q * 1.5708, steps = Math.round(R / (CH * 0.9));
          for (let t = 2; t < steps; t += 2) {
            const ii = Math.floor((sx + Math.cos(a) * t * CH * 0.9) / CW), jj = Math.floor((sy + Math.sin(a) * t * CH * 0.9) / CH);
            if (ii < 0 || jj < 0 || ii >= cols || jj >= rows) continue;
            const k = jj * cols + ii; if (glyph[k] === G_SPACE) { glyph[k] = 58; fg[k] = col; }
          }
        }
      }
    }

    // células
    updateHeadings(F);
    const mask = F.lineage_mask && F.lineage_mask.length === F.ids.length ? F.lineage_mask : null;
    const ecap = F.energy_capacity || 0;
    let selDraw = null;
    for (let i = 0; i < F.ids.length; i++) {
      const sx = sxOf(F.xs[i]), sy = syOf(F.ys[i]), r = F.radii[i] * s;
      if (sx < -r - 40 || sy < -r - 40 || sx > o.cw + r + 40 || sy > o.ch + r + 40) continue;
      const id = F.ids[i], isSel = id === o.selected;
      const col = chemL ? contrast : mask && !mask[i] ? DIM : (F.colors[i] & 0xFFFFFF);
      const f = isSel ? darken(col) : col, b = isSel ? col : undefined;
      const ci = Math.floor(sx / CW), cj = Math.floor(sy / CH), ry = r / CH, rx = r / CW;
      if (ry < 1.3) {
        put(ci, cj, 64, f, b);
        if (o.layers && o.layers.conflicts && F.crowded[i]) put(ci, cj - 1, 33, RED);
        if (isSel) selDraw = { ci, cj, ry: 0.5, rx: 0.5, col };
        continue;
      }
      disc(sx, sy, r, f, b, lvl <= 1 || ry < 3 ? 0 : 1);
      if (lvl >= 2 && ry >= 2.5) {
        const e = String(Math.round(F.energies[i]));
        if (e.length <= rx * 2 - 1) text(Math.round(ci - (e.length - 1) / 2), cj, e, f, b);
      }
      if (lvl >= 3) {
        const lab = '#' + id;
        if (lab.length <= rx * 2 - 1) text(Math.round(ci - (lab.length - 1) / 2), cj + 1, lab, f, b);
        const h = heading.get(id);
        if (h !== undefined) put(Math.floor((sx + Math.cos(h) * (r + CW * 1.5)) / CW), Math.floor((sy + Math.sin(h) * (r + CH * 0.8)) / CH), arrow(h), col);
      }
      if (lvl >= 4 && ecap > 0 && rx >= 8) {
        const fr = Math.max(0, Math.min(1, F.energies[i] / ecap)), w = 10, on = Math.round(fr * w);
        text(ci - 6, cj + 3, '[' + '='.repeat(on) + ' '.repeat(w - on) + ']', f, b);
      }
      if (isSel) {
        selDraw = { ci, cj, ry, rx, col };
        const d = o.detail;
        if (lvl >= 4 && d && d.id === id) {
          const age = 'idade ' + d.age + '/' + d.max_age;
          if (age.length <= rx * 2 - 1) text(Math.round(ci - (age.length - 1) / 2), cj - 2, age, f, b);
          // neurônios reais da célula selecionada: * ativo, · parado
          const act = d.active || [], L = Math.min(act.length, 24);
          for (let n = 0; n < L; n++) {
            const a = n / L * 6.2832 - 1.5708;
            const ni = Math.floor((sx + Math.cos(a) * r * 0.55) / CW), nj = Math.floor((sy + Math.sin(a) * r * 0.55) / CH);
            if (nj === cj || nj === cj + 1 || nj === cj - 2) continue;
            put(ni, nj, act[n] ? 42 : 0xb7, f, b);
          }
        }
      }
      if (o.layers && o.layers.conflicts && F.crowded[i]) put(ci, Math.floor((sy - r) / CH) - 1, 33, RED);
    }
    if (selDraw && blink) {
      const { ci, cj, ry, rx, col } = selDraw;
      for (let j = Math.floor(cj - ry); j <= Math.ceil(cj + ry); j++) {
        put(Math.floor(ci - rx) - 2, j, 91, col); put(Math.ceil(ci + rx) + 2, j, 93, col);
      }
    }

    // pintura: fundos em faixas, depois os caracteres copiados do atlas
    for (let j = 0; j < rows; j++) {
      let run = -1, start = 0;
      for (let i = 0; i <= cols; i++) {
        const c = i < cols ? bg[j * cols + i] : -1;
        if (c !== run) {
          if (run >= 0) { ctx.fillStyle = hex(run); ctx.fillRect(start * CW, j * CH, (i - start) * CW + 0.5, CH); }
          run = c; start = i;
        }
      }
    }
    const dw = SW / DPR, dh = SH / DPR;
    for (let j = 0; j < rows; j++) {
      for (let i = 0; i < cols; i++) {
        const k = j * cols + i, g = glyph[k];
        if (g === G_SPACE) continue;
        const sl = slot(g, fg[k]);
        ctx.drawImage(atlas, (sl % SLOTS_X) * SW, Math.floor(sl / SLOTS_X) * SH, SW, SH, i * CW, j * CH, dw, dh);
      }
    }
    return LEVELS[lvl].name;
  }

  // Zoom da roda no modo ASCII: para exatamente nos níveis (1× = célula de 1000
  // com 6 linhas de raio), dobrando a cada passo; abaixo de 0,25× continua
  // dobrando até o mundo inteiro (cam.zoom = 1).
  const S1 = 6 * LH / REF_R;
  function nextZoom(zoom, fit, dir) {
    const s = fit * zoom, k = Math.log2(s / S1);
    const target = dir > 0 ? Math.floor(k + 1e-6) + 1 : Math.ceil(k - 1e-6) - 1;
    const z = S1 * Math.pow(2, Math.min(2, target)) / fit;
    return Math.max(1, z);
  }
  window.NGU_ASCII = { draw, levelOf, levelName: s => LEVELS[levelOf(s)].name, nextZoom, REF_R, LH };
})();
