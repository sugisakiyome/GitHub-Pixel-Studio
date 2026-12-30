mod generator_ui;
mod github_ui;
mod i18n;
mod session;
mod studio;

use chrono::Datelike;
use contribution_core::{Calendar, Range};
use generator_ui::{GeneratorDialog, GeneratorIcon, GeneratorTab};
use github_ui::{GithubDialog, Integration};
use i18n::{
    Language, T, date_label, day_name, load as load_language, month_name, save as save_language, tr,
};
use leptos::{ev, prelude::*};
use pixel_core::{Level, PixelArt, Point};
use studio::{
    CANVAS_HEIGHT, CELL, LEFT, MAX_ZOOM, MIN_ZOOM, STEP, Studio, TOP, Tool, canvas_width,
};
use wasm_bindgen::JsCast;

const COLORS: [&str; 5] = ["#242c35", "#0e4429", "#006d32", "#26a641", "#39d353"];
const LEVEL_NAMES: [&str; 5] = ["Empty", "Low", "Medium", "High", "Maximum"];
fn color(level: Level) -> &'static str {
    COLORS[level as usize]
}

fn range_mode(range: Range) -> &'static str {
    match range {
        Range::Year(_) => "year",
        Range::Recent52 { .. } => "recent",
        Range::Simulation => "simulation",
    }
}

#[component]
fn ToolIcon(tool: Tool) -> impl IntoView {
    let path = match tool {
        Tool::Pencil => "M4 16l-1 5 5-1L20 8l-4-4L4 16z M13 7l4 4",
        Tool::Eraser => {
            "M4 14l9-10a2 2 0 0 1 3 0l5 5a2 2 0 0 1 0 3l-8 9H9l-5-5a1.5 1.5 0 0 1 0-2z M9 9l8 8 M13 21h9"
        }
        Tool::Fill => {
            "M5 4l10 10 M3 11l8-8 8 8-8 8a2 2 0 0 1-3 0l-5-5a2 2 0 0 1 0-3z M3 12h16 M21 15c-2 3-3 4-3 5a3 3 0 0 0 6 0c0-1-1-2-3-5z"
        }
        Tool::Picker => "M13 4l7 7 M8 16l9-9 3 3-9 9-5 1 2-4z M17 3a3 3 0 0 1 4 4l-2 2-4-4 2-2z",
        Tool::Line => "M4 20L20 4 M3 17v4h4 M17 3h4v4",
        Tool::Rectangle => "M4 5h16v14H4z",
        Tool::Circle => "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z",
        Tool::Pan => {
            "M6 13V7a2 2 0 0 1 4 0v5-8a2 2 0 0 1 4 0v8-6a2 2 0 0 1 4 0v7-3a2 2 0 0 1 4 0v6c0 4-3 7-7 7h-2c-4 0-5-2-7-5l-3-5a2 2 0 0 1 3-2l3 3"
        }
    };
    view! { <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d=path/></svg> }
}

#[component]
fn Toolbar(studio: Studio) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    view! {
        <aside class="toolbar" aria-label=move || tr(language.get(), "Drawing tools")>
            {Tool::ALL.into_iter().map(|tool| view! {
                <button type="button" class="tool" class:active=move || studio.tool.get() == tool
                    aria-pressed=move || (studio.tool.get() == tool).to_string()
                    title=move || format!("{} ({})", tr(language.get(), tool.label()), tool.key()) aria-label=move || tr(language.get(), &format!("{} tool", tool.label()))
                    on:click=move |_| studio.set_tool(tool)>
                    <ToolIcon tool=tool/><span>{move || tr(language.get(), tool.label())}</span>
                </button>
            }).collect_view()}
            <div class="toolbar-spacer"></div>
            <div class="brush-chip" style:background-color=move || color(studio.level.get()) title=move || tr(language.get(), "Active contribution level")></div>
        </aside>
    }
}

