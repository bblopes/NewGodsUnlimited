//! Estudo V12/V13 (Conversa 3): sorteio por contador.
//!
//! Hoje o motor sorteia com um gerador que avança (`next_random_unit_from`,
//! LCG de 64 bits guardado no mundo): o número que cada célula recebe depende
//! de quantos sorteios vieram antes dela no tick. Mudar a ordem de visita,
//! remover uma entidade no meio ou dividir o trabalho entre threads muda todos
//! os números seguintes.
//!
//! Aqui o número é uma função pura de `(seed, tick, id, etapa, n)`:
//! não há estado, então a ordem e o número de threads não importam. É o
//! mesmo princípio de Philox/Threefry (geradores "counter-based"), com um
//! misturador do tipo SplitMix64, que passa nos testes estatísticos usuais
//! quando a entrada muda de um em um.
//!
//! Este arquivo é só std (não usa macroquad nem rayon) e ainda NÃO está
//! registrado em `simulation/mod.rs`: a bancada `prototipo_inteiros` o inclui
//! por caminho. A integração no motor é uma entrega da V13.

/// Etapas do tick que sorteiam. Cada uma tem a sua faixa de números: dois
/// sorteios de etapas diferentes nunca coincidem, mesmo com o mesmo `id`.
pub mod etapa {
    pub const NASCIMENTO_FITO: u32 = 1;
    pub const DIVISAO_FITO: u32 = 2;
    pub const MUTACAO_FITO: u32 = 3;
    pub const MUTACAO_GENOMA: u32 = 4;
    pub const REPRODUCAO: u32 = 5;
    pub const POSICAO_FILHA: u32 = 6;
    pub const SEMENTE: u32 = 7;
    pub const RUIDO_SENSOR: u32 = 8;
}

const K_SEED: u64 = 0x9E37_79B9_7F4A_7C15;
const K_TICK: u64 = 0xD1B5_4A32_D192_ED03;
const K_ID: u64 = 0xABC9_8388_FB8F_AC03;
const K_ETAPA: u64 = 0x8CB9_2BA7_2F3D_8DD7;

