#[allow(unused_imports)]
use crate::simulation::mat::Det;
use std::sync::OnceLock;

use macroquad::prelude::*;

use crate::{
    config::{DEFAULT_FOOD_SENSOR_RANGE, MAX_FOOD_SENSOR_RANGE, MIN_FOOD_SENSOR_RANGE},
    simulation::brain::{
        DecodedConnection, NeuronParams, AGE_SENSOR_SLOT, BURN_MOTOR_SLOT, LIGHT_SENSOR_SLOT, INTERNAL_COUNT, INTERNAL_START,
        MEMBRANE_SENSOR_SLOT, MOTOR_SLOT_COUNT, MOTOR_START, NEURAL_NODE_COUNT, SLOT_COUNT,
    },
};

pub const CONNECTION_RECORDS: usize = 64;
pub const BITS_PER_RECORD: usize = 19;
/// Bytes gravados por versões anteriores ao gene de alcance sensorial.
pub const PRE_FOOD_SENSOR_RANGE_GENOME_BYTES: usize = 152;
/// Bytes gravados pela V16, antes de os neurônios poderem ser desligados.
pub const PRE_NEURAL_NODE_ACTIVITY_GENOME_BYTES: usize = 153;
/// Bytes gravados até a V8 (antes dos mutadores e da região própria dos
/// canais químicos): fiação, alcance, 31 bits de atividade e 4 de reserva.
pub const PRE_MUTATOR_GENOME_BYTES: usize = 157;
/// V9.0.0 (A1): genes mutadores. Cada um tem 16 bits
/// `[ativo:1][tipo:2][endereço:6][campo:2][nível:4][livre:1]` e multiplica a
/// chance de mutação do trecho que ele aponta (geral, região, registro ou
/// campo de um registro). O endereço também muta: o mutador "anda" pelo
/// genoma, como um transposon.
pub const MUTATOR_COUNT: usize = 24;
pub const MUTATOR_BITS: usize = 16;
pub const MUTATOR_OFFSET: usize = PRE_MUTATOR_GENOME_BYTES * 8;
/// V9.0.0 (A4): os 9 bits de P1–P3 ganham região própria no fim do genoma
/// (antes ficavam dentro do registro de ligação 63).
pub const CHANNEL_REGION_OFFSET: usize = MUTATOR_OFFSET + MUTATOR_COUNT * MUTATOR_BITS;
pub const CHANNEL_REGION_BITS: usize = 9;
/// Bytes gravados pela V9.0.0 (antes dos genes dos neurônios e da
/// longevidade dentro do genoma).
pub const PRE_NEURON_GENOME_BYTES: usize = (CHANNEL_REGION_OFFSET + CHANNEL_REGION_BITS + 7) / 8;
/// V9.1.0 (A2): viés, inclinação e limiar de cada um dos 31 nós (internos
/// e motores), um byte cada: `[viés][inclinação][limiar]`.
pub const NEURON_GENE_OFFSET: usize = CHANNEL_REGION_OFFSET + CHANNEL_REGION_BITS;
pub const NEURON_GENE_BITS: usize = NEURAL_NODE_COUNT * 3 * 8;
/// V9.1.0 (A3): alelo de longevidade (16 bits) dentro do genoma.
pub const LONGEVITY_OFFSET: usize = NEURON_GENE_OFFSET + NEURON_GENE_BITS;
pub const LONGEVITY_BITS: usize = 16;
/// Bits hereditários (entram na cor, no PG e na semelhança).
pub const GENOME_BIT_COUNT: usize = LONGEVITY_OFFSET + LONGEVITY_BITS;
pub const GENOME_BYTES: usize = (GENOME_BIT_COUNT + 7) / 8;
/// Teto da chance de mutação de um bit, com todos os mutadores somados.
pub const MAX_BIT_MUTATION_CHANCE: f32 = 1.0 / 16.0;
pub const LEGACY_V1_GENOME_BYTES: usize = 136;
pub const MUTATION_DENOMINATOR: u32 = 1_024;
/// Último slot válido antes de PF abrir três entradas externas na V19.
const PRE_FOOD_PHEROMONE_SLOT_COUNT: usize = 53;
const PRE_FOOD_PHEROMONE_INTERNAL_START: usize = 23;
/// Topologia V19 (até a V4): 56 slots, internos a partir de 26.
const PRE_AGE_SENSOR_SLOT_COUNT: usize = 56;
/// Topologia V5.0.0 a V6.0.3: 57 slots, internos a partir de 27.
const PRE_MEMBRANE_SLOT_COUNT: usize = 57;
/// Topologia V6.0.4 a V13.1.x: 59 slots, internos a partir de 28.
pub const PRE_LIGHT_SLOT_COUNT: usize = 59;
/// Quantos slots a claridade do sol abre (Lz, Lzx, Lzy).
const LIGHT_SLOT_SHIFT: usize = 3;
/// Slot de PF (intensidade do feromônio do fitoplâncton).
const PF_SLOT: usize = 23;
/// Slot de PFx e PFy, gradientes do feromônio do fitoplâncton.
const PF_X_SLOT: usize = 24;
const PF_Y_SLOT: usize = 25;
/// Slot da constante +1.
const CONSTANT_SLOT: usize = 7;
/// Motor Reproduzir (quinto motor).
const REPRODUCE_MOTOR_SLOT: usize = MOTOR_START + 4;
/// Motor Fagocitar (sexto motor).
const PHAGOCYTOSE_MOTOR_SLOT: usize = MOTOR_START + 5;
/// Terceiro canal químico: nas espécies da V14.0.0 ele é o PC.
const P3_SLOT: usize = 18;
const P3_X_SLOT: usize = 19;
const P3_Y_SLOT: usize = 20;
const EMIT_P3_MOTOR_SLOT: usize = MOTOR_START + 9;
const CONTACT_SLOT: usize = 8;
const PG_X_SLOT: usize = 10;
const PG_Y_SLOT: usize = 11;
/// Registros da Baseline automutação que o canibal de partida não usa: 12 que
/// seguem o cheiro do fito e 14 da reprodução de última hora.
const CANNIBAL_CLEARED_RECORDS: usize = 26;
/// Reprodução de última hora: oito ligações Id → Reproduzir (peso +1) e
/// viés da constante (−5,75). A entrada do motor é `8 × Id − 5,75`, que só
/// passa de 1,386 (ativação 0,60) com Id ≥ 0,89.
const LAST_HOUR_REPRODUCTION_PATHS: [(usize, usize, i8); 14] = [
    (AGE_SENSOR_SLOT, REPRODUCE_MOTOR_SLOT, 8),
    (AGE_SENSOR_SLOT, REPRODUCE_MOTOR_SLOT, 8),
    (AGE_SENSOR_SLOT, REPRODUCE_MOTOR_SLOT, 8),
    (AGE_SENSOR_SLOT, REPRODUCE_MOTOR_SLOT, 8),
    (AGE_SENSOR_SLOT, REPRODUCE_MOTOR_SLOT, 8),
    (AGE_SENSOR_SLOT, REPRODUCE_MOTOR_SLOT, 8),
    (AGE_SENSOR_SLOT, REPRODUCE_MOTOR_SLOT, 8),
    (AGE_SENSOR_SLOT, REPRODUCE_MOTOR_SLOT, 8),
    (CONSTANT_SLOT, REPRODUCE_MOTOR_SLOT, -8),
    (CONSTANT_SLOT, REPRODUCE_MOTOR_SLOT, -8),
    (CONSTANT_SLOT, REPRODUCE_MOTOR_SLOT, -8),
    (CONSTANT_SLOT, REPRODUCE_MOTOR_SLOT, -8),
    (CONSTANT_SLOT, REPRODUCE_MOTOR_SLOT, -8),
    (CONSTANT_SLOT, REPRODUCE_MOTOR_SLOT, -6),
];
/// V6.0.4: interno que junta contato com membrana e PF e dispara Queimar.
const BURN_INTERNAL_SLOT: usize = INTERNAL_START;
/// Amarração "perfurar" da Baseline (peso de registro 8 = 1,0): entrada do
/// interno = 4 × Mb + 0,25 × PF − 1, então ele acende com o contato acima de
/// ~25% do perímetro (um pouco antes se o PF for forte). O interno manda
/// Queimar com peso 3. Quanto mais engolida, mais forte a queima.
const BURN_PATHS: [(usize, usize, i8); 9] = [
    (MEMBRANE_SENSOR_SLOT, BURN_INTERNAL_SLOT, 8),
    (MEMBRANE_SENSOR_SLOT, BURN_INTERNAL_SLOT, 8),
    (MEMBRANE_SENSOR_SLOT, BURN_INTERNAL_SLOT, 8),
    (MEMBRANE_SENSOR_SLOT, BURN_INTERNAL_SLOT, 8),
    (PF_SLOT, BURN_INTERNAL_SLOT, 2),
    (CONSTANT_SLOT, BURN_INTERNAL_SLOT, -8),
    (BURN_INTERNAL_SLOT, BURN_MOTOR_SLOT, 8),
    (BURN_INTERNAL_SLOT, BURN_MOTOR_SLOT, 8),
    (BURN_INTERNAL_SLOT, BURN_MOTOR_SLOT, 8),
];
const NEURAL_GENOME_BITS: usize = PRE_FOOD_SENSOR_RANGE_GENOME_BYTES * 8;
const FOOD_SENSOR_ALLELE_BITS: usize = 5;
const NEURAL_NODE_ACTIVITY_BITS: usize = NEURAL_NODE_COUNT;
/// Onde os canais P1–P3 ficavam até a V8 (dentro do registro 63).
const LEGACY_CHANNEL_OFFSET: usize = NEURAL_GENOME_BITS - 9;
const FOOD_SENSOR_ALLELE_OFFSET: usize = NEURAL_GENOME_BITS;
const NEURAL_NODE_ACTIVITY_OFFSET: usize = FOOD_SENSOR_ALLELE_OFFSET + FOOD_SENSOR_ALLELE_BITS;
/// Bits que não mutam: a atividade antiga (vestígio da V8) e a reserva.
const FROZEN_START: usize = NEURAL_NODE_ACTIVITY_OFFSET;
const FROZEN_END: usize = MUTATOR_OFFSET;
/// V14.0.0: a espécie mora em 2 dos 4 bits de reserva. Eles ficam na faixa
/// que não muta: a filha é sempre da espécie da mãe. Em todo genoma anterior
/// valem 0 (sem espécie), então o tamanho do genoma e os saves não mudam.
const SPECIES_OFFSET: usize = NEURAL_NODE_ACTIVITY_OFFSET + NEURAL_NODE_ACTIVITY_BITS;
const SPECIES_BITS: usize = 2;
const _: () = assert!(SPECIES_OFFSET + SPECIES_BITS <= FROZEN_END);
/// V14.0.0: substância do feromônio do canibal (PC). Os canais do genoma vão
/// de 0 a 7, então nenhuma célula sem espécie consegue emiti-la ou senti-la.
pub const CANNIBAL_CHANNEL: u8 = 8;

/// V14.0.0: dieta fixa, herdada sem mutação.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Species {
    /// Come fito e, se o cérebro ligar Fagocitar, células (a regra de sempre).
    #[default]
    Free,
    /// Come fito. Nunca tem o motor Fagocitar.
    Vegetarian,
    /// Come células. Encosta no fito e não come. Sempre emite PC.
    Cannibal,
}

impl Species {
    /// V14.1.0: o motor que a espécie não tem. O vegetal não fagocita; o
    /// carnívoro não queima membrana (o contato com ela ele continua sentindo).
    pub fn missing_motor(self) -> Option<usize> {
        match self {
            Species::Free => None,
            Species::Vegetarian => Some(PHAGOCYTOSE_MOTOR_SLOT),
            Species::Cannibal => Some(BURN_MOTOR_SLOT),
        }
    }
}

/// Regiões que um mutador do tipo "região" pode apontar.
pub const MUTATOR_REGION_NAMES: [&str; 6] = ["fiação", "alcance", "canais", "longevidade", "mutadores", "neurônios"];

/// Bytes neutros de um nó: viés 128 (0), inclinação 128 (1×), limiar 0.
const NEUTRAL_NEURON_BYTES: [u32; 3] = [128, 128, 0];