#[component]
fn Header(
    studio: Studio,
    range: Memo<Range>,
    generator: RwSignal<Option<GeneratorTab>>,
    integration: Integration,
) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    view! {
        <header class="topbar">
            <div class="brand"><img src="logo-mark.svg" width="34" height="34" alt=""/><span>"GitHub "<b>"Pixel Studio"</b></span></div>
            <nav class="generator-actions" aria-label=move || tr(language.get(), "Generate artwork")>
                {GeneratorTab::ALL.into_iter().map(|tab| view! {
                    <button class="button generator-launch" aria-label=move || tr(language.get(), tab.title()) on:click=move |_| generator.set(Some(tab))>
                        <GeneratorIcon tab=tab/><span>{move || tr(language.get(), tab.label())}</span>
                    </button>
                }).collect_view()}
                <button class="button generator-launch github-launch" aria-label=move || tr(language.get(), "GitHub contributions & plan") on:click=move |_| integration.open.set(true)>
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M7 9h2v2H7z M12 9h2v2h-2z M17 9h1v2h-1z M7 14h2v2H7z M12 14h2v2h-2z"/></svg><span>"GitHub"</span>
                </button>
            </nav>
            <div class="file-actions">
                <label class="button secondary language-picker"><span aria-hidden="true"><T text="Language"/></span><select aria-label=move || tr(language.get(), "Language") prop:value=move || language.get().code() on:change=move |event| {
                    let value = event_target_value(&event);
                    let choice = Language::ALL.into_iter().find(|item| item.code() == value).unwrap_or(Language::English);
                    language.set(choice); save_language(choice);
                }>{Language::ALL.into_iter().map(|choice| view! { <option value=choice.code()>{choice.label()}</option> }).collect_view()}</select></label>
                <label class="button secondary import-button" title=move || tr(language.get(), "Open project JSON")><span><T text="Open"/></span>
                    <input type="file" accept=".json,application/json" aria-label=move || tr(language.get(), "Open project") on:change=move |event| {
                        if let Some(input) = event.target().and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok()) { studio.import(input); }
                    }/>
                </label>
                <button class="button secondary" on:click=move |_| studio.save() title=move || tr(language.get(), "Save locally (Ctrl+S)")><T text="Save"/></button>
                <button class="button primary" on:click=move |_| studio.export()><T text="Export project"/> <span aria-hidden="true">"↗"</span></button>
            </div>
        </header>
        <div class="commandbar">
            <div class="command-group history-actions">
                <button class="icon-button" aria-label=move || tr(language.get(), "Undo") title=move || tr(language.get(), "Undo (Ctrl+Z)") disabled=move || !studio.session.with(|s| s.can_undo()) on:click=move |_| studio.undo()>"↶"</button>
                <button class="icon-button" aria-label=move || tr(language.get(), "Redo") title=move || tr(language.get(), "Redo (Ctrl+Shift+Z)") disabled=move || !studio.session.with(|s| s.can_redo()) on:click=move |_| studio.redo()>"↷"</button>
                <span class="separator"></span>
                <button class="button quiet" title=move || tr(language.get(), "Clear all artwork (undoable)") on:click=move |_| studio.clear()><T text="Clear"/></button>
            </div>
            <div class="command-group range-controls">
                <label for="range-mode"><T text="Calendar"/></label>
                <select id="range-mode" aria-label=move || tr(language.get(), "Calendar range") prop:value=move || range_mode(range.get()) on:change=move |event| {
                    let target = event_target_value(&event);
                    studio.apply_range(match target.as_str() { "recent" => Range::Recent52 { end: studio.today }, "simulation" => Range::Simulation, _ => Range::Year(studio.today.year()) });
                    if let Some(select) = event.target().and_then(|target| target.dyn_into::<web_sys::HtmlSelectElement>().ok()) {
                        select.set_value(range_mode(studio.session.with_untracked(|s| s.project.range)));
                    }
                }>
                    <option value="year"><T text="Year"/></option><option value="recent"><T text="Last 52 weeks"/></option><option value="simulation"><T text="Simulation"/></option>
                </select>
                <input class="year-input" type="number" min="1970" max="9999" aria-label=move || tr(language.get(), "Calendar year") disabled=move || !matches!(range.get(), Range::Year(_))
                    prop:value=move || match range.get() { Range::Year(year) => year, _ => studio.today.year() }.to_string()
                    on:change=move |event| {
                        if let Ok(year) = event_target_value(&event).parse::<i32>() { studio.apply_range(Range::Year(year)); }
                        if let Some(input) = event.target().and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
                            && let Range::Year(year) = studio.session.with_untracked(|s| s.project.range) {
                            input.set_value(&year.to_string());
                        }
                    }/>
                <button class="button quiet this-year" on:click=move |_| studio.apply_range(Range::Year(studio.today.year()))><T text="This year"/></button>
                <label class="check-label" title=move || tr(language.get(), "Retain matching dates when switching dated ranges")><input type="checkbox" prop:checked=move || studio.preserve_dates.get() on:change=move |event| studio.preserve_dates.set(event_target_checked(&event))/><T text="Keep dates"/></label>
            </div>
            <div class="command-group zoom-actions">
                <button class="icon-button" aria-label=move || tr(language.get(), "Zoom out") disabled=move || { studio.zoom.get() <= MIN_ZOOM } on:click=move |_| studio.zoom_at(studio.zoom.get_untracked() / 1.25, None)>"−"</button>
                <span class="zoom-value">{move || format!("{:.0}%", studio.zoom.get() * 100.0)}</span>
                <button class="icon-button" aria-label=move || tr(language.get(), "Zoom in") disabled=move || { studio.zoom.get() >= MAX_ZOOM } on:click=move |_| studio.zoom_at(studio.zoom.get_untracked() * 1.25, None)>"+"</button>
                <button class="button quiet" on:click=move |_| studio.fit()><T text="Fit"/></button>
            </div>
        </div>
    }
}

