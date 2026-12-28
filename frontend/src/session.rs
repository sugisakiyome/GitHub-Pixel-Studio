use contribution_core::{Calendar, Range};
use pixel_core::{Layers, Level, PixelArt, Point, Shape, line, shape_points};
use serde::{Deserialize, Serialize};

const HISTORY_LIMIT: usize = 100;
pub const MAX_DOCUMENT_BYTES: usize = 1_048_576;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    #[serde(rename = "schemaVersion")]
    schema_version: u32,
    pub range: Range,
    pub layers: Layers,
}

impl Project {
    pub fn new(range: Range) -> Result<Self, &'static str> {
        let calendar = Calendar::new(range)?;
        Ok(Self {
            schema_version: 1,
            range,
            layers: Layers::new(calendar.width(), calendar.height())?,
        })
    }

    pub fn calendar(&self) -> Calendar {
        Calendar::new(self.range).expect("validated project range")
    }

    pub fn decode(json: &str) -> Result<Self, String> {
        if json.len() > MAX_DOCUMENT_BYTES {
            return Err("Project file is too large.".into());
        }
        let project: Self =
            serde_json::from_str(json).map_err(|error| format!("Invalid project: {error}"))?;
        if project.schema_version != 1 {
            return Err("Unsupported project version.".into());
        }
        let calendar = Calendar::new(project.range).map_err(str::to_owned)?;
        if project.layers.width() != calendar.width()
            || project.layers.height() != calendar.height()
            || !project.layers.mask_is_clean(&calendar.mask())
        {
            return Err("The project layers do not match the calendar.".into());
        }
        Ok(project)
    }

    pub fn encode(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    pub fn change_range(&mut self, range: Range, preserve_dates: bool) -> Result<(), &'static str> {
        if range == self.range {
            return Ok(());
        }
        let old = self.calendar();
        let new = Calendar::new(range)?;
        self.layers = self.layers.remap(
            new.width(),
            new.height(),
            &new.mapping_from(&old, preserve_dates),
        )?;
        self.range = range;
        Ok(())
    }

    pub fn add_generated(
        &mut self,
        name: &str,
        art: &PixelArt,
        transparent_empty: bool,
    ) -> Result<(), &'static str> {
        let mask = self.calendar().mask();
        self.layers.add_art(name, art, &mask, transparent_empty)
    }
}

#[derive(Clone, Debug)]
pub struct Session {
    pub project: Project,
    undo: Vec<Project>,
    redo: Vec<Project>,
    pending: Option<Project>,
}

impl Session {
    pub fn new(project: Project) -> Self {
        Self {
            project,
            undo: Vec::new(),
            redo: Vec::new(),
            pending: None,
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty() && self.pending.is_none()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty() && self.pending.is_none()
    }
    pub fn in_transaction(&self) -> bool {
        self.pending.is_some()
    }

    pub fn begin(&mut self) {
        if self.pending.is_none() {
            self.pending = Some(self.project.clone());
        }
    }

    pub fn end(&mut self) -> bool {
        let Some(before) = self.pending.take() else {
            return false;
        };
        if before == self.project {
            return false;
        }
        if self.undo.len() == HISTORY_LIMIT {
            self.undo.remove(0);
        }
        self.undo.push(before);
        self.redo.clear();
        true
    }

    pub fn cancel(&mut self) {
        if let Some(before) = self.pending.take() {
            self.project = before;
        }
    }

    pub fn edit(&mut self, operation: impl FnOnce(&mut Project)) -> bool {
        if self.pending.is_some() {
            return false;
        }
        self.begin();
        operation(&mut self.project);
        self.end()
    }

    pub fn replace(&mut self, project: Project) -> bool {
        self.cancel();
        self.edit(|current| *current = project)
    }

    /// Applying a generated layer is one atomic history entry. Errors leave the
    /// project and all history stacks untouched.
    pub fn apply_generated(
        &mut self,
        name: &str,
        art: &PixelArt,
        transparent_empty: bool,
    ) -> Result<(), &'static str> {
        if self.pending.is_some() {
            return Err("finish the current stroke first");
        }
        let mut next = self.project.clone();
        next.add_generated(name, art, transparent_empty)?;
        self.replace(next);
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        if !self.can_undo() {
            return false;
        }
        self.redo.push(std::mem::replace(
            &mut self.project,
            self.undo.pop().unwrap(),
        ));
        true
    }

    pub fn redo(&mut self) -> bool {
        if !self.can_redo() {
            return false;
        }
        self.undo.push(std::mem::replace(
            &mut self.project,
            self.redo.pop().unwrap(),
        ));
        true
    }