/// V9.1.0 (A2): bytes do genoma → genes do neurônio.
pub fn neuron_params_from_bytes(bias: u32, slope: u32, threshold: u32) -> NeuronParams {
    NeuronParams {
        bias: (bias as f32 - 128.0) / 32.0,
        slope: 2f32.dpowf((slope as f32 - 128.0) / 64.0),
        threshold: threshold as f32 / 255.0 * 0.95,
    }
}

/// Alvo de um gene mutador.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MutatorTarget {
    /// Todo o genoma (e a longevidade).
    Global,
    /// Uma região (índice em [`MUTATOR_REGION_NAMES`]).
    Region(usize),
    /// Os 19 bits de um registro de ligação.
    Record(usize),
    /// Um campo de um registro: 0 origem, 1 destino, 2 peso, 3 ativo.
    Field(usize, usize),
}

/// Um gene mutador ativo, já decodificado.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mutator {
    pub index: usize,
    pub target: MutatorTarget,
    pub level: u8,
    pub factor: f32,
}

/// Nível 0 congela o alvo; 1 a 15 vai de 1/8× a 8× em escala logarítmica,
/// com o 8 neutro (1×).
pub fn mutator_factor(level: u8) -> f32 {
    if level == 0 {
        0.0
    } else {
        2f32.dpowf((level as f32 - 8.0) * 3.0 / 7.0)
    }
}

const FIELD_SPANS: [(usize, usize); 4] = [(0, 6), (6, 6), (12, 6), (18, 1)];
pub const FIELD_NAMES: [&str; 4] = ["origem", "destino", "peso", "ativo"];
const DEFAULT_FOOD_SENSOR_ALLELE: u32 = 16;

/// Genoma compacto: 64 registros `[origem:6][destino:6][peso:6][ativo:1]`
/// mais um alelo sensorial e 30 bits de atividade neural. Toda fisiologia
/// hereditária aqui também projeta cor, similaridade e PG.
#[derive(Clone)]
pub struct Genome {
    bits: [u8; GENOME_BYTES],
    /// Assinatura PG e canais P1–P3 derivados dos bits. Calcular a
    /// assinatura percorre o genoma inteiro duas vezes; ela era refeita duas
    /// vezes por célula a cada tick. Agora é calculada uma vez e descartada
    /// sempre que um bit muda (`set_bit`/`flip_bit`).
    chemistry: OnceLock<ChemicalIdentity>,
}

#[derive(Clone, Copy)]
struct ChemicalIdentity {
    signature: Vec2,
    channels: [u8; 3],
}

impl Genome {
    pub fn random(random_state: &mut u64) -> Self {
        let mut genome = Self {
            bits: [0; GENOME_BYTES],
            chemistry: OnceLock::new(),
        };
        let mut used_pairs = Vec::with_capacity(CONNECTION_RECORDS / 2);

        // Parte ativa inicial: conexões legais, sem pares repetidos e pesos
        // discretos de -1,00 a +1,00 em passos de 0,125.
        for record_index in 0..CONNECTION_RECORDS / 2 {
            let (source, destination) = loop {
                let source = next_u32(random_state) as usize % MOTOR_START;
                let destination = INTERNAL_START
                    + next_u32(random_state) as usize % (SLOT_COUNT - INTERNAL_START);
                if !used_pairs.contains(&(source, destination)) {
                    break (source, destination);
                }
            };
            used_pairs.push((source, destination));
            let weight_steps = (next_u32(random_state) % 17) as i8 - 8;
            genome.write_record(record_index, source, destination, weight_steps, true);
        }

        // Parte inativa: bits variam livremente, mas a chave ativo fica em 0.
        // Mutações futuras podem tornar registros inválidos ativos; eles serão
        // ignorados pelo decodificador, sem comprometer o restante da rede.
        for record_index in CONNECTION_RECORDS / 2..CONNECTION_RECORDS {
            genome.write_record(
                record_index,
                (next_u32(random_state) & 63) as usize,
                (next_u32(random_state) & 63) as usize,
                (next_u32(random_state) & 63) as i8,
                false,
            );
        }
        genome.write_bits(
            FOOD_SENSOR_ALLELE_OFFSET,
            FOOD_SENSOR_ALLELE_BITS,
            DEFAULT_FOOD_SENSOR_ALLELE,
        );
        genome.enable_all_neural_nodes();
        // V9.0.0: canais P1–P3 sorteados na região própria. Mutadores
        // começam todos desligados (neutros).
        genome.write_bits(CHANNEL_REGION_OFFSET, CHANNEL_REGION_BITS, next_u32(random_state) & 511);
        // V9.1.0 (A2): viés perto de 0, inclinação perto de 1, limiar de 0 a
        // 0,3 (bytes 0 a 81).
        for node in 0..NEURAL_NODE_COUNT {
            let bias = (128 + (next_u32(random_state) % 17) as i32 - 8) as u8;
            let slope = (128 + (next_u32(random_state) % 17) as i32 - 8) as u8;
            let threshold = (next_u32(random_state) % 82) as u8;
            genome.write_neuron_bytes(node, bias, slope, threshold);
        }
        genome
    }

    /// Variante usada apenas na população inicial do modo "Motor Mínima".
    /// O resto do genoma permanece aleatório; quatro registros são reservados
    /// para garantir o caminho direto visão -> motor direcional.
    /// Os pesos continuam aleatórios (inclusive o sinal), como no restante da
    /// população. Filhos não passam por este construtor: mutam normalmente.
    pub fn random_with_motor_minimum(random_state: &mut u64) -> Self {
        let mut genome = Self::random(random_state);
        let direct_paths = [
            (0, MOTOR_START),     // visão à esquerda -> nadar à esquerda
            (1, MOTOR_START + 1), // visão à direita -> nadar à direita
            (2, MOTOR_START + 2), // visão acima -> nadar acima
            (3, MOTOR_START + 3), // visão abaixo -> nadar abaixo
        ];

        for (record_index, (source, destination)) in direct_paths.into_iter().enumerate() {
            let weight_steps = (next_u32(random_state) % 17) as i8 - 8;
            genome.write_record(record_index, source, destination, weight_steps, true);
        }
        genome.enable_directional_motor_group();
        genome
    }

    /// Fundador de exercício para a nova fisiologia alimentar. Quatro
    /// internos transformam PFx/PFy em sinais direcionais; as conexões
    /// inibitórias cruzadas fazem o eixo mais forte vencer. Assim, se os dois
    /// gradientes estiverem ativos, ele escolhe X ou Y em vez de nadar na
    /// diagonal. Empates exatos ficam parados, uma decisão estável e visível.
    pub fn food_gradient_ideal() -> Self {
        const PF_X: usize = PF_X_SLOT;
        const PF_Y: usize = PF_Y_SLOT;
        let mut genome = Self::empty_with_default_sensor();
        let x_positive = INTERNAL_START;
        let x_negative = INTERNAL_START + 1;
        let y_positive = INTERNAL_START + 2;
        let y_negative = INTERNAL_START + 3;
        let paths = [
            (PF_X, x_positive, 8),
            (PF_X, x_negative, -8),
            (PF_Y, y_positive, 8),
            (PF_Y, y_negative, -8),
            // Três fibras idênticas fortalecem cada direção vencedora.
            (PF_X, MOTOR_START + 1, 8),
            (PF_X, MOTOR_START + 1, 8),
            (PF_X, MOTOR_START + 1, 8),
            (PF_X, MOTOR_START, -8),
            (PF_X, MOTOR_START, -8),
            (PF_X, MOTOR_START, -8),
            (PF_Y, MOTOR_START + 2, 8),
            (PF_Y, MOTOR_START + 2, 8),
            (PF_Y, MOTOR_START + 2, 8),
            (PF_Y, MOTOR_START + 3, -8),
            (PF_Y, MOTOR_START + 3, -8),
            (PF_Y, MOTOR_START + 3, -8),
            // tanh(PF) - tanh(-PF) mede |PF|. A inibição cruzada abaixo
            // retira o eixo menor antes de os motores aplicarem o limiar 0.
            (y_positive, MOTOR_START, -8),
            (y_negative, MOTOR_START, 8),
            (y_positive, MOTOR_START + 1, -8),
            (y_negative, MOTOR_START + 1, 8),
            (x_positive, MOTOR_START + 2, -8),
            (x_negative, MOTOR_START + 2, 8),
            (x_positive, MOTOR_START + 3, -8),
            (x_negative, MOTOR_START + 3, 8),
        ];
        for (record, (source, destination, weight)) in paths.into_iter().enumerate() {
            genome.write_record(record, source, destination, weight, true);
        }
        for slot in [x_positive, x_negative, y_positive, y_negative] {
            genome.set_neural_slot_active(slot, true);
        }
        genome.enable_directional_motor_group();
        genome
    }

    /// Indivíduo de partida da V5. É o PF guia sem os internos: PFx e PFy
    /// ligados direto aos motores de nado (três fibras de peso máximo por
    /// direção) e a reprodução de última hora pelo sensor de idade. Todos os
    /// internos ficam desligados e todos os motores ligados. Sem a inibição
    /// cruzada do PF guia, ele nada na diagonal quando há gradiente nos dois
    /// eixos. Filhos mutam normalmente: nada aqui é fixo na linhagem.
    pub fn baseline() -> Self {
        // V9.0.0: não há mais bit de ligado/desligado. Um nó funciona quando
        // está num caminho efetivo de sensor até motor; os 31 bits antigos
        // ficam todos em 1 (vestígio, sem efeito).
        let mut genome = Self::empty_with_default_sensor();
        let mut paths: Vec<(usize, usize, i8)> = Vec::with_capacity(26);
        for _ in 0..3 {
            paths.push((PF_X_SLOT, MOTOR_START + 1, 8)); // direita
            paths.push((PF_X_SLOT, MOTOR_START, -8)); // esquerda
            paths.push((PF_Y_SLOT, MOTOR_START + 2, 8)); // acima
            paths.push((PF_Y_SLOT, MOTOR_START + 3, -8)); // abaixo
        }
        paths.extend_from_slice(&LAST_HOUR_REPRODUCTION_PATHS);
        paths.extend_from_slice(&BURN_PATHS);
        for (record, (source, destination, weight)) in paths.into_iter().enumerate() {
            genome.write_record(record, source, destination, weight, true);
        }
        // V9.1.0 (A2): Queimar só age (e só custa) com ativação ≥ 0,5, como o
        // antigo limiar fixo; os outros nós ficam neutros.
        genome.write_neuron_bytes(INTERNAL_COUNT + (BURN_MOTOR_SLOT - MOTOR_START), 128, 128, 134);
        genome
    }

    /// V9.3.0: Baseline automutação. Mesma fiação e mesmos genes da
    /// Baseline, mas já nasce com dois mutadores ligados: geral ×2,6 (nível
    /// 12) e neurônios ×4,4 (nível 13). Explora mais desde o começo, e os
    /// próprios mutadores evoluem a partir daí.
    pub fn baseline_automutation() -> Self {
        let mut genome = Self::baseline();
        genome.write_mutator(0, true, MutatorTarget::Global, 12);
        genome.write_mutator(1, true, MutatorTarget::Region(5), 13);
        genome
    }

    pub fn species(&self) -> Species {
        match self.read_bits(SPECIES_OFFSET, SPECIES_BITS) {
            1 => Species::Vegetarian,
            2 => Species::Cannibal,
            _ => Species::Free,
        }
    }

    pub fn with_species(&self, species: Species) -> Self {
        let mut genome = self.clone();
        genome.write_bits(SPECIES_OFFSET, SPECIES_BITS, species as u32);
        genome
    }

    /// V14.0.0: vegetariano de partida. É a Baseline automutação que também
    /// sente o PC e nada para o lado contrário. Não emite PC: se um dia
    /// emitir, foi a evolução que inventou.
    pub fn vegetarian() -> Self {
        let mut genome = Self::baseline_automutation().with_species(Species::Vegetarian);
        genome.clear_missing_motor();
        genome.wire_gradient(P3_X_SLOT, P3_Y_SLOT, -8, 2);
        genome
    }

