//! Geometria estática da câmara: máscara de luz solar, paredes e comportas.

#[allow(unused_imports)]
use crate::simulation::mat::Det;
use std::io::{self, Read, Write};

use macroquad::prelude::*;

use crate::config::{WORLD_HEIGHT, WORLD_WIDTH};

pub const OASIS_CENTER: Vec2 = Vec2::new(WORLD_WIDTH * 0.53, WORLD_HEIGHT * 0.50);
pub const OASIS_RADII: Vec2 = Vec2::new(WORLD_WIDTH * 0.39, WORLD_HEIGHT * 0.255);
pub const WALL_HALF_THICKNESS: f32 = 18.0;
/// Mantemos pixels lógicos de 40×40 unidades mesmo após ampliar o mundo.
/// Isso dobra também a resolução útil do editor de paredes.
pub const MAP_GRID_WIDTH: usize = 320;
pub const MAP_GRID_HEIGHT: usize = 180;
const LEGACY_MAP_GRID_WIDTH: usize = 160;
const LEGACY_MAP_GRID_HEIGHT: usize = 90;

/// Mapa raster propositalmente grosseiro: cada pixel lógico ocupa 40×40
/// unidades do mundo. Isso mantém desenho e colisão baratos mesmo com muitas
/// células.
#[derive(Clone)]
pub struct MapDefinition {
    walls: Vec<u8>,
    sunlight: Vec<u8>,
    /// Muda toda vez que a malha de luz muda (V5.1.3). Duas cópias com a
    /// mesma revisão têm a mesma luz, então o mundo só refaz a tabela de luz
    /// quando ela muda de fato. Não vai para o arquivo.
    sun_revision: u64,
    /// V13.1.0: limite da área viva (canto de cima à esquerda até aqui).
    /// No Sandbox é o mundo inteiro; na Placa de Petri é a placa. Não vai
    /// para o arquivo: um mapa lido sempre volta ao mundo inteiro.
    pub arena: Vec2,
    /// V13.6.0: deslocamento da luz (sol que anda). A luz num ponto é a luz
    /// pintada em `ponto − deslocamento`, com volta pelas bordas da arena.
    /// Zero = luz parada (igual às versões antigas). Não vai para o arquivo:
    /// o mundo o refaz a cada tick a partir do tick e da deriva.
    pub sun_offset: Vec2,
}

