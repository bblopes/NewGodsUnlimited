//! Estudo V12/V13 (Conversa 3): ponto fixo para as somas entre entidades.
//!
//! A soma de `f32` depende da ordem: (a + b) + c pode diferir de a + (b + c)
//! no último bit. Por isso hoje cada fito soma as próprias forças sempre na
//! mesma ordem, e cada par de fitos é calculado duas vezes (uma de cada lado).
//! A soma de inteiros é exata e comutativa (mesmo com estouro, se for
//! `wrapping`): qualquer ordem e qualquer número de threads dão o mesmo
//! resultado bit a bit. Isso permite calcular o par uma vez e aplicar ação e
//! reação.
//!
//! Escalas:
//! - posição: `i32` em 1/256 de unidade (Q8). O mundo de 12.800 unidades usa
//!   3,3 milhões de passos; cabe com folga (limite ~8,4 milhões).
//! - força e velocidade: `i32` em 1/65.536 de unidade por tick (Q16). A força
//!   mais fraca do motor (atração de 0,004) vira 262 passos; com Q8 viraria
//!   1 passo, perto do erro de arredondamento. Por isso força não usa Q8.
//! - campos (feromônio): `i64`/`i32` em unidades inteiras escolhidas por campo
//!   (ver a bancada).
//! - acumuladores: `i64`. Uma soma de 5.000 forças de 1,5 cabe em `i32`, mas
//!   `i64` dá margem sem custo perceptível.
//!
//! Só std. Ainda NÃO registrado em `simulation/mod.rs` (a bancada o inclui por
//! caminho). Cérebro e energia individual continuam em `f32`: lá não há soma
//! entre entidades.

pub const POS_ESCALA: f32 = 256.0;
pub const FORCA_ESCALA: f32 = 65_536.0;
pub const POS_BITS: u32 = 8;
pub const FORCA_BITS: u32 = 16;

/// Posição/distância em 1/256 de unidade, arredondada ao mais próximo.
#[inline(always)]
pub fn pos(valor: f32) -> i32 {
    (valor * POS_ESCALA).round() as i32
}

#[inline(always)]
pub fn pos_f32(valor: i32) -> f32 {
    valor as f32 * (1.0 / POS_ESCALA)
}

/// Força em 1/65.536, arredondada ao mais próximo.
#[inline(always)]
pub fn forca(valor: f32) -> i32 {
    (valor * FORCA_ESCALA).round() as i32
}

#[inline(always)]
pub fn forca_f32(valor: i64) -> f32 {
    (valor as f64 * (1.0 / FORCA_ESCALA as f64)) as f32
}

/// Raiz quadrada inteira (piso). Usa a raiz do `f64`, que o IEEE 754 exige
/// arredondada corretamente (mesmo resultado em qualquer máquina), e corrige
/// o último passo em inteiros. Exata para todo `u64`.
#[inline(always)]
pub fn raiz(n: u64) -> u64 {
    let mut r = (n as f64).sqrt() as u64;
    // A raiz do f64 pode errar por 1 perto de 2^53 ou mais; corrige.
    while r > 0 && r.checked_mul(r).is_none_or(|q| q > n) {
        r -= 1;
    }
    while (r + 1).checked_mul(r + 1).is_some_and(|q| q <= n) {
        r += 1;
    }
    r
}

/// Raiz inteira só com operações inteiras (bit a bit), para conferir `raiz`.
pub fn raiz_bits(mut n: u64) -> u64 {
    let mut resultado = 0u64;
    let mut bit = 1u64 << 62;
    while bit > n {
        bit >>= 2;
    }
    while bit != 0 {
        if n >= resultado + bit {
            n -= resultado + bit;
            resultado = (resultado >> 1) + bit;
        } else {
            resultado >>= 1;
        }
        bit >>= 2;
    }
    resultado
}

/// Divisão arredondada ao mais próximo (meio para longe do zero), com sinal.
#[inline(always)]
pub fn dividir(a: i64, b: i64) -> i64 {
    debug_assert!(b != 0);
    let q = a / b;
    let r = a % b;
    if 2 * r.abs() >= b.abs() {
        q + if (a < 0) == (b < 0) { 1 } else { -1 }
    } else {
        q
    }
}

/// Vetor de posição (Q8).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct P2 {
    pub x: i32,
    pub y: i32,
}