fn cell_description(
    calendar: &Calendar,
    point: Point,
    level: Level,
    today: chrono::NaiveDate,
    language: Language,
) -> String {
    let label = if let Some(date) = calendar.date_at(point) {
        if date > today {
            format!(
                "{} · {}",
                date_label(language, date),
                tr(language, "future date")
            )
        } else {
            date_label(language, date)
        }
    } else if calendar.valid(point) {
        format!(
            "{} {} · {}",
            tr(language, "Week"),
            point.x + 1,
            day_name(language, point.y)
        )
    } else {
        return tr(language, "Outside calendar range");
    };
    format!(
        "{} · {} {} ({})",
        label,
        tr(language, "Level"),
        level as u8,
        tr(language, LEVEL_NAMES[level as usize])
    )
}

fn graph_cells(
    calendar: &Calendar,
    art: Memo<PixelArt>,
    today: chrono::NaiveDate,
    preview: bool,
    language: Language,
) -> impl IntoView + use<> {
    (0..calendar.width() * 7).map(|i| {
        let point = Point { x: i % calendar.width(), y: i / calendar.width() };
        let valid = calendar.valid(point);
        let level = Memo::new(move |_| art.with(|current| current.get(point).unwrap_or_default()));
        let (step, size, left, top) = if preview { (13.0, 10.0, 34.0, 20.0) } else { (STEP, CELL, LEFT, TOP) };
        let calendar = calendar.clone();
        view! {
            <rect x={left + point.x as f64 * step} y={top + point.y as f64 * step}
                width=size height=size rx="2"
                class=if valid { "grid-cell" } else { "grid-cell unavailable" }
                fill=move || if valid { color(level.get()) } else { "transparent" }
                data-x=point.x data-y=point.y data-level=move || level.get() as u8 data-valid=valid.to_string()>
                <title>{move || cell_description(&calendar, point, level.get(), today, language)}</title>
            </rect>
        }
    }).collect_view()
}
#[component]
fn EditorCanvas(studio: Studio, calendar: Memo<Calendar>, art: Memo<PixelArt>) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    let width = move || canvas_width(&calendar.get());
    view! {
        <section class="canvas-panel">
            <div class="panel-heading canvas-heading">
                <div><h2><T text="Canvas"/></h2><span>{move || format!("{} × 7 {}", calendar.get().width(), tr(language.get(), "pixels"))}</span></div>
                <span class="canvas-hint"><T text="Draw on the grid · Space + drag to pan"/></span>
            </div>
            <div id="canvas-viewport" class="canvas-viewport"
                class:panning=move || studio.tool.get() == Tool::Pan || studio.space.get()
                on:wheel=move |event: web_sys::WheelEvent| {
                    event.prevent_default();
                    studio.zoom_at(studio.zoom.get_untracked() * (-event.delta_y() * 0.0015).exp(), Some((f64::from(event.client_x()), f64::from(event.client_y()))));
                }>
                <div class="canvas-stage">
                    <svg id="editor-canvas" class="editor-canvas" role="img" aria-label=move || tr(language.get(), "Contribution drawing canvas")
                        viewBox=move || format!("0 0 {} {}", width(), CANVAS_HEIGHT)
                        width=move || width() * studio.zoom.get() height=move || CANVAS_HEIGHT * studio.zoom.get()
                        on:pointerdown=move |event| studio.pointer_down(event)
                        on:pointermove=move |event| studio.pointer_move(event)
                        on:pointerup=move |event| studio.pointer_up(event)
                        on:pointercancel=move |event| studio.pointer_cancel(event)
                        on:lostpointercapture=move |event| studio.pointer_capture_lost(event)
                        on:pointerleave=move |_| studio.hover.set(None)>
                        <rect class="canvas-sheet" x="0" y="0" width=width height=CANVAS_HEIGHT rx="7"/>
                        {move || calendar.get().month_labels().into_iter().map(|(x, name)| view! {
                            <text class="axis-label" x={LEFT + x as f64 * STEP} y="18">{month_name(language.get(), name)}</text>
                        }).collect_view()}
                        {(0..7).map(|i| view! {
                            <text class="axis-label" x="7" y={TOP + i as f64 * STEP + 11.0}>{move || day_name(language.get(), i)}</text>
                        }).collect_view()}
                        {move || graph_cells(&calendar.get(), art, studio.today, false, language.get())}
                        {move || studio.hover.get().map(|point| view! {
                            <rect class="hover-outline" x={LEFT + point.x as f64 * STEP - 1.0} y={TOP + point.y as f64 * STEP - 1.0} width={CELL + 2.0} height={CELL + 2.0} rx="3"/>
                        })}
                    </svg>
                </div>
            </div>
            <div class="canvas-footer">
                <span class="muted">{move || {
                    let calendar = calendar.get();
                    match (calendar.start(), calendar.end()) { (Some(start), Some(end)) => format!("{} – {}", date_label(language.get(), start), date_label(language.get(), end)), _ => tr(language.get(), "Simulation · 52 weeks") }
                }}</span>
                <span class="coordinate">{move || studio.hover.get().map(|point| {
                    let level = art.get().get(point).unwrap_or_default();
                    cell_description(&calendar.get(), point, level, studio.today, language.get())
                }).unwrap_or_else(|| tr(language.get(), "Hover a cell to inspect its date"))}</span>
            </div>
        </section>
    }
}