    /// Desliga os registros que chegam no motor que a espécie não tem, para o
    /// fundador nascer com o genoma limpo.
    fn clear_missing_motor(&mut self) {
        let missing = self.species().missing_motor();
        for record in 0..CONNECTION_RECORDS {
            let (_, destination, _, active) = self.read_record(record);
            if active && missing == Some(destination) {
                self.write_record(record, 0, 0, 0, false);
            }
        }
    }

    /// V14.0.0: canibal de partida. Segue o cheiro das outras células (PG),
    /// afasta-se de outros canibais (PC) e fagocita quem encosta. Perto de
    /// muito PC o ataque enfraquece: é o reconhecimento, e ele é fraco de
    /// propósito, porque com mais peso os canibais paravam de caçar. Divide-se
    /// assim que junta a energia mínima e já nasce emitindo PC.
    pub fn cannibal() -> Self {
        let mut genome = Self::baseline_automutation().with_species(Species::Cannibal);
        // Sai o que é de quem come fito (seguir o PF) e a reprodução de última
        // hora: um canibal cheio não tem por que esperar a velhice.
        for record in 0..CANNIBAL_CLEARED_RECORDS {
            genome.write_record(record, 0, 0, 0, false);
        }
        genome.clear_missing_motor();
        for _ in 0..2 {
            genome.wire_free_record(CONSTANT_SLOT, REPRODUCE_MOTOR_SLOT, 8);
        }
        genome.wire_gradient(PG_X_SLOT, PG_Y_SLOT, 8, 3);
        for _ in 0..3 {
            genome.wire_free_record(CONTACT_SLOT, PHAGOCYTOSE_MOTOR_SLOT, 8);
        }
        for _ in 0..2 {
            genome.wire_free_record(P3_SLOT, PHAGOCYTOSE_MOTOR_SLOT, -8);
        }
        genome.wire_gradient(P3_X_SLOT, P3_Y_SLOT, -8, 4);
        genome.wire_free_record(CONSTANT_SLOT, EMIT_P3_MOTOR_SLOT, 4);
        genome
    }

    /// Liga um gradiente químico aos quatro motores de nado, `copies` vezes.
    /// Peso positivo nada para o cheiro; negativo, para longe dele.
    fn wire_gradient(&mut self, x_slot: usize, y_slot: usize, weight: i8, copies: usize) {
        // Motores na ordem esquerda, direita, cima, baixo; Y positivo = acima.
        for _ in 0..copies {
            self.wire_free_record(x_slot, MOTOR_START + 1, weight);
            self.wire_free_record(x_slot, MOTOR_START, -weight);
            self.wire_free_record(y_slot, MOTOR_START + 2, weight);
            self.wire_free_record(y_slot, MOTOR_START + 3, -weight);
        }
    }

    /// Grava uma ligação no primeiro registro desligado.
    fn wire_free_record(&mut self, source: usize, destination: usize, weight: i8) {
        let record = (0..CONNECTION_RECORDS).find(|&r| !self.read_record(r).3).expect("sem registro livre");
        self.write_record(record, source, destination, weight, true);
    }

    /// Acrescenta a reprodução de última hora a um genoma existente, sem
    /// mexer nas ligações que já funcionam. Usa registros sem efeito (inativos,
    /// ilegais ou que tocam um nó desligado) e liga o motor Reproduzir.
    /// Devolve `None` se não houver 14 registros livres.
    pub fn with_last_hour_reproduction(&self) -> Option<Self> {
        let mut genome = self.clone();
        genome.set_neural_slot_active(REPRODUCE_MOTOR_SLOT, true);
        let free: Vec<usize> = (0..CONNECTION_RECORDS)
            .filter(|&record| {
                let (source, destination, _, active) = genome.read_record(record);
                !(active
                    && is_legal_connection(source, destination)
                    && genome.connection_uses_active_nodes(source, destination))
            })
            .collect();
        if free.len() < LAST_HOUR_REPRODUCTION_PATHS.len() {
            return None;
        }
        for (record, (source, destination, weight)) in
            free.into_iter().zip(LAST_HOUR_REPRODUCTION_PATHS)
        {
            genome.write_record(record, source, destination, weight, true);
        }
        Some(genome)
    }

    /// Abre o slot 26 do sensor de idade num genoma da topologia V19
    /// (56 slots): origens e destinos a partir de 26 andam +1. Registros que
    /// já apontavam para fora da topologia antiga ficam desligados e com os
    /// índices intactos, como na migração do PF. A fiação efetiva não muda e
    /// nenhuma ligação antiga passa a ler o sensor de idade.
    /// V6.0.4: abre o slot 27 do contato com membrana e o motor Queimar
    /// num genoma da topologia V5 (57 slots): origens e destinos a partir de
    /// 27 andam +1 (internos e motores). O motor Queimar entra no fim, ligado
    /// mas sem nenhuma ligação. A fiação efetiva não muda.
    pub fn with_membrane_slots(&self) -> Self {
        let mut genome = self.clone();
        for record_index in 0..CONNECTION_RECORDS {
            let (source, destination, weight, active) = genome.read_record(record_index);
            if source < PRE_MEMBRANE_SLOT_COUNT && destination < PRE_MEMBRANE_SLOT_COUNT {
                let remap = |slot: usize| {
                    if slot >= MEMBRANE_SENSOR_SLOT {
                        slot + 1
                    } else {
                        slot
                    }
                };
                genome.write_record(record_index, remap(source), remap(destination), weight, active);
            } else {
                genome.write_record(record_index, source, destination, weight, false);
            }
        }
        genome.set_neural_slot_active(BURN_MOTOR_SLOT, true);
        genome
    }

    /// V13.2.0: abre os slots 28–30 da claridade do sol (Lz, Lzx, Lzy) num
    /// genoma da topologia V6.0.4 (59 slots): origens e destinos a partir de
    /// 28 andam +3 (internos e motores). Registros que apontavam para fora
    /// da topologia antiga ficam desligados, como nas migrações anteriores,
    /// para não acordarem lendo a luz. A fiação efetiva não muda e nenhuma
    /// ligação antiga passa a ler a claridade.
    pub fn with_light_slots(&self) -> Self {
        let mut genome = self.clone();
        for record_index in 0..CONNECTION_RECORDS {
            let (source, destination, weight, active) = genome.read_record(record_index);
            if source < PRE_LIGHT_SLOT_COUNT && destination < PRE_LIGHT_SLOT_COUNT {
                let remap = Self::light_slot_remap;
                genome.write_record(record_index, remap(source), remap(destination), weight, active);
            } else {
                genome.write_record(record_index, source, destination, weight, false);
            }
        }
        genome
    }

    /// Índice de slot da topologia de 59 slots → topologia atual (V13.2.0).
    pub fn light_slot_remap(slot: usize) -> usize {
        if slot >= LIGHT_SENSOR_SLOT {
            slot + LIGHT_SLOT_SHIFT
        } else {
            slot
        }
    }

    pub fn with_age_sensor_slot(&self) -> Self {
        let mut genome = self.clone();
        for record_index in 0..CONNECTION_RECORDS {
            let (source, destination, weight, active) = genome.read_record(record_index);
            if source < PRE_AGE_SENSOR_SLOT_COUNT && destination < PRE_AGE_SENSOR_SLOT_COUNT {
                let remap = |slot: usize| {
                    if slot >= AGE_SENSOR_SLOT {
                        slot + 1
                    } else {
                        slot
                    }
                };
                genome.write_record(
                    record_index,
                    remap(source),
                    remap(destination),
                    weight,
                    active,
                );
            } else {
                genome.write_record(record_index, source, destination, weight, false);
            }
        }
        genome
    }

    /// Amarração de fundadores Val 2.0. Ela parte da população validada, mas
    /// reserva quatro registros para navegação direta até alimento e seis
    /// para o portão de doação. Os registros continuam mutáveis nos filhos.
    pub fn with_validated_v2_cooperation(mut self) -> Self {
        let gate = INTERNAL_START;
        let donate = MOTOR_START + 10;
        let paths = [
            (0, MOTOR_START, 8),     // alimento esquerda -> nadar esquerda
            (1, MOTOR_START + 1, 8), // alimento direita -> nadar direita
            (2, MOTOR_START + 2, 8), // alimento acima -> nadar acima
            (3, MOTOR_START + 3, 8), // alimento abaixo -> nadar abaixo
            (8, gate, 8),            // Ct positivo
            (9, gate, 8),            // PG positivo
            (7, gate, -8),           // viés: um sinal sozinho não basta
            (gate, donate, 8),
            (gate, donate, 8),
            (gate, donate, 8),
        ];
        for (record, (source, destination, weight)) in paths.into_iter().enumerate() {
            self.write_record(record, source, destination, weight, true);
        }
        self.enable_all_motor_nodes();
        self.set_neural_slot_active(gate, true);
        self
    }

    /// Val 1 preserva sua fiação herdada, mas seus 11 motores continuam
    /// disponíveis quando uma população validada é reaberta nesta versão.
    pub fn with_validated_v1_motor_group(mut self) -> Self {
        self.enable_all_motor_nodes();
        self
    }

    /// Migra uma run da topologia química anterior (52 slots). O índice 52
    /// não existia nela: registros que o mencionavam eram inválidos e nunca
    /// influenciaram o cérebro. Ao abrir a run na topologia de 53 slots, eles
    /// precisam continuar inativos para não virarem, por acidente, o motor
    /// novo `Doar`.
    pub fn from_pre_donation_bytes(bits: [u8; PRE_FOOD_SENSOR_RANGE_GENOME_BYTES]) -> Self {
        let mut genome = Self::from_pre_food_sensor_range_bytes(bits);
        for record_index in 0..CONNECTION_RECORDS {
            let (source, destination, weight, active) = genome.read_record(record_index);
            // Índice do motor Doar na topologia em que este caminho foi escrito
            // (mantido literal: a topologia atual cresceu depois).
            if active && (source >= 56 || destination >= 56) {
                genome.write_record(record_index, source, destination, weight, false);
            }
        }
        genome
    }

    pub fn mutated_from(parent: &Self, random_state: &mut u64) -> Self {
        Self::mutated_from_with(parent, random_state, true)
    }

    /// V11.0.5: `use_mutators = false` ignora os genes mutadores (mutação
    /// da mutação): todo bit muta com a taxa base. O sorteio é o mesmo.
    pub fn mutated_from_with(parent: &Self, random_state: &mut u64, use_mutators: bool) -> Self {
        let mut child = parent.clone();
        // V9.0.0: os 31 bits antigos de atividade (vestígio) e a reserva não
        // mutam. O sorteio passa por eles para manter a sequência.
        // A1: a chance de cada bit é a base (1/1.024) vezes os mutadores do
        // pai que cobrem o bit; sem mutador ativo, é a base pura.
        let multipliers = if use_mutators { parent.mutation_multipliers() } else { None };
        for bit_index in 0..GENOME_BIT_COUNT {
            let draw = next_u32(random_state);
            if (FROZEN_START..FROZEN_END).contains(&bit_index) {
                continue;
            }
            let flip = match &multipliers {
                None => draw % MUTATION_DENOMINATOR == 0,
                Some(factors) => {
                    let factor = factors[bit_index];
                    if factor == 1.0 {
                        draw % MUTATION_DENOMINATOR == 0
                    } else {
                        let chance = (factor / MUTATION_DENOMINATOR as f32).min(MAX_BIT_MUTATION_CHANCE);
                        (draw as f32 / 4_294_967_296.0) < chance
                    }
                }
            };
            if flip {
                child.flip_bit(bit_index);
            }
        }
        child
    }

