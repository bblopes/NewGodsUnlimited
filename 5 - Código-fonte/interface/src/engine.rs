//! Ponte entre a interface e o motor de simulação.
//!
//! O `World` vive só na thread do worker. A interface nunca recebe o mundo
//! inteiro: o worker publica uma fotografia compacta (`Frame`) no ritmo de
//! desenho e guarda a telemetria a cada 250 ticks. As regras da simulação são
//! as mesmas do executável antigo; este arquivo só reproduz o laço de execução
//! que antes ficava em `app.rs`.

use crate::pressao;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use macroquad::prelude::Vec2;
use serde::{Deserialize, Serialize};

use new_gods_unlimited::config::{WORLD_HEIGHT, WORLD_WIDTH};
use new_gods_unlimited::environment::flow::{FlowField, FlowPreset};
use new_gods_unlimited::environment::map::{MapDefinition, MAP_GRID_HEIGHT, MAP_GRID_WIDTH};
use new_gods_unlimited::simulation::brain::{
    AGE_SENSOR_SLOT, EXTERNAL_SLOT_COUNT, INTERNAL_START, MOTOR_START, NEURAL_NODE_COUNT, SLOT_COUNT,
    TIMER_INTERNAL_START,
};
use new_gods_unlimited::simulation::genome::{
    Genome, MutatorTarget, BITS_PER_RECORD, CHANNEL_REGION_OFFSET, CONNECTION_RECORDS, FIELD_NAMES,
    GENOME_BIT_COUNT, LONGEVITY_BITS, LONGEVITY_OFFSET, MUTATOR_BITS, MUTATOR_COUNT, MUTATOR_OFFSET,
    MUTATOR_REGION_NAMES, NEURON_GENE_BITS, NEURON_GENE_OFFSET,
};
use new_gods_unlimited::simulation::biomass::{
    BiomassSettings, DEFAULT_BIOMASS_BITE, DEFAULT_BIOMASS_GRAVITY, DEFAULT_BIOMASS_RANGE,
    DEFAULT_BIOMASS_DECAY, DEFAULT_BIOMASS_SMELL, DEFAULT_BIOMASS_YIELD, DEFAULT_RED_PHYTO_CHANCE,
    DEFAULT_RED_PHYTO_CONSUMPTION,
};
use new_gods_unlimited::simulation::pheromone::{PheromoneDisplay, FIELD_HEIGHT, FIELD_WIDTH};
use new_gods_unlimited::simulation::world::{
    AntiCrammingConfig, EnergyLedger, MovementWeight, Phytoplankton, BEHAVIOR_MOTOR_COUNT, SunSettings, World, CELL_RADIUS,
    DEFAULT_MENTAL_ENERGY_COST, DEFAULT_PHYTOPLANKTON_BIT_FLIP, DEFAULT_PHYTOPLANKTON_GENERATION,
    DEFAULT_PHYTOPLANKTON_REPRODUCTION_PER_TICK, DEFAULT_PHYTOPLANKTON_STOCK_LIMIT, FOOD_ENERGY,
    MAX_PHYTOPLANKTON_GENERATION, PHYTOPLANKTON_RATE_TO_GENERATION, DEFAULT_MEMBRANE_DECAY,
    DEFAULT_MEMBRANE_KNEE, DEFAULT_MEMBRANE_REGEN, DEFAULT_MEMBRANE_TENSION, DEFAULT_BURN_COST,
    DecisionCosts, DEFAULT_ACTION_THRESHOLD, DEFAULT_DECISION_PHAGOCYTOSIS_COST,
    DEFAULT_DIVISION_LOSS, DEFAULT_DONATION_OPEN_COST, DEFAULT_FATIGUE_GAIN, DEFAULT_IDLE_CHARGE,
    DEFAULT_SENSOR_ORGAN_COST, DEFAULT_SIGNAL_COST_MULTIPLIER,
    DEFAULT_BURN_INTENSITY, DEFAULT_MEMBRANE_ADHESION, DEFAULT_MEMBRANE_BLOCK, DEFAULT_MEMBRANE_MAX,
    DEFAULT_MEMBRANE_MIN_COLONY,
    MAX_ENERGY, MAX_EXCLUSION_DISTANCE, MAX_PHYTOPLANKTON_REPRODUCTION_PER_TICK,
    MIN_EXCLUSION_DISTANCE,
};

use crate::arquivos::{self, Armazenamento, CabecalhoDaRun, PresetDeMapa};
use crate::embutidos::{self, PresetDeConstrucao, PresetDeSol};
use crate::banco::{genoma_de, Banco};
use crate::gravador::{
    diferenca_de_mapa, diferenca_de_parametros, resumo_de_parametros, Gravacao, ModoGravacao,
};

pub const SPEED_MULTIPLIERS: [f32; 7] = [
    1.0, 10.0, 100.0, 1_000.0, 10_000.0, 100_000.0, 1_000_000.0,
];
/// Intervalo padrão de coleta da Demografia; a interface pode trocar (mínimo 250).
const DEFAULT_TELEMETRY_INTERVAL_TICKS: u64 = 500;

fn max_threads() -> usize {
    thread::available_parallelism().map_or(1, |count| count.get())
}

/// V6.0.5: threads do motor ao abrir o programa.
fn default_threads() -> usize {
    max_threads().clamp(1, 8)
}

/// 0 = um thread por núcleo lógico.
fn build_pool(threads: usize) -> Result<rayon::ThreadPool, rayon::ThreadPoolBuildError> {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .thread_name(|index| format!("motor-{index}"))
        .build()
}
const MIN_TELEMETRY_INTERVAL_TICKS: u64 = 250;
const MAX_TELEMETRY_INTERVAL_TICKS: u64 = 100_000;
const MAX_TELEMETRY_SAMPLES: usize = 12_000;
const DEFAULT_SEED: u64 = 847_291_530;
const DEFAULT_REPRODUCTION_LIMIT: f32 = 5_000.0;
const GENETIC_GROUP_THRESHOLD: f32 = 0.985;

// ---------------------------------------------------------------------------
// Configuração vinda da interface
// ---------------------------------------------------------------------------

/// Regras do mundo que valem ao clicar em Aplicar.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EnvSettings {
    pub min_repro: f32,
    pub limit: f32,
    /// Custo físico por conexão/tick (a interface mostra ×40.000).
    pub mental: f32,
    /// Nascimento por abiogênese, em partículas por tick.
    pub emission: f32,
    pub lifetime: u32,
    pub food_energy: f32,
    /// Probabilidade por tick de multiplicação sob luz (0 a 0,02).
    pub phyto_rate: f32,
    pub flow_on: bool,
    /// 0 a 1.
    pub flow_intensity: f32,
    pub flow_preset: String,
    pub ac_on: bool,
    pub ac_force: f32,
    /// Distância mínima entre núcleos, em unidades do mundo.
    pub ac_distance: f32,
    /// Sol (V5.1): intensidade geral (0–1), luz basal do mapa inteiro (0–0,1)
    /// e luz mínima para o fitoplâncton se reproduzir (0–1).
    #[serde(default = "default_sun_intensity")]
    pub sun_intensity: f32,
    #[serde(default = "default_sun_basal")]
    pub sun_basal: f32,
    #[serde(default)]
    pub sun_threshold: f32,
    /// V6.0.1: energia que o fito gera por tick em luz plena.
    #[serde(default = "default_phyto_gen")]
    pub phyto_gen: f32,
    /// V6.0.1: estoque em que o fito se divide (o dobro da área).
    #[serde(default = "default_phyto_limit")]
    pub phyto_limit: f32,
    /// V6.0.1: chance de cada bit do genoma do fito virar no nascimento.
    #[serde(default = "default_phyto_flip")]
    pub phyto_flip: f32,
    /// V11.0.5: genes mutadores (mutação da mutação) ligados.
    #[serde(default = "default_true")]
    pub mutators_on: bool,
    /// V6.0.3: membrana. Joelho da grossura, desgaste da reserva, regeneração
    /// do trecho (pontos/tick) e tensão da membrana.
    #[serde(default = "default_membrane_knee")]
    pub membrane_knee: f32,
    #[serde(default = "default_membrane_decay")]
    pub membrane_decay: f32,
    #[serde(default = "default_membrane_regen")]
    pub membrane_regen: f32,
    #[serde(default = "default_membrane_tension")]
    pub membrane_tension: f32,
    /// V8.1.0: peso pela energia guardada (velocidade e custo do nado).
    #[serde(default = "default_move_on")]
    pub move_on: bool,
    #[serde(default = "default_move_ref")]
    pub move_ref: f32,
    #[serde(default = "default_move_speed")]
    pub move_speed: f32,
    #[serde(default = "default_move_cost")]
    pub move_cost: f32,
    /// V6.0.4: motor Queimar e adesão da membrana à célula.
    #[serde(default = "default_burn_intensity")]
    pub burn_intensity: f32,
    #[serde(default = "default_burn_cost")]
    pub burn_cost: f32,
    #[serde(default = "default_membrane_adhesion")]
    pub membrane_adhesion: f32,
    /// V7.1.0: decisões caras (sem alvo, fagocitose, fadiga, limiar, divisão,
    /// doação, sinais, sensores).
    #[serde(default = "default_dc_idle")]
    pub dc_idle: f32,
    #[serde(default = "default_dc_phago")]
    pub dc_phago: f32,
    #[serde(default = "default_dc_fatigue")]
    pub dc_fatigue: f32,
    #[serde(default = "default_dc_threshold")]
    pub dc_threshold: f32,
    #[serde(default = "default_dc_division")]
    pub dc_division: f32,
    #[serde(default = "default_dc_donation")]
    pub dc_donation: f32,
    #[serde(default = "default_dc_signal")]
    pub dc_signal: f32,
    #[serde(default = "default_dc_sensor")]
    pub dc_sensor: f32,
    /// V6.1.0: biomassa (rendimento, gravidade, alcance, mordida, cheiro).
    #[serde(default = "default_biomass_yield")]
    pub biomass_yield: f32,
    #[serde(default = "default_biomass_gravity")]
    pub biomass_gravity: f32,
    #[serde(default = "default_biomass_range")]
    pub biomass_range: f32,
    #[serde(default = "default_biomass_bite")]
    pub biomass_bite: f32,
    #[serde(default = "default_biomass_smell")]
    pub biomass_smell: f32,
    /// V9.0.0: fito vermelho (chance de nascer vermelho e consumo por tick).
    #[serde(default = "default_red_chance")]
    pub red_chance: f32,
    #[serde(default = "default_red_consumption")]
    pub red_consumption: f32,
    /// V9.4.0: degradação da biomassa solta e metabolismo do fito.
    #[serde(default = "default_biomass_decay")]
    pub biomass_decay: f32,
    #[serde(default = "default_phyto_metab")]
    pub phyto_metab: f32,
    /// V6.0.6: colônia menor que isto não tem membrana.
    #[serde(default = "default_membrane_min_colony")]
    pub membrane_min_colony: f32,
    /// V6.0.6: grossura mínima para bloquear.
    #[serde(default = "default_membrane_block")]
    pub membrane_block: f32,
    /// V6.0.6: teto da grossura.
    #[serde(default = "default_membrane_max")]
    pub membrane_max: f32,
    /// V8.0.0 — Protocolo de pressão (ciclos controlados de estabilidade).
    #[serde(default)]
    pub pressure_on: bool,
    /// Fração dos fitos do momento do desligamento que precisa sobrar para o sol voltar.
    #[serde(default = "default_pressure_survive")]
    pub pressure_survive: f32,
    /// Regras de estabilidade: janela (ticks), janelas seguidas, tolerância
    /// (fração), células mínimas, janelas sem mudança manual e freio (células).
    #[serde(default = "default_stab_window")]
    pub stab_window: f32,
    #[serde(default = "default_stab_windows")]
    pub stab_windows: f32,
    #[serde(default = "default_stab_tolerance")]
    pub stab_tolerance: f32,
    #[serde(default = "default_stab_min_cells")]
    pub stab_min_cells: f32,
    #[serde(default = "default_stab_quiet")]
    pub stab_quiet: f32,
    #[serde(default = "default_pressure_brake")]
    pub pressure_brake: f32,
    /// V10.1.0 — Estações: o sol sobe e desce em onda (seno).
    /// intensidade = média + amplitude × sen(2π × tick / período), entre 0 e 1.
    /// Um protocolo de cada vez: com Estações ligado, os Cortes brutos param.
    #[serde(default)]
    pub pressure_wave_on: bool,
    #[serde(default = "default_wave_mean")]
    pub pressure_wave_mean: f32,
    #[serde(default = "default_wave_amp")]
    pub pressure_wave_amp: f32,
    #[serde(default = "default_wave_period")]
    pub pressure_wave_period: f32,
}

fn default_wave_mean() -> f32 {
    0.6
}

fn default_wave_amp() -> f32 {
    0.4
}

fn default_wave_period() -> f32 {
    40_000.0
}

fn default_pressure_survive() -> f32 {
    0.5
}

fn default_stab_window() -> f32 {
    100_000.0
}

fn default_stab_windows() -> f32 {
    4.0
}

fn default_stab_tolerance() -> f32 {
    0.25
}

fn default_stab_min_cells() -> f32 {
    20.0
}

fn default_stab_quiet() -> f32 {
    2.0
}

fn default_pressure_brake() -> f32 {
    10.0
}

fn default_biomass_yield() -> f32 {
    DEFAULT_BIOMASS_YIELD
}

fn default_biomass_gravity() -> f32 {
    DEFAULT_BIOMASS_GRAVITY
}

fn default_biomass_range() -> f32 {
    DEFAULT_BIOMASS_RANGE
}

fn default_biomass_bite() -> f32 {
    DEFAULT_BIOMASS_BITE
}

fn default_biomass_smell() -> f32 {
    DEFAULT_BIOMASS_SMELL
}

fn default_red_chance() -> f32 {
    DEFAULT_RED_PHYTO_CHANCE
}

fn default_red_consumption() -> f32 {
    DEFAULT_RED_PHYTO_CONSUMPTION
}

fn default_biomass_decay() -> f32 {
    DEFAULT_BIOMASS_DECAY
}

fn default_phyto_metab() -> f32 {
    new_gods_unlimited::simulation::world::DEFAULT_PHYTOPLANKTON_METABOLISM
}

fn default_membrane_min_colony() -> f32 {
    DEFAULT_MEMBRANE_MIN_COLONY
}

fn default_membrane_block() -> f32 {
    DEFAULT_MEMBRANE_BLOCK
}

fn default_membrane_max() -> f32 {
    DEFAULT_MEMBRANE_MAX
}

fn default_dc_idle() -> f32 {
    DEFAULT_IDLE_CHARGE
}

fn default_dc_phago() -> f32 {
    DEFAULT_DECISION_PHAGOCYTOSIS_COST
}

fn default_dc_fatigue() -> f32 {
    DEFAULT_FATIGUE_GAIN
}

fn default_dc_threshold() -> f32 {
    DEFAULT_ACTION_THRESHOLD
}

fn default_dc_division() -> f32 {
    DEFAULT_DIVISION_LOSS
}

fn default_dc_donation() -> f32 {
    DEFAULT_DONATION_OPEN_COST
}

fn default_dc_signal() -> f32 {
    DEFAULT_SIGNAL_COST_MULTIPLIER
}

fn default_dc_sensor() -> f32 {
    DEFAULT_SENSOR_ORGAN_COST
}

fn default_move_on() -> bool {
    true
}

fn default_move_ref() -> f32 {
    1_000.0
}

fn default_move_speed() -> f32 {
    0.5
}

fn default_move_cost() -> f32 {
    1.0
}

fn default_burn_intensity() -> f32 {
    DEFAULT_BURN_INTENSITY
}

fn default_burn_cost() -> f32 {
    DEFAULT_BURN_COST
}

fn default_membrane_adhesion() -> f32 {
    DEFAULT_MEMBRANE_ADHESION
}

fn default_membrane_knee() -> f32 {
    DEFAULT_MEMBRANE_KNEE
}

fn default_membrane_decay() -> f32 {
    DEFAULT_MEMBRANE_DECAY
}

fn default_membrane_regen() -> f32 {
    DEFAULT_MEMBRANE_REGEN
}

fn default_membrane_tension() -> f32 {
    DEFAULT_MEMBRANE_TENSION
}

/// Configurações salvas antes da V6.0.1 não têm `phyto_gen`: o valor
/// negativo pede para converter a taxa antiga em `sanitized`.
fn default_phyto_gen() -> f32 {
    -1.0
}

fn default_phyto_limit() -> f32 {
    DEFAULT_PHYTOPLANKTON_STOCK_LIMIT
}

fn default_true() -> bool {
    true
}

fn default_phyto_flip() -> f32 {
    DEFAULT_PHYTOPLANKTON_BIT_FLIP
}

fn default_sun_intensity() -> f32 {
    1.0
}

fn default_sun_basal() -> f32 {
    0.01
}

impl Default for EnvSettings {
    fn default() -> Self {
        Self {
            min_repro: MAX_ENERGY,
            limit: DEFAULT_REPRODUCTION_LIMIT,
            mental: DEFAULT_MENTAL_ENERGY_COST,
            emission: 0.12,
            lifetime: 600,
            food_energy: FOOD_ENERGY,
            phyto_rate: DEFAULT_PHYTOPLANKTON_REPRODUCTION_PER_TICK,
            flow_on: true,
            flow_intensity: 1.0,
            flow_preset: "Clássico".to_owned(),
            ac_on: true,
            ac_force: 1.0,
            ac_distance: MIN_EXCLUSION_DISTANCE,
            sun_intensity: default_sun_intensity(),
            sun_basal: default_sun_basal(),
            sun_threshold: 0.0,
            phyto_gen: DEFAULT_PHYTOPLANKTON_GENERATION,
            phyto_limit: default_phyto_limit(),
            phyto_flip: default_phyto_flip(),
            mutators_on: true,
            membrane_knee: DEFAULT_MEMBRANE_KNEE,
            membrane_decay: DEFAULT_MEMBRANE_DECAY,
            membrane_regen: DEFAULT_MEMBRANE_REGEN,
            membrane_tension: DEFAULT_MEMBRANE_TENSION,
            move_on: default_move_on(),
            move_ref: default_move_ref(),
            move_speed: default_move_speed(),
            move_cost: default_move_cost(),
            burn_intensity: DEFAULT_BURN_INTENSITY,
            burn_cost: DEFAULT_BURN_COST,
            membrane_adhesion: DEFAULT_MEMBRANE_ADHESION,
            dc_idle: DEFAULT_IDLE_CHARGE,
            dc_phago: DEFAULT_DECISION_PHAGOCYTOSIS_COST,
            dc_fatigue: DEFAULT_FATIGUE_GAIN,
            dc_threshold: DEFAULT_ACTION_THRESHOLD,
            dc_division: DEFAULT_DIVISION_LOSS,
            dc_donation: DEFAULT_DONATION_OPEN_COST,
            dc_signal: DEFAULT_SIGNAL_COST_MULTIPLIER,
            dc_sensor: DEFAULT_SENSOR_ORGAN_COST,
            biomass_yield: DEFAULT_BIOMASS_YIELD,
            biomass_gravity: DEFAULT_BIOMASS_GRAVITY,
            biomass_range: DEFAULT_BIOMASS_RANGE,
            biomass_bite: DEFAULT_BIOMASS_BITE,
            biomass_smell: DEFAULT_BIOMASS_SMELL,
            red_chance: DEFAULT_RED_PHYTO_CHANCE,
            red_consumption: DEFAULT_RED_PHYTO_CONSUMPTION,
            biomass_decay: DEFAULT_BIOMASS_DECAY,
            phyto_metab: default_phyto_metab(),
            membrane_min_colony: DEFAULT_MEMBRANE_MIN_COLONY,
            membrane_block: DEFAULT_MEMBRANE_BLOCK,
            membrane_max: DEFAULT_MEMBRANE_MAX,
            pressure_on: false,
            pressure_survive: default_pressure_survive(),
            stab_window: default_stab_window(),
            stab_windows: default_stab_windows(),
            stab_tolerance: default_stab_tolerance(),
            stab_min_cells: default_stab_min_cells(),
            stab_quiet: default_stab_quiet(),
            pressure_brake: default_pressure_brake(),
            pressure_wave_on: false,
            pressure_wave_mean: default_wave_mean(),
            pressure_wave_amp: default_wave_amp(),
            pressure_wave_period: default_wave_period(),
        }
    }
}

impl EnvSettings {
    fn biomass(&self) -> BiomassSettings {
        BiomassSettings {
            yield_fraction: self.biomass_yield,
            gravity: self.biomass_gravity,
            range: self.biomass_range,
            bite: self.biomass_bite,
            smell: self.biomass_smell,
            red_chance: self.red_chance,
            red_consumption: self.red_consumption,
            decay: self.biomass_decay,
        }
    }

    /// V8.1.0: peso pela energia, como o motor usa.
    pub fn movement_weight(&self) -> Option<MovementWeight> {
        self.move_on.then_some(MovementWeight {
            reference_energy: self.move_ref,
            speed_exponent: self.move_speed,
            cost_exponent: self.move_cost,
        })
    }

    /// V7.1.0: custos das decisões, como o motor usa.
    pub fn decision_costs(&self) -> DecisionCosts {
        DecisionCosts {
            idle_charge: self.dc_idle,
            phagocytosis_cost: self.dc_phago,
            fatigue_gain: self.dc_fatigue,
            action_threshold: self.dc_threshold,
            division_loss: self.dc_division,
            donation_open_cost: self.dc_donation,
            signal_cost_multiplier: self.dc_signal,
            sensor_cost: self.dc_sensor,
        }
    }