static NEXT_SUN_REVISION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn next_sun_revision() -> u64 {
    NEXT_SUN_REVISION.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl Default for MapDefinition {
    fn default() -> Self {
        let mut map = Self::empty();
        for y in 0..MAP_GRID_HEIGHT {
            for x in 0..MAP_GRID_WIDTH {
                let position = map.cell_center(x, y);
                let index = map.index(x, y);
                if ellipse_level(position) <= 1.0 {
                    map.sunlight[index] = 255;
                }
                let wall_band = (ellipse_level(position) - 1.0).abs()
                    <= WALL_HALF_THICKNESS * 1.7 / OASIS_RADII.y;
                if wall_band && is_solid_wall_at_angle(ellipse_angle(position)) {
                    map.walls[index] = 1;
                }
            }
        }
        map.touch_sun();
        map
    }
}

impl MapDefinition {
    pub fn empty() -> Self {
        Self {
            walls: vec![0; MAP_GRID_WIDTH * MAP_GRID_HEIGHT],
            sunlight: vec![0; MAP_GRID_WIDTH * MAP_GRID_HEIGHT],
            sun_revision: next_sun_revision(),
            arena: vec2(WORLD_WIDTH, WORLD_HEIGHT),
            sun_offset: Vec2::ZERO,
        }
    }

    fn touch_sun(&mut self) {
        self.sun_revision = next_sun_revision();
    }

    /// Identificador da malha de luz atual (ver `sun_revision`).
    pub fn sun_revision(&self) -> u64 {
        self.sun_revision
    }

    /// Índice da casa da malha que contém o ponto, com a mesma conta da
    /// leitura de luz; `None` fora do mundo.
    pub fn cell_index(&self, position: Vec2) -> Option<usize> {
        self.light_cell_at(position).map(|(x, y)| self.index(x, y))
    }

    /// Número de casas da malha.
    pub fn cell_count(&self) -> usize {
        self.sunlight.len()
    }

    pub fn is_sunlit(&self, position: Vec2) -> bool {
        self.light_cell_at(position)
            .is_some_and(|(x, y)| self.sunlight[self.index(x, y)] != 0)
    }

    /// Luz pintada no ponto, de 0 a 1 (V5.1: cada casa guarda 0–255). A luz
    /// efetiva também depende da luz basal e da intensidade do sol, que
    /// ficam no mundo (`SunSettings`).
    pub fn sunlight_intensity(&self, position: Vec2) -> f32 {
        self.light_cell_at(position)
            .map(|(x, y)| self.sunlight[self.index(x, y)] as f32 / 255.0)
            .unwrap_or(0.0)
    }

    /// Paredes cruas (0/1), para presets de construção.
    pub fn wall_values(&self) -> &[u8] {
        &self.walls
    }

    /// Troca só as paredes (preset de construção). Tamanho errado é ignorado.
    pub fn set_wall_values(&mut self, values: &[u8]) -> bool {
        if values.len() != self.walls.len() {
            return false;
        }
        for (target, value) in self.walls.iter_mut().zip(values) {
            *target = (*value != 0) as u8;
        }
        true
    }

    /// Troca só a malha de luz (preset de sol). Tamanho errado é ignorado.
    pub fn set_sunlight_values(&mut self, values: &[u8]) -> bool {
        if values.len() != self.sunlight.len() {
            return false;
        }
        self.sunlight.copy_from_slice(values);
        self.touch_sun();
        true
    }

    /// Valores crus da malha de luz (0–255), para a interface desenhar.
    pub fn sunlight_values(&self) -> &[u8] {
        &self.sunlight
    }

    /// Pincel de luz. `peak` é a intensidade máxima (0–1) no miolo;
    /// `hardness` (0–1) é a força: 1 pinta a intensidade máxima até a borda,
    /// 0 deixa só o pico no centro, caindo a zero na borda. Pintar usa o
    /// máximo (passar duas vezes não estoura); `erase` tira luz com o mesmo
    /// esmaecimento.
    pub fn paint_sunlight(&mut self, center: Vec2, radius: f32, peak: f32, hardness: f32, erase: bool) {
        let radius = radius.max(1.0);
        let peak = peak.clamp(0.0, 1.0);
        let inner = radius * hardness.clamp(0.0, 1.0);
        let cell_w = WORLD_WIDTH / MAP_GRID_WIDTH as f32;
        let cell_h = WORLD_HEIGHT / MAP_GRID_HEIGHT as f32;
        let x0 = ((center.x - radius) / cell_w).floor().max(0.0) as usize;
        let x1 = (((center.x + radius) / cell_w).ceil() as usize).min(MAP_GRID_WIDTH);
        let y0 = ((center.y - radius) / cell_h).floor().max(0.0) as usize;
        let y1 = (((center.y + radius) / cell_h).ceil() as usize).min(MAP_GRID_HEIGHT);
        for y in y0..y1 {
            for x in x0..x1 {
                let distance = self.cell_center(x, y).distance(center);
                if distance >= radius {
                    continue;
                }
                let weight = if distance <= inner {
                    1.0
                } else {
                    let t = ((radius - distance) / (radius - inner).max(0.001)).clamp(0.0, 1.0);
                    t * t * (3.0 - 2.0 * t)
                };
                let index = self.index(x, y);
                let current = self.sunlight[index] as f32;
                self.sunlight[index] = if erase {
                    (current * (1.0 - weight)).round() as u8
                } else {
                    current.max((peak * weight * 255.0).round()) as u8
                };
            }
        }
        self.touch_sun();
    }

    /// Máscara de paredes crua (`MAP_GRID_WIDTH × MAP_GRID_HEIGHT`). Usada
    /// por caches que precisam saber se a geometria mudou.
    pub fn wall_mask(&self) -> &[u8] {
        &self.walls
    }

    pub fn is_wall(&self, position: Vec2) -> bool {
        self.cell_at(position)
            .is_some_and(|(x, y)| self.walls[self.index(x, y)] != 0)
    }

    /// Consulta barata de linha de visão. A amostragem percorre metade de uma
    /// célula lógica por vez, portanto um muro pintado não deixa passar um
    /// sensor de alimento pelo vão entre dois pixels da grade.
    pub fn has_clear_line(&self, from: Vec2, to: Vec2) -> bool {
        let distance = from.distance(to);
        let step = self.cell_size().x.min(self.cell_size().y) * 0.5;
        let samples = (distance / step).ceil().max(1.0) as usize;
        let delta = to - from;
        for sample_index in 1..=samples {
            // Equivale a `from.lerp(to, fraction)`, mas evita criar Vec2,
            // Option e chamar `is_wall` para cada amostra. Esta rotina é
            // quente tanto para sensores de alimento quanto para a malha
            // química de feromônios.
            let fraction = sample_index as f32 / samples as f32;
            let sample_x = from.x + delta.x * fraction;
            let sample_y = from.y + delta.y * fraction;
            if !(0.0..WORLD_WIDTH).contains(&sample_x) || !(0.0..WORLD_HEIGHT).contains(&sample_y) {
                continue;
            }
            let x = (sample_x / WORLD_WIDTH * MAP_GRID_WIDTH as f32) as usize;
            let y = (sample_y / WORLD_HEIGHT * MAP_GRID_HEIGHT as f32) as usize;
            if self.walls[y * MAP_GRID_WIDTH + x] != 0 {
                return false;
            }
        }
        true
    }

    /// Indica se algum pixel de parede pode tocar o disco informado. É uma
    /// consulta conservadora: `true` pode incluir uma parede que a linha não
    /// alcançará, mas `false` garante que nenhuma linha inteiramente dentro
    /// desse disco pode ser bloqueada.
    pub fn has_wall_within_distance(&self, position: Vec2, distance: f32) -> bool {
        let cell_size = self.cell_size();
        let min_x = ((position.x - distance) / cell_size.x).floor().max(0.0) as usize;
        let max_x = ((position.x + distance) / cell_size.x)
            .ceil()
            .min(MAP_GRID_WIDTH as f32 - 1.0) as usize;
        let min_y = ((position.y - distance) / cell_size.y).floor().max(0.0) as usize;
        let max_y = ((position.y + distance) / cell_size.y)
            .ceil()
            .min(MAP_GRID_HEIGHT as f32 - 1.0) as usize;
        let distance_squared = distance * distance;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if self.walls[self.index(x, y)] == 0 {
                    continue;
                }
                let left = x as f32 * cell_size.x;
                let right = left + cell_size.x;
                let top = y as f32 * cell_size.y;
                let bottom = top + cell_size.y;
                let nearest_x = position.x.clamp(left, right);
                let nearest_y = position.y.clamp(top, bottom);
                if position.distance_squared(vec2(nearest_x, nearest_y)) <= distance_squared {
                    return true;
                }
            }
        }
        false
    }

    #[cfg(test)]
    fn has_clear_line_reference(&self, from: Vec2, to: Vec2) -> bool {
        let distance = from.distance(to);
        let step = self.cell_size().x.min(self.cell_size().y) * 0.5;
        let samples = (distance / step).ceil().max(1.0) as usize;
        (1..=samples).all(|index| !self.is_wall(from.lerp(to, index as f32 / samples as f32)))
    }

    pub fn paint_wall(&mut self, position: Vec2, enabled: bool) {
        self.paint_wall_brush(position, enabled, 0);
    }

    /// Pinta um disco de pixels lógicos. `radius_pixels = 0` preserva o
    /// comportamento antigo de um único pixel.
    pub fn paint_wall_brush(&mut self, position: Vec2, enabled: bool, radius_pixels: u8) {
        if let Some((x, y)) = self.cell_at(position) {
            let radius = radius_pixels as i32;
            for offset_y in -radius..=radius {
                for offset_x in -radius..=radius {
                    if offset_x * offset_x + offset_y * offset_y > radius * radius {
                        continue;
                    }
                    let target_x = x as i32 + offset_x;
                    let target_y = y as i32 + offset_y;
                    if target_x >= 0
                        && target_y >= 0
                        && target_x < MAP_GRID_WIDTH as i32
                        && target_y < MAP_GRID_HEIGHT as i32
                    {
                        let index = self.index(target_x as usize, target_y as usize);
                        self.walls[index] = enabled as u8;
                    }
                }
            }
        }
    }

    pub fn logical_pixel_size(&self) -> Vec2 {
        self.cell_size()
    }

    pub fn clear_sunlight(&mut self) {
        self.sunlight.fill(0);
        self.touch_sun();
    }

    pub fn set_sunlight_polygon(&mut self, polygon: &[Vec2]) {
        self.clear_sunlight();
        if polygon.len() < 3 {
            return;
        }
        for y in 0..MAP_GRID_HEIGHT {
            for x in 0..MAP_GRID_WIDTH {
                let index = self.index(x, y);
                self.sunlight[index] = point_in_polygon(self.cell_center(x, y), polygon) as u8 * 255;
            }
        }
        self.touch_sun();
    }

    pub fn has_sunlight_area(&self) -> bool {
        self.sunlight.iter().any(|&value| value != 0)
    }

    pub fn wall_cells(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.walls.iter().enumerate().filter_map(|(index, value)| {
            (*value != 0).then_some((index % MAP_GRID_WIDTH, index / MAP_GRID_WIDTH))
        })
    }

    pub fn sunlight_cells(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.sunlight
            .iter()
            .enumerate()
            .filter_map(|(index, value)| {
                (*value != 0).then_some((index % MAP_GRID_WIDTH, index / MAP_GRID_WIDTH))
            })
    }

    /// Igual a `constrain_to_walls`, mas pula todo o teste quando a parede
    /// mais próxima está além do raio do corpo: nesse caso nenhum dos pontos
    /// que `overlaps_wall` examina pode cair numa parede.
    pub fn constrain_to_walls_fast(
        &self,
        position: Vec2,
        previous: Vec2,
        radius: f32,
        clearance: &WallClearance,
    ) -> Vec2 {
        if clearance.lower_bound(position) > radius {
            return position;
        }
        self.constrain_to_walls(position, previous, radius)
    }

    pub fn constrain_to_walls(&self, position: Vec2, previous: Vec2, radius: f32) -> Vec2 {
        if !self.overlaps_wall(position, radius) {
            return position;
        }
        if !self.overlaps_wall(previous, radius) {
            return previous;
        }
        // V9.5.0: já estava encostando (parede pintada em cima, membrana que
        // engrossou, reserva que cresceu): empurra para fora pela normal.
        self.resolve_wall_overlap(position, radius)
    }

    /// V9.5.0: tira o disco de dentro das paredes e da borda do mundo,
    /// empurrando pela normal da parede (até 4 passos de no máximo uma casa).
    pub fn resolve_wall_overlap(&self, mut position: Vec2, radius: f32) -> Vec2 {
        for _ in 0..4 {
            if !self.overlaps_wall(position, radius) {
                break;
            }
            position += self.wall_push(position, radius);
        }
        position
    }

    /// Soma das penetrações (direção × profundidade) das casas de parede e da
    /// borda do mundo dentro do disco, limitada a uma casa por passo.
    fn wall_push(&self, position: Vec2, radius: f32) -> Vec2 {
        let cell_size = self.cell_size();
        let mut push = Vec2::ZERO;
        let r = radius.min(WORLD_HEIGHT * 0.5);
        if position.x < r {
            push.x += r - position.x;
        }
        if position.x > WORLD_WIDTH - r {
            push.x -= position.x - (WORLD_WIDTH - r);
        }
        if position.y < r {
            push.y += r - position.y;
        }
        if position.y > WORLD_HEIGHT - r {
            push.y -= position.y - (WORLD_HEIGHT - r);
        }
        let min_x = ((position.x - radius) / cell_size.x).floor().max(0.0) as usize;
        let max_x = ((position.x + radius) / cell_size.x).ceil().clamp(0.0, MAP_GRID_WIDTH as f32 - 1.0) as usize;
        let min_y = ((position.y - radius) / cell_size.y).floor().max(0.0) as usize;
        let max_y = ((position.y + radius) / cell_size.y).ceil().clamp(0.0, MAP_GRID_HEIGHT as f32 - 1.0) as usize;
        let mut deepest = 0.0f32;
        let mut wall_sum = Vec2::ZERO;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if self.walls[self.index(x, y)] == 0 {
                    continue;
                }
                let left = x as f32 * cell_size.x;
                let top = y as f32 * cell_size.y;
                let nearest = vec2(position.x.clamp(left, left + cell_size.x), position.y.clamp(top, top + cell_size.y));
                let offset = position - nearest;
                let distance = offset.length();
                let (direction, depth) = if distance > 1e-4 {
                    (offset / distance, radius - distance)
                } else {
                    // Centro dentro da parede: sai pelo lado do centro da casa.
                    let away = position - vec2(left + cell_size.x * 0.5, top + cell_size.y * 0.5);
                    (away.try_normalize().unwrap_or(vec2(1.0, 0.0)), radius + cell_size.x * 0.5)
                };
                if depth > 0.0 {
                    wall_sum += direction * depth;
                    deepest = deepest.max(depth);
                }
            }
        }
        // Várias casas da mesma parede somariam a mesma penetração: usa a
        // direção média e a maior profundidade.
        if deepest > 0.0 {
            push += wall_sum.try_normalize().unwrap_or(Vec2::ZERO) * (deepest + 0.25);
        }
        let limit = cell_size.x.min(cell_size.y);
        if push.length() > limit {
            push = push.normalize() * limit;
        }
        push
    }

    /// Alternativa neutra para fundadores: evita concentrá-los no centro se
    /// uma categoria de terreno não tiver área disponível.
    pub fn random_free_point(&self, mut random: impl FnMut() -> f32, radius: f32) -> Vec2 {
        for _ in 0..480 {
            let position = vec2(
                radius + random() * (self.arena.x - 2.0 * radius),
                radius + random() * (self.arena.y - 2.0 * radius),
            );
            if !self.overlaps_wall(position, radius) {
                return position;
            }
        }
        for y in 0..MAP_GRID_HEIGHT {
            for x in 0..MAP_GRID_WIDTH {
                let position = self.cell_center(x, y);
                if !self.overlaps_wall(position, radius) {
                    return position;
                }
            }
        }
        vec2(radius, radius)
    }

    pub fn write_to(&self, writer: &mut impl Write) -> io::Result<()> {
        writer.write_all(&self.walls)?;
        writer.write_all(&self.sunlight)
    }

    pub fn read_from(reader: &mut impl Read) -> io::Result<Self> {
        let mut map = Self::empty();
        reader.read_exact(&mut map.walls)?;
        reader.read_exact(&mut map.sunlight)?;
        if map.walls.iter().any(|value| *value > 1) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "máscara de mapa inválida",
            ));
        }
        // Mapas de antes da V5.1 guardavam o sol como 0/1: 1 vira luz máxima.
        if map.sunlight.iter().all(|value| *value <= 1) {
            for value in &mut map.sunlight {
                *value *= 255;
            }
        }
        map.touch_sun();
        Ok(map)
    }

    /// Lê mapas gravados quando o mundo tinha metade da largura e da altura.
    /// Cada pixel antigo é expandido para uma área 2×2, preservando a forma
    /// relativa ao migrar a câmera para a malha atual.
    pub fn read_legacy_from(reader: &mut impl Read) -> io::Result<Self> {
        let legacy_len = LEGACY_MAP_GRID_WIDTH * LEGACY_MAP_GRID_HEIGHT;
        let mut legacy_walls = vec![0; legacy_len];
        let mut legacy_sunlight = vec![0; legacy_len];
        reader.read_exact(&mut legacy_walls)?;
        reader.read_exact(&mut legacy_sunlight)?;
        if legacy_walls.iter().any(|value| *value > 1)
            || legacy_sunlight.iter().any(|value| *value > 1)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "máscara de mapa legado inválida",
            ));
        }
        let mut map = Self::empty();
        for legacy_y in 0..LEGACY_MAP_GRID_HEIGHT {
            for legacy_x in 0..LEGACY_MAP_GRID_WIDTH {
                let legacy_index = legacy_y * LEGACY_MAP_GRID_WIDTH + legacy_x;
                for y in 0..2 {
                    for x in 0..2 {
                        let target_x = legacy_x * 2 + x;
                        let target_y = legacy_y * 2 + y;
                        let target_index = map.index(target_x, target_y);
                        map.walls[target_index] = legacy_walls[legacy_index];
                        map.sunlight[target_index] = legacy_sunlight[legacy_index] * 255;
                    }
                }
            }
        }
        map.touch_sun();
        Ok(map)
    }

    pub fn cell_center(&self, x: usize, y: usize) -> Vec2 {
        vec2(
            (x as f32 + 0.5) / MAP_GRID_WIDTH as f32 * WORLD_WIDTH,
            (y as f32 + 0.5) / MAP_GRID_HEIGHT as f32 * WORLD_HEIGHT,
        )
    }

    /// V9.5.0: teste exato do disco (antes eram 9 pontos, e paredes finas
    /// passavam entre eles) e a borda do mundo conta como parede.
    pub fn overlaps_wall(&self, position: Vec2, radius: f32) -> bool {
        let r = radius.min(WORLD_HEIGHT * 0.5) - 1e-3;
        if position.x < r || position.y < r || position.x > WORLD_WIDTH - r || position.y > WORLD_HEIGHT - r {
            return true;
        }
        self.has_wall_within_distance(position, radius)
    }

    fn cell_at(&self, position: Vec2) -> Option<(usize, usize)> {
        if !(0.0..WORLD_WIDTH).contains(&position.x) || !(0.0..WORLD_HEIGHT).contains(&position.y) {
            return None;
        }
        Some((
            (position.x / WORLD_WIDTH * MAP_GRID_WIDTH as f32) as usize,
            (position.y / WORLD_HEIGHT * MAP_GRID_HEIGHT as f32) as usize,
        ))
    }

    /// V13.6.0: casa da malha de luz que ilumina o ponto. Sem deslocamento é
    /// a mesma conta de sempre (`cell_at`); com ele, o ponto recua o
    /// deslocamento e dá a volta pelas bordas da arena, então a mancha que
    /// sai por um lado entra pelo outro.
    #[inline]
    fn light_cell_at(&self, position: Vec2) -> Option<(usize, usize)> {
        if self.sun_offset == Vec2::ZERO {
            return self.cell_at(position);
        }
        self.cell_at(self.light_source_point(position))
    }

    /// V13.6.0: ponto da malha pintada que ilumina `position` agora.
    pub fn light_source_point(&self, position: Vec2) -> Vec2 {
        if self.sun_offset == Vec2::ZERO {
            return position;
        }
        let wrap = |value: f32, offset: f32, size: f32| {
            if size <= 0.0 {
                value
            } else {
                (value - offset).rem_euclid(size)
            }
        };
        vec2(
            wrap(position.x, self.sun_offset.x, self.arena.x),
            wrap(position.y, self.sun_offset.y, self.arena.y),
        )
    }

    fn index(&self, x: usize, y: usize) -> usize {
        y * MAP_GRID_WIDTH + x
    }

    fn cell_size(&self) -> Vec2 {
        vec2(
            WORLD_WIDTH / MAP_GRID_WIDTH as f32,
            WORLD_HEIGHT / MAP_GRID_HEIGHT as f32,
        )
    }
}

