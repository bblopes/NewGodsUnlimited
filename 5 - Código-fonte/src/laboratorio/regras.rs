//! Regras do mundo (V13.3.1: saíram da interface para a biblioteca).
//!
//! `EnvSettings` é o conjunto de regras que a interface aplica ao clicar em
//! Aplicar e que cada placa da Placa de Petri carrega. Mora aqui para que o
//! mesmo arquivo de bateria rode no .exe e no `ngu-placa`, sem tela, com o
//! mesmo resultado.

use serde::{Deserialize, Serialize};

use crate::environment::flow::{FlowField, FlowPreset};
use crate::environment::map::{MapDefinition, MAP_GRID_WIDTH};
use crate::laboratorio::pressao;
use crate::simulation::biomass::{
    BiomassSettings, DEFAULT_BIOMASS_BITE, DEFAULT_BIOMASS_DECAY, DEFAULT_BIOMASS_GRAVITY,
    DEFAULT_BIOMASS_RANGE, DEFAULT_BIOMASS_SMELL, DEFAULT_BIOMASS_YIELD, DEFAULT_RED_PHYTO_CHANCE,
    DEFAULT_RED_PHYTO_CONSUMPTION,
};
use crate::simulation::world::{
    AntiCrammingConfig, DecisionCosts, MovementWeight, SunDrift, SunSettings, World, DEFAULT_ACTION_THRESHOLD,
    DEFAULT_BURN_COST, DEFAULT_BURN_INTENSITY, DEFAULT_DECISION_PHAGOCYTOSIS_COST,
    DEFAULT_DIVISION_LOSS, DEFAULT_DONATION_OPEN_COST, DEFAULT_FATIGUE_GAIN, DEFAULT_IDLE_CHARGE,
    DEFAULT_MEMBRANE_ADHESION, DEFAULT_MEMBRANE_BLOCK, DEFAULT_MEMBRANE_DECAY, DEFAULT_MEMBRANE_KNEE,
    DEFAULT_MEMBRANE_MAX, DEFAULT_MEMBRANE_MIN_COLONY, DEFAULT_MEMBRANE_REGEN,
    DEFAULT_MEMBRANE_TENSION, DEFAULT_MENTAL_ENERGY_COST, DEFAULT_PHYTOPLANKTON_BIT_FLIP,
    DEFAULT_PHYTOPLANKTON_GENERATION, DEFAULT_PHYTOPLANKTON_REPRODUCTION_PER_TICK,
    DEFAULT_PHYTOPLANKTON_STOCK_LIMIT, DEFAULT_SENSOR_ORGAN_COST, DEFAULT_SIGNAL_COST_MULTIPLIER,
    FOOD_ENERGY, MAX_ENERGY, MAX_EXCLUSION_DISTANCE, MAX_PHYTOPLANKTON_GENERATION,
    MAX_PHYTOPLANKTON_REPRODUCTION_PER_TICK, MIN_EXCLUSION_DISTANCE,
    PHYTOPLANKTON_RATE_TO_GENERATION,
};

/// Limite de energia para dividir, quando a interface não manda outro.
pub const DEFAULT_REPRODUCTION_LIMIT: f32 = 5_000.0;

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
    /// V13.6.0: sol que anda. Velocidade em casas da malha (40 unidades) por
    /// 1.000 ticks (0 = parado) e direção em graus (0 = leste, 90 = sul).
    /// V13.6.2: modo do sol. Falso = estático (a deriva não vale); verdadeiro
    /// = dinâmico (o sol anda com a velocidade e a direção abaixo).
    #[serde(default)]
    pub sun_dynamic: bool,
    #[serde(default)]
    pub sun_drift_speed: f32,
    #[serde(default)]
    pub sun_drift_angle: f32,
    /// V13.6.0: só na Placa de Petri. Raio da mancha de sol, em unidades do
    /// mundo; 0 = luz na placa inteira (como antes).
    #[serde(default)]
    pub sun_spot_radius: f32,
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
    /// V13.7.0: quanto da energia da presa vira energia de quem a come (1 = toda).
    #[serde(default = "default_prey_value")]
    pub prey_value: f32,
    /// V14.0.0: energia mínima para o canibal se dividir (o vegetariano usa `min_repro`).
    #[serde(default = "default_cannibal_repro")]
    pub cannibal_repro: f32,
    /// V14.0.0: gasto do canibal por tick, em relação ao do vegetariano.
    #[serde(default = "default_cannibal_upkeep")]
    pub cannibal_upkeep: f32,
    /// V14.0.0: os canibais fundadores só entram com este tanto de vegetarianos
    /// vivos (0 = entram junto).
    #[serde(default = "default_cannibal_after")]
    pub cannibal_after: f32,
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
    crate::simulation::world::DEFAULT_PHYTOPLANKTON_METABOLISM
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

fn default_cannibal_after() -> f32 {
    100.0
}

fn default_cannibal_upkeep() -> f32 {
    crate::simulation::world::DEFAULT_CANNIBAL_UPKEEP
}

fn default_cannibal_repro() -> f32 {
    crate::simulation::world::DEFAULT_CANNIBAL_REPRODUCTION_MINIMUM
}

