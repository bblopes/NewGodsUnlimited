//! V6.1.0: biomassa.
//!
//! Matéria inerte que guarda a energia de quem morreu: não se reproduz, não
//! envelhece e não some sozinha. As partículas se atraem com gravidade de
//! curto alcance, se fundem quando encostam (flocos → bolota) e são comidas
//! por contato. A biomassa que nasce de um fito dentro de uma colônia fica
//! presa a ela (anda junto, puxada para o centro) até a colônia acabar.
//!
//! Tudo aqui é determinístico: o movimento de cada partícula só lê o retrato
//! anterior (pode ser paralelo) e a fusão é sequencial, em ordem de índice.

use macroquad::prelude::*;

use crate::config::{WORLD_HEIGHT, WORLD_WIDTH};
use crate::simulation::parallel::map_indices;

/// Raio de um fito e energia de referência (fixa: o tamanho de uma bolota
/// não muda quando alguém mexe em outro controle).
const REFERENCE_RADIUS: f32 = 5.0;
const REFERENCE_ENERGY: f32 = 50.0;
/// Biomassa com menos que isto é removida (o resto vira "pó" no livro-caixa).
pub const BIOMASS_DUST: f32 = 0.5;
/// Teto do alcance da gravidade.
pub const BIOMASS_MAX_RANGE: f32 = 300.0;
const SOFTENING_SQUARED: f32 = 100.0;
const MAX_SPEED: f32 = 1.5;
/// Acoplamento com a corrente de uma partícula do tamanho de um fito.
const FLOW_COUPLING: f32 = 0.42;
/// Força com que a biomassa presa é puxada para o centro da colônia.
const COLONY_PULL: f32 = 0.02;

/// V6.1.1: gravidade e puxão da colônia são calculados a cada N ticks.
pub const BIOMASS_SLOW_EVERY: u64 = 4;

pub const DEFAULT_BIOMASS_YIELD: f32 = 0.7;
pub const DEFAULT_BIOMASS_GRAVITY: f32 = 40.0;
/// Folga do contato na fusão: flocos grudam um pouco antes de encostar.
const MERGE_SLACK: f32 = 4.0;
/// Biomassa nova cai na bolota mais próxima (mesma colônia) dentro deste
/// raio em vez de virar partícula nova. Presa: raio maior (a colônia junta
/// os restos num lugar só).
pub const ACCRETE_RANGE_FREE: f32 = 60.0;
pub const ACCRETE_RANGE_TRAPPED: f32 = 150.0;
pub const DEFAULT_BIOMASS_RANGE: f32 = 150.0;
pub const DEFAULT_BIOMASS_BITE: f32 = 0.25;
pub const DEFAULT_BIOMASS_SMELL: f32 = 0.1;
/// V9.0.0: 1 em 50 nascimentos numa colônia com membrana vem vermelho.
pub const DEFAULT_RED_PHYTO_CHANCE: f32 = 0.02;
/// V9.4.0: a biomassa solta perde 1/10.000 da energia por tick (meia-vida de
/// ~7.000 ticks). A presa numa colônia com membrana não degrada.
pub const DEFAULT_BIOMASS_DECAY: f32 = 0.000_1;
/// V9.0.0: calibrado de baixo para cima: um fito comum gera 0,552/tick em
/// luz plena; o vermelho repassa metade disso (0,276), que são 90% do que
/// ele digere: 0,276 ÷ 0,9 ≈ 0,31 por tick.
pub const DEFAULT_RED_PHYTO_CONSUMPTION: f32 = 0.31;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Biomass {
    pub position: Vec2,
    pub energy: f32,
    /// Colônia onde está presa (0 = solta).
    pub colony: u32,
}

impl Biomass {
    #[inline]
    pub fn radius(&self) -> f32 {
        radius_for_energy(self.energy)
    }
}

#[inline]
pub fn radius_for_energy(energy: f32) -> f32 {
    REFERENCE_RADIUS * (energy.max(0.0) / REFERENCE_ENERGY).sqrt()
}