    /// A1: mutadores ativos, na ordem do genoma.
    pub fn mutators(&self) -> Vec<Mutator> {
        (0..MUTATOR_COUNT)
            .filter_map(|index| {
                let offset = MUTATOR_OFFSET + index * MUTATOR_BITS;
                if !self.bit(offset) {
                    return None;
                }
                let kind = self.read_bits(offset + 1, 2);
                let address = self.read_bits(offset + 3, 6) as usize;
                let field = self.read_bits(offset + 9, 2) as usize;
                // V9.3.0: o nível é gravado com XOR 8, então um mutador de
                // bits zerados que liga é neutro (nível 8 = 1×). Antes ele virava
                // "genoma inteiro × 0" e congelava a linhagem (run 30/11).
                let level = (self.read_bits(offset + 11, 4) as u8) ^ 8;
                let target = match kind {
                    0 => MutatorTarget::Global,
                    1 => MutatorTarget::Region(address % MUTATOR_REGION_NAMES.len()),
                    2 => MutatorTarget::Record(address),
                    _ => MutatorTarget::Field(address, field),
                };
                // V9.3.0: geral e região não congelam (piso 1/8×); só ligação
                // e campo (nível micro) podem ir a zero.
                let factor = match target {
                    MutatorTarget::Global | MutatorTarget::Region(_) => mutator_factor(level.max(1)),
                    _ => mutator_factor(level),
                };
                Some(Mutator { index, target, level, factor })
            })
            .collect()
    }

    /// A1: escreve um mutador (usado por testes e fundadores de estudo).
    pub fn write_mutator(&mut self, index: usize, active: bool, target: MutatorTarget, level: u8) {
        let offset = MUTATOR_OFFSET + index * MUTATOR_BITS;
        let (kind, address, field) = match target {
            MutatorTarget::Global => (0, 0, 0),
            MutatorTarget::Region(region) => (1, region as u32, 0),
            MutatorTarget::Record(record) => (2, record as u32, 0),
            MutatorTarget::Field(record, field) => (3, record as u32, field as u32),
        };
        self.set_bit(offset, active);
        self.write_bits(offset + 1, 2, kind);
        self.write_bits(offset + 3, 6, address & 63);
        self.write_bits(offset + 9, 2, field & 3);
        self.write_bits(offset + 11, 4, (level as u32 & 15) ^ 8);
    }

    /// A1: multiplicador de cada bit hereditário (camadas multiplicam:
    /// geral × região × registro × campo). `None` = nenhum mutador ativo.
    pub fn mutation_multipliers(&self) -> Option<Vec<f32>> {
        let mutators = self.mutators();
        if mutators.is_empty() {
            return None;
        }
        let mut factors = vec![1.0f32; GENOME_BIT_COUNT];
        let mut scale = |start: usize, length: usize, factor: f32| {
            for value in &mut factors[start..(start + length).min(GENOME_BIT_COUNT)] {
                *value *= factor;
            }
        };
        for mutator in &mutators {
            match mutator.target {
                MutatorTarget::Global => scale(0, GENOME_BIT_COUNT, mutator.factor),
                MutatorTarget::Region(region) => {
                    if let Some((start, length)) = region_span(region) {
                        scale(start, length, mutator.factor);
                    }
                }
                MutatorTarget::Record(record) => {
                    scale(record * BITS_PER_RECORD, BITS_PER_RECORD, mutator.factor)
                }
                MutatorTarget::Field(record, field) => {
                    let (offset, length) = FIELD_SPANS[field];
                    scale(record * BITS_PER_RECORD + offset, length, mutator.factor);
                }
            }
        }
        Some(factors)
    }

    /// V9.1.0 (A2): genes de cada nó (19 internos e 12 motores).
    pub fn neuron_params(&self) -> [NeuronParams; NEURAL_NODE_COUNT] {
        std::array::from_fn(|node| {
            let offset = NEURON_GENE_OFFSET + node * 24;
            neuron_params_from_bytes(
                self.read_bits(offset, 8),
                self.read_bits(offset + 8, 8),
                self.read_bits(offset + 16, 8),
            )
        })
    }

    /// V9.1.0 (A2): grava os bytes de um nó (viés, inclinação, limiar).
    pub fn write_neuron_bytes(&mut self, node: usize, bias: u8, slope: u8, threshold: u8) {
        let offset = NEURON_GENE_OFFSET + node * 24;
        self.write_bits(offset, 8, bias as u32);
        self.write_bits(offset + 8, 8, slope as u32);
        self.write_bits(offset + 16, 8, threshold as u32);
    }

    fn set_neutral_neuron_genes(&mut self) {
        for node in 0..NEURAL_NODE_COUNT {
            let offset = NEURON_GENE_OFFSET + node * 24;
            for (gene, value) in NEUTRAL_NEURON_BYTES.iter().enumerate() {
                self.write_bits(offset + gene * 8, 8, *value);
            }
        }
    }

    /// V9.1.0 (A3): alelo de longevidade dentro do genoma.
    pub fn longevity_allele(&self) -> u16 {
        self.read_bits(LONGEVITY_OFFSET, LONGEVITY_BITS) as u16
    }

    pub fn set_longevity_allele(&mut self, allele: u16) {
        self.write_bits(LONGEVITY_OFFSET, LONGEVITY_BITS, allele as u32);
    }

    /// V9.1.0: genoma gravado pela V9.0.0 (207 bytes). Os genes dos
    /// neurônios entram neutros; a longevidade é escrita por quem carrega.
    pub fn from_pre_neuron_bytes(bits: [u8; PRE_NEURON_GENOME_BYTES]) -> Self {
        let mut genome = Self {
            bits: [0; GENOME_BYTES],
            chemistry: OnceLock::new(),
        };
        genome.bits[..PRE_NEURON_GENOME_BYTES].copy_from_slice(&bits);
        // Bits que sobravam no último byte da V9.0.0 pertencem agora aos
        // genes do primeiro nó: zera e escreve os neutros.
        genome.set_neutral_neuron_genes();
        genome.set_longevity_allele(0);
        genome
    }

    pub fn decode_connections(&self) -> Vec<DecodedConnection> {
        let live = self.live_nodes();
        let mut connections = Vec::with_capacity(CONNECTION_RECORDS / 2);
        for record_index in 0..CONNECTION_RECORDS {
            let (source, destination, weight_steps, active) = self.read_record(record_index);
            if active
                && is_legal_connection(source, destination)
                && connection_is_live(&live, source, destination)
            {
                connections.push(DecodedConnection {
                    source,
                    destination,
                    weight: weight_steps as f32 / 8.0,
                });
            }
        }
        connections
    }

    pub fn binary_string(&self) -> String {
        let mut binary = String::with_capacity(GENOME_BIT_COUNT);
        for bit_index in 0..GENOME_BIT_COUNT {
            binary.push(if self.bit(bit_index) { '1' } else { '0' });
        }
        binary
    }

    /// Representação compacta usada por telemetria agregada. Não deve ser
    /// modificada fora do genoma.
    pub fn bytes(&self) -> &[u8; GENOME_BYTES] {
        &self.bits
    }