#[component]
fn ContributionPreview(
    studio: Studio,
    calendar: Memo<Calendar>,
    art: Memo<PixelArt>,
    integration: Integration,
) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    view! {
        <section class="preview-panel">
            <div class="panel-heading preview-heading">
                <div><h2><T text="Contribution preview"/></h2><span class="live-indicator"><i></i><T text="Live"/></span></div>
                <span class="muted">{move || format!("{} {}", art.with(|art| art.pixels().iter().filter(|&&level| level != Level::Empty).count()), tr(language.get(), "colored days"))}</span>
            </div>
            <div class="preview-scroll">
                <svg id="contribution-preview" role="img" aria-label=move || tr(language.get(), "Live contribution preview")
                    viewBox=move || format!("0 0 {} 119", 34 + calendar.get().width() * 13 + 6)
                    width=move || 34 + calendar.get().width() * 13 + 6 height="119">
                    {move || calendar.get().month_labels().into_iter().map(|(x, name)| view! {
                        <text class="preview-label" x={34 + x * 13} y="13">{month_name(language.get(), name)}</text>
                    }).collect_view()}
                    {[1usize, 3, 5].into_iter().map(|i| view! {
                        <text class="preview-label" x="4" y={20 + i as i32 * 13 + 8}>{move || day_name(language.get(), i)}</text>
                    }).collect_view()}
                    {move || graph_cells(&calendar.get(), art, studio.today, true, language.get())}
                </svg>
            </div>
                <div class="preview-footer"><span class="muted">{move||integration.connected_login(&calendar.get()).map(|login|format!("{} @{login}",tr(language.get(),"Design levels · GitHub snapshot for"))).unwrap_or_else(||tr(language.get(),"Design estimate · no GitHub snapshot"))}</span>
                <div class="legend"><span><T text="Less"/></span>{Level::ALL.map(|level| view! { <span class="legend-chip" style:background=color(level)></span> })}<span><T text="More"/></span></div>
            </div>
        </section>
    }
}