/// Controles da biomassa (aba Biologia). Não vão no checkpoint: a interface
/// guarda e reaplica, como os outros controles do ambiente.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BiomassSettings {
    /// Fração da energia de quem morre que vira biomassa.
    pub yield_fraction: f32,
    /// Força da gravidade (0 = desligada).
    pub gravity: f32,
    /// Alcance da gravidade de uma partícula pequena.
    pub range: f32,
    /// Mordida por tick, em frações de um fito (50), × área da célula.
    pub bite: f32,
    /// PF emitido por unidade de energia, relativo a um fito.
    pub smell: f32,
    /// V9.0.0: chance de um fito nascer vermelho numa colônia com membrana.
    pub red_chance: f32,
    /// V9.0.0: biomassa que cada fito vermelho digere por tick (fixa).
    pub red_consumption: f32,
    /// V9.4.0: fração da energia que a biomassa SOLTA perde por tick.
    pub decay: f32,
}

impl Default for BiomassSettings {
    fn default() -> Self {
        Self {
            yield_fraction: DEFAULT_BIOMASS_YIELD,
            gravity: DEFAULT_BIOMASS_GRAVITY,
            range: DEFAULT_BIOMASS_RANGE,
            bite: DEFAULT_BIOMASS_BITE,
            smell: DEFAULT_BIOMASS_SMELL,
            red_chance: DEFAULT_RED_PHYTO_CHANCE,
            red_consumption: DEFAULT_RED_PHYTO_CONSUMPTION,
            decay: DEFAULT_BIOMASS_DECAY,
        }
    }
}

/// Livro-caixa da biomassa (só conta; nunca muda a simulação).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BiomassLedger {
    /// Biomassa que já existia ao carregar.
    pub opening: f64,
    pub from_phyto: f64,
    pub from_cells: f64,
    /// Excedente da fagocitose (predador no teto).
    pub from_surplus: f64,
    /// Comida pelas células (entra no livro-caixa delas).
    pub eaten: f64,
    /// Restos menores que o mínimo, removidos.
    pub dust: f64,
    /// V9.0.0: digerida pelos fitos vermelhos (vai para os fitos).
    pub red_digested: f64,
    /// V9.4.0: perdida pela degradação da biomassa solta.
    pub decayed: f64,
}

impl BiomassLedger {
    /// Energia que deveria estar na biomassa agora, pelas contas.
    pub fn balance(&self) -> f64 {
        self.opening + self.from_phyto + self.from_cells + self.from_surplus - self.eaten - self.dust - self.red_digested - self.decayed
    }
}

/// Lado da casa da grade. Menor que o alcance: cada consulta varre só as
/// casas que o raio pede (antes, 3×3 casas de 300 = muita gente à toa).
const GRID_CELL: f32 = 50.0;

/// Grade plana de vizinhança. Guarda índices da lista original; pode ser
/// montada só com parte das partículas (por exemplo, só as soltas).
#[derive(Clone, Default)]
pub struct BiomassGrid {
    cols: i32,
    rows: i32,
    head: Vec<u32>,
    next: Vec<u32>,
    /// Maior raio entre as partículas da grade.
    max_radius: f32,
    /// V9.2.0: casas usadas no último `build` (limpa só elas; mesma grade).
    touched: Vec<u32>,
}

impl BiomassGrid {
    pub fn build(&mut self, items: &[Biomass]) {
        self.build_filtered(items, |_| true);
    }

    pub fn build_filtered(&mut self, items: &[Biomass], keep: impl Fn(&Biomass) -> bool) {
        self.cols = (WORLD_WIDTH / GRID_CELL).ceil() as i32 + 1;
        self.rows = (WORLD_HEIGHT / GRID_CELL).ceil() as i32 + 1;
        let cells = (self.cols * self.rows) as usize;
        if self.head.len() != cells {
            self.head.clear();
            self.head.resize(cells, u32::MAX);
        } else {
            for &cell in &self.touched {
                self.head[cell as usize] = u32::MAX;
            }
        }
        self.touched.clear();
        self.next.clear();
        self.next.resize(items.len(), u32::MAX);
        self.max_radius = 0.0;
        for (index, item) in items.iter().enumerate() {
            if !keep(item) {
                continue;
            }
            let cell = self.cell_index(item.position);
            if self.head[cell] == u32::MAX {
                self.touched.push(cell as u32);
            }
            self.next[index] = self.head[cell];
            self.head[cell] = index as u32;
            self.max_radius = self.max_radius.max(item.radius());
        }
    }