    pub(crate) fn sanitized(mut self) -> Self {
        self.min_repro = self.min_repro.max(1.0);
        self.limit = self.limit.max(self.min_repro);
        self.mental = self.mental.max(0.0);
        self.emission = self.emission.max(0.0);
        self.lifetime = self.lifetime.max(1);
        self.food_energy = self.food_energy.max(0.0);
        self.phyto_rate = self.phyto_rate.clamp(0.0, MAX_PHYTOPLANKTON_REPRODUCTION_PER_TICK);
        self.flow_intensity = self.flow_intensity.clamp(0.0, 1.0);
        self.ac_force = self.ac_force.clamp(0.0, 1.0);
        self.sun_intensity = self.sun_intensity.clamp(0.0, 1.0);
        self.sun_basal = self.sun_basal.clamp(0.0, 0.1);
        self.sun_threshold = self.sun_threshold.clamp(0.0, 1.0);
        if self.phyto_gen < 0.0 {
            // Mesmo ritmo médio de divisão da taxa antiga, com o genoma neutro.
            self.phyto_gen = self.phyto_rate * PHYTOPLANKTON_RATE_TO_GENERATION;
        }
        self.phyto_gen = self.phyto_gen.clamp(0.0, MAX_PHYTOPLANKTON_GENERATION);
        self.phyto_limit = self.phyto_limit.clamp(10.0, 1_000.0);
        self.phyto_flip = self.phyto_flip.clamp(0.0, 0.5);
        self.membrane_knee = self.membrane_knee.clamp(10.0, 5_000.0);
        self.membrane_decay = self.membrane_decay.clamp(0.0, 0.05);
        self.membrane_regen = self.membrane_regen.clamp(0.0, 10.0);
        self.membrane_tension = self.membrane_tension.clamp(0.0, 0.5);
        self.burn_intensity = self.burn_intensity.clamp(0.0, 20.0);
        self.move_ref = self.move_ref.clamp(1.0, 1_000_000.0);
        self.move_speed = self.move_speed.clamp(0.0, 5.0);
        self.move_cost = self.move_cost.clamp(0.0, 5.0);
        self.burn_cost = self.burn_cost.clamp(0.0, 20.0);
        self.membrane_adhesion = self.membrane_adhesion.clamp(0.0, 0.2);
        self.dc_idle = self.dc_idle.clamp(0e+00, 2.0);
        self.dc_phago = self.dc_phago.clamp(0e+00, 5.0);
        self.dc_fatigue = self.dc_fatigue.clamp(0e+00, 2e+01);
        // V9.1.0 (A2): o limiar fixo saiu; cada neurônio tem o seu no genoma.
        self.dc_threshold = 0.0;
        self.dc_division = self.dc_division.clamp(0e+00, 0.5);
        self.dc_donation = self.dc_donation.clamp(0e+00, 2.0);
        self.dc_signal = self.dc_signal.clamp(0e+00, 2e+02);
        self.dc_sensor = self.dc_sensor.clamp(0e+00, 0.1);
        self.biomass_yield = self.biomass_yield.clamp(0.0, 1.0);
        self.biomass_gravity = self.biomass_gravity.clamp(0.0, 200.0);
        self.biomass_range = self.biomass_range.clamp(20.0, 300.0);
        self.biomass_bite = self.biomass_bite.clamp(0.0, 5.0);
        self.biomass_smell = self.biomass_smell.clamp(0.0, 2.0);
        self.red_chance = self.red_chance.clamp(0.0, 1.0);
        self.red_consumption = self.red_consumption.clamp(0.0, 20.0);
        self.biomass_decay = self.biomass_decay.clamp(0.0, 0.01);
        self.phyto_metab = self.phyto_metab.clamp(0.0, 1.0);
        self.membrane_min_colony = self.membrane_min_colony.clamp(1.0, 500.0).round();
        self.membrane_block = self.membrane_block.clamp(0.0, 500.0);
        self.membrane_max = self.membrane_max.clamp(1.0, 5_000.0);
        self.pressure_survive = self.pressure_survive.clamp(0.0, 0.99);
        self.stab_window = self.stab_window.clamp(5_000.0, 5_000_000.0).round();
        self.stab_windows = self.stab_windows.clamp(2.0, 20.0).round();
        self.stab_tolerance = self.stab_tolerance.clamp(0.01, 2.0);
        self.stab_min_cells = self.stab_min_cells.clamp(0.0, 100_000.0).round();
        self.stab_quiet = self.stab_quiet.clamp(0.0, 20.0).round();
        self.pressure_brake = self.pressure_brake.clamp(0.0, 10_000.0).round();
        self.pressure_wave_mean = self.pressure_wave_mean.clamp(0.0, 1.0);
        self.pressure_wave_amp = self.pressure_wave_amp.clamp(0.0, 1.0);
        self.pressure_wave_period = self.pressure_wave_period.clamp(1_000.0, 10_000_000.0).round();
        if self.pressure_wave_on {
            self.pressure_on = false;
        }
        self.ac_distance = self
            .ac_distance
            .clamp(MIN_EXCLUSION_DISTANCE, MAX_EXCLUSION_DISTANCE);
        self
    }

    /// V8.0.0: regras do protocolo de pressão.
    fn pressure_rules(&self) -> pressao::Regras {
        pressao::Regras {
            janela: self.stab_window as u64,
            janelas: self.stab_windows as usize,
            tolerancia: self.stab_tolerance,
            min_celulas: self.stab_min_cells,
            quietas: self.stab_quiet as usize,
            sobrevivem: self.pressure_survive,
            freio: self.pressure_brake as usize,
        }
    }

    /// Cópia sem os campos do protocolo, para saber se houve mudança manual
    /// de parâmetro de verdade.
    fn without_pressure(&self) -> Self {
        let mut c = self.clone();
        let d = Self::default();
        c.pressure_on = d.pressure_on;
        c.pressure_survive = d.pressure_survive;
        c.stab_window = d.stab_window;
        c.stab_windows = d.stab_windows;
        c.stab_tolerance = d.stab_tolerance;
        c.stab_min_cells = d.stab_min_cells;
        c.stab_quiet = d.stab_quiet;
        c.pressure_brake = d.pressure_brake;
        c.pressure_wave_on = d.pressure_wave_on;
        c.pressure_wave_mean = d.pressure_wave_mean;
        c.pressure_wave_amp = d.pressure_wave_amp;
        c.pressure_wave_period = d.pressure_wave_period;
        c
    }

    /// V10.1.0: intensidade do sol das Estações neste tick.
    pub fn wave_intensity(&self, tick: u64) -> f32 {
        let period = self.pressure_wave_period.max(1.0) as f64;
        let angle = std::f64::consts::TAU * (tick as f64 % period) / period;
        (self.pressure_wave_mean + self.pressure_wave_amp * angle.sin() as f32).clamp(0.0, 1.0)
    }

    fn sun(&self) -> SunSettings {
        SunSettings {
            basal: self.sun_basal,
            intensity: self.sun_intensity,
            threshold: self.sun_threshold,
        }
    }

    fn flow_preset(&self) -> FlowPreset {
        flow_preset_from(&self.flow_preset)
    }

    fn effective_flow_intensity(&self) -> f32 {
        if self.flow_on {
            self.flow_intensity
        } else {
            0.0
        }
    }

    fn anti_cramming(&self) -> AntiCrammingConfig {
        AntiCrammingConfig {
            enabled: self.ac_on,
            force: self.ac_force,
            exclusion_distance: self.ac_distance,
        }
    }

    fn flow_field(&self, seed: u64) -> FlowField {
        FlowField::new(seed)
            .with_preset(self.flow_preset())
            .with_intensity(self.effective_flow_intensity())
    }
}

/// Condições que só valem ao reiniciar.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InitSettings {
    /// Texto, porque seeds de 64 bits não cabem num número do JavaScript.
    pub seed: String,
    pub cells: usize,
    pub neural: String,
    pub amadeus: bool,
    /// V6.0.7: pré-aquecimento. A run começa só com fito (em velocidade
    /// máxima) e as células entram quando houver `warmup_phyto` fitos.
    #[serde(default = "default_warmup")]
    pub warmup: bool,
    #[serde(default = "default_warmup_phyto")]
    pub warmup_phyto: usize,
}

fn default_warmup() -> bool {
    true
}

fn default_warmup_phyto() -> usize {
    3_000
}

impl Default for InitSettings {
    fn default() -> Self {
        Self {
            seed: DEFAULT_SEED.to_string(),
            cells: 20,
            neural: BASELINE_KEY.to_owned(),
            amadeus: false,
            warmup: default_warmup(),
            warmup_phyto: default_warmup_phyto(),
        }
    }
}

impl InitSettings {
    fn seed(&self) -> u64 {
        self.seed.trim().parse().unwrap_or(DEFAULT_SEED)
    }
}

pub fn flow_preset_from(name: &str) -> FlowPreset {
    match name {
        "Oásis" | "Oasis" | "oasis" => FlowPreset::Oasis,
        "Esquerda" | "esquerda" | "left" => FlowPreset::Left,
        "Redemoinho" | "redemoinho" | "whirlpool" => FlowPreset::Whirlpool,
        "Circular" | "circular" => FlowPreset::Circular,
        _ => FlowPreset::Classic,
    }
}

/// Indivíduos embutidos: gerados pelo código, sempre presentes no banco e
/// impossíveis de apagar. O Baseline é o padrão de toda run nova.
/// V13.3.0: o Baseline passa a ser o antigo PF guia e o Ideal é o antigo
/// Baseline automutação (a chave continua `baseline_auto`, para saves e
/// presets antigos). O Baseline antigo saiu; a chave `pfguia` vira apelido.
const BASELINE_KEY: &str = "baseline";
const PF_GUIDE_KEY: &str = "pfguia";
const BASELINE_AUTO_KEY: &str = "baseline_auto";

/// O Baseline (antigo PF guia): escolhe um eixo de cada vez pelo PF e se
/// divide no fim da vida.
fn baseline_genome() -> Genome {
    let guide = Genome::food_gradient_ideal();
    guide.with_last_hour_reproduction().unwrap_or(guide)
}

fn builtin_genome(key: &str) -> Option<Genome> {
    match key {
        BASELINE_KEY | PF_GUIDE_KEY => Some(baseline_genome()),
        BASELINE_AUTO_KEY => Some(Genome::baseline_automutation()),
        _ => None,
    }
}

/// V13.3.0: genoma médio (bit a bit pela maioria) das células vivas:
/// `avg:pop` para a população inteira ou `avg:node:<id>` para um nó da árvore.
fn average_genome(key: &str, world: &World) -> Option<Genome> {
    let rest = key.strip_prefix("avg:")?;
    if rest == "pop" {
        return Genome::majority(world.organisms.iter().map(|organism| &organism.genome));
    }
    let node: u32 = rest.strip_prefix("node:")?.parse().ok()?;
    Genome::majority(world.organisms.iter().filter(|organism| organism.lineage_node == node).map(|organism| &organism.genome))
}

/// Genoma de um indivíduo do banco (embutido ou salvo).
fn founder_genome(key: &str, shared: &Shared) -> Option<Genome> {
    builtin_genome(key).or_else(|| saved_genome(key, shared))
}