fn default_prey_value() -> f32 {
    1.0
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
            sun_dynamic: false,
            sun_drift_speed: 0.0,
            sun_drift_angle: 0.0,
            sun_spot_radius: 0.0,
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
            prey_value: default_prey_value(),
            cannibal_repro: default_cannibal_repro(),
            cannibal_upkeep: default_cannibal_upkeep(),
            cannibal_after: default_cannibal_after(),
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
    pub fn biomass(&self) -> BiomassSettings {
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

    pub fn sanitized(mut self) -> Self {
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
        self.sun_drift_speed = self.sun_drift_speed.clamp(0.0, 1_000.0);
        self.sun_drift_angle = self.sun_drift_angle.rem_euclid(360.0);
        self.sun_spot_radius = self.sun_spot_radius.clamp(0.0, 5_000.0);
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
        self.prey_value = self.prey_value.clamp(0.0, 10.0);
        self.cannibal_upkeep = self.cannibal_upkeep.clamp(0.05, 3.0);
        self.cannibal_after = self.cannibal_after.clamp(0.0, 5_000.0).round();
        self.cannibal_repro = self.cannibal_repro.clamp(60.0, 5_000.0);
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
        // V13.6.0: Estações e Cortes brutos convivem; durante um corte o sol
        // fica desligado e a onda volta quando ele religa.
        self.ac_distance = self
            .ac_distance
            .clamp(MIN_EXCLUSION_DISTANCE, MAX_EXCLUSION_DISTANCE);
        self
    }

    /// V8.0.0: regras do protocolo de pressão.
    pub fn pressure_rules(&self) -> pressao::Regras {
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
    pub fn without_pressure(&self) -> Self {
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
        (self.pressure_wave_mean + self.pressure_wave_amp * libm::sin(angle) as f32).clamp(0.0, 1.0)
    }

    /// V13.6.0: deriva do sol que anda.
    pub fn sun_drift(&self) -> SunDrift {
        SunDrift {
            speed: if self.sun_dynamic { self.sun_drift_speed } else { 0.0 },
            angle_degrees: self.sun_drift_angle,
        }
    }

    pub fn sun(&self) -> SunSettings {
        SunSettings {
            basal: self.sun_basal,
            intensity: self.sun_intensity,
            threshold: self.sun_threshold,
        }
    }

    pub fn flow_preset(&self) -> FlowPreset {
        flow_preset_from(&self.flow_preset)
    }

    pub fn effective_flow_intensity(&self) -> f32 {
        if self.flow_on {
            self.flow_intensity
        } else {
            0.0
        }
    }

    pub fn anti_cramming(&self) -> AntiCrammingConfig {
        AntiCrammingConfig {
            enabled: self.ac_on,
            force: self.ac_force,
            exclusion_distance: self.ac_distance,
        }
    }

    pub fn flow_field(&self, seed: u64) -> FlowField {
        FlowField::new(seed)
            .with_preset(self.flow_preset())
            .with_intensity(self.effective_flow_intensity())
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

pub fn aplicar_regras_na_placa(world: &mut World, env: &EnvSettings) {
    world.set_phytoplankton_reproduction_rate(env.phyto_gen);
    world.set_phytoplankton_genetics(env.phyto_limit, env.phyto_flip);
    world.mutators_enabled = env.mutators_on;
    world.set_phytoplankton_metabolism(env.phyto_metab);
    world.set_membrane_settings(env.membrane_knee, env.membrane_decay, env.membrane_regen, env.membrane_tension);
    world.set_burn_settings(env.burn_intensity, env.burn_cost, env.membrane_adhesion);
    world.set_movement_weight(env.movement_weight());
    world.set_decision_costs(env.decision_costs());
    world.prey_value = env.prey_value;
    world.cannibal_reproduction_minimum = env.cannibal_repro;
    world.cannibal_upkeep = env.cannibal_upkeep;
    world.cannibal_prey_target = env.cannibal_after as usize;
    world.set_biomass_settings(env.biomass());
    world.set_membrane_rules(env.membrane_min_colony, env.membrane_block, env.membrane_max);
    world.sun = env.sun();
    if env.pressure_wave_on {
        world.sun.intensity = env.wave_intensity(world.tick);
    }
    world.sun_drift = env.sun_drift();
    world.map.sun_offset = world.sun_drift.offset(world.tick, world.map.arena);
    pintar_mancha_de_sol(&mut world.map, env.sun_spot_radius);
    world.set_anti_cramming(env.anti_cramming());
    world.reproduction_minimum = env.min_repro;
}

/// V13.6.0: a luz pintada da placa. Raio 0 = luz na placa inteira (o mapa
/// de sempre da Placa); raio maior = uma mancha redonda no centro da placa,
/// com borda suave, que o sol que anda leva pela placa. Só repinta quando
/// muda, para não refazer a tabela de luz à toa.
pub fn pintar_mancha_de_sol(map: &mut MapDefinition, raio: f32) {
    let luz = if raio <= 0.0 {
        vec![255u8; map.cell_count()]
    } else {
        let centro = map.arena * 0.5;
        let largura = MAP_GRID_WIDTH;
        (0..map.cell_count())
            .map(|i| {
                let p = map.cell_center(i % largura, i / largura);
                if p.x > map.arena.x || p.y > map.arena.y {
                    return 0;
                }
                // Miolo pleno até 60% do raio, caindo até zero na borda.
                let d = p.distance(centro) / raio;
                let nivel = ((1.0 - d) / 0.4).clamp(0.0, 1.0);
                (nivel * 255.0).round() as u8
            })
            .collect()
    };
    if map.sunlight_values() != luz.as_slice() {
        map.set_sunlight_values(&luz);
    }
}
