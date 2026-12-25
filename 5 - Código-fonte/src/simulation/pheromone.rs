//! Campos químicos instantâneos. Eles são reconstruídos a cada tick: não há
//! persistência, difusão acumulada nem memória fora das emissões em curso.

#[allow(unused_imports)]
use crate::simulation::mat::Det;
use macroquad::prelude::*;

use crate::{
    config::{WORLD_HEIGHT, WORLD_WIDTH},
    environment::map::{MapDefinition, WallClearance},
    simulation::genome::{Species, CANNIBAL_CHANNEL},
    simulation::parallel::{for_each_chunk_mut, map_indices},
    simulation::world::{CELL_RADIUS, Organism, Phytoplankton},
};

/// Preserva células químicas de 100×100 unidades após o mundo dobrar nos
/// dois eixos. A malha só é renderizada quando o filtro químico está ligado.
pub const FIELD_WIDTH: usize = 128;
pub const FIELD_HEIGHT: usize = 72;
/// C0 a C7, escolhidos pelo genoma, e C8, o feromônio do canibal (V14.0.0).
pub const GENERIC_CHANNEL_COUNT: usize = 9;
pub const PHEROMONE_RANGE: f32 = 500.0;
pub const BASAL_PG_PPM: f32 = 1.0;
pub const GENERIC_PPM: f32 = 0.85;
/// Emissão ambiental por partícula de fitoplâncton. O sinal é agregado pela
/// grade antes de ser espalhado, para não custar uma gaussian por partícula.
pub const FOOD_PHEROMONE_PPM: f32 = 0.12;
pub const BASAL_PG_COST: f32 = 0.0004;
pub const GENERIC_PPM_COST: f32 = 0.0010;
const SENSOR_PPM_SCALE: f32 = 1.25;
const PHEROMONE_RANGE_SQUARED: f32 = PHEROMONE_RANGE * PHEROMONE_RANGE;
/// Linhas da malha por faixa no espalhamento paralelo do PF. Uma tabela de
/// alcance 500 cobre ~11 linhas, então cada fonte toca no máximo 3 faixas.
const PF_BAND_ROWS: usize = 6;
/// Amostras a espalhar abaixo das quais o PF fica em uma thread: acordar as
/// outras custa mais que o trabalho (o cenário realista, com ~150 fontes
/// ocupadas, ficava mais lento em paralelo).
const PF_PARALLEL_MIN_SAMPLES: usize = 40_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PheromoneDisplay {
    Pg,
    Food,
    Generic(u8),
    All,
}

