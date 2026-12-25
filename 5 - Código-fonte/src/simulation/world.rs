#[allow(unused_imports)]
use crate::simulation::mat::Det;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    hash::{BuildHasherDefault, Hasher},
    io::{self, Read, Write},
    time::{Duration, Instant},
};

use macroquad::prelude::*;

use crate::{
    config::{DEFAULT_FOOD_SENSOR_RANGE, MAX_FLOW_SPEED, WORLD_HEIGHT, WORLD_WIDTH},
    environment::{
        flow::FlowField,
        map::{MapDefinition, WallClearance},
    },
    simulation::brain::{Brain, MotorOutput, SensorInput},
    simulation::genealogy::{wiring_of, Genealogy, NO_NODE},
    simulation::genome::{
        Genome, Species, PRE_FOOD_SENSOR_RANGE_GENOME_BYTES, PRE_NEURAL_NODE_ACTIVITY_GENOME_BYTES,
    },
    simulation::biomass::{
        self, Biomass, BiomassGrid, BiomassLedger, BiomassSettings, BIOMASS_DUST,
    },
    simulation::parallel::{for_each_mut, map_indices, map_mut},
    simulation::pheromone::{
        BASAL_PG_COST, ChemicalSensors, GENERIC_PPM_COST, PheromoneField, pheromone_energy_cost,
    },
};

/// Hasher simples (multiplicação estilo Fx) para as grades espaciais. As
/// grades só são consultadas, nunca percorridas em ordem, então trocar o
/// SipHash padrão não muda nenhum resultado; só deixa cada consulta barata.
#[derive(Default, Clone, Copy)]
struct GridHasher(u64);

impl Hasher for GridHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.write_u64(*byte as u64);
        }
    }
    fn write_u64(&mut self, value: u64) {
        self.0 = (self.0.rotate_left(5) ^ value).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    fn write_u32(&mut self, value: u32) {
        self.write_u64(value as u64);
    }
    fn write_i32(&mut self, value: i32) {
        self.write_u64(value as u32 as u64);
    }
    fn write_usize(&mut self, value: usize) {
        self.write_u64(value as u64);
    }
}

type GridMap<K, V> = HashMap<K, V, BuildHasherDefault<GridHasher>>;
type CellGrid = GridMap<(i32, i32), Vec<usize>>;

/// Grade plana (lista compacta por célula) das posições visíveis. A ordem
/// dentro de cada célula é a de inserção, como na grade anterior.
struct PointGrid {
    columns: i32,
    rows: i32,
    starts: Vec<u32>,
    points: Vec<Vec2>,
}

impl PointGrid {
    fn from_points(positions: impl Iterator<Item = Vec2> + Clone) -> Self {
        let columns = (WORLD_WIDTH / MAX_EFFECTIVE_FOOD_SENSOR_RANGE).floor() as i32 + 2;
        let rows = (WORLD_HEIGHT / MAX_EFFECTIVE_FOOD_SENSOR_RANGE).floor() as i32 + 2;
        let cells = (columns * rows) as usize;
        // Posições sempre ficam dentro do mundo; uma fora da grade cairia na
        // célula de borda mais próxima, o que nunca acontece na prática.
        let slot = |position: Vec2| -> usize {
            let (x, y) = sensor_grid_cell(position);
            (y.clamp(0, rows - 1) * columns + x.clamp(0, columns - 1)) as usize
        };
        let mut starts = vec![0u32; cells + 1];
        for position in positions.clone() {
            starts[slot(position) + 1] += 1;
        }
        for index in 0..cells {
            starts[index + 1] += starts[index];
        }
        let mut fill = starts.clone();
        let mut points = vec![Vec2::ZERO; starts[cells] as usize];
        for position in positions {
            let cell = slot(position);
            points[fill[cell] as usize] = position;
            fill[cell] += 1;
        }
        Self {
            columns,
            rows,
            starts,
            points,
        }
    }

    fn cell(&self, x: i32, y: i32) -> &[Vec2] {
        if !(0..self.columns).contains(&x) || !(0..self.rows).contains(&y) {
            return &[];
        }
        let index = (y * self.columns + x) as usize;
        &self.points[self.starts[index] as usize..self.starts[index + 1] as usize]
    }
}

fn next_random_unit_from(random_state: &mut u64) -> f32 {
    *random_state = random_state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1);
    // Usa 32 bits completos: a versão anterior extraía 24 bits e dividia
    // por um máximo de 32, concentrando todos os nascimentos perto de 0.
    ((*random_state >> 32) as u32) as f32 / (u32::MAX as f32)
}

// Grupos de sensores externos, pelos índices de `SensorInput::slot_values`.
const SENSOR_VISION: u32 = 0b1111;
const SENSOR_CURRENT: u32 = 0b11 << 4;
const SENSOR_CONTACT: u32 = 1 << 8;
const SENSOR_PG: u32 = 0b111 << 9;
const SENSOR_P1: u32 = 0b111 << 12;
const SENSOR_P2: u32 = 0b111 << 15;
const SENSOR_P3: u32 = 0b111 << 18;
const SENSOR_PF: u32 = 0b111 << 23;
/// V13.2.0: claridade do sol (Lz, Lzx, Lzy nos slots 28–30).
const SENSOR_LIGHT: u32 = 0b111 << 28;

/// V14.0.0: energia mínima padrão para o canibal se dividir. Só come quem tem
/// raio 10% maior, e o raio vem da energia: filha de uma mãe de 120 nasce com
/// 57 e não conseguiria comer ninguém (o mínimo é 140).
pub const DEFAULT_CANNIBAL_REPRODUCTION_MINIMUM: f32 = 1_500.0;
/// Gasto padrão do canibal por tick, em relação ao do vegetariano.
pub const DEFAULT_CANNIBAL_UPKEEP: f32 = 0.15;
/// O que o canibal emite de PC mesmo que o cérebro mande emitir menos.
pub const CANNIBAL_EMISSION_FLOOR: f32 = 0.25;
/// Quanto um fito encostado num canibal é empurrado por tick, no máximo.
const CANNIBAL_BUMP_PER_TICK: f32 = 4.0;

/// V14.0.0: contagens de uma espécie desde a abertura do mundo (só medida;
/// não vai no checkpoint).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SpeciesStats {
    pub births: u64,
    pub starved: u64,
    pub aged: u64,
    pub eaten: u64,
    /// Energia ganha com presas, fito e biomassa.
    pub prey_energy: f64,
    pub phyto_energy: f64,
    pub biomass_energy: f64,
}

/// V14.0.0: separa (quem entra já, canibais que esperam). Sem vegetariano na
/// lista, ou com o alvo em 0, entram todos.
pub fn split_waiting_cannibals(founders: Vec<Genome>, prey_target: usize) -> (Vec<Genome>, Vec<Genome>) {
    if prey_target == 0 || !founders.iter().any(|genome| genome.species() == Species::Vegetarian) {
        return (founders, Vec::new());
    }
    founders.into_iter().partition(|genome| genome.species() != Species::Cannibal)
}

pub const FOOD_RADIUS: f32 = 5.0;
pub const CELL_RADIUS: f32 = 14.0;
/// Referência da curva corporal: com esta energia o raio chega a 2R.
/// Acima desse ponto o corpo continua crescendo, mas pela raiz da área.
pub const SIZE_GROWTH_ENERGY: f32 = 2_000.0;
/// Um corpo com 2R paga 1,40× de custo físico. A curva segue sem teto para
/// corpos maiores, mas cresce de modo sublinear para não penalizá-los demais.
pub const MAX_BODY_COST_MULTIPLIER: f32 = 1.40;
const BODY_COST_RADIUS_EXPONENT: f32 = 0.485_427;
pub const STARTING_ENERGY: f32 = 60.0;
pub const MAX_ENERGY: f32 = 120.0;
pub const FOOD_ENERGY: f32 = 50.0;
pub const BASAL_ENERGY_COST: f32 = 0.03;
pub const MAX_MOTOR_ENERGY_COST: f32 = 0.20;
pub const DEFAULT_MENTAL_ENERGY_COST: f32 = 0.0025;
/// Manter um neurônio interno ou motor habilitado custa por tick, mesmo sem
/// disparo. A fiação efetiva continua usando o slider mental da sessão.
pub const ACTIVE_NEURON_ENERGY_COST: f32 = 0.0015;
/// Manter o sensor de alimento padrão (240 unidades) ativo custa 0,006 por
/// tick. Alcances hereditários maiores escalam pelo quadrado da distância.
pub const DEFAULT_FOOD_SENSOR_ENERGY_COST: f32 = 0.006;
/// A capacidade bruta ainda recebe o ganho do gene e do volume corporal, mas
/// o raio que chega aos sensores aproxima-se suavemente deste teto. Assim uma
/// célula grande é melhor em perceber alimento sem passar a cobrir o mapa todo.
pub const MAX_EFFECTIVE_FOOD_SENSOR_RANGE: f32 = 600.0;
const FOOD_SENSOR_RANGE_KNEE: f32 = DEFAULT_FOOD_SENSOR_RANGE;
const FOOD_SENSOR_RANGE_SOFTNESS: f32 = MAX_EFFECTIVE_FOOD_SENSOR_RANGE - FOOD_SENSOR_RANGE_KNEE;
/// A longevidade é herdável, mas fica fora dos bits de fiação neural para não
/// contaminar cor, similaridade ou assinatura química de parentesco.
/// Janela curta para tornar a pressão de envelhecimento observável numa run.
/// O alelo ainda varia e é herdado, mas nenhum organismo ultrapassa 5 mil ticks.
pub const MIN_LIFESPAN_TICKS: u64 = 1_000;
pub const DEFAULT_LIFESPAN_TICKS: u64 = 3_000;
/// O alelo comporta linhagens longevas. Só os fundadores Val 2.0 começam
/// nessa ponta; as demais configurações continuam no valor-base curto.
pub const MAX_LIFESPAN_TICKS: u64 = 11_000;
const VALIDATED_V2_FOUNDER_LIFESPAN_MIN_TICKS: u64 = 10_000;
const VALIDATED_V2_FOUNDER_LIFESPAN_MAX_TICKS: u64 = 11_000;
/// Quanto maior, mais tardio é o colapso: a perda fica quase invisível no
/// começo e se intensifica muito perto do limite hereditário.
const SENESCENCE_CURVATURE: f32 = 8.0;
/// Acima deste nível a decisão da rede neural é convertida em reprodução.
pub const REPRODUCTION_ACTIVATION_THRESHOLD: f32 = 0.60;
const FOOD_FLOW_COUPLING: f32 = 0.42;
/// Probabilidade de cada fitoplâncton iluminado gerar uma cópia por tick.
/// A luz binária atual entrega 0 ou 1; quando ela for contínua, multiplica
/// diretamente esta taxa.
/// Taxa-base usada por sessões antigas e por mundos sem configuração de UI.
pub const DEFAULT_PHYTOPLANKTON_REPRODUCTION_PER_TICK: f32 = 0.002;
/// Teto da taxa regulável na interface: 2% de chance por partícula iluminada
/// a cada tick. O limite de densidade local continua evitando crescimento
/// sem controle.
pub const MAX_PHYTOPLANKTON_REPRODUCTION_PER_TICK: f32 = 0.02;
/// V6.0.1: conversão da taxa antiga (chance de duplicar por tick) para a
/// geração no sol: com o limite de 92 e o genoma neutro (1/3 da energia no
/// estoque), `geração = 276 × taxa` dá o mesmo ritmo médio de divisão.
pub const PHYTOPLANKTON_RATE_TO_GENERATION: f32 = 276.0;
/// V6.0.1: energia que um fito gera por tick em luz plena ("geração no sol").
/// Padrão equivalente à taxa padrão antiga (0,002).
pub const DEFAULT_PHYTOPLANKTON_GENERATION: f32 =
    PHYTOPLANKTON_RATE_TO_GENERATION * DEFAULT_PHYTOPLANKTON_REPRODUCTION_PER_TICK;
pub const MAX_PHYTOPLANKTON_GENERATION: f32 =
    PHYTOPLANKTON_RATE_TO_GENERATION * MAX_PHYTOPLANKTON_REPRODUCTION_PER_TICK;
/// Estoque em que o fito se divide (o dobro da área).
pub const DEFAULT_PHYTOPLANKTON_STOCK_LIMIT: f32 = 92.0;
/// V9.5.0: uma linha da lista de colônias.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColonySummary {
    pub id: u32,
    pub size: u32,
    pub reds: u32,
    pub membrane: bool,
    pub born_tick: Option<u64>,
    pub reserve: f32,
    pub center: Vec2,
}

/// V9.5.0: painel da colônia.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColonyReport {
    pub id: u32,
    pub born_tick: Option<u64>,
    /// Colônia de onde ela se partiu (0 = nasceu de um fito solto ou antes da abertura).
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
    /// Energia guardada para a membrana (soma das partes de cada fito).
    pub membrane_reserve: f32,
    pub cohesion: f32,
    pub burning: u32,
    pub reserve: f32,
    pub center: Vec2,
    pub radius: f32,
    pub cells_inside: u32,
    /// V9.5.2: trechos abertos agora e rompimentos desde a abertura.
    pub open_segments: u32,
    pub breaches: u32,
    /// Médias: estoque, membrana, coesão, longevidade.
    pub genes: [f32; 4],
}

/// V9.4.0: o fito gasta 0,02 por tick do estoque (um fito cheio aguenta
/// ~4.600 ticks sem entrada). Estoque abaixo de zero = morte por fome, sem
/// biomassa. Recém-nascido e semeado têm 100 ticks de carência.
pub const DEFAULT_PHYTOPLANKTON_METABOLISM: f32 = 0.02;
const PHYTOPLANKTON_STARVATION_GRACE: u32 = 100;
/// V9.0.0: parte do que o fito vermelho digere que fica com ele (o resto
/// vai para os fitos ligados). É também a manutenção dele por tick.
pub const RED_PHYTO_KEEP: f32 = 0.10;
/// V9.0.0: piso da firmeza da membrana de pé contra a célula.
const MEMBRANE_WALL_FLOOR: f32 = 0.8;
/// Chance de cada bit do genoma do fito virar no nascimento.
pub const DEFAULT_PHYTOPLANKTON_BIT_FLIP: f32 = 0.02;
/// A luz prolonga a vida, mas não congela o envelhecimento. A intensidade
/// contínua futura poderá interpolar este bônus entre 1× e este valor.
pub const SUNLIT_PHYTOPLANKTON_LIFESPAN_MULTIPLIER: f32 = 1.5;
const PHYTOPLANKTON_REPRODUCTION_RADIUS: f32 = 70.0;
const PHYTOPLANKTON_DENSITY_CELL_SIZE: f32 = 120.0;
const MAX_PHYTOPLANKTON_PER_DENSITY_CELL: usize = 6;
/// V6.0.2: colônias. Distância de repouso entre fitos ligados. O limite de
/// densidade (6 por casa de 120) continua valendo, então o espaçamento fica
/// perto do natural dessa densidade e a população total não cresce.
pub const PHYTOPLANKTON_SPACING: f32 = 36.0;
pub const PHYTOPLANKTON_MAX_LINKS: usize = 6;
const PHYTOPLANKTON_SPRING: f32 = 0.035;
const PHYTOPLANKTON_RUPTURE: f32 = 1.6;
const PHYTOPLANKTON_COHESION_REFERENCE: f32 = 20.0;
const PHYTOPLANKTON_COHESION_DECAY: f32 = 1.0 / 1_500.0;
const COLONY_REFRESH_TICKS: u64 = 32;
/// V6.0.3: membrana. Conversão de energia guardada por unidade de borda em
/// pontos de grossura, e valores padrão dos controles.
const MEMBRANE_SCALE: f32 = 46.0;
pub const DEFAULT_MEMBRANE_KNEE: f32 = 300.0;
pub const DEFAULT_MEMBRANE_DECAY: f32 = 0.001;
pub const DEFAULT_MEMBRANE_REGEN: f32 = 0.05;
pub const DEFAULT_MEMBRANE_TENSION: f32 = 0.03;
/// V6.0.4: alcance da membrana em volta de cada nó (metade do espaçamento).
const MEMBRANE_REACH: f32 = PHYTOPLANKTON_SPACING * 0.5;
/// V9.4.0: borda de fora da membrana, como a tela desenha: raio interno de
/// 27 + 0,6 + grossura ÷ 5 a partir do centro do fito da borda. A célula
/// colide com esse lado de fora.
/// V9.5.0: folga entre a célula e a parede.
pub const CELL_WALL_GAP: f32 = 2.0;
pub const MEMBRANE_DRAW_INNER: f32 = 27.0;
pub const MEMBRANE_DRAW_BASE: f32 = 0.6;
pub const MEMBRANE_DRAW_SCALE: f32 = 0.2;

#[inline]
fn membrane_outer(points: f32) -> f32 {
    MEMBRANE_DRAW_INNER + MEMBRANE_DRAW_BASE + points.max(0.0) * MEMBRANE_DRAW_SCALE
}
pub const DEFAULT_BURN_INTENSITY: f32 = 0.45;
pub const DEFAULT_BURN_COST: f32 = 1.3;
pub const DEFAULT_MEMBRANE_ADHESION: f32 = 0.03;
/// V6.0.6: colônia com menos fitos que isto não forma membrana (nem aparece).
pub const DEFAULT_MEMBRANE_MIN_COLONY: f32 = 8.0;
/// V6.0.6: grossura mínima (pontos) para o trecho bloquear células e comida.
pub const DEFAULT_MEMBRANE_BLOCK: f32 = 6.0;
/// V6.0.6: teto da grossura (pontos), depois do joelho.
pub const DEFAULT_MEMBRANE_MAX: f32 = 40.0;
/// Fito com menos vizinhos da própria colônia que isso é borda (nó).
const MEMBRANE_NODE_NEIGHBOURS: u8 = 5;
const CELL_FLOW_COUPLING: f32 = 1.0;
/// Vantagem geométrica mínima para uma célula conseguir fagocitar outra.
const PHAGOCYTOSIS_MIN_RADIUS_RATIO: f32 = 1.10;
/// Margem em que uma célula já pode começar a puxar outra, antes da
/// sobreposição visual. O engolfamento ainda exige contenção total do núcleo.
const PHAGOCYTOSIS_INTERACTION_MARGIN: f32 = 0.15;
const MAX_PHAGOCYTOSIS_PULL_PER_TICK: f32 = 2.0;
const MAX_PHAGOCYTOSIS_ENERGY_COST: f32 = 0.04;
/// Transferência máxima de energia por tick quando o motor Doar está em 1.
const MAX_DONATION_PER_TICK: f32 = 4.0;
/// O doador não pode transferir energia que o deixaria abaixo deste piso.
const DONATION_RESERVE_ENERGY: f32 = STARTING_ENERGY;
/// Perda operacional da transferência; não chega ao receptor.
const DONATION_OPERATIONAL_COST: f32 = 0.02;
/// Deslocamento celular correspondente a sinal ±1 dos sensores de força.
const FORCE_SENSOR_DISPLACEMENT_SCALE: f32 = 4.0;
pub const MIN_EXCLUSION_DISTANCE: f32 = CELL_RADIUS * 2.0;
pub const MAX_EXCLUSION_DISTANCE: f32 = CELL_RADIUS * 6.0;
const MAX_CRAMMING_RELAXATION_PASSES: usize = 6;

#[derive(Clone, Copy, PartialEq)]
pub struct AntiCrammingConfig {
    pub enabled: bool,
    pub force: f32,
    pub exclusion_distance: f32,
}

impl Default for AntiCrammingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            force: 1.0,
            exclusion_distance: MIN_EXCLUSION_DISTANCE,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct CrowdingMetrics {
    pub violating_pairs: usize,
    pub minimum_violation_distance: Option<f32>,
}

/// Tempos acumulados das fases de um tick. É preenchido somente por
/// `World::tick_profiled()`, usado pelo benchmark headless; `World::tick()`
/// normal não consulta o relógio nem altera o custo da simulação publicada.
#[derive(Clone, Copy, Default)]
pub struct TickProfile {
    pub clock: Duration,
    pub food_emission: Duration,
    pub pheromones: Duration,
    /// Parte de `pheromones` gasta espalhando PF (fitoplâncton).
    pub pheromones_food: Duration,
    pub sensors: Duration,
    /// Parte dos sensores gasta na visão (cones + linha de visão).
    pub sensor_vision: Duration,
    /// Parte dos sensores gasta lendo a malha química.
    pub sensor_chemical: Duration,
    pub brain: Duration,
    pub food_movement: Duration,
    /// V9.2.0: partes do alimento medidas à parte (só para o perfil).
    pub food_colony: Duration,
    pub food_division: Duration,
    pub phyto_colonies: Duration,
    /// V6.1.0: movimento, fusão e mordidas da biomassa.
    pub biomass: Duration,
    pub organism_movement: Duration,
    pub interactions: Duration,
    pub energy: Duration,
    pub deaths: Duration,
    pub feeding: Duration,
    pub food_cleanup: Duration,
    pub reproduction: Duration,
}

impl TickProfile {
    pub fn merge(&mut self, other: &Self) {
        self.clock += other.clock;
        self.food_emission += other.food_emission;
        self.pheromones += other.pheromones;
        self.pheromones_food += other.pheromones_food;
        self.sensors += other.sensors;
        self.sensor_vision += other.sensor_vision;
        self.sensor_chemical += other.sensor_chemical;
        self.brain += other.brain;
        self.food_movement += other.food_movement;
        self.food_colony += other.food_colony;
        self.food_division += other.food_division;
        self.phyto_colonies += other.phyto_colonies;
        self.biomass += other.biomass;
        self.organism_movement += other.organism_movement;
        self.interactions += other.interactions;
        self.energy += other.energy;
        self.deaths += other.deaths;
        self.feeding += other.feeding;
        self.food_cleanup += other.food_cleanup;
        self.reproduction += other.reproduction;
    }

    pub fn total(&self) -> Duration {
        self.clock
            + self.food_emission
            + self.pheromones
            + self.pheromones_food
            + self.sensors
            + self.sensor_vision
            + self.sensor_chemical
            + self.brain
            + self.food_movement
            + self.food_colony
            + self.food_division
            + self.phyto_colonies
            + self.biomass
            + self.organism_movement
            + self.interactions
            + self.energy
            + self.deaths
            + self.feeding
            + self.food_cleanup
            + self.reproduction
    }

    pub fn phases(&self) -> [(&'static str, Duration); 20] {
        [
            ("tempo", self.clock),
            ("emissão de alimento", self.food_emission),
            ("feromônios · células", self.pheromones),
            ("feromônios · PF", self.pheromones_food),
            ("sensores · grades e contato", self.sensors),
            ("sensores · visão", self.sensor_vision),
            ("sensores · químicos", self.sensor_chemical),
            ("cérebro", self.brain),
            ("colônias · rótulos e membrana", self.phyto_colonies),
            ("alimento · molas das colônias", self.food_colony),
            ("movimento do alimento", self.food_movement),
            ("alimento · divisão e vermelhos", self.food_division),
            ("biomassa", self.biomass),
            ("movimento das células", self.organism_movement),
            ("interações", self.interactions),
            ("energia", self.energy),
            ("mortes", self.deaths),
            ("alimentação", self.feeding),
            ("limpeza de alimento", self.food_cleanup),
            ("reprodução", self.reproduction),
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TickPhase {
    Clock,
    FoodEmission,
    Pheromones,
    PheromonesFood,
    Sensors,
    SensorVision,
    SensorChemical,
    Brain,
    FoodMovement,
    FoodColony,
    FoodDivision,
    PhytoColonies,
    Biomass,
    OrganismMovement,
    Interactions,
    Energy,
    Deaths,
    Feeding,
    FoodCleanup,
    Reproduction,
}

trait TickObserver {
    fn begin(&mut self, phase: TickPhase);
    fn end(&mut self, phase: TickPhase);
}

struct NoopTickObserver;

impl TickObserver for NoopTickObserver {
    #[inline(always)]
    fn begin(&mut self, _: TickPhase) {}

    #[inline(always)]
    fn end(&mut self, _: TickPhase) {}
}

#[derive(Default)]
struct ProfileTickObserver {
    profile: TickProfile,
    started: Option<(TickPhase, Instant)>,
}

impl ProfileTickObserver {
    fn into_profile(mut self) -> TickProfile {
        debug_assert!(self.started.is_none());
        std::mem::take(&mut self.profile)
    }
}

impl TickObserver for ProfileTickObserver {
    fn begin(&mut self, phase: TickPhase) {
        debug_assert!(self.started.is_none());
        self.started = Some((phase, Instant::now()));
    }

    fn end(&mut self, phase: TickPhase) {
        let Some((started_phase, started_at)) = self.started.take() else {
            debug_assert!(false, "fase de benchmark encerrada sem início");
            return;
        };
        debug_assert_eq!(started_phase, phase);
        let elapsed = started_at.elapsed();
        match phase {
            TickPhase::Clock => self.profile.clock += elapsed,
            TickPhase::FoodEmission => self.profile.food_emission += elapsed,
            TickPhase::Pheromones => self.profile.pheromones += elapsed,
            TickPhase::PheromonesFood => self.profile.pheromones_food += elapsed,
            TickPhase::Sensors => self.profile.sensors += elapsed,
            TickPhase::SensorVision => self.profile.sensor_vision += elapsed,
            TickPhase::SensorChemical => self.profile.sensor_chemical += elapsed,
            TickPhase::Brain => self.profile.brain += elapsed,
            TickPhase::FoodMovement => self.profile.food_movement += elapsed,
            TickPhase::FoodColony => self.profile.food_colony += elapsed,
            TickPhase::FoodDivision => self.profile.food_division += elapsed,
            TickPhase::PhytoColonies => self.profile.phyto_colonies += elapsed,
            TickPhase::Biomass => self.profile.biomass += elapsed,
            TickPhase::OrganismMovement => self.profile.organism_movement += elapsed,
            TickPhase::Interactions => self.profile.interactions += elapsed,
            TickPhase::Energy => self.profile.energy += elapsed,
            TickPhase::Deaths => self.profile.deaths += elapsed,
            TickPhase::Feeding => self.profile.feeding += elapsed,
            TickPhase::FoodCleanup => self.profile.food_cleanup += elapsed,
            TickPhase::Reproduction => self.profile.reproduction += elapsed,
        }
    }
}

/// Regra usada somente quando a população inicial é construída. Não é uma
/// propriedade hereditária: após o primeiro nascimento, todos os descendentes
/// usam mutação normal sobre o genoma recebido.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InitialNeuralConfiguration {
    Classic,
    MotorMinimum,
    ValidatedV1,
    ValidatedV2,
    FoodGradient,
}

impl InitialNeuralConfiguration {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Classic => "Clássica",
            Self::MotorMinimum => "Motor",
            Self::ValidatedV1 => "Val 1.0",
            Self::ValidatedV2 => "Val 2.0",
            Self::FoodGradient => "PF guia",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CheckpointFormat {
    V1,
    V2,
    V3,
    V4,
    PrePheromone,
    PreDonation,
    PreWorldExpansion,
    PreLongevity,
    /// V13 antes dos contadores separados de nascimento e morte.
    PreEventCounters,
    /// V14 antes do contador separado de morte por idade.
    PreAgeCounters,
    /// V15 antes do alelo hereditário de alcance do sensor de alimento.
    PreFoodSensorRange,
    /// V16 antes dos bits hereditários de atividade neural.
    PreNeuralNodeActivity,
    /// V18: sensores de alimento por cone e topologia de 53 slots, antes da
    /// visão genérica e dos três sensores PF.
    PreFoodPheromone,
    /// V19 (até a V4): 56 slots, antes do sensor de idade relativa no slot
    /// 26. Internos e motores são deslocados em +1 ao carregar.
    PreAgeSensor,
    /// V20 (V5.0.0 a V6.0.0): fitoplâncton sem estoque de energia nem genoma.
    PrePhytoEnergy,
    /// V21 (V6.0.1): fito com estoque e genoma, ainda sem colônia.
    PrePhytoColony,
    /// V22 (V6.0.2): colônias sem membrana.
    PrePhytoMembrane,
    /// V23 (V6.0.3): antes do sensor de membrana (slot 27) e do motor Queimar.
    PreBurnMotor,
    /// V24 (V6.0.4–V6.0.5): antes da biomassa.
    PreBiomass,
    /// V25 (V6.1.0–V7.0.0): antes da fadiga dos motores.
    PreFatigue,
    /// V26 (V7.1.0–V8.1.1): genoma de 157 bytes, antes dos mutadores (A1)
    /// e da região própria dos canais químicos (A4).
    PreMutators,
    /// V27 (V9.0.0): genoma de 207 bytes, antes dos genes dos neurônios (A2)
    /// e da longevidade no genoma (A3).
    PreNeuronGenes,
    /// V28 (V9.1.0–V13.1.x): mesmos bytes do formato atual, mas o genoma
    /// usa a topologia de 59 slots, antes da claridade do sol (slots 28–30).
    PreLightSensor,
    Current,
}

#[derive(Default)]
struct PhagocytosisOutcome {
    protected_pairs: HashSet<(usize, usize)>,
    capture_candidates: Vec<(usize, usize)>,
}

/// Uma fagocitose em curso neste tick: o predador está puxando a presa de
/// verdade (motor ativo, presa ao alcance, vantagem de raio de pelo menos
/// 1,10×). Só registro para observação: não entra no checkpoint nem muda a
/// simulação.
#[derive(Clone, Copy, Debug)]
pub struct PhagocytosisPull {
    pub predator_id: u64,
    pub prey_id: u64,
    /// Ponto de contato: meio da região onde as duas células se encostam.
    pub contact: Vec2,
    /// Deslocamento total aplicado neste tick (predador + presa).
    pub force: f32,
    pub size_ratio: f32,
}

/// Luz efetiva do mapa (V5.1). A malha pintada vai de 0 a 1; a luz basal
/// existe no mapa inteiro e a intensidade escala o sol todo:
/// `L = basal + (1 − basal) × intensidade × malha`. O padrão (basal 0,
/// intensidade 1, limiar 0) reproduz exatamente o comportamento antigo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunSettings {
    pub basal: f32,
    pub intensity: f32,
    /// Luz mínima para o fitoplâncton se reproduzir.
    pub threshold: f32,
}

impl Default for SunSettings {
    fn default() -> Self {
        Self {
            basal: 0.0,
            intensity: 1.0,
            threshold: 0.0,
        }
    }
}

impl SunSettings {
    pub fn light(&self, map: &MapDefinition, position: Vec2) -> f32 {
        let painted = map.sunlight_intensity(position);
        let basal = self.basal.clamp(0.0, 1.0);
        (basal + (1.0 - basal) * self.intensity.clamp(0.0, 1.0) * painted).clamp(0.0, 1.0)
    }

    /// A partícula pode se reproduzir com esta luz?
    fn allows_reproduction(&self, light: f32) -> bool {
        light > 0.0 && light >= self.threshold
    }
}

/// V13.6.0: sol que anda. A malha de luz desliza pela arena a uma
/// velocidade fixa, numa direção fixa, e dá a volta pelas bordas.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SunDrift {
    /// Casas da malha (40 unidades) por 1.000 ticks. Zero = sol parado.
    pub speed: f32,
    /// Direção em graus: 0 = para a direita (leste), 90 = para baixo (sul).
    pub angle_degrees: f32,
}

/// Unidades do mundo por casa da malha de luz (12.800 ÷ 320).
pub const SUN_DRIFT_CELL: f32 = 40.0;

impl SunDrift {
    pub fn is_on(&self) -> bool {
        self.speed > 0.0
    }

    /// Deslocamento da luz no tick, já dentro da arena. Conta em f64 a partir
    /// do tick (sem acumular), então é o mesmo em qualquer máquina e depois
    /// de carregar um save.
    pub fn offset(&self, tick: u64, arena: Vec2) -> Vec2 {
        if !self.is_on() {
            return Vec2::ZERO;
        }
        let (sin, cos) = self.angle_degrees.to_radians().dsin_cos();
        let distance = self.speed as f64 * SUN_DRIFT_CELL as f64 * tick as f64 / 1_000.0;
        let wrap = |component: f32, size: f32| -> f32 {
            if size <= 0.0 {
                return 0.0;
            }
            // Arredondar para f32 pode cair exatamente na borda: a borda é o zero.
            let value = (distance * component as f64).rem_euclid(size as f64) as f32;
            if value >= size {
                0.0
            } else {
                value
            }
        };
        vec2(wrap(cos, arena.x), wrap(sin, arena.y))
    }
}

/// V13.6.0: somas de idade (em ticks) ao morrer e ao dividir, desde o
/// começo da run. Quem lê tira médias por janela pela diferença entre duas
/// leituras.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LifeStats {
    /// Todas as mortes (fome, velhice e fagocitose).
    pub death_age_sum: f64,
    pub deaths: u64,
    /// Só as mortes por velhice.
    pub old_age_sum: f64,
    pub old_deaths: u64,
    /// Idade da mãe em cada divisão.
    pub division_age_sum: f64,
    pub divisions: u64,
    /// Idade da mãe na primeira divisão dela.
    pub first_division_age_sum: f64,
    pub first_divisions: u64,
}

/// Uma única partícula de fitoplâncton. Ela só desaparece ao ser comida
/// (quando as células existirem) ou quando alcançar sua vida máxima.
#[derive(Clone, Copy)]
pub struct Phytoplankton {
    pub position: Vec2,
    pub age_ticks: u32,
    /// Energia guardada no canal Estoque (V6.0.1). Ao chegar no limite do
    /// fito (o dobro da área), ele se divide e cada metade fica com metade.
    pub stock: f32,
    /// Genoma de 4 genes de 8 bits: byte 0 = Estoque, 1 = Membrana,
    /// 2 = Coesão, 3 = Longevidade. A intensidade de cada gene é a soma dos
    /// bits ligados. Membrana e coesão só passam a ter efeito com as colônias.
    pub genome: u32,
    /// V6.0.2: identificador estável (0 = ainda sem; recebe um no próximo tick).
    pub id: u32,
    /// V6.0.2: colônia = grupo de fitos ligados entre si (a família).
    pub colony: u32,
    /// V6.0.2: energia acumulada no canal Coesão (deixa as ligações mais fortes).
    pub cohesion: f32,
    /// V6.0.2: ids dos fitos ligados a este (os primeiros `link_count`).
    pub links: [u32; PHYTOPLANKTON_MAX_LINKS],
    pub link_count: u8,
    /// Vaga densa da colônia (só para somar o PF por colônia; não vai no
    /// checkpoint e é refeita quando as colônias mudam).
    slot: u32,
    /// Empurrão das molas neste tick, aplicado junto com a corrente.
    push: Vec2,
    /// V6.0.3: parte deste fito na reserva de membrana da colônia (energia).
    pub membrane_share: f32,
    /// V6.0.3: grossura da membrana no trecho deste fito, em pontos (só
    /// importa quando ele é nó, isto é, borda da colônia).
    pub membrane: f32,
    /// V6.0.3: é borda da colônia (nó da membrana)? Refeito a cada tick.
    pub node: bool,
    /// V6.0.4: este trecho foi queimado neste tick (não regenera agora).
    burning: bool,
    /// V9.0.0: fito vermelho (Doomsday Protocol). Não faz fotossíntese nem
    /// se divide: digere a biomassa presa da própria colônia, fica com 10% e
    /// repassa o resto, em partes iguais, aos fitos ligados a ele.
    pub red: bool,
    /// V9.0.0: o trecho foi queimado abaixo da grossura de bloqueio e ainda
    /// não regenerou: é a passagem aberta pelo Queimar. Não vai no checkpoint.
    breached: bool,
    /// V9.0.0: grossura-alvo da membrana da colônia deste fito (0 = colônia
    /// sem membrana). Refeita a cada tick; não vai no checkpoint.
    colony_membrane: f32,
    /// V9.4.0: fração de tick do relógio biológico (no sol ele anda menos
    /// que 1 por tick). Não vai no checkpoint.
    age_carry: f32,
    /// V13.3.0: vida projetada (em ticks reais) no primeiro tick de vida,
    /// pelo gene de longevidade e pela luz de onde nasceu (0 = ainda não).
    /// Só observação: não entra em nenhuma conta nem no checkpoint.
    pub projected_life: f32,
    /// V13.3.0: tick em que a projeção foi feita (o nascimento).
    pub born_tick: u64,
    /// V13.3.0: veio de um save (nascimento desconhecido): fica fora do
    /// projetado × vivido.
    pub untracked: bool,
}

impl Phytoplankton {
    /// Genoma "neutro" (4 bits ligados em cada gene): usado ao carregar runs
    /// anteriores à V6.0.1.
    pub const NEUTRAL_GENOME: u32 = 0x0F0F_0F0F;

    pub fn new(position: Vec2, age_ticks: u32) -> Self {
        Self {
            position,
            age_ticks,
            stock: 0.0,
            genome: Self::NEUTRAL_GENOME,
            id: 0,
            colony: 0,
            cohesion: 0.0,
            links: [0; PHYTOPLANKTON_MAX_LINKS],
            link_count: 0,
            slot: 0,
            push: Vec2::ZERO,
            membrane_share: 0.0,
            membrane: 0.0,
            node: true,
            burning: false,
            red: false,
            breached: false,
            colony_membrane: 0.0,
            age_carry: 0.0,
            projected_life: 0.0,
            born_tick: 0,
            untracked: false,
        }
    }

    /// V6.0.4: o trecho de membrana deste fito ainda segura células.
    /// V6.0.6: só segura com a grossura mínima de bloqueio (`block`, pontos).
    #[inline]
    /// V9.0.0: numa colônia com membrana de pé (grossura-alvo ≥ bloqueio),
    /// todo nó segura, mesmo um trecho fino (recém-nascido ou pobre): só
    /// abre o trecho que o Queimar levou abaixo do bloqueio (`breached`).
    pub fn shielded(&self, block: f32) -> bool {
        let block = block.max(0.01);
        self.node && (self.membrane >= block || (self.colony_membrane >= block && !self.breached))
    }

    /// V9.4.0: o trecho está sendo queimado agora (a tela pinta de amarelo).
    #[inline]
    pub fn is_burning(&self) -> bool {
        self.burning
    }

    /// V9.0.0: a colônia deste fito tem membrana (retém biomassa e pode ter
    /// fito vermelho).
    #[inline]
    pub fn in_membrane_colony(&self) -> bool {
        self.link_count > 0 && self.colony_membrane > 0.0
    }

    /// V6.0.4: rigidez do fito contra o empurrão (coesão e ligações).
    #[inline]
    fn rigidity(&self) -> f32 {
        let pin = self.channel_fractions()[2];
        ((0.05 + 2.2 * pin + 0.2 * (self.cohesion / 40.0).min(1.0)) * (self.link_count as f32 / 5.0).min(1.0))
            .min(1.0)
    }

    #[inline]
    pub fn linked_ids(&self) -> &[u32] {
        &self.links[..self.link_count as usize]
    }

    #[inline]
    pub fn is_linked_to(&self, id: u32) -> bool {
        self.linked_ids().contains(&id)
    }

    fn add_link(&mut self, id: u32) -> bool {
        if self.link_count as usize >= PHYTOPLANKTON_MAX_LINKS || self.is_linked_to(id) {
            return false;
        }
        self.links[self.link_count as usize] = id;
        self.link_count += 1;
        true
    }

    fn remove_link(&mut self, id: u32) {
        let count = self.link_count as usize;
        if let Some(position) = self.links[..count].iter().position(|&link| link == id) {
            self.links[position] = self.links[count - 1];
            self.links[count - 1] = 0;
            self.link_count -= 1;
        }
    }

    /// Intensidade do gene `index` (0..=3), entre ~0,06 e ~0,94.
    #[inline]
    pub fn gene(&self, index: u32) -> f32 {
        (((self.genome >> (index * 8)) & 0xFF).count_ones() as f32 + 0.5) / 9.0
    }

    /// Fração da energia gerada que vai para Estoque, Membrana e Coesão.
    #[inline]
    pub fn channel_fractions(&self) -> [f32; 3] {
        let stock = self.gene(0);
        let membrane = self.gene(1);
        let cohesion = self.gene(2);
        let total = stock + membrane + cohesion;
        [stock / total, membrane / total, cohesion / total]
    }

    /// Fração da vida máxima dada pelo gene de longevidade (0,4 a 1,0).
    #[inline]
    pub fn lifespan_factor(&self) -> f32 {
        0.4 + 0.6 * ((self.genome >> 24) & 0xFF).count_ones() as f32 / 8.0
    }

    /// Tamanho relativo pelo estoque: a área dobra ao chegar no limite.
    #[inline]
    pub fn fullness(&self, stock_limit: f32) -> f32 {
        (self.stock / stock_limit.max(1.0)).clamp(0.0, 1.0)
    }
}

/// Grade plana de vizinhança (cabeça e próximo por casa). Reaproveita a
/// memória entre ticks: montar custa O(n) e não aloca depois do primeiro uso.
#[derive(Clone, Default)]
struct FlatGrid {
    cell: f32,
    cols: i32,
    rows: i32,
    head: Vec<u32>,
    next: Vec<u32>,
    /// V9.2.0: casas ocupadas no último `build`. O mundo tem dezenas de
    /// milhares de casas e quase todas ficam vazias: em vez de limpar a grade
    /// inteira a cada tick, limpa só as que foram usadas. A grade resultante
    /// é a mesma (mesma ordem de visita).
    touched: Vec<u32>,
}

impl FlatGrid {
    fn build(&mut self, positions: impl Iterator<Item = Vec2>, cell: f32) {
        let cols = (WORLD_WIDTH / cell).ceil() as i32 + 1;
        let rows = (WORLD_HEIGHT / cell).ceil() as i32 + 1;
        let cells = (cols * rows) as usize;
        if self.cell != cell || self.head.len() != cells {
            self.cell = cell;
            self.cols = cols;
            self.rows = rows;
            self.head.clear();
            self.head.resize(cells, u32::MAX);
        } else {
            for &cell in &self.touched {
                self.head[cell as usize] = u32::MAX;
            }
        }
        self.touched.clear();
        self.next.clear();
        for (index, position) in positions.enumerate() {
            let cell = self.cell_index(position);
            let previous = self.head[cell];
            if previous == u32::MAX {
                self.touched.push(cell as u32);
            }
            self.next.push(previous);
            self.head[cell] = index as u32;
        }
    }

    #[inline]
    fn cell_xy(&self, position: Vec2) -> (i32, i32) {
        (
            ((position.x / self.cell).floor() as i32).clamp(0, self.cols - 1),
            ((position.y / self.cell).floor() as i32).clamp(0, self.rows - 1),
        )
    }

    #[inline]
    fn cell_index(&self, position: Vec2) -> usize {
        let (x, y) = self.cell_xy(position);
        (y * self.cols + x) as usize
    }

    /// Chama `visit` para cada índice nas casas que cobrem `radius` em volta.
    fn for_each_within(&self, position: Vec2, radius: f32, mut visit: impl FnMut(usize)) {
        if self.head.is_empty() {
            return;
        }
        let span = (radius / self.cell).ceil() as i32;
        let (cx, cy) = self.cell_xy(position);
        for y in (cy - span).max(0)..=(cy + span).min(self.rows - 1) {
            for x in (cx - span).max(0)..=(cx + span).min(self.cols - 1) {
                let mut index = self.head[(y * self.cols + x) as usize];
                while index != u32::MAX {
                    visit(index as usize);
                    index = self.next[index as usize];
                }
            }
        }
    }

    /// Chama `visit` para cada índice nas 3×3 casas em volta da posição.
    #[inline]
    fn for_each_near(&self, position: Vec2, mut visit: impl FnMut(usize)) {
        let (cx, cy) = self.cell_xy(position);
        for y in (cy - 1).max(0)..=(cy + 1).min(self.rows - 1) {
            for x in (cx - 1).max(0)..=(cx + 1).min(self.cols - 1) {
                let mut index = self.head[(y * self.cols + x) as usize];
                while index != u32::MAX {
                    visit(index as usize);
                    index = self.next[index as usize];
                }
            }
        }
    }
}

/// V9.2.0: grade compacta para as molas das colônias. Guarda, casa por casa
/// e em memória contínua, uma cópia leve de cada fito e o seu índice. Dentro
/// da casa a ordem é decrescente de índice e as casas seguem linha a linha,
/// exatamente a ordem de visita da `FlatGrid` (lista encadeada): as somas de
/// força saem iguais bit a bit, mas a varredura dos vizinhos lê memória em
/// sequência em vez de saltar pela lista.
#[derive(Clone, Default)]
struct PackedGrid {
    cell: f32,
    cols: i32,
    rows: i32,
    starts: Vec<u32>,
    fill: Vec<u32>,
    index: Vec<u32>,
    items: Vec<PhytoLite>,
}

impl PackedGrid {
    fn build(&mut self, lite: &[PhytoLite], cell: f32) {
        self.cell = cell;
        self.cols = (WORLD_WIDTH / cell).ceil() as i32 + 1;
        self.rows = (WORLD_HEIGHT / cell).ceil() as i32 + 1;
        let cells = (self.cols * self.rows) as usize;
        self.starts.clear();
        self.starts.resize(cells + 1, 0);
        for item in lite {
            let cell = self.cell_index(item.position);
            self.starts[cell + 1] += 1;
        }
        for cell in 0..cells {
            self.starts[cell + 1] += self.starts[cell];
        }
        self.fill.clear();
        self.fill.extend_from_slice(&self.starts[..cells]);
        self.index.clear();
        self.index.resize(lite.len(), 0);
        self.items.clear();
        self.items.resize(lite.len(), PhytoLite::default());
        // De trás para frente: dentro de cada casa, índices decrescentes.
        for (position, item) in lite.iter().enumerate().rev() {
            let cell = self.cell_index(item.position);
            let slot = self.fill[cell] as usize;
            self.fill[cell] += 1;
            self.index[slot] = position as u32;
            self.items[slot] = *item;
        }
    }

    #[inline]
    fn cell_xy(&self, position: Vec2) -> (i32, i32) {
        (
            ((position.x / self.cell).floor() as i32).clamp(0, self.cols - 1),
            ((position.y / self.cell).floor() as i32).clamp(0, self.rows - 1),
        )
    }

    #[inline]
    fn cell_index(&self, position: Vec2) -> usize {
        let (x, y) = self.cell_xy(position);
        (y * self.cols + x) as usize
    }

    /// As 3×3 casas em volta, na ordem da `FlatGrid`: cada linha de 3 casas
    /// é um trecho contínuo.
    #[inline]
    fn for_each_near(&self, position: Vec2, mut visit: impl FnMut(usize, &PhytoLite)) {
        let (cx, cy) = self.cell_xy(position);
        let x0 = (cx - 1).max(0);
        let x1 = (cx + 1).min(self.cols - 1);
        for y in (cy - 1).max(0)..=(cy + 1).min(self.rows - 1) {
            let from = self.starts[(y * self.cols + x0) as usize] as usize;
            let to = self.starts[(y * self.cols + x1) as usize + 1] as usize;
            for slot in from..to {
                visit(self.index[slot] as usize, &self.items[slot]);
            }
        }
    }
}

/// Resultado das forças de um fito (sem alocar): força somada, rupturas e
/// ligações novas vistas pelo lado de menor id.
#[derive(Clone, Copy, Default)]
struct ColonyForce {
    force: Vec2,
    broken: [u32; PHYTOPLANKTON_MAX_LINKS],
    broken_count: u8,
    links: [u32; PHYTOPLANKTON_MAX_LINKS],
    link_count: u8,
    /// V6.0.3: vizinhos da mesma colônia por perto (borda = poucos).
    neighbours: u8,
}

impl ColonyForce {
    fn push_broken(&mut self, index: u32) {
        if (self.broken_count as usize) < PHYTOPLANKTON_MAX_LINKS {
            self.broken[self.broken_count as usize] = index;
            self.broken_count += 1;
        }
    }

    fn push_link(&mut self, index: u32) {
        if (self.link_count as usize) < PHYTOPLANKTON_MAX_LINKS {
            self.links[self.link_count as usize] = index;
            self.link_count += 1;
        }
    }
}

/// V6.0.5: cópia enxuta de um fito para as forças da colônia. Os vizinhos
/// são lidos milhares de vezes por tick; 24 bytes contíguos cabem no cache,
/// o fito inteiro (~100 bytes) não. Os valores são os mesmos: o resultado
/// não muda.
#[derive(Clone, Copy, Default)]
struct PhytoLite {
    position: Vec2,
    id: u32,
    colony: u32,
    cohesion: f32,
    pin: f32,
}

/// V13.3.0: projetado × vivido dos fitos mortos. Causa (0 idade, 1 comido,
/// 2 fome) × tamanho da colônia na morte (1, 2–9, 10–29, 30+).
#[derive(Clone, Default, Debug)]
pub struct PhytoLifeStats {
    /// [mortes, soma da vida projetada, soma da vida vivida]
    pub cells: [[[f64; 3]; 4]; 3],
}

impl PhytoLifeStats {
    pub fn bucket(size: u32) -> usize {
        match size {
            0..=1 => 0,
            2..=9 => 1,
            10..=29 => 2,
            _ => 3,
        }
    }

    pub fn add(&mut self, cause: usize, bucket: usize, projected: f64, lived: f64) {
        let cell = &mut self.cells[cause.min(2)][bucket.min(3)];
        cell[0] += 1.0;
        cell[1] += projected;
        cell[2] += lived;
    }
}

/// V13.3.0: ficha de um fito.
#[derive(Clone, Debug)]
pub struct PhytoReport {
    pub id: u32,
    pub position: Vec2,
    pub age_ticks: u32,
    pub lived: Option<u64>,
    pub projected_life: f32,
    pub projected_here: f32,
    pub stock: f32,
    pub stock_limit: f32,
    pub genome: u32,
    pub genes: [u8; 4],
    pub fractions: [f32; 3],
    pub light: f32,
    pub own_energy: f32,
    pub colony: u32,
    pub colony_size: u32,
    pub red: bool,
}

#[derive(Clone, Default)]
struct PhytoScratch {
    grid: PackedGrid,
    lite: Vec<PhytoLite>,
    ids: Vec<u32>,
    /// V6.0.5: fitos por casa de densidade (grade plana no lugar da tabela).
    density: Vec<u8>,
    spots: FlatGrid,
    /// V9.2.0: grade própria dos nascimentos (casa de 36), separada da grade
    /// de contato com a membrana (casa de 72), para cada uma manter o tamanho.
    birth_spots: FlatGrid,
    /// V9.4.0: grade dos fitos para a biomassa encostar na membrana.
    absorb_spots: FlatGrid,
    force: Vec<Vec2>,
    neighbours: Vec<u8>,
    broken: Vec<(usize, usize)>,
    new_links: Vec<(usize, usize)>,
    parent: Vec<u32>,
    roots: Vec<(u32, u32)>,
    slot_of_root: Vec<u32>,
    label_of_root: Vec<u32>,
    sums: Vec<(Vec2, f32)>,
    /// V6.0.3: por vaga de colônia: reserva, nós e grossura.
    slot_reserve: Vec<f32>,
    slot_nodes: Vec<u32>,
    slot_thickness: Vec<f32>,
    /// V6.0.6: fitos por vaga (para o tamanho mínimo da colônia).
    slot_count: Vec<u32>,
}

/// Genoma aleatório de fito (cada bit com 50%).
fn random_phytoplankton_genome(random_state: &mut u64) -> u32 {
    let low = (next_random_unit_from(random_state) * 65_536.0) as u32 & 0xFFFF;
    let high = (next_random_unit_from(random_state) * 65_536.0) as u32 & 0xFFFF;
    low | (high << 16)
}

/// Filho herda o genoma; cada bit tem `flip` de chance de virar.
fn mutate_phytoplankton_genome(genome: u32, flip: f32, random_state: &mut u64) -> u32 {
    let mut child = genome;
    if flip <= 0.0 {
        return child;
    }
    for bit in 0..32 {
        if next_random_unit_from(random_state) < flip {
            child ^= 1 << bit;
        }
    }
    child
}

/// Corpo físico da célula e os seus estados de decisão.
#[derive(Clone)]
pub struct Organism {
    pub id: u64,
    pub position: Vec2,
    pub energy: f32,
    pub age_ticks: u64,
    /// Alelo de longevidade: codifica a idade máxima independente do cérebro.
    pub longevity_gene: LongevityGene,
    pub generation: u32,
    pub children_produced: u32,
    pub crowding_violation: bool,
    /// Deslocamento causado por outras células no tick físico anterior.
    /// Não inclui nado próprio nem corrente ambiental.
    pub external_force: Vec2,
    pub motors: MotorOutput,
    pub sensors: SensorInput,
    pub brain: Brain,
    pub genome: Genome,
    /// V7.1.0: fadiga de Queimar e de Fagocitar (0 a 1; vai no checkpoint).
    pub burn_fatigue: f32,
    pub phagocytosis_fatigue: f32,
    /// V10.0.0: genealogia (fora do checkpoint; vai num bloco à parte).
    /// `parent_id` 0 = sem mãe conhecida (fundadora).
    pub parent_id: u64,
    pub lineage_node: u32,
    pub birth_tick: u64,
    /// V10.0.2: avó (mãe da mãe) e bits que mudaram em relação à mãe no
    /// nascimento (até 64). Não vão no save.
    pub grandparent_id: u64,
    pub birth_flips: Vec<u16>,
    /// Nasceu nesta sessão (tem `birth_flips` de verdade).
    pub birth_recorded: bool,
    /// V7.1.0: neste tick o motor já foi cobrado com alvo (transitório).
    burn_had_target: bool,
    phagocytosis_had_target: bool,
}

impl Organism {
    pub fn species(&self) -> Species {
        self.genome.species()
    }

    /// O corpo inicia em 1R e cresce sem teto. A energia cresce em área, logo
    /// o raio usa raiz quadrada: dobrar o raio exige quadruplicar a área.
    pub fn physical_radius(&self) -> f32 {
        physical_radius_for_energy(self.energy)
    }

    pub fn maximum_age_ticks(&self) -> u64 {
        self.longevity_gene.maximum_age_ticks()
    }

    /// Fração de eficiência metabólica restante. Chega a 0 no tick final,
    /// enquanto o multiplicador de custo usa um piso apenas para não dividir
    /// por zero antes de a remoção por idade ocorrer no mesmo tick.
    pub fn energy_efficiency(&self) -> f32 {
        let progress = self.age_ticks as f32 / self.maximum_age_ticks().max(1) as f32;
        let denominator = SENESCENCE_CURVATURE.dexp() - 1.0;
        (1.0 - ((SENESCENCE_CURVATURE * progress.clamp(0.0, 1.0)).dexp() - 1.0) / denominator)
            .clamp(0.0, 1.0)
    }

    fn energy_cost_multiplier(&self) -> f32 {
        1.0 / self.energy_efficiency().max(0.02)
    }

    fn physical_area_scale(&self) -> f32 {
        let radius_ratio = self.physical_radius() / CELL_RADIUS;
        radius_ratio.dpowf(BODY_COST_RADIUS_EXPONENT)
    }

    /// O corpo maior capta alimento com eficiência volumétrica, como na
    /// emissão química. O alelo hereditário multiplica essa capacidade.
    fn food_sensor_size_scale(&self) -> f32 {
        (self.physical_radius() / CELL_RADIUS).powi(3)
    }

    pub fn food_sensor_range(&self) -> f32 {
        let raw_range = self.genome.food_sensor_range() * self.food_sensor_size_scale();
        soften_food_sensor_range(raw_range)
    }

    /// O gene mais amplo cobra mais por órgão sensorial; crescer o corpo só
    /// cobra a área (r²), enquanto o alcance ganha o volume (r³). Isso torna
    /// o sensor mais eficiente por energia em células grandes.
    pub fn food_sensor_energy_cost(&self) -> f32 {
        let genetic_scale = self.genome.food_sensor_range() / DEFAULT_FOOD_SENSOR_RANGE;
        let body_area_scale = (self.physical_radius() / CELL_RADIUS).powi(2);
        DEFAULT_FOOD_SENSOR_ENERGY_COST * genetic_scale.powi(2) * body_area_scale
    }

    /// Corpos maiores têm mais massa/inércia: sua velocidade própria máxima
    /// diminui pela raiz do raio relativo, sem alterar a corrente ambiental.
    fn maximum_swim_speed(&self) -> f32 {
        crate::config::MAX_SWIM_SPEED / (self.physical_radius() / CELL_RADIUS).sqrt()
    }
}

/// Registro hereditário auxiliar de 16 bits. Ele é explicitamente excluído
/// das métricas de `Genome`: trata-se de fisiologia temporal, não de cérebro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LongevityGene {
    allele: u16,
}

impl Default for LongevityGene {
    fn default() -> Self {
        Self::from_age_ticks(DEFAULT_LIFESPAN_TICKS)
    }
}

impl LongevityGene {
    fn founder(random: f32, configuration: InitialNeuralConfiguration) -> Self {
        if configuration == InitialNeuralConfiguration::ValidatedV2 {
            let span =
                VALIDATED_V2_FOUNDER_LIFESPAN_MAX_TICKS - VALIDATED_V2_FOUNDER_LIFESPAN_MIN_TICKS;
            let age = VALIDATED_V2_FOUNDER_LIFESPAN_MIN_TICKS
                + (span as f32 * random.clamp(0.0, 1.0)).round() as u64;
            return Self::from_age_ticks(age);
        }
        // Fundadores já têm uma variação leve (±15%); evolução posterior
        // acontece por mutação binária deste alelo.
        let variation = 0.85 + random.clamp(0.0, 1.0) * 0.30;
        Self::from_age_ticks((DEFAULT_LIFESPAN_TICKS as f32 * variation).round() as u64)
    }

    pub fn maximum_age_ticks(self) -> u64 {
        let range = MAX_LIFESPAN_TICKS - MIN_LIFESPAN_TICKS;
        MIN_LIFESPAN_TICKS + (range * self.allele as u64) / u16::MAX as u64
    }

    fn from_age_ticks(age_ticks: u64) -> Self {
        let clamped = age_ticks.clamp(MIN_LIFESPAN_TICKS, MAX_LIFESPAN_TICKS);
        let range = MAX_LIFESPAN_TICKS - MIN_LIFESPAN_TICKS;
        Self {
            allele: (((clamped - MIN_LIFESPAN_TICKS) * u16::MAX as u64) / range) as u16,
        }
    }

    fn from_legacy_age(age_ticks: u64) -> Self {
        // Uma run antiga não tinha telômero. Ao restaurá-la, damos uma janela
        // de reprodução razoável acima da idade que ela já alcançou.
        Self::from_age_ticks(age_ticks.saturating_add(DEFAULT_LIFESPAN_TICKS))
    }

    pub fn allele(self) -> u16 {
        self.allele
    }

    /// V9.1.0 (A3): alelo lido do genoma.
    pub fn from_allele(allele: u16) -> Self {
        Self { allele }
    }
}

/// Livro-caixa de energia das células (V6.0.0). Só conta: nenhum valor daqui
/// volta para a simulação, então o resultado com a mesma seed não muda.
///
/// Todos os campos são acumulados desde a criação do mundo (ou desde a carga
/// de um checkpoint, quando `opening` guarda a energia que já existia). A
/// conferência é `balance() ≈ energia total das células`.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct EnergyLedger {
    /// Energia das células que já existiam ao carregar um checkpoint/run.
    pub opening: f64,
    /// Fundadores e células inseridas pela interface.
    pub inserted: f64,
    /// Ganho efetivo comendo fitoplâncton (depois do teto).
    pub food: f64,
    /// Parte da comida que passou do limite de energia e se perdeu.
    pub food_cap_loss: f64,
    /// Ganho efetivo comendo outras células (depois do teto).
    pub prey: f64,
    /// Energia das células removidas por fagocitose.
    pub prey_removed: f64,
    /// Energia transferida por doação (sai de uma célula, entra na outra).
    pub donated: f64,
    pub basal: f64,
    pub swim: f64,
    pub mental: f64,
    pub pheromone: f64,
    pub food_sensor: f64,
    /// Acréscimo dos custos acima causado pela idade (senescência).
    pub senescence: f64,
    /// Custo de ativar a fagocitose (sucção).
    pub suction: f64,
    /// Taxa operacional da doação.
    pub donation_cost: f64,
    /// V6.0.4: energia gasta queimando membrana (motor Queimar).
    pub burn: f64,
    /// V6.1.0: ganho efetivo comendo biomassa.
    pub biomass: f64,
    /// V7.1.0: Queimar e Fagocitar ligados **sem alvo** (gasto sem efeito).
    pub idle_action: f64,
    /// V7.1.0: canal de doação aberto.
    pub donation_open: f64,
    /// V7.1.0: órgãos dos sensores lidos.
    pub sensor_organs: f64,
    /// V7.1.0: energia perdida nas divisões.
    pub division_loss: f64,
    /// Energia de quem morreu de idade.
    pub death_age: f64,
    /// Energia de quem morreu de fome (zero ou negativa).
    pub death_starvation: f64,
}

impl EnergyLedger {
    /// Custos de existir e agir (sem perdas por morte).
    pub fn costs(&self) -> f64 {
        self.basal
            + self.swim
            + self.mental
            + self.pheromone
            + self.food_sensor
            + self.senescence
            + self.suction
            + self.donation_cost
            + self.burn
            + self.idle_action
            + self.donation_open
            + self.sensor_organs
    }

    /// Energia que deveria estar nas células agora, pelas contas.
    pub fn balance(&self) -> f64 {
        self.opening + self.inserted + self.food + self.prey + self.biomass
            - self.prey_removed
            - self.costs()
            - self.division_loss
            - self.death_age
            - self.death_starvation
    }
}

/// V7.1.0: decisões caras. Ligar um motor já é fazer a ação: o gasto vem
/// com ou sem alvo, cresce com o uso contínuo (fadiga) e os sensores lidos
/// entram no metabolismo. Controles da sessão (não vão no checkpoint); com
/// [`DecisionCosts::legacy`] a regra volta a ser a da V7.0.0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecisionCosts {
    /// Fração do custo de Queimar e Fagocitar cobrada **sem alvo** (1 = igual
    /// ao custo com alvo; 0 = regra antiga, só com alvo).
    pub idle_charge: f32,
    /// Energia da fagocitose por tick, com ativação 1, numa célula de raio R.
    pub phagocytosis_cost: f32,
    /// Quanto a fadiga multiplica o custo: custo × (1 + ganho × fadiga).
    pub fatigue_gain: f32,
    /// Queimar e Fagocitar só agem com ativação a partir daqui (abaixo,
    /// pagam e não fazem nada).
    pub action_threshold: f32,
    /// Fração da energia do pai que se perde em cada divisão.
    pub division_loss: f32,
    /// Custo por tick de deixar o canal de doação aberto (ativação 1, raio R).
    pub donation_open_cost: f32,
    /// Multiplica o custo da emissão **ativa** de PG e P1–P3 (a basal de PG
    /// não muda).
    pub signal_cost_multiplier: f32,
    /// Custo por tick de cada sensor lido (visão fora, já paga pelo gene);
    /// sensores químicos (PG, P1–P3, PF) contam em dobro.
    pub sensor_cost: f32,
}

pub const DEFAULT_IDLE_CHARGE: f32 = 1.0;
pub const DEFAULT_DECISION_PHAGOCYTOSIS_COST: f32 = 0.40;
pub const DEFAULT_FATIGUE_GAIN: f32 = 4.0;
/// V9.1.0 (A2): o limiar fixo saiu; cada neurônio tem o seu no genoma.
pub const DEFAULT_ACTION_THRESHOLD: f32 = 0.0;
pub const DEFAULT_DIVISION_LOSS: f32 = 0.05;
pub const DEFAULT_DONATION_OPEN_COST: f32 = 0.05;
pub const DEFAULT_SIGNAL_COST_MULTIPLIER: f32 = 20.0;
pub const DEFAULT_SENSOR_ORGAN_COST: f32 = 0.0015;
/// Fadiga: sobe 0,01 × ativação por tick ligado e desce 0,005 × (1 − ativação).
const FATIGUE_RISE: f32 = 0.01;
const FATIGUE_RECOVERY: f32 = 0.005;
/// Sensores com custo de órgão: todos menos a visão (slots 0–3). A
/// claridade do sol (V13.2.0, slots 28–30) paga como os outros órgãos.
const SENSOR_ORGAN_MASK: u32 = (1u32 << 31) - 1 - 0b1111;
/// Sensores químicos (PG..P3y nos slots 9–20 e PF..PFy nos 23–25): custo em dobro.
const CHEMICAL_SENSOR_MASK: u32 = ((1u32 << 21) - (1u32 << 9)) | (0b111u32 << 23);

impl Default for DecisionCosts {
    fn default() -> Self {
        Self {
            idle_charge: DEFAULT_IDLE_CHARGE,
            phagocytosis_cost: DEFAULT_DECISION_PHAGOCYTOSIS_COST,
            fatigue_gain: DEFAULT_FATIGUE_GAIN,
            action_threshold: DEFAULT_ACTION_THRESHOLD,
            division_loss: DEFAULT_DIVISION_LOSS,
            donation_open_cost: DEFAULT_DONATION_OPEN_COST,
            signal_cost_multiplier: DEFAULT_SIGNAL_COST_MULTIPLIER,
            sensor_cost: DEFAULT_SENSOR_ORGAN_COST,
        }
    }
}

impl DecisionCosts {
    /// A regra da V7.0.0: nada disto existe.
    pub fn legacy() -> Self {
        Self {
            idle_charge: 0.0,
            phagocytosis_cost: MAX_PHAGOCYTOSIS_ENERGY_COST,
            fatigue_gain: 0.0,
            action_threshold: 0.0,
            division_loss: 0.0,
            donation_open_cost: 0.0,
            signal_cost_multiplier: 1.0,
            sensor_cost: 0.0,
        }
    }

    fn clamped(self) -> Self {
        Self {
            idle_charge: self.idle_charge.clamp(0.0, 2.0),
            phagocytosis_cost: self.phagocytosis_cost.clamp(0.0, 5.0),
            fatigue_gain: self.fatigue_gain.clamp(0.0, 20.0),
            action_threshold: self.action_threshold.clamp(0.0, 0.95),
            division_loss: self.division_loss.clamp(0.0, 0.5),
            donation_open_cost: self.donation_open_cost.clamp(0.0, 2.0),
            signal_cost_multiplier: self.signal_cost_multiplier.clamp(0.0, 200.0),
            sensor_cost: self.sensor_cost.clamp(0.0, 0.1),
        }
    }
}

fn fatigue_multiplier(gain: f32, fatigue: f32) -> f32 {
    1.0 + gain * fatigue
}

fn next_fatigue(fatigue: f32, activation: f32) -> f32 {
    let activation = activation.clamp(0.0, 1.0);
    (fatigue + FATIGUE_RISE * activation - FATIGUE_RECOVERY * (1.0 - activation)).clamp(0.0, 1.0)
}

/// Energia de Queimar por tick (a mesma fórmula da V6.0.4).
fn burn_energy(intensity: f32, cost_per_point: f32, activation: f32, size: f32) -> f32 {
    let points = intensity * activation * size;
    points * cost_per_point / size.sqrt()
}

/// V7.0.0: medidas de comportamento das células. Como o livro-caixa, só
/// conta: nada daqui volta para a simulação. Acumula desde a criação do mundo
/// ou desde a carga de uma run (não vai para o checkpoint).
///
/// Índices dos motores: ver [`BEHAVIOR_MOTORS`].
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct BehaviorStats {
    /// Soma, tick a tick, do número de células vivas (célula-ticks).
    pub cell_ticks: f64,
    /// Célula-ticks com o motor acima de [`BEHAVIOR_ACTIVE_THRESHOLD`].
    pub active: [f64; BEHAVIOR_MOTOR_COUNT],
    /// Soma das ativações do motor.
    pub activation: [f64; BEHAVIOR_MOTOR_COUNT],
    /// Soma das ativações em ticks em que o motor tinha alvo (fagocitar:
    /// presa ao alcance; doar: doação feita; queimar: membrana encostada).
    pub effective: [f64; BEHAVIOR_MOTOR_COUNT],
    /// Soma, por célula-tick, do número de sensores externos lidos.
    pub sensors_read: f64,
}

pub const BEHAVIOR_MOTOR_COUNT: usize = 9;
/// Nado, reproduzir, fagocitar, PG, P1, P2, P3, doar, queimar.
pub const BEHAVIOR_MOTORS: [&str; BEHAVIOR_MOTOR_COUNT] =
    ["nado", "reproduzir", "fagocitar", "pg", "p1", "p2", "p3", "doar", "queimar"];
pub const BEHAVIOR_SWIM: usize = 0;
pub const BEHAVIOR_PHAGOCYTOSE: usize = 2;
pub const BEHAVIOR_DONATE: usize = 7;
pub const BEHAVIOR_BURN: usize = 8;
/// Ativação a partir da qual o motor conta como "ligado".
pub const BEHAVIOR_ACTIVE_THRESHOLD: f32 = 0.1;

impl BehaviorStats {
    fn record(&mut self, organism: &Organism) {
        let m = &organism.motors;
        let values = [
            m.left.max(m.right).max(m.up).max(m.down),
            m.reproduce,
            m.phagocytose,
            m.emit_pg,
            m.emit_p1,
            m.emit_p2,
            m.emit_p3,
            m.donate,
            m.burn,
        ];
        self.cell_ticks += 1.0;
        for (index, value) in values.into_iter().enumerate() {
            self.activation[index] += value as f64;
            if value > BEHAVIOR_ACTIVE_THRESHOLD {
                self.active[index] += 1.0;
            }
        }
        self.sensors_read += organism.brain.external_reads().count_ones() as f64;
    }
}

/// Estado mutável da câmara. Não sabe desenhar nem toma decisões neurais.
#[derive(Clone)]
pub struct World {
    pub tick: u64,
    pub births_total: u64,
    pub deaths_total: u64,
    /// Nascimentos disparados pelo motor Reproduzir dentro da faixa viável.
    pub births_by_neural_decision_total: u64,
    /// Nascimentos disparados pelo limite físico obrigatório de energia.
    pub births_by_energy_limit_total: u64,
    /// Mortes cujo motivo foi energia zerada durante o metabolismo.
    pub deaths_by_starvation_total: u64,
    /// Mortes por fagocitose concluída por outra célula.
    pub deaths_by_phagocytosis_total: u64,
    /// Mortes ao alcançar o limite hereditário de longevidade.
    pub deaths_by_age_total: u64,
    /// V13.6.0: sol que anda (deriva da malha de luz). Regra da sessão: não
    /// vai no checkpoint; o deslocamento sai do tick.
    pub sun_drift: SunDrift,
    /// V13.6.0: idades ao morrer e ao dividir, para comparar a vida das
    /// células com o período das Estações. Só medição: não muda nada no
    /// mundo e não vai no checkpoint.
    pub life_stats: LifeStats,
    /// V14.0.0: contagens por espécie, na ordem de `Species`.
    pub species_stats: [SpeciesStats; 3],
    /// V14.0.0: energia mínima para o canibal se dividir. Regra do mundo: não
    /// vai no checkpoint, como as outras.
    pub cannibal_reproduction_minimum: f32,
    /// V14.0.0: multiplica o que o canibal gasta por tick para viver e nadar
    /// (1 = igual ao vegetariano). Com menos, ele aguenta mais tempo sem comer.
    pub cannibal_upkeep: f32,
    /// Livro-caixa de energia das células (V6.0.0). Não vai no checkpoint.
    pub ledger: EnergyLedger,
    /// V7.0.0: medidas de comportamento (só contam).
    pub behavior: BehaviorStats,
    /// Fagocitoses em curso no último tick (Behavior Spotter).
    pub phagocytosis_pulls: Vec<PhagocytosisPull>,
    /// Luz basal, intensidade e limiar (V5.1). Não vai no checkpoint: a
    /// interface guarda nas configurações e reaplica.
    pub sun: SunSettings,
    /// Vida máxima e chance de multiplicação do fitoplâncton por casa da
    /// malha (V5.1.3). Refeita sozinha quando mapa, sol, vida-base ou taxa
    /// mudam; não vai no checkpoint.
    light_table: LightTable,
    /// Limiar atual para o motor neural poder reproduzir. É exposto para a
    /// demografia desenhar a referência correta de energia.
    pub reproduction_minimum: f32,
    /// Probabilidade configurável de uma partícula iluminada se duplicar em
    /// um tick. Fica no mundo porque é uma regra física viva, não apenas UI.
    pub phytoplankton_reproduction_rate: f32,
    /// V6.0.1: estoque em que o fito se divide. Não vai no checkpoint.
    pub phytoplankton_stock_limit: f32,
    /// V6.0.1: chance de flip por bit no genoma do fito. Não vai no checkpoint.
    pub phytoplankton_bit_flip: f32,
    /// V11.0.5: genes mutadores (mutação da mutação) ligados. Desligado, todo bit muta na taxa base.
    pub mutators_enabled: bool,
    /// V9.4.0: metabolismo do fito (energia do estoque gasta por tick).
    pub phytoplankton_metabolism: f32,
    /// V9.4.0: fitos mortos de fome desde a abertura (diagnóstico; não vai no checkpoint).
    pub phytoplankton_starved: u64,
    /// V9.5.0: nascimento de cada colônia viva: (tick, colônia de onde ela se
    /// partiu, ou 0). Não vai no checkpoint: num save carregado, a idade conta
    /// da abertura.
    colony_born: std::collections::HashMap<u32, (u64, u32)>,
    /// V9.5.2: trechos de membrana rompidos pelo Queimar (contagem desde a
    /// abertura) e por colônia (não vão no checkpoint).
    pub membrane_breaches_total: u64,
    colony_breaches: std::collections::HashMap<u32, u32>,
    /// V6.0.2: próximos ids de fito e de colônia (0 = recalcular pelo maior
    /// id existente; não vão no checkpoint).
    next_phyto_id: u32,
    next_colony_id: u32,
    /// V6.0.2: algo pode ter partido uma colônia; refazer na limpeza.
    colony_dirty: bool,
    /// V6.0.2: há fito sem colônia de verdade (id novo); refazer já.
    colony_relabel_now: bool,
    /// V6.0.2: número de vagas densas de colônia (para o PF).
    colony_slots: u32,
    /// V6.0.2: memória reaproveitada entre ticks (não vai no checkpoint).
    phyto_scratch: PhytoScratch,
    /// V13.3.0: projetado × vivido dos fitos mortos (não vai no checkpoint).
    pub phyto_life: PhytoLifeStats,
    /// V6.0.3: controles da membrana (não vão no checkpoint).
    pub membrane_knee: f32,
    pub membrane_decay: f32,
    /// V6.0.6: tamanho mínimo da colônia para ter membrana.
    pub membrane_min_colony: f32,
    /// V6.0.6: grossura mínima para bloquear.
    pub membrane_block: f32,
    /// V6.0.6: teto da grossura.
    pub membrane_max: f32,
    pub membrane_regen: f32,
    pub membrane_tension: f32,
    /// V6.0.4: motor Queimar (pontos por tick em raio R e energia por ponto)
    /// e adesão da membrana à célula. Não vão no checkpoint.
    pub burn_intensity: f32,
    pub burn_cost: f32,
    pub membrane_adhesion: f32,
    /// V8.1.0: peso pela energia guardada. `None` = regra antiga (pelo raio).
    /// Controle da sessão; não vai no checkpoint.
    pub movement_weight: Option<MovementWeight>,
    /// V7.1.0: decisões caras (controles da sessão; não vão no checkpoint).
    pub decision_costs: DecisionCosts,
    /// V6.1.0: biomassa (vai no checkpoint), controles e livro-caixa dela.
    pub biomass: Vec<Biomass>,
    pub biomass_settings: BiomassSettings,
    /// V13.7.0: multiplica a energia que o predador ganha com a presa (1 = a
    /// energia dela). Regra do mundo: não vai no checkpoint, como as outras.
    pub prey_value: f32,
    pub biomass_ledger: BiomassLedger,
    biomass_grid: BiomassGrid,
    pub energy_capacity: f32,
    pub food: Vec<Phytoplankton>,
    pub organisms: Vec<Organism>,
    /// V6.0.7: pré-aquecimento. Fundadores esperando o fito crescer; entram
    /// todos de uma vez quando há `warmup_phyto_target` fitos no mapa.
    pub pending_founders: Vec<Genome>,
    pub warmup_phyto_target: usize,
    /// V6.0.7: tick em que os fundadores do pré-aquecimento entraram.
    pub founders_released_at: Option<u64>,
    /// V14.0.0: canibais fundadores esperando haver `cannibal_prey_target`
    /// vegetarianos vivos. Como no pré-aquecimento, não vão no checkpoint.
    pub waiting_cannibals: Vec<Genome>,
    pub cannibal_prey_target: usize,
    /// V10.0.0: árvore de linhagens (não muda a simulação).
    pub genealogy: Genealogy,
    pub map: MapDefinition,
    /// Fotografia química apenas do tick atual; não é persistida em saves.
    pub pheromones: PheromoneField,
    desert_spawn_credit: f32,
    fertile_spawn_credit: f32,
    next_organism_id: u64,
    random_state: u64,
    anti_cramming: AntiCrammingConfig,
    pub crowding: CrowdingMetrics,
    /// Calcular também os sensores que nenhuma ligação lê (comportamento
    /// anterior à V3.0.4). Não muda o que as células fazem; só serve para
    /// comparar o estado salvo com versões antigas. Não é gravado em saves.
    pub full_sensors: bool,
}

impl World {
    pub fn new(seed: u64, initial_cells: usize) -> Self {
        Self::new_with_map(seed, initial_cells, MapDefinition::default())
    }

    pub fn new_with_map(seed: u64, initial_cells: usize, map: MapDefinition) -> Self {
        Self::new_with_initial_neural_configuration(
            seed,
            initial_cells,
            map,
            InitialNeuralConfiguration::Classic,
        )
    }

    pub fn new_with_initial_neural_configuration(
        seed: u64,
        initial_cells: usize,
        map: MapDefinition,
        initial_neural_configuration: InitialNeuralConfiguration,
    ) -> Self {
        Self::new_with_initial_population(
            seed,
            initial_cells,
            map,
            initial_neural_configuration,
            &[],
        )
    }

    /// Cria um mundo a partir de uma população fundadora opcional. A piscina
    /// é usada só no tick zero: os indivíduos começam em posições e energia
    /// novas, mas carregam genomas reais extraídos de uma run validada.
    pub fn new_with_initial_population(
        seed: u64,
        initial_cells: usize,
        map: MapDefinition,
        initial_neural_configuration: InitialNeuralConfiguration,
        validated_genomes: &[Genome],
    ) -> Self {
        let mut world = Self {
            tick: 0,
            births_total: 0,
            deaths_total: 0,
            births_by_neural_decision_total: 0,
            births_by_energy_limit_total: 0,
            deaths_by_starvation_total: 0,
            deaths_by_phagocytosis_total: 0,
            deaths_by_age_total: 0,
            sun_drift: SunDrift::default(),
            life_stats: LifeStats::default(),
            species_stats: Default::default(),
            cannibal_reproduction_minimum: DEFAULT_CANNIBAL_REPRODUCTION_MINIMUM,
            cannibal_upkeep: DEFAULT_CANNIBAL_UPKEEP,
            ledger: EnergyLedger::default(),
            behavior: BehaviorStats::default(),
            phagocytosis_pulls: Vec::new(),
            sun: SunSettings::default(),
            light_table: LightTable::default(),
            phyto_life: PhytoLifeStats::default(),
            reproduction_minimum: MAX_ENERGY,
            phytoplankton_reproduction_rate: DEFAULT_PHYTOPLANKTON_GENERATION,
            phytoplankton_stock_limit: DEFAULT_PHYTOPLANKTON_STOCK_LIMIT,
            phytoplankton_bit_flip: DEFAULT_PHYTOPLANKTON_BIT_FLIP,
            mutators_enabled: true,
            phytoplankton_metabolism: DEFAULT_PHYTOPLANKTON_METABOLISM,
            phytoplankton_starved: 0,
            colony_born: std::collections::HashMap::new(),
            membrane_breaches_total: 0,
            colony_breaches: std::collections::HashMap::new(),
            next_phyto_id: 0,
            next_colony_id: 0,
            colony_dirty: true,
            colony_relabel_now: true,
            colony_slots: 0,
            phyto_scratch: PhytoScratch::default(),
            membrane_knee: DEFAULT_MEMBRANE_KNEE,
            membrane_decay: DEFAULT_MEMBRANE_DECAY,
            membrane_min_colony: DEFAULT_MEMBRANE_MIN_COLONY,
            pending_founders: Vec::new(),
            waiting_cannibals: Vec::new(),
            cannibal_prey_target: 0,
            warmup_phyto_target: 0,
            founders_released_at: None,
            genealogy: Genealogy::default(),
            membrane_block: DEFAULT_MEMBRANE_BLOCK,
            membrane_max: DEFAULT_MEMBRANE_MAX,
            membrane_regen: DEFAULT_MEMBRANE_REGEN,
            membrane_tension: DEFAULT_MEMBRANE_TENSION,
            burn_intensity: DEFAULT_BURN_INTENSITY,
            burn_cost: DEFAULT_BURN_COST,
            membrane_adhesion: DEFAULT_MEMBRANE_ADHESION,
            movement_weight: None,
            decision_costs: DecisionCosts::default(),
            biomass: Vec::new(),
            biomass_settings: BiomassSettings::default(),
            prey_value: 1.0,
            biomass_ledger: BiomassLedger::default(),
            biomass_grid: BiomassGrid::default(),
            energy_capacity: MAX_ENERGY,
            food: Vec::new(),
            organisms: Vec::new(),
            map,
            pheromones: PheromoneField::default(),
            desert_spawn_credit: 0.0,
            fertile_spawn_credit: 0.0,
            next_organism_id: 0,
            random_state: seed,
            anti_cramming: AntiCrammingConfig::default(),
            crowding: CrowdingMetrics::default(),
            full_sensors: false,
        };

        let mut validated_order: Vec<usize> = (0..validated_genomes.len()).collect();
        for index in (1..validated_order.len()).rev() {
            let swap_index = (world.next_random_unit() * (index + 1) as f32) as usize;
            validated_order.swap(index, swap_index.min(index));
        }
        for initial_index in 0..initial_cells {
            let inherited_genome = if matches!(
                initial_neural_configuration,
                InitialNeuralConfiguration::ValidatedV1 | InitialNeuralConfiguration::ValidatedV2
            ) {
                validated_order
                    .get(initial_index % validated_order.len().max(1))
                    .map(|index| validated_genomes[*index].clone())
            } else {
                None
            };
            world.spawn_organism(initial_neural_configuration, inherited_genome);
        }
        for _ in 0..12 {
            world.spawn_food_anywhere();
        }
        world
    }

    /// Modo Amadeus: uma única amarração neural aleatória, posicionada no
    /// centro geométrico da câmara. A linhagem posterior segue as regras
    /// normais de reprodução e mutação.
    pub fn new_amadeus_with_map(seed: u64, map: MapDefinition) -> Self {
        Self::new_amadeus_with_initial_neural_configuration(
            seed,
            map,
            InitialNeuralConfiguration::Classic,
        )
    }

    pub fn new_amadeus_with_initial_neural_configuration(
        seed: u64,
        map: MapDefinition,
        initial_neural_configuration: InitialNeuralConfiguration,
    ) -> Self {
        Self::new_amadeus_with_initial_population(seed, map, initial_neural_configuration, &[])
    }

    pub fn new_amadeus_with_initial_population(
        seed: u64,
        map: MapDefinition,
        initial_neural_configuration: InitialNeuralConfiguration,
        validated_genomes: &[Genome],
    ) -> Self {
        // Amadeus usa o medóide genético da população validada: o fundador
        // mais parecido, em média, com o grupo. Isso é determinístico e evita
        // escolher um outlier aleatório como demonstrador da linhagem.
        let representative: Vec<Genome> = validated_genomes
            .iter()
            .enumerate()
            .max_by(|(left_index, left), (right_index, right)| {
                let score = |candidate: &Genome| {
                    validated_genomes
                        .iter()
                        .map(|other| candidate.similarity_to(other))
                        .sum::<f32>()
                };
                score(left)
                    .total_cmp(&score(right))
                    .then_with(|| left_index.cmp(right_index))
            })
            .map(|(_, genome)| vec![genome.clone()])
            .unwrap_or_default();
        let mut world = Self::new_with_initial_population(
            seed,
            1,
            map,
            initial_neural_configuration,
            &representative,
        );
        if let Some(organism) = world.organisms.first_mut() {
            organism.position = vec2(WORLD_WIDTH * 0.5, WORLD_HEIGHT * 0.5);
        }
        world
    }

    /// Avança um tick lógico completo do ecossistema.
    ///
    /// Este é o orquestrador das regras biológicas: ele não desenha a tela e
    /// não decide quantos ticks por segundo serão calculados. `simulation_worker`
    /// em `app.rs` o chama; aqui definimos somente a ordem dos fenômenos de um
    /// único instante do mundo.
    ///
    /// Roteiro de leitura, na mesma ordem do código:
    /// 1. relógio e limites de reprodução; 2. emissão de alimento;
    /// 3. campo de feromônios; 4. sensores; 5. cérebro e motores;
    /// 6. movimento do alimento; 7. movimento das células;
    /// 8. interações físicas; 9. custo energético; 10. mortes;
    /// 11. alimentação; 12. remoção de alimento; 13. reprodução.
    ///
    /// A taxa de emissão é acumulada: 0,12/tick produz uma nova partícula a
    /// cada 8 ou 9 ticks, sem depender do FPS da tela.
    pub fn tick(
        &mut self,
        flow: &FlowField,
        desert_emission_per_tick: f32,
        _legacy_sunlight_emission_per_tick: f32,
        lifetime_ticks: u32,
        food_energy: f32,
        mental_energy_cost: f32,
        reproduction_minimum: f32,
        reproduction_limit: f32,
    ) {
        let mut observer = NoopTickObserver;
        self.tick_with_observer(
            flow,
            desert_emission_per_tick,
            _legacy_sunlight_emission_per_tick,
            lifetime_ticks,
            food_energy,
            mental_energy_cost,
            reproduction_minimum,
            reproduction_limit,
            &mut observer,
        );
    }

    /// Executa exatamente as mesmas regras de [`Self::tick`], medindo o
    /// tempo gasto em cada etapa. Destinado ao benchmark headless, nunca ao
    /// loop normal da interface.
    pub fn tick_profiled(
        &mut self,
        flow: &FlowField,
        desert_emission_per_tick: f32,
        _legacy_sunlight_emission_per_tick: f32,
        lifetime_ticks: u32,
        food_energy: f32,
        mental_energy_cost: f32,
        reproduction_minimum: f32,
        reproduction_limit: f32,
    ) -> TickProfile {
        let mut observer = ProfileTickObserver::default();
        self.tick_with_observer(
            flow,
            desert_emission_per_tick,
            _legacy_sunlight_emission_per_tick,
            lifetime_ticks,
            food_energy,
            mental_energy_cost,
            reproduction_minimum,
            reproduction_limit,
            &mut observer,
        );
        observer.into_profile()
    }

    fn tick_with_observer<Observer: TickObserver>(
        &mut self,
        flow: &FlowField,
        desert_emission_per_tick: f32,
        _legacy_sunlight_emission_per_tick: f32,
        lifetime_ticks: u32,
        food_energy: f32,
        mental_energy_cost: f32,
        reproduction_minimum: f32,
        reproduction_limit: f32,
        observer: &mut Observer,
    ) {
        // ── Etapa 1: tempo e limites desta rodada ────────────────────────
        observer.begin(TickPhase::Clock);
        self.tick += 1;
        // V13.6.0: o sol que anda. Sem deriva o deslocamento fica em zero e a
        // luz é lida exatamente como antes.
        self.map.sun_offset = self.sun_drift.offset(self.tick, self.map.arena);
        let reproduction_minimum = reproduction_minimum.max(1.0);
        let reproduction_limit = reproduction_limit.max(reproduction_minimum);
        self.reproduction_minimum = reproduction_minimum;
        self.energy_capacity = reproduction_limit;
        observer.end(TickPhase::Clock);
        // ── Etapa 2: emissão de fitoplâncton ─────────────────────────────
        observer.begin(TickPhase::FoodEmission);
        // A emissão artificial é uniforme: ela não escolhe região do mapa.
        // A produtividade espacial agora vem da luz e da reprodução do fito.
        self.desert_spawn_credit += desert_emission_per_tick.max(0.0);
        while self.desert_spawn_credit >= 1.0 {
            self.desert_spawn_credit -= 1.0;
            self.spawn_food_anywhere();
        }
        self.fertile_spawn_credit = 0.0;
        observer.end(TickPhase::FoodEmission);

        // ── Etapa 3: fotografia química ──────────────────────────────────
        // Primeiro construímos o campo químico a partir da emissão basal e
        // dos motores decididos no tick anterior. Assim, não há persistência
        // química, mas existe uma defasagem causal de um tick.
        observer.begin(TickPhase::Pheromones);
        self.pheromones.clear();
        self.pheromones.deposit_organisms(&self.organisms, &self.map);
        observer.end(TickPhase::Pheromones);
        observer.begin(TickPhase::PhytoColonies);
        let mut colony_sources = self.phytoplankton_colony_sources();
        observer.end(TickPhase::PhytoColonies);
        observer.begin(TickPhase::PheromonesFood);
        // V6.1.0: a biomassa cheira pouco (fração do PF de um fito por 50 de energia).
        let smell = self.biomass_settings.smell;
        if smell > 0.0 {
            colony_sources.extend(
                self.biomass
                    .iter()
                    .map(|item| (item.position, smell * item.energy / 50.0)),
            );
        }
        self.pheromones.deposit_phytoplankton_sources(&colony_sources, &self.map);
        observer.end(TickPhase::PheromonesFood);

        // ── Etapas 4 e 5: perceber e decidir ─────────────────────────────
        // Sensores veem o retrato do mundo no início do tick. O cérebro
        // decide usando este mesmo retrato antes do movimento.
        self.update_sensors(flow, reproduction_limit, observer);
        observer.begin(TickPhase::Brain);
        // Cada cérebro só lê os próprios sensores: paralelo sem efeito no
        // resultado.
        for_each_mut(&mut self.organisms, 512, 128, |organism| {
            organism.motors = organism.brain.tick(organism.sensors);
            if organism.species() == Species::Cannibal {
                organism.motors = organism.brain.hold_p3_floor(organism.motors, CANNIBAL_EMISSION_FLOOR);
            }
            organism.age_ticks += 1;
            // O sensor já leu a força do tick anterior. A partir daqui
            // acumulamos a força que ele perceberá no próximo tick.
            organism.external_force = Vec2::ZERO;
        });
        observer.end(TickPhase::Brain);

        // ── Etapa 6: deslocar, iluminar e reproduzir o alimento ──────────
        observer.begin(TickPhase::FoodMovement);
        // Cada partícula se move sozinha (corrente + paredes): paralelo.
        // Na mesma passada já se anota se ela venceu o tempo de vida. Nada
        // muda posição ou idade do alimento até a etapa 12, então a resposta
        // é a mesma que a limpeza calcularia lá, sem outra passada paralela.
        self.light_table.ensure(
            &self.map,
            &self.sun,
            lifetime_ticks,
            self.phytoplankton_reproduction_rate,
        );
        // V6.0.2: molas e encostos entre fitos antes da corrente.
        observer.end(TickPhase::FoodMovement);
        observer.begin(TickPhase::FoodColony);
        self.apply_phytoplankton_colony_forces();
        observer.end(TickPhase::FoodColony);
        observer.begin(TickPhase::FoodMovement);
        let map = &self.map;
        let light_table = &self.light_table;
        let clearance = self.pheromones.wall_clearance();
        let stock_limit = self.phytoplankton_stock_limit;
        let tick_now = self.tick;
        let mut food_expired: Vec<bool> = map_mut(&mut self.food, 2_048, 1_024, |particle| {
            let previous_position = particle.position;
            // V6.0.1: fito gordo (perto de se dividir) anda um pouco mais devagar.
            let coupling = FOOD_FLOW_COUPLING / (1.0 + 0.5 * particle.fullness(stock_limit));
            particle.position += flow.sample_with_map(particle.position, Some(map)) * coupling + particle.push;
            particle.push = Vec2::ZERO;
            // V9.5.0: fito de colônia com membrana bate na parede (e na borda
            // do mundo) com a borda de fora da membrana, não com o miolo.
            let body = if particle.colony_membrane > 0.0 {
                membrane_outer(if particle.node { particle.membrane } else { 0.0 })
            } else {
                FOOD_RADIUS
            };
            // V13.3.2: numa placa de 300 × 300 a membrana pode ficar maior
            // que meia placa; o clamp simples entrava em pânico (min > max).
            particle.position.x = clamp_coordinate_to_world(particle.position.x, body, map.arena.x);
            particle.position.y = clamp_coordinate_to_world(particle.position.y, body, map.arena.y);
            particle.position = map.constrain_to_walls_fast(
                particle.position,
                previous_position,
                body,
                clearance,
            );
            // A luz prolonga a vida, mas não suspende o envelhecimento: todo
            // fitoplâncton eventualmente sai do ciclo, até sob sol pleno.
            // V9.4.0: relógio biológico. No sol pleno a idade anda 1/1,5
            // por tick; no escuro, 1. O bônus de vida é o mesmo de antes, mas
            // cortar o sol só acelera o relógio: ninguém morre de uma vez.
            particle.age_carry += light_table.aging(map, particle.position);
            let whole = particle.age_carry.floor();
            particle.age_carry -= whole;
            particle.age_ticks = particle.age_ticks.saturating_add(whole as u32);
            // V13.3.0: projeção de vida no primeiro tick (só observação).
            if particle.projected_life == 0.0 {
                particle.projected_life = light_table.projected_life(map, particle);
                particle.born_tick = tick_now;
            }
            light_table.expired(map, particle)
        });
        observer.end(TickPhase::FoodMovement);
        observer.begin(TickPhase::FoodDivision);
        self.reproduce_sunlit_phytoplankton();
        // Os nascidos agora entram no fim da lista; anotamos os deles também.
        let map = &self.map;
        let light_table = &self.light_table;
        let born_from = food_expired.len();
        food_expired.extend(
            self.food[born_from..]
                .iter()
                .map(|particle| light_table.expired(map, particle)),
        );
        // V9.0.0: o fito vermelho digere a biomassa presa e repassa; sem
        // estoque (sem biomassa por tempo demais) ele morre.
        self.feed_red_phytoplankton();
        // V9.4.0: morte por fome (estoque abaixo de zero), para qualquer fito.
        // Quem morre de fome não deixa biomassa.
        let mut food_starved = vec![false; self.food.len()];
        for ((expired, starved), particle) in food_expired.iter_mut().zip(food_starved.iter_mut()).zip(&self.food) {
            if particle.stock < 0.0 && particle.age_ticks >= PHYTOPLANKTON_STARVATION_GRACE {
                *expired = true;
                *starved = true;
                self.phytoplankton_starved += 1;
            }
        }
        observer.end(TickPhase::FoodDivision);
        observer.begin(TickPhase::FoodMovement);
        observer.end(TickPhase::FoodMovement);
        // ── Etapa 6b (V6.1.0): biomassa (gravidade, corrente, colônia, fusão)
        observer.begin(TickPhase::Biomass);
        self.move_biomass(flow);
        observer.end(TickPhase::Biomass);

        // ── Etapa 7: deslocar as células ─────────────────────────────────
        // Posição nova = corrente ambiental + nado escolhido pelo cérebro.
        // O teto do nado próprio cai com o raio; a corrente segue física externa.
        observer.begin(TickPhase::OrganismMovement);
        for organism in &mut self.organisms {
            let previous_position = organism.position;
            let environment_velocity =
                flow.sample_with_map(organism.position, Some(&self.map)) * CELL_FLOW_COUPLING;
            let max_swim = match self.movement_weight {
                Some(weight) => crate::config::MAX_SWIM_SPEED * weight.speed_factor(organism.energy),
                None => organism.maximum_swim_speed(),
            };
            organism.position += environment_velocity + organism.motors.swim_velocity(max_swim);
            let radius = organism.physical_radius();
            organism.position.x =
                clamp_coordinate_to_world(organism.position.x, radius, self.map.arena.x);
            organism.position.y =
                clamp_coordinate_to_world(organism.position.y, radius, self.map.arena.y);
            organism.position = self.map.constrain_to_walls_fast(
                organism.position,
                previous_position,
                radius + CELL_WALL_GAP,
                self.pheromones.wall_clearance(),
            );
        }
        // V6.0.4: célula × membrana (barreira, empuxo × coesão, adesão,
        // motor Queimar e sensor de contato).
        self.apply_membrane_contacts();
        observer.end(TickPhase::OrganismMovement);

        // ── Etapa 8: interações entre células ────────────────────────────
        // A fagocitose pode relaxar a repulsão somente para o par que está
        // em sucção válida. Todos os outros pares continuam anti-cramming.
        observer.begin(TickPhase::Interactions);
        let phagocytosis_pairs = self.apply_phagocytosis();
        self.apply_anti_cramming(&phagocytosis_pairs.protected_pairs);
        self.settle_organisms_against_walls();
        self.consume_phagocytosed(&phagocytosis_pairs.capture_candidates, reproduction_limit);
        self.apply_donations(reproduction_limit);
        observer.end(TickPhase::Interactions);

        // ── Etapa 9: cobrar o custo de existir e agir ────────────────────
        // O custo de existir e de nadar é pago antes do ganho alimentar.
        // Assim, alcançar o teto de energia após comer realmente dispara a divisão.
        observer.begin(TickPhase::Energy);
        let movement_weight = self.movement_weight;
        for organism in &mut self.organisms {
            self.behavior.record(organism);
            // V14.0.0: vale 1 para quem não é canibal, e multiplicar por 1 é exato.
            let upkeep = if organism.species() == Species::Cannibal { self.cannibal_upkeep } else { 1.0 };
            let body_cost_scale = organism.physical_area_scale();
            let mut swim_cost = organism.motors.energy_cost(MAX_MOTOR_ENERGY_COST);
            // V8.1.0: com o peso ligado, o nado escala pela energia guardada e
            // não pelo raio. Dividir pelo `body_cost_scale` mantém a expressão
            // abaixo igual (o basal continua pelo raio).
            if let Some(weight) = movement_weight {
                swim_cost *= weight.cost_factor(organism.energy) / body_cost_scale.max(f32::EPSILON);
            }
            let mental_cost = organism
                .brain
                .mental_energy_cost(mental_energy_cost, ACTIVE_NEURON_ENERGY_COST);
            let chemical_cost = pheromone_energy_cost(organism);
            let sensor_cost = organism.food_sensor_energy_cost();
            // Mesma expressão (e mesma ordem de operações em f32) de antes:
            // o livro-caixa não pode mudar nem um bit do resultado.
            let total = ((BASAL_ENERGY_COST + swim_cost) * body_cost_scale
                + mental_cost
                + chemical_cost
                + sensor_cost)
                * organism.energy_cost_multiplier()
                * upkeep;
            organism.energy -= total;
            // Partes em f64; a senescência fica com a diferença, para a soma
            // bater exatamente com o que saiu da célula.
            let share = upkeep as f64;
            let basal = BASAL_ENERGY_COST as f64 * body_cost_scale as f64 * share;
            let swim = swim_cost as f64 * body_cost_scale as f64 * share;
            let (mental, chemical, sensor) = (mental_cost as f64 * share, chemical_cost as f64 * share, sensor_cost as f64 * share);
            let ledger = &mut self.ledger;
            ledger.basal += basal;
            ledger.swim += swim;
            ledger.mental += mental;
            ledger.pheromone += chemical;
            ledger.food_sensor += sensor;
            ledger.senescence += total as f64 - (basal + swim + mental + chemical + sensor);

            // V7.1.0: decisões caras, cobradas à parte para o resto da conta
            // continuar idêntico quando os controles estão na regra antiga.
            let costs = self.decision_costs;
            let senescence = organism.energy_cost_multiplier() * upkeep;
            let size = organism.physical_radius() / CELL_RADIUS;
            let mut idle = 0.0f32;
            let burn = organism.motors.burn;
            if burn > 0.0 && !organism.burn_had_target && costs.idle_charge > 0.0 {
                idle += burn_energy(self.burn_intensity, self.burn_cost, burn, size)
                    * costs.idle_charge
                    * fatigue_multiplier(costs.fatigue_gain, organism.burn_fatigue);
            }
            let phagocytose = organism.motors.phagocytose;
            if phagocytose > 0.0 && !organism.phagocytosis_had_target && costs.idle_charge > 0.0 {
                idle += costs.phagocytosis_cost
                    * phagocytose
                    * body_cost_scale
                    * senescence
                    * costs.idle_charge
                    * fatigue_multiplier(costs.fatigue_gain, organism.phagocytosis_fatigue);
            }
            let donation_open =
                costs.donation_open_cost * organism.motors.donate * body_cost_scale * senescence;
            let signals = organism.motors.pheromone_activation();
            let signal_extra = (costs.signal_cost_multiplier - 1.0).max(0.0)
                * (BASAL_PG_COST * signals[0] + GENERIC_PPM_COST * (signals[1] + signals[2] + signals[3]))
                * size
                * size
                * senescence;
            let reads = organism.brain.external_reads();
            let organs = (reads & SENSOR_ORGAN_MASK).count_ones() + (reads & CHEMICAL_SENSOR_MASK).count_ones();
            let sensor_organs = costs.sensor_cost * organs as f32 * body_cost_scale * senescence;
            organism.energy -= idle + donation_open + signal_extra + sensor_organs;
            ledger.idle_action += idle as f64;
            ledger.donation_open += donation_open as f64;
            ledger.pheromone += signal_extra as f64;
            ledger.sensor_organs += sensor_organs as f64;
            organism.burn_fatigue = next_fatigue(organism.burn_fatigue, burn);
            organism.phagocytosis_fatigue = next_fatigue(organism.phagocytosis_fatigue, phagocytose);
            organism.burn_had_target = false;
            organism.phagocytosis_had_target = false;
        }
        observer.end(TickPhase::Energy);
        // ── Etapa 10: remover mortes por energia ou idade ────────────────
        observer.begin(TickPhase::Deaths);
        let population_before_deaths = self.organisms.len();
        let mut starvation_deaths = 0u64;
        let mut age_deaths = 0u64;
        let mut age_death_energy = 0.0f64;
        let mut starvation_death_energy = 0.0f64;
        let biomass_yield = self.biomass_settings.yield_fraction;
        let mut released: Vec<Biomass> = Vec::new();
        let life_stats = &mut self.life_stats;
        let species_stats = &mut self.species_stats;
        self.organisms.retain(|organism| {
            let alive = organism.energy > 0.0 && organism.age_ticks < organism.maximum_age_ticks();
            if !alive {
                life_stats.death_age_sum += organism.age_ticks as f64;
                life_stats.deaths += 1;
                if organism.age_ticks >= organism.maximum_age_ticks() {
                    life_stats.old_age_sum += organism.age_ticks as f64;
                    life_stats.old_deaths += 1;
                    age_deaths += 1;
                    species_stats[organism.species() as usize].aged += 1;
                    age_death_energy += organism.energy as f64;
                    // V6.1.0: quem morre de velhice deixa biomassa.
                    let energy = organism.energy.max(0.0) * biomass_yield;
                    if energy >= BIOMASS_DUST {
                        released.push(Biomass { position: organism.position, energy, colony: 0 });
                    }
                } else if organism.energy <= 0.0 {
                    starvation_deaths += 1;
                    species_stats[organism.species() as usize].starved += 1;
                    starvation_death_energy += organism.energy as f64;
                }
            }
            alive
        });
        self.ledger.death_age += age_death_energy;
        self.biomass_ledger.from_cells += released.iter().map(|item| item.energy as f64).sum::<f64>();
        self.biomass.extend(released);
        self.ledger.death_starvation += starvation_death_energy;
        self.deaths_total += (population_before_deaths - self.organisms.len()) as u64;
        self.deaths_by_starvation_total += starvation_deaths;
        self.deaths_by_age_total += age_deaths;
        observer.end(TickPhase::Deaths);

        // ── Etapa 11: encontrar a vencedora de cada alimento ─────────────
        // Para cada comida, só a célula mais próxima que a contém vence.
        // A grade espacial evita testar cada partícula contra toda a população.
        // Como a interação tem alcance CELL_RADIUS, bastam os nove quadrados
        // vizinhos à partícula.
        observer.begin(TickPhase::Feeding);
        let organism_grid = self.organism_grid();
        // A regra de contato é deliberadamente pelo centro da comida, não pela
        // sobreposição de dois raios: distância(centro comida, centro célula) ≤ raio célula.
        let winners: Vec<Option<usize>> = if self.organisms.is_empty() {
            vec![None; self.food.len()]
        } else {
            let block = self.membrane_block;
            map_indices(self.food.len(), 2_048, 1_024, |index| {
                // V6.0.4: fito com membrana no seu trecho não pode ser comido.
                // V6.0.6: só se a membrana tiver a grossura de bloqueio.
                if self.food[index].shielded(block) {
                    return None;
                }
                self.closest_organism_containing(self.food[index].position, &organism_grid)
            })
        };

        self.bump_phytoplankton(&winners, &organism_grid);
        // V6.0.3: quem come ganha a energia que o fito tem guardada (o
        // estoque). O fito gera a própria energia pela luz; só o que ele guarda
        // para se reproduzir fica disponível. `food_energy` deixou de valer.
        let _ = food_energy;
        for (food_index, winner) in winners.iter().enumerate() {
            let Some(index) = winner else { continue };
            let value = self.food[food_index].stock.max(0.0);
            let organism = &mut self.organisms[*index];
            let before = organism.energy;
            organism.energy = (organism.energy + value).min(reproduction_limit);
            let gained = organism.energy as f64 - before as f64;
            self.species_stats[organism.species() as usize].phyto_energy += gained;
            self.ledger.food += gained;
            self.ledger.food_cap_loss += value as f64 - gained;
        }
        // V6.1.0: mordidas na biomassa, por contato.
        observer.end(TickPhase::Feeding);
        observer.begin(TickPhase::Biomass);
        self.feed_on_biomass(reproduction_limit);
        observer.end(TickPhase::Biomass);
        observer.begin(TickPhase::Feeding);
        self.clamp_organisms_to_physical_bounds();
        observer.end(TickPhase::Feeding);

        // ── Etapa 12: remover alimento consumido ou vencido ──────────────
        observer.begin(TickPhase::FoodCleanup);
        // A validade já foi anotada na etapa 6; aqui só se junta com quem
        // foi comido. É uma passada simples, barata demais para dividir.
        debug_assert_eq!(food_expired.len(), self.food.len());
        // V6.0.2: se morre um fito com ligação, a colônia pode ter partido.
        if self
            .food
            .iter()
            .zip(winners.iter().zip(food_expired.iter()))
            .any(|(particle, (winner, expired))| (winner.is_some() || *expired) && particle.link_count > 0)
        {
            self.colony_dirty = true;
        }
        // V6.1.0: fito que morre de velhice deixa biomassa (estoque +
        // reserva da membrana + coesão, × rendimento). Se ele estava numa
        // colônia, a biomassa fica presa nela.
        let biomass_yield = self.biomass_settings.yield_fraction;
        if biomass_yield > 0.0 {
            let mut grid = std::mem::take(&mut self.biomass_grid);
            let mut built = None;
            for (((particle, winner), expired), starved) in
                self.food.iter().zip(winners.iter()).zip(food_expired.iter()).zip(food_starved.iter())
            {
                if !*expired || winner.is_some() || *starved {
                    continue;
                }
                let energy = (particle.stock.max(0.0)
                    + particle.membrane_share.max(0.0)
                    + particle.cohesion.max(0.0))
                    * biomass_yield;
                if energy < BIOMASS_DUST {
                    continue;
                }
                let built = *built.get_or_insert_with(|| {
                    grid.build(&self.biomass);
                    self.biomass.len()
                });
                self.biomass_ledger.from_phyto += energy as f64;
                biomass::deposit(
                    &mut self.biomass,
                    &grid,
                    built,
                    particle.position,
                    energy,
                    // V9.0.0: só colônia com membrana retém a biomassa.
                    if particle.in_membrane_colony() { particle.colony } else { 0 },
                );
            }
            self.biomass_grid = grid;
        }
        // V13.3.0: projetado × vivido de quem morre agora, por causa e pelo
        // tamanho da colônia (só observação).
        {
            let counts = &self.phyto_scratch.slot_count;
            let tick = self.tick;
            let stats = &mut self.phyto_life;
            for (((particle, winner), expired), starved) in
                self.food.iter().zip(winners.iter()).zip(food_expired.iter()).zip(food_starved.iter())
            {
                if winner.is_none() && !*expired {
                    continue;
                }
                if particle.untracked || particle.projected_life <= 0.0 {
                    continue;
                }
                let cause = if winner.is_some() { 1 } else if *starved { 2 } else { 0 };
                let size = if particle.link_count == 0 { 1 } else { counts.get(particle.slot as usize).copied().unwrap_or(1).max(1) };
                let lived = tick.saturating_sub(particle.born_tick) as f64;
                stats.add(cause, PhytoLifeStats::bucket(size), particle.projected_life as f64, lived);
            }
        }
        let mut keep = winners
            .iter()
            .zip(food_expired.iter())
            .map(|(winner, expired)| winner.is_none() && !expired);
        self.food.retain(|_| keep.next().unwrap_or(false));
        // V6.0.2: ligações com quem morreu somem; grupos separados viram
        // colônias novas (fissão). Refeito a cada 32 ticks: partir uma colônia
        // é lento, e refazer todo tick custava caro.
        if self.tick % COLONY_REFRESH_TICKS == 0 || self.colony_relabel_now {
            self.update_phytoplankton_colonies();
        }
        observer.end(TickPhase::FoodCleanup);

        // ── Etapa 13: dividir células aptas e criar descendentes ─────────
        observer.begin(TickPhase::Reproduction);
        self.reproduce_ready_organisms(reproduction_minimum, reproduction_limit);
        self.release_founders_if_ready();
        self.release_cannibals_if_ready();
        // V10.0.0: recontagem da árvore a cada 16 ticks (a interface pede na hora).
        if self.tick % 16 == 0 {
            self.update_genealogy();
        }
        observer.end(TickPhase::Reproduction);
    }

    /// V10.0.0: quem entrou sem mãe (fundador, inserido, save antigo) abre
    /// uma linhagem; depois recontagem das vivas por nó. Uma passada nas
    /// células; não usa sorteio nem mexe no estado da simulação.
    pub fn update_genealogy(&mut self) {
        self.assign_genealogy_founders();
        self.genealogy
            .refresh(self.organisms.iter().map(|organism| organism.lineage_node), self.tick);
    }

    fn assign_genealogy_founders(&mut self) {
        let tick = self.tick;
        for organism in &mut self.organisms {
            if organism.lineage_node == NO_NODE {
                organism.lineage_node = self.genealogy.open_founder(
                    organism.id,
                    &organism.genome,
                    wiring_of(organism.brain.connections()),
                    organism.generation,
                    tick,
                );
            }
        }
    }

    /// V10.0.0: bloco de genealogia para o fim da run salva.
    pub fn write_genealogy(&self, writer: &mut impl Write) -> io::Result<()> {
        let cells: Vec<(u64, u64, u32, u64)> = self
            .organisms
            .iter()
            .map(|organism| (organism.id, organism.parent_id, organism.lineage_node, organism.birth_tick))
            .collect();
        self.genealogy.write_to(writer, &cells)
    }

    /// V10.0.0: lê o bloco de genealogia (se a run tiver um). Sem bloco,
    /// cada célula vira fundadora da própria linhagem no próximo tick.
    pub fn read_genealogy(&mut self, reader: &mut impl Read) -> io::Result<()> {
        self.read_genealogy_with(reader, false)
    }

    /// V13.2.0: genealogia gravada com a topologia de 59 slots; fundadores e
    /// amarrações abrem os slots da claridade antes de comparar com as
    /// células (já migradas pelo checkpoint).
    pub fn read_genealogy_pre_light_sensor(&mut self, reader: &mut impl Read) -> io::Result<()> {
        self.read_genealogy_with(reader, true)
    }

    fn read_genealogy_with(&mut self, reader: &mut impl Read, opens_light_slots: bool) -> io::Result<()> {
        let (mut genealogy, cells) = Genealogy::read_from(reader)?;
        if opens_light_slots {
            genealogy.open_light_slots();
        }
        let by_id: HashMap<u64, (u64, u32, u64)> = cells
            .into_iter()
            .map(|(id, parent, node, birth)| (id, (parent, node, birth)))
            .collect();
        self.genealogy = genealogy;
        for organism in &mut self.organisms {
            if let Some((parent, node, birth)) = by_id.get(&organism.id) {
                organism.parent_id = *parent;
                organism.lineage_node = if self.genealogy.nodes.contains_key(node) { *node } else { NO_NODE };
                organism.birth_tick = *birth;
            }
        }
        self.update_genealogy();
        Ok(())
    }

    /// V6.0.7: o pré-aquecimento está segurando os fundadores?
    pub fn warming_up(&self) -> bool {
        !self.pending_founders.is_empty()
    }

    /// V6.0.7: começa a run só com fito; os fundadores entram quando houver
    /// `phyto_target` fitos no mapa (perto de fitos sorteados).
    pub fn hold_founders(&mut self, founders: Vec<Genome>, phyto_target: usize) {
        self.pending_founders = founders;
        self.warmup_phyto_target = phyto_target;
        self.founders_released_at = None;
        self.release_founders_if_ready();
    }

    /// V14.0.0: separa os canibais de uma lista de fundadoras e devolve quem
    /// entra já. Sem vegetariano na lista, ou com o alvo em 0, entram todos.
    pub fn hold_cannibals(&mut self, founders: Vec<Genome>) -> Vec<Genome> {
        let (now, waiting) = split_waiting_cannibals(founders, self.cannibal_prey_target);
        self.waiting_cannibals.extend(waiting);
        now
    }

    /// Vegetarianos vivos que nasceram aqui (as fundadoras não contam).
    pub fn vegetarians_born_here(&self) -> usize {
        self.organisms
            .iter()
            .filter(|organism| organism.generation > 1 && organism.species() == Species::Vegetarian)
            .count()
    }

    fn release_cannibals_if_ready(&mut self) {
        if self.waiting_cannibals.is_empty() {
            return;
        }
        // Só conta quem nasceu aqui: as fundadoras costumam morrer quase todas
        // no começo, e o canibal entraria bem na hora da queda.
        if self.vegetarians_born_here() < self.cannibal_prey_target {
            return;
        }
        // Cada um entra perto de um vegetariano sorteado. Num mundo grande,
        // solto num ponto qualquer, ele morria de fome antes de achar alguém.
        let prey: Vec<Vec2> = self
            .organisms
            .iter()
            .filter(|organism| organism.species() == Species::Vegetarian)
            .map(|organism| organism.position)
            .collect();
        let reach = physical_radius_for_energy(self.cannibal_founder_energy()) * 2.0;
        for genome in std::mem::take(&mut self.waiting_cannibals) {
            let placed = !prey.is_empty()
                && (0..8).any(|_| {
                    let index = ((self.next_random_unit() * prey.len() as f32) as usize).min(prey.len() - 1);
                    let angle = self.next_random_unit() * std::f32::consts::TAU;
                    let distance = reach + self.next_random_unit() * 60.0;
                    let position = prey[index] + crate::simulation::mat::de_angulo(angle) * distance;
                    self.insert_organism_with_genome_at(position, genome.clone())
                });
            if !placed {
                self.spawn_organism(InitialNeuralConfiguration::Classic, Some(genome));
            }
        }
    }

    fn release_founders_if_ready(&mut self) {
        if self.pending_founders.is_empty() || self.food.len() < self.warmup_phyto_target.max(1) {
            return;
        }
        let founders = std::mem::take(&mut self.pending_founders);
        let founders = self.hold_cannibals(founders);
        for genome in founders {
            // Até 8 tentativas ao lado de um fito sorteado; senão, ponto livre.
            let mut placed = false;
            for _ in 0..8 {
                let index = ((self.next_random_unit() * self.food.len() as f32) as usize)
                    .min(self.food.len() - 1);
                let angle = self.next_random_unit() * std::f32::consts::TAU;
                let distance = CELL_RADIUS + 10.0 + self.next_random_unit() * 40.0;
                let position = self.food[index].position + crate::simulation::mat::de_angulo(angle) * distance;
                if self.insert_organism_with_genome_at(position, genome.clone()) {
                    placed = true;
                    break;
                }
            }
            if !placed {
                self.spawn_organism(InitialNeuralConfiguration::Classic, Some(genome));
            }
        }
        self.founders_released_at = Some(self.tick);
    }

    /// Atualiza a configuração; não executa uma etapa biológica por si só.
    /// A regra é aplicada durante a etapa 8 de `tick()`, por
    /// `apply_anti_cramming`. A interface chama este método quando a pessoa
    /// altera força, distância ou estado do controle anti-cramming.
    pub fn set_anti_cramming(&mut self, config: AntiCrammingConfig) {
        self.anti_cramming = AntiCrammingConfig {
            enabled: config.enabled,
            force: config.force.clamp(0.0, 1.0),
            exclusion_distance: config
                .exclusion_distance
                .clamp(MIN_EXCLUSION_DISTANCE, MAX_EXCLUSION_DISTANCE),
        };
    }

    /// Fotografia binária completa do mundo para uma run continuar sem perder
    /// genomas, estados temporais dos cérebros ou sequência aleatória.
    pub fn write_checkpoint(&self, writer: &mut impl Write) -> io::Result<()> {
        write_u64(writer, self.tick)?;
        write_u64(writer, self.births_total)?;
        write_u64(writer, self.deaths_total)?;
        write_u64(writer, self.births_by_neural_decision_total)?;
        write_u64(writer, self.births_by_energy_limit_total)?;
        write_u64(writer, self.deaths_by_starvation_total)?;
        write_u64(writer, self.deaths_by_phagocytosis_total)?;
        write_u64(writer, self.deaths_by_age_total)?;
        write_f32(writer, self.energy_capacity)?;
        write_f32(writer, self.desert_spawn_credit)?;
        write_f32(writer, self.fertile_spawn_credit)?;
        self.map.write_to(writer)?;
        write_u64(writer, self.next_organism_id)?;
        write_u64(writer, self.random_state)?;
        write_bool(writer, self.anti_cramming.enabled)?;
        write_f32(writer, self.anti_cramming.force)?;
        write_f32(writer, self.anti_cramming.exclusion_distance)?;

        write_u32(writer, self.food.len() as u32)?;
        for food in &self.food {
            write_f32(writer, food.position.x)?;
            write_f32(writer, food.position.y)?;
            write_u32(writer, food.age_ticks)?;
            write_f32(writer, food.stock)?;
            write_u32(writer, food.genome)?;
            write_f32(writer, food.membrane_share)?;
            write_f32(writer, food.membrane)?;
            write_u32(writer, food.id)?;
            write_u32(writer, food.colony)?;
            write_f32(writer, food.cohesion)?;
            // V9.0.0: o bit 16 marca o fito vermelho (runs antigas têm 0).
            write_u32(writer, food.link_count as u32 | if food.red { 1 << 16 } else { 0 })?;
            for link in food.links {
                write_u32(writer, link)?;
            }
        }
        // V6.1.0: biomassa logo depois do fitoplâncton.
        write_u32(writer, self.biomass.len() as u32)?;
        for item in &self.biomass {
            write_f32(writer, item.position.x)?;
            write_f32(writer, item.position.y)?;
            write_f32(writer, item.energy)?;
            write_u32(writer, item.colony)?;
        }
        write_u32(writer, self.organisms.len() as u32)?;
        for organism in &self.organisms {
            write_u64(writer, organism.id)?;
            write_f32(writer, organism.position.x)?;
            write_f32(writer, organism.position.y)?;
            write_f32(writer, organism.energy)?;
            write_u64(writer, organism.age_ticks)?;
            write_u16(writer, organism.longevity_gene.allele())?;
            write_u32(writer, organism.generation)?;
            write_u32(writer, organism.children_produced)?;
            write_bool(writer, organism.crowding_violation)?;
            write_f32(writer, organism.external_force.x)?;
            write_f32(writer, organism.external_force.y)?;
            for motor in [
                organism.motors.left,
                organism.motors.right,
                organism.motors.up,
                organism.motors.down,
                organism.motors.reproduce,
                organism.motors.phagocytose,
                organism.motors.emit_pg,
                organism.motors.emit_p1,
                organism.motors.emit_p2,
                organism.motors.emit_p3,
                organism.motors.donate,
                organism.motors.burn,
            ] {
                write_f32(writer, motor)?;
            }
            for sensor in [
                organism.sensors.vision_left,
                organism.sensors.vision_right,
                organism.sensors.vision_up,
                organism.sensors.vision_down,
                organism.sensors.current_x,
                organism.sensors.current_y,
                organism.sensors.energy,
                organism.sensors.constant,
                organism.sensors.cell_contact,
                organism.sensors.pg_intensity,
                organism.sensors.pg_gradient_x,
                organism.sensors.pg_gradient_y,
                organism.sensors.p1_intensity,
                organism.sensors.p1_gradient_x,
                organism.sensors.p1_gradient_y,
                organism.sensors.p2_intensity,
                organism.sensors.p2_gradient_x,
                organism.sensors.p2_gradient_y,
                organism.sensors.p3_intensity,
                organism.sensors.p3_gradient_x,
                organism.sensors.p3_gradient_y,
                organism.sensors.force_x,
                organism.sensors.force_y,
                organism.sensors.food_pheromone_intensity,
                organism.sensors.food_pheromone_gradient_x,
                organism.sensors.food_pheromone_gradient_y,
                organism.sensors.age,
                organism.sensors.membrane_contact,
            ] {
                write_f32(writer, sensor)?;
            }
            writer.write_all(organism.genome.bytes())?;
            for value in organism.brain.internal_state() {
                write_f32(writer, *value)?;
            }
        }
        // V7.1.0 (V26): fadiga dos motores, no fim para não mexer no resto.
        for organism in &self.organisms {
            write_f32(writer, organism.burn_fatigue)?;
            write_f32(writer, organism.phagocytosis_fatigue)?;
        }
        Ok(())
    }

    pub fn read_checkpoint(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::Current)
    }

    /// Restaura a V19 (56 slots, até a V4) e abre o slot 26 do sensor de
    /// idade, deslocando internos e motores em +1 sem mudar a fiação efetiva.
    pub fn read_checkpoint_pre_biomass(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PreBiomass)
    }

    /// V28 (V9.1.0–V13.1.x): genoma de 59 slots, antes da claridade do sol.
    pub fn read_checkpoint_pre_light_sensor(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PreLightSensor)
    }

    /// V27 (V9.0.0): genoma de 207 bytes, sem genes de neurônio.
    pub fn read_checkpoint_pre_neuron_genes(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PreNeuronGenes)
    }

    /// V26 (V7.1.0–V8.1.1): genoma de 157 bytes, sem mutadores.
    pub fn read_checkpoint_pre_mutators(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PreMutators)
    }

    /// V25 (V6.1.0–V7.0.0): sem a fadiga dos motores (começa em zero).
    pub fn read_checkpoint_pre_fatigue(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PreFatigue)
    }

    pub fn read_checkpoint_pre_burn_motor(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PreBurnMotor)
    }

    pub fn read_checkpoint_pre_phyto_membrane(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PrePhytoMembrane)
    }

    pub fn read_checkpoint_pre_phyto_colony(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PrePhytoColony)
    }

    pub fn read_checkpoint_pre_phyto_energy(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PrePhytoEnergy)
    }

    /// Restaura a V19 (56 slots, até a V4).
    pub fn read_checkpoint_pre_age_sensor(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PreAgeSensor)
    }

    /// Restaura a V18 e desloca internos/motores para abrir os três slots
    /// externos PF, preservando a fiação herdada já salva.
    pub fn read_checkpoint_pre_food_pheromone(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PreFoodPheromone)
    }

    /// Restaura runs 6–9: elas tinham mapa e força física, mas ainda usavam
    /// 12 sensores/6 motores. A topologia genética é deslocada para a rede
    /// química expandida durante a leitura.
    pub fn read_checkpoint_pre_pheromone(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PrePheromone)
    }

    /// Restaura a versão química anterior ao motor Doar.
    pub fn read_checkpoint_pre_donation(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PreDonation)
    }

    /// Restaura a versão imediatamente anterior à ampliação 2×2 do mundo.
    pub fn read_checkpoint_pre_world_expansion(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PreWorldExpansion)
    }

    /// Restaura a versão de mundo ampliado anterior ao gene de longevidade.
    pub fn read_checkpoint_pre_longevity(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PreLongevity)
    }

    /// Restaura a V13, anterior à telemetria separada de eventos.
    pub fn read_checkpoint_pre_event_counters(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PreEventCounters)
    }

    /// Restaura a V14, anterior ao contador de morte por idade.
    pub fn read_checkpoint_pre_age_counters(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PreAgeCounters)
    }

    /// Restaura a V15, cujo genoma ainda tinha 1.216 bits e alcance fixo.
    pub fn read_checkpoint_pre_food_sensor_range(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PreFoodSensorRange)
    }

    /// Restaura a V16, cujo genoma já tinha alcance hereditário, mas ainda
    /// não carregava os bits de atividade de neurônios.
    pub fn read_checkpoint_pre_neural_node_activity(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::PreNeuralNodeActivity)
    }

    /// Restaura sessões gravadas antes de fagocitose e sensores de força.
    pub fn read_checkpoint_v2(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::V2)
    }

    pub fn read_checkpoint_v3(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::V3)
    }

    pub fn read_checkpoint_v4(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::V4)
    }

    /// Restaura sessões salvas antes dos sensores de contato e migra seus
    /// genomas de 5 para 6 bits de identificador por conexão.
    pub fn read_checkpoint_v1(reader: &mut impl Read) -> io::Result<Self> {
        Self::read_checkpoint_with_format(reader, CheckpointFormat::V1)
    }

    fn read_checkpoint_with_format(
        reader: &mut impl Read,
        requested_format: CheckpointFormat,
    ) -> io::Result<Self> {
        // V13.2.0: a V28 grava os mesmos bytes do formato atual; só a
        // topologia do genoma é a antiga. Todo formato anterior ao atual abre
        // os slots da claridade do sol depois das outras migrações.
        let opens_light_slots = requested_format != CheckpointFormat::Current;
        let checkpoint_format = if requested_format == CheckpointFormat::PreLightSensor {
            CheckpointFormat::Current
        } else {
            requested_format
        };
        let tick = read_u64(reader)?;
        let births_total = read_u64(reader)?;
        let deaths_total = read_u64(reader)?;
        let (
            births_by_neural_decision_total,
            births_by_energy_limit_total,
            deaths_by_starvation_total,
            deaths_by_phagocytosis_total,
            deaths_by_age_total,
        ) = match checkpoint_format {
            CheckpointFormat::PreFoodSensorRange
            | CheckpointFormat::PreNeuralNodeActivity
            | CheckpointFormat::PreFoodPheromone
            | CheckpointFormat::PreAgeSensor
            | CheckpointFormat::PrePhytoEnergy
            | CheckpointFormat::PrePhytoColony
            | CheckpointFormat::PrePhytoMembrane
            | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass
            | CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators => (
                read_u64(reader)?,
                read_u64(reader)?,
                read_u64(reader)?,
                read_u64(reader)?,
                read_u64(reader)?,
            ),
            CheckpointFormat::PreAgeCounters => (
                read_u64(reader)?,
                read_u64(reader)?,
                read_u64(reader)?,
                read_u64(reader)?,
                0,
            ),
            _ => (0, 0, 0, 0, 0),
        };
        let energy_capacity = read_f32(reader)?;
        let desert_spawn_credit = read_f32(reader)?;
        let fertile_spawn_credit = if matches!(
            checkpoint_format,
            CheckpointFormat::V4
                | CheckpointFormat::PrePheromone
                | CheckpointFormat::PreDonation
                | CheckpointFormat::PreWorldExpansion
                | CheckpointFormat::PreLongevity
                | CheckpointFormat::PreEventCounters
                | CheckpointFormat::PreAgeCounters
                | CheckpointFormat::PreFoodSensorRange
                | CheckpointFormat::PreNeuralNodeActivity
                | CheckpointFormat::PreFoodPheromone
                | CheckpointFormat::PreAgeSensor
                | CheckpointFormat::PrePhytoEnergy
                | CheckpointFormat::PrePhytoColony
                | CheckpointFormat::PrePhytoMembrane
                | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass
                | CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators
        ) {
            read_f32(reader)?
        } else {
            0.0
        };
        let map = if matches!(
            checkpoint_format,
            CheckpointFormat::PreLongevity
                | CheckpointFormat::PreEventCounters
                | CheckpointFormat::PreAgeCounters
                | CheckpointFormat::PreFoodSensorRange
                | CheckpointFormat::PreNeuralNodeActivity
                | CheckpointFormat::PreFoodPheromone
                | CheckpointFormat::PreAgeSensor
                | CheckpointFormat::PrePhytoEnergy
                | CheckpointFormat::PrePhytoColony
                | CheckpointFormat::PrePhytoMembrane
                | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass
                | CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators
        ) {
            MapDefinition::read_from(reader)?
        } else if matches!(
            checkpoint_format,
            CheckpointFormat::PrePheromone
                | CheckpointFormat::PreDonation
                | CheckpointFormat::PreWorldExpansion
        ) {
            MapDefinition::read_legacy_from(reader)?
        } else {
            MapDefinition::default()
        };
        let next_organism_id = read_u64(reader)?;
        let random_state = read_u64(reader)?;
        let anti_cramming = AntiCrammingConfig {
            enabled: read_bool(reader)?,
            force: read_f32(reader)?,
            exclusion_distance: read_f32(reader)?,
        };
        let food_count = read_count(reader, 2_000_000)?;
        let mut food = Vec::with_capacity(food_count);
        for _ in 0..food_count {
            food.push(Phytoplankton {
                position: vec2(read_f32(reader)?, read_f32(reader)?)
                    * if matches!(
                        checkpoint_format,
                        CheckpointFormat::PreLongevity
                            | CheckpointFormat::PreEventCounters
                            | CheckpointFormat::PreAgeCounters
                            | CheckpointFormat::PreFoodSensorRange
                            | CheckpointFormat::PreNeuralNodeActivity
                            | CheckpointFormat::PreFoodPheromone
                            | CheckpointFormat::PreAgeSensor
                            | CheckpointFormat::PrePhytoEnergy
                            | CheckpointFormat::PrePhytoColony
                            | CheckpointFormat::PrePhytoMembrane
                            | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass
                            | CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators
                    ) {
                        1.0
                    } else {
                        2.0
                    },
                age_ticks: read_u32(reader)?,
                untracked: true,
                ..Phytoplankton::new(Vec2::ZERO, 0)
            });
            if matches!(checkpoint_format, CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass | CheckpointFormat::PrePhytoMembrane | CheckpointFormat::PrePhytoColony) {
                let particle = food.last_mut().expect("acabou de entrar");
                particle.stock = read_f32(reader)?;
                particle.genome = read_u32(reader)?;
            }
            if matches!(checkpoint_format, CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass) {
                let particle = food.last_mut().expect("acabou de entrar");
                particle.membrane_share = read_f32(reader)?;
                particle.membrane = read_f32(reader)?;
            }
            if matches!(checkpoint_format, CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass | CheckpointFormat::PrePhytoMembrane) {
                let particle = food.last_mut().expect("acabou de entrar");
                particle.id = read_u32(reader)?;
                particle.colony = read_u32(reader)?;
                particle.cohesion = read_f32(reader)?;
                let word = read_u32(reader)?;
                particle.red = word & (1 << 16) != 0;
                particle.link_count = ((word & 0xFFFF) as usize).min(PHYTOPLANKTON_MAX_LINKS) as u8;
                for link in &mut particle.links {
                    *link = read_u32(reader)?;
                }
            }
        }
        let mut biomass = Vec::new();
        if matches!(checkpoint_format, CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators) {
            let count = read_count(reader, 2_000_000)?;
            biomass.reserve(count);
            for _ in 0..count {
                biomass.push(Biomass {
                    position: vec2(read_f32(reader)?, read_f32(reader)?),
                    energy: read_f32(reader)?,
                    colony: read_u32(reader)?,
                });
            }
        }
        let organism_count = read_count(reader, 1_000_000)?;
        let mut organisms = Vec::with_capacity(organism_count);
        for _ in 0..organism_count {
            let id = read_u64(reader)?;
            let position = vec2(read_f32(reader)?, read_f32(reader)?)
                * if matches!(
                    checkpoint_format,
                    CheckpointFormat::PreLongevity
                        | CheckpointFormat::PreEventCounters
                        | CheckpointFormat::PreAgeCounters
                        | CheckpointFormat::PreFoodSensorRange
                        | CheckpointFormat::PreNeuralNodeActivity
                        | CheckpointFormat::PreFoodPheromone
                        | CheckpointFormat::PreAgeSensor
                        | CheckpointFormat::PrePhytoEnergy
                        | CheckpointFormat::PrePhytoColony
                        | CheckpointFormat::PrePhytoMembrane
                        | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass
                        | CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators
                ) {
                    1.0
                } else {
                    2.0
                };
            let energy = read_f32(reader)?;
            let age_ticks = read_u64(reader)?;
            let longevity_gene = if matches!(
                checkpoint_format,
                CheckpointFormat::PreEventCounters
                    | CheckpointFormat::PreAgeCounters
                    | CheckpointFormat::PreFoodSensorRange
                    | CheckpointFormat::PreNeuralNodeActivity
                    | CheckpointFormat::PreFoodPheromone
                    | CheckpointFormat::PreAgeSensor
                    | CheckpointFormat::PrePhytoEnergy
                    | CheckpointFormat::PrePhytoColony
                    | CheckpointFormat::PrePhytoMembrane
                    | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass
                    | CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators
            ) {
                LongevityGene::from_allele(read_u16(reader)?)
            } else {
                LongevityGene::from_legacy_age(age_ticks)
            };
            let generation = read_u32(reader)?;
            let children_produced = read_u32(reader)?;
            let crowding_violation = read_bool(reader)?;
            let external_force = if matches!(
                checkpoint_format,
                CheckpointFormat::V3
                    | CheckpointFormat::PrePheromone
                    | CheckpointFormat::PreDonation
                    | CheckpointFormat::PreWorldExpansion
                    | CheckpointFormat::PreLongevity
                    | CheckpointFormat::PreEventCounters
                    | CheckpointFormat::PreAgeCounters
                    | CheckpointFormat::PreFoodSensorRange
                    | CheckpointFormat::PreNeuralNodeActivity
                    | CheckpointFormat::PreFoodPheromone
                    | CheckpointFormat::PreAgeSensor
                    | CheckpointFormat::PrePhytoEnergy
                    | CheckpointFormat::PrePhytoColony
                    | CheckpointFormat::PrePhytoMembrane
                    | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass
                    | CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators
            ) {
                vec2(read_f32(reader)?, read_f32(reader)?)
            } else {
                Vec2::ZERO
            };
            let motors = MotorOutput {
                left: read_f32(reader)?,
                right: read_f32(reader)?,
                up: read_f32(reader)?,
                down: read_f32(reader)?,
                reproduce: read_f32(reader)?,
                phagocytose: if matches!(
                    checkpoint_format,
                    CheckpointFormat::V3
                        | CheckpointFormat::PrePheromone
                        | CheckpointFormat::PreDonation
                        | CheckpointFormat::PreWorldExpansion
                        | CheckpointFormat::PreLongevity
                        | CheckpointFormat::PreEventCounters
                        | CheckpointFormat::PreAgeCounters
                        | CheckpointFormat::PreFoodSensorRange
                        | CheckpointFormat::PreNeuralNodeActivity
                        | CheckpointFormat::PreFoodPheromone
                        | CheckpointFormat::PreAgeSensor
                        | CheckpointFormat::PrePhytoEnergy
                        | CheckpointFormat::PrePhytoColony
                        | CheckpointFormat::PrePhytoMembrane
                        | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass
                        | CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators
                ) {
                    read_f32(reader)?
                } else {
                    0.0
                },
                emit_pg: if matches!(
                    checkpoint_format,
                    CheckpointFormat::PreDonation
                        | CheckpointFormat::PreWorldExpansion
                        | CheckpointFormat::PreLongevity
                        | CheckpointFormat::PreEventCounters
                        | CheckpointFormat::PreAgeCounters
                        | CheckpointFormat::PreFoodSensorRange
                        | CheckpointFormat::PreNeuralNodeActivity
                        | CheckpointFormat::PreFoodPheromone
                        | CheckpointFormat::PreAgeSensor
                        | CheckpointFormat::PrePhytoEnergy
                        | CheckpointFormat::PrePhytoColony
                        | CheckpointFormat::PrePhytoMembrane
                        | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass
                        | CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators
                ) {
                    read_f32(reader)?
                } else {
                    0.0
                },
                emit_p1: if matches!(
                    checkpoint_format,
                    CheckpointFormat::PreDonation
                        | CheckpointFormat::PreWorldExpansion
                        | CheckpointFormat::PreLongevity
                        | CheckpointFormat::PreEventCounters
                        | CheckpointFormat::PreAgeCounters
                        | CheckpointFormat::PreFoodSensorRange
                        | CheckpointFormat::PreNeuralNodeActivity
                        | CheckpointFormat::PreFoodPheromone
                        | CheckpointFormat::PreAgeSensor
                        | CheckpointFormat::PrePhytoEnergy
                        | CheckpointFormat::PrePhytoColony
                        | CheckpointFormat::PrePhytoMembrane
                        | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass
                        | CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators
                ) {
                    read_f32(reader)?
                } else {
                    0.0
                },
                emit_p2: if matches!(
                    checkpoint_format,
                    CheckpointFormat::PreDonation
                        | CheckpointFormat::PreWorldExpansion
                        | CheckpointFormat::PreLongevity
                        | CheckpointFormat::PreEventCounters
                        | CheckpointFormat::PreAgeCounters
                        | CheckpointFormat::PreFoodSensorRange
                        | CheckpointFormat::PreNeuralNodeActivity
                        | CheckpointFormat::PreFoodPheromone
                        | CheckpointFormat::PreAgeSensor
                        | CheckpointFormat::PrePhytoEnergy
                        | CheckpointFormat::PrePhytoColony
                        | CheckpointFormat::PrePhytoMembrane
                        | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass
                        | CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators
                ) {
                    read_f32(reader)?
                } else {
                    0.0
                },
                emit_p3: if matches!(
                    checkpoint_format,
                    CheckpointFormat::PreDonation
                        | CheckpointFormat::PreWorldExpansion
                        | CheckpointFormat::PreLongevity
                        | CheckpointFormat::PreEventCounters
                        | CheckpointFormat::PreAgeCounters
                        | CheckpointFormat::PreFoodSensorRange
                        | CheckpointFormat::PreNeuralNodeActivity
                        | CheckpointFormat::PreFoodPheromone
                        | CheckpointFormat::PreAgeSensor
                        | CheckpointFormat::PrePhytoEnergy
                        | CheckpointFormat::PrePhytoColony
                        | CheckpointFormat::PrePhytoMembrane
                        | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass
                        | CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators
                ) {
                    read_f32(reader)?
                } else {
                    0.0
                },
                donate: if matches!(
                    checkpoint_format,
                    CheckpointFormat::PreLongevity
                        | CheckpointFormat::PreEventCounters
                        | CheckpointFormat::PreAgeCounters
                        | CheckpointFormat::PreFoodSensorRange
                        | CheckpointFormat::PreNeuralNodeActivity
                        | CheckpointFormat::PreFoodPheromone
                        | CheckpointFormat::PreAgeSensor
                        | CheckpointFormat::PrePhytoEnergy
                        | CheckpointFormat::PrePhytoColony
                        | CheckpointFormat::PrePhytoMembrane
                        | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass
                        | CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators
                ) {
                    read_f32(reader)?
                } else {
                    0.0
                },
                burn: if matches!(checkpoint_format, CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators | CheckpointFormat::PreBiomass) {
                    read_f32(reader)?
                } else {
                    0.0
                },
            };
            let sensors = read_sensors(reader, checkpoint_format)?;
            let genome = if checkpoint_format == CheckpointFormat::V1 {
                let mut bits = [0u8; crate::simulation::genome::LEGACY_V1_GENOME_BYTES];
                reader.read_exact(&mut bits)?;
                Genome::from_legacy_v1_bytes(bits)
            } else if checkpoint_format == CheckpointFormat::Current {
                let mut bits = [0u8; crate::simulation::genome::GENOME_BYTES];
                reader.read_exact(&mut bits)?;
                Genome::from_bytes(bits)
            } else if checkpoint_format == CheckpointFormat::PreNeuronGenes {
                // V9.0.0: 207 bytes, sem genes de neurônio nem longevidade.
                let mut bits = [0u8; crate::simulation::genome::PRE_NEURON_GENOME_BYTES];
                reader.read_exact(&mut bits)?;
                Genome::from_pre_neuron_bytes(bits)
            } else if matches!(
                checkpoint_format,
                CheckpointFormat::PreFatigue | CheckpointFormat::PreMutators | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass | CheckpointFormat::PrePhytoMembrane | CheckpointFormat::PrePhytoColony | CheckpointFormat::PrePhytoEnergy | CheckpointFormat::PreAgeSensor
            ) {
                // V9.0.0: até a V8 o genoma tinha 157 bytes.
                let mut bits = [0u8; crate::simulation::genome::PRE_MUTATOR_GENOME_BYTES];
                reader.read_exact(&mut bits)?;
                Genome::from_pre_mutator_bytes(bits)
            } else if checkpoint_format == CheckpointFormat::PreFoodPheromone {
                let mut bits = [0u8; crate::simulation::genome::PRE_MUTATOR_GENOME_BYTES];
                reader.read_exact(&mut bits)?;
                Genome::from_pre_food_pheromone_bytes(bits)
            } else if checkpoint_format == CheckpointFormat::PreNeuralNodeActivity {
                let mut bits = [0u8; PRE_NEURAL_NODE_ACTIVITY_GENOME_BYTES];
                reader.read_exact(&mut bits)?;
                Genome::from_pre_neural_node_activity_bytes(bits)
            } else {
                let mut bits = [0u8; PRE_FOOD_SENSOR_RANGE_GENOME_BYTES];
                reader.read_exact(&mut bits)?;
                if checkpoint_format == CheckpointFormat::V2 {
                    Genome::from_legacy_v2_bytes(bits)
                } else if checkpoint_format == CheckpointFormat::PrePheromone {
                    Genome::from_pre_pheromone_bytes(bits)
                } else if matches!(
                    checkpoint_format,
                    CheckpointFormat::PreDonation | CheckpointFormat::PreWorldExpansion
                ) {
                    Genome::from_pre_donation_bytes(bits)
                } else if checkpoint_format == CheckpointFormat::PreFoodSensorRange {
                    Genome::from_pre_food_sensor_range_bytes(bits)
                } else {
                    Genome::from_pre_food_sensor_range_bytes(bits)
                }
            };
            // Todo formato anterior à V5.0.0 usa a topologia de 56 slots: o
            // sensor de idade abre o slot 26 e desloca internos e motores.
            let genome = if matches!(checkpoint_format, CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass | CheckpointFormat::PrePhytoMembrane | CheckpointFormat::PrePhytoColony | CheckpointFormat::PrePhytoEnergy) {
                genome
            } else {
                genome.with_age_sensor_slot()
            };
            // V6.0.4: todo formato anterior abre o slot do contato com membrana
            // e o motor Queimar (internos e motores andam +1).
            let genome = if matches!(checkpoint_format, CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators | CheckpointFormat::PreBiomass) {
                genome
            } else {
                genome.with_membrane_slots()
            };
            // V9.0.0: com a topologia já atual, desliga as ligações que o bit
            // antigo de atividade matava (o comportamento salvo não muda).
            // V13.2.0: abre Lz, Lzx e Lzy (internos e motores andam +3).
            let mut genome = if opens_light_slots { genome.with_light_slots() } else { genome };
            genome.fold_legacy_activity();
            // V9.1.0 (A3): a longevidade salva vai para dentro do genoma.
            genome.set_longevity_allele(longevity_gene.allele());
            let mut internal_state = [0.0; crate::simulation::brain::INTERNAL_COUNT];
            for value in &mut internal_state {
                *value = read_f32(reader)?;
            }
            let mut brain = Brain::default();
            brain.configure_network(genome.decode_connections(), genome.neural_node_activity());
            brain.set_neuron_params(genome.neuron_params());
            brain.restore_internal_state(internal_state);
            organisms.push(Organism {
                id,
                position,
                energy,
                age_ticks,
                longevity_gene,
                generation,
                children_produced,
                crowding_violation,
                external_force,
                burn_fatigue: 0.0,
                phagocytosis_fatigue: 0.0,
                parent_id: 0,
                lineage_node: NO_NODE,
                birth_tick: tick.saturating_sub(age_ticks),
                grandparent_id: 0,
                birth_flips: Vec::new(),
                birth_recorded: false,
                burn_had_target: false,
                phagocytosis_had_target: false,
                motors,
                sensors,
                brain,
                genome,
            });
        }
        if matches!(checkpoint_format, CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators) {
            for organism in &mut organisms {
                organism.burn_fatigue = read_f32(reader)?.clamp(0.0, 1.0);
                organism.phagocytosis_fatigue = read_f32(reader)?.clamp(0.0, 1.0);
            }
        }
        let ledger = EnergyLedger {
            opening: organisms.iter().map(|organism| organism.energy as f64).sum(),
            ..EnergyLedger::default()
        };
        Ok(Self {
            tick,
            births_total,
            deaths_total,
            births_by_neural_decision_total,
            births_by_energy_limit_total,
            deaths_by_starvation_total,
            deaths_by_phagocytosis_total,
            deaths_by_age_total,
            sun_drift: SunDrift::default(),
            life_stats: LifeStats::default(),
            species_stats: Default::default(),
            cannibal_reproduction_minimum: DEFAULT_CANNIBAL_REPRODUCTION_MINIMUM,
            cannibal_upkeep: DEFAULT_CANNIBAL_UPKEEP,
            ledger,
            behavior: BehaviorStats::default(),
            phagocytosis_pulls: Vec::new(),
            sun: SunSettings::default(),
            light_table: LightTable::default(),
            phyto_life: PhytoLifeStats::default(),
            reproduction_minimum: MAX_ENERGY,
            phytoplankton_reproduction_rate: DEFAULT_PHYTOPLANKTON_GENERATION,
            phytoplankton_stock_limit: DEFAULT_PHYTOPLANKTON_STOCK_LIMIT,
            phytoplankton_bit_flip: DEFAULT_PHYTOPLANKTON_BIT_FLIP,
            mutators_enabled: true,
            phytoplankton_metabolism: DEFAULT_PHYTOPLANKTON_METABOLISM,
            phytoplankton_starved: 0,
            colony_born: std::collections::HashMap::new(),
            membrane_breaches_total: 0,
            colony_breaches: std::collections::HashMap::new(),
            next_phyto_id: 0,
            next_colony_id: 0,
            colony_dirty: true,
            colony_relabel_now: true,
            colony_slots: 0,
            phyto_scratch: PhytoScratch::default(),
            membrane_knee: DEFAULT_MEMBRANE_KNEE,
            membrane_decay: DEFAULT_MEMBRANE_DECAY,
            membrane_min_colony: DEFAULT_MEMBRANE_MIN_COLONY,
            pending_founders: Vec::new(),
            waiting_cannibals: Vec::new(),
            cannibal_prey_target: 0,
            warmup_phyto_target: 0,
            founders_released_at: None,
            genealogy: Genealogy::default(),
            membrane_block: DEFAULT_MEMBRANE_BLOCK,
            membrane_max: DEFAULT_MEMBRANE_MAX,
            membrane_regen: DEFAULT_MEMBRANE_REGEN,
            membrane_tension: DEFAULT_MEMBRANE_TENSION,
            burn_intensity: DEFAULT_BURN_INTENSITY,
            burn_cost: DEFAULT_BURN_COST,
            membrane_adhesion: DEFAULT_MEMBRANE_ADHESION,
            movement_weight: None,
            decision_costs: DecisionCosts::default(),
            biomass_ledger: BiomassLedger {
                opening: biomass.iter().map(|item| item.energy as f64).sum(),
                ..BiomassLedger::default()
            },
            biomass,
            biomass_settings: BiomassSettings::default(),
            prey_value: 1.0,
            biomass_grid: BiomassGrid::default(),
            energy_capacity,
            food,
            organisms,
            map,
            pheromones: PheromoneField::default(),
            desert_spawn_credit,
            fertile_spawn_credit,
            next_organism_id,
            random_state,
            anti_cramming,
            crowding: CrowdingMetrics::default(),
            full_sensors: false,
        })
    }

    pub fn average_energy(&self) -> f32 {
        if self.organisms.is_empty() {
            0.0
        } else {
            self.organisms
                .iter()
                .map(|organism| organism.energy)
                .sum::<f32>()
                / self.organisms.len() as f32
        }
    }

    /// Atualiza a regra de reprodução do fitoplâncton sem reiniciar o mundo.
    /// V6.0.1: a "taxa" passou a ser a energia gerada por tick em luz plena
    /// (geração no sol). O fito se divide quando o estoque chega no limite.
    pub fn set_phytoplankton_reproduction_rate(&mut self, rate: f32) {
        self.phytoplankton_reproduction_rate = rate.clamp(0.0, MAX_PHYTOPLANKTON_GENERATION);
    }

    /// V6.0.3: joelho da grossura (depois dele cada ponto custa cada vez
    /// mais), desgaste da reserva por tick, regeneração do trecho (pontos por
    /// tick) e tensão da membrana (fecha reentrâncias).
    pub fn set_membrane_settings(&mut self, knee: f32, decay: f32, regen: f32, tension: f32) {
        self.membrane_knee = knee.clamp(10.0, 5_000.0);
        self.membrane_decay = decay.clamp(0.0, 0.05);
        self.membrane_regen = regen.clamp(0.0, 10.0);
        self.membrane_tension = tension.clamp(0.0, 0.5);
    }

    /// V6.0.6: tamanho mínimo da colônia para ter membrana, grossura mínima
    /// para bloquear e teto da grossura.
    pub fn set_membrane_rules(&mut self, min_colony: f32, block: f32, max: f32) {
        self.membrane_min_colony = min_colony.clamp(1.0, 500.0).round();
        self.membrane_block = block.clamp(0.0, 500.0);
        self.membrane_max = max.clamp(1.0, 5_000.0);
    }

    /// V7.1.0: custos das decisões (ver [`DecisionCosts`]).
    pub fn set_decision_costs(&mut self, costs: DecisionCosts) {
        self.decision_costs = costs.clamped();
    }

    /// V6.0.4: intensidade e custo do motor Queimar e adesão da membrana.
    /// V8.1.0: peso pela energia (None = regra antiga, pelo raio).
    pub fn set_movement_weight(&mut self, weight: Option<MovementWeight>) {
        self.movement_weight = weight.map(|w| MovementWeight {
            reference_energy: w.reference_energy.clamp(1.0, 1_000_000.0),
            speed_exponent: w.speed_exponent.clamp(0.0, 5.0),
            cost_exponent: w.cost_exponent.clamp(0.0, 5.0),
        });
    }

    pub fn set_burn_settings(&mut self, intensity: f32, cost: f32, adhesion: f32) {
        self.burn_intensity = intensity.clamp(0.0, 20.0);
        self.burn_cost = cost.clamp(0.0, 20.0);
        self.membrane_adhesion = adhesion.clamp(0.0, 0.2);
    }

    /// V6.1.0: controles da biomassa.
    pub fn set_biomass_settings(&mut self, settings: BiomassSettings) {
        self.biomass_settings = BiomassSettings {
            yield_fraction: settings.yield_fraction.clamp(0.0, 1.0),
            gravity: settings.gravity.clamp(0.0, 200.0),
            range: settings.range.clamp(20.0, biomass::BIOMASS_MAX_RANGE),
            bite: settings.bite.clamp(0.0, 5.0),
            smell: settings.smell.clamp(0.0, 2.0),
            red_chance: settings.red_chance.clamp(0.0, 1.0),
            red_consumption: settings.red_consumption.clamp(0.0, 20.0),
            decay: settings.decay.clamp(0.0, 0.01),
        };
    }

    /// V9.5.0: esquece o nascimento das colônias que não existem mais (no
    /// máximo uma vez a cada 1.000 ticks).
    fn prune_colony_births(&mut self) {
        if self.colony_born.len() < 4 * self.food.len().max(64) && self.tick % 1_000 != 0 {
            return;
        }
        let alive: std::collections::HashSet<u32> = self.food.iter().map(|p| p.colony).collect();
        self.colony_born.retain(|colony, _| alive.contains(colony));
        self.colony_breaches.retain(|colony, _| alive.contains(colony));
    }

    /// V9.5.0: tick de nascimento da colônia e de qual colônia ela se partiu
    /// (0 = nasceu de um fito solto). `None` se ela nasceu antes da abertura.
    pub fn colony_birth(&self, colony: u32) -> Option<(u64, u32)> {
        self.colony_born.get(&colony).copied()
    }

    /// V9.5.2: trechos de membrana abertos agora (rompidos e ainda sem
    /// fechar) e quantas colônias têm pelo menos um.
    pub fn membrane_open_now(&self) -> (usize, usize) {
        let mut colonies: Vec<u32> = self.food.iter().filter(|p| p.breached).map(|p| p.colony).collect();
        let segments = colonies.len();
        colonies.sort_unstable();
        colonies.dedup();
        (segments, colonies.len())
    }

    /// V9.5.0: resumo de todas as colônias com pelo menos `min_size` fitos.
    pub fn colony_summaries(&self, min_size: usize) -> Vec<ColonySummary> {
        let mut by: std::collections::HashMap<u32, ColonySummary> = std::collections::HashMap::new();
        for particle in &self.food {
            let entry = by.entry(particle.colony).or_insert_with(|| ColonySummary {
                id: particle.colony,
                born_tick: self.colony_birth(particle.colony).map(|b| b.0),
                ..ColonySummary::default()
            });
            entry.size += 1;
            entry.reds += particle.red as u32;
            entry.membrane |= particle.in_membrane_colony();
            entry.center += particle.position;
        }
        for item in &self.biomass {
            if let Some(entry) = (item.colony != 0).then(|| by.get_mut(&item.colony)).flatten() {
                entry.reserve += item.energy;
            }
        }
        let mut list: Vec<ColonySummary> = by
            .into_values()
            .filter(|c| c.size as usize >= min_size.max(1))
            .map(|mut c| {
                c.center /= c.size as f32;
                c
            })
            .collect();
        list.sort_unstable_by(|a, b| b.size.cmp(&a.size).then(a.id.cmp(&b.id)));
        list
    }

    /// V9.5.0: relatório completo de uma colônia (painel da colônia).
    pub fn colony_report(&self, colony: u32) -> Option<ColonyReport> {
        let members: Vec<&Phytoplankton> = self.food.iter().filter(|p| p.colony == colony).collect();
        if members.is_empty() {
            return None;
        }
        let n = members.len() as f32;
        let center = members.iter().fold(Vec2::ZERO, |sum, p| sum + p.position) / n;
        let mut report = ColonyReport {
            id: colony,
            born_tick: self.colony_birth(colony).map(|b| b.0),
            parent: self.colony_birth(colony).map(|b| b.1).unwrap_or(0),
            size: members.len() as u32,
            center,
            stock_limit: self.phytoplankton_stock_limit,
            membrane_min: f32::MAX,
            ..ColonyReport::default()
        };
        let mut radius = 0.0f32;
        let mut membrane_sum = 0.0f32;
        let mut genes = [0.0f32; 4];
        for p in &members {
            radius = radius.max(p.position.distance(center));
            report.stock += p.stock.max(0.0);
            report.reds += p.red as u32;
            report.membrane |= p.in_membrane_colony();
            report.membrane_reserve += p.membrane_share;
            report.cohesion += p.cohesion;
            report.open_segments += p.breached as u32;
            if p.node {
                report.border += 1;
                membrane_sum += p.membrane;
                report.membrane_min = report.membrane_min.min(p.membrane);
                report.membrane_max = report.membrane_max.max(p.membrane);
                report.burning += p.is_burning() as u32;
            }
            for (k, gene) in genes.iter_mut().enumerate().take(3) {
                *gene += p.gene(k as u32);
            }
            genes[3] += p.lifespan_factor();
        }
        report.interior = report.size - report.border;
        report.radius = radius;
        if report.border > 0 {
            report.membrane_mean = membrane_sum / report.border as f32;
        } else {
            report.membrane_min = 0.0;
        }
        report.genes = genes.map(|g| g / n);
        report.reserve = self.biomass.iter().filter(|b| b.colony == colony).map(|b| b.energy).sum();
        report.breaches = self.colony_breaches.get(&colony).copied().unwrap_or(0);
        // Células dentro: centro a menos de 85% do raio da colônia.
        let inside = (radius * 0.85).max(0.0);
        report.cells_inside = self
            .organisms
            .iter()
            .filter(|o| o.position.distance_squared(center) < inside * inside)
            .count() as u32;
        Some(report)
    }

    /// V9.4.0: metabolismo do fito; com o estoque abaixo de zero, ele morre de fome.
    pub fn set_phytoplankton_metabolism(&mut self, metabolism: f32) {
        self.phytoplankton_metabolism = metabolism.clamp(0.0, 1.0);
    }

    pub fn set_phytoplankton_genetics(&mut self, stock_limit: f32, bit_flip: f32) {
        self.phytoplankton_stock_limit = stock_limit.clamp(10.0, 1_000.0);
        self.phytoplankton_bit_flip = bit_flip.clamp(0.0, 0.5);
    }

    pub fn energy_distribution(&self, bucket_count: usize) -> (Vec<usize>, f32) {
        let bucket_count = bucket_count.max(1);
        let bucket_width = self.energy_capacity / bucket_count as f32;
        let mut counts = vec![0; bucket_count];
        for organism in &self.organisms {
            let index = (organism.energy / bucket_width).floor() as usize;
            counts[index.min(bucket_count - 1)] += 1;
        }
        (counts, bucket_width)
    }

    #[allow(dead_code)] // usado pelo executável independente do laboratório
    pub fn average_connection_count(&self) -> f32 {
        if self.organisms.is_empty() {
            0.0
        } else {
            self.organisms
                .iter()
                .map(|organism| organism.brain.connection_count() as f32)
                .sum::<f32>()
                / self.organisms.len() as f32
        }
    }

    /// V13.6.0: vida máxima média das vivas, pelo gene de longevidade.
    pub fn average_maximum_age_ticks(&self) -> f32 {
        if self.organisms.is_empty() {
            return 0.0;
        }
        (self.organisms.iter().map(|o| o.maximum_age_ticks() as f64).sum::<f64>() / self.organisms.len() as f64) as f32
    }

    pub fn average_age_ticks(&self) -> f32 {
        if self.organisms.is_empty() {
            0.0
        } else {
            self.organisms
                .iter()
                .map(|organism| organism.age_ticks as f32)
                .sum::<f32>()
                / self.organisms.len() as f32
        }
    }

    pub fn average_generation(&self) -> f32 {
        if self.organisms.is_empty() {
            0.0
        } else {
            self.organisms
                .iter()
                .map(|organism| organism.generation as f32)
                .sum::<f32>()
                / self.organisms.len() as f32
        }
    }

    pub fn most_similar_living_cell(&self, organism_id: u64) -> Option<(u64, f32)> {
        let observed = self
            .organisms
            .iter()
            .find(|organism| organism.id == organism_id)?;
        self.organisms
            .iter()
            .filter(|organism| organism.id != organism_id)
            .map(|organism| (organism.id, observed.genome.similarity_to(&organism.genome)))
            .max_by(|left, right| left.1.total_cmp(&right.1))
    }

    fn update_sensors<Observer: TickObserver>(
        &mut self,
        flow: &FlowField,
        reproduction_limit: f32,
        observer: &mut Observer,
    ) {
        observer.begin(TickPhase::Sensors);
        // Sensores que nenhuma ligação efetiva lê não mudam o cérebro: não
        // são calculados e ficam zerados (a constante continua 1). Com
        // `full_sensors` tudo é calculado, como antes da V3.0.4.
        let reads: Vec<u32> = self
            .organisms
            .iter()
            .map(|organism| {
                if self.full_sensors {
                    u32::MAX
                } else {
                    organism.brain.external_reads()
                }
            })
            .collect();
        let any_reads = |mask: u32| reads.iter().any(|read| read & mask != 0);
        // A visão responde a qualquer entidade visível, não a uma categoria
        // de alimento. A grade limita a busca ao alcance anatômico e junta
        // fitoplâncton e outras células no mesmo retrato espacial.
        // Sem ninguém que veja, a grade nem é montada.
        let visible_grid = if !any_reads(SENSOR_VISION) {
            PointGrid::from_points(std::iter::empty())
        } else {
            PointGrid::from_points(
                self.food
                    .iter()
                    .map(|particle| particle.position)
                    .chain(self.biomass.iter().map(|item| item.position))
                    .chain(self.organisms.iter().map(|organism| organism.position)),
            )
        };
        // A mesma grade que acelera o anti-cramming encontra contatos físicos
        // sem comparar toda a população. O retrato é calculado antes de
        // alterar qualquer SensorInput, para todos verem o mesmo tick.
        let contacts: Vec<bool> = if any_reads(SENSOR_CONTACT) {
            let organism_grid = self.organism_grid();
            map_indices(self.organisms.len(), 512, 128, |index| {
                reads[index] & SENSOR_CONTACT != 0 && self.has_contact(index, &organism_grid)
            })
        } else {
            vec![false; self.organisms.len()]
        };
        observer.end(TickPhase::Sensors);
        // Visão e química só leem o retrato; separá-las em passadas próprias
        // não muda o resultado e permite medir cada custo.
        observer.begin(TickPhase::SensorVision);
        let visions: Vec<[Option<f32>; 4]> =
            map_indices(self.organisms.len(), 64, 16, |index| {
                let organism = &self.organisms[index];
                if reads[index] & SENSOR_VISION == 0 {
                    return [None; 4];
                }
                nearest_visible_in_cones(
                    &visible_grid,
                    organism.position,
                    organism.food_sensor_range(),
                    &self.map,
                    self.pheromones.wall_clearance(),
                )
            });
        observer.end(TickPhase::SensorVision);
        observer.begin(TickPhase::SensorChemical);
        let chemicals: Vec<[ChemicalSensors; 5]> =
            map_indices(self.organisms.len(), 1_024, 256, |index| {
                let read = reads[index];
                self.pheromones.sensors_for_groups(
                    &self.organisms[index],
                    [
                        read & SENSOR_PG != 0,
                        read & SENSOR_P1 != 0,
                        read & SENSOR_P2 != 0,
                        read & SENSOR_P3 != 0,
                        read & SENSOR_PF != 0,
                    ],
                )
            });
        observer.end(TickPhase::SensorChemical);
        observer.begin(TickPhase::Sensors);
        for (index, organism) in self.organisms.iter_mut().enumerate() {
            let current = if reads[index] & SENSOR_CURRENT != 0 {
                flow.sample_with_map(organism.position, Some(&self.map)) / MAX_FLOW_SPEED
            } else {
                Vec2::ZERO
            };
            let vision_range = organism.food_sensor_range();
            let nearest = visions[index];
            let chemical = chemicals[index];
            // V13.2.0: só quem tem ligação lendo Lz/Lzx/Lzy calcula a luz.
            let light = if reads[index] & SENSOR_LIGHT != 0 {
                light_sensors(&self.sun, &self.map, organism.position)
            } else {
                [0.0; 3]
            };
            organism.sensors = SensorInput {
                vision_left: cone_signal(nearest[0], vision_range),
                vision_right: cone_signal(nearest[1], vision_range),
                vision_up: cone_signal(nearest[2], vision_range),
                vision_down: cone_signal(nearest[3], vision_range),
                current_x: current.x,
                current_y: current.y,
                // A célula percebe a fração da energia que falta para a
                // divisão obrigatória, e não uma capacidade abstrata.
                energy: (organism.energy / reproduction_limit.max(1.0)).clamp(0.0, 1.0),
                constant: 1.0,
                cell_contact: contacts[index] as u8 as f32,
                pg_intensity: chemical[0].intensity,
                pg_gradient_x: chemical[0].gradient_x,
                pg_gradient_y: chemical[0].gradient_y,
                p1_intensity: chemical[1].intensity,
                p1_gradient_x: chemical[1].gradient_x,
                p1_gradient_y: chemical[1].gradient_y,
                p2_intensity: chemical[2].intensity,
                p2_gradient_x: chemical[2].gradient_x,
                p2_gradient_y: chemical[2].gradient_y,
                p3_intensity: chemical[3].intensity,
                p3_gradient_x: chemical[3].gradient_x,
                p3_gradient_y: chemical[3].gradient_y,
                force_x: (organism.external_force.x / FORCE_SENSOR_DISPLACEMENT_SCALE)
                    .clamp(-1.0, 1.0),
                force_y: (organism.external_force.y / FORCE_SENSOR_DISPLACEMENT_SCALE)
                    .clamp(-1.0, 1.0),
                food_pheromone_intensity: chemical[4].intensity,
                food_pheromone_gradient_x: chemical[4].gradient_x,
                food_pheromone_gradient_y: chemical[4].gradient_y,
                // Idade relativa: quanto da própria vida já passou. Barata
                // como a energia, por isso sempre calculada.
                age: (organism.age_ticks as f32 / organism.maximum_age_ticks().max(1) as f32)
                    .clamp(0.0, 1.0),
                // V6.0.4: medido no contato com as membranas do tick anterior.
                membrane_contact: organism.sensors.membrane_contact,
                light_intensity: light[0],
                light_gradient_x: light[1],
                light_gradient_y: light[2],
            };
        }
        observer.end(TickPhase::Sensors);
    }

    fn organism_grid(&self) -> CellGrid {
        let cell_size = self.contact_grid_cell_size();
        let mut grid =
            CellGrid::with_capacity_and_hasher(self.organisms.len() * 2, Default::default());
        for (index, organism) in self.organisms.iter().enumerate() {
            grid.entry(grid_cell_with_size(organism.position, cell_size))
                .or_insert_with(Vec::new)
                .push(index);
        }
        grid
    }

    /// Similaridade da célula em contato com núcleo mais próximo. Empate por
    /// ID torna o sinal estável entre execuções com a mesma seed.
    fn has_contact(&self, index: usize, grid: &CellGrid) -> bool {
        let organism = &self.organisms[index];
        let origin = grid_cell_with_size(organism.position, self.contact_grid_cell_size());
        (-1..=1)
            .flat_map(|offset_y| {
                (-1..=1).filter_map(move |offset_x| {
                    grid.get(&(origin.0 + offset_x, origin.1 + offset_y))
                })
            })
            .flatten()
            .filter(|&&neighbor_index| neighbor_index != index)
            .any(|&neighbor_index| {
                let neighbor = &self.organisms[neighbor_index];
                let distance_squared = organism.position.distance_squared(neighbor.position);
                let contact_distance = organism.physical_radius() + neighbor.physical_radius();
                distance_squared <= contact_distance * contact_distance
            })
    }

    /// Executa a fase física da fagocitose. O motor só gera sucção quando o
    /// atacante possui ao menos 10% de vantagem de raio. Uma tentativa contra
    /// alvo maior ainda custa energia, mas não puxa nem causa dano.
    fn apply_phagocytosis(&mut self) -> PhagocytosisOutcome {
        let cell_size = self.contact_grid_cell_size() * (1.0 + PHAGOCYTOSIS_INTERACTION_MARGIN);
        let grid = self.organism_grid_for_distance(cell_size);
        let attempts: Vec<(usize, usize, f32)> = self
            .organisms
            .iter()
            .enumerate()
            .filter_map(|(index, organism)| {
                (organism.motors.phagocytose > 0.0)
                    .then(|| self.closest_phagocytosis_target(index, &grid))
                    .flatten()
                    .map(|target| (index, target, organism.motors.phagocytose))
            })
            .collect();

        let mut outcome = PhagocytosisOutcome::default();
        self.phagocytosis_pulls.clear();
        for (predator_index, prey_index, activation) in attempts {
            self.behavior.effective[BEHAVIOR_PHAGOCYTOSE] += activation as f64;
            // Há contato/aproximação real: ativar fagocitose sempre cobra um
            // pouco. Isso permite que a seleção elimine ataques inúteis.
            let cost_multiplier = self.organisms[predator_index].energy_cost_multiplier()
                * self.organisms[predator_index].physical_area_scale();
            let fatigue = fatigue_multiplier(
                self.decision_costs.fatigue_gain,
                self.organisms[predator_index].phagocytosis_fatigue,
            );
            let suction_cost =
                self.decision_costs.phagocytosis_cost * activation * cost_multiplier * fatigue;
            self.organisms[predator_index].energy -= suction_cost;
            self.organisms[predator_index].phagocytosis_had_target = true;
            self.ledger.suction += suction_cost as f64;
            // V7.1.0: abaixo do limiar a célula paga e não puxa nem captura.
            if activation < self.decision_costs.action_threshold {
                continue;
            }

            let predator_radius = self.organisms[predator_index].physical_radius();
            let prey_radius = self.organisms[prey_index].physical_radius();
            if predator_radius < prey_radius * PHAGOCYTOSIS_MIN_RADIUS_RATIO {
                continue;
            }

            let delta =
                self.organisms[prey_index].position - self.organisms[predator_index].position;
            let distance = delta.length();
            let direction = if distance > 0.001 {
                delta / distance
            } else {
                spread_direction(self.organisms[predator_index].id ^ self.organisms[prey_index].id)
            };
            let size_advantage = (predator_radius / prey_radius - 1.0).clamp(0.0, 1.0);
            // Como a emissão química e o alcance alimentar, a atração ganha
            // escala volumétrica (r³). O custo segue o expoente corporal
            // sublinear, portanto uma célula grande captura com mais
            // eficiência por energia investida.
            let size_capture_scale = (predator_radius / CELL_RADIUS).powi(3);
            let pull =
                MAX_PHAGOCYTOSIS_PULL_PER_TICK * activation * size_advantage * size_capture_scale;
            let predator_force = direction * pull * 0.20;
            let prey_force = -direction * pull * 0.80;
            if pull > 0.0 {
                let predator_position = self.organisms[predator_index].position;
                self.phagocytosis_pulls.push(PhagocytosisPull {
                    predator_id: self.organisms[predator_index].id,
                    prey_id: self.organisms[prey_index].id,
                    contact: predator_position
                        + direction * ((distance + predator_radius - prey_radius) * 0.5),
                    force: pull,
                    size_ratio: predator_radius / prey_radius,
                });
            }
            {
                let (predator, prey) = if predator_index < prey_index {
                    two_mut(&mut self.organisms, predator_index, prey_index)
                } else {
                    let (prey, predator) = two_mut(&mut self.organisms, prey_index, predator_index);
                    (predator, prey)
                };
                predator.position += predator_force;
                predator.external_force += predator_force;
                prey.position += prey_force;
                prey.external_force += prey_force;
            }

            outcome
                .protected_pairs
                .insert(pair_key(predator_index, prey_index));
            if distance <= predator_radius - prey_radius {
                outcome
                    .capture_candidates
                    .push((predator_index, prey_index));
            }
        }
        self.clamp_organisms_to_physical_bounds();
        outcome
    }

    fn closest_phagocytosis_target(
        &self,
        index: usize,
        grid: &CellGrid,
    ) -> Option<usize> {
        let organism = &self.organisms[index];
        let cell_size = self.contact_grid_cell_size() * (1.0 + PHAGOCYTOSIS_INTERACTION_MARGIN);
        let origin = grid_cell_with_size(organism.position, cell_size);
        (-1..=1)
            .flat_map(|offset_y| {
                (-1..=1).filter_map(move |offset_x| {
                    grid.get(&(origin.0 + offset_x, origin.1 + offset_y))
                })
            })
            .flatten()
            .filter(|&&neighbor_index| neighbor_index != index)
            .filter_map(|&neighbor_index| {
                let neighbor = &self.organisms[neighbor_index];
                let distance_squared = organism.position.distance_squared(neighbor.position);
                let interaction_distance = organism.physical_radius()
                    + neighbor.physical_radius()
                    + organism.physical_radius().min(neighbor.physical_radius())
                        * PHAGOCYTOSIS_INTERACTION_MARGIN;
                (distance_squared <= interaction_distance * interaction_distance).then_some((
                    neighbor_index,
                    distance_squared,
                    neighbor.id,
                ))
            })
            .min_by(|left, right| {
                left.1
                    .total_cmp(&right.1)
                    .then_with(|| left.2.cmp(&right.2))
            })
            .map(|target| target.0)
    }

    fn consume_phagocytosed(
        &mut self,
        capture_candidates: &[(usize, usize)],
        reproduction_limit: f32,
    ) {
        // BTreeMap: percorrida em ordem de índice. Com HashMap a ordem mudava
        // a cada execução, e um predador que engolisse duas presas no mesmo
        // tick podia somar as energias em ordem diferente.
        let mut winner_by_prey: BTreeMap<usize, usize> = BTreeMap::new();
        for &(predator_index, prey_index) in capture_candidates {
            let Some(predator) = self.organisms.get(predator_index) else {
                continue;
            };
            let Some(prey) = self.organisms.get(prey_index) else {
                continue;
            };
            let predator_radius = predator.physical_radius();
            let prey_radius = prey.physical_radius();
            if predator_radius < prey_radius * PHAGOCYTOSIS_MIN_RADIUS_RATIO
                || predator.position.distance(prey.position) > predator_radius - prey_radius
            {
                continue;
            }
            winner_by_prey
                .entry(prey_index)
                .and_modify(|known_predator| {
                    let known = &self.organisms[*known_predator];
                    let candidate_ratio = predator_radius / prey_radius;
                    let known_ratio = known.physical_radius() / prey_radius;
                    if candidate_ratio > known_ratio
                        || (candidate_ratio == known_ratio && predator.id < known.id)
                    {
                        *known_predator = predator_index;
                    }
                })
                .or_insert(predator_index);
        }

        if winner_by_prey.is_empty() {
            return;
        }
        let mut energy_gains = vec![0.0; self.organisms.len()];
        let mut consumed = vec![false; self.organisms.len()];
        for (prey_index, predator_index) in winner_by_prey {
            if prey_index != predator_index {
                energy_gains[predator_index] += self.organisms[prey_index].energy.max(0.0) * self.prey_value;
                consumed[prey_index] = true;
            }
        }
        for (index, gain) in energy_gains.into_iter().enumerate() {
            if gain > 0.0 && !consumed[index] {
                let before = self.organisms[index].energy;
                self.organisms[index].energy =
                    (self.organisms[index].energy + gain).min(reproduction_limit);
                let gained = self.organisms[index].energy - before;
                self.ledger.prey += self.organisms[index].energy as f64 - before as f64;
                self.species_stats[self.organisms[index].species() as usize].prey_energy += gained as f64;
                // V6.1.0: o que não coube no predador vira biomassa (D1).
                let surplus = (gain - gained).max(0.0) * self.biomass_settings.yield_fraction;
                if surplus >= BIOMASS_DUST {
                    self.biomass_ledger.from_surplus += surplus as f64;
                    self.biomass.push(Biomass {
                        position: self.organisms[index].position,
                        energy: surplus,
                        colony: 0,
                    });
                }
            }
        }
        self.ledger.prey_removed += self
            .organisms
            .iter()
            .zip(&consumed)
            .filter(|(_, consumed)| **consumed)
            .map(|(organism, _)| organism.energy as f64)
            .sum::<f64>();
        for (organism, _) in self.organisms.iter().zip(&consumed).filter(|(_, consumed)| **consumed) {
            self.life_stats.death_age_sum += organism.age_ticks as f64;
            self.life_stats.deaths += 1;
            self.species_stats[organism.species() as usize].eaten += 1;
        }
        let population_before = self.organisms.len();
        self.organisms = self
            .organisms
            .drain(..)
            .enumerate()
            .filter_map(|(index, organism)| (!consumed[index]).then_some(organism))
            .collect();
        self.deaths_total += (population_before - self.organisms.len()) as u64;
        self.deaths_by_phagocytosis_total += (population_before - self.organisms.len()) as u64;
    }

    /// Troca conservativa de energia entre corpos em contato. A escolha do
    /// alvo é geométrica e neutra; parentesco só influencia a decisão pela
    /// rede, via Ct + PG e pelo motor Doar.
    fn apply_donations(&mut self, energy_capacity: f32) {
        let grid = self.organism_grid();
        let attempts: Vec<(usize, usize, f32)> = self
            .organisms
            .iter()
            .enumerate()
            .filter_map(|(donor, organism)| {
                (organism.motors.donate > 0.0)
                    .then(|| self.closest_contact_target(donor, &grid))
                    .flatten()
                    .map(|target| (donor, target, organism.motors.donate))
            })
            .collect();

        for (donor_index, recipient_index, activation) in attempts {
            if donor_index == recipient_index
                || donor_index >= self.organisms.len()
                || recipient_index >= self.organisms.len()
            {
                continue;
            }
            let (donor, recipient) = if donor_index < recipient_index {
                let (donor, recipient) = two_mut(&mut self.organisms, donor_index, recipient_index);
                (donor, recipient)
            } else {
                let (recipient, donor) = two_mut(&mut self.organisms, recipient_index, donor_index);
                (donor, recipient)
            };
            // A taxa operacional também sai do doador. Logo, a energia
            // transferível precisa caber junto com esse custo acima da reserva.
            let operational_cost = DONATION_OPERATIONAL_COST * donor.energy_cost_multiplier();
            let available =
                (donor.energy - DONATION_RESERVE_ENERGY).max(0.0) / (1.0 + operational_cost);
            let room = (energy_capacity - recipient.energy).max(0.0);
            let transfer = (MAX_DONATION_PER_TICK * activation)
                .min(available)
                .min(room);
            if transfer <= 0.0 {
                continue;
            }
            self.behavior.effective[BEHAVIOR_DONATE] += activation as f64;
            let debit = transfer + transfer * operational_cost;
            donor.energy -= debit;
            recipient.energy += transfer;
            self.ledger.donated += transfer as f64;
            self.ledger.donation_cost += debit as f64 - transfer as f64;
        }
    }

    fn closest_contact_target(
        &self,
        index: usize,
        grid: &CellGrid,
    ) -> Option<usize> {
        let organism = &self.organisms[index];
        let origin = grid_cell_with_size(organism.position, self.contact_grid_cell_size());
        (-1..=1)
            .flat_map(|offset_y| {
                (-1..=1).filter_map(move |offset_x| {
                    grid.get(&(origin.0 + offset_x, origin.1 + offset_y))
                })
            })
            .flatten()
            .filter(|&&candidate| candidate != index)
            .filter_map(|&candidate| {
                let other = &self.organisms[candidate];
                let distance_squared = organism.position.distance_squared(other.position);
                let contact_radius = organism.physical_radius() + other.physical_radius();
                (distance_squared <= contact_radius * contact_radius).then_some((
                    distance_squared,
                    other.id,
                    candidate,
                ))
            })
            .min_by(|left, right| {
                left.0
                    .total_cmp(&right.0)
                    .then_with(|| left.1.cmp(&right.1))
            })
            .map(|candidate| candidate.2)
    }

    /// Resolve sobreposições usando uma grade uniforme: só pares nos nove
    /// blocos locais são avaliados, em vez de comparar toda a população.
    fn apply_anti_cramming(&mut self, phagocytosis_pairs: &HashSet<(usize, usize)>) {
        for organism in &mut self.organisms {
            organism.crowding_violation = false;
        }
        self.crowding = CrowdingMetrics::default();
        if !self.anti_cramming.enabled {
            return;
        }
        if self.anti_cramming.force <= 0.0 {
            self.measure_crowding(phagocytosis_pairs);
            return;
        }

        let passes = (1.0 + self.anti_cramming.force * 5.0).round() as usize;
        for _ in 0..passes.clamp(1, MAX_CRAMMING_RELAXATION_PASSES) {
            let grid = self.organism_grid_for_distance(self.max_pair_exclusion_distance());
            self.resolve_cramming_pairs(&grid, phagocytosis_pairs);
        }
        self.measure_crowding(phagocytosis_pairs);
    }

    fn organism_grid_for_distance(&self, cell_size: f32) -> CellGrid {
        let mut grid =
            CellGrid::with_capacity_and_hasher(self.organisms.len() * 2, Default::default());
        for (index, organism) in self.organisms.iter().enumerate() {
            grid.entry(grid_cell_with_size(organism.position, cell_size))
                .or_insert_with(Vec::new)
                .push(index);
        }
        grid
    }

    fn resolve_cramming_pairs(
        &mut self,
        grid: &CellGrid,
        phagocytosis_pairs: &HashSet<(usize, usize)>,
    ) {
        let grid_size = self.max_pair_exclusion_distance();
        for index in 0..self.organisms.len() {
            let origin_cell = grid_cell_with_size(self.organisms[index].position, grid_size);
            for offset_y in -1..=1 {
                for offset_x in -1..=1 {
                    let cell = (origin_cell.0 + offset_x, origin_cell.1 + offset_y);
                    let Some(neighbors) = grid.get(&cell) else {
                        continue;
                    };
                    for &neighbor_index in neighbors {
                        if neighbor_index <= index {
                            continue;
                        }
                        if phagocytosis_pairs.contains(&(index, neighbor_index)) {
                            continue;
                        }
                        let exclusion_distance =
                            self.pair_exclusion_distance(index, neighbor_index);
                        let (left, right) = two_mut(&mut self.organisms, index, neighbor_index);
                        let (left_force, right_force) = resolve_pair_separation(
                            left,
                            right,
                            exclusion_distance,
                            self.anti_cramming.force,
                        );
                        left.external_force += left_force;
                        right.external_force += right_force;
                    }
                }
            }
        }
    }

    fn measure_crowding(&mut self, phagocytosis_pairs: &HashSet<(usize, usize)>) {
        let grid_size = self.max_pair_exclusion_distance();
        let grid = self.organism_grid_for_distance(grid_size);
        let mut violating_pairs = 0;
        let mut minimum_distance = f32::INFINITY;
        for index in 0..self.organisms.len() {
            let origin_cell = grid_cell_with_size(self.organisms[index].position, grid_size);
            for offset_y in -1..=1 {
                for offset_x in -1..=1 {
                    let cell = (origin_cell.0 + offset_x, origin_cell.1 + offset_y);
                    let Some(neighbors) = grid.get(&cell) else {
                        continue;
                    };
                    for &neighbor_index in neighbors {
                        if neighbor_index <= index {
                            continue;
                        }
                        if phagocytosis_pairs.contains(&(index, neighbor_index)) {
                            continue;
                        }
                        let distance = self.organisms[index]
                            .position
                            .distance(self.organisms[neighbor_index].position);
                        let exclusion_distance =
                            self.pair_exclusion_distance(index, neighbor_index);
                        if distance + 0.001 < exclusion_distance {
                            violating_pairs += 1;
                            minimum_distance = minimum_distance.min(distance);
                            self.organisms[index].crowding_violation = true;
                            self.organisms[neighbor_index].crowding_violation = true;
                        }
                    }
                }
            }
        }
        self.crowding = CrowdingMetrics {
            violating_pairs,
            minimum_violation_distance: (violating_pairs > 0).then_some(minimum_distance),
        };
    }

    /// O valor configurado na UI preserva a noção anterior de "espaço":
    /// 1R significa tocar os raios físicos; 3R significa deixar três vezes
    /// esse afastamento entre os dois núcleos.
    fn anti_cramming_spacing_multiplier(&self) -> f32 {
        (self.anti_cramming.exclusion_distance / MIN_EXCLUSION_DISTANCE)
            .clamp(1.0, MAX_EXCLUSION_DISTANCE / MIN_EXCLUSION_DISTANCE)
    }

    fn pair_exclusion_distance(&self, left: usize, right: usize) -> f32 {
        (self.organisms[left].physical_radius() + self.organisms[right].physical_radius())
            * self.anti_cramming_spacing_multiplier()
    }

    fn max_pair_exclusion_distance(&self) -> f32 {
        self.contact_grid_cell_size() * self.anti_cramming_spacing_multiplier()
    }

    fn contact_grid_cell_size(&self) -> f32 {
        self.organisms
            .iter()
            .map(Organism::physical_radius)
            .fold(CELL_RADIUS, f32::max)
            * 2.0
    }

    fn closest_organism_containing(
        &self,
        food_position: Vec2,
        grid: &CellGrid,
    ) -> Option<usize> {
        let cell = grid_cell_with_size(food_position, self.contact_grid_cell_size());
        (-1..=1)
            .flat_map(|offset_y| {
                (-1..=1)
                    .filter_map(move |offset_x| grid.get(&(cell.0 + offset_x, cell.1 + offset_y)))
            })
            .flatten()
            .filter_map(|index| {
                let organism = &self.organisms[*index];
                // V14.0.0: o canibal encosta no fito e não come.
                if organism.species() == Species::Cannibal {
                    return None;
                }
                let distance_squared = organism.position.distance_squared(food_position);
                (distance_squared <= organism.physical_radius().powi(2)).then_some((
                    *index,
                    distance_squared,
                    organism.id,
                ))
            })
            .min_by(|left, right| {
                left.1
                    .total_cmp(&right.1)
                    .then_with(|| left.2.cmp(&right.2))
            })
            .map(|winner| winner.0)
    }

    /// V14.0.0: o canibal colide com o fito solto e o empurra para a borda do
    /// corpo. Colônia com membrana já tem o contato dela (`apply_membrane_contacts`).
    fn bump_phytoplankton(&mut self, winners: &[Option<usize>], grid: &CellGrid) {
        if !self.organisms.iter().any(|organism| organism.species() == Species::Cannibal) {
            return;
        }
        let cell_size = self.contact_grid_cell_size();
        let pushes: Vec<Vec2> = map_indices(self.food.len(), 2_048, 1_024, |index| {
            let particle = &self.food[index];
            if winners[index].is_some() || particle.colony_membrane > 0.0 {
                return Vec2::ZERO;
            }
            let cell = grid_cell_with_size(particle.position, cell_size);
            let mut push = Vec2::ZERO;
            for offset_y in -1..=1 {
                for offset_x in -1..=1 {
                    let Some(indices) = grid.get(&(cell.0 + offset_x, cell.1 + offset_y)) else { continue };
                    for &other in indices {
                        let organism = &self.organisms[other];
                        if organism.species() != Species::Cannibal {
                            continue;
                        }
                        let delta = particle.position - organism.position;
                        let distance = delta.length();
                        let overlap = organism.physical_radius() - distance;
                        if overlap > 0.0 {
                            let direction = if distance > 0.001 { delta / distance } else { spread_direction(organism.id ^ index as u64) };
                            push += direction * overlap.min(CANNIBAL_BUMP_PER_TICK);
                        }
                    }
                }
            }
            push.clamp_length_max(CANNIBAL_BUMP_PER_TICK)
        });
        for (particle, push) in self.food.iter_mut().zip(pushes) {
            if push == Vec2::ZERO {
                continue;
            }
            let previous = particle.position;
            let target = previous + push;
            let target = vec2(
                clamp_coordinate_to_world(target.x, FOOD_RADIUS, self.map.arena.x),
                clamp_coordinate_to_world(target.y, FOOD_RADIUS, self.map.arena.y),
            );
            particle.position = self.map.constrain_to_walls_fast(target, previous, FOOD_RADIUS, self.pheromones.wall_clearance());
        }
    }

    /// Energia com que uma célula entra no mundo sem mãe. O canibal entra
    /// como se fosse filha de uma mãe no mínimo de divisão dele.
    fn founder_energy(&self, genome: &Genome) -> f32 {
        if genome.species() == Species::Cannibal {
            self.cannibal_founder_energy()
        } else {
            STARTING_ENERGY
        }
    }

    fn cannibal_founder_energy(&self) -> f32 {
        STARTING_ENERGY.max(self.cannibal_reproduction_minimum * 0.5)
    }

    /// Acerta a energia dos canibais fundadores que entraram antes de as
    /// regras do mundo chegarem (Sandbox sem pré-aquecimento).
    pub fn settle_founding_cannibals(&mut self) {
        let energy = self.cannibal_founder_energy();
        if self.tick != 0 {
            return;
        }
        for organism in &mut self.organisms {
            if organism.species() == Species::Cannibal {
                self.ledger.inserted += energy as f64 - organism.energy as f64;
                organism.energy = energy;
            }
        }
    }

    fn reproduce_ready_organisms(&mut self, minimum: f32, limit: f32) {
        // V10.0.0: a mãe precisa ter nó antes de a filha nascer.
        self.assign_genealogy_founders();
        let division_loss = self.decision_costs.division_loss;
        let cannibal_minimum = self.cannibal_reproduction_minimum;
        let mut lost_total = 0.0f64;
        let mut division_age_sum = 0.0f64;
        let mut divisions = 0u64;
        let mut first_division_age_sum = 0.0f64;
        let mut first_divisions = 0u64;
        let parents: Vec<(Vec2, Genome, LongevityGene, u32, f32, bool, u64, u32, u64)> = self
            .organisms
            .iter_mut()
            .filter_map(|organism| {
                let reached_energy_limit = organism.energy >= limit;
                let minimum = if organism.species() == Species::Cannibal { cannibal_minimum } else { minimum };
                let neural_decision = organism.energy >= minimum
                    && organism.motors.reproduce >= REPRODUCTION_ACTIVATION_THRESHOLD;
                if !reached_energy_limit && !neural_decision {
                    return None;
                }
                // O teto físico prevalece quando ambas as regras acontecem
                // no mesmo tick: assim a origem do nascimento fica inequívoca.
                let caused_by_energy_limit = reached_energy_limit;
                // V7.1.0: dividir custa uma fração da energia do pai.
                let lost = organism.energy * division_loss;
                lost_total += lost as f64;
                // V13.6.0: idade da mãe a cada divisão (tempo de geração).
                division_age_sum += organism.age_ticks as f64;
                divisions += 1;
                if organism.children_produced == 0 {
                    first_division_age_sum += organism.age_ticks as f64;
                    first_divisions += 1;
                }
                let child_energy = (organism.energy - lost) * 0.5;
                organism.energy = child_energy;
                organism.children_produced += 1;
                Some((
                    organism.position,
                    organism.genome.clone(),
                    organism.longevity_gene,
                    organism.generation + 1,
                    child_energy,
                    caused_by_energy_limit,
                    organism.id,
                    organism.lineage_node,
                    organism.parent_id,
                ))
            })
            .collect();
        self.ledger.division_loss += lost_total;
        self.life_stats.division_age_sum += division_age_sum;
        self.life_stats.divisions += divisions;
        self.life_stats.first_division_age_sum += first_division_age_sum;
        self.life_stats.first_divisions += first_divisions;

        let mut births = Vec::with_capacity(parents.len());
        let mut births_by_neural_decision = 0u64;
        let mut births_by_energy_limit = 0u64;
        for (
            parent_position,
            parent_genome,
            parent_longevity_gene,
            generation,
            child_energy,
            caused_by_energy_limit,
            parent_id,
            parent_node,
            grandparent_id,
        ) in parents
        {
            if caused_by_energy_limit {
                births_by_energy_limit += 1;
            } else {
                births_by_neural_decision += 1;
            }
            // V9.1.0 (A3): a longevidade mora no genoma e muta com ele
            // (16 bits × 1/1.024 = 1/64 por nascimento, como antes, agora
            // regulada pelos mutadores).
            let _ = parent_longevity_gene;
            let genome = Genome::mutated_from_with(&parent_genome, &mut self.random_state, self.mutators_enabled);
            let longevity_gene = LongevityGene::from_allele(genome.longevity_allele());
            let angle = self.next_random_unit() * std::f32::consts::TAU;
            let child_radius = physical_radius_for_energy(child_energy);
            let offset = vec2(angle.dcos(), angle.dsin()) * child_radius * 2.2;
            let position = vec2(
                clamp_coordinate_to_world(parent_position.x + offset.x, child_radius, self.map.arena.x),
                clamp_coordinate_to_world(parent_position.y + offset.y, child_radius, self.map.arena.y),
            );
            let mut child = self.make_organism(
                position,
                genome,
                longevity_gene,
                generation,
                child_energy,
            );
            // V10.0.0: genealogia (sem sorteio; não mexe na simulação).
            child.parent_id = parent_id;
            child.grandparent_id = grandparent_id;
            child.birth_flips = genome_flips(&parent_genome, &child.genome);
            child.birth_recorded = true;
            if parent_node != NO_NODE {
                child.lineage_node = self.genealogy.register_birth(
                    parent_node,
                    child.id,
                    &child.genome,
                    wiring_of(child.brain.connections()),
                    generation,
                    self.tick,
                );
            }
            self.species_stats[child.species() as usize].births += 1;
            births.push(child);
        }
        self.births_total += births.len() as u64;
        self.births_by_neural_decision_total += births_by_neural_decision;
        self.births_by_energy_limit_total += births_by_energy_limit;
        self.organisms.extend(births);
    }

    /// V9.5.0: depois de todos os empurrões (membrana, anticramming,
    /// sucção), nenhuma célula fica dentro da parede nem da folga dela.
    fn settle_organisms_against_walls(&mut self) {
        let clearance = self.pheromones.wall_clearance();
        for organism in &mut self.organisms {
            let reach = organism.physical_radius() + CELL_WALL_GAP;
            if clearance.lower_bound(organism.position) > reach {
                continue;
            }
            if self.map.overlaps_wall(organism.position, reach) {
                organism.position = self.map.resolve_wall_overlap(organism.position, reach);
            }
        }
    }

    fn clamp_organisms_to_physical_bounds(&mut self) {
        for organism in &mut self.organisms {
            let radius = organism.physical_radius();
            organism.position.x =
                clamp_coordinate_to_world(organism.position.x, radius, self.map.arena.x);
            organism.position.y =
                clamp_coordinate_to_world(organism.position.y, radius, self.map.arena.y);
        }
    }

    fn spawn_food_anywhere(&mut self) -> bool {
        let random_state = &mut self.random_state;
        let position = self
            .map
            .random_free_point(|| next_random_unit_from(random_state), FOOD_RADIUS);
        let genome = random_phytoplankton_genome(random_state);
        let stock = next_random_unit_from(random_state) * self.phytoplankton_stock_limit * 0.5;
        let (id, colony) = self.allocate_phytoplankton_ids(true);
        let slot = self.colony_slots;
        self.colony_slots += 1;
        self.food.push(Phytoplankton { position, age_ticks: 0, stock, genome, id, colony, slot, ..Phytoplankton::new(position, 0) });
        true
    }

    /// Garante o contador de ids (recalcula pelo maior id existente quando
    /// zerado, por exemplo depois de carregar um checkpoint) e devolve um id
    /// de fito novo e, se pedido, uma colônia nova.
    fn allocate_phytoplankton_ids(&mut self, new_colony: bool) -> (u32, u32) {
        if self.next_phyto_id == 0 || self.next_colony_id == 0 {
            self.next_phyto_id = self.food.iter().map(|p| p.id).max().unwrap_or(0) + 1;
            self.next_colony_id = self.food.iter().map(|p| p.colony).max().unwrap_or(0) + 1;
        }
        let id = self.next_phyto_id;
        self.next_phyto_id += 1;
        let colony = if new_colony {
            self.next_colony_id += 1;
            let colony = self.next_colony_id - 1;
            self.colony_born.insert(colony, (self.tick, 0));
            colony
        } else {
            0
        };
        (id, colony)
    }

    /// Dá id e colônia própria a quem ainda não tem (fitos criados com
    /// `Phytoplankton::new` ou vindos de runs anteriores à V6.0.2).
    fn ensure_phytoplankton_ids(&mut self) {
        if self.next_phyto_id == 0 || self.next_colony_id == 0 {
            self.allocate_phytoplankton_ids(false);
            self.next_phyto_id -= 1;
        }
        for index in 0..self.food.len() {
            if self.food[index].id == 0 {
                let (id, colony) = self.allocate_phytoplankton_ids(true);
                let particle = &mut self.food[index];
                particle.id = id;
                particle.colony = colony;
                particle.link_count = 0;
                particle.links = [0; PHYTOPLANKTON_MAX_LINKS];
                self.colony_dirty = true;
                self.colony_relabel_now = true;
            }
        }
    }

    /// Índice do fito com este id. A lista fica em ordem crescente de id
    /// (nascimentos e sementes entram no fim com ids novos; a remoção mantém a
    /// ordem), então a busca é binária e não aloca nada.
    #[inline]
    fn phytoplankton_index(&self, id: u32) -> Option<usize> {
        self.food.binary_search_by_key(&id, |particle| particle.id).ok()
    }

    /// V6.0.2: forças entre fitos. Ligados: mola (empurra perto, puxa longe,
    /// rompe além da ruptura). Mesma colônia sem ligação: atração fraca e
    /// ligação nova quando encostam. Colônias diferentes só se empurram:
    /// encostam e não se misturam. Sequencial: o resultado não depende de
    /// threads. A vizinhança usa uma grade plana reaproveitada (sem alocar).
    fn apply_phytoplankton_colony_forces(&mut self) {
        self.ensure_phytoplankton_ids();
        let count = self.food.len();
        if count == 0 {
            return;
        }
        let mut scratch = std::mem::take(&mut self.phyto_scratch);
        let reach = PHYTOPLANKTON_SPACING * 1.6;
        scratch.lite.clear();
        scratch.lite.extend(self.food.iter().map(|particle| PhytoLite {
            position: particle.position,
            id: particle.id,
            colony: particle.colony,
            cohesion: particle.cohesion,
            pin: particle.channel_fractions()[2],
        }));
        scratch.ids.clear();
        scratch.ids.extend(scratch.lite.iter().map(|particle| particle.id));
        scratch.grid.build(&scratch.lite, reach);
        // Cada fito soma as próprias forças (o par é visto dos dois lados), em
        // paralelo e sem escrever em nada compartilhado: o resultado não
        // depende do número de threads. Rupturas e ligações novas são
        // anotadas só pelo lado de menor id.
        let food = &self.food;
        let lite = &scratch.lite;
        let ids = &scratch.ids;
        let grid = &scratch.grid;
        let tension = self.membrane_tension;
        let results: Vec<ColonyForce> = map_indices(count, 1_024, 256, |i| {
            let a = food[i];
            let mut out = ColonyForce::default();
            let a_pin = lite[i].pin;
            for &link in a.linked_ids() {
                let Ok(j) = ids.binary_search(&link) else { continue };
                let b = lite[j];
                let delta = b.position - a.position;
                let distance = delta.length().max(0.01);
                let stored = ((a.cohesion + b.cohesion) / PHYTOPLANKTON_COHESION_REFERENCE).min(1.5);
                let pin = 1.0 + 2.0 * (a_pin + b.pin);
                let stiffness = PHYTOPLANKTON_SPRING * (1.0 + stored) * pin;
                let rupture = PHYTOPLANKTON_SPACING
                    * PHYTOPLANKTON_RUPTURE
                    * (1.0 + 0.8 * stored.min(1.0))
                    * (0.8 + 0.4 * pin / 3.0);
                if distance > rupture {
                    if a.id < b.id {
                        out.push_broken(j as u32);
                    }
                    continue;
                }
                let pull = (stiffness * (distance - PHYTOPLANKTON_SPACING)).clamp(-1.5, 1.5);
                out.force += delta / distance * pull;
            }
            let reach_squared = reach * reach;
            let mut local_sum = Vec2::ZERO;
            let mut local_count = 0.0f32;
            let mut visit = |j: usize, b: &PhytoLite| {
                if j == i {
                    return;
                }
                let delta = b.position - a.position;
                let distance_squared = delta.length_squared();
                if distance_squared >= reach_squared || distance_squared < 1e-8 {
                    return;
                }
                let distance = distance_squared.sqrt();
                let push = if a.colony == b.colony {
                    local_sum += b.position;
                    local_count += 1.0;
                    if distance < PHYTOPLANKTON_SPACING * 1.4 {
                        out.neighbours = out.neighbours.saturating_add(1);
                    }
                    let linked = a.is_linked_to(b.id);
                    if !linked && distance < PHYTOPLANKTON_SPACING * 1.25 && a.id < b.id {
                        out.push_link(j as u32);
                    }
                    if distance < PHYTOPLANKTON_SPACING * 0.95 {
                        -(PHYTOPLANKTON_SPACING * 0.95 - distance) * 0.25
                    } else if !linked {
                        0.004 * (1.0 + (a.cohesion + b.cohesion) / PHYTOPLANKTON_COHESION_REFERENCE)
                    } else {
                        0.0
                    }
                } else {
                    -(reach - distance) * 0.3
                };
                out.force += delta / distance * push;
            };
            // V9.4.0 (colônia-geleia): fito do miolo com as 6 ligações só
            // conversa com os ligados. Num favo, os outros irmãos ficam fora
            // do alcance; vizinhos de fora só existem na borda. Quem tem
            // ligação sobrando (borda, buraco) continua procurando em volta e
            // é puxado pela coesão até fechar a ligação.
            if !a.node && a.link_count as usize >= PHYTOPLANKTON_MAX_LINKS {
                for &link in a.linked_ids() {
                    if let Ok(j) = ids.binary_search(&link) {
                        visit(j, &lite[j]);
                    }
                }
            } else {
                grid.for_each_near(a.position, |j, b| visit(j, b));
            }
            // V6.0.3: tensão da membrana. O nó é puxado de leve para o centro
            // local da colônia: reentrâncias fecham. Fitos rígidos (coesão)
            // cedem menos.
            if out.neighbours < MEMBRANE_NODE_NEIGHBOURS && local_count >= 3.0 {
                let rigidity = (0.05 + 2.2 * a_pin + 0.2 * (a.cohesion / 40.0).min(1.0)).min(1.0);
                out.force += (local_sum / local_count - a.position) * tension * 0.1 * (1.1 - rigidity);
            }
            out
        });
        scratch.force.clear();
        scratch.neighbours.clear();
        scratch.broken.clear();
        scratch.new_links.clear();
        for (i, result) in results.iter().enumerate() {
            scratch.force.push(result.force);
            scratch.neighbours.push(result.neighbours);
            for &j in &result.broken[..result.broken_count as usize] {
                scratch.broken.push((i, j as usize));
            }
            for &j in &result.links[..result.link_count as usize] {
                scratch.new_links.push((i, j as usize));
            }
        }
        if !scratch.broken.is_empty() {
            self.colony_dirty = true;
        }
        for &(i, j) in &scratch.broken {
            let (a, b) = (self.food[i].id, self.food[j].id);
            self.food[i].remove_link(b);
            self.food[j].remove_link(a);
        }
        for &(i, j) in &scratch.new_links {
            if self.food[i].link_count as usize >= PHYTOPLANKTON_MAX_LINKS
                || self.food[j].link_count as usize >= PHYTOPLANKTON_MAX_LINKS
            {
                continue;
            }
            let (a, b) = (self.food[i].id, self.food[j].id);
            if self.food[i].add_link(b) {
                self.food[j].add_link(a);
            }
        }
        // O empurrão é aplicado junto com a corrente (uma checagem de parede só).
        for ((particle, &push), &neighbours) in self.food.iter_mut().zip(&scratch.force).zip(&scratch.neighbours) {
            particle.push = push;
            particle.node = neighbours < MEMBRANE_NODE_NEIGHBOURS;
        }
        self.phyto_scratch = scratch;
    }

    /// V6.0.2: limpa ligações com fitos que morreram e refaz as colônias como
    /// grupos ligados. Um grupo que se separou (fissão) ganha colônia nova; o
    /// primeiro pedaço (pela ordem da lista) mantém o número antigo. Só roda
    /// quando algo pode ter partido uma colônia (ligação rompida ou fito
    /// ligado que morreu). Também refaz as "vagas" densas usadas pelo PF.
    fn update_phytoplankton_colonies(&mut self) {
        let count = self.food.len();
        if !self.colony_dirty || count == 0 {
            return;
        }
        self.colony_relabel_now = false;
        self.colony_dirty = false;
        for i in 0..count {
            let mut particle = self.food[i];
            let mut k = 0;
            while k < particle.link_count as usize {
                if self.phytoplankton_index(particle.links[k]).is_none() {
                    particle.remove_link(particle.links[k]);
                } else {
                    k += 1;
                }
            }
            self.food[i].links = particle.links;
            self.food[i].link_count = particle.link_count;
        }
        let mut scratch = std::mem::take(&mut self.phyto_scratch);
        let parent = &mut scratch.parent;
        parent.clear();
        parent.extend(0..count as u32);
        fn find(parent: &mut [u32], mut x: usize) -> usize {
            while parent[x] as usize != x {
                parent[x] = parent[parent[x] as usize];
                x = parent[x] as usize;
            }
            x
        }
        for i in 0..count {
            for &link in self.food[i].linked_ids() {
                if let Some(j) = self.phytoplankton_index(link) {
                    let (ri, rj) = (find(parent, i), find(parent, j));
                    if ri != rj {
                        parent[ri.max(rj)] = ri.min(rj) as u32;
                    }
                }
            }
        }
        // Raízes na ordem da lista; cada colônia antiga fica com o primeiro
        // pedaço que aparecer, os outros pedaços ganham número novo.
        let roots = &mut scratch.roots;
        roots.clear();
        for i in 0..count {
            if find(parent, i) == i {
                roots.push((self.food[i].colony, i as u32));
            }
        }
        roots.sort_unstable();
        let slot_of_root = &mut scratch.slot_of_root;
        slot_of_root.clear();
        slot_of_root.resize(count, u32::MAX);
        let label_of_root = &mut scratch.label_of_root;
        label_of_root.clear();
        label_of_root.resize(count, 0);
        let mut previous_label = None;
        let mut slots = 0u32;
        let mut fresh = Vec::new();
        for &(label, root) in roots.iter() {
            let keep = previous_label != Some(label);
            previous_label = Some(label);
            slot_of_root[root as usize] = slots;
            slots += 1;
            if keep {
                label_of_root[root as usize] = label;
            } else {
                fresh.push(root);
            }
        }
        // Números novos em ordem de raiz, para não depender da ordenação.
        fresh.sort_unstable();
        for root in fresh {
            let from = self.food[root as usize].colony;
            let label = self.allocate_phytoplankton_ids(true).1;
            // V9.5.0: pedaço que se partiu nasce agora, filho da colônia antiga.
            self.colony_born.insert(label, (self.tick, from));
            label_of_root[root as usize] = label;
        }
        for i in 0..count {
            let root = find(parent, i);
            self.food[i].colony = label_of_root[root];
            self.food[i].slot = slot_of_root[root];
        }
        self.colony_slots = slots;
        self.phyto_scratch = scratch;
        self.prune_colony_births();
    }

    /// V6.0.2: uma fonte de PF por colônia, no centro dela, com a força de
    /// todos os fitos dela. As vagas densas evitam tabela de espalhamento.
    fn phytoplankton_colony_sources(&mut self) -> Vec<(Vec2, f32)> {
        if self.colony_relabel_now || self.colony_slots == 0 {
            self.update_phytoplankton_colonies();
        }
        let slots = self.colony_slots as usize;
        let mut sums = std::mem::take(&mut self.phyto_scratch.sums);
        sums.clear();
        sums.resize(slots, (Vec2::ZERO, 0.0));
        for particle in &self.food {
            if let Some(entry) = sums.get_mut(particle.slot as usize) {
                entry.0 += particle.position;
                entry.1 += 1.0;
            }
        }
        let sources = sums
            .iter()
            .filter(|(_, count)| *count > 0.0)
            .map(|&(sum, count)| (sum / count, count))
            .collect();
        self.phyto_scratch.sums = sums;
        self.update_phytoplankton_membranes();
        sources
    }

    /// V9.0.0: fitos vermelhos (Doomsday Protocol). Cada um digere, por
    /// tick, uma quantidade fixa da biomassa presa da própria colônia (só em
    /// colônia com membrana), fica com 10% (é o que o mantém vivo: ele paga
    /// esses mesmos 10% de manutenção) e repassa 90%, em partes iguais, aos
    /// fitos ligados diretamente a ele. Quem recebe usa como se tivesse
    /// produzido (dividido pelos genes Estoque, Membrana e Coesão). Ele não
    /// tira nada dos vizinhos. Sem fitos ligados, digere só a manutenção.
    fn feed_red_phytoplankton(&mut self) {
        if !self.food.iter().any(|particle| particle.red) {
            return;
        }
        let consumption = self.biomass_settings.red_consumption.max(0.0);
        let upkeep = consumption * RED_PHYTO_KEEP;
        let stock_limit = self.phytoplankton_stock_limit.max(1.0);
        let mut digested = 0.0f64;
        let mut transfers: Vec<(u32, f32)> = Vec::new();
        for index in 0..self.food.len() {
            if !self.food[index].red {
                continue;
            }
            let colony = self.food[index].colony;
            let links = self.food[index].link_count as usize;
            let want = if links > 0 { consumption } else { upkeep };
            let mut taken = 0.0f32;
            if want > 0.0 && self.food[index].in_membrane_colony() {
                for item in self.biomass.iter_mut() {
                    if taken >= want {
                        break;
                    }
                    if item.colony == colony && item.energy > 0.0 {
                        let bite = (want - taken).min(item.energy);
                        item.energy -= bite;
                        taken += bite;
                    }
                }
            }
            digested += taken as f64;
            let kept = if links > 0 { taken * RED_PHYTO_KEEP } else { taken };
            let particle = &mut self.food[index];
            particle.stock = (particle.stock + kept - upkeep).min(stock_limit);
            if links > 0 && taken > kept {
                // V9.4.0: os 90% vão para a colônia inteira, em partes iguais.
                transfers.push((colony, taken - kept));
            }
        }
        // Membros de cada colônia que recebe (fora o próprio vermelho, que
        // já ficou com a parte dele).
        let mut members: Vec<(u32, u32)> = Vec::new();
        if !transfers.is_empty() {
            let mut colonies: Vec<u32> = transfers.iter().map(|(colony, _)| *colony).collect();
            colonies.sort_unstable();
            colonies.dedup();
            for (index, particle) in self.food.iter().enumerate() {
                if !particle.red && colonies.binary_search(&particle.colony).is_ok() {
                    members.push((particle.colony, index as u32));
                }
            }
            members.sort_unstable();
        }
        for (colony, amount) in std::mem::take(&mut transfers) {
            let from = members.partition_point(|(label, _)| *label < colony);
            let to = members.partition_point(|(label, _)| *label <= colony);
            if to <= from {
                continue;
            }
            let share = amount / (to - from) as f32;
            for &(_, index) in &members[from..to] {
                let target = &mut self.food[index as usize];
                let [stock_part, membrane_part, cohesion_part] = target.channel_fractions();
                target.stock += stock_part * share;
                target.membrane_share += membrane_part * share;
                target.cohesion += cohesion_part * share;
            }
        }
        self.biomass_ledger.red_digested += digested;
    }

    /// V9.0.0: quantos fitos vermelhos existem agora.
    pub fn red_phytoplankton_count(&self) -> usize {
        self.food.iter().filter(|particle| particle.red).count()
    }

    /// V6.0.3: grossura de cada colônia e manutenção de cada trecho.
    ///
    /// `T = joelho × ln(1 + escala × reserva / borda / joelho)`: engrossar
    /// custa mais quanto maior a borda e, depois do joelho, cada ponto a mais
    /// rende cada vez menos (sem teto bruto). A borda é o número de nós ×
    /// espaçamento. Cada nó volta para `T` à taxa de regeneração, pagando com
    /// a própria parte da reserva; acima de `T` ele é cortado para `T`.
    fn update_phytoplankton_membranes(&mut self) {
        let slots = self.colony_slots as usize;
        let mut scratch = std::mem::take(&mut self.phyto_scratch);
        scratch.slot_reserve.clear();
        scratch.slot_reserve.resize(slots, 0.0);
        scratch.slot_nodes.clear();
        scratch.slot_nodes.resize(slots, 0);
        scratch.slot_count.clear();
        scratch.slot_count.resize(slots, 0);
        for particle in &self.food {
            let slot = particle.slot as usize;
            if slot < slots {
                scratch.slot_reserve[slot] += particle.membrane_share.max(0.0);
                scratch.slot_nodes[slot] += particle.node as u32;
                scratch.slot_count[slot] += 1;
            }
        }
        let knee = self.membrane_knee.max(1.0);
        // V6.0.6: colônia pequena não tem membrana (a reserva espera ela
        // crescer) e a grossura tem teto.
        let min_colony = self.membrane_min_colony.max(1.0) as u32;
        let ceiling = self.membrane_max.max(1.0);
        scratch.slot_thickness.clear();
        let thickness: Vec<f32> = scratch
            .slot_reserve
            .iter()
            .zip(&scratch.slot_nodes)
            .zip(&scratch.slot_count)
            .map(|((&reserve, &nodes), &count)| {
                if count < min_colony {
                    return 0.0;
                }
                let border = nodes.max(1) as f32 * PHYTOPLANKTON_SPACING;
                let linear = MEMBRANE_SCALE * reserve / border;
                (knee * (1.0 + linear / knee).dln()).min(ceiling)
            })
            .collect();
        scratch.slot_thickness = thickness;
        let regen = self.membrane_regen;
        let energy_per_point = PHYTOPLANKTON_SPACING / MEMBRANE_SCALE;
        let block = self.membrane_block.max(0.01);
        // V9.2.0: cada fito só mexe em si mesmo: paralelo, mesmo resultado.
        let thickness = &scratch.slot_thickness;
        for_each_mut(&mut self.food, 2_048, 1_024, |particle| {
            let target = thickness.get(particle.slot as usize).copied().unwrap_or(0.0);
            particle.colony_membrane = target;
            if particle.breached && (particle.membrane >= block || target < block || !particle.node) {
                particle.breached = false;
            }
            if !particle.node || particle.membrane > target {
                particle.membrane = target;
                particle.burning = false;
                return;
            }
            if particle.burning {
                particle.burning = false;
                return;
            }
            let affordable = (particle.membrane_share.max(0.0) / energy_per_point).max(0.0);
            let add = regen.min(target - particle.membrane).min(affordable);
            particle.membrane += add;
            particle.membrane_share -= add * energy_per_point;
        });
        self.phyto_scratch = scratch;
    }

    /// V6.1.0: centro de cada colônia pelo rótulo (soma das posições do
    /// início do tick, já feita para o PF). Lista ordenada por rótulo.
    fn colony_centers(&self) -> Vec<(u32, Vec2)> {
        let sums = &self.phyto_scratch.sums;
        let mut label = vec![u32::MAX; sums.len()];
        for particle in &self.food {
            if let Some(entry) = label.get_mut(particle.slot as usize) {
                *entry = particle.colony;
            }
        }
        let mut centers: Vec<(u32, Vec2)> = label
            .iter()
            .zip(sums)
            .filter(|(label, (_, count))| **label != u32::MAX && *count > 0.0)
            .map(|(label, (sum, count))| (*label, *sum / *count))
            .collect();
        centers.sort_unstable_by_key(|(label, _)| *label);
        centers.dedup_by_key(|(label, _)| *label);
        centers
    }

    /// V6.1.0: etapa 6b. Biomassa presa cuja colônia acabou fica solta;
    /// cada partícula anda (gravidade + corrente + puxão da colônia) e quem
    /// encosta se funde.
    fn move_biomass(&mut self, flow: &FlowField) {
        if self.biomass.is_empty() {
            return;
        }
        // V6.1.1: a parte lenta (gravidade, puxão e soltura da colônia)
        // roda a cada BIOMASS_SLOW_EVERY ticks, com o acumulado desses ticks.
        let slow_tick = self.tick % biomass::BIOMASS_SLOW_EVERY == 0;
        // V9.4.0: a reserva da colônia anda com ela a cada tick (precisa do
        // centro sempre que houver biomassa presa).
        let centers = if self.biomass.iter().any(|item| item.colony != 0) {
            self.colony_centers()
        } else {
            Vec::new()
        };
        let center_of = |colony: u32| -> Option<Vec2> {
            centers
                .binary_search_by_key(&colony, |(label, _)| *label)
                .ok()
                .map(|index| centers[index].1)
        };
        if slow_tick {
            // V9.0.0: colônia que perdeu a membrana solta a biomassa.
            let mut membraned: Vec<u32> = if centers.is_empty() {
                Vec::new()
            } else {
                self.food
                    .iter()
                    .filter(|particle| particle.in_membrane_colony())
                    .map(|particle| particle.colony)
                    .collect()
            };
            membraned.sort_unstable();
            membraned.dedup();
            for item in &mut self.biomass {
                if item.colony != 0
                    && (center_of(item.colony).is_none() || membraned.binary_search(&item.colony).is_err())
                {
                    item.colony = 0;
                }
            }
        }
        // V9.4.0: biomassa solta degrada; a presa (colônia com membrana) não.
        let decay = self.biomass_settings.decay;
        if decay > 0.0 {
            let mut lost = 0.0f64;
            for item in &mut self.biomass {
                if item.colony == 0 {
                    let part = item.energy * decay;
                    item.energy -= part;
                    lost += part as f64;
                }
            }
            self.biomass_ledger.decayed += lost;
        }
        let mut grid = std::mem::take(&mut self.biomass_grid);
        if slow_tick {
            // V9.4.0: a reserva das colônias também atrai a biomassa solta
            // (quanto maior a reserva, mais puxa).
            grid.build(&self.biomass);
        }
        let map = &self.map;
        let steps = biomass::displacements(
            &self.biomass,
            &grid,
            &self.biomass_settings,
            |position| flow.sample_with_map(position, Some(map)),
            center_of,
            if slow_tick { biomass::BIOMASS_SLOW_EVERY as f32 } else { 0.0 },
        );
        let clearance = self.pheromones.wall_clearance();
        for (item, step) in self.biomass.iter_mut().zip(steps) {
            let previous = item.position;
            let radius = item.radius().clamp(FOOD_RADIUS, 4.0 * FOOD_RADIUS);
            item.position += step;
            item.position.x = clamp_coordinate_to_world(item.position.x, radius, map.arena.x);
            item.position.y = clamp_coordinate_to_world(item.position.y, radius, map.arena.y);
            item.position = map.constrain_to_walls_fast(item.position, previous, radius, clearance);
        }
        // V9.4.0: a reserva fica no centro da colônia e anda com ela (não
        // com a corrente).
        if !centers.is_empty() {
            for item in &mut self.biomass {
                if item.colony != 0 {
                    if let Some(center) = center_of(item.colony) {
                        // V9.5.0: a reserva não atravessa parede nem borda.
                        item.position = self.map.resolve_wall_overlap(center, item.radius());
                    }
                }
            }
        }
        self.absorb_biomass_touching_membranes();
        biomass::merge_touching(&mut self.biomass, &mut grid);
        // V9.5.0: bolota que cresceu ao se juntar não fica em cima da parede.
        let clearance = self.pheromones.wall_clearance();
        for item in &mut self.biomass {
            let radius = item.radius();
            if clearance.lower_bound(item.position) <= radius
                || item.position.x < radius
                || item.position.y < radius
                || item.position.x > self.map.arena.x - radius
                || item.position.y > self.map.arena.y - radius
            {
                item.position = self.map.resolve_wall_overlap(item.position, radius);
            }
        }
        self.biomass_grid = grid;
    }

    /// V9.4.0: biomassa solta que encosta na membrana de uma colônia (lado
    /// de fora do trecho) é sugada por inteiro para a reserva dela.
    fn absorb_biomass_touching_membranes(&mut self) {
        if !self.biomass.iter().any(|item| item.colony == 0)
            || !self.food.iter().any(|particle| particle.node && particle.in_membrane_colony())
        {
            return;
        }
        let max_membrane = self
            .food
            .iter()
            .filter(|particle| particle.node)
            .map(|particle| particle.membrane)
            .fold(0.0f32, f32::max);
        let mut spots = std::mem::take(&mut self.phyto_scratch.absorb_spots);
        spots.build(self.food.iter().map(|particle| particle.position), PHYTOPLANKTON_SPACING * 2.0);
        let food = &self.food;
        for item in &mut self.biomass {
            if item.colony != 0 {
                continue;
            }
            let radius = item.radius();
            let mut caught = 0u32;
            spots.for_each_within(item.position, radius + membrane_outer(max_membrane), |j| {
                if caught != 0 {
                    return;
                }
                let particle = &food[j];
                if !particle.node || !particle.in_membrane_colony() {
                    return;
                }
                if particle.position.distance(item.position) <= radius + membrane_outer(particle.membrane) {
                    caught = particle.colony;
                }
            });
            if caught != 0 {
                item.colony = caught;
            }
        }
        self.phyto_scratch.absorb_spots = spots;
    }

    /// V6.1.0: cada célula (em ordem) morde a biomassa mais próxima que
    /// encosta nela: `mordida × 50 × área relativa`, até o teto de energia.
    fn feed_on_biomass(&mut self, reproduction_limit: f32) {
        if self.biomass.is_empty() || self.organisms.is_empty() {
            return;
        }
        let bite_per_area = self.biomass_settings.bite * 50.0;
        if bite_per_area <= 0.0 {
            return;
        }
        let mut grid = std::mem::take(&mut self.biomass_grid);
        grid.build(&self.biomass);
        // Pequenas pela grade (até 30 de raio); as poucas bolotas grandes
        // são testadas uma a uma.
        const SMALL: f32 = 30.0;
        let large = BiomassGrid::larger_than(&self.biomass, SMALL);
        let mut eaten_total = 0.0f64;
        for organism in &mut self.organisms {
            // V14.0.0: biomassa também é resto de fito, então o canibal não
            // come. Com ela, ele vivia sem caçar mesmo depois da última presa.
            if organism.species() == Species::Cannibal {
                continue;
            }
            let radius = organism.physical_radius();
            let mut best: Option<(f32, usize)> = None;
            let biomass = &self.biomass;
            let mut consider = |j: usize| {
                let item = biomass[j];
                if item.energy <= 0.0 {
                    return;
                }
                let distance = organism.position.distance(item.position);
                if distance > radius + item.radius() {
                    return;
                }
                match best {
                    Some((known, index)) if known < distance || (known == distance && index < j) => {}
                    _ => best = Some((distance, j)),
                }
            };
            grid.for_each_within(organism.position, radius + SMALL, |j| {
                if biomass[j].radius() <= SMALL {
                    consider(j);
                }
            });
            for &j in &large {
                consider(j);
            }
            let Some((_, j)) = best else { continue };
            let ratio = radius / CELL_RADIUS;
            let room = (reproduction_limit - organism.energy).max(0.0);
            let take = (bite_per_area * ratio * ratio).min(self.biomass[j].energy).min(room);
            if take <= 0.0 {
                continue;
            }
            let before = organism.energy;
            organism.energy += take;
            let gained = organism.energy as f64 - before as f64;
            self.biomass[j].energy -= take;
            self.ledger.biomass += gained;
            self.species_stats[organism.species() as usize].biomass_energy += gained;
            eaten_total += take as f64;
        }
        self.biomass_ledger.eaten += eaten_total;
        let mut dust = 0.0f64;
        self.biomass.retain(|item| {
            if item.energy < BIOMASS_DUST {
                dust += item.energy.max(0.0) as f64;
                false
            } else {
                true
            }
        });
        self.biomass_ledger.dust += dust;
        self.biomass_grid = grid;
    }

    /// V6.0.4: célula × membrana, depois de as células se moverem.
    ///
    /// - **Barreira e empuxo × coesão:** cada nó com membrana encostado na
    ///   célula é empurrado para fora dela conforme cede (borda elástica) e
    ///   devolve o empurrão conforme é rígido (coesão alta).
    /// - **Adesão:** a membrana gruda de leve no que toca e escorrega para
    ///   trás da célula; com a tensão, borda elástica pode envolvê-la.
    /// - **Motor Queimar:** pontos por tick = intensidade × ativação × (r/R),
    ///   divididos entre os trechos encostados; energia = pontos × custo ×
    ///   (r/R)^−0,5 (a célula grande paga menos por ponto).
    /// - **Sensor:** fração do perímetro encostada em membrana (24 setores).
    fn apply_membrane_contacts(&mut self) {
        if self.food.is_empty() || self.organisms.is_empty() {
            return;
        }
        let mut scratch = std::mem::take(&mut self.phyto_scratch);
        let max_membrane = self.food.iter().filter(|particle| particle.node).map(|particle| particle.membrane).fold(0.0f32, f32::max);
        scratch.spots.build(
            self.food.iter().map(|particle| particle.position),
            (PHYTOPLANKTON_SPACING * 2.0).max(membrane_outer(max_membrane) * 0.75),
        );
        let adhesion = self.membrane_adhesion;
        let intensity = self.burn_intensity;
        let cost_per_point = self.burn_cost;
        let block = self.membrane_block;
        let mut targets: Vec<usize> = Vec::new();
        for cell_index in 0..self.organisms.len() {
            let organism = &self.organisms[cell_index];
            let center = organism.position;
            let radius = organism.physical_radius();
            // V9.4.0: a célula bate no lado de FORA da membrana. A barreira
            // é medida por trecho (cresce com a grossura); a busca cobre a
            // membrana mais grossa possível.
            let search = radius + membrane_outer(max_membrane) + MEMBRANE_REACH;
            let heading = organism.motors.swim_velocity(1.0);
            let mut bins = 0u32;
            let mut reaction = Vec2::ZERO;
            let mut overlaps = 0u32;
            targets.clear();
            let food = &mut self.food;
            scratch.spots.for_each_within(center, search, |j| {
                let particle = &mut food[j];
                if !particle.shielded(block) {
                    return;
                }
                let barrier = radius + membrane_outer(particle.membrane);
                let delta = particle.position - center;
                let distance = delta.length().max(0.01);
                if distance >= barrier + MEMBRANE_REACH {
                    return;
                }
                let direction = delta / distance;
                let sector = (((direction.y.datan2(direction.x) / std::f32::consts::TAU) + 1.0).fract() * 24.0) as u32 % 24;
                let soft = 1.1 - particle.rigidity();
                if distance < barrier {
                    bins |= 1 << sector;
                    targets.push(j);
                    let overlap = barrier - distance;
                    // V9.0.0: membrana de pé é parede firme para a célula,
                    // mesmo numa borda pouco coesa; só o Queimar abre.
                    let stiffness = particle.rigidity().max(MEMBRANE_WALL_FLOOR);
                    particle.push += direction * overlap * 0.5 * soft;
                    reaction -= direction * overlap * stiffness;
                    overlaps += 1;
                }
                if adhesion > 0.0 {
                    // Gruda (puxa para a superfície) e escorrega para trás.
                    if distance >= barrier {
                        particle.push -= direction * adhesion * 4.0 * soft;
                    }
                    let tangent = vec2(-direction.y, direction.x);
                    let side = if tangent.dot(heading) >= 0.0 { 1.0 } else { -1.0 };
                    particle.push -= tangent * side * adhesion * 3.0 * soft;
                }
            });
            let organism = &mut self.organisms[cell_index];
            organism.sensors.membrane_contact = bins.count_ones() as f32 / 24.0;
            if overlaps > 0 {
                let correction = reaction * (1.5 / overlaps.max(1) as f32);
                let previous = organism.position;
                let mut position = previous + correction;
                position.x = clamp_coordinate_to_world(position.x, radius, self.map.arena.x);
                position.y = clamp_coordinate_to_world(position.y, radius, self.map.arena.y);
                organism.position =
                    self.map.constrain_to_walls_fast(position, previous, radius + CELL_WALL_GAP, self.pheromones.wall_clearance());
                organism.external_force += correction;
            }
            let activation = organism.motors.burn;
            if activation > 0.0 && !targets.is_empty() {
                self.behavior.effective[BEHAVIOR_BURN] += activation as f64;
                organism.burn_had_target = true;
                let size = radius / CELL_RADIUS;
                // V7.1.0: paga sempre (com fadiga); só queima a partir do limiar.
                let cost = burn_energy(intensity, cost_per_point, activation, size)
                    * fatigue_multiplier(self.decision_costs.fatigue_gain, organism.burn_fatigue);
                organism.energy -= cost;
                self.ledger.burn += cost as f64;
                if activation < self.decision_costs.action_threshold {
                    continue;
                }
                let points = intensity * activation * size;
                let share = points / targets.len() as f32;
                for &j in &targets {
                    let particle = &mut self.food[j];
                    particle.membrane = (particle.membrane - share).max(0.0);
                    particle.burning = true;
                    if particle.membrane < block {
                        // V9.5.2: conta o rompimento (trecho que acabou de abrir).
                        if !particle.breached {
                            let colony = particle.colony;
                            self.membrane_breaches_total += 1;
                            *self.colony_breaches.entry(colony).or_insert(0) += 1;
                        }
                        self.food[j].breached = true;
                    }
                }
            }
        }
        self.phyto_scratch = scratch;
    }

    /// V6.0.3: grossura média (pesada por fito) e maior grossura das colônias.
    pub fn membrane_stats(&self) -> (f32, f32) {
        let thickness = &self.phyto_scratch.slot_thickness;
        if self.food.is_empty() || thickness.is_empty() {
            return (0.0, 0.0);
        }
        let mut sum = 0.0;
        let mut largest = 0.0f32;
        for particle in &self.food {
            let value = thickness.get(particle.slot as usize).copied().unwrap_or(0.0);
            sum += value;
            largest = largest.max(value);
        }
        (sum / self.food.len() as f32, largest)
    }


    /// Número de colônias, tamanho da maior e tamanho médio (V6.0.2).
    pub fn phytoplankton_colony_stats(&self) -> (usize, usize, f32) {
        let mut sizes: GridMap<u32, usize> = GridMap::default();
        for particle in &self.food {
            *sizes.entry(particle.colony).or_default() += 1;
        }
        let largest = sizes.values().copied().max().unwrap_or(0);
        let mean = if sizes.is_empty() { 0.0 } else { self.food.len() as f32 / sizes.len() as f32 };
        (sizes.len(), largest, mean)
    }

    fn reproduce_sunlit_phytoplankton(&mut self) {
        self.ensure_phytoplankton_ids();
        // No tick a tabela já está pronta; chamada avulsa (testes) a prepara.
        let lifetime = self.light_table.key.map_or(0, |key| key.2);
        self.light_table.ensure(
            &self.map,
            &self.sun,
            lifetime,
            self.phytoplankton_reproduction_rate,
        );
        let map = &self.map;
        let clearance = self.pheromones.wall_clearance();
        let random_state = &mut self.random_state;
        let light_table = &self.light_table;
        // V6.0.5: contagem por casa numa grade plana (antes, tabela de
        // espalhamento refeita a cada tick). Casas fora do mundo, que não
        // deveriam existir, caem numa tabela à parte: a regra é a mesma.
        let mut density = std::mem::take(&mut self.phyto_scratch.density);
        density.clear();
        density.resize(PHYTO_DENSITY_COLS * PHYTO_DENSITY_ROWS, 0);
        let mut density_outside: GridMap<(i32, i32), usize> = GridMap::default();
        for particle in &self.food {
            let cell = phytoplankton_density_cell(particle.position);
            match phyto_density_slot(cell) {
                Some(slot) => density[slot] = density[slot].saturating_add(1),
                None => *density_outside.entry(cell).or_default() += 1,
            }
        }

        let initial_count = self.food.len();
        let mut births = Vec::new();
        let stock_limit = self.phytoplankton_stock_limit.max(1.0);
        // V6.0.2: posições ocupadas, para o filho só nascer num lugar livre.
        // V6.0.5: a grade só é montada quando o primeiro fito tenta se
        // dividir (as posições não mudam dentro deste laço).
        let mut spots = std::mem::take(&mut self.phyto_scratch.birth_spots);
        let mut spots_ready = false;
        let next_id = &mut self.next_phyto_id;
        let bit_flip = self.phytoplankton_bit_flip;
        let membrane_decay = self.membrane_decay;
        let red_chance = self.biomass_settings.red_chance;
        let metabolism = self.phytoplankton_metabolism;
        // V9.2.0: a parte sem sorteio (desgaste e ganho pela luz) roda em
        // paralelo, fito a fito, com as mesmas contas. Só quem encheu segue
        // para a parte sequencial (sorteios e filhos), na mesma ordem de
        // antes: o resultado é idêntico.
        let filled: Vec<Option<(f32, bool)>> =
            map_mut(&mut self.food[..initial_count], 2_048, 1_024, |parent| {
                // V6.0.1: a tabela guarda `geração × luz` (negativo onde a luz
                // não deixa). O fito guarda a parte do Estoque; ao chegar no
                // limite, tenta se dividir.
                let generation = light_table.chance(map, parent.position);
                // V6.0.2: a coesão acumulada se desgasta devagar.
                parent.cohesion -= parent.cohesion * PHYTOPLANKTON_COHESION_DECAY;
                // V6.0.3: a parte deste fito na reserva da membrana se desgasta
                // (sustentação) e recebe o canal Membrana.
                parent.membrane_share -= parent.membrane_share * membrane_decay;
                // V9.4.0: metabolismo (todo fito, vermelho também).
                parent.stock -= metabolism;
                // V9.0.0: o vermelho não faz fotossíntese nem se divide.
                if parent.red || generation <= 0.0 {
                    return None;
                }
                let [stock_share, membrane_channel, cohesion_share] = parent.channel_fractions();
                parent.cohesion += cohesion_share * generation;
                parent.membrane_share += membrane_channel * generation;
                let gain = stock_share * generation;
                let was_full = parent.stock >= stock_limit;
                parent.stock += gain;
                if parent.stock < stock_limit {
                    return None;
                }
                parent.stock = stock_limit;
                Some((gain, was_full))
            });
        for (index, outcome) in filled.into_iter().enumerate() {
            let Some((gain, was_full)) = outcome else { continue };
            let parent_position = self.food[index].position;
            let parent = &mut self.food[index];
            // Cheio e sem espaço da última vez: tenta de novo no ritmo em que
            // encheria (chance `ganho / limite` por tick), e não a cada tick.
            // Assim a ocupação do espaço segue o ritmo de antes.
            if was_full && next_random_unit_from(random_state) >= gain / stock_limit {
                continue;
            }
            let parent_genome = parent.genome;
            // V6.0.2: o filho nasce encostado (a um espaçamento) e ligado à mãe.
            let angle = next_random_unit_from(random_state) * std::f32::consts::TAU;
            let distance = PHYTOPLANKTON_SPACING;
            // V9.4.0 (colônia-geleia): pai no miolo, sem vaga em volta (6
            // ligações): o nascimento vai para a borda, andando pelas ligações
            // para fora do centro da colônia. O filho nasce ali, ligado ao fito
            // da borda. A colônia continua crescendo de onde enche.
            let mut anchor = index;
            let mut birth_origin = parent_position;
            let mut direction = vec2(angle.dcos(), angle.dsin());
            if !self.food[index].node && self.food[index].link_count as usize >= PHYTOPLANKTON_MAX_LINKS {
                let slot = self.food[index].slot as usize;
                if let Some(&(sum, count)) = self.phyto_scratch.sums.get(slot) {
                    if count > 0.0 {
                        let center = sum / count;
                        for _ in 0..16 {
                            if self.food[anchor].node {
                                break;
                            }
                            let mut best: Option<(f32, usize)> = None;
                            for &link in self.food[anchor].linked_ids() {
                                if let Ok(j) = self.food.binary_search_by_key(&link, |particle| particle.id) {
                                    let reach = self.food[j].position.distance_squared(center);
                                    if best.map_or(true, |(known, _)| reach > known) {
                                        best = Some((reach, j));
                                    }
                                }
                            }
                            match best {
                                Some((_, j)) => anchor = j,
                                None => break,
                            }
                        }
                        if self.food[anchor].node {
                            birth_origin = self.food[anchor].position;
                            let outward = (birth_origin - center).normalize_or_zero();
                            // Leque de ±60° para fora, sorteado pelo mesmo ângulo.
                            let turn = (angle / std::f32::consts::TAU - 0.5) * std::f32::consts::FRAC_PI_3 * 2.0;
                            let (sin, cos) = turn.dsin_cos();
                            direction = vec2(outward.x * cos - outward.y * sin, outward.x * sin + outward.y * cos);
                        } else {
                            anchor = index;
                        }
                    }
                }
            }
            let parent_position = birth_origin;
            let mut position = parent_position + direction * distance;
            position.x = position.x.clamp(FOOD_RADIUS, map.arena.x - FOOD_RADIUS);
            position.y = position.y.clamp(FOOD_RADIUS, map.arena.y - FOOD_RADIUS);
            position =
                map.constrain_to_walls_fast(position, parent_position, FOOD_RADIUS, clearance);
            let cell = phytoplankton_density_cell(position);
            let mut crowded = births
                .iter()
                .any(|born: &Phytoplankton| born.position.distance(position) < PHYTOPLANKTON_SPACING * 0.8);
            if !crowded {
                let food = &self.food;
                if !spots_ready {
                    spots.build(food.iter().map(|particle| particle.position), PHYTOPLANKTON_SPACING);
                    spots_ready = true;
                }
                spots.for_each_near(position, |other| {
                    if food[other].position.distance(position) < PHYTOPLANKTON_SPACING * 0.8 {
                        crowded = true;
                    }
                });
            }
            if crowded
                || light_table.chance(map, position) < 0.0
                || match phyto_density_slot(cell) {
                    Some(slot) => density[slot] as usize,
                    None => density_outside.get(&cell).copied().unwrap_or_default(),
                } >= MAX_PHYTOPLANKTON_PER_DENSITY_CELL
            {
                continue;
            }
            match phyto_density_slot(cell) {
                Some(slot) => density[slot] = density[slot].saturating_add(1),
                None => *density_outside.entry(cell).or_default() += 1,
            }
            let half = self.food[index].stock * 0.5;
            self.food[index].stock = half;
            let child_id = *next_id;
            *next_id += 1;
            let parent = &mut self.food[anchor];
            let linked = parent.add_link(child_id);
            let mut child = Phytoplankton {
                position,
                age_ticks: 0,
                stock: half,
                genome: mutate_phytoplankton_genome(parent_genome, bit_flip, random_state),
                id: child_id,
                colony: parent.colony,
                slot: parent.slot,
                membrane: parent.membrane,
                ..Phytoplankton::new(position, 0)
            };
            if linked {
                child.add_link(parent.id);
            }
            // V9.0.0: nascendo numa colônia com membrana, chance de vir
            // vermelho (Doomsday Protocol).
            if red_chance > 0.0
                && parent.in_membrane_colony()
                && next_random_unit_from(random_state) < red_chance
            {
                child.red = true;
            }
            births.push(child);
        }
        self.food.extend(births);
        self.phyto_scratch.birth_spots = spots;
        self.phyto_scratch.density = density;
    }

    /// Cria um mundo cujos fundadores carregam exatamente os genomas dados,
    /// sem nenhuma amarração extra. Usado pela interface nova para iniciar uma
    /// run a partir de indivíduos salvos no banco. As regras do mundo são as
    /// mesmas; só a origem do genoma fundador muda.
    pub fn new_with_founder_genomes(
        seed: u64,
        initial_cells: usize,
        map: MapDefinition,
        founders: &[Genome],
    ) -> Self {
        let mut world = Self::new_with_initial_population(
            seed,
            0,
            map,
            InitialNeuralConfiguration::Classic,
            &[],
        );
        if founders.is_empty() {
            return world;
        }
        for index in 0..initial_cells {
            let genome = founders[index % founders.len()].clone();
            world.spawn_organism(InitialNeuralConfiguration::Classic, Some(genome));
        }
        world
    }

    /// Insere uma célula com um genoma exato, com as mesmas validações de
    /// [`Self::insert_organism_at`].
    /// V11.0.1: insere um fitoplâncton (colônia própria) no ponto clicado.
    /// Recusa parede e borda. Usa o gerador da run, como o nascimento espontâneo.
    pub fn insert_phytoplankton_at(&mut self, position: Vec2) -> bool {
        self.insert_phytoplankton_with_genome_at(position, None)
    }

    /// V13.3.0: insere um fito com genoma escolhido (`None` = sorteado).
    pub fn insert_phytoplankton_with_genome_at(&mut self, position: Vec2, chosen: Option<u32>) -> bool {
        let inside_bounds = (FOOD_RADIUS..=self.map.arena.x - FOOD_RADIUS).contains(&position.x)
            && (FOOD_RADIUS..=self.map.arena.y - FOOD_RADIUS).contains(&position.y);
        if !inside_bounds || self.map.has_wall_within_distance(position, FOOD_RADIUS) {
            return false;
        }
        let random_state = &mut self.random_state;
        let random_genome = random_phytoplankton_genome(random_state);
        let genome = chosen.unwrap_or(random_genome);
        let stock = next_random_unit_from(random_state) * self.phytoplankton_stock_limit * 0.5;
        let (id, colony) = self.allocate_phytoplankton_ids(true);
        let slot = self.colony_slots;
        self.colony_slots += 1;
        self.food.push(Phytoplankton { position, age_ticks: 0, stock, genome, id, colony, slot, ..Phytoplankton::new(position, 0) });
        true
    }

    /// V13.3.0: id do fito mais perto do ponto (até `reach` unidades).
    pub fn nearest_phytoplankton(&self, position: Vec2, reach: f32) -> Option<u32> {
        let mut best = None;
        let mut best_distance = reach * reach;
        for particle in &self.food {
            let distance = particle.position.distance_squared(position);
            if distance <= best_distance && particle.id != 0 {
                best_distance = distance;
                best = Some(particle.id);
            }
        }
        best
    }

    /// V13.3.0: ficha de um fito (painel Fitoplâncton › Indivíduo).
    pub fn phytoplankton_report(&self, id: u32) -> Option<PhytoReport> {
        let particle = self.food.iter().find(|particle| particle.id == id)?;
        let light = self.sun.light(&self.map, particle.position);
        let generation = self.light_table.chance(&self.map, particle.position);
        let fractions = particle.channel_fractions();
        let own = if particle.red || generation <= 0.0 { 0.0 } else { fractions[0] * generation } - self.phytoplankton_metabolism;
        let size = if particle.colony == 0 { 1 } else { self.food.iter().filter(|other| other.colony == particle.colony).count() as u32 };
        let genes = [0u32, 1, 2, 3].map(|index| ((particle.genome >> (index * 8)) & 0xFF).count_ones() as u8);
        Some(PhytoReport {
            id,
            position: particle.position,
            age_ticks: particle.age_ticks,
            lived: if particle.projected_life > 0.0 && !particle.untracked { Some(self.tick.saturating_sub(particle.born_tick)) } else { None },
            projected_life: particle.projected_life,
            projected_here: self.light_table.projected_life(&self.map, particle),
            stock: particle.stock,
            stock_limit: self.phytoplankton_stock_limit,
            genome: particle.genome,
            genes,
            fractions,
            light,
            own_energy: own,
            colony: particle.colony,
            colony_size: size,
            red: particle.red,
        })
    }

    pub fn insert_organism_with_genome_at(&mut self, position: Vec2, genome: Genome) -> bool {
        let energy = self.founder_energy(&genome);
        let radius = physical_radius_for_energy(energy);
        let inside_bounds = (radius..=self.map.arena.x - radius).contains(&position.x)
            && (radius..=self.map.arena.y - radius).contains(&position.y);
        let overlaps_organism = self.organisms.iter().any(|organism| {
            organism.position.distance(position) < organism.physical_radius() + radius
        });
        if !inside_bounds
            || self.map.has_wall_within_distance(position, radius)
            || overlaps_organism
        {
            return false;
        }
        let longevity_gene =
            LongevityGene::founder(self.next_random_unit(), InitialNeuralConfiguration::Classic);
        let organism = self.make_organism(position, genome, longevity_gene, 1, energy);
        self.ledger.inserted += organism.energy as f64;
        self.organisms.push(organism);
        true
    }

    /// Insere um fundador na posição indicada pela interface. A validação fica
    /// no mundo para que uma ordem de UI nunca consiga atravessar paredes ou
    /// sobrepor um organismo que se moveu entre a prévia e o próximo tick.
    pub fn insert_organism_at(
        &mut self,
        position: Vec2,
        initial_neural_configuration: InitialNeuralConfiguration,
        validated_genomes: &[Genome],
    ) -> bool {
        let radius = physical_radius_for_energy(STARTING_ENERGY);
        let inside_bounds = (radius..=self.map.arena.x - radius).contains(&position.x)
            && (radius..=self.map.arena.y - radius).contains(&position.y);
        let overlaps_organism = self.organisms.iter().any(|organism| {
            organism.position.distance(position) < organism.physical_radius() + radius
        });
        if !inside_bounds
            || self.map.has_wall_within_distance(position, radius)
            || overlaps_organism
        {
            return false;
        }

        let inherited_genome = if matches!(
            initial_neural_configuration,
            InitialNeuralConfiguration::ValidatedV1 | InitialNeuralConfiguration::ValidatedV2
        ) && !validated_genomes.is_empty()
        {
            let index = (self.next_random_unit() * validated_genomes.len() as f32) as usize;
            Some(validated_genomes[index.min(validated_genomes.len() - 1)].clone())
        } else {
            None
        };
        let genome = self.founder_genome(initial_neural_configuration, inherited_genome);
        let longevity_gene =
            LongevityGene::founder(self.next_random_unit(), initial_neural_configuration);
        let organism = self.make_organism(position, genome, longevity_gene, 1, STARTING_ENERGY);
        self.ledger.inserted += organism.energy as f64;
        self.organisms.push(organism);
        true
    }

    fn spawn_organism(
        &mut self,
        initial_neural_configuration: InitialNeuralConfiguration,
        inherited_genome: Option<Genome>,
    ) {
        let energy = inherited_genome.as_ref().map_or(STARTING_ENERGY, |genome| self.founder_energy(genome));
        let radius = physical_radius_for_energy(energy);
        let map = self.map.clone();
        let position = map.random_free_point(|| self.next_random_unit(), radius);
        let genome = self.founder_genome(initial_neural_configuration, inherited_genome);
        let longevity_gene =
            LongevityGene::founder(self.next_random_unit(), initial_neural_configuration);
        let organism = self.make_organism(position, genome, longevity_gene, 1, energy);
        self.ledger.inserted += organism.energy as f64;
        self.organisms.push(organism);
    }

    fn founder_genome(
        &mut self,
        initial_neural_configuration: InitialNeuralConfiguration,
        inherited_genome: Option<Genome>,
    ) -> Genome {
        let genome = inherited_genome.unwrap_or_else(|| match initial_neural_configuration {
            InitialNeuralConfiguration::Classic => Genome::random(&mut self.random_state),
            InitialNeuralConfiguration::MotorMinimum => {
                Genome::random_with_motor_minimum(&mut self.random_state)
            }
            InitialNeuralConfiguration::FoodGradient => Genome::food_gradient_ideal(),
            // Sem uma run válida, manter o modo funcional e explícito: ele
            // cai no clássico, nunca em um genoma incompleto.
            InitialNeuralConfiguration::ValidatedV1 | InitialNeuralConfiguration::ValidatedV2 => {
                Genome::random(&mut self.random_state)
            }
        });
        match initial_neural_configuration {
            InitialNeuralConfiguration::ValidatedV1 => genome.with_validated_v1_motor_group(),
            InitialNeuralConfiguration::ValidatedV2 => genome.with_validated_v2_cooperation(),
            InitialNeuralConfiguration::Classic
            | InitialNeuralConfiguration::MotorMinimum
            | InitialNeuralConfiguration::FoodGradient => genome,
        }
    }

    fn make_organism(
        &mut self,
        position: Vec2,
        genome: Genome,
        longevity_gene: LongevityGene,
        generation: u32,
        energy: f32,
    ) -> Organism {
        // V9.1.0 (A3): o genoma carrega a longevidade do corpo.
        let mut genome = genome;
        genome.set_longevity_allele(longevity_gene.allele());
        let mut brain = Brain::default();
        brain.configure_network(genome.decode_connections(), genome.neural_node_activity());
        brain.set_neuron_params(genome.neuron_params());
        let organism = Organism {
            id: self.next_organism_id,
            position,
            energy,
            age_ticks: 0,
            longevity_gene,
            generation,
            children_produced: 0,
            crowding_violation: false,
            external_force: Vec2::ZERO,
            burn_fatigue: 0.0,
            phagocytosis_fatigue: 0.0,
            parent_id: 0,
            lineage_node: NO_NODE,
            birth_tick: self.tick,
            grandparent_id: 0,
            birth_flips: Vec::new(),
            birth_recorded: false,
            burn_had_target: false,
            phagocytosis_had_target: false,
            motors: MotorOutput::default(),
            sensors: SensorInput::default(),
            brain,
            genome,
        };
        self.next_organism_id += 1;
        organism
    }

    fn next_random_unit(&mut self) -> f32 {
        next_random_unit_from(&mut self.random_state)
    }
}

/// V10.0.2: bits diferentes entre mãe e filha (até 64).
fn genome_flips(mother: &Genome, child: &Genome) -> Vec<u16> {
    let mut flips: Vec<u16> = Vec::new();
    for (index, (left, right)) in mother.bytes().iter().zip(child.bytes().iter()).enumerate() {
        let mut diff = left ^ right;
        while diff != 0 && flips.len() < 64 {
            // Bit 0 do genoma é o mais alto do byte (como em `Genome::bit`).
            let low = diff.trailing_zeros() as usize;
            flips.push((index * 8 + (7 - low)) as u16);
            diff &= diff - 1;
        }
    }
    flips.sort_unstable();
    flips
}

fn grid_cell_with_size(position: Vec2, cell_size: f32) -> (i32, i32) {
    (
        (position.x / cell_size).floor() as i32,
        (position.y / cell_size).floor() as i32,
    )
}

fn pair_key(left: usize, right: usize) -> (usize, usize) {
    if left < right {
        (left, right)
    } else {
        (right, left)
    }
}

fn read_sensors(
    reader: &mut impl Read,
    checkpoint_format: CheckpointFormat,
) -> io::Result<SensorInput> {
    if matches!(
        checkpoint_format,
        CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass | CheckpointFormat::PrePhytoMembrane | CheckpointFormat::PrePhytoColony | CheckpointFormat::PrePhytoEnergy | CheckpointFormat::PreAgeSensor
    ) {
        return Ok(SensorInput {
            vision_left: read_f32(reader)?,
            vision_right: read_f32(reader)?,
            vision_up: read_f32(reader)?,
            vision_down: read_f32(reader)?,
            current_x: read_f32(reader)?,
            current_y: read_f32(reader)?,
            energy: read_f32(reader)?,
            constant: read_f32(reader)?,
            cell_contact: read_f32(reader)?,
            pg_intensity: read_f32(reader)?,
            pg_gradient_x: read_f32(reader)?,
            pg_gradient_y: read_f32(reader)?,
            p1_intensity: read_f32(reader)?,
            p1_gradient_x: read_f32(reader)?,
            p1_gradient_y: read_f32(reader)?,
            p2_intensity: read_f32(reader)?,
            p2_gradient_x: read_f32(reader)?,
            p2_gradient_y: read_f32(reader)?,
            p3_intensity: read_f32(reader)?,
            p3_gradient_x: read_f32(reader)?,
            p3_gradient_y: read_f32(reader)?,
            force_x: read_f32(reader)?,
            force_y: read_f32(reader)?,
            food_pheromone_intensity: read_f32(reader)?,
            food_pheromone_gradient_x: read_f32(reader)?,
            food_pheromone_gradient_y: read_f32(reader)?,
            age: if matches!(checkpoint_format, CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators | CheckpointFormat::PreBurnMotor | CheckpointFormat::PreBiomass | CheckpointFormat::PrePhytoMembrane | CheckpointFormat::PrePhytoColony | CheckpointFormat::PrePhytoEnergy) {
                read_f32(reader)?
            } else {
                0.0
            },
            membrane_contact: if matches!(checkpoint_format, CheckpointFormat::PreFatigue | CheckpointFormat::Current | CheckpointFormat::PreNeuronGenes | CheckpointFormat::PreMutators | CheckpointFormat::PreBiomass) {
                read_f32(reader)?
            } else {
                0.0
            },
            // V13.2.0: a claridade não é gravada; é recalculada no tick.
            ..SensorInput::default()
        });
    }
    if matches!(
        checkpoint_format,
        CheckpointFormat::PreDonation
            | CheckpointFormat::PreWorldExpansion
            | CheckpointFormat::PreLongevity
            | CheckpointFormat::PreEventCounters
            | CheckpointFormat::PreAgeCounters
            | CheckpointFormat::PreFoodSensorRange
            | CheckpointFormat::PreNeuralNodeActivity
            | CheckpointFormat::PreFoodPheromone
    ) {
        return Ok(SensorInput {
            vision_left: read_f32(reader)?,
            vision_right: read_f32(reader)?,
            vision_up: read_f32(reader)?,
            vision_down: read_f32(reader)?,
            current_x: read_f32(reader)?,
            current_y: read_f32(reader)?,
            energy: read_f32(reader)?,
            constant: read_f32(reader)?,
            cell_contact: read_f32(reader)?,
            pg_intensity: read_f32(reader)?,
            pg_gradient_x: read_f32(reader)?,
            pg_gradient_y: read_f32(reader)?,
            p1_intensity: read_f32(reader)?,
            p1_gradient_x: read_f32(reader)?,
            p1_gradient_y: read_f32(reader)?,
            p2_intensity: read_f32(reader)?,
            p2_gradient_x: read_f32(reader)?,
            p2_gradient_y: read_f32(reader)?,
            p3_intensity: read_f32(reader)?,
            p3_gradient_x: read_f32(reader)?,
            p3_gradient_y: read_f32(reader)?,
            force_x: read_f32(reader)?,
            force_y: read_f32(reader)?,
            food_pheromone_intensity: 0.0,
            food_pheromone_gradient_x: 0.0,
            food_pheromone_gradient_y: 0.0,
            age: 0.0,
            membrane_contact: 0.0,
            ..SensorInput::default()
        });
    }
    if checkpoint_format == CheckpointFormat::V2 {
        // A V2 tinha uma ordem de leitura histórica invertida para Ct/Sm.
        // Mantemos o consumo binário compatível; o retrato é recalculado no
        // primeiro tick restaurado e substitui esses valores transitórios.
        let cell_contact = read_f32(reader)?;
        let contact_similarity = read_f32(reader)?;
        return Ok(SensorInput {
            vision_left: read_f32(reader)?,
            vision_right: read_f32(reader)?,
            vision_up: read_f32(reader)?,
            vision_down: read_f32(reader)?,
            current_x: read_f32(reader)?,
            current_y: read_f32(reader)?,
            energy: read_f32(reader)?,
            constant: read_f32(reader)?,
            cell_contact,
            pg_intensity: contact_similarity,
            force_x: 0.0,
            force_y: 0.0,
            ..SensorInput::default()
        });
    }

    let mut sensors = SensorInput {
        vision_left: read_f32(reader)?,
        vision_right: read_f32(reader)?,
        vision_up: read_f32(reader)?,
        vision_down: read_f32(reader)?,
        current_x: read_f32(reader)?,
        current_y: read_f32(reader)?,
        energy: read_f32(reader)?,
        constant: read_f32(reader)?,
        ..SensorInput::default()
    };
    if checkpoint_format != CheckpointFormat::V1 {
        sensors.cell_contact = read_f32(reader)?;
        sensors.pg_intensity = read_f32(reader)?;
    }
    if matches!(
        checkpoint_format,
        CheckpointFormat::V3
            | CheckpointFormat::PrePheromone
            | CheckpointFormat::PreDonation
            | CheckpointFormat::PreWorldExpansion
            | CheckpointFormat::PreLongevity
            | CheckpointFormat::PreEventCounters
            | CheckpointFormat::PreAgeCounters
            | CheckpointFormat::PreFoodSensorRange
            | CheckpointFormat::PreNeuralNodeActivity
            | CheckpointFormat::PreFoodPheromone
    ) {
        sensors.force_x = read_f32(reader)?;
        sensors.force_y = read_f32(reader)?;
    }
    Ok(sensors)
}

fn two_mut<T>(items: &mut [T], first: usize, second: usize) -> (&mut T, &mut T) {
    debug_assert!(first < second);
    let (left, right) = items.split_at_mut(second);
    (&mut left[first], &mut right[0])
}

fn resolve_pair_separation(
    left: &mut Organism,
    right: &mut Organism,
    exclusion_distance: f32,
    force: f32,
) -> (Vec2, Vec2) {
    let offset = right.position - left.position;
    let distance = offset.length();
    if distance >= exclusion_distance {
        return (Vec2::ZERO, Vec2::ZERO);
    }
    let direction = if distance > 0.001 {
        offset / distance
    } else {
        spread_direction(left.id ^ right.id)
    };
    let desired_correction = (exclusion_distance - distance) * force;
    let left_capacity = travel_capacity(left.position, -direction, left.physical_radius());
    let right_capacity = travel_capacity(right.position, direction, right.physical_radius());
    let mut left_move = (desired_correction * 0.5).min(left_capacity);
    let mut right_move = (desired_correction * 0.5).min(right_capacity);
    let mut remaining = desired_correction - left_move - right_move;
    let left_extra = (left_capacity - left_move).max(0.0).min(remaining);
    left_move += left_extra;
    remaining -= left_extra;
    right_move += (right_capacity - right_move).max(0.0).min(remaining);
    let left_force = -direction * left_move;
    let right_force = direction * right_move;
    left.position += left_force;
    right.position += right_force;
    (left_force, right_force)
}

fn travel_capacity(position: Vec2, direction: Vec2, radius: f32) -> f32 {
    let mut capacity = f32::INFINITY;
    if direction.x > 0.000_1 {
        capacity = capacity.min((WORLD_WIDTH - radius - position.x) / direction.x);
    } else if direction.x < -0.000_1 {
        capacity = capacity.min((radius - position.x) / direction.x);
    }
    if direction.y > 0.000_1 {
        capacity = capacity.min((WORLD_HEIGHT - radius - position.y) / direction.y);
    } else if direction.y < -0.000_1 {
        capacity = capacity.min((radius - position.y) / direction.y);
    }
    capacity.max(0.0)
}

/// V8.1.0: peso da célula pela energia guardada.
/// peso = 1 + energia ÷ referência; velocidade máx. = 8 ÷ peso^a;
/// custo do nado = 0,20 × peso^b (por ativação).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementWeight {
    pub reference_energy: f32,
    pub speed_exponent: f32,
    pub cost_exponent: f32,
}

impl MovementWeight {
    pub fn weight(&self, energy: f32) -> f32 {
        1.0 + energy.max(0.0) / self.reference_energy.max(1.0)
    }
    pub fn speed_factor(&self, energy: f32) -> f32 {
        self.weight(energy).dpowf(-self.speed_exponent)
    }
    pub fn cost_factor(&self, energy: f32) -> f32 {
        self.weight(energy).dpowf(self.cost_exponent)
    }
}

fn physical_radius_for_energy(energy: f32) -> f32 {
    // A área relativa vai de 1 em energia zero a 4 em 2.000 de energia. Não há
    // clamp: energia adicional continua virando área, mas o raio cresce pela
    // raiz quadrada da área.
    let area_ratio = 1.0 + 3.0 * energy.max(0.0) / SIZE_GROWTH_ENERGY;
    CELL_RADIUS * area_ratio.sqrt()
}

/// Mantém o alcance anatômico até o ponto-base e, depois, troca o crescimento
/// ilimitado por retornos decrescentes. A curva nunca atinge exatamente 600,
/// mas se aproxima dele de forma contínua.
fn soften_food_sensor_range(raw_range: f32) -> f32 {
    let raw_range = raw_range.max(0.0);
    if raw_range <= FOOD_SENSOR_RANGE_KNEE {
        raw_range
    } else {
        FOOD_SENSOR_RANGE_KNEE
            + FOOD_SENSOR_RANGE_SOFTNESS
                * (1.0 - (-(raw_range - FOOD_SENSOR_RANGE_KNEE) / FOOD_SENSOR_RANGE_SOFTNESS).dexp())
    }
}

fn clamp_coordinate_to_world(position: f32, radius: f32, dimension: f32) -> f32 {
    if radius * 2.0 >= dimension {
        dimension * 0.5
    } else {
        position.clamp(radius, dimension - radius)
    }
}

fn spread_direction(id: u64) -> Vec2 {
    let mixed = id.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(19);
    let angle = (mixed as f64 / u64::MAX as f64 * std::f64::consts::TAU) as f32;
    vec2(angle.dcos(), angle.dsin())
}

fn sensor_grid_cell(position: Vec2) -> (i32, i32) {
    (
        (position.x / MAX_EFFECTIVE_FOOD_SENSOR_RANGE).floor() as i32,
        (position.y / MAX_EFFECTIVE_FOOD_SENSOR_RANGE).floor() as i32,
    )
}

/// Tabela de luz por casa da malha (V5.1.3). Guarda o resultado das mesmas
/// contas de `phytoplankton_expired` e da multiplicação, então trocar a
/// conta pela leitura da tabela não muda nada na simulação.
#[derive(Clone, Default)]
struct LightTable {
    key: Option<(u64, SunSettingsKey, u32, u32)>,
    /// Vida máxima em ticks em cada casa.
    lifetime: Vec<u32>,
    /// `taxa × luz` em cada casa; negativo onde a luz não deixa multiplicar.
    chance: Vec<f32>,
    /// Valores para posições fora do mundo (só a luz basal).
    outside_lifetime: u32,
    outside_chance: f32,
    /// Menor vida da tabela: quem é mais novo que isso não pode morrer.
    min_lifetime: u32,
    /// V9.4.0: quanto o relógio anda por tick em cada casa (1 no escuro,
    /// 1/1,5 no sol pleno) e fora do mundo.
    aging: Vec<f32>,
    outside_aging: f32,
}

/// Configuração do sol em bits, para comparar sem ambiguidade de float.
type SunSettingsKey = (u32, u32, u32);

fn sun_key(sun: &SunSettings) -> SunSettingsKey {
    (sun.basal.to_bits(), sun.intensity.to_bits(), sun.threshold.to_bits())
}

fn lifetime_for_light(sunlight: f32, lifetime_ticks: u32) -> u32 {
    let lifespan_multiplier = 1.0 + (SUNLIT_PHYTOPLANKTON_LIFESPAN_MULTIPLIER - 1.0) * sunlight;
    (lifetime_ticks as f32 * lifespan_multiplier).ceil() as u32
}

fn chance_for_light(sun: &SunSettings, sunlight: f32, rate: f32) -> f32 {
    if sun.allows_reproduction(sunlight) {
        rate * sunlight
    } else {
        -1.0
    }
}

impl LightTable {
    fn ensure(&mut self, map: &MapDefinition, sun: &SunSettings, lifetime_ticks: u32, rate: f32) {
        let key = (map.sun_revision(), sun_key(sun), lifetime_ticks, rate.to_bits());
        if self.key == Some(key) {
            return;
        }
        let cells = map.cell_count();
        self.lifetime.clear();
        self.chance.clear();
        self.aging.clear();
        self.lifetime.reserve(cells);
        self.chance.reserve(cells);
        self.aging.reserve(cells);
        // V9.4.0: a vida máxima é a vida-base (sem luz); a luz entra na
        // velocidade do relógio.
        let base = lifetime_for_light(0.0, lifetime_ticks).max(1);
        let basal = sun.basal.clamp(0.0, 1.0);
        let intensity = sun.intensity.clamp(0.0, 1.0);
        for &value in map.sunlight_values() {
            // Mesma conta de `SunSettings::light` (e de `sunlight_intensity`).
            let painted = value as f32 / 255.0;
            let sunlight = (basal + (1.0 - basal) * intensity * painted).clamp(0.0, 1.0);
            self.lifetime.push(base);
            self.aging.push(base as f32 / lifetime_for_light(sunlight, lifetime_ticks).max(1) as f32);
            self.chance.push(chance_for_light(sun, sunlight, rate));
        }
        let outside = (basal + (1.0 - basal) * intensity * 0.0).clamp(0.0, 1.0);
        self.outside_lifetime = base;
        self.outside_aging = base as f32 / lifetime_for_light(outside, lifetime_ticks).max(1) as f32;
        self.outside_chance = chance_for_light(sun, outside, rate);
        self.min_lifetime = self
            .lifetime
            .iter()
            .copied()
            .min()
            .unwrap_or(self.outside_lifetime)
            .min(self.outside_lifetime);
        self.key = Some(key);
    }

    #[inline]
    fn expired(&self, map: &MapDefinition, particle: &Phytoplankton) -> bool {
        // O gene de longevidade dá de 40% a 100% da vida da casa.
        if particle.age_ticks < self.min_lifetime * 2 / 5 {
            return false;
        }
        let lifetime = match map.cell_index(particle.position) {
            Some(index) => self.lifetime[index],
            None => self.outside_lifetime,
        };
        particle.age_ticks as f32 >= lifetime as f32 * particle.lifespan_factor()
    }

    /// V13.3.0: vida em ticks reais se o fito ficasse onde está: a vida da
    /// casa × o gene de longevidade, dividida pelo ritmo do relógio ali.
    fn projected_life(&self, map: &MapDefinition, particle: &Phytoplankton) -> f32 {
        let lifetime = match map.cell_index(particle.position) {
            Some(index) => self.lifetime[index],
            None => self.outside_lifetime,
        };
        let aging = self.aging(map, particle.position).max(1e-3);
        (lifetime as f32 * particle.lifespan_factor() / aging).max(1.0)
    }

    /// V9.4.0: quanto o relógio biológico anda neste tick, no ponto.
    #[inline]
    fn aging(&self, map: &MapDefinition, position: Vec2) -> f32 {
        match map.cell_index(position) {
            Some(index) => self.aging[index],
            None => self.outside_aging,
        }
    }

    /// `taxa × luz` no ponto, ou negativo se a luz não deixa multiplicar.
    #[inline]
    fn chance(&self, map: &MapDefinition, position: Vec2) -> f32 {
        match map.cell_index(position) {
            Some(index) => self.chance[index],
            None => self.outside_chance,
        }
    }
}

/// Conta direta, mantida como referência dos testes da `LightTable`.
#[cfg(test)]
/// O fitoplâncton já viveu tudo o que a luz do lugar permite? A luz alonga
/// a vida (até `SUNLIT_PHYTOPLANKTON_LIFESPAN_MULTIPLIER`), mas não a suspende.
fn phytoplankton_expired(
    particle: &Phytoplankton,
    map: &MapDefinition,
    sun: &SunSettings,
    lifetime_ticks: u32,
) -> bool {
    // V9.4.0: a vida máxima é a vida-base; a luz entra no ritmo do relógio.
    let _ = (map, sun);
    let lifetime = (lifetime_ticks as f32).ceil().max(1.0) as u32;
    particle.age_ticks as f32 >= lifetime as f32 * particle.lifespan_factor()
}

const PHYTO_DENSITY_COLS: usize = (WORLD_WIDTH / PHYTOPLANKTON_DENSITY_CELL_SIZE) as usize + 2;
const PHYTO_DENSITY_ROWS: usize = (WORLD_HEIGHT / PHYTOPLANKTON_DENSITY_CELL_SIZE) as usize + 2;

/// V6.0.5: vaga plana da casa de densidade, ou `None` fora do mundo.
#[inline]
fn phyto_density_slot((x, y): (i32, i32)) -> Option<usize> {
    if x < 0 || y < 0 || x as usize >= PHYTO_DENSITY_COLS || y as usize >= PHYTO_DENSITY_ROWS {
        return None;
    }
    Some(y as usize * PHYTO_DENSITY_COLS + x as usize)
}

fn phytoplankton_density_cell(position: Vec2) -> (i32, i32) {
    (
        (position.x / PHYTOPLANKTON_DENSITY_CELL_SIZE).floor() as i32,
        (position.y / PHYTOPLANKTON_DENSITY_CELL_SIZE).floor() as i32,
    )
}

/// Distância à entidade visível mais próxima em cada cone, na ordem
/// esquerda, direita, cima e baixo. O empate diagonal pertence ao cone
/// horizontal; assim, nenhuma entidade ativa dois sensores no mesmo tick.
fn nearest_visible_in_cones(
    grid: &PointGrid,
    origin: Vec2,
    range: f32,
    map: &MapDefinition,
    clearance: &WallClearance,
) -> [Option<f32>; 4] {
    let mut nearest = [None; 4];
    // Alvos mais próximos que a parede mais próxima são vistos sem traçar a
    // linha: nenhuma parede pode estar entre eles e a célula.
    let free_radius = clearance.lower_bound(origin);
    let free_radius_squared = free_radius * free_radius;
    let base = sensor_grid_cell(origin);
    // O alelo tem teto próprio, mas o corpo pode ampliar o alcance efetivo.
    // A grade calcula quantas células visitar, portanto não cortamos esse
    // benefício geométrico até o teto efetivo de 600 unidades.
    let range = range.max(0.0);
    let range_squared = range * range;
    let grid_radius = (range / MAX_EFFECTIVE_FOOD_SENSOR_RANGE).ceil() as i32;
    for grid_y in base.1 - grid_radius..=base.1 + grid_radius {
        for grid_x in base.0 - grid_radius..=base.0 + grid_radius {
            for &visible_position in grid.cell(grid_x, grid_y) {
                let relative = visible_position - origin;
                let distance_squared = relative.length_squared();
                if distance_squared > range_squared
                    || distance_squared == 0.0
                    || (distance_squared >= free_radius_squared
                        && !map.has_clear_line(origin, visible_position))
                {
                    continue;
                }
                let direction = if relative.x.abs() >= relative.y.abs() {
                    if relative.x < 0.0 { 0 } else { 1 }
                } else if relative.y < 0.0 {
                    2
                } else {
                    3
                };
                let distance = distance_squared.sqrt();
                if nearest[direction].is_none_or(|known| distance < known) {
                    nearest[direction] = Some(distance);
                }
            }
        }
    }
    nearest
}

/// V13.2.0: distância (unidades do mundo) dos pontos que medem a direção
/// da luz, dois quadradinhos da malha de sol para cada lado.
const LIGHT_GRADIENT_STEP: f32 = 80.0;
/// Ganho da direção da luz: a borda de um pincel duro (salto de 1) satura
/// em ±1; a rampa de um pincel macio grande dá uns ±0,5.
const LIGHT_GRADIENT_GAIN: f32 = 8.0;

/// V13.2.0: claridade do sol no ponto (`Lz`, a luz efetiva de 0 a 1, a
/// mesma que o fitoplâncton usa) e para onde ela aumenta (`Lzx` positivo =
/// mais luz à direita; `Lzy` positivo = mais luz acima, como no PF).
fn light_sensors(sun: &SunSettings, map: &MapDefinition, position: Vec2) -> [f32; 3] {
    let light = |offset: Vec2| sun.light(map, position + offset);
    let step = LIGHT_GRADIENT_STEP;
    [
        light(Vec2::ZERO),
        ((light(vec2(step, 0.0)) - light(vec2(-step, 0.0))) * LIGHT_GRADIENT_GAIN).dtanh(),
        ((light(vec2(0.0, -step)) - light(vec2(0.0, step))) * LIGHT_GRADIENT_GAIN).dtanh(),
    ]
}

fn cone_signal(distance: Option<f32>, range: f32) -> f32 {
    distance
        .map(|distance| 1.0 - distance / range.max(f32::EPSILON))
        .unwrap_or(0.0)
}

fn write_u32(writer: &mut impl Write, value: u32) -> io::Result<()> {
    writer.write_all(&value.to_le_bytes())
}

fn write_u64(writer: &mut impl Write, value: u64) -> io::Result<()> {
    writer.write_all(&value.to_le_bytes())
}
fn write_u16(writer: &mut impl Write, value: u16) -> io::Result<()> {
    writer.write_all(&value.to_le_bytes())
}

fn write_f32(writer: &mut impl Write, value: f32) -> io::Result<()> {
    writer.write_all(&value.to_le_bytes())
}

fn write_bool(writer: &mut impl Write, value: bool) -> io::Result<()> {
    writer.write_all(&[value as u8])
}

fn read_u32(reader: &mut impl Read) -> io::Result<u32> {
    let mut bytes = [0; 4];
    reader.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn read_u64(reader: &mut impl Read) -> io::Result<u64> {
    let mut bytes = [0; 8];
    reader.read_exact(&mut bytes)?;
    Ok(u64::from_le_bytes(bytes))
}
fn read_u16(reader: &mut impl Read) -> io::Result<u16> {
    let mut bytes = [0; 2];
    reader.read_exact(&mut bytes)?;
    Ok(u16::from_le_bytes(bytes))
}

fn read_f32(reader: &mut impl Read) -> io::Result<f32> {
    let mut bytes = [0; 4];
    reader.read_exact(&mut bytes)?;
    Ok(f32::from_le_bytes(bytes))
}

fn read_bool(reader: &mut impl Read) -> io::Result<bool> {
    let mut byte = [0];
    reader.read_exact(&mut byte)?;
    match byte[0] {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "booleano inválido",
        )),
    }
}

fn read_count(reader: &mut impl Read, maximum: usize) -> io::Result<usize> {
    let count = read_u32(reader)? as usize;
    if count > maximum {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "arquivo grande demais",
        ));
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mundo parado, sem fito, com as células pedidas (posição, genoma, energia).
    fn species_world(cells: &[(Vec2, Genome, f32)]) -> World {
        let mut world = World::new_with_founder_genomes(5, 0, MapDefinition::empty(), &[]);
        world.food.clear();
        world.biomass.clear();
        for (position, genome, energy) in cells {
            assert!(world.insert_organism_with_genome_at(*position, genome.clone()));
            world.organisms.last_mut().unwrap().energy = *energy;
        }
        world
    }

    /// Um tick sem corrente, sem fito novo e sem ninguém se dividir.
    fn quiet_tick(world: &mut World) {
        world.tick(&FlowField::new(83).with_intensity(0.0), 0.0, 0.0, 600, 0.0, 0.0, 1.0e6, 1.0e6);
    }

    #[test]
    fn canibal_tromba_no_fito_e_nao_come_e_o_vegetariano_come() {
        let centre = vec2(400.0, 400.0);
        for (genome, eats) in [(Genome::cannibal(), false), (Genome::vegetarian(), true)] {
            let mut world = World::new_with_founder_genomes(5, 0, MapDefinition::empty(), &[]);
            assert!(world.insert_organism_with_genome_at(centre, genome));
            world.food.truncate(1);
            assert_eq!(world.food.len(), 1);
            world.food[0].position = centre + vec2(3.0, 0.0);
            let grid = world.organism_grid();
            let winner = world.closest_organism_containing(world.food[0].position, &grid);
            assert_eq!(winner.is_some(), eats);
            let before = world.food[0].position.distance(centre);
            world.bump_phytoplankton(&[winner], &grid);
            assert_eq!(world.food[0].position.distance(centre) > before, !eats);
        }
    }

    #[test]
    fn canibal_sempre_emite_e_nao_sente_o_proprio_cheiro() {
        // Sem a ligação que emite, o piso continua valendo.
        let mute = Genome::baseline().with_species(Species::Cannibal);
        let mut alone = species_world(&[(vec2(400.0, 400.0), mute.clone(), 800.0)]);
        for _ in 0..5 {
            alone.organisms[0].energy = 800.0;
            quiet_tick(&mut alone);
        }
        assert!(alone.organisms[0].motors.emit_p3 >= CANNIBAL_EMISSION_FLOOR);
        assert_eq!(alone.organisms[0].sensors.p3_intensity, 0.0);

        let mut pair = species_world(&[(vec2(400.0, 400.0), mute, 800.0), (vec2(520.0, 400.0), Genome::vegetarian(), 100.0)]);
        for _ in 0..5 {
            for organism in &mut pair.organisms {
                organism.energy = organism.energy.max(100.0);
            }
            quiet_tick(&mut pair);
        }
        let prey = pair.organisms.iter().find(|o| o.species() == Species::Vegetarian).unwrap();
        assert!(prey.sensors.p3_intensity > 0.0);
        assert!(prey.sensors.p3_gradient_x < 0.0, "o canibal está à esquerda");
    }

    #[test]
    fn canibal_se_divide_so_no_minimo_dele() {
        let mut world = species_world(&[(vec2(400.0, 400.0), Genome::cannibal(), 900.0), (vec2(900.0, 400.0), Genome::vegetarian(), 900.0)]);
        world.cannibal_reproduction_minimum = 1_000.0;
        for organism in &mut world.organisms {
            organism.motors.reproduce = 1.0;
        }
        world.reproduce_ready_organisms(120.0, 100_000.0);
        assert_eq!(world.species_stats[Species::Vegetarian as usize].births, 1);
        assert_eq!(world.species_stats[Species::Cannibal as usize].births, 0);
        world.cannibal_reproduction_minimum = 800.0;
        world.reproduce_ready_organisms(1.0e6, 100_000.0);
        assert_eq!(world.species_stats[Species::Cannibal as usize].births, 1);
    }

    #[test]
    fn canibais_esperam_os_vegetarianos_nascidos_no_mundo() {
        let founders = vec![Genome::vegetarian(), Genome::cannibal(), Genome::vegetarian()];
        assert_eq!(split_waiting_cannibals(founders.clone(), 0).0.len(), 3);
        assert_eq!(split_waiting_cannibals(vec![Genome::cannibal()], 9).0.len(), 1, "sem presa na lista, entram já");
        let mut world = species_world(&[(vec2(400.0, 400.0), Genome::vegetarian(), 100.0)]);
        world.cannibal_prey_target = 1;
        assert_eq!(world.hold_cannibals(founders).len(), 2);
        world.release_cannibals_if_ready();
        assert_eq!(world.waiting_cannibals.len(), 1, "a fundadora não conta");
        world.organisms[0].generation = 2;
        world.release_cannibals_if_ready();
        assert!(world.waiting_cannibals.is_empty());
        let cannibal = world.organisms.iter().find(|o| o.species() == Species::Cannibal).unwrap();
        assert_eq!(cannibal.energy, world.cannibal_founder_energy());
    }

    #[test]
    fn gasto_menor_do_canibal_fecha_o_livro_caixa() {
        let spent = |upkeep: f32| {
            let mut world = species_world(&[(vec2(400.0, 400.0), Genome::cannibal(), 700.0)]);
            world.cannibal_upkeep = upkeep;
            for _ in 0..50 {
                quiet_tick(&mut world);
            }
            700.0 - world.organisms[0].energy
        };
        let (full, half) = (spent(1.0), spent(0.5));
        assert!(half < full * 0.6 && half > full * 0.4, "{half} de {full}");
    }

    #[test]
    fn movement_weight_slows_and_charges_heavy_cells() {
        let w = MovementWeight { reference_energy: 1_000.0, speed_exponent: 0.5, cost_exponent: 1.0 };
        assert!((w.weight(5_000.0) - 6.0).abs() < 1e-5);
        assert!((w.speed_factor(5_000.0) - 6.0_f32.dpowf(-0.5)).abs() < 1e-5);
        assert!((w.cost_factor(20_000.0) - 21.0).abs() < 1e-4);
        assert!((w.speed_factor(0.0) - 1.0).abs() < 1e-6);
        let mut world = World::new(7, 1);
        world.set_movement_weight(Some(MovementWeight { reference_energy: 0.0, speed_exponent: 9.0, cost_exponent: 1.0 }));
        let clamped = world.movement_weight.unwrap();
        assert_eq!(clamped.reference_energy, 1.0);
        assert_eq!(clamped.speed_exponent, 5.0);
    }

    #[test]
    fn genealogia_filha_conhece_a_mae_e_o_no() {
        let mut world = World::new(7, 20);
        world.organisms.truncate(1);
        world.organisms[0].energy = MAX_ENERGY;
        world.set_decision_costs(DecisionCosts::legacy());
        let mother = world.organisms[0].id;

        world.reproduce_ready_organisms(MAX_ENERGY, MAX_ENERGY);
        world.update_genealogy();

        assert_eq!(world.organisms.len(), 2);
        let mother_node = world.organisms[0].lineage_node;
        let child = &world.organisms[1];
        assert_eq!(child.parent_id, mother);
        assert_ne!(mother_node, NO_NODE);
        assert_ne!(child.lineage_node, NO_NODE);
        let node = &world.genealogy.nodes[&child.lineage_node];
        // Mesma amarração: mesmo nó; amarração diferente: nó-filho do da mãe.
        if child.lineage_node != mother_node {
            assert_eq!(node.parent, Some(mother_node));
        }
        let total: u32 = world.genealogy.nodes.values().map(|node| node.alive).sum();
        assert_eq!(total, 2);
        // V10.0.2: a mãe se reconstrói a partir da filha e dos bits trocados.
        let child = &world.organisms[1];
        assert!(child.birth_recorded);
        if child.birth_flips.len() < 64 {
            let rebuilt = child.genome.with_flipped_bits(&child.birth_flips);
            assert_eq!(rebuilt.bytes(), world.organisms[0].genome.bytes());
        }
    }

    #[test]
    fn genealogia_volta_igual_no_bloco_e_nao_mexe_no_checkpoint() {
        let mut world = World::new(11, 30);
        let mut before = Vec::new();
        world.write_checkpoint(&mut before).unwrap();
        world.update_genealogy();
        let mut after = Vec::new();
        world.write_checkpoint(&mut after).unwrap();
        assert_eq!(before, after);
        let mut block = Vec::new();
        world.write_genealogy(&mut block).unwrap();
        let mut back = World::read_checkpoint(&mut after.as_slice()).unwrap();
        back.read_genealogy(&mut block.as_slice()).unwrap();
        for (left, right) in world.organisms.iter().zip(&back.organisms) {
            assert_eq!(left.lineage_node, right.lineage_node);
            assert_eq!(left.parent_id, right.parent_id);
        }
        assert_eq!(back.genealogy.nodes.len(), world.genealogy.nodes.len());
    }

    #[test]
    fn full_energy_cell_divides_into_two_equal_energy_cells() {
        let mut world = World::new(7, 20);
        world.organisms.truncate(1);
        world.organisms[0].energy = MAX_ENERGY;
        world.set_decision_costs(DecisionCosts::legacy());

        world.reproduce_ready_organisms(MAX_ENERGY, MAX_ENERGY);

        assert_eq!(world.organisms.len(), 2);
        assert_eq!(world.births_total, 1);
        assert!(
            world
                .organisms
                .iter()
                .all(|organism| organism.energy == STARTING_ENERGY)
        );
    }

    #[test]
    fn division_loses_a_fraction_and_the_ledger_counts_it() {
        let mut world = World::new(9, 1);
        world.organisms[0].energy = 200.0;
        world.organisms[0].motors.reproduce = REPRODUCTION_ACTIVATION_THRESHOLD;
        world.reproduce_ready_organisms(200.0, 1_000.0);
        assert_eq!(world.organisms.len(), 2);
        assert!(world.organisms.iter().all(|organism| (organism.energy - 95.0).abs() < 1e-4));
        assert!((world.ledger.division_loss - 10.0).abs() < 1e-4);
    }

    #[test]
    fn reproduction_motor_can_divide_between_minimum_and_limit() {
        let mut world = World::new(9, 1);
        world.organisms[0].energy = 200.0;
        world.organisms[0].motors.reproduce = REPRODUCTION_ACTIVATION_THRESHOLD;
        world.set_decision_costs(DecisionCosts::legacy());

        world.reproduce_ready_organisms(200.0, 1_000.0);

        assert_eq!(world.organisms.len(), 2);
        assert!(
            world
                .organisms
                .iter()
                .all(|organism| organism.energy == 100.0)
        );
    }

    #[test]
    fn visible_entity_is_reported_by_one_directional_cone_only() {
        let origin = vec2(1_000.0, 1_000.0);
        // Esquerda e levemente acima: a componente horizontal domina.
        let food = origin + vec2(-60.0, -20.0);
        let grid = PointGrid::from_points(std::iter::once(food));

        let nearest = nearest_visible_in_cones(
            &grid,
            origin,
            DEFAULT_FOOD_SENSOR_RANGE,
            &MapDefinition::empty(),
            &WallClearance::default(),
        );

        assert!(nearest[0].is_some());
        assert!(nearest[1].is_none());
        assert!(nearest[2].is_none());
        assert!(nearest[3].is_none());
    }

    #[test]
    fn wall_blocks_vision_line_of_sight() {
        let origin = vec2(1_000.0, 1_000.0);
        let food = origin + vec2(120.0, 0.0);
        let grid = PointGrid::from_points(std::iter::once(food));
        let mut map = MapDefinition::empty();
        map.paint_wall(origin + vec2(60.0, 0.0), true);

        let nearest = nearest_visible_in_cones(
            &grid,
            origin,
            DEFAULT_FOOD_SENSOR_RANGE,
            &map,
            &WallClearance::default(),
        );
        assert_eq!(nearest, [None; 4]);
        // Com a distância às paredes calculada, o muro continua bloqueando.
        let mut clearance = WallClearance::default();
        clearance.refresh(&map);
        let nearest = nearest_visible_in_cones(
            &grid,
            origin,
            DEFAULT_FOOD_SENSOR_RANGE,
            &map,
            &clearance,
        );
        assert_eq!(nearest, [None; 4]);
    }

    #[test]
    fn longer_vision_reaches_entity_outside_the_default_range() {
        let origin = vec2(1_000.0, 1_000.0);
        let food = origin + vec2(360.0, 0.0);
        let grid = PointGrid::from_points(std::iter::once(food));

        let default_range = nearest_visible_in_cones(
            &grid,
            origin,
            DEFAULT_FOOD_SENSOR_RANGE,
            &MapDefinition::empty(),
            &WallClearance::default(),
        );
        let long_range = nearest_visible_in_cones(
            &grid,
            origin,
            400.0,
            &MapDefinition::empty(),
            &WallClearance::default(),
        );

        assert_eq!(default_range, [None; 4]);
        assert_eq!(long_range[1], Some(360.0));
    }

    #[test]
    fn longer_food_sensor_has_a_quadratically_higher_upkeep() {
        let mut world = World::new(2_021, 1);
        let organism = &mut world.organisms[0];
        let default_cost = organism.food_sensor_energy_cost();
        let mut bits = *organism.genome.bytes();
        bits[PRE_NEURAL_NODE_ACTIVITY_GENOME_BYTES - 1] = 0b1111_1000;
        organism.genome = Genome::from_bytes(bits);

        assert!(organism.food_sensor_range() > DEFAULT_FOOD_SENSOR_RANGE);
        assert!(organism.food_sensor_energy_cost() > default_cost * 3.5);
    }

    #[test]
    fn body_size_makes_sensor_more_efficient_and_slows_swimming() {
        let mut world = World::new(2_022, 1);
        let organism = &mut world.organisms[0];
        organism.energy = 0.0;
        let base_range = organism.food_sensor_range();
        let base_cost = organism.food_sensor_energy_cost();
        organism.energy = SIZE_GROWTH_ENERGY;

        assert!((organism.physical_radius() / CELL_RADIUS - 2.0).abs() < 0.000_1);
        assert!(organism.food_sensor_range() > base_range * 2.0);
        assert!(organism.food_sensor_range() > 590.0);
        assert!(organism.food_sensor_range() < MAX_EFFECTIVE_FOOD_SENSOR_RANGE);
        assert!((organism.food_sensor_energy_cost() / base_cost - 4.0).abs() < 0.000_1);
        assert!(organism.maximum_swim_speed() < crate::config::MAX_SWIM_SPEED);
        assert!(
            (organism.maximum_swim_speed() - crate::config::MAX_SWIM_SPEED / 2.0_f32.sqrt()).abs()
                < 0.000_1
        );
    }

    #[test]
    fn phagocytosis_cost_uses_the_large_body_multiplier() {
        let mut world = World::new(2_023, 2);
        world.organisms[0].energy = SIZE_GROWTH_ENERGY;
        world.organisms[1].energy = STARTING_ENERGY;
        world.organisms[0].position = vec2(1_000.0, 1_000.0);
        world.organisms[1].position = vec2(1_020.0, 1_000.0);
        world.organisms[0].motors.phagocytose = 1.0;
        let size_capture_scale = (world.organisms[0].physical_radius() / CELL_RADIUS).powi(3);
        world.set_decision_costs(DecisionCosts::legacy());

        world.apply_phagocytosis();

        // A energia do predador é descontada antes da física, então a tração
        // usa o raio residual deste mesmo tick.
        let size_advantage =
            (world.organisms[0].physical_radius() / world.organisms[1].physical_radius() - 1.0)
                .clamp(0.0, 1.0);
        let actual_size_capture_scale =
            (world.organisms[0].physical_radius() / CELL_RADIUS).powi(3);
        let expected_pull =
            MAX_PHAGOCYTOSIS_PULL_PER_TICK * size_advantage * actual_size_capture_scale;

        assert!(
            (world.organisms[0].energy - (SIZE_GROWTH_ENERGY - 0.04 * MAX_BODY_COST_MULTIPLIER))
                .abs()
                < 0.000_1
        );
        // Com 2R, a escala corporal da tração é 2³; 20% move o predador e
        // 80% aproxima a presa. A distância inicial evita captura instantânea.
        assert!((size_capture_scale - 8.0).abs() < 0.000_1);
        assert!((world.organisms[0].position.x - (1_000.0 + expected_pull * 0.20)).abs() < 0.000_1);
        assert!((world.organisms[1].position.x - (1_020.0 - expected_pull * 0.80)).abs() < 0.000_1);
    }

    #[test]
    fn touching_cells_receive_contact_and_genetic_pheromone() {
        let mut world = World::new_with_map(17, 2, MapDefinition::empty());
        world.organisms[0].position = vec2(1_000.0, 1_000.0);
        world.organisms[1].position = world.organisms[0].position;
        world.organisms[1].genome = world.organisms[0].genome.clone();
        // O teste confere os valores dos sensores, lidos ou não pela rede.
        world.full_sensors = true;
        let still_water = FlowField::new(17).with_intensity(0.0);

        world
            .pheromones
            .rebuild(&world.organisms, &world.food, &world.map);
        world.update_sensors(&still_water, MAX_ENERGY, &mut NoopTickObserver);

        for organism in &world.organisms {
            assert_eq!(organism.sensors.cell_contact, 1.0);
            assert!(organism.sensors.pg_intensity > 0.5);
        }
    }

    #[test]
    fn donation_transfers_energy_without_crossing_the_reserve() {
        let mut world = World::new_with_map(23, 2, MapDefinition::empty());
        world.organisms[0].position = vec2(1_000.0, 1_000.0);
        world.organisms[1].position = world.organisms[0].position;
        world.organisms[0].energy = 100.0;
        world.organisms[1].energy = STARTING_ENERGY;
        world.organisms[0].motors.donate = 1.0;

        world.apply_donations(MAX_ENERGY);

        assert!(
            (world.organisms[1].energy - (STARTING_ENERGY + MAX_DONATION_PER_TICK)).abs() < 0.000_1
        );
        assert!(world.organisms[0].energy > DONATION_RESERVE_ENERGY);
        assert!(world.organisms[0].energy < 100.0 - MAX_DONATION_PER_TICK);
    }

    #[test]
    fn longevity_gene_removes_a_cell_at_its_hereditary_limit() {
        let mut world = World::new_with_map(83, 1, MapDefinition::empty());
        let limit = world.organisms[0].maximum_age_ticks();
        world.organisms[0].age_ticks = limit - 1;
        world.organisms[0].energy = 100.0;

        world.tick(
            &FlowField::new(83).with_intensity(0.0),
            0.0,
            0.0,
            600,
            FOOD_ENERGY,
            DEFAULT_MENTAL_ENERGY_COST,
            MAX_ENERGY,
            1_000.0,
        );

        assert!(world.organisms.is_empty());
        assert_eq!(world.deaths_total, 1);
    }

    #[test]
    fn skipping_unread_sensors_does_not_change_behavior() {
        let start = World::new(86, 300);
        let flow = FlowField::new(86);
        let run = |full_sensors: bool| {
            let mut world = start.clone();
            world.full_sensors = full_sensors;
            for _ in 0..400 {
                world.tick(
                    &flow,
                    2.0,
                    2.0,
                    600,
                    FOOD_ENERGY,
                    DEFAULT_MENTAL_ENERGY_COST,
                    MAX_ENERGY,
                    1_000.0,
                );
            }
            world
        };
        let skipped = run(false);
        let full = run(true);
        assert!(!skipped.organisms.is_empty());
        assert_eq!(skipped.tick, full.tick);
        assert_eq!(skipped.organisms.len(), full.organisms.len());
        for (left, right) in skipped.organisms.iter().zip(&full.organisms) {
            assert_eq!(left.id, right.id);
            assert_eq!(left.position.to_array(), right.position.to_array());
            assert_eq!(left.energy.to_bits(), right.energy.to_bits());
            assert_eq!(left.motors.left.to_bits(), right.motors.left.to_bits());
            // Cada sensor lido tem o mesmo valor nos dois modos.
            let reads = left.brain.external_reads();
            let (a, b) = (left.sensors.slot_values(), right.sensors.slot_values());
            for slot in 0..a.len() {
                if reads & (1 << slot) != 0 {
                    assert_eq!(a[slot].to_bits(), b[slot].to_bits());
                }
            }
        }
        assert_eq!(skipped.food.len(), full.food.len());
        for (left, right) in skipped.food.iter().zip(&full.food) {
            assert_eq!(left.position.to_array(), right.position.to_array());
        }
    }

    #[test]
    fn placa_de_petri_mantem_tudo_dentro_da_arena() {
        let mut map = MapDefinition::empty();
        map.arena = vec2(300.0, 300.0);
        let mut world = World::new_with_map(7, 0, map);
        assert!(world.insert_phytoplankton_at(vec2(150.0, 150.0)));
        assert!(!world.insert_phytoplankton_at(vec2(500.0, 150.0)));
        assert!(world.insert_organism_at(vec2(60.0, 60.0), InitialNeuralConfiguration::Classic, &[]));
        let flow = FlowField::new(7).with_intensity(0.0);
        for _ in 0..3_000 {
            world.tick(&flow, 0.05, 0.05, 600, FOOD_ENERGY, DEFAULT_MENTAL_ENERGY_COST, MAX_ENERGY, 1_000.0);
        }
        assert!(world.food.len() > 1);
        assert!(world.food.iter().all(|f| f.position.x <= 300.0 && f.position.y <= 300.0));
        assert!(world.organisms.iter().all(|o| o.position.x <= 300.0 && o.position.y <= 300.0));
    }

    #[test]
    fn thread_count_does_not_change_the_world() {
        let mut start = World::new(85, 600);
        // Fitoplâncton suficiente para os caminhos paralelos do alimento.
        for index in 0..6_000 {
            start.food.push(Phytoplankton::new(
                vec2(
                    40.0 + (index as f32 * 0.618_034).fract() * (WORLD_WIDTH - 80.0),
                    40.0 + (index as f32 * 0.414_214).fract() * (WORLD_HEIGHT - 80.0),
                ),
                0,
            ));
        }
        let flow = FlowField::new(85);
        let run = |threads: usize| {
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .unwrap();
            let mut world = start.clone();
            pool.install(|| {
                for _ in 0..120 {
                    world.tick(
                        &flow,
                        2.0,
                        2.0,
                        600,
                        FOOD_ENERGY,
                        DEFAULT_MENTAL_ENERGY_COST,
                        MAX_ENERGY,
                        1_000.0,
                    );
                }
            });
            let mut checkpoint = Vec::new();
            world.write_checkpoint(&mut checkpoint).unwrap();
            (checkpoint, world.food.len())
        };
        let (single, food) = run(1);
        assert!(food > 0);
        assert_eq!(single, run(4).0);
        assert_eq!(single, run(3).0);
    }

    #[test]
    fn energy_ledger_balances_the_total_energy_of_the_cells() {
        let mut world = World::new(91, 24);
        let flow = FlowField::new(91).with_intensity(0.0);
        for _ in 0..800 {
            world.tick(
                &flow,
                2.0,
                2.0,
                600,
                FOOD_ENERGY,
                DEFAULT_MENTAL_ENERGY_COST,
                MAX_ENERGY,
                1_000.0,
            );
        }
        let total: f64 = world.organisms.iter().map(|o| o.energy as f64).sum();
        let ledger = world.ledger;
        assert!(ledger.inserted > 0.0);
        assert!(ledger.basal > 0.0);
        let scale = ledger.inserted + ledger.food + ledger.prey + 1.0;
        let error = (ledger.balance() - total).abs();
        assert!(
            error <= scale * 1e-4,
            "livro-caixa não fecha: saldo {} × energia {total} (erro {error})",
            ledger.balance()
        );

        // Ao carregar um checkpoint, a energia existente vira o saldo inicial.
        let mut bytes = Vec::new();
        world.write_checkpoint(&mut bytes).unwrap();
        let restored = World::read_checkpoint(&mut bytes.as_slice()).unwrap();
        assert!((restored.ledger.balance() - total).abs() < 1e-6 * scale);
        assert_eq!(restored.ledger.inserted, 0.0);
    }

    #[test]
    fn profiled_tick_preserves_the_same_world_state_as_a_normal_tick() {
        let mut normal = World::new(84, 8);
        let mut profiled = normal.clone();
        let flow = FlowField::new(84).with_intensity(0.0);

        normal.tick(
            &flow,
            0.12,
            0.24,
            600,
            FOOD_ENERGY,
            DEFAULT_MENTAL_ENERGY_COST,
            MAX_ENERGY,
            1_000.0,
        );
        let profile = profiled.tick_profiled(
            &flow,
            0.12,
            0.24,
            600,
            FOOD_ENERGY,
            DEFAULT_MENTAL_ENERGY_COST,
            MAX_ENERGY,
            1_000.0,
        );

        let mut normal_checkpoint = Vec::new();
        normal.write_checkpoint(&mut normal_checkpoint).unwrap();
        let mut profiled_checkpoint = Vec::new();
        profiled.write_checkpoint(&mut profiled_checkpoint).unwrap();
        assert_eq!(normal_checkpoint, profiled_checkpoint);
        assert!(!profile.total().is_zero());
    }

    #[test]
    fn validated_v2_forces_the_contact_and_pg_donation_gate() {
        let mut random = 51;
        let founder = Genome::random(&mut random);
        let world = World::new_with_initial_population(
            52,
            1,
            MapDefinition::empty(),
            InitialNeuralConfiguration::ValidatedV2,
            &[founder],
        );
        let connections = world.organisms[0].genome.decode_connections();
        for (source, destination) in [
            (0, crate::simulation::brain::MOTOR_START),
            (1, crate::simulation::brain::MOTOR_START + 1),
            (2, crate::simulation::brain::MOTOR_START + 2),
            (3, crate::simulation::brain::MOTOR_START + 3),
        ] {
            assert!(connections.iter().any(|connection| {
                connection.source == source
                    && connection.destination == destination
                    && connection.weight > 0.0
            }));
        }
        assert!(connections.iter().any(|connection| connection.source == 8
            && connection.destination == crate::simulation::brain::INTERNAL_START));
        assert!(connections.iter().any(|connection| connection.source == 9
            && connection.destination == crate::simulation::brain::INTERNAL_START));
        assert_eq!(
            connections
                .iter()
                .filter(|connection| {
                    connection.source == crate::simulation::brain::INTERNAL_START
                        && connection.destination == crate::simulation::brain::MOTOR_START + 10
                })
                .count(),
            3
        );
    }

    #[test]
    fn food_gradient_founder_chooses_the_stronger_axis_without_diagonal_swim() {
        let genome = Genome::food_gradient_ideal();
        let mut brain = Brain::default();
        brain.configure_network(genome.decode_connections(), genome.neural_node_activity());
        let sensors = SensorInput {
            food_pheromone_gradient_x: 0.8,
            food_pheromone_gradient_y: 0.25,
            ..SensorInput::default()
        };
        // Os internos tornam explícita a comparação de eixos e introduzem
        // uma defasagem neuronal de um tick, como o resto da rede.
        brain.tick(sensors);
        let motors = brain.tick(sensors);

        assert!(motors.right > 0.5);
        assert_eq!(motors.left, 0.0);
        assert_eq!(motors.up, 0.0);
        assert_eq!(motors.down, 0.0);
    }

    #[test]
    fn energy_and_force_sensors_use_reproduction_limit_and_previous_force() {
        let mut world = World::new(18, 1);
        world.organisms[0].energy = 100.0;
        world.organisms[0].external_force = vec2(2.0, -4.0);
        let still_water = FlowField::new(18).with_intensity(0.0);

        world.update_sensors(&still_water, 1_000.0, &mut NoopTickObserver);

        assert!((world.organisms[0].sensors.energy - 0.1).abs() < 0.000_1);
        assert!((world.organisms[0].sensors.force_x - 0.5).abs() < 0.000_1);
        assert!((world.organisms[0].sensors.force_y + 1.0).abs() < 0.000_1);
    }

    #[test]
    fn phagocytosis_needs_ten_percent_radius_advantage() {
        let mut world = World::new(19, 2);
        world.organisms[0].energy = 60.0;
        world.organisms[1].energy = 500.0;
        world.organisms[0].position = vec2(1_000.0, 1_000.0);
        world.organisms[1].position = vec2(1_020.0, 1_000.0);
        world.organisms[0].motors.phagocytose = 1.0;

        let outcome = world.apply_phagocytosis();

        // A célula menor tentou: pagou o esforço, mas não exerce sucção.
        assert!(world.organisms[0].external_force.length() < 0.000_1);
        assert!(world.organisms[0].energy < 60.0);
        assert!(outcome.protected_pairs.is_empty());
    }

    #[test]
    fn light_table_matches_direct_light_math() {
        let mut map = MapDefinition::empty();
        map.paint_sunlight(vec2(4_000.0, 3_000.0), 1_500.0, 0.8, 0.3, false);
        map.paint_sunlight(vec2(9_000.0, 5_000.0), 900.0, 0.4, 0.0, false);
        let rate = 0.013;
        for sun in [
            SunSettings::default(),
            SunSettings { basal: 0.03, intensity: 0.7, threshold: 0.2 },
            SunSettings { basal: 0.0, intensity: 0.35, threshold: 0.0 },
        ] {
            for lifetime_ticks in [1_u32, 777, 1_800] {
                let mut table = LightTable::default();
                table.ensure(&map, &sun, lifetime_ticks, rate);
                let mut seed = 12_345_u64;
                for step in 0..4_000 {
                    seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    let x = ((seed >> 33) as f32 / (1u64 << 31) as f32) * (WORLD_WIDTH + 400.0) - 200.0;
                    let y = ((seed >> 11 & 0xFFFF_FFFF) as f32 / (1u64 << 32) as f32) * (WORLD_HEIGHT + 400.0) - 200.0;
                    let position = vec2(x, y);
                    let particle = Phytoplankton::new(position, step % 3_000);
                    assert_eq!(
                        table.expired(&map, &particle),
                        phytoplankton_expired(&particle, &map, &sun, lifetime_ticks)
                    );
                    let light = sun.light(&map, position);
                    let aging = lifetime_ticks.max(1) as f32 / lifetime_for_light(light, lifetime_ticks).max(1) as f32;
                    assert_eq!(table.aging(&map, position).to_bits(), aging.to_bits());
                    let direct = if sun.allows_reproduction(light) { rate * light } else { -1.0 };
                    assert_eq!(table.chance(&map, position).to_bits(), direct.to_bits());
                }
            }
        }
    }

    #[test]
    fn light_table_rebuilds_when_the_sun_changes() {
        let mut map = MapDefinition::empty();
        let spot = vec2(4_000.0, 3_000.0);
        let mut table = LightTable::default();
        let sun = SunSettings::default();
        table.ensure(&map, &sun, 100, 0.01);
        assert!(table.chance(&map, spot) < 0.0);
        map.paint_sunlight(spot, 500.0, 1.0, 1.0, false);
        table.ensure(&map, &sun, 100, 0.01);
        assert!(table.chance(&map, spot) > 0.0);
        let copy = map.clone();
        assert_eq!(copy.sun_revision(), map.sun_revision());
        let basal = SunSettings { basal: 0.05, ..sun };
        table.ensure(&map, &basal, 100, 0.01);
        assert!(table.chance(&map, vec2(11_000.0, 6_500.0)) > 0.0);
    }

    /// V13.6.0: sem deriva o deslocamento é zero (a luz é lida como antes).
    #[test]
    fn sun_drift_off_keeps_the_light_still() {
        let drift = SunDrift::default();
        assert_eq!(drift.offset(123_456, vec2(300.0, 300.0)), Vec2::ZERO);
    }

    /// V13.6.0: a deriva anda pela velocidade e dá a volta na arena.
    #[test]
    fn sun_drift_moves_and_wraps_inside_the_arena() {
        let east = SunDrift { speed: 10.0, angle_degrees: 0.0 };
        // 10 casas × 40 unidades em 1.000 ticks = 400 → numa arena de 300, 100.
        let offset = east.offset(1_000, vec2(300.0, 300.0));
        assert!((offset.x - 100.0).abs() < 1e-3, "{offset:?}");
        assert!(offset.y.abs() < 1e-3, "{offset:?}");
        let south = SunDrift { speed: 1.0, angle_degrees: 90.0 };
        let offset = south.offset(500, vec2(12_800.0, 7_200.0));
        assert!((offset.y - 20.0).abs() < 1e-3, "{offset:?}");
        assert!(offset.x.abs() < 1e-3 || (12_800.0 - offset.x) < 1e-2, "{offset:?}");
        // Sempre dentro da arena, mesmo depois de muitas voltas.
        let any = SunDrift { speed: 7.3, angle_degrees: 213.0 };
        for tick in [1u64, 999, 1_000_000, 987_654_321] {
            let o = any.offset(tick, vec2(300.0, 300.0));
            assert!((0.0..300.0).contains(&o.x) && (0.0..300.0).contains(&o.y), "{tick}: {o:?}");
        }
    }

    /// V13.6.0: com deslocamento, a luz num ponto é a pintada atrás dele, e a
    /// tabela de luz do fito lê a mesma casa.
    #[test]
    fn light_follows_the_sun_offset() {
        let mut map = MapDefinition::empty();
        let lit = vec2(4_020.0, 3_020.0);
        map.paint_sunlight(lit, 20.0, 1.0, 1.0, false);
        let sun = SunSettings::default();
        let ahead = lit + vec2(400.0, 0.0);
        assert!(sun.light(&map, lit) > 0.5);
        assert_eq!(sun.light(&map, ahead), 0.0);
        let mut table = LightTable::default();
        table.ensure(&map, &sun, 100, 0.01);
        assert!(table.chance(&map, ahead) < 0.0);
        map.sun_offset = vec2(400.0, 0.0);
        assert!(sun.light(&map, ahead) > 0.5);
        assert_eq!(sun.light(&map, lit), 0.0);
        assert!(table.chance(&map, ahead) > 0.0);
        // A volta pela borda: a mancha perto da borda direita aparece na esquerda.
        map.sun_offset = vec2(12_800.0 - 4_000.0, 0.0);
        assert!(sun.light(&map, vec2(20.0, 3_020.0)) > 0.5);
    }

    /// V13.6.0: o tick move a luz pela deriva, e as idades ao morrer e ao
    /// dividir são contadas.
    #[test]
    fn world_tick_applies_the_drift_and_counts_life_stats() {
        let mut world = World::new(9, 40);
        world.sun_drift = SunDrift { speed: 2.0, angle_degrees: 0.0 };
        let flow = FlowField::new(9);
        for _ in 0..3_000 {
            world.tick(&flow, 0.05, 0.05, 600, FOOD_ENERGY, DEFAULT_MENTAL_ENERGY_COST, 600.0, MAX_ENERGY);
        }
        let expected = SunDrift { speed: 2.0, angle_degrees: 0.0 }.offset(world.tick, world.map.arena);
        assert_eq!(world.map.sun_offset, expected);
        let stats = world.life_stats;
        assert_eq!(stats.deaths, world.deaths_total);
        assert_eq!(stats.divisions, world.births_total);
        if stats.deaths > 0 {
            assert!(stats.death_age_sum > 0.0);
        }
        assert!(stats.first_divisions <= stats.divisions);
    }

    #[test]
    fn light_sensor_reads_sun_and_points_toward_more_light() {
        let mut map = MapDefinition::empty();
        let lit = vec2(4_000.0, 3_000.0);
        map.paint_sunlight(lit, 400.0, 1.0, 1.0, false);
        let sun = SunSettings::default();
        // No miolo: luz plena e sem direção.
        let center = light_sensors(&sun, &map, lit);
        assert_eq!(center, [1.0, 0.0, 0.0]);
        // Na borda esquerda do sol, a luz aumenta para a direita.
        let left_edge = light_sensors(&sun, &map, lit - vec2(400.0, 0.0));
        assert!(left_edge[1] > 0.5, "Lzx: {}", left_edge[1]);
        assert!(left_edge[2].abs() < 0.05, "Lzy: {}", left_edge[2]);
        // Na borda de baixo, a luz aumenta para cima (Lzy positivo).
        let bottom_edge = light_sensors(&sun, &map, lit + vec2(0.0, 400.0));
        assert!(bottom_edge[2] > 0.5, "Lzy: {}", bottom_edge[2]);
        // No escuro, tudo zero; com luz basal, só a intensidade sobe.
        assert_eq!(light_sensors(&sun, &map, vec2(10_000.0, 6_000.0)), [0.0, 0.0, 0.0]);
        let basal = SunSettings { basal: 0.2, ..sun };
        let dark = light_sensors(&basal, &map, vec2(10_000.0, 6_000.0));
        assert!((dark[0] - 0.2).abs() < 1e-6 && dark[1] == 0.0 && dark[2] == 0.0);
        // Sol desligado (intensidade 0): o pincel some do sensor.
        let off = SunSettings { intensity: 0.0, ..sun };
        assert_eq!(light_sensors(&off, &map, lit), [0.0, 0.0, 0.0]);
    }

    #[test]
    fn cells_feel_the_sun_where_they_are() {
        let mut world = World::new(31, 1);
        let lit = world.organisms[0].position;
        world.map.paint_sunlight(lit, 300.0, 1.0, 1.0, false);
        world.full_sensors = true;
        let still_water = FlowField::new(31).with_intensity(0.0);
        world.update_sensors(&still_water, 1_000.0, &mut NoopTickObserver);
        assert_eq!(world.organisms[0].sensors.light_intensity, 1.0);
        world.organisms[0].position = lit + vec2(300.0, 0.0);
        world.update_sensors(&still_water, 1_000.0, &mut NoopTickObserver);
        assert!(world.organisms[0].sensors.light_gradient_x < -0.5, "mais luz à esquerda");
    }

    #[test]
    fn pre_light_sensor_checkpoint_opens_the_light_slots() {
        let mut world = World::new(32, 1);
        // Genoma da topologia de 59 slots: Mb(27) -> I0(28) -> esquerda(47).
        let mut old = Genome::empty_with_default_sensor();
        old.write_record(0, 27, 28, 8, true);
        old.write_record(1, 28, 47, 8, true);
        world.organisms[0].genome = old;
        let mut bytes = Vec::new();
        world.write_checkpoint(&mut bytes).unwrap();
        let migrated = World::read_checkpoint_pre_light_sensor(&mut bytes.as_slice()).unwrap();
        use crate::simulation::brain::{INTERNAL_START, MEMBRANE_SENSOR_SLOT, MOTOR_START};
        let connections = migrated.organisms[0].genome.decode_connections();
        assert!(connections.iter().any(|c| c.source == MEMBRANE_SENSOR_SLOT && c.destination == INTERNAL_START));
        assert!(connections.iter().any(|c| c.source == INTERNAL_START && c.destination == MOTOR_START));
        // O formato atual não migra de novo.
        let mut current = Vec::new();
        migrated.write_checkpoint(&mut current).unwrap();
        let again = World::read_checkpoint(&mut current.as_slice()).unwrap();
        assert_eq!(again.organisms[0].genome.bytes(), migrated.organisms[0].genome.bytes());
    }

    #[test]
    fn effective_light_uses_basal_intensity_and_threshold() {
        let mut map = MapDefinition::empty();
        let lit = vec2(4_000.0, 3_000.0);
        map.paint_sunlight(lit, 400.0, 1.0, 1.0, false);
        let dark = vec2(10_000.0, 6_000.0);
        let default = SunSettings::default();
        assert_eq!(default.light(&map, lit), 1.0);
        assert_eq!(default.light(&map, dark), 0.0);
        assert!(!default.allows_reproduction(default.light(&map, dark)));
        let sun = SunSettings { basal: 0.02, intensity: 0.5, threshold: 0.0 };
        assert!((sun.light(&map, dark) - 0.02).abs() < 1e-6);
        assert!((sun.light(&map, lit) - (0.02 + 0.98 * 0.5)).abs() < 1e-6);
        assert!(sun.allows_reproduction(sun.light(&map, dark)));
        let strict = SunSettings { threshold: 0.1, ..sun };
        assert!(!strict.allows_reproduction(strict.light(&map, dark)));
        assert!(strict.allows_reproduction(strict.light(&map, lit)));
    }

    #[test]
    fn active_pull_is_listed_with_contact_point_between_the_cells() {
        let mut world = World::new(21, 2);
        world.organisms[0].energy = SIZE_GROWTH_ENERGY;
        world.organisms[1].energy = 60.0;
        world.organisms[0].position = vec2(1_000.0, 1_000.0);
        world.organisms[1].position = vec2(1_030.0, 1_000.0);
        world.organisms[0].motors.phagocytose = 1.0;
        let predator_radius = world.organisms[0].physical_radius();
        let prey_radius = world.organisms[1].physical_radius();

        world.apply_phagocytosis();

        assert_eq!(world.phagocytosis_pulls.len(), 1);
        let pull = world.phagocytosis_pulls[0];
        assert_eq!(pull.predator_id, world.organisms[0].id);
        assert_eq!(pull.prey_id, world.organisms[1].id);
        let expected_x = 1_000.0 + (30.0 + predator_radius - prey_radius) * 0.5;
        assert!((pull.contact.x - expected_x).abs() < 0.01);
        assert!(pull.force > 0.0);

        // Sem vantagem de raio, a tentativa não entra na lista.
        world.organisms[0].motors.phagocytose = 0.0;
        world.organisms[1].motors.phagocytose = 1.0;
        world.apply_phagocytosis();
        assert!(world.phagocytosis_pulls.is_empty());
    }

    #[test]
    fn contained_smaller_cell_is_consumed_by_phagocytosis() {
        let mut world = World::new(20, 2);
        world.organisms[0].energy = SIZE_GROWTH_ENERGY;
        world.organisms[1].energy = 60.0;
        world.organisms[0].position = vec2(1_000.0, 1_000.0);
        world.organisms[1].position = vec2(1_005.0, 1_000.0);
        world.organisms[0].motors.phagocytose = 1.0;

        let outcome = world.apply_phagocytosis();
        world.consume_phagocytosed(&outcome.capture_candidates, 3_000.0);

        assert_eq!(world.organisms.len(), 1);
        assert_eq!(world.deaths_total, 1);
        assert!(world.organisms[0].energy > SIZE_GROWTH_ENERGY);
    }

    /// V13.7.0: o valor da presa multiplica só o que o predador ganha.
    #[test]
    fn prey_value_scales_the_predator_gain() {
        let gain = |value: f32| {
            let mut world = World::new(20, 2);
            world.prey_value = value;
            world.organisms[0].energy = SIZE_GROWTH_ENERGY;
            world.organisms[1].energy = 60.0;
            world.organisms[0].position = vec2(1_000.0, 1_000.0);
            world.organisms[1].position = vec2(1_005.0, 1_000.0);
            world.organisms[0].motors.phagocytose = 1.0;
            let outcome = world.apply_phagocytosis();
            let (before, prey) = (world.organisms[0].energy, world.organisms[1].energy);
            world.consume_phagocytosed(&outcome.capture_candidates, 3_000.0);
            assert_eq!(world.organisms.len(), 1);
            (world.organisms[0].energy - before) / prey
        };
        for value in [0.0, 1.0, 2.0] {
            assert!((gain(value) - value).abs() < 1e-3);
        }
    }

    #[test]
    fn checkpoint_round_trip_preserves_world_and_brain_state() {
        let mut world = World::new(13, 2);
        world.tick = 456;
        world.organisms[0].energy = 83.5;
        let custom_wall = vec2(2_400.0, 1_200.0);
        world.map.paint_wall(custom_wall, true);
        let mut bytes = Vec::new();
        world.write_checkpoint(&mut bytes).unwrap();

        let restored = World::read_checkpoint(&mut bytes.as_slice()).unwrap();

        assert_eq!(restored.tick, 456);
        assert_eq!(restored.organisms.len(), world.organisms.len());
        assert_eq!(restored.food.len(), world.food.len());
        assert_eq!(restored.organisms[0].energy, 83.5);
        assert_eq!(
            restored.organisms[0].brain.internal_state(),
            world.organisms[0].brain.internal_state()
        );
        assert!(restored.map.is_wall(custom_wall));
    }

    #[test]
    fn amadeus_starts_one_random_cell_at_world_center() {
        let world = World::new_amadeus_with_map(771, MapDefinition::default());

        assert_eq!(world.organisms.len(), 1);
        assert_eq!(
            world.organisms[0].position,
            vec2(WORLD_WIDTH * 0.5, WORLD_HEIGHT * 0.5)
        );
    }

    #[test]
    fn validated_population_uses_only_genomes_from_the_saved_founder_pool() {
        let mut state = 61;
        let founders = vec![Genome::random(&mut state), Genome::random(&mut state)];
        let world = World::new_with_initial_population(
            62,
            7,
            MapDefinition::default(),
            InitialNeuralConfiguration::ValidatedV1,
            &founders,
        );

        assert_eq!(world.organisms.len(), 7);
        assert!(world.organisms.iter().all(|organism| {
            founders
                .iter()
                // V9.1.0 (A3): a longevidade do corpo é escrita no genoma.
                .any(|founder| {
                    let cut = crate::simulation::genome::LONGEVITY_OFFSET / 8;
                    founder.bytes()[..cut] == organism.genome.bytes()[..cut]
                })
        }));
    }

    #[test]
    fn validated_v2_founders_start_in_the_long_lifespan_band() {
        let world = World::new_with_initial_neural_configuration(
            91,
            16,
            MapDefinition::default(),
            InitialNeuralConfiguration::ValidatedV2,
        );

        assert!(world.organisms.iter().all(|organism| {
            (VALIDATED_V2_FOUNDER_LIFESPAN_MIN_TICKS..=VALIDATED_V2_FOUNDER_LIFESPAN_MAX_TICKS)
                .contains(&organism.maximum_age_ticks())
        }));
    }

    #[test]
    fn senescence_is_late_and_reaches_zero_at_the_age_limit() {
        let mut world = World::new(92, 1);
        let organism = &mut world.organisms[0];
        organism.longevity_gene = LongevityGene::from_age_ticks(10_000);

        organism.age_ticks = 5_000;
        assert!(organism.energy_efficiency() > 0.97);
        organism.age_ticks = 9_000;
        assert!(organism.energy_efficiency() < 0.60);
        organism.age_ticks = 10_000;
        assert_eq!(organism.energy_efficiency(), 0.0);
    }

    #[test]
    fn zero_current_does_not_move_phytoplankton() {
        let mut world = World::new(7, 0);
        let positions_before: Vec<Vec2> = world.food.iter().map(|food| food.position).collect();
        let still_water = FlowField::new(7).with_intensity(0.0);

        world.tick(
            &still_water,
            0.0,
            0.0,
            20_000,
            FOOD_ENERGY,
            DEFAULT_MENTAL_ENERGY_COST,
            MAX_ENERGY,
            MAX_ENERGY,
        );

        let positions_after: Vec<Vec2> = world.food.iter().map(|food| food.position).collect();
        assert_eq!(positions_before, positions_after);
    }

    #[test]
    fn manual_insertion_uses_the_selected_group_and_rejects_invalid_positions() {
        let mut world = World::new_with_map(78, 0, MapDefinition::empty());
        let position = vec2(1_000.0, 1_000.0);

        assert!(world.insert_organism_at(position, InitialNeuralConfiguration::MotorMinimum, &[]));
        assert_eq!(world.organisms.len(), 1);
        assert!(!world.insert_organism_at(position, InitialNeuralConfiguration::Classic, &[]));

        world.map.paint_wall(vec2(2_000.0, 2_000.0), true);
        assert!(!world.insert_organism_at(
            vec2(2_000.0, 2_000.0),
            InitialNeuralConfiguration::Classic,
            &[]
        ));
    }

    #[test]
    fn sunlight_extends_phytoplankton_life_without_making_it_immortal() {
        let mut map = MapDefinition::empty();
        map.set_sunlight_polygon(&[
            vec2(0.0, 0.0),
            vec2(3_000.0, 0.0),
            vec2(3_000.0, WORLD_HEIGHT),
            vec2(0.0, WORLD_HEIGHT),
        ]);
        let mut world = World::new_with_map(79, 0, map);
        world.food = vec![
            Phytoplankton::new(vec2(1_000.0, 1_000.0), 0),
            Phytoplankton::new(vec2(6_000.0, 1_000.0), 0),
        ];

        world.tick(
            &FlowField::new(79).with_intensity(0.0),
            0.0,
            0.0,
            1,
            FOOD_ENERGY,
            DEFAULT_MENTAL_ENERGY_COST,
            MAX_ENERGY,
            MAX_ENERGY,
        );

        assert_eq!(world.food.len(), 1);
        assert_eq!(world.food[0].position, vec2(1_000.0, 1_000.0));
        // V9.4.0: no sol o relógio anda 1/2 por tick (vida 1 → 2 no sol).
        assert_eq!(world.food[0].age_ticks, 0);

        world.tick(
            &FlowField::new(79).with_intensity(0.0),
            0.0,
            0.0,
            1,
            FOOD_ENERGY,
            DEFAULT_MENTAL_ENERGY_COST,
            MAX_ENERGY,
            MAX_ENERGY,
        );

        assert!(world.food.is_empty());
    }

    #[test]
    fn sunlit_phytoplankton_reproduces_with_a_local_density_cap() {
        let mut map = MapDefinition::empty();
        map.set_sunlight_polygon(&[
            Vec2::ZERO,
            vec2(WORLD_WIDTH, 0.0),
            vec2(WORLD_WIDTH, WORLD_HEIGHT),
            vec2(0.0, WORLD_HEIGHT),
        ]);
        let mut world = World::new_with_map(80, 0, map);
        world.food = vec![Phytoplankton::new(vec2(1_000.0, 1_000.0), 0)];

        // V6.0.1: o fito engorda pela luz e se divide no limite do estoque.
        for _ in 0..12_000 {
            world.reproduce_sunlit_phytoplankton();
        }

        assert!(world.food.len() > 1);
        assert!(
            world
                .food
                .iter()
                .all(|food| world.map.sunlight_intensity(food.position) > 0.0)
        );
    }

    #[test]
    fn zero_phytoplankton_reproduction_rate_disables_sunlit_duplication() {
        let mut map = MapDefinition::empty();
        map.set_sunlight_polygon(&[
            Vec2::ZERO,
            vec2(WORLD_WIDTH, 0.0),
            vec2(WORLD_WIDTH, WORLD_HEIGHT),
            vec2(0.0, WORLD_HEIGHT),
        ]);
        let mut world = World::new_with_map(81, 0, map);
        world.food = vec![Phytoplankton::new(vec2(1_000.0, 1_000.0), 0)];
        world.set_phytoplankton_reproduction_rate(0.0);

        for _ in 0..600 {
            world.reproduce_sunlit_phytoplankton();
        }

        assert_eq!(world.food.len(), 1);
    }

    #[test]
    fn v13_3_inserted_phyto_keeps_genes_and_counts_projected_vs_lived() {
        let mut world = World::new_with_map(91, 0, MapDefinition::empty());
        world.set_phytoplankton_genetics(DEFAULT_PHYTOPLANKTON_STOCK_LIMIT, 0.0);
        world.food.clear();
        let genome = 0x3F_01_07_1F; // estoque 5, membrana 3, coesão 1, longevidade 6
        assert!(world.insert_phytoplankton_with_genome_at(vec2(800.0, 800.0), Some(genome)));
        let id = world.food.last().unwrap().id;
        let flow = FlowField::new(5).with_intensity(0.0);
        world.tick(&flow, 0.0, 0.0, 40, FOOD_ENERGY, DEFAULT_MENTAL_ENERGY_COST, MAX_ENERGY, 5_000.0);
        let report = world.phytoplankton_report(id).expect("fito vivo");
        assert_eq!(report.genes, [5, 3, 1, 6]);
        assert!(report.projected_life > 0.0, "projeção feita no primeiro tick");
        assert_eq!(world.nearest_phytoplankton(vec2(801.0, 801.0), 30.0), Some(id));
        for _ in 0..400 {
            world.tick(&flow, 0.0, 0.0, 40, FOOD_ENERGY, DEFAULT_MENTAL_ENERGY_COST, MAX_ENERGY, 5_000.0);
        }
        let deaths: f64 = world.phyto_life.cells.iter().flat_map(|c| c.iter()).map(|cell| cell[0]).sum();
        assert!(deaths >= 1.0, "a morte entra no projetado × vivido");
    }

    #[test]
    fn phytoplankton_divides_at_the_stock_limit_and_children_inherit_the_genome() {
        let mut map = MapDefinition::empty();
        map.set_sunlight_polygon(&[
            Vec2::ZERO,
            vec2(WORLD_WIDTH, 0.0),
            vec2(WORLD_WIDTH, WORLD_HEIGHT),
            vec2(0.0, WORLD_HEIGHT),
        ]);
        let mut world = World::new_with_map(82, 0, map);
        world.set_phytoplankton_genetics(DEFAULT_PHYTOPLANKTON_STOCK_LIMIT, 0.0);
        let mut parent = Phytoplankton::new(vec2(1_000.0, 1_000.0), 0);
        parent.genome = 0x00_00_00_FF; // só estoque
        parent.stock = DEFAULT_PHYTOPLANKTON_STOCK_LIMIT - 0.001;
        world.food = vec![parent];
        let mut ticks = 0;
        while world.food.len() == 1 && ticks < 50 {
            world.reproduce_sunlit_phytoplankton();
            ticks += 1;
        }
        assert_eq!(world.food.len(), 2);
        assert_eq!(world.food[1].genome, parent.genome, "sem flip, o filho é igual");
        let total = world.food[0].stock + world.food[1].stock;
        assert!((total - DEFAULT_PHYTOPLANKTON_STOCK_LIMIT).abs() < 1e-3);
        assert!((world.food[0].stock - world.food[1].stock).abs() < 1e-6);
    }

    #[test]
    fn phytoplankton_genes_split_the_energy_and_set_the_lifespan() {
        let mut particle = Phytoplankton::new(Vec2::ZERO, 0);
        let [stock, membrane, cohesion] = particle.channel_fractions();
        assert!((stock - membrane).abs() < 1e-6 && (membrane - cohesion).abs() < 1e-6);
        particle.genome = 0xFF_00_00_FF;
        assert!(particle.channel_fractions()[0] > 0.8);
        assert_eq!(particle.lifespan_factor(), 1.0);
        particle.genome = 0x00_00_00_00;
        assert!((particle.lifespan_factor() - 0.4).abs() < 1e-6);
        let mut state = 7_u64;
        let flipped = mutate_phytoplankton_genome(0, 1.0, &mut state);
        assert_eq!(flipped, u32::MAX);
        assert_eq!(mutate_phytoplankton_genome(0x1234_5678, 0.0, &mut state), 0x1234_5678);
    }

    /// Molas de um tick, aplicadas direto (no tick elas vão junto com a corrente).
    fn settle(world: &mut World) {
        world.apply_phytoplankton_colony_forces();
        for particle in &mut world.food {
            particle.position += particle.push;
            particle.push = Vec2::ZERO;
        }
    }

    fn linked_pair(world: &mut World, distance: f32, colonies: (u32, u32), linked: bool) {
        let mut a = Phytoplankton::new(vec2(3_000.0, 3_000.0), 0);
        let mut b = Phytoplankton::new(vec2(3_000.0 + distance, 3_000.0), 0);
        a.id = 1;
        b.id = 2;
        a.colony = colonies.0;
        b.colony = colonies.1;
        if linked {
            a.add_link(2);
            b.add_link(1);
        }
        world.food = vec![a, b];
        world.next_phyto_id = 3;
        // Testes da V6.0.3/V6.0.4 usam um par: regras antigas da membrana.
        world.set_membrane_rules(1.0, 0.01, 5_000.0);
        world.next_colony_id = 10;
    }

    #[test]
    fn linked_phytoplankton_spring_back_to_the_spacing() {
        let mut world = World::new_with_map(90, 0, MapDefinition::empty());
        linked_pair(&mut world, PHYTOPLANKTON_SPACING * 1.4, (1, 1), true);
        for _ in 0..400 {
            settle(&mut world);
        }
        let distance = world.food[0].position.distance(world.food[1].position);
        assert!((distance - PHYTOPLANKTON_SPACING).abs() < 2.0, "distância {distance}");
        assert!(world.food[0].is_linked_to(2));
    }

    #[test]
    fn stretched_link_breaks_and_the_colony_splits() {
        let mut world = World::new_with_map(91, 0, MapDefinition::empty());
        linked_pair(&mut world, PHYTOPLANKTON_SPACING * 4.0, (1, 1), true);
        world.apply_phytoplankton_colony_forces();
        world.update_phytoplankton_colonies();
        assert!(!world.food[0].is_linked_to(2));
        assert_ne!(world.food[0].colony, world.food[1].colony, "fissão: viram duas colônias");
    }

    #[test]
    fn different_colonies_touch_but_never_link() {
        let mut world = World::new_with_map(92, 0, MapDefinition::empty());
        linked_pair(&mut world, PHYTOPLANKTON_SPACING * 0.9, (1, 2), false);
        for _ in 0..50 {
            settle(&mut world);
        }
        assert!(!world.food[0].is_linked_to(2));
        assert!(world.food[0].position.distance(world.food[1].position) > PHYTOPLANKTON_SPACING);
    }

    #[test]
    fn same_colony_neighbours_link_when_they_touch() {
        let mut world = World::new_with_map(93, 0, MapDefinition::empty());
        linked_pair(&mut world, PHYTOPLANKTON_SPACING * 1.1, (1, 1), false);
        world.apply_phytoplankton_colony_forces();
        assert!(world.food[0].is_linked_to(2) && world.food[1].is_linked_to(1));
    }

    #[test]
    fn child_is_born_touching_and_linked_to_the_mother() {
        let mut map = MapDefinition::empty();
        map.set_sunlight_polygon(&[
            Vec2::ZERO,
            vec2(WORLD_WIDTH, 0.0),
            vec2(WORLD_WIDTH, WORLD_HEIGHT),
            vec2(0.0, WORLD_HEIGHT),
        ]);
        let mut world = World::new_with_map(94, 0, map);
        let mut mother = Phytoplankton::new(vec2(2_000.0, 2_000.0), 0);
        mother.genome = 0x00_00_00_FF;
        mother.stock = DEFAULT_PHYTOPLANKTON_STOCK_LIMIT - 0.001;
        world.food = vec![mother];
        for _ in 0..20 {
            if world.food.len() > 1 {
                break;
            }
            world.reproduce_sunlit_phytoplankton();
        }
        assert_eq!(world.food.len(), 2);
        let (m, c) = (world.food[0], world.food[1]);
        assert_eq!(m.colony, c.colony);
        assert!(m.is_linked_to(c.id) && c.is_linked_to(m.id));
        assert!((m.position.distance(c.position) - PHYTOPLANKTON_SPACING).abs() < 1.0);
    }

    #[test]
    fn checkpoint_keeps_links_and_colonies() {
        let mut world = World::new_with_map(95, 0, MapDefinition::empty());
        linked_pair(&mut world, PHYTOPLANKTON_SPACING, (7, 7), true);
        world.food[0].cohesion = 3.5;
        let mut bytes = Vec::new();
        world.write_checkpoint(&mut bytes).unwrap();
        let restored = World::read_checkpoint(&mut bytes.as_slice()).unwrap();
        assert_eq!(restored.food[0].colony, 7);
        assert!(restored.food[0].is_linked_to(2));
        assert_eq!(restored.food[0].cohesion, 3.5);
    }

    fn membrane_thickness_for(reserve: f32) -> f32 {
        let mut world = World::new_with_map(96, 0, MapDefinition::empty());
        linked_pair(&mut world, PHYTOPLANKTON_SPACING, (1, 1), true);
        world.food[0].membrane_share = reserve;
        world.colony_relabel_now = true;
        world.phytoplankton_colony_sources();
        world.phyto_scratch.slot_thickness[world.food[0].slot as usize]
    }

    #[test]
    fn membrane_gets_thicker_with_diminishing_returns() {
        let small = membrane_thickness_for(50.0);
        let large = membrane_thickness_for(200.0);
        let huge = membrane_thickness_for(2_000.0);
        assert!(small > 0.0 && large > small && huge > large);
        assert!(large < 4.0 * small, "4× a energia rende menos que 4× a grossura");
        // Rendimento por energia cai: de 200 para 2.000 rende menos por unidade.
        assert!((huge - large) / 1_800.0 < (large - small) / 150.0);
    }

    #[test]
    fn border_node_regenerates_paying_from_its_share() {
        let mut world = World::new_with_map(97, 0, MapDefinition::empty());
        linked_pair(&mut world, PHYTOPLANKTON_SPACING, (1, 1), true);
        world.set_membrane_settings(DEFAULT_MEMBRANE_KNEE, 0.0, 0.5, 0.0);
        world.food[0].membrane_share = 500.0;
        world.food[1].membrane_share = 500.0;
        world.colony_relabel_now = true;
        world.phytoplankton_colony_sources();
        let after_first = world.food[0].membrane;
        let share_after = world.food[0].membrane_share;
        assert!((after_first - 0.5).abs() < 1e-4, "sobe a regeneração por tick");
        assert!(share_after < 500.0, "paga com a própria parte da reserva");
        for _ in 0..10_000 {
            world.phytoplankton_colony_sources();
        }
        let target = world.phyto_scratch.slot_thickness[world.food[0].slot as usize];
        assert!((world.food[0].membrane - target).abs() < 1.0);
    }

    #[test]
    fn checkpoint_keeps_the_membrane() {
        let mut world = World::new_with_map(98, 0, MapDefinition::empty());
        linked_pair(&mut world, PHYTOPLANKTON_SPACING, (3, 3), true);
        world.food[0].membrane_share = 12.5;
        world.food[0].membrane = 77.0;
        let mut bytes = Vec::new();
        world.write_checkpoint(&mut bytes).unwrap();
        let restored = World::read_checkpoint(&mut bytes.as_slice()).unwrap();
        assert_eq!(restored.food[0].membrane_share, 12.5);
        assert_eq!(restored.food[0].membrane, 77.0);
    }

    fn cell_against_membrane(burn: f32) -> World {
        let mut world = World::new_with_map(99, 1, MapDefinition::empty());
        linked_pair(&mut world, PHYTOPLANKTON_SPACING, (1, 1), true);
        for particle in &mut world.food {
            particle.membrane = 200.0;
            particle.node = true;
            particle.cohesion = 40.0;
            particle.genome = 0x00_FF_00_00; // coesão alta: borda rígida
        }
        let organism = &mut world.organisms[0];
        organism.energy = 5_000.0;
        let radius = organism.physical_radius();
        organism.position = world.food[0].position - vec2(0.0, radius + MEMBRANE_REACH * 0.5);
        organism.motors.burn = burn;
        world
    }

    #[test]
    fn membrane_blocks_feeding_and_is_sensed() {
        let mut world = cell_against_membrane(0.0);
        assert!(world.food[0].shielded(world.membrane_block));
        world.apply_membrane_contacts();
        assert!(world.organisms[0].sensors.membrane_contact > 0.0, "sente a membrana");
        assert!(world.organisms[0].external_force.length() > 0.0, "a membrana empurra de volta");
    }

    #[test]
    fn small_colony_has_no_membrane_and_thickness_has_a_ceiling() {
        let mut world = World::new_with_map(97, 0, MapDefinition::empty());
        linked_pair(&mut world, PHYTOPLANKTON_SPACING, (5, 5), true);
        world.set_membrane_rules(3.0, 6.0, 40.0);
        for particle in &mut world.food {
            particle.membrane_share = 5_000.0;
            particle.membrane = 30.0;
        }
        world.colony_relabel_now = true;
        world.phytoplankton_colony_sources();
        assert!(world.food.iter().all(|p| p.membrane == 0.0), "par não tem membrana");
        world.set_membrane_rules(2.0, 6.0, 40.0);
        world.membrane_regen = 1_000.0;
        world.phytoplankton_colony_sources();
        assert!(world.food.iter().all(|p| p.membrane <= 40.0 + 1e-3 && p.membrane > 39.0), "grossura vai até o teto");
    }

    #[test]
    fn warmup_holds_founders_until_there_is_phytoplankton() {
        let mut world = World::new_with_map(96, 0, MapDefinition::default());
        let founders = vec![Genome::baseline(); 5];
        world.hold_founders(founders, 60);
        assert!(world.warming_up());
        assert!(world.organisms.is_empty());
        let flow = FlowField::new(96);
        for _ in 0..20_000 {
            world.tick(&flow, 0.12, 0.12, 600, 50.0, 0.0025, 120.0, 5_000.0);
            if !world.warming_up() {
                break;
            }
        }
        assert!(!world.warming_up(), "o fito cresce e os fundadores entram");
        assert_eq!(world.organisms.len(), 5);
        assert!(world.founders_released_at.is_some());
    }

    #[test]
    fn thin_membrane_does_not_block() {
        let mut world = cell_against_membrane(0.0);
        world.set_membrane_rules(1.0, 6.0, 5_000.0);
        for particle in &mut world.food {
            particle.membrane = 5.0;
        }
        assert!(!world.food[0].shielded(world.membrane_block));
        world.apply_membrane_contacts();
        assert_eq!(world.organisms[0].sensors.membrane_contact, 0.0, "membrana fina não segura");
    }

    #[test]
    fn burn_motor_spends_energy_and_thins_the_membrane() {
        let mut world = cell_against_membrane(1.0);
        let energy = world.organisms[0].energy;
        world.apply_membrane_contacts();
        assert!(world.organisms[0].energy < energy, "queimar custa energia");
        assert!(world.food[0].membrane < 200.0, "o trecho afina");
        assert!(world.ledger.burn > 0.0, "o livro-caixa conta a queima");
        let mut idle = cell_against_membrane(0.0);
        idle.apply_membrane_contacts();
        assert_eq!(idle.food[0].membrane, 200.0, "sem o motor, só encosta");
    }

    fn biomass_tick(world: &mut World) {
        let flow = FlowField::new(5).with_intensity(0.0);
        world.tick(&flow, 0.0, 0.0, 600, FOOD_ENERGY, DEFAULT_MENTAL_ENERGY_COST, MAX_ENERGY, 5_000.0);
    }

    #[test]
    fn old_cell_leaves_biomass_and_starved_cell_leaves_nothing() {
        let mut world = World::new(91, 2);
        world.food.clear();
        world.organisms[0].energy = 800.0;
        world.organisms[0].age_ticks = world.organisms[0].maximum_age_ticks();
        world.organisms[1].energy = -1.0;
        biomass_tick(&mut world);
        assert!(world.organisms.is_empty());
        let total: f32 = world.biomass.iter().map(|item| item.energy).sum();
        let died_with = world.ledger.death_age as f32;
        assert!(died_with > 0.0);
        assert!((total - died_with * 0.7).abs() < 0.01, "70% da energia de quem morreu de velhice");
        assert!((world.biomass_ledger.from_cells as f32 - total).abs() < 0.01);
    }

    fn dying_pair(world: &mut World) {
        let mut a = Phytoplankton::new(vec2(600.0, 600.0), 0);
        a.id = 1;
        a.colony = 9;
        a.stock = 40.0;
        a.membrane_share = 6.0;
        a.cohesion = 4.0;
        a.age_ticks = u32::MAX - 1;
        a.add_link(2);
        let mut b = Phytoplankton::new(vec2(636.0, 600.0), 0);
        b.id = 2;
        b.colony = 9;
        b.add_link(1);
        world.food = vec![a, b];
        world.next_phyto_id = 3;
        world.membrane_regen = 0.0;
    }

    #[test]
    fn expired_phyto_in_a_membrane_colony_leaves_trapped_biomass() {
        let mut world = World::new(92, 0);
        dying_pair(&mut world);
        // Colônia de 2 já forma membrana com estas regras.
        world.set_membrane_rules(1.0, 0.01, 5_000.0);
        biomass_tick(&mut world);
        let trapped: Vec<_> = world.biomass.iter().filter(|item| item.colony != 0).collect();
        assert_eq!(world.biomass.len(), 1);
        assert_eq!(trapped.len(), 1, "fica presa na colônia com membrana");
        assert!((world.biomass[0].energy - 50.0 * 0.7).abs() < 1.0);
    }

    #[test]
    fn v9_colony_without_membrane_does_not_hold_biomass() {
        let mut world = World::new(92, 0);
        dying_pair(&mut world);
        // Colônia de 2 com mínimo de 8: sem membrana.
        world.set_membrane_rules(8.0, 6.0, 5_000.0);
        biomass_tick(&mut world);
        assert_eq!(world.biomass.len(), 1);
        assert_eq!(world.biomass[0].colony, 0, "sem membrana a biomassa fica solta");
    }

    #[test]
    fn v9_red_phyto_digests_trapped_biomass_and_feeds_the_whole_colony() {
        let mut world = World::new_with_map(95, 0, MapDefinition::empty());
        let mut red = Phytoplankton::new(vec2(600.0, 600.0), 0);
        red.id = 1;
        red.colony = 9;
        red.red = true;
        red.stock = 10.0;
        red.colony_membrane = 20.0;
        red.add_link(2);
        red.add_link(3);
        let mut left = Phytoplankton::new(vec2(564.0, 600.0), 0);
        left.id = 2;
        left.colony = 9;
        left.colony_membrane = 20.0;
        left.add_link(1);
        let mut right = Phytoplankton::new(vec2(636.0, 600.0), 0);
        right.id = 3;
        right.colony = 9;
        right.colony_membrane = 20.0;
        right.add_link(1);
        let mut stranger = Phytoplankton::new(vec2(900.0, 600.0), 0);
        stranger.id = 4;
        stranger.colony = 9;
        stranger.colony_membrane = 20.0;
        world.food = vec![red, left, right, stranger];
        world.next_phyto_id = 5;
        world.biomass = vec![Biomass { position: vec2(600.0, 600.0), energy: 100.0, colony: 9 }];
        let mut settings = world.biomass_settings;
        settings.red_consumption = 1.0;
        world.set_biomass_settings(settings);
        world.feed_red_phytoplankton();
        assert!((world.biomass[0].energy - 99.0).abs() < 1e-4, "digere 1 por tick");
        // Fica com 10% e paga 10% de manutenção: o estoque não muda.
        assert!((world.food[0].stock - 10.0).abs() < 1e-4);
        let received = |p: &Phytoplankton| p.stock + p.membrane_share + p.cohesion;
        // V9.4.0: os 90% vão para a colônia inteira (3 fitos além dele).
        for k in 1..4 {
            assert!((received(&world.food[k]) - 0.3).abs() < 1e-4, "um terço de 90%");
        }
        assert!((world.biomass_ledger.red_digested - 1.0).abs() < 1e-6);
    }

    #[test]
    fn v9_4_loose_biomass_decays_and_trapped_does_not() {
        let mut world = World::new_with_map(96, 0, MapDefinition::empty());
        world.biomass = vec![
            Biomass { position: vec2(600.0, 600.0), energy: 100.0, colony: 0 },
            Biomass { position: vec2(3000.0, 3000.0), energy: 100.0, colony: 7 },
        ];
        let mut settings = world.biomass_settings;
        settings.decay = 0.01;
        settings.gravity = 0.0;
        world.set_biomass_settings(settings);
        // Fora do tick lento: a colônia 7 (sem fitos) ainda não solta a reserva.
        world.tick = 1;
        let flow = FlowField::new(17).with_intensity(0.0);
        world.move_biomass(&flow);
        let loose = world.biomass.iter().find(|item| item.colony == 0).unwrap();
        assert!((loose.energy - 99.0).abs() < 1e-3, "solta perde 1%");
        assert!((world.biomass_ledger.decayed - 1.0).abs() < 1e-3);
    }

    #[test]
    fn v9_4_loose_biomass_touching_a_membrane_is_absorbed() {
        let mut world = World::new_with_map(97, 0, MapDefinition::empty());
        let mut node = Phytoplankton::new(vec2(600.0, 600.0), 0);
        node.id = 1;
        node.colony = 5;
        node.colony_membrane = 30.0;
        node.membrane = 30.0;
        node.add_link(2);
        let mut other = Phytoplankton::new(vec2(636.0, 600.0), 0);
        other.id = 2;
        other.colony = 5;
        other.colony_membrane = 30.0;
        other.add_link(1);
        world.food = vec![node, other];
        world.biomass = vec![
            Biomass { position: vec2(600.0, 630.0), energy: 10.0, colony: 0 },
            Biomass { position: vec2(600.0, 1600.0), energy: 10.0, colony: 0 },
        ];
        world.absorb_biomass_touching_membranes();
        assert_eq!(world.biomass[0].colony, 5, "encostou: vai para a reserva");
        assert_eq!(world.biomass[1].colony, 0, "longe: continua solta");
    }

    #[test]
    fn v9_5_colony_report_counts_members_and_reserve_and_split_keeps_parent() {
        let mut world = World::new_with_map(97, 0, MapDefinition::empty());
        world.food.clear();
        world.biomass.clear();
        world.tick = 500;
        let mut a = Phytoplankton::new(vec2(1_000.0, 1_000.0), 10);
        let mut b = Phytoplankton::new(vec2(1_036.0, 1_000.0), 10);
        a.id = 1;
        b.id = 2;
        a.colony = 7;
        b.colony = 7;
        a.add_link(2);
        b.add_link(1);
        a.red = true;
        world.food = vec![a, b];
        world.next_phyto_id = 3;
        world.next_colony_id = 8;
        world.biomass.push(Biomass { position: vec2(1_018.0, 1_000.0), energy: 40.0, colony: 7 });
        let report = world.colony_report(7).expect("colônia existe");
        assert_eq!(report.size, 2);
        assert_eq!(report.reds, 1);
        assert_eq!(report.reserve, 40.0);
        assert!((report.center.x - 1_018.0).abs() < 1e-3);
        assert_eq!(world.colony_summaries(1)[0].id, 7);
        // Rompe a ligação: o pedaço novo nasce agora, filho da 7.
        world.food[0].remove_link(2);
        world.food[1].remove_link(1);
        world.colony_dirty = true;
        world.update_phytoplankton_colonies();
        let fresh = world.food.iter().map(|p| p.colony).find(|&c| c != 7).expect("pedaço novo");
        assert_eq!(world.colony_birth(fresh), Some((500, 7)));
        assert!(world.colony_report(12_345).is_none());
    }

    #[test]
    fn v9_4_cutting_the_sun_does_not_kill_old_phyto_at_once() {
        let mut map = MapDefinition::empty();
        let spot = vec2(4_000.0, 3_000.0);
        map.paint_sunlight(spot, 800.0, 1.0, 1.0, false);
        let mut table = LightTable::default();
        let sun = SunSettings { basal: 0.0, intensity: 1.0, threshold: 0.0 };
        table.ensure(&map, &sun, 1_000, 0.01);
        let mut particle = Phytoplankton::new(spot, 0);
        particle.genome = u32::MAX; // gene de longevidade cheio (100%)
        // No sol pleno o relógio anda 1/1,5 por tick.
        assert!((table.aging(&map, spot) - 1.0 / 1.5).abs() < 1e-3);
        particle.age_ticks = 990;
        assert!(!table.expired(&map, &particle));
        // Corta o sol: a vida máxima não muda, só o ritmo do relógio.
        let dark = SunSettings { intensity: 0.0, ..sun };
        table.ensure(&map, &dark, 1_000, 0.01);
        assert!(!table.expired(&map, &particle), "ninguém morre na hora do corte");
        assert_eq!(table.aging(&map, spot), 1.0);
    }

    #[test]
    fn v9_4_starving_phyto_dies_and_leaves_nothing() {
        let mut world = World::new_with_map(98, 0, MapDefinition::empty());
        let mut hungry = Phytoplankton::new(vec2(600.0, 600.0), 500);
        hungry.id = 1;
        hungry.stock = 0.01;
        hungry.membrane_share = 5.0;
        world.food = vec![hungry];
        world.next_phyto_id = 2;
        world.set_phytoplankton_metabolism(0.02);
        biomass_tick(&mut world);
        assert!(world.food.is_empty(), "estoque abaixo de zero: morre de fome");
        assert!(world.biomass.is_empty(), "morte por fome não deixa biomassa");
    }

    #[test]
    fn v9_red_phyto_starves_without_biomass_and_never_divides() {
        let mut world = World::new_with_map(95, 0, MapDefinition::empty());
        let mut red = Phytoplankton::new(vec2(600.0, 600.0), 500);
        red.id = 1;
        red.colony = 9;
        red.red = true;
        red.stock = 0.02;
        red.colony_membrane = 20.0;
        world.food = vec![red];
        world.next_phyto_id = 2;
        world.feed_red_phytoplankton();
        assert!(world.food[0].stock <= 0.0, "sem biomassa o estoque acaba");
        biomass_tick(&mut world);
        assert!(world.food.iter().all(|p| !p.red), "o vermelho sem estoque morre");
    }

    #[test]
    fn v9_red_flag_survives_a_checkpoint() {
        let mut world = World::new(94, 0);
        let mut red = Phytoplankton::new(vec2(500.0, 500.0), 0);
        red.red = true;
        red.id = 1;
        red.add_link(2);
        world.food = vec![red];
        let mut bytes = Vec::new();
        world.write_checkpoint(&mut bytes).unwrap();
        let restored = World::read_checkpoint(&mut bytes.as_slice()).unwrap();
        assert!(restored.food[0].red);
        assert_eq!(restored.food[0].link_count, 1);
    }

    #[test]
    fn v9_standing_membrane_blocks_even_a_thin_patch_until_it_is_burned() {
        let mut world = cell_against_membrane(0.0);
        world.set_membrane_rules(1.0, 6.0, 5_000.0);
        for particle in &mut world.food {
            particle.membrane = 2.0;
            particle.colony_membrane = 30.0;
        }
        assert!(world.food[0].shielded(world.membrane_block), "membrana de pé segura o trecho fino");
        world.apply_membrane_contacts();
        assert!(world.organisms[0].sensors.membrane_contact > 0.0);
        // Queimar abre a passagem (mesma cena, agora com o motor ligado).
        let mut burning = cell_against_membrane(1.0);
        burning.set_membrane_rules(1.0, 6.0, 5_000.0);
        for particle in &mut burning.food {
            particle.membrane = 2.0;
            particle.colony_membrane = 30.0;
        }
        burning.apply_membrane_contacts();
        assert!(burning.food.iter().any(|p| p.breached), "o trecho queimado abre");
        // V9.5.2: o rompimento é contado.
        assert!(burning.membrane_breaches_total > 0);
        assert!(burning.membrane_open_now().0 > 0);
        assert!(burning.food.iter().any(|p| !p.shielded(burning.membrane_block)));
    }

    #[test]
    fn cell_eats_biomass_by_contact_up_to_the_cap() {
        let mut world = World::new(93, 1);
        world.food.clear();
        let position = world.organisms[0].position;
        world.organisms[0].energy = 4_990.0;
        world.biomass = vec![Biomass { position: position + vec2(10.0, 0.0), energy: 500.0, colony: 0 }];
        world.feed_on_biomass(5_000.0);
        assert!((world.organisms[0].energy - 5_000.0).abs() < 0.01, "só até o teto");
        assert!((world.biomass[0].energy - 490.0).abs() < 0.01);
        assert!((world.ledger.biomass - 10.0).abs() < 0.01);
        world.organisms[0].energy = 1_000.0;
        let far = Biomass { position: position + vec2(400.0, 0.0), energy: 500.0, colony: 0 };
        world.biomass = vec![far];
        world.feed_on_biomass(5_000.0);
        assert_eq!(world.biomass[0].energy, 500.0, "sem encostar não come");
    }

    #[test]
    fn biomass_survives_a_checkpoint_round_trip_and_ledgers_close() {
        let mut world = World::new(94, 0);
        world.biomass = vec![
            Biomass { position: vec2(300.0, 300.0), energy: 120.0, colony: 0 },
            Biomass { position: vec2(900.0, 300.0), energy: 35.0, colony: 4 },
        ];
        let mut bytes = Vec::new();
        world.write_checkpoint(&mut bytes).unwrap();
        let restored = World::read_checkpoint(&mut bytes.as_slice()).unwrap();
        assert_eq!(restored.biomass, world.biomass);
        assert!((restored.biomass_ledger.opening - 155.0).abs() < 1e-6);
        let mut running = World::new(95, 20);
        for _ in 0..300 {
            biomass_tick(&mut running);
        }
        let stored: f64 = running.biomass.iter().map(|item| item.energy as f64).sum();
        assert!((running.biomass_ledger.balance() - stored).abs() < 0.05 * (1.0 + stored));
        let cells: f64 = running.organisms.iter().map(|organism| organism.energy as f64).sum();
        assert!((running.ledger.balance() - cells).abs() < 0.05 * (1.0 + cells));
    }

    #[test]
    fn fatigue_rises_with_continuous_use_and_recovers() {
        let mut fatigue = 0.0;
        for _ in 0..100 {
            fatigue = next_fatigue(fatigue, 1.0);
        }
        assert!(fatigue > 0.99, "100 ticks seguidos enchem a fadiga");
        assert!((fatigue_multiplier(DEFAULT_FATIGUE_GAIN, fatigue) - 5.0).abs() < 0.05);
        for _ in 0..200 {
            fatigue = next_fatigue(fatigue, 0.0);
        }
        assert!(fatigue < 1e-4, "200 ticks parado zeram a fadiga");
    }

    #[test]
    fn burn_threshold_now_lives_in_the_neuron() {
        // V9.1.0 (A2): sem limiar fixo no mundo; o motor já chega aqui
        // filtrado pelo limiar do próprio neurônio. Ativação 0,3 queima.
        let mut world = cell_against_membrane(0.3);
        let before = world.organisms[0].energy;
        world.apply_membrane_contacts();
        assert!(world.organisms[0].energy < before, "queimar custa");
        assert!(world.food[0].membrane < 200.0, "e queima");
        let mut legacy = cell_against_membrane(0.3);
        legacy.set_decision_costs(DecisionCosts::legacy());
        legacy.apply_membrane_contacts();
        assert!(legacy.food[0].membrane < 200.0, "na regra antiga queima com qualquer ativação");
    }

    #[test]
    fn checkpoint_keeps_motor_fatigue() {
        let mut world = World::new(13, 2);
        world.organisms[0].burn_fatigue = 0.4;
        world.organisms[1].phagocytosis_fatigue = 0.7;
        let mut bytes = Vec::new();
        world.write_checkpoint(&mut bytes).unwrap();
        let restored = World::read_checkpoint(&mut bytes.as_slice()).unwrap();
        assert_eq!(restored.organisms[0].burn_fatigue, 0.4);
        assert_eq!(restored.organisms[1].phagocytosis_fatigue, 0.7);
    }

    #[test]
    fn chemical_and_organ_masks_cover_the_right_slots() {
        assert_eq!(SENSOR_ORGAN_MASK.count_ones(), 27, "31 sensores menos os 4 de visão");
        assert_eq!(SENSOR_ORGAN_MASK & SENSOR_LIGHT, SENSOR_LIGHT, "a claridade paga órgão");
        assert_eq!(SENSOR_LIGHT & CHEMICAL_SENSOR_MASK, 0, "a claridade não é química");
        assert_eq!(CHEMICAL_SENSOR_MASK.count_ones(), 15, "PG, P1–P3 (12) e PF (3)");
        assert_eq!(SENSOR_ORGAN_MASK & CHEMICAL_SENSOR_MASK, CHEMICAL_SENSOR_MASK);
    }

    #[test]
    fn behavior_stats_count_burn_with_target_only() {
        let mut world = cell_against_membrane(0.8);
        world.apply_membrane_contacts();
        let effective = world.behavior.effective[BEHAVIOR_BURN];
        assert!((effective - 0.8).abs() < 1e-6, "queima com membrana encostada conta como efetiva");
        let mut stats = BehaviorStats::default();
        stats.record(&world.organisms[0]);
        assert_eq!(stats.cell_ticks, 1.0);
        assert!((stats.activation[BEHAVIOR_BURN] - 0.8).abs() < 1e-6);
        assert_eq!(stats.active[BEHAVIOR_BURN], 1.0);
    }

    #[test]
    fn checkpoint_keeps_phytoplankton_stock_and_genome() {
        let mut world = World::new(83, 2);
        world.food = vec![Phytoplankton { position: vec2(500.0, 500.0), age_ticks: 3, stock: 41.5, genome: 0xDEAD_BEEF, ..Phytoplankton::new(Vec2::ZERO, 0) }];
        let mut bytes = Vec::new();
        world.write_checkpoint(&mut bytes).unwrap();
        let restored = World::read_checkpoint(&mut bytes.as_slice()).unwrap();
        assert_eq!(restored.food[0].genome, 0xDEAD_BEEF);
        assert_eq!(restored.food[0].stock, 41.5);
    }

    #[test]
    fn anti_cramming_separates_cells_at_the_same_position() {
        let mut world = World::new(7, 2);
        world.organisms[0].energy = MAX_ENERGY;
        world.organisms[1].energy = MAX_ENERGY;
        world.organisms[1].position = world.organisms[0].position;
        let initial_distance = world.organisms[0]
            .position
            .distance(world.organisms[1].position);
        world.set_anti_cramming(AntiCrammingConfig {
            enabled: true,
            force: 1.0,
            exclusion_distance: MIN_EXCLUSION_DISTANCE,
        });

        world.apply_anti_cramming(&HashSet::new());

        let final_distance = world.organisms[0]
            .position
            .distance(world.organisms[1].position);
        let expected_distance =
            world.organisms[0].physical_radius() + world.organisms[1].physical_radius();
        assert_eq!(initial_distance, 0.0);
        assert!(final_distance >= expected_distance - 0.01);
        assert!(expected_distance > MIN_EXCLUSION_DISTANCE);
        assert_eq!(world.crowding.violating_pairs, 0);
    }

    #[test]
    fn physical_radius_grows_without_a_ceiling() {
        let mut world = World::new(11, 1);
        let organism = &mut world.organisms[0];
        organism.energy = 0.0;
        let empty_radius = organism.physical_radius();
        organism.energy = SIZE_GROWTH_ENERGY;
        let double_radius = organism.physical_radius();
        organism.energy = 10_000.0;
        let larger_radius = organism.physical_radius();

        assert_eq!(empty_radius, CELL_RADIUS);
        assert!((double_radius - CELL_RADIUS * 2.0).abs() < 0.000_1);
        assert!(larger_radius > double_radius);
        assert!((larger_radius - CELL_RADIUS * 4.0).abs() < 0.000_1);
    }

    #[test]
    fn doubled_radius_cost_is_forty_percent_higher_but_keeps_growing() {
        let mut world = World::new(12, 1);
        let organism = &mut world.organisms[0];
        organism.energy = 0.0;
        assert!((organism.physical_area_scale() - 1.0).abs() < 0.000_1);

        organism.energy = SIZE_GROWTH_ENERGY;
        assert!((organism.physical_area_scale() - MAX_BODY_COST_MULTIPLIER).abs() < 0.000_1);

        organism.energy = 10_000.0;
        assert!(organism.physical_area_scale() > MAX_BODY_COST_MULTIPLIER);
    }

    #[test]
    fn zero_anti_cramming_force_keeps_overlapping_cells_unchanged() {
        let mut world = World::new(9, 2);
        world.organisms[1].position = world.organisms[0].position;
        world.set_anti_cramming(AntiCrammingConfig {
            enabled: true,
            force: 0.0,
            exclusion_distance: MAX_EXCLUSION_DISTANCE,
        });

        world.apply_anti_cramming(&HashSet::new());

        assert_eq!(world.organisms[0].position, world.organisms[1].position);
    }
}
