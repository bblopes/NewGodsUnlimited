//! V8.0.0 — Protocolo de pressão: ciclos controlados de estabilidade.
//!
//! A simulação é amostrada a cada [`AMOSTRA_TICKS`] ticks (em ticks fixos, para
//! que a mesma seed dê o mesmo resultado). As amostras formam janelas de
//! `janela` ticks; de cada janela guardamos a mediana de células e de fitos.
//! A simulação está **estável** quando as últimas `janelas` medianas ficam a
//! no máximo `tolerancia` da mediana delas, com pelo menos `min_celulas`
//! células e sem mudança manual de parâmetro nas últimas `quietas` janelas.
//! (Regra calibrada em 6 gravações de 22/11 a 29/11/2026.)
//!
//! Só dois estados: **aguardando estabilidade** (sol normal) e **sol
//! desligado**. Estável → desliga o sol; quando sobra `sobrevivem` dos fitos
//! que havia no desligamento (ou as células caem ao freio), religa e volta a
//! aguardar, com as janelas zeradas.

use std::collections::VecDeque;

use serde::Serialize;

pub const AMOSTRA_TICKS: u64 = 500;
const MAX_CORTES: usize = 500;

#[derive(Clone, Copy, Debug)]
pub struct Regras {
    pub janela: u64,
    pub janelas: usize,
    pub tolerancia: f32,
    pub min_celulas: f32,
    pub quietas: usize,
    pub sobrevivem: f32,
    pub freio: usize,
}

#[derive(Clone, Serialize, Default)]
pub struct Corte {
    pub numero: u32,
    pub tick: u64,
    /// Relógio de parede (ms desde 1970), para a interface mostrar o horário.
    pub unix_ms: u64,
    pub celulas: usize,
    pub fitos: usize,
    pub alvo_fitos: usize,
    pub fim_tick: Option<u64>,
    pub fitos_fim: usize,
    pub celulas_min: usize,
    pub motivo_fim: String,
}

#[derive(Clone, Serialize, Default)]
pub struct PressaoInfo {
    pub ligado: bool,
    /// "aguardando" ou "sol_desligado".
    pub estado: String,
    pub estavel: bool,
    pub janelas_ok: usize,
    pub janelas_exigidas: usize,
    /// Fração da janela atual já coletada (0–1).
    pub progresso_janela: f32,
    pub desvio_celulas: f32,
    pub desvio_fitos: f32,
    pub mediana_celulas: f32,
    pub mediana_fitos: f32,
    /// V8.0.2: mediana de células da última janela fechada (é ela que a regra
    /// de população mínima usa) e a população agora.
    pub ultima_celulas: f32,
    pub celulas_agora: usize,
    /// Janelas fechadas desde o último zeramento.
    pub janelas_coletadas: usize,
    pub quieto: bool,
    pub fitos_no_corte: usize,
    pub alvo_fitos: usize,
    pub cortes: Vec<Corte>,
}

pub enum Acao {
    Desligar,
    Religar(String),
}

pub struct Pressao {
    amostras_c: Vec<u32>,
    amostras_f: Vec<u32>,
    inicio_janela: u64,
    medianas: VecDeque<(f32, f32)>,
    ultimo_manual: u64,
    pub sol_desligado: bool,
    fitos_no_corte: usize,
    pub cortes: Vec<Corte>,
    ultimo: (bool, usize, f32, f32, f32, f32, bool),
    celulas_agora: usize,
}

fn mediana(v: &mut [f32]) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) * 0.5 }
}

