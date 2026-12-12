//! V13.3.2: funções matemáticas iguais em qualquer máquina.
//!
//! `f32::sin`, `exp`, `powf`, `tanh`, `ln` e `atan2` chamam a biblioteca
//! matemática do sistema, que muda o último bit conforme o sistema
//! operacional e até o processador (a glibc escolhe a versão da função pelo
//! processador). Uma diferença de um bit vira, em milhares de ticks, outro
//! mundo. Aqui elas vêm do crate `libm`, escrito em Rust puro: o mesmo código
//! em toda máquina, então a mesma seed dá o mesmo hash no Windows e no Linux.
//!
//! Raiz quadrada, soma, produto e divisão não entram: o IEEE 754 já exige o
//! mesmo resultado em todo lugar.

use macroquad::prelude::{vec2, Vec2};

pub trait Det {
    fn dsin(self) -> Self;
    fn dcos(self) -> Self;
    fn dsin_cos(self) -> (Self, Self)
    where
        Self: Sized;
    fn dexp(self) -> Self;
    fn dln(self) -> Self;
    fn dpowf(self, e: Self) -> Self;
    fn dtanh(self) -> Self;
    fn datan2(self, x: Self) -> Self;
}

impl Det for f32 {
    #[inline]
    fn dsin(self) -> f32 {
        libm::sinf(self)
    }
    #[inline]
    fn dcos(self) -> f32 {
        libm::cosf(self)
    }
    #[inline]
    fn dsin_cos(self) -> (f32, f32) {
        libm::sincosf(self)
    }
    #[inline]
    fn dexp(self) -> f32 {
        libm::expf(self)
    }
    #[inline]
    fn dln(self) -> f32 {
        libm::logf(self)
    }
    #[inline]
    fn dpowf(self, e: f32) -> f32 {
        libm::powf(self, e)
    }
    #[inline]
    fn dtanh(self) -> f32 {
        libm::tanhf(self)
    }
    #[inline]
    fn datan2(self, x: f32) -> f32 {
        libm::atan2f(self, x)
    }
}

/// `Vec2::from_angle`, com seno e cosseno determinísticos.
#[inline]
pub fn de_angulo(angulo: f32) -> Vec2 {
    let (s, c) = angulo.dsin_cos();
    vec2(c, s)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As funções batem com as do sistema a menos de um ou dois bits.
    #[test]
    fn perto_das_do_sistema() {
        for i in -200..200 {
            let x = i as f32 * 0.037;
            assert!((x.dsin() - x.sin()).abs() <= 1e-6);
            assert!((x.dcos() - x.cos()).abs() <= 1e-6);
            assert!((x.dtanh() - x.tanh()).abs() <= 1e-6);
            assert!((x.dexp() - x.exp()).abs() <= x.exp() * 1e-6);
            assert!((x.datan2(0.7) - x.atan2(0.7)).abs() <= 1e-6);
            let y = x.abs() + 0.1;
            assert!((y.dln() - y.ln()).abs() <= 1e-6);
            assert!((y.dpowf(0.37) - y.powf(0.37)).abs() <= y.powf(0.37) * 1e-6);
        }
        assert_eq!(2.0f32.dpowf(0.5), 2.0f32.sqrt());
    }
}