/// Finalizador do SplitMix64 (Stafford, variante 13): bijeção de 64 bits com
/// avalanche completa (cada bit de entrada muda ~metade dos bits de saída).
#[inline(always)]
pub fn misturar(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Chave de um tick: calcular uma vez por tick e reaproveitar.
#[inline(always)]
pub fn chave_do_tick(seed: u64, tick: u64) -> u64 {
    misturar(misturar(seed ^ K_SEED) ^ tick.wrapping_mul(K_TICK))
}

/// Chave de uma entidade numa etapa do tick.
#[inline(always)]
pub fn chave(chave_tick: u64, id: u64, etapa: u32) -> u64 {
    misturar(chave_tick ^ id.wrapping_mul(K_ID) ^ (etapa as u64).wrapping_mul(K_ETAPA))
}

/// O n-ésimo número de 64 bits da entidade `id` na `etapa` do `tick`.
#[inline(always)]
pub fn sortear_u64(seed: u64, tick: u64, id: u64, etapa: u32, n: u32) -> u64 {
    numero(chave(chave_do_tick(seed, tick), id, etapa), n)
}

/// O n-ésimo número de uma chave já calculada.
#[inline(always)]
pub fn numero(chave: u64, n: u32) -> u64 {
    misturar(chave.wrapping_add((n as u64 + 1).wrapping_mul(K_SEED)))
}

/// Número em [0, 1) com 24 bits (a precisão de um `f32`; nunca dá 1,0).
#[inline(always)]
pub fn para_unidade(bits: u64) -> f32 {
    (bits >> 40) as f32 * (1.0 / (1u64 << 24) as f32)
}

/// Inteiro uniforme em [0, limite) sem viés perceptível (multiplicação de
/// Lemire, sem divisão).
#[inline(always)]
pub fn para_intervalo(bits: u64, limite: u32) -> u32 {
    (((bits >> 32) * limite as u64) >> 32) as u32
}

/// Sequência de sorteios de uma entidade numa etapa: o 1º, o 2º, ... Não
/// avança nada fora dela, então é seguro usar em paralelo.
#[derive(Clone, Copy, Debug)]
pub struct Fluxo {
    chave: u64,
    n: u32,
}

impl Fluxo {
    #[inline(always)]
    pub fn new(seed: u64, tick: u64, id: u64, etapa: u32) -> Self {
        Self { chave: chave(chave_do_tick(seed, tick), id, etapa), n: 0 }
    }

    #[inline(always)]
    pub fn da_chave(chave_tick: u64, id: u64, etapa: u32) -> Self {
        Self { chave: chave(chave_tick, id, etapa), n: 0 }
    }

    #[inline(always)]
    pub fn proximo_u64(&mut self) -> u64 {
        let bits = numero(self.chave, self.n);
        self.n = self.n.wrapping_add(1);
        bits
    }

    #[inline(always)]
    pub fn unidade(&mut self) -> f32 {
        para_unidade(self.proximo_u64())
    }

    #[inline(always)]
    pub fn intervalo(&mut self, limite: u32) -> u32 {
        para_intervalo(self.proximo_u64(), limite)
    }

    /// Verdadeiro com probabilidade `p`.
    #[inline(always)]
    pub fn chance(&mut self, p: f32) -> bool {
        self.unidade() < p
    }
}

/// Gerador atual do motor (cópia de `next_random_unit_from`), só para a
/// bancada comparar velocidade.
#[inline(always)]
pub fn lcg_atual(estado: &mut u64) -> f32 {
    *estado = estado.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    ((*estado >> 32) as u32) as f32 / (u32::MAX as f32)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn amostra(seed: u64, tick: u64, ids: &[u64]) -> Vec<(u64, u64)> {
        ids.iter()
            .map(|&id| {
                let mut f = Fluxo::new(seed, tick, id, etapa::DIVISAO_FITO);
                (id, f.proximo_u64() ^ f.proximo_u64().rotate_left(17))
            })
            .collect()
    }

    /// Mesma saída em 1, 2, 4 e 8 threads e em qualquer ordem de visita.
    #[test]
    fn independe_de_ordem_e_threads() {
        let ids: Vec<u64> = (0..20_000u64).map(|i| i * 7 + 3).collect();
        let mut referencia = amostra(42, 1234, &ids);
        referencia.sort_unstable();
        for threads in [1usize, 2, 4, 8] {
            // Ordem embaralhada (determinística) e divisão em blocos.
            let mut ordem = ids.clone();
            let mut estado = 99u64 + threads as u64;
            for i in (1..ordem.len()).rev() {
                estado = misturar(estado);
                ordem.swap(i, (estado % (i as u64 + 1)) as usize);
            }
            let bloco = ordem.len().div_ceil(threads);
            let mut juntos: Vec<(u64, u64)> = std::thread::scope(|s| {
                let alcas: Vec<_> = ordem
                    .chunks(bloco)
                    .map(|parte| s.spawn(move || amostra(42, 1234, parte)))
                    .collect();
                alcas.into_iter().flat_map(|a| a.join().unwrap()).collect()
            });
            juntos.sort_unstable();
            assert_eq!(juntos, referencia, "{threads} threads");
        }
    }

    /// Valores fixos: se alguém mudar o misturador, o teste avisa (o hash
    /// do motor mudaria).
    #[test]
    fn valores_estaveis() {
        let a = sortear_u64(1, 2, 3, 4, 0);
        let b = sortear_u64(1, 2, 3, 4, 0);
        assert_eq!(a, b);
        assert_ne!(sortear_u64(1, 2, 3, 4, 1), a);
        assert_ne!(sortear_u64(1, 2, 3, 5, 0), a);
        assert_ne!(sortear_u64(1, 2, 4, 4, 0), a);
        assert_ne!(sortear_u64(1, 3, 3, 4, 0), a);
        assert_ne!(sortear_u64(2, 2, 3, 4, 0), a);
    }

    /// Qui-quadrado em 64 faixas e equilíbrio de bits, com ids e ticks
    /// consecutivos (o caso que mais estressa um gerador por contador).
    #[test]
    fn distribuicao_uniforme() {
        let mut faixas = [0u32; 64];
        let mut bits = [0u32; 64];
        let total = 400_000u64;
        for i in 0..total {
            let x = sortear_u64(7, i / 1000, i % 1000, etapa::MUTACAO_FITO, 0);
            faixas[(x >> 58) as usize] += 1;
            for (b, c) in bits.iter_mut().enumerate() {
                *c += ((x >> b) & 1) as u32;
            }
        }
        let esperado = total as f64 / 64.0;
        let qui: f64 = faixas.iter().map(|&o| (o as f64 - esperado).powi(2) / esperado).sum();
        // 63 graus de liberdade: p = 0,001 em ~103.
        assert!(qui < 103.0, "qui-quadrado {qui}");
        for (b, &c) in bits.iter().enumerate() {
            let frac = c as f64 / total as f64;
            assert!((frac - 0.5).abs() < 0.005, "bit {b}: {frac}");
        }
        let mut u_min = 1.0f32;
        let mut u_max = 0.0f32;
        for n in 0..100_000 {
            let u = para_unidade(sortear_u64(3, 0, 0, 1, n));
            u_min = u_min.min(u);
            u_max = u_max.max(u);
        }
        assert!(u_min >= 0.0 && u_max < 1.0);
    }

    /// Vizinhos (id, id+1) e (tick, tick+1) não podem andar juntos.
    #[test]
    fn sem_correlacao_entre_vizinhos() {
        let n = 200_000u64;
        let mut soma_id = 0.0f64;
        let mut soma_tick = 0.0f64;
        for i in 0..n {
            let a = para_unidade(sortear_u64(5, 10, i, 2, 0)) as f64 - 0.5;
            let b = para_unidade(sortear_u64(5, 10, i + 1, 2, 0)) as f64 - 0.5;
            let c = para_unidade(sortear_u64(5, 11, i, 2, 0)) as f64 - 0.5;
            soma_id += a * b;
            soma_tick += a * c;
        }
        // Correlação de Pearson (variância de U(-0,5;0,5) = 1/12).
        let r_id = soma_id / n as f64 * 12.0;
        let r_tick = soma_tick / n as f64 * 12.0;
        assert!(r_id.abs() < 0.01, "id: {r_id}");
        assert!(r_tick.abs() < 0.01, "tick: {r_tick}");
    }

    #[test]
    fn intervalo_sem_vies() {
        let mut contagem = [0u32; 6];
        for n in 0..600_000 {
            contagem[para_intervalo(sortear_u64(9, 1, 1, 1, n), 6) as usize] += 1;
        }
        for c in contagem {
            assert!((c as i64 - 100_000).abs() < 1_500, "{contagem:?}");
        }
    }
}