    /// Grade só com a biomassa solta (a que tem gravidade).
    pub fn build_free(&mut self, items: &[Biomass]) {
        self.build_filtered(items, |item| item.colony == 0);
    }

    pub fn max_radius(&self) -> f32 {
        self.max_radius
    }

    /// Partículas com raio acima de `radius` (poucas: as bolotas grandes).
    pub fn larger_than(items: &[Biomass], radius: f32) -> Vec<usize> {
        items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.radius() > radius)
            .map(|(index, _)| index)
            .collect()
    }

    #[inline]
    fn cell_xy(&self, position: Vec2) -> (i32, i32) {
        (
            ((position.x / GRID_CELL).floor() as i32).clamp(0, self.cols - 1),
            ((position.y / GRID_CELL).floor() as i32).clamp(0, self.rows - 1),
        )
    }

    #[inline]
    fn cell_index(&self, position: Vec2) -> usize {
        let (x, y) = self.cell_xy(position);
        (y * self.cols + x) as usize
    }

    /// Índices de todas as partículas da grade nas casas que cobrem `radius`
    /// em volta da posição (em ordem fixa de casas: determinístico).
    pub fn for_each_within(&self, position: Vec2, radius: f32, mut visit: impl FnMut(usize)) {
        if self.head.is_empty() {
            return;
        }
        let span = (radius / GRID_CELL).ceil().max(1.0) as i32;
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
}

/// Velocidade da gravidade de `i`. Só a biomassa solta tem gravidade (a
/// presa é puxada pela colônia); `grid` tem só as soltas.
fn gravity_velocity(items: &[Biomass], grid: &BiomassGrid, i: usize, settings: &BiomassSettings) -> Vec2 {
    let me = items[i];
    if settings.gravity <= 0.0 || me.colony != 0 {
        return Vec2::ZERO;
    }
    let range = (settings.range.max(1.0) + 2.0 * me.radius()).min(BIOMASS_MAX_RANGE);
    let range_squared = range * range;
    let mut velocity = Vec2::ZERO;
    grid.for_each_within(me.position, range, |j| {
        if j == i {
            return;
        }
        let other = items[j];
        let delta = other.position - me.position;
        let distance_squared = delta.length_squared();
        if distance_squared >= range_squared || distance_squared < 1e-8 {
            return;
        }
        let fade = 1.0 - distance_squared / range_squared;
        let strength = settings.gravity * other.energy * fade * fade / (distance_squared + SOFTENING_SQUARED);
        velocity += delta / distance_squared.sqrt() * strength;
    });
    let speed = velocity.length();
    if speed > MAX_SPEED {
        velocity * (MAX_SPEED / speed)
    } else {
        velocity
    }
}

/// Deslocamento de cada partícula neste tick: gravidade + corrente (que
/// arrasta menos as grandes) + puxão para o centro da colônia, se presa.
/// `flow(posição)` devolve a corrente; `colony_center(colônia)` o centro.
/// `grid` deve ter só a biomassa solta ([`BiomassGrid::build_free`]).
///
/// V6.1.1: `slow` = quantos ticks de gravidade e puxão da colônia entram
/// neste passo (0 = só a corrente). O mundo calcula a parte lenta a cada
/// [`BIOMASS_SLOW_EVERY`] ticks e aplica o acumulado de uma vez: a biomassa
/// anda devagar, e o cálculo mais caro cai a 1/4.
pub fn displacements(
    items: &[Biomass],
    grid: &BiomassGrid,
    settings: &BiomassSettings,
    flow: impl Fn(Vec2) -> Vec2 + Sync + Send,
    colony_center: impl Fn(u32) -> Option<Vec2> + Sync + Send,
    slow: f32,
) -> Vec<Vec2> {
    map_indices(items.len(), 1_024, 256, |i| {
        let item = items[i];
        let coupling = (FLOW_COUPLING / (item.energy.max(1.0) / REFERENCE_ENERGY).sqrt()).min(FLOW_COUPLING);
        let mut step = flow(item.position) * coupling;
        if slow > 0.0 {
            step += gravity_velocity(items, grid, i, settings) * slow;
            if item.colony != 0 {
                if let Some(center) = colony_center(item.colony) {
                    // Puxão acumulado de `slow` ticks, sem passar do centro.
                    step += (center - item.position) * (COLONY_PULL * slow).min(0.5);
                }
            }
        }
        step
    })
}