#[component]
fn Inspector(studio: Studio) -> impl IntoView {
    let language = use_context::<RwSignal<Language>>().expect("language context");
    let layers = Memo::new(move |_| {
        studio.session.with(|s| {
            let layers = &s.project.layers;
            (
                layers.active(),
                (0..layers.len())
                    .map(|i| {
                        (
                            i,
                            layers.name(i).unwrap_or("").to_owned(),
                            layers.visible(i),
                        )
                    })
                    .collect::<Vec<_>>(),
            )
        })
    });
    view! {
        <aside class="inspector" aria-label=move || tr(language.get(), "Artwork properties")>
            <section class="inspector-section color-panel">
                <h2><T text="Contribution level"/></h2><p class="section-help"><T text="Five GitHub intensity levels"/></p>
                <div class="palette">
                    {Level::ALL.into_iter().map(|level| view! {
                        <button class="palette-button" class:selected=move || studio.level.get() == level
                            aria-pressed=move || (studio.level.get() == level).to_string()
                            aria-label=move || format!("{} {} {}", tr(language.get(), "Level"), level as u8, tr(language.get(), LEVEL_NAMES[level as usize])) title=move || tr(language.get(), LEVEL_NAMES[level as usize])
                            on:click=move |_| studio.level.set(level)>
                            <span class="palette-color" style:background=color(level)></span><span>{level as u8}</span>
                        </button>
                    }).collect_view()}
                </div>
                <div class="selected-level"><span class="large-swatch" style:background=move || color(studio.level.get())></span>
                    <div><strong>{move || tr(language.get(), LEVEL_NAMES[studio.level.get() as usize])}</strong><span>{move || format!("{} {} / 4", tr(language.get(), "Level"), studio.level.get() as u8)}</span></div>
                    <code>{move || color(studio.level.get()).to_uppercase()}</code>
                </div>
            </section>
            <section class="inspector-section tool-properties">
                <h2><T text="Tool properties"/></h2>
                <div class="tool-detail">{move || view! { <ToolIcon tool=studio.tool.get()/> }}<strong>{move || tr(language.get(), studio.tool.get().label())}</strong><kbd>{move || studio.tool.get().key()}</kbd></div>
                <div class="property-row"><span><T text="Brush size"/></span><strong><T text="1 pixel"/></strong></div>
                <p class="section-help">{move || tr(language.get(), match studio.tool.get() {
                    Tool::Pencil => "Paint by clicking or dragging across cells.",
                    Tool::Eraser => "Erase pixels from the active layer.",
                    Tool::Fill => "Fill a connected region of matching color.",
                    Tool::Picker => "Select the contribution level of a cell.",
                    Tool::Line => "Drag between the two endpoints.",
                    Tool::Rectangle => "Drag to outline a rectangle.",
                    Tool::Circle => "Drag to define the ellipse bounds.",
                    Tool::Pan => "Drag the canvas to move around.",
                })}</p>
            </section>
            <section class="inspector-section layers-panel">
                <div class="section-heading"><h2><T text="Layers"/></h2><button class="small-button" aria-label=move || tr(language.get(), "Add layer") title=move || tr(language.get(), "Add layer") disabled=move || { layers.with(|(_, l)| l.len() >= pixel_core::MAX_LAYERS) } on:click=move |_| studio.edit(|p| { p.layers.add(); })>"+"</button></div>
                <div class="layers-list">
                    {move || {
                        let (active, values) = layers.get();
                        values.into_iter().rev().map(|(i, name, visible)| {
                            let hide_name = name.clone();
                            let select_name = name.clone();
                            let rename_name = name.clone();
                            let field_name = name.clone();
                            view! {
                            <div class="layer-row" class:active=(i == active)>
                                <button class="visibility-button" class:hidden-layer=(!visible) aria-label=move || format!("{} {}", tr(language.get(), if visible { "Hide" } else { "Show" }), tr(language.get(), &hide_name)) title=move || tr(language.get(), "Toggle layer visibility") on:click=move |_| studio.edit(|p| p.layers.toggle(i))>
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="M2 12s4-6 10-6 10 6 10 6-4 6-10 6S2 12 2 12z"/><circle cx="12" cy="12" r="2.5"/></svg>
                                </button>
                                <button class="layer-select" aria-label=move || format!("{} {}", tr(language.get(), "Select"), tr(language.get(), &select_name)) aria-pressed=(i == active).to_string() on:click=move |_| studio.select_layer(i)><span class="layer-thumbnail"></span></button>
                                <input class="layer-name" aria-label=move || format!("{} {}", tr(language.get(), "Rename"), tr(language.get(), &rename_name)) title=move || tr(language.get(), "Rename layer") prop:value=move || tr(language.get(), &field_name) on:change=move |event| { let name = event_target_value(&event); studio.edit(|p| { p.layers.rename(i, &name); }); }/>
                            </div>
                        }}).collect_view()
                    }}
                </div>
                <div class="layer-controls">
                    <button class="button secondary" title=move || tr(language.get(), "Move active layer up") aria-label=move || tr(language.get(), "Move layer up") disabled=move || { layers.with(|(active, values)| *active + 1 >= values.len()) } on:click=move |_| studio.edit(|p| { p.layers.move_active(true); })>"↑"</button>
                    <button class="button secondary" title=move || tr(language.get(), "Move active layer down") aria-label=move || tr(language.get(), "Move layer down") disabled=move || layers.with(|(active, _)| *active == 0) on:click=move |_| studio.edit(|p| { p.layers.move_active(false); })>"↓"</button>
                    <button class="button secondary" aria-label=move || tr(language.get(), "Delete active layer") disabled=move || { layers.with(|(_, values)| values.len() <= 1) } on:click=move |_| studio.edit(|p| { p.layers.remove_active(); })><T text="Delete"/></button>
                </div>
            </section>
            <section class="inspector-section shortcuts"><h2><T text="Shortcuts"/></h2>
                <div><span><T text="Undo / Redo"/></span><kbd>"Ctrl Z / ⇧ Z"</kbd></div><div><span><T text="Pan"/></span><kbd><T text="Space"/></kbd></div><div><span><T text="Zoom"/></span><kbd><T text="Scroll"/></kbd></div>
            </section>
        </aside>
    }
}