/// A célula lê o sensor de idade em alguma ligação que chega ao motor
/// Reproduzir: tem a reprodução de última hora.
/// Pasta-base dos dados: `4 - Dados` (ou a pasta de dados do app).
fn pasta_dados(shared: &Shared) -> PathBuf {
    shared
        .pasta_gravacoes
        .parent()
        .map(|pasta| pasta.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

fn has_last_hour_reproduction(genome: &Genome) -> bool {
    genome.decode_connections().iter().any(|connection| {
        connection.source == AGE_SENSOR_SLOT && connection.destination == MOTOR_START + 4
    })
}

fn chem_display_from(name: &str) -> Option<PheromoneDisplay> {
    match name {
        "PG" => Some(PheromoneDisplay::Pg),
        "PF" => Some(PheromoneDisplay::Food),
        "Todos" => Some(PheromoneDisplay::All),
        other => other
            .strip_prefix('C')
            .and_then(|channel| channel.parse::<u8>().ok())
            .map(PheromoneDisplay::Generic),
    }
}

/// Pedidos da interface. Chegam do JavaScript como `{ "type": "...", ... }`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum UiCommand {
    Pause { value: bool },
    Speed { value: usize },
    Headless { value: bool },
    KeepAwake { value: bool },
    Apply { env: EnvSettings },
    Restart { init: InitSettings, env: EnvSettings },
    Insert { x: f32, y: f32, neural: String },
    /// V11.0.1: inserir um fitoplâncton no ponto clicado.
    /// V13.3.0: `genes` = bits ligados de Estoque, Membrana, Coesão e
    /// Longevidade (0 a 8 cada); sem ele, o genoma é sorteado.
    InsertPhyto {
        x: f32,
        y: f32,
        #[serde(default)]
        genes: Option<[u8; 4]>,
    },
    /// V13.3.0: painel Fitoplâncton › Indivíduo: aberto e o fito observado
    /// (por id, ou o mais perto de `x, y`).
    PhytoPanel {
        open: bool,
        #[serde(default)]
        id: Option<u32>,
        #[serde(default)]
        x: Option<f32>,
        #[serde(default)]
        y: Option<f32>,
    },
    Select { id: Option<u64> },
    /// V10.0.1: destacar na arena as células de um nó da árvore.
    LineageHighlight { node: Option<u32> },
    /// V10.0.1: quantas ligações diferentes abrem um nó novo (1 a 3).
    LineageSensitivity { value: u32 },
    /// V9.5.0: painel da colônia (aba aberta e colônia escolhida).
    ColonyPanel {
        open: bool,
        #[serde(default)]
        id: Option<u32>,
    },
    Chem { display: Option<String> },
    MapStroke { erase: bool, x: f32, y: f32, radius: u8 },
    MapSun { points: Vec<[f32; 2]> },
    /// Pincel de luz (V5.1): raio em unidades do mundo, intensidade máxima e
    /// força (0–1); `erase` tira luz.
    MapSunPaint { x: f32, y: f32, radius: f32, peak: f32, hardness: f32, erase: bool },
    MapClearSun,
    MapApply,
    MapRevert,
    MapUndo,
    WantGenetics,
    /// Salva a célula viva `id` no banco de indivíduos.
    SaveIndividual { id: u64, name: String },
    /// Intervalo de coleta da Demografia, em ticks.
    TelemetryInterval { ticks: u64 },
    /// Threads de cálculo do motor; 0 = todos os núcleos.
    Threads { count: u64 },
    DeleteIndividual { key: String },
    /// Gravador de sessão (ver `gravador.rs`).
    RecordStart { mode: ModoGravacao },
    RecordStop,
    /// Marca o momento atual da gravação ("aqui deu ruim").
    RecordMark {
        text: String,
        /// V9.4.0: flag com lugar no mapa (número da marca e posição).
        #[serde(default)]
        numero: Option<usize>,
        #[serde(default)]
        x: Option<f32>,
        #[serde(default)]
        y: Option<f32>,
    },
    /// Behavior Spotter: pausar no primeiro tick com fagocitose em curso.
    SpotterPause { on: bool },
    /// Runs salvas e presets de mapa (pastas em `4 - Dados`).
    RunSave { name: String },
    RunLoad { file: String },
    MapPresetSave { name: String },
    MapPresetLoad { file: String },
    MapPresetDelete { file: String },
    /// Presets de Sol (Física) e de Construção (Mapa), V5.1.1.
    SunPresetSave { name: String },
    SunPresetLoad { file: String },
    SunPresetDelete { file: String },
    BuildPresetSave { name: String },
    BuildPresetLoad { file: String },
    BuildPresetDelete { file: String },
    /// Lote de entradas de mouse e teclado vindas da interface (modo sistema).
    UiInput { events: Vec<serde_json::Value> },
    /// Cria no banco uma cópia do indivíduo com a reprodução de última hora.
    AddLastHourReproduction { key: String },
    /// V9.1.0: presets de parâmetros por seção e o global ("simulacao").
    EnvPresetSave {
        secao: String,
        name: String,
        valores: serde_json::Value,
        #[serde(default)]
        init: Option<serde_json::Value>,
    },
    EnvPresetLoad { secao: String, file: String },
    EnvPresetDelete { secao: String, file: String },
    /// V9.1.0: "abrir com este"; V9.4.0: por seção ("Padrão de abertura").
    /// `None` volta ao padrão.
    OpeningPreset {
        #[serde(default)]
        secao: Option<String>,
        file: Option<String>,
    },
    /// V13.0.0: biblioteca de presets (ver `biblioteca.rs`). Carregar aplica
    /// o preset e toda a cadeia abaixo dele.
    LibraryLoad { tipo: String, nome: String },
    /// Salva um preset de parâmetros (local), geral ou global. `env` pode
    /// trazer o `EnvSettings` inteiro: só as chaves do tipo ficam.
    LibrarySave {
        tipo: String,
        nome: String,
        #[serde(default)]
        env: serde_json::Map<String, serde_json::Value>,
        #[serde(default)]
        partes: std::collections::BTreeMap<String, String>,
        #[serde(default)]
        init: Option<serde_json::Value>,
        #[serde(default)]
        origem: Option<String>,
        #[serde(default)]
        base: Option<String>,
    },
    LibraryDelete { tipo: String, nome: String },
    LibraryRename { tipo: String, nome: String, novo: String },
    LibraryDuplicate { tipo: String, nome: String, novo: String },
    /// Preset global com que o programa abre; `None` = padrão de fábrica.
    LibraryOpening { nome: Option<String> },
}

enum Command {
    Ui(UiCommand),
}

// ---------------------------------------------------------------------------
// O que a interface lê
// ---------------------------------------------------------------------------

/// Um trecho do genoma com o significado dos seus bits.
#[derive(Clone, Default, Serialize)]
pub struct GenomeSection {
    pub key: String,
    pub name: String,
    /// Primeiro bit (0 = primeiro bit do genoma) e quantidade de bits.
    pub start: usize,
    pub length: usize,
    pub bits: String,
    pub summary: String,
    pub note: String,
}

/// Um dos 64 registros de fiação: [origem:6][destino:6][peso:6][ativo:1].
#[derive(Clone, Default, Serialize)]
pub struct GenomeRecord {
    pub index: usize,
    pub start: usize,
    pub bits: String,
    pub source: usize,
    pub destination: usize,
    pub weight: f32,
    pub active: bool,
    pub legal: bool,
    /// Ativo, legal e com os dois nós ligados: entra de fato no cérebro.
    pub effective: bool,
}

#[derive(Clone, Default, Serialize)]
pub struct GenomeMap {
    pub total_bits: usize,
    /// Substância de P1, P2 e P3 (0 a 7 → C0 a C7).
    pub channels: [u8; 3],
    pub sections: Vec<GenomeSection>,
    pub records: Vec<GenomeRecord>,
}

#[derive(Clone, Default, Serialize)]
pub struct CellDetail {
    pub id: u64,
    pub energy: f32,
    pub capacity: f32,
    pub age: u64,
    pub max_age: u64,
    pub generation: u32,
    pub children: u32,
    pub radius: f32,
    pub sensor_range: f32,
    pub sensor_cost: f32,
    pub connections: usize,
    pub active_nodes: usize,
    pub color: String,
    pub similar_id: Option<u64>,
    pub similar: Option<f32>,
    pub slots: Vec<f32>,
    pub active: Vec<bool>,
    /// [origem, destino, peso, sinal]
    pub wires: Vec<[f32; 4]>,
    pub genome: String,
    pub genome_map: GenomeMap,
    /// V10.0.2: família e herança.
    pub family: Family,
}

#[derive(Clone, Default, Serialize)]
pub struct Family {
    pub parent_id: Option<u64>,
    pub parent_alive: bool,
    pub grandparent_id: Option<u64>,
    pub grandparent_alive: bool,
    pub birth_tick: u64,
    pub node_id: Option<u32>,
    pub node_code: String,
    pub node_name_gained: Vec<[i32; 3]>,
    pub node_generations: u32,
    pub lineage: u32,
    pub lineage_opened_tick: u64,
    pub children_alive: Vec<u64>,
    /// None: fundadora, ou nasceu antes de abrir a run (sem registro).
    pub heritage: Option<Heritage>,
}

#[derive(Clone, Default, Serialize)]
pub struct Heritage {
    pub flips: usize,
    pub capped: bool,
    pub same: f32,
    /// O que mudou de fato: "+"/"-" ligação ganha/perdida (a, b, sinal em
    /// `from`), "w" peso, "L"/"k"/"b" gene do neurônio, "vida" longevidade.
    pub items: Vec<DriftInfo>,
    pub silent: usize,
}

#[derive(Clone, Default, Serialize)]
pub struct ChemLayer {
    pub width: usize,
    pub height: usize,
    pub max: f32,
    /// Valores normalizados de 0 a 255, linha a linha.
    pub values: Vec<u8>,
    /// V12.0.1: só no PG, matiz da assinatura genética por casa (0–255 =
    /// direção do momento da assinatura; vazio nos outros químicos).
    pub hue: Vec<u8>,
}

#[derive(Clone, Default, Serialize)]
pub struct Notice {
    pub seq: u64,
    pub text: String,
    pub ok: bool,
}

#[derive(Clone, Default, Serialize)]
pub struct Frame {
    pub tick: u64,
    pub population: usize,
    pub food_count: usize,
    /// V9.0.0: fitos vermelhos vivos.
    pub red_count: usize,
    /// V6.0.7: pré-aquecimento em andamento: fitos necessários (0 = não) e
    /// quantas células esperam.
    pub warmup_phyto: usize,
    pub warmup_cells: usize,
    /// Ticks por segundo realmente simulados (relógio de parede).
    pub tps: f32,
    /// Teto de cálculo: quantos ticks/s o motor faria sem o limitador.
    pub capacity_tps: f32,
    pub publish_hz: f32,
    pub paused: bool,
    pub speed: usize,
    pub headless: bool,
    pub run_id: u64,
    pub epoch: u64,
    pub births_total: u64,
    pub deaths_total: u64,
    pub energy_capacity: f32,
    pub reproduction_minimum: f32,
    pub crowding_pairs: usize,
    pub crowding_min: Option<f32>,
    pub ids: Vec<u64>,
    pub xs: Vec<f32>,
    pub ys: Vec<f32>,
    pub radii: Vec<f32>,
    pub colors: Vec<u32>,
    pub energies: Vec<f32>,
    pub ranges: Vec<f32>,
    pub crowded: Vec<u8>,
    /// V10.0.1: com um nó destacado, 1 para as células dele (vazio sem destaque).
    pub lineage_mask: Vec<u8>,
    /// x0, y0, x1, y1, ...
    pub food: Vec<f32>,
    /// V6.0.1: um por fito. Bits 0–23 = cor pelo genoma (verde = estoque,
    /// marrom = membrana, amarelo = coesão); bits 24–31 = quão cheio está o
    /// estoque (0–255; a área dobra no 255).
    pub food_style: Vec<u32>,
    /// V6.0.2: ligações entre fitos, em pares de índices de `food` (a0, b0, a1, b1, …).
    pub food_links: Vec<u32>,
    /// V6.0.3: colônia de cada fito (para desenhar a membrana por colônia).
    pub food_colony: Vec<u32>,
    /// V6.0.3: grossura da membrana no trecho de cada fito (pontos); negativa
    /// quando o fito não é borda.
    pub food_membrane: Vec<f32>,
    /// V9.4.0: índices (em `food`) dos trechos sendo queimados agora.
    pub food_burning: Vec<u32>,
    /// V6.1.0: biomassa (x, y, raio, x, y, raio, …) e se está presa (1) ou solta (0).
    pub biomass: Vec<f32>,
    pub biomass_trapped: Vec<u8>,
    pub chem: Option<ChemLayer>,
    pub detail: Option<CellDetail>,
    /// V9.5.0: painel da colônia (só com a aba aberta).
    pub colonies: Vec<ColonyRow>,
    pub colony: Option<ColonyView>,
    /// V13.3.0: fito observado (só com o painel aberto) e o projetado ×
    /// vivido dos mortos: causa (idade, comido, fome) × tamanho da colônia
    /// (1, 2–9, 10–29, 30+), cada um [mortes, vida projetada, vida vivida].
    pub phyto: Option<PhytoView>,
    pub phyto_life: Vec<[f64; 3]>,
    pub map_version: u64,
    pub map_dirty: bool,
    pub bank_version: u64,
    pub telemetry_interval: u64,
    /// Threads de cálculo em uso, o pedido (0 = automático) e o máximo.
    pub threads: usize,
    pub threads_requested: usize,
    pub max_threads: usize,
    pub notice: Notice,
    /// Gravador: "" (parado), "ecossistema" ou "sistema".
    pub rec_mode: String,
    pub rec_seconds: f32,
    pub rec_eco: usize,
    pub rec_sis: usize,
    pub rec_marks: usize,
    /// Behavior Spotter: fagocitoses em curso, recém-terminadas e a opção.
    pub spotter: Vec<SpotterPull>,
    pub spotter_ended: Vec<SpotterEnded>,
    pub spotter_pause: bool,
    /// Configurações que o motor trocou sozinho (preset de mapa, run
    /// carregada). A interface copia quando `env_version` muda.
    pub env_version: u64,
    /// V8.0.0: estado do protocolo de pressão.
    pub pressure: pressao::PressaoInfo,
    pub env: Option<EnvSettings>,
    pub init: Option<InitSettings>,
}

#[derive(Clone, Serialize)]
pub struct SpotterPull {
    pub predator: u64,
    pub prey: u64,
    pub x: f32,
    pub y: f32,
    pub prey_radius: f32,
    pub ratio: f32,
    pub force: f32,
    /// Ticks desde que esta puxada começou.
    pub since: u64,
}

#[derive(Clone, Serialize)]
pub struct SpotterEnded {
    pub predator: u64,
    pub prey: u64,
    pub x: f32,
    pub y: f32,
    /// "capturada" ou "escapou".
    pub outcome: String,
    pub tick: u64,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Sample {
    pub tick: u64,
    pub population: usize,
    /// V10.0.3: os 8 nós da árvore com mais vivas (0 = vazio) e quantas
    /// vivas cada um tem (para o gráfico de rio).
    pub lin_ids: [u32; 8],
    pub lin_alive: [u32; 8],
    pub births_total: u64,
    pub deaths_total: u64,
    pub births_neural: u64,
    pub births_limit: u64,
    pub deaths_starvation: u64,
    pub deaths_phagocytosis: u64,
    pub deaths_age: u64,
    pub average_energy: f32,
    /// V10.1.0: intensidade do sol no momento da amostra.
    pub sun_intensity: f32,
    pub average_age: f32,
    pub average_generation: f32,
    pub max_generation: u32,
    pub genetic_diversity: f32,
    pub reproduction_minimum: f32,
    /// Fitoplâncton vivo no momento da amostra.
    pub phytoplankton: usize,
    /// Velocidade da simulação (ticks/s estimados pelo worker).
    pub tps: f32,
    // ── Livro-caixa de energia das células (V6.0.0) ──────────────────────
    // Totais acumulados desde o começo da run. Amostras antigas lêem 0.
    pub ledger_opening: f64,
    pub ledger_inserted: f64,
    pub ledger_food: f64,
    pub ledger_food_cap_loss: f64,
    pub ledger_prey: f64,
    pub ledger_prey_removed: f64,
    pub ledger_donated: f64,
    pub ledger_basal: f64,
    pub ledger_swim: f64,
    pub ledger_mental: f64,
    pub ledger_pheromone: f64,
    pub ledger_food_sensor: f64,
    pub ledger_senescence: f64,
    pub ledger_suction: f64,
    pub ledger_donation_cost: f64,
    /// V6.0.4: energia gasta queimando membrana.
    pub ledger_burn: f64,
    /// V7.1.0: gasto sem efeito, canal de doação, órgãos dos sensores e perda na divisão.
    pub ledger_idle_action: f64,
    pub ledger_donation_open: f64,
    pub ledger_sensor_organs: f64,
    pub ledger_division_loss: f64,
    /// V6.1.0: ganho das células comendo biomassa.
    pub ledger_biomass: f64,
    pub ledger_death_age: f64,
    pub ledger_death_starvation: f64,
    /// Energia somada de todas as células no momento da amostra.
    pub energy_total: f64,
    /// Saldo das contas menos a energia real: precisa ficar perto de zero.
    pub ledger_error: f64,
    /// Alimento por fito no momento da amostra (para "ticks pagos por fito").
    pub food_energy: f32,
    /// V6.0.1: média do genoma do fitoplâncton (fração da energia em cada
    /// canal) e do estoque relativo ao limite.
    pub phyto_stock: f32,
    pub phyto_gene_stock: f32,
    pub phyto_gene_membrane: f32,
    pub phyto_gene_cohesion: f32,
    /// V6.0.2: colônias de fitoplâncton (número, maior, tamanho médio).
    pub phyto_colonies: usize,
    pub phyto_colony_max: usize,
    pub phyto_colony_mean: f32,
    /// V6.0.3: grossura da membrana (média por fito e maior), em pontos.
    pub membrane_mean: f32,
    pub membrane_max: f32,
    /// V9.5.2: membranas rompidas: rompimentos desde a abertura (acumulado),
    /// trechos abertos agora e colônias com trecho aberto.
    #[serde(default)]
    pub membrane_breaches: u64,
    #[serde(default)]
    pub membrane_open: usize,
    #[serde(default)]
    pub membrane_open_colonies: usize,
    /// V7.0.0: medidas de comportamento, acumuladas desde a carga da run.
    /// Motores na ordem de `BEHAVIOR_MOTORS` (nado, reproduzir, fagocitar,
    /// PG, P1, P2, P3, doar, queimar).
    pub beh_cell_ticks: f64,
    pub beh_active: [f64; BEHAVIOR_MOTOR_COUNT],
    pub beh_activation: [f64; BEHAVIOR_MOTOR_COUNT],
    pub beh_effective: [f64; BEHAVIOR_MOTOR_COUNT],
    pub beh_sensors_read: f64,
    /// V6.1.0: biomassa (bolotas, energia guardada, maior bolota, presas) e o
    /// livro-caixa dela (entradas, comida, pó e erro das contas).
    pub biomass_count: usize,
    pub biomass_energy: f64,
    pub biomass_max: f32,
    pub biomass_trapped: usize,
    pub biomass_from_phyto: f64,
    pub biomass_from_cells: f64,
    pub biomass_from_surplus: f64,
    pub biomass_eaten: f64,
    pub biomass_error: f64,
}

impl Sample {
    /// Devolve o livro-caixa guardado na amostra (para retomar uma run).
    pub fn ledger(&self) -> Option<EnergyLedger> {
        let ledger = EnergyLedger {
            opening: self.ledger_opening,
            inserted: self.ledger_inserted,
            food: self.ledger_food,
            food_cap_loss: self.ledger_food_cap_loss,
            prey: self.ledger_prey,
            prey_removed: self.ledger_prey_removed,
            donated: self.ledger_donated,
            basal: self.ledger_basal,
            swim: self.ledger_swim,
            mental: self.ledger_mental,
            pheromone: self.ledger_pheromone,
            food_sensor: self.ledger_food_sensor,
            senescence: self.ledger_senescence,
            suction: self.ledger_suction,
            donation_cost: self.ledger_donation_cost,
            burn: self.ledger_burn,
            idle_action: self.ledger_idle_action,
            donation_open: self.ledger_donation_open,
            sensor_organs: self.ledger_sensor_organs,
            division_loss: self.ledger_division_loss,
            biomass: self.ledger_biomass,
            death_age: self.ledger_death_age,
            death_starvation: self.ledger_death_starvation,
        };
        (ledger != EnergyLedger::default()).then_some(ledger)
    }
}

#[derive(Default, Serialize)]
pub struct TelemetryBatch {
    pub epoch: u64,
    pub total: usize,
    pub start: usize,
    pub samples: Vec<Sample>,
    /// V10.0.3: código e cor dos nós que já apareceram no rio.
    pub legend: Vec<LegendEntry>,
}

#[derive(Clone, Default, Serialize)]
pub struct LegendEntry {
    pub id: u32,
    pub code: String,
    pub color: String,
}

#[derive(Clone, Default, Serialize)]
pub struct MapData {
    pub version: u64,
    pub width: usize,
    pub height: usize,
    pub world_width: f32,
    pub world_height: f32,
    pub walls: Vec<u8>,
    pub sun: Vec<u8>,
    pub dirty: bool,
}

#[derive(Clone, Default, Serialize)]
pub struct GroupInfo {
    pub color: String,
    pub count: usize,
    pub share: f32,
    pub cohesion: f32,
    pub average_generation: f32,
    pub representative: u64,
}

#[derive(Clone, Default, Serialize)]
pub struct ConnectionInfo {
    pub source: usize,
    pub destination: usize,
    pub frequency: f32,
    pub mean_weight: f32,
    pub groups: usize,
}

#[derive(Clone, Default, Serialize)]
pub struct SlotInfo {
    pub slot: usize,
    pub used: f32,
    pub as_source: f32,
    pub as_destination: f32,
}

#[derive(Clone, Default, Serialize)]
pub struct Genetics {
    pub tick: u64,
    pub population: usize,
    pub group_count: usize,
    pub dominant_share: f32,
    pub dominant_cohesion: f32,
    pub consensus: f32,
    pub groups: Vec<GroupInfo>,
    pub connections: Vec<ConnectionInfo>,
    pub slots: Vec<SlotInfo>,
    /// V10.0.1: árvore de linhagens.
    pub lineages: Vec<LineageInfo>,
    pub lineage_sensitivity: u32,
    pub lineage_pruned: u64,
}

/// V10.0.1: um nó da árvore (uma amarração).
#[derive(Clone, Default, Serialize)]
pub struct LineageInfo {
    pub id: u32,
    pub parent: Option<u32>,
    pub code: String,
    pub lineage: u32,
    pub generations: u32,
    pub opened_generation: u32,
    pub max_generation: u32,
    pub alive: u32,
    /// Vivas no nó e em todos os nós abaixo dele.
    pub alive_below: u32,
    pub peak: u32,
    pub births: u64,
    pub opened_tick: u64,
    pub extinct_tick: Option<u64>,
    pub color: String,
    pub founder_id: u64,
    pub wires: usize,
    /// Ligações [origem, destino, sinal] ganhas e perdidas em relação ao nó-pai.
    pub gained: Vec<[i32; 3]>,
    pub lost: Vec<[i32; 3]>,
    pub children: u32,
    pub pruned_children: u32,
    pub drift: Vec<DriftInfo>,
    /// Uma célula viva do nó (para "seguir uma célula").
    pub sample_id: Option<u64>,
}

/// V10.0.1: quanto algo andou dentro do nó (fundador do nó → média das vivas).
/// kind: "w" peso (a = origem, b = destino); "L", "k", "b" gene do neurônio
/// (a = slot); "vida" longevidade.
#[derive(Clone, Default, Serialize)]
pub struct DriftInfo {
    pub kind: String,
    pub a: usize,
    pub b: usize,
    pub from: f32,
    pub to: f32,
}

/// Uma opção de configuração neural: geradores fixos ou indivíduos salvos.
#[derive(Clone, Serialize)]
pub struct NeuralOption {
    /// "classica", "motor", "pfguia" ou "ind:<id>".
    pub key: String,
    pub name: String,
    pub description: String,
    pub color: Option<String>,
    pub saved: bool,
    pub compatible: bool,
}

#[derive(Clone, Serialize)]
pub struct NeuralCatalog {
    pub version: u64,
    pub bank_path: String,
    pub bank_error: Option<String>,
    pub options: Vec<NeuralOption>,
}

#[derive(Clone, Serialize)]
pub struct IndividualView {
    pub key: String,
    pub name: String,
    pub description: String,
    pub origin: String,
    pub generation: Option<u32>,
    pub created_at: Option<u64>,
    pub color: String,
    pub connections: usize,
    pub active: Vec<bool>,
    /// [origem, destino, peso]
    pub wires: Vec<[f32; 3]>,
    pub genome: String,
    pub genome_map: GenomeMap,
    pub saved: bool,
    /// Já tem a reprodução de última hora (Id → Reproduzir).
    pub last_hour_reproduction: bool,
}

#[derive(Clone, Serialize)]
pub struct EngineInfo {
    pub world_width: f32,
    pub world_height: f32,
    pub cell_radius: f32,
    pub min_exclusion: f32,
    pub max_exclusion: f32,
    pub max_phyto_rate: f32,
    pub max_phyto_gen: f32,
    pub speeds: Vec<f32>,
    pub env: EnvSettings,
    pub init: InitSettings,
    pub version: String,
    /// Topologia da rede, para a interface não depender de números fixos.
    pub topology: Topology,
}

#[derive(Clone, Serialize)]
pub struct Topology {
    pub external: usize,
    pub internal_start: usize,
    pub timer_start: usize,
    pub motor_start: usize,
    pub slot_count: usize,
    pub age_slot: usize,
}

// ---------------------------------------------------------------------------
// Estado compartilhado
// ---------------------------------------------------------------------------

struct Shared {
    frame: Mutex<Arc<Frame>>,
    telemetry: Mutex<(u64, Vec<Sample>)>,
    lineage_legend: Mutex<HashMap<u32, LegendEntry>>,
    map: Mutex<(u64, Arc<MapDefinition>, bool)>,
    flow: Mutex<(u64, EnvSettings)>,
    genetics: Mutex<Option<Arc<Genetics>>>,
    genetics_wanted_at: AtomicU64,
    started: Instant,
    banco: Mutex<Banco>,
    bank_version: AtomicU64,
    /// Onde o gravador cria as pastas de gravação.
    pasta_gravacoes: PathBuf,
}

pub struct Engine {
    commands: Mutex<mpsc::Sender<Command>>,
    shared: Arc<Shared>,
}

impl Engine {
    pub fn start(caminho_do_banco: Option<PathBuf>, pasta_gravacoes: PathBuf) -> Self {
        if let Some(base) = pasta_gravacoes.parent() {
            crate::padrao::definir_pasta_de_dados(base.to_path_buf());
        }
        let env = crate::padrao::env();
        let init = crate::padrao::init();
        let map = crate::padrao::mapa();
        let shared = Arc::new(Shared {
            frame: Mutex::new(Arc::new(Frame::default())),
            telemetry: Mutex::new((0, Vec::new())),
            lineage_legend: Mutex::new(HashMap::new()),
            map: Mutex::new((1, Arc::new(map.clone()), false)),
            flow: Mutex::new((init.seed(), env.clone())),
            genetics: Mutex::new(None),
            genetics_wanted_at: AtomicU64::new(0),
            started: Instant::now(),
            banco: Mutex::new(Banco::abrir(caminho_do_banco)),
            bank_version: AtomicU64::new(1),
            pasta_gravacoes,
        });
        let (sender, receiver) = mpsc::channel();
        let worker_shared = Arc::clone(&shared);
        thread::Builder::new()
            .name("simulacao".to_owned())
            .spawn(move || worker(env, init, map, receiver, worker_shared))
            .expect("não foi possível iniciar a thread da simulação");
        Self {
            commands: Mutex::new(sender),
            shared,
        }
    }

    pub fn send(&self, command: UiCommand) {
        if let UiCommand::DeleteIndividual { key } = &command {
            self.delete_individual(key);
            return;
        }
        if let UiCommand::WantGenetics = command {
            let now = self.shared.started.elapsed().as_millis() as u64;
            self.shared.genetics_wanted_at.store(now.max(1), Ordering::Relaxed);
            return;
        }
        if let Ok(sender) = self.commands.lock() {
            let _ = sender.send(Command::Ui(command));
        }
    }

    pub fn frame(&self) -> Frame {
        self.shared
            .frame
            .lock()
            .map(|frame| (**frame).clone())
            .unwrap_or_default()
    }

    pub fn telemetry(&self, from: usize, epoch: u64) -> TelemetryBatch {
        let Ok(log) = self.shared.telemetry.lock() else {
            return TelemetryBatch::default();
        };
        let start = if epoch == log.0 { from.min(log.1.len()) } else { 0 };
        let legend = self
            .shared
            .lineage_legend
            .lock()
            .map(|legend| legend.values().cloned().collect())
            .unwrap_or_default();
        TelemetryBatch {
            epoch: log.0,
            total: log.1.len(),
            start,
            samples: log.1[start..].to_vec(),
            legend,
        }
    }

    pub fn map_data(&self) -> MapData {
        let Ok(map) = self.shared.map.lock() else {
            return MapData::default();
        };
        let mut walls = vec![0u8; MAP_GRID_WIDTH * MAP_GRID_HEIGHT];
        for (x, y) in map.1.wall_cells() {
            walls[y * MAP_GRID_WIDTH + x] = 1;
        }
        // Luz pintada de 0 a 255 por casa (V5.1).
        let sun = map.1.sunlight_values().to_vec();
        MapData {
            version: map.0,
            width: MAP_GRID_WIDTH,
            height: MAP_GRID_HEIGHT,
            world_width: WORLD_WIDTH,
            world_height: WORLD_HEIGHT,
            walls,
            sun,
            dirty: map.2,
        }
    }

    /// Amostra a corrente numa grade `columns × rows`; devolve [x, y, fx, fy, ...].
    /// V12.0.3: janela visível em casas de caractere, montada a partir do
    /// último frame publicado. Só leitura: não toca no mundo nem no hash.
    pub fn ascii_frame(&self, window: [f32; 4], cols: usize, rows: usize) -> AsciiFrame {
        let started = Instant::now();
        let frame = match self.shared.frame.lock() {
            Ok(frame) => Arc::clone(&frame),
            Err(_) => return AsciiFrame::default(),
        };
        let mut result = rasterize_ascii(&frame, window, cols, rows);
        result.micros = started.elapsed().as_micros() as u64;
        result
    }

    pub fn flow_vectors(&self, columns: usize, rows: usize) -> Vec<f32> {
        let (seed, env) = match self.shared.flow.lock() {
            Ok(flow) => (flow.0, flow.1.clone()),
            Err(_) => return Vec::new(),
        };
        let map = match self.shared.map.lock() {
            Ok(map) => Arc::clone(&map.1),
            Err(_) => return Vec::new(),
        };
        let field = env.flow_field(seed);
        let columns = columns.clamp(4, 120);
        let rows = rows.clamp(3, 80);
        let mut result = Vec::with_capacity(columns * rows * 4);
        for row in 0..rows {
            for column in 0..columns {
                let x = (column as f32 + 0.5) / columns as f32 * WORLD_WIDTH;
                let y = (row as f32 + 0.5) / rows as f32 * WORLD_HEIGHT;
                let position = Vec2::new(x, y);
                if map.is_wall(position) {
                    continue;
                }
                let flow = field.sample_with_map(position, Some(&map));
                result.extend_from_slice(&[x, y, flow.x, flow.y]);
            }
        }
        result
    }

    pub fn genetics(&self) -> Option<Genetics> {
        let now = self.shared.started.elapsed().as_millis() as u64;
        self.shared.genetics_wanted_at.store(now.max(1), Ordering::Relaxed);
        self.shared
            .genetics
            .lock()
            .ok()
            .and_then(|genetics| genetics.as_ref().map(|g| (**g).clone()))
    }

    fn delete_individual(&self, key: &str) {
        let id = key.strip_prefix("ind:").unwrap_or(key);
        if let Ok(mut banco) = self.shared.banco.lock() {
            if let Err(erro) = banco.remover(id) {
                banco.erro = Some(format!("não foi possível apagar: {erro}"));
            } else {
                banco.erro = None;
            }
        }
        self.shared.bank_version.fetch_add(1, Ordering::Relaxed);
    }

    /// Runs salvas e presets de mapa. Garante o preset embutido "Oásis original".
    pub fn storage(&self) -> Armazenamento {
        let base = pasta_dados(&self.shared);
        embutidos::garantir_embutidos(&base);
        arquivos::listar(&base)
    }

    pub fn neural_catalog(&self) -> NeuralCatalog {
        let mut options = vec![
            NeuralOption {
                key: BASELINE_KEY.to_owned(),
                name: "Baseline".to_owned(),
                description: "O antigo PF guia: escolhe um eixo de cada vez pelo PF (com internos) e se divide no fim da vida."
                    .to_owned(),
                color: Some(baseline_genome().genetic_hex()),
                saved: false,
                compatible: true,
            },
            NeuralOption {
                key: BASELINE_AUTO_KEY.to_owned(),
                name: "Ideal".to_owned(),
                description: "O antigo Baseline automutação: PFx/PFy direto nos motores, mutadores já ligados (geral ×2,6, neurônios ×4,4)."
                    .to_owned(),
                color: Some(Genome::baseline_automutation().genetic_hex()),
                saved: false,
                compatible: true,
            },
        ];
        let (bank_path, bank_error) = match self.shared.banco.lock() {
            Ok(banco) => {
                for individuo in banco.dados.individuos.iter().rev() {
                    let compatible = genoma_de(individuo).is_some();
                    options.push(NeuralOption {
                        key: format!("ind:{}", individuo.id),
                        name: individuo.nome.clone(),
                        description: if compatible {
                            format!("Indivíduo salvo · geração {} · {}", individuo.geracao, individuo.origem)
                        } else {
                            "Genoma salvo num formato antigo; precisa de migração.".to_owned()
                        },
                        color: Some(individuo.cor.clone()),
                        saved: true,
                        compatible,
                    });
                }
                (banco.caminho_texto(), banco.erro.clone())
            }
            Err(_) => (String::new(), Some("banco indisponível".to_owned())),
        };
        NeuralCatalog {
            version: self.shared.bank_version.load(Ordering::Relaxed),
            bank_path,
            bank_error,
            options,
        }
    }

    pub fn individual_view(&self, key: &str) -> Option<IndividualView> {
        let (genome, name, description, origin, generation, created_at, saved) = match key {
            BASELINE_KEY | PF_GUIDE_KEY => (
                baseline_genome(),
                "Baseline".to_owned(),
                "Indivíduo embutido (o antigo PF guia): escolhe X ou Y pelos internos seguindo o PF, com a reprodução de última hora.".to_owned(),
                "embutido".to_owned(),
                None,
                None,
                false,
            ),
            BASELINE_AUTO_KEY => (
                Genome::baseline_automutation(),
                "Ideal".to_owned(),
                "Indivíduo embutido (o antigo Baseline automutação, V9.3): PFx/PFy direto nos motores, com dois mutadores já ligados, geral ×2,6 (nível 12) e região neurônios ×4,4 (nível 13). Os mutadores evoluem a partir daí.".to_owned(),
                "embutido".to_owned(),
                None,
                None,
                false,
            ),
            other => {
                let id = other.strip_prefix("ind:")?;
                let banco = self.shared.banco.lock().ok()?;
                let individuo = banco.buscar(id)?.clone();
                let genome = genoma_de(&individuo)?;
                (
                    genome,
                    individuo.nome.clone(),
                    "Indivíduo salvo: todas as células da run começam com este genoma.".to_owned(),
                    individuo.origem.clone(),
                    Some(individuo.geracao),
                    Some(individuo.criado_em),
                    true,
                )
            }
        };
        let connections = genome.decode_connections();
        let active = (0..SLOT_COUNT)
            .map(|slot| slot < INTERNAL_START || genome.neural_slot_is_active(slot))
            .collect();
        Some(IndividualView {
            key: key.to_owned(),
            name,
            description,
            origin,
            generation,
            created_at,
            color: genome.genetic_hex(),
            connections: connections.len(),
            active,
            wires: connections
                .iter()
                .map(|connection| {
                    [
                        connection.source as f32,
                        connection.destination as f32,
                        connection.weight,
                    ]
                })
                .collect(),
            genome: genome.binary_string(),
            genome_map: genome_map(&genome, None),
            saved,
            last_hour_reproduction: has_last_hour_reproduction(&genome),
        })
    }

    /// V13.1.0: genoma de um indivíduo (embutido ou do banco) para a Placa.
    pub fn genoma_para_placa(&self, key: &str) -> Option<Genome> {
        founder_genome(key, &self.shared)
    }

    pub fn info() -> EngineInfo {
        EngineInfo {
            world_width: WORLD_WIDTH,
            world_height: WORLD_HEIGHT,
            cell_radius: CELL_RADIUS,
            min_exclusion: MIN_EXCLUSION_DISTANCE,
            max_exclusion: MAX_EXCLUSION_DISTANCE,
            max_phyto_rate: MAX_PHYTOPLANKTON_REPRODUCTION_PER_TICK,
            max_phyto_gen: MAX_PHYTOPLANKTON_GENERATION,
            speeds: SPEED_MULTIPLIERS.to_vec(),
            env: crate::padrao::env(),
            init: crate::padrao::init(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            topology: Topology {
                external: EXTERNAL_SLOT_COUNT,
                internal_start: INTERNAL_START,
                timer_start: INTERNAL_START + TIMER_INTERNAL_START,
                motor_start: MOTOR_START,
                slot_count: SLOT_COUNT,
                age_slot: AGE_SENSOR_SLOT,
            },
        }
    }
}

// ---------------------------------------------------------------------------
// Worker
// ---------------------------------------------------------------------------

#[cfg(target_os = "windows")]
fn set_windows_keep_awake(enabled: bool) {
    const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
    const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002;
    const ES_CONTINUOUS: u32 = 0x8000_0000;

    extern "system" {
        fn SetThreadExecutionState(execution_state: u32) -> u32;
    }

    let execution_state = if enabled {
        ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED
    } else {
        ES_CONTINUOUS
    };
    unsafe {
        let _ = SetThreadExecutionState(execution_state);
    }
}

#[cfg(not(target_os = "windows"))]
fn set_windows_keep_awake(_: bool) {}

fn saved_genome(key: &str, shared: &Shared) -> Option<Genome> {
    let id = key.strip_prefix("ind:")?;
    let banco = shared.banco.lock().ok()?;
    genoma_de(banco.buscar(id)?)
}

fn make_world(
    init: &InitSettings,
    env: &EnvSettings,
    map: &MapDefinition,
    founder: &Genome,
) -> World {
    let seed = init.seed();
    // Cada fundador nasce com uma rodada de mutação normal, como se fosse
    // filho do indivíduo escolhido: a run não começa com clones perfeitos.
    let cells = if init.amadeus { 1 } else { init.cells.max(1) };
    let mut random_state = seed ^ 0xF0DE_5EED_A11C_E5u64;
    let founders: Vec<Genome> = (0..cells)
        .map(|_| Genome::mutated_from(founder, &mut random_state))
        .collect();
    // V6.0.7: com pré-aquecimento a run nasce só com fito; os fundadores
    // esperam no mundo e entram quando houver fito suficiente.
    let warmup = init.warmup && !init.amadeus && init.warmup_phyto > 0;
    let mut world = if warmup {
        World::new_with_founder_genomes(seed, 0, map.clone(), &[])
    } else {
        World::new_with_founder_genomes(seed, cells, map.clone(), &founders)
    };
    if warmup {
        world.hold_founders(founders, init.warmup_phyto.min(50_000));
    }
    if init.amadeus {
        if let Some(organism) = world.organisms.first_mut() {
            organism.position = Vec2::new(WORLD_WIDTH * 0.5, WORLD_HEIGHT * 0.5);
        }
    }
    world.set_phytoplankton_reproduction_rate(env.phyto_gen);
    world.set_phytoplankton_genetics(env.phyto_limit, env.phyto_flip);
    world.mutators_enabled = env.mutators_on;
    world.set_phytoplankton_metabolism(env.phyto_metab);
    world.set_membrane_settings(env.membrane_knee, env.membrane_decay, env.membrane_regen, env.membrane_tension);
    world.set_burn_settings(env.burn_intensity, env.burn_cost, env.membrane_adhesion);
    world.set_movement_weight(env.movement_weight());
    world.set_decision_costs(env.decision_costs());
    world.set_biomass_settings(env.biomass());
    world.set_membrane_rules(env.membrane_min_colony, env.membrane_block, env.membrane_max);
    world.sun = env.sun();
    world.set_anti_cramming(env.anti_cramming());
    world.reproduction_minimum = env.min_repro;
    world
}

/// V13.1.0: aplica todas as regras de `EnvSettings` a um mundo da Placa de
/// Petri (as mesmas chamadas de `make_world`). Corrente e pressão ficam de
/// fora: a placa não tem corrente, e as Estações são aplicadas a cada lote.
pub(crate) fn aplicar_regras_na_placa(world: &mut World, env: &EnvSettings) {
    world.set_phytoplankton_reproduction_rate(env.phyto_gen);
    world.set_phytoplankton_genetics(env.phyto_limit, env.phyto_flip);
    world.mutators_enabled = env.mutators_on;
    world.set_phytoplankton_metabolism(env.phyto_metab);
    world.set_membrane_settings(env.membrane_knee, env.membrane_decay, env.membrane_regen, env.membrane_tension);
    world.set_burn_settings(env.burn_intensity, env.burn_cost, env.membrane_adhesion);
    world.set_movement_weight(env.movement_weight());
    world.set_decision_costs(env.decision_costs());
    world.set_biomass_settings(env.biomass());
    world.set_membrane_rules(env.membrane_min_colony, env.membrane_block, env.membrane_max);
    world.sun = env.sun();
    if env.pressure_wave_on {
        world.sun.intensity = env.wave_intensity(world.tick);
    }
    world.set_anti_cramming(env.anti_cramming());
    world.reproduction_minimum = env.min_repro;
}

fn target_publish_hz(speed: usize) -> f32 {
    let speed_multiplier = SPEED_MULTIPLIERS[speed];
    let speed_penalty = 1.0 + 0.35 * speed_multiplier.log10().max(0.0);
    (60.0 * 0.9 / speed_penalty).clamp(5.0, 60.0)
}

struct WorkerState {
    /// V8.0.0: protocolo de pressão.
    pressao: pressao::Pressao,
    env: EnvSettings,
    init: InitSettings,
    world: World,
    flow: FlowField,
    applied_map: MapDefinition,
    edited_map: MapDefinition,
    map_history: Vec<MapDefinition>,
    map_version: u64,
    map_is_dirty: bool,
    paused: bool,
    keep_awake: bool,
    headless: bool,
    speed: usize,
    selected: Option<u64>,
    lineage_highlight: Option<u32>,
    /// V9.5.0: aba da colônia aberta e colônia escolhida.
    colony_panel: bool,
    colony_selected: Option<u32>,
    /// V13.3.0: painel Fitoplâncton › Indivíduo e o fito observado (com o
    /// último lugar onde ele estava, para seguir o mais perto se ele morrer).
    phyto_panel: bool,
    phyto_selected: Option<u32>,
    phyto_last: Option<Vec2>,
    chem: Option<PheromoneDisplay>,
    run_id: u64,
    epoch: u64,
    notice: Notice,
    /// Teto de cálculo (só o tempo dos ticks, sem as pausas do limitador).
    /// Serve para dimensionar o lote; não é a velocidade da sessão.
    estimated_tps: f32,
    /// Velocidade real: ticks avançados ÷ tempo de relógio, em janelas de
    /// meio segundo. É o que a interface mostra como ticks/s.
    effective_tps: f32,
    rate_window_started: Instant,
    rate_window_ticks: u64,
    last_telemetry_tick: u64,
    telemetry_interval: u64,
    /// Pool próprio do motor. O resultado é o mesmo com qualquer número de
    /// threads; só muda a velocidade.
    pool: Arc<rayon::ThreadPool>,
    threads_requested: usize,
    /// Gravação em andamento, se houver.
    gravacao: Option<Gravacao>,
    /// V10.0.4: nó dominante e varredura em curso (para o gravador).
    lin_dominant: u32,
    lin_sweep: bool,
    /// Sobe quando o motor troca env/init sem a interface pedir.
    env_version: u64,
    /// Behavior Spotter.
    spotter_pause: bool,
    paused_by_spotter: bool,
    /// Início (tick) de cada fagocitose em curso, por (predador, presa).
    spotter_started: HashMap<(u64, u64), u64>,
    /// Fagocitoses que acabaram há pouco, com o desfecho.
    spotter_ended: Vec<SpotterEnded>,
}

impl WorkerState {
    fn say(&mut self, text: impl Into<String>, ok: bool) {
        self.notice = Notice {
            seq: self.notice.seq + 1,
            text: text.into(),
            ok,
        };
    }

    fn publish_map(&mut self, shared: &Shared) {
        self.map_version += 1;
        let dirty = self.map_dirty();
        self.map_is_dirty = dirty;
        if let Ok(mut map) = shared.map.lock() {
            *map = (self.map_version, Arc::new(self.edited_map.clone()), dirty);
        }
    }

    fn map_dirty(&self) -> bool {
        self.edited_map.wall_cells().ne(self.applied_map.wall_cells())
            || self.edited_map.sunlight_values() != self.applied_map.sunlight_values()
    }

    fn publish_flow(&self, shared: &Shared) {
        if let Ok(mut flow) = shared.flow.lock() {
            *flow = (self.init.seed(), self.env.clone());
        }
    }

    /// V8.0.0: amostra o protocolo de pressão e liga/desliga o sol.
    fn passo_pressao(&mut self) {
        let tick = self.world.tick;
        let regras = self.env.pressure_rules();
        let acao = self.pressao.amostra(tick, self.world.organisms.len(), self.world.food.len(), &regras, self.env.pressure_on && !self.env.pressure_wave_on);
        let Some(acao) = acao else { return };
        let antes = self.world.sun.intensity;
        let basal_antes = self.world.sun.basal;
        let (depois, resumo, fase) = match &acao {
            pressao::Acao::Desligar => {
                let n = self.pressao.cortes.last().map(|c| c.numero).unwrap_or(0);
                let fitos = self.world.food.len();
                (0.0, format!(
                    "Protocolo de pressão: sol desligado ({n}º desligamento; estável com {} células e {fitos} fitos; volta com {} fitos)",
                    self.world.organisms.len(),
                    (fitos as f32 * regras.sobrevivem).floor() as usize
                ), "desligado")
            }
            pressao::Acao::Religar(motivo) => {
                let porque = match motivo.as_str() {
                    "fitos" => "sobrou o percentual de fitos escolhido",
                    "freio" => "freio de extinção",
                    _ => "protocolo desligado",
                };
                (self.env.sun_intensity, format!("Protocolo de pressão: sol religado ({porque}; {} células, {} fitos)", self.world.organisms.len(), self.world.food.len()), "religado")
            }
        };
        match acao {
            // V8.0.3: sol desligado = sem luz nenhuma (intensidade e luz basal);
            // a abiogênese também para enquanto durar (ver o laço de ticks).
            pressao::Acao::Desligar => {
                self.world.sun.intensity = 0.0;
                self.world.sun.basal = 0.0;
            }
            pressao::Acao::Religar(_) => self.world.sun = self.env.sun(),
        }
        let numero = self.pressao.cortes.last().map(|c| c.numero).unwrap_or(0);
        if let Some(gravacao) = self.gravacao.as_mut() {
            let variacao = if antes.abs() > f32::EPSILON { (depois - antes) / antes * 100.0 } else { 0.0 };
            gravacao.eco(
                tick,
                "parametros_aplicados",
                serde_json::json!({
                    "resumo": resumo,
                    "origem": "protocolo",
                    "protocolo": "ciclos_controlados_de_estabilidade",
                    "fase": fase,
                    "desligamento": numero,
                    "mudancas": {
                        "sun_intensity": { "antes": antes, "depois": depois, "variacao_pct": variacao },
                        "sun_basal": { "antes": basal_antes, "depois": self.world.sun.basal },
                    },
                }),
            );
        }
        self.say(resumo, true);
    }

    fn reset_telemetry(&mut self, shared: &Shared) {
        self.epoch += 1;
        if let Ok(mut log) = shared.telemetry.lock() {
            log.0 = self.epoch;
            log.1.clear();
            log.1.push(capture_sample(&self.world));
        }
        if let Ok(mut legend) = shared.lineage_legend.lock() {
            legend.clear();
            remember_legend(&mut legend, &self.world, &log_first_ids(&self.world));
        }
        self.last_telemetry_tick = self.world.tick;
    }

    fn handle(&mut self, command: UiCommand, shared: &Shared) {
        // Registro de sistema: todo comando da interface, como chegou.
        // As entradas de mouse/teclado são gravadas uma a uma no braço UiInput.
        if let Some(gravacao) = self.gravacao.as_mut() {
            if gravacao.modo == ModoGravacao::Sistema
                && !matches!(command, UiCommand::UiInput { .. })
            {
                let dados = serde_json::to_value(&command).unwrap_or(serde_json::Value::Null);
                gravacao.sis(self.world.tick, "comando", dados);
            }
        }
        match command {
            UiCommand::Pause { value } => {
                self.paused = value;
                self.paused_by_spotter = false;
                set_windows_keep_awake(self.keep_awake && !self.paused);
            }
            UiCommand::Speed { value } => self.speed = value.min(SPEED_MULTIPLIERS.len() - 1),
            UiCommand::Headless { value } => self.headless = value,
            UiCommand::KeepAwake { value } => {
                self.keep_awake = value;
                set_windows_keep_awake(self.keep_awake && !self.paused);
            }
            UiCommand::Apply { env } => {
                let anterior = serde_json::to_value(&self.env).unwrap_or_default();
                let manual_antes = serde_json::to_value(self.env.without_pressure()).unwrap_or_default();
                self.env = env.sanitized();
                if serde_json::to_value(self.env.without_pressure()).unwrap_or_default() != manual_antes {
                    self.pressao.mudanca_manual(self.world.tick);
                }
                self.flow = self.env.flow_field(self.init.seed());
                self.world.set_phytoplankton_reproduction_rate(self.env.phyto_gen);
                self.world.set_phytoplankton_genetics(self.env.phyto_limit, self.env.phyto_flip);
                self.world.mutators_enabled = self.env.mutators_on;
                self.world.set_phytoplankton_metabolism(self.env.phyto_metab);
                self.world.set_membrane_settings(self.env.membrane_knee, self.env.membrane_decay, self.env.membrane_regen, self.env.membrane_tension);
                self.world.set_burn_settings(self.env.burn_intensity, self.env.burn_cost, self.env.membrane_adhesion);
                self.world.set_movement_weight(self.env.movement_weight());
                self.world.set_decision_costs(self.env.decision_costs());
                self.world.set_biomass_settings(self.env.biomass());
                self.world.set_membrane_rules(self.env.membrane_min_colony, self.env.membrane_block, self.env.membrane_max);
                self.world.sun = self.env.sun();
                if self.env.pressure_wave_on {
                    self.world.sun.intensity = self.env.wave_intensity(self.world.tick);
                }
                // V8.0.0: o sol continua desligado se o protocolo está no meio de um desligamento.
                if self.pressao.sol_desligado && self.env.pressure_on {
                    self.world.sun.intensity = 0.0;
                    self.world.sun.basal = 0.0;
                }
                self.world.set_anti_cramming(self.env.anti_cramming());
                self.world.reproduction_minimum = self.env.min_repro;
                self.publish_flow(shared);
                let tick = self.world.tick;
                if let Some(gravacao) = self.gravacao.as_mut() {
                    let atual = serde_json::to_value(&self.env).unwrap_or_default();
                    let mudancas = diferenca_de_parametros(&anterior, &atual);
                    if !mudancas.is_empty() {
                        let resumo = resumo_de_parametros(&mudancas);
                        gravacao.eco(
                            tick,
                            "parametros_aplicados",
                            serde_json::json!({ "resumo": resumo, "origem": "manual", "mudancas": mudancas }),
                        );
                    }
                }
                self.say(format!("Parâmetros aplicados no tick {tick}"), true);
            }
            UiCommand::Restart { init, env } => {
                self.init = init;
                self.env = env.sanitized();
                self.applied_map = self.edited_map.clone();
                let founder = match founder_genome(&self.init.neural, shared) {
                    Some(genome) => genome,
                    None => {
                        self.say("Indivíduo não encontrado no banco; usando o Baseline", false);
                        self.init.neural = BASELINE_KEY.to_owned();
                        baseline_genome()
                    }
                };
                self.world = make_world(&self.init, &self.env, &self.applied_map, &founder);
                self.pressao.reiniciar(self.world.tick);
                self.spotter_started.clear();
                self.spotter_ended.clear();
                self.flow = self.env.flow_field(self.init.seed());
                self.run_id = self.init.seed() ^ shared.started.elapsed().as_nanos() as u64;
                self.selected = None;
                self.phyto_selected = None;
                self.publish_flow(shared);
                self.publish_map(shared);
                self.reset_telemetry(shared);
                if let Ok(mut genetics) = shared.genetics.lock() {
                    *genetics = None;
                }
                self.say("Nova run iniciada", true);
                if let Some(gravacao) = self.gravacao.as_mut() {
                    let tick = self.world.tick;
                    gravacao.eco(
                        tick,
                        "sessao_reiniciada",
                        serde_json::json!({
                            "resumo": format!("nova run #{} · seed {} · {} células", self.run_id, self.init.seed, self.init.cells),
                            "run_id": self.run_id.to_string(),
                            "init": &self.init,
                            "env": &self.env,
                        }),
                    );
                    gravacao.mapa(tick, &self.applied_map, "reinicio");
                }
            }
            UiCommand::InsertPhyto { x, y, genes } => {
                let genome = genes.map(phyto_genome_from_genes);
                if self.world.insert_phytoplankton_with_genome_at(Vec2::new(x, y), genome) {
                    if genome.is_some() {
                        self.phyto_selected = self.world.food.last().map(|particle| particle.id).filter(|id| *id != 0);
                        self.phyto_last = Some(Vec2::new(x, y));
                    }
                    if let Some(gravacao) = self.gravacao.as_mut() {
                        gravacao.eco(
                            self.world.tick,
                            "fito_inserido",
                            serde_json::json!({ "resumo": format!("fito em ({x:.0}, {y:.0})"), "x": x, "y": y }),
                        );
                    }
                } else {
                    self.say("Posição inválida: parede ou borda", false);
                }
            }
            UiCommand::Insert { x, y, neural } => {
                let found = if neural.starts_with("avg:") { average_genome(&neural, &self.world) } else { founder_genome(&neural, shared) };
                let Some(genome) = found else {
                    self.say("Indivíduo não encontrado no banco", false);
                    return;
                };
                let inserted = self
                    .world
                    .insert_organism_with_genome_at(Vec2::new(x, y), genome);
                if inserted {
                    self.selected = self.world.organisms.last().map(|organism| organism.id);
                    if let Some(gravacao) = self.gravacao.as_mut() {
                        gravacao.eco(
                            self.world.tick,
                            "celula_inserida",
                            serde_json::json!({
                                "resumo": format!("célula #{} ({neural}) em ({x:.0}, {y:.0})", self.selected.unwrap_or(0)),
                                "id": self.selected,
                                "x": x,
                                "y": y,
                                "neural": &neural,
                            }),
                        );
                    }
                    self.say("Célula inserida", true);
                } else {
                    self.say(
                        "Posição inválida: parede, borda ou outra célula no lugar",
                        false,
                    );
                }
            }
            UiCommand::Select { id } => self.selected = id,
            UiCommand::LineageHighlight { node } => self.lineage_highlight = node,
            UiCommand::LineageSensitivity { value } => self.world.genealogy.set_sensitivity(value),
            UiCommand::ColonyPanel { open, id } => {
                self.colony_panel = open;
                self.colony_selected = id;
            }
            UiCommand::PhytoPanel { open, id, x, y } => {
                self.phyto_panel = open;
                if let (Some(x), Some(y)) = (x, y) {
                    let point = Vec2::new(x, y);
                    if let Some(found) = self.world.nearest_phytoplankton(point, 60.0) {
                        self.phyto_selected = Some(found);
                        self.phyto_last = Some(point);
                    }
                } else if id.is_some() {
                    self.phyto_selected = id;
                }
            }
            UiCommand::Chem { display } => {
                self.chem = display.as_deref().and_then(chem_display_from);
            }
            UiCommand::MapStroke {
                erase,
                x,
                y,
                radius,
            } => {
                self.edited_map
                    .paint_wall_brush(Vec2::new(x, y), !erase, radius);
                self.publish_map(shared);
            }
            UiCommand::MapSunPaint { x, y, radius, peak, hardness, erase } => {
                self.edited_map
                    .paint_sunlight(Vec2::new(x, y), radius, peak, hardness, erase);
                self.publish_map(shared);
            }
            UiCommand::MapSun { points } => {
                self.map_history.push(self.edited_map.clone());
                let polygon: Vec<Vec2> =
                    points.iter().map(|point| Vec2::new(point[0], point[1])).collect();
                self.edited_map.set_sunlight_polygon(&polygon);
                self.publish_map(shared);
            }
            UiCommand::MapClearSun => {
                self.map_history.push(self.edited_map.clone());
                self.edited_map.clear_sunlight();
                self.publish_map(shared);
            }
            UiCommand::MapApply => {
                if let Some(gravacao) = self.gravacao.as_mut() {
                    let tick = self.world.tick;
                    let diferenca = diferenca_de_mapa(&self.applied_map, &self.edited_map);
                    gravacao.eco(tick, "mapa_aplicado", diferenca);
                    gravacao.mapa(tick, &self.edited_map, "aplicado");
                }
                self.applied_map = self.edited_map.clone();
                self.world.map = self.applied_map.clone();
                self.map_history.clear();
                self.publish_map(shared);
                self.say("Mapa aplicado ao mundo", true);
            }
            UiCommand::MapRevert => {
                self.edited_map = self.applied_map.clone();
                self.map_history.clear();
                self.publish_map(shared);
                self.say("Edição do mapa descartada", true);
            }
            UiCommand::MapUndo => {
                if let Some(previous) = self.map_history.pop() {
                    self.edited_map = previous;
                    self.publish_map(shared);
                }
            }
            UiCommand::SaveIndividual { id, name } => {
                let found = self
                    .world
                    .organisms
                    .iter()
                    .find(|organism| organism.id == id)
                    .map(|organism| (organism.generation, organism.genome.clone()));
                let Some((generation, genome)) = found else {
                    self.say("A célula não está mais viva; nada foi salvo", false);
                    return;
                };
                let name = if name.trim().is_empty() {
                    format!("Célula #{id}")
                } else {
                    name.trim().chars().take(60).collect()
                };
                let origin = format!(
                    "run #{} · tick {} · célula #{id}",
                    self.run_id % 10_000_000,
                    self.world.tick
                );
                let result = match shared.banco.lock() {
                    Ok(mut banco) => banco.adicionar(name.clone(), origin, generation, &genome),
                    Err(_) => Err(std::io::Error::new(
                        std::io::ErrorKind::Other,
                        "banco indisponível",
                    )),
                };
                match result {
                    Ok(_) => {
                        shared.bank_version.fetch_add(1, Ordering::Relaxed);
                        self.say(
                            format!("“{name}” salvo; já aparece em Sessão › População inicial"),
                            true,
                        );
                    }
                    Err(erro) => self.say(format!("Não foi possível salvar: {erro}"), false),
                }
            }
            UiCommand::TelemetryInterval { ticks } => {
                self.telemetry_interval =
                    ticks.clamp(MIN_TELEMETRY_INTERVAL_TICKS, MAX_TELEMETRY_INTERVAL_TICKS);
                let interval = self.telemetry_interval;
                self.say(format!("Demografia coletando a cada {interval} ticks"), true);
            }
            UiCommand::Threads { count } => {
                let requested = (count as usize).min(max_threads());
                match build_pool(requested) {
                    Ok(pool) => {
                        self.pool = Arc::new(pool);
                        self.threads_requested = requested;
                        let used = self.pool.current_num_threads();
                        self.say(
                            if requested == 0 {
                                format!("Cálculo em todos os núcleos ({used} threads)")
                            } else {
                                format!("Cálculo em {used} thread(s)")
                            },
                            true,
                        );
                    }
                    Err(error) => self.say(format!("Não foi possível trocar as threads: {error}"), false),
                }
            }
            UiCommand::AddLastHourReproduction { key } => {
                let Some(genome) = founder_genome(&key, shared) else {
                    self.say("Indivíduo não encontrado no banco", false);
                    return;
                };
                if has_last_hour_reproduction(&genome) {
                    self.say("Este indivíduo já tem a reprodução de última hora", false);
                    return;
                }
                let Some(with_urgency) = genome.with_last_hour_reproduction() else {
                    self.say(
                        "Não há 14 ligações livres no genoma para a reprodução de última hora",
                        false,
                    );
                    return;
                };
                let (name, generation) = match shared.banco.lock() {
                    Ok(banco) => key
                        .strip_prefix("ind:")
                        .and_then(|id| banco.buscar(id))
                        .map(|individuo| (individuo.nome.clone(), individuo.geracao))
                        .unwrap_or_else(|| (key.clone(), 0)),
                    Err(_) => (key.clone(), 0),
                };
                let new_name: String = format!("{name} + idade").chars().take(60).collect();
                let origin = format!("cópia de “{name}” com reprodução de última hora");
                let result = match shared.banco.lock() {
                    Ok(mut banco) => {
                        banco.adicionar(new_name.clone(), origin, generation, &with_urgency)
                    }
                    Err(_) => Err(std::io::Error::new(
                        std::io::ErrorKind::Other,
                        "banco indisponível",
                    )),
                };
                match result {
                    Ok(_) => {
                        shared.bank_version.fetch_add(1, Ordering::Relaxed);
                        self.say(format!("“{new_name}” criado no banco"), true);
                    }
                    Err(erro) => self.say(format!("Não foi possível salvar: {erro}"), false),
                }
            }
            UiCommand::RecordStart { mode } => self.start_recording(mode, shared),
            UiCommand::RecordStop => self.stop_recording(),
            UiCommand::RunSave { name } => {
                let telemetria = shared
                    .telemetry
                    .lock()
                    .map(|log| log.1.clone())
                    .unwrap_or_default();
                let cabecalho = CabecalhoDaRun {
                    // 10: V13.2.0, genoma com a claridade do sol (62 slots).
                    formato: 10,
                    nome: name.clone(),
                    env: self.env.clone(),
                    init: self.init.clone(),
                    run_id: self.run_id,
                    telemetria,
                };
                match arquivos::salvar_run(&pasta_dados(shared), &cabecalho, &self.world) {
                    Ok(arquivo) => self.say(format!("Run salva: {arquivo} (tick {})", self.world.tick), true),
                    Err(erro) => self.say(format!("Não foi possível salvar a run: {erro}"), false),
                }
            }
            UiCommand::RunLoad { file } => match arquivos::ler_run(&pasta_dados(shared), &file) {
                Ok((cabecalho, mundo)) => {
                    self.world = mundo;
                    self.pressao.reiniciar(self.world.tick);
                    self.env = cabecalho.env.sanitized();
                    self.init = cabecalho.init;
                    self.run_id = cabecalho.run_id;
                    self.flow = self.env.flow_field(self.init.seed());
                    self.world.set_phytoplankton_reproduction_rate(self.env.phyto_gen);
                    self.world.set_phytoplankton_genetics(self.env.phyto_limit, self.env.phyto_flip);
                self.world.mutators_enabled = self.env.mutators_on;
                    self.world.set_phytoplankton_metabolism(self.env.phyto_metab);
                    self.world.set_membrane_settings(self.env.membrane_knee, self.env.membrane_decay, self.env.membrane_regen, self.env.membrane_tension);
                    self.world.set_burn_settings(self.env.burn_intensity, self.env.burn_cost, self.env.membrane_adhesion);
                    self.world.set_movement_weight(self.env.movement_weight());
                self.world.set_decision_costs(self.env.decision_costs());
                    self.world.set_biomass_settings(self.env.biomass());
                    self.world.set_membrane_rules(self.env.membrane_min_colony, self.env.membrane_block, self.env.membrane_max);
                    self.world.sun = self.env.sun();
                self.world.sun = self.env.sun();
                    self.world.set_anti_cramming(self.env.anti_cramming());
                    self.world.reproduction_minimum = self.env.min_repro;
                    self.applied_map = self.world.map.clone();
                    self.edited_map = self.applied_map.clone();
                    self.map_history.clear();
                    self.selected = None;
                    self.spotter_started.clear();
                    self.spotter_ended.clear();
                    self.publish_flow(shared);
                    self.publish_map(shared);
                    self.epoch += 1;
                    // Retoma o livro-caixa da última amostra salva. Runs antigas
                    // não têm: fica o saldo inicial calculado ao carregar.
                    if let Some(ledger) = cabecalho.telemetria.last().and_then(Sample::ledger) {
                        self.world.ledger = ledger;
                    }
                    if let Ok(mut log) = shared.telemetry.lock() {
                        log.0 = self.epoch;
                        log.1 = cabecalho.telemetria;
                        if log.1.is_empty() {
                            log.1.push(capture_sample(&self.world));
                        }
                    }
                    self.last_telemetry_tick = self.world.tick;
                    if let Ok(mut genetics) = shared.genetics.lock() {
                        *genetics = None;
                    }
                    self.env_version += 1;
                    if let Some(gravacao) = self.gravacao.as_mut() {
                        gravacao.eco(
                            self.world.tick,
                            "run_carregada",
                            serde_json::json!({ "resumo": format!("run carregada: {file}"), "arquivo": file }),
                        );
                    }
                    self.say(format!("Run carregada: {file} (tick {})", self.world.tick), true);
                }
                Err(erro) => self.say(format!("Não foi possível carregar a run: {erro}"), false),
            },
            UiCommand::MapPresetSave { name } => {
                let resultado = PresetDeMapa::novo(&name, &self.applied_map, &self.env)
                    .and_then(|preset| arquivos::salvar_preset(&pasta_dados(shared), &preset));
                match resultado {
                    Ok(arquivo) => self.say(format!("Preset de mapa salvo: {arquivo}"), true),
                    Err(erro) => self.say(format!("Não foi possível salvar o mapa: {erro}"), false),
                }
            }
            UiCommand::MapPresetLoad { file } => {
                let lido = arquivos::ler_preset(&pasta_dados(shared), &file)
                    .and_then(|preset| preset.mapa().map(|mapa| (preset, mapa)));
                match lido {
                    Ok((preset, mapa)) => {
                        if let Some(gravacao) = self.gravacao.as_mut() {
                            let tick = self.world.tick;
                            let diferenca = diferenca_de_mapa(&self.applied_map, &mapa);
                            gravacao.eco(tick, "preset_de_mapa", diferenca);
                            gravacao.mapa(tick, &mapa, "preset");
                        }
                        self.applied_map = mapa;
                        self.edited_map = self.applied_map.clone();
                        self.world.map = self.applied_map.clone();
                        self.map_history.clear();
                        self.env.flow_on = preset.flow_on;
                        self.env.flow_intensity = preset.flow_intensity;
                        self.env.flow_preset = preset.flow_preset.clone();
                        self.env.sun_intensity = preset.sun_intensity;
                        self.env.sun_basal = preset.sun_basal;
                        self.env.sun_threshold = preset.sun_threshold;
                        self.env = self.env.clone().sanitized();
                        self.flow = self.env.flow_field(self.init.seed());
                        self.world.sun = self.env.sun();
                        self.publish_flow(shared);
                        self.publish_map(shared);
                        self.env_version += 1;
                        self.say(format!("Mapa “{}” carregado e aplicado", preset.nome), true);
                    }
                    Err(erro) => self.say(format!("Não foi possível carregar o mapa: {erro}"), false),
                }
            }
            UiCommand::MapPresetDelete { file } => {
                match arquivos::apagar_preset(&pasta_dados(shared), &file) {
                    Ok(()) => self.say(format!("Mapa apagado: {file}"), true),
                    Err(erro) => self.say(format!("Não foi possível apagar: {erro}"), false),
                }
            }
            UiCommand::EnvPresetSave { secao, name, valores, init } => {
                let global = secao == arquivos::SECAO_GLOBAL;
                let mapa = if global {
                    PresetDeMapa::novo(&name, &self.applied_map, &self.env).ok()
                } else {
                    None
                };
                let preset = arquivos::PresetDeParametros {
                    formato: 1,
                    secao: secao.clone(),
                    nome: name.clone(),
                    env: valores,
                    init: if global { init } else { None },
                    mapa,
                };
                match arquivos::salvar_preset_de_parametros(&pasta_dados(shared), &preset) {
                    Ok(arquivo) => self.say(format!("Preset salvo: {arquivo}"), true),
                    Err(erro) => self.say(format!("Não foi possível salvar o preset: {erro}"), false),
                }
            }
            UiCommand::EnvPresetLoad { secao, file } => {
                match arquivos::ler_preset_de_parametros(&pasta_dados(shared), &secao, &file) {
                    Ok(preset) => {
                        let env = crate::padrao::mesclar(self.env.clone(), Some(&preset.env));
                        if let Some(init) = preset.init.as_ref() {
                            self.init = crate::padrao::mesclar(self.init.clone(), Some(init));
                        }
                        if let Some(mapa) = preset.mapa.as_ref().and_then(|mapa| mapa.mapa().ok()) {
                            if let Some(gravacao) = self.gravacao.as_mut() {
                                let tick = self.world.tick;
                                gravacao.mapa(tick, &mapa, "preset global");
                            }
                            self.applied_map = mapa;
                            self.edited_map = self.applied_map.clone();
                            self.world.map = self.applied_map.clone();
                            self.map_history.clear();
                            self.publish_map(shared);
                        }
                        self.handle(UiCommand::Apply { env }, shared);
                        self.env_version += 1;
                        self.say(
                            if preset.init.is_some() {
                                format!("Preset “{}” aplicado (condições iniciais valem ao reiniciar)", preset.nome)
                            } else {
                                format!("Preset “{}” aplicado", preset.nome)
                            },
                            true,
                        );
                    }
                    Err(erro) => self.say(format!("Não foi possível carregar o preset: {erro}"), false),
                }
            }
            UiCommand::EnvPresetDelete { secao, file } => {
                match arquivos::apagar_preset_de_parametros(&pasta_dados(shared), &secao, &file) {
                    Ok(()) => self.say(format!("Preset apagado: {file}"), true),
                    Err(erro) => self.say(format!("Não foi possível apagar: {erro}"), false),
                }
            }
            UiCommand::OpeningPreset { secao, file } => {
                let secao = secao.unwrap_or_else(|| arquivos::SECAO_GLOBAL.to_owned());
                match arquivos::marcar_abertura(&pasta_dados(shared), &secao, file.as_deref()) {
                    Ok(()) => self.say(
                        match file {
                            Some(file) => format!("O programa vai abrir com o preset {file}"),
                            None => "O programa volta a abrir com o padrão".to_owned(),
                        },
                        true,
                    ),
                    Err(erro) => self.say(format!("Não foi possível marcar a abertura: {erro}"), false),
                }
            }
            UiCommand::LibraryLoad { tipo, nome } => {
                let base = pasta_dados(shared);
                embutidos::garantir_embutidos(&base);
                let (fabrica_env, fabrica_init) = crate::padrao::fabrica_em_json();
                match crate::biblioteca::resolver(&base, &tipo, &nome, &fabrica_env, &fabrica_init) {
                    Ok(r) => {
                        if let Some(file) = r.construcao.clone() {
                            self.handle(UiCommand::BuildPresetLoad { file }, shared);
                        }
                        if let Some(file) = r.sol.clone() {
                            self.handle(UiCommand::SunPresetLoad { file }, shared);
                        }
                        let env = crate::padrao::mesclar(self.env.clone(), Some(&serde_json::Value::Object(r.env)));
                        if let Some(init) = r.init.as_ref() {
                            self.init = crate::padrao::mesclar(self.init.clone(), Some(init));
                        }
                        self.handle(UiCommand::Apply { env }, shared);
                        self.env_version += 1;
                        if let Some(gravacao) = self.gravacao.as_mut() {
                            let tick = self.world.tick;
                            gravacao.eco(tick, "preset_carregado", serde_json::json!({ "resumo": format!("preset {tipo}: {nome}"), "tipo": tipo, "nome": nome }));
                        }
                        self.say(
                            if r.init.is_some() {
                                format!("Preset “{nome}” carregado (as condições iniciais valem ao reiniciar)")
                            } else {
                                format!("Preset “{nome}” carregado")
                            },
                            true,
                        );
                    }
                    Err(erro) => self.say(format!("Não foi possível carregar o preset “{nome}”: {erro}"), false),
                }
            }
            UiCommand::LibrarySave { tipo, nome, env, partes, init, origem, base } => {
                let pasta = pasta_dados(shared);
                let resultado = match tipo.as_str() {
                    crate::biblioteca::SOL | crate::biblioteca::CONSTRUCAO if nome.trim() == crate::biblioteca::FABRICA => {
                        Err(std::io::Error::other("escolha outro nome (o padrão de fábrica não pode ser substituído)"))
                    }
                    crate::biblioteca::SOL => {
                        // O sol salvo usa os valores da tela (ainda não aplicados), se vieram.
                        let env_tela = crate::padrao::mesclar(self.env.clone(), Some(&serde_json::Value::Object(env)));
                        embutidos::salvar_sol(&pasta, &PresetDeSol::novo(nome.trim(), &self.applied_map, &env_tela))
                    }
                    crate::biblioteca::CONSTRUCAO => {
                        embutidos::salvar_construcao(&pasta, &PresetDeConstrucao::novo(nome.trim(), &self.applied_map))
                    }
                    _ => crate::biblioteca::salvar(
                        &pasta,
                        crate::biblioteca::Preset {
                            formato: 2,
                            tipo: tipo.clone(),
                            nome: nome.clone(),
                            origem: origem.unwrap_or_else(|| "meu".to_owned()),
                            env,
                            partes,
                            init,
                            base,
                        },
                    ),
                };
                match resultado {
                    Ok(_) => self.say(format!("Preset “{}” salvo", nome.trim()), true),
                    Err(erro) => self.say(format!("Não foi possível salvar o preset: {erro}"), false),
                }
            }
            UiCommand::LibraryDelete { tipo, nome } => match crate::biblioteca::apagar(&pasta_dados(shared), &tipo, &nome) {
                Ok(()) => self.say(format!("Preset “{nome}” apagado"), true),
                Err(erro) => self.say(format!("Não foi possível apagar: {erro}"), false),
            },
            UiCommand::LibraryRename { tipo, nome, novo } => match crate::biblioteca::renomear(&pasta_dados(shared), &tipo, &nome, &novo) {
                Ok(()) => self.say(format!("“{nome}” agora se chama “{}”", novo.trim()), true),
                Err(erro) => self.say(format!("Não foi possível renomear: {erro}"), false),
            },
            UiCommand::LibraryDuplicate { tipo, nome, novo } => match crate::biblioteca::duplicar(&pasta_dados(shared), &tipo, &nome, &novo) {
                Ok(()) => self.say(format!("Cópia salva como “{}”", novo.trim()), true),
                Err(erro) => self.say(format!("Não foi possível duplicar: {erro}"), false),
            },
            UiCommand::LibraryOpening { nome } => match crate::biblioteca::marcar_abertura(&pasta_dados(shared), nome.as_deref()) {
                Ok(()) => self.say(
                    match nome {
                        Some(nome) => format!("O programa vai abrir com “{nome}”"),
                        None => "O programa vai abrir com o padrão de fábrica".to_owned(),
                    },
                    true,
                ),
                Err(erro) => self.say(format!("Não foi possível marcar a abertura: {erro}"), false),
            },
            UiCommand::SunPresetSave { name } => {
                let preset = PresetDeSol::novo(&name, &self.applied_map, &self.env);
                match embutidos::salvar_sol(&pasta_dados(shared), &preset) {
                    Ok(arquivo) => self.say(format!("Preset de sol salvo: {arquivo}"), true),
                    Err(erro) => self.say(format!("Não foi possível salvar o sol: {erro}"), false),
                }
            }
            UiCommand::SunPresetLoad { file } => {
                let lido = embutidos::ler_sol(&pasta_dados(shared), &file)
                    .and_then(|preset| preset.malha().map(|malha| (preset, malha)));
                match lido {
                    Ok((preset, malha)) => {
                        let mut mapa = self.applied_map.clone();
                        if !mapa.set_sunlight_values(&malha) {
                            self.say("Preset de sol com tamanho errado", false);
                            return;
                        }
                        if let Some(gravacao) = self.gravacao.as_mut() {
                            let tick = self.world.tick;
                            gravacao.eco(tick, "preset_de_sol", serde_json::json!({ "resumo": format!("sol: {}", preset.nome) }));
                            gravacao.mapa(tick, &mapa, "preset de sol");
                        }
                        self.applied_map = mapa;
                        self.edited_map = self.applied_map.clone();
                        self.world.map = self.applied_map.clone();
                        self.map_history.clear();
                        self.env.sun_intensity = preset.sun_intensity;
                        self.env.sun_basal = preset.sun_basal;
                        self.env.sun_threshold = preset.sun_threshold;
                        self.env = self.env.clone().sanitized();
                        self.world.sun = self.env.sun();
                        self.publish_map(shared);
                        self.env_version += 1;
                        self.say(format!("Sol “{}” aplicado", preset.nome), true);
                    }
                    Err(erro) => self.say(format!("Não foi possível carregar o sol: {erro}"), false),
                }
            }
            UiCommand::SunPresetDelete { file } => {
                match embutidos::apagar(&embutidos::pasta_sol(&pasta_dados(shared)), &file) {
                    Ok(()) => self.say(format!("Preset de sol apagado: {file}"), true),
                    Err(erro) => self.say(format!("Não foi possível apagar: {erro}"), false),
                }
            }
            UiCommand::BuildPresetSave { name } => {
                let preset = PresetDeConstrucao::novo(&name, &self.applied_map);
                match embutidos::salvar_construcao(&pasta_dados(shared), &preset) {
                    Ok(arquivo) => self.say(format!("Preset de construção salvo: {arquivo}"), true),
                    Err(erro) => self.say(format!("Não foi possível salvar a construção: {erro}"), false),
                }
            }
            UiCommand::BuildPresetLoad { file } => {
                let lido = embutidos::ler_construcao(&pasta_dados(shared), &file)
                    .and_then(|preset| preset.paredes().map(|paredes| (preset, paredes)));
                match lido {
                    Ok((preset, paredes)) => {
                        let mut mapa = self.applied_map.clone();
                        if !mapa.set_wall_values(&paredes) {
                            self.say("Preset de construção com tamanho errado", false);
                            return;
                        }
                        if let Some(gravacao) = self.gravacao.as_mut() {
                            let tick = self.world.tick;
                            let diferenca = diferenca_de_mapa(&self.applied_map, &mapa);
                            gravacao.eco(tick, "preset_de_construcao", diferenca);
                            gravacao.mapa(tick, &mapa, "preset de construção");
                        }
                        self.applied_map = mapa;
                        self.edited_map = self.applied_map.clone();
                        self.world.map = self.applied_map.clone();
                        self.map_history.clear();
                        self.publish_map(shared);
                        self.say(format!("Construção “{}” aplicada", preset.nome), true);
                    }
                    Err(erro) => self.say(format!("Não foi possível carregar a construção: {erro}"), false),
                }
            }
            UiCommand::BuildPresetDelete { file } => {
                match embutidos::apagar(&embutidos::pasta_construcao(&pasta_dados(shared)), &file) {
                    Ok(()) => self.say(format!("Preset de construção apagado: {file}"), true),
                    Err(erro) => self.say(format!("Não foi possível apagar: {erro}"), false),
                }
            }
            UiCommand::SpotterPause { on } => {
                self.spotter_pause = on;
                if on {
                    if self.paused {
                        // Não despausa: só aponta para o que já existe.
                        self.paused_by_spotter = false;
                    } else if !self.world.phagocytosis_pulls.is_empty() {
                        self.paused = true;
                        self.paused_by_spotter = true;
                    }
                } else if self.paused_by_spotter {
                    self.paused = false;
                    self.paused_by_spotter = false;
                    set_windows_keep_awake(self.keep_awake);
                }
            }
            UiCommand::RecordMark { text, numero, x, y } => {
                let tick = self.world.tick;
                match (self.gravacao.as_mut(), numero, x, y) {
                    (Some(gravacao), Some(numero), Some(x), Some(y)) => {
                        gravacao.marca_local(tick, numero, x, y);
                        self.say(format!("Flag {numero} posta em ({x:.0}, {y:.0})"), true);
                    }
                    (Some(gravacao), _, _, _) => {
                        gravacao.marca(tick, &text);
                        let numero = gravacao.marcas_feitas;
                        self.say(format!("Flag {numero} no tick {tick}: clique no mapa para dar o lugar (Esc cancela)"), true);
                    }
                    (None, _, _, _) => self.say("Nada está sendo gravado", false),
                }
            }
            UiCommand::UiInput { events } => {
                let tick = self.world.tick;
                if let Some(gravacao) = self.gravacao.as_mut() {
                    for evento in events {
                        gravacao.sis(tick, "entrada", evento);
                    }
                    gravacao.descarregar_sis();
                }
            }
            UiCommand::DeleteIndividual { .. } | UiCommand::WantGenetics => {}
        }
    }

    fn start_recording(&mut self, mode: ModoGravacao, shared: &Shared) {
        if let Some(gravacao) = &self.gravacao {
            let modo = gravacao.modo.rotulo();
            self.say(format!("Já existe uma gravação em andamento ({modo})"), false);
            return;
        }
        let tick = self.world.tick;
        let manifesto = serde_json::json!({
            "programa": "New Gods Unlimited",
            "versao_interface": env!("CARGO_PKG_VERSION"),
            "sistema_operacional": std::env::consts::OS,
            "run_id": self.run_id.to_string(),
            "seed": self.init.seed,
            "init": &self.init,
            "env": &self.env,
            "velocidade": SPEED_MULTIPLIERS[self.speed],
            "pausado": self.paused,
            "threads": self.pool.current_num_threads(),
            "intervalo_telemetria_ticks": self.telemetry_interval,
            "populacao_inicial": self.world.organisms.len(),
            "fitoplancton_inicial": self.world.food.len(),
        });
        match Gravacao::iniciar(&shared.pasta_gravacoes, mode, tick, manifesto, &self.applied_map) {
            Ok(mut gravacao) => {
                let mut amostra = capture_sample(&self.world);
                amostra.reproduction_minimum = self.env.min_repro;
                amostra.tps = self.effective_tps;
                amostra.food_energy = average_phyto_stock(&self.world);
                gravacao.amostra(&amostra);
                let pasta = gravacao.pasta.display().to_string();
                self.gravacao = Some(gravacao);
                self.say(format!("Gravando ({}) em {pasta}", mode.rotulo()), true);
            }
            Err(erro) => self.say(format!("Não foi possível iniciar a gravação: {erro}"), false),
        }
    }

    fn stop_recording(&mut self) {
        let Some(gravacao) = self.gravacao.take() else {
            self.say("Nada está sendo gravado", false);
            return;
        };
        let tick = self.world.tick;
        let estado_final = serde_json::json!({
            "run_id": self.run_id.to_string(),
            "populacao": self.world.organisms.len(),
            "fitoplancton": self.world.food.len(),
            "nascimentos_total": self.world.births_total,
            "mortes_total": self.world.deaths_total,
            "env": &self.env,
        });
        let arvore = lineage_tree_md(&self.world);
        match gravacao.encerrar(tick, estado_final, arvore) {
            Ok(pasta) => self.say(format!("Gravação salva em {}", pasta.display()), true),
            Err(erro) => self.say(format!("Gravação encerrada com erro: {erro}"), false),
        }
    }

    fn begin_stroke(&mut self) {
        if self.map_history.len() > 40 {
            self.map_history.remove(0);
        }
        self.map_history.push(self.edited_map.clone());
    }

    /// Atualiza início e desfecho das fagocitoses em curso (uma vez por lote).
    fn update_spotter(&mut self) {
        let tick = self.world.tick;
        let current: HashSet<(u64, u64)> = self
            .world
            .phagocytosis_pulls
            .iter()
            .map(|pull| (pull.predator_id, pull.prey_id))
            .collect();
        for pair in &current {
            self.spotter_started.entry(*pair).or_insert(tick);
        }
        let finished: Vec<(u64, u64)> = self
            .spotter_started
            .keys()
            .filter(|pair| !current.contains(pair))
            .copied()
            .collect();
        for (predator, prey) in finished {
            self.spotter_started.remove(&(predator, prey));
            let prey_alive = self.world.organisms.iter().find(|organism| organism.id == prey);
            let (x, y) = prey_alive
                .or_else(|| self.world.organisms.iter().find(|organism| organism.id == predator))
                .map(|organism| (organism.position.x, organism.position.y))
                .unwrap_or((0.0, 0.0));
            self.spotter_ended.push(SpotterEnded {
                predator,
                prey,
                x,
                y,
                outcome: if prey_alive.is_some() { "escapou" } else { "capturada" }.to_owned(),
                tick,
            });
        }
        if self.spotter_ended.len() > 12 {
            let excess = self.spotter_ended.len() - 12;
            self.spotter_ended.drain(..excess);
        }
    }

    fn build_frame(&self, publish_hz: f32, light: bool) -> Frame {
        let world = &self.world;
        let mut frame = Frame {
            tick: world.tick,
            population: world.organisms.len(),
            food_count: world.food.len(),
            red_count: world.red_phytoplankton_count(),
            warmup_phyto: if world.warming_up() { world.warmup_phyto_target } else { 0 },
            warmup_cells: world.pending_founders.len(),
            tps: if self.paused { 0.0 } else { self.effective_tps },
            capacity_tps: self.estimated_tps,
            publish_hz,
            paused: self.paused,
            speed: self.speed,
            headless: self.headless,
            run_id: self.run_id,
            epoch: self.epoch,
            births_total: world.births_total,
            deaths_total: world.deaths_total,
            energy_capacity: world.energy_capacity,
            reproduction_minimum: world.reproduction_minimum,
            crowding_pairs: world.crowding.violating_pairs,
            crowding_min: world.crowding.minimum_violation_distance,
            map_version: self.map_version,
            map_dirty: self.map_is_dirty,
            telemetry_interval: self.telemetry_interval,
            threads: self.pool.current_num_threads(),
            threads_requested: self.threads_requested,
            max_threads: max_threads(),
            notice: self.notice.clone(),
            ..Frame::default()
        };
        frame.spotter_pause = self.spotter_pause;
        frame.env_version = self.env_version;
        frame.pressure = self.pressao.info(world.tick, &self.env.pressure_rules(), self.env.pressure_on);
        frame.env = Some(self.env.clone());
        frame.init = Some(self.init.clone());
        frame.spotter_ended = self.spotter_ended.clone();
        frame.spotter = world
            .phagocytosis_pulls
            .iter()
            .map(|pull| SpotterPull {
                predator: pull.predator_id,
                prey: pull.prey_id,
                x: pull.contact.x,
                y: pull.contact.y,
                prey_radius: world
                    .organisms
                    .iter()
                    .find(|organism| organism.id == pull.prey_id)
                    .map(|organism| organism.physical_radius())
                    .unwrap_or(CELL_RADIUS),
                ratio: pull.size_ratio,
                force: pull.force,
                since: self
                    .spotter_started
                    .get(&(pull.predator_id, pull.prey_id))
                    .map(|start| world.tick.saturating_sub(*start))
                    .unwrap_or(0),
            })
            .collect();
        if let Some(gravacao) = &self.gravacao {
            frame.rec_mode = gravacao.modo.chave().to_owned();
            frame.rec_seconds = gravacao.segundos() as f32;
            frame.rec_eco = gravacao.eventos_eco;
            frame.rec_sis = gravacao.eventos_sis;
            frame.rec_marks = gravacao.marcas_feitas;
        }
        if light {
            return frame;
        }
        let count = world.organisms.len();
        frame.ids.reserve(count);
        frame.xs.reserve(count);
        frame.ys.reserve(count);
        frame.radii.reserve(count);
        frame.colors.reserve(count);
        frame.energies.reserve(count);
        frame.ranges.reserve(count);
        frame.crowded.reserve(count);
        for organism in &world.organisms {
            let [r, g, b] = organism.genome.genetic_rgb();
            frame.ids.push(organism.id);
            frame.xs.push(organism.position.x);
            frame.ys.push(organism.position.y);
            frame.radii.push(organism.physical_radius());
            frame.colors.push(((r as u32) << 16) | ((g as u32) << 8) | b as u32);
            frame.energies.push(organism.energy);
            frame.ranges.push(organism.food_sensor_range());
            frame.crowded.push(organism.crowding_violation as u8);
        }
        if let Some(node) = self.lineage_highlight {
            frame.lineage_mask = world
                .organisms
                .iter()
                .map(|organism| (organism.lineage_node == node) as u8)
                .collect();
        }
        frame.food.reserve(world.food.len() * 2);
        frame.food_style.reserve(world.food.len());
        let stock_limit = world.phytoplankton_stock_limit;
        // A lista de fitos está em ordem de id: busca binária, sem montar
        // uma tabela de 10 mil entradas a cada quadro.
        let index_of = |id: u32| -> Option<u32> {
            world.food.binary_search_by_key(&id, |particle| particle.id).ok().map(|index| index as u32)
        };
        for (index, particle) in world.food.iter().enumerate() {
            frame.food.push(particle.position.x);
            frame.food.push(particle.position.y);
            frame.food_style.push(phyto_style(particle, stock_limit));
            frame.food_colony.push(particle.colony);
            frame.food_membrane.push(if particle.node { particle.membrane } else { -1.0 });
            if particle.node && particle.is_burning() {
                frame.food_burning.push(index as u32);
            }
            for link in particle.linked_ids() {
                if *link > particle.id {
                    if let Some(other) = index_of(*link) {
                        frame.food_links.push(index as u32);
                        frame.food_links.push(other);
                    }
                }
            }
        }
        frame.biomass.reserve(world.biomass.len() * 3);
        for item in &world.biomass {
            frame.biomass.push(item.position.x);
            frame.biomass.push(item.position.y);
            frame.biomass.push(item.radius());
            frame.biomass_trapped.push((item.colony != 0) as u8);
        }
        if let Some(display) = self.chem {
            let max = world.pheromones.display_max(display);
            let scale = if max > 0.0 { 255.0 / max } else { 0.0 };
            let mut values = Vec::with_capacity(FIELD_WIDTH * FIELD_HEIGHT);
            for y in 0..FIELD_HEIGHT {
                for x in 0..FIELD_WIDTH {
                    let value = world.pheromones.display_value(display, x, y) * scale;
                    values.push(value.clamp(0.0, 255.0) as u8);
                }
            }
            let mut hue = Vec::new();
            if matches!(display, PheromoneDisplay::Pg) {
                hue.reserve(FIELD_WIDTH * FIELD_HEIGHT);
                for y in 0..FIELD_HEIGHT {
                    for x in 0..FIELD_WIDTH {
                        let moment = world.pheromones.pg_signature_moment(x, y);
                        let angle = moment.y.atan2(moment.x);
                        let turn = (angle + std::f32::consts::PI) / std::f32::consts::TAU;
                        hue.push((turn * 255.0).round().clamp(0.0, 255.0) as u8);
                    }
                }
            }
            frame.chem = Some(ChemLayer {
                width: FIELD_WIDTH,
                height: FIELD_HEIGHT,
                max,
                values,
                hue,
            });
        }
        if let Some(id) = self.selected {
            frame.detail = cell_detail(world, id);
        }
        if self.phyto_panel {
            if let Some(id) = self.phyto_selected {
                frame.phyto = world.phytoplankton_report(id).map(|r| PhytoView {
                    id: r.id,
                    x: r.position.x,
                    y: r.position.y,
                    age_ticks: r.age_ticks,
                    lived: r.lived,
                    projected_life: r.projected_life,
                    projected_here: r.projected_here,
                    stock: r.stock,
                    stock_limit: r.stock_limit,
                    genes: r.genes,
                    fractions: r.fractions,
                    light: r.light,
                    own_energy: r.own_energy,
                    colony: r.colony,
                    colony_size: r.colony_size,
                    red: r.red,
                    alive: true,
                });
            }
            frame.phyto_life = world.phyto_life.cells.iter().flat_map(|cause| cause.iter().copied()).collect();
        }
        if self.colony_panel {
            frame.colonies = world
                .colony_summaries(2)
                .into_iter()
                .take(400)
                .map(|c| ColonyRow {
                    id: c.id,
                    size: c.size,
                    reds: c.reds,
                    membrane: c.membrane,
                    age: c.born_tick.map(|born| world.tick.saturating_sub(born)),
                    reserve: c.reserve,
                    x: c.center.x,
                    y: c.center.y,
                })
                .collect();
            if let Some(id) = self.colony_selected {
                frame.colony = world.colony_report(id).map(|r| ColonyView {
                    id: r.id,
                    age: r.born_tick.map(|born| world.tick.saturating_sub(born)),
                    born_tick: r.born_tick,
                    parent: r.parent,
                    size: r.size,
                    border: r.border,
                    interior: r.interior,
                    reds: r.reds,
                    membrane: r.membrane,
                    stock: r.stock,
                    stock_limit: r.stock_limit,
                    membrane_mean: r.membrane_mean,
                    membrane_min: r.membrane_min,
                    membrane_max: r.membrane_max,
                    membrane_reserve: r.membrane_reserve,
                    cohesion: r.cohesion,
                    burning: r.burning,
                    reserve: r.reserve,
                    x: r.center.x,
                    y: r.center.y,
                    radius: r.radius,
                    cells_inside: r.cells_inside,
                    open_segments: r.open_segments,
                    breaches: r.breaches,
                    genes: r.genes,
                });
            }
        }
        frame
    }

}

/// V13.3.0: ficha do fito observado.
#[derive(Clone, Debug, Default, Serialize)]
pub struct PhytoView {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub age_ticks: u32,
    pub lived: Option<u64>,
    pub projected_life: f32,
    pub projected_here: f32,
    pub stock: f32,
    pub stock_limit: f32,
    pub genes: [u8; 4],
    pub fractions: [f32; 3],
    pub light: f32,
    pub own_energy: f32,
    pub colony: u32,
    pub colony_size: u32,
    pub red: bool,
    pub alive: bool,
}

/// V13.3.0: genoma de fito a partir de quantos bits ligados cada gene tem.
fn phyto_genome_from_genes(genes: [u8; 4]) -> u32 {
    genes.iter().enumerate().fold(0u32, |genome, (index, &bits)| {
        let bits = bits.min(8) as u32;
        let byte = if bits == 0 { 0 } else { (1u32 << bits) - 1 };
        genome | (byte << (index * 8))
    })
}

/// V9.5.0: uma linha da lista de colônias.
#[derive(Clone, Debug, Default, Serialize)]
pub struct ColonyRow {
    pub id: u32,
    pub size: u32,
    pub reds: u32,
    pub membrane: bool,
    /// Ticks de vida (`None` = nasceu antes de o programa abrir este save).
    pub age: Option<u64>,
    pub reserve: f32,
    pub x: f32,
    pub y: f32,
}

/// V9.5.0: painel completo de uma colônia.
#[derive(Clone, Debug, Default, Serialize)]
pub struct ColonyView {
    pub id: u32,
    pub age: Option<u64>,
    pub born_tick: Option<u64>,
    pub parent: u32,
    pub size: u32,
    pub border: u32,
    pub interior: u32,
    pub reds: u32,
    pub membrane: bool,
    pub stock: f32,
    pub stock_limit: f32,
    pub membrane_mean: f32,
    pub membrane_min: f32,
    pub membrane_max: f32,
    pub membrane_reserve: f32,
    pub cohesion: f32,
    pub burning: u32,
    pub reserve: f32,
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub cells_inside: u32,
    pub open_segments: u32,
    pub breaches: u32,
    pub genes: [f32; 4],
}

fn worker(
    env: EnvSettings,
    init: InitSettings,
    map: MapDefinition,
    commands: mpsc::Receiver<Command>,
    shared: Arc<Shared>,
) {
    let founder = founder_genome(&init.neural, &shared).unwrap_or_else(baseline_genome);
    let world = make_world(&init, &env, &map, &founder);
    let flow = env.flow_field(init.seed());
    let mut state = WorkerState {
        pressao: pressao::Pressao::new(0),
        run_id: init.seed(),
        env,
        init,
        world,
        flow,
        applied_map: map.clone(),
        edited_map: map,
        map_history: Vec::new(),
        map_version: 1,
        map_is_dirty: false,
        paused: false,
        keep_awake: true,
        headless: false,
        speed: 0,
        selected: None,
        lineage_highlight: None,
        colony_panel: false,
        colony_selected: None,
        phyto_panel: false,
        phyto_selected: None,
        phyto_last: None,
        chem: None,
        epoch: 0,
        notice: Notice::default(),
        estimated_tps: 1_000.0,
        effective_tps: 0.0,
        rate_window_started: Instant::now(),
        rate_window_ticks: 0,
        last_telemetry_tick: 0,
        telemetry_interval: DEFAULT_TELEMETRY_INTERVAL_TICKS,
        // V6.0.5: padrão = núcleos da máquina (até 8). Com o fitoplâncton o
        // tick passou de ~1 ms e as etapas das colônias rendem 1,5–1,6× em
        // paralelo, com o mesmo estado da run em 1 thread. O seletor da
        // Sessão continua trocando.
        pool: Arc::new(build_pool(default_threads()).expect("pool de threads do motor")),
        threads_requested: default_threads(),
        gravacao: None,
        lin_dominant: 0,
        lin_sweep: false,
        env_version: 1,
        spotter_pause: false,
        paused_by_spotter: false,
        spotter_started: HashMap::new(),
        spotter_ended: Vec::new(),
    };
    set_windows_keep_awake(true);
    state.reset_telemetry(&shared);
    state.publish_map(&shared);
    let mut last_publish = Instant::now() - Duration::from_secs(1);
    let mut last_genetics = Instant::now() - Duration::from_secs(10);
    let mut stroke_open = false;
    let mut last_stroke = Instant::now();

    loop {
        let mut force_publish = false;
        while let Ok(Command::Ui(command)) = commands.try_recv() {
            if matches!(command, UiCommand::MapStroke { .. } | UiCommand::MapSunPaint { .. }) {
                // Uma pincelada contínua vira um único passo de desfazer.
                if !stroke_open || last_stroke.elapsed() > Duration::from_millis(400) {
                    state.begin_stroke();
                    stroke_open = true;
                }
                last_stroke = Instant::now();
            } else {
                stroke_open = false;
            }
            state.handle(command, &shared);
            force_publish = true;
        }

        // Relatório genético: só é calculado enquanto a interface pede.
        let wanted = shared.genetics_wanted_at.load(Ordering::Relaxed);
        let now_ms = shared.started.elapsed().as_millis() as u64;
        if wanted > 0
            && now_ms.saturating_sub(wanted) < 3_000
            && last_genetics.elapsed() >= Duration::from_millis(1_500)
        {
            let report = genetics_report(&state.world);
            if let Ok(mut genetics) = shared.genetics.lock() {
                *genetics = Some(Arc::new(report));
            }
            last_genetics = Instant::now();
        }

        let publish_hz = target_publish_hz(state.speed);

        if state.paused {
            if force_publish || last_publish.elapsed() >= Duration::from_millis(100) {
                let mut frame = state.build_frame(publish_hz, state.headless);
                frame.bank_version = shared.bank_version.load(Ordering::Relaxed);
                if let Ok(mut target) = shared.frame.lock() {
                    *target = Arc::new(frame);
                }
                last_publish = Instant::now();
            }
            // Ao retomar, a medição recomeça do zero: a pausa não conta.
            state.effective_tps = 0.0;
            state.rate_window_started = Instant::now();
            state.rate_window_ticks = 0;
            thread::sleep(Duration::from_millis(4));
            continue;
        }

        let requested_tps = 10.0 * SPEED_MULTIPLIERS[state.speed];
        // V6.0.7: no pré-aquecimento só há fito: roda em velocidade máxima.
        let warming = state.world.warming_up();
        let batch = if state.headless || warming || requested_tps > state.estimated_tps {
            (state.estimated_tps * 0.008).round().clamp(64.0, 8_192.0) as u32
        } else {
            (requested_tps / publish_hz).ceil().max(1.0) as u32
        };
        // V13.3.0: fito observado. Se ele morreu, segue o mais perto de onde
        // ele estava (como a célula segue um filho).
        if state.phyto_panel {
            let found = state.phyto_selected.and_then(|id| state.world.food.iter().find(|particle| particle.id == id).map(|particle| particle.position));
            match (found, state.phyto_last) {
                (Some(position), _) => state.phyto_last = Some(position),
                (None, Some(last)) => {
                    state.phyto_selected = state.world.nearest_phytoplankton(last, 400.0);
                }
                (None, None) => {}
            }
        }
        let started = Instant::now();
        // O lote inteiro roda dentro do pool do motor: as etapas paralelas do
        // tick usam essas threads sem trocar de thread a cada tick.
        let pool = Arc::clone(&state.pool);
        let mut ticks_done = 0u32;
        pool.install(|| for _ in 0..batch {
            ticks_done += 1;
            // V8.0.3: sem abiogênese enquanto o protocolo mantém o sol desligado.
            let emission = if state.pressao.sol_desligado { 0.0 } else { state.env.emission };
            state.world.tick(
                &state.flow,
                emission,
                emission,
                state.env.lifetime,
                state.env.food_energy,
                state.env.mental,
                state.env.min_repro,
                state.env.limit,
            );
            // V6.0.7: os fundadores entraram; o resto do lote volta à
            // velocidade escolhida.
            if warming && !state.world.warming_up() {
                if let Some(gravacao) = state.gravacao.as_mut() {
                    let cells = state.world.organisms.len();
                    let phyto = state.world.food.len();
                    gravacao.eco(
                        state.world.tick,
                        "pre_aquecimento_concluido",
                        serde_json::json!({
                            "resumo": format!("{cells} células entraram com {phyto} fitos no mapa"),
                            "celulas": cells,
                            "fitos": phyto,
                        }),
                    );
                }
                break;
            }
            // V10.1.0: Estações (o sol segue a onda; atualiza a cada 25 ticks).
            if state.env.pressure_wave_on && state.world.tick % 25 == 0 {
                state.world.sun.intensity = state.env.wave_intensity(state.world.tick);
            }
            if state.world.tick % pressao::AMOSTRA_TICKS == 0 {
                state.passo_pressao();
            }
            if state.world.tick.saturating_sub(state.last_telemetry_tick) >= state.telemetry_interval {
                if let Ok(mut log) = shared.telemetry.lock() {
                    let mut sample = capture_sample(&state.world);
                    sample.reproduction_minimum = state.env.min_repro;
                    sample.tps = state.effective_tps;
                    sample.food_energy = average_phyto_stock(&state.world);
                    if let Some(gravacao) = state.gravacao.as_mut() {
                        gravacao.amostra(&sample);
                        // V10.0.4: troca de nó dominante e varreduras.
                        let top = sample.lin_ids[0];
                        let share = sample.lin_alive[0] as f32 / sample.population.max(1) as f32;
                        let code = |id: u32| state.world.genealogy.nodes.get(&id).map(|node| node.code()).unwrap_or_else(|| format!("?{id}"));
                        if top != 0 && top != state.lin_dominant && share >= 0.25 {
                            gravacao.eco(
                                state.world.tick,
                                "linhagem_dominante",
                                serde_json::json!({ "resumo": format!("nó #{} passa a ser o maior ({:.0}% da população)", code(top), share * 100.0), "no": top, "fatia": share }),
                            );
                            state.lin_dominant = top;
                        }
                        if share >= 0.9 && !state.lin_sweep {
                            gravacao.eco(
                                state.world.tick,
                                "varredura",
                                serde_json::json!({ "resumo": format!("nó #{} com {:.0}% da população: risco de clone", code(top), share * 100.0), "no": top, "fatia": share }),
                            );
                            state.lin_sweep = true;
                        } else if share < 0.8 && state.lin_sweep {
                            gravacao.eco(
                                state.world.tick,
                                "varredura_fim",
                                serde_json::json!({ "resumo": format!("o maior nó caiu para {:.0}%", share * 100.0), "fatia": share }),
                            );
                            state.lin_sweep = false;
                        }
                    }
                    if log.1.len() >= MAX_TELEMETRY_SAMPLES {
                        // Mantém a série inteira com metade da resolução.
                        let kept: Vec<Sample> = log.1.iter().copied().step_by(2).collect();
                        log.1 = kept;
                    }
                    if let Ok(mut legend) = shared.lineage_legend.lock() {
                        remember_legend(&mut legend, &state.world, &sample.lin_ids);
                    }
                    log.1.push(sample);
                }
                state.last_telemetry_tick = state.world.tick;
            }
            // Behavior Spotter: para no tick exato em que há fagocitose.
            if state.spotter_pause && !state.world.phagocytosis_pulls.is_empty() {
                state.paused = true;
                state.paused_by_spotter = true;
                break;
            }
        });
        let batch = ticks_done.max(1);
        state.update_spotter();
        if state.paused_by_spotter && state.paused {
            force_publish = true;
        }
        let elapsed = started.elapsed().as_secs_f32().max(0.000_001);
        let observed_tps = batch as f32 / elapsed;
        state.estimated_tps = state.estimated_tps * 0.85 + observed_tps * 0.15;
        // A velocidade real inclui as pausas do limitador e a publicação.
        state.rate_window_ticks += batch as u64;
        let window = state.rate_window_started.elapsed().as_secs_f32();
        if window >= 0.5 {
            let measured = state.rate_window_ticks as f32 / window;
            state.effective_tps = if state.effective_tps > 0.0 {
                state.effective_tps * 0.5 + measured * 0.5
            } else {
                measured
            };
            state.rate_window_started = Instant::now();
            state.rate_window_ticks = 0;
        }

        let interval = if state.headless {
            0.25
        } else {
            1.0 / publish_hz
        };
        if force_publish || last_publish.elapsed().as_secs_f32() >= interval {
            let mut frame =
                state.build_frame(if state.headless { 0.0 } else { publish_hz }, state.headless);
            frame.bank_version = shared.bank_version.load(Ordering::Relaxed);
            if let Ok(mut target) = shared.frame.lock() {
                *target = Arc::new(frame);
            }
            last_publish = Instant::now();
        }

        if !state.headless && requested_tps < observed_tps {
            let desired_seconds = batch as f32 / requested_tps;
            let remaining = desired_seconds - elapsed;
            if remaining > 0.000_5 {
                thread::sleep(Duration::from_secs_f32(remaining.min(0.25)));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Leituras derivadas do mundo
// ---------------------------------------------------------------------------

fn cell_detail(world: &World, id: u64) -> Option<CellDetail> {
    let organism = world.organisms.iter().find(|organism| organism.id == id)?;
    let similar = world.most_similar_living_cell(id);
    let slots = (0..SLOT_COUNT)
        .map(|slot| organism.brain.slot_value(slot))
        .collect();
    let active = (0..SLOT_COUNT)
        .map(|slot| slot < INTERNAL_START || organism.genome.neural_slot_is_active(slot))
        .collect();
    let wires = organism
        .brain
        .visual_connections()
        .map(|(connection, signal)| {
            [
                connection.source as f32,
                connection.destination as f32,
                connection.weight,
                signal,
            ]
        })
        .collect();
    Some(CellDetail {
        id,
        energy: organism.energy,
        capacity: world.energy_capacity,
        age: organism.age_ticks,
        max_age: organism.maximum_age_ticks(),
        generation: organism.generation,
        children: organism.children_produced,
        radius: organism.physical_radius(),
        sensor_range: organism.food_sensor_range(),
        sensor_cost: organism.food_sensor_energy_cost(),
        connections: organism.brain.connection_count(),
        active_nodes: organism.brain.active_node_count(),
        color: organism.genome.genetic_hex(),
        similar_id: similar.map(|(other, _)| other),
        similar: similar.map(|(_, value)| value),
        slots,
        active,
        wires,
        genome: organism.genome.binary_string(),
        genome_map: genome_map(&organism.genome, Some(organism.maximum_age_ticks())),
        family: family_of(world, organism),
    })
}

/// V10.0.2: mãe, avó, filhos vivos, nó da árvore e o que mudou em relação à mãe.
fn family_of(world: &World, organism: &new_gods_unlimited::simulation::world::Organism) -> Family {
    let alive = |id: u64| id != 0 && world.organisms.iter().any(|other| other.id == id);
    let node = world.genealogy.nodes.get(&organism.lineage_node);
    let root = node.and_then(|node| {
        world
            .genealogy
            .nodes
            .values()
            .find(|candidate| candidate.lineage == node.lineage && candidate.sequence == 0)
    });
    let parent_wiring = node
        .and_then(|node| node.parent)
        .and_then(|parent| world.genealogy.nodes.get(&parent))
        .map(|parent| parent.wiring.clone())
        .unwrap_or_default();
    let mut children_alive: Vec<u64> = world
        .organisms
        .iter()
        .filter(|other| other.parent_id == organism.id)
        .map(|other| other.id)
        .collect();
    children_alive.sort_unstable();
    let heritage = organism.birth_recorded
        .then(|| heritage_of(organism))
        .flatten();
    Family {
        parent_id: (organism.parent_id != 0).then_some(organism.parent_id),
        parent_alive: alive(organism.parent_id),
        grandparent_id: (organism.grandparent_id != 0).then_some(organism.grandparent_id),
        grandparent_alive: alive(organism.grandparent_id),
        birth_tick: organism.birth_tick,
        node_id: node.map(|node| node.id),
        node_code: node.map(|node| node.code()).unwrap_or_default(),
        node_name_gained: node
            .map(|node| {
                node.wiring
                    .iter()
                    .filter(|wire| node.parent.is_some() && !parent_wiring.contains(wire))
                    .map(|wire| [wire.0 as i32, wire.1 as i32, wire.2 as i32])
                    .collect()
            })
            .unwrap_or_default(),
        node_generations: node.map(|node| node.generations()).unwrap_or(0),
        lineage: node.map(|node| node.lineage).unwrap_or(0),
        lineage_opened_tick: root.map(|root| root.opened_tick).unwrap_or(0),
        children_alive: children_alive.into_iter().take(12).collect(),
        heritage,
    }
}

/// Reconstrói a mãe (filha com os bits do nascimento trocados de volta) e
/// compara o que funciona: ligações, pesos, genes dos neurônios, longevidade.
fn heritage_of(organism: &new_gods_unlimited::simulation::world::Organism) -> Option<Heritage> {
    use new_gods_unlimited::simulation::genealogy::wiring_of;
    let child = &organism.genome;
    let flips = organism.birth_flips.len();
    let mother = child.with_flipped_bits(&organism.birth_flips);
    let mut items: Vec<DriftInfo> = Vec::new();
    let mother_connections = mother.decode_connections();
    let child_connections = child.decode_connections();
    let mother_wiring = wiring_of(&mother_connections);
    let child_wiring = wiring_of(&child_connections);
    for wire in &child_wiring {
        if !mother_wiring.contains(wire) {
            items.push(DriftInfo { kind: "+".into(), a: wire.0 as usize, b: wire.1 as usize, from: wire.2 as f32, to: 0.0 });
        }
    }
    for wire in &mother_wiring {
        if !child_wiring.contains(wire) {
            items.push(DriftInfo { kind: "-".into(), a: wire.0 as usize, b: wire.1 as usize, from: wire.2 as f32, to: 0.0 });
        }
    }
    let sum = |connections: &[new_gods_unlimited::simulation::brain::DecodedConnection]| {
        let mut map: HashMap<(usize, usize), f32> = HashMap::new();
        for connection in connections {
            *map.entry((connection.source, connection.destination)).or_insert(0.0) += connection.weight;
        }
        map
    };
    let (before, after) = (sum(&mother_connections), sum(&child_connections));
    let mut weights: Vec<_> = after
        .iter()
        .filter_map(|(key, to)| before.get(key).map(|from| (*key, *from, *to)))
        .filter(|(_, from, to)| (to - from).abs() > 1e-4 && from.signum() == to.signum())
        .collect();
    weights.sort_by_key(|(key, _, _)| *key);
    for ((a, b), from, to) in weights {
        items.push(DriftInfo { kind: "w".into(), a, b, from, to });
    }
    let live = child.neural_node_activity();
    let (mother_params, child_params) = (mother.neuron_params(), child.neuron_params());
    for node in 0..NEURAL_NODE_COUNT {
        if !live[node] {
            continue;
        }
        let (m, c) = (mother_params[node], child_params[node]);
        for (kind, from, to) in [("L", m.threshold, c.threshold), ("k", m.slope, c.slope), ("b", m.bias, c.bias)] {
            if (to - from).abs() > 1e-4 {
                items.push(DriftInfo { kind: kind.into(), a: INTERNAL_START + node, b: 0, from, to });
            }
        }
    }
    if mother.longevity_allele() != child.longevity_allele() {
        let life = |genome: &Genome| {
            new_gods_unlimited::simulation::world::LongevityGene::from_allele(genome.longevity_allele())
                .maximum_age_ticks() as f32
        };
        items.push(DriftInfo { kind: "vida".into(), a: 0, b: 0, from: life(&mother), to: life(child) });
    }
    let silent = flips.saturating_sub(items.len());
    Some(Heritage {
        flips,
        capped: flips >= 64,
        same: 1.0 - flips as f32 / GENOME_BIT_COUNT as f32,
        items,
        silent,
    })
}

const SLOT_LABELS: [&str; SLOT_COUNT] = [
    "V<", "V>", "V^", "Vv", "Cx", "Cy", "En", "+1", "Ct", "PG", "PGx", "PGy", "P1", "P1x", "P1y",
    "P2", "P2x", "P2y", "P3", "P3x", "P3y", "Fx", "Fy", "PF", "PFx", "PFy", "Id", "Mb", "Lz", "Lzx", "Lzy", "I0", "I1", "I2", "I3",
    "I4", "I5", "I6", "I7", "I8", "I9", "I10", "I11", "I12", "I13", "I14", "I15", "T1", "T2", "T3",
    "←", "→", "↑", "↓", "Rep", "Fag", "EG", "E1", "E2", "E3", "Doar", "Qm",
];

/// V10.0.4: a árvore em texto para o RESUMO.md: nós com vivas e os
/// ancestrais deles, recuados por profundidade.
fn lineage_tree_md(world: &World) -> String {
    let genealogy = &world.genealogy;
    let population = world.organisms.len().max(1) as f32;
    let mut alive: HashMap<u32, u32> = HashMap::new();
    for organism in &world.organisms {
        *alive.entry(organism.lineage_node).or_insert(0) += 1;
    }
    let mut keep: HashSet<u32> = HashSet::new();
    for (&id, _) in alive.iter().filter(|(id, _)| genealogy.nodes.contains_key(id)) {
        let mut current = Some(id);
        while let Some(node_id) = current {
            if !keep.insert(node_id) {
                break;
            }
            current = genealogy.nodes.get(&node_id).and_then(|node| node.parent);
        }
    }
    let mut children: HashMap<Option<u32>, Vec<u32>> = HashMap::new();
    for node in genealogy.nodes.values().filter(|node| keep.contains(&node.id)) {
        let parent = node.parent.filter(|parent| keep.contains(parent));
        children.entry(parent).or_default().push(node.id);
    }
    let mut md = String::from("\n\n## Árvore de linhagens (fim da gravação)\n\n");
    if keep.is_empty() {
        md.push_str("Sem células vivas.\n");
        return md;
    }
    md.push_str(&format!(
        "Nó = trecho com a mesma amarração (ligações que funcionam). {} nós na árvore, {} nós pequenos extintos podados. Sensibilidade: {} ligação(ões).\n\n",
        genealogy.nodes.len(),
        genealogy.pruned_total,
        genealogy.sensitivity
    ));
    let mut stack: Vec<(u32, usize)> = children
        .get(&None)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .rev()
        .map(|id| (id, 0))
        .collect();
    let mut lines = 0;
    while let Some((id, depth)) = stack.pop() {
        let Some(node) = genealogy.nodes.get(&id) else { continue };
        let parent_wiring = node.parent.and_then(|parent| genealogy.nodes.get(&parent)).map(|parent| parent.wiring.clone()).unwrap_or_default();
        let mut invented: Vec<String> = node
            .wiring
            .iter()
            .filter(|wire| node.parent.is_some() && !parent_wiring.contains(wire))
            .map(|wire| format!("+{}→{}{}", slot_label(wire.0 as usize), slot_label(wire.1 as usize), if wire.2 < 0 { " (−)" } else { "" }))
            .collect();
        invented.extend(
            parent_wiring
                .iter()
                .filter(|wire| !node.wiring.contains(wire))
                .map(|wire| format!("−{}→{}", slot_label(wire.0 as usize), slot_label(wire.1 as usize))),
        );
        let name = if node.parent.is_none() { "fundador".to_owned() } else if invented.is_empty() { "mesma fiação".to_owned() } else { invented.join(" · ") };
        let count = alive.get(&id).copied().unwrap_or(0);
        let state = if count > 0 { format!("{} vivas ({:.0}%)", count, count as f32 / population * 100.0) } else { "sem vivas".to_owned() };
        md.push_str(&format!(
            "{}- **#{}** · {} · {} gerações nessa amarração · {} · aberto no tick {}\n",
            "  ".repeat(depth.min(12)),
            node.code(),
            name,
            node.generations(),
            state,
            node.opened_tick
        ));
        lines += 1;
        if lines >= 120 {
            md.push_str("- … (árvore cortada em 120 linhas)\n");
            break;
        }
        let mut kids = children.get(&Some(id)).cloned().unwrap_or_default();
        kids.sort_by_key(|kid| std::cmp::Reverse(alive.get(kid).copied().unwrap_or(0)));
        for kid in kids.into_iter().rev() {
            stack.push((kid, depth + 1));
        }
    }
    md
}

fn slot_label(slot: usize) -> String {
    SLOT_LABELS
        .get(slot)
        .map(|label| (*label).to_owned())
        .unwrap_or_else(|| format!("#{slot}"))
}

fn bits_value(bits: &str) -> u32 {
    bits.chars().fold(0, |value, bit| (value << 1) | (bit == '1') as u32)
}

/// Decodifica o genoma em trechos legíveis. As posições seguem `genome.rs`:
/// 64 registros de 19 bits (0–1215), canais químicos nos 9 bits finais desse
/// bloco (1207–1215, sobrepostos ao registro 63), alelo de alcance (1216–1220),
/// atividade dos 30 nós (1221–1250) e 5 bits de reserva no último byte.
fn genome_map(genome: &Genome, max_age: Option<u64>) -> GenomeMap {
    let bits = genome.binary_string();
    let slice = |start: usize, length: usize| -> String {
        bits.get(start..(start + length).min(bits.len()))
            .unwrap_or("")
            .to_owned()
    };
    let neural_bits = CONNECTION_RECORDS * BITS_PER_RECORD;
    // V9.0.0 (A4): canais em região própria, no fim do genoma.
    let channel_start = CHANNEL_REGION_OFFSET;
    let allele_start = neural_bits;
    let activity_start = allele_start + 5;
    let activity_length = NEURAL_NODE_COUNT;
    let reserve_start = activity_start + activity_length;

    let mut records = Vec::with_capacity(CONNECTION_RECORDS);
    for index in 0..CONNECTION_RECORDS {
        let start = index * BITS_PER_RECORD;
        let record_bits = slice(start, BITS_PER_RECORD);
        let source = bits_value(&record_bits[0..6]) as usize;
        let destination = bits_value(&record_bits[6..12]) as usize;
        let raw_weight = bits_value(&record_bits[12..18]) as i32;
        let weight_steps = if raw_weight & 0b10_0000 != 0 { raw_weight - 64 } else { raw_weight };
        let active = &record_bits[18..19] == "1";
        let legal = source < MOTOR_START && (INTERNAL_START..SLOT_COUNT).contains(&destination);
        let nodes_on = legal
            && genome.neural_slot_is_active(destination)
            && (source < INTERNAL_START || genome.neural_slot_is_active(source));
        records.push(GenomeRecord {
            index,
            start,
            bits: record_bits,
            source,
            destination,
            weight: weight_steps as f32 / 8.0,
            active,
            legal,
            effective: active && nodes_on,
        });
    }
    let active_records = records.iter().filter(|record| record.active).count();
    let effective_records = records.iter().filter(|record| record.effective).count();

    let channels = genome.pheromone_channels();
    let channel_bits = slice(channel_start, 9);
    let raw_channels = [
        bits_value(&channel_bits[0..3]),
        bits_value(&channel_bits[3..6]),
        bits_value(&channel_bits[6..9]),
    ];
    let normalized = raw_channels
        .iter()
        .zip(channels.iter())
        .any(|(raw, channel)| *raw != *channel as u32);

    let allele_bits = slice(allele_start, 5);
    let activity_bits = slice(activity_start, activity_length);
    // V9.0.0: os bits de atividade viraram vestígio (sempre 1). Quem
    // funciona é decidido pela fiação: nó num caminho de sensor até motor.
    let live = genome.live_nodes();
    let active_nodes = live.iter().filter(|on| **on).count();
    let live_names: Vec<String> = (0..live.len())
        .filter(|index| live[*index])
        .map(|index| {
            let slot = if index < MOTOR_START - INTERNAL_START {
                INTERNAL_START + index
            } else {
                MOTOR_START + index - (MOTOR_START - INTERNAL_START)
            };
            slot_label(slot)
        })
        .collect();

    let reserve = slice(reserve_start, MUTATOR_OFFSET - reserve_start);
    // A1: mutadores ativos, em palavras.
    let mutators = genome.mutators();
    let mutator_bits = slice(MUTATOR_OFFSET, MUTATOR_COUNT * MUTATOR_BITS);
    let describe = |target: MutatorTarget| -> String {
        match target {
            MutatorTarget::Global => "genoma inteiro".to_owned(),
            MutatorTarget::Region(region) => format!("região {}", MUTATOR_REGION_NAMES[region]),
            MutatorTarget::Record(record) => format!("registro {record}"),
            MutatorTarget::Field(record, field) => format!("{} do registro {record}", FIELD_NAMES[field]),
        }
    };
    let mutator_list: Vec<String> = mutators
        .iter()
        .map(|mutator| {
            format!(
                "M{} → {} ×{}",
                mutator.index,
                describe(mutator.target),
                if mutator.level == 0 { "0 (congela)".to_owned() } else { format!("{:.2}", mutator.factor) }
            )
        })
        .collect();

    let mut sections = vec![
        GenomeSection {
            key: "fiacao".to_owned(),
            name: "Fiação neural".to_owned(),
            start: 0,
            length: neural_bits,
            bits: String::new(),
            summary: format!(
                "64 registros de 19 bits · {active_records} com o bit ativo · {effective_records} entram no cérebro"
            ),
            note: "Cada registro: origem (6 bits), destino (6), peso (6, de −4 a +3,875) e ativo (1). Veja a tabela de registros.".to_owned(),
        },
        GenomeSection {
            key: "canais".to_owned(),
            name: "Canais químicos de P1, P2 e P3".to_owned(),
            start: channel_start,
            length: 9,
            bits: channel_bits.clone(),
            summary: format!(
                "P1 = C{} · P2 = C{} · P3 = C{}",
                channels[0], channels[1], channels[2]
            ),
            note: format!(
                "Três grupos de 3 bits ({}, {}, {}). Desde a V9 têm região própria no fim do genoma (antes ficavam dentro do registro 63).{}",
                raw_channels[0],
                raw_channels[1],
                raw_channels[2],
                if normalized {
                    " Houve repetição de canal: o motor avançou para o próximo canal livre, para P1, P2 e P3 serem diferentes."
                } else {
                    ""
                }
            ),
        },
        GenomeSection {
            key: "alcance".to_owned(),
            name: "Alelo do alcance visual".to_owned(),
            start: allele_start,
            length: 5,
            bits: allele_bits.clone(),
            summary: format!(
                "alelo {} de 31 · alcance-base {:.0} u",
                bits_value(&allele_bits),
                genome.food_sensor_range()
            ),
            note: "16 é o padrão (240 u). O corpo maior amplia o alcance efetivo.".to_owned(),
        },
        GenomeSection {
            key: "atividade".to_owned(),
            name: "Atividade dos nós (vestígio desde a V9)".to_owned(),
            start: activity_start,
            length: activity_length,
            bits: activity_bits,
            summary: format!("{active_nodes} de {activity_length} nós funcionando pela fiação"),
            note: if live_names.is_empty() {
                "Desde a V9 estes bits não decidem nada (ficam em 1 e não mutam). Um nó funciona quando está num caminho de sensor até motor. Nenhum funciona.".to_owned()
            } else {
                format!(
                    "Desde a V9 estes bits não decidem nada (ficam em 1 e não mutam). Um nó funciona quando está num caminho de sensor até motor. Funcionando: {}.",
                    live_names.join(", ")
                )
            },
        },
        GenomeSection {
            key: "reserva".to_owned(),
            name: "Reserva".to_owned(),
            start: reserve_start,
            length: reserve.len(),
            bits: reserve,
            summary: "não usada".to_owned(),
            note: "Bits livres para regras futuras; não mutam.".to_owned(),
        },
        GenomeSection {
            key: "mutadores".to_owned(),
            name: "Mutadores (mutação da mutação)".to_owned(),
            start: MUTATOR_OFFSET,
            length: MUTATOR_COUNT * MUTATOR_BITS,
            bits: mutator_bits,
            summary: format!("{} de {MUTATOR_COUNT} ativos", mutators.len()),
            note: if mutator_list.is_empty() {
                "24 genes de 16 bits: ativo, tipo (geral, região, registro ou campo), endereço, campo e nível (0 congela; 8 = 1×; 15 = 8×). Nenhum ativo: toda a mutação está na taxa-base (1 em 1.024 por bit).".to_owned()
            } else {
                format!(
                    "24 genes de 16 bits: ativo, tipo, endereço, campo e nível (0 congela; 8 = 1×; 15 = 8×). Camadas multiplicam. Ativos: {}.",
                    mutator_list.join(" · ")
                )
            },
        },
    ];
    // V9.1.0 (A2): genes dos neurônios, em palavras (só os que não são neutros).
    let params = genome.neuron_params();
    let tuned: Vec<String> = params
        .iter()
        .enumerate()
        .filter(|(_, p)| p.threshold > 0.004 || p.bias.abs() > 0.02 || (p.slope - 1.0).abs() > 0.02)
        .map(|(node, p)| {
            let slot = if node < MOTOR_START - INTERNAL_START {
                INTERNAL_START + node
            } else {
                MOTOR_START + node - (MOTOR_START - INTERNAL_START)
            };
            format!("{} L {:.2} · b {:+.2} · k {:.2}", slot_label(slot), p.threshold, p.bias, p.slope)
        })
        .collect();
    sections.push(GenomeSection {
        key: "neuronios".to_owned(),
        name: "Genes dos neurônios (viés, inclinação, limiar)".to_owned(),
        start: NEURON_GENE_OFFSET,
        length: NEURON_GENE_BITS,
        bits: slice(NEURON_GENE_OFFSET, NEURON_GENE_BITS),
        summary: format!("{} de 31 nós fora do neutro", tuned.len()),
        note: if tuned.is_empty() {
            "3 bytes por nó (I0–I15, T1–T3, os 12 motores): viés (−4 a +4), inclinação (0,25 a 4) e limiar (0 a 0,95). Abaixo do limiar o nó não age nem custa; acima, a força vai de 0 a 1. Todos neutros.".to_owned()
        } else {
            format!("3 bytes por nó: viés, inclinação e limiar. Abaixo do limiar o nó não age nem custa. Fora do neutro: {}.", tuned.join(" · "))
        },
    });
    sections.push(GenomeSection {
        key: "longevidade".to_owned(),
        name: "Longevidade (dentro do genoma desde a V9.1)".to_owned(),
        start: LONGEVITY_OFFSET,
        length: LONGEVITY_BITS,
        bits: slice(LONGEVITY_OFFSET, LONGEVITY_BITS),
        summary: match max_age {
            Some(max_age) => format!("alelo {} · idade máxima {max_age} ticks", genome.longevity_allele()),
            None => format!("alelo {}", genome.longevity_allele()),
        },
        note: "16 bits: de 1.000 a 11.000 ticks. Entra na cor, no PG e na semelhança, e muta com o genoma (1/64 por nascimento na taxa-base; os mutadores regulam).".to_owned(),
    });
    GenomeMap {
        total_bits: GENOME_BIT_COUNT,
        channels,
        sections,
        records,
    }
}

fn ones_per_bit(world: &World) -> Vec<u32> {
    let mut ones = vec![0u32; GENOME_BIT_COUNT];
    for organism in &world.organisms {
        for (byte_index, byte) in organism.genome.bytes().iter().enumerate() {
            for bit_in_byte in 0..8 {
                let bit_index = byte_index * 8 + bit_in_byte;
                if bit_index >= GENOME_BIT_COUNT {
                    continue;
                }
                ones[bit_index] += ((byte >> (7 - bit_in_byte)) & 1) as u32;
            }
        }
    }
    ones
}

fn binary_entropy(probability: f32) -> f32 {
    if probability <= 0.0 || probability >= 1.0 {
        0.0
    } else {
        -probability * probability.log2() - (1.0 - probability) * (1.0 - probability).log2()
    }
}

/// Cor do fito pela mistura dos genes: verde (estoque, fotossintetizante),
/// marrom (membrana, cascudo) e amarelo (coesão, "alfinete").
fn phyto_style(particle: &Phytoplankton, stock_limit: f32) -> u32 {
    let full = (particle.fullness(stock_limit) * 255.0) as u32;
    // V9.0.0: fito vermelho (Doomsday Protocol).
    if particle.red {
        return (full << 24) | (220 << 16) | (38 << 8) | 38;
    }
    let [e, m, c] = particle.channel_fractions();
    let r = (e * 47.0 + m * 140.0 + c * 230.0).clamp(0.0, 255.0) as u32;
    let g = (e * 178.0 + m * 92.0 + c * 200.0).clamp(0.0, 255.0) as u32;
    let b = (e * 79.0 + m * 45.0 + c * 50.0).clamp(0.0, 255.0) as u32;
    (full << 24) | (r << 16) | (g << 8) | b
}

/// V6.0.3: energia média que um fito tem guardada (o que vale para quem come).
fn average_phyto_stock(world: &World) -> f32 {
    if world.food.is_empty() {
        return 0.0;
    }
    world.food.iter().map(|particle| particle.stock).sum::<f32>() / world.food.len() as f32
}

/// V10.0.3: guarda código e cor dos nós do rio (continua valendo depois que
/// o nó some da árvore).
fn remember_legend(legend: &mut HashMap<u32, LegendEntry>, world: &World, ids: &[u32]) {
    for id in ids.iter().copied().filter(|id| *id != 0) {
        if legend.contains_key(&id) {
            continue;
        }
        if let Some(node) = world.genealogy.nodes.get(&id) {
            legend.insert(id, LegendEntry { id, code: node.code(), color: node.founder_genome.genetic_hex() });
        }
    }
}

fn log_first_ids(world: &World) -> [u32; 8] {
    capture_sample(world).lin_ids
}

fn capture_sample(world: &World) -> Sample {
    let population = world.organisms.len();
    let (lin_ids, lin_alive) = {
        let mut counts: HashMap<u32, u32> = HashMap::new();
        for organism in &world.organisms {
            *counts.entry(organism.lineage_node).or_insert(0) += 1;
        }
        let mut ranked: Vec<(u32, u32)> = counts.into_iter().filter(|(id, _)| *id != u32::MAX).collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let (mut ids, mut alive) = ([0u32; 8], [0u32; 8]);
        for (slot, (id, count)) in ranked.into_iter().take(8).enumerate() {
            ids[slot] = id;
            alive[slot] = count;
        }
        (ids, alive)
    };
    let ledger = world.ledger;
    let energy_total: f64 = world.organisms.iter().map(|organism| organism.energy as f64).sum();
    let colonies = world.phytoplankton_colony_stats();
    let membrane_open = world.membrane_open_now();
    let membrane = world.membrane_stats();
    let phyto = {
        let mut sums = [0.0f64; 4];
        for particle in &world.food {
            let [e, m, c] = particle.channel_fractions();
            sums[0] += particle.fullness(world.phytoplankton_stock_limit) as f64;
            sums[1] += e as f64;
            sums[2] += m as f64;
            sums[3] += c as f64;
        }
        let n = world.food.len().max(1) as f64;
        sums.map(|value| (value / n) as f32)
    };
    let max_generation = world
        .organisms
        .iter()
        .map(|organism| organism.generation)
        .max()
        .unwrap_or(0);
    let genetic_diversity = if population == 0 {
        0.0
    } else {
        let ones = ones_per_bit(world);
        ones.iter()
            .map(|count| binary_entropy(*count as f32 / population as f32))
            .sum::<f32>()
            / ones.len() as f32
    };
    let biomass_energy: f64 = world.biomass.iter().map(|item| item.energy as f64).sum();
    Sample {
        tick: world.tick,
        population,
        lin_ids,
        lin_alive,
        births_total: world.births_total,
        deaths_total: world.deaths_total,
        births_neural: world.births_by_neural_decision_total,
        births_limit: world.births_by_energy_limit_total,
        deaths_starvation: world.deaths_by_starvation_total,
        deaths_phagocytosis: world.deaths_by_phagocytosis_total,
        deaths_age: world.deaths_by_age_total,
        average_energy: world.average_energy(),
        sun_intensity: world.sun.intensity,
        average_age: world.average_age_ticks(),
        average_generation: world.average_generation(),
        max_generation,
        phytoplankton: world.food.len(),
        tps: 0.0,
        genetic_diversity,
        reproduction_minimum: world.reproduction_minimum,
        ledger_opening: ledger.opening,
        ledger_inserted: ledger.inserted,
        ledger_food: ledger.food,
        ledger_food_cap_loss: ledger.food_cap_loss,
        ledger_prey: ledger.prey,
        ledger_prey_removed: ledger.prey_removed,
        ledger_donated: ledger.donated,
        ledger_basal: ledger.basal,
        ledger_swim: ledger.swim,
        ledger_mental: ledger.mental,
        ledger_pheromone: ledger.pheromone,
        ledger_food_sensor: ledger.food_sensor,
        ledger_senescence: ledger.senescence,
        ledger_suction: ledger.suction,
        ledger_donation_cost: ledger.donation_cost,
        ledger_burn: ledger.burn,
        ledger_idle_action: ledger.idle_action,
        ledger_donation_open: ledger.donation_open,
        ledger_sensor_organs: ledger.sensor_organs,
        ledger_division_loss: ledger.division_loss,
        ledger_biomass: ledger.biomass,
        ledger_death_age: ledger.death_age,
        ledger_death_starvation: ledger.death_starvation,
        energy_total,
        ledger_error: ledger.balance() - energy_total,
        food_energy: average_phyto_stock(world),
        phyto_stock: phyto[0],
        phyto_gene_stock: phyto[1],
        phyto_gene_membrane: phyto[2],
        phyto_gene_cohesion: phyto[3],
        membrane_breaches: world.membrane_breaches_total,
        membrane_open: membrane_open.0,
        membrane_open_colonies: membrane_open.1,
        phyto_colonies: colonies.0,
        phyto_colony_max: colonies.1,
        phyto_colony_mean: colonies.2,
        membrane_mean: membrane.0,
        membrane_max: membrane.1,
        beh_cell_ticks: world.behavior.cell_ticks,
        beh_active: world.behavior.active,
        beh_activation: world.behavior.activation,
        beh_effective: world.behavior.effective,
        beh_sensors_read: world.behavior.sensors_read,
        biomass_count: world.biomass.len(),
        biomass_energy,
        biomass_max: world.biomass.iter().map(|item| item.energy).fold(0.0, f32::max),
        biomass_trapped: world.biomass.iter().filter(|item| item.colony != 0).count(),
        biomass_from_phyto: world.biomass_ledger.from_phyto,
        biomass_from_cells: world.biomass_ledger.from_cells,
        biomass_from_surplus: world.biomass_ledger.from_surplus,
        biomass_eaten: world.biomass_ledger.eaten,
        biomass_error: world.biomass_ledger.balance() - biomass_energy,
    }
}

fn genetics_report(world: &World) -> Genetics {
    let population = world.organisms.len();
    if population == 0 {
        return Genetics {
            tick: world.tick,
            ..Genetics::default()
        };
    }
    let mut order: Vec<usize> = (0..population).collect();
    order.sort_by_key(|&index| world.organisms[index].id);

    // Grupos por similaridade com a representante (heurística de 98,5%).
    struct Group {
        representative: usize,
        members: Vec<usize>,
        similarity_sum: f32,
        generation_sum: f64,
    }
    let mut groups: Vec<Group> = Vec::new();
    let mut group_of = vec![0usize; population];
    for &index in &order {
        let genome = &world.organisms[index].genome;
        let mut best: Option<(usize, f32)> = None;
        for (group_index, group) in groups.iter().enumerate() {
            let similarity = genome.similarity_to(&world.organisms[group.representative].genome);
            if similarity >= GENETIC_GROUP_THRESHOLD
                && best.map_or(true, |(_, current)| similarity > current)
            {
                best = Some((group_index, similarity));
            }
        }
        let generation = world.organisms[index].generation as f64;
        match best {
            Some((group_index, similarity)) => {
                let group = &mut groups[group_index];
                group.members.push(index);
                group.similarity_sum += similarity;
                group.generation_sum += generation;
                group_of[index] = group_index;
            }
            None => {
                group_of[index] = groups.len();
                groups.push(Group {
                    representative: index,
                    members: vec![index],
                    similarity_sum: 1.0,
                    generation_sum: generation,
                });
            }
        }
    }

    let mut group_infos: Vec<GroupInfo> = groups
        .iter()
        .map(|group| GroupInfo {
            color: world.organisms[group.representative].genome.genetic_hex(),
            count: group.members.len(),
            share: group.members.len() as f32 / population as f32,
            cohesion: group.similarity_sum / group.members.len() as f32,
            average_generation: (group.generation_sum / group.members.len() as f64) as f32,
            representative: world.organisms[group.representative].id,
        })
        .collect();
    group_infos.sort_by(|a, b| b.count.cmp(&a.count));
    let dominant = group_infos.first().cloned().unwrap_or_default();

    // Concordância do consenso: média do alelo majoritário por bit.
    let ones = ones_per_bit(world);
    let consensus = ones
        .iter()
        .map(|count| {
            let fraction = *count as f32 / population as f32;
            fraction.max(1.0 - fraction)
        })
        .sum::<f32>()
        / ones.len().max(1) as f32;

    // Circuitos e uso de slots.
    let mut pairs: HashMap<(usize, usize), (usize, f32, HashSet<usize>)> = HashMap::new();
    let mut used = vec![0usize; SLOT_COUNT];
    let mut as_source = vec![0usize; SLOT_COUNT];
    let mut as_destination = vec![0usize; SLOT_COUNT];
    for (index, organism) in world.organisms.iter().enumerate() {
        let mut seen_pairs: HashSet<(usize, usize)> = HashSet::new();
        let mut seen_used = vec![false; SLOT_COUNT];
        let mut seen_source = vec![false; SLOT_COUNT];
        let mut seen_destination = vec![false; SLOT_COUNT];
        for (connection, _) in organism.brain.visual_connections() {
            let source = connection.source.min(SLOT_COUNT - 1);
            let destination = connection.destination.min(SLOT_COUNT - 1);
            let entry = pairs
                .entry((source, destination))
                .or_insert_with(|| (0, 0.0, HashSet::new()));
            if seen_pairs.insert((source, destination)) {
                entry.0 += 1;
                entry.2.insert(group_of[index]);
            }
            entry.1 += connection.weight;
            seen_used[source] = true;
            seen_used[destination] = true;
            seen_source[source] = true;
            seen_destination[destination] = true;
        }
        for slot in 0..SLOT_COUNT {
            used[slot] += seen_used[slot] as usize;
            as_source[slot] += seen_source[slot] as usize;
            as_destination[slot] += seen_destination[slot] as usize;
        }
    }
    let mut connections: Vec<ConnectionInfo> = pairs
        .into_iter()
        .map(|((source, destination), (count, weight_sum, group_set))| ConnectionInfo {
            source,
            destination,
            frequency: count as f32 / population as f32,
            mean_weight: weight_sum / count.max(1) as f32,
            groups: group_set.len(),
        })
        .collect();
    connections.sort_by(|a, b| {
        b.frequency
            .partial_cmp(&a.frequency)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    connections.truncate(24);
    let mut slots: Vec<SlotInfo> = (0..SLOT_COUNT)
        .map(|slot| SlotInfo {
            slot,
            used: used[slot] as f32 / population as f32,
            as_source: as_source[slot] as f32 / population as f32,
            as_destination: as_destination[slot] as f32 / population as f32,
        })
        .collect();
    slots.sort_by(|a, b| b.used.partial_cmp(&a.used).unwrap_or(std::cmp::Ordering::Equal));

    Genetics {
        tick: world.tick,
        population,
        group_count: group_infos.len(),
        dominant_share: dominant.share,
        dominant_cohesion: dominant.cohesion,
        consensus,
        groups: group_infos.into_iter().take(30).collect(),
        connections,
        slots,
        lineages: lineage_report(world),
        lineage_sensitivity: world.genealogy.sensitivity,
        lineage_pruned: world.genealogy.pruned_total,
    }
}

/// V10.0.1: a árvore para a aba Linhagens. Nós ficam em ordem de id (o pai
/// sempre antes do filho). A deriva é calculada só nos nós com vivas.
fn lineage_report(world: &World) -> Vec<LineageInfo> {
    let genealogy = &world.genealogy;
    let mut members: HashMap<u32, Vec<usize>> = HashMap::new();
    for (index, organism) in world.organisms.iter().enumerate() {
        members.entry(organism.lineage_node).or_default().push(index);
    }
    let mut alive_below: HashMap<u32, u32> = HashMap::new();
    for node in genealogy.nodes.values().rev() {
        let own = members.get(&node.id).map_or(0, |list| list.len() as u32);
        let total = own + alive_below.get(&node.id).copied().unwrap_or(0);
        alive_below.insert(node.id, total);
        if let Some(parent) = node.parent {
            *alive_below.entry(parent).or_insert(0) += total;
        }
    }
    let to_i = |wire: &(u8, u8, i8)| [wire.0 as i32, wire.1 as i32, wire.2 as i32];
    genealogy
        .nodes
        .values()
        .map(|node| {
            let parent_wiring = node
                .parent
                .and_then(|parent| genealogy.nodes.get(&parent))
                .map(|parent| parent.wiring.clone())
                .unwrap_or_default();
            let gained = node
                .wiring
                .iter()
                .filter(|wire| node.parent.is_some() && !parent_wiring.contains(wire))
                .map(to_i)
                .collect();
            let lost = parent_wiring
                .iter()
                .filter(|wire| !node.wiring.contains(wire))
                .map(to_i)
                .collect();
            let alive = members.get(&node.id).map_or(0, |list| list.len() as u32);
            LineageInfo {
                id: node.id,
                parent: node.parent,
                code: node.code(),
                lineage: node.lineage,
                generations: node.generations(),
                opened_generation: node.opened_generation,
                max_generation: node.max_generation,
                alive,
                alive_below: alive_below.get(&node.id).copied().unwrap_or(0),
                peak: node.peak.max(alive),
                births: node.births,
                opened_tick: node.opened_tick,
                extinct_tick: if alive > 0 { None } else { node.extinct_tick },
                color: node.founder_genome.genetic_hex(),
                founder_id: node.founder_id,
                wires: node.wiring.len(),
                gained,
                lost,
                children: node.children,
                pruned_children: node.pruned_children,
                drift: members
                    .get(&node.id)
                    .map(|list| lineage_drift(world, &node.founder_genome, list))
                    .unwrap_or_default(),
                sample_id: members
                    .get(&node.id)
                    .and_then(|list| list.iter().map(|&index| world.organisms[index].id).min()),
            }
        })
        .collect()
}

/// Pesos das ligações, genes dos neurônios e longevidade: fundador do nó ×
/// média das vivas. Devolve só o que mais andou.
fn lineage_drift(world: &World, founder: &Genome, list: &[usize]) -> Vec<DriftInfo> {
    let mut founder_weights: HashMap<(usize, usize), f32> = HashMap::new();
    for connection in founder.decode_connections() {
        *founder_weights.entry((connection.source, connection.destination)).or_insert(0.0) += connection.weight;
    }
    let sample: Vec<usize> = list.iter().copied().take(400).collect();
    let n = sample.len().max(1) as f32;
    let mut mean_weights: HashMap<(usize, usize), f32> = HashMap::new();
    let mut live = [false; NEURAL_NODE_COUNT];
    for &index in &sample {
        for connection in world.organisms[index].brain.connections() {
            *mean_weights.entry((connection.source, connection.destination)).or_insert(0.0) +=
                connection.weight / n;
            if connection.destination >= INTERNAL_START {
                live[(connection.destination - INTERNAL_START).min(NEURAL_NODE_COUNT - 1)] = true;
            }
        }
    }
    let mut drift: Vec<(f32, DriftInfo)> = Vec::new();
    for (&(source, destination), &from) in &founder_weights {
        let to = mean_weights.get(&(source, destination)).copied().unwrap_or(0.0);
        if (to - from).abs() >= 0.05 {
            drift.push(((to - from).abs() / 4.0, DriftInfo { kind: "w".into(), a: source, b: destination, from, to }));
        }
    }
    let founder_params = founder.neuron_params();
    for node in 0..NEURAL_NODE_COUNT {
        if !live[node] {
            continue;
        }
        let (mut threshold, mut slope, mut bias) = (0.0f32, 0.0f32, 0.0f32);
        for &index in &sample {
            let params = world.organisms[index].brain.neuron_params()[node];
            threshold += params.threshold / n;
            slope += params.slope / n;
            bias += params.bias / n;
        }
        let base = founder_params[node];
        for (kind, from, to, scale) in [
            ("L", base.threshold, threshold, 0.95),
            ("k", base.slope, slope, 3.75),
            ("b", base.bias, bias, 8.0),
        ] {
            if (to - from).abs() / scale >= 0.02 {
                drift.push(((to - from).abs() / scale, DriftInfo { kind: kind.into(), a: INTERNAL_START + node, b: 0, from, to }));
            }
        }
    }
    let founder_life = new_gods_unlimited::simulation::world::LongevityGene::from_allele(founder.longevity_allele())
        .maximum_age_ticks() as f32;
    let life = sample
        .iter()
        .map(|&index| world.organisms[index].maximum_age_ticks() as f32)
        .sum::<f32>()
        / n;
    if founder_life > 0.0 && ((life - founder_life) / founder_life).abs() >= 0.03 {
        drift.push((((life - founder_life) / founder_life).abs(), DriftInfo { kind: "vida".into(), a: 0, b: 0, from: founder_life, to: life }));
    }
    drift.sort_by(|left, right| right.0.total_cmp(&left.0));
    drift.into_iter().take(5).map(|(_, info)| info).collect()
}

// ---------------------------------------------------------------------------
// V12.0.3: frame rasterizado para a arena ASCII (ferramenta de medição).

#[derive(Clone, Default, Serialize)]
pub struct AsciiFrame {
    pub tick: u64,
    pub cols: usize,
    pub rows: usize,
    /// Só as casas ocupadas (linha · cols + coluna), em ordem; os vetores
    /// abaixo são paralelos a este. Casa vazia não viaja.
    pub index: Vec<u32>,
    /// Células por casa (satura em 255).
    pub cells: Vec<u8>,
    /// Cor (0xRRGGBB) da célula com mais energia na casa; 0 = nenhuma.
    pub top_color: Vec<u32>,
    /// Fitos por casa (satura em 255).
    pub food: Vec<u8>,
    /// 1 quando algum fito da casa está numa colônia com membrana.
    pub colony: Vec<u8>,
    /// Microssegundos gastos montando no motor.
    pub micros: u64,
}

/// Conta células e fitos por casa numa grade `cols × rows` que cobre a janela
/// `[x0, y0, x1, y1]` do mundo. Fora da janela não entra.
pub fn rasterize_ascii(frame: &Frame, window: [f32; 4], cols: usize, rows: usize) -> AsciiFrame {
    let cols = cols.clamp(1, 600);
    let rows = rows.clamp(1, 300);
    let [x0, y0, x1, y1] = window;
    let width = (x1 - x0).max(1e-3);
    let height = (y1 - y0).max(1e-3);
    let n = cols * rows;
    let mut out = AsciiFrame {
        tick: frame.tick,
        cols,
        rows,
        index: Vec::new(),
        cells: vec![0; n],
        top_color: vec![0; n],
        food: vec![0; n],
        colony: vec![0; n],
        micros: 0,
    };
    let casa = |x: f32, y: f32| -> Option<usize> {
        if !(x >= x0 && x < x1 && y >= y0 && y < y1) {
            return None;
        }
        let column = (((x - x0) / width * cols as f32) as usize).min(cols - 1);
        let row = (((y - y0) / height * rows as f32) as usize).min(rows - 1);
        Some(row * cols + column)
    };
    let mut best = vec![f32::NEG_INFINITY; n];
    for index in 0..frame.ids.len() {
        let (Some(&x), Some(&y)) = (frame.xs.get(index), frame.ys.get(index)) else { continue };
        let Some(k) = casa(x, y) else { continue };
        out.cells[k] = out.cells[k].saturating_add(1);
        let energy = frame.energies.get(index).copied().unwrap_or(0.0);
        if energy > best[k] {
            best[k] = energy;
            out.top_color[k] = frame.colors.get(index).copied().unwrap_or(0) & 0xFF_FFFF;
        }
    }
    let with_membrane: HashSet<u32> = frame
        .food_colony
        .iter()
        .zip(frame.food_membrane.iter())
        .filter(|(_, membrane)| **membrane > 0.5)
        .map(|(colony, _)| *colony)
        .collect();
    for (index, pair) in frame.food.chunks_exact(2).enumerate() {
        let Some(k) = casa(pair[0], pair[1]) else { continue };
        out.food[k] = out.food[k].saturating_add(1);
        if let Some(colony) = frame.food_colony.get(index) {
            if with_membrane.contains(colony) {
                out.colony[k] = 1;
            }
        }
    }
    // compacta: só as casas com célula ou fito
    let mut sparse = AsciiFrame { tick: out.tick, cols, rows, ..AsciiFrame::default() };
    for k in 0..n {
        if out.cells[k] == 0 && out.food[k] == 0 {
            continue;
        }
        sparse.index.push(k as u32);
        sparse.cells.push(out.cells[k]);
        sparse.top_color.push(out.top_color[k]);
        sparse.food.push(out.food[k]);
        sparse.colony.push(out.colony[k]);
    }
    sparse
}

#[cfg(test)]
mod testes_ascii {
    use super::*;

    #[test]
    fn rasterizar_conta_por_casa_e_ignora_fora_da_janela() {
        let mut frame = Frame::default();
        frame.tick = 7;
        frame.ids = vec![1, 2, 3];
        frame.xs = vec![5.0, 6.0, 500.0];
        frame.ys = vec![5.0, 6.0, 5.0];
        frame.energies = vec![100.0, 900.0, 50.0];
        frame.colors = vec![0x11_2233, 0xAA_BBCC, 0x00_0001];
        frame.food = vec![15.0, 5.0, 16.0, 5.0, 95.0, 95.0];
        frame.food_colony = vec![4, 4, 0];
        frame.food_membrane = vec![2.0, -1.0, -1.0];
        // janela 0..100 × 0..100 em 10 × 10 casas de 10 u
        let a = rasterize_ascii(&frame, [0.0, 0.0, 100.0, 100.0], 10, 10);
        assert_eq!(a.tick, 7);
        assert_eq!(a.index, vec![0, 1, 99], "só as casas ocupadas viajam");
        assert_eq!(a.cells, vec![2, 0, 0], "a célula em x=500 está fora");
        assert_eq!(a.top_color[0], 0xAA_BBCC);
        assert_eq!(a.food, vec![0, 2, 1]);
        assert_eq!(a.colony, vec![0, 1, 0]);
    }
}
