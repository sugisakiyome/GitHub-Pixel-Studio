use crate::i18n::{Language, tr};
use crate::session::{MAX_DOCUMENT_BYTES, Project, Session};
use chrono::{Datelike, NaiveDate};
use contribution_core::{Calendar, Range};
use leptos::prelude::*;
use pixel_core::{Level, PixelArt, Point, Shape};
use std::collections::BTreeMap;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Element, HtmlAnchorElement, HtmlInputElement, PointerEvent};

const STORAGE_KEY: &str = "github-pixel-studio.project.v1";
pub const STEP: f64 = 19.0;
pub const CELL: f64 = 16.0;
pub const LEFT: f64 = 42.0;
pub const TOP: f64 = 30.0;
pub const MIN_ZOOM: f64 = 0.5;
pub const MAX_ZOOM: f64 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Pencil,
    Eraser,
    Fill,
    Picker,
    Line,
    Rectangle,
    Circle,
    Pan,
}

impl Tool {
    pub const ALL: [Self; 8] = [
        Self::Pencil,
        Self::Eraser,
        Self::Fill,
        Self::Picker,
        Self::Line,
        Self::Rectangle,
        Self::Circle,
        Self::Pan,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Pencil => "Pencil",
            Self::Eraser => "Eraser",
            Self::Fill => "Fill",
            Self::Picker => "Picker",
            Self::Line => "Line",
            Self::Rectangle => "Rectangle",
            Self::Circle => "Circle",
            Self::Pan => "Pan",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Pencil => "P",
            Self::Eraser => "E",
            Self::Fill => "F",
            Self::Picker => "I",
            Self::Line => "L",
            Self::Rectangle => "R",
            Self::Circle => "C",
            Self::Pan => "H",
        }
    }
    fn shape(self) -> Option<Shape> {
        match self {
            Self::Line => Some(Shape::Line),
            Self::Rectangle => Some(Shape::Rectangle),
            Self::Circle => Some(Shape::Circle),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Drag {
    Idle,
    Stroke {
        tool: Tool,
        start: Point,
        last: Point,
        level: Level,
    },
    Pan {
        last: (f64, f64),
    },
    Pinch {
        center: (f64, f64),
        distance: f64,
    },
    Suppressed,
}

#[derive(Clone, Debug)]
struct Gesture {
    pointers: BTreeMap<i32, (f64, f64)>,
    drag: Drag,
}
impl Default for Gesture {
    fn default() -> Self {
        Self {
            pointers: BTreeMap::new(),
            drag: Drag::Idle,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Studio {
    pub session: RwSignal<Session>,
    pub tool: RwSignal<Tool>,
    pub level: RwSignal<Level>,
    pub zoom: RwSignal<f64>,
    pub hover: RwSignal<Option<Point>>,
    pub status: RwSignal<String>,
    pub language: RwSignal<Language>,
    pub preserve_dates: RwSignal<bool>,
    pub space: RwSignal<bool>,
    pub today: NaiveDate,
    gesture: RwSignal<Gesture>,
}

pub fn today() -> NaiveDate {
    let date = js_sys::Date::new_0();
    NaiveDate::from_ymd_opt(
        date.get_full_year() as i32,
        date.get_month() + 1,
        date.get_date(),
    )
    .unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 1, 1).unwrap())
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

pub fn download_json(filename: &str, json: &str) -> Result<(), JsValue> {
    let parts = js_sys::Array::new();
    parts.push(&JsValue::from_str(json));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("application/json");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)?;
    let result = (|| -> Result<(), JsValue> {
        let document = web_sys::window()
            .and_then(|w| w.document())
            .ok_or(JsValue::NULL)?;
        let anchor: HtmlAnchorElement = document.create_element("a")?.dyn_into()?;
        anchor.set_href(&url);
        anchor.set_download(filename);
        anchor.click();
        Ok(())
    })();
    let _ = web_sys::Url::revoke_object_url(&url);
    result
}

impl Studio {
    pub fn new(language: RwSignal<Language>) -> Self {
        let today = today();
        let (project, status) =
            match storage().and_then(|store| store.get_item(STORAGE_KEY).ok().flatten()) {
                Some(json) => match Project::decode(&json) {
                    Ok(project) => (project, "Restored local project".into()),
                    Err(error) => (
                        Project::new(Range::Year(today.year())).unwrap(),
                        format!("Saved project could not be loaded: {error}"),
                    ),
                },
                None => (
                    Project::new(Range::Year(today.year())).unwrap(),
                    "Ready to draw".into(),
                ),
            };
        Self {
            session: RwSignal::new(Session::new(project)),
            tool: RwSignal::new(Tool::Pencil),
            level: RwSignal::new(Level::Max),
            zoom: RwSignal::new(1.0),
            hover: RwSignal::new(None),
            status: RwSignal::new(status),
            language,
            preserve_dates: RwSignal::new(false),
            space: RwSignal::new(false),
            today,
            gesture: RwSignal::new(Gesture::default()),
        }
    }

    pub fn save(self) {
        if self.session.with_untracked(|s| s.in_transaction()) {
            return;
        }
        let result = self
            .session
            .with_untracked(|s| s.project.encode())
            .map_err(|e| e.to_string())
            .and_then(|json| {
                storage()
                    .ok_or("Local storage unavailable".to_owned())?
                    .set_item(STORAGE_KEY, &json)
                    .map_err(|_| "Could not save project locally".to_owned())
            });
        self.status.set(match result {
            Ok(()) => tr(self.language.get_untracked(), "Saved locally"),
            Err(error) => tr(self.language.get_untracked(), &error),
        });
    }

    pub fn edit(self, operation: impl FnOnce(&mut Project)) {
        let changed = self
            .session
            .try_update(|s| s.edit(operation))
            .unwrap_or(false);
        if changed {
            self.save();
        }
    }

    pub fn apply_generated(
        self,
        name: &str,
        art: &PixelArt,
        transparent_empty: bool,
    ) -> Result<(), &'static str> {
        self.cancel_gesture();
        self.session
            .try_update(|session| session.apply_generated(name, art, transparent_empty))
            .ok_or("editor is unavailable")??;
        self.save();
        Ok(())
    }

    pub fn undo(self) {
        self.cancel_gesture();
        if self.session.try_update(Session::undo).unwrap_or(false) {
            self.save();
        }
    }

    pub fn redo(self) {
        self.cancel_gesture();
        if self.session.try_update(Session::redo).unwrap_or(false) {
            self.save();
        }
    }

    pub fn apply_range(self, range: Range) {
        self.cancel_gesture();
        let old = self.session.with_untracked(|s| s.project.clone());
        if range == old.range {
            return;
        }
        let mut new = old.clone();
        if let Err(error) = new.change_range(range, self.preserve_dates.get_untracked()) {
            self.status.set(tr(self.language.get_untracked(), error));
            return;
        }
        let old_count = old.layers.painted_cells();
        let new_count = new.layers.painted_cells();
        if old_count > new_count
            && !web_sys::window()
                .and_then(|w| {
                    w.confirm_with_message(&tr(
                        self.language.get_untracked(),
                        "Changing the range clips some artwork. Continue? You can undo this.",
                    ))
                    .ok()
                })
                .unwrap_or(false)
        {
            self.status
                .set(tr(self.language.get_untracked(), "Range change cancelled"));
            return;
        }
        if self.session.try_update(|s| s.replace(new)).unwrap_or(false) {
            self.save();
        }
        self.hover.set(None);
    }

    pub fn set_tool(self, tool: Tool) {
        self.cancel_gesture();
        self.tool.set(tool);
    }

    pub fn clear(self) {
        self.cancel_gesture();
        self.edit(|p| p.layers.clear());
    }

    pub fn select_layer(self, index: usize) {
        self.cancel_gesture();
        self.session.update(|s| s.project.layers.select(index));
        self.save();
    }

    pub fn export(self) {
        if self.session.with_untracked(|s| s.in_transaction()) {
            return;
        }
        let result = self
            .session
            .with_untracked(|s| s.project.encode())
            .map_err(|_| JsValue::from_str("Could not serialize project"))
            .and_then(|json| download_json("github-pixel-studio.json", &json));
        self.status.set(if result.is_ok() {
            tr(self.language.get_untracked(), "Project exported")
        } else {
            tr(self.language.get_untracked(), "Could not export project")
        });
    }

    pub fn import(self, input: HtmlInputElement) {
        let file = input.files().and_then(|files| files.get(0));
        input.set_value("");
        let Some(file) = file else { return };
        if file.size() > MAX_DOCUMENT_BYTES as f64 {
            self.status.set(tr(
                self.language.get_untracked(),
                "Project file is too large",
            ));
            return;
        }
        leptos::task::spawn_local(async move {
            let result = wasm_bindgen_futures::JsFuture::from(file.text())
                .await
                .ok()
                .and_then(|text| text.as_string())
                .ok_or("Could not read file".to_owned())
                .and_then(|json| Project::decode(&json));
            match result {
                Ok(project) => {
                    self.cancel_gesture();
                    self.session.update(|s| {
                        s.replace(project);
                    });
                    self.save();
                }
                Err(error) => self.status.set(tr(self.language.get_untracked(), &error)),
            }
        });
    }

    pub fn zoom_at(self, requested: f64, client: Option<(f64, f64)>) {
        let old = self.zoom.get_untracked();
        let new = requested.clamp(MIN_ZOOM, MAX_ZOOM);
        if (new - old).abs() < 0.0001 {
            return;
        }
        let viewport = viewport();
        let canvas = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id("editor-canvas"));
        let anchor = viewport
            .as_ref()
            .zip(canvas.as_ref())
            .map(|(viewport, canvas)| {
                let viewport_rect = viewport.get_bounding_client_rect();
                let canvas_rect = canvas.get_bounding_client_rect();
                let (x, y) = client.unwrap_or((
                    viewport_rect.left() + viewport_rect.width() / 2.0,
                    viewport_rect.top() + viewport_rect.height() / 2.0,
                ));
                (
                    (x - canvas_rect.left()) / old,
                    (y - canvas_rect.top()) / old,
                    x,
                    y,
                )
            });
        self.zoom.set(new);
        if let (Some(viewport), Some(canvas), Some((content_x, content_y, x, y)), Some(window)) =
            (viewport, canvas, anchor, web_sys::window())
        {
            let callback = Closure::once_into_js(move || {
                let rect = canvas.get_bounding_client_rect();
                let dx = rect.left() + content_x * new - x;
                let dy = rect.top() + content_y * new - y;
                viewport.set_scroll_left(viewport.scroll_left() + dx.round() as i32);
                viewport.set_scroll_top(viewport.scroll_top() + dy.round() as i32);
            });
            let _ = window.request_animation_frame(callback.unchecked_ref());
        }
    }

    pub fn fit(self) {
        if let Some(element) = viewport() {
            let width = self
                .session
                .with_untracked(|s| canvas_width(&s.project.calendar()));
            self.zoom
                .set(((element.client_width() as f64 - 60.0) / width).clamp(MIN_ZOOM, 1.5));
            element.set_scroll_left(0);
            element.set_scroll_top(0);
        }
    }

    pub fn pointer_down(self, event: PointerEvent) {
        if event.button() != 0 && event.button() != 1 {
            return;
        }
        event.prevent_default();
        let Some(element) = event
            .current_target()
            .and_then(|target| target.dyn_into::<Element>().ok())
        else {
            return;
        };
        let _ = element.set_pointer_capture(event.pointer_id());
        let pos = client(&event);
        self.gesture.update(|gesture| {
            gesture.pointers.insert(event.pointer_id(), pos);
            if gesture.pointers.len() >= 2 {
                self.session.update(Session::cancel);
                if let Some((center, distance)) = pinch(&gesture.pointers) {
                    gesture.drag = Drag::Pinch { center, distance };
                }
                return;
            }
            let tool = self.tool.get_untracked();
            if tool == Tool::Pan || self.space.get_untracked() || event.button() == 1 {
                gesture.drag = Drag::Pan { last: pos };
                return;
            }
            let calendar = self.session.with_untracked(|s| s.project.calendar());
            let Some(point) = point_at(&element, &calendar, pos).filter(|p| calendar.valid(*p))
            else {
                return;
            };
            self.hover.set(Some(point));
            let level = self.level.get_untracked();
            if tool == Tool::Picker {
                if let Some(level) = self
                    .session
                    .with_untracked(|s| s.project.layers.composite().get(point))
                {
                    self.level.set(level);
                }
                return;
            }
            if !self
                .session
                .with_untracked(|s| s.project.layers.active_visible())
            {
                self.status.set(tr(
                    self.language.get_untracked(),
                    "Show the active layer before drawing",
                ));
                return;
            }
            if tool == Tool::Fill {
                // Keep the change pending until release so a second touch can cancel it.
                self.session.update(|s| {
                    s.begin();
                    s.fill(point, level);
                });
                gesture.drag = Drag::Stroke {
                    tool,
                    start: point,
                    last: point,
                    level,
                };
                return;
            }
            self.session.update(|s| {
                s.begin();
                if let Some(shape) = tool.shape() {
                    s.preview_shape(shape, point, point, level);
                } else {
                    s.stroke(point, point, (tool != Tool::Eraser).then_some(level));
                }
            });
            gesture.drag = Drag::Stroke {
                tool,
                start: point,
                last: point,
                level,
            };
        });
    }

    pub fn pointer_move(self, event: PointerEvent) {
        let Some(element) = event
            .current_target()
            .and_then(|target| target.dyn_into::<Element>().ok())
        else {
            return;
        };
        let pos = client(&event);
        let calendar = self.session.with_untracked(|s| s.project.calendar());
        let point = point_at(&element, &calendar, pos);
        self.hover.set(point.filter(|p| calendar.valid(*p)));
        self.gesture.update(|gesture| {
            if !gesture.pointers.contains_key(&event.pointer_id()) {
                return;
            }
            gesture.pointers.insert(event.pointer_id(), pos);
            match gesture.drag {
                Drag::Pan { last } => {
                    scroll_by(last.0 - pos.0, last.1 - pos.1);
                    gesture.drag = Drag::Pan { last: pos };
                }
                Drag::Pinch { center, distance } => {
                    if let Some((new_center, new_distance)) = pinch(&gesture.pointers) {
                        scroll_by(center.0 - new_center.0, center.1 - new_center.1);
                        if distance > 0.0 {
                            self.zoom_at(
                                self.zoom.get_untracked() * new_distance / distance,
                                Some(new_center),
                            );
                        }
                        gesture.drag = Drag::Pinch {
                            center: new_center,
                            distance: new_distance,
                        };
                    }
                }
                Drag::Stroke {
                    tool,
                    start,
                    last,
                    level,
                } if tool != Tool::Fill => {
                    if let Some(point) = point {
                        self.session.update(|s| {
                            if let Some(shape) = tool.shape() {
                                s.preview_shape(shape, start, point, level);
                            } else {
                                s.stroke(last, point, (tool != Tool::Eraser).then_some(level));
                            }
                        });
                        gesture.drag = Drag::Stroke {
                            tool,
                            start,
                            last: point,
                            level,
                        };
                    }
                }
                _ => {}
            }
        });
    }

    pub fn pointer_up(self, event: PointerEvent) {
        if !self
            .gesture
            .with_untracked(|gesture| gesture.pointers.contains_key(&event.pointer_id()))
        {
            return;
        }
        self.pointer_move(event.clone());
        let changed = self
            .gesture
            .try_update(|gesture| {
                gesture.pointers.remove(&event.pointer_id());
                let changed = if matches!(gesture.drag, Drag::Stroke { .. }) {
                    self.session.try_update(Session::end).unwrap_or(false)
                } else {
                    false
                };
                gesture.drag = if gesture.pointers.is_empty() {
                    Drag::Idle
                } else {
                    Drag::Suppressed
                };
                changed
            })
            .unwrap_or(false);
        // Pointer capture is implicitly released after pointerup. Releasing it
        // here can queue a lostpointercapture event into the next mouse stroke.
        if changed {
            self.save();
        }
    }

    pub fn pointer_cancel(self, event: PointerEvent) {
        if self
            .gesture
            .with_untracked(|gesture| gesture.pointers.contains_key(&event.pointer_id()))
        {
            self.cancel_gesture();
        }
    }

    pub fn pointer_capture_lost(self, event: PointerEvent) {
        // A delayed capture-loss event may belong to the preceding mouse stroke.
        // Keep processing pressed pointers; a window-level up/cancel handles
        // release outside the SVG if capture was genuinely lost.
        if event.buttons() == 0 {
            self.pointer_cancel(event);
        }
    }

    pub fn cancel_gesture(self) {
        self.session.update(Session::cancel);
        let pointers = self
            .gesture
            .with_untracked(|gesture| gesture.pointers.keys().copied().collect::<Vec<_>>());
        self.gesture.set(Gesture::default());
        if let Some(element) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|document| document.get_element_by_id("editor-canvas"))
        {
            for pointer in pointers {
                let _ = element.release_pointer_capture(pointer);
            }
        }
    }
}