fn register_shortcuts(
    studio: Studio,
    generator: RwSignal<Option<GeneratorTab>>,
    integration: Integration,
) {
    let keydown = window_event_listener(ev::keydown, move |event| {
        if generator.get_untracked().is_some() || integration.open.get_untracked() {
            return;
        }
        let editing = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|element| {
                matches!(element.tag_name().as_str(), "INPUT" | "SELECT" | "TEXTAREA")
                    || element.get_attribute("contenteditable").as_deref() == Some("true")
            });
        if editing {
            return;
        }
        let key = event.key().to_lowercase();
        if event.ctrl_key() || event.meta_key() {
            match key.as_str() {
                "z" => {
                    event.prevent_default();
                    if event.shift_key() {
                        studio.redo();
                    } else {
                        studio.undo();
                    }
                }
                "y" => {
                    event.prevent_default();
                    studio.redo();
                }
                "s" => {
                    event.prevent_default();
                    studio.save();
                }
                _ => {}
            }
            return;
        }
        if key == " " {
            event.prevent_default();
            studio.space.set(true);
        } else if key == "escape" {
            studio.cancel_gesture();
        } else if let Some(tool) = Tool::ALL
            .into_iter()
            .find(|tool| tool.key().eq_ignore_ascii_case(&key))
        {
            studio.set_tool(tool);
        } else if let Some(level) = key.parse::<u8>().ok().and_then(|n| Level::try_from(n).ok()) {
            studio.level.set(level);
        }
    });
    let keyup = window_event_listener(ev::keyup, move |event| {
        if event.key() == " " {
            studio.space.set(false);
        }
    });
    let blur = window_event_listener(ev::blur, move |_| {
        studio.space.set(false);
        studio.cancel_gesture();
    });
    let pointerup = window_event_listener(ev::pointerup, move |event| studio.pointer_cancel(event));
    let pointercancel =
        window_event_listener(ev::pointercancel, move |event| studio.pointer_cancel(event));
    on_cleanup(move || {
        keydown.remove();
        keyup.remove();
        blur.remove();
        pointerup.remove();
        pointercancel.remove();
    });
}