// As duas entradas desenhadas no mapa: uma no noroeste e outra no sudeste.
const NORTHWEST_GATE_ANGLE: f32 = -2.02;
const SOUTHEAST_GATE_ANGLE: f32 = 0.82;
const GATE_HALF_ANGLE: f32 = 0.23;

pub fn is_sunlit(position: Vec2) -> bool {
    ellipse_level(position) <= 1.0
}

pub fn ellipse_level(position: Vec2) -> f32 {
    let offset = position - OASIS_CENTER;
    ((offset.x / OASIS_RADII.x).powi(2) + (offset.y / OASIS_RADII.y).powi(2)).sqrt()
}

pub fn ellipse_angle(position: Vec2) -> f32 {
    let offset = position - OASIS_CENTER;
    (offset.y / OASIS_RADII.y).datan2(offset.x / OASIS_RADII.x)
}

pub fn is_solid_wall_at_angle(angle: f32) -> bool {
    angular_distance(angle, NORTHWEST_GATE_ANGLE) > GATE_HALF_ANGLE
        && angular_distance(angle, SOUTHEAST_GATE_ANGLE) > GATE_HALF_ANGLE
}

/// Impede que um centro atravesse a parede oval; nas duas comportas ele passa.
/// O raio do corpo participa da margem, portanto células grandes não vazam pelo muro.
#[cfg(test)]
fn constrain_to_walls(position: Vec2, previous: Vec2, radius: f32) -> Vec2 {
    let previous_level = ellipse_level(previous);
    let current_level = ellipse_level(position);
    let angle = ellipse_angle(position);
    if !is_solid_wall_at_angle(angle) {
        return position;
    }

    let clearance = (WALL_HALF_THICKNESS + radius) / OASIS_RADII.y;
    let inside_limit = 1.0 - clearance;
    let outside_limit = 1.0 + clearance;
    let crossed_from_inside = previous_level <= 1.0 && current_level > inside_limit;
    let crossed_from_outside = previous_level > 1.0 && current_level < outside_limit;
    let started_in_wall = current_level >= inside_limit && current_level <= outside_limit;
    if !(crossed_from_inside || crossed_from_outside || started_in_wall) {
        return position;
    }

    let keep_inside = if (previous_level - 1.0).abs() < 0.001 {
        current_level < 1.0
    } else {
        previous_level < 1.0
    };
    point_on_ellipse(
        angle,
        if keep_inside {
            inside_limit
        } else {
            outside_limit
        },
    )
}

