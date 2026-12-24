//! V13.3.1: laboratório sem tela.
//!
//! Tudo o que a Placa de Petri precisa para rodar uma bateria mora aqui, na
//! biblioteca, e não na interface: as regras (`regras`), a placa (`placa`), o
//! arquivo de bateria (`bateria`) e o log de execução (`registro`). O .exe e
//! o programa de linha de comando `ngu-placa` usam o mesmo código, então a
//! mesma bateria dá o mesmo resultado nos dois.

pub mod agenda;
pub mod bateria;
pub mod fundadoras;
pub mod placa;
pub mod pressao;
pub mod regras;
pub mod registro;
pub mod retrato;