fn agora_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl Pressao {
    pub fn new(tick: u64) -> Self {
        Self {
            amostras_c: Vec::new(),
            amostras_f: Vec::new(),
            inicio_janela: tick,
            medianas: VecDeque::new(),
            ultimo_manual: tick,
            sol_desligado: false,
            fitos_no_corte: 0,
            cortes: Vec::new(),
            ultimo: (false, 0, 0.0, 0.0, 0.0, 0.0, false),
            celulas_agora: 0,
        }
    }

    /// Run nova ou carregada: esquece tudo.
    pub fn reiniciar(&mut self, tick: u64) {
        *self = Self::new(tick);
    }

    /// Mudança manual de parâmetro (fora do próprio protocolo).
    pub fn mudanca_manual(&mut self, tick: u64) {
        self.ultimo_manual = tick;
    }

    fn zerar_janelas(&mut self, tick: u64) {
        self.amostras_c.clear();
        self.amostras_f.clear();
        self.medianas.clear();
        self.inicio_janela = tick;
    }

    /// Chamado a cada [`AMOSTRA_TICKS`] ticks.
    pub fn amostra(&mut self, tick: u64, celulas: usize, fitos: usize, regras: &Regras, ligado: bool) -> Option<Acao> {
        self.celulas_agora = celulas;
        if self.sol_desligado {
            if let Some(c) = self.cortes.last_mut() {
                c.celulas_min = c.celulas_min.min(celulas);
            }
            let motivo = if !ligado {
                Some("protocolo desligado")
            } else if fitos <= self.alvo(regras) {
                Some("fitos")
            } else if celulas <= regras.freio {
                Some("freio")
            } else {
                None
            };
            if let Some(m) = motivo {
                self.sol_desligado = false;
                if let Some(c) = self.cortes.last_mut() {
                    c.fim_tick = Some(tick);
                    c.fitos_fim = fitos;
                    c.motivo_fim = m.to_owned();
                }
                self.zerar_janelas(tick);
                return Some(Acao::Religar(m.to_owned()));
            }
            return None;
        }

        // V8.0.2: extinção apaga o histórico. Sem isso, as janelas com 0
        // células ficavam valendo por até `janelas` janelas depois que a
        // população voltava, e o painel mostrava população 0.
        if celulas == 0 {
            if !self.medianas.is_empty() || !self.amostras_c.is_empty() {
                self.zerar_janelas(tick);
            }
            self.inicio_janela = tick;
            self.avaliar(tick, regras);
            return None;
        }
        self.amostras_c.push(celulas as u32);
        self.amostras_f.push(fitos as u32);
        if tick.saturating_sub(self.inicio_janela) >= regras.janela.max(AMOSTRA_TICKS) {
            let mut c: Vec<f32> = self.amostras_c.iter().map(|&x| x as f32).collect();
            let mut f: Vec<f32> = self.amostras_f.iter().map(|&x| x as f32).collect();
            self.medianas.push_back((mediana(&mut c), mediana(&mut f)));
            while self.medianas.len() > regras.janelas.max(1) {
                self.medianas.pop_front();
            }
            self.amostras_c.clear();
            self.amostras_f.clear();
            self.inicio_janela = tick;
        }

        let estavel = self.avaliar(tick, regras);
        if ligado && estavel {
            self.sol_desligado = true;
            self.fitos_no_corte = fitos;
            let alvo = self.alvo(regras);
            if self.cortes.len() >= MAX_CORTES {
                self.cortes.remove(0);
            }
            self.cortes.push(Corte {
                numero: self.cortes.last().map(|c| c.numero + 1).unwrap_or(1),
                tick,
                unix_ms: agora_ms(),
                celulas,
                fitos,
                alvo_fitos: alvo,
                fim_tick: None,
                fitos_fim: 0,
                celulas_min: celulas,
                motivo_fim: String::new(),
            });
            return Some(Acao::Desligar);
        }
        None
    }

    fn alvo(&self, regras: &Regras) -> usize {
        (self.fitos_no_corte as f32 * regras.sobrevivem.clamp(0.0, 1.0)).floor() as usize
    }

    fn avaliar(&mut self, tick: u64, regras: &Regras) -> bool {
        let quieto = tick.saturating_sub(self.ultimo_manual) >= regras.janela * regras.quietas as u64;
        let n = self.medianas.len();
        if n == 0 {
            self.ultimo = (false, 0, 0.0, 0.0, 0.0, 0.0, quieto);
            return false;
        }
        let mut cs: Vec<f32> = self.medianas.iter().map(|m| m.0).collect();
        let mut fs: Vec<f32> = self.medianas.iter().map(|m| m.1).collect();
        let rc = mediana(&mut cs);
        let rf = mediana(&mut fs);
        let dc = self.medianas.iter().map(|m| (m.0 - rc).abs() / rc.max(1.0)).fold(0.0f32, f32::max);
        let df = self.medianas.iter().map(|m| (m.1 - rf).abs() / rf.max(1.0)).fold(0.0f32, f32::max);
        // Janelas seguidas (das mais novas para trás) dentro da tolerância.
        let mut ok = 0;
        for m in self.medianas.iter().rev() {
            if (m.0 - rc).abs() / rc.max(1.0) < regras.tolerancia && (m.1 - rf).abs() / rf.max(1.0) < regras.tolerancia {
                ok += 1;
            } else {
                break;
            }
        }
        let ultima = self.medianas.back().map(|m| m.0).unwrap_or(0.0);
        let estavel = n >= regras.janelas
            && dc < regras.tolerancia
            && df < regras.tolerancia
            && ultima >= regras.min_celulas
            && quieto;
        self.ultimo = (estavel, ok, dc, df, rc, rf, quieto);
        estavel
    }

    pub fn info(&self, tick: u64, regras: &Regras, ligado: bool) -> PressaoInfo {
        let (estavel, ok, dc, df, rc, rf, quieto) = self.ultimo;
        PressaoInfo {
            ligado,
            estado: if self.sol_desligado { "sol_desligado" } else { "aguardando" }.to_owned(),
            estavel,
            janelas_ok: ok,
            janelas_exigidas: regras.janelas,
            progresso_janela: (tick.saturating_sub(self.inicio_janela) as f32 / regras.janela.max(1) as f32).clamp(0.0, 1.0),
            desvio_celulas: dc,
            desvio_fitos: df,
            mediana_celulas: rc,
            mediana_fitos: rf,
            ultima_celulas: self.medianas.back().map(|m| m.0).unwrap_or(0.0),
            celulas_agora: self.celulas_agora,
            janelas_coletadas: self.medianas.len(),
            quieto,
            fitos_no_corte: if self.sol_desligado { self.fitos_no_corte } else { 0 },
            alvo_fitos: if self.sol_desligado { self.alvo(regras) } else { 0 },
            cortes: self.cortes.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extincao_zera_as_janelas_e_a_populacao_volta_a_contar() {
        let regras = Regras { janela: 1_000, janelas: 4, tolerancia: 0.25, min_celulas: 20.0, quietas: 0, sobrevivem: 0.5, freio: 10 };
        let mut p = Pressao::new(0);
        let mut t = 0;
        for _ in 0..20 { t += AMOSTRA_TICKS; p.amostra(t, 0, 1000, &regras, true); }
        assert_eq!(p.info(t, &regras, true).janelas_coletadas, 0);
        for _ in 0..4 { t += AMOSTRA_TICKS; p.amostra(t, 50, 1000, &regras, true); }
        let info = p.info(t, &regras, true);
        assert_eq!(info.celulas_agora, 50);
        assert!(info.ultima_celulas >= 50.0);
    }

    fn regras() -> Regras {
        Regras { janela: 10_000, janelas: 4, tolerancia: 0.25, min_celulas: 20.0, quietas: 2, sobrevivem: 0.5, freio: 10 }
    }

    #[test]
    fn ciclo_estavel_desliga_e_religa() {
        let r = regras();
        let mut p = Pressao::new(0);
        let mut tick = 0;
        let mut desligou = None;
        while tick < 200_000 {
            tick += AMOSTRA_TICKS;
            if let Some(Acao::Desligar) = p.amostra(tick, 100, 5_000, &r, true) {
                desligou = Some(tick);
                break;
            }
        }
        let t = desligou.expect("deveria desligar o sol numa simulação constante");
        assert!(t >= 40_000, "precisa de 4 janelas de 10 mil ticks");
        assert!(p.sol_desligado);
        assert!(p.amostra(t + 500, 90, 3_000, &r, true).is_none());
        assert!(matches!(p.amostra(t + 1_000, 90, 2_500, &r, true), Some(Acao::Religar(_))));
        assert!(!p.sol_desligado);
        assert_eq!(p.cortes.len(), 1);
        assert_eq!(p.cortes[0].alvo_fitos, 2_500);
    }

    #[test]
    fn oscilacao_grande_nao_e_estavel() {
        let r = regras();
        let mut p = Pressao::new(0);
        for k in 1..400u64 {
            let c = if (k / 20) % 2 == 0 { 40 } else { 200 };
            assert!(p.amostra(k * AMOSTRA_TICKS, c, 5_000, &r, true).is_none());
        }
    }

    #[test]
    fn mudanca_manual_segura_o_desligamento() {
        let r = regras();
        let mut p = Pressao::new(0);
        let mut tick = 0;
        while tick < 60_000 {
            tick += AMOSTRA_TICKS;
            assert!(p.amostra(tick, 100, 5_000, &r, false).is_none());
        }
        p.mudanca_manual(tick);
        assert!(p.amostra(tick + AMOSTRA_TICKS, 100, 5_000, &r, true).is_none());
    }

    #[test]
    fn freio_religa_o_sol() {
        let r = regras();
        let mut p = Pressao::new(0);
        let mut tick = 0;
        loop {
            tick += AMOSTRA_TICKS;
            if p.amostra(tick, 100, 5_000, &r, true).is_some() {
                break;
            }
        }
        match p.amostra(tick + AMOSTRA_TICKS, 8, 4_900, &r, true) {
            Some(Acao::Religar(m)) => assert_eq!(m, "freio"),
            _ => panic!("freio deveria religar"),
        }
    }
}
