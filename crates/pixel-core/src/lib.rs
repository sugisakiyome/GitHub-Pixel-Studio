//! Validated artwork, layers, and geometry for the browser and native clients.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub mod generators;

pub const MAX_PIXELS: usize = 1_048_576;
pub const MAX_LAYERS: usize = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
#[repr(u8)]
pub enum Level {
    #[default]
    Empty = 0,
    Low = 1,
    Medium = 2,
    High = 3,
    Max = 4,
}

impl Level {
    pub const ALL: [Self; 5] = [Self::Empty, Self::Low, Self::Medium, Self::High, Self::Max];
}

impl TryFrom<u8> for Level {
    type Error = &'static str;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::ALL
            .get(usize::from(value))
            .copied()
            .ok_or("level must be 0–4")
    }
}

impl From<Level> for u8 {
    fn from(level: Level) -> Self {
        level as u8
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: usize,
    pub y: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "ArtData", into = "ArtData")]
pub struct PixelArt {
    width: usize,
    height: usize,
    pixels: Vec<Level>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ArtData {
    width: usize,
    height: usize,
    pixels: Vec<Level>,
}

fn area(width: usize, height: usize) -> Result<usize, &'static str> {
    width
        .checked_mul(height)
        .filter(|&n| n > 0 && n <= MAX_PIXELS)
        .ok_or("invalid canvas size")
}

impl TryFrom<ArtData> for PixelArt {
    type Error = &'static str;

    fn try_from(data: ArtData) -> Result<Self, Self::Error> {
        Self::from_pixels(data.width, data.height, data.pixels)
    }
}

impl From<PixelArt> for ArtData {
    fn from(art: PixelArt) -> Self {
        Self {
            width: art.width,
            height: art.height,
            pixels: art.pixels,
        }
    }
}

impl PixelArt {
    pub fn new(width: usize, height: usize) -> Result<Self, &'static str> {
        Self::from_pixels(width, height, vec![Level::Empty; area(width, height)?])
    }

    pub fn from_pixels(
        width: usize,
        height: usize,
        pixels: Vec<Level>,
    ) -> Result<Self, &'static str> {
        if area(width, height)? != pixels.len() {
            return Err("pixel length does not match dimensions");
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }
    pub fn height(&self) -> usize {
        self.height
    }
    pub fn pixels(&self) -> &[Level] {
        &self.pixels
    }

    pub fn get(&self, point: Point) -> Option<Level> {
        index(self.width, self.height, point).map(|i| self.pixels[i])
    }

    pub fn set(&mut self, point: Point, level: Level) -> bool {
        let Some(i) = index(self.width, self.height, point) else {
            return false;
        };
        let changed = self.pixels[i] != level;
        self.pixels[i] = level;
        changed
    }
}

fn index(width: usize, height: usize, point: Point) -> Option<usize> {
    (point.x < width && point.y < height).then(|| point.y * width + point.x)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Layer {
    name: String,
    visible: bool,
    pixels: Vec<Option<Level>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "LayerData", into = "LayerData")]
pub struct Layers {
    width: usize,
    height: usize,
    layers: Vec<Layer>,
    active: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct LayerData {
    width: usize,
    height: usize,
    layers: Vec<Layer>,
    active: usize,
}

impl TryFrom<LayerData> for Layers {
    type Error = &'static str;
    fn try_from(data: LayerData) -> Result<Self, Self::Error> {
        let size = area(data.width, data.height)?;
        if data.layers.is_empty()
            || data.layers.len() > MAX_LAYERS
            || data.active >= data.layers.len()
            || data
                .layers
                .iter()
                .any(|layer| layer.pixels.len() != size || !valid_name(&layer.name))
        {
            return Err("invalid layers");
        }
        Ok(Self {
            width: data.width,
            height: data.height,
            layers: data.layers,
            active: data.active,
        })
    }
}

impl From<Layers> for LayerData {
    fn from(value: Layers) -> Self {
        Self {
            width: value.width,
            height: value.height,
            layers: value.layers,
            active: value.active,
        }
    }
}

fn valid_name(name: &str) -> bool {
    !name.trim().is_empty() && name.chars().count() <= 64 && !name.chars().any(char::is_control)
}

impl Layers {
    pub fn new(width: usize, height: usize) -> Result<Self, &'static str> {
        let size = area(width, height)?;
        Ok(Self {
            width,
            height,
            layers: vec![Layer {
                name: "Layer 1".into(),
                visible: true,
                pixels: vec![None; size],
            }],
            active: 0,
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }
    pub fn height(&self) -> usize {
        self.height
    }
    pub fn len(&self) -> usize {
        self.layers.len()
    }
    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }
    pub fn active(&self) -> usize {
        self.active
    }
    pub fn name(&self, at: usize) -> Option<&str> {
        self.layers.get(at).map(|l| l.name.as_str())
    }
    pub fn visible(&self, at: usize) -> bool {
        self.layers.get(at).is_some_and(|l| l.visible)
    }
    pub fn active_visible(&self) -> bool {
        self.visible(self.active)
    }