#[component]
fn App() -> impl IntoView {
    let language = RwSignal::new(load_language());
    save_language(language.get_untracked());
    provide_context(language);
    let studio = Studio::new(language);
    let generator = RwSignal::new(None);
    let integration = Integration::new(language);
    register_shortcuts(studio, generator, integration);
    let range = Memo::new(move |_| studio.session.with(|s| s.project.range));
    let calendar = Memo::new(move |_| studio.session.with(|s| s.project.calendar()));
    let art = Memo::new(move |_| studio.session.with(|s| s.project.layers.composite()));
    view! {
        <div class="app" lang=move || language.get().code()>
            <Header studio=studio range=range generator=generator integration=integration/>
            <main class="workspace"><Toolbar studio=studio/>
                <div class="editor-column"><EditorCanvas studio=studio calendar=calendar art=art/><ContributionPreview studio=studio calendar=calendar art=art integration=integration/></div>
                <Inspector studio=studio/>
            </main>
            <footer class="statusbar"><span role="status"><i></i>{move || tr(language.get(), &studio.status.get())}</span><span>{move || format!("{} × 7 · {} {}", calendar.get().width(), studio.session.with(|s| s.project.layers.len()), tr(language.get(), "layers"))}</span><span><T text="GitHub Pixel Studio · Local workspace"/></span></footer>
            <GeneratorDialog studio=studio tab=generator/>
            <GithubDialog studio=studio state=integration calendar=calendar target=art/>
        </div>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