#[cfg(test)]
fn point_on_ellipse(angle: f32, scale: f32) -> Vec2 {
    OASIS_CENTER
        + vec2(
            angle.dcos() * OASIS_RADII.x * scale,
            angle.dsin() * OASIS_RADII.y * scale,
        )
}

fn angular_distance(left: f32, right: f32) -> f32 {
    let difference = (left - right + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    difference.abs()
}

fn point_in_polygon(point: Vec2, polygon: &[Vec2]) -> bool {
    let mut inside = false;
    for index in 0..polygon.len() {
        let current = polygon[index];
        let previous = polygon[(index + polygon.len() - 1) % polygon.len()];
        let crosses = (current.y > point.y) != (previous.y > point.y)
            && point.x
                < (previous.x - current.x) * (point.y - current.y) / (previous.y - current.y)
                    + current.x;
        if crosses {
            inside = !inside;
        }
    }
    inside
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v9_5_disc_overlapping_a_wall_is_pushed_out_along_the_normal() {
        let mut map = MapDefinition::empty();
        let wall = vec2(4_000.0, 3_000.0);
        map.paint_wall(wall, true);
        // Disco grande encostando na parede pela direita.
        let start = vec2(4_070.0, 3_020.0);
        assert!(map.overlaps_wall(start, 40.0));
        let out = map.resolve_wall_overlap(start, 40.0);
        assert!(!map.overlaps_wall(out, 40.0), "saiu da parede");
        assert!(out.x > start.x, "saiu pelo lado de onde veio");
        assert!((out.y - start.y).abs() < 1.0);
        // A borda do mundo também conta.
        let corner = map.resolve_wall_overlap(vec2(3.0, 3.0), 20.0);
        assert!(corner.x >= 19.9 && corner.y >= 19.9);
    }

    #[test]
    fn wall_clearance_never_overstates_the_distance_to_a_wall() {
        let map = MapDefinition::default();
        let mut clearance = WallClearance::default();
        assert!(clearance.refresh(&map));
        assert!(!clearance.refresh(&map));
        let pixel = WORLD_WIDTH / MAP_GRID_WIDTH as f32;
        for step in 0..4_000 {
            let position = vec2(
                (step as f32 * 0.618_034).fract() * WORLD_WIDTH,
                (step as f32 * 0.414_214).fract() * WORLD_HEIGHT,
            );
            let bound = clearance.lower_bound(position);
            if bound.is_finite() && bound > 0.0 {
                assert!(!map.has_wall_within_distance(position, bound - 0.01));
            }
            // Toda linha mais curta que o limite é livre.
            for angle in 0..8 {
                let direction = crate::simulation::mat::de_angulo(angle as f32 * 0.785_4);
                let length = bound.min(700.0) * 0.999;
                if length > pixel {
                    assert!(map.has_clear_line(position, position + direction * length));
                }
            }
        }
        let mut empty = WallClearance::default();
        empty.refresh(&MapDefinition::empty());
        assert_eq!(empty.lower_bound(vec2(100.0, 100.0)), f32::INFINITY);
    }

    #[test]
    fn oasis_center_is_sunlit_and_corner_is_unlit() {
        assert!(is_sunlit(OASIS_CENTER));
        assert!(!is_sunlit(Vec2::ZERO));
    }

    #[test]
    fn wall_blocks_crossing_but_gate_allows_it() {
        let wall_angle = 0.0;
        let blocked = constrain_to_walls(
            point_on_ellipse(wall_angle, 1.1),
            point_on_ellipse(wall_angle, 0.9),
            5.0,
        );
        assert!(ellipse_level(blocked) < 1.0);

        let allowed = constrain_to_walls(
            point_on_ellipse(NORTHWEST_GATE_ANGLE, 1.1),
            point_on_ellipse(NORTHWEST_GATE_ANGLE, 0.9),
            5.0,
        );
        assert!(ellipse_level(allowed) > 1.0);
    }

    #[test]
    fn light_brush_strength_controls_the_edge() {
        let center = vec2(4_000.0, 3_000.0);
        let mut hard = MapDefinition::empty();
        hard.paint_sunlight(center, 800.0, 0.5, 1.0, false);
        let mut soft = MapDefinition::empty();
        soft.paint_sunlight(center, 800.0, 0.5, 0.0, false);
        // Centro: intensidade máxima nos dois.
        assert!((hard.sunlight_intensity(center) - 0.5).abs() < 0.01);
        assert!((soft.sunlight_intensity(center) - 0.5).abs() < 0.03);
        // Perto da borda: o duro ainda pinta tudo; o suave quase nada.
        let edge = center + vec2(700.0, 0.0);
        assert!((hard.sunlight_intensity(edge) - 0.5).abs() < 0.01);
        assert!(soft.sunlight_intensity(edge) < 0.05);
        // Fora do raio não pinta; passar de novo não estoura.
        assert_eq!(hard.sunlight_intensity(center + vec2(900.0, 0.0)), 0.0);
        hard.paint_sunlight(center, 800.0, 0.5, 1.0, false);
        assert!((hard.sunlight_intensity(center) - 0.5).abs() < 0.01);
        // Sombra tira a luz com o mesmo pincel.
        hard.paint_sunlight(center, 800.0, 1.0, 1.0, true);
        assert_eq!(hard.sunlight_intensity(center), 0.0);
    }

    #[test]
    fn old_binary_sun_reads_as_full_light() {
        let mut old = MapDefinition::empty();
        let index = old.index(10, 10);
        old.sunlight[index] = 1;
        let mut bytes = Vec::new();
        old.write_to(&mut bytes).unwrap();
        let read = MapDefinition::read_from(&mut std::io::Cursor::new(bytes)).unwrap();
        assert_eq!(read.sunlight[index], 255);
    }

    #[test]
    fn lasso_replaces_the_sunlight_mask() {
        let mut map = MapDefinition::empty();
        let polygon = [
            vec2(1_000.0, 1_000.0),
            vec2(2_000.0, 1_000.0),
            vec2(2_000.0, 2_000.0),
            vec2(1_000.0, 2_000.0),
        ];
        map.set_sunlight_polygon(&polygon);

        assert!(map.is_sunlit(vec2(1_500.0, 1_500.0)));
        assert!(!map.is_sunlit(vec2(3_000.0, 1_500.0)));
    }

    #[test]
    fn optimized_line_of_sight_keeps_the_original_sampling_decision() {
        let map = MapDefinition::default();
        let mut state = 0x4d59_5df4_d0f3_3173u64;
        let next_unit = |state: &mut u64| {
            *state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (*state >> 40) as f32 / (1u32 << 24) as f32
        };
        for _ in 0..1_024 {
            let from = vec2(
                next_unit(&mut state) * WORLD_WIDTH,
                next_unit(&mut state) * WORLD_HEIGHT,
            );
            let to = vec2(
                next_unit(&mut state) * WORLD_WIDTH,
                next_unit(&mut state) * WORLD_HEIGHT,
            );
            assert_eq!(
                map.has_clear_line(from, to),
                map.has_clear_line_reference(from, to),
                "a linha entre {from:?} e {to:?} mudou de resultado"
            );
        }
    }
}

/// Distância, em pixels lógicos (métrica de Chebyshev), de cada pixel do mapa
/// até o pixel de parede mais próximo. Serve para provar, sem traçar a linha,
/// que um segmento curto não encontra parede: se todo pixel de parede está a
/// mais de `d` unidades, nenhuma linha de comprimento menor que `d` saindo
/// daquele ponto pode tocar uma parede. O resultado das consultas de linha de
/// visão continua o mesmo; só deixamos de calcular as que já sabemos livres.
#[derive(Default)]
pub struct WallClearance {
    walls: Vec<u8>,
    cells: Vec<u16>,
}

impl Clone for WallClearance {
    /// Cópias do mundo recalculam sob demanda.
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl WallClearance {
    /// Recalcula somente se as paredes mudaram desde a última chamada.
    /// Retorna `true` quando recalculou.
    pub fn refresh(&mut self, map: &MapDefinition) -> bool {
        if !self.cells.is_empty() && self.walls == map.walls {
            return false;
        }
        self.walls.clear();
        self.walls.extend_from_slice(&map.walls);
        let (width, height) = (MAP_GRID_WIDTH, MAP_GRID_HEIGHT);
        let far = u16::MAX;
        self.cells = map
            .walls
            .iter()
            .map(|wall| if *wall != 0 { 0 } else { far })
            .collect();
        // Transformada de distância de Chebyshev em duas passadas: exata
        // para vizinhança de 8.
        let at = |x: usize, y: usize| y * width + x;
        for y in 0..height {
            for x in 0..width {
                let mut best = self.cells[at(x, y)];
                if x > 0 {
                    best = best.min(self.cells[at(x - 1, y)].saturating_add(1));
                }
                if y > 0 {
                    best = best.min(self.cells[at(x, y - 1)].saturating_add(1));
                    if x > 0 {
                        best = best.min(self.cells[at(x - 1, y - 1)].saturating_add(1));
                    }
                    if x + 1 < width {
                        best = best.min(self.cells[at(x + 1, y - 1)].saturating_add(1));
                    }
                }
                self.cells[at(x, y)] = best;
            }
        }
        for y in (0..height).rev() {
            for x in (0..width).rev() {
                let mut best = self.cells[at(x, y)];
                if x + 1 < width {
                    best = best.min(self.cells[at(x + 1, y)].saturating_add(1));
                }
                if y + 1 < height {
                    best = best.min(self.cells[at(x, y + 1)].saturating_add(1));
                    if x + 1 < width {
                        best = best.min(self.cells[at(x + 1, y + 1)].saturating_add(1));
                    }
                    if x > 0 {
                        best = best.min(self.cells[at(x - 1, y + 1)].saturating_add(1));
                    }
                }
                self.cells[at(x, y)] = best;
            }
        }
        true
    }

    /// Limite inferior da distância, em unidades do mundo, entre `position`
    /// e qualquer pixel de parede. `f32::INFINITY` quando não há parede.
    /// Conservador: o valor real é sempre maior ou igual.
    pub fn lower_bound(&self, position: Vec2) -> f32 {
        if self.cells.is_empty()
            || !(0.0..WORLD_WIDTH).contains(&position.x)
            || !(0.0..WORLD_HEIGHT).contains(&position.y)
        {
            return 0.0;
        }
        let x = (position.x / WORLD_WIDTH * MAP_GRID_WIDTH as f32) as usize;
        let y = (position.y / WORLD_HEIGHT * MAP_GRID_HEIGHT as f32) as usize;
        let steps = self.cells[y.min(MAP_GRID_HEIGHT - 1) * MAP_GRID_WIDTH + x.min(MAP_GRID_WIDTH - 1)];
        if steps == u16::MAX {
            return f32::INFINITY;
        }
        // Pixels a k passos de Chebyshev ficam separados por ao menos k−1
        // pixels inteiros no eixo maior. A margem de 1 unidade cobre o
        // arredondamento das amostras de `has_clear_line`.
        let pixel = (WORLD_WIDTH / MAP_GRID_WIDTH as f32).min(WORLD_HEIGHT / MAP_GRID_HEIGHT as f32);
        (steps.saturating_sub(1) as f32 * pixel - 1.0).max(0.0)
    }
}