impl PheromoneDisplay {
    pub fn label(self) -> String {
        match self {
            Self::Pg => "PG · assinatura genética".to_owned(),
            Self::Food => "PF · alimento (fitoplâncton)".to_owned(),
            Self::Generic(CANNIBAL_CHANNEL) => "PC · feromônio do carnívoro".to_owned(),
            Self::Generic(channel) => format!("C{channel} · químico genérico"),
            Self::All => "Todos os feromônios".to_owned(),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct ChemicalSensors {
    pub intensity: f32,
    pub gradient_x: f32,
    /// Sinal positivo significa concentração maior acima, no mundo visual.
    pub gradient_y: f32,
}

#[derive(Clone)]
pub struct PheromoneField {
    pg: Vec<f32>,
    pg_signature_x: Vec<f32>,
    pg_signature_y: Vec<f32>,
    /// PF é ambiental e universal. Cada posição armazena concentração, não
    /// identidade genética nem um canal escolhido pelo receptor.
    food: Vec<f32>,
    generic: Vec<Vec<f32>>,
    /// Geometria de depósito do PF por célula da malha. Não é estado do
    /// mundo: é derivada do mapa e refeita quando as paredes mudam.
    food_kernels: FoodKernelCache,
    /// Distância até a parede mais próxima; também usada pela visão.
    clearance: WallClearance,
}

/// Emissão de uma célula num tick: quantidades e as amostras da malha que
/// ela alcança, na ordem de `for_each_deposition_sample`.
struct OrganismEmission {
    pg_amount: f32,
    signature: Vec2,
    generic: [Option<(usize, f32)>; 3],
    samples: Vec<(u32, f32)>,
}

impl OrganismEmission {
    fn of(organism: &Organism, map: &MapDefinition, clearance: &WallClearance) -> Self {
        let emission_scale = chemical_emission_scale(organism);
        let channels = organism.genome.pheromone_channels();
        let mut generic = [None; 3];
        for (index, activation) in organism.motors.pheromone_activation()[1..]
            .iter()
            .enumerate()
        {
            if *activation > 0.01 {
                generic[index] = Some((
                    channels[index] as usize,
                    GENERIC_PPM * *activation * emission_scale,
                ));
            }
        }
        let mut samples = Vec::with_capacity(128);
        for_each_deposition_sample(organism.position, map, clearance, |index, weight| {
            samples.push((index as u32, weight));
        });
        Self {
            pg_amount: BASAL_PG_PPM * (1.0 + organism.motors.emit_pg) * emission_scale,
            signature: organism.genome.pheromone_signature(),
            generic,
            samples,
        }
    }
}

/// Para cada célula da malha química, a lista `(destino, peso)` que o PF
/// emitido do seu centro alcança, já filtrada por linha de visão. A lista é
/// calculada na primeira vez que a célula tem alimento e reaproveitada até o
/// mapa mudar. Os pesos e a ordem são os mesmos de
/// `for_each_deposition_sample`, portanto o campo resultante é idêntico.
#[derive(Default)]
struct FoodKernelCache {
    walls: Vec<u8>,
    kernels: Vec<Option<Box<[(u32, f32)]>>>,
}

impl Clone for FoodKernelCache {
    /// Cópias do mundo (salvar, telas) não precisam carregar ~9 MB de cache:
    /// a cópia o recalcula sob demanda.
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl FoodKernelCache {
    fn prepare(&mut self, map: &MapDefinition) {
        if self.kernels.len() != FIELD_WIDTH * FIELD_HEIGHT || self.walls != map.wall_mask() {
            self.walls.clear();
            self.walls.extend_from_slice(map.wall_mask());
            self.kernels.clear();
            self.kernels.resize(FIELD_WIDTH * FIELD_HEIGHT, None);
        }
    }

    fn kernel(
        &mut self,
        source: usize,
        map: &MapDefinition,
        clearance: &WallClearance,
    ) -> &[(u32, f32)] {
        self.kernels[source].get_or_insert_with(|| {
            let mut samples = Vec::with_capacity(128);
            let center = cell_center(source % FIELD_WIDTH, source / FIELD_WIDTH);
            for_each_deposition_sample(center, map, clearance, |index, weight| {
                samples.push((index as u32, weight));
            });
            samples.into_boxed_slice()
        })
    }
}

impl Default for PheromoneField {
    fn default() -> Self {
        let cells = FIELD_WIDTH * FIELD_HEIGHT;
        Self {
            pg: vec![0.0; cells],
            pg_signature_x: vec![0.0; cells],
            pg_signature_y: vec![0.0; cells],
            food: vec![0.0; cells],
            generic: (0..GENERIC_CHANNEL_COUNT)
                .map(|_| vec![0.0; cells])
                .collect(),
            food_kernels: FoodKernelCache::default(),
            clearance: WallClearance::default(),
        }
    }
}

impl PheromoneField {
    /// Reconstrói a fotografia química do tick com as decisões motoras do
    /// tick anterior. O cérebro lê esta fotografia e escolhe a próxima.
    pub fn rebuild(
        &mut self,
        organisms: &[Organism],
        phytoplankton: &[Phytoplankton],
        map: &MapDefinition,
    ) {
        self.clear();
        self.deposit_organisms(organisms, map);
        self.deposit_phytoplankton(phytoplankton, map);
    }

    /// Zera todas as camadas antes de um novo retrato.
    pub fn clear(&mut self) {
        self.pg.fill(0.0);
        self.pg_signature_x.fill(0.0);
        self.pg_signature_y.fill(0.0);
        self.food.fill(0.0);
        for field in &mut self.generic {
            field.fill(0.0);
        }
    }

    /// PG e canais genéricos emitidos pelas células.
    /// Atualiza a geometria derivada do mapa (refeita só se as paredes
    /// mudaram). Chamado no início de cada retrato químico.
    pub fn prepare_geometry(&mut self, map: &MapDefinition) {
        self.clearance.refresh(map);
        self.food_kernels.prepare(map);
    }

    /// Distância conservadora até a parede mais próxima, válida após
    /// `prepare_geometry` neste tick.
    pub fn wall_clearance(&self) -> &WallClearance {
        &self.clearance
    }

    pub fn deposit_organisms(&mut self, organisms: &[Organism], map: &MapDefinition) {
        self.prepare_geometry(map);
        // A parte cara (distâncias, exponenciais, linhas de visão) é calculada
        // em paralelo, uma lista de amostras por célula. A soma nas camadas
        // continua sequencial e na mesma ordem: o campo é idêntico bit a bit.
        let clearance = &self.clearance;
        let emissions: Vec<OrganismEmission> = map_indices(organisms.len(), 48, 8, |index| {
            OrganismEmission::of(&organisms[index], map, clearance)
        });
        for emission in &emissions {
            for &(index, weight) in &emission.samples {
                let index = index as usize;
                let contribution = emission.pg_amount * weight;
                self.pg[index] += contribution;
                self.pg_signature_x[index] += contribution * emission.signature.x;
                self.pg_signature_y[index] += contribution * emission.signature.y;
                for (channel, amount) in emission.generic.into_iter().flatten() {
                    self.generic[channel % GENERIC_CHANNEL_COUNT][index] += amount * weight;
                }
            }
        }
    }

    #[cfg(test)]
    fn deposit_organisms_sequential(&mut self, organisms: &[Organism], map: &MapDefinition) {
        self.prepare_geometry(map);
        for organism in organisms {
            let emission_scale = chemical_emission_scale(organism);
            let signature = organism.genome.pheromone_signature();
            let pg_amount = BASAL_PG_PPM * (1.0 + organism.motors.emit_pg) * emission_scale;
            let channels = organism.genome.pheromone_channels();
            let mut generic_emissions = [None; 3];
            for (index, activation) in organism.motors.pheromone_activation()[1..]
                .iter()
                .enumerate()
            {
                if *activation > 0.01 {
                    generic_emissions[index] = Some((
                        channels[index] as usize,
                        GENERIC_PPM * *activation * emission_scale,
                    ));
                }
            }
            // PG e os três canais genéricos percorrem a mesma vizinhança.
            // Unir os depósitos evita repetir distância, exponencial e linha
            // de visão para cada sinal, preservando o mesmo campo resultante.
            self.deposit_emissions(
                organism.position,
                pg_amount,
                signature,
                generic_emissions,
                map,
            );
        }
    }

    /// PF: fitoplâncton agregado na malha e espalhado uma vez por célula.
    pub fn deposit_phytoplankton(&mut self, phytoplankton: &[Phytoplankton], map: &MapDefinition) {
        let sources: Vec<(Vec2, f32)> =
            phytoplankton.iter().map(|particle| (particle.position, 1.0)).collect();
        self.deposit_phytoplankton_sources(&sources, map);
    }

    /// V6.0.2: PF por colônia. Cada fonte é (centro da colônia, nº de fitos).
    pub fn deposit_phytoplankton_sources(&mut self, sources: &[(Vec2, f32)], map: &MapDefinition) {
        // A população de fitoplâncton pode ser muito maior do que a de
        // células. Agregamos primeiro as partículas na própria malha química
        // (O(n)); em seguida cada célula ocupada é espalhada uma vez. O custo
        // de gerar PF fica limitado a 128×72 fontes, não a n×121 gaussianas.
        let mut food_sources = vec![0.0; FIELD_WIDTH * FIELD_HEIGHT];
        for &(position, weight) in sources {
            food_sources[self.nearest_index(position)] += FOOD_PHEROMONE_PPM * weight;
        }
        self.prepare_geometry(map);
        // As tabelas são preenchidas sob demanda: isso fica sequencial, e na
        // sessão quase sempre já estão prontas.
        let mut occupied: Vec<(usize, f32)> = Vec::new();
        let mut samples = 0;
        for (source, amount) in food_sources.into_iter().enumerate() {
            if amount <= 0.0 {
                continue;
            }
            samples += self.food_kernels.kernel(source, map, &self.clearance).len();
            occupied.push((source, amount));
        }
        // O espalhamento é dividido em faixas de linhas da malha. Cada faixa
        // percorre as fontes na mesma ordem crescente de antes e só aplica as
        // amostras que caem nela. Cada destino recebe as mesmas parcelas, na
        // mesma ordem, de uma única thread: o campo é idêntico bit a bit ao
        // sequencial. As amostras de cada tabela estão em ordem crescente de
        // índice (linha por linha), o que permite achar a faixa por busca.
        let kernels = &self.food_kernels.kernels;
        let occupied = &occupied;
        for_each_chunk_mut(
            &mut self.food,
            FIELD_WIDTH * PF_BAND_ROWS,
            samples >= PF_PARALLEL_MIN_SAMPLES,
            |band_start, band| {
                let band_end = band_start + band.len();
                for &(source, amount) in occupied {
                    let kernel: &[(u32, f32)] = kernels[source].as_deref().unwrap_or(&[]);
                    match (kernel.first(), kernel.last()) {
                        (Some(&(first, _)), Some(&(last, _)))
                            if (first as usize) < band_end && (last as usize) >= band_start => {}
                        _ => continue,
                    }
                    let from = kernel.partition_point(|&(index, _)| (index as usize) < band_start);
                    let to = kernel.partition_point(|&(index, _)| (index as usize) < band_end);
                    for &(index, weight) in &kernel[from..to] {
                        band[index as usize - band_start] += amount * weight;
                    }
                }
            },
        );
    }

    pub fn sensors_for(&self, organism: &Organism) -> [ChemicalSensors; 5] {
        self.sensors_for_groups(organism, [true; 5])
    }

    /// Como `sensors_for`, mas só calcula os grupos pedidos (PG, P1, P2, P3,
    /// PF); os demais ficam zerados. Cada grupo é calculado exatamente como
    /// antes, então os valores pedidos não mudam.
    pub fn sensors_for_groups(
        &self,
        organism: &Organism,
        groups: [bool; 5],
    ) -> [ChemicalSensors; 5] {
        let mut result = [ChemicalSensors::default(); 5];
        if groups[0] {
            result[0] = self.pg_sensors(organism);
        }
        if groups[1..4].iter().any(|wanted| *wanted) {
            for (slot, channel) in organism.genome.pheromone_channels().into_iter().enumerate() {
                if groups[slot + 1] {
                    let field = &self.generic[channel as usize];
                    result[slot + 1] = if channel == CANNIBAL_CHANNEL {
                        let activation = organism.motors.emit_p3;
                        let own = if activation > 0.01 { GENERIC_PPM * activation * chemical_emission_scale(organism) } else { 0.0 };
                        self.others_at(field, organism, own)
                    } else {
                        self.sensors_at(field, organism.position, -1.0)
                    };
                }
            }
        }
        if groups[4] {
            result[4] = self.sensors_at(&self.food, organism.position, -1.0);
        }
        result
    }

    /// V14.0.0: o PC sem a parte da própria célula. Sem isso o canibal só
    /// sentiria a si mesmo, e um vegetariano que o imitasse fugiria de si.
    /// Perto de parede a parte própria pode ser descontada a mais (a conta
    /// não refaz a linha de visão); o resultado nunca fica negativo.
    fn others_at(&self, field: &[f32], organism: &Organism, own: f32) -> ChemicalSensors {
        let denominator = 2.0 * (PHEROMONE_RANGE * 0.38).powi(2);
        let others = |x: usize, y: usize| {
            let distance_squared = organism.position.distance_squared(cell_center(x, y));
            let mine = if own > 0.0 && distance_squared <= PHEROMONE_RANGE_SQUARED {
                own * (-distance_squared / denominator).dexp()
            } else {
                0.0
            };
            let rest = field[self.index(x, y)] - mine;
            // Resto do arredondamento da soma não é cheiro de ninguém.
            if rest > own * 1e-4 { rest } else { 0.0 }
        };
        let (x, y) = self.cell(organism.position);
        let (left, right) = (others(x.saturating_sub(1), y), others((x + 1).min(FIELD_WIDTH - 1), y));
        let (above, below) = (others(x, y.saturating_sub(1)), others(x, (y + 1).min(FIELD_HEIGHT - 1)));
        ChemicalSensors {
            intensity: (others(x, y) / SENSOR_PPM_SCALE).clamp(0.0, 1.0),
            gradient_x: ((right - left) / SENSOR_PPM_SCALE).dtanh(),
            gradient_y: ((above - below) / SENSOR_PPM_SCALE).dtanh(),
        }
    }

    fn pg_sensors(&self, organism: &Organism) -> ChemicalSensors {
        let emission_scale = chemical_emission_scale(organism);
        let own_pg = BASAL_PG_PPM * (1.0 + organism.motors.emit_pg) * emission_scale;
        let index = self.nearest_index(organism.position);
        let total_pg = (self.pg[index] - own_pg).max(0.0);
        let signature = organism.genome.pheromone_signature();
        let moment = vec2(self.pg_signature_x[index], self.pg_signature_y[index]);
        let affinity = if moment.length_squared() > f32::EPSILON {
            (signature.dot(moment.normalize()) + 1.0) * 0.5
        } else {
            0.0
        };
        let mut sensors = self.sensors_at(&self.pg, organism.position, total_pg * affinity);
        // V14.0.0: o canibal acha células pelo gradiente do PG. Ele é grande e
        // emite muito, então desconta o próprio cheiro para não seguir a si.
        if organism.species() == Species::Cannibal {
            let others = self.others_at(&self.pg, organism, own_pg);
            sensors.gradient_x = others.gradient_x;
            sensors.gradient_y = others.gradient_y;
        }
        sensors
    }

    pub fn display_value(&self, display: PheromoneDisplay, x: usize, y: usize) -> f32 {
        let index = self.index(x.min(FIELD_WIDTH - 1), y.min(FIELD_HEIGHT - 1));
        match display {
            PheromoneDisplay::Pg => self.pg[index],
            PheromoneDisplay::Food => self.food[index],
            PheromoneDisplay::Generic(channel) => {
                self.generic[channel as usize % GENERIC_CHANNEL_COUNT][index]
            }
            PheromoneDisplay::All => {
                self.pg[index]
                    + self.food[index]
                    + self.generic.iter().map(|field| field[index]).sum::<f32>()
            }
        }
    }

    /// Momento da assinatura genética do PG numa casa do campo (soma das
    /// assinaturas pesadas pela quantidade emitida). Só leitura: a arena ASCII
    /// usa a direção como matiz (V12.0.1).
    pub fn pg_signature_moment(&self, x: usize, y: usize) -> Vec2 {
        let index = self.index(x.min(FIELD_WIDTH - 1), y.min(FIELD_HEIGHT - 1));
        vec2(self.pg_signature_x[index], self.pg_signature_y[index])
    }

    pub fn display_max(&self, display: PheromoneDisplay) -> f32 {
        (0..FIELD_HEIGHT)
            .flat_map(|y| (0..FIELD_WIDTH).map(move |x| self.display_value(display, x, y)))
            .fold(0.0, f32::max)
    }

    #[cfg(test)]
    fn deposit_emissions(
        &mut self,
        source: Vec2,
        pg_amount: f32,
        signature: Vec2,
        generic_emissions: [Option<(usize, f32)>; 3],
        map: &MapDefinition,
    ) {
        let clearance = std::mem::take(&mut self.clearance);
        for_each_deposition_sample(source, map, &clearance, |index, weight| {
            let contribution = pg_amount * weight;
            self.pg[index] += contribution;
            self.pg_signature_x[index] += contribution * signature.x;
            self.pg_signature_y[index] += contribution * signature.y;
            for (channel, amount) in generic_emissions.into_iter().flatten() {
                self.generic[channel % GENERIC_CHANNEL_COUNT][index] += amount * weight;
            }
        });
        self.clearance = clearance;
    }

    #[cfg(test)]
    fn rebuild_reference(
        &mut self,
        organisms: &[Organism],
        phytoplankton: &[Phytoplankton],
        map: &MapDefinition,
    ) {
        self.pg.fill(0.0);
        self.pg_signature_x.fill(0.0);
        self.pg_signature_y.fill(0.0);
        self.food.fill(0.0);
        for field in &mut self.generic {
            field.fill(0.0);
        }

        for organism in organisms {
            let emission_scale = chemical_emission_scale(organism);
            let signature = organism.genome.pheromone_signature();
            let pg_amount = BASAL_PG_PPM * (1.0 + organism.motors.emit_pg) * emission_scale;
            for (index, weight) in deposition_samples_reference(organism.position, map) {
                let contribution = pg_amount * weight;
                self.pg[index] += contribution;
                self.pg_signature_x[index] += contribution * signature.x;
                self.pg_signature_y[index] += contribution * signature.y;
            }
            let channels = organism.genome.pheromone_channels();
            for (index, activation) in organism.motors.pheromone_activation()[1..]
                .iter()
                .enumerate()
            {
                if *activation > 0.01 {
                    let field = &mut self.generic[channels[index] as usize % GENERIC_CHANNEL_COUNT];
                    let amount = GENERIC_PPM * *activation * emission_scale;
                    for (sample, weight) in deposition_samples_reference(organism.position, map) {
                        field[sample] += amount * weight;
                    }
                }
            }
        }
        let mut food_sources = vec![0.0; FIELD_WIDTH * FIELD_HEIGHT];
        for particle in phytoplankton {
            food_sources[self.nearest_index(particle.position)] += FOOD_PHEROMONE_PPM;
        }
        for (source, amount) in food_sources.into_iter().enumerate() {
            if amount <= 0.0 {
                continue;
            }
            let x = source % FIELD_WIDTH;
            let y = source / FIELD_WIDTH;
            for (sample, weight) in deposition_samples_reference(cell_center(x, y), map) {
                self.food[sample] += amount * weight;
            }
        }
    }

    fn sensors_at(&self, field: &[f32], position: Vec2, override_center: f32) -> ChemicalSensors {
        let (x, y) = self.cell(position);
        let value = if override_center >= 0.0 {
            override_center
        } else {
            field[self.index(x, y)]
        };
        let left = field[self.index(x.saturating_sub(1), y)];
        let right = field[self.index((x + 1).min(FIELD_WIDTH - 1), y)];
        let below = field[self.index(x, (y + 1).min(FIELD_HEIGHT - 1))];
        let above = field[self.index(x, y.saturating_sub(1))];
        ChemicalSensors {
            intensity: (value / SENSOR_PPM_SCALE).clamp(0.0, 1.0),
            gradient_x: ((right - left) / SENSOR_PPM_SCALE).dtanh(),
            gradient_y: ((above - below) / SENSOR_PPM_SCALE).dtanh(),
        }
    }

    fn cell(&self, position: Vec2) -> (usize, usize) {
        (
            (position.x / WORLD_WIDTH * FIELD_WIDTH as f32)
                .floor()
                .clamp(0.0, FIELD_WIDTH as f32 - 1.0) as usize,
            (position.y / WORLD_HEIGHT * FIELD_HEIGHT as f32)
                .floor()
                .clamp(0.0, FIELD_HEIGHT as f32 - 1.0) as usize,
        )
    }

    fn nearest_index(&self, position: Vec2) -> usize {
        let (x, y) = self.cell(position);
        self.index(x, y)
    }

    fn index(&self, x: usize, y: usize) -> usize {
        y * FIELD_WIDTH + x
    }
}

/// Visita uma única vez cada célula química alcançável pela emissora. A mesma
/// geometria serve a PG e aos três canais genéricos; o chamador só decide em
/// quais camadas acumular a contribuição.
fn for_each_deposition_sample(
    source: Vec2,
    map: &MapDefinition,
    clearance: &WallClearance,
    mut visit: impl FnMut(usize, f32),
) {
    let step = cell_size();
    let gaussian_denominator = 2.0 * (PHEROMONE_RANGE * 0.38).powi(2);
    // Toda linha de uma emissora até o alcance químico fica dentro deste
    // disco. Sem paredes nele, a linha de visão é necessariamente livre.
    // Se nenhuma parede pode estar a menos de `free_radius`, toda linha mais
    // curta que isso é livre; só as mais longas precisam ser traçadas.
    let free_radius = clearance.lower_bound(source);
    let must_check_walls =
        free_radius <= PHEROMONE_RANGE && map.has_wall_within_distance(source, PHEROMONE_RANGE);
    let free_radius_squared = free_radius * free_radius;
    let min_x = ((source.x - PHEROMONE_RANGE) / step.x).floor().max(0.0) as usize;
    let max_x = ((source.x + PHEROMONE_RANGE) / step.x)
        .ceil()
        .min(FIELD_WIDTH as f32 - 1.0) as usize;
    let min_y = ((source.y - PHEROMONE_RANGE) / step.y).floor().max(0.0) as usize;
    let max_y = ((source.y + PHEROMONE_RANGE) / step.y)
        .ceil()
        .min(FIELD_HEIGHT as f32 - 1.0) as usize;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let position = cell_center(x, y);
            let distance_squared = source.distance_squared(position);
            if distance_squared > PHEROMONE_RANGE_SQUARED
                || (must_check_walls
                    && distance_squared >= free_radius_squared
                    && !map.has_clear_line(source, position))
            {
                continue;
            }
            let weight = (-distance_squared / gaussian_denominator).dexp();
            visit(y * FIELD_WIDTH + x, weight);
        }
    }
}

#[cfg(test)]
fn deposition_samples_reference(source: Vec2, map: &MapDefinition) -> Vec<(usize, f32)> {
    let mut samples = Vec::with_capacity(121);
    let step = cell_size();
    let min_x = ((source.x - PHEROMONE_RANGE) / step.x).floor().max(0.0) as usize;
    let max_x = ((source.x + PHEROMONE_RANGE) / step.x)
        .ceil()
        .min(FIELD_WIDTH as f32 - 1.0) as usize;
    let min_y = ((source.y - PHEROMONE_RANGE) / step.y).floor().max(0.0) as usize;
    let max_y = ((source.y + PHEROMONE_RANGE) / step.y)
        .ceil()
        .min(FIELD_HEIGHT as f32 - 1.0) as usize;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let position = cell_center(x, y);
            let distance_squared = source.distance_squared(position);
            if distance_squared > PHEROMONE_RANGE * PHEROMONE_RANGE
                || !map.has_clear_line(source, position)
            {
                continue;
            }
            let weight = (-distance_squared / (2.0 * (PHEROMONE_RANGE * 0.38).powi(2))).dexp();
            samples.push((y * FIELD_WIDTH + x, weight));
        }
    }
    samples
}