/// V6.1.0: deposita `energy` em `position`: soma na bolota mais próxima da
/// mesma colônia dentro do raio de acreção (centro de massa), ou cria uma
/// partícula nova. `grid` foi montada com as `built` primeiras partículas.
pub fn deposit(items: &mut Vec<Biomass>, grid: &BiomassGrid, built: usize, position: Vec2, energy: f32, colony: u32) {
    let range = if colony != 0 { ACCRETE_RANGE_TRAPPED } else { ACCRETE_RANGE_FREE };
    let range_squared = range * range;
    let mut best: Option<(f32, usize)> = None;
    grid.for_each_within(position, range, |j| {
        if j >= built {
            return;
        }
        let item = items[j];
        if item.colony != colony {
            return;
        }
        let distance_squared = item.position.distance_squared(position);
        if distance_squared > range_squared {
            return;
        }
        match best {
            Some((known, index)) if known < distance_squared || (known == distance_squared && index < j) => {}
            _ => best = Some((distance_squared, j)),
        }
    });
    match best {
        Some((_, j)) => {
            let item = &mut items[j];
            let total = item.energy + energy;
            if total > 0.0 {
                item.position = (item.position * item.energy + position * energy) / total;
            }
            item.energy = total;
        }
        None => items.push(Biomass { position, energy, colony }),
    }
}