    pub fn stroke(&mut self, from: Point, to: Point, value: Option<Level>) {
        if self.pending.is_none() {
            return;
        }
        let mask = self.project.calendar().mask();
        for point in line(from, to) {
            self.project.layers.paint(point, value, &mask);
        }
    }

    pub fn preview_shape(&mut self, shape: Shape, start: Point, end: Point, level: Level) {
        let Some(before) = self.pending.as_ref() else {
            return;
        };
        self.project = before.clone();
        let mask = self.project.calendar().mask();
        for point in shape_points(shape, start, end) {
            self.project.layers.paint(point, Some(level), &mask);
        }
    }

    pub fn fill(&mut self, point: Point, level: Level) {
        if self.pending.is_some() {
            let mask = self.project.calendar().mask();
            self.project.layers.fill(point, level, &mask);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_layer_is_atomic_and_roundtrips() {
        let mut session = Session::new(Project::new(Range::Simulation).unwrap());
        let original = session.project.clone();
        let mut art = PixelArt::new(52, 7).unwrap();
        let point = Point { x: 4, y: 3 };
        art.set(point, Level::High);
        session
            .apply_generated("Generated text", &art, true)
            .unwrap();
        assert_eq!(session.project.layers.len(), 2);
        assert_eq!(
            session.project.layers.composite().get(point),
            Some(Level::High)
        );
        assert_eq!(
            Project::decode(&session.project.encode().unwrap()).unwrap(),
            session.project
        );
        assert!(session.undo());
        assert_eq!(session.project, original);
        assert!(session.redo());
        let before = session.project.clone();
        assert!(
            session
                .apply_generated("Invalid", &PixelArt::new(2, 2).unwrap(), false)
                .is_err()
        );
        assert_eq!(session.project, before);
    }

    #[test]
    fn stroke_is_one_transaction_and_redo_is_invalidated() {
        let mut session = Session::new(Project::new(Range::Simulation).unwrap());
        let a = Point { x: 0, y: 0 };
        let b = Point { x: 5, y: 0 };
        session.begin();
        session.stroke(a, b, Some(Level::Max));
        session.stroke(b, Point { x: 5, y: 2 }, Some(Level::Max));
        assert!(session.end());
        assert_eq!(session.project.layers.composite().get(b), Some(Level::Max));
        assert!(session.undo());
        assert!(!session.can_undo());
        assert_eq!(
            session.project.layers.composite().get(b),
            Some(Level::Empty)
        );
        assert!(session.redo());
        assert_eq!(session.project.layers.composite().get(b), Some(Level::Max));
        session.undo();
        session.begin();
        session.fill(a, Level::Low);
        assert!(session.end());
        assert!(!session.can_redo());
    }

    #[test]
    fn shape_preview_replaces_previous_preview_and_cancel_restores() {
        let mut session = Session::new(Project::new(Range::Simulation).unwrap());
        let a = Point { x: 1, y: 1 };
        session.begin();
        session.preview_shape(Shape::Rectangle, a, Point { x: 8, y: 5 }, Level::High);
        session.preview_shape(Shape::Rectangle, a, Point { x: 3, y: 3 }, Level::High);
        assert_eq!(
            session.project.layers.composite().get(Point { x: 8, y: 5 }),
            Some(Level::Empty)
        );
        session.cancel();
        assert_eq!(
            session.project.layers.composite().get(a),
            Some(Level::Empty)
        );
        assert!(!session.can_undo());
    }

    #[test]
    fn project_roundtrip_and_validation() {
        let project = Project::new(Range::Year(2028)).unwrap();
        let json = project.encode().unwrap();
        assert_eq!(Project::decode(&json).unwrap(), project);
        assert!(
            Project::decode(&json.replace("\"schemaVersion\":1", "\"schemaVersion\":2")).is_err()
        );
        assert!(Project::decode(&json.replace("\"width\":54", "\"width\":1")).is_err());
        assert!(Project::decode(&json.replacen("null", "5", 1)).is_err());
        assert!(Project::decode(&json.replacen("null", "4", 1)).is_err());
        assert!(Project::decode(&json.replace("\"width\":54", "\"width\":999999999")).is_err());
    }

    #[test]
    fn range_and_layer_edits_undo_atomically() {
        let mut session = Session::new(Project::new(Range::Simulation).unwrap());
        session.edit(|p| {
            p.layers.add();
        });
        session.edit(|p| {
            p.change_range(Range::Year(2028), false).unwrap();
        });
        assert_eq!(session.project.layers.width(), 54);
        assert!(session.undo());
        assert_eq!(session.project.layers.width(), 52);
        assert!(session.undo());
        assert_eq!(session.project.layers.len(), 1);
    }
}