    pub fn select(&mut self, at: usize) {
        if at < self.layers.len() {
            self.active = at;
        }
    }

    pub fn rename(&mut self, at: usize, name: &str) -> bool {
        let name = name.trim();
        let Some(layer) = self.layers.get_mut(at) else {
            return false;
        };
        if !valid_name(name) || layer.name == name {
            return false;
        }
        layer.name = name.into();
        true
    }

    pub fn toggle(&mut self, at: usize) {
        if let Some(layer) = self.layers.get_mut(at) {
            layer.visible = !layer.visible;
        }
    }

    pub fn add(&mut self) -> bool {
        if self.layers.len() == MAX_LAYERS {
            return false;
        }
        let mut n = self.layers.len() + 1;
        while self
            .layers
            .iter()
            .any(|layer| layer.name == format!("Layer {n}"))
        {
            n += 1;
        }
        let at = self.active + 1;
        self.layers.insert(
            at,
            Layer {
                name: format!("Layer {n}"),
                visible: true,
                pixels: vec![None; self.width * self.height],
            },
        );
        self.active = at;
        true
    }

    /// Add generated artwork above the existing layers, preserving the date mask.
    /// Empty levels may be opaque (for an exact image conversion) or transparent.
    pub fn add_art(
        &mut self,
        name: &str,
        art: &PixelArt,
        mask: &[bool],
        transparent_empty: bool,
    ) -> Result<(), &'static str> {
        if self.layers.len() >= MAX_LAYERS {
            return Err("layer limit reached");
        }
        if !valid_name(name)
            || art.width() != self.width
            || art.height() != self.height
            || mask.len() != art.pixels().len()
        {
            return Err("generated artwork does not match the canvas");
        }
        if art
            .pixels()
            .iter()
            .zip(mask)
            .any(|(&level, &valid)| !valid && level != Level::Empty)
        {
            return Err("generated artwork contains an unavailable date");
        }
        let pixels = art
            .pixels()
            .iter()
            .zip(mask)
            .map(|(&level, &valid)| {
                (valid && (!transparent_empty || level != Level::Empty)).then_some(level)
            })
            .collect();
        self.layers.push(Layer {
            name: name.trim().into(),
            visible: true,
            pixels,
        });
        self.active = self.layers.len() - 1;
        Ok(())
    }

    pub fn remove_active(&mut self) -> bool {
        if self.layers.len() == 1 {
            return false;
        }
        self.layers.remove(self.active);
        self.active = self.active.min(self.layers.len() - 1);
        true
    }

    pub fn move_active(&mut self, higher: bool) -> bool {
        let to = if higher {
            self.active.checked_add(1)
        } else {
            self.active.checked_sub(1)
        };
        let Some(to) = to.filter(|&i| i < self.layers.len()) else {
            return false;
        };
        self.layers.swap(self.active, to);
        self.active = to;
        true
    }

    pub fn composite(&self) -> PixelArt {
        let mut result = vec![Level::Empty; self.width * self.height];
        for layer in self.layers.iter().filter(|layer| layer.visible) {
            for (destination, pixel) in result.iter_mut().zip(&layer.pixels) {
                if let Some(level) = pixel {
                    *destination = *level;
                }
            }
        }
        PixelArt {
            width: self.width,
            height: self.height,
            pixels: result,
        }
    }