    /// V13.3.0: genoma médio de um grupo: cada bit fica ligado se mais da
    /// metade do grupo tem ele ligado.
    pub fn majority<'a>(genomes: impl IntoIterator<Item = &'a Genome>) -> Option<Self> {
        let mut counts = [0u32; GENOME_BYTES * 8];
        let mut total = 0u32;
        for genome in genomes {
            total += 1;
            for (byte_index, byte) in genome.bits.iter().enumerate() {
                for bit in 0..8 {
                    counts[byte_index * 8 + bit] += u32::from((byte >> bit) & 1);
                }
            }
        }
        if total == 0 {
            return None;
        }
        let mut bits = [0u8; GENOME_BYTES];
        for (index, count) in counts.iter().enumerate() {
            if count * 2 > total {
                bits[index / 8] |= 1 << (index % 8);
            }
        }
        Some(Self { bits, chemistry: OnceLock::new() })
    }

    /// Reconstrói um genoma salvo sem reinterpretar ou mutar seus bits.
    pub fn from_bytes(bits: [u8; GENOME_BYTES]) -> Self {
        let mut genome = Self {
            bits,
            chemistry: OnceLock::new(),
        };
        genome.fold_legacy_activity();
        genome
    }

    /// V9.0.0: genoma gravado até a V8 (157 bytes). Os mutadores entram
    /// todos desligados e os canais P1–P3 são copiados para a região própria.
    /// Não aplica a regra antiga de atividade: quem chama faz
    /// [`Self::fold_legacy_activity`] depois de acertar a topologia.
    pub fn from_pre_mutator_bytes(bits: [u8; PRE_MUTATOR_GENOME_BYTES]) -> Self {
        let mut genome = Self {
            bits: [0; GENOME_BYTES],
            chemistry: OnceLock::new(),
        };
        genome.bits[..PRE_MUTATOR_GENOME_BYTES].copy_from_slice(&bits);
        genome.adopt_legacy_channels();
        genome.set_neutral_neuron_genes();
        genome
    }

    /// V9.0.0 (A4): copia os 9 bits de P1–P3 do lugar antigo (registro 63)
    /// para a região própria. O registro 63 fica como estava.
    fn adopt_legacy_channels(&mut self) {
        let value = self.read_bits(LEGACY_CHANNEL_OFFSET, CHANNEL_REGION_BITS);
        self.write_bits(CHANNEL_REGION_OFFSET, CHANNEL_REGION_BITS, value);
    }

    /// V9.0.0: até a V8 cada interno e motor tinha um bit de ligado. Um
    /// genoma salvo antes disso pode ter registros ativos apontando para um
    /// nó desligado; pela regra nova eles acordariam e mudariam o
    /// comportamento. Aqui eles são desligados (bit ativo = 0) e os bits
    /// antigos voltam a 1. Em genomas da V9 todos os bits já são 1, então a
    /// chamada não muda nada (é idempotente).
    pub fn fold_legacy_activity(&mut self) {
        let raw_on = |genome: &Self, slot: usize| -> bool {
            let index = if (INTERNAL_START..MOTOR_START).contains(&slot) {
                slot - INTERNAL_START
            } else if (MOTOR_START..SLOT_COUNT).contains(&slot) {
                INTERNAL_COUNT + slot - MOTOR_START
            } else {
                return true;
            };
            genome.bit(NEURAL_NODE_ACTIVITY_OFFSET + index)
        };
        let all_on = (0..NEURAL_NODE_ACTIVITY_BITS)
            .all(|index| self.bit(NEURAL_NODE_ACTIVITY_OFFSET + index));
        if all_on {
            return;
        }
        for record_index in 0..CONNECTION_RECORDS {
            let (source, destination, weight, active) = self.read_record(record_index);
            if active
                && is_legal_connection(source, destination)
                && !(raw_on(self, destination) && raw_on(self, source))
            {
                self.write_record(record_index, source, destination, weight, false);
            }
        }
        self.enable_all_neural_nodes();
    }

    /// Migra a topologia V18 (53 slots) para a V19 (56 slots). As quatro
    /// entradas antigas de alimento passam a ser visão, e os novos PF/PFx/PFy
    /// ocupam 23–25. Internos e motores são deslocados em três posições sem
    /// mudar sua identidade funcional.
    pub fn from_pre_food_pheromone_bytes(bits: [u8; PRE_MUTATOR_GENOME_BYTES]) -> Self {
        let mut genome = Self::from_pre_mutator_bytes(bits);
        for record_index in 0..CONNECTION_RECORDS {
            let (source, destination, weight, active) = genome.read_record(record_index);
            let valid = source < PRE_FOOD_PHEROMONE_SLOT_COUNT
                && destination < PRE_FOOD_PHEROMONE_SLOT_COUNT;
            let remap = |slot: usize| {
                if slot >= PRE_FOOD_PHEROMONE_INTERNAL_START {
                    slot + 3
                } else {
                    slot
                }
            };
            genome.write_record(
                record_index,
                remap(source),
                remap(destination),
                weight,
                active && valid,
            );
        }
        genome
    }

    /// Migra a V16: todos os nós começam ligados, preservando exatamente a
    /// topologia e o comportamento das populações Val 1/Val 2 já salvas.
    pub fn from_pre_neural_node_activity_bytes(
        bits: [u8; PRE_NEURAL_NODE_ACTIVITY_GENOME_BYTES],
    ) -> Self {
        let mut genome = Self::empty_with_default_sensor();
        genome.bits[..PRE_NEURAL_NODE_ACTIVITY_GENOME_BYTES].copy_from_slice(&bits);
        genome.chemistry = OnceLock::new();
        genome.enable_all_neural_nodes();
        genome.adopt_legacy_channels();
        genome
    }

    /// Migra o genoma de 1.216 bits: preserva a fiação e os canais químicos,
    /// preenchendo o novo alelo com o alcance histórico de 240 unidades.
    pub fn from_pre_food_sensor_range_bytes(
        bits: [u8; PRE_FOOD_SENSOR_RANGE_GENOME_BYTES],
    ) -> Self {
        let mut genome = Self::empty_with_default_sensor();
        genome.bits[..PRE_FOOD_SENSOR_RANGE_GENOME_BYTES].copy_from_slice(&bits);
        genome.chemistry = OnceLock::new();
        genome.write_bits(
            FOOD_SENSOR_ALLELE_OFFSET,
            FOOD_SENSOR_ALLELE_BITS,
            DEFAULT_FOOD_SENSOR_ALLELE,
        );
        genome.adopt_legacy_channels();
        genome
    }

    /// Fenótipo hereditário do alcance de alimento. A curva logarítmica deixa
    /// aumentos e reduções proporcionais comparáveis e mantém o alelo padrão
    /// exatamente no alcance histórico de 240 unidades.
    pub fn food_sensor_range(&self) -> f32 {
        let allele = self.read_bits(FOOD_SENSOR_ALLELE_OFFSET, FOOD_SENSOR_ALLELE_BITS) as f32;
        let exponent =
            (allele - DEFAULT_FOOD_SENSOR_ALLELE as f32) / DEFAULT_FOOD_SENSOR_ALLELE as f32;
        (DEFAULT_FOOD_SENSOR_RANGE * 2.0_f32.dpowf(exponent))
            .clamp(MIN_FOOD_SENSOR_RANGE, MAX_FOOD_SENSOR_RANGE)
    }

    /// Nós que funcionam, na ordem dos 19 internos e depois dos 12 motores.
    /// V9.0.0: não vem mais de um bit; é o resultado de [`Self::live_nodes`].
    pub fn neural_node_activity(&self) -> [bool; NEURAL_NODE_COUNT] {
        self.live_nodes()
    }

    /// V9.0.0: um nó funciona (e custa) só se fizer parte de um caminho
    /// efetivo de algum sensor até algum motor:
    /// 1. alcançável a partir dos sensores por registros ativos e legais;
    /// 2. para internos, alcança um motor que também é alcançável.
    /// Interno que só recebe (não chega a motor) ou que só envia (ninguém o
    /// alimenta, então a saída é sempre 0) fica parado e não paga. Motor sem
    /// nenhuma ligação efetiva chegando também.
    pub fn live_nodes(&self) -> [bool; NEURAL_NODE_COUNT] {
        // Ligação que chega no motor que a espécie não tem não existe.
        let missing = self.species().missing_motor();
        let mut candidates = [(0usize, 0usize); CONNECTION_RECORDS];
        let mut count = 0;
        for record_index in 0..CONNECTION_RECORDS {
            let (source, destination, _, active) = self.read_record(record_index);
            if active && is_legal_connection(source, destination) && missing != Some(destination) {
                candidates[count] = (source, destination);
                count += 1;
            }
        }
        let candidates = &candidates[..count];
        // 1. Para frente, a partir dos sensores.
        let mut reached = [false; SLOT_COUNT];
        reached[..INTERNAL_START].iter_mut().for_each(|slot| *slot = true);
        loop {
            let mut changed = false;
            for &(source, destination) in candidates {
                if reached[source] && !reached[destination] {
                    reached[destination] = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        // 2. Para trás, a partir dos motores alcançados.
        let mut useful = [false; SLOT_COUNT];
        for slot in MOTOR_START..SLOT_COUNT {
            useful[slot] = reached[slot];
        }
        loop {
            let mut changed = false;
            for &(source, destination) in candidates {
                if source >= INTERNAL_START && reached[source] && useful[destination] && !useful[source] {
                    useful[source] = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        std::array::from_fn(|index| {
            let slot = if index < INTERNAL_COUNT {
                INTERNAL_START + index
            } else {
                MOTOR_START + index - INTERNAL_COUNT
            };
            useful[slot]
        })
    }

    /// Migra genomas gravados antes da expansão química. A topologia antiga
    /// é preservada: Sm passa a ler PG; Fx/Fy e todos internos/motores são
    /// deslocados para seus slots novos.
    pub fn from_pre_pheromone_bytes(bits: [u8; PRE_FOOD_SENSOR_RANGE_GENOME_BYTES]) -> Self {
        let mut genome = Self::empty_with_default_sensor();
        for record_index in 0..CONNECTION_RECORDS {
            let offset = record_index * BITS_PER_RECORD;
            let source = read_bits_from(&bits, offset, 6) as usize;
            let destination = read_bits_from(&bits, offset + 6, 6) as usize;
            let encoded_weight = read_bits_from(&bits, offset + 12, 6) as i8;
            let weight_steps = if encoded_weight & 0b10_0000 != 0 {
                encoded_weight - 64
            } else {
                encoded_weight
            };
            let active = read_bits_from(&bits, offset + 18, 1) != 0;
            genome.write_record(
                record_index,
                remap_pre_pheromone_slot(source),
                remap_pre_pheromone_slot(destination),
                weight_steps,
                active,
            );
        }
        genome.adopt_legacy_channels();
        genome
    }

    /// Converte o genoma usado pela versão com 10 sensores e 5 motores para
    /// os dois sensores de força e o motor de fagocitose atuais. Os bits da
    /// conexão são preservados; apenas os índices de slots posteriores aos
    /// sensores antigos são deslocados em dois posições.
    pub fn from_legacy_v2_bytes(bits: [u8; PRE_FOOD_SENSOR_RANGE_GENOME_BYTES]) -> Self {
        let mut genome = Self::empty_with_default_sensor();
        for record_index in 0..CONNECTION_RECORDS {
            let offset = record_index * BITS_PER_RECORD;
            let source = read_bits_from(&bits, offset, 6) as usize;
            let destination = read_bits_from(&bits, offset + 6, 6) as usize;
            let encoded_weight = read_bits_from(&bits, offset + 12, 6) as i8;
            let weight_steps = if encoded_weight & 0b10_0000 != 0 {
                encoded_weight - 64
            } else {
                encoded_weight
            };
            let active = read_bits_from(&bits, offset + 18, 1) != 0;
            genome.write_record(
                record_index,
                remap_legacy_v2_slot(source),
                remap_legacy_v2_slot(destination),
                weight_steps,
                active,
            );
        }
        genome.adopt_legacy_channels();
        genome
    }

    /// Converte o genoma salvo antes dos sensores de contato. Os slots
    /// internos e motores antigos são deslocados em dois índices, sem mudar
    /// a topologia funcional herdada.
    pub fn from_legacy_v1_bytes(bits: [u8; LEGACY_V1_GENOME_BYTES]) -> Self {
        let mut genome = Self::empty_with_default_sensor();
        for record_index in 0..CONNECTION_RECORDS {
            let offset = record_index * 17;
            let source = read_bits_from(&bits, offset, 5) as usize;
            let destination = read_bits_from(&bits, offset + 5, 5) as usize;
            let encoded_weight = read_bits_from(&bits, offset + 10, 6) as i8;
            let weight_steps = if encoded_weight & 0b10_0000 != 0 {
                encoded_weight - 64
            } else {
                encoded_weight
            };
            let active = read_bits_from(&bits, offset + 16, 1) != 0;
            genome.write_record(
                record_index,
                remap_legacy_v1_slot(source),
                remap_legacy_v1_slot(destination),
                weight_steps,
                active,
            );
        }
        genome.adopt_legacy_channels();
        genome
    }

    /// Similaridade exata de Hamming entre dois genomas, no intervalo [0, 1].
    pub fn similarity_to(&self, other: &Self) -> f32 {
        let different_bits = (0..GENOME_BIT_COUNT)
            .filter(|&bit_index| self.bit(bit_index) != other.bit(bit_index))
            .count();
        1.0 - different_bits as f32 / GENOME_BIT_COUNT as f32
    }

    /// Cor de linhagem derivada continuamente de todos os bits hereditários.
    /// cada bit tem influência pequena, portanto mutações leves preservam a cor.
    pub fn genetic_rgb(&self) -> [u8; 3] {
        let projection_x = self.color_projection(0xA24B_AED4_963E_E407);
        let projection_y = self.color_projection(0x9FB2_1C65_1E98_DF25);
        let projection_light = self.color_projection(0xC13F_A9A9_02A6_328F);

        let hue = projection_y
            .datan2(projection_x)
            .to_degrees()
            .rem_euclid(360.0);
        let chroma = (projection_x * projection_x + projection_y * projection_y).sqrt();
        let saturation = 0.43 + 0.34 * (15.0 * chroma).dtanh();
        let lightness = 0.60 + 0.12 * (13.0 * projection_light).dtanh();
        hsl_to_rgb(hue, saturation, lightness)
    }

    pub fn genetic_hex(&self) -> String {
        let [red, green, blue] = self.genetic_rgb();
        format!("#{red:02X}{green:02X}{blue:02X}")
    }

    /// Três IDs químicos globais escolhidos por uma região regulatória do
    /// genoma. Colisões são normalizadas para que P1/P2/P3 sempre apontem a
    /// canais distintos.
    pub fn pheromone_channels(&self) -> [u8; 3] {
        self.chemistry().channels
    }

    fn chemistry(&self) -> ChemicalIdentity {
        *self.chemistry.get_or_init(|| ChemicalIdentity {
            signature: self.compute_pheromone_signature(),
            channels: self.compute_pheromone_channels(),
        })
    }

    fn compute_pheromone_channels(&self) -> [u8; 3] {
        let mut channels = [
            self.read_bits(CHANNEL_REGION_OFFSET, 3) as u8,
            self.read_bits(CHANNEL_REGION_OFFSET + 3, 3) as u8,
            self.read_bits(CHANNEL_REGION_OFFSET + 6, 3) as u8,
        ];
        // V14.0.0: nas duas espécies, P3 é sempre o feromônio do canibal.
        if self.species() != Species::Free {
            channels[2] = CANNIBAL_CHANNEL;
        }
        for index in 1..channels.len() {
            while channels[..index].contains(&channels[index]) {
                channels[index] = (channels[index] + 1) % 8;
            }
        }
        channels
    }

    /// Assinatura contínua da linhagem usada pelo feromônio PG. Ela é uma
    /// projeção dos bits, por isso mutações pequenas só deslocam levemente o
    /// sinal químico, como já acontece com a cor genética.
    pub fn pheromone_signature(&self) -> Vec2 {
        self.chemistry().signature
    }

    fn compute_pheromone_signature(&self) -> Vec2 {
        let signature = vec2(
            self.color_projection(0xE1A3_7C5D_92F0_4B16),
            self.color_projection(0x7B10_CE34_6D8A_215F),
        );
        if signature.length_squared() < 0.000_001 {
            vec2(1.0, 0.0)
        } else {
            signature.normalize()
        }
    }

    fn color_projection(&self, salt: u64) -> f32 {
        let mut sum = 0i32;
        for bit_index in 0..GENOME_BIT_COUNT {
            let gene_sign = if self.bit(bit_index) { 1 } else { -1 };
            let weight_sign = if mix_bit(bit_index as u64 ^ salt) & 1 == 0 {
                1
            } else {
                -1
            };
            sum += gene_sign * weight_sign;
        }
        sum as f32 / GENOME_BIT_COUNT as f32
    }

    pub(crate) fn empty_with_default_sensor() -> Self {
        let mut genome = Self {
            bits: [0; GENOME_BYTES],
            chemistry: OnceLock::new(),
        };
        genome.set_neutral_neuron_genes();
        genome.write_bits(
            FOOD_SENSOR_ALLELE_OFFSET,
            FOOD_SENSOR_ALLELE_BITS,
            DEFAULT_FOOD_SENSOR_ALLELE,
        );
        genome.enable_all_neural_nodes();
        genome
    }

    fn connection_uses_active_nodes(&self, source: usize, destination: usize) -> bool {
        connection_is_live(&self.live_nodes(), source, destination)
    }

    /// Diz se um neurônio interno ou motor está habilitado pelo seu bit
    /// hereditário. Sensores externos são partes fixas da fisiologia e, por
    /// isso, retornam `false` aqui em vez de fingirem ter um gene próprio.
    pub fn neural_slot_is_active(&self, slot: usize) -> bool {
        let index = if (INTERNAL_START..MOTOR_START).contains(&slot) {
            slot - INTERNAL_START
        } else if (MOTOR_START..SLOT_COUNT).contains(&slot) {
            INTERNAL_COUNT + slot - MOTOR_START
        } else {
            return false;
        };
        self.live_nodes()[index]
    }

    fn set_neural_slot_active(&mut self, slot: usize, active: bool) {
        let index = if (INTERNAL_START..MOTOR_START).contains(&slot) {
            slot - INTERNAL_START
        } else if (MOTOR_START..SLOT_COUNT).contains(&slot) {
            INTERNAL_COUNT + slot - MOTOR_START
        } else {
            return;
        };
        self.set_bit(NEURAL_NODE_ACTIVITY_OFFSET + index, active);
    }

    fn enable_all_neural_nodes(&mut self) {
        for index in 0..NEURAL_NODE_ACTIVITY_BITS {
            self.set_bit(NEURAL_NODE_ACTIVITY_OFFSET + index, true);
        }
    }

    fn enable_all_motor_nodes(&mut self) {
        for motor in 0..MOTOR_SLOT_COUNT {
            self.set_neural_slot_active(MOTOR_START + motor, true);
        }
    }

    fn enable_directional_motor_group(&mut self) {
        for motor in 0..4 {
            self.set_neural_slot_active(MOTOR_START + motor, true);
        }
    }

    fn read_record(&self, record_index: usize) -> (usize, usize, i8, bool) {
        let offset = record_index * BITS_PER_RECORD;
        let source = self.read_bits(offset, 6) as usize;
        let destination = self.read_bits(offset + 6, 6) as usize;
        let encoded_weight = self.read_bits(offset + 12, 6) as i8;
        let weight_steps = if encoded_weight & 0b10_0000 != 0 {
            encoded_weight - 64
        } else {
            encoded_weight
        };
        let active = self.read_bits(offset + 18, 1) != 0;
        (source, destination, weight_steps, active)
    }

    pub fn write_record(
        &mut self,
        record_index: usize,
        source: usize,
        destination: usize,
        weight_steps: i8,
        active: bool,
    ) {
        let offset = record_index * BITS_PER_RECORD;
        self.write_bits(offset, 6, source as u32);
        self.write_bits(offset + 6, 6, destination as u32);
        self.write_bits(offset + 12, 6, (weight_steps as u8 & 0b11_1111) as u32);
        self.write_bits(offset + 18, 1, active as u32);
    }

    fn read_bits(&self, offset: usize, length: usize) -> u32 {
        let mut value = 0;
        for bit_index in offset..offset + length {
            value = (value << 1) | self.bit(bit_index) as u32;
        }
        value
    }

    fn write_bits(&mut self, offset: usize, length: usize, value: u32) {
        for relative_index in 0..length {
            let shift = length - 1 - relative_index;
            self.set_bit(offset + relative_index, (value >> shift) & 1 != 0);
        }
    }

    /// V10.0.2: o mesmo genoma com estes bits trocados (reconstrói a mãe a
    /// partir da filha e dos bits que mudaram no nascimento).
    pub fn with_flipped_bits(&self, bits: &[u16]) -> Genome {
        let mut genome = self.clone();
        for &bit in bits {
            if (bit as usize) < GENOME_BIT_COUNT {
                genome.flip_bit(bit as usize);
            }
        }
        genome
    }

    fn bit(&self, bit_index: usize) -> bool {
        let byte_index = bit_index / 8;
        let mask = 1 << (7 - bit_index % 8);
        self.bits[byte_index] & mask != 0
    }

    fn set_bit(&mut self, bit_index: usize, value: bool) {
        self.chemistry = OnceLock::new();
        let byte_index = bit_index / 8;
        let mask = 1 << (7 - bit_index % 8);
        if value {
            self.bits[byte_index] |= mask;
        } else {
            self.bits[byte_index] &= !mask;
        }
    }

    fn flip_bit(&mut self, bit_index: usize) {
        self.chemistry = OnceLock::new();
        let byte_index = bit_index / 8;
        self.bits[byte_index] ^= 1 << (7 - bit_index % 8);
    }
}

/// A1: trecho de bits de cada região.
fn region_span(region: usize) -> Option<(usize, usize)> {
    match region {
        0 => Some((0, NEURAL_GENOME_BITS)),
        1 => Some((FOOD_SENSOR_ALLELE_OFFSET, FOOD_SENSOR_ALLELE_BITS)),
        2 => Some((CHANNEL_REGION_OFFSET, CHANNEL_REGION_BITS)),
        3 => Some((LONGEVITY_OFFSET, LONGEVITY_BITS)),
        4 => Some((MUTATOR_OFFSET, MUTATOR_COUNT * MUTATOR_BITS)),
        5 => Some((NEURON_GENE_OFFSET, NEURON_GENE_BITS)),
        _ => None,
    }
}

/// Ligação efetiva pela regra da V9: destino funcionando e, se a origem for
/// um interno, origem funcionando também.
fn connection_is_live(live: &[bool; NEURAL_NODE_COUNT], source: usize, destination: usize) -> bool {
    let node = |slot: usize| -> Option<usize> {
        if (INTERNAL_START..MOTOR_START).contains(&slot) {
            Some(slot - INTERNAL_START)
        } else if (MOTOR_START..SLOT_COUNT).contains(&slot) {
            Some(INTERNAL_COUNT + slot - MOTOR_START)
        } else {
            None
        }
    };
    let destination_live = node(destination).map_or(false, |index| live[index]);
    let source_live = node(source).map_or(true, |index| live[index]);
    destination_live && source_live
}

fn is_legal_connection(source: usize, destination: usize) -> bool {
    source < MOTOR_START && (INTERNAL_START..SLOT_COUNT).contains(&destination)
}

fn remap_legacy_v1_slot(slot: usize) -> usize {
    remap_legacy_v2_slot(if slot >= 8 { slot + 2 } else { slot })
}

fn remap_legacy_v2_slot(slot: usize) -> usize {
    // A versão anterior tinha sensores 0..9 e internos a partir de 10.
    // Agora Fcx/Fcy ocupam 10/11, deslocando internos e motores.
    if slot >= 10 { slot + 2 } else { slot }
}

fn remap_pre_pheromone_slot(slot: usize) -> usize {
    match slot {
        0..=9 => slot,
        10 => 21,
        11 => 22,
        _ => slot + 11,
    }
}

fn read_bits_from(bits: &[u8], offset: usize, length: usize) -> u32 {
    let mut value = 0;
    for bit_index in offset..offset + length {
        let byte_index = bit_index / 8;
        let mask = 1 << (7 - bit_index % 8);
        value = (value << 1) | (bits[byte_index] & mask != 0) as u32;
    }
    value
}

fn next_u32(random_state: &mut u64) -> u32 {
    *random_state = random_state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1);
    (*random_state >> 32) as u32
}

fn mix_bit(mut value: u64) -> u64 {
    value ^= value >> 30;
    value = value.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}

fn hsl_to_rgb(hue: f32, saturation: f32, lightness: f32) -> [u8; 3] {
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let hue_section = hue / 60.0;
    let secondary = chroma * (1.0 - (hue_section.rem_euclid(2.0) - 1.0).abs());
    let (red, green, blue) = match hue_section as u32 {
        0 => (chroma, secondary, 0.0),
        1 => (secondary, chroma, 0.0),
        2 => (0.0, chroma, secondary),
        3 => (0.0, secondary, chroma),
        4 => (secondary, 0.0, chroma),
        _ => (chroma, 0.0, secondary),
    };
    let offset = lightness - chroma / 2.0;
    [red, green, blue].map(|channel| ((channel + offset) * 255.0).round() as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_especie_nasce_e_fica_sem_o_motor_que_nao_tem() {
        let mut random = 23u64;
        for (founder, missing) in [(Genome::vegetarian(), PHAGOCYTOSE_MOTOR_SLOT), (Genome::cannibal(), BURN_MOTOR_SLOT)] {
            assert_eq!(founder.species().missing_motor(), Some(missing));
            for record in 0..CONNECTION_RECORDS {
                let (_, destination, _, active) = founder.read_record(record);
                assert!(!(active && destination == missing));
            }
            let mut genome = founder;
            for _ in 0..400 {
                genome = Genome::mutated_from(&genome, &mut random);
                assert!(!genome.neural_slot_is_active(missing));
                assert!(genome.decode_connections().iter().all(|c| c.destination != missing));
            }
        }
        // Mesmo com a ligação escrita à mão, o canibal não ganha o Queimar.
        let mut forced = Genome::cannibal();
        forced.wire_free_record(CONSTANT_SLOT, BURN_MOTOR_SLOT, 24);
        assert!(!forced.neural_slot_is_active(BURN_MOTOR_SLOT));
        assert_eq!(Species::Free.missing_motor(), None);
    }

    #[test]
    fn a_especie_nunca_muta_e_o_vegetariano_nunca_fagocita() {
        let mut random = 11u64;
        for (founder, species) in [(Genome::vegetarian(), Species::Vegetarian), (Genome::cannibal(), Species::Cannibal)] {
            let mut genome = founder;
            for _ in 0..400 {
                genome = Genome::mutated_from(&genome, &mut random);
                assert_eq!(genome.species(), species);
                assert_eq!(genome.pheromone_channels()[2], CANNIBAL_CHANNEL);
                assert!(!genome.pheromone_channels()[..2].contains(&CANNIBAL_CHANNEL));
            }
        }
        // Mesmo com a ligação escrita à mão, o motor não existe no vegetariano.
        let mut forced = Genome::vegetarian();
        forced.wire_free_record(CONSTANT_SLOT, PHAGOCYTOSE_MOTOR_SLOT, 24);
        assert!(forced.decode_connections().iter().all(|c| c.destination != PHAGOCYTOSE_MOTOR_SLOT));
        let free = forced.with_species(Species::Free);
        assert!(free.decode_connections().iter().any(|c| c.destination == PHAGOCYTOSE_MOTOR_SLOT));
    }

    #[test]
    fn genomas_de_antes_das_especies_nao_tem_especie() {
        for genome in [Genome::baseline(), Genome::baseline_automutation(), Genome::food_gradient_ideal()] {
            assert_eq!(genome.species(), Species::Free);
            assert!(genome.pheromone_channels().iter().all(|channel| *channel < CANNIBAL_CHANNEL));
        }
    }

    #[test]
    fn fundadores_das_especies_nascem_com_a_fiacao_combinada() {
        let wired = |genome: &Genome, source, destination| {
            genome.decode_connections().iter().any(|c| c.source == source && c.destination == destination)
        };
        let vegetarian = Genome::vegetarian();
        assert!(wired(&vegetarian, P3_X_SLOT, MOTOR_START) && wired(&vegetarian, P3_Y_SLOT, MOTOR_START + 3));
        assert!(!vegetarian.decode_connections().iter().any(|c| c.destination == EMIT_P3_MOTOR_SLOT));
        let cannibal = Genome::cannibal();
        assert!(wired(&cannibal, CONSTANT_SLOT, EMIT_P3_MOTOR_SLOT));
        assert!(wired(&cannibal, CONTACT_SLOT, PHAGOCYTOSE_MOTOR_SLOT) && wired(&cannibal, P3_SLOT, PHAGOCYTOSE_MOTOR_SLOT));
    }

    #[test]
    fn random_genome_decodes_to_half_of_its_records_as_active_connections() {
        let mut state = 42;
        let genome = Genome::random(&mut state);
        // V9: das 32 ligações ativas, só entram as que estão num caminho de
        // sensor até motor.
        let decoded = genome.decode_connections();
        assert!(!decoded.is_empty() && decoded.len() <= CONNECTION_RECORDS / 2);
        let live = genome.live_nodes();
        assert!(decoded.iter().all(|c| connection_is_live(&live, c.source, c.destination)));
    }

    #[test]
    fn mutation_keeps_the_compact_genome_size() {
        let mut state = 42;
        let parent = Genome::random(&mut state);
        let child = Genome::mutated_from(&parent, &mut state);
        assert_eq!(child.bits.len(), GENOME_BYTES);
    }

    #[test]
    fn motor_minimum_keeps_the_four_direct_food_paths_active() {
        let mut state = 910;
        let genome = Genome::random_with_motor_minimum(&mut state);
        let connections = genome.decode_connections();

        for (source, destination) in [
            (0, MOTOR_START),
            (1, MOTOR_START + 1),
            (2, MOTOR_START + 2),
            (3, MOTOR_START + 3),
        ] {
            assert!(connections.iter().any(|connection| {
                connection.source == source && connection.destination == destination
            }));
        }
    }

    #[test]
    fn food_sensor_allele_is_hereditary_and_changes_genetic_readings() {
        let mut state = 911;
        let baseline = Genome::random(&mut state);
        let mut short_range = baseline.clone();
        let mut long_range = baseline.clone();
        short_range.write_bits(FOOD_SENSOR_ALLELE_OFFSET, FOOD_SENSOR_ALLELE_BITS, 0);
        long_range.write_bits(FOOD_SENSOR_ALLELE_OFFSET, FOOD_SENSOR_ALLELE_BITS, 31);

        assert!((baseline.food_sensor_range() - DEFAULT_FOOD_SENSOR_RANGE).abs() < 0.001);
        assert!(short_range.food_sensor_range() < DEFAULT_FOOD_SENSOR_RANGE);
        assert!(long_range.food_sensor_range() > DEFAULT_FOOD_SENSOR_RANGE);
        assert!(short_range.similarity_to(&long_range) < 1.0);
        assert_ne!(
            short_range.pheromone_signature(),
            long_range.pheromone_signature()
        );
    }

    #[test]
    fn old_genome_migrates_to_the_historical_sensor_range() {
        let legacy = [0b1010_0101; PRE_FOOD_SENSOR_RANGE_GENOME_BYTES];
        let migrated = Genome::from_pre_food_sensor_range_bytes(legacy);

        assert_eq!(
            &migrated.bytes()[..PRE_FOOD_SENSOR_RANGE_GENOME_BYTES],
            &legacy
        );
        assert!((migrated.food_sensor_range() - DEFAULT_FOOD_SENSOR_RANGE).abs() < 0.001);
    }

    #[test]
    fn v9_node_works_only_on_a_path_from_sensor_to_motor() {
        let mut genome = Genome::empty_with_default_sensor();
        let i0 = INTERNAL_START;
        let i1 = INTERNAL_START + 1;
        let i2 = INTERNAL_START + 2;
        // Caminho completo: sensor 0 -> I0 -> motor esquerdo.
        genome.write_record(0, 0, i0, 8, true);
        genome.write_record(1, i0, MOTOR_START, 8, true);
        // I1 só recebe (beco sem saída): não funciona, não paga.
        genome.write_record(2, 1, i1, 8, true);
        // I2 só envia (ninguém o alimenta): saída sempre 0, não funciona.
        genome.write_record(3, i2, MOTOR_START + 1, 8, true);
        let live = genome.live_nodes();
        assert!(live[0], "I0 no caminho");
        assert!(!live[1], "I1 beco sem saída");
        assert!(!live[2], "I2 sem entrada");
        assert!(live[INTERNAL_COUNT], "motor esquerdo alimentado");
        assert!(!live[INTERNAL_COUNT + 1], "motor direito só tem I2 morto");
        assert!(!live[INTERNAL_COUNT + 5], "Fagocitar sem ligação");
        assert_eq!(genome.decode_connections().len(), 2);
        let mut brain = crate::simulation::brain::Brain::default();
        brain.configure_network(genome.decode_connections(), genome.neural_node_activity());
        assert_eq!(brain.active_node_count(), 2);
    }

    #[test]
    fn v9_inactive_record_wakes_a_motor_by_itself() {
        let mut genome = Genome::empty_with_default_sensor();
        genome.write_record(0, 7, MOTOR_START + 5, 8, false);
        assert!(!genome.live_nodes()[INTERNAL_COUNT + 5]);
        genome.write_record(0, 7, MOTOR_START + 5, 8, true);
        assert!(genome.live_nodes()[INTERNAL_COUNT + 5]);
        assert_eq!(genome.decode_connections().len(), 1);
    }

    #[test]
    fn v9_legacy_genome_keeps_its_effective_wiring() {
        let mut state = 912;
        let mut genome = Genome::random(&mut state);
        genome.write_record(0, 0, MOTOR_START, 8, true);
        // Até a V8: o motor esquerdo desligado pelo bit matava a ligação.
        genome.set_neural_slot_active(MOTOR_START, false);
        let loaded = Genome::from_bytes(*genome.bytes());
        assert!(!loaded.decode_connections().iter().any(|connection| {
            connection.destination == MOTOR_START
        }));
        // Os bits antigos voltam a 1 e a chamada é idempotente.
        assert!((0..NEURAL_NODE_ACTIVITY_BITS)
            .all(|index| loaded.bit(NEURAL_NODE_ACTIVITY_OFFSET + index)));
        let again = Genome::from_bytes(*loaded.bytes());
        assert_eq!(again.bytes(), loaded.bytes());
    }

    #[test]
    fn v9_mutation_never_touches_the_vestigial_activity_bits() {
        let mut state = 77;
        let mut genome = Genome::baseline();
        for _ in 0..3_000 {
            genome = Genome::mutated_from(&genome, &mut state);
        }
        assert!((0..NEURAL_NODE_ACTIVITY_BITS)
            .all(|index| genome.bit(NEURAL_NODE_ACTIVITY_OFFSET + index)));
    }

    #[test]
    fn a2_neutral_neuron_is_the_old_neuron() {
        let neutral = NeuronParams::NEUTRAL;
        for x in [-3.0f32, -0.4, 0.0, 0.3, 1.7] {
            let old = 2.0 / (1.0 + (-x).dexp()) - 1.0;
            assert!((neutral.internal(x) - old).abs() < 1e-6);
            assert!((neutral.motor(x) - old.max(0.0)).abs() < 1e-6);
        }
        assert_eq!(neuron_params_from_bytes(128, 128, 0), NeuronParams::NEUTRAL);
        let genome = Genome::empty_with_default_sensor();
        assert!(genome.neuron_params().iter().all(|p| *p == NeuronParams::NEUTRAL));
    }

    #[test]
    fn a2_below_threshold_nothing_above_it_rescaled() {
        let p = NeuronParams { bias: 0.0, slope: 1.0, threshold: 0.5 };
        assert_eq!(p.motor(0.5), 0.0, "ativação 0,245 < 0,5");
        let strong = p.motor(4.0); // ativação ~0,964
        assert!(strong > 0.9 && strong <= 1.0, "{strong}");
        assert_eq!(p.internal(-0.5), 0.0);
        assert!(p.internal(-4.0) < -0.9, "interno mantém o sinal");
        let ranges = [neuron_params_from_bytes(0, 0, 255), neuron_params_from_bytes(255, 255, 0)];
        assert!((ranges[0].bias + 4.0).abs() < 1e-4 && (ranges[0].slope - 0.25).abs() < 1e-4);
        assert!((ranges[0].threshold - 0.95).abs() < 1e-4);
        assert!(ranges[1].bias < 4.0 && ranges[1].slope < 4.0);
    }

    #[test]
    fn a2_baseline_burn_waits_for_half_activation_and_founders_vary() {
        let baseline = Genome::baseline();
        let burn = baseline.neuron_params()[INTERNAL_COUNT + (BURN_MOTOR_SLOT - MOTOR_START)];
        assert!((burn.threshold - 0.5).abs() < 0.01);
        let mut state = 3;
        let founder = Genome::random(&mut state);
        let params = founder.neuron_params();
        assert!(params.iter().all(|p| p.threshold <= 0.31 && p.bias.abs() <= 0.26));
        assert!(params.iter().any(|p| p.threshold > 0.0));
    }

    #[test]
    fn a3_longevity_lives_in_the_genome_and_v9_0_genomes_migrate() {
        let mut genome = Genome::baseline();
        genome.set_longevity_allele(40_000);
        assert_eq!(genome.longevity_allele(), 40_000);
        let plain = Genome::baseline();
        assert!(genome.similarity_to(&plain) < 1.0, "longevidade entra na semelhança");
        let mut old = [0u8; PRE_NEURON_GENOME_BYTES];
        old.copy_from_slice(&genome.bytes()[..PRE_NEURON_GENOME_BYTES]);
        let migrated = Genome::from_pre_neuron_bytes(old);
        assert_eq!(migrated.decode_connections().len(), genome.decode_connections().len());
        assert!(migrated.neuron_params().iter().all(|p| *p == NeuronParams::NEUTRAL));
        assert_eq!(migrated.longevity_allele(), 0, "quem carrega escreve a longevidade");
    }

    #[test]
    fn a4_v8_genome_keeps_channels_and_wiring_in_the_new_layout() {
        let mut state = 31;
        let mut old = Genome::random(&mut state);
        old.write_bits(LEGACY_CHANNEL_OFFSET, 9, 0b011_101_110);
        let mut bytes = [0u8; PRE_MUTATOR_GENOME_BYTES];
        bytes.copy_from_slice(&old.bytes()[..PRE_MUTATOR_GENOME_BYTES]);
        let migrated = Genome::from_pre_mutator_bytes(bytes);
        assert_eq!(migrated.pheromone_channels(), [3, 5, 6]);
        assert!(migrated.mutators().is_empty(), "mutadores começam desligados");
        assert_eq!(migrated.decode_connections().len(), old.decode_connections().len());
        // Mudar o registro 63 não mexe mais nos canais.
        let mut changed = migrated.clone();
        changed.write_record(63, 5, MOTOR_START, 3, true);
        assert_eq!(changed.pheromone_channels(), [3, 5, 6]);
    }

    #[test]
    fn a1_neutral_genome_has_no_multipliers() {
        let genome = Genome::baseline();
        assert!(genome.mutation_multipliers().is_none());
        assert_eq!(mutator_factor(8), 1.0);
        assert_eq!(mutator_factor(0), 0.0);
        assert!((mutator_factor(15) - 8.0).abs() < 1e-4);
        assert!((mutator_factor(1) - 0.125).abs() < 1e-4);
    }

    #[test]
    fn a1_layers_multiply() {
        let mut genome = Genome::baseline();
        genome.write_mutator(0, true, MutatorTarget::Global, 15);
        genome.write_mutator(1, true, MutatorTarget::Record(5), 15);
        genome.write_mutator(2, true, MutatorTarget::Field(5, 2), 1);
        let factors = genome.mutation_multipliers().unwrap();
        let origin = 5 * BITS_PER_RECORD;
        let weight = 5 * BITS_PER_RECORD + 12;
        assert!((factors[0] - 8.0).abs() < 1e-3, "só o geral");
        assert!((factors[origin] - 64.0).abs() < 1e-2, "geral × registro");
        assert!((factors[weight] - 8.0).abs() < 1e-2, "geral × registro × campo (1/8)");
        assert_eq!(genome.mutators().len(), 3);
        assert!((factors[LONGEVITY_OFFSET] - 8.0).abs() < 1e-3, "geral alcança a longevidade");
    }

    #[test]
    fn v9_3_only_micro_targets_can_freeze() {
        let mut genome = Genome::baseline();
        genome.write_mutator(0, true, MutatorTarget::Global, 0);
        genome.write_mutator(1, true, MutatorTarget::Region(4), 0);
        genome.write_mutator(2, true, MutatorTarget::Record(0), 0);
        let factors = genome.mutation_multipliers().unwrap();
        assert!((factors[BITS_PER_RECORD * 5] - 0.125).abs() < 1e-4, "geral tem piso 1/8");
        assert!((factors[MUTATOR_OFFSET] - 0.125 * 0.125).abs() < 1e-5, "geral × região, sem zerar");
        assert_eq!(factors[0], 0.0, "o registro pode congelar");
    }

    #[test]
    fn v9_3_a_zeroed_mutator_that_switches_on_is_neutral() {
        let mut genome = Genome::baseline();
        genome.set_bit(MUTATOR_OFFSET + 4 * MUTATOR_BITS, true);
        let mutators = genome.mutators();
        assert_eq!(mutators.len(), 1);
        assert_eq!(mutators[0].target, MutatorTarget::Global);
        assert_eq!(mutators[0].level, 8);
        assert_eq!(mutators[0].factor, 1.0);
    }

    #[test]
    fn v13_3_majority_keeps_bits_held_by_most() {
        let a = Genome::baseline();
        let b = Genome::baseline_automutation();
        let average = Genome::majority([&a, &a, &b]).unwrap();
        assert_eq!(average.bytes(), a.bytes());
        assert!(Genome::majority(std::iter::empty::<&Genome>()).is_none());
    }

    #[test]
    fn v9_3_baseline_automutation_explores_more() {
        let plain = Genome::baseline();
        let auto = Genome::baseline_automutation();
        assert_eq!(auto.decode_connections().len(), plain.decode_connections().len());
        assert_eq!(auto.neuron_params(), plain.neuron_params());
        let factors = auto.mutation_multipliers().unwrap();
        assert!((factors[0] - mutator_factor(12)).abs() < 1e-4);
        assert!((factors[NEURON_GENE_OFFSET] - mutator_factor(12) * mutator_factor(13)).abs() < 1e-3);
    }

    #[test]
    fn a1_boost_raises_the_number_of_mutations() {
        let count = |genome: &Genome| {
            let mut state = 11;
            let mut flips = 0usize;
            for _ in 0..400 {
                let child = Genome::mutated_from(genome, &mut state);
                flips += (0..GENOME_BIT_COUNT).filter(|&bit| child.bit(bit) != genome.bit(bit)).count();
            }
            flips
        };
        let plain = Genome::baseline();
        let mut boosted = plain.clone();
        boosted.write_mutator(0, true, MutatorTarget::Region(0), 15);
        let base = count(&plain);
        let more = count(&boosted);
        assert!(more > base * 4, "8× na fiação: {base} → {more}");
    }

    #[test]
    fn a1_mutators_enter_color_and_similarity() {
        let plain = Genome::baseline();
        let mut tagged = plain.clone();
        tagged.write_mutator(3, true, MutatorTarget::Record(9), 12);
        assert!(tagged.similarity_to(&plain) < 1.0);
        assert_ne!(tagged.pheromone_signature(), plain.pheromone_signature());
    }

    #[test]
    fn v16_genome_migration_preserves_sensor_and_enables_every_neural_node() {
        let mut state = 913;
        let mut current = Genome::random(&mut state);
        current.write_bits(FOOD_SENSOR_ALLELE_OFFSET, FOOD_SENSOR_ALLELE_BITS, 31);
        let mut old = [0; PRE_NEURAL_NODE_ACTIVITY_GENOME_BYTES];
        old.copy_from_slice(&current.bytes()[..PRE_NEURAL_NODE_ACTIVITY_GENOME_BYTES]);
        let migrated = Genome::from_pre_neural_node_activity_bytes(old);

        assert!((migrated.food_sensor_range() - current.food_sensor_range()).abs() < 0.001);
        assert_eq!(
            migrated.decode_connections().len(),
            current.decode_connections().len()
        );
    }

    #[test]
    fn v18_migration_opens_pf_slots_without_rewiring_old_internal_paths() {
        let mut state = 7;
        let mut old = Genome::random(&mut state);
        // V18: I0 era 23 e o motor esquerdo era 42.
        old.write_record(0, 23, 42, 8, true);
        // V9: I0 precisa ser alimentado para funcionar (sensor 0 -> I0).
        old.write_record(1, 0, 23, 8, true);
        // A leitura de uma run V18 passa pelas duas migrações: PF (+3) e
        // sensor de idade (+1).
        let mut old_bytes = [0u8; PRE_MUTATOR_GENOME_BYTES];
        old_bytes.copy_from_slice(&old.bytes()[..PRE_MUTATOR_GENOME_BYTES]);
        let migrated = Genome::from_pre_food_pheromone_bytes(old_bytes)
            .with_age_sensor_slot()
            .with_membrane_slots()
            .with_light_slots();
        assert!(migrated.decode_connections().iter().any(|connection| {
            connection.source == INTERNAL_START
                && connection.destination == MOTOR_START
                && connection.weight == 1.0
        }));
    }

    fn baseline_brain() -> crate::simulation::brain::Brain {
        let genome = Genome::baseline();
        let mut brain = crate::simulation::brain::Brain::default();
        brain.configure_network(genome.decode_connections(), genome.neural_node_activity());
        brain
    }

    fn sensors_with(age: f32, pf_x: f32, pf_y: f32) -> crate::simulation::brain::SensorInput {
        crate::simulation::brain::SensorInput {
            age,
            food_pheromone_gradient_x: pf_x,
            food_pheromone_gradient_y: pf_y,
            ..Default::default()
        }
    }

    #[test]
    fn baseline_has_only_the_burn_internal_and_the_wired_motors_active() {
        let genome = Genome::baseline();
        for slot in INTERNAL_START..MOTOR_START {
            assert_eq!(genome.neural_slot_is_active(slot), slot == BURN_INTERNAL_SLOT, "interno {slot}");
        }
        // V9: só funcionam os motores com ligação: os 4 de nado, Reproduzir
        // e Queimar.
        let wired = [MOTOR_START, MOTOR_START + 1, MOTOR_START + 2, MOTOR_START + 3, REPRODUCE_MOTOR_SLOT, BURN_MOTOR_SLOT];
        for slot in MOTOR_START..SLOT_COUNT {
            assert_eq!(genome.neural_slot_is_active(slot), wired.contains(&slot), "motor {slot}");
        }
        assert_eq!(genome.decode_connections().len(), 35);
        assert!(genome
            .decode_connections()
            .iter()
            .all(|connection| connection.source < INTERNAL_START || connection.source == BURN_INTERNAL_SLOT));
    }

    #[test]
    fn baseline_burns_when_touching_a_membrane() {
        let mut brain = baseline_brain();
        let idle = brain.tick(crate::simulation::brain::SensorInput { constant: 1.0, ..Default::default() });
        assert!(idle.burn < 0.2, "sem contato: {}", idle.burn);
        let mut touching = brain.tick(crate::simulation::brain::SensorInput { constant: 1.0, membrane_contact: 0.6, ..Default::default() });
        for _ in 0..3 {
            touching = brain.tick(crate::simulation::brain::SensorInput { constant: 1.0, membrane_contact: 0.6, ..Default::default() });
        }
        assert!(touching.burn > 0.6, "encostada: {}", touching.burn);
    }

    #[test]
    fn membrane_migration_shifts_internals_and_motors() {
        let mut old = Genome::empty_with_default_sensor();
        // Na topologia antiga (57): Id(26) -> interno 27 -> motor Doar 56.
        old.write_record(0, 26, 27, 8, true);
        old.write_record(1, 27, 56, 8, true);
        // E a da claridade (V13.2.0): +3 a partir do slot 28.
        let migrated = old.with_membrane_slots().with_light_slots();
        let connections = migrated.decode_connections();
        assert!(connections.iter().any(|c| c.source == 26 && c.destination == INTERNAL_START));
        assert!(connections.iter().any(|c| c.source == INTERNAL_START && c.destination == MOTOR_START + 10));
        // V9: Queimar entra sem nenhuma ligação, então não funciona.
        assert!(!migrated.neural_slot_is_active(BURN_MOTOR_SLOT));
    }

    #[test]
    fn baseline_wants_to_reproduce_only_near_the_end_of_life() {
        let mut brain = baseline_brain();
        for age in [0.0, 0.5, 0.85, 0.88] {
            let motors = brain.tick(sensors_with(age, 0.0, 0.0));
            assert!(motors.reproduce < 0.60, "idade {age}: {}", motors.reproduce);
        }
        for age in [0.90, 0.95, 1.0] {
            let motors = brain.tick(sensors_with(age, 0.0, 0.0));
            assert!(motors.reproduce >= 0.60, "idade {age}: {}", motors.reproduce);
        }
    }

    #[test]
    fn baseline_swims_along_the_food_gradient_including_diagonals() {
        let mut brain = baseline_brain();
        let only_x = brain.tick(sensors_with(0.1, 0.8, 0.0));
        assert!(only_x.right > 0.5);
        assert_eq!(only_x.left, 0.0);
        assert_eq!(only_x.up, 0.0);
        assert_eq!(only_x.down, 0.0);
        let both = brain.tick(sensors_with(0.1, -0.6, 0.6));
        assert!(both.left > 0.5 && both.up > 0.5);
        assert_eq!(both.right, 0.0);
        assert_eq!(both.down, 0.0);
    }

    #[test]
    fn last_hour_reproduction_keeps_existing_wiring() {
        let original = Genome::food_gradient_ideal();
        let with_urgency = original.with_last_hour_reproduction().unwrap();
        let before = original.decode_connections();
        let after = with_urgency.decode_connections();
        assert_eq!(after.len(), before.len() + 14);
        for connection in &before {
            assert!(after.iter().any(|other| other.source == connection.source
                && other.destination == connection.destination
                && other.weight == connection.weight));
        }
        assert!(after.iter().any(|c| c.source == AGE_SENSOR_SLOT));
    }

    #[test]
    fn age_sensor_migration_preserves_effective_wiring() {
        // Monta um genoma no layout antigo de 56 slots: internos em 26..45,
        // motores em 45..56.
        let mut old = Genome::empty_with_default_sensor();
        let paths = [(24usize, 26usize, 8i8), (26, 45, -8), (7, 49, 5), (25, 55, 3)];
        for (record, (source, destination, weight)) in paths.into_iter().enumerate() {
            old.write_record(record, source, destination, weight, true);
        }
        old.write_record(10, 60, 63, 2, true); // inválido no layout antigo
        // Depois vem a migração da membrana (V6.0.4): +1 a partir do slot 27.
        // E a da claridade (V13.2.0): +3 a partir do slot 28.
        let migrated = old.with_age_sensor_slot().with_membrane_slots().with_light_slots();
        let connections = migrated.decode_connections();
        let expected = [(24usize, 31usize), (31, 50), (7, 54), (25, 60)];
        assert_eq!(connections.len(), expected.len());
        for (source, destination) in expected {
            assert!(connections
                .iter()
                .any(|c| c.source == source && c.destination == destination));
        }
        assert!(connections.iter().all(|c| c.source != AGE_SENSOR_SLOT));
        let (_, _, _, active) = migrated.read_record(10);
        assert!(!active);
    }

    #[test]
    fn light_migration_shifts_internals_and_motors_without_reading_light() {
        // Topologia V6.0.4 (59 slots): Mb(27) -> I0(28) -> nadar à esquerda(47).
        let mut old = Genome::empty_with_default_sensor();
        old.write_record(0, 27, 28, 8, true);
        old.write_record(1, 28, 47, 8, true);
        old.write_record(2, 7, 58, -4, true); // +1 -> Queimar
        old.write_record(3, 60, 61, 2, true); // inválido no layout antigo
        let migrated = old.with_light_slots();
        let connections = migrated.decode_connections();
        assert!(connections.iter().any(|c| c.source == MEMBRANE_SENSOR_SLOT && c.destination == INTERNAL_START));
        assert!(connections.iter().any(|c| c.source == INTERNAL_START && c.destination == MOTOR_START));
        assert!(connections.iter().any(|c| c.source == 7 && c.destination == BURN_MOTOR_SLOT));
        assert!(connections
            .iter()
            .all(|c| !(LIGHT_SENSOR_SLOT..LIGHT_SENSOR_SLOT + 3).contains(&c.source)));
        let (_, _, _, active) = migrated.read_record(3);
        assert!(!active, "registro inválido não acorda lendo a luz");
        // A cadeia antiga continua funcionando: membrana -> I0 -> esquerda.
        let mut brain = crate::simulation::brain::Brain::default();
        brain.configure_network(migrated.decode_connections(), migrated.neural_node_activity());
        let input = crate::simulation::brain::SensorInput { membrane_contact: 1.0, ..Default::default() };
        let mut output = brain.tick(input);
        for _ in 0..3 {
            output = brain.tick(input);
        }
        assert!(output.left > 0.1, "esquerda: {}", output.left);
    }

}