fn client(event: &PointerEvent) -> (f64, f64) {
    (f64::from(event.client_x()), f64::from(event.client_y()))
}

fn pinch(pointers: &BTreeMap<i32, (f64, f64)>) -> Option<((f64, f64), f64)> {
    let mut values = pointers.values();
    let a = values.next()?;
    let b = values.next()?;
    Some((
        ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0),
        (a.0 - b.0).hypot(a.1 - b.1),
    ))
}

fn viewport() -> Option<Element> {
    web_sys::window()?
        .document()?
        .get_element_by_id("canvas-viewport")
}

fn scroll_by(x: f64, y: f64) {
    if let Some(element) = viewport() {
        element.set_scroll_left(element.scroll_left() + x.round() as i32);
        element.set_scroll_top(element.scroll_top() + y.round() as i32);
    }
}

pub fn canvas_width(calendar: &Calendar) -> f64 {
    LEFT + calendar.width() as f64 * STEP + 15.0
}
pub const CANVAS_HEIGHT: f64 = TOP + 7.0 * STEP + 18.0;

fn point_at(element: &Element, calendar: &Calendar, client: (f64, f64)) -> Option<Point> {
    let rect = element.get_bounding_client_rect();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return None;
    }
    let x = ((client.0 - rect.left()) * canvas_width(calendar) / rect.width() - LEFT) / STEP;
    let y = ((client.1 - rect.top()) * CANVAS_HEIGHT / rect.height() - TOP) / STEP;
    if x < 0.0 || y < 0.0 || x >= calendar.width() as f64 || y >= 7.0 {
        return None;
    }
    Some(Point {
        x: x.floor() as usize,
        y: y.floor() as usize,
    })
}