/// Funde quem encosta (mesma colônia, ou ambas soltas), em ordem de índice.
/// Conserva energia e centro de massa. Devolve quantas fusões houve.
pub fn merge_touching(items: &mut Vec<Biomass>, grid: &mut BiomassGrid) -> usize {
    if items.len() < 2 {
        return 0;
    }
    grid.build(items);
    let mut alive = vec![true; items.len()];
    let mut merges = 0;
    let mut absorbed: Vec<usize> = Vec::new();
    // V9.2.0: raios calculados uma vez (cada raio custa uma raiz). Só a
    // partícula que absorve muda de energia, e o raio dela é refeito logo
    // depois: os valores são os mesmos de antes.
    let mut radii: Vec<f32> = items.iter().map(|item| item.radius()).collect();
    for i in 0..items.len() {
        if !alive[i] {
            continue;
        }
        absorbed.clear();
        let me = items[i];
        // Cada par é visto pelo lado maior (empate: menor índice), que
        // procura só até 2× o próprio raio: uma bolota gigante não obriga
        // todo mundo a procurar longe.
        let my_radius = radii[i];
        let reach = 2.0 * my_radius + MERGE_SLACK;
        grid.for_each_within(me.position, reach, |j| {
            if j == i || !alive[j] {
                return;
            }
            let other = items[j];
            if other.colony != me.colony {
                return;
            }
            let other_radius = radii[j];
            if other_radius > my_radius || (other_radius == my_radius && j < i) {
                return;
            }
            let touch = my_radius + other_radius + MERGE_SLACK;
            if me.position.distance_squared(other.position) <= touch * touch {
                absorbed.push(j);
            }
        });
        if absorbed.is_empty() {
            continue;
        }
        absorbed.sort_unstable();
        let mut energy = items[i].energy;
        let mut weighted = items[i].position * items[i].energy;
        for &j in &absorbed {
            energy += items[j].energy;
            weighted += items[j].position * items[j].energy;
            alive[j] = false;
            merges += 1;
        }
        if energy > 0.0 {
            items[i].position = weighted / energy;
        }
        items[i].energy = energy;
        radii[i] = items[i].radius();
    }
    if merges > 0 {
        let mut keep = alive.into_iter();
        items.retain(|_| keep.next().unwrap_or(false));
    }
    merges
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bit(x: f32, y: f32, energy: f32) -> Biomass {
        Biomass { position: vec2(x, y), energy, colony: 0 }
    }

    #[test]
    fn radius_grows_with_area() {
        assert!((radius_for_energy(50.0) - 5.0).abs() < 1e-4);
        assert!((radius_for_energy(200.0) - 10.0).abs() < 1e-4);
    }

    #[test]
    fn touching_bits_merge_keeping_energy_and_centre_of_mass() {
        let mut items = vec![bit(100.0, 100.0, 50.0), bit(106.0, 100.0, 150.0), bit(900.0, 900.0, 10.0)];
        let mut grid = BiomassGrid::default();
        assert_eq!(merge_touching(&mut items, &mut grid), 1);
        assert_eq!(items.len(), 2);
        assert!((items[0].energy - 200.0).abs() < 1e-4);
        assert!((items[0].position.x - 104.5).abs() < 1e-3);
    }

    #[test]
    fn trapped_and_free_do_not_merge() {
        let mut items = vec![bit(100.0, 100.0, 50.0), Biomass { colony: 7, ..bit(103.0, 100.0, 50.0) }];
        let mut grid = BiomassGrid::default();
        assert_eq!(merge_touching(&mut items, &mut grid), 0);
    }

    #[test]
    fn gravity_pulls_together_and_zero_gravity_stays_still() {
        let items = vec![bit(100.0, 100.0, 35.0), bit(160.0, 100.0, 35.0)];
        let mut grid = BiomassGrid::default();
        grid.build_free(&items);
        let settings = BiomassSettings::default();
        let steps = displacements(&items, &grid, &settings, |_| Vec2::ZERO, |_| None, 1.0);
        assert!(steps[0].x > 0.0 && steps[1].x < 0.0, "se atraem");
        let still = BiomassSettings { gravity: 0.0, ..settings };
        let steps = displacements(&items, &grid, &still, |_| Vec2::ZERO, |_| None, 1.0);
        assert_eq!(steps, vec![Vec2::ZERO, Vec2::ZERO]);
    }

    #[test]
    fn trapped_biomass_is_pulled_to_its_colony() {
        let items = vec![Biomass { colony: 3, ..bit(100.0, 100.0, 35.0) }];
        let mut grid = BiomassGrid::default();
        grid.build(&items);
        let steps = displacements(&items, &grid, &BiomassSettings::default(), |_| Vec2::ZERO, |c| {
            (c == 3).then_some(vec2(200.0, 100.0))
        }, 1.0);
        assert!(steps[0].x > 0.0);
    }

    #[test]
    fn new_biomass_accretes_onto_a_nearby_blob() {
        let mut items = vec![bit(100.0, 100.0, 100.0)];
        let mut grid = BiomassGrid::default();
        grid.build(&items);
        deposit(&mut items, &grid, 1, vec2(130.0, 100.0), 100.0, 0);
        assert_eq!(items.len(), 1);
        assert!((items[0].energy - 200.0).abs() < 1e-4);
        assert!((items[0].position.x - 115.0).abs() < 1e-3);
        deposit(&mut items, &grid, 1, vec2(1000.0, 100.0), 10.0, 0);
        assert_eq!(items.len(), 2, "longe: partícula nova");
        deposit(&mut items, &grid, 1, vec2(110.0, 100.0), 10.0, 5);
        assert_eq!(items.len(), 3, "presa não cai na solta");
    }

    #[test]
    fn ledger_balance() {
        let ledger = BiomassLedger { opening: 10.0, from_phyto: 5.0, from_cells: 3.0, from_surplus: 2.0, eaten: 4.0, dust: 1.0, red_digested: 0.0, decayed: 0.0 };
        assert!((ledger.balance() - 15.0).abs() < 1e-9);
    }
}