fn cell_size() -> Vec2 {
    vec2(
        WORLD_WIDTH / FIELD_WIDTH as f32,
        WORLD_HEIGHT / FIELD_HEIGHT as f32,
    )
}
fn cell_center(x: usize, y: usize) -> Vec2 {
    vec2(
        (x as f32 + 0.5) * cell_size().x,
        (y as f32 + 0.5) * cell_size().y,
    )
}

pub fn pheromone_energy_cost(organism: &Organism) -> f32 {
    let area_scale = (organism.physical_radius() / CELL_RADIUS).powi(2);
    let motors = organism.motors.pheromone_activation();
    (BASAL_PG_COST * (1.0 + motors[0]) + GENERIC_PPM_COST * (motors[1] + motors[2] + motors[3]))
        * area_scale
}

/// Emissão cresce com o volume relativo (r³), enquanto o custo químico segue
/// a área (r²). Assim, corpos grandes pagam mais para sinalizar, mas produzem
/// proporcionalmente mais PG basal e químico genérico.
fn chemical_emission_scale(organism: &Organism) -> f32 {
    (organism.physical_radius() / CELL_RADIUS).powi(3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulation::world::World;

    #[test]
    fn combined_deposition_matches_the_previous_per_channel_passes() {
        let mut world = World::new(4_242, 32);
        for (index, organism) in world.organisms.iter_mut().enumerate() {
            let phase = index as f32 / 31.0;
            organism.motors.emit_pg = phase;
            organism.motors.emit_p1 = (phase + 0.23).fract();
            organism.motors.emit_p2 = (phase + 0.47).fract();
            organism.motors.emit_p3 = (phase + 0.71).fract();
        }

        let mut optimized = PheromoneField::default();
        let mut reference = PheromoneField::default();
        optimized.rebuild(&world.organisms, &world.food, &world.map);
        reference.rebuild_reference(&world.organisms, &world.food, &world.map);

        assert_eq!(optimized.pg, reference.pg);
        assert_eq!(optimized.pg_signature_x, reference.pg_signature_x);
        assert_eq!(optimized.pg_signature_y, reference.pg_signature_y);
        for (optimized_channel, reference_channel) in
            optimized.generic.iter().zip(reference.generic.iter())
        {
            assert_eq!(optimized_channel, reference_channel);
        }
    }

    #[test]
    fn cached_food_field_matches_the_reference_and_follows_map_edits() {
        let mut world = World::new(4_245, 4);
        world.food.clear();
        // Partículas espalhadas pelo mundo inteiro, inclusive junto às
        // paredes do oásis, onde a linha de visão importa.
        for index in 0..900 {
            let fx = (index as f32 * 0.618_034).fract();
            let fy = (index as f32 * 0.414_214).fract();
            world.food.push(Phytoplankton::new(vec2(fx * WORLD_WIDTH, fy * WORLD_HEIGHT), 0));
        }
        let mut cached = PheromoneField::default();
        let mut reference = PheromoneField::default();
        for _ in 0..2 {
            cached.rebuild(&world.organisms, &world.food, &world.map);
            reference.rebuild_reference(&world.organisms, &world.food, &world.map);
            assert_eq!(cached.food, reference.food);
        }
        // Uma parede nova invalida o cache.
        for step in 0..40 {
            world
                .map
                .paint_wall(vec2(2_000.0 + step as f32 * 40.0, 2_400.0), true);
        }
        cached.rebuild(&world.organisms, &world.food, &world.map);
        reference.rebuild_reference(&world.organisms, &world.food, &world.map);
        assert_eq!(cached.food, reference.food);
        // Uma cópia começa sem cache e chega ao mesmo campo.
        let mut copy = cached.clone();
        copy.rebuild(&world.organisms, &world.food, &world.map);
        assert_eq!(copy.food, reference.food);
    }

    #[test]
    fn parallel_food_field_matches_the_sequential_one() {
        let mut world = World::new(4_247, 4);
        world.food.clear();
        // Bem mais do que PF_PARALLEL_MIN_SAMPLES amostras, inclusive
        // junto às paredes, para o caminho em faixas ser usado de verdade.
        for index in 0..3_000 {
            let fx = (index as f32 * 0.618_034).fract();
            let fy = (index as f32 * 0.414_214).fract();
            world.food.push(Phytoplankton::new(vec2(fx * WORLD_WIDTH, fy * WORLD_HEIGHT), 0));
        }
        let organisms = &world.organisms;
        let food = &world.food;
        let map = &world.map;
        let field_with = |threads: usize| {
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .unwrap();
            let mut field = PheromoneField::default();
            pool.install(|| field.rebuild(organisms, food, map));
            field.food
        };
        let single = field_with(1);
        assert!(single.iter().any(|value| *value > 0.0));
        assert_eq!(single, field_with(4));
        assert_eq!(single, field_with(3));
        let mut reference = PheromoneField::default();
        reference.rebuild_reference(organisms, food, map);
        assert_eq!(single, reference.food);
    }

    #[test]
    fn parallel_organism_deposition_matches_the_sequential_one() {
        let mut world = World::new(4_246, 64);
        for (index, organism) in world.organisms.iter_mut().enumerate() {
            let phase = index as f32 / 63.0;
            organism.motors.emit_pg = phase;
            organism.motors.emit_p1 = (phase + 0.31).fract();
            organism.motors.emit_p3 = (phase + 0.62).fract();
        }
        let mut parallel = PheromoneField::default();
        let mut sequential = PheromoneField::default();
        parallel.clear();
        parallel.deposit_organisms(&world.organisms, &world.map);
        sequential.clear();
        sequential.deposit_organisms_sequential(&world.organisms, &world.map);
        assert_eq!(parallel.pg, sequential.pg);
        assert_eq!(parallel.pg_signature_x, sequential.pg_signature_x);
        assert_eq!(parallel.pg_signature_y, sequential.pg_signature_y);
        assert_eq!(parallel.generic, sequential.generic);
    }

    #[test]
    fn large_body_emits_more_chemical_per_energy_than_small_body() {
        let mut world = World::new(4_243, 1);
        world.organisms[0].position = vec2(1_000.0, 1_000.0);
        world.organisms[0].energy = 0.0;
        let baseline_cost = pheromone_energy_cost(&world.organisms[0]);
        let mut field = PheromoneField::default();
        field.rebuild(&world.organisms, &world.food, &world.map);
        let baseline_output = field.display_value(PheromoneDisplay::Pg, 10, 10);

        world.organisms[0].energy = crate::simulation::world::SIZE_GROWTH_ENERGY;
        let large_cost = pheromone_energy_cost(&world.organisms[0]);
        field.rebuild(&world.organisms, &world.food, &world.map);
        let large_output = field.display_value(PheromoneDisplay::Pg, 10, 10);

        assert!((large_cost / baseline_cost - 4.0).abs() < 0.000_1);
        assert!((large_output / baseline_output - 8.0).abs() < 0.000_1);
    }

    #[test]
    fn phytoplankton_is_aggregated_into_a_universal_food_gradient() {
        let mut world = World::new(4_244, 1);
        world.food.clear();
        world.food.extend([
            Phytoplankton::new(vec2(1_000.0, 1_000.0), 0),
            Phytoplankton::new(vec2(1_010.0, 1_005.0), 0),
        ]);
        world.organisms[0].position = vec2(700.0, 1_000.0);
        let mut field = PheromoneField::default();
        field.rebuild(&world.organisms, &world.food, &world.map);

        let sensors = field.sensors_for(&world.organisms[0]);
        assert!(sensors[4].intensity > 0.0);
        assert!(sensors[4].gradient_x > 0.0);
    }
}