    pub fn paint(&mut self, point: Point, value: Option<Level>, mask: &[bool]) -> bool {
        let Some(i) = index(self.width, self.height, point) else {
            return false;
        };
        if !self.active_visible() || !mask.get(i).copied().unwrap_or(false) {
            return false;
        }
        let pixel = &mut self.layers[self.active].pixels[i];
        let changed = *pixel != value;
        *pixel = value;
        changed
    }

    pub fn clear(&mut self) {
        for layer in &mut self.layers {
            layer.pixels.fill(None);
        }
    }

    pub fn remap(
        &self,
        width: usize,
        height: usize,
        source_indices: &[Option<usize>],
    ) -> Result<Self, &'static str> {
        let size = area(width, height)?;
        if source_indices.len() != size
            || source_indices
                .iter()
                .flatten()
                .any(|&i| i >= self.width * self.height)
        {
            return Err("invalid mapping");
        }
        Ok(Self {
            width,
            height,
            active: self.active,
            layers: self
                .layers
                .iter()
                .map(|layer| Layer {
                    name: layer.name.clone(),
                    visible: layer.visible,
                    pixels: source_indices
                        .iter()
                        .map(|source| source.and_then(|i| layer.pixels[i]))
                        .collect(),
                })
                .collect(),
        })
    }

    pub fn mask_is_clean(&self, mask: &[bool]) -> bool {
        mask.len() == self.width * self.height
            && self.layers.iter().all(|layer| {
                layer
                    .pixels
                    .iter()
                    .zip(mask)
                    .all(|(pixel, valid)| *valid || pixel.is_none())
            })
    }

    /// Count explicitly painted cells, including hidden layers and level zero.
    pub fn painted_cells(&self) -> usize {
        self.layers
            .iter()
            .map(|layer| layer.pixels.iter().flatten().count())
            .sum()
    }

    /// Four-connected flood fill uses visible artwork as its region boundary.
    pub fn fill(&mut self, start: Point, level: Level, mask: &[bool]) {
        let Some(start_index) = index(self.width, self.height, start) else {
            return;
        };
        if !self.active_visible() || !mask.get(start_index).copied().unwrap_or(false) {
            return;
        }
        let art = self.composite();
        let target = art.pixels[start_index];
        if target == level {
            return;
        }
        let mut seen = vec![false; art.pixels.len()];
        let mut queue = VecDeque::from([start]);
        seen[start_index] = true;
        while let Some(point) = queue.pop_front() {
            self.paint(point, Some(level), mask);
            let neighbors = [
                point.x.checked_sub(1).map(|x| Point { x, ..point }),
                point.y.checked_sub(1).map(|y| Point { y, ..point }),
                Some(Point {
                    x: point.x + 1,
                    ..point
                }),
                Some(Point {
                    y: point.y + 1,
                    ..point
                }),
            ];
            for next in neighbors.into_iter().flatten() {
                if let Some(i) = index(self.width, self.height, next)
                    && !seen[i]
                    && mask.get(i).copied().unwrap_or(false)
                    && art.pixels[i] == target
                {
                    seen[i] = true;
                    queue.push_back(next);
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Line,
    Rectangle,
    Circle,
}

/// Bresenham rasterization includes both endpoints in every octant.
pub fn line(start: Point, end: Point) -> Vec<Point> {
    if [start.x, start.y, end.x, end.y]
        .into_iter()
        .any(|coordinate| coordinate >= MAX_PIXELS)
    {
        return Vec::new();
    }
    let (mut x, mut y) = (start.x as i64, start.y as i64);
    let (end_x, end_y) = (end.x as i64, end.y as i64);
    let dx = (end_x - x).abs();
    let dy = -(end_y - y).abs();
    let sx = if x < end_x { 1 } else { -1 };
    let sy = if y < end_y { 1 } else { -1 };
    let mut error = dx + dy;
    let mut points = Vec::new();
    loop {
        points.push(Point {
            x: x as usize,
            y: y as usize,
        });
        if x == end_x && y == end_y {
            break;
        }
        let doubled = 2 * error;
        if doubled >= dy {
            error += dy;
            x += sx;
        }
        if doubled <= dx {
            error += dx;
            y += sy;
        }
    }
    points
}

pub fn shape_points(shape: Shape, start: Point, end: Point) -> Vec<Point> {
    if shape == Shape::Line {
        return line(start, end);
    }
    let left = start.x.min(end.x);
    let right = start.x.max(end.x);
    let top = start.y.min(end.y);
    let bottom = start.y.max(end.y);
    if [right, bottom]
        .into_iter()
        .any(|coordinate| coordinate >= MAX_PIXELS)
        || area(right - left + 1, bottom - top + 1).is_err()
    {
        return Vec::new();
    }
    if left == right || top == bottom {
        return line(start, end);
    }
    let mut points = Vec::new();
    if shape == Shape::Rectangle {
        for x in left..=right {
            points.push(Point { x, y: top });
            points.push(Point { x, y: bottom });
        }
        for y in top + 1..bottom {
            points.push(Point { x: left, y });
            points.push(Point { x: right, y });
        }
    } else {
        // Find the outline in doubled integer coordinates. Evaluating both axes
        // keeps steep and shallow edges connected, including even-sized bounds.
        let diameter_x = (right - left) as u128;
        let diameter_y = (bottom - top) as u128;
        let x_squared = diameter_x * diameter_x;
        let y_squared = diameter_y * diameter_y;
        let target = x_squared * y_squared;
        let distance = |x: usize, y: usize| {
            let dx = (2 * (x - left) as u128).abs_diff(diameter_x);
            let dy = (2 * (y - top) as u128).abs_diff(diameter_y);
            (dx * dx * y_squared + dy * dy * x_squared).abs_diff(target)
        };
        for x in left..=right {
            let y = (top..=top + (bottom - top) / 2)
                .min_by_key(|&y| distance(x, y))
                .unwrap_or(top);
            points.push(Point { x, y });
            points.push(Point {
                x,
                y: bottom - (y - top),
            });
        }
        for y in top..=bottom {
            let x = (left..=left + (right - left) / 2)
                .min_by_key(|&x| distance(x, y))
                .unwrap_or(left);
            points.push(Point { x, y });
            points.push(Point {
                x: right - (x - left),
                y,
            });
        }
    }
    points.sort_unstable_by_key(|p| (p.y, p.x));
    points.dedup();
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artwork_invariants_and_bounds() {
        assert!(PixelArt::new(0, 7).is_err());
        assert!(PixelArt::new(usize::MAX, 2).is_err());
        assert!(PixelArt::from_pixels(2, 2, vec![Level::Low; 3]).is_err());
        assert!(Level::try_from(5).is_err());
        let mut art = PixelArt::new(3, 2).unwrap();
        assert!(art.set(Point { x: 2, y: 1 }, Level::Max));
        assert_eq!(art.pixels()[5], Level::Max);
        assert_eq!(art.get(Point { x: 3, y: 0 }), None);
    }

    #[test]
    fn layer_composition_and_transparency() {
        let mut layers = Layers::new(2, 2).unwrap();
        let mask = [true; 4];
        let p = Point { x: 1, y: 1 };
        layers.paint(p, Some(Level::Max), &mask);
        layers.add();
        layers.paint(p, Some(Level::Empty), &mask);
        assert_eq!(layers.composite().get(p), Some(Level::Empty));
        layers.paint(p, None, &mask);
        assert_eq!(layers.composite().get(p), Some(Level::Max));
        layers.paint(p, Some(Level::Low), &mask);
        layers.toggle(1);
        assert_eq!(layers.composite().get(p), Some(Level::Max));
        assert_eq!(layers.painted_cells(), 2);
        assert!(!layers.paint(p, Some(Level::High), &mask));
        layers.toggle(1);
        layers.move_active(false);
        assert_eq!(layers.composite().get(p), Some(Level::Max));
        layers.remove_active();
        assert!(!layers.remove_active());
    }

    #[test]
    fn fill_respects_mask_and_boundaries() {
        let mut layers = Layers::new(5, 3).unwrap();
        let mut mask = [true; 15];
        mask[0] = false;
        for y in 0..3 {
            layers.paint(Point { x: 2, y }, Some(Level::High), &mask);
        }
        layers.fill(Point { x: 1, y: 0 }, Level::Low, &mask);
        let art = layers.composite();
        assert_eq!(art.get(Point { x: 0, y: 0 }), Some(Level::Empty));
        assert_eq!(art.get(Point { x: 0, y: 2 }), Some(Level::Low));
        assert_eq!(art.get(Point { x: 3, y: 2 }), Some(Level::Empty));
        assert_eq!(art.get(Point { x: 2, y: 1 }), Some(Level::High));
    }

    #[test]
    fn geometry_is_bounded_and_includes_endpoints() {
        let a = Point { x: 0, y: 0 };
        let b = Point { x: 6, y: 4 };
        let forward = line(a, b);
        assert_eq!(forward.first(), Some(&a));
        assert_eq!(forward.last(), Some(&b));
        assert_eq!(forward.len(), 7);
        assert_eq!(line(b, a).first(), Some(&b));
        let rect = shape_points(Shape::Rectangle, b, a);
        assert_eq!(rect.len(), 20);
        let circle = shape_points(Shape::Circle, a, b);
        assert!(circle.contains(&Point { x: 3, y: 0 }));
        assert!(circle.contains(&Point { x: 0, y: 2 }));
        assert!(!circle.contains(&Point { x: 3, y: 2 }));
        assert!(circle.iter().all(|p| p.x <= 6 && p.y <= 4));
        let translated = shape_points(Shape::Circle, Point { x: 20, y: 1 }, Point { x: 26, y: 5 });
        assert_eq!(
            translated,
            circle
                .iter()
                .map(|p| Point {
                    x: p.x + 20,
                    y: p.y + 1
                })
                .collect::<Vec<_>>()
        );
        assert_eq!(shape_points(Shape::Circle, a, a), vec![a]);
        assert!(
            line(
                a,
                Point {
                    x: usize::MAX,
                    y: 0
                }
            )
            .is_empty()
        );
        assert!(
            shape_points(
                Shape::Circle,
                a,
                Point {
                    x: MAX_PIXELS - 1,
                    y: MAX_PIXELS - 1
                }
            )
            .is_empty()
        );
    }

    #[test]
    fn remapping_preserves_layer_data() {
        let mut layers = Layers::new(2, 1).unwrap();
        layers.paint(Point { x: 0, y: 0 }, Some(Level::Medium), &[true, true]);
        let remapped = layers.remap(3, 1, &[None, Some(0), Some(1)]).unwrap();
        assert_eq!(
            remapped.composite().pixels(),
            &[Level::Empty, Level::Medium, Level::Empty]
        );
        assert!(remapped.mask_is_clean(&[false, true, true]));
    }

    #[test]
    fn adding_generated_art_preserves_transparency_and_mask_atomically() {
        let mut layers = Layers::new(3, 1).unwrap();
        let mask = [true, true, false];
        layers.paint(Point { x: 0, y: 0 }, Some(Level::High), &mask);
        let art =
            PixelArt::from_pixels(3, 1, vec![Level::Empty, Level::Max, Level::Empty]).unwrap();
        layers.add_art("Text", &art, &mask, true).unwrap();
        assert_eq!(
            layers.composite().pixels(),
            &[Level::High, Level::Max, Level::Empty]
        );
        layers.add_art("Image", &art, &mask, false).unwrap();
        assert_eq!(
            layers.composite().pixels(),
            &[Level::Empty, Level::Max, Level::Empty]
        );
        assert!(layers.mask_is_clean(&mask));
        let invalid =
            PixelArt::from_pixels(3, 1, vec![Level::Empty, Level::Max, Level::High]).unwrap();
        let previous = layers.clone();
        assert!(layers.add_art("Invalid", &invalid, &mask, true).is_err());
        assert_eq!(layers, previous);
        while layers.len() < MAX_LAYERS {
            layers.add_art("Generated", &art, &mask, true).unwrap();
        }
        assert!(layers.add_art("Too many", &art, &mask, true).is_err());
        assert_eq!(layers.len(), MAX_LAYERS);
    }
}