impl P2 {
    #[inline(always)]
    pub fn de_f32(x: f32, y: f32) -> Self {
        Self { x: pos(x), y: pos(y) }
    }

    #[inline(always)]
    pub fn menos(self, outro: Self) -> (i64, i64) {
        ((self.x - outro.x) as i64, (self.y - outro.y) as i64)
    }
}

/// Acumulador de força (Q16 em `i64`). `somar` e `subtrair` são exatos:
/// a ordem não muda o total.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Soma2 {
    pub x: i64,
    pub y: i64,
}

impl Soma2 {
    #[inline(always)]
    pub fn somar(&mut self, x: i64, y: i64) {
        self.x = self.x.wrapping_add(x);
        self.y = self.y.wrapping_add(y);
    }

    #[inline(always)]
    pub fn subtrair(&mut self, x: i64, y: i64) {
        self.x = self.x.wrapping_sub(x);
        self.y = self.y.wrapping_sub(y);
    }

    #[inline(always)]
    pub fn juntar(&mut self, outro: &Self) {
        self.somar(outro.x, outro.y);
    }

    pub fn para_f32(self) -> (f32, f32) {
        (forca_f32(self.x), forca_f32(self.y))
    }
}

/// Distância (Q8) entre duas posições Q8.
#[inline(always)]
pub fn distancia(dx: i64, dy: i64) -> i64 {
    raiz((dx * dx + dy * dy) as u64) as i64
}

/// Componentes (Q16) de uma força de módulo `modulo_q16` na direção
/// (dx, dy)/distância. Tudo em inteiros.
#[inline(always)]
pub fn na_direcao(dx: i64, dy: i64, dist: i64, modulo_q16: i64) -> (i64, i64) {
    let d = dist.max(1);
    (dx * modulo_q16 / d, dy * modulo_q16 / d)
}

/// Hash FNV-1a de uma sequência de inteiros (para provar igualdade bit a bit).
pub fn hash_i64(valores: impl IntoIterator<Item = i64>) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for v in valores {
        for b in v.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
    }
    h
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn raiz_exata() {
        for n in 0..200_000u64 {
            assert_eq!(raiz(n), raiz_bits(n), "{n}");
        }
        let mut x = 0x1234_5678_9abc_def0u64;
        for _ in 0..200_000 {
            x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            assert_eq!(raiz(x), raiz_bits(x), "{x}");
            let r = raiz(x);
            assert!(r * r <= x && (r + 1).checked_mul(r + 1).is_none_or(|q| q > x));
        }
        assert_eq!(raiz(u64::MAX), raiz_bits(u64::MAX));
    }

    #[test]
    fn ida_e_volta() {
        for i in 0..100_000 {
            let v = i as f32 * 0.137 - 3_000.0;
            assert!((pos_f32(pos(v)) - v).abs() <= 0.5 / POS_ESCALA + 1e-3);
        }
        assert_eq!(pos(12_800.0), 3_276_800);
    }

    #[test]
    fn dividir_arredonda() {
        assert_eq!(dividir(7, 2), 4);
        assert_eq!(dividir(-7, 2), -4);
        assert_eq!(dividir(5, 3), 2);
        assert_eq!(dividir(-5, 3), -2);
        assert_eq!(dividir(4, -3), -1);
    }

    /// Soma em qualquer ordem e em blocos dá o mesmo total; em f32, não.
    #[test]
    fn soma_independe_da_ordem() {
        let valores: Vec<f32> = (0..50_000).map(|i| ((i * 7919) % 1000) as f32 * 0.00137 - 0.6).collect();
        let inteiros: Vec<i64> = valores.iter().map(|&v| forca(v) as i64).collect();
        let total: i64 = inteiros.iter().sum();
        let invertido: i64 = inteiros.iter().rev().sum();
        let blocos: i64 = inteiros.chunks(777).map(|c| c.iter().sum::<i64>()).rev().sum();
        assert_eq!(total, invertido);
        assert_eq!(total, blocos);
        let f_direto: f32 = valores.iter().sum();
        let f_invertido: f32 = valores.iter().rev().sum();
        // Não é teste do inteiro: só registra que o f32 costuma divergir.
        let _ = (f_direto, f_invertido);
    }

    #[test]
    fn direcao_unitaria() {
        let (fx, fy) = na_direcao(3 * 256, 4 * 256, 5 * 256, 65_536);
        assert_eq!((fx, fy), (39_321, 52_428));
    }
}
